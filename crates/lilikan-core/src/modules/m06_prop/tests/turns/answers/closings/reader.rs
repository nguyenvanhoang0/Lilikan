//! Nghiệm thu P-M92: `prop.v1` trên kho thật, dùng lại truyện của P-M91.
use super::*;
use crate::contracts::prop::v1::{self as prop, *};

/// Một dòng của `answers_at`: người, nhãn, điều đang giữ, đáp án kèm cờ phủ định.
type Row = (Option<Uuid>, Label, HeldKind, Option<(Uuid, bool)>);

fn everything(s: &Story) -> PropositionsQueryRequest {
    PropositionsQueryRequest {
        context_id: s.context,
        text: None,
        profile_id: None,
        status: None,
        from_chapter_id: None,
        to_chapter_id: None,
        after: None,
        limit: 500,
    }
}

impl Story {
    fn call<R>(
        &self,
        run: impl FnOnce(&PropositionReader<'_, Self, Self>, &Transaction) -> Result<R, AppError>,
    ) -> Result<R, AppError> {
        let reader = PropositionReader {
            timeline: self,
            wiki: self,
        };
        self.vault
            .write(DbFile::Workspace, |tx| Ok(run(&reader, tx)))
            .unwrap()
    }
    fn cards(&self, ids: &[Uuid]) -> Result<PropositionsGetResult, AppError> {
        let request = PropositionsGetRequest {
            context_id: self.context,
            ids: ids.to_vec(),
        };
        self.call(|r, tx| r.propositions_get(tx, request))
    }
    fn card(&self, id: Uuid) -> PropositionCard {
        self.cards(&[id]).unwrap().propositions.remove(0)
    }
    fn query(&self, request: PropositionsQueryRequest) -> Result<PropositionPage, AppError> {
        self.call(|r, tx| r.propositions_query(tx, request))
    }
    fn hits(&self, request: PropositionsQueryRequest) -> Vec<Uuid> {
        let page = self.query(request).unwrap();
        page.hits.into_iter().map(|hit| hit.id).collect()
    }
    fn about(&self, profile_id: Uuid) -> Vec<Uuid> {
        self.hits(PropositionsQueryRequest {
            profile_id: Some(profile_id),
            ..everything(self)
        })
    }
    fn between(
        &self,
        from_chapter_id: Option<ChapterId>,
        to_chapter_id: Option<ChapterId>,
    ) -> Result<Vec<Uuid>, AppError> {
        self.query(PropositionsQueryRequest {
            from_chapter_id,
            to_chapter_id,
            ..everything(self)
        })
        .map(|page| page.hits.into_iter().map(|hit| hit.id).collect())
    }
    fn matches(&self, text: &str) -> Vec<(Uuid, MatchField, String, bool)> {
        self.query(PropositionsQueryRequest {
            text: Some(text.into()),
            ..everything(self)
        })
        .unwrap()
        .hits
        .into_iter()
        .flat_map(|hit| {
            let id = hit.id;
            hit.matches
                .into_iter()
                .map(move |m| (id, m.field, m.text, m.exact))
        })
        .collect()
    }
}

impl Pot {
    fn ask(
        &self,
        chapter_id: Option<ChapterId>,
        scene_id: Option<Uuid>,
    ) -> Result<Vec<Row>, AppError> {
        let s = &self.c.s;
        let request = AnswersAtRequest {
            context_id: s.context,
            proposition_id: self.c.p,
            chapter_id,
            scene_id,
        };
        let rows = s.call(|r, tx| r.answers_at(tx, request))?;
        Ok(rows
            .into_iter()
            .map(|row| {
                assert_eq!(row.answer_id.is_some(), row.held == HeldKind::Answer);
                assert_eq!(row.negated.is_some(), row.held == HeldKind::Answer);
                (
                    row.profile_id,
                    row.label,
                    row.held,
                    row.answer_id.zip(row.negated),
                )
            })
            .collect())
    }
    fn at_scene(&self, place: Place) -> Vec<Row> {
        self.ask(None, Some(place.1)).unwrap()
    }
    fn at_end(&self) -> Vec<Row> {
        self.ask(None, None).unwrap()
    }
    fn wrong_row(&self) -> Row {
        let held = Some((self.c.m, false));
        (Some(self.c.old), Label::Wrong, HeldKind::Answer, held)
    }
}
fn knows(who: Option<Uuid>) -> Row {
    (who, Label::Known, HeldKind::Truth, None)
}
fn has(rows: &[Row], row: Row) -> bool {
    rows.contains(&row)
}

// Nghiệm thu P-M92: mệnh đề đóng ở 22.4 có lượt ở 23.1, hỏi trước, sau chỗ đóng và ở cuối truyện.
#[test]
fn a_closed_proposition_answers_up_to_the_earlier_place() {
    let p = Pot::wrong();
    p.put(
        p.s22_4,
        p.c.speech(p.c.minh, p.c.mom, answer(p.c.d)), // Mẹ chỉ biết từ 22.4.
    );
    p.close(p.s22_4, LeftOpen).unwrap();
    p.proof(p.s23_1);
    let mom = Some(p.c.mom);

    let before = p.at_scene(p.s22_3);
    assert!(has(&before, p.wrong_row()));
    assert!(before.iter().all(|row| row.0 != mom));
    let at_closing = p.at_scene(p.s22_4);
    assert!(at_closing.iter().any(|row| row.0 == mom));
    // Lượt ở 23.1 không tính, dù hỏi đúng chỗ đó, cả Chương hay cuối truyện.
    for rows in [
        p.at_scene(p.s23_1),
        p.ask(Some(p.s23_1.0), None).unwrap(),
        p.at_end(),
    ] {
        assert_eq!(rows, at_closing);
        assert!(has(&rows, p.wrong_row()));
    }

    // Chương chứa chỗ đóng vào Lưu trữ: chỗ đóng mất vị trí nên không cắt nữa.
    p.c.s.chapter_change(1, true);
    assert!(has(&p.at_end(), knows(Some(p.c.old))));
    assert!(has(&p.at_scene(p.s23_1), knows(Some(p.c.old))));
    assert!(has(
        &p.at_scene((p.c.s.chapters[0], p.c.s.s20_3)),
        p.wrong_row()
    ));
}

// Nghiệm thu P-M92: hỏi chỉ bằng cảnh, cả hai ID, và mọi chỗ bị từ chối nêu đúng trường.
#[test]
fn places_are_checked_against_the_request_fields() {
    let p = Pot::wrong();
    let s = &p.c.s;
    let [ch20, ch22, _] = s.chapters;
    assert_eq!(
        p.at_scene(p.s22_3),
        p.ask(Some(ch22), Some(p.s22_3.1)).unwrap()
    );
    rejects(p.ask(Some(ch20), Some(p.s22_3.1)), "scene_id");
    rejects(p.ask(None, Some(s.scene(None))), "scene_id");
    rejects(p.ask(None, Some(Uuid::new_v4())), "scene_id");
    rejects(p.ask(Some(ChapterId(Uuid::new_v4())), None), "chapter_id");
    s.cut.borrow_mut().push(p.s22_4.1);
    rejects(p.ask(None, Some(p.s22_4.1)), "scene_id");
    s.cut.borrow_mut().clear();

    // Mệnh đề bắt đầu ở 20.2: 20.1 đứng trước, cả Chương 20 thì chứa điểm bắt đầu.
    let late = s.proposition("Muộn?", Some(s.s20_2), &["Có"]);
    let ask = |chapter_id, scene_id| {
        let request = AnswersAtRequest {
            context_id: s.context,
            proposition_id: late,
            chapter_id,
            scene_id,
        };
        s.call(|r, tx| r.answers_at(tx, request))
    };
    rejects(ask(None, Some(s.s20_1)), "scene_id");
    assert_eq!(ask(None, Some(s.s20_2)).unwrap().len(), 1);
    assert_eq!(ask(Some(ch20), None).unwrap().len(), 1);
    s.move_scene(s.s20_2, Some(ch22));
    rejects(ask(Some(ch20), None), "chapter_id");

    s.chapter_change(1, true);
    rejects(p.ask(Some(ch22), None), "chapter_id");
    rejects(p.ask(None, Some(p.s22_3.1)), "scene_id");
    let missing = AnswersAtRequest {
        context_id: s.context,
        proposition_id: Uuid::new_v4(),
        chapter_id: None,
        scene_id: None,
    };
    let error = s.call(|r, tx| r.answers_at(tx, missing)).unwrap_err();
    assert_eq!(error.code, "notfound.object");
}

// Nghiệm thu P-M92: Timeline tắt thì hỏi theo Chương được, theo cảnh thì không, kể cả cảnh đang lưu.
#[test]
fn timeline_off_answers_by_chapter_only() {
    let p = Pot::wrong();
    p.close(p.s22_4, LeftOpen).unwrap();
    p.proof(p.s23_1);
    p.c.s.timeline_off.replace(true);
    for chapter in [None, Some(p.s22_4.0)] {
        let error = p.ask(chapter, Some(p.s22_4.1)).unwrap_err();
        assert_eq!(error.code, "module.off");
        assert_eq!(error.detail.as_deref(), Some("tl.lin"));
    }
    assert!(has(&p.ask(Some(p.s22_4.0), None).unwrap(), p.wrong_row()));
    assert!(has(&p.at_end(), p.wrong_row()));
}

// Nghiệm thu P-M92: lượt ngụ ý ở 20.3 có lượt gốc đứng sau vẫn đọc được ở 20.3, và theo cả Chương.
#[test]
fn an_implied_turn_counts_at_its_own_place() {
    let p = Pot::known();
    let s = &p.c.s;
    let q = s.proposition("Bóng?", None, &["Dũng", "Không"]);
    p.c.imply(p.c.p, q, p.c.m);
    p.proof(p.s23_1);
    let place = (s.chapters[0], s.s20_3);
    assert!(has(&p.at_scene(place), p.wrong_row()));
    assert!(has(&p.ask(Some(place.0), None).unwrap(), p.wrong_row()));
    assert!(
        p.at_scene((place.0, s.s20_2))
            .iter()
            .all(|row| row.0 != Some(p.c.old))
    );
    assert!(has(&p.at_end(), knows(Some(p.c.old))));
}

// Nghiệm thu P-M92: chưa có lượt thì vẫn trả người tham gia rồi Độc giả, nhãn «chưa rõ».
#[test]
fn participants_and_the_reader_come_before_any_turn() {
    let p = Pot::empty();
    let s = &p.c.s;
    let blank = |who| (who, Label::Unknown, HeldKind::None, None);
    assert_eq!(p.at_end(), [blank(None)]);
    add_participant(&s.vault, s, s.context, p.c.p, p.c.lan, "asker").unwrap();
    assert_eq!(p.at_end(), [blank(Some(p.c.lan)), blank(None)]);
    assert_eq!(p.at_scene(p.s22_3), [blank(Some(p.c.lan)), blank(None)]);
}

// Nghiệm thu P-M92: người chứng kiến giữ sự thật; mỗi nhãn còn lại có một người.
#[test]
fn every_label_has_its_own_code() {
    let p = Pot::known();
    let c = &p.c;
    let s = &c.s;
    let names = ["Nghi đúng", "Nghi sai", "Một phần", "Cứng", "May"];
    let [right, wrong, partial, hard, lucky] = names.map(|name| s.profile(name));
    let hear = |who, held, reaction| {
        let to = vec![hears(who, reaction)];
        c.add(TurnContent {
            to,
            ..c.speech(c.minh, who, held)
        });
    };
    hear(right, answer(c.d), Reaction::Doubt);
    hear(wrong, answer(c.m), Reaction::Doubt);
    hear(partial, negative(c.m), Reaction::Believe);
    c.add(TurnContent {
        kind: Propaganda,
        to: vec![silent(person(hard))],
        ..c.speech(c.minh, hard, answer(c.m))
    });
    // Thợ chưa biết gì mà đoán trúng: người nghe đúng nhờ căn cứ sai.
    c.tell(c.worker, lucky, answer(c.d));
    let held = |who, label, id, negated| (Some(who), label, HeldKind::Answer, Some((id, negated)));
    let rows = p.at_end();
    for row in [
        knows(Some(c.lan)),
        knows(None),
        held(right, Label::DoubtRight, c.d, false),
        held(wrong, Label::DoubtWrong, c.m, false),
        held(partial, Label::Partial, c.m, true),
        held(hard, Label::HardWrong, c.m, false),
        held(lucky, Label::RightForWrongReason, c.d, false),
    ] {
        assert!(has(&rows, row), "{row:?} in {rows:?}");
    }
    assert_eq!(rows.last().unwrap().0, None);
    c.mark(c.d, false);
    let rows = p.at_end();
    for row in [
        held(right, Label::DoubtUndetermined, c.d, false),
        held(hard, Label::Undetermined, c.m, false),
        (Some(c.lan), Label::Undetermined, HeldKind::Truth, None),
    ] {
        assert!(has(&rows, row), "{row:?} in {rows:?}");
    }
}

// Nghiệm thu P-M92: thẻ theo thứ tự hỏi, ID lạ vào missing, mệnh đề Lưu trữ đọc được theo ID.
#[test]
fn cards_keep_the_request_order_and_archived_propositions() {
    let c = Case::new();
    let s = &c.s;
    let other = s.proposition("Khác?", None, &["Có"]);
    let unknown = Uuid::new_v4();
    add_participant(&s.vault, s, s.context, c.p, c.lan, "witness").unwrap();
    add_participant(&s.vault, s, s.context, c.p, c.lan, "asker").unwrap();
    revise_answer(&s.vault, s.context, c.p, c.d, "Dũng con", 30).unwrap();
    let from_profile = OpId::new();
    add_profile_answer(&s.vault, s, s.context, c.p, from_profile, c.mom, 31).unwrap();
    set_closed(&s.vault, s.context, c.p, true).unwrap();
    s.set_archived(c.p, true);

    let found = s.cards(&[other, unknown, c.p, other]).unwrap();
    let ids: Vec<_> = found.propositions.iter().map(|card| card.id).collect();
    assert_eq!((ids, found.missing), (vec![other, c.p], vec![unknown]));
    let card = &found.propositions[1];
    assert_eq!(
        (card.question.as_str(), card.status, card.lifecycle),
        ("Ai?", prop::Status::Closed, prop::Lifecycle::Archived)
    );
    let roles: Vec<_> = card
        .participants
        .iter()
        .map(|who| (who.profile_id, who.role.as_str()))
        .collect();
    assert_eq!(roles, [(c.lan, "asker"), (c.lan, "witness")]);
    let mut answers: Vec<_> = card
        .answers
        .iter()
        .map(|a| (a.text.as_str(), a.is_final, a.profile_id))
        .collect();
    answers.sort();
    assert_eq!(
        answers,
        [
            ("Dũng con", false, None),
            ("Minh", false, None),
            ("Mẹ", false, Some(c.mom)),
            ("Thợ", true, None),
        ]
    );
    // Tìm thì không thấy mệnh đề ở Lưu trữ.
    assert_eq!(s.hits(everything(s)), [other]);
    for (ids, code) in [
        (vec![], "input.invalid"),
        (vec![unknown; 501], "input.invalid"),
    ] {
        assert_eq!(s.cards(&ids).unwrap_err().code, code);
    }
    assert_eq!(s.cards(&vec![unknown; 500]).unwrap().missing, [unknown]);
}

// Nghiệm thu P-M92: cảnh bắt đầu chưa thuộc Chương nào là unplaced, cảnh dời thì theo Chương mới.
#[test]
fn start_kind_follows_the_current_place() {
    let s = Story::new();
    let [ch20, ch22, _] = s.chapters;
    let by_chapter = s.proposition("Chương?", None, &["Có"]);
    let start = |id| {
        let card = s.card(id);
        (card.start_kind, card.start.chapter_id, card.start.scene_id)
    };
    s.units_calls.set(0);
    assert_eq!(start(by_chapter), (StartKind::Chapter, Some(ch20), None));
    assert_eq!(s.units_calls.get(), 0, "no scene, no Timeline read");

    let pot = s.pot();
    let scene = Some(s.s20_1);
    assert_eq!(start(pot), (StartKind::Scene, Some(ch20), scene));
    s.move_scene(s.s20_1, Some(ch22));
    assert_eq!(start(pot), (StartKind::Scene, Some(ch22), scene));
    s.move_scene(s.s20_1, None);
    assert_eq!(start(pot), (StartKind::Unplaced, Some(ch20), scene));
    s.timeline_off.replace(true);
    assert_eq!(start(pot), (StartKind::Chapter, Some(ch20), None));

    s.sql("UPDATE prop_propositions SET start_chapter_id=NULL WHERE start_scene_id IS NOT NULL");
    assert_eq!(start(pot), (StartKind::Unplaced, None, None));
    s.timeline_off.replace(false);
    assert_eq!(start(pot), (StartKind::Unplaced, None, scene));
}

// Nghiệm thu P-M92: tìm có dấu, không dấu, ở câu hỏi, ở đáp án; chữ của phiên bản cũ không khớp.
#[test]
fn text_matches_questions_and_current_answers() {
    let s = Story::new();
    let question = "Ai đang giữ lá thư cha Hạnh để lại?";
    let letter = s.proposition(question, None, &["Ông Sáu"]);
    let ferry = s.proposition("Ai chèo đò?", None, &["Người đưa lá thư"]);
    let answer = s.answer(ferry, "Người đưa lá thư");
    // Cùng giờ tạo thì xếp theo ID ngẫu nhiên.
    s.sql("UPDATE prop_propositions SET created_utc_ms=3 WHERE question='Ai chèo đò?'");
    let in_question = |exact| (letter, MatchField::Question, question.to_string(), exact);
    let in_answer = (
        ferry,
        MatchField::Answer,
        "Người đưa lá thư".to_string(),
        true,
    );
    assert_eq!(s.matches("  LÁ THƯ "), [in_question(true), in_answer]);
    assert!(s.matches("la thu").iter().all(|m| !m.3));
    assert_eq!(s.matches("la thu").len(), 2);
    // Dấu khác vẫn khớp, chỉ không phải khớp cả dấu.
    assert_eq!(s.matches("là thu cha"), [in_question(false)]);
    assert_eq!(s.matches("de lai"), [in_question(false)]);
    assert!(s.matches("không có").is_empty());

    revise_answer(&s.vault, s.context, ferry, answer, "Hạnh", 30).unwrap();
    assert_eq!(s.matches("la thu"), [in_question(false)]);
    let both = s.query(PropositionsQueryRequest {
        text: Some("hanh".into()),
        ..everything(&s)
    });
    let hits = both.unwrap().hits;
    assert_eq!(hits[1].matches[0].answer_id, Some(answer));
    assert_eq!(hits[0].matches[0].answer_id, None);

    for blank in ["", "  \n", "\u{301}"] {
        let request = PropositionsQueryRequest {
            text: Some(blank.into()),
            ..everything(&s)
        };
        rejects(s.query(request), "text");
    }
}

// Nghiệm thu P-M92: người tham gia, người trong lượt đang bật, đáp án lấy từ hồ sơ; không trùng hit.
#[test]
fn a_profile_is_found_in_its_three_places() {
    let s = Story::new();
    let [lan, old, dung] = ["Lan", "Ông", "Dũng"].map(|name| s.profile(name));
    let [asks, hears_it, named, _none] =
        ["Hỏi?", "Nghe?", "Tên?", "Không?"].map(|q| s.proposition(q, None, &["Dũng"]));
    add_participant(&s.vault, &s, s.context, asks, lan, "asker").unwrap();
    add_participant(&s.vault, &s, s.context, asks, lan, "knower").unwrap();
    let turn = s.create(hears_it, &s.say(hears_it, old, lan)).unwrap();
    s.create(asks, &s.say(asks, old, lan)).unwrap();
    add_profile_answer(&s.vault, &s, s.context, named, OpId::new(), lan, 30).unwrap();
    assert_eq!(sorted(s.about(lan)), sorted(vec![asks, hears_it, named]));
    assert_eq!(sorted(s.about(old)), sorted(vec![asks, hears_it]));
    assert!(s.about(dung).is_empty());

    // Hỏi bằng ID đã gộp cho cùng kết quả.
    let merged = s.profile("Lan cũ");
    s.merged.borrow_mut().insert(merged, lan);
    assert_eq!(s.about(merged), s.about(lan));

    assert_eq!(s.card(hears_it).turn_count, 1);
    s.hide(hears_it, turn, true).unwrap();
    assert_eq!(s.card(hears_it).turn_count, 0);
    assert_eq!(sorted(s.about(lan)), sorted(vec![asks, named]));
    s.hide(hears_it, turn, false).unwrap();
    s.notify_scene(s.s20_3, Some(true), None).unwrap();
    assert_eq!(s.card(hears_it).turn_count, 0);
    assert_eq!(sorted(s.about(lan)), sorted(vec![asks, named]));
}
fn sorted(mut ids: Vec<Uuid>) -> Vec<Uuid> {
    ids.sort();
    ids
}

// Nghiệm thu P-M92: khoảng Chương theo Chương hiện hành, tính hai đầu, bỏ lượt ẩn và mất cảnh.
#[test]
fn a_chapter_range_needs_a_counted_turn_inside() {
    let s = Story::new();
    let [ch20, ch21, ch22] = s.chapters;
    let old = s.profile("Ông");
    let [early, late, _none] =
        ["Sớm?", "Muộn?", "Không?"].map(|q| s.proposition(q, None, &["Dũng"]));
    s.create(early, &s.say(early, old, old)).unwrap(); // 20.3
    let turn = s.create(late, &s.evidence(person(old))).unwrap(); // 22.2
    let range = |from, to| s.between(from, to).unwrap();
    assert_eq!(range(Some(ch20), Some(ch20)), [early]);
    assert_eq!(range(Some(ch21), None), [late]);
    assert_eq!(range(None, Some(ch21)), [early]);
    assert_eq!(
        sorted(range(Some(ch20), Some(ch22))),
        sorted(vec![early, late])
    );
    assert!(range(Some(ch21), Some(ch21)).is_empty());
    rejects(s.between(Some(ch22), Some(ch20)), "to_chapter_id");

    // Dời cảnh sang Chương khác: theo Chương hiện hành; Timeline tắt thì theo Chương đã lưu.
    s.move_scene(s.s22_2, Some(ch21));
    assert_eq!(range(Some(ch21), Some(ch21)), [late]);
    s.timeline_off.replace(true);
    assert_eq!(range(Some(ch22), Some(ch22)), [late]);
    assert!(range(Some(ch21), Some(ch21)).is_empty());
    s.timeline_off.replace(false);
    s.move_scene(s.s22_2, Some(ch22));

    s.hide(late, turn, true).unwrap();
    assert!(range(Some(ch21), None).is_empty());
    s.hide(late, turn, false).unwrap();
    s.notify_scene(s.s22_2, Some(true), None).unwrap();
    assert!(range(Some(ch21), None).is_empty());

    s.chapter_change(1, true);
    for (from, to) in [(Some(ch21), None), (None, Some(ch21))] {
        assert_eq!(s.between(from, to).unwrap_err().code, "notfound.object");
    }
    let foreign = Some(ChapterId(Uuid::new_v4()));
    assert_eq!(
        s.between(foreign, None).unwrap_err().code,
        "notfound.object"
    );
    assert_eq!(range(None, Some(ch22)), [early]);
}

// Nghiệm thu P-M92: tắt Mệnh đề hoặc Wiki thì cả ba phương thức trả contract.provider_off.
#[test]
fn turning_the_feature_off_turns_the_contract_off() {
    for key in ["wiki.prop", "wiki.prof"] {
        let p = Pot::known();
        feature(&p.c.s.vault, p.c.s.story, key, false);
        for error in [
            p.c.s.cards(&[p.c.p]).err(),
            p.c.s.query(everything(&p.c.s)).err(),
            p.ask(None, None).err(),
        ] {
            assert_eq!(error.unwrap().code, "contract.provider_off", "{key}");
        }
    }
}

impl Story {
    /// Gieo thẳng `count` mệnh đề, cứ ba mệnh đề cùng giờ tạo, mỗi mệnh đề `turns` lượt ở 20.3.
    fn fill(&self, count: usize, turns: usize) -> Vec<Uuid> {
        let who = self.profile("Người nghe");
        let mut ids: Vec<_> = (0..count).map(|i| (i as i64 / 3, Uuid::new_v4())).collect();
        self.vault
            .write(DbFile::Workspace, |tx| {
                for (i, (at, id)) in ids.iter().enumerate() {
                    create_object(tx, *id, "prop_proposition", Some(self.story.0), *at)?;
                    tx.prepare_cached(
                        "INSERT INTO prop_propositions(context_id, proposition_id, question,
                         start_chapter_id, created_utc_ms) VALUES(?1, ?2, ?3, ?4, ?5)",
                    )?
                    .execute(params![
                        self.context.to_bytes(),
                        id.as_bytes(),
                        format!("Lá thư số {i} đang ở đâu?"),
                        self.chapters[0].to_bytes(),
                        at
                    ])?;
                    let answer = Uuid::new_v4();
                    insert_answer(tx, self.context, *id, answer, "Trong hòm", *at)?;
                    insert_role(tx, self.context, *id, who, "asker")?;
                    for sort in 0..turns {
                        let turn = Uuid::new_v4();
                        tx.prepare_cached(
                            "INSERT INTO prop_turns(turn_id, context_id, proposition_id, chapter_id,
                             scene_id, scene_kind, sort, leans_answer_id, leans_version)
                             VALUES(?1, ?2, ?3, ?4, ?5, 'tl_scene', ?6, ?7, 1)",
                        )?
                        .execute(params![
                            turn.as_bytes(),
                            self.context.to_bytes(),
                            id.as_bytes(),
                            self.chapters[0].to_bytes(),
                            self.s20_3.as_bytes(),
                            sort as i64,
                            answer.as_bytes()
                        ])?;
                        tx.prepare_cached(
                            "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, role_code)
                             VALUES(?1, ?2, 'wiki_profile', 'from')",
                        )?
                        .execute(params![turn.as_bytes(), who.as_bytes()])?;
                    }
                }
                Ok(())
            })
            .unwrap();
        ids.sort();
        ids.into_iter().map(|(_, id)| id).collect()
    }
    fn page(&self, after: Option<String>) -> PropositionsQueryRequest {
        PropositionsQueryRequest {
            text: Some("la thu".into()),
            from_chapter_id: Some(self.chapters[0]),
            to_chapter_id: Some(self.chapters[1]),
            after,
            limit: 24,
            ..everything(self)
        }
    }
}

// Nghiệm thu P-M92: 1.000 mệnh đề, trang 24, không sót, không trùng; số câu SQL không theo số mệnh đề.
#[test]
fn pages_cover_everything_once_with_a_fixed_number_of_statements() {
    use rusqlite::trace::TraceEventCodes;
    thread_local! {static COUNT:Cell<usize>=const{Cell::new(0)};}
    let measure = |count: usize| {
        let s = Story::new();
        let expected = s.fill(count, 1);
        let (mut found, mut after, mut statements) = (vec![], None, vec![]);
        loop {
            let request = s.page(after);
            let page = s
                .call(|r, tx| {
                    COUNT.set(0);
                    tx.trace_v2(
                        TraceEventCodes::SQLITE_TRACE_STMT,
                        Some(|_| COUNT.set(COUNT.get() + 1)),
                    );
                    let page = r.propositions_query(tx, request);
                    tx.trace_v2(TraceEventCodes::empty(), None);
                    page
                })
                .unwrap();
            statements.push(COUNT.get());
            assert!(page.hits.len() <= 24);
            found.extend(page.hits.iter().map(|hit| hit.id));
            after = page.next;
            if after.is_none() {
                break;
            }
        }
        assert_eq!(found, expected);
        s.call(|r, tx| {
            COUNT.set(0);
            tx.trace_v2(
                TraceEventCodes::SQLITE_TRACE_STMT,
                Some(|_| COUNT.set(COUNT.get() + 1)),
            );
            let ids = expected.iter().copied().take(500).collect();
            let context_id = s.context;
            r.propositions_get(tx, PropositionsGetRequest { context_id, ids })?;
            tx.trace_v2(TraceEventCodes::empty(), None);
            Ok(())
        })
        .unwrap();
        statements.sort();
        (statements[0], statements[statements.len() - 1], COUNT.get())
    };
    let (small, large) = (measure(30), measure(1000));
    eprintln!("statement counts: {small:?} {large:?}");
    assert_eq!(small, large);
    assert_eq!(small.0, small.1);
}

// Nghiệm thu P-M92: trang vừa đủ thì hết; con trỏ và cỡ trang sai bị từ chối.
#[test]
fn cursors_and_limits_are_checked() {
    let s = Story::new();
    let ids = s.fill(3, 0);
    let page = |after: Option<&str>, limit| {
        s.query(PropositionsQueryRequest {
            after: after.map(Into::into),
            limit,
            ..everything(&s)
        })
    };
    assert_eq!(page(None, 3).unwrap().next, None);
    let first = page(None, 2).unwrap();
    assert_eq!(first.next, Some(format!(r#"[0,"{}"]"#, ids[1])));
    let rest = page(first.next.as_deref(), 2).unwrap();
    assert_eq!((rest.hits[0].id, rest.next), (ids[2], None));
    for bad in ["", "x", "[1]", r#"[1,"x"]"#] {
        rejects(page(Some(bad), 2), "after");
    }
    for limit in [0, 501] {
        rejects(page(None, limit), "limit");
    }
    for (closed, expected) in [(prop::Status::Closed, 1), (prop::Status::Open, 2)] {
        set_closed(&s.vault, s.context, ids[0], true).unwrap();
        let request = PropositionsQueryRequest {
            status: Some(closed),
            ..everything(&s)
        };
        assert_eq!(s.hits(request).len(), expected);
    }
}

// Đo P-M92 ở cỡ của Miền hỗ trợ: 1.000 mệnh đề, mỗi mệnh đề 200 lượt.
#[test]
#[ignore = "phép đo, chạy tay với --release"]
fn measure_the_supported_size() {
    let s = Story::new();
    let ids = s.fill(1000, 200);
    let timed = |name: &str, run: &dyn Fn()| {
        run();
        let start = std::time::Instant::now();
        for _ in 0..5 {
            run();
        }
        eprintln!("{name}: {:?}", start.elapsed() / 5);
    };
    let who = s.titles.borrow().keys().copied().next();
    timed("query text + range", &|| {
        assert_eq!(s.query(s.page(None)).unwrap().hits.len(), 24)
    });
    timed("query text", &|| {
        let mut request = s.page(None);
        (request.from_chapter_id, request.to_chapter_id) = (None, None);
        assert_eq!(s.query(request).unwrap().hits.len(), 24)
    });
    timed("query profile", &|| {
        let request = PropositionsQueryRequest {
            profile_id: who,
            limit: 24,
            ..everything(&s)
        };
        assert_eq!(s.query(request).unwrap().hits.len(), 24)
    });
    timed("get 500", &|| {
        assert_eq!(s.cards(&ids[..500]).unwrap().propositions.len(), 500)
    });
}
