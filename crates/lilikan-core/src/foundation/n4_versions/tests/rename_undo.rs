//! Nghiệm thu P-G19: đổi tên phiên bản và hoàn tác tạo phiên bản.

use super::*;
use crate::foundation::{
    n2_library::{
        LibChapterCreateReq, VaultArchivePreviewReq, lib_chapter_create, vault_archive_preview,
    },
    n3_editor::{EdResumeGetReq, EdResumeSetReq, ResumePoint, ResumeScope},
};

fn rename_req(
    target: DocTarget,
    version_id: Uuid,
    expected: Option<&str>,
    label: Option<&str>,
) -> VerRenameReq {
    VerRenameReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        version_id,
        expected_label: expected.map(str::to_owned),
        label: label.map(str::to_owned),
    }
}

fn undo_req(target: DocTarget, version_id: Uuid, return_revision_id: Uuid) -> VerCreateUndoReq {
    VerCreateUndoReq {
        op_id: OpId::new(),
        context_id: target.context_id,
        doc_id: target.doc_id,
        version_id,
        return_revision_id,
    }
}

fn field_of(error: &AppError) -> (&str, &str, &str) {
    let field = &error.fields.as_ref().unwrap()[0];
    (&error.code, &field.field, &field.reason_key)
}

struct Fixture {
    directory: TestDirectory,
    vault: Vault,
    editor: Editor,
    target: DocTarget,
}

impl Fixture {
    fn new() -> Self {
        let directory = TestDirectory::new();
        let vault = directory.open();
        let editor = Editor::new(directory.open());
        let target = doc(&editor, context(&vault));
        Self {
            directory,
            vault,
            editor,
            target,
        }
    }

    fn create(&self, now: UtcMs) -> (VerCreateReq, VerCreateRes) {
        let req = create_req(&self.editor, self.target);
        let res = ver_create(&self.vault, req.clone(), now).unwrap();
        (req, res)
    }

    fn list(&self) -> VerListRes {
        history(&self.vault, self.target)
    }

    fn undo(&self, version_id: Uuid, back: Uuid) -> Result<VerCreateUndoRes, AppError> {
        ver_create_undo(&self.editor, undo_req(self.target, version_id, back), 50)
    }

    fn execute(&self, sql: &str, params: impl rusqlite::Params) {
        self.vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, params)?))
            .unwrap();
    }
}

// Ca 1, Bất biến 1: v1 nhận tên, tên gõ sai sửa được, phần còn lại của lịch sử giữ nguyên.
#[test]
fn renames_any_version_without_touching_its_history() {
    let f = Fixture::new();
    write_text(&f.editor, f.target, "Chữ của v1");
    let (_, v2) = f.create(5);
    let before = f.list();
    let v1 = before.versions[0].version_id;

    let res = ver_rename(
        &f.vault,
        rename_req(f.target, v1, None, Some("  Bản gửi thi ")),
        9,
    )
    .unwrap();
    assert_eq!(res.label.as_deref(), Some("Bản gửi thi"));
    let first = rename_req(f.target, v2.version_id, None, Some("Sửa đoạn kêt"));
    ver_rename(&f.vault, first, 9).unwrap();
    let second = rename_req(
        f.target,
        v2.version_id,
        Some("Sửa đoạn kêt"),
        Some("Sửa đoạn kết"),
    );
    ver_rename(&f.vault, second.clone(), 10).unwrap();

    let mut expected = before;
    expected.versions[0].label = Some("Bản gửi thi".to_owned());
    expected.versions[1].label = Some("Sửa đoạn kết".to_owned());
    assert_eq!(f.list(), expected);
    assert_eq!(count_event(&f.vault, "version.renamed", second.op_id.0), 1);
}

// Ca 2: tên trống hay toàn khoảng trắng là bỏ tên, ở cả lệnh tạo.
#[test]
fn blank_label_clears_the_name() {
    let f = Fixture::new();
    let v1 = f.list().versions[0].version_id;
    for blank in [None, Some(""), Some("   ")] {
        ver_rename(&f.vault, rename_req(f.target, v1, None, Some("Tên")), 5).unwrap();
        let res = ver_rename(&f.vault, rename_req(f.target, v1, Some("Tên"), blank), 6).unwrap();
        assert_eq!(res.label, None);
        assert_eq!(f.list().versions[0].label, None);
    }
    let req = VerCreateReq {
        label: Some("   ".to_owned()),
        ..create_req(&f.editor, f.target)
    };
    ver_create(&f.vault, req.clone(), 7).unwrap();
    ver_create(&f.vault, req, 8).unwrap();
    assert_eq!(f.list().versions[1].label, None);
}

// Ca 2b: tên 200 ký tự còn nhận, 201 ký tự hay có xuống dòng thì từ chối, không ghi gì.
#[test]
fn rejects_long_or_multiline_labels_in_both_commands() {
    let f = Fixture::new();
    let v1 = f.list().versions[0].version_id;
    let longest = "ế".repeat(200);
    ver_rename(&f.vault, rename_req(f.target, v1, None, Some(&longest)), 5).unwrap();
    for bad in ["ế".repeat(201), "Hai\ndòng".to_owned(), "\tTên".to_owned()] {
        let error = ver_rename(
            &f.vault,
            rename_req(f.target, v1, Some(&longest), Some(&bad)),
            6,
        )
        .unwrap_err();
        assert_eq!(field_of(&error), ("input.invalid", "label", "invalid"));
        let req = VerCreateReq {
            label: Some(bad),
            ..create_req(&f.editor, f.target)
        };
        let error = ver_create(&f.vault, req, 6).unwrap_err();
        assert_eq!(field_of(&error), ("input.invalid", "label", "invalid"));
    }
    let list = f.list();
    assert_eq!(list.versions.len(), 1);
    assert_eq!(list.versions[0].label, Some(longest));
}

// Ca 3: nơi khác vừa đổi tên thì báo cũ, áp lại đúng tên đang có thì thành công và không ghi.
#[test]
fn rename_checks_the_label_the_caller_saw() {
    let f = Fixture::new();
    let v1 = f.list().versions[0].version_id;
    ver_rename(
        &f.vault,
        rename_req(f.target, v1, None, Some("Nơi khác")),
        5,
    )
    .unwrap();
    let error =
        ver_rename(&f.vault, rename_req(f.target, v1, None, Some("Của tôi")), 6).unwrap_err();
    assert_eq!(error.code, "conflict.stale");
    let same = rename_req(f.target, v1, None, Some("Nơi khác"));
    ver_rename(&f.vault, same.clone(), 7).unwrap();
    assert_eq!(count_event(&f.vault, "version.renamed", same.op_id.0), 0);
    assert_eq!(f.list().versions[0].label.as_deref(), Some("Nơi khác"));

    let other = doc(&f.editor, f.target.context_id);
    let error = ver_rename(&f.vault, rename_req(other, v1, None, Some("Tên")), 8).unwrap_err();
    assert_eq!(error.code, "notfound.object");
}

// Ca 1, Bất biến 2, 3: v3 tạo nhầm biến mất, về v2, và số 3 không cấp lại.
#[test]
fn undo_hides_the_version_and_never_reuses_its_number() {
    let f = Fixture::new();
    write_text(&f.editor, f.target, "Chữ của v1");
    f.create(5);
    let v2_tip = write_text(&f.editor, f.target, "Chữ của v2");
    let before = f.list();
    let (_, v3) = f.create(6);
    let req = undo_req(f.target, v3.version_id, v2_tip);
    let res = ver_create_undo(&f.editor, req, 7).unwrap();
    assert_eq!(res.working_revision_id, v2_tip);
    assert_eq!(res.working_version_id, before.versions[1].version_id);
    let list = f.list();
    assert_eq!(list.next_version_no, Some(4));
    assert_eq!(
        VerListRes {
            next_version_no: before.next_version_no,
            ..list
        },
        before
    );
    assert_eq!(count_event(&f.vault, "version.removed", req.op_id.0), 1);
    let pins: i64 = f
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM doc_pins WHERE reason_ref = ?1",
                [v3.version_id.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(pins, 0);
    assert_eq!(f.create(8).1.version_no, 4);
}

// Nghiệm thu P-F77 ca 9: điểm Viết tiếp đang ở v3 về đầu của v2, ở cả hai phạm vi.
#[test]
fn undo_moves_the_resume_points_back() {
    let f = Fixture::new();
    write_text(&f.editor, f.target, "Chữ của v1");
    f.create(5);
    let v2_tip = write_text(&f.editor, f.target, "Chữ của v2");
    let v2 = opened(&f.editor, f.target).version_id;
    let (_, v3) = f.create(6);
    let point = ResumePoint {
        target: f.target,
        version_id: v3.version_id,
        revision_id: opened(&f.editor, f.target).revision_id,
        caret: None,
        scroll_ratio: None,
    };
    let scopes = [ResumeScope::Doc(f.target), ResumeScope::Space];
    for scope in scopes {
        f.editor
            .ed_resume_set(EdResumeSetReq {
                op_id: OpId::new(),
                workspace_key: "main".into(),
                scope,
                point: point.clone(),
            })
            .unwrap();
    }
    f.undo(v3.version_id, v2_tip).unwrap();
    for scope in scopes {
        let read = f.editor.ed_resume_get(EdResumeGetReq {
            workspace_key: "main".into(),
            scope,
        });
        let point = read.unwrap().point.unwrap();
        assert_eq!((point.version_id, point.revision_id), (v2, v2_tip));
    }
}

// Ca 1b: v3 tạo từ mốc cũ của v1, hoàn tác về đầu của v2 chứ không về nguồn.
#[test]
fn undo_returns_to_the_previous_working_version_not_the_source() {
    let f = Fixture::new();
    let v1_old = write_text(&f.editor, f.target, "Mốc cũ của v1");
    write_text(&f.editor, f.target, "Đầu của v1");
    f.create(5);
    let v2_tip = write_text(&f.editor, f.target, "Đầu của v2");
    let req = VerCreateReq {
        source_revision_id: Some(v1_old),
        ..create_req(&f.editor, f.target)
    };
    let v3 = ver_create(&f.vault, req, 6).unwrap();
    // Mốc cũ không phải đầu của phiên bản nào, đầu của chính v3 cũng không dùng để trở về được.
    for wrong in [v1_old, v3.revision_id, Uuid::new_v4()] {
        assert_eq!(
            f.undo(v3.version_id, wrong).unwrap_err().code,
            "conflict.stale"
        );
    }
    assert_eq!(f.list().working_revision_id, v3.revision_id);
    let res = f.undo(v3.version_id, v2_tip).unwrap();
    assert_eq!(res.working_revision_id, v2_tip);
}

// Ca 4: chữ đã ghi, bản chính, và v1 không hoàn tác được.
#[test]
fn undo_refuses_versions_with_content_or_main_role() {
    let f = Fixture::new();
    let v1_tip = write_text(&f.editor, f.target, "Chữ của v1");
    let v1 = f.list().versions[0].version_id;
    let error = f.undo(v1, v1_tip).unwrap_err();
    assert_eq!(
        field_of(&error),
        ("conflict.state", "version_id", "has_content")
    );

    let (_, main) = f.create(5);
    ver_set_main(
        &f.vault,
        main_req(&f.editor, f.target, Some(main.version_id)),
        6,
    )
    .unwrap();
    let error = f.undo(main.version_id, v1_tip).unwrap_err();
    assert_eq!(
        field_of(&error),
        ("conflict.state", "version_id", "main_version")
    );

    let (_, typed) = f.create(7);
    write_text(&f.editor, f.target, "Đã gõ");
    let error = f.undo(typed.version_id, main.revision_id).unwrap_err();
    assert_eq!(
        field_of(&error),
        ("conflict.state", "version_id", "has_content")
    );
    assert_eq!(f.list().versions.len(), 3);
}

// Ca 4: từng loại dòng trỏ tới phiên bản đều chặn, gỡ dòng đó ra thì hoàn tác được.
#[test]
fn undo_refuses_versions_something_else_points_to() {
    let f = Fixture::new();
    let v1_tip = write_text(&f.editor, f.target, "Chữ của v1");
    let (_, v2) = f.create(5);
    let revision = v2.revision_id;
    let doc_id = f.target.doc_id.to_bytes();
    let context_id = f.target.context_id.to_bytes();
    let row = Uuid::new_v4();
    let check = |table: &str| {
        let error = f.undo(v2.version_id, v1_tip).unwrap_err();
        assert_eq!(
            field_of(&error),
            ("conflict.state", "version_id", "referenced")
        );
        assert_eq!(error.detail, Some(format!("Referenced by {table}")));
        assert_eq!(f.list().versions.len(), 2);
    };

    // Lần đăng, lượt rà và bản dịch đều ghim mốc bằng một dòng doc_pins hoặc khóa ngoại.
    f.execute(
        "INSERT INTO doc_pins (revision_id, reason_code, reason_part, reason_ref, pinned_utc_ms)
         VALUES (?1, 'published', 'm09', ?2, 6)",
        params![revision.as_bytes(), row.as_bytes()],
    );
    check("doc_pins");
    f.execute("DELETE FROM doc_pins WHERE reason_code = 'published'", []);

    f.execute(
        "INSERT INTO doc_checkpoints (checkpoint_id, doc_id, revision_id, checkpoint_kind, created_utc_ms)
         VALUES (?1, ?2, ?3, 'session_end', 6)",
        params![row.as_bytes(), doc_id, revision.as_bytes()],
    );
    check("doc_checkpoints");
    f.execute("DELETE FROM doc_checkpoints", []);

    f.execute(
        "INSERT INTO local_rescue_buffers
             (workspace_key, pane_id, doc_id, context_id, base_revision_id, content, saved_utc_ms)
         VALUES ('main', 'main', ?1, ?2, ?3, '{}', 6)",
        params![doc_id, context_id, revision.as_bytes()],
    );
    check("local_rescue_buffers");
    f.execute("DELETE FROM local_rescue_buffers", []);

    // Phiên bản tạo từ v2 rồi bỏ đi thì vẫn còn dòng giữ số, nên v2 giữ nguyên.
    let (_, v3) = f.create(7);
    let error = f.undo(v2.version_id, v1_tip).unwrap_err();
    assert_eq!(error.detail.as_deref(), Some("Referenced by doc_versions"));
    ver_set_main(
        &f.vault,
        main_req(&f.editor, f.target, Some(f.list().versions[0].version_id)),
        8,
    )
    .unwrap();
    assert_eq!(
        f.undo(v3.version_id, v1_tip).unwrap().working_revision_id,
        v1_tip
    );
}

// Ca 4 trên bảng thật: đăng, bản dịch, neo, ghi chú, cảnh, tiến độ, Wiki và ý tưởng đều giữ được phiên bản.
#[test]
fn undo_refuses_versions_module_rows_point_to() {
    let f = Fixture::new();
    let v1_tip = write_text(&f.editor, f.target, "Chữ của v1");
    let (_, v2) = f.create(5);
    // Mỗi dòng chỉ cần đúng cột đang xét, nên tắt kiểm khóa ngoại và CHECK để khỏi dựng cả mô-đun.
    let raw = rusqlite::Connection::open(f.directory.0.join("workspace.sqlite3")).unwrap();
    raw.execute_batch("PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON;")
        .unwrap();
    let (revision, version) = (v2.revision_id, v2.version_id);
    for (table, column, id) in [
        ("pub_record_revisions", "revision_id", revision),
        ("tr_sources", "source_revision_id", revision),
        ("tr_sources", "translated_version_id", version),
        ("tr_reviews", "source_revision_id", revision),
        ("tr_reviews", "translated_revision_id", revision),
        ("anchor_revisions", "revision_id", revision),
        ("chapter_notes", "revision_id", revision),
        ("work_progress", "revision_id", revision),
        ("branch_fork_heads", "revision_id", revision),
        ("wiki_chapter_reviews", "reviewed_revision_id", revision),
        ("wiki_adoptions", "source_revision_id", revision),
        ("route_nodes", "scene_id", version),
        ("tl_scenes", "scene_id", version),
        ("idea_uses", "target_id", version),
        ("asset_uses", "target_id", version),
        ("review_queue", "target_id", version),
        ("relation_evidence", "link_object_id", version),
    ] {
        let mut columns = raw
            .prepare(
                "SELECT name, type FROM pragma_table_xinfo(?1)
                 WHERE hidden = 0 AND name <> ?2 AND (pk > 0 OR \"notnull\")",
            )
            .unwrap();
        let (mut names, mut values) = (vec![column.to_owned()], vec!["?1".to_owned()]);
        for row in columns
            .query_map([table, column], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .unwrap()
        {
            let (name, kind) = row.unwrap();
            names.push(name);
            values.push(
                if kind == "BLOB" {
                    "randomblob(16)"
                } else {
                    "1"
                }
                .to_owned(),
            );
        }
        let insert = format!(
            "INSERT INTO {table} ({}) VALUES ({})",
            names.join(", "),
            values.join(", ")
        );
        raw.execute(&insert, [id.as_bytes()]).unwrap();
        let error = f.undo(version, v1_tip).unwrap_err();
        assert_eq!(error.detail, Some(format!("Referenced by {table}")));
        let delete = format!("DELETE FROM {table} WHERE {column} = ?1");
        assert_eq!(raw.execute(&delete, [id.as_bytes()]).unwrap(), 1);
    }
    f.undo(version, v1_tip).unwrap();
}

// Đã rời v3 thì hoàn tác giữ nơi đang viết và không thu quyền sửa của bản khác.
#[test]
fn undo_after_leaving_keeps_the_current_place_and_grant() {
    let f = Fixture::new();
    write_text(&f.editor, f.target, "Chữ của v1");
    let v1 = f.list().versions[0].version_id;
    let (_, v2) = f.create(5);
    work_on(&f.vault, f.target, v1, 6);
    let tip = write_text(&f.editor, f.target, "Viết tiếp ở v1");
    let token = f.editor.acquire_edit_rights(f.target, PANE).unwrap();
    let res = f.undo(v2.version_id, Uuid::new_v4()).unwrap();
    assert_eq!((res.working_revision_id, res.working_version_id), (tip, v1));
    assert_eq!(f.editor.acquire_edit_rights(f.target, PANE).unwrap(), token);
}

// Ca 6: gửi lại lệnh tạo, đổi tên và hoàn tác trả kết quả cũ, cả khi v3 đã bỏ và đã mở lại kho.
#[test]
fn replays_survive_rename_and_removal() {
    let f = Fixture::new();
    let v1_tip = write_text(&f.editor, f.target, "Chữ của v1");
    let (create, v2) = f.create(5);
    // Đổi tên trong cùng mili giây với lúc tạo vẫn được nhận ra là đã sửa.
    let rename = rename_req(f.target, v2.version_id, None, Some("Tên mới"));
    let renamed = ver_rename(&f.vault, rename.clone(), 5).unwrap();
    assert_eq!(ver_create(&f.vault, create.clone(), 6).unwrap(), v2);

    let undo = undo_req(f.target, v2.version_id, v1_tip);
    let undone = ver_create_undo(&f.editor, undo, 7).unwrap();
    let vault = f.directory.open();
    let editor = Editor::new(f.directory.open());
    assert_eq!(ver_create(&vault, create, 8).unwrap(), v2);
    assert_eq!(ver_rename(&vault, rename, 8).unwrap(), renamed);
    assert_eq!(ver_create_undo(&editor, undo, 8).unwrap(), undone);
    assert_eq!(count_event(&vault, "version.removed", undo.op_id.0), 1);
    let late = rename_req(f.target, v2.version_id, Some("Tên mới"), Some("Khác"));
    assert_eq!(
        ver_rename(&vault, late, 9).unwrap_err().code,
        "notfound.object"
    );

    // Viết tiếp rồi mới gửi lại thì nhận nơi đang viết hiện tại (TL 30/12).
    let tip = write_text(&editor, f.target, "Viết tiếp");
    assert_eq!(
        ver_create_undo(&editor, undo, 10)
            .unwrap()
            .working_revision_id,
        tip
    );
}

// Một lệnh tạo khác tên mà cùng op_id vẫn bị chặn khi phiên bản chưa sửa (hồi quy).
#[test]
fn create_replay_still_rejects_a_different_label() {
    let f = Fixture::new();
    let (create, _) = f.create(5);
    let other = VerCreateReq {
        label: Some("Khác".to_owned()),
        ..create
    };
    assert_eq!(
        ver_create(&f.vault, other, 6).unwrap_err().code,
        "conflict.state"
    );
}

// Hợp đồng: Chương trống tạo v2 rồi hoàn tác vẫn là lịch sử trống.
#[test]
fn undone_version_leaves_an_empty_history_empty() {
    let f = Fixture::new();
    let tip = f.list().working_revision_id;
    let is_empty = || {
        f.vault
            .read(DbFile::Workspace, |conn| {
                has_empty_history(conn, f.target.doc_id)
            })
            .unwrap()
    };
    assert!(is_empty());
    let (_, v2) = f.create(5);
    assert!(!is_empty());
    f.undo(v2.version_id, tip).unwrap();
    assert!(is_empty());
}

// Dọn lịch sử sau khi hoàn tác không làm hỏng lượt gửi lại của lệnh tạo.
#[test]
fn history_cleanup_keeps_the_removed_version_replayable() {
    let f = Fixture::new();
    let v1_tip = write_text(&f.editor, f.target, "Chữ của v1");
    let (create, v2) = f.create(5);
    f.undo(v2.version_id, v1_tip).unwrap();
    prune_history(&f.vault, 400 * 24 * 60 * 60 * 1000).unwrap();
    assert_eq!(ver_create(&f.vault, create, 60).unwrap(), v2);
}

// Số phiên bản hỏi trước khi lưu trữ không tính phiên bản đã hoàn tác, ở cả bản thảo và Chương.
#[test]
fn archive_counts_skip_removed_versions() {
    let f = Fixture::new();
    let story_id = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let context_id = lib_story_get(&f.vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let chapter = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: Some(context_id),
        volume_id: None,
    };
    let chapter = lib_chapter_create(&f.vault, chapter, 2).unwrap();
    let body = DocTarget {
        context_id,
        doc_id: chapter.doc_id,
    };
    for (object_id, target) in [(f.target.doc_id.0, f.target), (chapter.chapter_id.0, body)] {
        let count = || {
            let req = VaultArchivePreviewReq { object_id };
            let res = vault_archive_preview(&f.vault, req, &[]).unwrap();
            serde_json::to_string(&res).unwrap()
        };
        let before = count();
        let tip = history(&f.vault, target).working_revision_id;
        let created = ver_create(&f.vault, create_req(&f.editor, target), 5).unwrap();
        assert_ne!(count(), before);
        let undo = undo_req(target, created.version_id, tip);
        ver_create_undo(&f.editor, undo, 6).unwrap();
        assert_eq!(count(), before);
    }
}
