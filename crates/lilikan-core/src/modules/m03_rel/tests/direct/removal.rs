//! Nghiệm thu P-M52 trên kho thật.
use super::*;
use crate::foundation::n1_vault::archive::{self, ArchiveOperation};
use RemovalMode::*;

fn setup() -> Fixture {
    let f = Fixture::new();
    f.seed();
    f
}
impl Fixture {
    fn put(&self, name: &str, a: usize, b: usize) -> Relation {
        let r = self.edge(name, a, b, vec![self.span(1, 3)]);
        assert_eq!(self.add(&r).unwrap(), r.id);
        r
    }
    fn read_edge(&self, r: &Relation) -> Relation {
        get_relation(&self.vault, self.context, r.id).unwrap()
    }
    fn active(&self, id: Uuid) -> bool {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT lifecycle='active' FROM objects WHERE object_id=?1",
                    [id.as_bytes()],
                    |r| r.get(0),
                )?)
            })
            .unwrap()
    }
    fn remove(&self, r: &Relation, ids: &[Uuid]) -> Result<(), AppError> {
        remove_relation(&self.vault, self.context, OpId::new(), r.id, ids, 5)
    }
    fn undo(&self, r: &Relation) -> Result<(), AppError> {
        restore_removed(&self.vault, self.context, OpId::new(), r.id, 9)
    }
    fn drop_type(&self, id: Uuid, mode: RemovalMode) -> Result<(), AppError> {
        remove_type(&self.vault, &self.wiki, OpId::new(), id, mode, 6)
    }
    fn convert(&self, r: &Relation, name: &str) -> Result<(), AppError> {
        self.drop_type(
            r.type_id,
            Convert {
                to: self.ty(name),
                reversed: vec![],
                kept: vec![],
            },
        )
    }
    fn restore(&self, r: &Relation) -> Result<i64, AppError> {
        restore_type(&self.vault, OpId::new(), r.type_id, 8)
    }
    fn group(&self, root: Uuid, children: &[Uuid]) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                archive::archive(
                    tx,
                    &ArchiveOperation {
                        op_id: OpId::new(),
                        root_object_id: root,
                        reason: None,
                        now: 4,
                    },
                    children,
                )
            })
            .unwrap()
    }
    fn five(&self) -> Vec<Relation> {
        [(0, 1), (1, 2), (2, 3), (1, 0), (0, 2)]
            .map(|(a, b)| self.put("thích", a, b))
            .into()
    }
}
// Nghiệm thu P-M52: 1
#[test]
fn selective_group_reopens() {
    let mut f = setup();
    let a = f.put("sư phụ của", 0, 1);
    let b = f.put("sợ", 1, 0);
    let c = f.put("kính trọng", 1, 0);
    f.remove(&a, &[b.id]).unwrap();
    drop(f.vault);
    f.vault = f._dir.open();
    assert!(!f.active(a.id) && !f.active(b.id) && f.active(c.id));
    f.undo(&a).unwrap();
    for r in [a, b, c] {
        assert!(f.active(r.id));
        assert_eq!(f.read_edge(&r), r)
    }
}
// Nghiệm thu P-M52: 2
#[test]
fn preview_both_directions() {
    let f = setup();
    let a = f.put("sư phụ của", 0, 1);
    let b = f.put("sợ", 1, 0);
    let c = f.put("kính trọng", 0, 1);
    f.put("yêu", 1, 2);
    let proposition = Uuid::new_v4();
    f.vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, proposition, "prop_proposition", Some(f.scope), 3)?;
            tx.execute(
                "UPDATE rel_relations SET proposition_id=?1,proposition_kind='prop_proposition'
         WHERE relation_id=?2",
                params![proposition.as_bytes(), a.id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let before = f.snapshot();
    let p = preview_removal(&f.vault, f.context, a.id).unwrap();
    assert_eq!(before, f.snapshot());
    assert_eq!(p.proposition_id, Some(proposition));
    assert_eq!(p.relation, a);
    assert_eq!(p.name, "sư phụ của");
    assert_eq!(p.inverse_name.as_deref(), Some("đệ tử của"));
    assert_eq!(p.attitudes.len(), 2);
    assert!(p.attitudes.contains(&b) && p.attitudes.contains(&c))
}
// Nghiệm thu P-M52: 3
#[test]
fn reject_non_attitude() {
    let f = setup();
    let a = f.put("sư phụ của", 0, 1);
    let b = f.put("bảo hộ", 0, 1);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE rel_relations SET type_id=(SELECT type_id FROM rel_types WHERE
                 builtin_code='own') WHERE relation_id=?1",
                [b.id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_issue(
        f.reject("input.invalid", || f.remove(&a, &[b.id])),
        "relation_ids",
        "invalid",
    )
}
// Nghiệm thu P-M52: 4
#[test]
fn restore_group_cycle() {
    let f = setup();
    let a = f.put("sư phụ của", 0, 1);
    let b = f.put("sư phụ của", 1, 2);
    f.group(a.id, &[b.id]);
    f.put("sư phụ của", 2, 0);
    assert_issue(
        f.reject("input.invalid", || {
            set_archived(&f.vault, f.context, a.id, OpId::new(), false, 8)
        }),
        "target_id",
        "cycle",
    )
}
// Nghiệm thu P-M52: 5
#[test]
fn duplicate_fifth() {
    let f = setup();
    let a = f.five();
    f.put("yêu", 0, 2);
    let e = f.reject("input.invalid", || f.convert(&a[0], "yêu"));
    assert!(e.detail.as_ref().unwrap().contains(&a[4].id.to_string()));
    assert_issue(e, "type_id", "duplicate_pair")
}
// Nghiệm thu P-M52: 6, 16, 19
fn directions(archived: bool, both: bool) {
    let f = setup();
    let a = f.put("kết nghĩa", 0, 1);
    let b = f.put("kết nghĩa", 1, 2);
    if archived {
        f.group(b.id, &[])
    }
    let mode = |kept| Convert {
        to: f.ty("bảo hộ"),
        reversed: vec![a.id],
        kept,
    };
    if archived {
        assert_eq!(preview_type_removal(&f.vault, a.type_id).unwrap().len(), 2)
    }
    assert_issue(
        f.reject("input.invalid", || {
            f.drop_type(
                a.type_id,
                mode(if both { vec![a.id, b.id] } else { vec![] }),
            )
        }),
        "kept",
        "invalid",
    );
    f.drop_type(a.type_id, mode(vec![b.id])).unwrap();
    assert_eq!(f.read_edge(&a).source, a.target);
    assert_eq!(f.read_edge(&b).source, b.source);
    assert_eq!(f.restore(&a).unwrap(), 0);
    assert_eq!(f.read_edge(&b), b);
    assert_eq!(f.active(b.id), !archived);
    assert_eq!(f.read_edge(&a), a)
}
#[test]
fn require_direction() {
    directions(false, false)
}
#[test]
fn archived_direction() {
    directions(true, false)
}
#[test]
fn overlapping_direction() {
    directions(false, true)
}
// Nghiệm thu P-M52: 7, 15
fn allies(hidden: bool) {
    let f = setup();
    let edges = [(0, 1), (1, 2), (2, 3)].map(|(a, b)| f.put("liên minh", a, b));
    let a = &edges[0];
    if hidden {
        f.group(a.source, &[])
    }
    f.drop_type(a.type_id, RemoveAll).unwrap();
    f.seed();
    assert_eq!(f.ty("liên minh"), a.type_id);
    assert!(
        !list_types(&f.vault, f.scope)
            .unwrap()
            .iter()
            .any(|(_, name)| name == "liên minh")
    );
    assert!(!f.active(a.type_id) && edges.iter().all(|r| !f.active(r.id)));
    f.restore(a).unwrap();
    assert!(edges.iter().all(|r| f.active(r.id)));
    assert_eq!(
        list_relations(&f.vault, f.context, a.source)
            .unwrap()
            .is_empty(),
        hidden
    )
}
#[test]
fn remove_builtin() {
    allies(false)
}
#[test]
fn hidden_profile() {
    allies(true)
}
// Nghiệm thu P-M52: 8
#[test]
fn skip_changed() {
    let f = setup();
    let a = f.five();
    f.convert(&a[0], "yêu").unwrap();
    assert!(a.iter().all(|r| f.read_edge(r).type_id == f.ty("yêu")));
    let next = f.ty("sợ");
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE rel_relations SET type_id=?1 WHERE relation_id=?2",
                params![next.as_bytes(), a[0].id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let op = OpId::new();
    let restore = || restore_type(&f.vault, op, a[0].type_id, 8).unwrap();
    assert_eq!(restore(), 1);
    let before = f.snapshot();
    assert_eq!(restore(), 1);
    assert_eq!(before, f.snapshot());
    assert_eq!(f.read_edge(&a[0]).type_id, next);
    for r in &a[1..] {
        assert_eq!(f.read_edge(r), *r)
    }
}
// Nghiệm thu P-M52: 9 hồi quy, xanh trên mã cũ
#[test]
fn archived_type_blocks_creation() {
    let f = setup();
    let a = f.edge("thích", 0, 1, vec![]);
    f.group(a.type_id, &[]);
    assert_issue(f.invalid(&a), "type_id", "invalid")
}
// Nghiệm thu P-M52: 10
#[test]
fn replay() {
    let f = setup();
    let a = f.put("bảo hộ", 0, 1);
    let b = f.put("sợ", 1, 0);
    let repeat = |action: &dyn Fn(OpId)| {
        let op = OpId::new();
        action(op);
        let before = f.snapshot();
        action(op);
        assert_eq!(before, f.snapshot())
    };
    repeat(&|op| remove_relation(&f.vault, f.context, op, a.id, &[b.id], 4).unwrap());
    assert!(!f.active(b.id));
    repeat(&|op| restore_removed(&f.vault, f.context, op, a.id, 5).unwrap());
    for mode in [
        RemoveAll,
        Convert {
            to: f.ty("thích"),
            reversed: vec![],
            kept: vec![],
        },
    ] {
        repeat(&|op| remove_type(&f.vault, &f.wiki, op, b.type_id, mode.clone(), 6).unwrap());
        repeat(&|op| assert_eq!(restore_type(&f.vault, op, b.type_id, 7).unwrap(), 0))
    }
}
// Nghiệm thu P-M52: 11
#[test]
fn archived_conversion() {
    let f = setup();
    let a = f.put("thích", 0, 1);
    f.group(a.id, &[]);
    f.convert(&a, "yêu").unwrap();
    f.undo(&a).unwrap();
    assert_eq!(f.read_edge(&a).type_id, f.ty("yêu"))
}
// Nghiệm thu P-M52: 12
#[test]
fn restore_type_first() {
    let f = setup();
    let a = f.put("thích", 0, 1);
    let b = f.put("thích", 1, 2);
    f.group(a.id, &[]);
    f.drop_type(a.type_id, RemoveAll).unwrap();
    assert!(!f.active(b.id));
    assert_issue(
        f.reject("input.invalid", || f.undo(&a)),
        "type_id",
        "invalid",
    );
    f.restore(&a).unwrap();
    f.undo(&a).unwrap()
}
// Nghiệm thu P-M52: 13
#[test]
fn disabled() {
    let f = setup();
    let a = f.put("thích", 0, 1);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.rel'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    preview_removal(&f.vault, f.context, a.id).unwrap();
    f.reject("module.off", || f.drop_type(a.type_id, RemoveAll));
    f.reject("module.off", || f.remove(&a, &[]));
}
// Nghiệm thu P-M52: 14
#[test]
fn profile_types() {
    let f = setup();
    let a = f.put("bảo hộ", 0, 1);
    assert_issue(
        f.reject("input.invalid", || f.convert(&a, "đặt tại")),
        "source_id",
        "profile_type_mismatch",
    )
}
// Nghiệm thu P-M52: 17
#[test]
fn half_only() {
    let f = setup();
    let a = f.put("bảo hộ", 0, 1);
    let b = f.put("yêu", 1, 0);
    for (r, name) in [(&a, "yêu"), (&b, "bảo hộ")] {
        assert_issue(
            f.reject("input.invalid", || f.convert(r, name)),
            "type_id",
            "invalid",
        )
    }
}
// Nghiệm thu P-M52: 18
#[test]
fn archived_and_reverse_duplicates() {
    let f = setup();
    let a = f.put("thích", 0, 1);
    let b = f.put("yêu", 0, 1);
    f.group(b.id, &[]);
    let c = f.put("kết nghĩa", 1, 2);
    f.put("liên minh", 2, 1);
    assert_issue(
        f.reject("input.invalid", || f.convert(&c, "liên minh")),
        "type_id",
        "duplicate_pair",
    );
    f.convert(&a, "yêu").unwrap();
    assert_issue(
        f.reject("input.invalid", || f.undo(&b)),
        "type_id",
        "duplicate_pair",
    );
    assert!(!f.active(b.id));
}

/// Nghiệm thu P-M52: lô đủ 2.000 cặp, có giới hạn và kiểm vòng ở đích.
#[test]
fn full_batch() {
    let f = setup();
    let a = f.put("bảo hộ", 0, 1);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let mut insert = tx.prepare(
                "INSERT INTO
                 rel_relations(context_id,relation_id,type_id,source_id,source_kind,
                 target_id,target_kind,created_utc_ms)
                 VALUES(?1,?2,?3,?4,'wiki_profile',?5,'wiki_profile',3)",
            )?;
            for _ in 1..2000 {
                let target = Uuid::new_v4();
                let id = Uuid::new_v4();
                create_object(tx, target, "wiki_profile", Some(f.scope), 1)?;
                create_object(tx, id, "rel_relation", Some(f.scope), 3)?;
                insert.execute(params![
                    a.context.as_bytes(),
                    id.as_bytes(),
                    a.type_id.as_bytes(),
                    a.source.as_bytes(),
                    target.as_bytes()
                ])?;
            }
            Ok(())
        })
        .unwrap();
    let start = std::time::Instant::now();
    f.convert(&a, "sư phụ của").unwrap();
    let elapsed = start.elapsed();
    assert_eq!(
        preview_type_removal(&f.vault, f.ty("sư phụ của"))
            .unwrap()
            .len(),
        2000
    );
    let start = std::time::Instant::now();
    assert_eq!(f.restore(&a).unwrap(), 0);
    eprintln!(
        "2000 pairs: convert {elapsed:?}, restore {:?}",
        start.elapsed()
    );
    assert_eq!(
        preview_type_removal(&f.vault, a.type_id).unwrap().len(),
        2000
    );
}

// Nghiệm thu P-M52: bất biến 6, cạnh cũ bắt đầu muộn vẫn phải nêu cặp đang chuyển.
#[test]
fn names_incoming_conflict() {
    let f = setup();
    f.put("sư phụ của", 0, 1);
    let r = f.edge("bảo hộ", 2, 1, vec![]);
    f.add(&r).unwrap();
    let e = f.reject("input.invalid", || f.convert(&r, "sư phụ của"));
    assert!(e.detail.as_ref().unwrap().contains(&r.id.to_string()));
    assert_issue(e, "type_id", "max_count_exceeded");
}

// Nghiệm thu P-M52: bất biến 5–7, khôi phục biến thể và giữ ghi chú, khoảng.
#[test]
fn restores_variant_and_checks_cycles() {
    let f = setup();
    let mut a = f.edge("cha/mẹ của", 0, 1, vec![f.span(1, 2)]);
    a.variant = Some("nuôi".into());
    a.note = Some("Test".into());
    f.add(&a).unwrap();
    let b = f.edge("cha/mẹ của", 1, 0, vec![f.span(3, 4)]);
    f.add(&b).unwrap();
    f.convert(&a, "bảo hộ").unwrap();
    assert_eq!(f.read_edge(&a).variant, None);
    replace_spans(&f.vault, f.context, b.id, &[]).unwrap();
    assert_issue(
        f.reject("input.invalid", || f.restore(&a)),
        "target_id",
        "cycle",
    );
    replace_spans(&f.vault, f.context, b.id, &b.spans).unwrap();
    assert_eq!(f.restore(&a).unwrap(), 0);
    assert_eq!(f.read_edge(&a), a);
}

// Nghiệm thu P-M52: 20, cặp ngược trong lô trùng khi bỏ hướng.
#[test]
fn opposite_in_batch() {
    let f = setup();
    let a = f.put("bảo hộ", 0, 1);
    let b = f.put("bảo hộ", 1, 0);
    let e = f.reject("input.invalid", || f.convert(&a, "kết nghĩa"));
    assert_eq!(e.detail, Some(a.id.max(b.id).to_string()));
    assert_issue(e, "type_id", "duplicate_pair");
}

// Nghiệm thu P-M52: 21, gỡ một cặp để việc chuyển không bị kẹt.
#[test]
fn remove_conflicting_source() {
    let f = setup();
    let a = f.five();
    f.put("yêu", 0, 2);
    f.reject("input.invalid", || f.convert(&a[0], "yêu"));
    f.remove(&a[4], &[]).unwrap();
    f.convert(&a[0], "yêu").unwrap();
    assert_eq!(f.read_edge(&a[4]).type_id, f.ty("yêu"));
    assert_issue(
        f.reject("input.invalid", || f.undo(&a[4])),
        "type_id",
        "duplicate_pair",
    );
}

// Nghiệm thu P-M52: 22, hoàn tác cả lô sau khi sửa khoảng.
#[test]
fn mentor_cycle_after_edit() {
    let f = setup();
    let a = f.put("sư phụ của", 0, 1);
    let b = f.put("sư phụ của", 1, 2);
    let c = f.edge("sư phụ của", 2, 0, vec![f.span(5, 7)]);
    f.add(&c).unwrap();
    f.convert(&a, "bảo hộ").unwrap();
    replace_spans(&f.vault, f.context, c.id, &[f.span(1, 7)]).unwrap();
    let e = f.reject("input.invalid", || f.restore(&a));
    assert_eq!(e.detail, Some(a.id.max(b.id).max(c.id).to_string()));
    assert_issue(e, "target_id", "cycle");
    replace_spans(&f.vault, f.context, c.id, &c.spans).unwrap();
    assert_eq!(f.restore(&a).unwrap(), 0);
    for r in [a, b, c] {
        assert_eq!(f.read_edge(&r), r)
    }
}

// Nghiệm thu P-M52: 23, kiểm cả trường, UUID và toàn bộ kho trước/sau.
fn reject_direction(
    f: &Fixture,
    source: &Relation,
    mode: RemovalMode,
    field: &str,
    blocked: Option<Uuid>,
) {
    let error = f.reject("input.invalid", || f.drop_type(source.type_id, mode));
    assert_eq!(error.detail, blocked.map(|id| id.to_string()));
    assert_issue(error, field, "invalid");
}

#[test]
fn foreign_or_unneeded_direction() {
    let f = setup();
    let a = f.put("kết nghĩa", 0, 1);
    let b = f.put("bảo hộ", 1, 2);
    for (reversed, kept) in [(vec![], vec![b.id]), (vec![b.id], vec![])] {
        reject_direction(
            &f,
            &a,
            Convert {
                to: b.type_id,
                reversed,
                kept,
            },
            "kept",
            Some(a.id),
        );
    }
    for (r, to) in [(&a, f.ty("liên minh")), (&b, a.type_id)] {
        for (reversed, kept, field) in [
            (vec![r.id], vec![], "reversed"),
            (vec![], vec![r.id], "kept"),
        ] {
            reject_direction(&f, r, Convert { to, reversed, kept }, field, Some(r.id));
        }
    }
}

#[test]
fn foreign_only_direction_has_no_detail() {
    let f = setup();
    let a = f.put("kết nghĩa", 0, 1);
    let b = f.put("bảo hộ", 1, 2);
    for (reversed, kept, field) in [
        (vec![], vec![a.id, b.id], "kept"),
        (vec![b.id], vec![a.id], "reversed"),
        (vec![b.id], vec![a.id, b.id], "reversed"),
    ] {
        reject_direction(
            &f,
            &a,
            Convert {
                to: b.type_id,
                reversed,
                kept,
            },
            field,
            None,
        );
    }
}

fn two_missing_directions(same_time: bool) {
    let f = setup();
    let mut a = f.edge("kết nghĩa", 0, 1, vec![]);
    let mut c = f.edge("kết nghĩa", 1, 2, vec![]);
    // ID lớn được tạo trước để phân biệt hai tiêu chí sắp xếp.
    if a.id < c.id {
        std::mem::swap(&mut a.id, &mut c.id)
    }
    f.add(&a).unwrap();
    create_relation(&f.vault, &f.wiki, &c, if same_time { 3 } else { 4 }).unwrap();
    let b = f.put("bảo hộ", 2, 3);
    reject_direction(
        &f,
        &a,
        Convert {
            to: b.type_id,
            reversed: vec![b.id],
            kept: vec![],
        },
        "kept",
        Some(if same_time { c.id } else { a.id }),
    );
}

#[test]
fn foreign_direction_after_first_created_source() {
    two_missing_directions(false)
}

#[test]
fn foreign_direction_after_first_source_by_id_on_tie() {
    two_missing_directions(true)
}

// Nghiệm thu P-M52: 24, tập biên bỏ qua thứ tự, ID, ghi chú và phần tử lặp.
#[test]
fn directed_span_sets() {
    let f = setup();
    let a = f.put("bảo hộ", 0, 1);
    let b = f.edge("sư phụ của", 0, 1, vec![f.span(8, 10)]);
    f.add(&b).unwrap();
    f.convert(&a, "sư phụ của").unwrap();
    assert_eq!(f.read_edge(&b), b);
    f.restore(&a).unwrap();
    let mut note = f.span(8, 10);
    note.note = Some("Test".into());
    replace_spans(
        &f.vault,
        f.context,
        a.id,
        &[note, f.span(8, 10), f.span(1, 3)],
    )
    .unwrap();
    replace_spans(&f.vault, f.context, b.id, &[f.span(1, 3), f.span(8, 10)]).unwrap();
    assert_issue(
        f.reject("input.invalid", || f.convert(&a, "sư phụ của")),
        "type_id",
        "duplicate_pair",
    );
}

// Nghiệm thu P-M52: khôi phục lồng nhau, giữ vòng đời của cạnh gỡ riêng.
#[test]
fn nested_type_restore() {
    let f = setup();
    let a = f.put("thích", 0, 1);
    let b = f.put("thích", 1, 2);
    f.remove(&b, &[]).unwrap();
    f.convert(&a, "yêu").unwrap();
    let love = f.read_edge(&a);
    f.convert(&love, "sợ").unwrap();
    assert_eq!(f.restore(&love).unwrap(), 0);
    assert_eq!(f.read_edge(&b).type_id, love.type_id);
    assert_eq!(f.restore(&a).unwrap(), 0);
    assert_eq!(f.read_edge(&a), a);
    assert_eq!(f.read_edge(&b), b);
    assert!(!f.active(b.id));
}

// Nghiệm thu P-M52: lỗi tối đa trước lỗi trùng theo giờ tạo.
#[test]
fn earlier_limit_before_duplicate() {
    let f = setup();
    f.put("sư phụ của", 0, 1);
    f.put("sư phụ của", 2, 3);
    let a = f.put("bảo hộ", 2, 1);
    let b = f.edge("bảo hộ", 2, 3, vec![f.span(1, 3)]);
    create_relation(&f.vault, &f.wiki, &b, 4).unwrap();
    let e = f.reject("input.invalid", || f.convert(&a, "sư phụ của"));
    assert_eq!(e.detail, Some(a.id.to_string()));
    assert_issue(e, "type_id", "max_count_exceeded");
}

// Nghiệm thu P-M52: khôi phục cạnh có hướng trùng trước khi kiểm đồ thị.
#[test]
fn duplicate_on_restore() {
    let f = setup();
    let a = f.put("sư phụ của", 0, 1);
    f.remove(&a, &[]).unwrap();
    f.put("sư phụ của", 0, 1);
    assert_issue(
        f.reject("input.invalid", || f.undo(&a)),
        "type_id",
        "duplicate_pair",
    );
}
