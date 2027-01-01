use super::*;
use crate::foundation::{
    n1_vault::package::RestoreCodec,
    n2_library::{LibDraftMoveReq, lib_draft_move},
};

fn moved(f: &Fixture, story_id: StoryId) -> (ContextId, DocId, Uuid) {
    let (library, doc_id, revision, _, _) = seed_library_pair(f);
    lib_draft_move(
        &f.editor,
        LibDraftMoveReq {
            op_id: OpId::new(),
            from_context_id: library,
            doc_id,
            story_id,
            volume_id: None,
        },
        20,
        &[],
    )
    .unwrap();
    (library, doc_id, revision)
}

fn revision_context(vault: &Vault, doc: DocId, revision: Uuid) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM doc_revisions WHERE doc_id=?1 AND revision_id=?2",
                params![doc.to_bytes(), revision.as_bytes()],
                |r| r.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-M51 ca 3b, hồi quy, xanh trên mã cũ.
#[test]
fn refuses_existing_source_owned_by_another_story() {
    let f = Fixture::new();
    let story = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 10)
        .unwrap()
        .story_id;
    let (library, doc, revision) = moved(&f, story);
    let record = json!({
        "id":Uuid::new_v4(),"kind":"tr_source","codec_version":1,
        "context_id":f.context_id.0,"translated_doc_id":f.en_doc.0,
        "translated_version_id":f.versions(f.en_doc)[0].version_id,
        "source_doc_id":doc.0,"source_revision_id":revision,
        "external_source_ref":null,"active":1,"confirmed_utc_ms":21,
    });
    assert_eq!(revision_context(&f.vault, doc, revision), library);
    let error = f
        .vault
        .write(DbFile::Workspace, |tx| TrPackageCodec.load(tx, &[record]))
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains(&revision.to_string()));
    assert!(stored_rows(&f.vault).is_empty());
}

fn package(root: &Path) -> (PathBuf, ContextId, DocId, Uuid) {
    let f = Fixture::new();
    let (library, doc_id, revision_id) = moved(&f, f.story_id);
    set_source(
        &f.vault,
        &SetSourceReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            translated_doc_id: f.en_doc,
            translated_version_id: f.versions(f.en_doc)[0].version_id,
            source: SourceReference::Revision {
                doc_id,
                revision_id,
            },
            confirmed: false,
        },
        21,
    )
    .unwrap();
    let path = capture_with_m10(
        &f.vault,
        root,
        PackageScope::Story(f.story_id.0),
        HistoryPolicy::Full,
    )
    .unwrap();
    (path, library, doc_id, revision_id)
}

fn check_source(vault: &Vault, doc: DocId, revision: Uuid) {
    let rows = stored_rows(vault);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].source_doc_id, Some(doc.0));
    assert_eq!(rows[0].source_revision_id, Some(revision));
}

// Nghiệm thu P-M51 ca 5, phục hồi.
#[test]
fn restores_source_before_move() {
    let out = TempDir::new();
    let (path, _, doc, revision) = package(&out.0);
    let dir = TempDir::new();
    let vault = restore_with_m10(&path, &dir.0);
    check_source(&vault, doc, revision);
}

// Nghiệm thu P-M51 ca 5, nhập vào kho khác.
#[test]
fn imports_source_before_move() {
    let out = TempDir::new();
    let (path, library, doc, revision) = package(&out.0);
    let target = Fixture::new();
    let vault = &target.vault;
    let dest = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE context_kind='library'",
                [],
                |r| r.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap();
    assert_ne!(library, dest);
    import_with_m10(vault, &path, &ImportRequest::default()).unwrap();
    assert_eq!(revision_context(vault, doc, revision), dest);
    check_source(vault, doc, revision);
}
