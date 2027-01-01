//! Chỗ viết và bản chính là hai việc riêng (P-F46, ca 12, 12b, 13).

use serde_json::json;

use super::*;
use crate::foundation::n3_editor::{
    EdDocOpenReq, EdResumeGetReq, EdResumeSetReq, ResumePoint, ResumeScope,
};

const KEY: &str = "main";

struct Desk {
    directory: TestDirectory,
    vault: Vault,
    editor: Editor,
    target: DocTarget,
    v1: Uuid,
    v1_tip: Uuid,
    v2: Uuid,
    v2_tip: Uuid,
}

impl Desk {
    // Đang viết v2, điểm Viết tiếp của Doc và của không gian đều ở v2.
    fn writing_v2() -> Self {
        let directory = TestDirectory::new();
        let vault = directory.open();
        let editor = Editor::new(directory.open());
        let target = doc(&editor, context(&vault));
        let v1_tip = write_text(&editor, target, "Gió");
        let v1 = opened(&editor, target).version_id;
        let v2 = ver_create(&vault, create_req(&editor, target), 2).unwrap();
        let v2_tip = write_text(&editor, target, "Gió trong v2");
        let desk = Self {
            directory,
            vault,
            editor,
            target,
            v1,
            v1_tip,
            v2: v2.version_id,
            v2_tip,
        };
        for scope in [ResumeScope::Doc(target), ResumeScope::Space] {
            desk.editor
                .ed_resume_set(EdResumeSetReq {
                    op_id: OpId::new(),
                    workspace_key: KEY.into(),
                    scope,
                    point: desk.point(desk.v2, v2_tip),
                })
                .unwrap();
        }
        desk
    }

    fn point(&self, version_id: Uuid, revision_id: Uuid) -> ResumePoint {
        let content = opened(&self.editor, self.target).content;
        ResumePoint {
            target: self.target,
            version_id,
            revision_id,
            caret: Some(json!({
                "paragraph_id": content["content"][0]["attrs"]["id"],
                "offset": 3,
            })),
            scroll_ratio: Some(0.5),
        }
    }

    fn resume(&self, scope: ResumeScope) -> ResumePoint {
        let req = EdResumeGetReq {
            workspace_key: KEY.into(),
            scope,
        };
        self.editor.ed_resume_get(req).unwrap().point.unwrap()
    }

    fn set_main(&self, version: Uuid) {
        let req = main_req(&self.editor, self.target, Some(version));
        ver_set_main(&self.vault, req, 10).unwrap();
    }

    fn list(&self) -> VerListRes {
        history(&self.vault, self.target)
    }

    fn tip(&self, version: Uuid) -> Uuid {
        let list = self.list();
        let found = list.versions.iter().find(|v| v.version_id == version);
        found.unwrap().tip_revision_id
    }
}

// Ca 12: chỗ viết, điểm Viết tiếp ở yên v2; gõ tiếp, đóng app mở lại vẫn v2 và v1 vẫn là bản chính.
#[test]
fn choosing_main_keeps_the_writing_place() {
    let desk = Desk::writing_v2();
    let scopes = [ResumeScope::Doc(desk.target), ResumeScope::Space];
    let before = scopes.map(|scope| desk.resume(scope));
    desk.set_main(desk.v1);

    let list = desk.list();
    assert_eq!((list.main_version_id, list.main_auto), (desk.v1, false));
    assert_eq!(list.working_revision_id, desk.v2_tip);
    assert_eq!(scopes.map(|scope| desk.resume(scope)), before);

    let typed = write_text(&desk.editor, desk.target, "Gió trong v2 thổi mạnh");
    let list = desk.list();
    assert_eq!((list.main_version_id, list.main_auto), (desk.v1, false));
    assert_eq!(desk.tip(desk.v2), typed);
    assert_eq!(desk.tip(desk.v1), desk.v1_tip);

    let editor = Editor::new(desk.directory.open());
    let again = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: true,
            target: desk.target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: Some(KEY.into()),
        })
        .unwrap();
    assert_eq!((again.version_id, again.revision_id), (desk.v2, typed));
}

// Ca 12b: chưa gõ gì mà khôi phục mốc của v2, tạo v3 rồi hoàn tác đều dựa trên v2, không `conflict.stale`.
#[test]
fn restore_create_and_undo_still_work_after_choosing_main() {
    let desk = Desk::writing_v2();
    let first = desk
        .list()
        .revisions
        .iter()
        .find(|r| r.version_id == desk.v2)
        .unwrap()
        .revision_id;
    desk.set_main(desk.v1);

    let restored = ver_restore(
        &desk.editor,
        VerRestoreReq {
            op_id: OpId::new(),
            context_id: desk.target.context_id,
            doc_id: desk.target.doc_id,
            expected_rev: desk.v2_tip,
            source_revision_id: first,
        },
        11,
    )
    .unwrap();
    assert_eq!(restored.version_id, desk.v2);

    let mut create = create_req(&desk.editor, desk.target);
    assert_eq!(create.expected_rev, restored.revision_id);
    create.source_revision_id = None;
    let v3 = ver_create(&desk.vault, create, 12).unwrap();
    let undone = ver_create_undo(
        &desk.editor,
        VerCreateUndoReq {
            op_id: OpId::new(),
            context_id: desk.target.context_id,
            doc_id: desk.target.doc_id,
            version_id: v3.version_id,
            return_revision_id: restored.revision_id,
        },
        13,
    )
    .unwrap();
    assert_eq!(undone.working_version_id, desk.v2);
    assert_eq!(desk.list().main_version_id, desk.v1);
}

// Lượt mất phản hồi rồi gửi lại sau khi đã tự lưu: chỉ so bản chính, chỗ viết ở đâu cũng được.
#[test]
fn a_stale_main_request_is_done_when_the_main_version_already_matches() {
    let desk = Desk::writing_v2();
    let req = main_req(&desk.editor, desk.target, Some(desk.v1));
    let first = ver_set_main(&desk.vault, req, 10).unwrap();
    write_text(&desk.editor, desk.target, "Gió đổi chiều");
    assert_eq!(ver_set_main(&desk.vault, req, 11).unwrap(), first);
    assert_eq!(count_event(&desk.vault, "doc.main_changed", req.op_id.0), 1);

    let other = VerSetMainReq {
        op_id: OpId::new(),
        version_id: Some(desk.v2),
        ..req
    };
    let error = ver_set_main(&desk.vault, other, 12).unwrap_err();
    assert_eq!(error.code, "conflict.stale");
}

fn working_req(desk: &Desk, version_id: Uuid) -> VerSetWorkingReq {
    VerSetWorkingReq {
        op_id: OpId::new(),
        context_id: desk.target.context_id,
        doc_id: desk.target.doc_id,
        expected_rev: desk.list().working_revision_id,
        version_id,
    }
}

// Ca 13: dời chỗ viết và điểm Viết tiếp sang v1, bản chính và chế độ của nó giữ nguyên.
#[test]
fn choosing_the_writing_version_moves_resume_and_keeps_the_main_version() {
    for pinned in [true, false] {
        let desk = Desk::writing_v2();
        if pinned {
            desk.set_main(desk.v2);
        }
        let req = working_req(&desk, desk.v1);
        let res = ver_set_working(&desk.vault, req, 11).unwrap();
        assert_eq!(res.version_id, desk.v1);
        assert_eq!(res.working_revision_id, desk.v1_tip);

        let list = desk.list();
        assert_eq!(list.working_revision_id, desk.v1_tip);
        assert_eq!((list.main_version_id, list.main_auto), (desk.v2, !pinned));
        assert_eq!(desk.tip(desk.v2), desk.v2_tip);
        assert_eq!(count_event(&desk.vault, "doc.main_changed", req.op_id.0), 0);
        for scope in [ResumeScope::Doc(desk.target), ResumeScope::Space] {
            let point = desk.resume(scope);
            assert_eq!(
                (point.version_id, point.revision_id),
                (desk.v1, desk.v1_tip)
            );
        }

        write_text(&desk.editor, desk.target, "Gió về v1");
        let list = desk.list();
        // Bản chính tự động theo chữ mới, bản chính đã ghim thì không.
        assert_eq!(list.main_version_id, if pinned { desk.v2 } else { desk.v1 });
        assert_eq!(desk.tip(desk.v2), desk.v2_tip);
    }
}

// Hợp đồng `ver_set_working`: gửi lại sau khi đã gõ tiếp là xong, chỗ viết ở bản khác thì `conflict.stale`.
#[test]
fn a_stale_working_request_only_succeeds_at_the_requested_version() {
    let desk = Desk::writing_v2();
    let req = working_req(&desk, desk.v1);
    ver_set_working(&desk.vault, req, 11).unwrap();
    let typed = write_text(&desk.editor, desk.target, "Gió về v1");
    let again = ver_set_working(&desk.vault, req, 12).unwrap();
    assert_eq!(again.working_revision_id, typed);

    let other = VerSetWorkingReq {
        version_id: desk.v2,
        ..req
    };
    let error = ver_set_working(&desk.vault, other, 13).unwrap_err();
    assert_eq!(error.code, "conflict.stale");
    let missing = working_req(&desk, Uuid::new_v4());
    let error = ver_set_working(&desk.vault, missing, 14).unwrap_err();
    assert_eq!(error.code, "notfound.object");
    assert_eq!(desk.list().working_revision_id, typed);
}

// Cầu mẫu chạy cùng tệp này ở `app/src/lib/bridge/sample-versions.test.js`: cùng chuỗi lệnh thì cùng danh sách và cùng
// mã lỗi. `next` là số hộp Tạo sẽ ghi, kể cả sau khi đã bỏ một phiên bản.
#[test]
fn version_commands_match_the_cases_shared_with_the_sample() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-ke/version_commands.json"
    )))
    .unwrap();
    let directory = TestDirectory::new();
    let vault = directory.open();
    let editor = Editor::new(directory.open());
    let target = doc(&editor, context(&vault));
    let start = write_text(&editor, target, "Gió");

    for (index, step) in cases["steps"].as_array().unwrap().iter().enumerate() {
        let list = history(&vault, target);
        let id_of = |no: &serde_json::Value| {
            let version = list
                .versions
                .iter()
                .find(|v| Some(v.version_no) == no.as_i64());
            version.map(|v| (v.version_id, v.tip_revision_id))
        };
        let (context_id, doc_id, op_id) = (target.context_id, target.doc_id, OpId::new());
        let expected_rev = match step["rev"].as_str() {
            Some("start") => start,
            _ => list.working_revision_id,
        };
        let chosen = id_of(&step["version"]).map(|(version_id, _)| version_id);
        let sent = match step["run"].as_str().unwrap() {
            "create" => ver_create(
                &vault,
                VerCreateReq {
                    op_id,
                    context_id,
                    doc_id,
                    expected_rev,
                    source_revision_id: None,
                    label: None,
                },
                20,
            )
            .map(drop),
            "undo_create" => ver_create_undo(
                &editor,
                VerCreateUndoReq {
                    op_id,
                    context_id,
                    doc_id,
                    version_id: chosen.unwrap(),
                    return_revision_id: id_of(&step["back"]).unwrap().1,
                },
                20,
            )
            .map(drop),
            "set_main" => ver_set_main(
                &vault,
                VerSetMainReq {
                    op_id,
                    context_id,
                    doc_id,
                    expected_rev,
                    version_id: chosen,
                },
                20,
            )
            .map(drop),
            "set_working" => ver_set_working(
                &vault,
                VerSetWorkingReq {
                    op_id,
                    context_id,
                    doc_id,
                    expected_rev,
                    version_id: chosen.unwrap(),
                },
                20,
            )
            .map(drop),
            other => panic!("unknown step {other}"),
        };
        let error = sent.err().map(|error| error.code.to_string());
        assert_eq!(error.as_deref(), step["error"].as_str(), "step {index}");

        let list = history(&vault, target);
        let no_of = |id: Uuid| {
            let version = list.versions.iter().find(|v| v.version_id == id);
            version.map(|v| v.version_no)
        };
        let working = list
            .revisions
            .iter()
            .find(|r| r.revision_id == list.working_revision_id);
        let numbers: Vec<_> = list.versions.iter().map(|v| v.version_no).collect();
        let actual = json!({
            "versions": numbers,
            "main": no_of(list.main_version_id),
            "main_auto": list.main_auto,
            "working": working.and_then(|r| no_of(r.version_id)),
            "next": list.next_version_no,
        });
        for (key, value) in actual.as_object().unwrap() {
            assert_eq!(value, &step[key], "step {index}: {key}");
        }
    }
}
