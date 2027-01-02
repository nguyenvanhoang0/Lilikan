//! Nghiệm thu P-M93 qua lệnh lưu N3 thật, với `WikiAnchorSave` làm điểm nối.

use std::time::Instant;

use rusqlite::{Connection, Transaction, trace::TraceEventCodes};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{TestDirectory, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, LibraryId, OpId},
    },
    contracts::wiki::v1::{LinkedProfilesRequest, WikiProvider},
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            storage::{DbFile, Vault, open_with_workspace_migrations_through},
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            anchor::{self, Attachment, Boundary},
        },
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        WikiAnchorSave, WikiReadProvider,
        lifecycle::{merge_profiles, purge_profile, undo_merge},
        profile::{NewProfile, add_alias, archive_profile, create_profile, remove_alias},
        text_links::{
            DecideTextLink, DecidedAs, DecidedTextLink, LinkDecision, LinkPlace, PlaceDecision,
            TextLinks, TextSpan, decide_text_link, decide_text_link_in, list_text_links,
            relink_text_link,
        },
    },
};

const PANE: &str = "main";
const BODY: &str = "Trời hửng, Ông Sáu đã chống sào. Bà Tư nhóm bếp.";

#[derive(Clone, Copy)]
struct Text {
    target: DocTarget,
    token: Uuid,
    rev: Uuid,
}

struct Case {
    dir: TestDirectory,
    vault: Vault,
    editor: Editor,
    story: Uuid,
    library: Uuid,
    text: Text,
}

fn code<T>(result: Result<T, AppError>) -> String {
    result.err().expect("operation must fail").code
}

/// Mã lỗi và trường.
fn field<T>(result: Result<T, AppError>) -> (String, String) {
    let error = result.err().expect("operation must fail");
    (error.code, error.fields.unwrap().remove(0).field)
}

fn invalid(name: &str) -> (String, String) {
    ("input.invalid".into(), name.into())
}

fn confirmed(profile_id: Uuid) -> Option<DecidedAs> {
    Some(DecidedAs::Confirmed { profile_id })
}

fn confirm(profile_id: Uuid) -> LinkDecision {
    LinkDecision::Confirm { profile_id }
}

/// Chỗ thứ `nth` (từ 0) của `word` trong đoạn, tính theo Unicode scalar.
fn nth(paragraph: &str, body: &str, word: &str, nth: usize) -> TextSpan {
    let at = body.match_indices(word).nth(nth).unwrap().0;
    let start = body[..at].chars().count() as i64;
    span(paragraph, start, start + word.chars().count() as i64)
}

fn word(body: &str, word: &str) -> TextSpan {
    nth("p0", body, word, 0)
}

fn span(paragraph: &str, start: i64, end: i64) -> TextSpan {
    let boundary = |offset| Boundary {
        paragraph_id: paragraph.into(),
        offset,
    };
    TextSpan {
        start: boundary(start),
        end: boundary(end),
    }
}

fn tree(paragraphs: &[&str]) -> Value {
    let nodes: Vec<_> = paragraphs
        .iter()
        .enumerate()
        .map(|(index, text)| {
            json!({"type": "paragraph", "attrs": {"id": format!("p{index}")},
                   "content": [{"type": "text", "text": text}]})
        })
        .collect();
    json!({"type": "doc", "content": nodes})
}

fn open_text(editor: &Editor, context_id: ContextId, doc_kind: DocKind) -> Text {
    let doc_id = editor
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Cầu Bến Gió".into(),
            doc_kind,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let target = DocTarget { doc_id, context_id };
    let token = editor.acquire_edit_rights(target, PANE).unwrap();
    let rev = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    Text { target, token, rev }
}

fn context_of(vault: &Vault, scope: Uuid) -> ContextId {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind <> 'branch'",
                [scope.as_bytes()],
                |row| row.get(0).map(|id| ContextId(Uuid::from_bytes(id))),
            )?)
        })
        .unwrap()
}

impl Case {
    fn new() -> Self {
        Self::with(&[BODY])
    }

    fn with(paragraphs: &[&str]) -> Self {
        let dir = TestDirectory::new();
        let vault = dir.open();
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let library = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                    [],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap();
        for target in [
            ScopeTarget::Story(story),
            ScopeTarget::Library(LibraryId(library)),
        ] {
            set_wiki_level(&vault, target, ModuleLevel::Basic);
        }
        let editor = Editor::new_with_anchor_hooks(vault.clone(), vec![Box::new(WikiAnchorSave)]);
        let text = open_text(&editor, context_of(&vault, story.0), DocKind::Prose);
        let mut case = Self {
            dir,
            vault,
            editor,
            story: story.0,
            library,
            text,
        };
        case.save(paragraphs);
        case
    }

    fn save(&mut self, paragraphs: &[&str]) {
        self.text.rev = self
            .editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target: self.text.target,
                pane_id: PANE.into(),
                edit_token: self.text.token,
                expected_rev: self.text.rev,
                save_kind: SaveKind::Auto,
                content: tree(paragraphs),
            })
            .unwrap()
            .revision_id;
    }

    fn profile_in(&self, scope_id: Uuid, title: &str) -> Uuid {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id,
            title,
            type_codes: &["character"],
        };
        create_profile(&self.vault, &request, 2).unwrap()
    }

    fn profile(&self, title: &str) -> Uuid {
        self.profile_in(self.story, title)
    }

    fn request(&self, place: LinkPlace, decision: LinkDecision) -> DecideTextLink {
        DecideTextLink {
            op_id: OpId::new(),
            target: self.text.target,
            expected_rev: self.text.rev,
            place,
            decision,
        }
    }

    fn send(&self, request: &DecideTextLink) -> Result<DecidedTextLink, AppError> {
        decide_text_link(&self.vault, request, 10)
    }

    fn decide(&self, at: &TextSpan, decision: LinkDecision) -> Result<DecidedTextLink, AppError> {
        self.send(&self.request(LinkPlace::New(at.clone()), decision))
    }

    fn change(&self, anchor: Uuid, decision: LinkDecision) -> Result<DecidedTextLink, AppError> {
        self.send(&self.request(LinkPlace::Anchor(anchor), decision))
    }

    fn relink(&self, op: OpId, anchor: Uuid, at: &TextSpan) -> Result<i64, AppError> {
        relink_text_link(&self.vault, op, anchor, at, self.text.rev, 20)
    }

    fn list(&self) -> TextLinks {
        self.vault
            .read(DbFile::Workspace, |conn| {
                list_text_links(conn, self.text.target)
            })
            .unwrap()
    }

    /// Các chỗ còn gắn được: vùng và hồ sơ, `None` là đã từ chối.
    fn places(&self) -> Vec<(TextSpan, Option<Uuid>)> {
        self.list()
            .links
            .into_iter()
            .map(|link| {
                let profile = match link.decision {
                    PlaceDecision::Confirmed(profile) => Some(profile.profile_id),
                    PlaceDecision::Rejected => None,
                };
                (link.span, profile)
            })
            .collect()
    }

    /// Số đếm của `wiki.v1.linked_profiles`.
    fn linked(&self) -> Vec<(Uuid, i64)> {
        self.vault
            .read(DbFile::Workspace, |conn| {
                WikiReadProvider.linked_profiles(
                    conn,
                    LinkedProfilesRequest {
                        doc_id: self.text.target.doc_id.0,
                        revision_id: None,
                    },
                )
            })
            .unwrap()
            .into_iter()
            .map(|profile| (profile.profile_id, profile.link_count))
            .collect()
    }

    fn count(&self, table: &str) -> i64 {
        self.dir
            .workspace()
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    }

    fn assert_untouched(&self) {
        assert_eq!(self.count("text_anchors"), 0);
        assert_eq!(self.count("wiki_text_links"), 0);
    }

    fn archive(&self, profile: Uuid) {
        archive_profile(&self.vault, &operation(profile, 6)).unwrap();
    }

    fn purge(&self, profile: Uuid) {
        self.archive(profile);
        purge_profile(&self.vault, &operation(profile, 7)).unwrap();
    }

    fn name_id(&self, link: Uuid) -> Option<Uuid> {
        self.dir
            .workspace()
            .query_row(
                "SELECT name_id FROM wiki_text_links WHERE link_id = ?1",
                [link.as_bytes()],
                |row| row.get::<_, Option<[u8; 16]>>(0),
            )
            .unwrap()
            .map(Uuid::from_bytes)
    }
}

fn operation(root_object_id: Uuid, now: i64) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now,
    }
}

#[test]
fn link_follows_text_through_edits_and_reopening() {
    // Nghiệm thu P-M93 ca 1: xác nhận, gõ thêm phía trước, đổi đích, hoàn tác, từ chối, mở lại kho.
    let mut case = Case::new();
    let (sau, boatman) = (case.profile("Ông Sáu"), case.profile("Sáu lái đò"));
    let revisions = case.count("doc_revisions");
    let first = case.decide(&word(BODY, "Ông Sáu"), confirm(sau)).unwrap();
    assert_eq!(first.previous, None);
    let rejected = case
        .decide(&word(BODY, "Bà Tư"), LinkDecision::Reject)
        .unwrap();
    assert_eq!(case.count("doc_revisions"), revisions);

    let longer = format!("Sương còn dày. {BODY}");
    case.save(&[&longer]);
    let (sau_at, tu_at) = (word(&longer, "Ông Sáu"), word(&longer, "Bà Tư"));
    let expected = |profile| vec![(sau_at.clone(), Some(profile)), (tu_at.clone(), None)];
    assert_eq!(case.places(), expected(sau));
    assert_eq!(case.linked(), [(sau, 1)]);

    let changed = case.change(first.anchor_id, confirm(boatman)).unwrap();
    assert_eq!(changed.previous, confirmed(sau));
    assert_eq!(case.places(), expected(boatman));
    let undone = case.change(first.anchor_id, confirm(sau)).unwrap();
    assert_eq!(undone.previous, confirmed(boatman));

    let context = case.text.target;
    let Case {
        dir, vault, editor, ..
    } = case;
    drop(editor);
    drop(vault);
    let vault = dir.open();
    let list = vault
        .read(DbFile::Workspace, |conn| list_text_links(conn, context))
        .unwrap();
    assert_eq!(list.lost, []);
    assert_eq!(list.links.len(), 2);
    assert_eq!(list.links[0].span, sau_at);
    let PlaceDecision::Confirmed(profile) = &list.links[0].decision else {
        panic!("first place must stay confirmed");
    };
    assert_eq!(
        (profile.profile_id, profile.title.as_str()),
        (sau, "Ông Sáu")
    );
    assert_eq!(list.links[1].anchor_id, rejected.anchor_id);
    assert_eq!(list.links[1].decision, PlaceDecision::Rejected);
}

#[test]
fn stale_revision_writes_nothing() {
    // Nghiệm thu P-M93 ca 2: N3 nhận cả bản cũ còn đọc được, nên M2 phải tự so.
    let mut case = Case::new();
    let sau = case.profile("Ông Sáu");
    let old = case.request(LinkPlace::New(word(BODY, "Ông Sáu")), confirm(sau));
    case.save(&[&format!("{BODY} Hết.")]);
    assert_eq!(code(case.send(&old)), "conflict.stale");
    case.assert_untouched();
}

#[test]
fn an_archived_draft_or_story_refuses_decisions() {
    // Nghiệm thu P-E45: bản thảo cất cả Doc, Truyện cất phạm vi. Chương đi qua lệnh thật ở adapter.
    for whole_story in [false, true] {
        let case = Case::new();
        let sau = case.profile("Ông Sáu");
        let place = word(BODY, "Ông Sáu");
        let root = if whole_story {
            case.story
        } else {
            case.text.target.doc_id.0
        };
        case.vault
            .write(DbFile::Workspace, |tx| {
                archive(tx, &operation(root, 6), &[])
            })
            .unwrap();
        assert_eq!(code(case.decide(&place, confirm(sau))), "notfound.archived");
        case.assert_untouched();
    }
}

#[test]
fn typing_inside_the_name_loses_the_link() {
    // Nghiệm thu P-M93 ca 3: gõ trước và sau thì theo, gõ ngay trong tên thì mất.
    let mut case = Case::new();
    let sau = case.profile("Ông Sáu");
    let link = case.decide(&word(BODY, "Ông Sáu"), confirm(sau)).unwrap();
    for body in [
        BODY.replace("Ông Sáu", "thì Ông Sáu"),
        BODY.replace("Ông Sáu", "thì Ông Sáu vừa"),
    ] {
        case.save(&[&body]);
        assert_eq!(case.places(), [(word(&body, "Ông Sáu"), Some(sau))]);
    }
    case.save(&[&BODY.replace("Ông Sáu", "thì Ông già Sáu vừa")]);
    let list = case.list();
    assert_eq!(list.links, []);
    assert_eq!(list.lost.len(), 1);
    assert_eq!(list.lost[0].anchor_id, link.anchor_id);
    assert_eq!(list.lost[0].excerpt, "Ông Sáu");
    assert_eq!(case.linked(), []);
}

#[test]
fn relinking_a_lost_place_keeps_its_decision() {
    // Nghiệm thu P-M93 ca 4, 17, 18, 23: gắn lại dùng quyết định cũ. Chữ hiện lại lệch chỗ cũ thì
    // không tự gắn; đúng chỗ cũ thì theo P-G03.
    let mut case = Case::new();
    let (sau, tu) = (case.profile("Ông Sáu"), case.profile("Bà Tư"));
    let link = case.decide(&word(BODY, "Ông Sáu"), confirm(sau)).unwrap();
    assert_eq!(
        code(case.relink(OpId::new(), link.anchor_id, &word(BODY, "chống"))),
        "conflict.state"
    );
    case.save(&["Bà Tư nhóm bếp."]);
    assert_eq!(case.linked(), []);
    for body in [&format!(" {BODY}"), BODY] {
        case.save(&[body]);
        assert_eq!((case.places(), case.list().lost.len()), (vec![], 1));
    }

    // Đang mất thì không đổi được quyết định, kể cả hoàn tác.
    let rows = case.count("wiki_text_links");
    for decision in [confirm(tu), LinkDecision::Reject, LinkDecision::Clear] {
        assert_eq!(
            code(case.change(link.anchor_id, decision)),
            "conflict.state"
        );
    }
    assert_eq!(case.count("wiki_text_links"), rows);

    case.decide(&word(BODY, "Bà Tư"), confirm(tu)).unwrap();
    case.decide(&word(BODY, "bếp"), LinkDecision::Reject)
        .unwrap();
    let bindings = case.count("anchor_revisions");
    for taken in ["Tư nhóm", "Bà Tư", "bếp"] {
        assert_eq!(
            code(case.relink(OpId::new(), link.anchor_id, &word(BODY, taken))),
            "conflict.state",
            "{taken}"
        );
    }
    assert_eq!(
        field(case.relink(OpId::new(), link.anchor_id, &word(BODY, ", "))),
        invalid("place")
    );
    assert_eq!(case.count("anchor_revisions"), bindings);

    let op = OpId::new();
    let binding = case
        .relink(op, link.anchor_id, &word(BODY, "Ông Sáu"))
        .unwrap();
    assert_eq!(
        case.relink(op, link.anchor_id, &word(BODY, "Ông Sáu"))
            .unwrap(),
        binding
    );
    assert_eq!(case.count("anchor_revisions"), bindings + 1);
    assert_eq!(case.list().links[0].anchor_id, link.anchor_id);
    let mut linked = case.linked();
    linked.sort();
    let mut expected = vec![(sau, 1), (tu, 1)];
    expected.sort();
    assert_eq!(linked, expected);
}

#[test]
fn changes_the_row_of_the_same_binding_and_adds_one_after_a_move() {
    // Nghiệm thu P-M93 ca 5: bảng chỉ có một hàng mỗi lần gắn, đọc lấy hàng mới nhất.
    let mut case = Case::new();
    let [a, b, c] = ["Ông Sáu", "Sáu lái đò", "Sáu Đò"].map(|title| case.profile(title));
    let link = case.decide(&word(BODY, "Ông Sáu"), confirm(a)).unwrap();
    let changed = case.change(link.anchor_id, confirm(b)).unwrap();
    assert_eq!(changed.link_id, link.link_id);
    assert_eq!(case.count("wiki_text_links"), 1);

    case.save(&[&format!("Rồi {BODY}")]);
    let moved = case.change(link.anchor_id, confirm(c)).unwrap();
    assert_eq!(moved.previous, confirmed(b));
    assert_ne!(moved.link_id, link.link_id);
    assert_eq!(case.count("wiki_text_links"), 2);
    assert_eq!(case.linked(), [(c, 1)]);
}

#[test]
fn a_rejected_place_can_be_confirmed_on_the_same_anchor() {
    // Nghiệm thu P-M93 ca 6, bất biến 6: từ chối không gắn hồ sơ; vùng trùng khít dùng lại neo.
    let case = Case::new();
    let tu = case.profile("Bà Tư");
    let at = word(BODY, "Bà Tư");
    let rejected = case.decide(&at, LinkDecision::Reject).unwrap();
    assert_eq!(case.places(), [(at.clone(), None)]);
    assert_eq!(case.linked(), []);

    let request = case.request(LinkPlace::New(at.clone()), confirm(tu));
    let accepted = case.send(&request).unwrap();
    assert_eq!(accepted.anchor_id, rejected.anchor_id);
    assert_eq!(accepted.previous, Some(DecidedAs::Rejected));
    // Lượt sửa tại chỗ không có dấu riêng: gửi lại vẫn cho cùng trạng thái cuối.
    assert_eq!(case.send(&request).unwrap().anchor_id, rejected.anchor_id);
    assert_eq!(case.count("text_anchors"), 1);
    assert_eq!(case.places(), [(at, Some(tu))]);
}

#[test]
fn overlapping_a_confirmed_link_is_refused() {
    // Nghiệm thu P-M93 ca 7, bất biến 6: giao một phần thì từ chối, kề nhau thì được.
    let case = Case::new();
    let sau = case.profile("Ông Sáu");
    case.decide(&word(BODY, "Ông Sáu"), confirm(sau)).unwrap();
    for at in ["Sáu đã", "Sáu", "hửng, Ông", "Ông Sáu"] {
        for decision in [confirm(case.profile("Khác")), LinkDecision::Reject] {
            assert_eq!(
                code(case.decide(&word(BODY, at), decision)),
                "conflict.state",
                "{at}"
            );
        }
    }
    assert_eq!(case.count("text_anchors"), 1);
    case.decide(&word(BODY, " đã"), LinkDecision::Reject)
        .unwrap();
    // Neo của phần khác hoặc vai khác không chặn liên kết tên.
    case.vault
        .write(DbFile::Workspace, |tx| {
            let TextSpan { start, end } = word(BODY, "Bà Tư nhóm");
            let range = anchor::AnchorRange {
                revision_id: case.text.rev,
                start,
                end,
            };
            anchor::create(tx, case.text.target, "idea_source", "m02_wiki", &range, 1)?;
            anchor::create(tx, case.text.target, "scene_prose", "m04_tl", &range, 1).map(drop)
        })
        .unwrap();
    case.decide(&word(BODY, "Bà Tư"), confirm(sau)).unwrap();
}

#[test]
fn a_rejected_anchor_cannot_be_confirmed_under_another_link() {
    // Bất biến 6 qua đường neo có sẵn: từ chối «Sáu», xác nhận «Ông Sáu», rồi xác nhận «Sáu».
    let case = Case::new();
    let sau = case.profile("Ông Sáu");
    let inner = case
        .decide(&word(BODY, "Sáu"), LinkDecision::Reject)
        .unwrap();
    case.decide(&word(BODY, "Ông Sáu"), confirm(sau)).unwrap();
    assert_eq!(
        code(case.change(inner.anchor_id, confirm(sau))),
        "conflict.state"
    );
    assert_eq!(case.linked(), [(sau, 1)]);
}

#[test]
fn only_a_span_with_words_in_one_paragraph_is_accepted() {
    // Nghiệm thu P-M93 ca 8, bất biến 7: chữ không cần trùng tên hồ sơ.
    let case = Case::with(&["Ông lão   chèo đò.", "Ông Sáu"]);
    let sau = case.profile("Ông Sáu");
    let across = TextSpan {
        start: span("p0", 0, 0).start,
        end: span("p1", 0, 3).end,
    };
    for at in [
        across,
        span("p0", 7, 10),
        span("p0", 4, 4),
        span("p0", 17, 18),
    ] {
        assert_eq!(
            field(case.decide(&at, confirm(sau))),
            invalid("place"),
            "{at:?}"
        );
        assert_eq!(
            field(case.decide(&at, LinkDecision::Reject)),
            invalid("place")
        );
    }
    assert_eq!(
        field(case.decide(&span("p0", 5, 2), confirm(sau))),
        invalid("end")
    );
    case.assert_untouched();
    let link = case.decide(&span("p0", 0, 17), confirm(sau)).unwrap();
    assert_eq!(case.name_id(link.link_id.unwrap()), None);
}

#[test]
fn repeated_names_in_nfc_and_nfd_keep_their_own_anchor() {
    // Nghiệm thu P-M93 ca 9: «Sáu» NFC dài 3, NFD dài 4; gõ thêm một «Sáu» nữa ở đầu đoạn.
    let body = "Sáu gọi, Sa\u{301}u thưa, Sáu cười.";
    let mut case = Case::with(&[body]);
    let (one, two) = (case.profile("Sáu"), case.profile("Tám"));
    let spans = |body: &str| {
        let shift = body.chars().count() as i64;
        move |start: i64, end: i64| span("p0", start + shift, end + shift)
    };
    let at = spans("");
    let first = case.decide(&at(0, 3), confirm(one)).unwrap();
    let second = case.decide(&at(9, 13), confirm(two)).unwrap();
    assert_ne!(first.anchor_id, second.anchor_id);
    let excerpt = case.vault.read(DbFile::Workspace, |conn| {
        anchor::read_current(conn, second.anchor_id)
    });
    let excerpt = excerpt.unwrap().unwrap().boundary_excerpt.unwrap();
    assert_eq!(excerpt, "Sa\u{301}u");

    let added = "Sáu ơi, ";
    case.save(&[&format!("{added}{body}")]);
    let at = spans(added);
    assert_eq!(
        case.places(),
        [(at(0, 3), Some(one)), (at(9, 13), Some(two))]
    );
}

#[test]
fn the_profile_must_be_usable_in_the_story() {
    // Nghiệm thu P-M93 ca 10, 24: hồ sơ sai Truyện, Lưu trữ, không có, đã gộp; không để lại gì.
    let case = Case::new();
    let other = lib_story_create(&case.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    set_wiki_level(&case.vault, ScopeTarget::Story(other), ModuleLevel::Basic);
    let at = word(BODY, "Ông Sáu");
    let elsewhere = case.profile_in(other.0, "Ông Sáu");
    assert_eq!(
        field(case.decide(&at, confirm(elsewhere))),
        invalid("profile_id")
    );
    assert_eq!(
        code(case.decide(&at, confirm(Uuid::new_v4()))),
        "notfound.object"
    );
    for scope in [case.story, case.library] {
        let archived = case.profile_in(scope, "Ông Sáu cũ");
        case.archive(archived);
        assert_eq!(
            code(case.decide(&at, confirm(archived))),
            "notfound.archived"
        );
    }
    case.assert_untouched();
    assert_eq!(case.count("scope_shared_refs"), 0);

    let (source, current) = (case.profile("Sáu"), case.profile("Ông Sáu"));
    merge_profiles(&case.vault, OpId::new(), source, current, 4).unwrap();
    case.decide(&at, confirm(source)).unwrap();
    let stored: [u8; 16] = case
        .dir
        .workspace()
        .query_row("SELECT profile_id FROM wiki_text_links", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(Uuid::from_bytes(stored), current);
}

#[test]
fn a_link_follows_a_merge_and_its_undo() {
    // Nghiệm thu P-M93 ca 11 và bất biến 8: Lưu trữ sau khi xác nhận thì liên kết giữ nguyên.
    let case = Case::new();
    let (sau, boatman) = (case.profile("Ông Sáu"), case.profile("Sáu lái đò"));
    let at = word(BODY, "Ông Sáu");
    case.decide(&at, confirm(sau)).unwrap();
    let merge = merge_profiles(&case.vault, OpId::new(), sau, boatman, 4).unwrap();
    assert_eq!(case.places(), [(at.clone(), Some(boatman))]);
    assert_eq!(case.linked(), [(boatman, 1)]);
    undo_merge(&case.vault, merge, 5).unwrap();
    assert_eq!(case.places(), [(at.clone(), Some(sau))]);
    case.archive(sau);
    assert_eq!(case.places(), [(at, Some(sau))]);
}

#[test]
fn the_matching_name_is_recorded_and_released_with_the_alias() {
    // Nghiệm thu P-M93 ca 12, bất biến 7: đúng dấu trước, rồi tên chính trước bí danh.
    let body = "Ông Sáu, ong sau, ÔNG SÁU, Ong Sáu, ông lái";
    let case = Case::with(&[body]);
    let sau = case.profile("Ông Sáu");
    let bare = add_alias(&case.vault, OpId::new(), sau, "ông lái", 3).unwrap();
    let primary = case
        .dir
        .workspace()
        .query_row(
            "SELECT name_id FROM wiki_names WHERE name_role = 'primary' AND profile_id = ?1",
            [sau.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .ok();
    let name_at = |text: &str| {
        let link = case.decide(&word(body, text), confirm(sau)).unwrap();
        case.name_id(link.link_id.unwrap())
    };
    for text in ["Ông Sáu", "ong sau", "ÔNG SÁU", "Ong Sáu"] {
        assert_eq!(name_at(text), primary, "{text}");
    }
    assert!(bare.is_some());
    assert_eq!(name_at("ông lái"), bare);
    // Hàng tên chính đúng khóa nhưng khác dấu nhường cho bí danh đúng dấu.
    let accents = Case::with(&["Sau tới"]);
    let profile = accents.profile("Sáu");
    accents
        .dir
        .workspace()
        .execute_batch(&format!(
            "DELETE FROM wiki_names;
             INSERT INTO wiki_names (name_id, profile_id, language_tag, name_text, name_role) VALUES
               (X'{}', X'{}', 'vi', 'Sáu', 'primary'), (X'{}', X'{}', 'vi', 'Sau', 'alias');",
            Uuid::from_u128(1).simple(),
            profile.simple(),
            Uuid::from_u128(2).simple(),
            profile.simple()
        ))
        .unwrap();
    let link = accents
        .decide(&word("Sau tới", "Sau"), confirm(profile))
        .unwrap();
    assert_eq!(
        accents.name_id(link.link_id.unwrap()),
        Some(Uuid::from_u128(2))
    );

    let before = case.linked();
    remove_alias(&case.vault, OpId::new(), sau, bare.unwrap(), 5).unwrap();
    assert_eq!(case.linked(), before);
    let kept: i64 = case
        .dir
        .workspace()
        .query_row(
            "SELECT count(*) FROM wiki_text_links WHERE name_id = ?1",
            [bare.unwrap().as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(kept, 0);
}

#[test]
fn purging_a_profile_takes_its_links_but_not_a_rejection() {
    // Nghiệm thu P-M93 ca 13, 21: đích cũ không sống lại khi đích mới bị xóa vĩnh viễn.
    let mut case = Case::new();
    let (old, new) = (case.profile("Ông Sáu"), case.profile("Sáu lái đò"));
    let link = case.decide(&word(BODY, "Ông Sáu"), confirm(old)).unwrap();
    let place = case.decide(&word(BODY, "Bà Tư"), confirm(new)).unwrap();
    let body = format!("Rồi {BODY}");
    case.save(&[&body]);
    case.change(link.anchor_id, confirm(new)).unwrap();
    case.change(place.anchor_id, LinkDecision::Reject).unwrap();
    let revisions = case.count("doc_revisions");
    case.purge(new);
    assert_eq!(case.linked(), []);
    assert_eq!(case.places(), [(word(&body, "Bà Tư"), None)]);
    assert_eq!(case.count("doc_revisions"), revisions);
    // Chỗ vừa trống nhận được quyết định mới, trên chính neo cũ.
    let again = case.decide(&word(&body, "Ông Sáu"), confirm(old)).unwrap();
    assert_eq!((again.anchor_id, again.previous), (link.anchor_id, None));
}

#[test]
fn turning_wiki_off_blocks_decisions_but_anchors_still_move() {
    // Nghiệm thu P-M93 ca 14.
    let mut case = Case::new();
    let sau = case.profile("Ông Sáu");
    let request = case.request(LinkPlace::New(word(BODY, "Ông Sáu")), confirm(sau));
    let link = case.send(&request).unwrap();
    let level = |case: &Case, level| {
        let story = ScopeTarget::Story(crate::common::id::StoryId(case.story));
        set_wiki_level(&case.vault, story, level);
    };
    level(&case, ModuleLevel::Off);
    assert_eq!(
        code(case.change(link.anchor_id, LinkDecision::Reject)),
        "module.off"
    );
    let read = case.vault.read(DbFile::Workspace, |conn| {
        list_text_links(conn, case.text.target)
    });
    assert_eq!(code(read), "contract.provider_off");
    // Lượt gửi lại được nhận ra trước khi xét công tắc.
    assert_eq!(case.send(&request).unwrap(), link);
    let body = format!("Rồi {BODY}");
    case.save(&[&body]);
    level(&case, ModuleLevel::Basic);
    assert_eq!(case.places(), [(word(&body, "Ông Sáu"), Some(sau))]);
}

#[test]
fn resending_an_operation_creates_one_link() {
    // Nghiệm thu P-M93 ca 15, bất biến 9: nhận ra trước mọi phép kiểm, khác nội dung thì từ chối.
    let mut case = Case::new();
    let (sau, tu) = (case.profile("Ông Sáu"), case.profile("Bà Tư"));
    let request = case.request(LinkPlace::New(word(BODY, "Ông Sáu")), confirm(sau));
    let first = case.send(&request).unwrap();
    assert_eq!(case.send(&request).unwrap(), first);
    for different in [
        DecideTextLink {
            decision: confirm(tu),
            ..request.clone()
        },
        DecideTextLink {
            decision: LinkDecision::Reject,
            ..request.clone()
        },
        DecideTextLink {
            decision: LinkDecision::Clear,
            ..request.clone()
        },
        DecideTextLink {
            place: LinkPlace::New(word(BODY, "Bà Tư")),
            ..request.clone()
        },
    ] {
        assert_eq!(code(case.send(&different)), "conflict.state");
    }
    case.save(&[&format!("Rồi {BODY}")]);
    assert_eq!(case.send(&request).unwrap(), first);

    let moved = case.request(LinkPlace::Anchor(first.anchor_id), confirm(tu));
    let changed = case.send(&moved).unwrap();
    assert_eq!(changed.previous, confirmed(sau));
    assert_eq!(case.send(&moved).unwrap(), changed);
    assert_eq!(case.count("text_anchors"), 1);
    assert_eq!(case.count("wiki_text_links"), 2);
}

#[test]
fn a_library_draft_cannot_hold_links() {
    // Nghiệm thu P-M93 ca 19, bất biến 10.
    let mut case = Case::new();
    let shared = case.profile_in(case.library, "Ông Sáu");
    let context = context_of(&case.vault, case.library);
    // Quyền sửa của bản văn trước còn ở editor cũ nên mở bằng editor mới.
    case.editor = Editor::new_with_anchor_hooks(case.vault.clone(), vec![Box::new(WikiAnchorSave)]);
    case.text = open_text(&case.editor, context, DocKind::Prose);
    case.save(&[BODY]);
    let result = case.decide(&word(BODY, "Ông Sáu"), confirm(shared));
    assert_eq!(field(result), invalid("target"));
    case.assert_untouched();
}

#[test]
fn a_shared_profile_is_referenced_once_and_stays_after_undo() {
    // Nghiệm thu P-M93 ca 20, 22: hoàn tác lần xác nhận đầu đưa chỗ đó về chưa quyết định.
    let case = Case::new();
    let shared = case.profile_in(case.library, "Ông Sáu");
    let at = word(BODY, "Ông Sáu");
    let link = case.decide(&at, confirm(shared)).unwrap();
    assert_eq!(case.count("scope_shared_refs"), 1);
    let cleared = case.change(link.anchor_id, LinkDecision::Clear).unwrap();
    assert_eq!(
        (cleared.link_id, cleared.previous),
        (None, confirmed(shared))
    );
    assert_eq!(case.list(), TextLinks::default());
    assert_eq!(case.count("scope_shared_refs"), 1);
    assert_eq!(
        case.change(link.anchor_id, LinkDecision::Clear)
            .unwrap()
            .previous,
        None
    );

    let again = case.decide(&at, confirm(shared)).unwrap();
    assert_eq!((again.anchor_id, again.previous), (link.anchor_id, None));
    assert_eq!(case.count("scope_shared_refs"), 1);
    assert_eq!(
        field(case.decide(&word(BODY, "Bà Tư"), LinkDecision::Clear)),
        invalid("decision")
    );
}

#[test]
fn only_the_storys_wiki_switch_matters_for_a_shared_profile() {
    // Liên kết thuộc Truyện, nên Thư viện tắt Wiki không chặn hồ sơ Dùng chung.
    let case = Case::new();
    let shared = case.profile_in(case.library, "Ông Sáu");
    let library = ScopeTarget::Library(LibraryId(case.library));
    set_wiki_level(&case.vault, library, ModuleLevel::Off);
    case.decide(&word(BODY, "Ông Sáu"), confirm(shared))
        .unwrap();
    assert_eq!(case.linked(), [(shared, 1)]);
}

#[test]
fn a_failed_decision_leaves_the_callers_transaction_clean() {
    // P-K05 ghi nhiều quyết định trong một giao dịch và đi tiếp sau một lượt lỗi.
    let case = Case::new();
    let (sau, archived) = (case.profile("Ông Sáu"), case.profile("Bà Tư"));
    case.archive(archived);
    let bad = case.request(LinkPlace::New(word(BODY, "Bà Tư")), confirm(archived));
    let good = case.request(LinkPlace::New(word(BODY, "Ông Sáu")), confirm(sau));
    case.vault
        .write(DbFile::Workspace, |tx: &Transaction<'_>| {
            assert_eq!(code(decide_text_link_in(tx, &bad, 10)), "notfound.archived");
            decide_text_link_in(tx, &good, 10).map(drop)
        })
        .unwrap();
    assert_eq!(case.count("text_anchors"), 1);
    assert_eq!(case.linked(), [(sau, 1)]);
}

#[test]
fn migration_drops_the_profile_of_existing_rejections() {
    // Nghiệm thu P-M93, migration 0006: hàng cũ giữ nguyên, hàng từ chối bỏ hồ sơ và tên.
    let directory = TestDirectory::new();
    drop(open_with_workspace_migrations_through(&directory.0, "m02_wiki", 5).unwrap());
    let conn = directory.workspace();
    conn.execute_batch(super::SAMPLE).unwrap();
    conn.execute(
        "DELETE FROM vault_capabilities WHERE capability_key = 'n4.route_merge'",
        [],
    )
    .unwrap();
    // Neo mẫu có một lần gắn; thêm lần thứ hai để có đủ hai loại quyết định.
    conn.execute_batch(
        "INSERT INTO anchor_revisions
            (anchor_id, binding_no, doc_id, revision_id, start_paragraph_id, start_offset,
             end_paragraph_id, end_offset, attachment_code, bound_utc_ms)
         SELECT anchor_id, 2, doc_id, revision_id, start_paragraph_id, start_offset,
                end_paragraph_id, end_offset, 'relinked', 3 FROM anchor_revisions
         WHERE anchor_id = (SELECT anchor_id FROM wiki_text_links) AND binding_no = 1;
         INSERT INTO wiki_text_links
         SELECT randomblob(16), profile_id, context_id, anchor_id, 2,
                (SELECT name_id FROM wiki_names LIMIT 1), 'rejected', 4 FROM wiki_text_links;",
    )
    .unwrap();
    let confirmed = |conn: &Connection| {
        conn.query_row(
            "SELECT link_id, profile_id, context_id, anchor_id, created_utc_ms
             FROM wiki_text_links WHERE confirm_code = 'confirmed'",
            [],
            |row| {
                Ok((
                    row.get::<_, Vec<u8>>(0)?,
                    row.get::<_, Vec<u8>>(1)?,
                    row.get::<_, Vec<u8>>(2)?,
                    row.get::<_, Vec<u8>>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            },
        )
        .unwrap()
    };
    let before = confirmed(&conn);
    drop(conn);
    drop(directory.open());
    let conn = directory.workspace();
    assert_eq!(confirmed(&conn), before);
    let rejected: (bool, bool) = conn
        .query_row(
            "SELECT profile_id IS NULL, name_id IS NULL FROM wiki_text_links
             WHERE confirm_code = 'rejected'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(rejected, (true, true));
    for broken in ["profile_id = NULL", "confirm_code = 'rejected'"] {
        let update = format!("UPDATE wiki_text_links SET {broken} WHERE confirm_code='confirmed'");
        assert!(conn.execute(&update, []).is_err(), "{broken}");
    }
}

/// Một Chương với `links` chỗ «Sáu», mỗi đoạn `per_paragraph` chỗ, đủ `words` chữ.
fn long_chapter(links: usize, per_paragraph: usize, words: usize) -> Vec<String> {
    let filler = "chữ ".repeat(words / links - 1);
    (0..links / per_paragraph)
        .map(|_| format!("Sáu {filler}").repeat(per_paragraph))
        .collect()
}

fn linked_chapter(links: usize, per_paragraph: usize, words: usize) -> (Case, Vec<String>) {
    let body = long_chapter(links, per_paragraph, words);
    let texts: Vec<_> = body.iter().map(String::as_str).collect();
    let case = Case::with(&texts);
    let profiles: Vec<_> = (0..20).map(|i| case.profile(&format!("Sáu {i}"))).collect();
    let step = (body[0].chars().count() / per_paragraph) as i64;
    case.vault
        .write(DbFile::Workspace, |tx| {
            for index in 0..links {
                let start = (index % per_paragraph) as i64 * step;
                let at = span(&format!("p{}", index / per_paragraph), start, start + 3);
                let request = case.request(
                    LinkPlace::New(at),
                    confirm(profiles[index % profiles.len()]),
                );
                decide_text_link_in(tx, &request, 10)?;
            }
            Ok(())
        })
        .unwrap();
    (case, body)
}

fn statements(case: &Case) -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    COUNT.store(0, Ordering::SeqCst);
    let conn = case.dir.workspace();
    conn.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        Some(|_| {
            COUNT.fetch_add(1, Ordering::SeqCst);
        }),
    );
    list_text_links(&conn, case.text.target).unwrap();
    conn.trace_v2(TraceEventCodes::empty(), None);
    COUNT.load(Ordering::SeqCst)
}

#[test]
fn reading_runs_a_fixed_number_of_statements() {
    // Nghiệm thu P-M93 ca 16: số câu SQL khi đọc không tăng theo số liên kết.
    let few = statements(&linked_chapter(2, 1, 40).0);
    let (case, _) = linked_chapter(40, 4, 400);
    assert_eq!(case.list().links.len(), 40);
    assert!(few > 0);
    assert_eq!(statements(&case), few);
}

#[test]
#[ignore = "500 links in 20000 words, timing only"]
fn saves_and_reads_500_links() {
    // Nghiệm thu P-M93 ca 16: 500 liên kết rải trong 50 đoạn, rồi cả 500 ở một đoạn.
    let mut report = String::new();
    for per_paragraph in [10, 500] {
        let started = Instant::now();
        let (mut case, mut body) = linked_chapter(500, per_paragraph, 20_000);
        let decided = started.elapsed();
        body[0].insert_str(0, "Sáu ơi, ");
        let texts: Vec<_> = body.iter().map(String::as_str).collect();
        let started = Instant::now();
        case.save(&texts);
        let saved = started.elapsed();
        let started = Instant::now();
        let list = case.list();
        let read = started.elapsed();
        assert_eq!((list.links.len(), list.lost.len()), (500, 0));
        assert_eq!(list.links[0].attachment, Attachment::Relinked);
        report += &format!(
            "{per_paragraph} per paragraph: setup {decided:?}, save {saved:?}, list {read:?}\n"
        );
    }
    std::fs::write(std::env::temp_dir().join("p-m93-timing.txt"), report).unwrap();
}

mod candidates;
mod citations;
mod moves;
mod rename;
mod returning;
mod take_over;
