//! Nghiệm thu P-G03: chữ trở về đúng chỗ cũ thì liên kết tên trở về, qua đường lưu N3 thật.

use std::{collections::BTreeMap, time::Duration};

use super::*;
use crate::{
    common::breakpoint::with_breakpoints,
    foundation::{
        n3_editor::anchor::{AnchorRange, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice},
        n4_versions::{VerRestoreReq, ver_restore},
    },
};

const ARRIVES: &str = "Ông Sáu đến.";

impl Case {
    /// Số neo đang mất chỗ mà còn quyết định.
    fn lost(&self) -> usize {
        self.list().lost.len()
    }

    /// Các neo, liên kết và quyết định, không kể số lần gắn.
    fn decisions(&self) -> Vec<(Uuid, Uuid, TextSpan, PlaceDecision)> {
        let links = self.list().links.into_iter();
        links
            .map(|link| (link.anchor_id, link.link_id, link.span, link.decision))
            .collect()
    }

    fn anchor_in(&self, role: &str, owner: &str, at: TextSpan) -> Uuid {
        let range = AnchorRange {
            revision_id: self.text.rev,
            start: at.start,
            end: at.end,
        };
        self.vault
            .write(DbFile::Workspace, |tx| {
                anchor::create(tx, self.text.target, role, owner, &range, 1)
            })
            .unwrap()
    }

    fn attachment(&self, anchor_id: Uuid) -> Attachment {
        self.vault
            .read(DbFile::Workspace, |conn| {
                anchor::read_current(conn, anchor_id)
            })
            .unwrap()
            .unwrap()
            .attachment
    }
}

#[test]
fn undoing_a_replacement_brings_every_link_back() {
    // Ca 1: bốn chỗ, hai chỗ trong một đoạn; sáu lượt gõ và lưu xen giữa; một chỗ đã từ chối.
    let body = [
        "Ông Sáu chống sào. Bà Tư gọi Ông Sáu.",
        "Đêm ấy Ông Sáu thức.",
        "Ông Sáu cười.",
        "Trời sáng.",
    ];
    let mut case = Case::with(&body);
    let sau = case.profile("Ông Sáu");
    let places = [("p0", 0, 0), ("p0", 0, 1), ("p1", 1, 0), ("p2", 2, 0)];
    for (paragraph, index, at) in places {
        let at = nth(paragraph, body[index], "Ông Sáu", at);
        let decision = match paragraph {
            "p2" => LinkDecision::Reject,
            _ => confirm(sau),
        };
        case.decide(&at, decision).unwrap();
    }
    let before = case.decisions();
    let (rows, anchors) = (case.count("wiki_text_links"), case.count("text_anchors"));

    let replaced = body.map(|text| text.replace("Ông Sáu", "Ông Tám"));
    let mut texts = replaced.clone();
    case.save(&texts.each_ref().map(String::as_str));
    assert_eq!((case.lost(), case.linked()), (4, vec![]));
    for index in 0..6 {
        texts[index % 4].push_str(" Rồi");
        case.save(&texts.each_ref().map(String::as_str));
    }
    assert_eq!(case.lost(), 4);
    case.save(&replaced.each_ref().map(String::as_str));
    assert_eq!(case.lost(), 4);

    case.save(&body);
    assert_eq!(case.decisions(), before);
    assert_eq!((case.lost(), case.linked()), (0, vec![(sau, 3)]));
    assert_eq!(
        (case.count("wiki_text_links"), case.count("text_anchors")),
        (rows, anchors)
    );

    // Neo đã trở về lại đi theo chữ như neo thường.
    let mut moved = body;
    moved[1] = "Rồi đêm ấy Ông Sáu thức.";
    case.save(&moved);
    assert!(
        case.places()
            .contains(&(nth("p1", moved[1], "Ông Sáu", 0), Some(sau)))
    );
}

#[test]
fn a_restored_paragraph_brings_its_link_back() {
    // Ca 2: đoạn cùng ID trở lại. Bản ngay trước không có đoạn đó.
    let mut case = Case::with(&["Trời sáng.", ARRIVES]);
    let sau = case.profile("Ông Sáu");
    let at = nth("p1", ARRIVES, "Ông Sáu", 0);
    case.decide(&at, confirm(sau)).unwrap();
    case.save(&["Trời sáng."]);
    case.save(&["Trời sáng. Gió lên."]);
    assert_eq!(case.lost(), 1);
    case.save(&["Trời sáng.", ARRIVES]);
    assert_eq!((case.places(), case.lost()), (vec![(at, Some(sau))], 0));
}

#[test]
fn text_at_another_place_stays_lost() {
    // Ca 3 và kề bên: lệch một chữ, đoạn khác, khác dạng dấu đều không gắn. Hồi quy trên mã cũ.
    for (between, after) in [
        (vec!["Rồi Ông Tám đến."], vec!["Rồi Ông Sáu đến."]),
        (vec!["Ông Tám đến."], vec![" Ông Sáu đến."]),
        (vec!["Ông Tám đến.", "Bà"], vec!["Ông Tám đến.", ARRIVES]),
        (vec!["Ông Tám đến."], vec!["Ông Sa\u{301}u đến."]),
        (vec!["Ông Tám đến."], vec!["ông Sáu đến."]),
        (vec!["Ông Tám đến."], vec!["Ông Sá"]),
    ] {
        let mut case = Case::with(&[ARRIVES]);
        let sau = case.profile("Ông Sáu");
        case.decide(&word(ARRIVES, "Ông Sáu"), confirm(sau))
            .unwrap();
        case.save(&["Ông Tám đến."]);
        case.save(&between);
        case.save(&after);
        assert_eq!((case.places(), case.lost()), (vec![], 1), "{after:?}");
    }
}

#[test]
fn restoring_a_version_follows_the_same_rule() {
    // Ca 4: bản ngay trước lượt khôi phục là bản đang viết, không phải bản nguồn.
    let mut case = Case::with(&[ARRIVES]);
    let sau = case.profile("Ông Sáu");
    let at = word(ARRIVES, "Ông Sáu");
    case.decide(&at, confirm(sau)).unwrap();
    let source = case.text.rev;
    case.save(&["Ông Tám đến."]);
    assert_eq!(case.lost(), 1);
    let request = VerRestoreReq {
        op_id: OpId::new(),
        context_id: case.text.target.context_id,
        doc_id: case.text.target.doc_id,
        expected_rev: case.text.rev,
        source_revision_id: source,
    };
    ver_restore(&case.editor, request, 30).unwrap();
    assert_eq!((case.places(), case.lost()), (vec![(at, Some(sau))], 0));
}

#[test]
fn text_that_was_already_there_is_not_a_return() {
    // Ca 4b: N3 từ chối chỗ này ở lượt trước, lượt sau chỉ gõ ở đoạn khác. Hồi quy trên mã cũ.
    let mut case = Case::with(&["ra Sáu Sáu", "Trời sáng."]);
    let sau = case.profile("Sáu");
    case.decide(&word("ra Sáu Sáu", "Sáu"), confirm(sau))
        .unwrap();
    case.save(&["đi Sáu Sáu Sáu", "Trời sáng."]);
    assert_eq!(case.lost(), 1);
    case.save(&["đi Sáu Sáu Sáu", "Trời sáng. Gió"]);
    case.save(&["đi Sáu Sáu Sáu.", "Trời sáng. Gió"]);
    assert_eq!((case.places(), case.lost()), (vec![], 1));
}

#[test]
fn an_older_name_shifted_into_the_place_is_not_a_return() {
    // Ca 4c: chỗ sau chưa ai xác nhận, bị dời tới đúng vị trí cũ. Hồi quy trên mã cũ.
    let body = "Ông Sáu gọi Ông Sáu.";
    let mut case = Case::with(&[body]);
    let sau = case.profile("Ông Sáu");
    case.decide(&word(body, "Ông Sáu"), confirm(sau)).unwrap();
    case.save(&["Bác Hai gọi Ông Sáu."]);
    assert_eq!(case.lost(), 1);
    case.save(&["Ông Sáu."]);
    assert_eq!((case.places(), case.lost()), (vec![], 1));
}

#[test]
fn a_rejected_place_inside_does_not_hold_the_link_back() {
    // Ca 4d: từ chối «Sáu», xác nhận «Ông Sáu»; chỉ chỗ đã xác nhận mới chặn khi chồng một phần.
    let mut case = Case::with(&[ARRIVES]);
    let sau = case.profile("Ông Sáu");
    case.decide(&word(ARRIVES, "Sáu"), LinkDecision::Reject)
        .unwrap();
    case.decide(&word(ARRIVES, "Ông Sáu"), confirm(sau))
        .unwrap();
    let both = case.places();
    case.save(&["Bác Sáu đến."]);
    assert_eq!(case.places(), [(word("Bác Sáu đến.", "Sáu"), None)]);
    case.save(&[ARRIVES]);
    assert_eq!((case.places(), case.lost()), (both.clone(), 0));

    // Cả hai cùng mất rồi cùng trở lại.
    case.save(&["Bà Tư đến."]);
    assert_eq!(case.lost(), 2);
    case.save(&[ARRIVES]);
    assert_eq!((case.places(), case.lost()), (both, 0));
}

#[test]
fn a_confirmed_link_moved_onto_the_place_keeps_it_lost() {
    // Ca 4e: chỗ còn neo được so theo vị trí của bản vừa lưu. Hồi quy trên mã cũ.
    let between = "Bà Tư thưa Sáu đến.";
    let mut case = Case::with(&[ARRIVES]);
    let (sau, boatman) = (case.profile("Ông Sáu"), case.profile("Sáu lái đò"));
    case.decide(&word(ARRIVES, "Ông Sáu"), confirm(sau))
        .unwrap();
    case.save(&[between]);
    case.decide(&word(between, "Sáu"), confirm(boatman))
        .unwrap();
    case.save(&[ARRIVES]);
    assert_eq!(case.places(), [(word(ARRIVES, "Sáu"), Some(boatman))]);
    assert_eq!(case.lost(), 1);
}

#[test]
fn a_decided_place_with_the_same_span_keeps_it_lost() {
    // Bất biến 3: trùng khít một chỗ đã quyết định, kể cả đã từ chối. Hồi quy trên mã cũ.
    let between = "Bà Tư kể: Ông Sáu.";
    let mut case = Case::with(&[ARRIVES]);
    let sau = case.profile("Ông Sáu");
    case.decide(&word(ARRIVES, "Ông Sáu"), confirm(sau))
        .unwrap();
    case.save(&["Bà Tư đến."]);
    case.save(&[between]);
    let other = case
        .decide(&word(between, "Ông Sáu"), LinkDecision::Reject)
        .unwrap();
    case.save(&[ARRIVES]);
    let list = case.list();
    assert_eq!((list.links.len(), list.lost.len()), (1, 1));
    assert_eq!(list.links[0].anchor_id, other.anchor_id);
    assert_eq!(list.links[0].span, word(ARRIVES, "Ông Sáu"));
}

#[test]
fn two_lost_links_competing_for_one_place_both_stay_lost() {
    // Bất biến 3: trùng khít thì không gắn neo nào. Hai liên kết đã xác nhận chồng một phần cũng
    // vậy, vì P-M93 bất biến 6 không cho hai liên kết chồng nhau. Hồi quy trên mã cũ.
    for (between, name) in [("Ông Sáu.", "Ông Sáu"), ("Bác Sáu gọi Ông Sáu.", "Sáu")] {
        let body = "Ông Sáu gọi Ông Sáu.";
        let mut case = Case::with(&[body]);
        let (sau, other) = (case.profile("Ông Sáu"), case.profile("Sáu lái đò"));
        case.decide(&word(body, "Ông Sáu"), confirm(sau)).unwrap();
        case.save(&["Bác Hai gọi Ông Sáu."]);
        case.save(&[between]);
        assert_eq!(case.places(), [], "{between}");
        case.decide(&word(between, name), confirm(other)).unwrap();
        case.save(&["Bà Tư về."]);
        assert_eq!(case.lost(), 2);
        case.save(&[body]);
        assert_eq!((case.places(), case.lost()), (vec![], 2), "{between}");
    }
}

/// Phần khác có neo ở cùng đoạn và chưa đăng ký vai nào để thử lại.
struct OtherPart;

impl AnchorSaveHook for OtherPart {
    fn owner_part(&self) -> &'static str {
        "m04_tl"
    }

    fn accepts(&self, _: &Transaction<'_>, _: DocTarget) -> Result<bool, AppError> {
        Ok(true)
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        assert_eq!(notice.original.attachment, Attachment::Exact);
        match notice.change {
            AnchorSaveChange::Relinked(_) => Ok(()),
            AnchorSaveChange::NeedsRelink(_) => {
                anchor::mark_lost(tx, notice.anchor_id, "m04_tl", notice.now).map(drop)
            }
        }
    }
}

#[test]
fn anchors_of_other_parts_and_roles_stay_lost() {
    // Ca 5: chỉ vai liên kết tên của Wiki được thử lại.
    let mut case = Case::with(&[ARRIVES]);
    case.editor = Editor::new_with_anchor_hooks(
        case.vault.clone(),
        vec![Box::new(WikiAnchorSave), Box::new(OtherPart)],
    );
    let target = case.text.target;
    case.text.token = case.editor.acquire_edit_rights(target, PANE).unwrap();
    let sau = case.profile("Ông Sáu");
    let at = word(ARRIVES, "Ông Sáu");
    let link = case.decide(&at, confirm(sau)).unwrap().anchor_id;
    let scene = case.anchor_in("scene_prose", "m04_tl", at.clone());
    let source = case.anchor_in("idea_source", "m02_wiki", at);
    let attachments = |case: &Case| [link, scene, source].map(|id| case.attachment(id));
    case.save(&["Ông Tám đến."]);
    assert_eq!(attachments(&case), [Attachment::Lost; 3]);
    case.save(&[ARRIVES]);
    assert_eq!(
        attachments(&case),
        [Attachment::Relinked, Attachment::Lost, Attachment::Lost]
    );
}

#[test]
fn turning_wiki_off_does_not_stop_a_return() {
    // Kề bên ca 1: neo đi theo chữ cả khi Wiki tắt, nên chữ trở về cũng vậy.
    let mut case = Case::with(&[ARRIVES]);
    let sau = case.profile("Ông Sáu");
    let at = word(ARRIVES, "Ông Sáu");
    case.decide(&at, confirm(sau)).unwrap();
    case.save(&["Ông Tám đến."]);
    let story = ScopeTarget::Story(crate::common::id::StoryId(case.story));
    set_wiki_level(&case.vault, story, ModuleLevel::Off);
    case.save(&[ARRIVES]);
    set_wiki_level(&case.vault, story, ModuleLevel::Basic);
    assert_eq!(case.places(), [(at, Some(sau))]);
}

/// Thay mọi «Sáu» bằng chữ khác cùng độ dài để mọi liên kết mất chỗ.
fn lose_all(case: &mut Case, body: &[String]) -> Vec<String> {
    let lost: Vec<_> = body.iter().map(|text| text.replace("Sáu", "Tám")).collect();
    save_all(case, &lost);
    lost
}

fn save_all(case: &mut Case, body: &[String]) {
    case.save(&body.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn a_save_reads_the_previous_text_once() {
    // Ca 10, phần đếm: mỗi bản cũ đọc một lần, mỗi đoạn so một lần, dù có bao nhiêu neo mất.
    let (mut case, body) = linked_chapter(40, 10, 400);
    lose_all(&mut case, &body);
    assert_eq!(case.lost(), 40);
    let ((), visits) = with_breakpoints(&[], || save_all(&mut case, &body)).unwrap();
    assert_eq!(case.list().links.len(), 40);
    assert_eq!(visits.get("n3.anchor.read_source"), Some(&1));
    assert_eq!(visits.get("n3.anchor.compare_paragraph"), Some(&4));
}

#[test]
#[ignore = "500 lost links in 20000 words, timing only"]
fn saves_with_500_lost_links() {
    // Ca 10: so với cùng bản văn không có liên kết. Rải ở 50 đoạn, rồi cả 500 ở một đoạn.
    let median = |mut times: Vec<Duration>| {
        times.sort();
        times[times.len() / 2]
    };
    let mut report = String::new();
    for per_paragraph in [10, 500] {
        let (mut case, body) = linked_chapter(500, per_paragraph, 20_000);
        let texts: Vec<_> = body.iter().map(String::as_str).collect();
        let mut plain = Case::with(&texts);
        let mut times: BTreeMap<_, Vec<Duration>> = BTreeMap::new();
        for round in 0..7 {
            let mut lost = lose_all(&mut case, &body);
            save_all(&mut plain, &lost);
            assert_eq!(case.lost(), 500);
            lost.last_mut().unwrap().push_str(&format!(" {round}"));
            for (kind, text) in [("typing", &lost), ("undo", &body)] {
                for (name, case) in [("linked", &mut case), ("plain", &mut plain)] {
                    let started = Instant::now();
                    save_all(case, text);
                    times
                        .entry((kind, name))
                        .or_default()
                        .push(started.elapsed());
                }
            }
            assert_eq!(case.lost(), 0);
        }
        for ((kind, name), times) in times {
            report += &format!(
                "{per_paragraph} per paragraph, {kind}, {name}: {:?}\n",
                median(times)
            );
        }
    }
    std::fs::write(std::env::temp_dir().join("p-g03-timing.txt"), report).unwrap();
}
