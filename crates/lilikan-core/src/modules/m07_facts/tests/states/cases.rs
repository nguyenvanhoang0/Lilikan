//! Các ca tra và ghi theo P-M47.
use super::*;
use Phase::*;
use Status::{Conflict, Empty, Undetermined};

// Nghiệm thu P-M47: 1
#[test]
fn first_change() {
    check(|tx, f| {
        let x = f.facts(tx);
        let id = x.record_from(OpId::new(), A, f.c(1), 1).unwrap().fact_id;
        let state = x.state_at(f.c(3), During).unwrap();
        assert_eq!(
            state,
            StateAt {
                status: val(A),
                fact_ids: vec![id]
            }
        );
        assert_eq!(rows(tx).len(), 1);
        assert_eq!(
            tx.query_row("SELECT end_mode FROM moc_fact_states", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "ongoing"
        );
    })
}

// Nghiệm thu P-M47: 2
#[test]
fn split_scene() {
    check(|tx, f| {
        let x = f.facts(tx);
        let old = x.seed(A, f.c(1), Ongoing);
        x.record_from(OpId::new(), B, f.s(2), 2).unwrap();
        let got = [
            x.at(f.s(1)),
            x.at(f.s(2)),
            x.state_at(f.s(2), Before).unwrap().status,
            x.state_at(f.s(1), After).unwrap().status,
        ];
        assert_eq!(got, [val(A), val(B), val(A), val(B)]);
        assert_eq!(
            tx.query_row(
                "SELECT end_scene_id FROM moc_fact_states WHERE fact_id=?",
                [old.as_bytes()],
                |r| r.get::<_, [u8; 16]>(0)
            )
            .unwrap(),
            *f.scenes[1].as_bytes()
        );
    })
}

// Nghiệm thu P-M47: 3
#[test]
fn replace_same_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        let id = x.seed(A, f.c(1), f.s(2));
        x.seed(B, f.s(2), Ongoing);
        let v = r#""lái đò""#;
        let new = x.record_from(OpId::new(), v, f.c(1), 3).unwrap().fact_id;
        assert_eq!(x.at(f.s(1)), val(v));
        assert_eq!(new, id);
        assert_eq!(rows(tx).len(), 2);
    })
}

// Nghiệm thu P-M47: 4
#[test]
fn author_undecided() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), f.s(2));
        x.seed(B, f.s(2), Ongoing);
        let id = x
            .record_from(OpId::new(), "null", f.c(4), 3)
            .unwrap()
            .fact_id;
        let state = x.state_at(f.c(4), During).unwrap();
        let prior = x.at(f.c(3));
        assert_eq!(
            state,
            StateAt {
                status: Undetermined("author_undecided"),
                fact_ids: vec![id]
            }
        );
        assert_eq!(prior, val(B));
    })
}

// Nghiệm thu P-M47: 5
#[test]
fn conflicting_holders() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        x.attribute_code = "nguoi_giu";
        let v = r#""Bà ngoại""#;
        let mut ids = [
            x.record_span(OpId::new(), r#""Ông Sáu""#, f.c(3), f.c(5), 1)
                .unwrap()
                .fact_id,
            x.record_span(OpId::new(), v, f.s(2), Ongoing, 2)
                .unwrap()
                .fact_id,
        ];
        ids.sort();
        let state = x.state_at(f.c(4), During).unwrap();
        let sides = [x.at(f.s(2)), x.at(f.c(5))];
        assert_eq!(state.status, Conflict);
        assert_eq!(state.fact_ids, ids);
        assert_eq!(sides, [val(v), val(v)]);
    })
}

// Nghiệm thu P-M47: 6
#[test]
fn equivalent_json() {
    check(|tx, f| {
        let x = f.facts(tx);
        let v = r#"{"t":"text","v":"buôn ghe"}"#;
        let mut ids = vec![
            x.record_span(OpId::new(), v, f.c(1), Ongoing, 1)
                .unwrap()
                .fact_id,
            x.record_span(
                OpId::new(),
                r#"{"v":"buôn ghe", "t":"text"}"#,
                f.s(2),
                Ongoing,
                2,
            )
            .unwrap()
            .fact_id,
        ];
        ids.sort();
        assert_eq!(
            x.state_at(f.c(4), During).unwrap(),
            StateAt {
                status: val(v),
                fact_ids: ids
            }
        );
    })
}

// Nghiệm thu P-M47: 7
#[test]
fn unknown_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, Unknown, f.c(3));
        assert_eq!(
            [x.at(f.s(1)), x.at(f.c(3))],
            [Undetermined("uncertain_boundary"), Empty]
        );
    })
}

// Nghiệm thu P-M47: 8
#[test]
fn unknown_end() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.s(1), Unknown);
        assert_eq!(
            [x.at(f.s(1)), x.at(f.c(4))],
            [val(A), Undetermined("uncertain_boundary")]
        );
    })
}

// Nghiệm thu P-M47: 9
#[test]
fn missing_scene() {
    check(|tx, f| {
        f.facts(tx).seed(A, f.s(2), Ongoing);
        let before = rows(tx);
        let tasks = || {
            tx.query_row("SELECT count(*) FROM review_queue", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
        };
        let n = tasks();
        f.deleted = true;
        assert_eq!(f.facts(tx).at(f.c(3)), Undetermined("boundary_missing"));
        assert_eq!(rows(tx), before);
        assert_eq!(tasks(), n);
    })
}

// Nghiệm thu P-M47: 10
#[test]
fn reorder() {
    with_story(|vault, story, f| {
        let (before, prior) = run_write(vault, |tx| {
            let x = f.facts(tx);
            x.seed(A, f.c(1), f.s(2));
            x.seed(B, f.s(2), Ongoing);
            Ok((rows(tx), x.at(f.c(3))))
        });
        lib_chapter_move(
            vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: Some(f.context),
                chapter_id: f.chapters[2],
                volume_id: None,
                before_chapter_id: Some(f.chapters[1]),
            },
            2,
        )
        .unwrap();
        run_write(vault, |tx| {
            assert_eq!([prior, f.facts(tx).at(f.c(3))], [val(B), val(A)]);
            assert_eq!(rows(tx), before);
            Ok(())
        })
    })
}

// Nghiệm thu P-M47: 11
#[test]
fn merged() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        x.seed(A, f.c(1), Ongoing);
        x.profile_id = f.old;
        let prior = x.at(f.c(3));
        x.record_from(OpId::new(), B, f.c(4), 2).unwrap();
        assert_eq!(prior, val(A));
        assert_eq!(
            tx.query_row(
                "SELECT count(*) FROM moc_fact_states WHERE profile_id=?",
                [f.profile.as_bytes()],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            2
        )
    })
}

// Nghiệm thu P-M47: 12
#[test]
fn invalid() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        let c = f.c(3);
        let mut results = vec![
            x.record_span(OpId::new(), A, c, c, 1),
            x.record_span(OpId::new(), A, Anchor, c, 1),
            x.record_span(OpId::new(), "{", c, Ongoing, 1),
        ];
        x.attribute_code = "Nghề";
        results.push(x.record_span(OpId::new(), A, c, Ongoing, 1));
        for (result, (field, key)) in results.into_iter().zip([
            ("end", "end_not_after_start"),
            ("start", "mode_not_supported"),
            ("value", "invalid"),
            ("attribute_code", "invalid"),
        ]) {
            let e = result.unwrap_err();
            assert_eq!(e.code, "input.invalid");
            let fields = e.fields.unwrap();
            assert_eq!(fields[0].field, field);
            assert_eq!(fields[0].reason_key, key)
        }
        assert!(rows(tx).is_empty())
    })
}

// Nghiệm thu P-M47: 13
#[test]
fn disabled() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        x.profile_id = Uuid::new_v4();
        let missing = x.record_from(OpId::new(), A, f.c(1), 1);
        f.off = true;
        let tl = f.facts(tx).record_from(OpId::new(), A, f.c(1), 1);
        f.off = false;
        tx.execute(
            "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.time'",
            [],
        )
        .unwrap();
        let wiki = f.facts(tx).record_from(OpId::new(), A, f.c(1), 1);
        let read = f.facts(tx).state_at(f.c(1), During);
        assert_eq!(missing.unwrap_err().code, "notfound.object");
        for (e, key) in [
            (wiki.unwrap_err(), "wiki.time"),
            (read.unwrap_err(), "wiki.time"),
            (tl.unwrap_err(), "tl.lin"),
        ] {
            assert_eq!(e, AppError::new("module.off").with_detail(key))
        }
        assert!(rows(tx).is_empty())
    })
}

// Nghiệm thu P-M47: 14
#[test]
fn past_last() {
    check(|tx, f| {
        let x = f.facts(tx);
        let id = x.seed(A, f.c(1), Ongoing);
        x.seed(B, f.c(1), f.c(5));
        assert_eq!(
            x.state_at(f.c(5), After).unwrap(),
            StateAt {
                status: val(A),
                fact_ids: vec![id]
            }
        )
    })
}

// Nghiệm thu P-M47: chèn giữa hai mốc rồi xóa, không tự nối dài.
#[test]
fn insert_delete() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), f.c(4));
        x.seed(A, f.c(4), Ongoing);
        let id = x.record_from(OpId::new(), B, f.c(2), 1).unwrap().fact_id;
        let before = [x.at(f.s(1)), x.at(f.c(4))];
        x.remove_fact(id, 3).unwrap();
        assert_eq!(before, [val(B), val(A)]);
        assert_eq!(x.at(f.c(2)), Empty)
    })
}

// Nghiệm thu P-M47: xung đột ưu tiên hơn giá trị chưa quyết.
#[test]
fn precedence() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed("null", f.c(1), Ongoing);
        x.seed(A, f.c(2), Ongoing);
        x.seed(B, f.c(3), Ongoing);
        let state = x.state_at(f.c(3), During).unwrap();
        assert_eq!(state.status, Conflict);
        assert_eq!(state.fact_ids.len(), 3);
        assert_eq!(x.at(f.c(2)), Undetermined("author_undecided"))
    })
}

// Nghiệm thu P-M47: giữ căn cứ có cuối chưa chắc chắn.
#[test]
fn uncertain_split() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), Unknown);
        x.record_from(OpId::new(), B, f.c(3), 2).unwrap();
        assert_eq!(x.at(f.c(3)), Undetermined("uncertain_boundary"));
    })
}

// Nghiệm thu P-M47: không tự chọn giữa hai căn cứ cùng đầu.
#[test]
fn ambiguous_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(B, f.c(1), Ongoing);
        x.seed(A, f.c(2), Ongoing);
        x.seed(B, f.s(1), Ongoing);
        let before = rows(tx);
        assert_eq!(
            x.record_from(OpId::new(), A, f.s(1), 2).unwrap_err().code,
            "input.invalid"
        );
        assert_eq!(rows(tx), before)
    })
}

// Nghiệm thu P-M47 R1: biên cuối mất chỉ gây nghi ngờ bên trong dãy.
#[test]
fn removed_end_after_last() {
    check(|tx, f| {
        let x = f.facts(tx);
        let a = x
            .record_span(OpId::new(), A, f.c(1), f.s(2), 100)
            .unwrap()
            .fact_id;
        let b = x
            .record_span(OpId::new(), B, f.c(3), Ongoing, 1)
            .unwrap()
            .fact_id;
        f.deleted = true;
        let x = f.facts(tx);
        let mut ids = vec![a, b];
        ids.sort();
        for phase in [Before, During] {
            assert_eq!(
                x.state_at(f.c(5), phase).unwrap(),
                StateAt {
                    status: Undetermined("boundary_missing"),
                    fact_ids: ids.clone()
                }
            );
        }
        let after = x.state_at(f.c(5), After).unwrap();
        let c = x
            .record_span(OpId::new(), A, f.c(3), Unknown, 2)
            .unwrap()
            .fact_id;
        let uncertain = x.state_at(f.c(5), After).unwrap();
        assert_eq!(
            after,
            StateAt {
                status: val(B),
                fact_ids: vec![b]
            }
        );
        let mut ids = vec![b, c];
        ids.sort();
        assert_eq!(
            uncertain,
            StateAt {
                status: Undetermined("uncertain_boundary"),
                fact_ids: ids
            }
        );
    })
}

// Nghiệm thu P-M47: giữ ID và cuối của hàng trùng, cắt mọi hàng chắc chắn.
#[test]
fn replace_and_cut() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), Ongoing);
        x.seed(A, f.s(1), f.c(5));
        let id = x.seed(B, f.c(3), f.c(4));
        let c = r#""lái đò""#;
        assert_eq!(
            x.record_from(OpId::new(), c, f.c(3), 3).unwrap().fact_id,
            id
        );
        assert_eq!(
            x.state_at(f.c(3), During).unwrap(),
            StateAt {
                status: val(c),
                fact_ids: vec![id]
            }
        );
        assert_eq!(x.at(f.c(4)), Empty);
        assert_eq!(x.at(f.s(2)), val(A));
    })
}

// Nghiệm thu P-M47: không cắt các hàng chỉ có thể phủ mốc ghi.
#[test]
fn preserve_uncertain_ends() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), Unknown);
        x.seed(A, f.c(1), f.s(2));
        let before = rows(tx);
        let id = x.seed(B, f.c(3), Ongoing);
        f.deleted = true;
        let x = f.facts(tx);
        assert_eq!(
            x.record_from(OpId::new(), A, f.c(3), 2).unwrap().fact_id,
            id
        );
        x.remove_fact(id, 3).unwrap();
        assert_eq!(live_rows(tx), before)
    })
}

// Nghiệm thu P-M47: giá trị khác null theo schema chung.
#[test]
fn reject_invalid_shapes() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), Ongoing);
        let before = rows(tx);
        for v in [r#"{"a":1,"b":2}"#, "[]", r#"{"t":"number","v":"2"}"#] {
            assert_eq!(
                x.record_from(OpId::new(), v, f.c(3), 2).unwrap_err(),
                super::invalid("value", "invalid")
            );
            assert_eq!(
                x.record_span(OpId::new(), v, f.c(3), Ongoing, 2)
                    .unwrap_err(),
                super::invalid("value", "invalid")
            );
        }
        assert_eq!(rows(tx), before)
    })
}
