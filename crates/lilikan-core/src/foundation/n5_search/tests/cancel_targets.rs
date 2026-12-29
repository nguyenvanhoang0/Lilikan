use std::cell::RefCell;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::foundation::n1_vault::storage::DbFile;
use crate::foundation::n3_editor::DocTarget;
use crate::foundation::n5_search::{run_search_index, search_status};

use super::{BATCH_LIMIT, NOW, Workspace, save, support::index_snapshot};

type Observer = Box<dyn FnMut(&'static str)>;

thread_local! {
    static AFTER_TARGET: RefCell<Option<Observer>> = RefCell::new(None);
}

pub(in crate::foundation::n5_search) fn after_target(stage: &'static str) {
    AFTER_TARGET.with_borrow_mut(|hook| {
        if let Some(observe) = hook {
            observe(stage);
        }
    });
}

const TEXTS: [&str; 3] = ["cánh đồng", "con đường", "bến đò"];

fn create_docs(workspace: &Workspace) -> Vec<DocTarget> {
    let editor = workspace.editor();
    TEXTS
        .map(|_| workspace.create_doc(&editor, "Bản thảo"))
        .to_vec()
}

fn save_docs(workspace: &Workspace, targets: &[DocTarget]) {
    // Mỗi editor chỉ giữ một pane chính.
    for (target, text) in targets.iter().zip(TEXTS) {
        save(&workspace.editor(), *target, text);
    }
}

// Hủy ngay sau đích đầu tiên của chặng `stop`, trả các đích đã làm theo thứ tự.
fn cancel_after_first(workspace: &Workspace, stop: &'static str) -> Vec<&'static str> {
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let (seen, targets) = std::sync::mpsc::channel();
    AFTER_TARGET.set(Some(Box::new(move |stage| {
        seen.send(stage).unwrap();
        if stage == stop {
            flag.store(true, Ordering::Release);
        }
    })));
    let result = run_search_index(workspace.search(), BATCH_LIMIT, NOW, &cancel);
    AFTER_TARGET.set(None);
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    targets.try_iter().collect()
}

fn assert_catches_up(workspace: &Workspace) {
    workspace.update();
    assert!(!search_status(workspace.vault()).unwrap().updating);
    for text in TEXTS {
        assert_eq!(workspace.query(text).len(), 1, "{text}");
    }
}

// Nghiệm thu P-B54 ca 7, Quyết định TL 29/12 19:55: hủy giữa các đích của một lô tăng dần.
#[test]
fn b54_cancel_between_incremental_targets() {
    for (stop, expected) in [
        ("project", vec!["project"]),
        ("write", vec!["project", "project", "project", "write"]),
    ] {
        let workspace = Workspace::new();
        let targets = create_docs(&workspace);
        workspace.update();
        let cursor = workspace.cursor();
        let snapshot = || {
            workspace
                .vault()
                .read(DbFile::Index, |db| Ok(index_snapshot(db)))
                .unwrap()
        };
        let before = snapshot();
        save_docs(&workspace, &targets);

        assert_eq!(cancel_after_first(&workspace, stop), expected);

        assert_eq!(snapshot(), before, "{stop}");
        assert_eq!(workspace.cursor(), cursor, "{stop}");
        assert_catches_up(&workspace);
    }
}

// Nghiệm thu P-B54 ca 7, Quyết định TL 29/12 19:55: hủy giữa các đích của lần dựng đầu tiên.
#[test]
fn b54_cancel_between_snapshot_targets() {
    let workspace = Workspace::new();
    let targets = create_docs(&workspace);
    save_docs(&workspace, &targets);

    assert_eq!(cancel_after_first(&workspace, "snapshot"), ["snapshot"]);

    assert!(search_status(workspace.vault()).unwrap().updating);
    assert!(workspace.query(TEXTS[0]).is_empty());
    assert!(workspace.directory.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".index-rebuild-")
    }));
    assert_catches_up(&workspace);
}
