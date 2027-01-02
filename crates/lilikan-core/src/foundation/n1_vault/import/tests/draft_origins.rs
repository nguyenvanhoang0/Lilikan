//! Nghiệm thu P-G44 ca 14, 15: dấu nguồn của bản sao ở đường gói, và nhập gói sau khi đã hoàn tác.
use super::super::resume::ImportProof;
use super::*;
use crate::{
    common::id::{ContextId, DocId, StoryId},
    foundation::{
        n1_vault::rebuild::restore_package_fixture,
        n2_library::{
            DocOrigin, DraftDestination, LibChapterListReq, LibDocOriginGetReq, LibDraftCopyReq,
            LibDraftCopyUndoReq, LibDraftListReq, LibDraftToChapterReq, LibDraftToChapterUndoReq,
            LibStoryGetReq, LibStoryUpdateReq, lib_chapter_list, lib_doc_origin_get,
            lib_draft_copy, lib_draft_copy_undo, lib_draft_list, lib_draft_to_chapter,
            lib_draft_to_chapter_undo, lib_story_get, lib_story_update,
        },
        n3_editor::{DocKind, EdDocCreateReq, Editor},
    },
};

struct Source {
    f: Fixture,
    story: StoryId,
    context: ContextId,
    draft: DocId,
}

impl Source {
    fn new() -> Self {
        let f = Fixture::new();
        f.initialize_vault_id();
        let (story, context) = story(f.vault(), "Mùa gió chướng");
        draft(f.vault(), context, "Kề bên");
        let draft = draft(f.vault(), context, "Ngoại truyện");
        Self {
            f,
            story,
            context,
            draft,
        }
    }

    fn v(&self) -> &Vault {
        self.f.vault()
    }

    fn copy(&self, to: StoryId) -> DocId {
        let req = LibDraftCopyReq {
            op_id: OpId::new(),
            doc_id: self.draft,
            title: None,
            to: DraftDestination {
                story_id: Some(to),
                volume_id: None,
            },
        };
        lib_draft_copy(self.v(), req, 20, &[], &[]).unwrap().doc_id
    }

    fn promote(&self) -> OpId {
        let op_id = OpId::new();
        let req = LibDraftToChapterReq {
            op_id,
            context_id: self.context,
            doc_id: self.draft,
            volume_id: None,
            after_chapter_id: None,
        };
        lib_draft_to_chapter(self.v(), req, 20).unwrap();
        op_id
    }

    fn demote(&self, target_op_id: OpId) {
        let req = LibDraftToChapterUndoReq {
            op_id: OpId::new(),
            target_op_id,
        };
        lib_draft_to_chapter_undo(self.v(), req, 30, &[], &[]).unwrap();
    }

    fn capture(&self, story: StoryId) -> PathBuf {
        resume::capture(&self.f, story.0, &CodecRegistry::default())
    }
}

fn story(v: &Vault, title: &str) -> (StoryId, ContextId) {
    let story_id = lib_story_create(v, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let req =
        serde_json::from_value(json!({"op_id": OpId::new(), "story_id": story_id, "title": title}));
    let req: LibStoryUpdateReq = req.unwrap();
    lib_story_update(v, req, 2).unwrap();
    let context = lib_story_get(v, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    (story_id, context)
}

fn draft(v: &Vault, context_id: ContextId, title: &str) -> DocId {
    Editor::new(v.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: title.into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id
}

fn origin(v: &Vault, doc_id: DocId) -> DocOrigin {
    lib_doc_origin_get(v, LibDocOriginGetReq { doc_id })
        .unwrap()
        .origin
        .unwrap()
}

fn import(v: &Vault, path: &Path, decisions: &[(Uuid, ImportDecision)]) -> ImportProof {
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(v, path, Uuid::new_v4(), &codecs).unwrap();
    let req = ImportRequest {
        decisions: decisions.iter().copied().collect(),
        ..Default::default()
    };
    let proof = ImportProof::new(v, &staged, &req).unwrap();
    vault_import(v, staged, &codecs, &req).unwrap();
    proof
}

/// Số Chương và các bản thảo của Truyện.
fn shelf(v: &Vault, story_id: StoryId) -> (usize, Vec<DocId>) {
    let list = serde_json::from_value::<LibChapterListReq>(
        json!({"story_id": story_id, "context_id": null, "scope": "story", "volume_id": null}),
    );
    let chapters = lib_chapter_list(v, list.unwrap()).unwrap().chapters.len();
    let context_id = lib_story_get(v, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let req = LibDraftListReq {
        context_id,
        volume_id: None,
        offset: None,
        limit: None,
        sort: None,
    };
    let mut drafts: Vec<_> = lib_draft_list(v, req)
        .unwrap()
        .drafts
        .into_iter()
        .map(|draft| draft.doc_id)
        .collect();
    drafts.sort_by_key(|doc| doc.0);
    (chapters, drafts)
}

fn twin(path: &Path, root: &Path) -> Vault {
    fs::create_dir(root).unwrap();
    restore_package_fixture(path, root).1
}

// Ca 15: gói của riêng Truyện nhận bản sao nhập được vào kho trống; dấu nguồn còn tên, không có chỗ mở.
#[test]
fn a_copy_arrives_without_its_source() {
    let s = Source::new();
    let (other, _) = story(s.v(), "Đảo Xa");
    let copy = s.copy(other);
    let here = origin(s.v(), copy);
    assert_eq!(here.target.unwrap().doc_id, s.draft);
    let path = s.capture(other);

    let empty = Fixture::new();
    empty.initialize_vault_id();
    import(empty.vault(), &path, &[]);
    assert_eq!(shelf(empty.vault(), other), (0, vec![copy]));
    let away = origin(empty.vault(), copy);
    assert_eq!(
        (
            away.doc_title.as_str(),
            away.story_title.as_deref(),
            away.copied_utc_ms
        ),
        ("Ngoại truyện", Some("Mùa gió chướng"), 20)
    );
    assert_eq!((away.target, away.revision_id), (None, None));
    // Nhập lại cùng gói không đổi gì.
    import(empty.vault(), &path, &[]);
    assert_eq!(origin(empty.vault(), copy), away);
    // Gói của Truyện gốc vào sau thì dấu nguồn lại có chỗ mở.
    import(empty.vault(), &s.capture(s.story), &[]);
    assert_eq!(origin(empty.vault(), copy), here);
}

// Ca 14: chép cả Truyện thì dấu nguồn trong bản chép trỏ bài ở chính bản chép, bản cũ giữ nguyên.
#[test]
fn a_copied_story_points_inside_itself() {
    let s = Source::new();
    let copy = s.copy(s.story);
    let before = origin(s.v(), copy);
    let path = s.capture(s.story);
    let proof = import(s.v(), &path, &[(s.story.0, ImportDecision::Copy)]);
    assert_eq!(origin(s.v(), copy), before);
    let inside = origin(s.v(), DocId(proof.copy_id(copy.0, None)));
    let target = inside.target.unwrap();
    assert_eq!(target.doc_id.0, proof.copy_id(s.draft.0, None));
    assert_ne!(target.context_id, s.context);
    assert!(inside.revision_id.is_some());
}

// Ca 14: gói chụp trước lượt hoàn tác, nhập lại sau đó: Chương và bản sao đã bỏ không sống lại, bài không mất.
#[test]
fn an_older_package_does_not_bring_back_what_was_undone() {
    let s = Source::new();
    let before = shelf(s.v(), s.story);
    let chapter = s.promote();
    let copy = s.copy(s.story);
    let path = s.capture(s.story);
    s.demote(chapter);
    let req = LibDraftCopyUndoReq {
        op_id: OpId::new(),
        target_op_id: OpId(copy.0),
    };
    lib_draft_copy_undo(&Editor::new(s.v().clone()), req, 30, &[]).unwrap();
    assert_eq!(shelf(s.v(), s.story), before);
    for decisions in [vec![], vec![(s.draft.0, ImportDecision::TakeIncoming)]] {
        import(s.v(), &path, &decisions);
        assert_eq!(shelf(s.v(), s.story), before);
        assert!(
            lib_doc_origin_get(s.v(), LibDocOriginGetReq { doc_id: copy })
                .unwrap()
                .origin
                .is_none()
        );
    }
}

// Ca 14: máy kia còn Chương, máy này đã hoàn tác. Nhập gói của máy này không làm hỏng gì ở máy kia.
#[test]
fn a_package_made_after_the_undo_leaves_the_other_vault_whole() {
    let s = Source::new();
    let chapter = s.promote();
    let other = twin(&s.capture(s.story), &s.f.root.join("twin"));
    let there = shelf(&other, s.story);
    assert_eq!(there.0, 1);
    s.demote(chapter);
    import(&other, &s.capture(s.story), &[]);
    assert_eq!(shelf(&other, s.story), there);
}
