//! Nghiệm thu P-G47: tên đã gắn đi theo chữ khi đoạn bị tách, nối hay dời. Bản văn của ca 1 đến 6 do
//! trình soạn thật tạo ra (`app/tests/name-anchors.spec.js`).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;

#[derive(Deserialize)]
struct Moves {
    body: Vec<String>,
    moves: BTreeMap<String, Vec<Vec<(String, String)>>>,
}

/// Đoạn và chữ của tên, đếm chữ trùng trong đoạn từ 0.
type Named<'a> = (&'a str, &'a str, usize);

const SEVEN: [Named<'_>; 7] = [
    ("p0", "Ông Sáu", 0),
    ("p0", "Bà Tư", 0),
    ("p0", "Ông Sáu", 1),
    ("p1", "Hạnh", 0),
    ("p1", "Hạnh", 1),
    ("p1", "Hạnh", 2),
    ("p2", "Ông Sáu", 0),
];

impl Case {
    fn save_as(&mut self, paragraphs: &[(String, String)]) {
        let nodes: Vec<_> = paragraphs
            .iter()
            .map(|(id, text)| {
                let mut node = json!({"type": "paragraph", "attrs": {"id": id}});
                if !text.is_empty() {
                    node["content"] = json!([{"type": "text", "text": text}]);
                }
                node
            })
            .collect();
        self.text.rev = self
            .editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target: self.text.target,
                pane_id: PANE.into(),
                edit_token: self.text.token,
                expected_rev: self.text.rev,
                save_kind: SaveKind::Auto,
                content: json!({"type": "doc", "content": nodes}),
            })
            .unwrap()
            .revision_id;
    }
}

fn owned(paragraphs: &[(&str, &str)]) -> Vec<(String, String)> {
    paragraphs
        .iter()
        .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
        .collect()
}

/// Mỗi tên một hồ sơ riêng, để thấy tên nào về chỗ nào chứ không chỉ đếm; `Hạnh` cuối cùng là chỗ đã
/// từ chối.
struct Book {
    case: Case,
    anchors: Vec<Uuid>,
}

impl Book {
    fn new(body: &[(String, String)], names: &[Named<'_>], rejected: Option<usize>) -> Self {
        let texts: Vec<_> = body.iter().map(|(_, text)| text.as_str()).collect();
        let case = Case::with(&texts);
        let anchors = names
            .iter()
            .enumerate()
            .map(|(index, (paragraph, word, at))| {
                let at = nth(paragraph, text_of(body, paragraph), word, *at);
                let decision = if rejected == Some(index) {
                    LinkDecision::Reject
                } else {
                    confirm(case.profile(&format!("Hồ sơ {index}")))
                };
                case.decide(&at, decision).unwrap().anchor_id
            })
            .collect();
        Self { case, anchors }
    }

    /// Chỗ của từng tên theo thứ tự gắn; `None` là đã mất chỗ.
    fn found(&self) -> Vec<Option<TextSpan>> {
        let list = self.case.list();
        self.anchors
            .iter()
            .map(|id| {
                list.links
                    .iter()
                    .find(|link| link.anchor_id == *id)
                    .map(|link| link.span.clone())
            })
            .collect()
    }

    #[track_caller]
    fn expect(&self, saved: &[(String, String)], places: &[Option<Named<'_>>]) {
        let expected: Vec<_> = places
            .iter()
            .map(|place| place.map(|(id, word, at)| nth(id, text_of(saved, id), word, at)))
            .collect();
        assert_eq!(self.found(), expected);
    }
}

fn text_of<'a>(paragraphs: &'a [(String, String)], id: &str) -> &'a str {
    let found = paragraphs.iter().find(|(known, _)| known == id);
    &found.unwrap().1
}

fn moves() -> Moves {
    serde_json::from_str(include_str!(
        "../../../../../../../app/tests/fixtures/p-g47/paragraph-moves.json"
    ))
    .unwrap()
}

/// Chạy một thao tác của trình soạn thật rồi so chỗ của bảy tên sau mỗi lượt lưu. `changed` chỉ kể
/// các tên không còn ở chỗ đầu tiên.
#[track_caller]
fn run(name: &str, changed: &[&[(usize, Option<Named<'_>>)]]) {
    let moves = moves();
    let body: Vec<_> = (0..)
        .map(|index| format!("p{index}"))
        .zip(moves.body)
        .collect();
    let mut book = Book::new(&body, &SEVEN, Some(5));
    let saves = &moves.moves[name];
    assert_eq!(saves.len(), changed.len());
    for (saved, changed) in saves.iter().zip(changed) {
        book.case.save_as(saved);
        let mut places = SEVEN.map(Some);
        for (index, place) in *changed {
            places[*index] = *place;
        }
        book.expect(saved, &places);
    }
    let rejected = book.case.list().links.into_iter();
    let rejected: Vec<_> = rejected
        .filter(|link| matches!(link.decision, PlaceDecision::Rejected))
        .map(|link| link.anchor_id)
        .collect();
    if changed.last().unwrap().iter().all(|(_, to)| to.is_some()) {
        assert_eq!(rejected, [book.anchors[5]]);
    }
}

#[test]
fn splitting_a_paragraph_keeps_all_seven_names() {
    // Ca 1, ca 1b, và ba đoạn trong một lượt lưu.
    run(
        "split_before_two_names",
        &[&[
            (1, Some(("new1", "Bà Tư", 0))),
            (2, Some(("new1", "Ông Sáu", 0))),
        ]],
    );
    run(
        "split_between_repeats",
        &[&[(5, Some(("new1", "Hạnh", 0)))]],
    );
    run(
        "split_into_three",
        &[&[
            (4, Some(("new1", "Hạnh", 0))),
            (5, Some(("new2", "Hạnh", 0))),
        ]],
    );
}

const WHOLE_PARAGRAPH: [(usize, Option<Named<'_>>); 3] = [
    (3, Some(("new1", "Hạnh", 0))),
    (4, Some(("new1", "Hạnh", 1))),
    (5, Some(("new1", "Hạnh", 2))),
];

#[test]
fn enter_at_the_start_moves_the_whole_paragraph() {
    // Ca 2. Trình soạn nay để câu văn giữ ID (P-G63, Phần 2), nên tên không phải dời.
    run("split_at_start", &[&[]]);
    // Dạng trước P-G63, còn trong kho đang dùng và khi khôi phục mốc: câu văn mang ID mới.
    let body = [
        ("p0", "Mở đầu."),
        ("p1", "Hạnh chờ. Hạnh ngủ."),
        ("p2", "Hết."),
    ];
    check(
        &body,
        &[("p1", "Hạnh", 0), ("p1", "Hạnh", 1)],
        &[
            ("p0", "Mở đầu."),
            ("p1", ""),
            ("new1", "Hạnh chờ. Hạnh ngủ."),
            ("p2", "Hết."),
        ],
        &[Some(("new1", "Hạnh", 0)), Some(("new1", "Hạnh", 1))],
    );
}

#[test]
fn joining_two_paragraphs_keeps_the_names() {
    // Ca 3.
    run(
        "join_up",
        &[&[
            (3, Some(("p0", "Hạnh", 0))),
            (4, Some(("p0", "Hạnh", 1))),
            (5, Some(("p0", "Hạnh", 2))),
        ]],
    );
}

const LOST: [(usize, Option<Named<'_>>); 3] = [(3, None), (4, None), (5, None)];

#[test]
fn a_whole_paragraph_cut_and_pasted_takes_its_names() {
    // Ca 4, và khi lượt tự lưu chen vào giữa lúc cắt và lúc dán.
    run("cut_to_the_end", &[&WHOLE_PARAGRAPH]);
    run("cut_saved_then_pasted", &[&LOST, &WHOLE_PARAGRAPH]);
}

#[test]
fn a_moved_sentence_or_a_copy_is_not_guessed() {
    // Ca 5. Hồi quy, xanh trên mã cũ.
    run(
        "cut_a_sentence",
        &[&[(4, None), (5, Some(("p1", "Hạnh", 1)))]],
    );
    run("copied_to_the_end", &[&[]]);
}

#[test]
fn undoing_a_split_puts_the_names_back() {
    // Ca 6.
    run(
        "split_then_undone",
        &[
            &[
                (1, Some(("new1", "Bà Tư", 0))),
                (2, Some(("new1", "Ông Sáu", 0))),
            ],
            &[],
        ],
    );
}

#[test]
fn a_split_inside_the_name_loses_it() {
    // Ca 7. Hồi quy, xanh trên mã cũ. Hoàn tác thì chữ về đúng chỗ (P-G03).
    run("split_inside_a_name", &[&[(6, None)], &[]]);
}

/// Gắn các tên trong `before`, lưu `after`, rồi so chỗ.
#[track_caller]
fn check(
    before: &[(&str, &str)],
    names: &[Named<'_>],
    after: &[(&str, &str)],
    places: &[Option<Named<'_>>],
) {
    let mut book = Book::new(&owned(before), names, None);
    let after = owned(after);
    book.case.save_as(&after);
    book.expect(&after, places);
}

#[test]
fn a_paragraph_with_two_places_or_two_owners_is_not_followed() {
    let three = [("p0", "Trời sáng."), ("p1", "Hạnh cười."), ("p2", "Hết.")];
    let hanh = ("p1", "Hạnh", 0);
    // Dán hai lần.
    check(
        &three,
        &[hanh],
        &[
            ("p0", "Trời sáng."),
            ("p1", ""),
            ("p2", "Hết."),
            ("a", "Hạnh cười."),
            ("b", "Hạnh cười."),
        ],
        &[None],
    );
    // Đoạn giống hệt vốn có sẵn không phải là đoạn dán.
    let twins = [
        ("p0", "Hạnh cười."),
        ("p1", "Trời sáng."),
        ("p2", "Hạnh cười."),
    ];
    check(
        &twins,
        &[("p0", "Hạnh", 0)],
        &[("p1", "Trời sáng."), ("p2", "Hạnh cười.")],
        &[None],
    );
    // Hai đoạn giống nhau cùng bị cắt, chỉ một đoạn được dán: không biết là đoạn nào.
    check(
        &twins,
        &[("p0", "Hạnh", 0), ("p2", "Hạnh", 0)],
        &[("p1", "Trời sáng."), ("a", "Hạnh cười.")],
        &[None, None],
    );
    // Đoạn cũ còn gần đủ chữ, bản chép ở dưới: tên bị xóa ở đoạn cũ không nhảy sang bản chép.
    check(
        &[("p0", "Đêm ấy trời mưa rất to, Hạnh cười."), ("p1", "Hết.")],
        &[("p0", "Hạnh", 0)],
        &[
            ("p0", "Đêm ấy trời mưa rất to, cười."),
            ("p1", "Hết."),
            ("a", "Đêm ấy trời mưa rất to, Hạnh cười."),
        ],
        &[None],
    );
    // Dán vào một đoạn trống có sẵn thì vẫn là một chỗ duy nhất.
    check(
        &[("p0", "Hạnh cười."), ("p1", "Trời sáng."), ("p2", "Nắng")],
        &[("p0", "Hạnh", 0)],
        &[("p0", ""), ("p1", "Trời sáng."), ("p2", "Hạnh cười.")],
        &[Some(("p2", "Hạnh", 0))],
    );
}

#[test]
fn a_split_with_other_edits_only_moves_names_it_can_place() {
    let body = [("p0", "Hạnh chờ. Hạnh ngồi. Hạnh ngủ. Mưa rơi.")];
    let names = [("p0", "Hạnh", 0), ("p0", "Hạnh", 1), ("p0", "Hạnh", 2)];
    // Sửa chữ quanh tên trong cùng lượt lưu: tên còn từ đứng cạnh thì theo sang.
    check(
        &body,
        &names,
        &[
            ("p0", "Hạnh chờ. "),
            ("a", "Hạnh ngồi yên. Hạnh ngủ. Mưa rơi mãi."),
        ],
        &[
            Some(("p0", "Hạnh", 0)),
            Some(("a", "Hạnh", 0)),
            Some(("a", "Hạnh", 1)),
        ],
    );
    // Xóa một trong hai câu giống hệt: không biết câu nào còn.
    check(
        &[("p0", "Mưa rơi. Hạnh cười. Hạnh cười. Hết chuyện rồi.")],
        &[("p0", "Hạnh", 0), ("p0", "Hạnh", 1)],
        &[("p0", "Mưa rơi. "), ("a", "Hạnh cười. Hết chuyện rồi.")],
        &[None, None],
    );
    // Tách giữa một tên, chỗ còn lại của đoạn trên kết bằng đúng chữ đó: không nhận nhầm tên bên cạnh.
    check(
        &[("p0", "Hạnh, Hạnh, Hạnh")],
        &names,
        &[("p0", "Hạnh, Hạnh"), ("a", ", Hạ"), ("b", "nh")],
        &[Some(("p0", "Hạnh", 0)), Some(("p0", "Hạnh", 1)), None],
    );
}

// Nghiệm thu P-G63 ca 6: nối hai đoạn rồi tách ở chỗ khác, hoặc tách rồi nối phần dưới với đoạn kế, trong một lượt
// lưu. Tên ở phần cuối theo chữ sang đoạn mới.
#[test]
fn moving_a_break_in_one_save_keeps_the_names_below_it() {
    let body = [
        ("p0", "Sáu nhìn bến sông."),
        ("p1", "Đò sang chậm. Hạnh ngồi chờ bà Tư."),
        ("p2", "Hết."),
    ];
    check(
        &body,
        &[("p0", "Sáu", 0), ("p1", "Hạnh", 0), ("p1", "bà Tư", 0)],
        &[
            ("p0", "Sáu nhìn bến sông.Đò sang chậm. "),
            ("x", "Hạnh ngồi chờ bà Tư."),
            ("p2", "Hết."),
        ],
        &[
            Some(("p0", "Sáu", 0)),
            Some(("x", "Hạnh", 0)),
            Some(("x", "bà Tư", 0)),
        ],
    );
    check(
        &body,
        &[("p0", "bến", 0), ("p1", "Hạnh", 0)],
        &[
            ("p0", "Sáu nhìn "),
            ("x", "bến sông.Đò sang chậm. Hạnh ngồi chờ bà Tư."),
            ("p2", "Hết."),
        ],
        &[Some(("x", "bến", 0)), Some(("x", "Hạnh", 0))],
    );
}

#[test]
#[ignore = "500 links in 20000 words, timing only"]
fn saves_a_split_with_500_links() {
    // Nghiệm thu P-G47, miền hỗ trợ: gõ một chữ, rồi Enter ở giữa đoạn đầu, rồi Backspace nối lại.
    let mut report = String::new();
    for per_paragraph in [10, 500] {
        let (mut case, body) = linked_chapter(500, per_paragraph, 20_000);
        let mut paragraphs: Vec<_> = (0..).map(|index| format!("p{index}")).zip(body).collect();
        let time = |case: &mut Case, paragraphs: &[(String, String)]| {
            let started = Instant::now();
            case.save_as(paragraphs);
            (started.elapsed(), case.list().lost.len())
        };
        paragraphs[0].1.insert_str(0, "Rồi ");
        let typed = time(&mut case, &paragraphs);
        let first = paragraphs[0].1.clone();
        let half = first.match_indices("Sáu").nth(per_paragraph / 2).unwrap().0;
        paragraphs[0].1.truncate(half);
        paragraphs.insert(1, ("split".into(), first[half..].into()));
        let split = time(&mut case, &paragraphs);
        paragraphs.remove(1);
        paragraphs[0].1 = first;
        let joined = time(&mut case, &paragraphs);
        report += &format!(
            "{per_paragraph} per paragraph (time, lost): typed {typed:?}, split {split:?}, joined {joined:?}\n"
        );
    }
    std::fs::write(std::env::temp_dir().join("p-g47-timing.txt"), report).unwrap();
}
