use std::{num::NonZeroU32, sync::atomic::AtomicBool};

use rusqlite::params;
use uuid::Uuid;

use crate::{
    common::id::{ContextId, OpId, StoryId},
    foundation::{
        n1_vault::{jobs::JobPhase, storage::DbFile},
        n2_library::{LibStoryCreateReq, create_story_fixture},
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, Editor},
        n4_versions::{VerCompareReq, VerCreateReq, ver_compare, ver_create},
    },
};

use super::super::{SearchHit, run_search_index, start_search_rebuild};
use super::{
    BATCH_LIMIT, NOW, SearchQueryReq, SearchScope, Workspace, save, search_query, search_status,
    support::block_database_write,
};

const MOVED_TEXT: &str = "vệt chuyển";
const SHARED_TITLE: &str = "dấu chung";

pub(super) struct StoryContext {
    story: StoryId,
    pub(super) context: ContextId,
}

impl StoryContext {
    pub(super) fn new(workspace: &Workspace) -> Self {
        let vault = workspace.vault();
        let story = create_story_fixture(vault, LibStoryCreateReq { op_id: OpId::new() }, NOW)
            .unwrap()
            .story_id;
        let context = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'main'",
                    [story.to_bytes()],
                    |row| row.get(0).map(ContextId::from_bytes),
                )?)
            })
            .unwrap();
        Self { story, context }
    }

    pub(super) fn doc(&self, editor: &Editor, title: &str) -> DocTarget {
        let doc_id = editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                volume_id: None,
                title: title.into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        DocTarget {
            context_id: self.context,
            doc_id,
        }
    }

    pub(super) fn move_doc_to(&self, workspace: &Workspace, doc: DocTarget, to: &Self) {
        // TL #213: dùng SQL cho bước dời vì v0 chưa phát sự kiện dời giữa hai Truyện.
        workspace
            .vault()
            .write(DbFile::Workspace, |tx| {
                let keys = params![
                    doc.doc_id.to_bytes(),
                    self.context.to_bytes(),
                    to.context.to_bytes()
                ];
                assert_eq!(
                    tx.execute(
                        "INSERT INTO doc_version_tips
                 SELECT ?3, doc_id, version_id, revision_id FROM doc_version_tips
                 WHERE doc_id = ?1 AND context_id = ?2",
                        keys,
                    )?,
                    1
                );
                assert_eq!(tx.execute(
                "UPDATE doc_heads SET context_id = ?3 WHERE doc_id = ?1 AND context_id = ?2", keys,
            )?, 1);
                tx.execute(
                    "DELETE FROM doc_version_tips WHERE doc_id = ?1 AND context_id = ?2",
                    params![doc.doc_id.to_bytes(), self.context.to_bytes()],
                )?;
                tx.execute(
                    "UPDATE objects SET owner_scope_id = ?2 WHERE object_id = ?1",
                    params![doc.doc_id.to_bytes(), to.story.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn query(&self, workspace: &Workspace, query: &str, limit: NonZeroU32) -> Vec<SearchHit> {
        search_query(
            workspace.vault(),
            SearchQueryReq {
                query,
                scope: SearchScope::Context(self.context),
                limit,
                doc_kinds: None,
                source_parts: None,
            },
        )
        .unwrap()
        .hits
    }
}

struct MovedDoc {
    workspace: Workspace,
    from: StoryContext,
    to: StoryContext,
    doc: DocTarget,
    revision: Uuid,
    survivor: DocTarget,
    generation: Option<i64>,
}

impl MovedDoc {
    fn new() -> Self {
        let workspace = Workspace::new();
        let from = StoryContext::new(&workspace);
        let to = StoryContext::new(&workspace);
        let editor = workspace.editor();
        let doc = from.doc(&editor, SHARED_TITLE);
        let revision = save(&editor, doc, MOVED_TEXT);
        let survivor = from.doc(&editor, "Bản thảo khác");
        save(&workspace.editor(), survivor, SHARED_TITLE);
        run_search_index(
            workspace.search(),
            BATCH_LIMIT,
            NOW,
            &AtomicBool::new(false),
        )
        .unwrap();
        let generation = search_status(workspace.vault()).unwrap().generation;
        assert_eq!(
            from.query(&workspace, MOVED_TEXT, BATCH_LIMIT)[0].source_id,
            doc.doc_id.0
        );
        assert!(to.query(&workspace, MOVED_TEXT, BATCH_LIMIT).is_empty());
        assert_eq!(
            from.query(&workspace, SHARED_TITLE, NonZeroU32::MIN)[0].source_id,
            doc.doc_id.0
        );
        Self {
            workspace,
            from,
            to,
            doc,
            revision,
            survivor,
            generation,
        }
    }

    fn move_head(&self) {
        self.from.move_doc_to(&self.workspace, self.doc, &self.to);
    }

    fn check_lagging_index(&self) {
        let vault = self.workspace.vault();
        assert_eq!(search_status(vault).unwrap().generation, self.generation);
        assert_eq!(
            vault
                .read(DbFile::Index, |index| {
                    Ok(index.query_row(
                "SELECT context_id FROM search_sources WHERE source_id = ?1 AND segment_key <> ''",
                [self.doc.doc_id.to_bytes()], |row| row.get(0).map(ContextId::from_bytes),
            )?)
                })
                .unwrap(),
            self.from.context
        );
        assert!(
            self.from
                .query(&self.workspace, MOVED_TEXT, BATCH_LIMIT)
                .is_empty()
        );
        assert!(
            self.to
                .query(&self.workspace, MOVED_TEXT, BATCH_LIMIT)
                .is_empty()
        );
    }
}

// Nghiệm thu P-C12 ca 7a: hồi quy, xanh trên mã cũ với Index còn nguyên thế hệ cũ.
#[test]
fn p_c12_filters_moved_doc_before_applying_limit() {
    let fixture = MovedDoc::new();
    fixture.move_head();
    fixture.check_lagging_index();
    let hits = fixture
        .from
        .query(&fixture.workspace, SHARED_TITLE, NonZeroU32::MIN);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, fixture.survivor.doc_id.0);
}

// Nghiệm thu P-C12 ca 7b: hồi quy, xanh trên mã cũ qua đường dựng P-C13.
#[test]
fn p_c12_rebuild_finds_same_doc_and_revision_in_destination() {
    let fixture = MovedDoc::new();
    fixture.move_head();
    fixture.check_lagging_index();
    let index = fixture.workspace.search();
    let job = start_search_rebuild(index, BATCH_LIMIT, NOW).unwrap();
    super::rebuild_jobs::wait_until_idle(index);
    assert_eq!(
        fixture.workspace.vault().job_status(job).unwrap().phase,
        JobPhase::Done
    );
    let status = search_status(fixture.workspace.vault()).unwrap();
    assert_eq!(
        status.generation,
        fixture.generation.map(|generation| generation + 1)
    );
    assert_eq!(status.analyzer_version, Some(1));
    assert!(
        fixture
            .from
            .query(&fixture.workspace, MOVED_TEXT, BATCH_LIMIT)
            .is_empty()
    );
    let hits = fixture
        .to
        .query(&fixture.workspace, MOVED_TEXT, BATCH_LIMIT);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source_id, fixture.doc.doc_id.0);
    assert_eq!(hits[0].revision_id, Some(fixture.revision));
    assert_eq!(hits[0].context_id, fixture.to.context);
}

// Nghiệm thu P-C12 ca 8: hồi quy, xanh trên mã cũ.
#[test]
fn p_c12_searches_main_tip_and_reads_old_revision_by_id() {
    let workspace = Workspace::new();
    let vault = workspace.vault();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let old = save(&editor, doc, "Ren");
    workspace.update();
    assert_eq!(workspace.query("Ren")[0].revision_id, Some(old));
    ver_create(
        vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: doc.context_id,
            doc_id: doc.doc_id,
            expected_rev: old,
            source_revision_id: None,
            label: None,
        },
        NOW,
    )
    .unwrap();

    let current = save(&editor, doc, "Nam");
    assert!(workspace.query("Ren").is_empty());
    assert!(workspace.query("Nam").is_empty());
    workspace.update();
    assert!(workspace.query("Ren").is_empty());
    assert_eq!(workspace.query("Nam")[0].revision_id, Some(current));

    let request = VerCompareReq {
        context_id: doc.context_id,
        doc_id: doc.doc_id,
        before_revision_id: old,
        after_revision_id: current,
    };
    let difference = ver_compare(vault, request).unwrap();
    let paragraph = &difference.changed[0];
    assert_eq!(
        paragraph
            .before
            .as_ref()
            .unwrap()
            .pointer("/content/0/text")
            .unwrap(),
        "Ren"
    );
    assert_eq!(
        paragraph
            .after
            .as_ref()
            .unwrap()
            .pointer("/content/0/text")
            .unwrap(),
        "Nam"
    );
    let wrong_story = StoryContext::new(&workspace);
    let wrong_doc = workspace.create_doc(&editor, "Doc khác");
    for mismatched in [
        VerCompareReq {
            context_id: wrong_story.context,
            ..request
        },
        VerCompareReq {
            doc_id: wrong_doc.doc_id,
            ..request
        },
    ] {
        assert_eq!(
            ver_compare(vault, mismatched).unwrap_err().code,
            "notfound.object"
        );
    }
}

// Nghiệm thu P-C12 ca 10: hồi quy, xanh trên mã cũ.
#[test]
fn p_c12_searches_published_index_during_an_update() {
    let workspace = Workspace::new();
    let vault = workspace.vault();
    let editor = workspace.editor();
    let stable = workspace.create_doc(&editor, "Bản giữ nguyên");
    let stable_revision = save(&editor, stable, "từ còn hiệu lực");
    let changing = workspace.create_doc(&editor, "Bản đang sửa");
    let other_editor = workspace.editor();
    let old = save(&other_editor, changing, "từ sắp thay");
    workspace.update();
    assert_eq!(workspace.query("từ sắp thay")[0].revision_id, Some(old));
    let generation = search_status(vault).unwrap().generation;
    let current = save(&other_editor, changing, "từ mới");
    let index = workspace.search();
    let (result, ()) = block_database_write(
        &workspace,
        DbFile::Index,
        || run_search_index(index, BATCH_LIMIT, NOW, &AtomicBool::new(false)),
        |_| {
            let status = search_status(vault).unwrap();
            assert!(status.updating);
            assert_eq!(status.generation, generation);
            assert_eq!(
                workspace.query("từ còn hiệu lực")[0].revision_id,
                Some(stable_revision)
            );
            assert!(workspace.query("từ sắp thay").is_empty());
            assert!(workspace.query("từ mới").is_empty());
        },
    );
    result.unwrap();
    assert!(!search_status(vault).unwrap().updating);
    assert_eq!(workspace.query("từ mới")[0].revision_id, Some(current));
}
