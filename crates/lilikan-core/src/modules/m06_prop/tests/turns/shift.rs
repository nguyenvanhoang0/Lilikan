//! Nghiệm thu P-E51 phần 2: dời Chương, cảnh làm đổi nhãn thì có đúng một việc ở Cần xử lý.
use super::orphans::archive_prop;
use super::*;
use crate::contracts::scene_change::{SceneChange, SceneChangeHook};
use crate::foundation::n2_library::{
    LibReviewItem, LibReviewListReq, LibReviewResolveReq, lib_review_list, lib_review_resolve,
};

impl Story {
    /// Chương trống ở cuối, mạch kể giả không có đơn vị nào cho chúng.
    fn more_chapters(&self, count: usize) {
        for i in 0..count {
            let id = lib_chapter_create(
                &self.vault,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: self.story,
                    context_id: Some(self.context),
                    volume_id: None,
                },
                3,
            )
            .unwrap()
            .chapter_id;
            // Chương trống không tên được dùng lại ở lần tạo sau.
            self.vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE chapters SET title=?2 WHERE chapter_id=?1",
                        params![id.to_bytes(), format!("Trống {i}")],
                    )?;
                    Ok(())
                })
                .unwrap();
        }
    }
    fn set_start(&self, p: Uuid, seen: NarrativePlace, to: NarrativePlace) {
        set_proposition_start(&self.vault, self, self.context, p, seen, to, 14).unwrap();
    }
}

/// Lan nghe «Mèo» ở Chương 20, thấy tận mắt ở Chương 21, nói «Mèo» ở Chương 22. Đáp án cuối là «Dũng».
struct Lie {
    s: Story,
    lan: Uuid,
    mom: Uuid,
}

impl Lie {
    fn new() -> Self {
        let s = Story::new();
        let (lan, mom) = (s.profile("Lan"), s.profile("Mẹ"));
        Self { s, lan, mom }
    }
    /// Một mệnh đề đủ ba lượt, trả ID và lượt nói dối.
    fn add(&self, question: &str) -> (Uuid, Uuid) {
        let p = self.s.proposition(question, None, &["Dũng", "Mèo"]);
        self.finish(p, self.s.chapters)
    }
    /// Bắt đầu ở «Nền» để dời Chương nào cũng không làm lượt mất chỗ.
    fn finish(&self, p: Uuid, [told, seen, said]: [ChapterId; 3]) -> (Uuid, Uuid) {
        let was = place(Some(self.s.chapters[0]), None);
        self.s.set_start(p, was, NarrativePlace::BeforeStory);
        let right = self.s.answer(p, "Dũng");
        set_final(&self.s.vault, self.s.context, p, right, true).unwrap();
        self.turn(p, self.says(p, self.mom, self.lan), told);
        self.turn(p, self.s.witness(person(self.lan)), seen);
        (p, self.turn(p, self.says(p, self.lan, self.mom), said))
    }
    fn says(&self, p: Uuid, from: Uuid, to: Uuid) -> TurnContent {
        TurnContent {
            answer: Some(SpokenAnswer {
                answer_id: self.s.answer(p, "Mèo"),
                negated: false,
            }),
            ..self.s.say(p, from, to)
        }
    }
    fn turn(&self, p: Uuid, turn: TurnContent, chapter: ChapterId) -> Uuid {
        let turn = turn.in_chapter(chapter).in_scene(None);
        self.s.create(p, &turn).unwrap()
    }
    /// Dời Chương 22 lên trước Chương 21.
    fn lift(&self) {
        let [_, seen, said] = self.s.chapters;
        self.s.shift(said, Some(seen));
    }
    fn back(&self) {
        self.s.shift(self.s.chapters[2], None);
    }
    /// Mọi việc loại này, kèm trạng thái.
    fn items(&self) -> Vec<LibReviewItem> {
        ["open", "done", "dismissed"]
            .into_iter()
            .flat_map(|state| {
                let req = LibReviewListReq {
                    scope_id: None,
                    item_kinds: Some(vec!["prop_shift_impact".into()]),
                    state: state.into(),
                    after: None,
                    limit: 50,
                    volume: None,
                };
                let names: &[&dyn ReviewTargetNames] = &[&PropositionReviewNames];
                lib_review_list(&self.s.vault, req, names, &[])
                    .unwrap()
                    .items
            })
            .collect()
    }
    /// Việc duy nhất.
    fn item(&self) -> LibReviewItem {
        let mut items = self.items();
        assert_eq!(items.len(), 1);
        items.remove(0)
    }
    /// Trạng thái của việc và các mệnh đề trong đó kèm lượt đổi đầu tiên.
    fn report(&self) -> (String, Vec<(Uuid, Option<Uuid>)>) {
        let item = self.item();
        let listed = item.payload["propositions"].as_array().unwrap();
        let id = |value: &serde_json::Value| value.as_str().map(|id| id.parse().unwrap());
        let listed = listed
            .iter()
            .map(|p| (id(&p["proposition_id"]).unwrap(), id(&p["turn_id"])))
            .collect();
        (item.state, listed)
    }
    fn state(&self) -> String {
        self.item().state
    }
    fn resolve(&self, state: &str) {
        let item = self.item();
        let req = LibReviewResolveReq {
            op_id: OpId::new(),
            item_id: item.item_id,
            expected_state: item.state,
            state: state.into(),
        };
        lib_review_resolve(&self.s.vault, req, 30, &[], &[]).unwrap();
    }
    fn kind(&self, p: Uuid, turn: Uuid) -> StatementKind {
        let table = self.s.vault.write(DbFile::Workspace, |tx| {
            answer_table(tx, &self.s, self.s.context, p)
        });
        let table = table.unwrap();
        let step = table.steps.iter().find(|step| step.turn_id == Some(turn));
        step.unwrap().statements[0].kind
    }
    /// Đổi chỗ cảnh trong mạch kể giả, gọi điểm nối như Timeline gọi.
    fn move_scene(&self, scene: Uuid, known: bool, order: impl FnOnce(&Story)) {
        let hook = self.s.hook();
        let context_id = self.s.context;
        let scenes: &[Uuid] = &[scene];
        self.s
            .vault
            .write(DbFile::Workspace, |tx| {
                let held = SceneChangeHook::before(&hook, tx, context_id, known.then_some(scenes))?;
                order(&self.s);
                let change = SceneChange {
                    context_id,
                    scenes,
                    before: &[],
                    after: &[],
                    now: 12,
                };
                SceneChangeHook::apply_after(&hook, tx, &change, held)
            })
            .unwrap();
    }
}

// Ca 1: «Nói dối» thành «Nhầm», dời về chỗ cũ thì việc đóng, dời lại thì mở lại cùng hàng.
#[test]
fn one_item_opens_and_closes_with_the_move() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai làm vỡ chậu cây?");
    let (q, other) = c.add("Lá thư ở đâu?");
    assert_eq!(c.kind(p, lie), StatementKind::Lie);
    let rows = c.s.rows();
    c.lift();
    assert_eq!(c.kind(p, lie), StatementKind::Mistaken);
    assert_eq!(c.s.rows(), rows);
    let (state, listed) = c.report();
    assert_eq!(state, "open");
    assert_eq!(listed.len(), 2);
    assert!(listed.contains(&(p, Some(lie))) && listed.contains(&(q, Some(other))));
    let opened = c.item();
    assert_eq!(opened.target_kind.as_deref(), Some("prop_proposition"));
    assert_eq!(opened.target_id, Some(listed[0].0));
    assert_eq!(
        (opened.context_id, opened.created_utc_ms),
        (Some(c.s.context), 12)
    );
    c.back();
    assert_eq!(c.state(), "done");
    c.lift();
    assert_eq!(c.state(), "open");
    assert_eq!(c.item().item_id, opened.item_id);
}

// Ca 2: đảo hai cảnh trong một Chương. Lúc tạo hay tách cảnh chưa có ID thì không mở việc mới.
#[test]
fn swapping_two_scenes_of_one_chapter_reports_too() {
    let c = Lie::new();
    let p = c.s.proposition("Ai?", None, &["Dũng", "Mèo"]);
    let right = c.s.answer(p, "Dũng");
    set_final(&c.s.vault, c.s.context, p, right, true).unwrap();
    let seen = c.s.witness(person(c.lan)).in_scene(Some(c.s.s20_2));
    c.s.create(p, &seen).unwrap();
    let said = c.says(p, c.lan, c.mom).in_scene(Some(c.s.s20_3));
    let lie = c.s.create(p, &said).unwrap();
    let swap = |s: &Story| s.placed.borrow_mut().swap(1, 2);
    c.move_scene(c.s.s20_3, false, swap);
    assert!(c.items().is_empty());
    c.move_scene(c.s.s20_3, true, swap);
    assert_eq!(c.report(), ("open".into(), vec![(p, Some(lie))]));
    // Việc đang mở thì xét lại cả khi không biết trước cảnh.
    c.move_scene(c.s.s20_3, false, swap);
    assert_eq!(c.state(), "done");
}

// Ca 3, hồi quy: không lượt nào ở Chương bị dời thì không đọc mạch kể; nhãn như cũ thì im.
#[test]
fn a_move_that_changes_no_label_is_silent() {
    let c = Lie::new();
    let p = c.s.proposition("Ai?", None, &["Dũng", "Mèo"]);
    c.turn(p, c.s.witness(person(c.lan)), c.s.chapters[0]);
    c.turn(p, c.s.witness(person(c.mom)), c.s.chapters[1]);
    c.s.units_calls.set(0);
    c.lift();
    assert_eq!(c.s.units_calls.get(), 0);
    c.s.shift(c.s.chapters[1], Some(c.s.chapters[0]));
    assert!(c.s.units_calls.get() > 0);
    assert!(c.items().is_empty());
}

// Ca 4: lượt dời thứ hai thêm một mệnh đề vào chính việc đó.
#[test]
fn a_second_move_adds_to_the_same_item() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai làm vỡ chậu cây?");
    // Ở mệnh đề này Lan thấy ở Chương 20, nói dối ở Chương 21: lượt dời đầu không động tới.
    let q = c.s.proposition("Lá thư ở đâu?", None, &["Dũng", "Mèo"]);
    let right = c.s.answer(q, "Dũng");
    set_final(&c.s.vault, c.s.context, q, right, true).unwrap();
    let [told, seen, _] = c.s.chapters;
    c.turn(q, c.s.witness(person(c.lan)), told);
    let was = place(Some(told), None);
    c.s.set_start(q, was, NarrativePlace::BeforeStory);
    let other = c.turn(q, c.says(q, c.lan, c.mom), seen);
    c.lift();
    assert_eq!(c.report().1, [(p, Some(lie))]);
    let first = c.item().item_id;
    c.s.shift(told, None);
    let (state, listed) = c.report();
    assert_eq!(state, "open");
    assert_eq!(listed, [(p, Some(lie)), (q, Some(other))]);
    assert_eq!(c.item().item_id, first);
}

// Ca 5 và 5b: bỏ qua có hiệu lực tới khi nhãn khác lúc bỏ qua.
#[test]
fn a_dismissed_item_returns_only_with_new_labels() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai?");
    let [told, seen, said] = c.s.chapters;
    c.s.more_chapters(1);
    c.lift();
    c.resolve("dismissed");
    let dismissed = c.item();
    // Chương 21 xuống sau Chương trống ở cuối: có động tới mệnh đề mà nhãn như lúc bỏ qua.
    c.s.shift(seen, None);
    assert_eq!(c.state(), "dismissed");
    assert_eq!(c.item().payload, dismissed.payload);
    c.s.shift(said, Some(told));
    assert_eq!(c.kind(p, lie), StatementKind::GuessWrong);
    assert_eq!(c.report(), ("open".into(), vec![(p, Some(lie))]));
    // Dời về chỗ cũ sau khi bỏ qua: việc đóng, dời ra nữa thì là việc mới.
    c.resolve("dismissed");
    c.back();
    assert_eq!(c.state(), "done");
    c.s.shift(said, Some(told));
    assert_eq!(c.state(), "open");
}

// Hợp đồng: việc tác giả đánh dấu xong thì so với nhãn ngay trước lượt dời mới.
#[test]
fn a_finished_item_starts_over_from_the_current_labels() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai?");
    let [told, _, said] = c.s.chapters;
    c.lift();
    c.resolve("done");
    c.s.shift(c.s.chapters[1], None);
    assert_eq!(c.state(), "done");
    c.s.shift(said, Some(told));
    assert_eq!(c.state(), "open");
    c.s.shift(said, Some(c.s.chapters[1]));
    assert_eq!(c.kind(p, lie), StatementKind::Mistaken);
    assert_eq!(c.state(), "done");
}

// Ca 6: mệnh đề đã đóng vẫn xét; ở Lưu trữ hay công cụ tắt thì không.
#[test]
fn closed_counts_while_archived_or_off_does_not() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai?");
    set_closed(&c.s.vault, c.s.context, p, true).unwrap();
    c.lift();
    assert_eq!(c.report(), ("open".into(), vec![(p, Some(lie))]));
    // Cất mệnh đề thì nó rời khỏi việc.
    archive_prop(&c.s, p, true);
    assert_eq!(c.state(), "done");

    let c = Lie::new();
    let (p, _) = c.add("Ai?");
    archive_prop(&c.s, p, true);
    c.lift();
    assert!(c.items().is_empty());

    let c = Lie::new();
    c.add("Ai?");
    feature(&c.s.vault, c.s.story, "wiki.prop", false);
    c.lift();
    assert!(c.items().is_empty());
}

// Ca 6, kề bên: đóng ngay ở Chương bị dời thì lượt thấy tận mắt ra sau chỗ đóng và không còn được tính.
#[test]
fn a_move_past_the_closing_place_reports() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai?");
    let at = ClosingPlace {
        chapter_id: c.s.chapters[2],
        scene_id: None,
    };
    let options = ClosingOptions::default();
    let close = |at| {
        close_proposition(
            &c.s.vault,
            &c.s,
            c.s.context,
            p,
            at,
            ClosingKind::LeftOpen,
            options,
            10,
        )
    };
    close(at).unwrap();
    c.lift();
    assert_eq!(c.report(), ("open".into(), vec![(p, Some(lie))]));
}

// Ca 7, hồi quy: lượt mất chỗ chỉ có việc của P-M70, kể cả khi mất chỗ vì dời ra trước điểm bắt đầu.
#[test]
fn a_lost_turn_is_not_reported_twice() {
    let c = Lie::new();
    let (p, _) = c.add("Ai?");
    c.s.chapter_change(1, true);
    assert!(c.items().is_empty());
    c.s.chapter_change(1, false);
    c.lift();
    // Đang có việc mà cất Chương rồi lấy lại thì việc vẫn đó.
    c.s.chapter_change(2, true);
    c.s.chapter_change(2, false);
    assert_eq!(c.state(), "open");

    let c = Lie::new();
    let start = place(Some(c.s.chapters[1]), None);
    let q = c.s.proposition("Từ đâu?", None, &["Dũng", "Mèo"]);
    let was = place(Some(c.s.chapters[0]), None);
    c.s.set_start(q, was, start);
    c.turn(q, c.s.witness(person(c.lan)), c.s.chapters[1]);
    let lost = c.turn(q, c.says(q, c.lan, c.mom), c.s.chapters[2]);
    c.lift();
    assert_eq!(c.s.turn(q, lost).orphan, "scene_moved");
    assert!(c.items().is_empty());
    assert_ne!(p, q);
}

// Hợp đồng: tác giả sửa mệnh đề nào thì mệnh đề đó rời khỏi việc, hết thì việc đóng.
#[test]
fn every_edit_takes_the_proposition_out_of_the_item() {
    type Edit = fn(&Lie, Uuid, Uuid);
    let edits: [(&str, Edit); 9] = [
        ("add", |c, p, _| {
            c.turn(p, c.s.witness(person(c.mom)), c.s.chapters[0]);
        }),
        ("update", |c, p, turn| {
            let said = c.says(p, c.lan, c.mom).in_chapter(c.s.chapters[0]);
            c.s.update(p, turn, &said.in_scene(None)).unwrap();
        }),
        ("remove", |c, p, turn| {
            remove_turn(&c.s.vault, c.s.context, p, turn, 14).unwrap();
        }),
        ("hide", |c, p, turn| c.s.hide(p, turn, true).unwrap()),
        ("final", |c, p, _| {
            set_final_answers(&c.s.vault, c.s.context, p, &[c.s.answer(p, "Mèo")]).unwrap();
        }),
        ("one final", |c, p, _| {
            set_final(&c.s.vault, c.s.context, p, c.s.answer(p, "Mèo"), true).unwrap();
        }),
        ("revise", |c, p, _| {
            let id = c.s.answer(p, "Mèo");
            revise_answer(&c.s.vault, c.s.context, p, id, "Mèo mun", 14).unwrap();
        }),
        ("start", |c, p, _| {
            let start = place(Some(c.s.chapters[0]), None);
            c.s.set_start(p, NarrativePlace::BeforeStory, start);
        }),
        ("archive", |c, p, _| archive_prop(&c.s, p, true)),
    ];
    for (name, edit) in edits {
        let c = Lie::new();
        let (p, lie) = c.add("Ai?");
        let (q, other) = c.add("Ở đâu?");
        c.lift();
        edit(&c, p, lie);
        assert_eq!(
            c.report(),
            ("open".into(), vec![(q, Some(other))]),
            "{name}"
        );
        assert_eq!(c.item().target_id, Some(q), "{name}");
        edit(&c, q, other);
        assert_eq!(c.state(), "done", "{name}");
    }
    // Lấy lại lượt đã xóa cũng là sửa.
    let c = Lie::new();
    let (p, lie) = c.add("Ai?");
    let removed = remove_turn(&c.s.vault, c.s.context, p, lie, 14).unwrap();
    let kept = c.turn(p, c.says(p, c.lan, c.mom), c.s.chapters[2]);
    c.lift();
    assert_eq!(c.report().1, [(p, Some(kept))]);
    let s = &c.s;
    restore_turn(&s.vault, s, s, s.context, p, &removed.unwrap(), 15).unwrap();
    assert_eq!(c.state(), "done");
}

// Bất biến 2: lượt ngụ ý của mệnh đề khác cũng là lượt của bảng này.
#[test]
fn an_implied_turn_moves_the_labels_of_its_target() {
    let c = Lie::new();
    let p = c.s.proposition("Ai?", None, &["Dũng", "Mèo"]);
    let right = c.s.answer(p, "Dũng");
    set_final(&c.s.vault, c.s.context, p, right, true).unwrap();
    let said = c.turn(p, c.says(p, c.lan, c.mom), c.s.chapters[1]);
    let q = c.s.proposition("Bóng ai?", None, &["Dũng", "Mèo"]);
    let hint = TurnContent {
        implication: Some(Implication {
            proposition_id: p,
            answer_id: c.s.answer(p, "Mèo"),
        }),
        ..c.says(q, c.mom, c.lan)
    };
    c.turn(q, hint, c.s.chapters[2]);
    assert_eq!(c.kind(p, said), StatementKind::GuessWrong);
    c.lift();
    assert_eq!(c.kind(p, said), StatementKind::Mistaken);
    assert_eq!(c.report(), ("open".into(), vec![(p, Some(said))]));
}

// Bất biến 5: N2 không ghi được việc thì Chương không dời.
#[test]
fn a_failed_item_rolls_the_move_back() {
    let c = Lie::new();
    let (p, lie) = c.add("Ai?");
    c.s.sql(
        "CREATE TRIGGER refuse BEFORE INSERT ON review_queue
         BEGIN SELECT RAISE(ABORT,'refused'); END",
    );
    let [_, seen, said] = c.s.chapters;
    assert!(c.s.try_shift(said, Some(seen)).is_err());
    assert_eq!(c.kind(p, lie), StatementKind::Lie);
    c.s.sql("DROP TRIGGER refuse");
    c.lift();
    assert_eq!(c.state(), "open");
}

// Ca 8: 1.000 mệnh đề, 200 bị động tới. Số câu SQL không theo số Chương.
#[test]
fn statements_do_not_follow_the_number_of_chapters() {
    use rusqlite::trace::TraceEventCodes;
    use std::time::Instant;
    thread_local! {static COUNT:Cell<usize>=const{Cell::new(0)};}
    let c = Lie::new();
    for i in 0..200 {
        c.add(&format!("Chạm {i}?"));
    }
    for i in 0..800 {
        let p = c.s.proposition(&format!("Yên {i}?"), None, &["Dũng"]);
        c.turn(p, c.s.witness(person(c.lan)), c.s.chapters[0]);
    }
    let run = |moved: ChapterId| {
        c.s.vault
            .write(DbFile::Workspace, |tx| {
                COUNT.set(0);
                let started = Instant::now();
                tx.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let hook = c.s.hook();
                let held = NarrativeChangeHook::before(&hook, tx, c.s.context, &[moved])?;
                let change = NarrativeChange {
                    op_id: OpId::new(),
                    story_id: c.s.story,
                    context_id: c.s.context,
                    now: 12,
                    kind: NarrativeKind::Moved(vec![moved]),
                };
                NarrativeChangeHook::apply_after(&hook, tx, &change, held)?;
                tx.trace_v2(TraceEventCodes::empty(), None);
                Ok((COUNT.get(), started.elapsed()))
            })
            .unwrap()
    };
    let (few, _) = run(c.s.chapters[2]);
    c.s.more_chapters(500);
    let (many, spent) = run(c.s.chapters[2]);
    eprintln!("200 of 1000 propositions: {many} statements, {spent:?}");
    assert_eq!(few, many);
    c.lift();
    assert_eq!(c.report().1.len(), 200);
}
