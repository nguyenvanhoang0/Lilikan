//! Nghiệm thu P-A86: lấy bản gói cho một Chương thì tên đã nối trong gói đi theo.

use super::*;
use lilikan_core::{
    foundation::n3_editor::{DocNotePlace, DocNoteState, EdNoteAddReq, EdNoteListReq},
    modules::m02_wiki::text_links::TextLinks,
};

const PACKAGE: &str =
    "Đêm xuống. Ông Sáu chống sào. Hạnh nhóm bếp, bé Hạt ngủ. Người lạ đứng nhìn.";

fn links(m: &Machine, target: DocTarget) -> TextLinks {
    m.read(|db| list_text_links(db, target))
}

/// Chữ trích của từng liên kết còn chỗ, kèm đúng chữ ở vị trí của nó trong `text`.
fn quotes(m: &Machine, target: DocTarget, text: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let sql = "SELECT b.boundary_excerpt,b.start_offset,b.end_offset FROM text_anchors a
               JOIN anchor_revisions b ON b.anchor_id=a.anchor_id
                    AND b.binding_no=a.current_binding_no
               JOIN doc_heads h ON h.doc_id=a.doc_id AND h.context_id=a.context_id
               WHERE b.attachment_code<>'lost' AND a.doc_id=?1 AND a.owner_part='m02_wiki'
               ORDER BY b.start_offset";
    m.read(|db| {
        let mut query = db.prepare(sql)?;
        let rows = query.query_map([target.doc_id.0.as_bytes()], |row| {
            let (from, to): (i64, i64) = (row.get(1)?, row.get(2)?);
            let here = chars[from as usize..to as usize].iter().collect();
            Ok((row.get(0)?, here))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    })
}

fn own(words: &[&str]) -> Vec<(String, String)> {
    words
        .iter()
        .map(|w| (w.to_string(), w.to_string()))
        .collect()
}

/// Nối tên ở lần xuất hiện thứ `nth` trong `text`.
fn link_in(m: &Machine, target: DocTarget, text: &str, word: &str, nth: usize, to: Uuid) -> Uuid {
    let (at, _) = text.match_indices(word).nth(nth).unwrap();
    let start = text[..at].chars().count() as i64;
    let point = |offset| Boundary {
        paragraph_id: "p0".into(),
        offset,
    };
    let span = TextSpan {
        start: point(start),
        end: point(start + word.chars().count() as i64),
    };
    let decided = m.decide(target, LinkPlace::New(span), Some(to));
    decided.link_id.unwrap()
}

// Ca 1: máy kia nối tám tên rồi viết thêm; lấy Chương thì cả tám vẫn nối đúng chữ.
#[test]
fn every_linked_name_of_the_package_arrives_on_its_own_words() {
    let case = Case::new();
    let here = case.twin();
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));
    let words = [
        "Ông Sáu",
        "sào",
        "Hạnh",
        "bếp",
        "bé",
        "Hạt",
        "Người lạ",
        "nhìn",
    ];
    for word in words {
        case.m.link(case.chapter, word, Some(case.hanh));
    }
    case.m.write(case.chapter, PACKAGE);

    let doc = case.chapter.doc_id.0;
    let package = case.package();
    let (job, receipt) = here.import(&package, &[(doc, TakeIncoming)]);
    assert_eq!(quotes(&here, case.chapter, PACKAGE), own(&words));
    assert_eq!(here.places(case.chapter), vec![Some(case.hanh); 8]);
    assert!(links(&here, case.chapter).lost.is_empty());
    let children = receipt["parent_results"][0]["children"].as_array().unwrap();
    assert_eq!(children.len(), 8);
    for child in children {
        assert_eq!(child["result"], "take_incoming");
        let id = Uuid::parse_str(child["id"].as_str().unwrap()).unwrap();
        assert_eq!(item_result(&here, job, id), "take_incoming");
    }

    // Ca 8: nhập lại cùng gói không hỏi gì và không thêm lần gắn nào.
    let before = here.rows("SELECT * FROM anchor_revisions ORDER BY anchor_id,binding_no");
    assert!(here.preview(&package).items.is_empty());
    here.import(&package, &[]);
    let after = here.rows("SELECT * FROM anchor_revisions ORDER BY anchor_id,binding_no");
    assert_eq!(before, after);
}

// Quyết định TL trên #1914, câu 1: một liên kết có ở hai máy mà mỗi bên trỏ một hồ sơ. Lấy Chương thì
// theo gói, Giữ thì theo máy; lần nào cũng chỉ còn một hàng.
#[test]
fn a_link_decided_differently_on_both_sides_follows_the_choice() {
    for choice in [TakeIncoming, KeepLocal] {
        let case = Case::new();
        let shared = case.m.link(case.chapter, "Hạnh", Some(case.hanh));
        let mother = case.m.profile(case.story, "Người mẹ");
        let here = case.twin();
        let again = || LinkPlace::Anchor(shared.anchor_id);
        here.decide(case.chapter, again(), Some(case.sau));
        here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));
        case.m.decide(case.chapter, again(), Some(mother));
        case.m.write(case.chapter, PACKAGE);
        // Cùng một liên kết ở hai bên, chỉ khác hồ sơ.
        let ids = "SELECT link_id FROM wiki_text_links";
        assert_eq!(here.rows(ids), case.m.rows(ids));
        let before = here.links();

        here.import(&case.package(), &[(case.chapter.doc_id.0, choice)]);
        assert_eq!(here.rows(ids), case.m.rows(ids));
        if choice == TakeIncoming {
            assert_eq!(here.places(case.chapter), [Some(mother)]);
            assert_eq!(quotes(&here, case.chapter, PACKAGE), own(&["Hạnh"]));
        } else {
            assert_eq!(here.places(case.chapter), [Some(case.sau)]);
            assert_eq!(here.links(), before);
        }
    }
}

// Ca 2, phần Wiki: ba tên chỉ nối ở máy, một tên không còn trong bản gói.
#[test]
fn names_linked_only_here_are_found_again_or_listed_as_lost() {
    let case = Case::new();
    let here = case.twin();
    for word in ["Hạnh", "Hạt", "Người lạ"] {
        here.link(case.chapter, word, Some(case.hanh));
    }
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));
    let incoming = "Đêm xuống. Ông Sáu chống sào. Hạnh nhóm bếp, bé Hạt ngủ.";
    case.m.write(case.chapter, incoming);
    here.import(&case.package(), &[(case.chapter.doc_id.0, TakeIncoming)]);

    assert_eq!(quotes(&here, case.chapter, incoming), own(&["Hạnh", "Hạt"]));
    let found = links(&here, case.chapter);
    assert_eq!((found.links.len(), found.lost.len()), (2, 1));
    let tasks = "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink'";
    assert_eq!(here.rows(tasks), [[Cell::Integer(0)]]);
}

/// Cùng kho, lưu mà không dò neo.
fn unhooked(m: &Machine) -> Machine {
    Machine {
        vault: m.vault.clone(),
        editor: Editor::new(m.vault.clone()),
        dir: Dir(std::env::temp_dir().join(format!("lilikan-a86-{}", Uuid::new_v4()))),
    }
}

// Ca 7: tên lặp hai lần trong một đoạn, neo ở lần thứ hai, máy gửi không dò neo khi lưu.
#[test]
fn a_repeated_name_is_followed_from_the_text_it_was_linked_in() {
    let case = Case::new();
    let twice = "Hạnh nhóm bếp. Chiều xuống, Hạnh ngủ.";
    case.m.write(case.chapter, twice);
    let here = case.twin();
    here.write(case.chapter, &format!("{twice} Máy viết thêm."));
    link_in(&case.m, case.chapter, twice, "Hạnh", 1, case.hanh);
    let longer = "Hạnh nhóm bếp thổi cơm. Chiều xuống, Hạnh ngủ.";
    unhooked(&case.m).write(case.chapter, longer);
    here.import(&case.package(), &[(case.chapter.doc_id.0, TakeIncoming)]);

    assert_eq!(quotes(&here, case.chapter, longer), own(&["Hạnh"]));
    let start = "SELECT b.start_offset FROM text_anchors a JOIN anchor_revisions b
                 ON b.anchor_id=a.anchor_id AND b.binding_no=a.current_binding_no";
    let second = longer[..longer.rfind("Hạnh").unwrap()].chars().count() as i64;
    assert_eq!(here.rows(start), [[Cell::Integer(second)]]);
}

// Ca 10, phần Wiki: tên đã mất chỗ từ trong gói.
#[test]
fn a_name_already_lost_in_the_package_stays_lost_without_a_task() {
    let case = Case::new();
    let here = case.twin();
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));
    case.m.link(case.chapter, "Người lạ", Some(case.hanh));
    case.m
        .write(case.chapter, "Ông Sáu chống sào. Hạnh nhóm bếp.");
    here.import(&case.package(), &[(case.chapter.doc_id.0, TakeIncoming)]);

    let found = links(&here, case.chapter);
    assert_eq!((found.links.len(), found.lost.len()), (0, 1));
    let kept = "SELECT b.boundary_excerpt,b.attachment_code,b.revision_id=h.working_revision_id
                FROM text_anchors a JOIN anchor_revisions b
                ON b.anchor_id=a.anchor_id AND b.binding_no=a.current_binding_no
                JOIN doc_heads h ON h.doc_id=a.doc_id AND h.context_id=a.context_id";
    let text = |value: &str| Cell::Text(value.to_owned());
    assert_eq!(
        here.rows(kept),
        [[text("Người lạ"), text("lost"), Cell::Integer(1)]]
    );
    let tasks = "SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink'";
    assert_eq!(here.rows(tasks), [[Cell::Integer(0)]]);
}

// Ca 5: ghi chú của gói gắn vào Chương.
#[test]
fn a_note_of_the_package_arrives_on_its_passage() {
    let case = Case::new();
    let here = case.twin();
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));
    let target = case.chapter;
    let note = Uuid::new_v4();
    let revision_id = case.m.rev(target);
    let point = |offset| Boundary {
        paragraph_id: "p0".into(),
        offset,
    };
    let range = anchor::AnchorRange {
        revision_id,
        start: point(0),
        end: point("Ông Sáu".chars().count() as i64),
    };
    case.m
        .vault
        .write(DbFile::Workspace, |tx| {
            let id = anchor::create(tx, target, "note", "n3", &range, 5)?;
            tx.execute(
                "INSERT INTO doc_notes
                    (note_id,doc_id,context_id,anchor_id,body,created_utc_ms,updated_utc_ms)
                 VALUES (?1,?2,?3,?4,'Xem lại đoạn này',5,5)",
                rusqlite::params![
                    note.as_bytes(),
                    target.doc_id.to_bytes(),
                    target.context_id.to_bytes(),
                    id.as_bytes()
                ],
            )?;
            Ok(())
        })
        .unwrap();
    case.m.write(target, PACKAGE);
    here.import(&case.package(), &[(target.doc_id.0, TakeIncoming)]);

    let placed = "SELECT n.body,b.boundary_excerpt,b.start_offset FROM doc_notes n
                  JOIN text_anchors a USING (anchor_id) JOIN anchor_revisions b
                  ON b.anchor_id=a.anchor_id AND b.binding_no=a.current_binding_no
                  JOIN doc_heads h ON h.working_revision_id=b.revision_id";
    let text = |value: &str| Cell::Text(value.to_owned());
    let start = PACKAGE[..PACKAGE.find("Ông Sáu").unwrap()].chars().count() as i64;
    assert_eq!(
        here.rows(placed),
        [[
            text("Xem lại đoạn này"),
            text("Ông Sáu"),
            Cell::Integer(start)
        ]]
    );
}

// P-G01 ca 8: ghi chú của cả đoạn trong gói, máy gửi nối, tách hay xóa đoạn mà không dò neo khi lưu.
#[test]
fn a_paragraph_note_of_the_package_follows_joined_and_split_paragraphs() {
    use DocNoteState::{Attached, Lost};
    let (first, second) = ("Ông Sáu chống sào.", "Hạnh nhóm bếp, bé Hạt ngủ.");
    let joined = format!("{first}{second}");
    type Sent<'a> = &'a [(&'a str, &'a str)];
    let cases: [(Sent<'_>, &str, DocNoteState); 4] = [
        (
            &[("p0", first), ("p1", second), ("p2", "Hết.")],
            "p1",
            Attached,
        ),
        (&[("p0", &joined)], "p0", Attached),
        (&[("p0", first), ("p1", ""), ("n1", second)], "n1", Attached),
        (&[("p0", first)], "p1", Lost),
    ];
    for (sent, paragraph, state) in cases {
        let case = Case::new();
        let target = case.chapter;
        let start = [("p0", first), ("p1", second)];
        case.m.write_paragraphs(target, &start);
        let here = case.twin();
        here.write_paragraphs(target, &[start[0], start[1], ("x", "Máy viết thêm.")]);
        let request = EdNoteAddReq {
            op_id: OpId::new(),
            target,
            revision_id: case.m.rev(target),
            place: DocNotePlace::Paragraph {
                paragraph_id: "p1".into(),
            },
            body: "Xem lại đoạn này".into(),
        };
        case.m.editor.ed_note_add(request).unwrap();
        unhooked(&case.m).write_paragraphs(target, sent);
        here.import(&case.package(), &[(target.doc_id.0, TakeIncoming)]);

        let listed = here.editor.ed_note_list(EdNoteListReq { target }).unwrap();
        let [note] = <[_; 1]>::try_from(listed.notes).unwrap();
        let anchor = note.anchor.unwrap();
        let found = (anchor.start.paragraph_id.as_str(), anchor.state);
        assert_eq!(found, (paragraph, state), "{sent:?}");
    }
}
