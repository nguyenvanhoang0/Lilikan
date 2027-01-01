use rusqlite::params;
use serde_json::json;

use super::*;
use crate::{
    common::{
        file_ops::TempDir,
        id::{OpId, StoryId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibChapterCreateRes, LibStoryCreateReq, LibStoryGetReq,
            create_chapter_fixture, create_story_fixture, lib_story_get,
        },
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            create_doc,
        },
        n4_versions::{
            RevisionSaveKind, VerCompareReq, VerListReq, prune_history, ver_compare, ver_list,
        },
    },
};

struct Fixture {
    editor: Editor,
    vault: Vault,
    _directory: TempDir,
    story_id: StoryId,
    context_id: ContextId,
    chapter_id: ChapterId,
    doc_id: DocId,
}

impl Fixture {
    fn new() -> Self {
        let directory = TempDir::new();
        let vault = Vault::open(&directory.0).unwrap();
        let story_id = create_story_fixture(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(&vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let chapter = create_chapter(&vault, story_id, context_id);
        Self {
            editor: Editor::new(vault.clone()),
            vault,
            _directory: directory,
            story_id,
            context_id,
            chapter_id: chapter.chapter_id,
            doc_id: chapter.doc_id,
        }
    }

    fn save(&self, doc_id: DocId, text: &str) -> Uuid {
        self.save_as(doc_id, text, SaveKind::Manual)
    }

    fn save_as(&self, doc_id: DocId, text: &str, save_kind: SaveKind) -> Uuid {
        let target = DocTarget {
            context_id: self.context_id,
            doc_id,
        };
        let pane_id = "progress-test".to_owned();
        let edit_token = self.editor.acquire_edit_rights(target, &pane_id).unwrap();
        let opened = self
            .editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: pane_id.clone(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap();
        let saved = self.editor.ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id,
            edit_token,
            expected_rev: opened.revision_id,
            save_kind,
            content: json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":text}]}]}),
        }).unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
        assert_ne!(opened.revision_id, saved.revision_id);
        saved.revision_id
    }

    fn edited(&self, revision_id: Uuid, now: UtcMs) -> ConfirmProgress<'static> {
        ConfirmProgress {
            progress_id: None,
            context_id: self.context_id,
            chapter_id: self.chapter_id,
            language_tag: "vi",
            stage_code: "edited",
            doc_id: Some(self.doc_id),
            revision_id: Some(revision_id),
            now,
        }
    }

    fn confirm(&self, request: &ConfirmProgress<'_>) -> Uuid {
        self.vault
            .write(DbFile::Workspace, |tx| confirm_progress(tx, request))
            .unwrap()
    }

    fn current(&self, language_tag: &str) -> Vec<ProgressRow> {
        self.vault
            .read(DbFile::Workspace, |conn| {
                current_progress(conn, self.context_id, self.chapter_id, language_tag)
            })
            .unwrap()
    }

    fn history(&self) -> Vec<(Uuid, Uuid, Option<UtcMs>)> {
        self.vault
            .read(DbFile::Workspace, |conn| {
                let mut statement = conn.prepare(
                    "SELECT progress_id, revision_id, revoked_utc_ms FROM work_progress
                 ORDER BY confirmed_utc_ms",
                )?;
                Ok(statement
                    .query_map([], |row| {
                        Ok((
                            Uuid::from_bytes(row.get(0)?),
                            Uuid::from_bytes(row.get(1)?),
                            row.get(2)?,
                        ))
                    })?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }
}

fn create_chapter(vault: &Vault, story_id: StoryId, context_id: ContextId) -> LibChapterCreateRes {
    create_chapter_fixture(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            volume_id: None,
            context_id: Some(context_id),
        },
        2,
    )
    .unwrap()
}

fn saved_at(vault: &Vault, revision_id: Uuid) -> UtcMs {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT saved_utc_ms FROM doc_revisions WHERE revision_id = ?1",
                [revision_id.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A31: lưu bản mới giữ nguyên mốc Đã biên tập của bản cũ.
#[test]
fn editing_after_confirmation_keeps_the_confirmed_revision() {
    let f = Fixture::new();
    let r2 = f.save(f.doc_id, "Đã biên tập");
    let progress_id = f.confirm(&f.edited(r2, 10));
    let r3 = f.save(f.doc_id, "Bản đang viết");
    assert_ne!(r2, r3);
    assert_eq!(
        f.current("vi"),
        vec![ProgressRow {
            progress_id,
            stage_code: "edited".into(),
            doc_id: Some(f.doc_id),
            revision_id: Some(r2),
            confirmed_utc_ms: 10,
            language_tag: "vi".into(),
            revision_saved_utc_ms: Some(saved_at(&f.vault, r2)),
        }]
    );
}

// Nghiệm thu P-A31: dọn tự lưu hết hạn giữ nội dung revision đã xác nhận.
#[test]
fn pruning_keeps_the_confirmed_autosave_readable() {
    let f = Fixture::new();
    let unconfirmed = f.save_as(f.doc_id, "Bản tự lưu hết hạn", SaveKind::Auto);
    let confirmed = f.save_as(f.doc_id, "Bản tự lưu đã xác nhận", SaveKind::Auto);
    let list = VerListReq {
        context_id: f.context_id,
        doc_id: f.doc_id,
    };
    let history = ver_list(&f.vault, list).unwrap();
    let revision = history
        .revisions
        .iter()
        .find(|row| row.revision_id == confirmed)
        .unwrap();
    assert_eq!(revision.save_kind, RevisionSaveKind::Auto);
    let progress_id = f.confirm(&f.edited(confirmed, revision.saved_utc_ms));
    let latest = f.save_as(f.doc_id, "Bản làm việc mới", SaveKind::Auto);

    let defaults: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    let window_hours = defaults["lich_su"]["moc_ky_thuat_cua_so"]["gia_tri"]
        .as_integer()
        .unwrap();
    prune_history(
        &f.vault,
        revision.saved_utc_ms + window_hours * 60 * 60 * 1_000 + 1,
    )
    .unwrap();

    let current = f.current("vi");
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].progress_id, progress_id);
    assert_eq!(current[0].revision_id, Some(confirmed));
    let request = VerCompareReq {
        context_id: f.context_id,
        doc_id: f.doc_id,
        before_revision_id: confirmed,
        after_revision_id: latest,
    };
    let comparison = ver_compare(&f.vault, request).unwrap();
    assert_eq!(comparison.changed.len(), 1);
    assert_eq!(
        comparison.changed[0].before.as_ref().unwrap()["content"][0]["text"],
        "Bản tự lưu đã xác nhận"
    );
    assert_eq!(
        ver_compare(
            &f.vault,
            VerCompareReq {
                before_revision_id: unconfirmed,
                ..request
            },
        )
        .unwrap_err()
        .code,
        "notfound.object"
    );
}

// Nghiệm thu P-A31: xác nhận lại thu hồi hàng cũ và giữ đủ hai hàng lịch sử.
#[test]
fn reconfirming_replaces_the_current_row_and_preserves_history() {
    let f = Fixture::new();
    let r2 = f.save(f.doc_id, "Đã biên tập");
    let old = f.confirm(&f.edited(r2, 10));
    let r3 = f.save(f.doc_id, "Sửa lần nữa");
    let new = f.confirm(&f.edited(r3, 20));
    assert_eq!(f.history(), vec![(old, r2, Some(20)), (new, r3, None)]);
    assert_eq!(
        f.current("vi")
            .iter()
            .map(|row| row.progress_id)
            .collect::<Vec<_>>(),
        vec![new]
    );
}

// Nghiệm thu P-A31: hai bản ngữ cùng Chương; thu hồi en giữ mốc vi.
#[test]
fn revoking_a_translation_keeps_the_other_language() {
    let f = Fixture::new();
    let en_doc = f
        .vault
        .write(DbFile::Workspace, |tx| {
            let translated = create_doc(
                tx,
                EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id: f.context_id,
                    volume_id: None,
                    title: String::new(),
                    doc_kind: DocKind::Prose,
                    language_tag: "en".into(),
                },
            )?
            .doc_id;
            tx.execute(
                "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
             VALUES (?1, ?2, ?3, 'translation')",
                params![
                    f.context_id.to_bytes(),
                    f.chapter_id.to_bytes(),
                    translated.to_bytes()
                ],
            )?;
            Ok(translated)
        })
        .unwrap();
    let vi_rev = f.save(f.doc_id, "Tiếng Việt");
    let en_rev = f.save(en_doc, "English");
    let vi = f.confirm(&f.edited(vi_rev, 10));
    let en = f.confirm(&ConfirmProgress {
        language_tag: "en",
        doc_id: Some(en_doc),
        revision_id: Some(en_rev),
        now: 20,
        ..f.edited(vi_rev, 10)
    });
    let en_before = f.current("en");
    f.vault
        .write(DbFile::Workspace, |tx| revoke_progress(tx, en, 30))
        .unwrap();
    assert_eq!(
        en_before
            .iter()
            .map(|row| row.progress_id)
            .collect::<Vec<_>>(),
        vec![en]
    );
    assert!(f.current("en").is_empty());
    assert_eq!(
        f.current("vi")
            .iter()
            .map(|row| row.progress_id)
            .collect::<Vec<_>>(),
        vec![vi]
    );
    assert_eq!(
        f.history(),
        vec![(vi, vi_rev, None), (en, en_rev, Some(30))]
    );
}

// Nghiệm thu P-A31: cả cặp Doc/revision sai và Doc ở Chương khác đều bị từ chối.
#[test]
fn rejects_mismatched_revision_and_unattached_doc_without_writing() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Đã biên tập");
    let progress = f.confirm(&f.edited(revision, 10));
    let other_doc = create_chapter(&f.vault, f.story_id, f.context_id).doc_id;
    let other_rev = f.save(other_doc, "Chương khác");
    f.vault
        .write(DbFile::Workspace, |tx| {
            let wrong_revision = f.edited(other_rev, 20);
            let wrong_doc = ConfirmProgress {
                doc_id: Some(other_doc),
                ..wrong_revision
            };
            for request in [&wrong_revision, &wrong_doc] {
                assert_eq!(
                    confirm_progress(tx, request).unwrap_err().code,
                    "input.invalid"
                );
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(f.history(), vec![(progress, revision, None)]);
}

// Nghiệm thu P-A31: thu hồi lần hai báo xung đột và giữ thời điểm lần đầu.
#[test]
fn second_revocation_reports_conflict_and_keeps_the_original_time() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Đã biên tập");
    let progress = f.confirm(&f.edited(revision, 10));
    f.vault
        .write(DbFile::Workspace, |tx| {
            revoke_progress(tx, progress, 20)?;
            assert_eq!(
                revoke_progress(tx, progress, 30).unwrap_err().code,
                "conflict.state"
            );
            Ok(())
        })
        .unwrap();
    assert!(f.current("vi").is_empty());
    assert_eq!(f.history(), vec![(progress, revision, Some(20))]);
}

// Nghiệm thu P-A31: thấy hàng trong giao dịch của bên gọi rồi hủy giao dịch.
#[test]
fn caller_rollback_discards_progress_that_was_visible_inside_transaction() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Đã biên tập");
    let mut observed = None;
    let aborted = f.vault.write::<()>(DbFile::Workspace, |tx| {
        let progress = confirm_progress(tx, &f.edited(revision, 10))?;
        let count = tx.query_row(
            "SELECT count(*) FROM work_progress WHERE progress_id = ?1",
            [progress.as_bytes()],
            |row| row.get::<_, i64>(0),
        )?;
        observed = Some(count);
        Err(AppError::new("op.cancelled"))
    });
    assert_eq!(aborted.unwrap_err().code, "op.cancelled");
    assert_eq!(observed, Some(1));
    assert!(f.history().is_empty());
}

// Nghiệm thu P-A31: từ chối Chương ngoài ngữ cảnh và Doc không đúng ngôn ngữ.
#[test]
fn rejects_the_wrong_context_or_language() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Tiếng Việt");
    let progress = f.confirm(&f.edited(revision, 10));
    let wrong_context = ContextId::new();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let request = ConfirmProgress {
                context_id: wrong_context,
                ..f.edited(revision, 20)
            };
            assert_eq!(
                confirm_progress(tx, &request).unwrap_err().code,
                "notfound.object"
            );
            assert_eq!(
                current_progress(tx, wrong_context, f.chapter_id, "vi")
                    .unwrap_err()
                    .code,
                "notfound.object"
            );
            let request = ConfirmProgress {
                language_tag: "en",
                ..f.edited(revision, 20)
            };
            assert_eq!(
                confirm_progress(tx, &request).unwrap_err().code,
                "input.invalid"
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(f.history(), vec![(progress, revision, None)]);
}

// Nghiệm thu P-A31: chỉ Dự kiến và Đang viết được để trống cả cặp Doc/revision.
#[test]
fn validates_content_pairs_and_keeps_distinct_stages_current() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Bản hiện tại");
    f.vault
        .write(DbFile::Workspace, |tx| {
            let base = f.edited(revision, 10);
            for stage_code in ["draft_done", "edited", "ready", "published"] {
                let missing = ConfirmProgress {
                    stage_code,
                    doc_id: None,
                    revision_id: None,
                    ..base
                };
                assert_eq!(
                    confirm_progress(tx, &missing).unwrap_err().code,
                    "input.invalid"
                );
                confirm_progress(tx, &ConfirmProgress { stage_code, ..base })?;
            }
            for stage_code in ["planned", "writing"] {
                let partial = ConfirmProgress {
                    stage_code,
                    revision_id: None,
                    ..base
                };
                assert_eq!(
                    confirm_progress(tx, &partial).unwrap_err().code,
                    "input.invalid"
                );
                let unpinned = ConfirmProgress {
                    doc_id: None,
                    ..partial
                };
                confirm_progress(tx, &unpinned)?;
            }
            Ok(())
        })
        .unwrap();
    let rows = f.current("vi");
    assert_eq!(rows.len(), 6);
    for row in rows {
        let unpinned = matches!(row.stage_code.as_str(), "planned" | "writing");
        assert_eq!(row.doc_id, (!unpinned).then_some(f.doc_id));
        assert_eq!(row.revision_id, (!unpinned).then_some(revision));
    }
}

// Nghiệm thu P-A31: lỗi ngay lúc thêm hàng thay thế giữ mốc cũ dù bên gọi commit.
#[test]
fn failed_insert_after_revocation_keeps_the_previous_progress() {
    let f = Fixture::new();
    let r2 = f.save(f.doc_id, "Bản cũ");
    let old = f.confirm(&f.edited(r2, 10));
    let r3 = f.save(f.doc_id, "Bản mới");
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TEMP TRIGGER reject_replacement BEFORE INSERT ON work_progress
             WHEN EXISTS (SELECT 1 FROM work_progress WHERE revoked_utc_ms = NEW.confirmed_utc_ms)
             BEGIN SELECT RAISE(ABORT, 'Replacement rejected after revocation'); END;",
            )?;
            let error = confirm_progress(tx, &f.edited(r3, 20)).unwrap_err();
            assert!(
                error
                    .detail
                    .unwrap()
                    .contains("Replacement rejected after revocation")
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(f.history(), vec![(old, r2, None)]);
    assert_eq!(f.current("vi")[0].progress_id, old);
}

impl Fixture {
    fn undo(&self, progress_id: Uuid, now: UtcMs) -> Result<(), AppError> {
        self.vault
            .write(DbFile::Workspace, |tx| undo_progress(tx, progress_id, now))
    }

    fn draft_done(&self, revision_id: Uuid, now: UtcMs) -> ConfirmProgress<'static> {
        ConfirmProgress {
            stage_code: "draft_done",
            ..self.edited(revision_id, now)
        }
    }
}

// Nghiệm thu P-A65 ca 14, 17: trả lại đúng hàng đã bị thay, không đụng mốc loại khác.
#[test]
fn undo_brings_back_the_replaced_confirmation() {
    let f = Fixture::new();
    let r5 = f.save(f.doc_id, "Bản 5");
    let first = f.confirm(&f.draft_done(r5, 10));
    let edited = f.confirm(&f.edited(r5, 15));
    let before = f.current("vi");
    let r7 = f.save(f.doc_id, "Bản 7");
    let second = f.confirm(&f.draft_done(r7, 20));
    f.undo(second, 30).unwrap();
    assert_eq!(f.current("vi"), before);
    assert_eq!(
        f.history(),
        [
            (first, r5, None),
            (edited, r5, None),
            (second, r7, Some(30))
        ]
    );
}

// Nghiệm thu P-A65 ca 15, 16, 23.
#[test]
fn undo_applies_only_to_a_confirmation_in_effect() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Bản đầu");
    let only = f.confirm(&f.edited(revision, 10));
    f.undo(only, 20).unwrap();
    assert!(f.current("vi").is_empty());

    let first = f.confirm(&f.edited(revision, 30));
    let second = f.confirm(&f.edited(revision, 40));
    let before = f.history();
    assert_eq!(f.undo(first, 50).unwrap_err().code, "conflict.state");
    assert_eq!(f.undo(only, 50).unwrap_err().code, "conflict.state");
    assert_eq!(
        f.undo(Uuid::new_v4(), 50).unwrap_err().code,
        "notfound.object"
    );
    assert_eq!(f.history(), before);
    f.undo(second, 50).unwrap();
    assert_eq!(f.undo(second, 60).unwrap_err().code, "conflict.state");
    assert_eq!(f.current("vi")[0].progress_id, first);
}

// Nghiệm thu P-A65: hàng đã thu hồi tay không sống lại khi hoàn tác lần xác nhận sau.
#[test]
fn undo_does_not_revive_a_revoked_confirmation() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Bản đầu");
    let first = f.confirm(&f.edited(revision, 10));
    f.vault
        .write(DbFile::Workspace, |tx| revoke_progress(tx, first, 20))
        .unwrap();
    let second = f.confirm(&f.edited(revision, 30));
    f.undo(second, 40).unwrap();
    assert!(f.current("vi").is_empty());
}

// Nghiệm thu P-A65 ca 22: trùng mili-giây thì theo thứ tự ghi.
#[test]
fn undo_follows_write_order_within_one_millisecond() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Bản đầu");
    let ids = [(); 3].map(|()| f.confirm(&f.edited(revision, 10)));
    f.undo(ids[2], 20).unwrap();
    assert_eq!(f.current("vi")[0].progress_id, ids[1]);
    f.undo(ids[1], 21).unwrap();
    assert_eq!(f.current("vi")[0].progress_id, ids[0]);
}

impl Fixture {
    // Ghi lại các mốc theo ID, như sau khi phục hồi từ gói.
    fn repack(&self) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch(
                    "CREATE TEMP TABLE packed AS SELECT * FROM work_progress ORDER BY progress_id;
                     DELETE FROM work_progress;
                     INSERT INTO work_progress SELECT * FROM packed ORDER BY progress_id;",
                )?;
                Ok(())
            })
            .unwrap();
    }
}

// Nghiệm thu P-F71 hàng 10: gói xếp hàng theo ID nên sau phục hồi thứ tự ghi không còn là thứ tự xác nhận.
#[test]
fn undo_follows_confirmation_time_when_rows_were_written_out_of_order() {
    for (old, new) in [(1, 2), (2, 1)] {
        let f = Fixture::new();
        let revision = f.save(f.doc_id, "Bản đầu");
        let [old, new] = [(old, 10), (new, 20)].map(|(id, now)| {
            f.confirm(&ConfirmProgress {
                progress_id: Some(Uuid::from_u128(id)),
                ..f.edited(revision, now)
            })
        });
        f.repack();
        f.undo(new, 30).unwrap();
        assert_eq!(f.current("vi")[0].progress_id, old);
    }
}

// Đồng hồ lùi giữa hai lần xác nhận: hàng ghi trước vẫn là hàng bị thay. Hồi quy, xanh trên mã cũ.
#[test]
fn undo_survives_a_clock_set_back() {
    let f = Fixture::new();
    let revision = f.save(f.doc_id, "Bản đầu");
    let first = f.confirm(&f.edited(revision, 30));
    let second = f.confirm(&f.edited(revision, 20));
    f.undo(second, 40).unwrap();
    assert_eq!(f.current("vi")[0].progress_id, first);
}

// Nghiệm thu P-G24: các ca đổi ngôn ngữ sau khi đã có mốc.
mod language_change {
    use super::*;
    use crate::foundation::n3_editor::EdDocLanguageSetReq;

    impl Fixture {
        fn change_language(&self, doc_id: DocId, tag: &str) {
            self.editor
                .ed_doc_language_set(
                    EdDocLanguageSetReq {
                        op_id: OpId::new(),
                        context_id: self.context_id,
                        doc_id,
                        language_tag: tag.into(),
                    },
                    &[],
                )
                .unwrap();
        }

        fn translation(&self, language_tag: &str) -> DocId {
            self.vault
                .write(DbFile::Workspace, |tx| {
                    let doc_id = create_doc(
                        tx,
                        EdDocCreateReq {
                            op_id: OpId::new(),
                            context_id: self.context_id,
                            volume_id: None,
                            title: String::new(),
                            doc_kind: DocKind::Prose,
                            language_tag: language_tag.into(),
                        },
                    )?
                    .doc_id;
                    tx.execute(
                        "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
                         VALUES (?1, ?2, ?3, 'translation')",
                        params![
                            self.context_id.to_bytes(),
                            self.chapter_id.to_bytes(),
                            doc_id.to_bytes()
                        ],
                    )?;
                    Ok(doc_id)
                })
                .unwrap()
        }

        fn ids(&self, tag: &str) -> Vec<Uuid> {
            self.current(tag)
                .iter()
                .map(|row| row.progress_id)
                .collect()
        }
    }

    // Nghiệm thu P-G24 ca 3b: đổi `vi` sang `vi-VN` không làm mất mốc.
    #[test]
    fn a_region_variant_keeps_the_mark() {
        let f = Fixture::new();
        let mark = f.confirm(&f.edited(f.save(f.doc_id, "Bản một"), 10));
        f.change_language(f.doc_id, "vi-VN");
        for tag in ["vi-VN", "vi", "VI"] {
            assert_eq!(f.ids(tag), [mark], "{tag}");
        }
        // Ghi lại ở biến thể thay đúng mốc cũ, không để hai mốc cùng loại.
        let request = ConfirmProgress {
            language_tag: "vi-VN",
            ..f.edited(f.save(f.doc_id, "Bản hai"), 20)
        };
        let again = f.confirm(&request);
        assert_eq!(f.ids("vi"), [again]);
    }

    // Nghiệm thu P-G24 ca 4, bất biến 3: mốc đi theo Doc, kèm ngôn ngữ lúc ghi.
    #[test]
    fn marks_follow_their_doc_and_keep_the_recorded_language() {
        let f = Fixture::new();
        let revision = f.save(f.doc_id, "Bản một");
        let edited = f.confirm(&f.edited(revision, 10));
        let done = f.confirm(&ConfirmProgress {
            stage_code: "draft_done",
            ..f.edited(revision, 9)
        });
        f.change_language(f.doc_id, "en");
        assert_eq!(f.ids("en"), [done, edited]);
        assert!(f.current("en").iter().all(|row| row.language_tag == "vi"));
        assert!(f.ids("vi").is_empty());
    }

    // Nghiệm thu P-G24 ca 4, ca kề: xác nhận lại thay mốc cũ; thu hồi hay hoàn tác không làm nó sống lại sai.
    #[test]
    fn confirming_again_replaces_the_mark_recorded_in_the_old_language() {
        let f = Fixture::new();
        let old = f.confirm(&f.edited(f.save(f.doc_id, "Bản một"), 10));
        f.change_language(f.doc_id, "en");
        let request = ConfirmProgress {
            language_tag: "en",
            ..f.edited(f.save(f.doc_id, "Bản hai"), 20)
        };
        let new = f.confirm(&request);
        assert_eq!(f.ids("en"), [new]);
        f.undo(new, 30).unwrap();
        assert_eq!(f.ids("en"), [old]);

        let last = f.confirm(&ConfirmProgress { now: 40, ..request });
        f.vault
            .write(DbFile::Workspace, |tx| revoke_progress(tx, last, 50))
            .unwrap();
        assert!(f.ids("en").is_empty());
    }

    // Nghiệm thu P-G24 ca 4: Dự kiến, Đang viết không gắn Doc vẫn ở lại Chương đã đổi ngôn ngữ, được thay
    // khi xác nhận lại, và trả về bản dịch nếu Chương có Doc mang ngôn ngữ lúc ghi.
    #[test]
    fn a_mark_without_a_doc_stays_with_the_chapter() {
        let f = Fixture::new();
        let writing = ConfirmProgress {
            stage_code: "writing",
            doc_id: None,
            revision_id: None,
            ..f.edited(Uuid::nil(), 10)
        };
        let old = f.confirm(&writing);
        f.change_language(f.doc_id, "en");
        assert_eq!(f.ids("en"), [old]);
        assert_eq!(f.current("en")[0].language_tag, "vi");
        let new = f.confirm(&ConfirmProgress {
            language_tag: "en",
            now: 20,
            ..writing
        });
        assert_eq!(f.ids("en"), [new]);
        f.undo(new, 30).unwrap();
        assert_eq!(f.ids("en"), [old]);
        f.translation("vi");
        assert_eq!(f.ids("vi"), [old]);
        assert!(f.ids("en").is_empty());
    }

    // Nghiệm thu P-G24 ca kề: hoàn tác tìm đúng hàng đã thay dù hai hàng nay thuộc hai ngôn ngữ.
    #[test]
    fn undo_restores_a_mark_without_a_doc_after_the_change() {
        let f = Fixture::new();
        let planned = ConfirmProgress {
            stage_code: "writing",
            doc_id: None,
            revision_id: None,
            ..f.edited(Uuid::nil(), 10)
        };
        let first = f.confirm(&planned);
        let second = f.confirm(&ConfirmProgress {
            stage_code: "writing",
            ..f.edited(f.save(f.doc_id, "Bản một"), 20)
        });
        f.change_language(f.doc_id, "en");
        f.translation("vi");
        assert_eq!(f.ids("en"), [second]);
        f.undo(second, 30).unwrap();
        assert_eq!(f.ids("vi"), [first]);
    }

    // Ca chung của P-F71 hàng 10 và P-G24: phục hồi rồi đổi ngôn ngữ, cả khi hai hàng nay thuộc hai ngôn ngữ.
    #[test]
    fn undo_restores_the_replaced_mark_after_a_restore_and_a_change() {
        for (old, new) in [(1, 2), (2, 1)] {
            let f = Fixture::new();
            let first = f.confirm(&ConfirmProgress {
                progress_id: Some(Uuid::from_u128(old)),
                stage_code: "writing",
                doc_id: None,
                revision_id: None,
                ..f.edited(Uuid::nil(), 10)
            });
            let second = f.confirm(&ConfirmProgress {
                progress_id: Some(Uuid::from_u128(new)),
                stage_code: "writing",
                ..f.edited(f.save(f.doc_id, "Bản một"), 20)
            });
            f.repack();
            f.change_language(f.doc_id, "en");
            f.translation("vi");
            assert_eq!(f.ids("en"), [second]);
            f.undo(second, 30).unwrap();
            assert_eq!(f.ids("vi"), [first]);
            assert!(f.ids("en").is_empty());
        }
    }

    // Nghiệm thu P-G24 ca kề: hai Doc của một Chương đổi chỗ ngôn ngữ, mốc của Doc nào theo Doc đó.
    #[test]
    fn a_new_translation_does_not_take_the_marks_of_the_original() {
        let f = Fixture::new();
        let original = f.confirm(&f.edited(f.save(f.doc_id, "Text"), 10));
        f.change_language(f.doc_id, "en");
        let translation = f.translation("vi");
        assert!(f.ids("vi").is_empty());
        let mark = f.confirm(&ConfirmProgress {
            doc_id: Some(translation),
            ..f.edited(f.save(translation, "Bản dịch"), 20)
        });
        assert_eq!(f.ids("vi"), [mark]);
        assert_eq!(f.ids("en"), [original]);
    }
}
