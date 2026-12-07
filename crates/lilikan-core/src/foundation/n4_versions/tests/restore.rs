use super::{
    DbFile, Editor, OpId, RevisionSaveKind, TestDirectory, Uuid, VerRestoreReq, context,
    count_event, create_req, doc, find_revision, history, opened, ver_create, ver_restore,
    write_text,
};
use crate::foundation::n1_vault::archive::{ArchiveOperation, archive};
use crate::foundation::n3_editor::DocTarget;

fn restore_req(target: DocTarget, expected_rev: Uuid, source_revision_id: Uuid) -> VerRestoreReq {
    VerRestoreReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev,
        source_revision_id,
    }
}

// Nghiệm thu P-A05: khôi phục ghi revision mới, giữ lịch sử bất biến và gửi lại được sau mở kho.
#[test]
fn restores_a_revision_into_the_working_version_and_keeps_history() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let source = write_text(&editor, target, "Mốc cần khôi phục");
    let old_content = opened(&editor, target).content;
    let v2 = ver_create(&vault, create_req(&editor, target), 2).unwrap();
    let previous = write_text(&editor, target, "Mốc đang viết");
    let before = history(&vault, target);
    let req = restore_req(target, previous, source);

    let before_token = editor.acquire_edit_rights(target, super::PANE).unwrap();
    let restored = ver_restore(&editor, req, 3).unwrap();
    assert_eq!(
        editor.release_edit_rights(before_token).unwrap_err().code,
        "conflict.edit_rights"
    );
    let after_token = editor.acquire_edit_rights(target, super::PANE).unwrap();
    assert_eq!(ver_restore(&editor, req, 4).unwrap(), restored);
    assert_eq!(
        editor.acquire_edit_rights(target, super::PANE).unwrap(),
        after_token
    );
    assert_eq!(updated_at(&vault, target), 3);
    assert_ne!(restored.revision_id, source);
    assert_eq!(restored.version_id, v2.version_id);
    let open = opened(&editor, target);
    assert_eq!(open.revision_id, restored.revision_id);
    assert_eq!(open.content, old_content);

    let after = history(&vault, target);
    let (new, old) = after.revisions.split_last().unwrap();
    assert_eq!(old, before.revisions);
    assert_eq!(new.save_kind, RevisionSaveKind::Restore);
    assert!(new.is_content_write);
    assert_eq!(new.parent_revision_id, Some(previous));
    assert_eq!(after.versions[0].tip_revision_id, source);
    assert_eq!(after.versions[1].tip_revision_id, restored.revision_id);
    vault
        .read(DbFile::Workspace, |conn| {
            let original = find_revision(conn, source)?.unwrap();
            let restored = find_revision(conn, restored.revision_id)?.unwrap();
            assert_eq!(original.content_key, restored.content_key);
            Ok(())
        })
        .unwrap();

    drop(editor);
    drop(vault);
    let reopened = directory.open();
    assert_eq!(
        ver_restore(&Editor::new(directory.open()), req, 4).unwrap(),
        restored
    );
    assert_eq!(history(&reopened, target), after);
    assert_eq!(count_event(&reopened, "doc.saved", req.op_id.0), 1);
}

// Nghiệm thu P-A05: khôi phục cùng byte vẫn có mốc mới và không giành bản chính.
#[test]
fn restoring_identical_content_records_the_revision_without_a_content_write() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let source = write_text(&editor, target, "Nội dung giữ nguyên");
    let main_before = history(&vault, target).main_version_id;
    let copy = ver_create(&vault, create_req(&editor, target), 2).unwrap();

    let req = restore_req(target, copy.revision_id, source);
    let updated_before = updated_at(&vault, target);
    let restored = ver_restore(&editor, req, 3).unwrap();
    let list = history(&vault, target);
    let revision = list.revisions.last().unwrap();
    assert_eq!(revision.revision_id, restored.revision_id);
    assert_eq!(list.working_revision_id, restored.revision_id);
    assert_eq!(revision.save_kind, RevisionSaveKind::Restore);
    assert!(!revision.is_content_write);
    assert_eq!(list.main_version_id, main_before);
    assert_eq!(count_event(&vault, "doc.saved", restored.revision_id), 0);
    assert_eq!(updated_at(&vault, target), updated_before);
}

// Nghiệm thu P-A05: mốc cũ của đầu làm việc hoặc nguồn của Doc khác không được ghi.
#[test]
fn refuses_a_stale_head_or_unrelated_source_without_changing_history() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let context_id = context(&vault);
    let target = doc(&editor, context_id);
    let unrelated = doc(&editor, context_id);
    let old = history(&vault, target).working_revision_id;
    let new = write_text(&editor, target, "Sửa sau khi xem trước");
    let before = history(&vault, target);

    let stale = restore_req(target, old, old);
    assert_eq!(
        ver_restore(&editor, stale, 2).unwrap_err().code,
        "conflict.stale"
    );
    let wrong_source = restore_req(target, new, history(&vault, unrelated).working_revision_id);
    assert_eq!(
        ver_restore(&editor, wrong_source, 3).unwrap_err().code,
        "notfound.object"
    );
    assert_eq!(history(&vault, target), before);
}

// Hồi quy A05-B2: nguồn dùng được, nhưng phiên bản đang viết đã vào Lưu trữ.
#[test]
fn review_a05_b2_refuses_to_restore_into_an_archived_version() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let v1 = history(&vault, target).main_version_id;
    let source = write_text(&editor, target, "hải đăng");
    super::ver_set_main(&vault, super::main_req(&editor, target, Some(v1)), 2).unwrap();
    let v2 = ver_create(&vault, create_req(&editor, target), 3)
        .unwrap()
        .version_id;
    let previous = write_text(&editor, target, "mưa ngâu");
    vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: v2,
                    reason: None,
                    now: 4,
                },
                &[],
            )
        })
        .unwrap();
    let before = history(&vault, target);
    assert_eq!(before.main_version_id, v1);
    assert_eq!(before.working_revision_id, previous);
    let stored = || {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT revision_id,
                            (SELECT count(*) FROM doc_revisions WHERE version_id = ?1),
                            (SELECT count(*) FROM core_events)
                     FROM doc_version_tips WHERE version_id = ?1",
                    [v2.as_bytes()],
                    |row| {
                        Ok((
                            row.get::<_, [u8; 16]>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    };
    let stored_before = stored();
    let req = restore_req(target, previous, source);
    let error = ver_restore(&editor, req, 5).unwrap_err();
    assert_eq!(error.code, "notfound.archived");
    assert_eq!(history(&vault, target), before);
    assert_eq!(stored(), stored_before);
    assert_eq!(count_event(&vault, "doc.saved", req.op_id.0), 0);
}

fn updated_at(vault: &super::Vault, target: DocTarget) -> i64 {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT updated_utc_ms FROM docs WHERE doc_id = ?1",
                [target.doc_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Hồi quy A08-B3: dọn chạy xen giữa lượt khôi phục và lần gửi lại trong MHT-06.
#[test]
fn review_a08_b3_retries_a_restore_after_pruning_without_repeating_the_write() {
    use super::{prune_history, write_text_as};
    use crate::foundation::n3_editor::SaveKind;

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let source = write_text_as(&editor, target, "Hải đăng", SaveKind::Auto);
    let previous = write_text_as(&editor, target, "Mưa ngâu", SaveKind::Auto);
    let now = updated_at(&vault, target) + 25 * 60 * 60 * 1_000;
    let req = restore_req(target, previous, source);
    let restored = ver_restore(&editor, req, now).unwrap();
    let edit_token = editor.acquire_edit_rights(target, super::PANE).unwrap();
    prune_history(&vault, now).unwrap();

    let after_prune = history(&vault, target);
    assert_eq!(ver_restore(&editor, req, now).unwrap(), restored);
    assert_eq!(history(&vault, target), after_prune);
    assert_eq!(count_event(&vault, "doc.saved", req.op_id.0), 1);
    assert_eq!(
        editor.acquire_edit_rights(target, super::PANE).unwrap(),
        edit_token
    );
    let mismatch = VerRestoreReq {
        expected_rev: source,
        ..req
    };
    assert_eq!(
        ver_restore(&editor, mismatch, now).unwrap_err().code,
        "conflict.state"
    );

    write_text_as(&editor, target, "Thay bản làm việc", SaveKind::Auto);
    prune_history(&vault, now).unwrap();
    assert!(
        !history(&vault, target)
            .revisions
            .iter()
            .any(|revision| revision.revision_id == source)
    );
}

// Hồi quy A08-B6: chỉ nguồn thật của lần khôi phục được giữ trong các mốc dùng chung blob.
#[test]
fn review_a08_b6_prunes_expired_autosaves_that_only_share_the_restore_blob() {
    use super::{prune_history, write_text_as};
    use crate::foundation::n3_editor::SaveKind;

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let mut same_content = Vec::new();
    let mut previous = Uuid::nil();
    for _ in 0..15 {
        same_content.push(write_text_as(&editor, target, "Hải đăng", SaveKind::Auto));
        previous = write_text_as(&editor, target, "Mưa ngâu", SaveKind::Auto);
    }
    let source = *same_content.last().unwrap();
    let now = updated_at(&vault, target) + 25 * 60 * 60 * 1_000;
    let req = restore_req(target, previous, source);
    let restored = ver_restore(&editor, req, now).unwrap();
    prune_history(&vault, now).unwrap();

    let kept: Vec<_> = history(&vault, target)
        .revisions
        .iter()
        .filter(|revision| same_content.contains(&revision.revision_id))
        .map(|revision| revision.revision_id)
        .collect();
    assert_eq!(kept, [source]);
    drop(editor);
    drop(vault);
    let reopened = dir.open();
    let editor = Editor::new(dir.open());
    assert_eq!(ver_restore(&editor, req, now).unwrap(), restored);
    assert_eq!(count_event(&reopened, "doc.saved", req.op_id.0), 1);
    let different_source = VerRestoreReq {
        source_revision_id: same_content[0],
        ..req
    };
    assert_eq!(
        ver_restore(&editor, different_source, now)
            .unwrap_err()
            .code,
        "conflict.state"
    );
}
