//! Nghiệm thu P-K07 ca 10: codec chưa mang bài của mục nên từ chối, không bỏ chữ lặng lẽ.
use super::super::{
    profile::archive_profile,
    section::{add_catalog_section, create_section_body, list_sections, set_subsection_hidden},
    tests::set_wiki_level,
};
use super::*;
use crate::{common::id::DocId, foundation::n1_vault::archive::ArchiveOperation};

fn with_profile(library: bool) -> (Fixture, Uuid) {
    let f = Fixture::new();
    let story = f.story();
    let scope = if library { f.library() } else { story };
    f.write(|tx| profile(tx, scope, H, "Hạnh"));
    for target in [
        ScopeTarget::Library(LibraryId(f.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        set_wiki_level(&f.vault, target, ModuleLevel::Basic);
    }
    super::super::catalog::initialize_scope(&f.vault, scope, 2).unwrap();
    add_catalog_section(&f.vault, H, "personality", 0).unwrap();
    (f, story)
}

fn body(f: &Fixture) -> DocId {
    create_section_body(&f.vault, OpId::new(), H, "personality", 3).unwrap()
}

fn try_capture(f: &Fixture, scope: PackageScope) -> Result<PathBuf, AppError> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    let request = CaptureRequest {
        destination: &f.root.0,
        job_id: Uuid::new_v4(),
        scope,
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    capture_package(&f.vault, &request, &codecs, || false).map(|package| package.directory)
}

#[test]
fn backup_refuses_a_profile_with_a_body() {
    for library in [false, true] {
        let (f, story) = with_profile(library);
        let scope = || match library {
            true => PackageScope::Library,
            false => PackageScope::Story(story),
        };
        try_capture(&f, scope()).unwrap();
        body(&f);
        let refused = || {
            let error = try_capture(&f, scope()).unwrap_err();
            assert_eq!(error.code, "io.unreadable");
            let detail = error.detail.unwrap();
            assert!(detail.contains(&H.to_string()), "{detail}");
            assert!(detail.contains("personality"), "{detail}");
        };
        refused();
        // Mục đang ẩn và hồ sơ ở Lưu trữ vẫn còn chữ.
        set_subsection_hidden(&f.vault, H, "personality", true).unwrap();
        refused();
        let archive = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: H,
            reason: None,
            now: 9,
        };
        archive_profile(&f.vault, &archive).unwrap();
        refused();
    }
}

#[test]
fn importing_into_a_vault_with_bodies_keeps_them() {
    // Hồi quy, xanh trên mã cũ: chỗ từ chối chỉ nằm ở lượt chụp, lượt nhập vẫn chạy với mọi
    // lựa chọn cho hồ sơ đang có bài.
    for decision in [
        None,
        Some(ImportDecision::KeepLocal),
        Some(ImportDecision::Copy),
    ] {
        let (f, _) = with_profile(true);
        let package = try_capture(&f, PackageScope::Library).unwrap();
        let doc = body(&f);
        let choice = decision.map(|choice| (H, choice));
        f.import_with(&package, choice, Uuid::new_v4(), true)
            .unwrap();
        let sections = list_sections(&f.vault, H, true).unwrap();
        let kept = sections.iter().find(|s| s.code == "personality").unwrap();
        assert_eq!(kept.body_doc_id, Some(doc), "{decision:?}");
    }
}
