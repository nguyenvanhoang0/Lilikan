// Nghiệm thu P-A66: xóa, hoàn tác, Lưu trữ và khôi phục Quyển còn bản thảo.

use std::cell::Cell;

use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    TestVault, chapter, chapters, empty_items::rebuild::restore_from_files, story, volume,
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive, restore},
            storage::{DbFile, Vault},
        },
        n2_library::{
            Draft, LibDraftListReq, LibDraftMoveReq, LibDraftToChapterReq, LibStoryGetReq,
            LibVolumeDeleteReq, LifecycleReq, NarrativeChange, NarrativeChangeHook,
            invalidate_volume_undo_placement, lib_draft_list, lib_draft_move, lib_draft_to_chapter,
            lib_story_get, lib_volume_delete, lib_volume_delete_with_narrative_hooks,
            restore_volume, undo_volume_delete,
        },
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, EdResumeGetReq,
            EdResumeSetReq, Editor, ResumePoint, ResumeScope, SaveKind,
        },
    },
};

struct CountNarrativeCalls(Cell<usize>);

impl NarrativeChangeHook for CountNarrativeCalls {
    fn apply(&self, _tx: &Transaction<'_>, _change: &NarrativeChange) -> Result<(), AppError> {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

fn main_context(vault: &Vault, story_id: StoryId) -> ContextId {
    lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id
}

fn library_context(vault: &Vault) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
}

fn branch_context(vault: &Vault, story_id: StoryId, base_context: ContextId) -> ContextId {
    let branch = ContextId::new();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'context', 'n2', ?2, 6, 6)",
                params![branch.to_bytes(), story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO contexts (context_id, scope_id, parent_context_id, context_kind, name, created_utc_ms)
                 VALUES (?1, ?2, ?3, 'branch', 'Branch', 6)",
                params![branch.to_bytes(), story_id.to_bytes(), base_context.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    branch
}

fn create_draft(
    vault: &Vault,
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    title: &str,
) -> DocId {
    Editor::new(vault.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id,
            title: title.into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id
}

fn save_draft_with_resume(
    vault: &Vault,
    context_id: ContextId,
    doc_id: DocId,
    text: &str,
) -> ResumePoint {
    let editor = Editor::new(vault.clone());
    let target = DocTarget { context_id, doc_id };
    let edit_token = editor.acquire_edit_rights(target, "pane-draft").unwrap();
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "pane-draft".into(),
            workspace_key: None,
            is_main_pane: true,
        })
        .unwrap();
    let content = json!({
        "type": "doc",
        "content": [
            { "type": "paragraph", "attrs": { "id": "p1" }, "content": [{ "type": "text", "text": text }] }
        ]
    });
    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "pane-draft".into(),
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Manual,
            content,
        })
        .unwrap();
    editor
        .ed_resume_set(EdResumeSetReq {
            op_id: OpId::new(),
            workspace_key: "pane-draft".into(),
            scope: ResumeScope::Doc(target),
            point: ResumePoint {
                target,
                version_id: opened.version_id,
                revision_id: saved.revision_id,
                caret: None,
                scroll_ratio: Some(0.5),
            },
        })
        .unwrap()
        .point
}

fn read_anchor(vault: &Vault, context_id: ContextId, doc_id: DocId) -> Uuid {
    let anchor_id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            let revision_id: [u8; 16] = tx.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
                params![context_id.to_bytes(), doc_id.to_bytes()],
                |row| row.get(0),
            )?;
            tx.execute(
                "INSERT INTO text_anchors (anchor_id, doc_id, context_id, current_binding_no, anchor_role, owner_part, created_utc_ms)
                 VALUES (?1, ?2, ?3, 1, 'scene_prose', 'm04_tl', 8)",
                params![anchor_id.as_bytes(), doc_id.to_bytes(), context_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO anchor_revisions (anchor_id, binding_no, doc_id, revision_id, start_paragraph_id, start_offset, end_paragraph_id, end_offset, boundary_excerpt, attachment_code, bound_utc_ms)
                 VALUES (?1, 1, ?2, ?3, 'p1', 0, 'p1', 4, NULL, 'exact', 8)",
                params![anchor_id.as_bytes(), doc_id.to_bytes(), revision_id],
            )?;
            Ok(())
        })
        .unwrap();
    anchor_id
}

fn list_drafts(vault: &Vault, context_id: ContextId, volume_id: Option<VolumeId>) -> Vec<Draft> {
    lib_draft_list(
        vault,
        LibDraftListReq {
            context_id,
            volume_id,
            offset: None,
            limit: None,
            sort: None,
        },
    )
    .unwrap()
    .drafts
}

fn draft_placement(
    vault: &Vault,
    context_id: ContextId,
    doc_id: DocId,
) -> Option<(Option<VolumeId>, String)> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT volume_id, sort_key FROM doc_placements
                 WHERE context_id = ?1 AND doc_id = ?2",
            )?;
            let mut rows = stmt.query(params![context_id.to_bytes(), doc_id.to_bytes()])?;
            if let Some(row) = rows.next()? {
                Ok(Some((
                    row.get::<_, Option<[u8; 16]>>(0)?.map(VolumeId::from_bytes),
                    row.get::<_, String>(1)?,
                )))
            } else {
                Ok(None)
            }
        })
        .unwrap()
}

type DocSnapshot = (i64, Vec<Vec<u8>>, Vec<Vec<u8>>, Vec<(Vec<u8>, Option<i64>)>);

fn doc_snapshot(vault: &Vault, context_id: ContextId, doc_id: DocId) -> DocSnapshot {
    vault
        .read(DbFile::Workspace, |db| {
            let updated_utc_ms: i64 = db.query_row(
                "SELECT updated_utc_ms FROM docs WHERE doc_id = ?1",
                [doc_id.to_bytes()],
                |row| row.get(0),
            )?;
            let versions = db
                .prepare(
                    "SELECT version_id FROM doc_versions WHERE doc_id = ?1 ORDER BY version_id",
                )?
                .query_map([doc_id.to_bytes()], |row| row.get(0))?
                .collect::<Result<Vec<_>, _>>()?;
            let revisions = db
                .prepare(
                    "SELECT revision_id FROM doc_revisions WHERE doc_id = ?1 ORDER BY revision_id",
                )?
                .query_map([doc_id.to_bytes()], |row| row.get(0))?
                .collect::<Result<Vec<_>, _>>()?;
            let anchors = db
                .prepare(
                    "SELECT anchor_id, current_binding_no FROM text_anchors
                     WHERE context_id = ?1 AND doc_id = ?2 ORDER BY anchor_id",
                )?
                .query_map(params![context_id.to_bytes(), doc_id.to_bytes()], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok((updated_utc_ms, versions, revisions, anchors))
        })
        .unwrap()
}

fn delete_req(
    story_id: StoryId,
    volume_id: VolumeId,
    mode: Option<crate::foundation::n2_library::VolumeDeleteMode>,
) -> LibVolumeDeleteReq {
    LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        context_id: None,
        mode,
        hide_turns: None,
    }
}

fn archive_separate(vault: &Vault, doc_id: DocId, now: i64) -> OpId {
    let op_id = OpId::new();
    let op = ArchiveOperation {
        op_id,
        root_object_id: doc_id.0,
        reason: None,
        now,
    };
    vault
        .write(DbFile::Workspace, |tx| archive(tx, &op, &[]))
        .unwrap();
    op_id
}

fn table_snapshot(vault: &Vault) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut tables = Vec::new();
            for table in [
                "objects",
                "archive_ops",
                "archive_op_items",
                "structure_ops",
                "structure_op_items",
                "core_events",
                "chapter_placements",
                "doc_placements",
                "chapter_docs",
                "doc_heads",
                "volumes",
            ] {
                let mut stmt = db.prepare(&format!("SELECT * FROM {table}"))?;
                let width = stmt.column_count();
                let mut rows = stmt
                    .query_map([], |row| {
                        (0..width)
                            .map(|idx| row.get(idx))
                            .collect::<rusqlite::Result<Vec<rusqlite::types::Value>>>()
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                rows.sort_by_cached_key(|row| format!("{row:?}"));
                tables.push(rows);
            }
            Ok(tables)
        })
        .unwrap()
}

fn read_doc_text(vault: &Vault, context_id: ContextId, doc_id: DocId) -> Value {
    let target = DocTarget { context_id, doc_id };
    let opened = Editor::new(vault.clone())
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "pane-read".into(),
            workspace_key: None,
            is_main_pane: false,
        })
        .unwrap();
    opened.content
}

fn seed_volume_with_four_chapters_and_draft(
    vault: &Vault,
) -> (StoryId, ContextId, VolumeId, DocId, ResumePoint, Uuid) {
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let volume_id = volume(vault, story_id);
    for _ in 0..4 {
        chapter(vault, story_id, Some(volume_id));
    }
    let doc_id = create_draft(vault, context_id, Some(volume_id), "Ghi chép cửa sông");
    let resume = save_draft_with_resume(vault, context_id, doc_id, "Nước triều lên");
    let anchor = read_anchor(vault, context_id, doc_id);
    (story_id, context_id, volume_id, doc_id, resume, anchor)
}

// Nghiệm thu P-A66: ca 1, xóa giữ nội dung + hoàn tác, mở lại kho giữa các bước.
#[test]
fn case_01_delete_and_undo_keep_chapters_and_draft_across_reopen() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let (story_id, context_id, volume_id, doc_id, resume, anchor) =
        seed_volume_with_four_chapters_and_draft(vault);
    let before_chapters = chapters(vault, story_id, None);
    let before_placement = draft_placement(vault, context_id, doc_id).unwrap();
    let before_doc = doc_snapshot(vault, context_id, doc_id);
    let before_text = read_doc_text(vault, context_id, doc_id);

    let del = delete_req(story_id, volume_id, None);
    assert!(!lib_volume_delete(vault, del, 20).unwrap().archived);

    let vault = test.reopen();
    let after_chapters = chapters(vault, story_id, None);
    assert_eq!(after_chapters.len(), 4);
    assert!(after_chapters.iter().all(|c| c.volume_id.is_none()));
    assert_eq!(
        draft_placement(vault, context_id, doc_id),
        Some((None, before_placement.1.clone()))
    );
    assert_eq!(
        list_drafts(vault, context_id, None)
            .iter()
            .map(|d| d.doc_id)
            .collect::<Vec<_>>(),
        vec![doc_id]
    );
    assert_eq!(doc_snapshot(vault, context_id, doc_id), before_doc);
    assert_eq!(read_doc_text(vault, context_id, doc_id), before_text);
    let got_resume = Editor::new(vault.clone())
        .ed_resume_get(EdResumeGetReq {
            workspace_key: "pane-draft".into(),
            scope: ResumeScope::Doc(resume.target),
        })
        .unwrap();
    assert_eq!(json!(got_resume.point), json!(resume));

    let item: (String, String, String) = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT object_kind, before, after FROM structure_op_items
                 WHERE op_id = ?1 AND object_id = ?2",
                params![del.op_id.to_bytes(), doc_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?)
        })
        .unwrap();
    let before_json: Value = serde_json::from_str(&item.1).unwrap();
    let after_json: Value = serde_json::from_str(&item.2).unwrap();
    assert_eq!(item.0, "doc");
    assert_eq!(before_json["context_id"], json!(context_id));
    assert_eq!(before_json["volume_id"], json!(volume_id));
    assert_eq!(before_json["sort_key"], json!(before_placement.1));
    assert_eq!(after_json["context_id"], json!(context_id));
    assert_eq!(after_json["volume_id"], Value::Null);
    assert_eq!(after_json["sort_key"], json!(before_placement.1));

    assert_eq!(
        undo_volume_delete(vault, OpId::new(), del.op_id, 21, &[]).unwrap(),
        volume_id
    );

    let vault = test.reopen();
    assert_eq!(chapters(vault, story_id, None), before_chapters);
    assert_eq!(
        draft_placement(vault, context_id, doc_id),
        Some(before_placement)
    );
    assert_eq!(
        list_drafts(vault, context_id, Some(volume_id))
            .iter()
            .map(|d| d.doc_id)
            .collect::<Vec<_>>(),
        vec![doc_id]
    );
    assert_eq!(doc_snapshot(vault, context_id, doc_id), before_doc);
    assert_eq!(
        doc_snapshot(vault, context_id, doc_id).3[0].0,
        anchor.into_bytes().to_vec()
    );
}

// Nghiệm thu P-A66: ca 1, Lưu trữ cả Quyển + khôi phục Quyển, mở lại kho giữa các bước.
#[test]
fn case_01_archive_and_restore_keep_chapters_and_draft_across_reopen() {
    let mut test = TestVault::new();
    let vault = test.vault();
    let (story_id, context_id, volume_id, doc_id, resume, _) =
        seed_volume_with_four_chapters_and_draft(vault);
    let before_chapters = chapters(vault, story_id, None);
    let before_placement = draft_placement(vault, context_id, doc_id).unwrap();
    let before_doc = doc_snapshot(vault, context_id, doc_id);
    let before_text = read_doc_text(vault, context_id, doc_id);

    let arch = delete_req(
        story_id,
        volume_id,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(lib_volume_delete(vault, arch, 20).unwrap().archived);

    let vault = test.reopen();
    let vol_obj = vault.read_object(volume_id.0).unwrap().unwrap();
    let doc_obj = vault.read_object(doc_id.0).unwrap().unwrap();
    assert_eq!(vol_obj.lifecycle, "archived");
    assert_eq!(doc_obj.lifecycle, "archived");
    assert_eq!(doc_obj.archive_op_id, Some(arch.op_id.0));
    for ch in &before_chapters {
        let obj = vault.read_object(ch.chapter_id.0).unwrap().unwrap();
        assert_eq!(obj.lifecycle, "archived");
        assert_eq!(obj.archive_op_id, Some(arch.op_id.0));
    }
    assert_eq!(doc_snapshot(vault, context_id, doc_id).0, before_doc.0);

    restore_volume(
        vault,
        LifecycleReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            id: volume_id,
        },
        21,
        &[],
        &[],
    )
    .unwrap();

    let vault = test.reopen();
    assert_eq!(chapters(vault, story_id, None), before_chapters);
    assert_eq!(
        draft_placement(vault, context_id, doc_id),
        Some(before_placement)
    );
    assert_eq!(doc_snapshot(vault, context_id, doc_id), before_doc);
    assert_eq!(read_doc_text(vault, context_id, doc_id), before_text);
    let got_resume = Editor::new(vault.clone())
        .ed_resume_get(EdResumeGetReq {
            workspace_key: "pane-draft".into(),
            scope: ResumeScope::Doc(resume.target),
        })
        .unwrap();
    assert_eq!(json!(got_resume.point), json!(resume));
}

// Nghiệm thu P-A66: ca 2 + BB7 + BB8, Quyển chỉ có một bản thảo: xóa và Lưu trữ không báo mạch kể.
#[test]
fn case_02_single_draft_delete_and_archive_without_narrative_hook() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);

    let vol_del = volume(vault, story_id);
    let draft_del = create_draft(vault, context_id, Some(vol_del), "Bản thảo xóa");
    let key_del = draft_placement(vault, context_id, draft_del).unwrap().1;
    let del = delete_req(story_id, vol_del, None);
    assert!(!lib_volume_delete(vault, del, 10).unwrap().archived);
    assert_eq!(
        vault.read_object(vol_del.0).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    assert_eq!(
        draft_placement(vault, context_id, draft_del),
        Some((None, key_del))
    );

    let vol_arch = volume(vault, story_id);
    let draft_arch = create_draft(vault, context_id, Some(vol_arch), "Bản thảo lưu trữ");
    let key_arch = draft_placement(vault, context_id, draft_arch).unwrap().1;
    let hook = CountNarrativeCalls(Cell::new(0));
    let arch = delete_req(
        story_id,
        vol_arch,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(
        lib_volume_delete_with_narrative_hooks(vault, arch, 11, &[], &[&hook])
            .unwrap()
            .archived
    );
    assert_eq!(hook.0.get(), 0);
    assert_eq!(
        vault.read_object(vol_arch.0).unwrap().unwrap().lifecycle,
        "archived"
    );
    assert_eq!(
        vault
            .read_object(draft_arch.0)
            .unwrap()
            .unwrap()
            .archive_op_id,
        Some(arch.op_id.0)
    );
    restore_volume(
        vault,
        LifecycleReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            id: vol_arch,
        },
        12,
        &[],
        &[&hook],
    )
    .unwrap();
    assert_eq!(hook.0.get(), 0);
    assert_eq!(
        draft_placement(vault, context_id, draft_arch),
        Some((Some(vol_arch), key_arch))
    );
}

// Nghiệm thu P-A66: ca 3, bản thảo ở hai nhánh cùng Quyển: xóa trống cả hai nhánh, hoàn tác conflict.state.
#[test]
fn case_03_draft_in_two_contexts_same_volume_delete_clears_both_and_blocks_undo() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let main_ctx = main_context(vault, story_id);
    let branch_ctx = branch_context(vault, story_id, main_ctx);
    let volume_id = volume(vault, story_id);
    let doc_id = create_draft(vault, main_ctx, Some(volume_id), "Hai nhánh");
    let main_key = draft_placement(vault, main_ctx, doc_id).unwrap().1;
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
                 VALUES (?1, ?2, ?3, ?4, 'z')",
                params![
                    branch_ctx.to_bytes(),
                    doc_id.to_bytes(),
                    story_id.to_bytes(),
                    volume_id.to_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();

    let del = delete_req(story_id, volume_id, None);
    assert!(!lib_volume_delete(vault, del, 10).unwrap().archived);
    assert_eq!(
        draft_placement(vault, main_ctx, doc_id),
        Some((None, main_key))
    );
    assert_eq!(
        draft_placement(vault, branch_ctx, doc_id),
        Some((None, "z".into()))
    );
    let err = undo_volume_delete(vault, OpId::new(), del.op_id, 11, &[]).unwrap_err();
    assert_eq!(err.code, "conflict.state");
}

// Nghiệm thu P-A66: ca 4, bản thảo đặt ở chỗ khác trong nhánh khác: Lưu trữ trả conflict.state, không ghi.
#[test]
fn case_04_draft_placed_elsewhere_in_branch_blocks_archive() {
    for other_volume in [true, false] {
        let test = TestVault::new();
        let vault = test.vault();
        let story_id = story(vault);
        let main_ctx = main_context(vault, story_id);
        let branch_ctx = branch_context(vault, story_id, main_ctx);
        let vol_a = volume(vault, story_id);
        let doc_id = create_draft(vault, main_ctx, Some(vol_a), "Đặt khác chỗ");
        let vol_b = volume(vault, story_id);
        assert_ne!(vol_a, vol_b);
        let branch_vol = other_volume.then_some(vol_b).map(|id| id.to_bytes());
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
                     VALUES (?1, ?2, ?3, ?4, 'b')",
                    params![
                        branch_ctx.to_bytes(),
                        doc_id.to_bytes(),
                        story_id.to_bytes(),
                        branch_vol
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        let before = table_snapshot(vault);
        let err = lib_volume_delete(
            vault,
            delete_req(
                story_id,
                vol_a,
                Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
            ),
            10,
        )
        .unwrap_err();
        assert_eq!(err.code, "conflict.state");
        assert!(
            err.detail
                .as_deref()
                .unwrap_or_default()
                .contains("placed elsewhere"),
            "unexpected detail: {:?}",
            err.detail
        );
        assert_eq!(table_snapshot(vault), before);
    }
}

// Nghiệm thu P-A66: ca 5 (Quyết định TL 1), dời bản thảo bằng SQL + invalidate_volume_undo_placement.
#[test]
fn case_05_delete_move_draft_to_other_volume_then_undo() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_2 = volume(vault, story_id);
    chapter(vault, story_id, Some(vol_2));
    let vol_3 = volume(vault, story_id);
    assert_ne!(vol_2, vol_3);
    let ch = chapter(vault, story_id, Some(vol_3));
    let doc_id = create_draft(vault, context_id, Some(vol_3), "Dời sang quyển 2");

    let del = delete_req(story_id, vol_3, None);
    lib_volume_delete(vault, del, 10).unwrap();

    // n2_library chưa có API dời bản thảo giữa các Quyển trong cùng Truyện (Quyết định TL 1).
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE doc_placements SET volume_id = ?3, sort_key = 'm'
                 WHERE context_id = ?1 AND doc_id = ?2",
                params![context_id.to_bytes(), doc_id.to_bytes(), vol_2.to_bytes()],
            )?;
            invalidate_volume_undo_placement(tx, context_id, doc_id.0)?;
            Ok(())
        })
        .unwrap();

    undo_volume_delete(vault, OpId::new(), del.op_id, 11, &[]).unwrap();
    assert_eq!(
        chapters(vault, story_id, Some(vol_3))
            .iter()
            .map(|c| c.chapter_id)
            .collect::<Vec<_>>(),
        vec![ch]
    );
    assert_eq!(
        draft_placement(vault, context_id, doc_id),
        Some((Some(vol_2), "m".into()))
    );
}

// Nghiệm thu P-A66: ca 6, xóa rồi chuyển bản thảo thành Chương, hoàn tác không kéo Chương mới về Quyển 3.
#[test]
fn case_06_delete_convert_draft_to_chapter_then_undo() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_3 = volume(vault, story_id);
    let ch_old = chapter(vault, story_id, Some(vol_3));
    let doc_id = create_draft(vault, context_id, Some(vol_3), "Thành chương");

    let del = delete_req(story_id, vol_3, None);
    lib_volume_delete(vault, del, 10).unwrap();
    let converted = lib_draft_to_chapter(
        vault,
        LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id,
            doc_id,
            volume_id: None,
            after_chapter_id: None,
        },
        11,
    )
    .unwrap();
    let moved_again: Option<bool> = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT json_extract(after, '$.moved_again')
                 FROM structure_op_items
                 WHERE op_id = ?1 AND object_id = ?2 AND object_kind = 'doc'",
                params![del.op_id.to_bytes(), doc_id.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(moved_again, Some(true));

    undo_volume_delete(vault, OpId::new(), del.op_id, 12, &[]).unwrap();
    let all = chapters(vault, story_id, None);
    assert_eq!(
        all.iter()
            .find(|c| c.chapter_id == ch_old)
            .unwrap()
            .volume_id,
        Some(vol_3)
    );
    assert_eq!(
        all.iter()
            .find(|c| c.chapter_id == converted.chapter_id)
            .unwrap()
            .volume_id,
        None
    );
    assert_eq!(draft_placement(vault, context_id, doc_id), None);
}

// Nghiệm thu P-A66: ca 7 (Quyết định TL 1), dời đi rồi về lại cấp Truyện, hoàn tác vẫn giữ ở cấp Truyện.
#[test]
fn case_07_delete_move_away_and_back_to_story_then_undo() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_2 = volume(vault, story_id);
    chapter(vault, story_id, Some(vol_2));
    let vol_3 = volume(vault, story_id);
    assert_ne!(vol_2, vol_3);
    let doc_id = create_draft(vault, context_id, Some(vol_3), "Đi rồi về");
    let orig_key = draft_placement(vault, context_id, doc_id).unwrap().1;

    let del = delete_req(story_id, vol_3, None);
    lib_volume_delete(vault, del, 10).unwrap();

    // n2_library chưa có API dời bản thảo trong Truyện; dựng SQL kèm hàm đánh dấu (Quyết định TL 1).
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE doc_placements SET volume_id = ?3
                 WHERE context_id = ?1 AND doc_id = ?2",
                params![context_id.to_bytes(), doc_id.to_bytes(), vol_2.to_bytes()],
            )?;
            invalidate_volume_undo_placement(tx, context_id, doc_id.0)?;
            tx.execute(
                "UPDATE doc_placements SET volume_id = NULL, sort_key = ?3
                 WHERE context_id = ?1 AND doc_id = ?2",
                params![context_id.to_bytes(), doc_id.to_bytes(), orig_key],
            )?;
            Ok(())
        })
        .unwrap();

    undo_volume_delete(vault, OpId::new(), del.op_id, 11, &[]).unwrap();
    assert_eq!(
        draft_placement(vault, context_id, doc_id),
        Some((None, orig_key))
    );
}

// Nghiệm thu P-A66: ca 8 + BB7, bản thảo Lưu trữ riêng giữ nhóm qua Lưu trữ/khôi phục Quyển.
#[test]
fn case_08_separately_archived_draft_stays_archived_through_volume_restore() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_3 = volume(vault, story_id);
    let active_draft = create_draft(vault, context_id, Some(vol_3), "Đang dùng");
    let separate_draft = create_draft(vault, context_id, Some(vol_3), "Lưu trữ riêng");
    let sep_op = archive_separate(vault, separate_draft, 9);
    let before_sep_updated = doc_snapshot(vault, context_id, separate_draft).0;

    let arch = delete_req(
        story_id,
        vol_3,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(lib_volume_delete(vault, arch, 10).unwrap().archived);
    assert_eq!(
        vault
            .read_object(active_draft.0)
            .unwrap()
            .unwrap()
            .archive_op_id,
        Some(arch.op_id.0)
    );
    assert_eq!(
        vault
            .read_object(separate_draft.0)
            .unwrap()
            .unwrap()
            .archive_op_id,
        Some(sep_op.0)
    );

    restore_volume(
        vault,
        LifecycleReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            id: vol_3,
        },
        11,
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(
        vault
            .read_object(active_draft.0)
            .unwrap()
            .unwrap()
            .lifecycle,
        "active"
    );
    assert_eq!(
        vault
            .read_object(separate_draft.0)
            .unwrap()
            .unwrap()
            .lifecycle,
        "archived"
    );
    assert_eq!(
        draft_placement(vault, context_id, separate_draft).map(|p| p.0),
        Some(Some(vol_3))
    );

    let restore_sep = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: separate_draft.0,
        reason: None,
        now: 12,
    };
    vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restore_sep, |_, _| Ok(()))
        })
        .unwrap();
    assert_eq!(
        vault
            .read_object(separate_draft.0)
            .unwrap()
            .unwrap()
            .lifecycle,
        "active"
    );
    assert_eq!(
        draft_placement(vault, context_id, separate_draft).map(|p| p.0),
        Some(Some(vol_3))
    );
    assert_eq!(
        doc_snapshot(vault, context_id, separate_draft).0,
        before_sep_updated
    );

    // BB7: Quyển chỉ có bản thảo Lưu trữ riêng vẫn vào Lưu trữ, không bị xóa hẳn.
    let vol_only_sep = volume(vault, story_id);
    let only_sep = create_draft(vault, context_id, Some(vol_only_sep), "Chỉ riêng");
    let only_sep_op = archive_separate(vault, only_sep, 13);
    let arch_only = delete_req(
        story_id,
        vol_only_sep,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(lib_volume_delete(vault, arch_only, 14).unwrap().archived);
    assert_eq!(
        vault
            .read_object(vol_only_sep.0)
            .unwrap()
            .unwrap()
            .lifecycle,
        "archived"
    );
    assert_eq!(
        vault
            .read_object(only_sep.0)
            .unwrap()
            .unwrap()
            .archive_op_id,
        Some(only_sep_op.0)
    );
}

// Nghiệm thu P-A66: ca 9 + Quyết định TL 4, xóa Quyển có bản thảo Lưu trữ riêng rồi khôi phục (có/không hoàn tác).
#[test]
fn case_09_separately_archived_draft_delete_volume_restore_and_undo_path() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);

    // Nhánh không hoàn tác: bản thảo về cấp Truyện.
    let vol_a = volume(vault, story_id);
    let doc_a = create_draft(vault, context_id, Some(vol_a), "Riêng xóa");
    let key_a = draft_placement(vault, context_id, doc_a).unwrap().1;
    archive_separate(vault, doc_a, 9);
    lib_volume_delete(vault, delete_req(story_id, vol_a, None), 10).unwrap();
    assert_eq!(
        draft_placement(vault, context_id, doc_a),
        Some((None, key_a.clone()))
    );
    assert_eq!(
        vault.read_object(doc_a.0).unwrap().unwrap().lifecycle,
        "archived"
    );
    let restore_a = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: doc_a.0,
        reason: None,
        now: 11,
    };
    vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restore_a, |_, _| Ok(()))
        })
        .unwrap();
    assert_eq!(
        draft_placement(vault, context_id, doc_a),
        Some((None, key_a))
    );

    // Nhánh có hoàn tác (Quyết định TL 4): xóa -> Hoàn tác -> bản thảo về Q3 vẫn archived -> khôi phục ở Q3.
    let vol_b = volume(vault, story_id);
    let doc_b = create_draft(vault, context_id, Some(vol_b), "Riêng hoàn tác");
    let key_b = draft_placement(vault, context_id, doc_b).unwrap().1;
    archive_separate(vault, doc_b, 12);
    let del_b = delete_req(story_id, vol_b, None);
    lib_volume_delete(vault, del_b, 13).unwrap();
    undo_volume_delete(vault, OpId::new(), del_b.op_id, 14, &[]).unwrap();
    assert_eq!(
        draft_placement(vault, context_id, doc_b),
        Some((Some(vol_b), key_b.clone()))
    );
    assert_eq!(
        vault.read_object(doc_b.0).unwrap().unwrap().lifecycle,
        "archived"
    );
    let restore_b = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: doc_b.0,
        reason: None,
        now: 15,
    };
    vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restore_b, |_, _| Ok(()))
        })
        .unwrap();
    assert_eq!(
        draft_placement(vault, context_id, doc_b),
        Some((Some(vol_b), key_b))
    );
    assert_eq!(
        vault.read_object(doc_b.0).unwrap().unwrap().lifecycle,
        "active"
    );
}

// Nghiệm thu P-A66: ca 10, khôi phục riêng bản thảo đi cùng Quyển trả conflict.state.
#[test]
fn case_10_restore_grouped_draft_separately_is_rejected() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_3 = volume(vault, story_id);
    let doc_id = create_draft(vault, context_id, Some(vol_3), "Đi cùng quyển");
    let arch = delete_req(
        story_id,
        vol_3,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(lib_volume_delete(vault, arch, 10).unwrap().archived);

    let op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: doc_id.0,
        reason: None,
        now: 11,
    };
    let err = vault
        .write(DbFile::Workspace, |tx| restore(tx, &op, |_, _| Ok(())))
        .unwrap_err();
    assert_eq!(err.code, "conflict.state");
    assert_eq!(
        vault.read_object(doc_id.0).unwrap().unwrap().archive_op_id,
        Some(arch.op_id.0)
    );
}

// Nghiệm thu P-A66: ca 11, đang giữ quyền sửa bản thảo khi xóa Quyển rồi lưu tiếp vẫn thành công.
#[test]
fn case_11_keep_edit_rights_and_save_after_volume_delete() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_3 = volume(vault, story_id);
    let doc_id = create_draft(vault, context_id, Some(vol_3), "Đang mở");
    let editor = Editor::new(vault.clone());
    let target = DocTarget { context_id, doc_id };
    let edit_token = editor.acquire_edit_rights(target, "pane-1").unwrap();
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: "pane-1".into(),
            workspace_key: None,
            is_main_pane: true,
        })
        .unwrap();

    lib_volume_delete(vault, delete_req(story_id, vol_3, None), 10).unwrap();

    let saved = editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "pane-1".into(),
            edit_token,
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Manual,
            content: json!({
                "type": "doc",
                "content": [{ "type": "paragraph", "attrs": { "id": "p1" }, "content": [{ "type": "text", "text": "Lưu sau khi xóa Quyển" }] }]
            }),
        })
        .unwrap();
    assert_ne!(saved.revision_id, opened.revision_id);
    assert_eq!(
        draft_placement(vault, context_id, doc_id).map(|p| p.0),
        Some(None)
    );
    assert_eq!(
        read_doc_text(vault, context_id, doc_id)["content"][0]["content"][0]["text"],
        "Lưu sau khi xóa Quyển"
    );
}

// Nghiệm thu P-A66: ca 12, gửi lại cùng op_id ở xóa, Lưu trữ và Hoàn tác không ghi thêm.
#[test]
fn case_12_replaying_delete_archive_and_undo_writes_nothing_extra() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);

    let vol_del = volume(vault, story_id);
    create_draft(vault, context_id, Some(vol_del), "Lặp xóa");
    let del = delete_req(story_id, vol_del, None);
    let res_del = lib_volume_delete(vault, del, 10).unwrap();
    let snap_after_del = table_snapshot(vault);
    assert_eq!(lib_volume_delete(vault, del, 11).unwrap(), res_del);
    assert_eq!(table_snapshot(vault), snap_after_del);

    let undo_op = OpId::new();
    assert_eq!(
        undo_volume_delete(vault, undo_op, del.op_id, 12, &[]).unwrap(),
        vol_del
    );
    let snap_after_undo = table_snapshot(vault);
    assert_eq!(
        undo_volume_delete(vault, undo_op, del.op_id, 13, &[]).unwrap(),
        vol_del
    );
    assert_eq!(table_snapshot(vault), snap_after_undo);

    let vol_arch = volume(vault, story_id);
    create_draft(vault, context_id, Some(vol_arch), "Lặp lưu trữ");
    let arch = delete_req(
        story_id,
        vol_arch,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    let res_arch = lib_volume_delete(vault, arch, 14).unwrap();
    let snap_after_arch = table_snapshot(vault);
    assert_eq!(lib_volume_delete(vault, arch, 15).unwrap(), res_arch);
    assert_eq!(table_snapshot(vault), snap_after_arch);
}

// Nghiệm thu P-A66: ca 13, chèn lỗi sau khi đổi bản thảo, trước khi xóa Quyển: quay lui toàn bộ.
#[test]
fn case_13_trigger_error_before_volume_delete_rolls_back_draft_update() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_3 = volume(vault, story_id);
    let doc_id = create_draft(vault, context_id, Some(vol_3), "Lỗi giữa chừng");
    let before = table_snapshot(vault);

    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TEMP TRIGGER fail_volume_delete BEFORE DELETE ON volumes
                 BEGIN
                   SELECT RAISE(ABORT, 'injected volume delete failure');
                 END;",
            )?;
            Ok(())
        })
        .unwrap();

    let err = lib_volume_delete(vault, delete_req(story_id, vol_3, None), 10).unwrap_err();
    assert!(
        err.detail
            .as_deref()
            .unwrap_or_default()
            .contains("injected volume delete failure"),
        "unexpected detail: {:?}",
        err.detail
    );
    assert_eq!(
        draft_placement(vault, context_id, doc_id).map(|p| p.0),
        Some(Some(vol_3))
    );
    assert_eq!(table_snapshot(vault), before);
}

// Nghiệm thu P-A66: ca 14, sao lưu lúc Quyển và bản thảo ở Lưu trữ, phục hồi rồi khôi phục Quyển.
#[test]
fn case_14_backup_and_restore_archived_volume_with_draft() {
    let test = TestVault::new();
    let (restored, (story_id, context_id, volume_id, ch_id, doc_id, key, text)) =
        restore_from_files(&test, |source| {
            let story_id = story(source);
            let context_id = main_context(source, story_id);
            let volume_id = volume(source, story_id);
            let ch_id = chapter(source, story_id, Some(volume_id));
            let doc_id = create_draft(source, context_id, Some(volume_id), "Sao lưu");
            save_draft_with_resume(source, context_id, doc_id, "Trong gói sao lưu");
            let key = draft_placement(source, context_id, doc_id).unwrap().1;
            let text = read_doc_text(source, context_id, doc_id);
            let arch = delete_req(
                story_id,
                volume_id,
                Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
            );
            assert!(lib_volume_delete(source, arch, 10).unwrap().archived);
            (story_id, context_id, volume_id, ch_id, doc_id, key, text)
        });

    assert_eq!(
        restored
            .read_object(volume_id.0)
            .unwrap()
            .unwrap()
            .lifecycle,
        "archived"
    );
    assert_eq!(
        restored.read_object(doc_id.0).unwrap().unwrap().lifecycle,
        "archived"
    );
    restore_volume(
        &restored,
        LifecycleReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            id: volume_id,
        },
        11,
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(
        chapters(&restored, story_id, Some(volume_id))
            .iter()
            .map(|c| c.chapter_id)
            .collect::<Vec<_>>(),
        vec![ch_id]
    );
    assert_eq!(
        draft_placement(&restored, context_id, doc_id),
        Some((Some(volume_id), key))
    );
    assert_eq!(read_doc_text(&restored, context_id, doc_id), text);
}

// Nghiệm thu P-A66: ca 15 (hồi quy, xanh trên mã cũ), Quyển không có bản thảo giữ hành vi cũ.
#[test]
fn case_15_volume_without_drafts_regression() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let volume_id = volume(vault, story_id);
    chapter(vault, story_id, Some(volume_id));
    let before = chapters(vault, story_id, None);
    let del = delete_req(story_id, volume_id, None);
    assert!(!lib_volume_delete(vault, del, 10).unwrap().archived);
    assert_eq!(
        undo_volume_delete(vault, OpId::new(), del.op_id, 11, &[]).unwrap(),
        volume_id
    );
    assert_eq!(chapters(vault, story_id, None), before);
    let arch = delete_req(
        story_id,
        volume_id,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(lib_volume_delete(vault, arch, 12).unwrap().archived);
    restore_volume(
        vault,
        LifecycleReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            id: volume_id,
        },
        13,
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(chapters(vault, story_id, None), before);
}

// Nghiệm thu P-A66: ca 16 (Quyết định TL 2), Doc là Chương ở nhánh khác chặn Lưu trữ Quyển.
#[test]
fn case_16_draft_that_is_chapter_doc_in_other_context_blocks_archive() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let main_ctx = main_context(vault, story_id);
    let branch_ctx = branch_context(vault, story_id, main_ctx);
    let vol_3 = volume(vault, story_id);
    let ch_branch = ChapterId::new();
    let doc_id = create_draft(vault, main_ctx, Some(vol_3), "Chương nhánh phụ");
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'chapter', 'n2', ?2, 6, 6)",
                params![ch_branch.to_bytes(), story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms)
                 VALUES (?1, ?2, 'Nhánh phụ', 6)",
                params![ch_branch.to_bytes(), story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_placements (context_id, chapter_id, story_id, volume_id, sort_key)
                 VALUES (?1, ?2, ?3, NULL, 'a')",
                params![branch_ctx.to_bytes(), ch_branch.to_bytes(), story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code, position)
                 VALUES (?1, ?2, ?3, 'main', 0)",
                params![branch_ctx.to_bytes(), ch_branch.to_bytes(), doc_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let before = table_snapshot(vault);
    let err = lib_volume_delete(
        vault,
        delete_req(
            story_id,
            vol_3,
            Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
        ),
        10,
    )
    .unwrap_err();
    assert_eq!(err.code, "conflict.state");
    assert!(
        err.detail
            .as_deref()
            .unwrap_or_default()
            .contains("placed elsewhere"),
        "unexpected detail: {:?}",
        err.detail
    );
    assert_eq!(table_snapshot(vault), before);
}

// Nghiệm thu P-A66: kiểm nhánh `from` của lib_draft_move và bỏ qua bản thảo purged_stub.
#[test]
fn adjacent_draft_move_invalidates_from_context_and_purged_stub_is_skipped() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let main_ctx = main_context(vault, story_id);
    let lib_ctx = library_context(vault);

    // Tạo lượt xóa giả ở ngữ cảnh nguồn của lib_draft_move để kiểm lời gọi invalidate.
    let lib_doc = create_draft(vault, lib_ctx, None, "Từ thư viện");
    let fake_op = OpId::new();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'volume', 'n2', ?2, 5, 5)",
                params![fake_op.to_bytes(), story_id.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO archive_ops (op_id, op_kind, root_object_id, requested_utc_ms, done_utc_ms)
                 VALUES (?1, 'purge', ?1, 5, 5)",
                [fake_op.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO structure_ops (op_id, operation_id, context_id, op_kind, recorded_utc_ms)
                 VALUES (?1, ?1, ?2, 'group_move', 5)",
                params![fake_op.to_bytes(), lib_ctx.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO structure_op_items (op_id, item_no, object_id, object_kind, before, after)
                 VALUES (?1, 0, ?1, 'volume', ?2, ?3)",
                params![
                    fake_op.to_bytes(),
                    json!({
                        "story_id": story_id,
                        "lifecycle": "active",
                        "title": "Dummy",
                        "sort_key": "a",
                        "cover_asset_id": null,
                        "created_utc_ms": 5,
                    })
                    .to_string(),
                    json!({ "lifecycle": "purged_stub", "archive_requested": false }).to_string(),
                ],
            )?;
            tx.execute(
                "INSERT INTO structure_op_items (op_id, item_no, object_id, object_kind, before, after)
                 VALUES (?1, 1, ?2, 'doc', ?3, ?4)",
                params![
                    fake_op.to_bytes(),
                    lib_doc.to_bytes(),
                    json!({ "context_id": lib_ctx, "volume_id": "dummy", "sort_key": "a" }).to_string(),
                    json!({ "context_id": lib_ctx, "volume_id": null, "sort_key": "a" }).to_string(),
                ],
            )?;
            Ok(())
        })
        .unwrap();
    lib_draft_move(
        &Editor::new(vault.clone()),
        LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id: lib_doc,
            from_context_id: lib_ctx,
            story_id,
            volume_id: None,
        },
        10,
        &[],
    )
    .unwrap();
    let moved_again: Option<bool> = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT json_extract(after, '$.moved_again') FROM structure_op_items WHERE op_id = ?1 AND item_no = 1",
                [fake_op.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(moved_again, Some(true));

    // BB7: Quyển chỉ có bản thảo purged_stub -> Lưu trữ sẽ xóa hẳn (archived = false).
    let vol_stub = volume(vault, story_id);
    let stub_doc = create_draft(vault, main_ctx, Some(vol_stub), "Stub");
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [stub_doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let arch_stub = delete_req(
        story_id,
        vol_stub,
        Some(crate::foundation::n2_library::VolumeDeleteMode::Archive),
    );
    assert!(!lib_volume_delete(vault, arch_stub, 11).unwrap().archived);
    assert_eq!(
        vault.read_object(vol_stub.0).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
}

// Nghiệm thu P-A66: hoàn tác xóa Quyển bỏ qua bản thảo đã thành purged_stub, không hỏng cả lượt.
#[test]
fn adjacent_undo_skips_purged_stub_draft_without_failing_volume_restore() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = main_context(vault, story_id);
    let vol_3 = volume(vault, story_id);
    let kept_doc = create_draft(vault, context_id, Some(vol_3), "Còn sống");
    let gone_doc = create_draft(vault, context_id, Some(vol_3), "Đã xóa hẳn");
    let del = delete_req(story_id, vol_3, None);
    lib_volume_delete(vault, del, 10).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [gone_doc.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    undo_volume_delete(vault, OpId::new(), del.op_id, 11, &[]).unwrap();
    assert_eq!(
        draft_placement(vault, context_id, kept_doc).map(|p| p.0),
        Some(Some(vol_3))
    );
    assert_eq!(
        draft_placement(vault, context_id, gone_doc).map(|p| p.0),
        Some(None)
    );
}
pub(super) mod archive_commands;
mod archive_numbers;
mod draft_copy;
mod draft_to_chapter_undo;
mod drafts_move;
mod undo_volume;
