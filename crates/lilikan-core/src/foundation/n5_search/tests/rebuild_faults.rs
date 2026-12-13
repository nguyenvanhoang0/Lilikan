use std::{fs, num::NonZeroUsize, sync::Arc, time::Duration};

use crate::common::{
    clock::{Clock, TestClock},
    file_ops::{Fault, with_faults},
};

use super::{
    BATCH_LIMIT, NOW, Workspace, save,
    support::{IndexSnapshot, index_snapshot},
};
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n5_search::{search_status, update_search_index},
};

// Nghiệm thu P-C13 ca 8: ghi 400 byte rồi đầy ổ tại tệp dựng, đích cũ còn nguyên.
#[test]
fn p_c13_partial_stage_write_full_disk_preserves_index() {
    let (workspace, _) = ready_workspace();
    let before = snapshot(&workspace);
    let path = workspace.directory.join("index.sqlite3");
    let bytes = fs::read(&path).unwrap();
    force_rebuild(&workspace);
    let (result, visits) = with_faults(
        &[(
            "index.stage_write",
            NonZeroUsize::MIN,
            Fault::DiskFull { bytes_written: 400 },
        )],
        || update_search_index(workspace.search(), BATCH_LIMIT, NOW),
    )
    .unwrap();

    assert_eq!(result.unwrap_err().code, "io.disk_full");
    assert_eq!(visits["index.stage_write"], 1);
    assert!(!visits.contains_key("index.publish"));
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(snapshot(&workspace), before);
    assert!(workspace.directory.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".index-rebuild-")
    }));
}

// Nghiệm thu P-C13 ca 9: khóa ở đổi tên chạm trần 3 giây và giữ đúng kết quả cũ.
#[test]
fn p_c13_rename_sharing_timeout_preserves_index_and_cursor() {
    let (workspace, clock) = ready_workspace();
    let before = snapshot(&workspace);
    let path = workspace.directory.join("index.sqlite3");
    let bytes = fs::read(&path).unwrap();
    let schedule: Vec<_> = (1..=5)
        .map(|visit| {
            (
                "index.publish",
                NonZeroUsize::new(visit).unwrap(),
                Fault::SharingViolation,
            )
        })
        .collect();
    force_rebuild(&workspace);
    let (result, visits) = with_faults(&schedule, || {
        update_search_index(workspace.search(), BATCH_LIMIT, NOW)
    })
    .unwrap();

    let error = result.unwrap_err();
    assert_eq!(error.code, "op.timeout");
    assert!(error.detail.unwrap().contains("share_violation"));
    assert_eq!(visits["index.publish"], 5);
    assert_eq!(clock.monotonic_elapsed(), Duration::from_millis(3000));
    assert_eq!(fs::read(path).unwrap(), bytes);
    assert_eq!(snapshot(&workspace), before);
}

// Nghiệm thu P-C13 ca 9 kề: hai lỗi khóa rồi đổi tên đúng một thế hệ.
#[test]
fn p_c13_retries_transient_rename_sharing_error() {
    let (workspace, clock) = ready_workspace();
    let generation = search_status(workspace.vault())
        .unwrap()
        .generation
        .unwrap();
    let schedule = [
        ("index.publish", NonZeroUsize::MIN, Fault::SharingViolation),
        (
            "index.publish",
            NonZeroUsize::new(2).unwrap(),
            Fault::SharingViolation,
        ),
    ];
    force_rebuild(&workspace);
    let (result, visits) = with_faults(&schedule, || {
        update_search_index(workspace.search(), BATCH_LIMIT, NOW)
    })
    .unwrap();

    result.unwrap();
    assert_eq!(visits["index.publish"], 3);
    assert_eq!(clock.monotonic_elapsed(), Duration::from_millis(300));
    assert_eq!(
        search_status(workspace.vault()).unwrap().generation,
        Some(generation + 1)
    );
    assert_eq!(workspace.query("trang công bố").len(), 1);
}

fn ready_workspace() -> (Workspace, Arc<TestClock>) {
    let mut workspace = Workspace::new();
    workspace.close();
    let clock = Arc::new(TestClock::new(NOW));
    workspace.vault = Some(Vault::open_with_clock(&workspace.directory, clock.clone()).unwrap());
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, target, "trang công bố");
    workspace.update();
    let connection = rusqlite::Connection::open(workspace.directory.join("index.sqlite3")).unwrap();
    let busy: i64 = connection
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
        .unwrap();
    assert_eq!(busy, 0);
    assert_eq!(workspace.query("trang công bố").len(), 1);
    (workspace, clock)
}

fn force_rebuild(workspace: &Workspace) {
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'rebuild_needed' WHERE consumer_key = 'search'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
}

fn snapshot(
    workspace: &Workspace,
) -> (
    IndexSnapshot,
    i64,
    Vec<crate::foundation::n5_search::SearchHit>,
) {
    let index = workspace
        .vault()
        .read(DbFile::Index, |conn| Ok(index_snapshot(conn)))
        .unwrap();
    (index, workspace.cursor(), workspace.query("trang công bố"))
}
