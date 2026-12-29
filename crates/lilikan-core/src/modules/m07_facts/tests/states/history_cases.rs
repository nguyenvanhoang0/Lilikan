//! Lịch sử trên cùng kho và cùng nguồn thứ tự với ca tra từng mốc.
use super::*;

fn read(tx: &Transaction, f: &Fixture) -> Vec<HistoryItem> {
    history(tx, f, f, f.context, f.profile, None, false).unwrap()
}
// Ép thứ tự ID ngược với thứ tự biên cần kiểm.
fn replace_id(tx: &Transaction, old: Uuid, new: Uuid) -> Uuid {
    tx.execute(
        "UPDATE moc_fact_states SET fact_id=? WHERE fact_id=?",
        params![new.as_bytes(), old.as_bytes()],
    )
    .unwrap();
    new
}
fn ids(items: &[HistoryItem]) -> Vec<Uuid> {
    items.iter().map(|x| x.fact_id).collect()
}

// Nghiệm thu P-M58: 1
#[test]
fn move_reorders_without_rewriting() {
    with_story(|vault, story, f| {
        let (before, a, b, c) = run_write(vault, |tx| {
            let x = f.facts(tx);
            let a = x.seed(A, f.c(1), f.s(2));
            let b = x.seed(B, f.s(2), f.c(4));
            let c = x.seed("null", f.c(4), Ongoing);
            Ok((rows(tx), a, b, c))
        });
        let prior = run_write(vault, |tx| Ok(read(tx, f)));
        lib_chapter_move(
            vault,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: Some(f.context),
                chapter_id: f.chapters[3],
                volume_id: None,
                before_chapter_id: Some(f.chapters[1]),
            },
            2,
        )
        .unwrap();
        run_write(vault, |tx| {
            let now = read(tx, f);
            assert_eq!(rows(tx), before);
            assert_eq!(ids(&prior), [a, b, c]);
            assert_eq!(ids(&now), [a, c, b]);
            assert_eq!((now[2].start_index, now[2].end_index), (Some(4), Some(2)));
            assert!(now[1].value.is_null());
            assert!(now.iter().all(|x| !x.conflicting));
            Ok(())
        })
    })
}

// Nghiệm thu P-M58: 2
#[test]
fn groups_and_filters() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        let b = x.seed(A, f.c(3), Ongoing);
        let a = x.seed(A, f.c(1), f.c(3));
        x.attribute_code = "a";
        let d = x.seed(B, f.c(3), Ongoing);
        let c = x.seed(B, f.c(1), f.c(3));
        let all = read(tx, f);
        assert_eq!(ids(&all), [c, d, a, b]);
        assert!(all.iter().all(|i| !i.conflicting));
        assert_eq!(
            history(tx, f, f, f.context, f.profile, Some("nghe"), false).unwrap(),
            all[2..]
        );
    })
}

// Nghiệm thu P-M58: 3
#[test]
fn unknown_first_then_id() {
    check(|tx, f| {
        let x = f.facts(tx);
        let mut same = [x.seed(A, f.c(1), Ongoing), x.seed(A, f.c(1), Ongoing)];
        same.sort();
        let u = x.seed(A, Unknown, f.c(3));
        let u = replace_id(tx, u, Uuid::max());
        let items = read(tx, f);
        assert_eq!(ids(&items), [u, same[0], same[1]]);
        assert_eq!(items[0].end_index, Some(4));
    })
}

// Nghiệm thu P-M58: 4
#[test]
fn missing_scene_last() {
    check(|tx, f| {
        let b = f.facts(tx).seed(B, f.s(2), Ongoing);
        let b = replace_id(tx, b, Uuid::nil());
        let a = f.facts(tx).seed(A, f.c(3), Ongoing);
        f.deleted = true;
        let items = read(tx, f);
        assert_eq!(ids(&items), [a, b]);
        assert_eq!((items[1].start, items[1].start_index), (f.s(2), None));
        assert_eq!(items[0].start_index, Some(3));
        assert!(items.iter().all(|i| !i.conflicting));
    })
}

// Nghiệm thu P-M58: 5
#[test]
fn only_certain_non_null_participants() {
    check(|tx, f| {
        let x = f.facts(tx);
        let a = x.seed(r#""Ông Sáu""#, f.c(3), f.c(5));
        let b = x.seed(r#""Bà ngoại""#, f.s(2), Ongoing);
        x.seed(A, Unknown, Ongoing);
        x.seed("null", f.c(1), Ongoing);
        assert_eq!(x.at(f.c(3)), Status::Conflict);
        let items = read(tx, f);
        assert_eq!(items.len(), 4);
        for i in items {
            assert_eq!(i.conflicting, [a, b].contains(&i.fact_id));
        }
    })
}

// Nghiệm thu P-C33 dòng 20 (P-M58 ca 5): ghi trùng cùng một giá trị không phải là trái nhau,
// như `state_at` vẫn trả giá trị đó.
#[test]
fn equal_values_do_not_conflict() {
    check(|tx, f| {
        let x = f.facts(tx);
        let a = x.seed(A, f.c(1), Ongoing);
        let b = x.seed(A, f.c(3), Ongoing);
        assert_eq!(x.at(f.c(3)), val(A));
        let items = read(tx, f);
        assert_eq!(ids(&items), [a, b]);
        assert!(items.iter().all(|i| !i.conflicting));
    })
}

// Nghiệm thu P-C33 dòng 20 (P-M58 ca 4): mất cảnh ở cuối thì không biết phủ tới đâu.
// Dòng vẫn đứng theo đầu còn đọc được, giữ biên gốc và không bị coi là phủ chắc chắn.
#[test]
fn missing_end_scene_keeps_the_row_in_place() {
    check(|tx, f| {
        let x = f.facts(tx);
        let a = x.seed(A, f.c(1), f.s(2));
        let b = x.seed(B, f.s(1), Ongoing);
        f.deleted = true;
        let items = read(tx, f);
        assert_eq!(ids(&items), [a, b]);
        assert_eq!(items[0].end, f.s(2));
        assert_eq!((items[0].start_index, items[0].end_index), (Some(1), None));
        assert!(items.iter().all(|i| !i.conflicting));
    })
}

// Nghiệm thu P-M58: 6 (hồi quy, xanh trên mã cũ qua view và load)
#[test]
fn resolves_before_loading() {
    check(|tx, f| {
        let mut x = f.facts(tx);
        let a = x.seed(A, f.c(1), Ongoing);
        x.profile_id = f.old;
        x.seed(B, f.c(1), Ongoing);
        assert_eq!(
            ids(&history(tx, f, f, f.context, f.old, None, false).unwrap()),
            [a]
        );
    })
}

// Nghiệm thu P-M58: 7 (hồi quy, xanh trên mã cũ)
#[test]
fn archived_profile() {
    check(|tx, f| {
        let a = f.facts(tx).seed(A, f.c(1), Ongoing);
        let op = OpId::new().to_bytes();
        tx.execute("INSERT INTO archive_ops (op_id,op_kind,root_object_id,requested_utc_ms) VALUES (?,'archive',?,1)",params![op,f.profile.as_bytes()]).unwrap();
        tx.execute(
            "UPDATE objects SET lifecycle='archived',archive_op_id=? WHERE object_id=?",
            params![op, f.profile.as_bytes()],
        )
        .unwrap();
        f.archived = true;
        assert_eq!(ids(&read(tx, f)), [a]);
    })
}

// Nghiệm thu P-M58: 8 (hồi quy, xanh trên mã cũ)
#[test]
fn empty_vs_missing() {
    check(|tx, f| {
        assert!(read(tx, f).is_empty());
        assert_eq!(
            history(tx, f, f, f.context, Uuid::new_v4(), None, false)
                .unwrap_err()
                .code,
            "notfound.object"
        );
    })
}

// Nghiệm thu P-M58: 9 (hồi quy, xanh trên mã cũ)
#[test]
fn disabled() {
    check(|tx, f| {
        f.off = true;
        let e = history(tx, f, f, f.context, f.profile, None, false).unwrap_err();
        assert_eq!(e, AppError::new("module.off").with_detail("tl.lin"));
        f.off = false;
        tx.execute(
            "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.time'",
            [],
        )
        .unwrap();
        assert_eq!(
            history(tx, f, f, f.context, f.profile, None, false).unwrap_err(),
            AppError::new("module.off").with_detail("wiki.time")
        );
    })
}

// Nghiệm thu P-M58: 10 (hồi quy, xanh trên mã cũ)
#[test]
fn unknown_start_is_uncertain() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(3), f.c(5));
        x.seed(B, Unknown, Ongoing);
        let items = read(tx, f);
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|i| !i.conflicting));
        assert_eq!(
            items.iter().find(|i| i.start == f.c(3)).unwrap().end_index,
            Some(6)
        );
    })
}

// Nghiệm thu P-M58: 11
#[test]
fn unknown_end_certain_only_at_start() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(3), f.c(5));
        x.seed(B, f.c(4), Unknown);
        let c = x.seed(A, f.c(5), Ongoing);
        let items = read(tx, f);
        assert_eq!(items.len(), 3);
        for i in items {
            assert_eq!(i.conflicting, i.fact_id != c);
        }
    })
}

// Nghiệm thu P-M58: 12 (hồi quy, xanh trên mã cũ)
#[test]
fn invalid_attribute() {
    check(|tx, f| {
        for code in ["", "A"] {
            assert_eq!(
                history(tx, f, f, f.context, f.profile, Some(code), false)
                    .unwrap_err()
                    .code,
                "input.invalid"
            );
        }
    })
}

// Nghiệm thu P-M58: 500 bản ghi trên 3.000 đơn vị kể, gồm cả thời gian đọc.
#[test]
fn supported_size() {
    check(|tx, f| {
        f.extra = 3000 - 6;
        let x = f.facts(tx);
        for i in 0..500 {
            x.seed(if i % 2 == 0 { A } else { B }, f.c(5), Ongoing);
        }
        let started = std::time::Instant::now();
        let items = read(tx, f);
        eprintln!("500/3000: {:?}", started.elapsed());
        assert_eq!(items.len(), 500);
        assert!(items.iter().all(|i| i.conflicting));
    })
}
