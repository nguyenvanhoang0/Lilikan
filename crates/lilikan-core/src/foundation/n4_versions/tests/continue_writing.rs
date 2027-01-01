// Nghiệm thu P-A61: mở, dò lại neo và lưu đúng tip.
use super::*;
use crate::foundation::n3_editor::{
    EdDocOpenReq, EdDocSaveReq, EdResumeGetReq, EdResumeSetReq, ResumePoint, ResumeScope, SaveKind,
};
use serde_json::{Value, json};

const KEY: &str = "main";
fn remember(editor: &Editor, scope: ResumeScope, point: &ResumePoint) -> Result<(), AppError> {
    editor
        .ed_resume_set(EdResumeSetReq {
            op_id: OpId::new(),
            workspace_key: KEY.into(),
            scope,
            point: point.clone(),
        })
        .map(|_| ())
}

fn get(
    editor: &Editor,
    target: DocTarget,
    space: bool,
) -> crate::foundation::n3_editor::EdResumeGetRes {
    editor
        .ed_resume_get(EdResumeGetReq {
            workspace_key: KEY.into(),
            scope: if space {
                ResumeScope::Space
            } else {
                ResumeScope::Doc(target)
            },
        })
        .unwrap()
}

fn open(
    editor: &Editor,
    target: DocTarget,
    resume: bool,
) -> crate::foundation::n3_editor::EdDocOpenRes {
    let req = EdDocOpenReq {
        continue_writing: resume,
        target,
        pane_id: PANE.into(),
        workspace_key: Some(KEY.into()),
        is_main_pane: true,
    };
    editor.ed_doc_open(req).unwrap()
}

struct Fixture {
    dir: TestDirectory,
    target: DocTarget,
    main: ResumePoint,
    point: ResumePoint,
    body: Value,
}

impl Fixture {
    fn new(auto: bool) -> Self {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let editor = Editor::new(dir.open());
        let target = doc(&editor, context(&vault));
        let mut body = opened(&editor, target).content;
        let mut block = body["content"][0].clone();
        body["content"] = Value::Array(
            (1..=5)
                .map(|i| {
                    block["attrs"]["id"] = json!(Uuid::new_v4());
                    block["content"] = json!([{"type":"text","text":format!("line {i}")}]);
                    block.clone()
                })
                .collect(),
        );
        let main_revision = save_content(&editor, target, body.clone(), SaveKind::Auto);
        let id = opened(&editor, target).version_id;
        if !auto {
            ver_set_main(&vault, main_req(&editor, target, Some(id)), 2).unwrap();
        }
        let main = ResumePoint {
            target,
            version_id: id,
            revision_id: main_revision,
            caret: None,
            scroll_ratio: None,
        };
        let copy = ver_create(&vault, create_req(&editor, target), 3).unwrap();
        let rev = if auto {
            copy.revision_id
        } else {
            body["content"][3]["content"][0]["text"] = json!("new text");
            save_content(&editor, target, body.clone(), SaveKind::Auto)
        };
        let point = ResumePoint {
            version_id: copy.version_id,
            revision_id: rev,
            caret: Some(json!({"paragraph_id":body["content"][3]["attrs"]["id"],"offset":2})),
            ..main.clone()
        };
        remember(&editor, ResumeScope::Space, &point).unwrap();
        Self {
            dir,
            target,
            main,
            point,
            body,
        }
    }

    fn head_to_main(&self) {
        self.dir
            .open()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE doc_heads SET working_revision_id=?1 WHERE doc_id=?2",
                    params![
                        self.main.revision_id.as_bytes(),
                        self.target.doc_id.to_bytes()
                    ],
                )?;
                Ok(())
            })
            .unwrap()
    }

    fn stored_space_revision(&self) -> Uuid {
        self.dir
            .open()
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT revision_id FROM local_resume_points WHERE resume_kind = 'space'",
                    [],
                    |row| super::storage::uuid_at(row, 0),
                )?)
            })
            .unwrap()
    }

    fn check(&self, editor: &Editor, expected: &ResumePoint, fallback: Option<&str>) {
        let opened = open(editor, self.target, true);
        for space in [true, false] {
            let got = get(editor, self.target, space);
            assert_eq!(got.point.as_ref(), Some(expected));
            assert_eq!(json!(got)["fallback"], json!(fallback));
            assert_eq!(got.resume_relocated, opened.resume_relocated);
        }
        assert_eq!(opened.resume.as_ref(), Some(expected));
        assert_eq!(opened.revision_id, expected.revision_id);
        assert_eq!(opened.version_id, expected.version_id);
        assert_eq!(json!(opened)["fallback"], json!(fallback));
    }

    fn save(&self, editor: &Editor, op_id: OpId, rev: Uuid, end: bool) -> Result<Uuid, AppError> {
        let mut content = self.body.clone();
        if !end {
            content["content"][0]["content"][0]["text"] = json!("changed");
        }
        editor
            .ed_doc_save(EdDocSaveReq {
                op_id,
                target: self.target,
                pane_id: PANE.into(),
                edit_token: editor.acquire_edit_rights(self.target, PANE).unwrap(),
                expected_rev: rev,
                save_kind: if end {
                    SaveKind::SessionEnd
                } else {
                    SaveKind::Auto
                },
                content,
            })
            .map(|s| s.revision_id)
    }
}

#[test]
fn reopen_manual_and_retry() {
    let case = Fixture::new(false);
    case.head_to_main();
    let editor = Editor::new(case.dir.open());
    case.check(&editor, &case.point, None);
    assert_eq!(open(&editor, case.target, true).content, case.body);
    let op = OpId::new();
    let saved = case
        .save(&editor, op, case.point.revision_id, false)
        .unwrap();
    assert_eq!(
        case.save(&editor, op, case.point.revision_id, false)
            .unwrap(),
        saved
    );
    assert_eq!(
        opened(&editor, case.target).version_id,
        case.point.version_id
    );
    assert_eq!(
        history(&case.dir.open(), case.target).main_version_id,
        case.main.version_id
    );
}

#[test]
fn non_working_tip_session_end() {
    let case = Fixture::new(false);
    case.head_to_main();
    let editor = Editor::new(case.dir.open());
    case.save(&editor, OpId::new(), case.point.revision_id, true)
        .unwrap();
    assert_eq!(
        opened(&editor, case.target).revision_id,
        case.main.revision_id
    );
    assert_eq!(
        history(&case.dir.open(), case.target).main_version_id,
        case.main.version_id
    );
    case.save(&editor, OpId::new(), case.point.revision_id, false)
        .unwrap();
}

#[test]
fn space_beats_doc() {
    let case = Fixture::new(false);
    let editor = Editor::new(case.dir.open());
    assert_eq!(
        open(&editor, case.target, false).version_id,
        case.main.version_id
    );
    remember(&editor, ResumeScope::Doc(case.target), &case.main).unwrap();
    case.check(&editor, &case.point, None);
}

#[test]
fn automatic_copy() {
    let case = Fixture::new(true);
    let editor = Editor::new(case.dir.open());
    for _ in 0..2 {
        case.check(&editor, &case.point, None);
    }
    assert_eq!(
        history(&case.dir.open(), case.target).main_version_id,
        case.main.version_id
    );
    case.save(&editor, OpId::new(), case.point.revision_id, false)
        .unwrap();
    assert_eq!(
        history(&case.dir.open(), case.target).main_version_id,
        case.point.version_id
    );
}

fn moved(remove: usize, purge: bool) {
    let case = Fixture::new(false);
    let editor = Editor::new(case.dir.open());
    let mut body = case.body.clone();
    body["content"][4]["content"][0]["text"] = json!("last");
    if remove > 0 {
        body["content"].as_array_mut().unwrap().drain(4 - remove..4);
    }
    let tip = save_content(&editor, case.target, body, SaveKind::Auto);
    if purge {
        case.dir
            .open()
            .write(DbFile::Workspace, |tx| {
                assert_eq!(
                    tx.execute(
                        "DELETE FROM doc_revisions WHERE revision_id=?1",
                        [case.point.revision_id.as_bytes()]
                    )?,
                    1
                );
                Ok(())
            })
            .unwrap();
        assert!(remember(&editor, ResumeScope::Space, &case.point).is_err());
    }
    let (caret, why) = if remove == 0 {
        (case.point.caret.clone(), None)
    } else if purge {
        (None, Some("document_start"))
    } else {
        let index = if remove == 1 { 2 } else { 4 };
        (
            Some(json!({"paragraph_id":case.body["content"][index]["attrs"]["id"],"offset":0})),
            Some("nearest_paragraph"),
        )
    };
    let expected = ResumePoint {
        revision_id: tip,
        caret,
        ..case.point.clone()
    };
    if !purge {
        // Mở thường cũng phải dò hàng xóm trên bản chính.
        let main = opened(&editor, case.target).version_id;
        ver_set_main(
            &case.dir.open(),
            main_req(&editor, case.target, Some(main)),
            5,
        )
        .unwrap();
        remember(&editor, ResumeScope::Space, &case.point).unwrap();
        assert_eq!(
            open(&editor, case.target, false).resume.as_ref(),
            Some(&expected)
        );
    }
    case.check(&editor, &expected, why);
}

#[test]
fn purged_keeps_id() {
    moved(0, true)
}

#[test]
fn previous() {
    moved(1, false)
}

#[test]
fn next() {
    moved(4, false)
}

#[test]
fn purged_missing() {
    moved(1, true)
}

#[test]
fn archived_version() {
    lost_version(true)
}

#[test]
fn missing_version() {
    lost_version(false)
}

fn lost_version(archived: bool) {
    let case = Fixture::new(false);
    case.head_to_main();
    let editor = Editor::new(case.dir.open());
    case.dir
        .open()
        .write(DbFile::Workspace, |tx| {
            use crate::foundation::n1_vault::archive::{ArchiveOperation, archive};
            if archived {
                return archive(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: case.point.version_id,
                        reason: None,
                        now: 4,
                    },
                    &[],
                );
            }
            let sql = "DELETE FROM doc_version_tips WHERE version_id=?1";
            assert_eq!(tx.execute(sql, [case.point.version_id.as_bytes()])?, 1);
            Ok(())
        })
        .unwrap();
    assert!(remember(&editor, ResumeScope::Space, &case.point).is_err());
    assert_eq!(
        case.save(&editor, OpId::new(), case.point.revision_id, false)
            .unwrap_err()
            .code,
        "conflict.stale"
    );
    let got = get(&editor, case.target, true);
    assert_eq!(
        got.reason
            .as_ref()
            .map(|main_revision| main_revision.code.as_str()),
        Some(if archived {
            "notfound.archived"
        } else {
            "notfound.object"
        })
    );
    case.check(&editor, &case.main, Some("main_version"));
    // P-F20 ca 10: trang Lưu trữ chưa có hàng cho phiên bản.
    assert_eq!(got.lost_archive_item, None);
    for result in [json!(got), json!(open(&editor, case.target, true))] {
        assert_eq!(result["lost_version_id"], json!(case.point.version_id));
    }
}

// Hồi quy, xanh trên mã cũ (2, 7, 11). Ca 8 và 10 ở bộ thử điểm và đổi bản chính.
#[test]
fn ordinary_missing_and_concurrent_save() {
    let case = Fixture::new(false);
    let vault = case.dir.open();
    let editor = Editor::new(case.dir.open());
    assert_eq!(
        open(&editor, case.target, false).version_id,
        case.main.version_id
    );
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("DELETE FROM local_resume_points", [])?;
            Ok(())
        })
        .unwrap();
    let result = get(&editor, case.target, false);
    assert_eq!(result.point, Some(case.main.clone()));
    assert!(result.reason.is_none());
    let before = opened(&editor, case.target);
    let other = Editor::new(case.dir.open());
    let mut changed = before.content;
    changed["content"][0]["content"][0]["text"] = json!("other");
    other
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target: case.target,
            pane_id: "other".into(),
            edit_token: other.acquire_edit_rights(case.target, "other").unwrap(),
            expected_rev: before.revision_id,
            save_kind: SaveKind::Auto,
            content: changed,
        })
        .unwrap();
    assert_eq!(
        case.save(&editor, OpId::new(), before.revision_id, false)
            .unwrap_err()
            .code,
        "conflict.stale"
    );
    let branch = super::resume::inherited_branch(
        &vault,
        case.target,
        case.main.version_id,
        opened(&editor, case.target).revision_id,
    );
    let branch_editor = Editor::new(case.dir.open());
    let foreign = write_text(&branch_editor, branch, "branch");
    assert_eq!(
        case.save(&editor, OpId::new(), foreign, false)
            .unwrap_err()
            .code,
        "conflict.stale"
    );
}

// P-A61: kiểm cờ ở biên IPC, kể cả ứng dụng cũ chưa gửi cờ.
#[test]
fn continue_requires_workspace() {
    let case = Fixture::new(false);
    let editor = Editor::new(case.dir.open());
    let mut input = json!(case.target);
    input["pane_id"] = json!(PANE);
    let ordinary = editor
        .ed_doc_open(serde_json::from_value(input.clone()).unwrap())
        .unwrap();
    assert_eq!(ordinary.revision_id, case.point.revision_id);
    input["continue_writing"] = json!(true);
    let error = editor
        .ed_doc_open(serde_json::from_value(input).unwrap())
        .unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, "workspace_key");
}

// P-A61: lý do mất Doc cũ và phiên bản mất của Doc dự phòng là hai thông tin riêng.
#[test]
fn main_pane_keeps_both_failures() {
    use crate::foundation::n1_vault::archive::{ArchiveOperation, archive};
    let case = Fixture::new(false);
    case.head_to_main();
    let editor = Editor::new(case.dir.open());
    let lost = doc(&editor, case.target.context_id);
    let tip = opened(&editor, lost);
    remember(&editor, ResumeScope::Doc(case.target), &case.point).unwrap();
    remember(
        &editor,
        ResumeScope::Space,
        &ResumePoint {
            target: lost,
            version_id: tip.version_id,
            revision_id: tip.revision_id,
            caret: None,
            scroll_ratio: None,
        },
    )
    .unwrap();
    open(&editor, case.target, false);
    case.dir
        .open()
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: lost.doc_id.0,
                    reason: None,
                    now: 6,
                },
                &[],
            )?;
            tx.execute(
                "DELETE FROM doc_version_tips WHERE version_id=?1",
                [case.point.version_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let got = get(&editor, case.target, true);
    assert_eq!(got.point.as_ref(), Some(&case.main));
    assert_eq!(got.reason.as_ref().unwrap().code, "notfound.archived");
    assert_eq!(json!(got)["point_source"], "main_pane");
    assert_eq!(json!(got)["lost_version_id"], json!(case.point.version_id));
    assert_eq!(json!(got)["fallback"], "main_version");
    assert_eq!(got.lost_archive_item, None);
    assert_eq!(open(&editor, case.target, true).resume, got.point);
}

/// Làm hỏng nội dung của một mốc: đọc được dòng blob nhưng hash không khớp.
fn damage(dir: &TestDirectory, revision_id: Uuid) {
    dir.open()
        .write(DbFile::Workspace, |tx| {
            let changed = tx.execute(
                "UPDATE content_blobs SET payload = zeroblob(stored_bytes)
     WHERE content_key = (SELECT content_key FROM doc_revisions WHERE revision_id = ?1)",
                [revision_id.as_bytes()],
            )?;
            assert_eq!(changed, 1);
            Ok(())
        })
        .unwrap();
}

type Damage = fn(&TestDirectory, Uuid);

/// Hai kiểu hỏng để lại giao dịch khác nhau: hash không khớp thì giao dịch còn dùng được; trang hỏng cấu trúc thì
/// SQLite không cho commit nữa. Mọi `Vault` phải đóng trước.
const DAMAGES: [(Damage, &str); 2] = [
    (damage, "db.integrity"),
    (TestDirectory::zero_page_of, "io.unreadable"),
];

/// Lưu một tip mới không còn đoạn thứ tư, là đoạn chứa con trỏ của điểm đã lưu.
fn drop_caret_paragraph(case: &Fixture, editor: &Editor, target: DocTarget) -> ResumePoint {
    let mut body = case.body.clone();
    body["content"].as_array_mut().unwrap().remove(3);
    ResumePoint {
        target,
        revision_id: save_content(editor, target, body, SaveKind::Auto),
        caret: None,
        ..case.point.clone()
    }
}

fn revision_exists(dir: &TestDirectory, revision_id: Uuid) -> bool {
    dir.open()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM doc_revisions JOIN content_blobs USING (content_key)
                 WHERE revision_id = ?1)",
                [revision_id.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-G40 ca 1, 1b, bất biến 3 (P-A61: hỏng blob của mốc dùng dò hàng xóm khác với dọn mốc đó).
#[test]
fn damaged_history_is_not_purged() {
    let case = Fixture::new(false);
    let editor = Editor::new(case.dir.open());
    let start = drop_caret_paragraph(&case, &editor, case.target);
    damage(&case.dir, case.point.revision_id);

    let got = get(&editor, case.target, true);
    assert_eq!(got.point.as_ref(), Some(&start));
    assert_eq!(json!(got)["fallback"], "document_start");
    assert_eq!(json!(got)["point_source"], "saved_point");
    assert!(got.resume_relocated);
    assert_eq!(got.reason, None);
    let opened = open(&editor, case.target, true);
    assert_eq!(opened.revision_id, start.revision_id);
    assert_eq!(opened.resume.as_ref(), Some(&start));
    assert_eq!(json!(opened)["fallback"], "document_start");
    assert!(revision_exists(&case.dir, case.point.revision_id));
    assert_eq!(case.stored_space_revision(), case.point.revision_id);
}

// Nghiệm thu P-G40 ca 1b: mở từ trang Truyện (không phải Viết tiếp) đọc bản chính nhưng dùng cùng phép dò.
#[test]
fn damaged_history_opens_from_the_story_page() {
    for (damage, code) in DAMAGES {
        let case = Fixture::new(true);
        let editor = Editor::new(case.dir.open());
        remember(&editor, ResumeScope::Doc(case.target), &case.point).unwrap();
        let start = drop_caret_paragraph(&case, &editor, case.target);
        drop(editor);
        damage(&case.dir, case.point.revision_id);

        let editor = Editor::new(case.dir.open());
        let opened = open(&editor, case.target, false);
        assert_eq!(opened.revision_id, start.revision_id);
        assert_eq!(opened.resume, Some(start));
        assert_eq!(json!(opened)["fallback"], "document_start");
        assert_eq!(editor.take_damaged_history(), [code]);
    }
}

// Nghiệm thu P-G40 ca 2: mốc hỏng nằm trên đường kế thừa của nhánh.
#[test]
fn damaged_inherited_history_opens_at_the_start() {
    for (damage, code) in DAMAGES {
        let case = Fixture::new(false);
        let branch = super::resume::inherited_branch(
            &case.dir.open(),
            case.target,
            case.main.version_id,
            case.point.revision_id,
        );
        let editor = Editor::new(case.dir.open());
        let point = ResumePoint {
            target: branch,
            ..case.point.clone()
        };
        remember(&editor, ResumeScope::Space, &point).unwrap();
        let start = drop_caret_paragraph(&case, &editor, branch);
        drop(editor);
        damage(&case.dir, case.point.revision_id);

        let editor = Editor::new(case.dir.open());
        let got = get(&editor, branch, true);
        assert_eq!(got.point.as_ref(), Some(&start));
        assert_eq!(json!(got)["fallback"], "document_start");
        assert_eq!(open(&editor, branch, true).resume, Some(start));
        assert_eq!(editor.take_damaged_history(), [code]);
        assert!(revision_exists(&case.dir, case.point.revision_id));
    }
}

// Nghiệm thu P-G40 ca 7: kho chỉ đọc cũng mở được ở đầu bài.
#[test]
fn damaged_history_opens_in_a_read_only_vault() {
    for (damage, code) in DAMAGES {
        let case = Fixture::new(false);
        let start = drop_caret_paragraph(&case, &Editor::new(case.dir.open()), case.target);
        damage(&case.dir, case.point.revision_id);

        let editor = Editor::new(case.dir.open_read_only());
        assert_eq!(get(&editor, case.target, true).point.as_ref(), Some(&start));
        assert_eq!(open(&editor, case.target, true).resume, Some(start));
        assert_eq!(editor.take_damaged_history(), [code]);
    }
}

// Nghiệm thu P-G40 ca 1: một trang giữa của mốc cũ hỏng cấu trúc (Chương dài). SQLite giữ giao dịch mở nhưng từ
// chối mọi lượt ghi và commit sau đó, nên phải bỏ giao dịch rồi mở lại.
#[test]
fn a_malformed_page_in_history_still_opens() {
    let case = Fixture::new(false);
    let start = drop_caret_paragraph(&case, &Editor::new(case.dir.open()), case.target);
    case.dir.zero_page_of(case.point.revision_id);

    let editor = Editor::new(case.dir.open());
    let got = get(&editor, case.target, true);
    assert_eq!(got.point.as_ref(), Some(&start));
    assert_eq!(json!(got)["fallback"], "document_start");
    let opened = open(&editor, case.target, true);
    assert_eq!(opened.revision_id, start.revision_id);
    assert_eq!(opened.resume.as_ref(), Some(&start));
    assert_eq!(editor.take_damaged_history(), ["io.unreadable"]);
    assert_eq!(case.stored_space_revision(), case.point.revision_id);
    // Lượt bị bỏ không để lại dấu: lịch sử mở có đúng một lượt, và lưu tiếp được.
    let recent = get(&editor, case.target, true).recent;
    assert_eq!((recent.len(), recent[0].open_count), (1, 1));
    save_content(&editor, case.target, case.body.clone(), SaveKind::Auto);
}

// Nghiệm thu P-G40 ca 1: chỗ hỏng trên ổ làm SQLite trả lỗi đọc và tự lùi cả giao dịch đang mở. Lượt mở vẫn
// phải xong, kể cả khi mở ở khung chính (có ghi lịch sử mở).
#[test]
fn a_disk_read_error_in_history_still_opens() {
    let case = Fixture::new(false);
    let vault = case.dir.open();
    let editor = Editor::new(case.dir.open());
    let start = drop_caret_paragraph(&case, &editor, case.target);
    case.dir.break_page_of(case.point.revision_id);
    let failure = vault
        .read(DbFile::Workspace, |conn| {
            let bytes: Vec<u8> = conn.query_row(
                "SELECT payload FROM content_blobs JOIN doc_revisions USING (content_key)
                 WHERE revision_id = ?1",
                [case.point.revision_id.as_bytes()],
                |row| row.get(0),
            )?;
            Ok(bytes.len())
        })
        .unwrap_err();
    assert_eq!(failure.code, "db.integrity");
    assert!(failure.detail.unwrap().contains("disk I/O error"));

    assert_eq!(get(&editor, case.target, true).point.as_ref(), Some(&start));
    let opened = open(&editor, case.target, true);
    assert_eq!(opened.resume.as_ref(), Some(&start));
    assert_eq!(editor.take_damaged_history(), ["db.integrity"]);
    // Lịch sử mở vẫn được ghi đúng một lượt, và lưu tiếp được.
    let recent = get(&editor, case.target, true).recent;
    assert_eq!((recent.len(), recent[0].open_count), (1, 1));
    save_content(&editor, case.target, case.body.clone(), SaveKind::Auto);
}

// Nghiệm thu P-G40 ca 8: gọi nhiều lần vẫn chỉ một mã cho mỗi mốc trong một lần mở kho.
#[test]
fn each_damaged_revision_is_handed_over_once() {
    let case = Fixture::new(false);
    let editor = Editor::new(case.dir.open());
    assert!(open(&editor, case.target, true).fallback.is_none());
    assert!(editor.take_damaged_history().is_empty());
    drop_caret_paragraph(&case, &editor, case.target);
    damage(&case.dir, case.point.revision_id);

    get(&editor, case.target, true);
    get(&editor, case.target, false);
    open(&editor, case.target, true);
    assert_eq!(editor.take_damaged_history(), ["db.integrity"]);
    get(&editor, case.target, true);
    assert!(editor.take_damaged_history().is_empty());

    let reopened = Editor::new(case.dir.open());
    get(&reopened, case.target, true);
    assert_eq!(reopened.take_damaged_history(), ["db.integrity"]);
}

// Nghiệm thu P-G40 ca 3, bất biến 2: hồi quy, xanh trên mã cũ. Bản đang viết hỏng thì vẫn báo lỗi.
#[test]
fn a_damaged_working_revision_is_still_an_error() {
    for (damage, code) in DAMAGES {
        let case = Fixture::new(false);
        damage(&case.dir, case.point.revision_id);
        let editor = Editor::new(case.dir.open());
        let error = editor
            .ed_resume_get(EdResumeGetReq {
                workspace_key: KEY.into(),
                scope: ResumeScope::Space,
            })
            .unwrap_err();
        assert_eq!(error.code, code);
        assert!(editor.take_damaged_history().is_empty());
        assert_eq!(case.stored_space_revision(), case.point.revision_id);
    }
}

// P-A61 R1: chỉ mốc kế thừa trên đường từ tip của nhánh mới cho thứ tự cũ.
mod inherited {
    use super::*;
    use crate::foundation::n3_editor::ResumeFallback;

    enum History {
        Parent,
        Purged,
        Sibling,
    }

    fn probe(history: History, only_last: bool) {
        let case = Fixture::new(false);
        let vault = case.dir.open();
        let fork = || {
            super::super::resume::inherited_branch(
                &vault,
                case.target,
                case.main.version_id,
                case.point.revision_id,
            )
        };
        let target = fork();
        let editor = Editor::new(case.dir.open());
        let point = ResumePoint {
            target,
            ..case.point.clone()
        };
        remember(&editor, ResumeScope::Space, &point).unwrap();
        assert_eq!(open(&editor, target, true).resume.as_ref(), Some(&point));

        let mut body = case.body.clone();
        let start = if only_last { 0 } else { 3 };
        body["content"].as_array_mut().unwrap().drain(start..4);
        let tip = save_content(&editor, target, body, SaveKind::Auto);
        let (caret, fallback) = match history {
            History::Parent => {
                let index = if only_last { 4 } else { 2 };
                (
                    Some(
                        json!({"paragraph_id":case.body["content"][index]["attrs"]["id"],"offset":0}),
                    ),
                    ResumeFallback::NearestParagraph,
                )
            }
            History::Purged => {
                write_text(
                    &Editor::new(case.dir.open()),
                    case.target,
                    "parent advanced",
                );
                vault
                    .write(DbFile::Workspace, |tx| {
                        assert_eq!(
                            tx.execute(
                                "DELETE FROM doc_revisions WHERE revision_id=?1",
                                [point.revision_id.as_bytes()]
                            )?,
                            1
                        );
                        Ok(())
                    })
                    .unwrap();
                (None, ResumeFallback::DocumentStart)
            }
            History::Sibling => {
                let sibling = fork();
                let foreign = write_text(&Editor::new(case.dir.open()), sibling, "sibling");
                let invalid = ResumePoint {
                    revision_id: foreign,
                    ..point.clone()
                };
                assert!(remember(&editor, ResumeScope::Space, &invalid).is_err());
                // Mô phỏng dòng cục bộ lệch nguồn. Đoạn 3 vẫn còn trong mốc ngoại lai.
                vault
                    .write(DbFile::Workspace, |tx| {
                        let changed = tx.execute(
                            "UPDATE local_resume_points SET revision_id = ?1
                         WHERE workspace_key = ?2 AND resume_kind = 'space'",
                            params![foreign.as_bytes(), KEY],
                        )?;
                        assert_eq!(changed, 1);
                        Ok(())
                    })
                    .unwrap();
                (None, ResumeFallback::DocumentStart)
            }
        };
        let got = get(&editor, target, true);
        let opened = open(&editor, target, true);
        let expected = ResumePoint {
            revision_id: tip,
            caret,
            ..point.clone()
        };
        assert_eq!(opened.revision_id, tip);
        assert_eq!(opened.version_id, point.version_id);
        assert_eq!(opened.resume, got.point);
        assert_eq!(opened.fallback, got.fallback);
        assert!(opened.resume_relocated && got.resume_relocated);
        assert_eq!(got.fallback, Some(fallback));
        assert_eq!(got.point, Some(expected));
        assert!(
            vault
                .read(DbFile::Workspace, |conn| find_visible_revision(
                    conn,
                    target.context_id,
                    target.doc_id,
                    point.revision_id
                ))
                .unwrap()
                .is_none()
        );
        assert!(remember(&editor, ResumeScope::Space, &point).is_err());
    }

    #[test]
    fn inherited_neighbor_probe() {
        probe(History::Parent, false)
    }
    #[test]
    fn inherited_only_next() {
        probe(History::Parent, true)
    }
    #[test]
    fn inherited_purged() {
        probe(History::Purged, false)
    }
    #[test]
    fn inherited_sibling() {
        probe(History::Sibling, false)
    }
}
