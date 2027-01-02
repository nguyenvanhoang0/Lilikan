//! Nghiệm thu P-K12: mỗi mục cần xem lại mang loại, với đủ điểm nối M3, M6, M7 trên kho thật.
use super::*;
use lilikan_core::modules::{
    m03_rel::Bound::{Chapter, Unknown},
    m06_prop::{
        CreateProposition, NarrativePlace, PropositionMerge, add_profile_answer, create_proposition,
    },
};

const SOURCE: usize = 0;
const DESTINATION: usize = 1;

// ID cố định và đan xen giữa các loại: xếp theo loại trước ID thì thứ tự khác ngay.
const FIRST_RELATION: Uuid = Uuid::from_u128(0x12);
const HOLDING: Uuid = Uuid::from_u128(0x15);
const LEARNED: Uuid = Uuid::from_u128(0x17);
const LAST_RELATION: Uuid = Uuid::from_u128(0x19);
const PROPOSITION: Uuid = Uuid::from_u128(0x11);

/// Danh sách đúng như bản trước phiếu này ghi cho `Case::reviewed(true)`.
const OLD_LIST: &str = r#"[
    "00000000-0000-0000-0000-000000000012",
    "00000000-0000-0000-0000-000000000015",
    "00000000-0000-0000-0000-000000000017",
    "00000000-0000-0000-0000-000000000019",
    "00000000-0000-0000-0000-000000000011"
]"#;

fn item(kind: &str, id: Uuid) -> Value {
    json!({"kind": kind, "id": id})
}

fn every_item() -> Value {
    json!([
        item("relation", FIRST_RELATION),
        item("rank_holding", HOLDING),
        item("skill_learned", LEARNED),
        item("relation", LAST_RELATION),
        item("proposition", PROPOSITION),
    ])
}

impl Case {
    /// Hai quan hệ lệch khoảng, một bậc trùng mốc, một câu hỏi hai bên cùng là đáp án.
    pub(super) fn reviewed(skill: bool) -> Self {
        let f = Case::new();
        for key in ["wiki.stat", "wiki.prop"] {
            f.feature(key, true);
        }
        for (id, other) in [(FIRST_RELATION, 2), (LAST_RELATION, 4)] {
            f.edge_as(id, "kính trọng", SOURCE, other, Some((1, 3)));
            f.edge("kính trọng", DESTINATION, other, Some((5, 7)));
        }
        create_proposition(
            &f.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId(PROPOSITION),
                context_id: f.c,
                question: "Ai lấy ấn?".into(),
                note: String::new(),
                answers: vec!["Không ai cả".into()],
                participants: vec![],
                start: NarrativePlace::Chapter(f.ch[0]),
            },
            3,
        )
        .unwrap();
        for who in [SOURCE, DESTINATION] {
            add_profile_answer(
                &f.v,
                &WikiReadProvider,
                f.c,
                PROPOSITION,
                OpId::new(),
                f.p[who],
                4,
            )
            .unwrap();
        }
        f.v.write(DbFile::Workspace, |tx| {
            let ranks = Ranks::new(tx, &WikiReadProvider, &f.timeline);
            let system = ranks.create_rank_system(OpId::new(), f.s.0, "Bang", "character", 3)?;
            let captain = Uuid::new_v4().to_string();
            ranks.set_ranks(
                system,
                &[RankInput {
                    rank_id: captain.clone(),
                    name: "Đà chủ".into(),
                }],
            )?;
            for (op, who) in [(OpId(HOLDING), SOURCE), (OpId::new(), DESTINATION)] {
                let from = Chapter(f.ch[2].0);
                ranks.hold_rank(op, f.c.0, system, f.p[who], Some(&captain), from, false)?;
            }
            if skill {
                let skills = Skills::new(tx, &WikiReadProvider, &f.timeline);
                let tree = skills.create_skill_tree(OpId::new(), f.s.0, "Võ", 3)?;
                let node = Uuid::new_v4().to_string();
                skills.upsert_skill(tree, &node, "Khinh công", None, 1)?;
                for (op, who) in [(OpId(LEARNED), SOURCE), (OpId::new(), DESTINATION)] {
                    skills.record_skill(op, f.c.0, tree, &node, f.p[who], Unknown, false, false)?;
                }
            }
            Ok(())
        })
        .unwrap();
        f
    }

    fn with_every_hook<T>(&self, run: impl FnOnce(&[&dyn ProfileMergeHook]) -> T) -> T {
        run(&[
            &RelationMerge(&WikiReadProvider),
            &PropositionMerge,
            &facts::FactsMerge(&self.timeline, &WikiReadProvider),
        ])
    }

    fn merge_every(&self, op: OpId) -> MergeOutcome {
        self.with_every_hook(|hooks| {
            let [source, destination] = [self.p[SOURCE], self.p[DESTINATION]];
            merge_profiles_with_hooks(&self.v, op, source, destination, 5, hooks).unwrap()
        })
    }

    fn undo_every(&self, id: Uuid) {
        self.with_every_hook(|hooks| undo_merge_with_hooks(&self.v, id, 6, hooks))
            .unwrap();
        assert_eq!(resolve_profile(&self.v, self.p[SOURCE]).unwrap(), self.p[0]);
        self.check(FIRST_RELATION, SOURCE, 2, "active");
        self.check(LAST_RELATION, SOURCE, 4, "active");
    }

    fn rewrite_review(&self, id: Uuid, list: &str) {
        self.v
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE wiki_merges SET moved_links=json_set(moved_links,'$.needs_review',json(?))
                     WHERE merge_id=?",
                    params![list, id.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn drop_holding(&self) {
        self.v
            .write(DbFile::Workspace, |tx| {
                Ranks::new(tx, &WikiReadProvider, &self.timeline).delete_holding(HOLDING)
            })
            .unwrap();
    }
}

// Nghiệm thu P-K12: 1. Bất biến 4: theo ID trong từng mô-đun, không gom theo loại.
#[test]
fn every_item_names_its_kind() {
    let f = Case::reviewed(false);
    let merged = f.merge_every(OpId::new());
    let expected = json!([
        item("relation", FIRST_RELATION),
        item("rank_holding", HOLDING),
        item("relation", LAST_RELATION),
        item("proposition", PROPOSITION),
    ]);
    assert_eq!(json!(merged.needs_review), expected);
    assert_eq!(f.log(merged.merge_id)["needs_review"], expected);
    f.undo_every(merged.merge_id);
}

// Nghiệm thu P-K12: 2. M7 đưa ID quan hệ của M3 nên loại là quan hệ.
#[test]
fn duplicate_relation_is_a_relation() {
    let f = Case::new();
    let (x, y) = f.duplicate_edges();
    f.state(x, 9, 11, A);
    f.state(y, 10, 13, B);
    let merged = f.merge_every(OpId::new());
    assert_eq!(json!(merged.needs_review), json!([item("relation", y)]));
}

// Nghiệm thu P-K12: 3. Bản cũ chỉ ghi ID; bậc đã bị xóa từ lúc gộp nên không ai nhận.
#[test]
fn old_log_asks_the_owners_and_still_undoes() {
    let f = Case::reviewed(true);
    let op = OpId::new();
    let id = f.merge_every(op).merge_id;
    f.rewrite_review(id, OLD_LIST);
    let mut expected = every_item();
    assert_eq!(json!(f.merge_every(op).needs_review), expected);
    f.drop_holding();
    let f = f.reopen();
    let log = f.log(id);
    expected[1]["kind"] = json!("unknown");
    assert_eq!(json!(f.merge_every(op).needs_review), expected);
    assert_eq!(f.log(id), log);
    f.undo_every(id);
}

// Nghiệm thu P-K12: 4. Loại lấy từ nhật ký, nên hàng đã xóa vẫn giữ loại như lần đầu.
#[test]
fn retry_returns_the_first_kinds() {
    let f = Case::reviewed(true);
    let op = OpId::new();
    let first = f.merge_every(op);
    assert_eq!(json!(first.needs_review), every_item());
    f.drop_holding();
    let f = f.reopen();
    assert_eq!(f.merge_every(op), first);
}

// Nghiệm thu P-K12, hợp đồng: loại do bản sau ghi đọc ra `unknown` và không khóa hoàn tác.
#[test]
fn kind_from_a_later_version_is_unknown() {
    let f = Case::reviewed(false);
    let op = OpId::new();
    let id = f.merge_every(op).merge_id;
    f.rewrite_review(
        id,
        r#"[{"kind": "later_kind", "id": "00000000-0000-0000-0000-000000000012"}]"#,
    );
    assert_eq!(
        json!(f.merge_every(op).needs_review),
        json!([item("unknown", FIRST_RELATION)])
    );
    f.undo_every(id);
}
