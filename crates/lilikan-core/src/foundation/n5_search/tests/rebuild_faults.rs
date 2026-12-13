use std::{fs, num::NonZeroUsize, sync::Arc, time::Duration};

use crate::common::{
    clock::{Clock, TestClock},
    file_ops::{Fault, with_faults},
};

use super::{
    BATCH_LIMIT, NOW, Workspace, save,
    support::{IndexSnapshot, event_head, index_snapshot},
};
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n5_search::{search_status, update_search_index},
};

// Nghiệm thu P-C13 B2: lỗi quyền của riêng Index giữ tệp, con trỏ và kết quả đã công bố.
#[test]
fn p_c13_round_one_read_only_index_preserves_published_results() {
    assert_read_only_index_preserves_results(false, |rights| rights.set_readonly(true));
}

// Nghiệm thu P-C13 B2 kề: quyền tệp đổi khi kết nối ghi vẫn còn mở.
#[test]
fn p_c13_round_one_read_only_index_with_open_writer_preserves_results() {
    assert_read_only_index_preserves_results(true, |rights| rights.set_readonly(true));
}

// Nghiệm thu P-C13 B2 vòng 2: bit ghi của nhóm không cấp quyền ghi cho chủ tệp.
#[cfg(target_os = "linux")]
#[test]
fn p_c13_round_two_denies_effective_index_write_with_open_writer() {
    use std::os::unix::fs::PermissionsExt;

    assert_read_only_index_preserves_results(true, |rights| rights.set_mode(0o460));
}

fn assert_read_only_index_preserves_results(
    open_writer: bool,
    restrict: impl FnOnce(&mut fs::Permissions),
) {
    let (workspace, _) = ready_workspace();
    let vault = workspace.vault();
    if open_writer {
        vault.write(DbFile::Index, |_| Ok(())).unwrap();
    }
    let before = snapshot(&workspace);
    let path = workspace.directory.join("index.sqlite3");
    let before_bytes = fs::read(&path).unwrap();
    let original = fs::metadata(&path).unwrap().permissions();
    let mut read_only = original.clone();
    restrict(&mut read_only);
    fs::set_permissions(&path, read_only).unwrap();

    let fresh_open_error = fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .err()
        .map(|error| error.kind());
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo mới");
    let revision = save(&editor, target, "mực tím chờ lập chỉ mục");
    let head = event_head(vault);
    assert!(head > before.1);
    force_rebuild(&workspace);
    let incremental = open_writer.then(|| vault.write(DbFile::Index, |_| Ok(())));
    let (result, visits) = with_faults(&[], || {
        update_search_index(workspace.search(), BATCH_LIMIT, NOW)
    })
    .unwrap();
    let after = snapshot(&workspace);
    let after_bytes = fs::read(&path).unwrap();
    fs::set_permissions(&path, original).unwrap();

    assert_eq!(fresh_open_error, Some(std::io::ErrorKind::PermissionDenied));
    assert!(!vault.is_read_only());
    assert_eq!(
        result.as_ref().err().map(|error| error.code.as_str()),
        Some("io.permission"),
        "Rename visits: {}, Index snapshot changed: {}",
        visits.get("index.publish").copied().unwrap_or_default(),
        after != before,
    );
    let error = result.unwrap_err();
    assert!(!error.retry);
    assert!(!visits.contains_key("index.publish"));
    if let Some(result) = incremental {
        assert_eq!(result.unwrap_err().code, "io.permission");
    }
    assert_eq!(after, before);
    assert_eq!(after_bytes, before_bytes);
    // Cùng yêu cầu tiến khi đích ghi được trở lại.
    workspace.update();
    assert_eq!(workspace.cursor(), head);
    let hits = workspace.query("mực tím chờ lập chỉ mục");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, target.doc_id.0);
    assert_eq!(hits[0].revision_id, Some(revision));
    assert!(!search_status(workspace.vault()).unwrap().updating);
}

// Nghiệm thu P-C13 B2 kề: chính sách của cả kho giữ lỗi vault.read_only.
#[test]
fn p_c13_round_one_read_only_vault_keeps_its_policy_error() {
    let (mut workspace, _) = ready_workspace();
    force_rebuild(&workspace);
    let before = snapshot(&workspace);
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities
                 VALUES ('future.testing', 'future', 1, 0, 1, 'future', 1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    workspace.close();
    workspace.vault = Some(Vault::open(&workspace.directory).unwrap());
    assert!(workspace.vault().is_read_only());
    let error = update_search_index(workspace.search(), BATCH_LIMIT, NOW).unwrap_err();
    assert_eq!(error.code, "vault.read_only");
    assert!(!error.retry);
    assert_eq!(snapshot(&workspace), before);
}

// Nghiệm thu P-C13 MHT-02: tên tệp đúng chưa đủ chứng minh quyền quản lý.
#[test]
fn p_c13_round_one_index_without_application_id_is_preserved() {
    let (mut workspace, _) = ready_workspace();
    workspace.close();
    let path = workspace.directory.join("index.sqlite3");
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.pragma_update(None, "application_id", 0).unwrap();
    conn.close().unwrap();
    let bytes = fs::read(&path).unwrap();

    let error = Vault::open(&workspace.directory).err().unwrap();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(fs::read(path).unwrap(), bytes);
}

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
