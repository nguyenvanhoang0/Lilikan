//! Nghiệm thu P-M22 trên kho thật trong giao dịch của bên đọc.
use super::super::parts;
use super::*;
use crate::{
    common::id::DocId,
    contracts::timeline::v1::*,
    foundation::n3_editor::{
        anchor::{self, AnchorRange, Boundary},
        *,
    },
};
use rusqlite::{Transaction, params};
use serde_json::{Value, json};

fn reader() -> TimelineReadProvider {
    TimelineReadProvider
}

fn request(context_id: ContextId) -> NarrativeUnitsRequest {
    NarrativeUnitsRequest {
        context_id,
        from_chapter_id: None,
        to_chapter_id: None,
    }
}
fn get(context_id: ContextId, ids: Vec<Uuid>) -> SceneGetRequest {
    SceneGetRequest { context_id, ids }
}
fn subject(context_id: ContextId, subject_id: Uuid) -> PresenceRequest {
    PresenceRequest {
        context_id,
        subject_id,
    }
}

impl Fixture {
    fn run<T>(&self, action: impl FnOnce(&Transaction) -> T) -> T {
        self.vault
            .write(DbFile::Workspace, |tx| Ok(action(tx)))
            .unwrap()
    }
    fn units(&self) -> Vec<NarrativeUnit> {
        self.run(|tx| reader().narrative_units(tx, request(self.context)).unwrap())
    }
    fn prose(&self, chapter: ChapterId) -> DocTarget {
        let doc_id = self.run(|tx| {
            DocId::from_bytes(
                tx.query_row(
                    "SELECT doc_id FROM chapter_docs WHERE chapter_id=?1 AND role_code='main'",
                    [chapter.to_bytes()],
                    |r| r.get(0),
                )
                .unwrap(),
            )
        });
        DocTarget {
            doc_id,
            context_id: self.context,
        }
    }
    fn save_text(&self, target: DocTarget, ids: &[&str]) -> Uuid {
        let e = Editor::new(self.vault.clone());
        let pane_id = "pane".to_string();
        let edit_token = e.acquire_edit_rights(target, &pane_id).unwrap();
        let expected_rev = e
            .ed_doc_open(EdDocOpenReq {
                target,
                pane_id: pane_id.clone(),
                is_main_pane: true,
                workspace_key: None,
            })
            .unwrap()
            .revision_id;
        let paragraphs: Vec<_> = ids
            .iter()
            .map(|id| {
                json!({
"type":"paragraph","attrs":{"id":id},
"content":[{"type":"text","text":"abcd"}]})
            })
            .collect();
        let rev = e
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id,
                edit_token,
                expected_rev,
                save_kind: SaveKind::Auto,
                content: json!({"type":"doc","content":paragraphs}),
            })
            .unwrap()
            .revision_id;
        e.release_edit_rights(edit_token).unwrap();
        rev
    }
    fn link(
        &self,
        scene: Uuid,
        target: DocTarget,
        rev: Uuid,
        id: &str,
        offset: i64,
        role: parts::Role,
    ) -> Uuid {
        let boundary = |offset| Boundary {
            paragraph_id: id.into(),
            offset,
        };
        let range = AnchorRange {
            revision_id: rev,
            start: boundary(offset),
            end: boundary(offset + 1),
        };
        self.run(|tx| {
            parts::append(
                tx,
                self.context,
                scene,
                None,
                Some((role, target, range)),
                NOW,
            )
            .unwrap();
            let p = parts::list(tx, self.context, scene).unwrap().pop().unwrap();
            p.prose.or(p.outline).unwrap().0
        })
    }
    fn pair(&self) -> (Uuid, Uuid) {
        let k = self.timeline();
        (self.scene(k, "A"), self.scene(k, "B"))
    }
}
fn order(units: &[NarrativeUnit], expected: &[(Option<ChapterId>, Option<Uuid>)]) {
    assert_eq!(units.len(), expected.len());
    for (i, (unit, &(chapter, scene))) in units.iter().zip(expected).enumerate() {
        assert_eq!(unit.index.get(), i as u64 + 1);
        assert_eq!((unit.chapter_id, unit.scene_id), (chapter, scene));
        assert_eq!(
            unit.kind,
            if scene.is_some() {
                NarrativeUnitKind::Scene
            } else {
                NarrativeUnitKind::Chapter
            }
        );
    }
}
use parts::Role::{Outline, Prose};

// Nghiệm thu P-M22: đoạn 2 trước đoạn 5, Chương trống, cận và chỉ số.
#[test]
fn paragraphs_and_ranges() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let d = f.chapter(None);
    let t = f.prose(c);
    let r = f.save_text(t, &["p1", "z", "p3", "p4", "a"]);
    let (a, b) = f.pair();
    f.link(a, t, r, "a", 0, Prose);
    f.link(b, t, r, "z", 1, Prose);
    order(
        &f.units(),
        &[(Some(c), Some(b)), (Some(c), Some(a)), (Some(d), None)],
    );
    f.run(|tx| {
        let mut q = request(f.context);
        q.from_chapter_id = Some(d);
        order(
            &reader().narrative_units(tx, q.clone()).unwrap(),
            &[(Some(d), None)],
        );
        q.to_chapter_id = Some(c);
        assert!(reader().narrative_units(tx, q.clone()).unwrap().is_empty());
        q.to_chapter_id = Some(ChapterId::new());
        bad(
            reader().narrative_units(tx, q).unwrap_err(),
            "to_chapter_id",
        );
    });
}

// Nghiệm thu P-M22: phần đầu chỉ có Dàn ý, cảnh chưa có vị trí chỉ hiện khi bỏ cả hai cận.
#[test]
fn first_prose_and_unbounded_tail() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let d = f.chapter(None);
    let e = f.chapter(None);
    let (a, b) = f.pair();
    for (chapter, role) in [(c, Outline), (e, Prose)] {
        let t = f.prose(chapter);
        f.link(a, t, f.save_text(t, &["p"]), "p", 0, role);
    }
    let mut expected = vec![(Some(c), None), (Some(d), None), (Some(e), Some(a))];
    let mut q = request(f.context);
    q.from_chapter_id = Some(c);
    let all = f.units();
    f.run(|tx| order(&reader().narrative_units(tx, q).unwrap(), &expected));
    expected.push((None, Some(b)));
    order(&all, &expected);
}

// Nghiệm thu P-M22: lần gắn hiện hành lost vẫn giữ Chương.
#[test]
fn lost_goes_last() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let t = f.prose(c);
    let r = f.save_text(t, &["p"]);
    let (a, b) = f.pair();
    let anchor = f.link(a, t, r, "p", 0, Prose);
    f.link(b, t, r, "p", 2, Prose);
    f.run(|tx| anchor::mark_lost(tx, anchor, "m04_tl", NOW).unwrap());
    order(&f.units(), &[(Some(c), Some(b)), (Some(c), Some(a))]);
}

// Nghiệm thu P-M22: so trên đầu làm việc sau khi dời p2 hoặc chèn đầu.
fn revisions(moved: bool) {
    let f = Fixture::new();
    let c = f.chapter(None);
    let t = f.prose(c);
    let (a, b) = f.pair();
    f.save_text(t, &["p1"]);
    let r = f.save_text(t, &["p1", "p2", "p3", "p4", "p5"]);
    f.link(a, t, r, "p2", 0, Prose);
    let ids: &[&str] = if moved {
        &["p1", "p3", "p4", "p5", "p2"]
    } else {
        &["new", "p1", "p2", "p3", "p4", "p5"]
    };
    let next = f.save_text(t, ids);
    assert_ne!(r, next);
    f.link(b, t, next, "p5", 0, Prose);
    let (first, last) = if moved { (b, a) } else { (a, b) };
    order(&f.units(), &[(Some(c), Some(first)), (Some(c), Some(last))]);
}
#[test]
fn moved_paragraph() {
    revisions(true)
}
#[test]
fn inserted_paragraph() {
    revisions(false)
}

// Nghiệm thu P-M22: Doc 0 trước Doc 1 dù offset lớn hơn.
#[test]
fn doc_position_before_offset() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let t = f.prose(c);
    let (a, b) = f.pair();
    let (other, _, rev) = super::parts::doc(&f, f.context);
    f.run(|tx| {
        tx.execute(
            "DELETE FROM doc_placements WHERE doc_id=?1",
            [other.doc_id.to_bytes()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO chapter_docs(context_id,chapter_id,doc_id,role_code,position)
             VALUES(?1,?2,?3,'part',1)",
            params![f.context.to_bytes(), c.to_bytes(), other.doc_id.to_bytes()],
        )
        .unwrap();
    });
    f.link(a, other, rev, "p", 0, Prose);
    f.link(b, t, f.save_text(t, &["p"]), "p", 2, Prose);
    order(&f.units(), &[(Some(c), Some(b)), (Some(c), Some(a))]);
}

fn bad(e: AppError, field: &str) {
    assert_eq!(e.code, "input.invalid");
    assert_eq!(e.fields.unwrap()[0].field, field);
}

// Nghiệm thu P-M22: Chương tách, cut, Lưu trữ và lô ID.
#[test]
fn filtering_and_lookup() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let d = f.chapter(None);
    let (a, b) = f.pair();
    for (chapter, scene) in [(c, a), (d, b)] {
        let t = f.prose(chapter);
        f.link(scene, t, f.save_text(t, &["p"]), "p", 0, Prose);
    }
    f.run(|tx| {
        tx.execute(
            "UPDATE chapters SET detached=1 WHERE chapter_id=?1",
            [c.to_bytes()],
        )
        .unwrap();
        tx.execute(
            "UPDATE tl_scenes SET planning_code='cut' WHERE scene_id=?1",
            [b.as_bytes()],
        )
        .unwrap();
        order(
            &reader().narrative_units(tx, request(f.context)).unwrap(),
            &[(Some(d), None)],
        );
        let result = reader()
            .scene_get(tx, get(f.context, vec![b, a, b]))
            .unwrap();
        assert_eq!(result.scenes.len(), 2);
        assert_eq!(result.scenes[0].planning, ScenePlanning::Cut);
    });
}
#[test]
fn batch_limits_and_missing() {
    let f = Fixture::new();
    let (a, b) = f.pair();
    archive_scene(&f.vault, f.context, a, OpId::new(), NOW).unwrap();
    f.run(|tx| {
        // Hồi quy, xanh trên mã cũ: bản giả cũng kiểm cận lô trước khi tra.
        for n in [0, 501] {
            bad(
                reader()
                    .scene_get(tx, get(f.context, vec![a; n]))
                    .unwrap_err(),
                "ids",
            );
        }
        let missing = Uuid::new_v4();
        let mut ids = vec![a; 498];
        ids.extend([missing, missing]);
        let res = reader().scene_get(tx, get(f.context, ids)).unwrap();
        assert_eq!(res.missing, [missing]);
        assert_eq!(res.scenes[0].id, a);
        order(
            &reader().narrative_units(tx, request(f.context)).unwrap(),
            &[(None, Some(b))],
        );
    });
}

fn mention(
    tx: &Transaction,
    context: ContextId,
    who: Uuid,
    chapter: Option<ChapterId>,
    scene: Option<Uuid>,
    code: &str,
    state: &str,
) {
    tx.execute(
        "INSERT INTO tl_mentions(mention_id,context_id,subject_id,subject_kind,
             chapter_id,scene_id,mention_code,confirm_code)
         SELECT ?1,?2,object_id,kind,?4,?5,?6,?7 FROM objects WHERE object_id=?3",
        params![
            Uuid::new_v4().as_bytes(),
            context.to_bytes(),
            who.as_bytes(),
            chapter.map(|x| x.to_bytes()),
            scene.map(|x| *x.as_bytes()),
            code,
            state
        ],
    )
    .unwrap();
}
fn branch(tx: &Transaction, main: ContextId, scene: Uuid) -> ContextId {
    let id = ContextId::new();
    tx.execute(
        "INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
         SELECT ?1,kind,owner_part,owner_scope_id,0,0 FROM objects WHERE object_id=?2",
        params![id.to_bytes(),main.to_bytes()]).unwrap();
    tx.execute(
        "INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
         SELECT ?1,scope_id,context_id,'branch',0 FROM contexts WHERE context_id=?2",
        params![id.to_bytes(), main.to_bytes()],
    )
    .unwrap();
    tx.execute(
        "INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms) VALUES(?1,?2,'branch',0)",
        params![id.to_bytes(), scene.as_bytes()],
    )
    .unwrap();
    id
}
// Nghiệm thu P-M22: liên kết đã xác nhận, không lặp, đúng nhánh, điền Chương.
#[test]
fn confirmed_in_reading_order() {
    let f = Fixture::new();
    let _first = f.chapter(None);
    let c = f.chapter(None);
    let d = f.chapter(None);
    let s = f.scene(f.timeline(), "31");
    let t = f.prose(d);
    f.link(s, t, f.save_text(t, &["p"]), "p", 0, Prose);
    let who = f.story.0;
    f.run(|tx| {
        for state in ["confirmed", "confirmed"] {
            mention(tx, f.context, who, None, Some(s), "present", state);
        }
        for state in ["suggested", "rejected"] {
            mention(tx, f.context, who, None, Some(s), "pov", state);
        }
        mention(tx, f.context, who, Some(c), None, "mentioned", "confirmed");
        mention(tx, f.context, s, Some(c), None, "pov", "confirmed");
        let other = branch(tx, f.context, s);
        mention(tx, other, who, None, Some(s), "pov", "confirmed");
        assert_eq!(
            reader().presence(tx, subject(f.context, who)).unwrap(),
            [
                Presence {
                    chapter_id: Some(c),
                    scene_id: None,
                    code: PresenceCode::Mentioned
                },
                Presence {
                    chapter_id: Some(d),
                    scene_id: Some(s),
                    code: PresenceCode::Present
                }
            ]
        );
    });
}
fn errors(tx: &Transaction, id: ContextId, s: Uuid) -> [AppError; 3] {
    [
        reader().narrative_units(tx, request(id)).unwrap_err(),
        reader().presence(tx, subject(id, s)).unwrap_err(),
        reader().scene_get(tx, get(id, vec![s])).unwrap_err(),
    ]
}
// Nghiệm thu P-M22: ba phương thức trên nhánh phụ và Thư viện.
#[test]
fn branch_and_library() {
    let f = Fixture::new();
    let (a, b) = f.pair();
    f.run(|tx| {
        let id = branch(tx, f.context, a);
        mention(tx, id, b, None, Some(a), "pov", "confirmed");
        order(
            &reader().narrative_units(tx, request(id)).unwrap(),
            &[(None, Some(a))],
        );
        let result = reader().scene_get(tx, get(id, vec![a, b])).unwrap();
        assert_eq!(result.scenes[0].title, "branch");
        assert_eq!(result.missing, [b]);
        assert_eq!(
            reader().presence(tx, subject(id, b)).unwrap(),
            [Presence {
                chapter_id: None,
                scene_id: Some(a),
                code: PresenceCode::Pov
            }]
        );
        let library = ContextId::from_bytes(
            tx.query_row(
                "SELECT context_id FROM contexts WHERE context_kind='library'",
                [],
                |r| r.get(0),
            )
            .unwrap(),
        );
        for e in errors(tx, library, a) {
            bad(e, "context_id");
        }
    });
}
// Nghiệm thu P-M22: tắt tl.lin ở Truyện.
#[test]
fn disabled() {
    let f = Fixture::new();
    let (a, _) = f.pair();
    set_feature(&f.vault, ScopeTarget::Story(f.story), false);
    f.run(|tx| {
        for e in errors(tx, f.context, a) {
            assert_eq!(e.code, "contract.provider_off");
        }
    });
}

// Nghiệm thu P-M22: thay UUID mẫu bằng UUID do các ca dùng tạo, giữ nguyên mọi trường khác.
#[test]
fn fixture_matches_real_data() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let t = f.prose(c);
    let s = f.scene(f.timeline(), "Đêm trước khi đi");
    f.link(s, t, f.save_text(t, &["p"]), "p", 0, Prose);
    let mut raw =
        include_str!("../../../../../../docs/phat-trien/hop-dong/gia/timeline.v1.json").to_owned();
    for (suffix, id) in [
        ("11", f.context.0),
        ("13", c.0),
        ("22", f.story.0),
        ("26", s),
    ] {
        raw = raw.replace(
            &format!("00000000-0000-0000-0000-0000000000{suffix}"),
            &id.to_string(),
        );
    }
    let cases: Value = serde_json::from_str(&raw).unwrap();
    let schema: Value = serde_json::from_str(include_str!(
        "../../../../../../docs/phat-trien/hop-dong/json/timeline.v1.schema.json"
    ))
    .unwrap();
    f.run(|tx| {
        // M4 chưa có ca dùng ghi trạng thái và liên kết.
        tx.execute(
            "UPDATE tl_scenes SET planning_code='written' WHERE scene_id=?1",
            [s.as_bytes()],
        )
        .unwrap();
        mention(
            tx,
            f.context,
            f.story.0,
            None,
            Some(s),
            "present",
            "confirmed",
        );
        for case in cases["ca"].as_array().unwrap() {
            let args = case["tham_so"].clone();
            let (actual, mut spec) = match case["phuong_thuc"].as_str().unwrap() {
                "narrative_units" => (
                    json!(
                        reader()
                            .narrative_units(tx, serde_json::from_value(args).unwrap())
                            .unwrap()
                    ),
                    json!({"type":"array","items":{"$ref":"#/$defs/NarrativeUnit"}}),
                ),
                "scene_get" => (
                    json!(
                        reader()
                            .scene_get(tx, serde_json::from_value(args).unwrap())
                            .unwrap()
                    ),
                    json!({"$ref":"#/$defs/SceneGetResult"}),
                ),
                "presence" => (
                    json!(
                        reader()
                            .presence(tx, serde_json::from_value(args).unwrap())
                            .unwrap()
                    ),
                    json!({"type":"array","items":{"$ref":"#/$defs/Presence"}}),
                ),
                _ => panic!("unknown method"),
            };
            spec["$defs"] = schema["$defs"].clone();
            jsonschema::validator_for(&spec)
                .unwrap()
                .validate(&actual)
                .unwrap();
            assert_eq!(actual, case["ket_qua"]);
        }
    });
}
