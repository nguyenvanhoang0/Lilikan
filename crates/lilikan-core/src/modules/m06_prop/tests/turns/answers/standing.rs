//! Nghiệm thu P-K10: lọc danh sách mệnh đề theo người biết đúng, tin sai.
use super::*;
use Standing::{Correct, Partial as Partly, Wrong as Mistook};

fn stands(who: TurnSubject, standing: Standing) -> Filter {
    Filter {
        standing: Some((who, standing)),
        ..Filter::default()
    }
}
fn open(filter: Filter) -> Filter {
    Filter {
        closed: Some(false),
        ..filter
    }
}

/// Mệnh đề phụ, đáp án cuối là Dũng, đáp án kia là Minh.
struct Side {
    id: Uuid,
    right: Uuid,
    wrong: Uuid,
}

impl Case {
    fn side(&self, question: &str) -> Side {
        let id = self.s.proposition(question, None, &["Dũng", "Minh"]);
        let [right, wrong] = ["Dũng", "Minh"].map(|text| self.s.answer(id, text));
        set_final(&self.s.vault, self.s.context, id, right, true).unwrap();
        Side { id, right, wrong }
    }
    /// Một người nói với một người nghe ở 20.3.
    fn line(&self, p: &Side, from: Uuid, to: Uuid, said: Held, reaction: Reaction) {
        let Held::Answer(said) = said else {
            unreachable!()
        };
        let r = TurnContent {
            answer: Some(said),
            to: vec![hears(to, reaction)],
            ..self.s.say(p.id, from, to)
        };
        self.s.create(p.id, &r).unwrap();
    }
    fn found(&self, filter: Filter) -> Vec<Uuid> {
        self.s
            .list(filter)
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect()
    }
    /// Có khớp «biết đúng», có khớp «tin sai».
    fn sides(&self, p: Uuid, who: TurnSubject) -> (bool, bool) {
        let has = |standing| self.found(stands(who, standing)).contains(&p);
        (has(Correct), has(Mistook))
    }
    /// Đọc bảng của từng mệnh đề rồi lọc tay theo nhãn của ô cuối.
    fn by_hand(&self, who: TurnSubject, standing: Standing) -> Vec<Uuid> {
        self.found(open(Filter::default()))
            .into_iter()
            .filter(|&p| {
                let table = self.read(p);
                let Some(column) = table.people.iter().position(|&x| x == who) else {
                    return false;
                };
                let Some(last) = table.steps.last() else {
                    return false;
                };
                let verdict = last.cells[column].verdict;
                match standing {
                    Correct => matches!(verdict, Known | RightForWrongReason),
                    Partly => matches!(verdict, Partial | Doubt(Some(true))),
                    Mistook => matches!(verdict, Wrong | HardWrong | Doubt(Some(false))),
                }
            })
            .collect()
    }
    /// Ba mươi chín mệnh đề phụ, lần lượt mười kiểu mà Ông lão có thể đứng.
    fn more(&self) {
        use Reaction::{Believe, Doubt};
        for i in 0..39 {
            let p = self.side(&format!("Câu {i}?"));
            let (right, wrong) = (answer(p.right), answer(p.wrong));
            let knows = || {
                let seen = self.s.witness(person(self.minh));
                self.s.create(p.id, &seen).unwrap();
            };
            let tell = |said, reaction| self.line(&p, self.minh, self.old, said, reaction);
            match i % 10 {
                0 => {}
                1 => {
                    knows();
                    tell(right, Believe);
                }
                2 => {
                    knows();
                    tell(wrong, Believe);
                }
                3 => {
                    knows();
                    tell(negative(p.wrong), Believe);
                }
                4 => tell(right, Doubt),
                5 => tell(wrong, Doubt),
                6 => {
                    let hard = TurnContent {
                        kind: Propaganda,
                        answer: Some(SpokenAnswer {
                            answer_id: p.wrong,
                            negated: false,
                        }),
                        to: vec![silent(person(self.old))],
                        ..self.s.say(p.id, self.minh, self.old)
                    };
                    self.s.create(p.id, &hard).unwrap();
                }
                7 => {
                    // Tin sai trước, thấy bằng chứng sau.
                    tell(wrong, Believe);
                    let proof = self.s.evidence(person(self.old));
                    self.s.create(p.id, &proof).unwrap();
                }
                8 => {
                    // Không còn đáp án cuối.
                    tell(wrong, Believe);
                    set_final(&self.s.vault, self.s.context, p.id, p.right, false).unwrap();
                }
                _ => {
                    // Đã đóng, không thuộc «đang mở».
                    tell(wrong, Believe);
                    set_closed(&self.s.vault, self.s.context, p.id, true).unwrap();
                }
            }
        }
    }
    fn close_at(&self, p: Uuid, chapter_id: ChapterId, scene: Uuid) {
        let at = ClosingPlace {
            chapter_id,
            scene_id: Some(scene),
        };
        close_proposition(
            &self.s.vault,
            &self.s,
            self.s.context,
            p,
            at,
            ClosingKind::LeftOpen,
            ClosingOptions::default(),
            20,
        )
        .unwrap();
    }
}

// Nghiệm thu P-K10: ca Mục tiêu, so với lọc tay trên 40 mệnh đề.
#[test]
fn goal_matches_reading_every_table() {
    let c = Case::new();
    c.story();
    c.more();
    let all = c.found(Filter::default());
    assert_eq!(all.len(), 40);
    let old = person(c.old);
    let wrong = c.found(open(stands(old, Mistook)));
    let right = c.found(open(stands(old, Correct)));
    let partly = c.found(open(stands(old, Partly)));
    assert!(wrong.contains(&c.p));
    assert!(right.iter().all(|p| !wrong.contains(p)));
    assert!(
        partly
            .iter()
            .all(|p| !right.contains(p) && !wrong.contains(p))
    );
    // Mỗi kiểu 1 đến 8 có bốn mệnh đề. Tin sai: kiểu 2, 5, 6 và mệnh đề chính. Biết một phần
    // (P-G54 ca 8): kiểu 3, 4.
    assert_eq!((wrong.len(), right.len(), partly.len()), (13, 8, 8));
    for who in [old, person(c.minh), person(c.mom), Reader] {
        for standing in [Correct, Partly, Mistook] {
            assert_eq!(
                c.found(open(stands(who, standing))),
                c.by_hand(who, standing),
                "{who:?} {standing:?}"
            );
        }
    }
}

// Nghiệm thu P-K10: lọc theo ô tại chỗ đóng, không theo lượt sau đó.
#[test]
fn closed_proposition_uses_the_cell_at_its_closing() {
    let c = Case::new();
    let [ch20, _, ch22] = c.s.chapters;
    let place = c.s.scene(Some(ch20));
    c.tell(c.minh, c.old, answer(c.m));
    let last = c.s.scene(Some(ch20));
    c.s.create(c.p, &c.s.evidence(person(c.old))).unwrap();
    let old = person(c.old);
    assert_eq!(c.sides(c.p, old), (true, false));
    // Lời dối ở cảnh trước `last`; bằng chứng ở Chương 22 đứng sau chỗ đóng.
    c.close_at(c.p, ch20, last);
    assert_eq!(c.sides(c.p, old), (false, true));
    // Đóng trước cả lời dối thì chưa biết.
    c.close_at(c.p, ch20, place);
    assert_eq!(c.sides(c.p, old), (false, false));
    c.close_at(c.p, ch22, c.s.s22_2);
    assert_eq!(c.sides(c.p, old), (true, false));
}

// Nghiệm thu P-K10: theo điều người đó thật sự tin, không theo điều nói ra.
#[test]
fn pretending_follows_the_real_belief() {
    let c = Case::new();
    c.s.create(c.p, &c.s.witness(person(c.lan))).unwrap();
    let pretend = |from, said| {
        c.add(TurnContent {
            kind: Pretend,
            to: vec![silent(person(c.minh))],
            ..c.speech(from, c.minh, said)
        });
    };
    pretend(c.lan, answer(c.m));
    c.tell(c.minh, c.old, answer(c.m));
    pretend(c.old, answer(c.t));
    let table = c.table();
    assert_eq!(table.last(c.lan).shown, answer(c.m));
    assert_eq!(table.last(c.old).shown, answer(c.t));
    assert_eq!(c.sides(c.p, person(c.lan)), (true, false));
    assert_eq!(c.sides(c.p, person(c.old)), (false, true));
}

// Nghiệm thu P-K10: Độc giả là người được lọc.
#[test]
fn reader_can_be_filtered() {
    let c = Case::new();
    let [seen, fooled, untold] = ["Thấy?", "Lầm?", "Chưa kể?"].map(|q| c.side(q));
    c.s.create(seen.id, &c.s.witness(Reader)).unwrap();
    let lie = TurnContent {
        to: vec![Recipient {
            subject: Reader,
            reaction: Some(Reaction::Believe),
        }],
        answer: Some(SpokenAnswer {
            answer_id: fooled.wrong,
            negated: false,
        }),
        ..c.s.say(fooled.id, c.minh, c.old)
    };
    c.s.create(fooled.id, &lie).unwrap();
    assert_eq!(c.sides(seen.id, Reader), (true, false));
    assert_eq!(c.sides(fooled.id, Reader), (false, true));
    assert_eq!(c.sides(untold.id, Reader), (false, false));
}

// Nghiệm thu P-G54 ca 8 (đổi P-K10): biết một phần là nhóm riêng, dù nghe từ lời thật hay lời dối.
#[test]
fn partial_knowledge_is_its_own_group() {
    let c = Case::new();
    c.s.create(c.p, &c.s.witness(person(c.lan))).unwrap();
    c.tell(c.lan, c.old, negative(c.d));
    // Minh chưa biết gì, nói bừa «không phải Dũng» với Mẹ.
    c.tell(c.minh, c.mom, negative(c.d));
    let table = c.table();
    assert_eq!(table.last(c.old).verdict, Partial);
    assert_eq!(table.last(c.mom).verdict, RightForWrongReason);
    for who in [c.old, c.mom] {
        assert_eq!(c.sides(c.p, person(who)), (false, false));
        assert!(c.found(stands(person(who), Partly)).contains(&c.p));
    }
}

// Nghiệm thu P-K10: nghi đúng, nghi sai khớp «người còn tin sai» của điểm đóng.
#[test]
fn doubt_agrees_with_still_wrong() {
    let c = Case::new();
    let [right, wrong] = ["Nghi đúng?", "Nghi sai?"].map(|q| c.side(q));
    c.line(&right, c.lan, c.old, answer(right.right), Reaction::Doubt);
    c.line(&wrong, c.lan, c.old, answer(wrong.wrong), Reaction::Doubt);
    let old = person(c.old);
    for (p, expected) in [(&right, (false, false)), (&wrong, (false, true))] {
        c.close_at(p.id, c.s.chapters[2], c.s.s22_2);
        assert_eq!(c.sides(p.id, old), expected);
        let state =
            c.s.vault
                .write(DbFile::Workspace, |tx| {
                    closing_state(tx, &c.s, c.s.context, p.id)
                })
                .unwrap()
                .unwrap();
        assert_eq!(state.still_wrong.contains(&old), expected.1);
    }
}

// Nghiệm thu P-K10: chưa có hàng, chưa biết, chưa có đáp án cuối thì không thuộc nhóm nào.
#[test]
fn absent_unknown_or_unset_truth_matches_neither() {
    let c = Case::new();
    let old = person(c.old);
    assert_eq!(c.sides(c.p, old), (false, false));
    c.tell(c.minh, c.mom, answer(c.m));
    assert!(!c.table().people.contains(&old));
    assert_eq!(c.sides(c.p, old), (false, false));
    // Người tham gia có hàng từ đầu, ở «chưa biết».
    let s = &c.s;
    add_participant(&s.vault, s, s.context, c.p, c.old, "asker").unwrap();
    assert!(c.table().people.contains(&old));
    assert_eq!(c.sides(c.p, old), (false, false));
    c.tell(c.minh, c.old, answer(c.m));
    assert_eq!(c.sides(c.p, old), (false, true));
    c.mark(c.t, false);
    assert_eq!(c.sides(c.p, old), (false, false));
}

// Nghiệm thu P-K10: kết hợp mọi điều kiện, thứ tự kể đọc một lần cho cả danh sách.
#[test]
fn combines_with_cheap_filters_and_reads_the_order_once() {
    let c = Case::new();
    let ids: Vec<_> = (0..30)
        .map(|i| {
            let p =
                c.s.proposition(&format!("Câu {i}?"), Some(c.s.s20_1), &["Dũng", "Minh"]);
            let [right, wrong] = ["Dũng", "Minh"].map(|text| c.s.answer(p, text));
            set_final(&c.s.vault, c.s.context, p, right, true).unwrap();
            let side = Side {
                id: p,
                right,
                wrong,
            };
            c.line(&side, c.minh, c.old, answer(wrong), Reaction::Believe);
            p
        })
        .collect();
    set_closed(&c.s.vault, c.s.context, ids[0], true).unwrap();
    let filter = |chapter| Filter {
        chapter: Some(chapter),
        ..open(stands(person(c.old), Mistook))
    };
    c.s.units_calls.set(0);
    let found = c.found(filter(c.s.chapters[0]));
    assert_eq!(c.s.units_calls.get(), 1);
    assert_eq!(found.len(), 29);
    assert!(!found.contains(&ids[0]));
    assert!(c.found(filter(c.s.chapters[1])).is_empty());
    // Timeline tắt: vẫn lọc được theo Chương đã lưu.
    *c.s.timeline_off.borrow_mut() = true;
    assert_eq!(c.found(filter(c.s.chapters[0])), found);
}

// Nghiệm thu P-K10: 1.000 mệnh đề, 20 mệnh đề có 200 lượt.
// cargo test --release -p lilikan-core lists_1000_propositions -- --ignored --nocapture
#[test]
#[ignore = "1000 propositions, timing only"]
fn lists_1000_propositions_by_standing() {
    let c = Case::new();
    let people: Vec<_> = (0..20).map(|i| c.s.profile(&format!("N{i}"))).collect();
    // Mỗi lượt một cảnh, để đo cả phần đọc thứ tự kể.
    let ch20 = c.s.chapters[0];
    let scenes: Vec<_> = (0..200).map(|_| c.s.scene(Some(ch20))).collect();
    for i in 0..999 {
        let p = c.side(&format!("Câu {i}?"));
        let turns = if i < 20 { 200 } else { 2 };
        for (j, scene) in scenes[..turns].iter().enumerate() {
            let last = j + 1 == turns;
            let (from, to) = if last {
                (c.minh, c.old)
            } else {
                (people[j % 20], people[(j + 1) % 20])
            };
            let r = TurnContent {
                answer: Some(SpokenAnswer {
                    answer_id: if last { p.wrong } else { p.right },
                    negated: false,
                }),
                ..c.s.say(p.id, from, to).in_scene(Some(*scene))
            };
            c.s.create(p.id, &r).unwrap();
        }
    }
    let measure = |name, filter: fn(TurnSubject) -> Filter, expected| {
        for _ in 0..3 {
            c.s.units_calls.set(0);
            let start = std::time::Instant::now();
            let found = c.s.list(filter(person(c.old))).unwrap().len();
            eprintln!("{name}: {:?}", start.elapsed());
            assert_eq!(found, expected);
        }
    };
    measure("without standing", |_| Filter::default(), 1000);
    measure("with standing", |old| stands(old, Mistook), 999);
    assert_eq!(c.s.units_calls.get(), 1);
}
