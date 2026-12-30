//! Ca kề bên và phép đo số câu SQL của P-M67.
use super::*;
// Nghiệm thu P-M67: số câu SQL độc lập số lượt và số đích.
#[test]
fn bounded_queries() {
    use rusqlite::trace::TraceEventCodes;
    thread_local! {static COUNT:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
    let mut counts = vec![];
    for targets in [1, 20] {
        let c = Case::new();
        let measure = |size| {
            c.s.vault
                .write(DbFile::Workspace, |tx| {
                    COUNT.set(0);
                    tx.trace_v2(
                        TraceEventCodes::SQLITE_TRACE_STMT,
                        Some(|_| COUNT.set(COUNT.get() + 1)),
                    );
                    let b = answer_table(tx, &c.s, c.s.context, c.p)?;
                    tx.trace_v2(TraceEventCodes::empty(), None);
                    assert_eq!(b.steps.len(), size);
                    Ok(COUNT.get())
                })
                .unwrap()
        };
        let ids: Vec<_> = (0..targets)
            .map(|i| {
                let p =
                    c.s.proposition(&format!("Target {targets} {i}"), None, &["A", "B"]);
                (p, c.s.answer(p, "A"))
            })
            .collect();
        for i in 0..200 {
            let (p, a) = ids[i % targets];
            c.add(TurnContent {
                implication: Some(Implication {
                    proposition_id: p,
                    answer_id: a,
                }),
                ..c.speech(c.worker, c.lan, answer(c.d))
            });
            if i == 0 && targets == 1 {
                counts.push(measure(1));
            }
        }
        counts.push(measure(200));
    }
    eprintln!("statement counts: {counts:?}");
    assert_eq!(counts, [counts[0]; 3]);
}
// Nghiệm thu P-M67: bảng 9, ba ô chưa chốt sự thật và đoán sai.
#[test]
fn unset_truth() {
    let c = Case::new();
    c.tell(c.lan, c.old, answer(c.d));
    c.tell(c.lan, c.old, answer(c.d));
    c.tell(c.lan, c.old, answer(c.m));
    let a = c.table();
    c.mark(c.t, false);
    let b = c.table();
    assert_eq!(a.label(0).kind, GuessWrong);
    assert_eq!([0, 1, 2].map(|i| b.label(i).kind), [Unfounded, Honest, Lie]);
}
// Nghiệm thu P-M67: lật vỏ phá tin cứng, giả vờ không thêm người nhận.
#[test]
fn unmask_and_pretend() {
    let c = Case::new();
    c.hard();
    c.add(TurnContent {
        kind: Unmask,
        from: vec![],
        to: vec![silent(person(c.lan))],
        ..c.speech(c.worker, c.lan, answer(c.t))
    });
    c.add(TurnContent {
        kind: Pretend,
        to: vec![silent(person(c.old))],
        ..c.speech(c.lan, c.old, answer(c.m))
    });
    let b = c.table();
    assert!(!b.people.contains(&person(c.old)));
    let x = b.last(c.lan);
    assert_eq!(
        (x.level, x.held, x.shown),
        (Some(Level::Know), answer(c.t), answer(c.m))
    );
}
// Nghiệm thu P-M67: bỏ lượt mất cảnh dù chưa ẩn, kể cả ngụ ý.
#[test]
fn moved_and_archived() {
    let c = Case::new();
    let id = c.add(c.s.witness(person(c.worker)));
    let q = c.ball();
    c.s.vault.write(DbFile::Workspace,|tx|{
 tx.execute("UPDATE prop_turns SET orphan_code='scene_moved' WHERE turn_id=?1 OR implied_proposition_id=?2",params![id.as_bytes(),c.p.as_bytes()])?;
 Ok(())}).unwrap();
    let b = c.table();
    assert!(b.steps.is_empty());
    c.s.set_archived(q, true);
    assert_eq!(c.read(q).at(0, person(c.worker)).verdict, Known);
}
// Nghiệm thu P-M67: mệnh đề nguồn lưu trữ, thứ tự gốc trước ngụ ý cùng cảnh.
#[test]
fn same_place() {
    let c = Case::new();
    let q = c.ball();
    c.add(TurnContent {
        sort: Some(99),
        ..c.speech(c.worker, c.old, answer(c.t))
            .in_scene(Some(c.s.s20_3))
    });
    let b = c.table();
    c.s.set_archived(q, true);
    let a = c.table();
    assert_eq!(b.steps.len(), 2);
    assert_eq!(b.at(0, person(c.old)).held, answer(c.t));
    assert_eq!(b.last(c.old).held, answer(c.d));
    assert_eq!(a.steps.len(), 1);
}
// Nghiệm thu P-M67: người nói cũng là người nhận.
#[test]
fn both_roles() {
    let c = Case::new();
    c.tell(c.worker, c.worker, answer(c.t));
    let b = c.table();
    assert_eq!(b.label(0).kind, GuessRight);
    assert_eq!(b.last(c.worker).basis, Some(Basis::SelfReported));
}
