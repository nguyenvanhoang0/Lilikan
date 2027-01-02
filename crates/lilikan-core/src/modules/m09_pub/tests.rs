use rusqlite::{OptionalExtension, params};
use serde_json::json;
use uuid::Uuid;

use super::*;
use crate::{
    common::{
        clock::{Clock, SystemClock},
        file_ops::TempDir,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, restore},
            storage::{DbFile, Vault},
        },
        n2_library::{
            ConfirmProgress, LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq,
            LibVolumeCreateReq, LibVolumeDeleteReq, VolumeDeleteMode, confirm_progress,
            current_progress, lib_chapter_create, lib_story_create, lib_story_get,
            lib_volume_create, lib_volume_delete,
        },
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            create_doc,
        },
        n4_versions::{
            VerCompareReq, VerCreateReq, VerListReq, VerRestoreReq, prune_history, ver_compare,
            ver_create, ver_list, ver_restore,
        },
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
};

// Các ca có trước P-B55 không xét gửi lại: mỗi lượt một `op_id` mới, ngày đăng là giờ ghi.
fn create_target(vault: &Vault, story_id: StoryId, name: &str, now: i64) -> Result<Uuid, AppError> {
    super::create_target(vault, OpId::new(), story_id, name, now)
}

fn confirm_readiness(
    vault: &Vault,
    scope: PublicationScope<'_>,
    revision: PublishedRevision,
    now: i64,
) -> Result<Uuid, AppError> {
    super::confirm_readiness(vault, OpId::new(), scope, revision, now)
}

fn record_publication(
    vault: &Vault,
    scope: PublicationScope<'_>,
    revisions: &[PublishedRevision],
    now: i64,
) -> Result<Uuid, AppError> {
    super::record_publication(
        vault,
        OpId::new(),
        &NewPublication {
            scope,
            revisions,
            published_utc_ms: now,
            tz_offset_min: 0,
            published_link: None,
        },
        now,
    )
}

struct Fixture {
    editor: Editor,
    vault: Vault,
    _dir: TempDir,
    story_id: StoryId,
    context_id: ContextId,
}

impl Fixture {
    fn new() -> Self {
        let dir = TempDir::new();
        let vault = Vault::open(&dir.0).unwrap();
        let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context_id = lib_story_get(&vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let fixture = Self {
            editor: Editor::new(vault.clone()),
            vault,
            _dir: dir,
            story_id,
            context_id,
        };
        fixture.set_enabled(ScopeTarget::Story(story_id), true);
        fixture
    }

    fn set_enabled(&self, target: ScopeTarget, enabled: bool) {
        cfg_module_set(
            &self.vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target,
                change: ModuleChange::Feature {
                    feature_key: "lib.pub".into(),
                    enabled: enabled.into(),
                },
            },
            2,
        )
        .unwrap();
    }

    fn volume(&self) -> VolumeId {
        lib_volume_create(
            &self.vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: self.story_id,
            },
            3,
        )
        .unwrap()
        .volume_id
    }

    fn chapter(&self) -> (ChapterId, PublishedRevision) {
        self.chapter_in(None)
    }

    fn chapter_in(&self, volume_id: Option<VolumeId>) -> (ChapterId, PublishedRevision) {
        let created = lib_chapter_create(
            &self.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: self.story_id,
                context_id: Some(self.context_id),
                volume_id,
            },
            3,
        )
        .unwrap();
        assert!(!created.reused);
        (created.chapter_id, self.save(created.doc_id, "Bản v2"))
    }

    fn save(&self, doc_id: DocId, text: &str) -> PublishedRevision {
        self.save_as(doc_id, text, SaveKind::Manual)
    }

    fn save_as(&self, doc_id: DocId, text: &str, save_kind: SaveKind) -> PublishedRevision {
        self.save_in(self.context_id, doc_id, text, save_kind)
    }

    fn save_in(
        &self,
        context_id: ContextId,
        doc_id: DocId,
        text: &str,
        save_kind: SaveKind,
    ) -> PublishedRevision {
        self.save_nodes(
            DocTarget { context_id, doc_id },
            json!([{"type":"text","text":text}]),
            save_kind,
        )
    }

    fn save_nodes(
        &self,
        target: DocTarget,
        nodes: serde_json::Value,
        save_kind: SaveKind,
    ) -> PublishedRevision {
        let pane_id = "publishing-test".to_owned();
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
        let result = self.editor.ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id,
            edit_token,
            expected_rev: opened.revision_id,
            save_kind,
            content: json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":nodes}]}),
        }).unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
        PublishedRevision {
            doc_id: target.doc_id,
            revision_id: result.revision_id,
        }
    }

    fn reopen_read_only(&mut self) {
        self.vault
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
        // Đóng mọi tay cầm của kho, kể cả trong bộ soạn thảo, rồi mở lại.
        let other = TempDir::new();
        let empty = Vault::open(&other.0).unwrap();
        self.editor = Editor::new(empty.clone());
        self.vault = empty;
        self.vault = Vault::open(&self._dir.0).unwrap();
        assert!(self.vault.is_read_only());
    }

    fn fork_version(&self, source: PublishedRevision, now: i64) -> PublishedRevision {
        let version = ver_create(
            &self.vault,
            VerCreateReq {
                op_id: OpId::new(),
                context_id: self.context_id,
                doc_id: source.doc_id,
                expected_rev: source.revision_id,
                source_revision_id: Some(source.revision_id),
                label: None,
            },
            now,
        )
        .unwrap();
        PublishedRevision {
            doc_id: source.doc_id,
            revision_id: version.revision_id,
        }
    }

    fn attach_doc(&self, chapter: ChapterId, language: &str) -> DocId {
        self.vault
            .write(DbFile::Workspace, |tx| {
                let doc = create_doc(
                    tx,
                    EdDocCreateReq {
                        op_id: OpId::new(),
                        context_id: self.context_id,
                        volume_id: None,
                        title: String::new(),
                        doc_kind: DocKind::Prose,
                        language_tag: language.into(),
                    },
                )?
                .doc_id;
                tx.execute(
                    "INSERT INTO chapter_docs (context_id, chapter_id, doc_id, role_code)
                 VALUES (?1, ?2, ?3, 'translation')",
                    params![
                        self.context_id.to_bytes(),
                        chapter.to_bytes(),
                        doc.to_bytes()
                    ],
                )?;
                Ok(doc)
            })
            .unwrap()
    }

    fn scope<'a>(
        &self,
        chapter_id: ChapterId,
        target_id: Uuid,
        language_tag: &'a str,
    ) -> PublicationScope<'a> {
        PublicationScope {
            context_id: self.context_id,
            chapter_id,
            target_id,
            language_tag,
        }
    }

    fn confirm(&self, scope: PublicationScope<'_>, stage: &str, rev: PublishedRevision) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                confirm_progress(
                    tx,
                    &ConfirmProgress {
                        progress_id: None,
                        context_id: scope.context_id,
                        chapter_id: scope.chapter_id,
                        language_tag: scope.language_tag,
                        stage_code: stage,
                        doc_id: Some(rev.doc_id),
                        revision_id: Some(rev.revision_id),
                        now: 10,
                    },
                )
            })
            .unwrap();
    }

    fn unbound(&self, publication: Uuid) -> Option<bool> {
        self.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn
                    .query_row(
                        "SELECT unbound FROM pub_records WHERE publication_id = ?1",
                        [publication.as_bytes()],
                        |row| row.get(0),
                    )
                    .optional()?)
            })
            .unwrap()
    }

    fn default_target(&self) -> Option<Uuid> {
        self.vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn
                    .query_row(
                        "SELECT target_id FROM pub_targets WHERE story_id = ?1 AND is_default = 1",
                        [self.story_id.to_bytes()],
                        |row| Ok(Uuid::from_bytes(row.get(0)?)),
                    )
                    .optional()?)
            })
            .unwrap()
    }

    fn summary(&self, target: Uuid, language: &str) -> ProgressSummary {
        summarize_progress(&self.vault, self.context_id, language, target).unwrap()
    }

    // V0 chưa có ca dùng gỡ và đăng lại. Ghi hàng như DDL với ID cố định để kiểm phá hòa.
    fn append_publication(
        &self,
        scope: PublicationScope<'_>,
        id: u128,
        replaces: Option<Uuid>,
        kind: &str,
        now: i64,
        revision: Option<PublishedRevision>,
    ) -> Uuid {
        let id = Uuid::from_u128(id);
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO pub_records (publication_id, context_id, chapter_id, target_id,
                        language_tag, record_kind, replaces_publication_id, published_utc_ms, unbound)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![
                        id.as_bytes(), scope.context_id.to_bytes(), scope.chapter_id.to_bytes(),
                        scope.target_id.as_bytes(), scope.language_tag, kind,
                        replaces.as_ref().map(Uuid::as_bytes), now,
                        kind != "unpublish" && revision.is_none(),
                    ],
                )?;
                if let Some(revision) = revision {
                    tx.execute(
                        "INSERT INTO pub_record_revisions (publication_id, position, doc_id, revision_id)
                         VALUES (?1, 0, ?2, ?3)",
                        params![id.as_bytes(), revision.doc_id.to_bytes(), revision.revision_id.as_bytes()],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        id
    }

    fn publication_ids(&self, scope: PublicationScope<'_>) -> Vec<Uuid> {
        list_publications(&self.vault, scope)
            .unwrap()
            .into_iter()
            .map(|publication| publication.publication_id)
            .collect()
    }
}

// Nghiệm thu P-M24: dựng 60/48/32 và 16 Chương chờ bằng các ca dùng N2 và M9.
#[test]
fn counts_the_specified_progress_and_backlog() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let mut backlog = Vec::new();
    for i in 0..60 {
        let (chapter, rev) = f.chapter();
        let scope = f.scope(chapter, target, "vi");
        f.confirm(scope, "draft_done", rev);
        if i < 48 {
            f.confirm(scope, "edited", rev);
            confirm_readiness(&f.vault, scope, rev, 15).unwrap();
            if i < 32 {
                record_publication(&f.vault, scope, &[rev], 20).unwrap();
            } else {
                backlog.push(chapter);
            }
        }
    }
    assert_eq!(
        f.summary(target, "vi"),
        ProgressSummary {
            draft_done: 60,
            edited: 48,
            published: 32,
            backlog,
            pending_updates: Vec::new(),
            unbound_publications: Vec::new(),
        }
    );
}

// Nghiệm thu P-M37: các mốc cao hơn góp vào mức đã đạt, lần chưa gắn vẫn tính đã đăng.
#[test]
fn counts_reached_stages_and_the_unbound_publication_in_the_sixty_chapter_story() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let mut unbound = Vec::new();
    let mut backlog = Vec::new();
    for i in 1..=60 {
        let (chapter, rev) = f.chapter();
        let scope = f.scope(chapter, target, "vi");
        match i {
            1 => f.confirm(scope, "published", rev),
            2 => {
                f.confirm(scope, "edited", rev);
                unbound.push(record_publication(&f.vault, scope, &[], 20).unwrap());
            }
            3..=32 => {
                record_publication(&f.vault, scope, &[rev], 20).unwrap();
            }
            33..=48 => {
                confirm_readiness(&f.vault, scope, rev, 15).unwrap();
                backlog.push(chapter);
            }
            _ => f.confirm(scope, "draft_done", rev),
        }
    }
    assert_eq!(
        f.summary(target, "vi"),
        ProgressSummary {
            draft_done: 60,
            edited: 48,
            published: 32,
            backlog,
            unbound_publications: unbound,
            ..ProgressSummary::default()
        }
    );
}

// Nghiệm thu P-M37: mốc xác nhận thẳng đủ để tính đã đăng khi chưa có lịch sử.
#[test]
fn counts_a_current_published_marker_without_publication_records() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    f.confirm(scope, "published", rev);
    assert!(list_publications(&f.vault, scope).unwrap().is_empty());
    assert_eq!(f.summary(target, "vi").published, 1);
    assert_eq!(f.summary(target, "en").published, 0);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let progress = current_progress(tx, f.context_id, chapter, "vi")?;
            crate::foundation::n2_library::revoke_progress(tx, progress[0].progress_id, 20)
        })
        .unwrap();
    assert_eq!(f.summary(target, "vi"), ProgressSummary::default());
}

// Nghiệm thu P-M37: trạng thái ở đích theo giờ của lần đăng, gỡ hoặc đăng lại.
#[test]
fn counts_the_latest_publication_kind_at_the_requested_target() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let other_target = create_target(&f.vault, f.story_id, "Đích khác", 4).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let published = record_publication(&f.vault, scope, &[rev], 20).unwrap();
    assert_eq!(f.summary(target, "vi").published, 1);
    assert_eq!(f.summary(other_target, "vi").published, 0);
    let next = f.save(rev.doc_id, "Bản mới");
    confirm_readiness(&f.vault, scope, next, 30).unwrap();
    assert_eq!(f.summary(target, "vi").pending_updates, vec![chapter]);

    // V0 chưa có ca dùng gỡ và đăng lại, nên dựng các hàng đã commit theo DDL.
    let append_record = |replaces: Uuid, kind: &str, now: i64, unbound: bool| {
        let id = Uuid::new_v4();
        f.vault.write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO pub_records (publication_id, context_id, chapter_id, target_id,
                    language_tag, record_kind, replaces_publication_id, published_utc_ms, unbound, recorded_utc_ms, tz_offset_min)
                 SELECT ?1, context_id, chapter_id, target_id, language_tag, ?2, publication_id, ?3, ?4, ?3, 0
                 FROM pub_records WHERE publication_id = ?5",
                params![id.as_bytes(), kind, now, unbound, replaces.as_bytes()],
            )?;
            Ok(())
        }).unwrap();
        id
    };
    let removed = append_record(published, "unpublish", 40, false);
    let summary = f.summary(target, "vi");
    assert_eq!(summary.published, 0);
    assert!(summary.pending_updates.is_empty());
    assert!(summary.backlog.is_empty());

    let republished = append_record(removed, "republish", 50, true);
    append_record(published, "unpublish", 45, false);
    let summary = f.summary(target, "vi");
    assert_eq!(summary.published, 1);
    assert_eq!(summary.unbound_publications, vec![republished]);
    assert!(summary.pending_updates.is_empty());
    assert_eq!(f.summary(other_target, "vi").published, 0);
    assert_eq!(
        list_publications(&f.vault, scope).unwrap()[0].publication_id,
        republished
    );

    bind_publication(&f.vault, republished, &[rev], 60).unwrap();
    let summary = f.summary(target, "vi");
    assert_eq!(summary.published, 1);
    assert!(summary.unbound_publications.is_empty());
    assert_eq!(summary.pending_updates, vec![chapter]);
}

// Nghiệm thu P-M39: lần đăng lại cùng giờ với lần gỡ được đếm với cả hai thứ tự ID.
#[test]
fn counts_same_millisecond_republication_in_both_id_orders() {
    for (removed_id, republished_id) in [(200, 10), (10, 200)] {
        let f = Fixture::new();
        let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
        let (chapter, rev) = f.chapter();
        let scope = f.scope(chapter, target, "vi");
        let published = f.append_publication(scope, 50, None, "publish", 10, Some(rev));
        let removed =
            f.append_publication(scope, removed_id, Some(published), "unpublish", 30, None);
        let republished =
            f.append_publication(scope, republished_id, Some(removed), "republish", 30, None);

        assert_eq!(
            f.summary(target, "vi").published,
            1,
            "unpublish ID {removed_id}"
        );
        assert_eq!(f.publication_ids(scope), [republished, published]);
    }
}

// Nghiệm thu P-M39: Ready v3 hiện chờ cập nhật sau khi đăng lại và gắn đúng v2.
#[test]
fn shows_pending_update_after_same_millisecond_bound_republication() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let published = record_publication(&f.vault, scope, &[rev], 10).unwrap();
    let next = f.save(rev.doc_id, "Bản v3");
    confirm_readiness(&f.vault, scope, next, 20).unwrap();
    let removed = f.append_publication(scope, 200, Some(published), "unpublish", 30, None);
    f.append_publication(scope, 10, Some(removed), "republish", 30, Some(rev));

    assert_eq!(f.summary(target, "vi").pending_updates, vec![chapter]);
}

// Nghiệm thu P-M39: độ sâu đứng trước ID, còn hai hàng cùng độ sâu so theo ID.
#[test]
fn lists_replacement_before_two_same_millisecond_roots() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, _) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let b = f.append_publication(scope, 300, None, "publish", 30, None);
    let c = f.append_publication(scope, 200, None, "publish", 30, None);
    let a = f.append_publication(scope, 100, Some(b), "republish", 30, None);

    assert_eq!(f.publication_ids(scope), [a, b, c]);
}

// Nghiệm thu P-M39: hai chuỗi độc lập phá hòa bằng ID ở từng độ sâu, ổn định qua hai lần đọc.
#[test]
fn orders_independent_same_millisecond_chains_by_id_at_equal_depth() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, _) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let first = f.append_publication(scope, 300, None, "publish", 30, None);
    let second = f.append_publication(scope, 200, None, "publish", 30, None);
    let first_replacement = f.append_publication(scope, 10, Some(first), "republish", 30, None);
    let second_replacement = f.append_publication(scope, 20, Some(second), "republish", 30, None);

    let expected = [second_replacement, first_replacement, first, second];
    assert_eq!(f.publication_ids(scope), expected);
    assert_eq!(f.publication_ids(scope), expected);
}

// Nghiệm thu P-M39: giữ mắt xích gỡ để xếp lịch sử và các lần chưa gắn bản.
#[test]
fn orders_by_transitive_depth_through_same_millisecond_unpublication() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, _) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let published = f.append_publication(scope, 50, None, "publish", 30, None);
    let removed = f.append_publication(scope, 200, Some(published), "unpublish", 30, None);
    let republished = f.append_publication(scope, 10, Some(removed), "republish", 30, None);
    let branch = f.append_publication(scope, 100, Some(published), "republish", 30, None);
    let later = f.append_publication(scope, 1, Some(published), "republish", 40, None);

    let expected = [later, republished, branch, published];
    assert_eq!(f.summary(target, "vi").unbound_publications, expected);
    assert_eq!(f.publication_ids(scope), expected);
}

// Nghiệm thu P-M39: chuỗi vòng của gói sửa tay dừng và mỗi sự kiện chỉ xuất hiện một lần.
#[test]
fn returns_finite_order_for_same_millisecond_replacement_cycle() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, _) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let first = f.append_publication(scope, 10, None, "publish", 30, None);
    let second = f.append_publication(scope, 20, Some(first), "republish", 30, None);
    let root = f.append_publication(scope, 30, None, "publish", 30, None);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE pub_records SET replaces_publication_id = ?1 WHERE publication_id = ?2",
                params![second.as_bytes(), first.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    assert_eq!(f.publication_ids(scope), [second, first, root]);
}

// Nghiệm thu P-M24: Chương 8/v2 đã đăng, v3 chờ cập nhật; v2 vẫn mở qua đúng revision.
#[test]
fn reports_an_update_separately_and_keeps_the_published_revision() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    for _ in 0..7 {
        f.chapter();
    }
    let (chapter, v1) = f.chapter();
    let v2 = f.fork_version(v1, 10);
    let scope = f.scope(chapter, target, "vi");
    let publication = record_publication(&f.vault, scope, &[v2], 20).unwrap();
    let v3 = f.fork_version(v2, 25);
    let ready = confirm_readiness(&f.vault, scope, v3, 30).unwrap();
    let summary = f.summary(target, "vi");
    assert_eq!(summary.pending_updates, vec![chapter]);
    assert!(summary.backlog.is_empty());
    assert_eq!(
        list_publications(&f.vault, scope).unwrap(),
        vec![Publication {
            publication_id: publication,
            published_utc_ms: 20,
            recorded_utc_ms: Some(20),
            tz_offset_min: Some(0),
            published_link: None,
            revisions: Some(vec![v2]),
            number: RecordedNumber {
                series: Some("main".into()),
                chapter_no: Some(8),
                series_name: None,
            },
        }]
    );
    revoke_readiness(&f.vault, ready, 35).unwrap();
    let after = f.summary(target, "vi");
    assert_eq!(after.published, 1);
    assert!(after.pending_updates.is_empty());
    f.vault
        .read(DbFile::Workspace, |conn| {
            let retained: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM pub_readiness WHERE progress_id = ?1 AND target_id = ?2)",
            params![ready.as_bytes(), target.as_bytes()],
            |row| row.get(0),
        )?;
            assert!(retained);
            Ok(())
        })
        .unwrap();
}

// Duyệt P-M24 B1: mốc cũ, bằng hoặc khác Doc không đủ để báo bản cập nhật.
#[test]
fn requires_ready_to_be_newer_than_the_published_revision_of_its_doc() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, v1) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let v2 = f.fork_version(v1, 10);
    let v3 = f.fork_version(v2, 9);
    let other_doc = f.attach_doc(chapter, "vi");
    let other = f.save(other_doc, "Doc đăng trước trong danh sách");
    confirm_readiness(&f.vault, scope, v2, 15).unwrap();
    record_publication(&f.vault, scope, &[other, v3], 25).unwrap();
    let summary = f.summary(target, "vi");
    assert_eq!(summary.published, 1);
    assert!(summary.backlog.is_empty());
    assert!(summary.pending_updates.is_empty(), "{summary:?}");

    confirm_readiness(&f.vault, scope, v3, 30).unwrap();
    assert!(f.summary(target, "vi").pending_updates.is_empty());

    f.save(v3.doc_id, "Sửa một đoạn");
    let newer = f.save(v3.doc_id, "Sửa đoạn nữa");
    confirm_readiness(&f.vault, scope, newer, 35).unwrap();
    assert_eq!(f.summary(target, "vi").pending_updates, vec![chapter]);

    record_publication(&f.vault, scope, &[newer], 40).unwrap();
    assert!(f.summary(target, "vi").pending_updates.is_empty());
    record_publication(&f.vault, scope, &[v3], 45).unwrap();
    assert!(f.summary(target, "vi").pending_updates.is_empty());

    let additional_doc = f.attach_doc(chapter, "vi");
    let additional = f.save(additional_doc, "Chưa có bản đối chiếu");
    confirm_readiness(&f.vault, scope, additional, 50).unwrap();
    assert!(f.summary(target, "vi").pending_updates.is_empty());
}

// Duyệt P-M24 B3: dọn tự lưu giữa hai mốc nghiệp vụ vẫn giữ thứ tự cập nhật.
#[test]
fn keeps_a_pending_update_after_pruning_intermediate_autosaves() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, published) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let publication = record_publication(&f.vault, scope, &[published], 20).unwrap();
    let defaults: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    let limit = defaults["lich_su"]["moc_ky_thuat_so_luong"]["gia_tri"]
        .as_integer()
        .unwrap();
    let oldest = f.save_as(published.doc_id, "Tự lưu đầu tiên", SaveKind::Auto);
    for index in 1..=limit {
        f.save_as(published.doc_id, &format!("Tự lưu {index}"), SaveKind::Auto);
    }
    let ready = f.save(published.doc_id, "Mốc sẵn sàng đăng");
    let progress_id = confirm_readiness(&f.vault, scope, ready, 40).unwrap();
    let before = f.summary(target, "vi");
    assert_eq!(before.published, 1);
    assert_eq!(before.pending_updates, vec![chapter]);

    let cleanup = prune_history(&f.vault, SystemClock::default().utc_now_ms().unwrap()).unwrap();
    assert_eq!(cleanup.revisions_deleted, 1);
    let list = ver_list(
        &f.vault,
        VerListReq {
            context_id: f.context_id,
            doc_id: ready.doc_id,
        },
    )
    .unwrap();
    assert!(
        list.revisions
            .iter()
            .all(|rev| rev.revision_id != oldest.revision_id)
    );
    let retained_versions: Vec<_> = list
        .revisions
        .iter()
        .filter(|rev| [published.revision_id, ready.revision_id].contains(&rev.revision_id))
        .map(|rev| rev.version_id)
        .collect();
    assert_eq!(retained_versions.len(), 2);
    assert_eq!(retained_versions[0], retained_versions[1]);
    let comparison = ver_compare(
        &f.vault,
        VerCompareReq {
            context_id: f.context_id,
            doc_id: ready.doc_id,
            before_revision_id: published.revision_id,
            after_revision_id: ready.revision_id,
        },
    )
    .unwrap();
    assert_eq!(comparison.changed.len(), 1);
    let progress = f
        .vault
        .read(DbFile::Workspace, |conn| {
            current_progress(conn, f.context_id, chapter, "vi")
        })
        .unwrap();
    assert!(progress.iter().any(|row| row.progress_id == progress_id
        && row.stage_code == "ready"
        && row.revision_id == Some(ready.revision_id)));
    assert_eq!(
        list_publications(&f.vault, scope).unwrap()[0].publication_id,
        publication
    );
    assert_eq!(f.summary(target, "vi"), before);
}

// Duyệt P-M24 B3: thứ tự cùng phiên bản dùng được với giờ UTC trùng hoặc lùi.
#[test]
fn orders_same_version_updates_when_utc_is_equal_or_moves_backwards() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, initial) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    let mut parent = initial.revision_id;
    let [first, same_time, earlier_time] = [100, 100, 99].map(|now| {
        let result = ver_restore(
            &f.editor,
            VerRestoreReq {
                op_id: OpId::new(),
                context_id: f.context_id,
                doc_id: initial.doc_id,
                expected_rev: parent,
                source_revision_id: initial.revision_id,
            },
            now,
        )
        .unwrap();
        parent = result.revision_id;
        PublishedRevision {
            doc_id: initial.doc_id,
            revision_id: parent,
        }
    });

    record_publication(&f.vault, scope, &[first], 110).unwrap();
    confirm_readiness(&f.vault, scope, first, 120).unwrap();
    assert!(f.summary(target, "vi").pending_updates.is_empty());
    confirm_readiness(&f.vault, scope, same_time, 125).unwrap();
    assert_eq!(f.summary(target, "vi").pending_updates, vec![chapter]);
    confirm_readiness(&f.vault, scope, earlier_time, 130).unwrap();
    assert_eq!(f.summary(target, "vi").pending_updates, vec![chapter]);

    record_publication(&f.vault, scope, &[earlier_time], 140).unwrap();
    confirm_readiness(&f.vault, scope, same_time, 150).unwrap();
    assert!(f.summary(target, "vi").pending_updates.is_empty());
}

// Duyệt P-M24 B2: cất Quyển rút tiến độ và kho, giữ lịch sử đăng; khôi phục trả lại các nhóm.
#[test]
fn archives_and_restores_volume_progress_without_changing_publication_history() {
    let f = Fixture::new();
    let volume = f.volume();
    let (published, first) = f.chapter_in(Some(volume));
    let (unpublished, second) = f.chapter_in(Some(volume));
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    let published_scope = f.scope(published, target, "vi");
    for (chapter, revision) in [(published, first), (unpublished, second)] {
        let scope = f.scope(chapter, target, "vi");
        f.confirm(scope, "draft_done", revision);
        f.confirm(scope, "edited", revision);
        confirm_readiness(&f.vault, scope, revision, 15).unwrap();
    }
    record_publication(&f.vault, published_scope, &[first], 20).unwrap();
    let update = f.fork_version(first, 22);
    confirm_readiness(&f.vault, published_scope, update, 24).unwrap();
    let active = f.summary(target, "vi");
    assert_eq!(
        (active.draft_done, active.edited, active.published),
        (2, 2, 1)
    );
    assert_eq!(active.backlog, vec![unpublished]);
    assert_eq!(active.pending_updates, vec![published]);
    let history = list_publications(&f.vault, published_scope).unwrap();
    assert_eq!(history[0].revisions, Some(vec![first]));

    let deletion = lib_volume_delete(
        &f.vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            volume_id: volume,
            context_id: Some(f.context_id),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        },
        25,
    )
    .unwrap();
    assert!(deletion.archived);
    assert_eq!(
        f.summary(target, "vi"),
        ProgressSummary {
            published: 1,
            ..ProgressSummary::default()
        }
    );
    assert_eq!(
        list_publications(&f.vault, published_scope).unwrap(),
        history
    );

    let restoration = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: volume.0,
        reason: None,
        now: 30,
    };
    f.vault
        .write(DbFile::Workspace, |tx| {
            restore(tx, &restoration, |_, _| Ok(()))
        })
        .unwrap();
    assert_eq!(f.summary(target, "vi"), active);
    assert_eq!(
        list_publications(&f.vault, published_scope).unwrap(),
        history
    );
}

// Nghiệm thu P-M24: ghi lần đăng đã xác nhận dù tác giả chưa chọn bản.
#[test]
fn records_a_confirmed_publication_without_a_revision() {
    let f = Fixture::new();
    let (chapter, _) = f.chapter();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let scope = f.scope(chapter, target, "vi");
    let publication = record_publication(&f.vault, scope, &[], 20).unwrap();
    assert_eq!(f.unbound(publication), Some(true));
    let summary = f.summary(target, "vi");
    assert_eq!(summary.published, 1);
    assert_eq!(summary.unbound_publications, vec![publication]);
}

// Quyết định TL P-M24: chờ gắn bản mới nhất; gắn lần cũ giữ mốc đại diện mới hơn.
#[test]
fn latest_unbound_publication_defers_updates_and_old_binding_keeps_n2_marker() {
    for bind_ready in [false, true] {
        let f = Fixture::new();
        let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
        let (chapter, v1) = f.chapter();
        let scope = f.scope(chapter, target, "vi");
        let v2 = f.fork_version(v1, 10);
        let v3 = f.fork_version(v2, 12);
        let old = record_publication(&f.vault, scope, &[], 15).unwrap();
        record_publication(&f.vault, scope, &[v2], 20).unwrap();
        let latest = record_publication(&f.vault, scope, &[], 25).unwrap();
        confirm_readiness(&f.vault, scope, v3, 26).unwrap();
        assert_eq!(
            f.summary(target, "vi"),
            ProgressSummary {
                draft_done: 1,
                edited: 1,
                published: 1,
                unbound_publications: vec![latest, old],
                ..ProgressSummary::default()
            }
        );

        let bound = if bind_ready { v3 } else { v2 };
        bind_publication(&f.vault, latest, &[bound], 30).unwrap();
        let after_latest = f.summary(target, "vi");
        assert_eq!(after_latest.unbound_publications, vec![old]);
        assert_eq!(
            after_latest.pending_updates,
            if bind_ready { vec![] } else { vec![chapter] }
        );
        bind_publication(&f.vault, old, &[v1], 35).unwrap();
        assert_eq!(
            f.summary(target, "vi"),
            ProgressSummary {
                unbound_publications: vec![],
                ..after_latest
            }
        );
        let published = f
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(current_progress(conn, f.context_id, chapter, "vi")?
                    .into_iter()
                    .find(|row| row.stage_code == "published"))
            })
            .unwrap()
            .unwrap();
        assert_eq!(published.revision_id, Some(bound.revision_id));
    }
}

// Nghiệm thu P-M37: gắn bản giữ thứ tự lịch sử, lấy Doc main làm mốc và hết báo chưa gắn.
#[test]
fn binds_exact_revisions_to_the_existing_publication_atomically() {
    let f = Fixture::new();
    let (chapter, first) = f.chapter();
    let second_doc = f.attach_doc(chapter, "vi");
    let second = f.save(second_doc, "Phần hai");
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let scope = f.scope(chapter, target, "vi");
    let publication = record_publication(&f.vault, scope, &[], 20).unwrap();
    let revisions = [second, first];
    assert_eq!(
        f.summary(target, "vi").unbound_publications,
        vec![publication]
    );

    f.vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "CREATE TRIGGER reject_second_revision BEFORE INSERT ON pub_record_revisions
             WHEN (SELECT count(*) FROM pub_record_revisions WHERE publication_id = NEW.publication_id) = 1
             BEGIN SELECT RAISE(ABORT, 'test second revision'); END;",
        )?;
        Ok(())
    }).unwrap();
    let failure = bind_publication(&f.vault, publication, &revisions, 30);
    let error = failure.expect_err("The second insert must hit the trigger");
    assert_eq!(error.code, "db.integrity");
    assert_eq!(error.detail.as_deref(), Some("test second revision"));
    assert_eq!(f.unbound(publication), Some(true));
    f.vault
        .write(DbFile::Workspace, |tx| {
            let count: i64 =
                tx.query_row("SELECT count(*) FROM pub_record_revisions", [], |row| {
                    row.get(0)
                })?;
            assert_eq!(count, 0);
            assert!(current_progress(tx, scope.context_id, chapter, "vi")?.is_empty());
            tx.execute_batch("DROP TRIGGER reject_second_revision")?;
            Ok(())
        })
        .unwrap();

    bind_publication(&f.vault, publication, &revisions, 30).unwrap();
    assert_eq!(f.unbound(publication), Some(false));
    let summary = f.summary(target, "vi");
    assert_eq!(summary.published, 1);
    assert!(summary.unbound_publications.is_empty());
    assert_eq!(
        list_publications(&f.vault, scope).unwrap(),
        vec![Publication {
            publication_id: publication,
            published_utc_ms: 20,
            recorded_utc_ms: Some(20),
            tz_offset_min: Some(0),
            published_link: None,
            revisions: Some(revisions.to_vec()),
            number: RecordedNumber {
                series: Some("main".into()),
                chapter_no: Some(1),
                series_name: None,
            },
        }]
    );
    f.vault
        .read(DbFile::Workspace, |conn| {
            let progress = current_progress(conn, scope.context_id, chapter, "vi")?;
            assert_eq!(progress.len(), 1);
            assert_eq!(progress[0].stage_code, "published");
            assert_eq!(progress[0].revision_id, Some(first.revision_id));
            assert_eq!(progress[0].confirmed_utc_ms, 30);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M24: lượt chọn B lỗi sau khi bỏ cờ A phải giữ A; lượt thành công bỏ cờ A.
#[test]
fn switches_the_default_target_in_one_transaction() {
    let f = Fixture::new();
    let a = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let b = create_target(&f.vault, f.story_id, "B", 4).unwrap();
    assert_eq!(f.default_target(), Some(a));
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER reject_default AFTER UPDATE OF is_default ON pub_targets
             WHEN NEW.is_default = 1
             BEGIN
                SELECT CASE WHEN (SELECT count(*) FROM pub_targets WHERE is_default = 1) = 1
                  THEN RAISE(ABORT, 'test default after clearing previous') END;
             END;",
            )?;
            Ok(())
        })
        .unwrap();
    let failure = set_default_target(&f.vault, b);
    let error = failure.expect_err("Promoting B must hit the trigger after clearing A");
    assert_eq!(error.code, "db.integrity");
    assert_eq!(
        error.detail.as_deref(),
        Some("test default after clearing previous")
    );
    assert_eq!(f.default_target(), Some(a));
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch("DROP TRIGGER reject_default")?;
            Ok(())
        })
        .unwrap();
    set_default_target(&f.vault, b).unwrap();
    assert_eq!(f.default_target(), Some(b));
    rename_target(&f.vault, b, "Đích B").unwrap();
    assert_eq!(
        default_target(&f.vault, f.story_id).unwrap(),
        Some(PublicationTarget {
            target_id: b,
            name: "Đích B".to_owned(),
        })
    );
}

// Nghiệm thu P-M24: một Chương có thể đồng thời đã đăng en và chờ đăng vi.
#[test]
fn keeps_progress_and_publications_separate_by_language() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 3).unwrap();
    let (chapter, vi) = f.chapter();
    let en_doc = f.attach_doc(chapter, "en");
    let en = f.save(en_doc, "English");
    let vi_scope = f.scope(chapter, target, "vi");
    let en_scope = f.scope(chapter, target, "en");
    f.confirm(vi_scope, "draft_done", vi);
    confirm_readiness(&f.vault, vi_scope, vi, 15).unwrap();
    let before = f.summary(target, "vi");
    f.confirm(en_scope, "edited", en);
    record_publication(&f.vault, en_scope, &[en], 20).unwrap();
    assert_eq!(f.summary(target, "vi"), before);
    assert_eq!(
        (
            before.draft_done,
            before.edited,
            before.published,
            before.backlog.clone()
        ),
        (1, 1, 0, vec![chapter])
    );
    // P-G24 ca 3: hoa thường và biến thể vùng là cùng một ngôn ngữ.
    for same in ["VI", "vi-VN"] {
        assert_eq!(f.summary(target, same), before);
    }
    let en_summary = f.summary(target, "en");
    assert_eq!(
        (
            en_summary.draft_done,
            en_summary.edited,
            en_summary.published
        ),
        (1, 1, 1)
    );
}

// Nghiệm thu P-M24: tắt tính năng, giữ các số và lịch sử, mọi ca ghi báo module.off.
#[test]
fn keeps_reading_and_blocks_writes_when_the_feature_is_off() {
    let f = Fixture::new();
    let (chapter, rev) = f.chapter();
    let a = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let b = create_target(&f.vault, f.story_id, "B", 4).unwrap();
    let scope = f.scope(chapter, a, "vi");
    let publication = record_publication(&f.vault, scope, &[], 20).unwrap();
    let progress = confirm_readiness(&f.vault, scope, rev, 15).unwrap();
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let errors = [
        create_target(&f.vault, f.story_id, "C", 40).err(),
        rename_target(&f.vault, a, "Đổi tên").err(),
        set_default_target(&f.vault, b).err(),
        confirm_readiness(&f.vault, scope, rev, 40).err(),
        revoke_readiness(&f.vault, progress, 40).err(),
        record_publication(&f.vault, scope, &[rev], 40).err(),
        bind_publication(&f.vault, publication, &[rev], 40).err(),
    ];
    for error in errors {
        let error = error.expect("Publishing mutation must reject a disabled feature");
        assert_eq!(error.code, "module.off");
        assert_eq!(error.detail.as_deref(), Some("lib.pub"));
    }
    assert_eq!(f.summary(a, "vi").unbound_publications, vec![publication]);
    assert_eq!(
        list_publications(&f.vault, scope).unwrap()[0].revisions,
        None
    );
}

// Duyệt P-M24: bật lại ở Quyển cho thao tác mốc theo nơi Chương đang đặt.
#[test]
fn re_enables_chapter_writes_in_a_volume_with_its_own_setting() {
    let f = Fixture::new();
    let volume = f.volume();
    let (in_volume, volume_rev) = f.chapter_in(Some(volume));
    let (outside, story_rev) = f.chapter();
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    let volume_scope = f.scope(in_volume, target, "vi");
    let story_scope = f.scope(outside, target, "vi");

    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let error = confirm_readiness(&f.vault, volume_scope, volume_rev, 15).unwrap_err();
    assert_eq!(error.code, "module.off");
    f.set_enabled(ScopeTarget::Volume(volume), true);
    confirm_readiness(&f.vault, volume_scope, volume_rev, 20).unwrap();
    let error = confirm_readiness(&f.vault, story_scope, story_rev, 20).unwrap_err();
    assert_eq!(error.code, "module.off");
    let error = rename_target(&f.vault, target, "Đổi tên").unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(f.summary(target, "vi").backlog, vec![in_volume]);

    f.set_enabled(ScopeTarget::Story(f.story_id), true);
    confirm_readiness(&f.vault, story_scope, story_rev, 25).unwrap();
    rename_target(&f.vault, target, "Đích mới").unwrap();
    assert_eq!(f.summary(target, "vi").backlog, vec![in_volume, outside]);
}

// Nghiệm thu P-A38 ca 7 và B5 của #332: M9 ghi nghiệp vụ sau khi phục hồi Doc.
#[test]
fn p_a38_reports_pending_update_for_same_version_after_restore() {
    use crate::foundation::n1_vault::rebuild::{
        capture_story, restore_package_fixture, write_pruned_pair,
    };

    let source = Fixture::new();
    let (chapter, original) = source.chapter();
    let [r1, r2] = write_pruned_pair(
        &source.vault,
        DocTarget {
            context_id: source.context_id,
            doc_id: original.doc_id,
        },
    );
    assert!(r2 < r1);
    let package_root = TempDir::new();
    let package = capture_story(&source.vault, &package_root.0, source.story_id);
    let root = TempDir::new();
    let (_, restored) = restore_package_fixture(&package.directory, &root.0);
    let target = create_target(&restored, source.story_id, "Đích", 3).unwrap();
    let scope = source.scope(chapter, target, "vi");
    let revisions = ver_list(
        &restored,
        VerListReq {
            context_id: source.context_id,
            doc_id: original.doc_id,
        },
    )
    .unwrap()
    .revisions;
    let published = revisions
        .iter()
        .find(|revision| revision.revision_id == r1)
        .unwrap();
    let ready = revisions
        .iter()
        .find(|revision| revision.revision_id == r2)
        .unwrap();
    assert_eq!(published.version_id, ready.version_id);
    assert!(published.saved_utc_ms > ready.saved_utc_ms);
    record_publication(
        &restored,
        scope,
        &[PublishedRevision {
            doc_id: original.doc_id,
            revision_id: r1,
        }],
        20,
    )
    .unwrap();
    confirm_readiness(
        &restored,
        scope,
        PublishedRevision {
            doc_id: original.doc_id,
            revision_id: r2,
        },
        40,
    )
    .unwrap();
    let summary = summarize_progress(&restored, source.context_id, "vi", target).unwrap();
    assert_eq!(summary.published, 1);
    assert_eq!(summary.pending_updates, [chapter]);
}
mod b55;
mod b88;
mod codec;
mod g22;
mod g24;
mod g61;
mod g88;
mod k43;
mod m80;
mod moved;

// Nghiệm thu P-E09: mốc còn trong kho, bản cũ, thứ tự ghi và đọc khi tắt.
#[test]
fn story_progress_snapshot() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, "vi");
    confirm_readiness(&f.vault, scope, rev, 10).unwrap();
    let read = || {
        commands::pub_story_progress_get(
            &f.vault,
            commands::PubStoryProgressGetReq {
                context_id: f.context_id,
            },
        )
        .unwrap()
    };
    let first = read();
    assert!(first.enabled);
    assert_eq!(
        first
            .readiness
            .iter()
            .map(|r| r.chapter_id)
            .collect::<Vec<_>>(),
        f.summary(target, "vi").backlog
    );
    let a = record_publication(&f.vault, scope, &[rev], 20).unwrap();
    let next = f.save(rev.doc_id, "Viết tiếp");
    confirm_readiness(&f.vault, scope, next, 25).unwrap();
    assert_eq!(
        read()
            .readiness
            .iter()
            .map(|r| r.chapter_id)
            .collect::<Vec<_>>(),
        f.summary(target, "vi").pending_updates
    );
    let b = record_publication(&f.vault, scope, &[next], 30).unwrap();
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let page = read();
    assert!(!page.enabled);
    assert_eq!(
        page.records
            .iter()
            .map(|r| r.publication_id)
            .collect::<Vec<_>>(),
        [a, b]
    );
    assert!(page.readiness.is_empty());
    let revisions = &page.chapters[0].revisions;
    assert!(
        revisions
            .iter()
            .any(|r| r.revision_id == rev.revision_id && !r.pickable && r.version_no == 1)
    );
    assert!(revisions.last().unwrap().pickable);
}

// Nghiệm thu P-E09: tính cả chi phí lịch sử khi mọi Chương có mốc.
#[test]
fn story_progress_query_count() {
    compare_story_reads(10);
}

#[test]
#[ignore = "3000 chapters, timing only"]
fn story_progress_timing() {
    compare_story_reads(3000);
}

fn compare_story_reads(size: usize) {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let fill = || {
        let (ch, rev) = f.chapter();
        confirm_readiness(&f.vault, f.scope(ch, target, "vi"), rev, 10).unwrap();
    };
    let measure = |size| {
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        let start = std::time::Instant::now();
        let page = f
            .vault
            .read(DbFile::Workspace, |conn| {
                conn.authorizer(Some(move |ctx: AuthContext<'_>| {
                    if matches!(ctx.action, AuthAction::Select) {
                        seen.fetch_add(1, Ordering::Relaxed);
                    }
                    Authorization::Allow
                }))?;
                let result = snapshot::read(conn, f.context_id);
                conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
                result
            })
            .unwrap();
        let total = count.load(Ordering::Relaxed);
        eprintln!("{size}: {:?}, {total} SELECT", start.elapsed());
        assert_eq!(page.chapters.len(), size);
        assert_eq!(page.readiness.len(), size);
        total
    };
    for _ in 0..5 {
        fill()
    }
    let small = measure(5);
    for _ in 5..size {
        fill()
    }
    assert_eq!(measure(size), small);
}

// Nghiệm thu P-E09: chỉ phiên bản Doc chính đúng ngôn ngữ mới được chọn.
#[test]
fn progress_keeps_empty_rows_and_excludes_archived_chapters() {
    let f = Fixture::new();
    let (missing, rev) = f.chapter();
    let (foreign, other) = f.chapter();
    let volume = f.volume();
    let (archived, _) = f.chapter_in(Some(volume));
    let blank = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            context_id: Some(f.context_id),
            volume_id: None,
        },
        5,
    )
    .unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM chapter_docs WHERE doc_id=?1",
                [rev.doc_id.to_bytes()],
            )?;
            tx.execute(
                "UPDATE docs SET language_tag='en' WHERE doc_id=?1",
                [other.doc_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    lib_volume_delete(
        &f.vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            volume_id: volume,
            context_id: Some(f.context_id),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        },
        10,
    )
    .unwrap();
    let page = commands::pub_story_progress_get(
        &f.vault,
        commands::PubStoryProgressGetReq {
            context_id: f.context_id,
        },
    )
    .unwrap();
    assert!(!page.chapters.iter().any(|c| c.chapter_id == archived));
    for id in [missing, foreign, blank.chapter_id] {
        let chapter = page.chapters.iter().find(|c| c.chapter_id == id).unwrap();
        assert_eq!(chapter.doc_id.is_none(), id == missing);
        assert!(chapter.revisions.is_empty());
    }
}
