//! Nghiệm thu P-G01: ghi chú gắn đoạn ở lõi. Mã cũ chưa có ca dùng nào của ghi chú nên mọi ca đều đỏ vì thiếu lệnh;
//! ca của neo đầu đoạn còn đỏ riêng vì luật dò cũ làm mất neo khi nối đoạn hay Hoàn tác.

use super::super::{
    DocNote, DocNoteBoundary, DocNotePlace, DocNoteState, EdNoteAddReq, EdNoteListReq,
    EdNoteRelinkReq, EdNoteRemoveReq, EdNoteRestoreReq, EdNoteUpdateReq, NoteAnchorSave,
    notes::BODY_LIMIT,
};
use super::*;
use crate::common::error::AppError;

use DocNoteState::{Attached, Changed, Lost};

/// Một Chương đang mở để viết, lưu qua đúng điểm nối của ghi chú.
struct Case {
    editor: Editor,
    target: DocTarget,
    token: Uuid,
    revision: Uuid,
    _directory: TempDir,
}

fn place_of(paragraph_id: &str, offset: i64) -> DocNoteBoundary {
    DocNoteBoundary {
        paragraph_id: paragraph_id.into(),
        offset,
    }
}

fn span(start: (&str, i64), end: (&str, i64)) -> DocNotePlace {
    DocNotePlace::Range {
        start: place_of(start.0, start.1),
        end: place_of(end.0, end.1),
    }
}

fn whole(paragraph_id: &str) -> DocNotePlace {
    DocNotePlace::Paragraph {
        paragraph_id: paragraph_id.into(),
    }
}

/// Chỗ và trạng thái của một ghi chú: đoạn đầu, vị trí, trạng thái.
type Spot = (String, i64, DocNoteState);

fn at(paragraph_id: &str, offset: i64, state: DocNoteState) -> Spot {
    (paragraph_id.into(), offset, state)
}

impl Case {
    fn new(paragraphs: &[(&str, &str)]) -> Self {
        let (directory, editor, target, token) = setup_editing();
        let revision = opened(&editor, target).revision_id;
        let mut case = Self {
            editor,
            target,
            token,
            revision,
            _directory: directory,
        };
        case.save(paragraphs);
        case
    }

    fn save(&mut self, paragraphs: &[(&str, &str)]) {
        let content = paragraphs
            .iter()
            .map(|(id, text)| {
                let inline: Vec<_> = (!text.is_empty())
                    .then(|| json!({ "type": "text", "text": text }))
                    .into_iter()
                    .collect();
                json!({ "type": "paragraph", "attrs": { "id": id }, "content": inline })
            })
            .collect::<Vec<_>>();
        let content = json!({ "type": "doc", "content": content });
        let request = save_request(self.target, self.token, self.revision, content);
        self.revision = self
            .editor
            .ed_doc_save_with_hooks(request, &[&NoteAnchorSave])
            .unwrap()
            .revision_id;
    }

    fn request(&self, place: DocNotePlace, body: &str) -> EdNoteAddReq {
        EdNoteAddReq {
            op_id: OpId::new(),
            target: self.target,
            revision_id: self.revision,
            place,
            body: body.into(),
        }
    }

    fn add(&self, place: DocNotePlace) -> DocNote {
        self.editor
            .ed_note_add(self.request(place, "xem lại mùi dầu đèn"))
            .unwrap()
            .note
    }

    fn list(&self) -> Vec<DocNote> {
        let req = EdNoteListReq {
            target: self.target,
        };
        self.editor.ed_note_list(req).unwrap().notes
    }

    fn note(&self, id: Uuid) -> DocNote {
        self.list()
            .into_iter()
            .find(|note| note.note_id == id)
            .unwrap()
    }

    fn spot(&self, note: &DocNote) -> Spot {
        let anchor = self.note(note.note_id).anchor.unwrap();
        (anchor.start.paragraph_id, anchor.start.offset, anchor.state)
    }

    fn relink(&self, note: &DocNote, place: DocNotePlace) -> Result<DocNote, AppError> {
        let req = EdNoteRelinkReq {
            op_id: OpId::new(),
            note_id: note.note_id,
            revision_id: self.revision,
            place,
        };
        self.editor.ed_note_relink(req).map(|res| res.note)
    }

    fn remove(&self, note: &DocNote) -> Option<DocNote> {
        let req = EdNoteRemoveReq {
            op_id: OpId::new(),
            note_id: note.note_id,
        };
        self.editor.ed_note_remove(req).unwrap().note
    }

    fn restoring(&self, note: &DocNote) -> EdNoteRestoreReq {
        EdNoteRestoreReq {
            op_id: OpId::new(),
            target: self.target,
            note_id: note.note_id,
            anchor_id: note.anchor.as_ref().map(|anchor| anchor.anchor_id),
            body: note.body.clone(),
            done: note.done,
            created_utc_ms: note.created_utc_ms,
            updated_utc_ms: note.updated_utc_ms,
        }
    }

    /// Số ghi chú, số neo và số lần gắn trong kho.
    fn stored(&self) -> (i64, i64, i64) {
        self.editor
            .vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT (SELECT COUNT(*) FROM doc_notes), (SELECT COUNT(*) FROM text_anchors),
                            (SELECT COUNT(*) FROM anchor_revisions)",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )?)
            })
            .unwrap()
    }
}

const FIRST: &str = "Hạnh nghe tiếng tre gõ vào nhau, khô khốc.";
const SECOND: &str = "Bà ngoại quạt lửa cho nồi nước lá.";
const THIRD: &str = "Khói bay ngang sân.";
const START: [(&str, &str); 3] = [("p1", FIRST), ("p2", SECOND), ("p3", THIRD)];
/// «tiếng tre gõ vào nhau» trong `FIRST`.
const PICKED: (i64, i64) = (10, 31);

fn picked() -> DocNotePlace {
    span(("p1", PICKED.0), ("p1", PICKED.1))
}

// Ca 1: ghi chú của vùng đã bôi đi theo chữ khi sửa chữ quanh đó, và không đổi bản văn.
#[test]
fn a_selection_note_follows_edits_around_it() {
    let mut case = Case::new(&START);
    let before = doc_state(&case.editor, case.target);
    let note = case.add(picked());
    assert_eq!(doc_state(&case.editor, case.target), before);
    let anchor = note.anchor.clone().unwrap();
    assert_eq!(anchor.excerpt.as_deref(), Some("tiếng tre gõ vào nhau"));
    assert_eq!(
        (anchor.state, anchor.end.offset),
        (Attached, PICKED.1),
        "{note:?}"
    );
    case.save(&[
        ("p1", &format!("Đêm đó {FIRST} Rồi thôi.")),
        START[1],
        START[2],
    ]);
    assert_eq!(case.spot(&note), at("p1", PICKED.0 + 7, Attached));
}

// Ca 2: ghi chú không bôi gì ở lại đoạn dù sửa chữ nào, kể cả xóa hết chữ của đoạn.
#[test]
fn a_paragraph_note_stays_through_any_edit_in_it() {
    let mut case = Case::new(&START);
    let note = case.add(whole("p2"));
    assert_eq!(note.anchor.as_ref().unwrap().excerpt, None);
    for text in [
        "Ông ngoại quạt lửa.",
        "",
        "Viết lại từ đầu, không còn chữ cũ.",
    ] {
        case.save(&[START[0], ("p2", text), START[2]]);
        assert_eq!(case.spot(&note), at("p2", 0, Attached), "{text}");
    }
    assert_eq!(case.stored(), (1, 1, 1));
}

// Ca 2b: vùng qua nhiều đoạn, mất đoạn đầu hoặc đoạn cuối thì cần gắn lại; chỉ sửa chữ thì «chữ đã đổi».
#[test]
fn a_note_across_paragraphs_needs_both_edges() {
    let place = || span(("p1", 32), ("p3", 4));
    for left in [&START[1..], &START[..2]] {
        let mut case = Case::new(&START);
        let note = case.add(place());
        case.save(left);
        let anchor = case.note(note.note_id).anchor.unwrap();
        assert_eq!(anchor.state, Lost);
        assert!(anchor.excerpt.unwrap().contains(SECOND));
    }
    let mut case = Case::new(&START);
    let note = case.add(place());
    case.save(&[START[0], ("p2", "Bà ngoại ngồi im."), START[2]]);
    assert_eq!(case.spot(&note).2, Changed);
}

// Ca 3: ghi chú cho cả Chương không có neo.
#[test]
fn a_note_for_the_whole_doc_has_no_anchor() {
    let case = Case::new(&START);
    assert_eq!(case.add(DocNotePlace::Doc).anchor, None);
    assert_eq!(case.stored(), (1, 0, 0));
}

// Ca 4a: xóa chữ thì «chữ đã đổi», xóa cả đoạn thì «Cần gắn lại»; chữ trích còn, Hoàn tác thì về đúng chỗ.
#[test]
fn a_selection_note_returns_with_its_text() {
    let without_text = FIRST.replace("tiếng tre gõ vào nhau", "gì đó");
    let cases: [(&[(&str, &str)], DocNoteState); 2] = [
        (&[("p1", &without_text), START[1], START[2]], Changed),
        (&START[1..], Lost),
    ];
    for (edited, state) in cases {
        let mut case = Case::new(&START);
        let note = case.add(picked());
        case.save(edited);
        let anchor = case.note(note.note_id).anchor.unwrap();
        assert_eq!(anchor.state, state);
        assert_eq!(anchor.excerpt.as_deref(), Some("tiếng tre gõ vào nhau"));
        case.save(&START);
        assert_eq!(case.spot(&note), at("p1", PICKED.0, Attached));
    }
}

// Ca 4b: mất đoạn thì «Cần gắn lại», không có chữ trích; đoạn cùng ID có lại thì về đầu đoạn đó.
#[test]
fn a_paragraph_note_returns_with_its_paragraph() {
    let mut case = Case::new(&START);
    let note = case.add(whole("p2"));
    case.save(&[START[0], START[2]]);
    let anchor = case.note(note.note_id).anchor.unwrap();
    assert_eq!((anchor.state, anchor.excerpt), (Lost, None));
    // Lượt lưu không liên quan không kéo neo về đâu cả.
    case.save(&[START[0], ("p3", "Khói tan.")]);
    assert_eq!(case.spot(&note).2, Lost);
    case.save(&[START[0], START[1], ("p3", "Khói tan.")]);
    assert_eq!(case.spot(&note), at("p2", 0, Attached));
}

// Ca 4c: gắn lại từ «Cần gắn lại» và từ «chữ đã đổi»; ghi chú cả đoạn nhận neo mới vì đổi loại chỗ.
#[test]
fn relinks_to_the_selected_text() {
    let mut case = Case::new(&START);
    let (range, paragraph) = (case.add(picked()), case.add(whole("p2")));
    case.save(&[("p1", "Hạnh lặng thinh."), START[2]]);
    assert_eq!(case.spot(&range).2, Changed);
    assert_eq!(case.spot(&paragraph).2, Lost);
    for note in [&range, &paragraph] {
        let place = span(("p3", 0), ("p3", 8));
        let linked = case.relink(note, place.clone()).unwrap();
        let anchor = linked.anchor.clone().unwrap();
        assert_eq!(
            (anchor.state, anchor.excerpt.as_deref()),
            (Attached, Some("Khói bay"))
        );
        // Gửi lại thì không thêm lần gắn nào.
        let stored = case.stored();
        assert_eq!(case.relink(note, place).unwrap(), linked);
        assert_eq!(case.stored(), stored);
    }
    let kept = |note: &DocNote| {
        case.note(note.note_id).anchor.unwrap().anchor_id == note.anchor.as_ref().unwrap().anchor_id
    };
    assert!(kept(&range) && !kept(&paragraph));
    for place in [DocNotePlace::Doc, span(("p3", 2), ("p3", 2)), whole("p9")] {
        assert_eq!(
            case.relink(&range, place).unwrap_err().code,
            "input.invalid"
        );
    }
}

// Ca 5: sửa, đánh dấu, xóa rồi Hoàn tác trả đúng hàng cũ với đúng neo cũ, kể cả khi bài đã lưu thêm ở giữa.
#[test]
fn removing_and_undoing_returns_the_same_row() {
    let mut case = Case::new(&START);
    let note = case.add(picked());
    let change = |body: Option<&str>, done| {
        let req = EdNoteUpdateReq {
            op_id: OpId::new(),
            note_id: note.note_id,
            body: body.map(Into::into),
            done,
        };
        case.editor.ed_note_update(req).unwrap().note
    };
    let edited = change(Some("đổi mùi đèn"), None);
    assert_eq!((&*edited.body, edited.done), ("đổi mùi đèn", false));
    let done = change(None, Some(true));
    assert_eq!((&*done.body, done.done), ("đổi mùi đèn", true));
    assert_eq!(change(None, Some(true)), done, "no change, no write");

    assert_eq!(case.remove(&note), Some(done.clone()));
    assert_eq!(case.remove(&note), None);
    assert!(case.list().is_empty());
    case.save(&[("p1", &format!("Ừ, {FIRST}")), START[1], START[2]]);
    let request = case.restoring(&done);
    let back = case.editor.ed_note_restore(request.clone()).unwrap().note;
    let (old, new) = (done.anchor.clone().unwrap(), back.anchor.clone().unwrap());
    assert_eq!(
        DocNote {
            anchor: done.anchor.clone(),
            ..back.clone()
        },
        done
    );
    assert_eq!(new.anchor_id, old.anchor_id);
    assert_eq!((new.start.offset, new.state), (PICKED.0 + 3, Attached));
    // Gửi lại lượt Hoàn tác không thêm hàng; hàng khác mang cùng ID thì từ chối.
    assert_eq!(
        case.editor.ed_note_restore(request.clone()).unwrap().note,
        back
    );
    let other = EdNoteRestoreReq {
        body: "khác".into(),
        ..request
    };
    assert_eq!(
        case.editor.ed_note_restore(other).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(case.stored().0, 1);
}

// Ca 5: không nhận neo của ghi chú khác hay neo không có.
#[test]
fn restoring_rejects_an_anchor_that_is_not_its_own() {
    let case = Case::new(&START);
    let (gone, kept) = (case.add(picked()), case.add(picked()));
    case.remove(&gone);
    for anchor_id in [kept.anchor.unwrap().anchor_id, Uuid::new_v4()] {
        let req = EdNoteRestoreReq {
            anchor_id: Some(anchor_id),
            ..case.restoring(&gone)
        };
        assert_eq!(
            case.editor.ed_note_restore(req).unwrap_err().code,
            "input.invalid"
        );
    }
}

// Ca 9: kho chỉ đọc vẫn xem được, không ghi được.
#[test]
fn a_read_only_vault_lists_but_does_not_write() {
    let case = Case::new(&START);
    let note = case.add(picked());
    let req = case.request(picked(), "x");
    let Case {
        editor, _directory, ..
    } = case;
    editor
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities VALUES ('future.testing','future',1,0,1,'future',1)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    drop(editor);
    let editor = _directory.open();
    let target = req.target;
    let listed = editor.ed_note_list(EdNoteListReq { target }).unwrap();
    assert_eq!(listed.notes, [note]);
    assert_eq!(editor.ed_note_add(req).unwrap_err().code, "vault.read_only");
}

// Ca 10: mất phản hồi, gửi lại cùng `op_id` thì một ghi chú và một neo, kể cả khi bài đã lưu thêm ở giữa.
#[test]
fn resending_an_add_makes_one_note_and_one_anchor() {
    for place in [picked(), whole("p2"), DocNotePlace::Doc] {
        let mut case = Case::new(&START);
        let req = case.request(place, "một lần");
        let first = case.editor.ed_note_add(req.clone()).unwrap().note;
        let stored = case.stored();
        assert_eq!(
            case.editor.ed_note_add(req.clone()).unwrap().note,
            first,
            "{req:?}"
        );
        case.save(&[("p1", &format!("Ừ, {FIRST}")), START[1], START[2]]);
        let again = case.editor.ed_note_add(req.clone()).unwrap().note;
        assert_eq!(again.note_id, first.note_id);
        assert_eq!((case.stored().0, case.stored().1), (stored.0, stored.1));
        for other in [
            EdNoteAddReq {
                body: "khác".into(),
                ..req.clone()
            },
            EdNoteAddReq {
                place: whole("p3"),
                ..req.clone()
            },
        ] {
            assert_eq!(
                case.editor.ed_note_add(other).unwrap_err().code,
                "conflict.state"
            );
        }
    }
}

// Ca 12: Enter ngay trước chỗ có ghi chú. Nửa nào giữ ID cũ cũng được, ghi chú luôn theo chữ.
#[test]
fn notes_follow_their_text_to_a_new_paragraph() {
    let (head, tail) = FIRST.split_at(FIRST.find("tiếng").unwrap());
    let mut case = Case::new(&START);
    let note = case.add(picked());
    case.save(&[("p1", head), ("n1", tail), START[1], START[2]]);
    assert_eq!(case.spot(&note), at("n1", 0, Attached));

    for (upper, lower) in [("p2", "n2"), ("n2", "p2")] {
        let mut case = Case::new(&START);
        let (range, paragraph) = (case.add(span(("p2", 0), ("p2", 8))), case.add(whole("p2")));
        case.save(&[START[0], (upper, ""), (lower, SECOND), START[2]]);
        for note in [range, paragraph] {
            assert_eq!(case.spot(&note), at(lower, 0, Attached));
        }
    }
    // Enter ở giữa đoạn: phần đầu đoạn ở lại nên ghi chú của đoạn ở lại.
    let mut case = Case::new(&START);
    let note = case.add(whole("p2"));
    case.save(&[
        START[0],
        ("p2", "Bà ngoại quạt lửa"),
        ("n2", "cho nồi nước lá."),
        START[2],
    ]);
    assert_eq!(case.spot(&note), at("p2", 0, Attached));
}

// Ca 13b: Backspace nối đoạn có ghi chú vào đoạn trên thì ghi chú theo sang đoạn nhận chữ; Hoàn tác thì về.
#[test]
fn notes_follow_a_joined_paragraph_and_come_back() {
    let mut case = Case::new(&START);
    let range = case.add(span(("p2", 0), ("p2", 8)));
    let paragraph = case.add(whole("p2"));
    let upper = case.add(whole("p1"));
    case.save(&[("p1", &format!("{FIRST}{SECOND}")), START[2]]);
    let joined = i64::try_from(FIRST.chars().count()).unwrap();
    assert_eq!(case.spot(&range), at("p1", joined, Attached));
    assert_eq!(case.spot(&paragraph), at("p1", 0, Attached));
    assert_eq!(case.spot(&upper), at("p1", 0, Attached));
    case.save(&START);
    assert_eq!(case.spot(&range), at("p2", 0, Attached));
    assert_eq!(case.spot(&paragraph), at("p2", 0, Attached));
    assert_eq!(case.spot(&upper), at("p1", 0, Attached));
}

// Kề ca 13b: đã gắn lại sang đoạn khác thì đoạn cũ có lại cũng không kéo ghi chú về.
#[test]
fn a_relinked_paragraph_note_ignores_its_old_paragraph() {
    let mut case = Case::new(&START);
    let note = case.add(whole("p2"));
    case.relink(&note, whole("p1")).unwrap();
    case.save(&[START[0], START[2]]);
    case.save(&START);
    assert_eq!(case.spot(&note), at("p1", 0, Attached));
}

// Duyệt vòng 1, B1: xóa một vùng chọn trùm hết đoạn có ghi chú thì không còn chữ nào của đoạn để theo. «Cần gắn lại»,
// và Hoàn tác đưa về, kể cả khi viết tiếp ở giữa.
#[test]
fn deleting_across_a_noted_paragraph_loses_its_note_until_undo() {
    let (head, tail) = ("Hạnh nghe tiếng tre ", "ngang sân.");
    let joined = format!("{head}{tail}");
    // Chữ gõ thay vào có vài từ trùng với đoạn đã xóa.
    let retyped = format!("{head}quạt cho bà ngoại xem, rồi khói {tail}");
    let long = [START[0], ("x", "Ông Sáu chống sào."), START[1], START[2]];
    for before in [&START[..], &long] {
        for steps in [&[&joined][..], &[&retyped], &[&joined, &retyped]] {
            let mut case = Case::new(before);
            let note = case.add(whole("p2"));
            for text in steps {
                case.save(&[("p1", text)]);
                assert_eq!(case.spot(&note), at("p2", 0, Lost), "{text}");
            }
            case.save(before);
            assert_eq!(case.spot(&note), at("p2", 0, Attached), "{steps:?}");
        }
    }
}

// Kề B1: vùng xóa chỉ phạm một phần đoạn. Còn từ nửa số chữ thì ghi chú theo sang đoạn nhận chữ, ít hơn thì «Cần gắn lại».
#[test]
fn a_partly_deleted_paragraph_takes_its_note_along_from_half_its_text() {
    let cases = [
        ("quạt lửa cho nồi nước lá.", at("p1", 0, Attached)),
        ("nước lá.", at("p2", 0, Lost)),
    ];
    for (rest, expected) in cases {
        let mut case = Case::new(&START);
        let note = case.add(whole("p2"));
        case.save(&[("p1", &format!("Hạnh nghe {rest}")), START[2]]);
        assert_eq!(case.spot(&note), expected, "{rest}");
        case.save(&START);
        assert_eq!(case.spot(&note), at("p2", 0, Attached), "{rest}");
    }
}

// Kề B1: đoạn không có từ nào. Đoạn trống mất đi thì không có gì để theo; đoạn chỉ có dấu thì dấu là chữ của nó.
#[test]
fn a_paragraph_without_words_keeps_or_loses_its_note_by_its_marks() {
    for (text, expected) in [
        ("", at("p2", 0, Lost)),
        ("  ", at("p2", 0, Lost)),
        ("* * *", at("p1", 0, Attached)),
    ] {
        let before = [START[0], ("p2", text), START[2]];
        let mut case = Case::new(&before);
        let note = case.add(whole("p2"));
        case.save(&[("p1", &format!("{FIRST}{text}")), START[2]]);
        assert_eq!(case.spot(&note), expected, "{text:?}");
        case.save(&before);
        assert_eq!(case.spot(&note), at("p2", 0, Attached), "{text:?}");
    }
}

// Duyệt vòng 1, mục Nên sửa: nối hai lần rồi Hoàn tác cả hai thì về đoạn đầu tiên, lưu từng bước hay gộp một lượt.
#[test]
fn undoing_several_joins_returns_the_note_to_its_first_paragraph() {
    let once = format!("{SECOND}{THIRD}");
    let twice = format!("{FIRST}{once}");
    let one_join = [START[0], ("p2", once.as_str())];
    for undo in [&[&one_join[..], &START][..], &[&START]] {
        let mut case = Case::new(&START);
        let notes = START.map(|(id, _)| case.add(whole(id)));
        let spots = |case: &Case| notes.each_ref().map(|note| case.spot(note));
        // Hai vòng nối rồi Hoàn tác, để lịch sử cũ không kéo ghi chú đi sai ở vòng sau.
        for _ in 0..2 {
            case.save(&one_join);
            case.save(&[("p1", &twice)]);
            assert_eq!(spots(&case), [(); 3].map(|()| at("p1", 0, Attached)));
            for paragraphs in undo {
                case.save(paragraphs);
            }
            assert_eq!(
                spots(&case),
                START.map(|(id, _)| at(id, 0, Attached)),
                "{undo:?}"
            );
        }
    }
}

// Kề ca trên: chữ nối từ giữa đoạn này tới giữa đoạn kia; và đoạn nhận chữ cũng mất trước khi Hoàn tác.
#[test]
fn undoing_a_cut_or_a_deletion_after_a_join_returns_the_note() {
    let cut = [START[0], ("p2", "Bà ngoại quạt bay ngang sân.")];
    let once = format!("{SECOND}{THIRD}");
    let joined = [START[0], ("p2", once.as_str())];
    for steps in [
        &[&cut[..]][..],
        &[&joined, &START[..1]],
        &[&joined, &START[..1], &joined],
    ] {
        let mut case = Case::new(&START);
        let note = case.add(whole("p3"));
        for paragraphs in steps {
            case.save(paragraphs);
        }
        case.save(&START);
        assert_eq!(case.spot(&note), at("p3", 0, Attached), "{steps:?}");
    }
}

// Kề ca trên: Enter ở đầu đoạn đã đưa ghi chú xuống đoạn mới; đoạn trên có lại cùng lúc thì ghi chú vẫn theo chữ.
#[test]
fn undoing_joins_keeps_the_note_with_the_text_it_moved_down_with() {
    let split = [START[0], ("p2", "Trời sập tối."), ("n2", SECOND), START[2]];
    let once = format!("Trời sập tối.{SECOND}");
    let twice = format!("{FIRST}{once}");
    let mut case = Case::new(&START);
    let note = case.add(whole("p2"));
    case.save(&[START[0], ("p2", ""), ("n2", SECOND), START[2]]);
    case.save(&split);
    assert_eq!(case.spot(&note), at("n2", 0, Attached));
    case.save(&[START[0], ("p2", &once), START[2]]);
    case.save(&[("p1", &twice), START[2]]);
    assert_eq!(case.spot(&note), at("p1", 0, Attached));
    case.save(&split);
    assert_eq!(case.spot(&note), at("n2", 0, Attached));
}

// Kề ca trên: tác giả đã tự gắn lại thì đó là ý mới nhất, đoạn trước đó nữa có lại cũng không kéo ghi chú về.
#[test]
fn a_manual_relink_stops_the_note_from_returning_further() {
    let once = format!("{SECOND}{THIRD}");
    let joined = [START[0], ("p2", once.as_str())];
    let mut case = Case::new(&START);
    let note = case.add(whole("p3"));
    case.save(&joined);
    case.relink(&note, whole("p1")).unwrap();
    case.relink(&note, whole("p2")).unwrap();
    case.save(&START);
    assert_eq!(case.spot(&note), at("p2", 0, Attached));
}

// Ca 14: chữ trích có hai chỗ ở các đoạn liền kề thì không đoán.
#[test]
fn does_not_guess_between_two_matching_places() {
    let mut case = Case::new(&[("p1", "Gió. Tre gõ. Khói."), START[1]]);
    let note = case.add(span(("p1", 5), ("p1", 12)));
    case.save(&[
        ("p1", "Gió. Khói."),
        ("a", "Tre gõ."),
        ("b", "Tre gõ."),
        START[1],
    ]);
    assert_eq!(case.spot(&note), at("p1", 5, Changed));
}

// Ca 7: bản đang viết không còn chữ đó, chưa qua lượt lưu nào của ghi chú, thì vẫn nói đúng.
#[test]
fn describes_notes_against_the_working_text() {
    let mut case = Case::new(&START);
    let (range, paragraph) = (case.add(picked()), case.add(whole("p2")));
    let content = json!({ "type": "doc", "content": [
        { "type": "paragraph", "attrs": { "id": "p1" }, "content": [{ "type": "text", "text": "Khác." }] },
    ]});
    // Lưu không qua điểm nối: lần gắn còn `exact` mà chữ đã khác.
    case.revision = save(
        &case.editor,
        case.target,
        case.token,
        case.revision,
        content,
    );
    assert_eq!(case.spot(&range).2, Changed);
    assert_eq!(case.spot(&paragraph).2, Lost);
}

#[test]
fn rejects_bad_text_and_places() {
    let case = Case::new(&START);
    let longest = "ỗ".repeat(BODY_LIMIT);
    let too_long = format!("{longest}.");
    for body in ["", " \n\t", "a\u{0}b", &too_long] {
        let result = case.editor.ed_note_add(case.request(whole("p1"), body));
        assert_eq!(result.unwrap_err().code, "input.invalid");
    }
    for place in [
        whole("p9"),
        span(("p1", 3), ("p1", 3)),
        span(("p2", 0), ("p1", 1)),
        span(("p1", 0), ("p1", 9_999)),
    ] {
        let result = case.editor.ed_note_add(case.request(place, "x"));
        assert_eq!(result.unwrap_err().code, "input.invalid");
    }
    assert_eq!(case.stored(), (0, 0, 0));
    let req = case.request(whole("p1"), &format!("{}\n\t\n", &longest[3 * 3..]));
    case.editor.ed_note_add(req).unwrap();
}

// Neo của ghi chú đã xóa để lại cho Hoàn tác không được giữ bản thảo trống; ghi chú còn thì vẫn giữ.
#[test]
fn a_removed_note_does_not_keep_an_empty_draft() {
    let (_directory, editor, context_id) = setup();
    let create = || {
        editor
            .ed_doc_create(EdDocCreateReq {
                title: String::new(),
                ..create_request(context_id, OpId::new())
            })
            .unwrap()
    };
    let doc_id = create().doc_id;
    let target = DocTarget { context_id, doc_id };
    let open = opened(&editor, target);
    let paragraph = open.content["content"][0]["attrs"]["id"].as_str().unwrap();
    let note = editor
        .ed_note_add(EdNoteAddReq {
            op_id: OpId::new(),
            target,
            revision_id: open.revision_id,
            place: whole(paragraph),
            body: "ý đầu".into(),
        })
        .unwrap()
        .note;
    assert_ne!(create().doc_id, doc_id);
    let req = EdNoteRemoveReq {
        op_id: OpId::new(),
        note_id: note.note_id,
    };
    editor.ed_note_remove(req).unwrap();
    let is_empty = editor
        .vault
        .read(DbFile::Workspace, |conn| {
            super::super::is_empty_doc(conn, doc_id)
        })
        .unwrap();
    assert!(is_empty);
}

#[test]
fn the_limit_matches_the_catalog() {
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    assert_eq!(
        catalog["ghi_chu"]["chu_toi_da"]["gia_tri"].as_integer(),
        i64::try_from(BODY_LIMIT).ok()
    );
}

// Bất biến 3, số đo: Chương 20.000 tiếng với 0, 100, 500 ghi chú, nửa gắn vùng, nửa gắn đoạn. Chạy tay ở bản
// phát hành với --ignored --nocapture.
#[test]
#[ignore = "500 notes in 20000 words, timing only"]
fn saves_with_500_notes() {
    let texts: Vec<_> = (0..250)
        .map(|index| {
            (
                format!("p{index}"),
                format!("Câu {index:03} {}", "gió lùa qua mái chèo ".repeat(16)),
            )
        })
        .collect();
    fn rows(texts: &[(String, String)]) -> Vec<(&str, &str)> {
        texts.iter().map(|(id, text)| (&**id, &**text)).collect()
    }
    for count in [0, 100, 500] {
        let case = std::cell::RefCell::new(Case::new(&[("p0", "")]));
        case.borrow_mut().save(&rows(&texts));
        for index in 0..count {
            let id = &texts[index % texts.len()].0;
            let place = if index < count / 2 {
                whole(id)
            } else {
                span((id, 0), (id, 7))
            };
            case.borrow().add(place);
        }
        let time = |name: &str, texts: &[(String, String)]| {
            let rows = rows(texts);
            let clock = Instant::now();
            case.borrow_mut().save(&rows);
            eprintln!("{count} notes, {name}: {:?}", clock.elapsed());
        };
        let mut edited = texts.clone();
        edited[249].1.push('.');
        time("typing in the last paragraph", &edited);
        for (_, text) in &mut edited {
            text.insert_str(0, "Ừ, ");
        }
        time("every paragraph changes", &edited);
        edited.insert(0, ("new".into(), "Mở đầu.".into()));
        time("a new first paragraph", &edited);
        let (_, last) = edited.remove(200);
        edited[199].1.push_str(&last);
        time("two paragraphs join", &edited);
        let clock = Instant::now();
        let notes = case.borrow().list().len();
        eprintln!("{count} notes, list {notes}: {:?}", clock.elapsed());
    }
}
