//! Bảng 23 ca P-M67.
use super::*;
// Nghiệm thu P-M67: 1.
#[test]
fn pot_steps() {
    let c = Case::new();
    c.story();
    let b = c.table();
    assert_eq!(b.steps.len(), 6);
    for i in 0..6 {
        for who in [
            person(c.lan),
            person(c.dung),
            person(c.minh),
            person(c.worker),
            Reader,
        ] {
            assert_eq!(b.at(i, who).verdict, Known)
        }
        let old = b.at(i, person(c.old));
        assert_eq!(old.verdict, if i == 0 { Unaware } else { Wrong });
        if i > 0 {
            assert_eq!(old.held, answer(c.d));
            assert_eq!(old.shown, answer(if i == 5 { c.m } else { c.d }));
        }
        assert_eq!(
            b.at(i, person(c.mom)).verdict,
            if i < 3 { Unaware } else { Partial }
        );
    }
    let mut expected = vec![c.dung, c.worker, c.lan, c.minh];
    expected.sort();
    expected.extend([c.old, c.mom]);
    assert_eq!(
        b.people,
        expected
            .into_iter()
            .map(person)
            .chain([Reader])
            .collect::<Vec<_>>()
    );
    assert_eq!(
        b.steps
            .iter()
            .flat_map(|step| &step.statements)
            .map(|s| (s.speaker, s.kind))
            .collect::<Vec<_>>(),
        [
            (c.worker, Lie),
            (c.lan.min(c.minh), Honest),
            (c.lan.max(c.minh), Honest),
            (c.dung, Honest),
            (c.minh, Lie)
        ]
        .map(|(id, k)| (person(id), k))
    );
}
// Nghiệm thu P-M67: 2.
#[test]
fn new_truth() {
    let c = Case::new();
    c.story();
    c.mark(c.t, false);
    c.mark(c.m, true);
    let b = c.table();
    assert_eq!(
        b.steps[0]
            .cells
            .iter()
            .filter(|x| x.verdict == Known)
            .count(),
        5
    );
    assert_eq!(b.label(4).kind, Honest);
    assert_eq!(b.last(c.old).verdict, Wrong);
    assert_eq!(b.last(c.mom).verdict, Partial);
}
// Nghiệm thu P-M67: 3.
#[test]
fn no_truth() {
    let c = Case::new();
    c.story();
    c.mark(c.t, false);
    let b = c.table();
    assert_eq!(b.label(1).kind, Unclassified);
    assert_eq!(b.last(c.worker).verdict, Undetermined);
    assert_eq!(b.last(c.old).held, answer(c.d));
    assert_eq!(b.last(c.old).verdict, Undetermined);
}
// Nghiệm thu P-M67: 4.
#[test]
fn evidence_resets_shown() {
    let c = Case::new();
    c.story();
    c.add(c.s.evidence(person(c.old)));
    let x = c.table().last(c.old);
    assert_eq!((x.verdict, x.shown), (Known, Held::Truth));
}
// Nghiệm thu P-M67: 5.
#[test]
fn hidden_speech() {
    let c = Case::new();
    let id = c.story();
    c.s.hide(c.p, id, true).unwrap();
    let b = c.table();
    assert_eq!(b.steps.len(), 5);
    assert_eq!(b.at(1, person(c.old)).verdict, Unknown);
    assert_eq!(b.label(3).kind, Lie);
}
// Nghiệm thu P-M67: 6.
#[test]
fn lucky_guess() {
    let c = Case::new();
    c.tell(c.lan, c.mom, answer(c.t));
    let b = c.table();
    assert_eq!(b.label(0).kind, GuessRight);
    assert_eq!(b.last(c.lan).basis, Some(Basis::SelfReported));
    assert_eq!(b.last(c.mom).verdict, RightForWrongReason);
}
// Nghiệm thu P-M67: 7.
#[test]
fn mistaken() {
    let c = Case::new();
    c.mark(c.t, false);
    c.mark(c.d, true);
    c.tell(c.lan, c.worker, answer(c.m));
    c.tell(c.worker, c.old, answer(c.m));
    assert_eq!(c.table().label(1).kind, Mistaken);
}
// Nghiệm thu P-M67: 8.
#[test]
fn lucky_lie() {
    let c = Case::new();
    c.mark(c.t, false);
    c.mark(c.m, true);
    c.tell(c.lan, c.worker, answer(c.d));
    c.tell(c.worker, c.old, answer(c.m));
    let b = c.table();
    assert_eq!(b.label(1).kind, LuckyLie);
    assert_eq!(b.last(c.old).verdict, RightForWrongReason);
}
// Nghiệm thu P-M67: 9.
#[test]
fn reader_can_change() {
    let c = Case::new();
    c.hard();
    let b = c.table();
    assert_eq!(b.last(c.lan).verdict, HardWrong);
    assert_eq!(b.at(1, Reader).held, answer(c.t));
}
// Nghiệm thu P-M67: 10.
#[test]
fn evidence_breaks_hard() {
    let c = Case::new();
    c.hard();
    c.add(c.s.evidence(person(c.lan)));
    let x = c.table().last(c.lan);
    assert_eq!((x.verdict, x.level), (Known, Some(Level::Know)));
}
// Nghiệm thu P-M67: 11.
#[test]
fn explicit_doubt() {
    let c = Case::new();
    c.add(TurnContent {
        kind: Propaganda,
        to: vec![hears(c.lan, Reaction::Doubt)],
        ..c.speech(c.worker, c.lan, answer(c.d))
    });
    assert_eq!(c.table().last(c.lan).verdict, Doubt(Some(false)));
}
// Nghiệm thu P-M67: 12.
#[test]
fn half_truth() {
    let c = Case::new();
    c.add(c.s.witness(person(c.worker)));
    let q = c.ball();
    let b = c.table();
    assert_eq!(b.steps.last().unwrap().turn_id, None);
    let x = b.last(c.old);
    assert_eq!((x.verdict, x.basis), (Wrong, Some(Basis::HeardLie)));
    let s = c.read(q).label(1);
    assert_eq!((s.kind, s.implied), (Honest, Some(Implied::Deceptive)));
}
// Nghiệm thu P-M67: 13.
#[test]
fn innocent() {
    let c = Case::new();
    let q = c.ball();
    assert_eq!(c.read(q).label(1).implied, Some(Implied::Unintentional));
}
// Nghiệm thu P-M67: 14, kỳ vọng đổi theo P-G54 ca 3: Lan chưa biết Minh cũng là đáp án.
#[test]
fn multiple_finals() {
    let c = Case::new();
    c.mark(c.t, false);
    c.mark(c.d, true);
    c.mark(c.m, true);
    c.tell(c.worker, c.lan, answer(c.d));
    c.tell(c.lan, c.old, negative(c.m));
    assert_eq!(c.table().label(1).kind, Mistaken);
}
// Nghiệm thu P-M67: 15.
#[test]
fn roles() {
    let c = Case::new();
    for role in ["asker", "knower"] {
        add_participant(&c.s.vault, &c.s, c.s.context, c.p, c.lan, role).unwrap();
    }
    assert_eq!(c.table().people, [person(c.lan), Reader]);
    c.add(c.s.witness(Reader));
    let x = c.table().last(c.lan);
    assert_eq!((x.verdict, x.level, x.basis), (Unknown, None, None));
}
// Nghiệm thu P-M67: 16.
#[test]
fn reveal() {
    let c = Case::new();
    c.hard();
    c.add(TurnContent {
        kind: Reveal,
        to: vec![
            hears(c.lan, Reaction::Believe),
            hears(c.old, Reaction::Doubt),
        ],
        ..c.speech(c.worker, c.old, answer(c.t))
    });
    let b = c.table();
    assert_eq!(b.last(c.lan).verdict, HardWrong);
    let x = b.last(c.old);
    assert_eq!(
        (x.verdict, x.basis),
        (Doubt(Some(true)), Some(Basis::Witness))
    );
    assert!(b.steps[2].statements.is_empty());
}
// Nghiệm thu P-M67: 17.
#[test]
fn cycle() {
    let c = Case::new();
    let q = c.ball();
    c.imply(q, c.p, c.s.answer(q, "Không"));
    let a = c.table();
    let b = c.read(q);
    assert_eq!(a.last(c.old).held, answer(c.d));
    assert_eq!(b.last(c.old).held, answer(c.s.answer(q, "Không")));
}
// Nghiệm thu P-M67: 18.
#[test]
fn order() {
    let c = Case::new();
    let a = c.add(TurnContent {
        ..c.speech(c.worker, c.lan, answer(c.d))
            .in_scene(Some(c.s.s20_3))
    });
    let b = c.add(TurnContent {
        ..c.speech(c.worker, c.lan, answer(c.m))
            .in_scene(Some(c.s.s20_1))
    });
    for off in [true, false] {
        *c.s.timeline_off.borrow_mut() = off;
        let t = c.table();
        assert_eq!(c.s.ids(c.p), if off { [a, b] } else { [b, a] });
        assert_eq!(
            t.steps
                .iter()
                .map(|s| s.turn_id.unwrap())
                .collect::<Vec<_>>(),
            c.s.ids(c.p)
        );
        assert_eq!(t.last(c.lan).held, answer(if off { c.m } else { c.d }));
    }
}
// Nghiệm thu P-M67: 19.
#[test]
fn renamed() {
    let c = Case::new();
    c.story();
    let before = c.table();
    revise_answer(&c.s.vault, c.s.context, c.p, c.d, "Dũng con", 99).unwrap();
    let after = c.table();
    assert_eq!(after.label(1).kind, Lie);
    assert_eq!(after, before);
}
// Nghiệm thu P-M67: 20, hồi quy, xanh trên mã cũ.
#[test]
fn missing() {
    let c = Case::new();
    assert_eq!(
        c.s.vault
            .write(DbFile::Workspace, |tx| answer_table(
                tx,
                &c.s,
                c.s.context,
                Uuid::nil()
            ))
            .unwrap_err()
            .code,
        "notfound.object"
    );
}
// Nghiệm thu P-M67: 21.
#[test]
fn partial_guess() {
    let c = Case::new();
    c.story();
    c.tell(c.mom, c.old, answer(c.m));
    c.tell(c.mom, c.old, answer(c.d));
    let b = c.table();
    assert_eq!(b.label(6).kind, GuessWrong);
    assert_eq!(b.at(6, person(c.mom)).held, negative(c.d));
    assert_eq!(b.label(7).kind, Lie);
}
// Nghiệm thu P-M67: 22.
#[test]
fn different_negatives() {
    let c = Case::new();
    c.story();
    c.tell(c.mom, c.old, negative(c.m));
    let b = c.table();
    assert_eq!(b.label(6).kind, GuessRight);
    assert_eq!(b.last(c.mom).held, negative(c.d));
}
// Nghiệm thu P-M67: 23.
#[test]
fn doubt_is_insufficient() {
    let c = Case::new();
    c.add(TurnContent {
        to: vec![hears(c.worker, Reaction::Doubt)],
        ..c.speech(c.lan, c.worker, answer(c.t))
            .in_scene(Some(c.s.s20_1))
    });
    let q = c.ball();
    let b = c.read(q);
    assert_eq!(b.label(1).implied, Some(Implied::Unintentional));
}
