//! Nghiệm thu P-G54: mệnh đề có nhiều đáp án cuối, một người giữ nhiều điều cùng lúc.
//! Đáp án của `Case`: Thợ, Dũng, Minh. Ca Mục tiêu đọc Dì Tư là Dũng, Chú Năm là Minh.
use super::*;
use Standing::{Correct, Partial as Partly, Wrong as Mistook};

impl Case {
    /// Hai đáp án cuối: Dũng ra tay, Minh tiếp tay. Thợ là người ngoài.
    fn two() -> Self {
        let c = Self::new();
        c.mark(c.t, false);
        c.mark(c.d, true);
        c.mark(c.m, true);
        c
    }
    /// Người nghe nhận ra một điều, ở mức biết.
    fn learns(&self, who: TurnSubject, held: Held) -> Uuid {
        self.add(TurnContent {
            kind: Unmask,
            from: vec![],
            to: vec![silent(who)],
            ..self.speech(self.worker, self.old, held)
        })
    }
    /// Nghe một lời và phản ứng. Người nói là Mẹ.
    fn hears(&self, who: Uuid, held: Held, reaction: Reaction) {
        self.add(TurnContent {
            to: vec![hears(who, reaction)],
            ..self.speech(self.mom, who, held)
        });
    }
    /// Loại lời nói của một người khi nói với Ông lão, không đổi bảng của người đó.
    fn says(&self, who: Uuid, held: Held) -> StatementKind {
        let id = self.add(TurnContent {
            to: vec![hears(self.old, Reaction::Disbelieve)],
            ..self.speech(who, self.old, held)
        });
        let table = self.table();
        let step = table.steps.iter().find(|s| s.turn_id == Some(id)).unwrap();
        step.statements[0].kind
    }
    fn suggestion(&self, options: ClosingOptions) -> ClosingSuggestion {
        self.s
            .vault
            .write(DbFile::Workspace, |tx| {
                let at = ClosingPlace {
                    chapter_id: self.s.chapters[2],
                    scene_id: None,
                };
                suggest_closing(tx, &self.s, self.s.context, self.p, at, options)
            })
            .unwrap()
    }
    fn groups(&self, who: TurnSubject) -> Vec<Standing> {
        [Correct, Partly, Mistook]
            .into_iter()
            .filter(|&standing| {
                let filter = Filter {
                    standing: Some((who, standing)),
                    ..Filter::default()
                };
                let found = self.s.list(filter).unwrap();
                found.iter().any(|p| p.id == self.p)
            })
            .collect()
    }
    fn witnesses(&self, who: TurnSubject, seen: &[Uuid]) -> Uuid {
        self.add(TurnContent {
            seen: seen.to_vec(),
            ..self.s.witness(who)
        })
    }
}

/// Các điều đang giữ, «không phải» ghi `false`.
fn beliefs(cell: &crate::modules::m06_prop::Cell) -> Vec<(Uuid, bool)> {
    let held = cell.beliefs.iter();
    held.map(|b| (b.answer.answer_id, !b.answer.negated))
        .collect()
}
fn score(cell: &crate::modules::m06_prop::Cell) -> (usize, usize) {
    (cell.score.known, cell.score.total)
}

// Ca 1, 7: Chương 30 lộ một đáp án, Chương 40 lộ đáp án kia.
#[test]
fn one_of_two_answers_is_partial_until_the_other_comes_out() {
    let c = Case::two();
    for who in [person(c.lan), Reader] {
        c.learns(who, answer(c.d));
    }
    let b = c.table();
    for who in [person(c.lan), Reader] {
        let cell = b.at(1, who);
        assert_eq!((cell.verdict, score(&cell)), (Partial, (1, 2)), "{who:?}");
        assert_eq!(c.groups(who), [Partly]);
    }
    let partly = ClosingSuggestion::Close(ClosingKind::Partial);
    assert_eq!(c.suggestion(ClosingOptions::default()), partly);
    for who in [person(c.lan), Reader] {
        c.learns(who, answer(c.m));
    }
    let b = c.table();
    for who in [person(c.lan), Reader] {
        let cell = b.at(3, who);
        assert_eq!((cell.verdict, score(&cell)), (Known, (2, 2)), "{who:?}");
        assert_eq!(beliefs(&cell), [(c.d, true), (c.m, true)]);
        assert_eq!(c.groups(who), [Correct]);
    }
    let all = ClosingSuggestion::Close(ClosingKind::Resolved);
    assert_eq!(c.suggestion(ClosingOptions::default()), all);
}

// Ca 2: điều tin sai không làm mất đáp án đã biết, và ngược lại.
#[test]
fn a_wrong_belief_sits_beside_a_known_answer() {
    for knows_first in [true, false] {
        let c = Case::two();
        if knows_first {
            c.learns(person(c.lan), answer(c.d));
        }
        c.hears(c.lan, answer(c.t), Reaction::Believe);
        if !knows_first {
            assert_eq!(c.table().last(c.lan).verdict, Wrong);
            c.learns(person(c.lan), answer(c.d));
        }
        let cell = c.table().last(c.lan);
        assert_eq!((cell.verdict, score(&cell)), (Partial, (1, 2)));
        assert!(cell.score.astray);
        let mut held = beliefs(&cell);
        held.sort();
        let mut expected = [(c.d, true), (c.t, true)];
        expected.sort();
        assert_eq!(held, expected);
        // Biết nốt đáp án kia mà còn tin sai thì vẫn chưa phải «Biết».
        c.learns(person(c.lan), answer(c.m));
        let cell = c.table().last(c.lan);
        assert_eq!((cell.verdict, score(&cell)), (Partial, (2, 2)));
    }
}

// Ca 3 và bảng lời của người biết một phần ở Hợp đồng.
#[test]
fn words_of_a_partial_knower() {
    for (held, expected) in [
        (0, Lie),
        (1, LuckyLie),
        (2, Mistaken),
        (3, Honest),
        (4, Honest),
        (5, Lie),
    ] {
        let c = Case::two();
        c.learns(person(c.lan), answer(c.d));
        let said = [
            answer(c.t),
            answer(c.m),
            negative(c.m),
            negative(c.t),
            answer(c.d),
            negative(c.d),
        ][held];
        assert_eq!(c.says(c.lan, said), expected, "{said:?}");
    }
}

// Ca 4: biết cả hai, từng đáp án một hay chứng kiến trọn.
#[test]
fn denying_a_known_answer_is_a_lie() {
    for whole in [true, false] {
        let c = Case::two();
        if whole {
            c.witnesses(person(c.lan), &[]);
        } else {
            c.learns(person(c.lan), answer(c.d));
            c.learns(person(c.lan), answer(c.m));
        }
        assert_eq!(c.says(c.lan, negative(c.m)), Lie);
        assert_eq!(c.says(c.lan, answer(c.m)), Honest);
        assert_eq!(c.says(c.lan, negative(c.t)), Honest);
        assert_eq!(c.says(c.lan, answer(c.t)), Lie);
    }
}

// Ca 5: ba đáp án mà thấy hai thì lưu đúng hai. Không chọn là thấy đủ.
#[test]
fn a_witness_keeps_exactly_the_answers_seen() {
    let c = Case::two();
    c.mark(c.t, true);
    let id = c.witnesses(person(c.lan), &[c.d, c.m]);
    c.add(TurnContent {
        kind: Evidence,
        seen: vec![c.t],
        ..c.s.witness(person(c.mom))
    });
    c.witnesses(person(c.minh), &[]);
    let b = c.table();
    let lan = b.last(c.lan);
    assert_eq!((lan.verdict, score(&lan)), (Partial, (2, 3)));
    assert_eq!(score(&b.last(c.mom)), (1, 3));
    let minh = b.last(c.minh);
    assert_eq!(
        (minh.verdict, minh.held, score(&minh)),
        (Known, Held::Truth, (3, 3))
    );
    let mut seen = c.s.turn(c.p, id).seen;
    seen.sort_by_key(|a| a.text.clone());
    let texts: Vec<_> = seen.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(texts, ["Dũng", "Minh"]);
}

// Ca 5: loại lượt, ID sai và ID lặp bị từ chối; gửi lại so cả phần đã thấy; sửa, xóa, đặt lại.
#[test]
fn seen_answers_are_checked_and_follow_the_turn() {
    let c = Case::two();
    let seen = |ids: &[Uuid]| TurnContent {
        seen: ids.to_vec(),
        ..c.s.witness(person(c.lan))
    };
    let other = c.s.proposition("Khác?", None, &["Dũng"]);
    let foreign = c.s.answer(other, "Dũng");
    for bad in [
        seen(&[foreign]),
        seen(&[c.d, c.d]),
        TurnContent {
            seen: vec![c.d],
            ..c.speech(c.lan, c.old, answer(c.d))
        },
    ] {
        c.s.refuses(c.p, &bad, "seen_answer_ids");
    }
    let op = OpId::new();
    let id = c.s.create_as(op, c.p, &seen(&[c.d, c.m])).unwrap();
    let rows = c.s.rows();
    assert_eq!(c.s.create_as(op, c.p, &seen(&[c.m, c.d])).unwrap(), id);
    let again = c.s.create_as(op, c.p, &seen(&[c.d])).unwrap_err();
    assert_eq!(again.code, "conflict.state");
    assert_eq!(c.s.rows(), rows);

    // Sửa chữ đáp án: lượt giữ phiên bản đã thấy, đáp án mới chọn lấy phiên bản hiện hành.
    revise_answer(&c.s.vault, c.s.context, c.p, c.d, "Dũng con", 9).unwrap();
    c.s.update(c.p, id, &seen(&[c.d, c.t])).unwrap();
    let mut texts: Vec<_> = c.s.turn(c.p, id).seen.into_iter().map(|a| a.text).collect();
    texts.sort();
    assert_eq!(texts, ["Dũng", "Thợ"]);

    let rows = c.s.rows();
    let gone = c.s.remove(c.p, id).unwrap().unwrap();
    assert!(c.s.rows().is_empty());
    for _ in 0..2 {
        c.s.put_back(c.p, &gone).unwrap();
        assert_eq!(c.s.rows(), rows);
    }
    c.s.update(c.p, id, &seen(&[])).unwrap();
    assert!(c.s.turn(c.p, id).seen.is_empty());
}

// Ca 5: lượt đầu của lệnh tạo chọn đáp án đã thấy bằng số thứ tự.
#[test]
fn the_first_turn_can_name_the_answers_seen() {
    let c = Case::new();
    let make = |question: &str, seen: Vec<usize>| {
        let new = |text: &str| NewAnswer {
            source: AnswerSource::Text(text.into()),
            is_final: text != "Gió",
        };
        let content = c.s.witness(person(c.lan));
        let r = CreateFull {
            op_id: OpId::new(),
            context_id: c.s.context,
            question: question.into(),
            note: String::new(),
            start: content.place,
            answers: ["Mèo", "Chó", "Gió"].map(new).into(),
            participants: vec![],
            first_turn: Some(FirstTurn {
                turn_id: Uuid::new_v4(),
                answer: None,
                seen,
                content,
            }),
        };
        let made = create_full_proposition(&c.s.vault, &c.s, &c.s, &r, 30)?;
        // Gửi lại cùng bộ trả cùng ID.
        assert_eq!(
            create_full_proposition(&c.s.vault, &c.s, &c.s, &r, 31)?,
            made
        );
        Ok(made)
    };
    let p = make("Ai làm vỡ?", vec![1]).unwrap();
    let cell = c.read(p).last(c.lan);
    assert_eq!((cell.verdict, score(&cell)), (Partial, (1, 2)));
    assert_eq!(cell.held, answer(c.s.answer(p, "Chó")));
    rejects(make("Câu khác?", vec![3]), "seen_answer_ids");
}

// Ca 6: đổi số đáp án cuối thì bảng tính lại, lượt đã ghi giữ nguyên.
#[test]
fn changing_the_finals_recomputes_without_touching_turns() {
    let c = Case::two();
    c.witnesses(person(c.lan), &[]);
    c.witnesses(person(c.mom), &[c.d]);
    c.learns(person(c.minh), answer(c.m));
    let rows = c.s.rows();
    let verdicts = || {
        let b = c.table();
        [c.lan, c.mom, c.minh].map(|who| b.last(who).verdict)
    };
    assert_eq!(verdicts(), [Known, Partial, Partial]);
    c.mark(c.m, false);
    assert_eq!(verdicts(), [Known, Known, Wrong]);
    c.mark(c.m, true);
    assert_eq!(verdicts(), [Known, Partial, Partial]);
    assert_eq!(c.s.rows(), rows);
}

// Ca 7 kề bên: nghe một đáp án qua lời dối. Không tính người đúng nhờ may thì người đó chưa đủ.
#[test]
fn lucky_answers_follow_the_closing_option() {
    let c = Case::two();
    // Mẹ nói bừa mà đúng nên Độc giả nghe lời dối.
    c.add(TurnContent {
        to: vec![Recipient {
            subject: Reader,
            reaction: Some(Reaction::Believe),
        }],
        ..c.speech(c.mom, c.old, answer(c.d))
    });
    let cell = c.table().at(0, Reader);
    assert_eq!((cell.verdict, score(&cell)), (RightForWrongReason, (1, 2)));
    assert_eq!(c.groups(Reader), [Partly]);
    c.learns(Reader, answer(c.m));
    assert_eq!(c.table().at(1, Reader).verdict, Known);
    let c = Case::two();
    c.hears(c.lan, answer(c.d), Reaction::Believe);
    for who in [person(c.lan), person(c.mom), Reader] {
        c.learns(who, answer(c.m));
    }
    c.learns(person(c.mom), answer(c.d));
    c.learns(Reader, answer(c.d));
    assert_eq!(c.table().last(c.lan).verdict, Known);
    let close = |count_lucky| {
        c.suggestion(ClosingOptions {
            count_lucky,
            ..ClosingOptions::default()
        })
    };
    assert_eq!(close(true), ClosingSuggestion::Close(ClosingKind::Resolved));
    assert_eq!(close(false), ClosingSuggestion::Close(ClosingKind::Partial));
}

// Ca 9: ngụ ý từ mệnh đề khác theo cùng luật. Biết một phần cũng đủ để lời ngụ ý sai là chủ ý.
#[test]
fn implications_add_to_what_is_known() {
    let c = Case::two();
    for who in [c.old, c.worker] {
        c.add(TurnContent {
            kind: Unmask,
            from: vec![],
            to: vec![silent(person(who))],
            ..c.speech(c.worker, c.old, answer(c.m))
                .in_scene(Some(c.s.s20_1))
        });
    }
    let q = c.s.proposition("Bóng?", None, &["Dũng", "Không"]);
    c.s.create(q, &c.s.witness(person(c.worker))).unwrap();
    c.imply(c.p, q, c.d);
    let old = c.table().last(c.old);
    assert_eq!((old.verdict, score(&old)), (Known, (2, 2)));
    let q = c.s.proposition("Gió?", None, &["Dũng", "Không"]);
    c.s.create(q, &c.s.witness(person(c.worker))).unwrap();
    c.imply(c.p, q, c.t);
    assert!(c.table().last(c.old).score.astray);
    assert_eq!(c.read(q).label(1).implied, Some(Implied::Deceptive));
}

// Ca 11: loại dần từng người, kể cả khi mệnh đề chỉ có một đáp án cuối.
#[test]
fn excluded_people_stay_excluded() {
    let c = Case::new();
    c.learns(person(c.lan), negative(c.d));
    c.hears(c.lan, negative(c.m), Reaction::Believe);
    let cell = c.table().last(c.lan);
    assert_eq!((cell.verdict, score(&cell)), (Partial, (0, 1)));
    assert_eq!(beliefs(&cell), [(c.d, false), (c.m, false)]);
    assert_eq!(c.says(c.lan, negative(c.d)), Honest);
    assert_eq!(c.says(c.lan, negative(c.m)), Honest);
    assert_eq!(c.says(c.lan, answer(c.d)), Lie);
    // Biết ra thủ phạm thì ô chỉ còn người đó, như trước phiếu này.
    c.learns(person(c.lan), answer(c.t));
    let cell = c.table().last(c.lan);
    assert_eq!((cell.verdict, beliefs(&cell)), (Known, vec![(c.t, true)]));
}

// Ca 12, 12b: nghi thêm một người không làm mất người nghi trước; biết chắc thì thay điều trái.
#[test]
fn suspects_add_up_until_one_is_certain() {
    let c = Case::new();
    c.mark(c.t, false);
    c.mark(c.m, true);
    c.hears(c.lan, answer(c.d), Reaction::Doubt);
    assert_eq!(c.table().last(c.lan).verdict, Doubt(Some(false)));
    c.hears(c.lan, answer(c.m), Reaction::Doubt);
    let cell = c.table().last(c.lan);
    assert_eq!(cell.verdict, Doubt(None));
    assert_eq!(beliefs(&cell), [(c.d, true), (c.m, true)]);
    assert!(c.groups(person(c.lan)).is_empty());
    c.learns(person(c.lan), answer(c.m));
    let cell = c.table().last(c.lan);
    assert_eq!((cell.verdict, beliefs(&cell)), (Known, vec![(c.m, true)]));
    // Hai đáp án cuối: nghi cả hai đều đúng; biết chắc một người thì vẫn còn nghi người kia.
    let c = Case::two();
    c.hears(c.lan, answer(c.d), Reaction::Doubt);
    c.hears(c.lan, answer(c.m), Reaction::Doubt);
    assert_eq!(c.table().last(c.lan).verdict, Doubt(Some(true)));
    c.learns(person(c.lan), answer(c.m));
    let cell = c.table().last(c.lan);
    assert_eq!((cell.verdict, score(&cell)), (Partial, (1, 2)));
    assert_eq!(beliefs(&cell), [(c.d, true), (c.m, true)]);
}

// Ca 12c, 12e: loại một người đang nghi, rồi lại nghi người đó.
#[test]
fn excluding_a_suspect_keeps_the_others() {
    let c = Case::new();
    c.hears(c.lan, answer(c.d), Reaction::Doubt);
    c.hears(c.lan, answer(c.m), Reaction::Doubt);
    c.hears(c.lan, negative(c.d), Reaction::Believe);
    let cell = c.table().last(c.lan);
    assert_eq!(cell.verdict, Doubt(Some(false)));
    assert_eq!(beliefs(&cell), [(c.m, true), (c.d, false)]);
    c.hears(c.lan, answer(c.d), Reaction::Doubt);
    let cell = c.table().last(c.lan);
    assert_eq!(beliefs(&cell), [(c.m, true), (c.d, true)]);
    // Loại nốt cả hai thì chỉ còn «không phải»: biết một phần.
    c.hears(c.lan, negative(c.d), Reaction::Believe);
    c.hears(c.lan, negative(c.m), Reaction::Believe);
    let cell = c.table().last(c.lan);
    assert_eq!(cell.verdict, Partial);
    assert_eq!(beliefs(&cell), [(c.d, false), (c.m, false)]);
}

// Ca 12d: lời trái với bất kỳ điều đang giữ là trái.
#[test]
fn contradicting_any_suspicion_is_contrary() {
    let c = Case::new();
    c.hears(c.lan, answer(c.d), Reaction::Doubt);
    assert_eq!(c.says(c.lan, answer(c.d)), Mistaken);
    c.hears(c.lan, answer(c.m), Reaction::Doubt);
    assert_eq!(c.says(c.lan, negative(c.d)), LuckyLie);
    assert_eq!(c.says(c.lan, negative(c.t)), Mistaken);
    assert_eq!(c.says(c.lan, answer(c.t)), LuckyLie);
    // Quyết một người trong khi còn nghi người kia, mệnh đề có một đáp án cuối.
    assert_eq!(c.says(c.lan, answer(c.d)), Lie);
}

// Ca 13: bỏ dấu đáp án cuối thì điều đã thấy vẫn còn; lượt còn giữ thì không xóa được đáp án.
#[test]
fn a_seen_answer_survives_losing_its_mark() {
    let c = Case::two();
    let id = c.witnesses(person(c.lan), &[c.d]);
    c.mark(c.d, false);
    let cell = c.table().last(c.lan);
    assert_eq!((cell.verdict, cell.held), (Wrong, answer(c.d)));
    let remove = || remove_answer(&c.s.vault, c.s.context, c.p, c.d);
    for hidden in [false, true] {
        c.s.hide(c.p, id, hidden).unwrap();
        assert_eq!(remove().unwrap_err().code, "conflict.state");
    }
    c.s.remove(c.p, id).unwrap();
    remove().unwrap();
    let gone = TurnContent {
        seen: vec![c.d],
        ..c.s.witness(person(c.lan))
    };
    c.s.refuses(c.p, &gone, "seen_answer_ids");
}

// Bất biến 2 kề bên: «là X» và «không phải Y» không trái nhau dù học theo cách nào.
#[test]
fn excluding_someone_never_drops_a_known_answer() {
    for two in [true, false] {
        let c = if two { Case::two() } else { Case::new() };
        let (right, outsider) = if two { (c.d, c.t) } else { (c.t, c.d) };
        c.learns(person(c.lan), answer(right));
        c.learns(person(c.lan), negative(outsider));
        c.add(TurnContent {
            kind: Propaganda,
            to: vec![silent(person(c.lan))],
            ..c.speech(c.worker, c.lan, negative(outsider))
        });
        let cell = c.table().last(c.lan);
        assert_eq!(cell.held, answer(right));
        assert_eq!(cell.score.known, 1);
    }
}

// Giả vờ: điều thể hiện là một lời, chỉ khác khi trong lòng giữ nhiều hơn hay khác.
#[test]
fn pretending_hides_part_of_what_is_known() {
    let c = Case::two();
    c.learns(person(c.lan), answer(c.m));
    c.learns(person(c.lan), answer(c.d));
    let pretend = |held| {
        c.add(TurnContent {
            kind: Pretend,
            to: vec![silent(person(c.old))],
            ..c.speech(c.lan, c.old, held)
        });
        c.table().last(c.lan)
    };
    let cell = pretend(answer(c.d));
    assert_eq!((cell.shown, cell.pretends), (answer(c.d), true));
    c.hears(c.lan, answer(c.t), Reaction::Believe);
    assert!(!c.table().last(c.lan).pretends);
}

// Bất biến 3: kho có trước phiếu này, mọi lượt Bằng chứng là thấy đủ.
#[test]
fn turns_of_an_older_vault_saw_everything() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 7).unwrap();
    let s = Story::in_vault(dir, old);
    let p = s.old_proposition("Những ai?", None, &["Dũng", "Minh"]);
    let lan = s.profile("Lan");
    let turn = s.old_evidence(p, 1, lan);
    let s = s.reopen();
    for text in ["Dũng", "Minh"] {
        set_final(&s.vault, s.context, p, s.answer(p, text), true).unwrap();
    }
    assert!(s.turn(p, turn).seen.is_empty());
    let b = s
        .vault
        .write(DbFile::Workspace, |tx| answer_table(tx, &s, s.context, p))
        .unwrap();
    let cell = b.last(lan);
    assert_eq!((cell.verdict, cell.held), (Known, Held::Truth));
}

// Ca 10: 200 lượt, 20 người, 5 đáp án cuối.
// cargo test --release -p lilikan-core five_finals_timing -- --ignored --nocapture
#[test]
#[ignore = "200 turns, timing only"]
fn five_finals_timing() {
    let c = Case::new();
    let names: Vec<_> = (0..5).map(|i| format!("Đáp án {i}")).collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let p = c.s.proposition("Những ai?", None, &names);
    let finals: Vec<_> = names.iter().map(|name| c.s.answer(p, name)).collect();
    for &id in &finals {
        set_final(&c.s.vault, c.s.context, p, id, true).unwrap();
    }
    let people: Vec<_> = (0..20).map(|i| c.s.profile(&format!("N{i}"))).collect();
    for i in 0..200 {
        let to = (1..20).map(|k| hears(people[(i + k) % 20], Reaction::Believe));
        let r = TurnContent {
            to: to.collect(),
            ..c.speech(people[i % 20], people[0], answer(finals[i % 5]))
        };
        c.s.create(p, &r).unwrap();
    }
    for _ in 0..5 {
        let start = std::time::Instant::now();
        let steps = c.read(p).steps.len();
        eprintln!("{steps} steps: {:?}", start.elapsed());
    }
}
