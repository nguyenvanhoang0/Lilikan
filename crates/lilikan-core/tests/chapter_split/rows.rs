//! Ca 4, 5, 6, 9: từng loại hàng khi điểm chia rơi vào giữa nó, hoặc khi nó gắn cả Chương.
use std::collections::BTreeSet;

use super::fixture::*;
use lilikan_core::{
    contracts::facts::v1::{FactsProvider, Phase, StateAtRequest},
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n3_editor::{
            CheckDismissalScope, DocNoteBoundary, DocNotePlace, DocNoteState,
            EdCheckDismissalAddReq, EdCheckDismissalListReq, EdNoteAddReq, EdNoteListReq,
        },
        n4_versions::{VerCreateReq, ver_create},
        n6_framework::configuration::{CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set},
    },
    modules::{
        m02_wiki::WikiReadProvider,
        m07_facts::FactsReader,
        m10_tr::{SourceStatus, list_sources},
    },
};

/// Chia giữa đoạn p6, sau «06 Hạnh». Nửa sau của đoạn mang ID mới.
const AT: (usize, i64) = (6, 7);

fn parts(book: &Book, scene: Uuid) -> Vec<Vec<Cell>> {
    book.rows(&format!(
        "SELECT p.part_order, a.doc_id, b.attachment_code, b.boundary_excerpt,
                b.binding_no = a.current_binding_no
         FROM tl_scene_parts p JOIN text_anchors a ON a.anchor_id = p.prose_anchor_id
         JOIN anchor_revisions b ON b.anchor_id = a.anchor_id AND b.binding_no = p.prose_binding_no
         WHERE p.scene_id = x'{}' ORDER BY p.part_order",
        scene.simple()
    ))
}

fn blob(doc: DocId) -> Cell {
    Cell::Blob(doc.to_bytes().to_vec())
}

// Ca 4, 4b: cảnh giữ ID, có hai phần ở hai Chương; cả khi Timeline tắt (kho thử không bật mô-đun nào)
// và khi cảnh ở Lưu trữ.
#[test]
fn a_scene_across_the_split_keeps_its_id_in_two_chapters() {
    for archived in [false, true] {
        let book = Book::new();
        let scene = book.scene(((4, 0), (8, 32)));
        let other = book.scene(((9, 0), (9, 32)));
        if archived {
            let operation = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: scene,
                reason: None,
                now: 1,
            };
            book.tx(|tx| archive(tx, &operation, &[]));
        }
        let mention = Uuid::new_v4();
        let anchor = book.anchor("m04_tl", "mention", ((7, 3), (7, 7)));
        book.sql(
            "INSERT INTO tl_mentions (mention_id, context_id, subject_id, subject_kind,
                 mention_code, scene_id, scene_part_id, anchor_id, binding_no)
             SELECT ?1, context_id, ?2, 'wiki_profile', 'present', scene_id, scene_part_id, ?3, 1
             FROM tl_scene_parts WHERE scene_id = ?4",
            params![
                mention.as_bytes(),
                book.profile.as_bytes(),
                anchor.as_bytes(),
                scene.as_bytes()
            ],
        );
        let before = book.dump();
        let counts = book.preview(AT.0, AT.1).counts;
        assert_eq!((counts.scenes_moved, counts.scenes_cut), (1, 1));
        let (op, res) = book.split(AT.0, AT.1);
        let text = |from: usize, to: usize| {
            (from..=to)
                .map(|n| format!("{n:02} {TEXT}"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let yes = Cell::Integer(1);
        assert_eq!(
            parts(&book, scene),
            [
                vec![
                    Cell::Integer(1),
                    blob(res.first_doc_id),
                    Cell::Text("exact".into()),
                    Cell::Text(format!("{}\n06 Hạnh", text(4, 5))),
                    yes.clone(),
                ],
                vec![
                    Cell::Integer(2),
                    blob(res.second_doc_id),
                    Cell::Text("exact".into()),
                    Cell::Text(text(6, 8).replacen("06 Hạnh", "", 1)),
                    yes,
                ],
            ]
        );
        assert_eq!(parts(&book, other)[0][1], blob(res.second_doc_id));
        // Lượt nhắc ở đoạn p7 theo phần thứ hai của cảnh.
        assert_eq!(
            book.count(
                "SELECT p.part_order FROM tl_mentions m JOIN tl_scene_parts p USING (scene_part_id)"
            ),
            2
        );
        book.undo(op).unwrap();
        book.assert_same(&before);
    }
}

// Ca 4c: thứ đã cần gắn lại từ trước ở lại Chương đầu, việc đang mở giữ nguyên, không chặn lượt chia.
#[test]
fn items_already_lost_stay_with_the_first_chapter() {
    let book = Book::new();
    let scene = book.scene(((8, 0), (9, 32)));
    let link = book.link(((8, 3), (8, 7)));
    let note = book.doc_note(((9, 3), (9, 7)));
    let mut content = book.open(book.target).1;
    content["content"].as_array_mut().unwrap().drain(8..10);
    book.write(content);
    let noted = book.rows(&format!(
        "SELECT anchor_id FROM doc_notes WHERE note_id = x'{}'",
        note.simple()
    ));
    let Cell::Blob(anchor) = &noted[0][0] else {
        panic!("note has no anchor")
    };
    book.tx(|tx| anchor::mark_lost(tx, Uuid::from_slice(anchor).unwrap(), "n3", 2));
    let issues = book.rows("SELECT * FROM tl_anchor_issues");
    assert_eq!(issues.len(), 1);
    let before = book.dump();
    assert_eq!(book.preview(AT.0, AT.1).counts.already_lost, 3);

    let (op, res) = book.split(AT.0, AT.1);
    assert_eq!(book.rows("SELECT * FROM tl_anchor_issues"), issues);
    assert_eq!(parts(&book, scene)[0][1], blob(res.first_doc_id));
    let owner = |table: &str, key: &str, id: Uuid| {
        book.rows(&format!(
            "SELECT a.doc_id FROM {table} JOIN text_anchors a USING (anchor_id)
             WHERE {key} = x'{}'",
            id.simple()
        ))[0][0]
            .clone()
    };
    assert_eq!(
        owner("wiki_text_links", "link_id", link),
        blob(res.first_doc_id)
    );
    assert_eq!(owner("doc_notes", "note_id", note), blob(res.first_doc_id));
    book.undo(op).unwrap();
    book.assert_same(&before);
}

// Ca 5: vắt qua điểm chia thì ở Chương chứa đầu, biên cuối rút về điểm chia, không mất.
#[test]
fn text_across_the_split_stays_with_its_start() {
    let book = Book::new();
    let across = ((6, 3), (6, 15));
    let rows = [
        ("wiki_text_links", "link_id", book.link(across)),
        ("wiki_citations", "citation_id", book.citation(across)),
        ("idea_uses", "use_id", book.idea_use(across)),
        ("doc_notes", "note_id", book.doc_note(across)),
        ("chapter_notes", "note_id", book.chapter_note(across)),
    ];
    // Kề bên: kết thúc đúng điểm chia thì ở lại nguyên vẹn, bắt đầu đúng điểm chia thì đi theo.
    let ends_there = book.link(((6, 3), AT));
    let starts_there = book.link((AT, (6, 12)));
    let before = book.dump();
    let counts = book.preview(AT.0, AT.1).counts;
    assert_eq!(
        (counts.links_cut, counts.notes_cut, counts.links_moved),
        (2, 3, 1)
    );
    let (op, res) = book.split(AT.0, AT.1);
    for (table, key, id) in rows {
        let place = book.place(table, key, id);
        assert_eq!(
            place,
            (res.first_doc_id, "exact".into(), "Hạnh".into()),
            "{table}"
        );
    }
    let place = |id| book.place("wiki_text_links", "link_id", id);
    assert_eq!(
        place(ends_there),
        (res.first_doc_id, "exact".into(), "Hạnh".into())
    );
    assert_eq!(
        place(starts_there),
        (res.second_doc_id, "exact".into(), " nhóm".into())
    );
    book.undo(op).unwrap();
    book.assert_same(&before);
}

// Bất biến 3: lượt lưu kế tiếp ở cả hai Chương không biến neo nào thành mất.
#[test]
fn later_saves_do_not_lose_anything_that_moved() {
    let book = super::undo::full_book();
    let (_, res) = book.split(AT.0, AT.1);
    for doc_id in [res.first_doc_id, res.second_doc_id] {
        let target = DocTarget {
            doc_id,
            ..book.target
        };
        let mut content = book.open(target).1;
        content["content"]
            .as_array_mut()
            .unwrap()
            .insert(0, paragraph("new", "Gió chướng về."));
        book.save(target, content);
    }
    assert_eq!(
        book.count("SELECT count(*) FROM anchor_revisions WHERE attachment_code = 'lost'"),
        0
    );
    assert_eq!(book.count("SELECT count(*) FROM tl_anchor_issues"), 0);
}

fn fact(
    book: &Book,
    attribute: &str,
    start: (&str, Vec<u8>),
    end: Option<(&str, Vec<u8>)>,
) -> Uuid {
    let id = Uuid::new_v4();
    let column = |mode: &str| match mode {
        "anchor" => ("anchor_id", "1"),
        _ => (
            if mode == "scene" {
                "scene_id"
            } else {
                "chapter_id"
            },
            "NULL",
        ),
    };
    let (start_column, start_no) = column(start.0);
    let (end_mode, end_value) = end.map_or(("ongoing", None), |(mode, id)| (mode, Some(id)));
    let (end_column, end_no) = column(end_mode);
    book.sql(
        &format!(
            "INSERT INTO moc_fact_states (fact_id, context_id, profile_id, profile_kind,
                 attribute_code, value, start_mode, start_{start_column}, start_binding_no,
                 end_mode, end_{end_column}, end_binding_no, basis_code, created_utc_ms)
             VALUES (?1, ?2, ?3, 'wiki_profile', ?4, '\"x\"', ?5, ?6, {start_no}, ?7, ?8, {end_no},
                 'author', 1)"
        ),
        params![
            id.as_bytes(),
            book.context.to_bytes(),
            book.profile.as_bytes(),
            attribute,
            start.0,
            start.1,
            end_mode,
            end_value
        ],
    );
    id
}

// Ca 6, 6d, 6g: dữ kiện gắn đoạn theo đoạn, gắn cảnh theo cảnh, gắn cả Chương ở Chương đầu.
#[test]
fn facts_follow_their_paragraph_and_whole_chapter_facts_stay() {
    let book = Book::new();
    let scene = book.scene(((8, 0), (9, 32)));
    let chapter = book.first.to_bytes().to_vec();
    let start = book.anchor("m07_moc", "start", ((8, 0), (8, 4)));
    let end = book.anchor("m07_moc", "end", ((2, 0), (2, 4)));
    let by_text = fact(
        &book,
        "a",
        ("anchor", end.as_bytes().to_vec()),
        Some(("anchor", start.as_bytes().to_vec())),
    );
    fact(&book, "b", ("scene", scene.as_bytes().to_vec()), None);
    fact(&book, "c", ("chapter", chapter.clone()), None);
    fact(
        &book,
        "d",
        ("chapter", chapter.clone()),
        Some(("chapter", chapter)),
    );
    let before = book.dump();
    assert_eq!(book.preview(AT.0, AT.1).counts.only_here_staying, 1);
    let (op, res) = book.split(AT.0, AT.1);
    let side = |column: &str| {
        book.rows(&format!(
            "SELECT a.doc_id FROM moc_fact_states f JOIN text_anchors a ON a.anchor_id = f.{column}
             WHERE f.fact_id = x'{}'",
            by_text.simple()
        ))[0][0]
            .clone()
    };
    assert_eq!(side("start_anchor_id"), blob(res.first_doc_id));
    assert_eq!(side("end_anchor_id"), blob(res.second_doc_id));
    let whole = |rows: &std::collections::BTreeMap<String, Vec<Vec<Cell>>>| {
        rows["moc_fact_states"]
            .iter()
            .filter(|row| row[4] != Cell::Text("a".into()))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(whole(&book.dump()), whole(&before));
    assert_eq!(book.count("SELECT count(*) FROM review_queue"), 0);
    book.undo(op).unwrap();
    book.assert_same(&before);
}

// Ca 6d: «khỏe» từ Chương trước, «gãy tay» từ Chương 14. Cả hai nửa đọc ra «gãy tay», không mở việc nào.
#[test]
fn both_halves_read_the_state_that_starts_in_the_split_chapter() {
    const READER: FactsReader<'static, TimelineReadProvider, WikiReadProvider> = FactsReader {
        timeline: &TimelineReadProvider,
        wiki: &WikiReadProvider,
    };
    let book = Book::new();
    for feature_key in ["wiki.prof", "wiki.time", "tl.lin"] {
        let request = CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(book.story),
            change: ModuleChange::Feature {
                feature_key: feature_key.into(),
                enabled: true.into(),
            },
        };
        cfg_module_set(&book.vault, request, 1).unwrap();
    }
    let Cell::Blob(earlier) = book
        .rows("SELECT chapter_id FROM chapter_placements ORDER BY sort_key")
        .remove(0)
        .remove(0)
    else {
        panic!("no chapter")
    };
    let chapter = ("chapter", book.first.to_bytes().to_vec());
    let healthy = fact(
        &book,
        "suc_khoe",
        ("chapter", earlier),
        Some(chapter.clone()),
    );
    let broken = fact(&book, "suc_khoe", chapter, None);
    for (id, value) in [(healthy, "\"khỏe\""), (broken, "\"gãy tay\"")] {
        book.sql(
            "UPDATE moc_fact_states SET value = ?2 WHERE fact_id = ?1",
            params![id.as_bytes(), value],
        );
    }
    let before = book.dump();
    let (op, res) = book.split(AT.0, AT.1);
    assert_eq!(book.dump()["moc_fact_states"], before["moc_fact_states"]);
    assert_eq!(book.count("SELECT count(*) FROM review_queue"), 0);
    for chapter_id in [res.first_chapter_id, res.second_chapter_id] {
        let state = book.tx(|tx| {
            READER.state_at(
                tx,
                StateAtRequest {
                    context_id: book.context,
                    profile_id: book.profile,
                    attribute_code: "suc_khoe".into(),
                    chapter_id: Some(chapter_id),
                    scene_id: None,
                    phase: Phase::During,
                },
            )
        });
        assert_eq!(state.value, json!("gãy tay"), "{state:?}");
    }
    book.undo(op).unwrap();
    book.assert_same(&before);
}

// Ca 6b, 6c, 6e, 6f: mệnh đề ở lại, quan hệ dời biên cuối, Arc và góc nhìn có ở cả hai Chương, điều đã
// bỏ qua và tên để sau không hiện lại ở nửa nào.
#[test]
fn whole_chapter_records_go_where_they_stay_true() {
    let book = Book::new();
    let [proposition, turn, arc, kind, relation, span, hero] = [
        book.object("prop_proposition"),
        Uuid::new_v4(),
        book.object("tl_arc"),
        book.object("rel_type"),
        book.object("rel_relation"),
        Uuid::new_v4(),
        book.object("wiki_profile"),
    ];
    let (context, chapter) = (book.context.to_bytes(), book.first.to_bytes());
    book.sql(
        "INSERT INTO prop_propositions (context_id, proposition_id, question, start_chapter_id,
             created_utc_ms) VALUES (?1, ?2, 'Ai giữ lá thư?', ?3, 1)",
        params![context, proposition.as_bytes(), chapter],
    );
    book.sql(
        "INSERT INTO prop_turns (turn_id, context_id, proposition_id, chapter_id, sort)
         VALUES (?1, ?2, ?3, ?4, 1)",
        params![turn.as_bytes(), context, proposition.as_bytes(), chapter],
    );
    book.sql(
        "INSERT INTO tl_arcs (context_id, arc_id, title) VALUES (?1, ?2, 'Lá thư')",
        params![context, arc.as_bytes()],
    );
    book.sql(
        "INSERT INTO tl_arc_members (member_id, context_id, arc_id, chapter_id)
         VALUES (randomblob(16), ?1, ?2, ?3)",
        params![context, arc.as_bytes(), chapter],
    );
    book.sql(
        "INSERT INTO tl_mentions (mention_id, context_id, subject_id, subject_kind, mention_code,
             chapter_id) VALUES (randomblob(16), ?1, ?2, 'wiki_profile', 'pov', ?3)",
        params![context, book.profile.as_bytes(), chapter],
    );
    book.sql(
        "INSERT INTO rel_types (type_id, scope_id, name, from_types, to_types, created_utc_ms)
         VALUES (?1, ?2, 'giữ', '[]', '[]', 1)",
        params![kind.as_bytes(), book.story.to_bytes()],
    );
    book.sql(
        "INSERT INTO rel_relations (context_id, relation_id, type_id, source_id, source_kind,
             target_id, target_kind, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, 'wiki_profile', ?5, 'wiki_profile', 1)",
        params![
            context,
            relation.as_bytes(),
            kind.as_bytes(),
            hero.as_bytes(),
            book.profile.as_bytes()
        ],
    );
    book.sql(
        "INSERT INTO rel_spans (span_id, context_id, relation_id, start_mode, start_chapter_id,
             end_mode, end_chapter_id) VALUES (?1, ?2, ?3, 'chapter', ?4, 'chapter', ?4)",
        params![span.as_bytes(), context, relation.as_bytes(), chapter],
    );
    let doc = book.target.doc_id.to_bytes();
    for (scope, paragraphs) in [
        ("here", r#"["p1"]"#),
        ("here", r#"["p6"]"#),
        ("here", r#"["p8"]"#),
        ("here", r#"["p2","p9"]"#),
        ("doc", "[]"),
    ] {
        book.sql(
            "INSERT INTO check_dismissals (dismissal_id, context_id, scope_code, doc_id, check_key,
                 paragraph_ids, title, detail, created_utc_ms)
             VALUES (randomblob(16), ?1, ?2, ?3, 'lap:Hạnh', ?4, '', '', 1)",
            params![context, scope, doc, paragraphs],
        );
    }
    book.sql(
        "INSERT INTO wiki_suggestion_marks (context_id, doc_id, suggestion_key, mark)
         VALUES (?1, ?2, 'cand:x', 'later')",
        params![context, doc],
    );
    let before = book.dump();
    let counts = book.preview(AT.0, AT.1).counts;
    assert_eq!(
        (
            counts.propositions_staying,
            counts.relations_extended,
            counts.shared_by_both
        ),
        (2, 1, 2)
    );

    let (op, res) = book.split(AT.0, AT.1);
    let after = book.dump();
    assert_eq!(after["prop_turns"], before["prop_turns"]);
    assert_eq!(after["prop_propositions"], before["prop_propositions"]);
    assert_eq!(
        book.rows("SELECT start_chapter_id, end_chapter_id FROM rel_spans"),
        [[res.first_chapter_id, res.second_chapter_id]
            .map(|id| Cell::Blob(id.to_bytes().to_vec()))]
    );
    for table in ["tl_arc_members", "tl_mentions"] {
        assert_eq!(
            book.count(&format!("SELECT count(DISTINCT chapter_id) FROM {table}")),
            2,
            "{table}"
        );
    }
    assert_eq!(after["wiki_suggestion_marks"].len(), 2);
    let second = DocTarget {
        doc_id: res.second_doc_id,
        ..book.target
    };
    let new_id = book.open(second).1["content"][0]["attrs"]["id"].clone();
    let dismissed = |doc: DocId| {
        let mut rows: Vec<_> = book
            .rows(&format!(
                "SELECT scope_code, paragraph_ids FROM check_dismissals WHERE doc_id = x'{}'",
                doc.0.simple()
            ))
            .into_iter()
            .map(|row| format!("{row:?}").replace('\\', ""))
            .collect();
        rows.sort();
        rows
    };
    let expected = |rows: &[(&str, String)]| {
        let mut rows: Vec<_> = rows
            .iter()
            .map(|(scope, ids)| format!("[Text(\"{scope}\"), Text(\"{ids}\")]"))
            .collect();
        rows.sort();
        rows
    };
    let here = |id: &str| ("here", format!("[\"{id}\"]"));
    assert_eq!(
        dismissed(res.first_doc_id),
        expected(&[here("p1"), here("p6"), here("p2"), ("doc", "[]".into())])
    );
    assert_eq!(
        dismissed(res.second_doc_id),
        expected(&[
            here(new_id.as_str().unwrap()),
            here("p8"),
            here("p9"),
            ("doc", "[]".into())
        ])
    );
    book.undo(op).unwrap();
    book.assert_same(&before);
}

/// Bỏ qua một điều «Chỗ này» đúng như cột Kiểm tra gửi. `no` cho thứ tự `dismissal_id`.
fn dismiss(book: &Book, no: u128, key: &str, paragraphs: &[&str]) {
    let req = EdCheckDismissalAddReq {
        op_id: OpId(Uuid::from_u128(no)),
        target: book.target,
        scope: CheckDismissalScope::Here,
        key: key.into(),
        paragraph_ids: paragraphs.iter().map(|id| (*id).into()).collect(),
        title: String::new(),
        detail: String::new(),
    };
    book.editor.ed_check_dismissal_add(req).unwrap();
}

fn dismissed(book: &Book, doc_id: DocId) -> Vec<(String, Vec<String>)> {
    let target = DocTarget {
        doc_id,
        ..book.target
    };
    let list = book
        .editor
        .ed_check_dismissal_list(EdCheckDismissalListReq { target })
        .unwrap();
    let mut rows: Vec<_> = list
        .dismissals
        .into_iter()
        .map(|row| (row.key, row.paragraph_ids))
        .collect();
    rows.sort();
    rows
}

/// ID của đoạn đầu Chương sau.
fn opening_id(book: &Book, doc_id: DocId) -> String {
    let target = DocTarget {
        doc_id,
        ..book.target
    };
    let content = book.open(target).1;
    content["content"][0]["attrs"]["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

// Ca 6f: câu dài, đoạn dài, mở đầu lặp không có tập đoạn, ID đoạn nằm trong khóa. Điều của đoạn đã sang thì sang
// theo; của đoạn bị cắt thì có ở cả hai Chương, khóa bên sau theo ID mới; của đoạn khác thì ở yên.
#[test]
fn dismissals_that_name_their_paragraph_in_the_key_follow_it() {
    for offset in [0, AT.1] {
        let book = Book::new();
        let keys = [
            "paragraph:p1",
            "paragraph:p6",
            "paragraph:p8",
            "paragraph:p88",
            "repeat:start:p8:hạnh",
            "sentence:p5:hạnh nhóm bếp",
            "sentence:p6:hạnh nhóm: bếp",
            "sentence:p9:hạnh nhóm bếp#2",
            "start:p6:hạnh",
            "start:p9:hạnh",
        ];
        for (no, key) in (1..).zip(keys) {
            dismiss(&book, no, key, &[]);
        }
        let before = book.dump();
        let (op, res) = book.split(AT.0, offset);
        let new_id = opening_id(&book, res.second_doc_id);
        let is_cut = offset > 0;
        assert_eq!(new_id != "p6", is_cut);
        let listed = |keys: &[String]| {
            let mut rows: Vec<_> = keys.iter().map(|key| (key.clone(), Vec::new())).collect();
            rows.sort();
            rows
        };
        let mut first: Vec<String> = [0, 3, 4, 5].map(|at: usize| keys[at].into()).to_vec();
        if is_cut {
            first.extend([1, 6, 8].map(|at: usize| keys[at].into()));
        }
        assert_eq!(dismissed(&book, res.first_doc_id), listed(&first));
        assert_eq!(
            dismissed(&book, res.second_doc_id),
            listed(&[
                "paragraph:p8".into(),
                "sentence:p9:hạnh nhóm bếp#2".into(),
                "start:p9:hạnh".into(),
                format!("paragraph:{new_id}"),
                format!("sentence:{new_id}:hạnh nhóm: bếp"),
                format!("start:{new_id}:hạnh"),
            ])
        );
        book.undo(op).unwrap();
        book.assert_same(&before);
    }
}

// Ca 6f: hai lần bỏ qua một từ lặp có thể còn lại cùng một tập đoạn ở một trong hai Chương. Chương đó giữ một dòng,
// lượt chia vẫn xong, và hoàn tác trả đủ cả hai dòng.
#[test]
fn dismissals_that_become_the_same_do_not_block_the_split() {
    let sets = [
        [&["p6"][..], &["p5", "p6"]],
        [&["p8"], &["p2", "p8"]],
        [&["p6", "p8"], &["p5", "p6", "p8"]],
        [&["p3", "p8"], &["p2", "p8"]],
        [&["p2"], &["p2", "p8"]],
    ];
    let book = Book::new();
    // Mỗi cặp thử cả hai thứ tự ghi, mỗi thứ tự một từ riêng.
    let mut cases = Vec::new();
    for (at, [one, two]) in sets.into_iter().enumerate() {
        cases.push((format!("repeat:{at}a"), [one, two]));
        cases.push((format!("repeat:{at}b"), [two, one]));
    }
    for (no, (key, pair)) in (1..).step_by(2).zip(&cases) {
        dismiss(&book, no, key, pair[0]);
        dismiss(&book, no + 1, key, pair[1]);
    }
    let before = book.dump();
    let (op, res) = book.split(AT.0, AT.1);
    let new_id = opening_id(&book, res.second_doc_id);
    let [first, second] =
        [res.first_doc_id, res.second_doc_id].map(|doc_id| dismissed(&book, doc_id));
    for (key, pair) in &cases {
        let wanted: BTreeSet<&str> = pair.iter().copied().flatten().copied().collect();
        let of = |rows: &[(String, Vec<String>)]| {
            rows.iter()
                .filter(|row| row.0 == *key)
                .map(|row| row.1.clone())
                .collect::<Vec<_>>()
        };
        let arrived: BTreeSet<_> = wanted
            .iter()
            .filter(|id| **id >= "p6")
            .map(|id| if *id == "p6" { new_id.as_str() } else { id })
            .collect();
        assert_eq!(of(&second), [Vec::from_iter(arrived)], "{key}");
        // Chương đầu vẫn biết mọi đoạn đã bỏ qua mà nó còn giữ.
        let kept: BTreeSet<_> = of(&first).concat().into_iter().collect();
        for id in wanted.iter().filter(|id| **id <= "p6") {
            assert!(kept.contains(*id), "{key} {id}");
        }
    }
    book.undo(op).unwrap();
    book.assert_same(&before);
}

// Ca 9: phiên bản khác bản đang viết và lần đăng ở lại Chương đầu; nửa sau lấy từ bản đang viết.
#[test]
fn other_versions_and_the_published_mark_stay() {
    let book = Book::new();
    let (published, _) = book.open(book.target);
    book.sql(
        "INSERT INTO work_progress (progress_id, context_id, chapter_id, language_tag, stage_code,
             doc_id, revision_id, confirmed_utc_ms)
         VALUES (randomblob(16), ?1, ?2, 'vi', 'published', ?3, ?4, 1)",
        params![
            book.context.to_bytes(),
            book.first.to_bytes(),
            book.target.doc_id.to_bytes(),
            published.as_bytes()
        ],
    );
    ver_create(
        &book.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: book.context,
            doc_id: book.target.doc_id,
            expected_rev: published,
            source_revision_id: None,
            label: Some("Bản thử".into()),
        },
        5,
    )
    .unwrap();
    let before = book.dump();
    let preview = book.preview(AT.0, AT.1);
    assert_eq!(
        (preview.versions_staying, preview.published_staying),
        (1, 1)
    );
    let (op, res) = book.split(AT.0, AT.1);
    let versions = |doc: DocId| {
        book.count(&format!(
            "SELECT count(*) FROM doc_versions WHERE doc_id = x'{}'",
            doc.0.simple()
        ))
    };
    assert_eq!(
        (versions(res.first_doc_id), versions(res.second_doc_id)),
        (2, 1)
    );
    assert_eq!(book.dump()["work_progress"], before["work_progress"]);
    book.undo(op).unwrap();
    book.assert_same(&before);
}

// Ca 9: bản dịch và phiên bản khác ở lại Chương đầu; cặp đối chiếu giữ nguyên neo của mốc trước lúc chia.
#[test]
fn translations_stay_and_their_alignment_keeps_the_old_revision() {
    let book = Book::new();
    let (revision, _) = book.open(book.target);
    let (_, translated) = book.chapter("Hạnh waits by the stove.");
    let binding = Uuid::new_v4();
    book.sql(
        "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
             translated_version_id, source_doc_id, source_revision_id, confirmed_utc_ms)
         SELECT ?1, ?2, v.doc_id, v.version_id, ?3, ?4, 1 FROM doc_versions v WHERE v.doc_id = ?5",
        params![
            binding.as_bytes(),
            book.context.to_bytes(),
            book.target.doc_id.to_bytes(),
            revision.as_bytes(),
            translated.to_bytes()
        ],
    );
    let anchor = book.anchor("m10_tr", "alignment", ((8, 0), (8, 9)));
    let anchored = format!(
        "SELECT * FROM text_anchors WHERE anchor_id = x'{}'",
        anchor.simple()
    );
    let before = (book.dump(), book.rows(&anchored));
    let preview = book.preview(AT.0, AT.1);
    assert_eq!(preview.counts.translations_staying, 1);
    assert_eq!(
        (preview.versions_staying, preview.published_staying),
        (0, 0)
    );
    let status = || {
        let sources = list_sources(&book.vault, book.context, translated).unwrap();
        sources[0].source.as_ref().and_then(|source| source.status)
    };
    assert_eq!(status(), Some(SourceStatus::Current));
    let (op, _) = book.split(AT.0, AT.1);
    assert_eq!(book.rows(&anchored), before.1);
    // Bản gốc đổi nên bản dịch vào Cần rà.
    assert_eq!(status(), Some(SourceStatus::NeedsReview));
    book.undo(op).unwrap();
    book.assert_same(&before.0);
}

// Nghiệm thu P-G01 ca 6b: ghi chú theo đoạn sang Chương sau, kể cả khi chữ đã đổi mà đoạn còn; ghi chú cần gắn lại và
// ghi chú cả Chương ở Chương đầu; Hoàn tác trả đủ. Trên mã cũ, ghi chú «chữ đã đổi» ở lại Chương đầu.
#[test]
fn notes_follow_their_paragraphs_to_the_second_chapter() {
    let book = Book::new();
    let boundary = |(index, offset): (usize, i64)| DocNoteBoundary {
        paragraph_id: format!("p{index}"),
        offset,
    };
    let add = |place, body: &str| {
        let req = EdNoteAddReq {
            op_id: OpId::new(),
            target: book.target,
            revision_id: book.open(book.target).0,
            place,
            body: body.into(),
        };
        book.editor.ed_note_add(req).unwrap()
    };
    let range = |start, end| DocNotePlace::Range {
        start: boundary(start),
        end: boundary(end),
    };
    let whole = |index: usize| DocNotePlace::Paragraph {
        paragraph_id: format!("p{index}"),
    };
    add(DocNotePlace::Doc, "cả Chương");
    add(whole(2), "đoạn đầu");
    add(whole(8), "đoạn sau");
    add(range((7, 0), (7, 4)), "còn nguyên");
    add(range((8, 0), (8, 4)), "chữ đã đổi");
    add(range((9, 0), (9, 4)), "mất đoạn");
    add(range((3, 0), (3, 4)), "đổi ở nửa trước");

    let mut content = book.open(book.target).1;
    let blocks = content["content"].as_array_mut().unwrap();
    for block in blocks.iter_mut() {
        if ["p3", "p8"].contains(&block["attrs"]["id"].as_str().unwrap_or_default()) {
            block["content"] = json!([{ "type": "text", "text": "Viết lại cả đoạn này." }]);
        }
    }
    blocks.retain(|block| block["attrs"]["id"] != "p9");
    book.save_with_notes(content);

    let notes = |doc_id| {
        let target = DocTarget {
            doc_id,
            ..book.target
        };
        let req = EdNoteListReq { target };
        let listed = book.editor.ed_note_list(req).unwrap().notes;
        let mut rows: Vec<_> = listed
            .into_iter()
            .map(|note| (note.body, note.anchor.map(|anchor| anchor.state)))
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    };
    use DocNoteState::{Attached, Changed, Lost};
    let sorted = |rows: &[(&str, Option<DocNoteState>)]| {
        let mut rows: Vec<_> = rows
            .iter()
            .map(|(body, state)| ((*body).to_owned(), *state))
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    };
    let before = book.dump();
    let whole_chapter = notes(book.target.doc_id);
    let (op, res) = book.split(AT.0, AT.1);
    assert_eq!(
        notes(res.first_doc_id),
        sorted(&[
            ("cả Chương", None),
            ("đoạn đầu", Some(Attached)),
            ("mất đoạn", Some(Lost)),
            ("đổi ở nửa trước", Some(Changed)),
        ])
    );
    assert_eq!(
        notes(res.second_doc_id),
        sorted(&[
            ("đoạn sau", Some(Attached)),
            ("còn nguyên", Some(Attached)),
            ("chữ đã đổi", Some(Changed)),
        ])
    );
    book.undo(op).unwrap();
    book.assert_same(&before);
    assert_eq!(notes(book.target.doc_id), whole_chapter);
}
