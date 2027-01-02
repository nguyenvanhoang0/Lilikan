//! Nghiệm thu P-M91: đóng tại một chỗ, gợi ý đóng, báo cần mở lại và Hoàn tác.
use super::super::orphans::archive_prop;
use super::*;
use ClosingKind::{Irrelevant, LeftOpen, Resolved};

type Place = (ChapterId, Uuid);

/// Truyện của Mục tiêu. Chương thứ hai của bộ thử là Chương 22, Chương thứ ba là Chương 23.
/// Sự thật là Dũng. Lan, Minh, Độc giả chứng kiến ở 20.1.
struct Pot {
    c: Case,
    s22_3: Place,
    s22_4: Place,
    s23_1: Place,
}

fn grades(suggestion: ClosingSuggestion) -> Vec<(TurnSubject, Grade)> {
    let ClosingSuggestion::Open(lacking) = suggestion else {
        panic!("not open: {suggestion:?}")
    };
    lacking
}
fn placed(record: &Option<ClosingRecord>) -> Closing {
    let Some(ClosingRecord::Placed(closing)) = record else {
        panic!("not placed: {record:?}")
    };
    closing.clone()
}
fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code
}
fn at(place: Place) -> ClosingPlace {
    ClosingPlace {
        chapter_id: place.0,
        scene_id: Some(place.1),
    }
}
fn whole(chapter_id: ChapterId) -> ClosingPlace {
    ClosingPlace {
        chapter_id,
        scene_id: None,
    }
}
const NO_READER: ClosingOptions = ClosingOptions {
    count_reader: false,
    count_lucky: true,
};
const NO_LUCK: ClosingOptions = ClosingOptions {
    count_reader: true,
    count_lucky: false,
};

impl Pot {
    /// Chưa có lượt nào.
    fn empty() -> Self {
        let c = Case::new();
        c.mark(c.t, false);
        c.mark(c.d, true);
        let [_, ch22, ch23] = c.s.chapters;
        let scene = |chapter| (chapter, c.s.scene(Some(chapter)));
        Self {
            s22_3: scene(ch22),
            s22_4: scene(ch22),
            s23_1: scene(ch23),
            c,
        }
    }
    fn known() -> Self {
        let p = Self::empty();
        p.witness(&[person(p.c.lan), person(p.c.minh), Reader]);
        p
    }
    /// Thêm lời dối của Minh ở 20.3: Ông lão tin sai.
    fn wrong() -> Self {
        let p = Self::known();
        p.lie();
        p
    }
    fn witness(&self, to: &[TurnSubject]) {
        self.c
            .s
            .create(
                self.c.p,
                &TurnContent {
                    to: to.iter().copied().map(silent).collect(),
                    ..self.c.s.witness(Reader)
                },
            )
            .unwrap();
    }
    fn lie(&self) -> Uuid {
        let place = (self.c.s.chapters[0], self.c.s.s20_3);
        self.put(
            place,
            self.c.speech(self.c.minh, self.c.old, answer(self.c.m)),
        )
    }
    fn put(&self, (chapter_id, scene): Place, r: TurnContent) -> Uuid {
        self.put_in(self.c.p, chapter_id, Some(scene), r)
    }
    fn put_in(
        &self,
        p: Uuid,
        chapter_id: ChapterId,
        scene_id: Option<Uuid>,
        r: TurnContent,
    ) -> Uuid {
        let r = TurnContent {
            ..r.in_chapter(chapter_id).in_scene(scene_id)
        };
        self.c.s.create(p, &r).unwrap()
    }
    /// Ông lão thấy bằng chứng, thành Biết.
    fn proof(&self, place: Place) -> Uuid {
        self.put(place, self.c.s.evidence(person(self.c.old)))
    }
    fn suggest_as(
        &self,
        place: ClosingPlace,
        options: ClosingOptions,
    ) -> Result<ClosingSuggestion, AppError> {
        let s = &self.c.s;
        s.vault.write(DbFile::Workspace, |tx| {
            suggest_closing(tx, s, s.context, self.c.p, place, options)
        })
    }
    fn suggest(&self, place: Place) -> ClosingSuggestion {
        self.suggest_as(at(place), ClosingOptions::default())
            .unwrap()
    }
    fn close_as(
        &self,
        p: Uuid,
        place: ClosingPlace,
        kind: ClosingKind,
        options: ClosingOptions,
        now: i64,
    ) -> Result<Option<ClosingRecord>, AppError> {
        let s = &self.c.s;
        close_proposition(&s.vault, s, s.context, p, place, kind, options, now)
    }
    fn close(&self, place: Place, kind: ClosingKind) -> Result<Option<ClosingRecord>, AppError> {
        self.close_as(self.c.p, at(place), kind, ClosingOptions::default(), 20)
    }
    fn reopen(&self) -> Option<ClosingRecord> {
        reopen_proposition(&self.c.s.vault, self.c.s.context, self.c.p).unwrap()
    }
    fn keep(&self) -> Result<Option<ClosingRecord>, AppError> {
        keep_closed(&self.c.s.vault, self.c.s.context, self.c.p)
    }
    fn restore(
        &self,
        previous: Option<ClosingRecord>,
        seen: Option<ClosingRecord>,
    ) -> Result<(), AppError> {
        let s = &self.c.s;
        restore_closing(&s.vault, s, s.context, self.c.p, previous, seen)
    }
    /// Mỗi lần đọc còn đối chiếu với danh sách: nhãn ở hai nơi không được khác nhau (P-U14 ca 5).
    fn state(&self) -> Option<ClosingState> {
        let s = &self.c.s;
        let (state, list) = s
            .vault
            .write(DbFile::Workspace, |tx| {
                let (filter, at) = (Filter::default(), ReadingPlace::default());
                Ok((
                    closing_state(tx, s, s.context, self.c.p)?,
                    list_summaries(tx, s, s.context, &filter, at)?,
                ))
            })
            .unwrap();
        if let Some(row) = list.into_iter().find(|row| row.proposition.id == self.c.p) {
            let expected = state.as_ref().and_then(|state| match &state.record {
                ClosingRecord::Unplaced => None,
                ClosingRecord::Placed(closing) => Some(ListedClosing {
                    chapter: closing.chapter,
                    scene: closing.scene,
                    reopen: state.reopen.clone(),
                }),
            });
            assert_eq!(row.closing, expected);
        }
        state
    }
    fn closed(&self) -> ClosingState {
        self.state().unwrap()
    }
    fn why(&self) -> Vec<ReopenReason> {
        self.closed().reopen
    }
    fn records(&self) -> i64 {
        self.c
            .s
            .vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row("SELECT count(*) FROM prop_closings", [], |r| r.get(0))?)
            })
            .unwrap()
    }
    fn saved_chapter(&self) -> ChapterId {
        self.c
            .s
            .vault
            .read(DbFile::Workspace, |c| {
                Ok(
                    c.query_row("SELECT chapter_id FROM prop_closings", [], |r| {
                        r.get(0).map(ChapterId::from_bytes)
                    })?,
                )
            })
            .unwrap()
    }
    /// Đổi đáp án cuối sang Minh, hoặc về Dũng.
    fn truth_is_minh(&self, on: bool) {
        self.c.mark(self.c.d, !on);
        self.c.mark(self.c.m, on);
    }
    fn fresh(self) -> Self {
        let s = self.c.s.reopen();
        Self {
            c: Case { s, ..self.c },
            ..self
        }
    }
    /// Đặt lại thứ tự cảnh rồi báo như Timeline sau khi dời.
    fn put_before(&self, moved: Place, before: Place) {
        {
            let mut placed = self.c.s.placed.borrow_mut();
            placed.retain(|(id, _)| *id != moved.1);
            let i = placed.iter().position(|(id, _)| *id == before.1).unwrap();
            placed.insert(i, (moved.1, Some(before.0)));
        }
        self.c.s.notify_scene(moved.1, None, None).unwrap();
    }
    fn old_held(&self) -> Held {
        self.c.table().last(self.c.old).held
    }
}

// Nghiệm thu P-M91: 1.
#[test]
fn goal_survives_restart() {
    let p = Pot::wrong().fresh();
    assert_eq!(
        grades(p.suggest(p.s22_4)),
        [(person(p.c.old), Grade::Wrong)]
    );
    p.close(p.s22_4, LeftOpen).unwrap();
    let before = p.c.table();
    let p = p.fresh();
    let late = p.proof(p.s23_1);
    let p = p.fresh();
    assert_eq!(p.c.table(), before);
    let state = p.closed();
    assert_eq!(state.ignored_turns, [late]);
    assert_eq!(state.reopen, []);
    let record = placed(&Some(state.record));
    assert_eq!(
        (record.chapter, record.scene, record.kind, record.closed_at),
        (Some(p.s22_4.0), Some(p.s22_4.1), LeftOpen, 20)
    );
    p.truth_is_minh(true);
    let p = p.fresh();
    assert_eq!(p.why(), [ReopenReason::FinalChanged]);
    assert!(p.c.s.get(p.c.p).unwrap().closed);
    assert_eq!(p.closed().ignored_turns, [late]);
}

// Nghiệm thu P-M91: 1, tập nhiều đáp án cuối không phụ thuộc thứ tự đánh dấu.
#[test]
fn several_finals_are_a_set() {
    for flip in [false, true] {
        let p = Pot::known();
        p.c.mark(p.c.d, false);
        let mut ids = [p.c.d, p.c.m, p.c.t];
        ids.sort();
        if flip {
            ids.reverse()
        }
        for id in ids {
            p.c.mark(id, true)
        }
        p.close(p.s22_4, Resolved).unwrap();
        let saved: String =
            p.c.s
                .vault
                .read(DbFile::Workspace, |c| {
                    Ok(c.query_row("SELECT final_answers FROM prop_closings", [], |r| r.get(0))?)
                })
                .unwrap();
        ids.sort();
        assert_eq!(saved, serde_json::to_string(&ids).unwrap());
        assert_eq!(p.why(), []);
    }
}

// Nghiệm thu P-M91: 2.
#[test]
fn suggestion_stops_at_the_place() {
    let p = Pot::wrong();
    p.proof(p.s22_4);
    assert_eq!(
        grades(p.suggest(p.s22_3)),
        [(person(p.c.old), Grade::Wrong)]
    );
    assert_eq!(p.suggest(p.s22_4), ClosingSuggestion::Close(Resolved));
}

// Nghiệm thu P-M91: 2, người tham gia là thành viên cả khi chưa có lượt nào.
#[test]
fn participants_count_before_any_turn() {
    let p = Pot::empty();
    add_participant(&p.c.s.vault, &p.c.s, p.c.s.context, p.c.p, p.c.lan, "asker").unwrap();
    assert_eq!(
        grades(p.suggest(p.s22_4)),
        [(person(p.c.lan), Grade::Unknown), (Reader, Grade::Unknown)]
    );
    // Người chỉ xuất hiện sau chỗ hỏi chưa phải thành viên.
    p.proof(p.s23_1);
    assert_eq!(grades(p.suggest(p.s22_4)).len(), 2);
}

// Nghiệm thu P-M91: 3.
#[test]
fn negative_answer_is_partial() {
    let p = Pot::known();
    let place = (p.c.s.chapters[0], p.c.s.s20_3);
    p.put(place, p.c.speech(p.c.lan, p.c.old, negative(p.c.m)));
    assert_eq!(p.c.table().last(p.c.old).verdict, Partial);
    let partial = ClosingKind::Partial;
    assert_eq!(p.suggest(p.s22_4), ClosingSuggestion::Close(partial));
    rejects(p.close(p.s22_4, Resolved), "kind");
    p.close(p.s22_4, partial).unwrap();
    assert_eq!(placed(&Some(p.closed().record)).kind, partial);
}

// Nghiệm thu P-M91: 3, nghi đúng cũng là một phần, nghi sai là sai.
#[test]
fn doubt_follows_its_answer() {
    for (held, right) in [(true, true), (false, false)] {
        let p = Pot::known();
        let said = answer(if held { p.c.d } else { p.c.m });
        p.put(
            p.s22_3,
            TurnContent {
                to: vec![hears(p.c.old, Reaction::Doubt)],
                ..p.c.speech(p.c.lan, p.c.old, said)
            },
        );
        let expected = if right {
            ClosingSuggestion::Close(ClosingKind::Partial)
        } else {
            ClosingSuggestion::Open(vec![(person(p.c.old), Grade::Wrong)])
        };
        assert_eq!(p.suggest(p.s22_4), expected);
    }
}

// Nghiệm thu P-M91: 4.
#[test]
fn reader_is_optional() {
    let p = Pot::empty();
    p.witness(&[person(p.c.lan), person(p.c.minh)]);
    assert_eq!(grades(p.suggest(p.s22_4)), [(Reader, Grade::Unknown)]);
    assert_eq!(
        p.suggest_as(at(p.s22_4), NO_READER).unwrap(),
        ClosingSuggestion::Close(Resolved)
    );
    rejects(p.close(p.s22_4, Resolved), "kind");
    p.close_as(p.c.p, at(p.s22_4), Resolved, NO_READER, 20)
        .unwrap();
}

// Nghiệm thu P-M91: 5.
#[test]
fn right_for_the_wrong_reason_is_optional() {
    let p = Pot::empty();
    p.witness(&[person(p.c.minh), Reader]);
    // Lan nói bừa mà đúng, Ông lão tin theo.
    p.put(p.s22_3, p.c.speech(p.c.lan, p.c.old, answer(p.c.d)));
    assert_eq!(p.c.table().last(p.c.old).verdict, RightForWrongReason);
    assert_eq!(p.suggest(p.s22_4), ClosingSuggestion::Close(Resolved));
    assert_eq!(
        grades(p.suggest_as(at(p.s22_4), NO_LUCK).unwrap()),
        [(person(p.c.old), Grade::Unknown)]
    );
    rejects(
        p.close_as(p.c.p, at(p.s22_4), Resolved, NO_LUCK, 20),
        "kind",
    );
}

// Nghiệm thu P-M91: 6.
#[test]
fn pretending_does_not_lower_the_grade() {
    let p = Pot::known();
    p.put(
        p.s22_3,
        TurnContent {
            kind: Pretend,
            to: vec![silent(person(p.c.minh))],
            ..p.c.speech(p.c.lan, p.c.minh, answer(p.c.m))
        },
    );
    assert_eq!(p.c.table().last(p.c.lan).shown, answer(p.c.m));
    assert_eq!(p.suggest(p.s22_4), ClosingSuggestion::Close(Resolved));
}

// Nghiệm thu P-M91: 7.
#[test]
fn no_final_answer() {
    let p = Pot::known();
    p.c.mark(p.c.d, false);
    assert_eq!(p.suggest(p.s22_4), ClosingSuggestion::Unavailable);
    rejects(p.close(p.s22_4, Resolved), "kind");
    p.close(p.s22_4, LeftOpen).unwrap();
    let state = p.closed();
    assert_eq!(placed(&Some(state.record)).final_answers.len(), 0);
    assert_eq!(state.reopen, []);
    p.c.mark(p.c.d, true);
    assert_eq!(p.why(), [ReopenReason::FinalChanged]);
}

// Nghiệm thu P-M91: 7, chưa có thành viên cũng không gợi ý.
#[test]
fn no_member() {
    let p = Pot::empty();
    assert_eq!(
        p.suggest_as(at(p.s22_4), NO_READER).unwrap(),
        ClosingSuggestion::Unavailable
    );
}

// Nghiệm thu P-M91: 8.
#[test]
fn refused_kind_writes_nothing() {
    let p = Pot::wrong();
    for kind in [Resolved, ClosingKind::Partial] {
        rejects(p.close(p.s22_4, kind), "kind");
    }
    assert_eq!(p.state(), None);
    assert_eq!(p.records(), 0);
    assert!(!p.c.s.get(p.c.p).unwrap().closed);
    // Đang đóng thì bản ghi cũ còn nguyên.
    p.close(p.s22_4, Irrelevant).unwrap();
    let before = p.state();
    rejects(p.close(p.s22_4, Resolved), "kind");
    assert_eq!(p.state(), before);
}

// Nghiệm thu P-M91: 9.
#[test]
fn turns_at_the_place_still_count() {
    let p = Pot::wrong();
    let same = p.proof(p.s22_4);
    let late = p.put(p.s23_1, p.c.speech(p.c.minh, p.c.mom, answer(p.c.m)));
    p.close(p.s22_4, Resolved).unwrap();
    let table = p.c.table();
    assert_eq!(table.steps.last().unwrap().turn_id, Some(same));
    assert!(!table.people.contains(&person(p.c.mom)));
    assert_eq!(p.closed().ignored_turns, [late]);
    // Lượt đang tắt vốn không tính, không phải do đóng.
    p.c.s.hide(p.c.p, late, true).unwrap();
    assert!(p.closed().ignored_turns.is_empty());
}

// Nghiệm thu P-G09 ca 7: mọi việc cùng cảnh với chỗ đóng đều tính.
#[test]
fn every_turn_at_the_closing_place_counts() {
    let p = Pot::known();
    let lie = p.put(p.s22_4, p.c.speech(p.c.minh, p.c.old, answer(p.c.m)));
    let proof = p.proof(p.s22_4);
    let told = p.put(p.s22_4, p.c.speech(p.c.old, p.c.mom, answer(p.c.d)));
    let late = p.put(p.s23_1, p.c.speech(p.c.minh, p.c.mom, answer(p.c.m)));
    p.close(p.s22_4, Resolved).unwrap();
    let steps = p.c.table().steps;
    let counted: Vec<_> = steps.iter().filter_map(|step| step.turn_id).collect();
    assert_eq!(counted[1..], [lie, proof, told]);
    assert_eq!(p.closed().ignored_turns, [late]);
}

// Nghiệm thu P-M91: 10.
#[test]
fn implied_turns_stop_on_both_sides() {
    let p = Pot::wrong();
    let s = &p.c.s;
    let q = s.proposition("Bóng?", None, &["Dũng", "Không"]);
    let before = p.c.table();
    let implied = p.put_in(
        q,
        p.s23_1.0,
        Some(p.s23_1.1),
        TurnContent {
            implication: Some(Implication {
                proposition_id: p.c.p,
                answer_id: p.c.t,
            }),
            ..s.say(q, p.c.worker, p.c.mom)
        },
    );
    let open = p.c.table();
    assert_eq!(open.last(p.c.mom).held, answer(p.c.t));

    p.close_as(q, at(p.s22_4), LeftOpen, ClosingOptions::default(), 20)
        .unwrap();
    assert_eq!(p.c.table(), before);
    assert_eq!(p.c.read(q).steps.len(), 0);
    // Gợi ý của P vẫn theo chỗ đóng của Q.
    assert_eq!(grades(p.suggest(p.s23_1)).len(), 1);

    reopen_proposition(&s.vault, s.context, q).unwrap();
    assert_eq!(p.c.table(), open);
    p.close(p.s22_4, LeftOpen).unwrap();
    assert_eq!(p.c.table(), before);
    let source = p.c.read(q);
    assert_eq!(source.steps[0].turn_id, Some(implied));
    assert_eq!(source.label(0).implied, None);
    assert!(p.closed().ignored_turns.is_empty());
}

// Nghiệm thu P-M91: 11.
#[test]
fn moving_a_scene_recounts() {
    let p = Pot::wrong();
    let late = p.proof(p.s23_1);
    p.close(p.s22_4, LeftOpen).unwrap();
    assert_eq!(p.closed().ignored_turns, [late]);
    p.put_before(p.s23_1, p.s22_4);
    assert!(p.closed().ignored_turns.is_empty());
    assert_eq!(p.old_held(), Held::Truth);
    // Dời cảnh của chỗ đóng thì chỗ đóng đi theo.
    p.put_before(p.s22_4, (p.s22_3.0, p.s22_3.1));
    p.put_before(p.s23_1, (p.c.s.chapters[2], p.c.s.s22_2));
    assert_eq!(p.closed().ignored_turns, [late]);
    assert_eq!(p.old_held(), answer(p.c.m));
    assert_eq!(p.why(), []);
}

// Nghiệm thu P-M91: 12.
#[test]
fn changing_the_truth_back_clears_the_notice() {
    let p = Pot::known();
    p.close(p.s22_4, Resolved).unwrap();
    p.truth_is_minh(true);
    assert_eq!(p.why(), [ReopenReason::FinalChanged]);
    p.truth_is_minh(false);
    assert_eq!(p.why(), []);
}

// Nghiệm thu P-M91: 13.
#[test]
fn rewording_is_not_a_change() {
    let p = Pot::known();
    p.close(p.s22_4, Resolved).unwrap();
    revise_answer(&p.c.s.vault, p.c.s.context, p.c.p, p.c.d, "Dũng con", 30).unwrap();
    assert_eq!(p.why(), []);
}

// Nghiệm thu P-M91: 14.
#[test]
fn lost_place_counts_every_turn() {
    let p = Pot::wrong();
    let late = p.proof(p.s23_1);
    p.close(p.s22_4, LeftOpen).unwrap();
    let before = p.closed();
    let lost = |p: &Pot| {
        let state = p.closed();
        assert_eq!(state.reopen, [ReopenReason::PlaceLost]);
        assert!(state.ignored_turns.is_empty());
        assert_eq!(p.old_held(), Held::Truth);
        assert!(p.c.s.get(p.c.p).unwrap().closed);
    };
    p.c.s.chapter_change(1, true);
    lost(&p);
    p.c.s.chapter_change(1, false);
    assert_eq!(p.closed(), before);
    p.c.s.notify_scene(p.s22_4.1, Some(true), None).unwrap();
    lost(&p);
    p.c.s.notify_scene(p.s22_4.1, Some(false), None).unwrap();
    assert_eq!(p.closed(), before);
    assert_eq!(before.ignored_turns, [late]);
    // Cảnh bị gỡ khỏi Chương không còn vị trí kể.
    p.c.s.place(p.s22_4.1, None);
    lost(&p);
}

// Nghiệm thu P-M91: 15.
#[test]
fn keep_then_reopen() {
    let p = Pot::known();
    let late = p.proof(p.s23_1);
    p.close(p.s22_4, Resolved).unwrap();
    let before = placed(&Some(p.closed().record));
    p.truth_is_minh(true);
    let previous = p.keep().unwrap();
    assert_eq!(placed(&previous), before);
    assert_eq!(p.why(), []);
    assert_eq!(
        placed(&Some(p.closed().record)),
        Closing {
            final_answers: [p.c.m].into(),
            ..before
        }
    );
    p.reopen();
    assert_eq!(p.state(), None);
    assert_eq!(p.records(), 0);
    assert!(!p.c.s.get(p.c.p).unwrap().closed);
    assert_eq!(p.c.table().steps.last().unwrap().turn_id, Some(late));
    assert_eq!(p.reopen(), None);
    assert_eq!(code(p.keep()), "conflict.state");
}

// Nghiệm thu P-M91: 16.
#[test]
fn closing_again() {
    let p = Pot::known();
    let close = |place, kind, now| {
        p.close_as(p.c.p, at(place), kind, ClosingOptions::default(), now)
            .unwrap();
        placed(&Some(p.closed().record))
    };
    let first = close(p.s22_4, Resolved, 20);
    assert_eq!(close(p.s22_4, Resolved, 21), first);
    let kind = close(p.s22_4, LeftOpen, 22);
    assert_eq!((kind.kind, kind.closed_at), (LeftOpen, 22));
    let place = close(p.s22_3, LeftOpen, 23);
    assert_eq!((place.scene, place.closed_at), (Some(p.s22_3.1), 23));
    p.truth_is_minh(true);
    assert_eq!(p.why(), [ReopenReason::FinalChanged]);
    let truth = close(p.s22_3, LeftOpen, 24);
    assert_eq!((truth.final_answers, truth.closed_at), ([p.c.m].into(), 24));
    assert_eq!(p.why(), []);
    assert_eq!(p.records(), 1);
}

// Nghiệm thu P-M91: 17, kho dừng ở migration trước phiếu này rồi nâng cấp.
#[test]
fn closed_before_this_version() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 3).unwrap();
    let s = Story::in_vault(dir, old);
    let id = s.old_proposition("Ai?", None, &["Dũng", "Minh"]);
    let lan = s.profile("Lan");
    s.old_evidence(id, 1, lan);
    s.sql("UPDATE prop_propositions SET status='closed', closed_reason='author'");
    let s = s.reopen();
    let read = |s: &Story| {
        s.vault
            .write(DbFile::Workspace, |tx| {
                Ok((
                    closing_state(tx, s, s.context, id)?.unwrap(),
                    answer_table(tx, s, s.context, id)?.steps.len(),
                ))
            })
            .unwrap()
    };
    let expected = ClosingState {
        record: ClosingRecord::Unplaced,
        ignored_turns: vec![],
        still_wrong: vec![],
        reopen: vec![],
    };
    assert_eq!(read(&s), (expected.clone(), 1));
    set_final(&s.vault, s.context, id, s.answer(id, "Dũng"), true).unwrap();
    s.chapter_change(1, true);
    assert_eq!(read(&s), (expected.clone(), 1));
    // Đóng lại có chỗ rồi Hoàn tác thì về đúng kiểu đóng cũ.
    let previous = close_proposition(
        &s.vault,
        &s,
        s.context,
        id,
        whole(s.chapters[0]),
        LeftOpen,
        ClosingOptions::default(),
        20,
    )
    .unwrap();
    let (state, steps) = read(&s);
    assert_eq!((state.ignored_turns.len(), steps), (1, 0));
    restore_closing(&s.vault, &s, s.context, id, previous, Some(state.record)).unwrap();
    assert_eq!(read(&s), (expected, 1));
}

// Nghiệm thu P-M91: 18.
#[test]
fn off_or_archived_is_read_only() {
    let p = Pot::known();
    p.close(p.s22_4, Resolved).unwrap();
    let state = p.closed();
    let refused = |expected: &str| {
        let record = Some(state.record.clone());
        let (vault, ctx) = (&p.c.s.vault, p.c.s.context);
        assert_eq!(code(p.close(p.s22_3, LeftOpen)), expected);
        assert_eq!(code(reopen_proposition(vault, ctx, p.c.p)), expected);
        assert_eq!(code(p.keep()), expected);
        assert_eq!(code(p.restore(None, record)), expected);
        assert_eq!(code(set_closed(vault, ctx, p.c.p, false)), expected);
        assert_eq!(p.closed(), state);
        assert_eq!(p.suggest(p.s22_4), ClosingSuggestion::Close(Resolved));
    };
    feature(&p.c.s.vault, p.c.s.story, "wiki.prop", false);
    refused("module.off");
    feature(&p.c.s.vault, p.c.s.story, "wiki.prop", true);
    archive_prop(&p.c.s, p.c.p, true);
    refused("notfound.object");
    archive_prop(&p.c.s, p.c.p, false);
    assert_eq!(p.closed(), state);
}

// Nghiệm thu P-M91: 19. Cảnh của chỗ đóng không có lượt nào.
#[test]
fn timeline_off_uses_the_chapter() {
    let p = Pot::wrong();
    let s22_5 = (p.s22_4.0, p.c.s.scene(Some(p.s22_4.0)));
    let same_chapter = p.put(s22_5, p.c.speech(p.c.lan, p.c.mom, answer(p.c.d)));
    let late = p.proof(p.s23_1);
    p.close(p.s22_4, LeftOpen).unwrap();
    assert_eq!(p.closed().ignored_turns, [same_chapter, late]);
    p.c.s.timeline_off.replace(true);
    assert_eq!(p.closed().ignored_turns, [late]);
    assert_eq!(p.why(), []);
    p.c.s.timeline_off.replace(false);
    p.c.s.place(p.s22_4.1, Some(p.c.s.chapters[0]));
    assert_eq!(p.saved_chapter(), p.c.s.chapters[0]);
    p.c.s.timeline_off.replace(true);
    assert_eq!(p.closed().ignored_turns, [same_chapter, late]);
    assert_eq!(p.why(), []);
}

// Nghiệm thu P-M91: 19, dời cảnh khi Timeline đang tắt thì tính lại lúc bật.
#[test]
fn recalculation_refreshes_the_chapter() {
    let p = Pot::known();
    p.close(p.s22_4, Resolved).unwrap();
    p.c.s.timeline_off.replace(true);
    p.c.s.place(p.s22_4.1, Some(p.c.s.chapters[2]));
    assert_eq!(p.saved_chapter(), p.s22_4.0);
    p.c.s.timeline_off.replace(false);
    p.c.s
        .vault
        .write(DbFile::Workspace, |tx| {
            p.c.s.hook().recalculate(tx, p.c.s.context, None, 30)
        })
        .unwrap();
    assert_eq!(p.saved_chapter(), p.c.s.chapters[2]);
}

// Nghiệm thu P-M91: 20.
#[test]
fn one_read_for_many_turns() {
    use rusqlite::trace::TraceEventCodes;
    thread_local! {static COUNT:Cell<usize>=const{Cell::new(0)};}
    let p = Pot::known();
    let s = &p.c.s;
    let people: Vec<_> = (0..100).map(|i| s.profile(&format!("N{i}"))).collect();
    p.close(p.s22_4, Resolved).unwrap();
    let measure = || {
        s.vault
            .write(DbFile::Workspace, |tx| {
                COUNT.set(0);
                s.units_calls.set(0);
                tx.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let place = at(p.s22_4);
                suggest_closing(tx, s, s.context, p.c.p, place, ClosingOptions::default())?;
                let suggested = COUNT.replace(0);
                let calls = s.units_calls.replace(0);
                let state = closing_state(tx, s, s.context, p.c.p)?.unwrap();
                tx.trace_v2(TraceEventCodes::empty(), None);
                assert_eq!((calls, s.units_calls.get()), (1, 1));
                Ok(((suggested, COUNT.get()), state.ignored_turns.len()))
            })
            .unwrap()
    };
    let (small, ignored) = measure();
    assert_eq!(ignored, 0);
    // Hai mươi mệnh đề nguồn đã đóng, mỗi mệnh đề có một lượt ngụ ý vào P.
    for i in 0..20 {
        let q = s.proposition(&format!("Q{i}?"), None, &["Dũng"]);
        let r = TurnContent {
            implication: Some(Implication {
                proposition_id: p.c.p,
                answer_id: p.c.d,
            }),
            ..s.say(q, people[i], people[i + 1])
        };
        s.create(q, &r).unwrap();
        p.close_as(q, at(p.s22_3), LeftOpen, ClosingOptions::default(), 20)
            .unwrap();
    }
    for i in 0..199 {
        let chapter = s.chapters[if i < 100 { 0 } else { 2 }];
        let r =
            p.c.speech(people[i % 100], people[(i + 1) % 100], answer(p.c.d));
        p.put((chapter, s.scene(Some(chapter))), r);
    }
    let (large, ignored) = measure();
    assert_eq!(ignored, 99);
    eprintln!("statement counts: {small:?} {large:?}");
    assert_eq!(large, small);
}

// Nghiệm thu P-M91: 21, sáu ca còn thiếu của P-M67 (báo cáo duyệt #987).
mod remaining_answer_cases {
    use super::*;

    fn implying(p: &Pot, said: TurnContent) -> TurnContent {
        TurnContent {
            implication: Some(Implication {
                proposition_id: p.c.p,
                answer_id: p.c.m,
            }),
            ..said
        }
    }
    /// Mệnh đề nguồn có sự thật là `truth`.
    fn source(p: &Pot, truth: &str) -> Uuid {
        let s = &p.c.s;
        let q = s.proposition("Bóng?", None, &["Dũng", "Không"]);
        set_final(&s.vault, s.context, q, s.answer(q, truth), true).unwrap();
        q
    }
    fn say_in(p: &Pot, q: Uuid, r: TurnContent) -> Uuid {
        p.put_in(q, p.s22_3.0, Some(p.s22_3.1), implying(p, r))
    }
    fn silent_propaganda(p: &Pot, r: TurnContent) -> TurnContent {
        TurnContent {
            kind: Propaganda,
            to: vec![silent(person(p.c.old))],
            ..r
        }
    }

    #[test]
    fn implied_propaganda_is_not_hard() {
        let p = Pot::known();
        let q = source(&p, "Dũng");
        say_in(&p, q, silent_propaganda(&p, p.c.s.say(q, p.c.lan, p.c.old)));
        let x = p.c.table().last(p.c.old);
        assert_eq!((x.held, x.level), (answer(p.c.m), Some(Level::Believe)));
    }
    #[test]
    fn implication_does_not_break_hard() {
        let p = Pot::known();
        let place = (p.c.s.chapters[0], p.c.s.s20_3);
        let said = p.c.speech(p.c.lan, p.c.old, answer(p.c.t));
        p.put(place, silent_propaganda(&p, said));
        let q = source(&p, "Dũng");
        say_in(&p, q, p.c.s.say(q, p.c.lan, p.c.old));
        let x = p.c.table().last(p.c.old);
        assert_eq!((x.held, x.level), (answer(p.c.t), Some(Level::Hard)));
    }
    #[test]
    fn implication_keeps_the_reaction() {
        for (reaction, held, level) in [
            (Reaction::Disbelieve, false, None),
            (Reaction::Doubt, true, Some(Level::Doubt)),
        ] {
            let p = Pot::known();
            let q = source(&p, "Dũng");
            say_in(
                &p,
                q,
                TurnContent {
                    to: vec![hears(p.c.old, reaction)],
                    ..p.c.s.say(q, p.c.lan, p.c.old)
                },
            );
            let x = p.c.table().last(p.c.old);
            let expected = if held { answer(p.c.m) } else { Held::Unknown };
            assert_eq!((x.held, x.level), (expected, level));
        }
    }
    #[test]
    fn false_line_is_not_deceiving_with_truth() {
        for (truth, implied) in [
            ("Dũng", Implied::Deceptive),
            ("Không", Implied::Unintentional),
        ] {
            let p = Pot::known();
            let q = source(&p, truth);
            // Lan biết sự thật của P. Lời chính là «Dũng».
            say_in(&p, q, p.c.s.say(q, p.c.lan, p.c.old));
            assert_eq!(p.c.read(q).label(0).implied, Some(implied));
        }
    }
    #[test]
    fn evidence_resets_shown_without_a_new_belief() {
        let p = Pot::known();
        p.put(
            p.s22_3,
            TurnContent {
                kind: Pretend,
                to: vec![silent(person(p.c.minh))],
                ..p.c.speech(p.c.lan, p.c.minh, answer(p.c.m))
            },
        );
        let pretending = p.c.table().last(p.c.lan);
        assert_eq!(
            (pretending.held, pretending.shown),
            (Held::Truth, answer(p.c.m))
        );
        p.put(p.s22_4, p.c.s.evidence(person(p.c.lan)));
        assert_eq!(p.c.table().last(p.c.lan).shown, Held::Truth);
    }
    #[test]
    fn hidden_source_turn_implies_nothing() {
        let p = Pot::known();
        let before = p.c.table();
        let q = source(&p, "Dũng");
        let id = say_in(&p, q, p.c.s.say(q, p.c.lan, p.c.old));
        assert_ne!(p.c.table(), before);
        p.c.s.hide(q, id, true).unwrap();
        assert_eq!(p.c.table(), before);
    }
}

// Nghiệm thu P-M91: 22.
#[test]
fn lucky_negative_is_partial() {
    let p = Pot::known();
    let place = (p.c.s.chapters[0], p.c.s.s20_3);
    // Anh thợ tin nhầm là Minh, rồi nói dối «không phải Minh» với Ông lão.
    p.put(place, p.c.speech(p.c.minh, p.c.worker, answer(p.c.m)));
    p.put(p.s22_3, p.c.speech(p.c.worker, p.c.old, negative(p.c.m)));
    p.put(p.s22_4, p.c.s.evidence(person(p.c.worker)));
    assert_eq!(p.c.table().last(p.c.old).verdict, RightForWrongReason);
    assert_eq!(
        p.suggest(p.s22_4),
        ClosingSuggestion::Close(ClosingKind::Partial)
    );
    assert_eq!(
        grades(p.suggest_as(at(p.s22_4), NO_LUCK).unwrap()),
        [(person(p.c.old), Grade::Unknown)]
    );
}

// Nghiệm thu P-M91: 23.
#[test]
fn whole_chapter_covers_later_scenes() {
    let p = Pot::wrong();
    let chapter = p.s22_4.0;
    p.c.s
        .placed
        .borrow_mut()
        .retain(|(_, c)| *c != Some(chapter));
    let close = |now| {
        p.close_as(
            p.c.p,
            whole(chapter),
            LeftOpen,
            ClosingOptions::default(),
            now,
        )
    };
    close(20).unwrap();
    let mut turns: Vec<_> = (0..3)
        .map(|_| {
            let scene = p.c.s.scene(Some(chapter));
            p.put(
                (chapter, scene),
                p.c.speech(p.c.lan, p.c.mom, answer(p.c.d)),
            )
        })
        .collect();
    let late = p.proof(p.s23_1);
    let counted = p.c.table().steps.into_iter().filter_map(|s| s.turn_id);
    assert_eq!(counted.skip(2).collect::<Vec<_>>(), turns);
    assert_eq!(p.closed().ignored_turns, [late]);
    assert_eq!(p.why(), []);
    // Gửi lại cùng Chương vẫn là cùng chỗ.
    close(30).unwrap();
    assert_eq!(placed(&Some(p.closed().record)).closed_at, 20);
    // Đóng ở cảnh đầu thì hai cảnh sau của Chương bị cắt, lượt gắn cả Chương vẫn tính.
    let general = p.put_in(
        p.c.p,
        chapter,
        None,
        p.c.speech(p.c.lan, p.c.mom, answer(p.c.d)),
    );
    let first = p.c.s.turn(p.c.p, turns[0]).scene.unwrap();
    p.close((chapter, first), LeftOpen).unwrap();
    turns.remove(0);
    turns.push(late);
    assert_eq!(p.closed().ignored_turns, turns);
    assert!(p.c.table().steps.iter().any(|s| s.turn_id == Some(general)));
}

// Nghiệm thu P-M91: 24.
#[test]
fn suggestion_ignores_its_own_closing() {
    let p = Pot::wrong();
    let s25_1 = (p.s23_1.0, p.c.s.scene(Some(p.s23_1.0)));
    p.proof(p.s23_1);
    p.close(p.s22_4, LeftOpen).unwrap();
    assert_eq!(grades(p.suggest(p.s22_4)).len(), 1);
    assert_eq!(p.suggest(s25_1), ClosingSuggestion::Close(Resolved));
    p.close(s25_1, Resolved).unwrap();
    assert!(p.closed().ignored_turns.is_empty());
}

// Nghiệm thu P-M91: 25.
#[test]
fn still_wrong_follows_old_turns() {
    let p = Pot::known();
    let lie = p.lie();
    p.close(p.s22_4, LeftOpen).unwrap();
    p.proof(p.s23_1);
    assert_eq!(p.closed().still_wrong, [person(p.c.old)]);
    let honest = TurnContent {
        ..p.c
            .speech(p.c.minh, p.c.old, answer(p.c.d))
            .in_scene(Some(p.c.s.s20_3))
    };
    p.c.s.update(p.c.p, lie, &honest).unwrap();
    assert_eq!(p.closed().still_wrong, []);
}

// Nghiệm thu P-M91: 26.
#[test]
fn set_closed_keeps_the_record() {
    let p = Pot::known();
    let set = |on| set_closed(&p.c.s.vault, p.c.s.context, p.c.p, on).unwrap();
    p.close(p.s22_4, Resolved).unwrap();
    let before = p.state();
    set(true);
    assert_eq!(p.state(), before);
    set(false);
    assert_eq!((p.state(), p.records()), (None, 0));
    set(true);
    assert_eq!(p.closed().record, ClosingRecord::Unplaced);
}

// Nghiệm thu P-M91: 27.
#[test]
fn undo_restores_the_exact_state() {
    let p = Pot::known();
    p.proof(p.s23_1);
    let opened = p.close(p.s22_4, Resolved).unwrap();
    assert_eq!(opened, None);
    p.truth_is_minh(true);
    let before = p.closed();
    let previous = p.reopen();
    p.restore(previous.clone(), None).unwrap();
    assert_eq!(p.closed(), before);
    assert_eq!(p.why(), [ReopenReason::FinalChanged]);
    // Một lượt đóng khác xen vào.
    p.reopen();
    p.close(p.s22_3, Irrelevant).unwrap();
    let other = p.closed();
    assert_eq!(code(p.restore(previous.clone(), None)), "conflict.state");
    assert_eq!(code(p.restore(None, previous)), "conflict.state");
    assert_eq!(p.closed(), other);
    // Hoàn tác giữ đóng, rồi Hoàn tác lần đóng về đang mở.
    p.truth_is_minh(false);
    let previous = p.keep().unwrap();
    let kept = Some(p.closed().record);
    p.restore(previous, kept).unwrap();
    assert_eq!(p.closed().record, other.record);
    p.restore(None, Some(other.record)).unwrap();
    assert_eq!((p.state(), p.records()), (None, 0));
}

// Nghiệm thu P-M91: 27, cảnh dời xen giữa không chặn Hoàn tác và Chương đi theo cảnh.
#[test]
fn undo_follows_a_moved_scene() {
    let p = Pot::known();
    let to = p.c.s.chapters[2];
    p.close(p.s22_4, Resolved).unwrap();
    let seen = Some(p.closed().record);
    p.c.s.place(p.s22_4.1, Some(to));
    p.restore(None, seen).unwrap();
    p.c.s.place(p.s22_4.1, Some(p.s22_4.0));
    p.close(p.s22_4, Resolved).unwrap();
    let previous = p.reopen();
    p.c.s.place(p.s22_4.1, Some(to));
    p.restore(previous, None).unwrap();
    assert_eq!(p.saved_chapter(), to);
}

// Nghiệm thu P-M91, Hợp đồng: chỗ không có thật hoặc trước điểm bắt đầu.
#[test]
fn refused_places() {
    let p = Pot::known();
    let s = &p.c.s;
    let [ch20, ch22, _] = s.chapters;
    let both = |place| {
        rejects(p.suggest_as(place, ClosingOptions::default()), "at");
        let closed = p.close_as(p.c.p, place, LeftOpen, ClosingOptions::default(), 20);
        rejects(closed, "at");
    };
    both(whole(ChapterId(Uuid::new_v4())));
    both(at((ch22, Uuid::new_v4())));
    both(at((ch22, s.s20_3)));
    both(at((ch22, s.scene(None))));
    s.cut.borrow_mut().push(p.s22_4.1);
    both(at(p.s22_4));
    s.cut.borrow_mut().clear();
    assert_eq!(p.records(), 0);
    // Mệnh đề bắt đầu ở 22.4: chỗ trước đó bị từ chối, cả Chương 22 thì chứa điểm bắt đầu.
    let late = create_proposition(
        &s.vault,
        s,
        s,
        &CreateProposition {
            op_id: OpId::new(),
            context_id: s.context,
            question: "Muộn?".into(),
            note: String::new(),
            answers: vec!["Có".into()],
            participants: vec![],
            start: place(Some(ch22), Some(p.s22_4.1)),
        },
        2,
    )
    .unwrap();
    let close = |place| p.close_as(late, place, LeftOpen, ClosingOptions::default(), 20);
    rejects(close(at(p.s22_3)), "at");
    rejects(close(whole(ch20)), "at");
    close(at(p.s22_4)).unwrap();
    close(whole(ch22)).unwrap();
    // Chương Lưu trữ không còn là chỗ để đóng.
    s.chapter_change(1, true);
    both(whole(ch22));
}

// Nghiệm thu P-M91, Hợp đồng: Timeline tắt chỉ nhận cả Chương hoặc đúng cảnh đang lưu.
#[test]
fn timeline_off_places() {
    let p = Pot::known();
    p.close(p.s22_4, Resolved).unwrap();
    p.c.s.timeline_off.replace(true);
    p.close(p.s22_4, Resolved).unwrap();
    assert_eq!(code(p.close(p.s22_3, LeftOpen)), "module.off");
    p.close_as(
        p.c.p,
        whole(p.s22_3.0),
        LeftOpen,
        ClosingOptions::default(),
        30,
    )
    .unwrap();
    assert_eq!(placed(&Some(p.closed().record)).scene, None);
    // Lỗi khác của cổng không bị coi là Timeline tắt.
    p.c.s.timeline_off.replace(false);
    p.c.s.units_error.set(Some("db.busy"));
    assert_eq!(code(p.close(p.s22_4, Resolved)), "db.busy");
}

mod reader;
