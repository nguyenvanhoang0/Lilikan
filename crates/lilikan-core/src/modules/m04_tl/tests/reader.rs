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
    pub(super) fn run<T>(&self, action: impl FnOnce(&Transaction) -> T) -> T {
        self.vault
            .write(DbFile::Workspace, |tx| Ok(action(tx)))
            .unwrap()
    }
    pub(super) fn units(&self) -> Vec<NarrativeUnit> {
        self.run(|tx| reader().narrative_units(tx, request(self.context)).unwrap())
    }
    pub(super) fn prose(&self, chapter: ChapterId) -> DocTarget {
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
    pub(super) fn save_text(&self, target: DocTarget, ids: &[&str]) -> Uuid {
        let e = Editor::new(self.vault.clone());
        let pane_id = "pane".to_string();
        let edit_token = e.acquire_edit_rights(target, &pane_id).unwrap();
        let expected_rev = e
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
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
    pub(super) fn link(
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

// Nghiệm thu P-C33 dòng 18 (P-M22, neo mất): lượt lưu không qua M4 bỏ đoạn mà neo vẫn ghi exact.
// Đoạn không còn ở đầu làm việc thì cảnh xuống cuối Chương, không nhảy lên đầu hay rời Chương.
#[test]
fn deleted_paragraph_goes_last_before_its_anchor_is_marked_lost() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let d = f.chapter(None);
    let t = f.prose(c);
    let r = f.save_text(t, &["p1", "p2"]);
    let (a, b) = f.pair();
    let anchor = f.link(a, t, r, "p1", 0, Prose);
    f.link(b, t, r, "p2", 0, Prose);
    f.save_text(t, &["p2"]);
    assert_eq!(anchor_state(&f, anchor), (r, "exact".to_string(), 0));
    order(
        &f.units(),
        &[(Some(c), Some(b)), (Some(c), Some(a)), (Some(d), None)],
    );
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

pub(super) fn bad(e: AppError, field: &str) {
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
pub(super) fn branch(tx: &Transaction, main: ContextId, scene: Uuid) -> ContextId {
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
                "unit_places" => (
                    json!(
                        reader()
                            .unit_places(tx, serde_json::from_value(args).unwrap())
                            .unwrap()
                    ),
                    json!({"type":"array","items":{"$ref":"#/$defs/UnitPlace"}}),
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

pub(super) fn save_paragraphs(f: &Fixture, target: DocTarget, items: &[(&str, &str)]) -> Uuid {
    let e = Editor::new(f.vault.clone());
    let pane_id = "pane".to_string();
    let edit_token = e.acquire_edit_rights(target, &pane_id).unwrap();
    let expected_rev = e
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane_id.clone(),
            is_main_pane: true,
            workspace_key: None,
        })
        .unwrap()
        .revision_id;
    let paragraphs: Vec<_> = items
        .iter()
        .map(|(id, text)| {
            json!({
                "type": "paragraph",
                "attrs": { "id": id },
                "content": [{ "type": "text", "text": text }]
            })
        })
        .collect();
    let rev = e
        .ed_doc_save_with_hooks(
            EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id,
                edit_token,
                expected_rev,
                save_kind: SaveKind::Auto,
                content: json!({ "type": "doc", "content": paragraphs }),
            },
            &[&TimelineAnchorSave],
        )
        .unwrap()
        .revision_id;
    e.release_edit_rights(edit_token).unwrap();
    rev
}

fn anchor_state(f: &Fixture, anchor_id: Uuid) -> (Uuid, String, i64) {
    f.run(|tx| {
        tx.query_row(
            "SELECT b.revision_id, b.attachment_code, b.start_offset
             FROM text_anchors a
             JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
                 AND b.binding_no = a.current_binding_no
             WHERE a.anchor_id = ?1",
            [anchor_id.as_bytes()],
            |r| Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?, r.get(2)?)),
        )
        .unwrap()
    })
}

fn set_plan_key(tx: &Transaction, context: ContextId, scene: Uuid, key: &str) {
    tx.execute(
        "UPDATE tl_scenes SET plan_sort_key=?3 WHERE context_id=?1 AND scene_id=?2",
        params![context.to_bytes(), scene.as_bytes(), key],
    )
    .unwrap();
}

// Nghiệm thu P-M44 (cập nhật theo Quyết định TL vòng 1 trên #524; giữ tên ca cũ):
// trong cùng đoạn, so start_offset không xét revision_id kể cả khi plan_sort_key ngược lại.
#[test]
fn same_paragraph_different_revisions_uses_plan_sort_key() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let t = f.prose(c);
    let (a, b) = f.pair();
    f.run(|tx| {
        set_plan_key(tx, f.context, a, "0001");
        set_plan_key(tx, f.context, b, "0002");
    });
    let r1 = save_paragraphs(&f, t, &[("p1", "intro"), ("p2", "abcd")]);
    let anchor_a = f.link(a, t, r1, "p2", 3, Prose);
    // Sửa đoạn khác: chữ tại offset của a không đổi nên a vẫn giữ r1.
    let r2 = save_paragraphs(&f, t, &[("p1", "intro-2"), ("p2", "abcd")]);
    assert_ne!(r1, r2);
    assert_eq!(anchor_state(&f, anchor_a), (r1, "exact".to_string(), 3));
    let anchor_b = f.link(b, t, r2, "p2", 1, Prose);
    assert_eq!(anchor_state(&f, anchor_b), (r2, "exact".to_string(), 1));
    order(&f.units(), &[(Some(c), Some(b)), (Some(c), Some(a))]);
}

// Nghiệm thu P-M44 (Quyết định TL vòng 1 trên #524):
// - trộn revision cùng đoạn vẫn so start_offset bất kể plan_sort_key;
// - chèn chữ đầu đoạn thì P-A47 gắn lại neo sang revision mới và giữ thứ tự đọc;
// - neo mất qua lượt lưu xuống cuối Chương, hai cảnh còn lại giữ thứ tự theo offset;
// - trùng offset thì xếp plan_sort_key rồi scene_id; khác đoạn xếp theo vị trí đoạn.
#[test]
fn same_paragraph_revision_edge_cases() {
    let f = Fixture::new();
    let c = f.chapter(None);
    let t = f.prose(c);
    let k = f.timeline();
    let (s1, s2, s3) = (f.scene(k, "1"), f.scene(k, "2"), f.scene(k, "3"));
    let r1 = save_paragraphs(&f, t, &[("p2", "abcdef"), ("p3", "xyz")]);
    f.run(|tx| {
        set_plan_key(tx, f.context, s1, "a");
        set_plan_key(tx, f.context, s2, "c");
        set_plan_key(tx, f.context, s3, "b");
    });
    let a1 = f.link(s1, t, r1, "p2", 4, Prose); // 'e'
    let a2 = f.link(s2, t, r1, "p2", 1, Prose); // 'b'
    order(
        &f.units(),
        &[(Some(c), Some(s2)), (Some(c), Some(s1)), (None, Some(s3))],
    );

    // Lưu r2 sửa đoạn khác, gắn s3 ở r2 offset 2 cùng đoạn: vẫn xếp s2, s3, s1.
    let r2 = save_paragraphs(&f, t, &[("p2", "abcdef"), ("p3", "xyz-updated")]);
    assert_ne!(r1, r2);
    assert_eq!(anchor_state(&f, a1), (r1, "exact".to_string(), 4));
    assert_eq!(anchor_state(&f, a2), (r1, "exact".to_string(), 1));
    let a3 = f.link(s3, t, r2, "p2", 2, Prose); // 'c'
    assert_eq!(anchor_state(&f, a3), (r2, "exact".to_string(), 2));
    order(
        &f.units(),
        &[
            (Some(c), Some(s2)),
            (Some(c), Some(s3)),
            (Some(c), Some(s1)),
        ],
    );

    // Chèn chữ đầu đoạn rồi lưu: các neo cũ được gắn lại sang r3 và giữ nguyên thứ tự theo chữ.
    let r3 = save_paragraphs(&f, t, &[("p2", "123-abcdef"), ("p3", "xyz-updated")]);
    assert_ne!(r2, r3);
    assert_eq!(anchor_state(&f, a1), (r3, "relinked".to_string(), 8));
    assert_eq!(anchor_state(&f, a2), (r3, "relinked".to_string(), 5));
    assert_eq!(anchor_state(&f, a3), (r3, "relinked".to_string(), 6));
    order(
        &f.units(),
        &[
            (Some(c), Some(s2)),
            (Some(c), Some(s3)),
            (Some(c), Some(s1)),
        ],
    );

    // Xóa dấu chữ 'c' của s3 khi lưu: s3 chuyển lost xuống cuối Chương, s2 và s1 giữ thứ tự theo offset.
    let r4 = save_paragraphs(&f, t, &[("p2", "123-abdef"), ("p3", "xyz-updated")]);
    assert_ne!(r3, r4);
    assert_eq!(anchor_state(&f, a3).1, "lost");
    assert_eq!(anchor_state(&f, a2), (r3, "relinked".to_string(), 5));
    assert_eq!(anchor_state(&f, a1), (r4, "relinked".to_string(), 7));
    order(
        &f.units(),
        &[
            (Some(c), Some(s2)),
            (Some(c), Some(s1)),
            (Some(c), Some(s3)),
        ],
    );

    // Khác revision, cùng đoạn và bằng start_offset: xếp theo plan_sort_key.
    let f_tie = Fixture::new();
    let c_tie = f_tie.chapter(None);
    let t_tie = f_tie.prose(c_tie);
    let (p, q) = f_tie.pair();
    let (p_lo, p_hi) = if p < q { (p, q) } else { (q, p) };
    f_tie.run(|tx| {
        set_plan_key(tx, f_tie.context, p_lo, "0002");
        set_plan_key(tx, f_tie.context, p_hi, "0001");
    });
    let tr1 = save_paragraphs(&f_tie, t_tie, &[("p2", "abcdef"), ("p3", "old")]);
    let anchor_lo = f_tie.link(p_lo, t_tie, tr1, "p2", 2, Prose);
    let tr2 = save_paragraphs(&f_tie, t_tie, &[("p2", "abcdef"), ("p3", "new")]);
    assert_eq!(
        anchor_state(&f_tie, anchor_lo),
        (tr1, "exact".to_string(), 2)
    );
    let anchor_hi = f_tie.link(p_hi, t_tie, tr2, "p2", 2, Prose);
    assert_eq!(
        anchor_state(&f_tie, anchor_hi),
        (tr2, "exact".to_string(), 2)
    );
    order(
        &f_tie.units(),
        &[(Some(c_tie), Some(p_hi)), (Some(c_tie), Some(p_lo))],
    );

    // Khác revision, cùng đoạn, bằng start_offset và trùng plan_sort_key: xếp theo scene_id.
    let f2 = Fixture::new();
    let c2 = f2.chapter(None);
    let t2 = f2.prose(c2);
    let (u, v) = f2.pair();
    let (lo, hi) = if u < v { (u, v) } else { (v, u) };
    f2.run(|tx| {
        set_plan_key(tx, f2.context, lo, "same");
        set_plan_key(tx, f2.context, hi, "same");
    });
    let rr1 = save_paragraphs(&f2, t2, &[("p2", "abcdef"), ("p3", "old")]);
    let a_hi = f2.link(hi, t2, rr1, "p2", 2, Prose);
    let rr2 = save_paragraphs(&f2, t2, &[("p2", "abcdef"), ("p3", "new")]);
    assert_eq!(anchor_state(&f2, a_hi), (rr1, "exact".to_string(), 2));
    f2.link(lo, t2, rr2, "p2", 2, Prose);
    order(&f2.units(), &[(Some(c2), Some(lo)), (Some(c2), Some(hi))]);

    // Khác đoạn dù khác revision vẫn xếp theo thứ tự đoạn trong đầu làm việc.
    let f3 = Fixture::new();
    let c3 = f3.chapter(None);
    let t3 = f3.prose(c3);
    let (x, y) = f3.pair();
    f3.run(|tx| {
        set_plan_key(tx, f3.context, x, "z");
        set_plan_key(tx, f3.context, y, "a");
    });
    let p_r1 = save_paragraphs(&f3, t3, &[("p2", "abcd"), ("p3", "efgh")]);
    let a_x = f3.link(x, t3, p_r1, "p2", 3, Prose);
    let p_r2 = save_paragraphs(&f3, t3, &[("p2", "abcd"), ("p3", "12-efgh")]);
    assert_ne!(p_r1, p_r2);
    assert_eq!(anchor_state(&f3, a_x), (p_r1, "exact".to_string(), 3));
    let a_y = f3.link(y, t3, p_r2, "p3", 0, Prose);
    assert_eq!(anchor_state(&f3, a_y), (p_r2, "exact".to_string(), 0));
    order(&f3.units(), &[(Some(c3), Some(x)), (Some(c3), Some(y))]);
}

// Nghiệm thu P-M44: Chương 3 có cảnh 31, presence ra Chương 3 rồi cảnh 31 theo sort_key.
// Hồi quy, xanh trên mã cũ: reader.rs đã xếp (index, scene_id.is_some(), raw) nhưng chưa có ca thử.
#[test]
fn presence_orders_chapter_before_its_scenes() {
    let f = Fixture::new();
    let c1 = f.chapter(None);
    let c3 = f.chapter(None);
    let c4 = f.chapter(None);
    let k = f.timeline();
    let (s31, s32) = (f.scene(k, "31"), f.scene(k, "32"));
    let t3 = f.prose(c3);
    let rev = f.save_text(t3, &["p1", "p2"]);
    f.link(s31, t3, rev, "p1", 0, Prose);
    f.link(s32, t3, rev, "p2", 0, Prose);
    let who = f.story.0;
    f.run(|tx| {
        // Cố tình đặt mã của Chương ("pov") lớn hơn mã của cảnh ("mentioned") theo bảng chữ cái.
        mention(
            tx,
            f.context,
            who,
            None,
            Some(s31),
            "mentioned",
            "confirmed",
        );
        mention(tx, f.context, who, Some(c3), None, "pov", "confirmed");
        mention(tx, f.context, who, None, Some(s32), "present", "confirmed");
        mention(tx, f.context, who, Some(c4), None, "mentioned", "confirmed");
        mention(tx, f.context, who, Some(c1), None, "present", "confirmed");
        assert_eq!(
            reader().presence(tx, subject(f.context, who)).unwrap(),
            [
                Presence {
                    chapter_id: Some(c1),
                    scene_id: None,
                    code: PresenceCode::Present,
                },
                Presence {
                    chapter_id: Some(c3),
                    scene_id: None,
                    code: PresenceCode::Pov,
                },
                Presence {
                    chapter_id: Some(c3),
                    scene_id: Some(s31),
                    code: PresenceCode::Mentioned,
                },
                Presence {
                    chapter_id: Some(c3),
                    scene_id: Some(s32),
                    code: PresenceCode::Present,
                },
                Presence {
                    chapter_id: Some(c4),
                    scene_id: None,
                    code: PresenceCode::Mentioned,
                },
            ]
        );
    });
}

// Nghiệm thu P-C33 dòng 18 (P-M22, presence): ba mã cùng cảnh có cùng vị trí kể.
// Chỉ còn mã để xếp, nếu bỏ thì thứ tự đổi theo lúc ghi.
#[test]
fn presence_codes_of_one_scene_keep_code_order() {
    let f = Fixture::new();
    let s = f.scene(f.timeline(), "31");
    let who = f.story.0;
    f.run(|tx| {
        for code in ["present", "mentioned", "pov"] {
            mention(tx, f.context, who, None, Some(s), code, "confirmed");
        }
        let codes: Vec<_> = reader()
            .presence(tx, subject(f.context, who))
            .unwrap()
            .into_iter()
            .map(|p| (p.scene_id, p.code))
            .collect();
        assert_eq!(
            codes,
            [
                PresenceCode::Mentioned,
                PresenceCode::Pov,
                PresenceCode::Present
            ]
            .map(|code| (Some(s), code))
        );
    });
}

// Nghiệm thu P-M44: presence không trả hàng gắn cảnh cut, cảnh Lưu trữ, Chương Lưu trữ, detached hoặc Quyển Lưu trữ.
// Hồi quy, xanh trên mã cũ: presence lọc qua narrative_units nhưng chưa có ca thử.
#[test]
fn presence_filters_cut_archived_and_detached() {
    let f = Fixture::new();
    let k = f.timeline();
    let c_visible = f.chapter(None);
    let c_only_cut = f.chapter(None);
    let c_archived = f.chapter(None);
    let c_detached = f.chapter(None);
    let archived_volume = f.volume();
    let c_in_archived_volume = f.chapter(Some(archived_volume));

    let s_ok = f.scene(k, "ok");
    let s_cut = f.scene(k, "cut");
    let s_archived = f.scene(k, "archived");
    let s_only_cut = f.scene(k, "only_cut");
    let s_in_archived_ch = f.scene(k, "in_arch_ch");
    let s_in_detached_ch = f.scene(k, "in_det_ch");
    let s_in_archived_vol = f.scene(k, "in_arch_vol");
    let s_tail_cut = f.scene(k, "tail_cut");

    let tv = f.prose(c_visible);
    let rv = f.save_text(tv, &["p"]);
    f.link(s_ok, tv, rv, "p", 0, Prose);
    f.link(s_cut, tv, rv, "p", 1, Prose);
    f.link(s_archived, tv, rv, "p", 2, Prose);
    for (ch, sc) in [
        (c_only_cut, s_only_cut),
        (c_archived, s_in_archived_ch),
        (c_detached, s_in_detached_ch),
        (c_in_archived_volume, s_in_archived_vol),
    ] {
        let t = f.prose(ch);
        f.link(sc, t, f.save_text(t, &["p"]), "p", 0, Prose);
    }

    archive_scene(&f.vault, f.context, s_archived, OpId::new(), NOW).unwrap();
    let who = f.story.0;
    f.run(|tx| {
        for cut in [s_cut, s_only_cut, s_tail_cut] {
            tx.execute(
                "UPDATE tl_scenes SET planning_code='cut' WHERE scene_id=?1",
                [cut.as_bytes()],
            )
            .unwrap();
        }
        for archived in [c_archived.0, archived_volume.0] {
            crate::foundation::n1_vault::archive::archive(
                tx,
                &crate::foundation::n1_vault::archive::ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: archived,
                    reason: None,
                    now: NOW,
                },
                &[],
            )
            .unwrap();
        }
        tx.execute(
            "UPDATE chapters SET detached=1 WHERE chapter_id=?1",
            [c_detached.to_bytes()],
        )
        .unwrap();

        for ch in [
            c_visible,
            c_only_cut,
            c_archived,
            c_detached,
            c_in_archived_volume,
        ] {
            mention(tx, f.context, who, Some(ch), None, "mentioned", "confirmed");
        }
        for sc in [
            s_ok,
            s_cut,
            s_archived,
            s_only_cut,
            s_in_archived_ch,
            s_in_detached_ch,
            s_in_archived_vol,
            s_tail_cut,
        ] {
            mention(tx, f.context, who, None, Some(sc), "present", "confirmed");
        }

        assert_eq!(
            reader().presence(tx, subject(f.context, who)).unwrap(),
            [
                Presence {
                    chapter_id: Some(c_visible),
                    scene_id: None,
                    code: PresenceCode::Mentioned,
                },
                Presence {
                    chapter_id: Some(c_visible),
                    scene_id: Some(s_ok),
                    code: PresenceCode::Present,
                },
                Presence {
                    chapter_id: Some(c_only_cut),
                    scene_id: None,
                    code: PresenceCode::Mentioned,
                },
            ]
        );
    });
}

// Nghiệm thu P-G71: 12, 12d, 12e. Mục ở Lưu trữ giữ chỗ cũ mà không chiếm chỉ số; mục đang dùng
// trùng hệt `narrative_units`.
#[test]
fn places_keep_what_is_archived_and_nothing_that_is_gone() {
    let f = Fixture::new();
    let k = f.timeline();
    let first = f.chapter(None);
    let split = f.chapter(None);
    let emptied = f.chapter(None);
    let archived = f.chapter(None);
    let detached = f.chapter(None);
    let volume = f.volume();
    let inside = f.chapter(Some(volume));
    let last = f.chapter(None);
    let trailing = f.chapter(None);
    let [a, b, cut, only, hidden, gone, planned, put_away] = [
        "a", "b", "cut", "only", "hidden", "gone", "planned", "put_away",
    ]
    .map(|title| f.scene(k, title));
    for (chapter, scenes) in [
        (split, vec![a, b, cut]),
        (emptied, vec![only]),
        (archived, vec![hidden]),
        (detached, vec![gone]),
    ] {
        let target = f.prose(chapter);
        let rev = f.save_text(target, &["p"]);
        for (at, scene) in scenes.into_iter().enumerate() {
            f.link(scene, target, rev, "p", at as i64, Prose);
        }
    }
    for scene in [a, only, put_away] {
        archive_scene(&f.vault, f.context, scene, OpId::new(), NOW).unwrap();
    }
    f.run(|tx| {
        tx.execute(
            "UPDATE tl_scenes SET planning_code='cut' WHERE scene_id=?1",
            [cut.as_bytes()],
        )
        .unwrap();
        for id in [archived.0, volume.0, trailing.0] {
            let op = crate::foundation::n1_vault::archive::ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: id,
                reason: None,
                now: NOW,
            };
            crate::foundation::n1_vault::archive::archive(tx, &op, &[]).unwrap();
        }
        tx.execute(
            "UPDATE chapters SET detached=1 WHERE chapter_id=?1",
            [detached.to_bytes()],
        )
        .unwrap();
    });

    let request = UnitPlacesRequest {
        context_id: f.context,
    };
    let places = f.run(|tx| reader().unit_places(tx, request).unwrap());
    let seen: Vec<_> = places
        .iter()
        .map(|p| {
            (
                p.unit.index.get(),
                p.unit.chapter_id,
                p.unit.scene_id,
                p.archived,
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            (1, Some(first), None, false),
            (2, Some(split), Some(a), true),
            (2, Some(split), Some(b), false),
            (3, Some(emptied), Some(only), true),
            (3, Some(emptied), None, false),
            (4, Some(archived), Some(hidden), true),
            (4, Some(inside), None, true),
            (4, Some(last), None, false),
            (5, Some(trailing), None, true),
            (5, None, Some(planned), false),
        ]
    );
    let live = places.into_iter().filter(|p| !p.archived).map(|p| p.unit);
    assert_eq!(live.collect::<Vec<_>>(), f.units());
}
