//! Đo phần thời gian và dung lượng mà bộ Markdown thêm vào lượt sao lưu (Hợp đồng P-A94).
//! Chạy: `cargo test --release --test readable_backup_scale -- --ignored --nocapture`.

#![cfg(test)]

use std::{
    fs,
    path::Path,
    sync::atomic::AtomicBool,
    time::{Instant, SystemTime},
};

use lilikan_core::{
    common::{
        clock::SystemClock,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy, BackupRequest},
            opening::{VaultOpenReq, vault_open},
            package::{CodecRegistry, PackageScope},
            storage::Vault,
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, LibVolumeCreateReq,
            lib_chapter_create, lib_story_create, lib_story_get, lib_volume_create,
        },
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    },
};
use uuid::Uuid;

const WORDS: usize = 2_000_000;

fn save(vault: &Vault, context_id: ContextId, doc_id: DocId, text: &str) {
    let editor = Editor::new(vault.clone());
    let target = DocTarget { context_id, doc_id };
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: "primary".into(),
            is_main_pane: false,
            workspace_key: None,
            continue_writing: false,
        })
        .unwrap();
    let edit_token = editor.acquire_edit_rights(target, "primary").unwrap();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "primary".into(),
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::SessionEnd,
            content: serde_json::json!({"type": "doc", "content": [{
                "type": "paragraph", "attrs": {"id": "p1"},
                "content": [{"type": "text", "text": text}]
            }]}),
        })
        .unwrap();
}

fn files(path: &Path) -> (usize, u64) {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            if entry.path().is_dir() {
                files(&entry.path())
            } else {
                (1, entry.metadata().unwrap().len())
            }
        })
        .fold((0, 0), |sum, part| (sum.0 + part.0, sum.1 + part.1))
}

fn measure(chapters: usize) {
    let root = std::env::temp_dir().join(format!("lilikan-readable-{}", Uuid::new_v4()));
    let destination = root.join("Kho");
    fs::create_dir_all(&destination).unwrap();
    let (vault, _) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: root.join("workspace").to_str().unwrap().into(),
        vault_folder: Some(destination.to_str().unwrap().into()),
    })
    .unwrap();
    let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let context_id = lib_story_get(&vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let text = "gió ".repeat(WORDS / chapters);
    let mut volume_id = None;
    let mut last = None;
    for index in 0..chapters {
        if index % (chapters / 10) == 0 {
            let req = LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id,
            };
            volume_id = Some(lib_volume_create(&vault, req, 2).unwrap().volume_id);
        }
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id,
        };
        let chapter = lib_chapter_create(&vault, req, 2).unwrap();
        save(
            &vault,
            context_id,
            chapter.doc_id,
            &format!("{index} {text}"),
        );
        last = Some(chapter.doc_id);
    }

    let clock = SystemClock::default();
    let backup = Backup::new(&vault, &clock);
    let request = BackupRequest {
        destination: &destination,
        scope: PackageScope::Story(story_id.0),
        policy: BackupPolicy::SessionEnd,
        policy_version: 1,
        config_version: 1,
        tz_offset_min: 420,
        shared_dependencies: None,
        journal_mark: None,
    };
    for name in [
        "first",
        "one chapter edited",
        "one chapter edited again",
        "unchanged",
    ] {
        if name.starts_with("one") {
            save(&vault, context_id, last.unwrap(), name);
        }
        let (started, clock_time) = (Instant::now(), SystemTime::now());
        let generation = backup
            .run(
                Uuid::new_v4(),
                &request,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            )
            .unwrap();
        let total = started.elapsed();
        // Chỉ dấu là tệp cuối cùng của phần gói, ngay trước bộ Markdown.
        let pointer = generation.directory.parent().unwrap().join("current.json");
        let package = fs::metadata(pointer)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(clock_time)
            .unwrap_or_default();
        eprintln!("{chapters} chapters, {name}: package {package:?}, total {total:?}");
    }
    let (count, bytes) = files(&destination.join("backup/Đọc bằng Markdown - Kho"));
    let (_, all) = files(&destination);
    eprintln!(
        "{count} files, {:.1} of {:.1} MB",
        bytes as f64 / 1e6,
        all as f64 / 1e6
    );
    drop(vault);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
#[ignore = "2 million words in 1,000 chapters"]
fn a_thousand_chapters() {
    measure(1_000);
}

#[test]
#[ignore = "2 million words in 3,000 chapters"]
fn three_thousand_chapters() {
    measure(3_000);
}
