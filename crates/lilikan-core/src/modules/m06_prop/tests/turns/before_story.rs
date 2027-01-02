//! Nghiệm thu P-K03: điểm bắt đầu và lượt ở «Nền». Ca 8 (gói) ở `tests/proposition_package/`.
use super::*;
use NarrativePlace::{BeforeStory, Chapter};
use TurnSubject::Reader;
use prop::PropositionProvider;

use crate::contracts::prop::v1 as prop;

impl Story {
    fn begun(&self, question: &str, start: NarrativePlace) -> Uuid {
        let request = CreateProposition {
            op_id: OpId::new(),
            context_id: self.context,
            question: question.into(),
            note: String::new(),
            start,
            answers: vec!["Dũng".into(), "Mèo".into()],
            participants: vec![],
        };
        let id = create_proposition(&self.vault, self, self, &request, 2).unwrap();
        set_final(&self.vault, self.context, id, self.answer(id, "Dũng"), true).unwrap();
        id
    }
    /// Lá thư: bắt đầu ở Nền, đáp án cuối là «Dũng».
    fn letter(&self) -> Uuid {
        self.begun("Lá thư ở đâu?", BeforeStory)
    }
    fn at(&self, place: NarrativePlace, who: TurnSubject) -> TurnContent {
        TurnContent {
            place,
            ..self.witness(who)
        }
    }
    fn put(&self, p: Uuid, place: NarrativePlace, who: TurnSubject) -> Uuid {
        self.create(p, &self.at(place, who)).unwrap()
    }
    fn table(&self, p: Uuid) -> AnswerTable {
        self.vault
            .write(DbFile::Workspace, |tx| {
                answer_table(tx, self, self.context, p)
            })
            .unwrap()
    }
    /// ID lượt của từng cột.
    fn columns(&self, p: Uuid) -> Vec<Uuid> {
        let steps = self.table(p).steps;
        steps.iter().filter_map(|step| step.turn_id).collect()
    }
    fn move_start(
        &self,
        p: Uuid,
        seen: NarrativePlace,
        to: NarrativePlace,
    ) -> Result<(), AppError> {
        set_proposition_start(&self.vault, self, self.context, p, seen, to, 30)
    }
    fn started(&self, p: Uuid) -> NarrativePlace {
        self.vault
            .read(DbFile::Workspace, |c| {
                turn_read::start_of(c, self.context, p)
            })
            .unwrap()
    }
    /// Từ chối mà không đổi gì ở mệnh đề hay lượt.
    fn stays(&self, p: Uuid, to: NarrativePlace, code: &str) {
        let before = (self.started(p), self.rows());
        let error = self.move_start(p, before.0, to).unwrap_err();
        assert_eq!(error.code, code);
        assert_eq!((self.started(p), self.rows()), before);
    }
    fn close_in(&self, p: Uuid, chapter_id: ChapterId) {
        self.close_at(p, chapter_id, None);
    }
    fn close_at(&self, p: Uuid, chapter_id: ChapterId, scene_id: Option<Uuid>) {
        close_proposition(
            &self.vault,
            self,
            self.context,
            p,
            ClosingPlace {
                chapter_id,
                scene_id,
            },
            ClosingKind::LeftOpen,
            ClosingOptions::default(),
            20,
        )
        .unwrap();
    }
    /// Mã mất chỗ và trạng thái việc Cần xử lý của lượt.
    fn lost_state(&self, turn: Uuid) -> (String, Option<String>) {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT orphan_code, (SELECT state FROM review_queue WHERE dedupe_key=?2)
                     FROM prop_turns WHERE turn_id=?1",
                    params![turn.as_bytes(), format!("turn:{turn}")],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?)
            })
            .unwrap()
    }
    fn read<R>(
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
    fn told(&self, from: Option<ChapterId>, to: Option<ChapterId>) -> Vec<Uuid> {
        let request = prop::PropositionsQueryRequest {
            context_id: self.context,
            text: None,
            profile_id: None,
            status: None,
            from_chapter_id: from,
            to_chapter_id: to,
            after: None,
            limit: 24,
        };
        let page = self.read(|r, tx| r.propositions_query(tx, request));
        page.unwrap().hits.into_iter().map(|hit| hit.id).collect()
    }
}

// Ca 1, Mục tiêu.
#[test]
fn a_turn_before_the_story_fills_the_first_column() {
    let f = Story::new();
    let (sau, hanh) = (f.profile("Ông Sáu"), f.profile("Hạnh"));
    let p = f.letter();
    assert_eq!(
        f.get(p).map(|p| (p.before_story, p.chapter, p.scene)),
        Ok((true, None, None))
    );
    // Chương 22 ghi trước để thứ tự ghi không cho sẵn kết quả đúng.
    let later = f.put(p, Chapter(f.chapters[2]), person(hanh));
    let known = f.put(p, BeforeStory, person(sau));
    assert_eq!(f.columns(p), [known, later]);
    let table = f.table(p);
    let sau = table
        .people
        .iter()
        .position(|who| *who == person(sau))
        .unwrap();
    assert_eq!(table.steps[0].cells[sau].verdict, Verdict::Known);
    for off in [false, true] {
        *f.timeline_off.borrow_mut() = off;
        let turns = f.turns(p);
        assert_eq!(
            turns
                .iter()
                .map(|t| (t.id, t.before_story))
                .collect::<Vec<_>>(),
            [(known, true), (later, false)]
        );
        assert_eq!((turns[0].chapter, turns[0].scene), (None, None));
        assert_eq!(f.columns(p), [known, later]);
    }
}

// Ca 2: Nền nhận nhiều lượt (Bất biến 4).
#[test]
fn several_turns_share_the_place_before_the_story() {
    let f = Story::new();
    let sau = person(f.profile("Ông Sáu"));
    let p = f.letter();
    let first = f.put(p, BeforeStory, sau);
    let second = f.put(p, BeforeStory, sau);
    assert_eq!(f.columns(p), [first, second]);
    // Lượt đang tắt không giữ chỗ.
    f.hide(p, second, true).unwrap();
    let third = f.put(p, BeforeStory, sau);
    assert_eq!(f.columns(p), [first, third]);
    // Có `sort` thì theo `sort`, bằng nhau thì theo ID.
    let q = f.begun("Ai đốt ghe?", BeforeStory);
    let sorted = |sort| {
        let r = TurnContent {
            sort: Some(sort),
            ..f.at(BeforeStory, sau)
        };
        f.create(q, &r).unwrap()
    };
    let (last, mut same) = (sorted(7), [sorted(3), sorted(3), sorted(3)]);
    same.sort();
    assert_eq!(f.columns(q), [same[0], same[1], same[2], last]);
    // Chương cũng nhận nhiều lượt (P-G09).
    let in_21 = [(); 2].map(|()| f.put(q, Chapter(f.chapters[1]), sau));
    assert_eq!(f.columns(q)[4..], in_21);
}

// Ca 2: gửi lại cùng thao tác vẫn nhận ra lượt Nền, và sửa đổi được giữa Nền và Chương.
#[test]
fn turns_move_between_the_story_and_the_place_before_it() {
    let f = Story::new();
    let p = f.letter();
    let (op, r) = (OpId::new(), f.at(BeforeStory, Reader));
    let id = f.create_as(op, p, &r).unwrap();
    assert_eq!(f.create_as(op, p, &r), Ok(id));
    let elsewhere = f.at(Chapter(f.chapters[0]), Reader);
    let error = f.create_as(op, p, &elsewhere).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    f.update(p, id, &elsewhere).unwrap();
    assert_eq!(f.turn(p, id).chapter, Some(f.chapters[0]));
    // Lượt mất chỗ dời về Nền thì hết mất chỗ (Bất biến 2).
    f.chapter_change(0, true);
    assert_eq!(f.lost_state(id).0, "chapter_archived");
    f.update(p, id, &r).unwrap();
    assert_eq!(f.lost_state(id), ("none".into(), Some("done".into())));
    assert!(f.turn(p, id).before_story);
}

// Ca 3, Bất biến 1.
#[test]
fn a_new_first_chapter_stays_behind_it() {
    let f = Story::new();
    let p = f.letter();
    let known = f.put(p, BeforeStory, Reader);
    let opening = lib_chapter_create(
        &f.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: f.story,
            context_id: Some(f.context),
            volume_id: None,
        },
        3,
    )
    .unwrap()
    .chapter_id;
    let stamp = f
        .vault
        .read(DbFile::Workspace, |c| narrative_stamp(c, f.context))
        .unwrap();
    let request = MoveChapters {
        op_id: OpId::new(),
        story_id: f.story,
        context_id: f.context,
        stamp,
        volume: MoveVolume::None,
        moves: vec![(opening, Some(f.chapters[0]))],
    };
    move_chapters(&f.vault, request, 12, &[&f.hook()]).unwrap();
    let old = f.put(p, Chapter(f.chapters[0]), Reader);
    let new = f.put(p, Chapter(opening), Reader);
    assert_eq!(f.ids(p), [known, new, old]);
    assert_eq!(f.columns(p), [known, new, old]);
}

// Ca 4, Bất biến 2.
#[test]
fn archiving_every_chapter_keeps_the_turn() {
    let f = Story::new();
    let p = f.letter();
    let known = f.put(p, BeforeStory, Reader);
    for (chapter, id) in f.chapters.iter().enumerate() {
        f.put(p, Chapter(*id), Reader);
        f.chapter_change(chapter, true);
    }
    assert_eq!(f.columns(p), [known]);
    assert_eq!(f.lost_state(known), ("none".into(), None));
}

// Ca 5: cũng xét khi mệnh đề chỉ lưu cảnh và Timeline tắt, lúc không có mốc để so.
#[test]
fn turns_cannot_stand_before_the_start() {
    let f = Story::new();
    let r = f.at(BeforeStory, Reader);
    let one = f.begun("Một?", Chapter(f.chapters[0]));
    let three = f.begun("Hai?", Chapter(f.chapters[2]));
    let scene_only = f.pot();
    f.sql("UPDATE prop_propositions SET start_chapter_id=NULL WHERE start_scene_id IS NOT NULL");
    for off in [false, true] {
        *f.timeline_off.borrow_mut() = off;
        for p in [one, three, scene_only] {
            f.refuses(p, &r, "location");
        }
    }
    let turn = f.put(one, Chapter(f.chapters[1]), Reader);
    rejects(f.update(one, turn, &r), "location");
}

// Ca 6.
#[test]
fn a_closing_cannot_be_restored_without_a_place() {
    let f = Story::new();
    let p = f.letter();
    let nowhere = ClosingRecord::Placed(Closing {
        chapter: None,
        scene: None,
        kind: ClosingKind::LeftOpen,
        final_answers: Default::default(),
        closed_at: 9,
    });
    let result = restore_closing(&f.vault, &f, f.context, p, Some(nowhere), None);
    rejects(result, "at");
    assert!(!f.get(p).unwrap().closed);
}

/// Mọi hàng của một bảng theo `rowid`, chỉ các cột có trước 0005.
fn stored(c: &Connection, table: &str, columns: &str) -> Vec<Vec<rusqlite::types::Value>> {
    let mut stmt = c
        .prepare(&format!("SELECT {columns} FROM {table} ORDER BY rowid"))
        .unwrap();
    let width = stmt.column_count();
    stmt.query_map([], |r| (0..width).map(|i| r.get(i)).collect())
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

// Ca 7, Bất biến 3. ID ngẫu nhiên nên thứ tự `rowid` không trùng thứ tự khóa.
#[test]
fn migration_keeps_every_row_in_order() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 4).unwrap();
    let f = Story::in_vault(dir, old);
    let sau = f.profile("Ông Sáu");
    let ids: Vec<_> = (0..12)
        .map(|i| f.old_proposition(&format!("Câu {i}?"), Some(f.s20_1), &["Dũng", "Mèo"]))
        .collect();
    for (sort, &p) in ids.iter().rev().enumerate() {
        f.old_evidence(p, sort as i64, sau);
    }
    f.sql(
        "UPDATE prop_turns SET orphan_code='scene_deleted', orphan_hidden=1 WHERE sort%3=0;
         UPDATE prop_turns SET hidden=1 WHERE sort%3=1;
         UPDATE prop_propositions SET start_chapter_id=NULL WHERE rowid%4=0;
         UPDATE prop_propositions SET status='closed', closed_reason='author' WHERE rowid%2=0;
         INSERT INTO prop_closings SELECT context_id, proposition_id, chapter_id, scene_id,
             scene_kind, 'left_open', '[]', 9 FROM prop_turns JOIN prop_propositions
             USING(context_id, proposition_id) WHERE status='closed';
         INSERT INTO prop_participants SELECT t.context_id, t.proposition_id, h.subject_id,
             h.subject_kind, 'knower' FROM prop_turns t JOIN prop_turn_people h USING(turn_id);
         INSERT INTO prop_pins SELECT context_id, proposition_id, subject_id, subject_kind, 3
             FROM prop_participants;
         INSERT INTO prop_endpoints SELECT context_id, proposition_id, 'R01', turn_id, 'reached'
             FROM prop_turns",
    );
    let tables = [
        "prop_propositions",
        "prop_answers",
        "prop_participants",
        "prop_pins",
        "prop_turns",
        "prop_turn_people",
        "prop_endpoints",
        "prop_closings",
    ];
    let mut before = Vec::new();
    f.vault
        .read(DbFile::Workspace, |c| {
            for table in tables {
                let columns: Vec<String> = c
                    .prepare("SELECT name FROM pragma_table_info(?1)")?
                    .query_map([table], |r| r.get(0))?
                    .collect::<Result<_, _>>()?;
                let columns = columns.join(", ");
                let rows = stored(c, table, &columns);
                assert!(rows.len() >= 6, "{table}");
                before.push((table, columns, rows));
            }
            Ok(())
        })
        .unwrap();
    let f = f.reopen();
    f.vault
        .read(DbFile::Workspace, |c| {
            for (table, columns, rows) in &before {
                assert_eq!(&stored(c, table, columns), rows, "{table}");
            }
            for (sql, expected) in [
                ("SELECT count(*) FROM pragma_foreign_key_check", 0),
                (
                    "SELECT count(*) FROM sqlite_schema WHERE name GLOB 'prop_*_old'
                     OR sql GLOB '*_old*'",
                    0,
                ),
                (
                    "SELECT count(*) FROM sqlite_schema WHERE type='index' AND name GLOB '[iu]x_prop_*'
                     AND tbl_name<>'prop_turn_seen_answers'",
                    17,
                ),
                ("SELECT sum(start_before_story) FROM prop_propositions", 0),
                ("SELECT sum(before_story) FROM prop_turns", 0),
            ] {
                let found = c.query_row(sql, [], |r| r.get::<_, i64>(0))?;
                assert_eq!(found, expected, "{sql}");
            }
            Ok(())
        })
        .unwrap();
}

// Bất biến 1, 2 ở mức kho: Nền không lẫn với hàng mất cả Chương lẫn cảnh.
#[test]
fn the_flag_and_the_ids_exclude_each_other() {
    let f = Story::new();
    let p = f.letter();
    f.put(p, BeforeStory, Reader);
    f.put(p, Chapter(f.chapters[0]), Reader);
    for sql in [
        "UPDATE prop_propositions SET start_before_story=0",
        "UPDATE prop_turns SET before_story=0",
        "UPDATE prop_turns SET before_story=1",
    ] {
        let result = f
            .vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, [])?));
        assert!(result.is_err(), "{sql}");
    }
}

// Ca 9.
#[test]
fn the_start_moves_unless_a_turn_would_be_left_behind() {
    let f = Story::new();
    let [one, two, three] = f.chapters.map(Chapter);
    let p = f.begun("Lá thư ở đâu?", one);
    f.move_start(p, one, BeforeStory).unwrap();
    let known = f.put(p, BeforeStory, Reader);
    f.stays(p, one, "conflict.state");
    f.hide(p, known, true).unwrap();
    f.stays(p, one, "conflict.state");

    let q = f.begun("Ai đốt ghe?", one);
    let middle = f.put(q, two, Reader);
    f.stays(q, three, "conflict.state");
    f.hide(q, middle, true).unwrap();
    f.stays(q, three, "conflict.state");
    *f.timeline_off.borrow_mut() = true;
    f.stays(q, three, "conflict.state");
    *f.timeline_off.borrow_mut() = false;
    f.move_start(q, one, two).unwrap();
    // Gửi lại sau khi đã xong: `seen` cũ vẫn thành công. Đích khác thì `seen` cũ là xung đột.
    let before = f.rows();
    f.move_start(q, one, two).unwrap();
    assert_eq!((f.started(q), f.rows()), (two, before));
    let error = f.move_start(q, one, BeforeStory).unwrap_err();
    assert_eq!(error.code, "conflict.state");
}

// Ca 9, kề bên: lượt ở cảnh khi Timeline tắt vẫn chặn theo Chương đã lưu; cảnh so đúng thứ tự.
#[test]
fn scenes_are_compared_by_their_narrative_place() {
    let f = Story::new();
    let [one, two, three] = f.chapters.map(Chapter);
    let scene = |id| place(Some(f.chapters[0]), Some(id));
    let p = f.begun("Ai?", one);
    let turn = f.put(p, scene(f.s20_2), Reader);
    f.move_start(p, one, scene(f.s20_2)).unwrap();
    f.stays(p, scene(f.s20_3), "conflict.state");
    f.move_start(p, scene(f.s20_2), scene(f.s20_1)).unwrap();
    // Chương sai của chính cảnh đang lưu không được coi là «đúng chỗ».
    let wrong = place(Some(f.chapters[1]), Some(f.s20_1));
    rejects(f.move_start(p, scene(f.s20_1), wrong), "start_chapter_id");
    *f.timeline_off.borrow_mut() = true;
    f.stays(p, two, "conflict.state");
    let error = f.move_start(p, scene(f.s20_1), scene(f.s20_3)).unwrap_err();
    assert_eq!(
        (error.code.as_str(), error.detail.as_deref()),
        ("module.off", Some("tl.lin"))
    );
    f.move_start(p, scene(f.s20_1), scene(f.s20_1)).unwrap();
    *f.timeline_off.borrow_mut() = false;
    // Lượt ở cảnh đã bỏ không còn vị trí kể nên không chặn.
    f.notify_scene(f.s20_2, Some(true), None).unwrap();
    assert_eq!(f.lost_state(turn).0, "scene_deleted");
    f.move_start(p, scene(f.s20_1), three).unwrap();
}

// Ca 9, kề bên: Timeline tắt, chỗ mà `get_proposition` trả về dùng được làm `seen` để về Nền.
#[test]
fn a_scene_start_moves_before_the_story_while_the_timeline_is_off() {
    let f = Story::new();
    let p = f.begun("Ai?", place(Some(f.chapters[0]), Some(f.s20_2)));
    *f.timeline_off.borrow_mut() = true;
    let shown = f.get(p).unwrap();
    f.move_start(p, place(shown.chapter, shown.scene), BeforeStory)
        .unwrap();
    assert_eq!(f.started(p), BeforeStory);
    let shown = f.get(p).unwrap();
    assert_eq!(
        (shown.before_story, shown.chapter, shown.scene),
        (true, None, None)
    );
}

#[test]
fn a_bad_start_writes_nothing() {
    let f = Story::new();
    let p = f.letter();
    let missing = |place, field| {
        rejects(f.move_start(p, BeforeStory, place), field);
        assert_eq!(f.started(p), BeforeStory);
    };
    missing(Chapter(ChapterId(Uuid::new_v4())), "start_chapter_id");
    missing(place(None, Some(f.s20_1)), "start_chapter_id");
    missing(
        place(Some(f.chapters[1]), Some(f.s20_1)),
        "start_chapter_id",
    );
    f.set_archived(p, true);
    let gone = f.move_start(p, BeforeStory, Chapter(f.chapters[0]));
    assert_eq!(gone.unwrap_err().code, "notfound.object");
}

// Ca 10.
#[test]
fn the_start_cannot_pass_the_closing() {
    let f = Story::new();
    let [one, two, three] = f.chapters.map(Chapter);
    let p = f.begun("Ai?", one);
    f.close_in(p, f.chapters[1]);
    f.stays(p, three, "conflict.state");
    f.move_start(p, one, two).unwrap();
    // Chỗ đóng mất vị trí kể thì không chặn.
    f.chapter_change(1, true);
    f.move_start(p, two, three).unwrap();
}

// Ca 10, kề bên: chỗ đóng ở cảnh so theo cảnh, không chỉ theo Chương.
#[test]
fn the_start_cannot_pass_a_closing_scene_in_its_chapter() {
    let f = Story::new();
    let first = f.chapters[0];
    let p = f.begun("Ai?", Chapter(first));
    f.close_at(p, first, Some(f.s20_2));
    f.stays(p, place(Some(first), Some(f.s20_3)), "conflict.state");
    f.move_start(p, Chapter(first), place(Some(first), Some(f.s20_2)))
        .unwrap();
}

// Ca 11.
#[test]
fn the_contract_reports_the_place_before_the_story() {
    let f = Story::new();
    let [one, two, three] = f.chapters;
    let p = f.letter();
    f.put(p, BeforeStory, Reader);
    let request = prop::PropositionsGetRequest {
        context_id: f.context,
        ids: vec![p],
    };
    let card = f
        .read(|r, tx| r.propositions_get(tx, request))
        .unwrap()
        .propositions
        .remove(0);
    assert_eq!(
        serde_json::to_value(&card).unwrap()["start_kind"],
        "before_story"
    );
    assert_eq!((card.start.chapter_id, card.start.scene_id), (None, None));
    assert_eq!(card.turn_count, 1);

    assert_eq!(f.told(None, Some(one)), [p]);
    assert_eq!(f.told(None, Some(three)), [p]);
    assert!(f.told(Some(two), None).is_empty());
    assert!(f.told(Some(one), Some(three)).is_empty());
    f.put(p, Chapter(three), Reader);
    assert_eq!(f.told(Some(two), None), [p]);

    for (chapter_id, scene_id) in [(None, None), (Some(one), None), (None, Some(f.s20_1))] {
        let request = prop::AnswersAtRequest {
            context_id: f.context,
            proposition_id: p,
            chapter_id,
            scene_id,
        };
        let rows = f.read(|r, tx| r.answers_at(tx, request)).unwrap();
        let labels: Vec<_> = rows.iter().map(|row| (row.profile_id, row.label)).collect();
        assert_eq!(labels, [(None, prop::Label::Known)]);
    }
}

// Ca 12.
#[test]
fn moving_the_start_back_heals_lost_turns() {
    let f = Story::new();
    let [_, two, three] = f.chapters.map(Chapter);
    let p = f.begun("Ai?", two);
    let turn = f.put(p, place(Some(f.chapters[2]), Some(f.s22_2)), Reader);
    f.place(f.s22_2, Some(f.chapters[0]));
    assert_eq!(
        f.lost_state(turn),
        ("scene_moved".into(), Some("open".into()))
    );
    f.stays(p, three, "conflict.state");
    f.move_start(p, two, BeforeStory).unwrap();
    assert_eq!(f.lost_state(turn), ("none".into(), Some("done".into())));
    assert_eq!(f.columns(p), [turn]);
}

// Ca 13.
#[test]
fn a_closed_proposition_still_counts_it() {
    let f = Story::new();
    let p = f.letter();
    let late = f.put(p, Chapter(f.chapters[2]), Reader);
    let known = f.put(p, BeforeStory, Reader);
    f.close_in(p, f.chapters[1]);
    assert_eq!(f.columns(p), [known]);
    let state = f
        .vault
        .write(DbFile::Workspace, |tx| closing_state(tx, &f, f.context, p))
        .unwrap()
        .unwrap();
    assert_eq!(state.ignored_turns, [late]);
}
