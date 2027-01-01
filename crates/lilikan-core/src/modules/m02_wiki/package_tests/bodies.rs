//! Nghiệm thu P-K08: bài viết của mục đi cùng hồ sơ qua sao lưu, phục hồi và Sao chép lúc nhập.
//! Lấy và Giữ hồ sơ có bài ở `incoming/bodies.rs`.
use super::super::{
    profile::archive_profile,
    section::{
        add_catalog_section, create_section_body, create_subsection, list_sections,
        set_subsection_hidden,
    },
    tests::set_wiki_level,
};
use super::{
    incoming::{BATCH, choose, whole, write_body},
    *,
};
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::DocId,
    },
    foundation::{
        n1_vault::archive::ArchiveOperation,
        n3_editor::{DocTarget, body},
    },
};
use std::{collections::BTreeMap, num::NonZeroUsize};

mod merged;

pub(super) const SHOWN: &str = "personality";
pub(super) const HIDDEN: &str = "status";

pub(super) fn enable(f: &Fixture, story: Uuid) {
    for target in [
        ScopeTarget::Library(LibraryId(f.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        set_wiki_level(&f.vault, target, ModuleLevel::Basic);
    }
}

/// Chữ gồm `count` tiếng, mở đầu bằng `first`.
pub(super) fn words(first: &str, count: usize) -> String {
    let mut words = vec!["chữ"; count];
    words[0] = first;
    words.join(" ")
}

/// Thêm mục rồi viết bài qua editor.
pub(super) fn write_section(f: &Fixture, profile: Uuid, code: &str, text: &str) -> DocTarget {
    if !list_sections(&f.vault, profile, true)
        .unwrap()
        .iter()
        .any(|section| section.code == code)
    {
        add_catalog_section(&f.vault, profile, code, 0).unwrap();
    }
    let target = create_section_body(&f.vault, OpId::new(), profile, code, 3).unwrap();
    write_body(f, target, text);
    target
}

/// Mục → (Doc, chữ) của mọi bài thuộc hồ sơ, kể cả bài của mục đang ẩn.
pub(super) fn bodies(f: &Fixture, profile: Uuid) -> BTreeMap<String, (DocId, String)> {
    list_sections(&f.vault, profile, true)
        .unwrap()
        .into_iter()
        .filter_map(|section| {
            let doc = section.body_doc_id?;
            Some((section.code, (doc, text_of(f, doc))))
        })
        .collect()
}

pub(super) fn text_of(f: &Fixture, doc: DocId) -> String {
    f.vault
        .read(DbFile::Workspace, |db| {
            let content = body::read(db, locate(db, doc)?)?.content;
            Ok(content["content"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|block| block["content"].as_array().into_iter().flatten())
                .map(|leaf| leaf["text"].as_str().unwrap())
                .collect())
        })
        .unwrap()
}

fn locate(db: &Connection, doc_id: DocId) -> Result<DocTarget, AppError> {
    Ok(db.query_row(
        "SELECT context_id FROM doc_heads WHERE doc_id=?1",
        [doc_id.to_bytes()],
        |row| {
            Ok(DocTarget {
                context_id: row.get(0).map(ContextId::from_bytes)?,
                doc_id,
            })
        },
    )?)
}

fn texts(bodies: &BTreeMap<String, (DocId, String)>) -> Vec<&str> {
    bodies.values().map(|(_, text)| text.as_str()).collect()
}

fn count_words(f: &Fixture, profile: Uuid) -> usize {
    texts(&bodies(f, profile))
        .iter()
        .map(|text| text.split_whitespace().count())
        .sum()
}

/// Ông Sáu có bài 300 tiếng ở một mục và 500 tiếng ở một mục đang ẩn.
fn sau(library: bool) -> (Fixture, Uuid, Uuid) {
    let f = Fixture::new();
    let story = f.story();
    let scope = if library { f.library() } else { story };
    f.write(|tx| profile(tx, scope, H, "Ông Sáu"));
    enable(&f, story);
    super::super::catalog::initialize_scope(&f.vault, scope, 2).unwrap();
    write_section(&f, H, SHOWN, &words("Lái", 300));
    write_section(&f, H, HIDDEN, &words("Gầy", 500));
    set_subsection_hidden(&f.vault, H, HIDDEN, true).unwrap();
    (f, story, scope)
}

/// Bản sao duy nhất của Ông Sáu.
fn other(f: &Fixture) -> Uuid {
    f.read(|db| {
        db.query_row(
            "SELECT profile_id FROM wiki_profiles WHERE profile_id<>?1 AND title='Ông Sáu'",
            [H.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

/// Bản ghi hồ sơ và nội dung Doc trong gói, theo đường dẫn.
fn payload(package: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![
        package.join("records/modules/m02_wiki"),
        package.join("content"),
    ];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(
                fs::read_dir(path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        } else {
            let name = path.strip_prefix(package).unwrap().to_owned();
            files.insert(name, fs::read(path).unwrap());
        }
    }
    assert!(files.len() >= 2, "{:?}", files.keys());
    files
}

// Ca 1, 7 và Bất biến 1: phục hồi vào kho trống đủ 800 tiếng, chụp lại ra gói giống từng byte.
#[test]
fn restored_vault_keeps_every_body() {
    for library in [false, true] {
        let (f, story, _) = sau(library);
        let capture = |f: &Fixture| match library {
            true => f.capture_scope(PackageScope::Library, &WikiCodec),
            false => f.capture(story, &WikiCodec),
        };
        let package = capture(&f);
        let restored = Fixture::restore(&package, &WikiCodec).unwrap();
        assert_eq!(bodies(&restored, H), bodies(&f, H));
        assert_eq!(count_words(&restored, H), 800);
        let hidden = list_sections(&restored.vault, H, true).unwrap();
        assert!(hidden.iter().any(|s| s.code == HIDDEN && s.hidden));
        assert_eq!(payload(&capture(&restored)), payload(&package));
    }
}

// Ca 7, phần còn lại: mục nhỏ tự tạo dưới mục lớn đang ẩn, và hồ sơ ở Lưu trữ.
#[test]
fn archived_profile_and_nested_section_carry_their_bodies() {
    let (f, story, _) = sau(false);
    let nested = create_subsection(&f.vault, H, HIDDEN, "Vết sẹo", 0).unwrap();
    write_section(&f, H, &nested, "Vết sẹo ở tay");
    let archive = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: H,
        reason: None,
        now: 9,
    };
    archive_profile(&f.vault, &archive).unwrap();
    let restored = Fixture::restore(&f.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(bodies(&restored, H), bodies(&f, H));
    assert_eq!(bodies(&restored, H)[&nested].1, "Vết sẹo ở tay");
}

// Ca 6: gói một Truyện mang đủ bài của hồ sơ Dùng chung mà Truyện tham chiếu.
#[test]
fn story_package_carries_bodies_of_a_shared_profile() {
    let (f, story, _) = sau(true);
    f.write(|tx| add_shared_ref(tx, story, H, "wiki_profile", 1));
    let package = f.capture(story, &WikiCodec);
    let restored = Fixture::restore(&package, &WikiCodec).unwrap();
    assert_eq!(bodies(&restored, H), bodies(&f, H));

    // Kho khác có Thư viện khác: bài về ngữ cảnh của Thư viện ở máy.
    let target = Fixture::new();
    choose(&target, &package, &[], Uuid::new_v4()).unwrap();
    assert_eq!(bodies(&target, H), bodies(&f, H));
    let (doc, _) = bodies(&target, H)[SHOWN];
    let scope = target.read(|db| {
        db.query_row(
            "SELECT scope_id FROM doc_heads JOIN contexts USING (context_id) WHERE doc_id=?1",
            [doc.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(scope, target.library());
}

// Ca 1 và Bất biến 2: Sao chép cả Truyện, sửa bản sao không đổi bản gốc.
#[test]
fn copying_the_story_gives_the_copy_its_own_bodies() {
    let (f, story, _) = sau(false);
    let package = f.capture(story, &WikiCodec);
    let original = bodies(&f, H);
    choose(
        &f,
        &package,
        &[(story, ImportDecision::Copy)],
        Uuid::new_v4(),
    )
    .unwrap();
    check_separate_copy(&f, &original, &original);
}

/// Bản sao có chữ của `package` trong Doc riêng; sửa nó thì bản gốc vẫn như `original`.
fn check_separate_copy(
    f: &Fixture,
    original: &BTreeMap<String, (DocId, String)>,
    package: &BTreeMap<String, (DocId, String)>,
) {
    let copy = bodies(f, other(f));
    assert_eq!(texts(&copy), texts(package));
    assert_eq!(copy.len(), 2);
    for (code, (doc, _)) in &copy {
        assert_ne!(*doc, original[code].0);
    }
    assert_eq!(&bodies(f, H), original);
    let (doc, _) = copy[SHOWN];
    let target = f
        .vault
        .read(DbFile::Workspace, |db| locate(db, doc))
        .unwrap();
    write_body(f, target, "Sửa ở bản sao");
    assert_eq!(bodies(f, other(f))[SHOWN].1, "Sửa ở bản sao");
    assert_eq!(&bodies(f, H), original);
}

// Ca 11: bài ở máy khác chữ bài trong gói, chọn Sao chép riêng Ông Sáu, ngắt rồi chạy tiếp.
#[test]
fn copying_one_profile_copies_its_bodies_and_resumes() {
    let (there, story, _) = sau(false);
    let package = there.capture(story, &WikiCodec);
    let incoming = bodies(&there, H);
    let here = || {
        let f = Fixture::restore(&package, &WikiCodec).unwrap();
        enable(&f, story);
        write_section(&f, H, SHOWN, "Bài ở máy");
        write_section(&f, H, HIDDEN, "Bài ẩn ở máy");
        f
    };
    // Không chọn gì cho Doc thì N1 đòi chọn, nên Doc giữ bản máy.
    let mut choices = vec![(H, ImportDecision::Copy)];
    choices.extend(
        incoming
            .values()
            .map(|(doc, _)| (doc.0, ImportDecision::KeepLocal)),
    );

    let f = here();
    let local = bodies(&f, H);
    choose(&f, &package, &choices, Uuid::new_v4()).unwrap();
    check_separate_copy(&f, &local, &incoming);
    assert_eq!(
        f.count("SELECT count(*) FROM docs WHERE doc_kind='body'"),
        4
    );

    let f = here();
    let local = bodies(&f, H);
    let job = Uuid::new_v4();
    let run = || choose(&f, &package, &choices, job);
    let (stopped, _) = with_breakpoints(&[(BATCH, NonZeroUsize::new(1).unwrap())], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), BATCH));
    assert_eq!(f.count("SELECT count(*) FROM wiki_profiles"), 1);
    run().unwrap();
    check_separate_copy(&f, &local, &incoming);
    assert_eq!(
        f.count("SELECT count(*) FROM docs WHERE doc_kind='body'"),
        4
    );
    let done = whole(&f);
    run().unwrap();
    assert_eq!(done, whole(&f));
}

// Hồi quy từ P-K07, xanh trên mã cũ: nhập gói chụp trước khi có bài thì bài ở máy ở lại với mọi
// lựa chọn. Ca 2.
#[test]
fn importing_a_package_without_bodies_keeps_local_ones() {
    for decision in [
        None,
        Some(ImportDecision::KeepLocal),
        Some(ImportDecision::TakeIncoming),
        Some(ImportDecision::Copy),
    ] {
        let f = Fixture::new();
        let story = f.story();
        f.write(|tx| profile(tx, story, H, "Ông Sáu"));
        enable(&f, story);
        super::super::catalog::initialize_scope(&f.vault, story, 2).unwrap();
        add_catalog_section(&f.vault, H, SHOWN, 0).unwrap();
        let package = f.capture(story, &WikiCodec);
        let record = fs::read_to_string(package.join("records/modules/m02_wiki/000001.jsonl"));
        let record: Value = serde_json::from_str(record.unwrap().lines().next().unwrap()).unwrap();
        assert!(record["sections"][0].get("body_doc_id").is_none());
        write_section(&f, H, SHOWN, "Bài ở máy");
        let before = bodies(&f, H);
        let choice = decision.map(|choice| (H, choice));
        f.import_with(&package, choice, Uuid::new_v4(), true)
            .unwrap();
        assert_eq!(bodies(&f, H), before, "{decision:?}");
    }
}

// Gói sai: hai mục trỏ chung một bài thì cả gói bị từ chối trước khi ghi.
#[test]
fn rejects_two_sections_sharing_a_body() {
    let (f, story, _) = sau(false);
    let package = f.capture(story, &WikiCodec);
    let lines = fs::read_to_string(package.join("records/modules/m02_wiki/000001.jsonl")).unwrap();
    let mut record: Value = lines
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|record| record["kind"] == "wiki_profile")
        .unwrap();
    PackageCodec::validate(&WikiCodec, &record).unwrap();
    record["sections"][0]["body_doc_id"] = record["sections"][1]["body_doc_id"].clone();
    let error = PackageCodec::validate(&WikiCodec, &record).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
}
