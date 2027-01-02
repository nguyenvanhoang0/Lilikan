//! P-G05 · Cha mẹ nuôi không chiếm chỗ của cha mẹ ruột, và hai loại mẫu thêm sau.
use super::*;
use crate::contracts::profile_merge::{ProfileMerge, ProfileMergeHook};

const CHILD: usize = 0;
const ADOPTIVE: Option<&str> = Some("nuôi");

impl Fixture {
    pub(super) fn person(&self) -> Uuid {
        let id = Uuid::new_v4();
        self.vault
            .write(DbFile::Workspace, |tx| {
                create_object(tx, id, "wiki_profile", Some(self.scope), 1)
            })
            .unwrap();
        id
    }
    fn parent_of(&self, parent: Uuid, child: Uuid, variant: Option<&str>) -> Relation {
        Relation {
            source: parent,
            target: child,
            variant: variant.map(Into::into),
            ..self.edge(PARENT, 0, 1, vec![])
        }
    }
    /// Thêm một cha hoặc mẹ mới cho người con ở CHILD.
    fn raise(&self, variant: Option<&str>) -> Relation {
        let r = self.parent_of(self.person(), self.wiki.0[CHILD], variant);
        self.add(&r).unwrap();
        r
    }
    fn too_many(&self, r: &Relation) {
        assert_issue(self.invalid(r), "type_id", "max_count_exceeded");
    }
    fn stored(&self, r: &Relation) -> Relation {
        get_relation(&self.vault, self.context, r.id).unwrap()
    }
    fn merge(&self, source: Uuid, destination: Uuid) -> usize {
        let op = ProfileMerge {
            op_id: OpId::new(),
            scope_id: self.scope,
            source,
            destination,
            now: 7,
        };
        self.vault
            .write(DbFile::Workspace, |tx| {
                RelationMerge(&self.wiki).merge(tx, &op)
            })
            .unwrap()
            .needs_review
            .len()
    }
}

// Nghiệm thu P-G05: 1
#[test]
fn adoptive_parents_leave_room_for_both_birth_parents() {
    let unknown = |f: &Fixture| Span {
        period: Period::Between {
            start: Bound::Unknown,
            end: Bound::Unknown,
        },
        ..f.span(1, 2)
    };
    for adoptive_first in [false, true] {
        let f = ready();
        let order = if adoptive_first {
            [ADOPTIVE, ADOPTIVE, None, Some("ruột")]
        } else {
            [None, Some("ruột"), ADOPTIVE, ADOPTIVE]
        };
        for variant in order {
            let mut r = f.parent_of(f.person(), f.wiki.0[CHILD], variant);
            if variant == ADOPTIVE {
                r.spans.push(unknown(&f));
            }
            f.add(&r).unwrap();
        }
        for variant in [None, Some("ruột"), Some("đỡ đầu")] {
            f.too_many(&f.parent_of(f.person(), f.wiki.0[CHILD], variant));
        }
    }
}

// Nghiệm thu P-G05: 2
#[test]
fn turning_an_adoptive_parent_into_a_third_birth_parent_writes_nothing() {
    let f = ready();
    let birth = f.raise(None);
    f.raise(None);
    let mut adoptive = f.raise(ADOPTIVE);
    for variant in [None, Some("ruột".into())] {
        adoptive.variant = variant;
        let e = f.reject("input.invalid", || edit_relation(&f.vault, &adoptive));
        assert_issue(e, "type_id", "max_count_exceeded");
    }
    set_archived(&f.vault, f.context, birth.id, OpId::new(), true, 4).unwrap();
    edit_relation(&f.vault, &adoptive).unwrap();
    assert_eq!(f.stored(&adoptive), adoptive);
}

// Nghiệm thu P-G05: 2, ca kề: chỉ tính cha mẹ ruột trùng thời gian, như lúc tạo.
#[test]
fn turning_into_a_birth_parent_respects_the_spans() {
    let f = ready();
    f.raise(None);
    let mut later = f.parent_of(f.person(), f.wiki.0[CHILD], None);
    later.spans.push(f.span(20, 30));
    f.add(&later).unwrap();
    let mut adoptive = f.parent_of(f.person(), f.wiki.0[CHILD], ADOPTIVE);
    adoptive.spans.push(f.span(1, 10));
    f.add(&adoptive).unwrap();
    adoptive.variant = None;
    edit_relation(&f.vault, &adoptive).unwrap();
}

// Nghiệm thu P-G05: 3. Hồi quy: xanh trên mã cũ.
#[test]
fn adopting_ones_own_adoptive_parent_is_a_cycle() {
    let f = ready();
    let r = f.raise(ADOPTIVE);
    for variant in [ADOPTIVE, None] {
        let back = f.parent_of(r.target, r.source, variant);
        assert_issue(f.invalid(&back), "target_id", "cycle");
    }
}

// Nghiệm thu P-G05: 5
#[test]
fn restoring_any_of_two_birth_and_one_adoptive_parent_succeeds() {
    let f = ready();
    for r in [f.raise(None), f.raise(None), f.raise(ADOPTIVE)] {
        set_archived(&f.vault, f.context, r.id, OpId::new(), true, 4).unwrap();
        set_archived(&f.vault, f.context, r.id, OpId::new(), false, 5).unwrap();
        assert_eq!(f.stored(&r), r);
    }
}

// Nghiệm thu P-G05: 5 và 5b
#[test]
fn merging_reviews_only_a_third_birth_parent_and_notes_stay_editable() {
    let f = ready();
    f.raise(None);
    f.raise(None);
    let twin = f.person();
    f.add(&f.parent_of(f.person(), twin, ADOPTIVE)).unwrap();
    assert_eq!(f.merge(twin, f.wiki.0[CHILD]), 0);

    let other = f.person();
    let mut extra = f.parent_of(f.person(), other, None);
    f.add(&extra).unwrap();
    assert_eq!(f.merge(other, f.wiki.0[CHILD]), 1);
    extra.target = f.wiki.0[CHILD];
    for variant in [None, Some("ruột".into()), ADOPTIVE.map(Into::into)] {
        extra.variant = variant;
        extra.note = Some("Test".into());
        edit_relation(&f.vault, &extra).unwrap();
        assert_eq!(f.stored(&extra), extra);
    }
}

// Nghiệm thu P-G05: 2, ca kề: vòng có sẵn sau khi gộp hồ sơ không chặn lượt đổi biến thể.
#[test]
fn an_existing_cycle_does_not_block_the_variant() {
    let f = ready();
    let (a, b, twin) = (f.person(), f.person(), f.person());
    let mut down = f.parent_of(a, b, ADOPTIVE);
    f.add(&down).unwrap();
    f.add(&f.parent_of(b, twin, None)).unwrap();
    assert!(f.merge(twin, a) > 0);
    down.variant = None;
    edit_relation(&f.vault, &down).unwrap();
}

// Nghiệm thu P-G05: 5c
#[test]
fn converting_keeps_only_a_known_variant() {
    for (variants, kept) in [(None, false), (Some(vec!["nuôi".to_owned()]), true)] {
        let f = ready();
        f.raise(None);
        f.raise(None);
        let mut custom = request(f.scope, Some(17));
        custom.name = "cha nuôi của".into();
        custom.directed = true;
        custom.variants = variants;
        custom.from_types.clear();
        custom.to_types.clear();
        let type_id = create_relation_type(&f.vault, custom, 3).unwrap();
        let r = Relation {
            type_id,
            ..f.parent_of(f.person(), f.wiki.0[CHILD], ADOPTIVE.filter(|_| kept))
        };
        f.add(&r).unwrap();
        let mode = || RemovalMode::Convert {
            to: f.ty(PARENT),
            reversed: vec![],
            kept: vec![],
        };
        let convert = || remove_type(&f.vault, &f.wiki, OpId::new(), type_id, mode(), 6);
        if kept {
            convert().unwrap();
            assert_eq!(f.stored(&r).variant.as_deref(), ADOPTIVE);
            f.too_many(&f.parent_of(f.person(), f.wiki.0[CHILD], None));
        } else {
            let e = f.reject("input.invalid", convert);
            assert_issue(e, "type_id", "max_count_exceeded");
        }
    }
}

fn flags(f: &Fixture) -> Vec<Vec<Value>> {
    rows(
        &f._dir.snapshot(),
        "SELECT builtin_code,name,family_no,from_types,to_types,directed,half_edge,acyclic,
         transitive,must_coexist,max_count,min_age_gap,inverse_name FROM rel_types
         WHERE builtin_code IN ('friend','sibling') ORDER BY builtin_code",
    )
}

// Nghiệm thu P-G05: 8
#[test]
fn friend_and_sibling_are_plain_undirected_types() {
    let f = ready();
    let text = |s: &str| Value::Text(s.into());
    let ends = || text(r#"["character","creature"]"#);
    let row = |code, name| {
        let mut row = vec![text(code), text(name), Value::Integer(17), ends(), ends()];
        row.extend([0; 5].map(Value::Integer));
        row.extend([Value::Null, Value::Null, Value::Null]);
        row
    };
    let expected = [row("friend", "bạn của"), row("sibling", "anh chị em của")];
    assert_eq!(flags(&f), expected);
    for name in ["bạn của", "anh chị em của"] {
        let first = f.edge(name, 0, 1, vec![]);
        f.add(&first).unwrap();
        // Chiều ngược lại là cùng một quan hệ. Không giới hạn số người.
        assert_eq!(f.add(&f.edge(name, 1, 0, vec![])).unwrap(), first.id);
        f.add(&f.edge(name, 0, 2, vec![])).unwrap();
        f.add(&f.edge(name, 3, 0, vec![])).unwrap();
    }
}

// Nghiệm thu P-G05: 9
#[test]
fn seeding_an_older_story_adds_the_two_types_unless_the_name_is_taken() {
    // Chèn thẳng, vì `create_relation_type` tự gieo loại mẫu trước khi ghi.
    let custom = |tx: &Transaction, f: &Fixture, name: &str| {
        let id = Uuid::new_v4();
        create_object(tx, id, "rel_type", Some(f.scope), 1)?;
        tx.execute(
            "INSERT INTO rel_types(type_id,scope_id,family_no,name,from_types,
             to_types,created_utc_ms) VALUES(?1,?2,17,?3,'[]','[]',1)",
            params![id.as_bytes(), f.scope.as_bytes(), name],
        )?;
        Ok(())
    };
    // Truyện gieo trước P-G05: có đủ loại mẫu cũ, chưa có hai loại mới.
    let older = |name: Option<&str>| {
        let f = ready();
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "DELETE FROM rel_types WHERE builtin_code IN ('friend','sibling')",
                    [],
                )?;
                if let Some(name) = name {
                    custom(tx, &f, name)?;
                }
                Ok(())
            })
            .unwrap();
        f
    };
    let count = |f: &Fixture| rows(&f._dir.snapshot(), "SELECT 1 FROM rel_types").len();
    for (name, added) in [
        (None, 2),
        (Some("Bạn của"), 1),
        (Some("anh chi em cua"), 1),
        (Some("bạn thân của"), 2),
    ] {
        let f = older(name);
        let before = count(&f);
        f.seed();
        assert_eq!(count(&f), before + added, "{name:?}");
        f.seed();
        assert_eq!(count(&f), before + added, "{name:?}");
    }
    // Loại cũ vẫn so đúng tên: «Yếu» của tác giả không chặn «yêu».
    // Loại đó phải có trước lượt gieo đầu, sau thì «yêu» đã gieo rồi.
    let f = Fixture::new();
    f.vault
        .write(DbFile::Workspace, |tx| custom(tx, &f, "Yếu"))
        .unwrap();
    f.seed();
    let love = "SELECT 1 FROM rel_types WHERE builtin_code='love'";
    assert_eq!(rows(&f._dir.snapshot(), love).len(), 1);
}

// Nghiệm thu P-U06 ca 8: «adoptive» của Truyện tiếng Anh được nhận ra như «nuôi», trong cùng một kho.
#[test]
fn the_english_variant_is_adoptive_too() {
    let f = ready();
    for variant in [Some("adoptive"), ADOPTIVE, None, Some("biological")] {
        f.raise(variant);
    }
    let third = f.parent_of(f.person(), f.wiki.0[CHILD], None);
    f.too_many(&third);
}
