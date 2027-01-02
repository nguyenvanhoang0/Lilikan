//! Nghiệm thu P-E41 ở lõi: tạo trọn bộ, xóa và đặt lại lượt, tập đáp án cuối, danh sách tại một chỗ.
use super::*;

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code
}
fn text(text: &str, is_final: bool) -> NewAnswer {
    NewAnswer {
        source: AnswerSource::Text(text.into()),
        is_final,
    }
}

impl Story {
    /// Ba đáp án, đáp án thứ hai là đáp án cuối; lượt đầu nói đáp án thứ hai.
    fn full(&self, who: Uuid, to: Uuid) -> CreateFull {
        CreateFull {
            op_id: OpId::new(),
            context_id: self.context,
            question: "Ai làm vỡ chậu cây?".into(),
            note: "Nhớ chương 3".into(),
            start: place(Some(self.chapters[0]), Some(self.s20_1)),
            answers: vec![text("Dũng", false), text("Mèo", true), text("Gió", false)],
            participants: vec![(who, "witness".into())],
            first_turn: Some(FirstTurn {
                turn_id: Uuid::new_v4(),
                answer: Some(SpokenIndex {
                    index: 1,
                    negated: false,
                }),
                content: TurnContent {
                    kind: TurnKind::Say,
                    from: vec![person(who)],
                    to: vec![hears(to, Reaction::Believe)],
                    ..self.witness(TurnSubject::Reader)
                },
            }),
        }
    }
    fn make(&self, r: &CreateFull, now: UtcMs) -> Result<Uuid, AppError> {
        create_full_proposition(&self.vault, self, self, r, now)
    }
    fn count(&self) -> i64 {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT (SELECT count(*) FROM prop_propositions)
                         +(SELECT count(*) FROM objects WHERE kind='prop_proposition')
                         +(SELECT count(*) FROM prop_answers)+(SELECT count(*) FROM prop_turns)",
                    [],
                    |r| r.get(0),
                )?)
            })
            .unwrap()
    }
    pub(super) fn remove(&self, proposition: Uuid, turn: Uuid) -> Result<Option<Turn>, AppError> {
        remove_turn(&self.vault, self.context, proposition, turn, 20)
    }
    pub(super) fn put_back(&self, proposition: Uuid, turn: &Turn) -> Result<(), AppError> {
        restore_turn(&self.vault, self, self, self.context, proposition, turn, 21)
    }
    fn reorder(&self, p: Uuid, ids: &[Uuid]) -> Result<(), AppError> {
        let first = self
            .turns(p)
            .into_iter()
            .find(|t| Some(&t.id) == ids.first());
        let place = first.and_then(|t| t.place());
        let place = place.unwrap_or(NarrativePlace::BeforeStory);
        reorder_turns(&self.vault, self.context, p, place, ids)
    }
    fn summaries(&self, f: Filter, at: ReadingPlace) -> Result<Vec<PropositionSummary>, AppError> {
        self.vault.read_transaction(DbFile::Workspace, |tx| {
            list_summaries(tx, self, self.context, &f, at)
        })
    }
}

#[test]
fn a_full_set_is_created_once_in_typing_order() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    // ID đáp án suy từ op_id nên thứ tự theo ID là ngẫu nhiên: thử nhiều bộ mới bắt được.
    for i in 0..12 {
        let mut r = f.full(lan, me);
        r.question = format!("Câu {i}?");
        let id = f.make(&r, 5).unwrap();
        let before = f.count();
        assert_eq!(f.make(&r, 900).unwrap(), id);
        assert_eq!(f.count(), before);
        let p = f.get(id).unwrap();
        let answers: Vec<_> = p.answers.iter().map(|a| (&*a.text, a.is_final)).collect();
        assert_eq!(answers, [("Dũng", false), ("Mèo", true), ("Gió", false)]);
        assert_eq!(f.turns(id)[0].answer.as_ref().unwrap().text, "Mèo");
        // Khác nội dung thì xung đột: đổi cờ cuối, đổi thứ tự, đổi lượt đầu.
        r.answers[0].is_final = true;
        assert_eq!(code(f.make(&r, 6)), "conflict.state");
        r.answers[0].is_final = false;
        r.answers.swap(0, 2);
        assert_eq!(code(f.make(&r, 6)), "conflict.state");
        r.answers.swap(0, 2);
        r.first_turn
            .as_mut()
            .unwrap()
            .answer
            .as_mut()
            .unwrap()
            .index = 0;
        assert_eq!(code(f.make(&r, 6)), "conflict.state");
        assert_eq!(f.count(), before);
    }
}

#[test]
fn a_bad_part_leaves_nothing_behind() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let before = f.count();
    let bad = |change: &dyn Fn(&mut CreateFull), field: &str| {
        let mut r = f.full(lan, me);
        change(&mut r);
        rejects(f.make(&r, 5), field);
        assert_eq!(f.count(), before, "{field}");
    };
    bad(&|r| r.answers[2] = text("  ", false), "answer_text");
    bad(&|r| r.answers.clear(), "answer");
    bad(
        &|r| r.participants.push((Uuid::new_v4(), "witness".into())),
        "subject_id",
    );
    bad(
        &|r| r.first_turn.as_mut().unwrap().content.to = vec![silent(person(me))],
        "reaction",
    );
    bad(
        &|r| r.first_turn.as_mut().unwrap().content.from = vec![person(Uuid::new_v4())],
        "from",
    );
    bad(
        &|r| {
            r.first_turn
                .as_mut()
                .unwrap()
                .answer
                .as_mut()
                .unwrap()
                .index = 3
        },
        "answer",
    );
    bad(
        &|r| r.first_turn.as_mut().unwrap().turn_id = r.op_id.0,
        "turn_id",
    );
}

#[test]
fn a_profile_answer_survives_a_rename_between_retries() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let mut r = f.full(lan, me);
    r.answers[1].source = AnswerSource::Profile(lan);
    let id = f.make(&r, 5).unwrap();
    f.titles.borrow_mut().insert(lan, "Lan Anh".into());
    assert_eq!(f.make(&r, 6).unwrap(), id);
    let answer = &f.get(id).unwrap().answers[1];
    assert_eq!((&*answer.text, answer.profile), ("Lan", Some(lan)));
}

#[test]
fn a_repeated_question_names_the_existing_proposition() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let id = f.make(&f.full(lan, me), 5).unwrap();
    let e = f.make(&f.full(lan, me), 5).unwrap_err();
    assert_eq!(
        (&*e.code, e.detail),
        ("conflict.state", Some(id.to_string()))
    );
}

#[test]
fn final_answers_change_as_one_set() {
    let f = Story::new();
    let p = f.pot();
    let (a, b) = (f.answer(p, "Dũng"), f.answer(p, "Mèo"));
    let set = |ids: &[Uuid]| set_final_answers(&f.vault, f.context, p, ids);
    let finals = || -> Vec<_> {
        let answers = f.get(p).unwrap().answers.into_iter();
        answers.filter(|x| x.is_final).map(|x| x.id).collect()
    };
    set(&[a]).unwrap();
    // Có một ID sai thì A vẫn là đáp án cuối.
    rejects(set(&[b, Uuid::new_v4()]), "answer_ids");
    assert_eq!(finals(), [a]);
    set(&[b]).unwrap();
    set(&[b]).unwrap();
    assert_eq!(finals(), [b]);
    set(&[]).unwrap();
    assert!(finals().is_empty());
}

#[test]
fn a_used_answer_cannot_be_removed() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let p = f.pot();
    let other = f.proposition("Ai nói dối?", None, &["Lan"]);
    let (dung, meo, lie) = (
        f.answer(p, "Dũng"),
        f.answer(p, "Mèo"),
        f.answer(other, "Lan"),
    );
    let remove = |p, a| remove_answer(&f.vault, f.context, p, a);
    let r = TurnContent {
        implication: Some(Implication {
            proposition_id: other,
            answer_id: lie,
        }),
        ..f.say(p, lan, me)
    };
    let turn = f.create(p, &r).unwrap();
    f.hide(p, turn, true).unwrap();
    assert_eq!(code(remove(p, dung)), "conflict.state");
    assert_eq!(code(remove(other, lie)), "conflict.state");
    revise_answer(&f.vault, f.context, p, meo, "Con mèo", 9).unwrap();
    remove(p, meo).unwrap();
    remove(p, meo).unwrap();
    assert_eq!(f.get(p).unwrap().answers.len(), 1);
    // Bỏ đáp án sau khi xóa lượt thì không đặt lại lượt được nữa.
    let gone = f.remove(p, turn).unwrap().unwrap();
    remove(other, lie).unwrap();
    assert_eq!(code(f.put_back(p, &gone)), "conflict.state");
}

#[test]
fn a_removed_turn_comes_back_as_the_same_row() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let p = f.pot();
    let first = f.create(p, &f.witness(person(lan))).unwrap();
    let said = TurnContent {
        quote: "Thằng nhỏ đá bóng".into(),
        ..f.say(p, lan, me)
    };
    let turn = f.create(p, &said).unwrap();
    f.create(p, &f.say(p, me, lan)).unwrap();
    revise_answer(&f.vault, f.context, p, f.answer(p, "Dũng"), "Dũng con", 9).unwrap();
    f.hide(p, turn, true).unwrap();
    let before = f.rows();
    let gone = f.remove(p, turn).unwrap().unwrap();
    assert!(!f.ids(p).contains(&turn));
    assert_eq!(f.remove(p, turn).unwrap(), None);
    assert_eq!(gone.answer.as_ref().unwrap().text, "Dũng");
    for _ in 0..2 {
        f.put_back(p, &gone).unwrap();
        assert_eq!(f.rows(), before);
    }
    // ID đã thuộc lượt khác nội dung, mệnh đề khác, hay lượt bịa.
    let other = Turn {
        quote: "Khác".into(),
        ..gone.clone()
    };
    assert_eq!(code(f.put_back(p, &other)), "conflict.state");
    let elsewhere = f.proposition("Câu khác?", None, &["A"]);
    assert_eq!(code(f.remove(elsewhere, first)), "notfound.object");
    f.remove(p, turn).unwrap();
    let left = f.rows();
    for (field, bad) in [
        (
            "orphan_code",
            Turn {
                orphan: "x".into(),
                ..gone.clone()
            },
        ),
        (
            "scene_id",
            Turn {
                stored_scene: Some(lan),
                ..gone.clone()
            },
        ),
        (
            "from",
            Turn {
                from: vec![person(Uuid::new_v4())],
                ..gone.clone()
            },
        ),
        (
            "answer",
            Turn {
                answer: None,
                ..gone.clone()
            },
        ),
    ] {
        rejects(f.put_back(p, &bad), field);
        assert_eq!(f.rows(), left, "{field}");
    }
}

// Thứ tự khi tắt Timeline (TL 31/12, duyệt #1498).
#[test]
fn reordering_one_scene_keeps_it_after_the_earlier_scene() {
    let f = Story::new();
    let p = f.pot();
    let at = |scene| f.witness(TurnSubject::Reader).in_scene(Some(scene));
    let mut ids = vec![];
    for scene in [f.s20_1, f.s20_2] {
        for _ in 0..3 {
            ids.push(f.create(p, &at(scene)).unwrap());
        }
    }
    f.timeline_off.replace(true);
    assert_eq!(f.ids(p), ids);
    let [a, b, c, d, e, g] = ids[..] else {
        unreachable!()
    };
    for _ in 0..2 {
        f.reorder(p, &[g, d, e]).unwrap();
        assert_eq!(f.ids(p), [a, b, c, g, d, e]);
    }
    f.timeline_off.replace(false);
    assert_eq!(f.ids(p), [a, b, c, g, d, e]);
    assert_eq!(code(f.reorder(p, &[a, b, d])), "conflict.state");
    assert_eq!(code(f.reorder(p, &[Uuid::new_v4()])), "conflict.state");
}

#[test]
fn equal_numbers_are_spread_when_reordered() {
    let f = Story::new();
    let p = f.pot();
    let r = TurnContent {
        sort: Some(4),
        ..f.witness(TurnSubject::Reader)
    };
    let mut ids = [(); 3].map(|()| f.create(p, &r).unwrap());
    ids.sort();
    ids.reverse();
    f.reorder(p, &ids).unwrap();
    assert_eq!(f.ids(p), ids);
}

#[test]
fn a_turn_moved_to_a_chapter_without_scene_order_stands_last() {
    let f = Story::new();
    let p = f.pot();
    let early = f.create(p, &f.evidence(TurnSubject::Reader)).unwrap();
    let scene = f.witness(TurnSubject::Reader).in_scene(Some(f.s20_2));
    let late = f.create(p, &scene).unwrap();
    f.timeline_off.replace(true);
    f.update(p, early, &scene.clone().in_scene(None)).unwrap();
    assert_eq!(f.ids(p), [late, early]);
}

#[test]
fn undoing_a_close_twice_succeeds() {
    let f = Story::new();
    let p = f.pot();
    let at = ClosingPlace {
        chapter_id: f.chapters[0],
        scene_id: Some(f.s20_3),
    };
    let close = |now| {
        let options = ClosingOptions::default();
        closings::close(
            &f.vault,
            &f,
            (f.context, p),
            at,
            ClosingKind::LeftOpen,
            options,
            now,
        )
        .unwrap()
        .current
    };
    let undo = |previous, seen| {
        restore_closing(&f.vault, &f, f.context, p, previous, seen).map(|()| {
            let id = (f.context, p);
            f.vault
                .read_transaction(DbFile::Workspace, |tx| {
                    closings::stored_record(tx, id.0, id.1)
                })
                .unwrap()
        })
    };
    let closed = close(5);
    // Mất kết quả, gửi lại: cùng bản ghi, Hoàn tác vẫn mở được.
    assert_eq!(close(6), closed);
    for _ in 0..2 {
        assert_eq!(undo(None, closed.clone()).unwrap(), None);
    }
    // Hoàn tác mở lại: cảnh dời Chương trong lúc đó thì lượt gửi lại vẫn là cùng chỗ.
    let closed = close(7);
    reopen_proposition(&f.vault, f.context, p).unwrap();
    f.move_scene(f.s20_3, Some(f.chapters[1]));
    for _ in 0..2 {
        assert!(undo(closed.clone(), None).unwrap().is_some());
    }
    // Hiện trạng khác cả hai thì vẫn từ chối.
    set_closed(&f.vault, f.context, p, false).unwrap();
    set_closed(&f.vault, f.context, p, true).unwrap();
    assert_eq!(code(undo(None, closed)), "conflict.state");
}

#[test]
fn the_list_summarises_turns_and_reads_marks_at_a_place() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let p = f.pot();
    let dung = f.answer(p, "Dũng");
    set_final(&f.vault, f.context, p, dung, true).unwrap();
    f.create(p, &f.witness(person(lan))).unwrap();
    let wrong = TurnContent {
        answer: Some(SpokenAnswer {
            answer_id: f.answer(p, "Mèo"),
            negated: false,
        }),
        ..f.say(p, lan, me)
    };
    f.create(p, &wrong).unwrap();
    let last = f.create(p, &f.evidence(person(me))).unwrap();
    let hidden = f.create(p, &f.evidence(TurnSubject::Reader)).unwrap();
    f.hide(p, hidden, true).unwrap();
    let other = f.proposition("Muộn?", None, &["A"]);
    set_proposition_start(
        &f.vault,
        &f,
        f.context,
        other,
        place(Some(f.chapters[0]), None),
        place(Some(f.chapters[2]), None),
        9,
    )
    .unwrap();

    f.units_calls.set(0);
    let end = f
        .summaries(Filter::default(), ReadingPlace::default())
        .unwrap();
    assert_eq!(f.units_calls.get(), 1);
    let sorted = |mut ids: Vec<Uuid>| {
        ids.sort();
        ids.into_iter().map(person).collect::<Vec<_>>()
    };
    let of = |list: Vec<PropositionSummary>, id| {
        let mut rows = list.into_iter();
        rows.find(|s| s.proposition.id == id).unwrap()
    };
    assert_eq!(end.len(), 2);
    let row = &of(end, p);
    assert_eq!(row.people, sorted(vec![lan, me]));
    assert_eq!(row.speakers, [person(lan)]);
    assert_eq!((row.turn_count, row.latest.unwrap().id), (3, last));
    assert_eq!(row.chapters, [f.chapters[0], f.chapters[2]]);
    let mark = |row: &PropositionSummary, who| {
        let found = row.marks.iter().find(|(w, _)| *w == person(who));
        found.map(|(_, verdict)| *verdict)
    };
    assert_eq!(mark(row, me), Some(Verdict::Known));

    // Tới 20.3 mẹ còn tin lời nói dối; tới 20.1 mẹ chưa biết có câu hỏi.
    let scene = |scene_id| ReadingPlace {
        chapter_id: None,
        scene_id: Some(scene_id),
    };
    let there = f.summaries(Filter::default(), scene(f.s20_3)).unwrap();
    assert_eq!(mark(&of(there, p), me), Some(Verdict::Wrong));
    let there = f.summaries(Filter::default(), scene(f.s20_3)).unwrap();
    let unborn = of(there, other);
    assert_eq!((unborn.turn_count, unborn.marks), (0, vec![]));
    let first = f.summaries(Filter::default(), scene(f.s20_1)).unwrap();
    assert_eq!(mark(&of(first, p), me), None);
    // Dấu khớp bảng cắt ở cùng chỗ, bộ lọc khớp dấu.
    let wrong = |at| {
        let standing = Some((person(me), Standing::Wrong));
        let filter = Filter {
            standing,
            ..Filter::default()
        };
        let found = f.summaries(filter, at).unwrap();
        found.iter().map(|s| s.proposition.id).collect::<Vec<_>>()
    };
    assert_eq!(wrong(scene(f.s20_3)), [p]);
    assert!(wrong(ReadingPlace::default()).is_empty());
    rejects(f.summaries(Filter::default(), scene(lan)), "scene_id");
    f.timeline_off.replace(true);
    assert_eq!(
        code(f.summaries(Filter::default(), scene(f.s20_3))),
        "module.off"
    );
}

/// Dấu ở cuối truyện khớp bảng của từng mệnh đề, kể cả khi có mệnh đề đóng sớm.
#[test]
fn marks_stop_at_an_earlier_closing() {
    let f = Story::new();
    let me = f.profile("Mẹ");
    let p = f.pot();
    set_final(&f.vault, f.context, p, f.answer(p, "Dũng"), true).unwrap();
    f.create(p, &f.evidence(person(me))).unwrap();
    let at = ClosingPlace {
        chapter_id: f.chapters[0],
        scene_id: None,
    };
    let options = ClosingOptions::default();
    close_proposition(
        &f.vault,
        &f,
        f.context,
        p,
        at,
        ClosingKind::LeftOpen,
        options,
        5,
    )
    .unwrap();
    let to_end = ReadingPlace {
        chapter_id: Some(f.chapters[2]),
        scene_id: None,
    };
    for at in [ReadingPlace::default(), to_end] {
        let marks = &f.summaries(Filter::default(), at).unwrap()[0].marks;
        assert!(marks.iter().all(|(_, v)| *v != Verdict::Known), "{marks:?}");
    }
}

/// 1.000 mệnh đề, mỗi mệnh đề hai lượt: đọc mạch kể một lần.
#[test]
fn a_thousand_propositions_read_the_narrative_once() {
    let f = Story::new();
    let (lan, me) = (f.profile("Lan"), f.profile("Mẹ"));
    let one = f.pot();
    f.create(one, &f.witness(person(lan))).unwrap();
    f.create(one, &f.say(one, lan, me)).unwrap();
    let turns = f.ids(one);
    // Nhân bản hàng: tạo từng mệnh đề qua lệnh thì phép kiểm trùng câu hỏi là bậc hai.
    f.vault
        .write(DbFile::Workspace, |tx| {
            let columns = |table: &str| -> Result<Vec<String>, AppError> {
                Ok(tx
                    .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))?
                    .query_map([], |r| r.get(0))?
                    .collect::<Result<_, _>>()?)
            };
            let tables = [
                ("objects", "object_id"),
                ("prop_propositions", "proposition_id"),
                ("prop_answers", "proposition_id"),
                ("prop_turns", "proposition_id"),
            ];
            for i in 1..1000_i64 {
                let id = Uuid::new_v4();
                for (table, key) in tables {
                    let names = columns(table)?;
                    let picked: Vec<_> = names
                        .iter()
                        .map(|n| match n.as_str() {
                            n if n == key => "?1".to_owned(),
                            "question" => format!("'Câu {i}?'"),
                            "turn_id" => "CAST(substr(?1,1,15)||substr(turn_id,16,1) AS BLOB)".to_owned(),
                            n => n.to_owned(),
                        })
                        .collect();
                    tx.prepare_cached(&format!(
                        "INSERT INTO {table}({}) SELECT {} FROM {table} WHERE {key}=?2",
                        names.join(","),
                        picked.join(",")
                    ))?
                    .execute(params![id.as_bytes(), one.as_bytes()])?;
                }
                for turn in &turns {
                    tx.prepare_cached(
                        "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, is_reader,
                             role_code, reaction_code)
                         SELECT CAST(substr(?1,1,15)||substr(turn_id,16,1) AS BLOB), subject_id, subject_kind,
                             is_reader, role_code, reaction_code
                         FROM prop_turn_people WHERE turn_id=?2",
                    )?
                    .execute(params![id.as_bytes(), turn.as_bytes()])?;
                }
            }
            Ok(())
        })
        .unwrap();
    f.units_calls.set(0);
    let list = f
        .summaries(Filter::default(), ReadingPlace::default())
        .unwrap();
    assert_eq!((list.len(), f.units_calls.get()), (1000, 1));
    assert!(
        list.iter()
            .all(|s| s.turn_count == 2 && s.people.len() == 2)
    );
}

// Nghiệm thu P-U14 ca 5: danh sách trả chỗ đóng thật dù «Tính tới» đứng trước hay sau chỗ đó, mệnh đề đang mở thì trống.
#[test]
fn the_list_says_where_each_question_was_closed() {
    let f = Story::new();
    let p = f.pot();
    let open = f.proposition("Khác?", None, &["A"]);
    close_proposition(
        &f.vault,
        &f,
        f.context,
        p,
        ClosingPlace {
            chapter_id: f.chapters[1],
            scene_id: None,
        },
        ClosingKind::LeftOpen,
        ClosingOptions::default(),
        5,
    )
    .unwrap();
    let closings = |chapter_id| {
        let at = ReadingPlace {
            chapter_id,
            scene_id: None,
        };
        let list = f.summaries(Filter::default(), at).unwrap();
        [p, open].map(|id| {
            let row = list.iter().find(|s| s.proposition.id == id).unwrap();
            row.closing.clone()
        })
    };
    let closed = |reopen| ListedClosing {
        chapter: Some(f.chapters[1]),
        scene: None,
        reopen,
    };
    for at in [None, Some(f.chapters[0]), Some(f.chapters[2])] {
        assert_eq!(closings(at), [Some(closed(vec![])), None]);
    }
    set_final(&f.vault, f.context, p, f.answer(p, "Dũng"), true).unwrap();
    let changed = closed(vec![ReopenReason::FinalChanged]);
    assert_eq!(closings(Some(f.chapters[0])), [Some(changed), None]);
}

// Nghiệm thu P-U14 ca 6: danh sách biết số lượt mất cảnh tác giả chưa ẩn, không lẫn với số lượt đang tính.
#[test]
fn the_list_counts_turns_that_lost_their_scene() {
    let f = Story::new();
    let p = f.pot();
    let in_scene = f.witness(TurnSubject::Reader).in_scene(Some(f.s20_3));
    let lost: Vec<_> = (0..2).map(|_| f.create(p, &in_scene).unwrap()).collect();
    f.create(p, &f.evidence(TurnSubject::Reader)).unwrap();
    let other = f.proposition("Khác?", None, &["A"]);
    let counts = || {
        let list = f
            .summaries(Filter::default(), ReadingPlace::default())
            .unwrap();
        [p, other].map(|id| {
            let row = list.iter().find(|s| s.proposition.id == id).unwrap();
            (row.turn_count, row.lost_turn_count)
        })
    };
    assert_eq!(counts(), [(3, 0), (0, 0)]);
    f.notify_scene(f.s20_3, Some(true), None).unwrap();
    assert_eq!(counts(), [(1, 2), (0, 0)]);
    set_orphan_hidden(&f.vault, f.context, lost[0], true, 20).unwrap();
    assert_eq!(counts(), [(1, 1), (0, 0)]);
    // Lượt tác giả tự tắt vẫn nằm ở dải của trang mệnh đề nên vẫn đếm.
    f.hide(p, lost[1], true).unwrap();
    assert_eq!(counts(), [(1, 1), (0, 0)]);
    f.notify_scene(f.s20_3, Some(false), None).unwrap();
    assert_eq!(counts(), [(2, 0), (0, 0)]);
}
