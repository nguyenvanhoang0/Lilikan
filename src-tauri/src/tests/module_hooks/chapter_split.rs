//! Nghiệm thu P-A99 ca 1 qua IPC: chia Chương đang mở để viết, có cảnh, tên, ý, ghi chú ở mỗi nửa, rồi hoàn tác.
use super::*;
use lilikan_core::foundation::{
    n1_vault::object_registry::create_object,
    n3_editor::{
        DocTarget,
        anchor::{self, AnchorRange, Boundary},
    },
};
use rusqlite::params;

const PARAGRAPHS: usize = 12;

fn paragraph(n: usize) -> Value {
    json!({"type":"paragraph","attrs":{"id":format!("p{n}")},
        "content":[{"type":"text","text":format!("{n:02} Hạnh nhóm bếp đợi ông Sáu về.")}]})
}

struct Full {
    case: Case,
    target: DocTarget,
    revision: Value,
    content: Value,
}

impl Full {
    /// Mỗi nửa 3 cảnh, 20 liên kết tên, 5 ý, 4 ghi chú. Khung chính vẫn giữ quyền sửa của lần lưu cuối.
    fn new() -> Self {
        let case = Case::new();
        let doc = case.doc(case.chapters[1]);
        let blocks: Vec<_> = (0..PARAGRAPHS).map(paragraph).collect();
        let content = json!({"type":"doc","content":blocks});
        let saved = case.app.call(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":case.context,"doc_id":doc,"pane_id":PANE_ID,
                "expected_rev":case.revision(&doc),"save_kind":"manual","content":content}),
        );
        let revision = saved["revision_id"].clone();
        for start in [0, 2, 4, 6, 8, 10] {
            case.app.call(
                "tl_scene_create_from_text",
                json!({"op_id":op(),"context_id":case.context,"doc_id":doc,"revision_id":revision,
                    "start":{"paragraph_id":format!("p{start}"),"offset":0},
                    "end":{"paragraph_id":format!("p{}", start + 1),"offset":31},
                    "timeline_name":"Mạch","fields":{"title":"Cảnh"}}),
            );
        }
        let target = DocTarget {
            context_id: case.context,
            doc_id: serde_json::from_value(doc).unwrap(),
        };
        let (chapter, story) = (case.chapters[1], case.story.0);
        case.write(|tx| {
            let [profile, idea] = [Uuid::new_v4(), Uuid::new_v4()];
            create_object(tx, profile, "wiki_profile", Some(story), 1)?;
            create_object(tx, idea, "idea", Some(story), 1)?;
            tx.execute(
                "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'Ông Sáu', 1, 1)",
                [profile.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO ideas (idea_id, title, created_utc_ms, updated_utc_ms)
                 VALUES (?1, 'Giấu thư', 1, 1)",
                [idea.as_bytes()],
            )?;
            let context = target.context_id.to_bytes();
            let place = |owner, role, at: usize, from: i64| {
                let boundary = |offset| Boundary {
                    paragraph_id: format!("p{at}"),
                    offset,
                };
                let range = AnchorRange {
                    revision_id: id(&revision),
                    start: boundary(from),
                    end: boundary(from + 4),
                };
                anchor::create(tx, target, role, owner, &range, 1)
            };
            for half in [0, 6] {
                for n in 0..20 {
                    let id = place("m02_wiki", "name", half + n % 6, 4 * (n / 6) as i64)?;
                    tx.execute(
                        "INSERT INTO wiki_text_links (link_id, profile_id, context_id, anchor_id,
                             binding_no, confirm_code, created_utc_ms)
                         VALUES (?1, ?2, ?3, ?1, 1, 'confirmed', 1)",
                        params![id.as_bytes(), profile.as_bytes(), context],
                    )?;
                }
                for n in 0..5 {
                    let id = place("m01_idea", "use", half + n, 3)?;
                    tx.execute(
                        "INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind,
                             use_code, anchor_id, binding_no, operation_id, created_utc_ms)
                         VALUES (?1, ?2, ?3, ?4, 'chapter', 'used', ?1, 1, ?1, 1)",
                        params![id.as_bytes(), idea.as_bytes(), context, chapter.as_bytes()],
                    )?;
                }
                for n in 0..4 {
                    let id = place("n1", "note", half + n, 8)?;
                    tx.execute(
                        "INSERT INTO chapter_notes (note_id, context_id, chapter_id, anchor_id,
                             binding_no, body, created_utc_ms, updated_utc_ms)
                         VALUES (?1, ?2, ?3, ?1, 1, 'Lan góp ý', 1, 1)",
                        params![id.as_bytes(), context, chapter.as_bytes()],
                    )?;
                }
            }
            Ok(())
        });
        calls();
        Self {
            case,
            target,
            revision,
            content,
        }
    }

    fn point(&self) -> Value {
        json!({"context_id":self.target.context_id,"doc_id":self.target.doc_id,
            "expected_rev":self.revision,"paragraph_id":"p6","offset":0})
    }

    fn with_op(mut request: Value) -> Value {
        request["op_id"] = json!(op());
        request
    }

    fn rows(&self, table: &str) -> Vec<String> {
        self.case.write(|tx| {
            let mut query = tx.prepare(&format!("SELECT * FROM {table}"))?;
            let width = query.column_count();
            let mut rows = query
                .query_map([], |row| {
                    (0..width)
                        .map(|n| row.get::<_, Stored>(n))
                        .collect::<Result<Vec<_>, _>>()
                })?
                .map(|row| row.map(|cells| format!("{cells:?}")))
                .collect::<Result<Vec<_>, _>>()?;
            rows.sort();
            Ok(rows)
        })
    }

    fn all(&self) -> Vec<Vec<String>> {
        [
            "text_anchors",
            "anchor_revisions",
            "tl_scene_parts",
            "wiki_text_links",
            "idea_uses",
            "chapter_notes",
            "chapters",
            "chapter_placements",
            "chapter_docs",
            "moc_fact_states",
            "prop_turns",
            "rel_spans",
            "doc_pins",
        ]
        .map(|table| self.rows(table))
        .into()
    }

    fn read(&self, doc: &Value) -> Value {
        self.case.app.call(
            "ed_doc_open",
            json!({"context_id":self.target.context_id,"doc_id":doc,"pane_id":"side",
                "is_main_pane":false,"workspace_key":WORKSPACE_KEY}),
        )["content"]
            .clone()
    }
}

#[test]
fn a_full_chapter_splits_and_comes_back_through_ipc() {
    let f = Full::new();
    let app = &f.case.app;
    let before = f.all();
    let preview = app.call("lib_chapter_split_preview", f.point());
    for (name, count) in [
        ("scenes_moved", 3),
        ("scenes_cut", 0),
        ("links_moved", 20),
        ("ideas_moved", 5),
        ("notes_moved", 4),
    ] {
        assert_eq!(preview["counts"][name], count, "{name}: {preview}");
    }
    assert_eq!(preview["renumbered_count"], 3);

    let split = Full::with_op(f.point());
    let report = f.case.twice("lib_chapter_split", split.clone());
    let second = id(&split["op_id"]);
    assert_eq!(report, [narrative("restored", &[second])]);
    let res = app.call("lib_chapter_split", split.clone());
    assert_eq!(id(&res["second_chapter_id"]), second);
    let (first, rest) = (f.read(&res["first_doc_id"]), f.read(&res["second_doc_id"]));
    let joined: Vec<_> = [&first, &rest]
        .iter()
        .flat_map(|half| half["content"].as_array().unwrap().clone())
        .collect();
    assert_eq!(json!(joined), f.content["content"]);
    // Khung đang mở mất quyền sửa cũ: lưu cả bài cũ không ghi đè được nửa đầu.
    let stale = app
        .invoke(
            "ed_doc_save",
            json!({"op_id":op(),"context_id":f.target.context_id,"doc_id":f.target.doc_id,
                "pane_id":PANE_ID,"expected_rev":f.revision,"save_kind":"auto",
                "content":f.content}),
        )
        .unwrap_err();
    assert_eq!(stale["code"], "conflict.edit_rights");
    let versions = app.call(
        "ver_list",
        json!({"context_id":f.target.context_id,"doc_id":f.target.doc_id}),
    );
    assert_eq!(
        versions["before_splits"],
        json!([{"revision_id":f.revision,"chapter_id":second,"is_archived":false}])
    );

    let undo = json!({"op_id":op(),"split_op_id":split["op_id"]});
    let report = f.case.twice("lib_chapter_split_undo", undo);
    assert_eq!(report, [narrative("archived", &[second])]);
    assert_eq!(f.read(&json!(f.target.doc_id)), f.content);
    assert_eq!(f.all(), before);
}
