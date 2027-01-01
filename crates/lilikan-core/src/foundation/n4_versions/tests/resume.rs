use serde_json::json;

use super::*;
use crate::foundation::n3_editor::{EdResumeGetReq, EdResumeSetReq, ResumePoint, ResumeScope};

// Nghiệm thu P-A08 · A05-B1: hai phạm vi Viết tiếp đổi cùng chỗ viết, giữ đích không gian khác Doc.
#[test]
fn choosing_main_retargets_doc_and_only_the_matching_space() {
    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let unrelated = doc(&editor, target.context_id);
    let tip_v1 = write_text(&editor, target, "Gió");
    let v1 = opened(&editor, target).version_id;
    let v2 = ver_create(&vault, create_req(&editor, target), 2).unwrap();
    let tip_v2 = write_text(&editor, target, "Gió trong v2");
    let old = opened(&editor, target);
    let paragraph_id = old.content["content"][0]["attrs"]["id"].as_str().unwrap();
    let point = ResumePoint {
        target,
        version_id: v2.version_id,
        revision_id: tip_v2,
        caret: Some(json!({"paragraph_id": paragraph_id, "offset": 8})),
        scroll_ratio: Some(0.8),
    };
    let remember = |key: &str, scope, point| {
        editor
            .ed_resume_set(EdResumeSetReq {
                op_id: OpId::new(),
                workspace_key: key.to_owned(),
                scope,
                point,
            })
            .unwrap();
    };
    let read = |key: &str, scope| {
        editor
            .ed_resume_get(EdResumeGetReq {
                workspace_key: key.to_owned(),
                scope,
            })
            .unwrap()
            .point
            .unwrap()
    };
    remember("matching", ResumeScope::Doc(target), point.clone());
    remember("matching", ResumeScope::Space, point.clone());
    remember("elsewhere", ResumeScope::Doc(target), point);
    let unrelated_tip = opened(&editor, unrelated);
    remember(
        "elsewhere",
        ResumeScope::Space,
        ResumePoint {
            target: unrelated,
            version_id: unrelated_tip.version_id,
            revision_id: unrelated_tip.revision_id,
            caret: None,
            scroll_ratio: None,
        },
    );

    let branch = inherited_branch(&vault, target, v1, tip_v2);
    remember(
        "branch",
        ResumeScope::Space,
        ResumePoint {
            target: branch,
            version_id: v2.version_id,
            revision_id: tip_v2,
            caret: None,
            scroll_ratio: None,
        },
    );

    let req = main_req(&editor, target, Some(v1));
    let set = ver_set_main(&vault, req, 3).unwrap();
    // Đặt bản chính không dời điểm nào (P-F46); chuyển chỗ viết mới dời.
    assert_eq!(read("matching", ResumeScope::Space).revision_id, tip_v2);
    work_on(&vault, target, v1, 3);
    for (key, scope) in [
        ("matching", ResumeScope::Doc(target)),
        ("matching", ResumeScope::Space),
        ("elsewhere", ResumeScope::Doc(target)),
    ] {
        let moved = read(key, scope);
        assert_eq!(moved.target, target);
        assert_eq!(moved.revision_id, tip_v1);
        assert_eq!(moved.version_id, v1);
        assert_eq!(
            moved.caret,
            Some(json!({"paragraph_id": paragraph_id, "offset": 3}))
        );
        assert_eq!(moved.scroll_ratio, None);
    }
    assert_eq!(read("elsewhere", ResumeScope::Space).target, unrelated);
    assert_eq!(read("new", ResumeScope::Doc(target)).revision_id, tip_v1);
    let branch_point = read("branch", ResumeScope::Space);
    assert_eq!(branch_point.target, branch);
    assert_eq!(branch_point.revision_id, tip_v2);
    let branch_open = editor
        .ed_doc_open(crate::foundation::n3_editor::EdDocOpenReq {
            continue_writing: false,
            target: branch_point.target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: Some("branch".into()),
        })
        .unwrap();
    assert_eq!(branch_open.revision_id, tip_v1);
    assert_eq!(branch_open.resume.unwrap().revision_id, tip_v1);
    let continued = editor
        .ed_doc_open(crate::foundation::n3_editor::EdDocOpenReq {
            continue_writing: true,
            target: branch,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: Some("branch".into()),
        })
        .unwrap();
    assert_eq!(continued.resume, Some(branch_point));
    let saved_branch_revision = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT revision_id FROM local_resume_points
                 WHERE workspace_key = 'branch' AND resume_kind = 'space'",
                [],
                |row| super::storage::uuid_at(row, 0),
            )?)
        })
        .unwrap();
    assert_eq!(saved_branch_revision, tip_v2);
    assert_eq!(history(&vault, target).working_revision_id, tip_v1);
    assert_eq!(ver_set_main(&vault, req, 4).unwrap(), set);
    assert_eq!(count_event(&vault, "doc.main_changed", req.op_id.0), 1);
}

pub(super) fn inherited_branch(
    vault: &Vault,
    target: DocTarget,
    main: Uuid,
    working: Uuid,
) -> DocTarget {
    let branch = ContextId(Uuid::new_v4());
    vault.write(DbFile::Workspace, |tx| {
        let parent = target.context_id.to_bytes();
        let id = branch.to_bytes();
        let doc_id = target.doc_id.to_bytes();
        let scope = tx.query_row(
            "SELECT scope_id FROM contexts WHERE context_id = ?1",
            [parent],
            |row| super::storage::uuid_at(row, 0),
        )?;
        super::create_object(tx, branch.0, "context", Some(scope), 1)?;
        tx.execute(
            "INSERT INTO contexts (context_id, scope_id, parent_context_id, context_kind, created_utc_ms)
             VALUES (?1, ?2, ?3, 'branch', 1)",
            params![id, scope.as_bytes(), parent],
        )?;
        tx.execute(
            "INSERT INTO branch_meta (context_id, branch_kind, canon_code, fork_context_id, created_utc_ms)
             VALUES (?1, 'branch', 'hypothetical', ?2, 1)",
            params![id, parent],
        )?;
        tx.execute(
            "INSERT INTO doc_version_tips (context_id, doc_id, version_id, revision_id)
             SELECT ?1, doc_id, version_id, revision_id FROM doc_version_tips
             WHERE context_id = ?2 AND doc_id = ?3",
            params![id, parent, doc_id],
        )?;
        tx.execute(
            "INSERT INTO doc_heads (context_id, doc_id, main_version_id, main_auto, working_revision_id)
             VALUES (?1, ?2, ?3, 0, ?4)",
            params![id, doc_id, main.as_bytes(), working.as_bytes()],
        )?;
        Ok(())
    }).unwrap();
    DocTarget {
        context_id: branch,
        ..target
    }
}

// Hồi quy A08-B1: cả hai phạm vi Viết tiếp mở và lưu trên tip mới chọn.
#[test]
fn review_a08_b1_resume_opens_and_saves_on_the_selected_tip() {
    use crate::foundation::n3_editor::{EdDocOpenReq, EdDocSaveReq, SaveKind};

    for space in [false, true] {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let editor = Editor::new(dir.open());
        let target = doc(&editor, context(&vault));
        let v1 = write_text(&editor, target, "Hải đăng");
        let old_version = opened(&editor, target).version_id;
        let initial_copy = ver_create(&vault, create_req(&editor, target), 2).unwrap();
        let v2 = write_text(&editor, target, "Mưa ngâu");
        let current = opened(&editor, target);
        let paragraph_id = current.content["content"][0]["attrs"]["id"]
            .as_str()
            .unwrap();
        let workspace_key = "resume".to_owned();
        for scope in [ResumeScope::Doc(target), ResumeScope::Space] {
            editor
                .ed_resume_set(EdResumeSetReq {
                    op_id: OpId::new(),
                    workspace_key: workspace_key.clone(),
                    scope,
                    point: ResumePoint {
                        target,
                        version_id: current.version_id,
                        revision_id: v2,
                        caret: Some(json!({"paragraph_id": paragraph_id, "offset": 8})),
                        scroll_ratio: None,
                    },
                })
                .unwrap();
        }

        ver_set_main(&vault, main_req(&editor, target, Some(old_version)), 3).unwrap();
        work_on(&vault, target, old_version, 3);
        let scope = if space {
            ResumeScope::Space
        } else {
            ResumeScope::Doc(target)
        };
        let point = editor
            .ed_resume_get(EdResumeGetReq {
                workspace_key: workspace_key.clone(),
                scope,
            })
            .unwrap()
            .point
            .unwrap();
        assert_eq!(point.revision_id, v1);

        let open = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target: point.target,
                pane_id: PANE.into(),
                is_main_pane: true,
                workspace_key: Some(workspace_key),
            })
            .unwrap();
        assert_eq!(open.revision_id, point.revision_id);
        assert_eq!(open.version_id, old_version);
        assert_eq!(open.resume, Some(point.clone()));
        assert_eq!(open.content["content"][0]["content"][0]["text"], "Hải đăng");

        let mut content = open.content;
        content["content"][0]["content"][0]["text"] = json!("Hải đăng sáng");
        let save = |expected_rev| {
            editor.ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: PANE.into(),
                edit_token: editor.acquire_edit_rights(target, PANE).unwrap(),
                expected_rev,
                save_kind: SaveKind::Auto,
                content: content.clone(),
            })
        };
        assert_eq!(
            save(initial_copy.revision_id).unwrap_err().code,
            "conflict.stale"
        );
        let saved = save(point.revision_id).unwrap();
        let after = opened(&editor, target);
        assert_eq!(after.revision_id, saved.revision_id);
        assert_eq!(after.version_id, old_version);
        assert_eq!(after.content, content);
    }
}

// Hồi quy A08-B5: khi thiếu điểm cục bộ, mở và ghi tiếp dùng bản chính đã chọn.
#[test]
fn review_a08_b5_resume_without_a_local_point_opens_and_saves_the_main_tip() {
    use crate::foundation::n3_editor::{EdDocOpenReq, EdDocSaveReq, SaveKind};

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let main_tip = write_text(&editor, target, "Hải đăng");
    let main = opened(&editor, target).version_id;
    ver_set_main(&vault, main_req(&editor, target, Some(main)), 2).unwrap();
    let copy = ver_create(&vault, create_req(&editor, target), 3).unwrap();
    let copy_tip = write_text(&editor, target, "Mưa ngâu");
    let workspace_key = "main".to_owned();
    let point = editor
        .ed_resume_get(EdResumeGetReq {
            workspace_key: workspace_key.clone(),
            scope: ResumeScope::Doc(target),
        })
        .unwrap()
        .point
        .unwrap();
    assert_eq!(point.revision_id, main_tip);
    assert_eq!(point.version_id, main);
    assert!(point.caret.is_none());

    let open = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: Some(workspace_key),
        })
        .unwrap();
    assert_eq!(open.revision_id, point.revision_id);
    assert_eq!(open.resume, Some(point));
    assert_eq!(open.content["content"][0]["content"][0]["text"], "Hải đăng");
    assert_eq!(history(&vault, target).working_revision_id, copy_tip);

    let mut content = open.content;
    content["content"][0]["content"][0]["text"] = json!("Hải đăng sáng");
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token: editor.acquire_edit_rights(target, PANE).unwrap(),
            expected_rev: open.revision_id,
            save_kind: SaveKind::Auto,
            content: content.clone(),
        })
        .unwrap();
    let after = opened(&editor, target);
    assert_eq!(after.revision_id, saved.revision_id);
    assert_eq!(after.version_id, main);
    assert_eq!(after.content, content);
    assert!(
        history(&vault, target)
            .versions
            .iter()
            .any(|v| v.version_id == copy.version_id && v.tip_revision_id == copy_tip)
    );
}

#[derive(Clone, Copy, Debug)]
enum SavedPoint {
    OlderMain,
    OnTip,
    OtherVersion,
    Missing,
}

// Hồi quy A08-B7 và bảng nghiệm thu vòng 4: P-A61 chọn tip của bản đã lưu nếu còn dùng được.
#[test]
fn review_a08_b7_resume_uses_saved_version_or_main_without_point() {
    for choose_main in [true, false] {
        for saved in [
            SavedPoint::OlderMain,
            SavedPoint::OnTip,
            SavedPoint::OtherVersion,
            SavedPoint::Missing,
        ] {
            check_resume_destination(choose_main, saved);
        }
    }
}

fn check_resume_destination(choose_main: bool, saved: SavedPoint) {
    use crate::foundation::n3_editor::{EdDocOpenReq, EdDocSaveReq, SaveKind};

    let dir = TestDirectory::new();
    let vault = dir.open();
    let editor = Editor::new(dir.open());
    let target = doc(&editor, context(&vault));
    let old_main = write_text_as(&editor, target, "Hải đăng", SaveKind::Auto);
    let original = opened(&editor, target);
    let main = original.version_id;
    let paragraph_id = original.content["content"][0]["attrs"]["id"]
        .as_str()
        .unwrap();
    let caret = json!({"paragraph_id": paragraph_id, "offset": 4});
    let workspace_key = "main";
    let scopes = [ResumeScope::Doc(target), ResumeScope::Space];
    let remember = |version_id, revision_id| {
        for scope in scopes {
            editor
                .ed_resume_set(EdResumeSetReq {
                    op_id: OpId::new(),
                    workspace_key: workspace_key.into(),
                    scope,
                    point: ResumePoint {
                        target,
                        version_id,
                        revision_id,
                        caret: Some(caret.clone()),
                        scroll_ratio: Some(0.5),
                    },
                })
                .unwrap();
        }
    };

    if choose_main {
        ver_set_main(&vault, main_req(&editor, target, Some(main)), 2).unwrap();
    }
    if matches!(saved, SavedPoint::OlderMain) {
        remember(main, old_main);
    }
    let main_tip = write_text_as(&editor, target, "Hải đăng sáng", SaveKind::Auto);
    let copy = ver_create(&vault, create_req(&editor, target), 3).unwrap();
    let copy_tip = if choose_main {
        write_text_as(&editor, target, "Mưa ngâu", SaveKind::Auto)
    } else {
        // Bản sao chưa ghi nội dung nên bản chính tự động vẫn là v1.
        copy.revision_id
    };

    match saved {
        SavedPoint::OlderMain => {}
        SavedPoint::OnTip if choose_main => {
            // A08-B1: chuyển chỗ viết về bản chính khi đang ở phiên bản khác chuyển cả hai điểm.
            remember(copy.version_id, copy_tip);
            work_on(&vault, target, main, 4);
        }
        SavedPoint::OnTip => remember(main, main_tip),
        SavedPoint::OtherVersion => remember(copy.version_id, copy_tip),
        SavedPoint::Missing => {
            // A08-B5: không có điểm, phạm vi không gian lấy Doc ở khung chính.
            vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "INSERT INTO local_panes
                        (workspace_key, pane_id, pane_role, target_kind, target_id, context_id)
                     VALUES (?1, ?2, 'main', 'doc', ?3, ?4)",
                        params![
                            workspace_key,
                            PANE,
                            target.doc_id.to_bytes(),
                            target.context_id.to_bytes()
                        ],
                    )?;
                    Ok(())
                })
                .unwrap();
        }
    }
    let before = history(&vault, target);
    assert_eq!(before.main_version_id, main);
    assert_eq!(before.main_auto, !choose_main);
    let other = matches!(saved, SavedPoint::OtherVersion);
    let expected = ResumePoint {
        target,
        version_id: if other { copy.version_id } else { main },
        revision_id: if other { copy_tip } else { main_tip },
        caret: (!matches!(saved, SavedPoint::Missing)).then_some(caret),
        scroll_ratio: if other || matches!(saved, SavedPoint::OnTip) && !choose_main {
            Some(0.5)
        } else {
            None
        },
    };
    let relocated = matches!(saved, SavedPoint::OlderMain);
    for scope in scopes {
        let result = editor
            .ed_resume_get(EdResumeGetReq {
                workspace_key: workspace_key.into(),
                scope,
            })
            .unwrap();
        assert_eq!(
            result.point.as_ref(),
            Some(&expected),
            "choose_main={choose_main}, saved={saved:?}, scope={scope:?}",
        );
        assert_eq!(result.resume_relocated, relocated);
        assert!(result.reason.is_none());
    }
    let open = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: true,
            target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: Some(workspace_key.into()),
        })
        .unwrap();
    assert_eq!(open.revision_id, expected.revision_id);
    assert_eq!(open.version_id, expected.version_id);
    assert_eq!(open.resume, Some(expected));
    assert_eq!(open.resume_relocated, relocated);
    assert_eq!(
        open.content["content"][0]["content"][0]["text"],
        if other && choose_main {
            "Mưa ngâu"
        } else {
            "Hải đăng sáng"
        }
    );
    assert_eq!(
        history(&vault, target).working_revision_id,
        before.working_revision_id
    );

    let mut content = open.content;
    content["content"][0]["content"][0]["text"] = json!("Hải đăng sáng mãi");
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token: editor.acquire_edit_rights(target, PANE).unwrap(),
            expected_rev: open.revision_id,
            save_kind: SaveKind::Auto,
            content: content.clone(),
        })
        .unwrap();
    let after = opened(&editor, target);
    assert_eq!(after.revision_id, saved.revision_id);
    assert_eq!(after.version_id, open.version_id);
    assert_eq!(after.content, content);
    assert!(
        history(&vault, target)
            .versions
            .iter()
            .any(|v| v.version_id == copy.version_id
                && v.tip_revision_id == if other { saved.revision_id } else { copy_tip })
    );
}
