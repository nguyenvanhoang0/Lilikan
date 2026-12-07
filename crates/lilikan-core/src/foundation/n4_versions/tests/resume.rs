use serde_json::json;

use super::*;
use crate::foundation::n3_editor::{EdResumeGetReq, EdResumeSetReq, ResumePoint, ResumeScope};

// Nghiệm thu P-A08 · A05-B1: hai phạm vi Viết tiếp đổi cùng bản chính, giữ đích không gian khác Doc.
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
    assert_eq!(history(&vault, target).working_revision_id, tip_v2);
    assert_eq!(ver_set_main(&vault, req, 4).unwrap(), set);
    assert_eq!(count_event(&vault, "doc.main_changed", req.op_id.0), 1);
}

fn inherited_branch(vault: &Vault, target: DocTarget, main: Uuid, working: Uuid) -> DocTarget {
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
