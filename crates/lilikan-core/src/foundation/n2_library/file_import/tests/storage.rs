//! Lượt nhập khi kho chỉ đọc, hết chỗ, hoặc khung khác lưu đúng lúc đang ghi.

use std::{
    sync::{atomic::Ordering, mpsc},
    thread,
    time::Duration,
};

use serde_json::json;

use super::*;
use crate::{
    common::id::ContextId,
    foundation::n3_editor::{EdDocSaveReq, SaveKind},
};

impl Case {
    fn prepared(&self, request: &VaultFileImportReq) -> plan::Prepared {
        let paths: Vec<_> = request
            .files
            .iter()
            .map(|file| Path::new(&file.path))
            .collect();
        let idle = AtomicBool::new(false);
        let batch = Batch::read(&paths, &idle).unwrap();
        batch.prepare(request, &idle).unwrap()
    }
}

// Biên nhận trỏ tới hàng việc; ca gọi thẳng `write` thì tự thêm hàng đó.
fn add_job(tx: &rusqlite::Transaction<'_>, op_id: OpId) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO op_jobs (job_id, job_kind, item_count, requested_utc_ms)
         VALUES (?1, 'vault_file_import', 0, 0)",
        [op_id.to_bytes()],
    )?;
    Ok(())
}

// Nghiệm thu P-G35, ca 10: kho chỉ đọc vẫn xem trước được, nhập và bỏ lượt nhập thì từ chối.
#[test]
fn a_read_only_vault_previews_but_refuses_to_write() {
    let mut case = Case::new();
    let path = case.file("Đọc.md", &book(1..=3));
    let done = case.request(std::slice::from_ref(&path), new_story());
    case.run(&done).unwrap();
    case.vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities VALUES ('future.testing', 'test', 1, 0, 1, 'test', 0)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    case.vault.reopen();
    assert!(case.vault().is_read_only());
    let before = case.rows();
    let request = case.request(&[path], new_story());
    assert_eq!(case.run(&request).unwrap_err().code, "vault.read_only");
    let refused = case.discard(done.op_id, OpId::new()).unwrap_err();
    assert_eq!(refused.code, "vault.read_only");
    assert_eq!(case.rows(), before);
}

// Nghiệm thu P-G35, ca 8: hết chỗ giữa vòng ghi thì quay lui hết và báo đúng lý do.
#[test]
fn a_full_disk_leaves_nothing_behind() {
    let case = Case::new();
    let path = case.file("Đầy.md", &book(1..=200));
    let request = case.request(&[path], new_story());
    let prepared = case.prepared(&request);
    let before = case.rows();
    let error = case
        .vault()
        .write(DbFile::Workspace, |tx| {
            add_job(tx, request.op_id)?;
            // Còn vài trang: đủ cho Truyện và những Chương đầu, không đủ cho cả lượt.
            let pages: i64 = tx.pragma_query_value(None, "page_count", |row| row.get(0))?;
            tx.pragma_update_and_check(None, "max_page_count", pages + 10, |row| {
                row.get::<_, i64>(0)
            })?;
            let result = write::write(tx, &request, &prepared, &AtomicBool::new(false), NOW);
            result.map(|_| ())
        })
        .unwrap_err();
    assert_eq!(error.code, "db.disk_full", "{error:?}");
    assert!(error.retry);
    assert_eq!(case.rows(), before);
}

// Nghiệm thu P-G35, ca 12: khung khác lưu đúng lúc lượt nhập giữ khóa ghi thì chờ rồi lưu được.
#[test]
fn another_pane_saves_after_the_import_commits() {
    let case = Case::new();
    let story_id = story(case.vault());
    let open = lib_chapter_create(
        case.vault(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        },
        NOW,
    )
    .unwrap();
    let (context_id, expected_rev) = case
        .vault()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id, working_revision_id FROM doc_heads WHERE doc_id = ?1",
                [open.doc_id.to_bytes()],
                |row| {
                    Ok((
                        ContextId::from_bytes(row.get(0)?),
                        Uuid::from_bytes(row.get(1)?),
                    ))
                },
            )?)
        })
        .unwrap();
    let editor = Editor::new(case.vault().clone());
    let target = DocTarget {
        context_id,
        doc_id: open.doc_id,
    };
    let edit_token = editor.acquire_edit_rights(target, "main").unwrap();

    let path = case.file("Chờ.md", &book(1..=60));
    let request = case.request(&[path], FileImportDestination::StoryEnd { story_id });
    let prepared = case.prepared(&request);
    let written = AtomicBool::new(false);
    let (locked, wait_locked) = mpsc::channel();
    let (saving, wait_saving) = mpsc::channel();
    thread::scope(|scope| {
        let (case, request, prepared, written) = (&case, &request, &prepared, &written);
        scope.spawn(move || {
            case.vault()
                .write(DbFile::Workspace, |tx| {
                    add_job(tx, request.op_id)?;
                    write::write(tx, request, prepared, &AtomicBool::new(false), NOW)?;
                    locked.send(()).unwrap();
                    wait_saving.recv_timeout(Duration::from_secs(5)).unwrap();
                    // Để lượt lưu kịp vào chỗ chờ khóa.
                    thread::sleep(Duration::from_millis(200));
                    written.store(true, Ordering::SeqCst);
                    Ok(())
                })
                .unwrap();
        });
        wait_locked.recv_timeout(Duration::from_secs(30)).unwrap();
        saving.send(()).unwrap();
        editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: "main".into(),
                edit_token,
                expected_rev,
                save_kind: SaveKind::Auto,
                content: json!({"type": "doc", "content": [{
                    "type": "paragraph", "attrs": {"id": "p-1"},
                    "content": [{"type": "text", "text": "Đang gõ dở."}],
                }]}),
            })
            .unwrap();
        assert!(written.load(Ordering::SeqCst), "save did not wait");
    });
    assert_eq!(case.text(open.doc_id), "Đang gõ dở.");
    assert_eq!(case.chapters(story_id).len(), 61);
}
