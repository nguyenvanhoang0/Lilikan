use std::{
    fs,
    io::{Seek, SeekFrom, Write},
    path::PathBuf,
};

use rusqlite::params;
use uuid::Uuid;

use super::*;
use crate::{
    common::id::OpId,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{LibStoryCreateReq, LibStoryGetReq, lib_story_create, lib_story_get},
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, Editor},
    },
};

pub(super) struct TestDirectory(PathBuf);

impl TestDirectory {
    pub(super) fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-n4-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub(super) fn open(&self) -> Vault {
        Vault::open(&self.0).unwrap()
    }

    /// Kho cần khả năng ghi mà bản app này không biết thì mở chỉ đọc. Mọi `Vault` khác phải đóng trước.
    pub(super) fn open_read_only(&self) -> Vault {
        self.open()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_capabilities (capability_key, owner_part, format_version,
                        need_to_write, first_app_version, added_utc_ms)
                     VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        let vault = self.open();
        assert!(vault.is_read_only());
        vault
    }

    /// Làm nội dung của một mốc đọc ra lỗi ổ đĩa thật: chỉ mục WAL vẫn trỏ tới trang đã bị cắt khỏi tệp WAL.
    /// Bên gọi giữ một `Vault` mở để WAL không bị gộp lại.
    pub(super) fn break_page_of(&self, revision_id: Uuid) {
        let conn = rusqlite::Connection::open(self.0.join("workspace.sqlite3")).unwrap();
        let resize = |bytes: i64| {
            let changed = conn
                .execute(
                    "UPDATE content_blobs SET payload = randomblob(?2), stored_bytes = ?2
                     WHERE content_key = (SELECT content_key FROM doc_revisions WHERE revision_id = ?1)",
                    params![revision_id.as_bytes(), bytes],
                )
                .unwrap();
            assert_eq!(changed, 1);
        };
        // Lượt đầu có thể tách trang lá. Lượt sau thêm đúng số trang tràn (4092 byte mỗi trang) nên các trang
        // mới ở cuối tệp, cũng là cuối WAL, chỉ thuộc blob này.
        resize(200_000);
        let busy: i64 = conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .unwrap();
        assert_eq!(busy, 0);
        resize(200_000 + 50 * 4092);
        let wal = fs::OpenOptions::new()
            .write(true)
            .open(self.0.join("workspace.sqlite3-wal"))
            .unwrap();
        let length = wal.metadata().unwrap().len();
        wal.set_len(length - 4096).unwrap();
    }

    /// Xóa trắng trang tràn đầu tiên của nội dung một mốc: SQLite đọc tới đó thì báo tệp hỏng nhưng **không** lùi
    /// giao dịch. Mọi `Vault` phải đóng trước.
    pub(super) fn zero_page_of(&self, revision_id: Uuid) {
        let path = self.0.join("workspace.sqlite3");
        let conn = rusqlite::Connection::open(&path).unwrap();
        // Đủ dài để còn trang tràn phía sau. Chỉ blob này có trang tràn.
        let changed = conn
            .execute(
                "UPDATE content_blobs SET payload = randomblob(20000), stored_bytes = 20000
                 WHERE content_key = (SELECT content_key FROM doc_revisions WHERE revision_id = ?1)",
                [revision_id.as_bytes()],
            )
            .unwrap();
        assert_eq!(changed, 1);
        let busy: i64 = conn
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .unwrap();
        assert_eq!(busy, 0);
        let (page, count): (u32, i64) = conn
            .query_row(
                "SELECT pageno, count(*) OVER () FROM dbstat
                 WHERE name = 'content_blobs' AND pagetype = 'overflow' ORDER BY path LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(count, 4);
        drop(conn);
        let mut file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.seek(SeekFrom::Start(u64::from(page - 1) * 4096))
            .unwrap();
        file.write_all(&[0; 4096]).unwrap();
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn context(vault: &Vault) -> ContextId {
    let story_id = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
}

pub(super) fn doc(editor: &Editor, context_id: ContextId) -> DocTarget {
    let res = editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Bản thảo".to_owned(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".to_owned(),
        })
        .unwrap();
    DocTarget {
        context_id,
        doc_id: res.doc_id,
    }
}

fn history(vault: &Vault, target: DocTarget) -> VerListRes {
    ver_list(
        vault,
        VerListReq {
            context_id: target.context_id,
            doc_id: target.doc_id,
        },
    )
    .unwrap()
}

// Nghiệm thu P-A05: danh sách trả phiên bản, revision và mốc phiên trong cùng ngữ cảnh.
#[test]
fn lists_versions_and_their_checkpoints_for_the_requested_doc() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let context_id = context(&vault);
    let target = doc(&editor, context_id);
    let other = doc(&editor, context_id);
    let initial = history(&vault, target);
    let version = &initial.versions[0];
    assert_eq!(initial.versions.len(), 1);
    assert_eq!(version.version_no, 1);
    assert_eq!(version.label, None);
    assert_eq!(version.source_revision_id, None);
    assert!(initial.main_auto);
    assert_eq!(initial.main_version_id, version.version_id);
    assert_eq!(initial.working_revision_id, version.tip_revision_id);
    assert_eq!(initial.revisions.len(), 1);
    assert!(!initial.revisions[0].is_content_write);
    assert_eq!(initial.revisions[0].save_kind, RevisionSaveKind::Manual);
    assert!(initial.checkpoints.is_empty());

    let checkpoint_id = Uuid::new_v4();
    vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO doc_checkpoints (checkpoint_id, doc_id, revision_id, checkpoint_kind, created_utc_ms)
             VALUES (?1, ?2, ?3, 'session_end', ?4)",
            params![checkpoint_id.as_bytes(), target.doc_id.to_bytes(), version.tip_revision_id.as_bytes(), 2],
        )?;
        Ok(())
    }).unwrap();
    let updated = history(&vault, target);
    assert_eq!(updated.checkpoints.len(), 1);
    assert_eq!(updated.checkpoints[0].checkpoint_id, checkpoint_id);
    assert_eq!(updated.checkpoints[0].version_id, version.version_id);
    assert_eq!(updated.checkpoints[0].revision_id, version.tip_revision_id);
    assert_eq!(
        updated.checkpoints[0].checkpoint_kind,
        CheckpointKind::SessionEnd
    );
    assert!(history(&vault, other).checkpoints.is_empty());

    let wrong_context = context(&vault);
    let err = ver_list(
        &vault,
        VerListReq {
            context_id: wrong_context,
            doc_id: target.doc_id,
        },
    )
    .unwrap_err();
    assert_eq!(err.code, "notfound.object");
}

const PANE: &str = "main";

fn opened(editor: &Editor, target: DocTarget) -> crate::foundation::n3_editor::EdDocOpenRes {
    editor
        .ed_doc_open(crate::foundation::n3_editor::EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.to_owned(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap()
}

fn write_text(editor: &Editor, target: DocTarget, text: &str) -> Uuid {
    write_text_as(
        editor,
        target,
        text,
        crate::foundation::n3_editor::SaveKind::Manual,
    )
}

fn write_text_as(
    editor: &Editor,
    target: DocTarget,
    text: &str,
    save_kind: crate::foundation::n3_editor::SaveKind,
) -> Uuid {
    let mut content = opened(editor, target).content;
    content["content"][0]["content"] = serde_json::json!([{ "type": "text", "text": text }]);
    save_content(editor, target, content, save_kind)
}

fn save_content(
    editor: &Editor,
    target: DocTarget,
    content: serde_json::Value,
    save_kind: crate::foundation::n3_editor::SaveKind,
) -> Uuid {
    editor
        .ed_doc_save(crate::foundation::n3_editor::EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.to_owned(),
            edit_token: editor.acquire_edit_rights(target, PANE).unwrap(),
            expected_rev: opened(editor, target).revision_id,
            save_kind,
            content,
        })
        .unwrap()
        .revision_id
}

fn create_req(editor: &Editor, target: DocTarget) -> VerCreateReq {
    VerCreateReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: opened(editor, target).revision_id,
        source_revision_id: None,
        label: None,
    }
}

// Nghiệm thu P-A05: v2 giữ đúng nội dung mốc nguồn và sửa v2 không đổi v1.
#[test]
fn copies_a_pinned_source_and_edits_only_the_new_version() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let source_id = write_text(&editor, target, "Nội dung nguồn");
    let source_content = opened(&editor, target).content;
    let last_v1 = write_text(&editor, target, "Phần mới của v1");
    let v1 = opened(&editor, target).version_id;
    let req = VerCreateReq {
        source_revision_id: Some(source_id),
        label: Some("Bản thử".to_owned()),
        ..create_req(&editor, target)
    };
    let v2 = ver_create(&vault, req, 2).unwrap();
    assert_eq!(v2.version_no, 2);
    let copy = opened(&editor, target);
    assert_eq!(
        (copy.version_id, copy.revision_id),
        (v2.version_id, v2.revision_id)
    );
    assert_eq!(copy.content, source_content);
    assert_eq!(history(&vault, target).main_version_id, v1);

    let updated = write_text(&editor, target, "Phần riêng của v2");
    let list = history(&vault, target);
    assert_eq!(list.versions[0].tip_revision_id, last_v1);
    assert_eq!(list.versions[1].tip_revision_id, updated);
    assert_eq!(list.versions[1].source_revision_id, Some(source_id));
    assert_eq!(list.versions[1].label.as_deref(), Some("Bản thử"));
    assert!(
        !list
            .revisions
            .iter()
            .find(|rev| rev.revision_id == v2.revision_id)
            .unwrap()
            .is_content_write
    );
    vault
        .read(DbFile::Workspace, |conn| {
            let old = find_revision(conn, source_id)?.unwrap();
            assert_eq!(read_content(conn, &old.content_key)?, source_content);
            let pinned: bool = conn.query_row(
                "SELECT EXISTS (
                SELECT 1 FROM doc_pins WHERE revision_id = ?1 AND reason_code = 'version_source'
                  AND reason_part = 'n4' AND reason_ref = ?2
             )",
                params![source_id.as_bytes(), v2.version_id.as_bytes()],
                |row| row.get(0),
            )?;
            assert!(pinned);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A05 · MHT-06: gửi lại trong lần mở kho mới giữ đúng ID và số phiên bản.
#[test]
fn replays_version_creation_after_reopen_without_writing_again() {
    let directory = TestDirectory::new();
    let (target, req, result) = {
        let vault = directory.open();
        let editor = Editor::new(directory.open());
        let target = doc(&editor, context(&vault));
        let req = create_req(&editor, target);
        let result = ver_create(&vault, req.clone(), 2).unwrap();
        (target, req, result)
    };
    let reopened = directory.open();
    assert_eq!(ver_create(&reopened, req.clone(), 3).unwrap(), result);
    let list = history(&reopened, target);
    assert_eq!(list.versions.len(), 2);
    assert_eq!(list.revisions.len(), 2);
    assert_eq!(list.working_revision_id, result.revision_id);
    assert_eq!(list.versions[1].created_utc_ms, 2);
    assert_eq!(count_event(&reopened, "version.created", req.op_id.0), 1);
}

fn main_req(editor: &Editor, target: DocTarget, version_id: Option<Uuid>) -> VerSetMainReq {
    VerSetMainReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: opened(editor, target).revision_id,
        version_id,
    }
}

/// Dời chỗ viết sang một phiên bản, theo đầu làm việc hiện có.
fn work_on(vault: &Vault, target: DocTarget, version_id: Uuid, now: UtcMs) -> VerSetWorkingRes {
    let req = VerSetWorkingReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        expected_rev: history(vault, target).working_revision_id,
        version_id,
    };
    ver_set_working(vault, req, now).unwrap()
}

fn count_event(vault: &Vault, event_kind: &str, op_id: Uuid) -> i64 {
    vault.read(DbFile::Workspace, |conn| {
        Ok(conn.query_row(
            "SELECT COUNT(*) FROM core_events WHERE event_kind = ?1 AND json_extract(payload, '$.op_id') = ?2",
            params![event_kind, op_id.to_string()],
            |row| row.get(0),
        )?)
    }).unwrap()
}

// Nghiệm thu P-A05: bản sao không giành bản chính, chọn tay giữ bản, bật lại theo lần ghi thật.
#[test]
fn manual_main_survives_other_edits_and_auto_tracks_content_writes() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let v1 = history(&vault, target).main_version_id;
    write_text(&editor, target, "Bản thứ nhất");
    let manual = main_req(&editor, target, Some(v1));
    let selected = ver_set_main(&vault, manual, 2).unwrap();
    assert_eq!(selected.main_version_id, v1);
    assert!(!selected.main_auto);
    assert_eq!(ver_set_main(&vault, manual, 3).unwrap(), selected);
    assert_eq!(count_event(&vault, "doc.main_changed", manual.op_id.0), 1);

    let v2 = ver_create(&vault, create_req(&editor, target), 4)
        .unwrap()
        .version_id;
    assert_eq!(history(&vault, target).main_version_id, v1);

    let v2_tip = write_text(&editor, target, "Bản thứ hai");
    let pinned = history(&vault, target);
    assert_eq!(pinned.main_version_id, v1);
    assert_eq!(pinned.working_revision_id, v2_tip);
    assert_eq!(count_event(&vault, "doc.main_changed", v2_tip), 0);

    let auto = ver_set_main(&vault, main_req(&editor, target, None), 5).unwrap();
    assert!(auto.main_auto);
    assert_eq!(auto.main_version_id, v2);
    assert_eq!(opened(&editor, target).revision_id, v2_tip);

    let v3 = ver_create(&vault, create_req(&editor, target), 6)
        .unwrap()
        .version_id;
    assert_eq!(history(&vault, target).main_version_id, v2);
    let v3_tip = write_text(&editor, target, "Bản thứ ba");
    let updated = history(&vault, target);
    assert!(updated.main_auto);
    assert_eq!(updated.main_version_id, v3);
    assert_eq!(updated.working_revision_id, v3_tip);
    assert_eq!(count_event(&vault, "doc.main_changed", v3_tip), 1);
    assert_eq!(count_event(&vault, "doc.saved", v3_tip), 1);
}

// Kiểm A05-Q2: mốc ghi đọc cấu hình trong cùng giao dịch và tôn trọng bản chính tay.
#[test]
fn review_a05_reads_effective_main_auto_in_the_save_transaction() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let v1 = history(&vault, target).main_version_id;
    write_text(&editor, target, "Bản thứ nhất");
    let v2 = ver_create(&vault, create_req(&editor, target), 2)
        .unwrap()
        .version_id;

    let save_with_setting = |enabled: bool, text, now| {
        let mut content = opened(&editor, target).content;
        content["content"][0]["content"] = serde_json::json!([{ "type": "text", "text": text }]);
        let blob = ContentBlob::from_content(content).unwrap();
        let revision = Uuid::new_v4();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
                     SELECT scope_id, 'story', 'ver.main_auto', ?2, ?3
                     FROM contexts WHERE context_id = ?1
                     ON CONFLICT (target_id, setting_key) DO UPDATE SET
                         value = excluded.value, updated_utc_ms = excluded.updated_utc_ms",
                    params![target.context_id.to_bytes(), enabled.to_string(), now],
                )?;
                let current = read_working_revision(tx, target.context_id, target.doc_id)?;
                write_revision(tx, &current, revision, &blob, "manual", now)
            })
            .unwrap();
        revision
    };

    let disabled = save_with_setting(false, "Tự động đang tắt ở Truyện", 3);
    let after = history(&vault, target);
    assert_eq!(after.working_revision_id, disabled);
    assert_eq!(after.main_version_id, v1);
    assert!(after.main_auto);
    assert_eq!(count_event(&vault, "doc.main_changed", disabled), 0);

    let enabled = save_with_setting(true, "Tự động bật lại ở Truyện", 4);
    assert_eq!(history(&vault, target).main_version_id, v2);
    assert_eq!(count_event(&vault, "doc.main_changed", enabled), 1);

    ver_set_main(&vault, main_req(&editor, target, Some(v1)), 5).unwrap();
    let copy = ver_create(&vault, create_req(&editor, target), 6).unwrap();
    let manual = save_with_setting(true, "Giữ bản chính chọn tay", 7);
    let after = history(&vault, target);
    assert_eq!(after.working_revision_id, manual);
    assert_eq!(opened(&editor, target).version_id, copy.version_id);
    assert_eq!(after.main_version_id, v1);
    assert!(!after.main_auto);
    assert_eq!(count_event(&vault, "doc.main_changed", manual), 0);
}

// Nghiệm thu P-A05 · MHT-04: đổi đồng hồ và trùng mili giây vẫn chọn lần ghi sau cùng.
#[test]
fn reselects_the_last_content_write_even_when_the_clock_moves_back() {
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));

    let write_at = |timestamp, text| {
        let mut content = opened(&editor, target).content;
        content["content"][0]["content"] = serde_json::json!([{ "type": "text", "text": text }]);
        let blob = ContentBlob::from_content(content).unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                let initial = read_working_revision(tx, target.context_id, target.doc_id)?;
                write_revision(tx, &initial, Uuid::new_v4(), &blob, "manual", timestamp)
            })
            .unwrap();
    };

    let v1 = history(&vault, target).main_version_id;
    ver_set_main(&vault, main_req(&editor, target, Some(v1)), 100).unwrap();
    write_at(200, "Ghi trước");
    let v2 = ver_create(&vault, create_req(&editor, target), 210)
        .unwrap()
        .version_id;
    write_at(100, "Đồng hồ lùi");
    let v3 = ver_create(&vault, create_req(&editor, target), 110)
        .unwrap()
        .version_id;
    write_at(100, "Ghi trùng giờ");
    let latest = ver_set_main(&vault, main_req(&editor, target, None), 120).unwrap();
    assert_eq!(latest.main_version_id, v3);
    assert_ne!(latest.main_version_id, v1);
    assert_ne!(latest.main_version_id, v2);
}

mod rename_undo;
mod restore;

mod archived_volume;
mod compare;
mod compare_pasted;
mod resume;
mod working_version;

// Hồi quy A08-B2: khép phiên sau tự lưu, gửi lại, rồi dọn sau cửa sổ kỹ thuật.
#[test]
fn review_a08_b2_closes_an_autosaved_session_without_rewriting_content() {
    use crate::foundation::n3_editor::{EdDocSaveReq, SaveKind};

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let closed = write_text_as(&editor, target, "Hải đăng", SaveKind::Auto);
    let closed_content = opened(&editor, target).content;
    let before_close = history(&vault, target);
    let close_id = OpId::new();
    let close_session = || {
        editor.ed_doc_save(EdDocSaveReq {
            op_id: close_id,
            target,
            pane_id: PANE.into(),
            edit_token: editor.acquire_edit_rights(target, PANE).unwrap(),
            expected_rev: closed,
            save_kind: SaveKind::SessionEnd,
            content: closed_content.clone(),
        })
    };
    assert_eq!(close_session().unwrap().revision_id, closed);
    assert_eq!(close_session().unwrap().revision_id, closed);
    let after_close = history(&vault, target);
    assert_eq!(after_close.revisions, before_close.revisions);
    assert_eq!(after_close.checkpoints.len(), 1);
    assert_eq!(after_close.checkpoints[0].revision_id, closed);
    assert_eq!(
        after_close.checkpoints[0].checkpoint_kind,
        CheckpointKind::SessionEnd
    );
    assert_eq!(count_event(&vault, "doc.saved", close_id.0), 0);

    let live = write_text_as(&editor, target, "Mưa ngâu", SaveKind::Auto);
    let now = history(&vault, target)
        .revisions
        .last()
        .unwrap()
        .saved_utc_ms
        + 25 * 60 * 60 * 1_000;
    prune_history(&vault, now).unwrap();
    let after_prune = history(&vault, target);
    assert_eq!(after_prune.working_revision_id, live);
    assert_eq!(after_prune.checkpoints, after_close.checkpoints);
    assert!(
        after_prune
            .revisions
            .iter()
            .any(|revision| revision.revision_id == closed)
    );
}

// Dùng lượt ghi của N4 với ID và UTC do ca thử chọn để đối nghịch với thứ tự gói.
pub(crate) fn write_fixture_revisions(
    vault: &Vault,
    target: DocTarget,
    writes: &[(Uuid, &str, UtcMs)],
    keep_head: bool,
) {
    vault
        .write(DbFile::Workspace, |tx| {
            let initial = read_working_revision(tx, target.context_id, target.doc_id)?;
            let head = read_head(tx, target.context_id, target.doc_id)?;
            for (id, kind, now) in writes {
                let current = read_working_revision(tx, target.context_id, target.doc_id)?;
                let blob = ContentBlob::from_content(serde_json::json!({
                    "type": "doc", "content": [{"type": "paragraph", "attrs": {"id": "p"},
                    "content": [{"type": "text", "text": id.to_string()}]}],
                }))?;
                write_revision(tx, &current, *id, &blob, kind, *now)?;
            }
            if keep_head {
                tx.execute(
                    "UPDATE doc_heads SET working_revision_id = ?3, last_content_write_utc_ms = ?4
                     WHERE context_id = ?1 AND doc_id = ?2",
                    params![
                        target.context_id.to_bytes(),
                        target.doc_id.to_bytes(),
                        initial.revision_id.as_bytes(),
                        head.last_content_write_utc_ms
                    ],
                )?;
                tx.execute(
                    "UPDATE doc_version_tips SET revision_id = ?4
                     WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3",
                    params![
                        target.context_id.to_bytes(),
                        target.doc_id.to_bytes(),
                        initial.version_id.as_bytes(),
                        initial.revision_id.as_bytes()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
}
mod continue_writing;
