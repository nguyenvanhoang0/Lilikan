use super::*;
use crate::foundation::{
    n1_vault::{
        import::{ImportRequest, stage_import_package, vault_import},
        package::RestoreCodecRegistry,
        rebuild::capture_story,
    },
    n2_library::{
        LibDraftMoveReq, LibDraftToChapterReq, LibProgressConfirmReq, lib_draft_move,
        lib_draft_to_chapter, lib_progress_confirm,
    },
};

fn library(vault: &Vault) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE context_kind='library'",
                [],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
}

fn draft(f: &Fixture) -> PublishedRevision {
    let context_id = library(&f.vault);
    let doc_id = f
        .editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Cảnh đoàn tụ".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    f.save_in(context_id, doc_id, "Cảnh đoàn tụ", SaveKind::Auto)
}

pub(super) fn moved(f: &Fixture) -> (ChapterId, PublishedRevision) {
    let rev = draft(f);
    lib_draft_move(
        &f.editor,
        LibDraftMoveReq {
            op_id: OpId::new(),
            doc_id: rev.doc_id,
            from_context_id: library(&f.vault),
            story_id: f.story_id,
            volume_id: None,
        },
        20,
        &[],
    )
    .unwrap();
    let chapter = lib_draft_to_chapter(
        &f.vault,
        LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            doc_id: rev.doc_id,
            volume_id: None,
            after_chapter_id: None,
        },
        21,
    )
    .unwrap();
    (chapter.chapter_id, rev)
}

fn publish(f: &Fixture, chapter: ChapterId, rev: PublishedRevision) {
    let target = create_target(&f.vault, f.story_id, "Đích", 22).unwrap();
    let scope = f.scope(chapter, target, "vi");
    confirm_readiness(&f.vault, scope, rev, 23).unwrap();
    assert_eq!(f.summary(target, "vi").backlog, vec![chapter]);
    record_publication(&f.vault, scope, &[rev], 24).unwrap();
    let summary = f.summary(target, "vi");
    assert!(summary.backlog.is_empty());
    assert!(summary.pending_updates.is_empty());
    assert_eq!(summary.published, 1);
    assert_eq!(
        list_publications(&f.vault, scope).unwrap()[0].revisions,
        Some(vec![rev])
    );
    let rows = f
        .vault
        .read(DbFile::Workspace, |db| {
            current_progress(db, f.context_id, chapter, "vi")
        })
        .unwrap();
    assert!(
        rows.iter()
            .any(|r| r.stage_code == "published" && r.revision_id == Some(rev.revision_id))
    );
}

// Nghiệm thu P-M51 ca 1.
#[test]
fn publishes_without_editing_after_move() {
    let f = Fixture::new();
    let (chapter, rev) = moved(&f);
    publish(&f, chapter, rev);
}

// Nghiệm thu P-M51 ca 2. Dựng lần đăng độc lập để lỗi ca 1 không che lỗi kho Chương.
#[test]
fn compares_both_histories_in_one_summary() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 22).unwrap();
    let (chapter, rev) = moved(&f);
    let (other, local) = f.chapter();
    for (id, (ch, old)) in [(1, (chapter, rev)), (2, (other, local))] {
        let scope = f.scope(ch, target, "vi");
        f.append_publication(scope, id, None, "publish", 23, Some(old));
        let new = f.save(old.doc_id, "Sau khi dời");
        confirm_readiness(&f.vault, scope, new, 24).unwrap();
    }
    let summary = f.summary(target, "vi");
    assert!(summary.pending_updates.contains(&other));
    assert!(summary.pending_updates.contains(&chapter));
    assert_eq!(summary.pending_updates.len(), 2);
    assert!(summary.backlog.is_empty());
}

// Nghiệm thu P-M51 ca 3, hồi quy, xanh trên mã cũ.
#[test]
fn rejects_chapter_from_another_story() {
    let f = Fixture::new();
    let (chapter, rev) = moved(&f);
    let story_id = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 21)
        .unwrap()
        .story_id;
    f.set_enabled(ScopeTarget::Story(story_id), true);
    let target = create_target(&f.vault, story_id, "B", 22).unwrap();
    let scope = PublicationScope {
        context_id: lib_story_get(&f.vault, LibStoryGetReq { story_id })
            .unwrap()
            .context_id,
        ..f.scope(chapter, target, "vi")
    };
    assert_eq!(
        record_publication(&f.vault, scope, &[rev], 23)
            .unwrap_err()
            .code,
        "notfound.object"
    );
    f.vault
        .read(DbFile::Workspace, |db| {
            assert_eq!(
                db.query_row("SELECT count(*) FROM pub_records", [], |r| r
                    .get::<_, i64>(0))?,
                0
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M51 ca 4, hồi quy, xanh trên mã cũ.
#[test]
fn rejects_another_library_revision() {
    let f = Fixture::new();
    let (chapter, rev) = moved(&f);
    let other = draft(&f);
    let target = create_target(&f.vault, f.story_id, "Đích", 22).unwrap();
    let scope = f.scope(chapter, target, "vi");
    let wrong = PublishedRevision {
        revision_id: other.revision_id,
        ..rev
    };
    let err = record_publication(&f.vault, scope, &[wrong], 23).unwrap_err();
    assert_eq!(err.code, "input.invalid");
    assert_eq!(err.fields.unwrap()[0].field, "revisions");
    assert!(f.publication_ids(scope).is_empty());
}

// Nghiệm thu P-M51 ca 6.
#[test]
fn publishes_after_library_remapping() {
    let source = Fixture::new();
    let (chapter, rev) = moved(&source);
    let out = TempDir::new();
    let package = capture_story(&source.vault, &out.0, source.story_id);
    let mut f = Fixture::new();
    let vault = &f.vault;
    vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
             SELECT 1, ?1, user_version, 1, ?2 FROM pragma_user_version",
            params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
        )?;
        Ok(())
    }).unwrap();
    let dest = library(vault);
    assert_ne!(dest, library(&source.vault));
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(vault, &package.directory, Uuid::new_v4(), &codecs).unwrap();
    vault_import(vault, staged, &codecs, &ImportRequest::default()).unwrap();
    let actual = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM doc_revisions WHERE revision_id=?1",
                [rev.revision_id.as_bytes()],
                |r| r.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap();
    assert_eq!(actual, dest);
    f.story_id = source.story_id;
    f.context_id = source.context_id;
    f.set_enabled(ScopeTarget::Story(f.story_id), true);
    publish(&f, chapter, rev);
}

// Nghiệm thu P-M51 ca 7, hồi quy, xanh trên mã cũ.
#[test]
fn confirms_draft_done_at_library_revision() {
    let f = Fixture::new();
    let (chapter_id, rev) = moved(&f);
    let result = lib_progress_confirm(
        &f.vault,
        LibProgressConfirmReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            chapter_id,
            language_tag: "vi".into(),
            stage_code: "draft_done".into(),
            doc_id: Some(rev.doc_id),
            revision_id: Some(rev.revision_id),
        },
        23,
    )
    .unwrap();
    let rows = f
        .vault
        .read(DbFile::Workspace, |db| {
            current_progress(db, f.context_id, chapter_id, "vi")
        })
        .unwrap();
    assert!(
        rows.iter()
            .any(|r| r.progress_id == result.progress_id && r.revision_id == Some(rev.revision_id))
    );
}

// Nghiệm thu P-M51 ca kề 1, hồi quy, xanh trên mã cũ.
#[test]
fn checks_membership_language_and_duplicate_docs_before_publishing() {
    let f = Fixture::new();
    let (chapter, main) = f.chapter();
    let (_, unrelated) = f.chapter();
    let translation = f.save(f.attach_doc(chapter, "en"), "Translation");
    let target = create_target(&f.vault, f.story_id, "Đích", 22).unwrap();
    let scope = f.scope(chapter, target, "vi");
    for invalid in [unrelated, translation, main] {
        let err = record_publication(&f.vault, scope, &[main, invalid], 23).unwrap_err();
        assert_eq!(err.code, "input.invalid");
        assert_eq!(err.fields.unwrap()[0].field, "revisions");
        assert!(f.publication_ids(scope).is_empty());
    }
}
