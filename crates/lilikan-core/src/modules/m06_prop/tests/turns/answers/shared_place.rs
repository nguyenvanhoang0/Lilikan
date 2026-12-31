//! Nghiệm thu P-G09: nhiều sự việc của một mệnh đề ở cùng một chỗ.
use super::*;
use NarrativePlace::{BeforeStory, Chapter};

impl Case {
    fn put(&self, place: NarrativePlace, r: TurnContent) -> Uuid {
        self.s.create(self.p, &TurnContent { place, ..r }).unwrap()
    }
    fn saw(&self, place: NarrativePlace, who: Uuid) -> Uuid {
        self.put(place, self.s.witness(person(who)))
    }
    fn scene(&self, scene_id: Uuid) -> NarrativePlace {
        NarrativePlace::Scene {
            chapter_id: Some(self.s.chapters[0]),
            scene_id,
        }
    }
    fn reorder(&self, place: NarrativePlace, ids: &[Uuid]) -> Result<(), AppError> {
        reorder_turns(&self.s.vault, self.s.context, self.p, place, ids)
    }
    fn columns(&self) -> Vec<Uuid> {
        let steps = self.table().steps;
        steps.iter().filter_map(|step| step.turn_id).collect()
    }
    fn sorts(&self, ids: &[Uuid]) -> Vec<i64> {
        ids.iter().map(|&id| self.s.turn(self.p, id).sort).collect()
    }
    /// Lan thấy, Lan nói dối mẹ, Minh cãi lại.
    fn evening(&self, place: NarrativePlace) -> [Uuid; 3] {
        let saw = self.saw(place, self.lan);
        let lie = self.put(place, self.speech(self.lan, self.mom, answer(self.d)));
        let rebut = TurnContent {
            kind: Rebut,
            to: vec![hears(self.mom, Reaction::Disbelieve)],
            ..self.speech(self.minh, self.mom, negative(self.d))
        };
        [saw, lie, self.put(place, rebut)]
    }
}

// Ca 1.
#[test]
fn a_witness_can_lie_in_the_same_place() {
    for in_scene in [false, true] {
        let c = Case::new();
        let place = if in_scene {
            c.scene(c.s.s20_2)
        } else {
            Chapter(c.s.chapters[1])
        };
        let ids = c.evening(place);
        assert_eq!(c.s.ids(c.p), ids);
        assert_eq!(c.columns(), ids);
        let b = c.table();
        assert_eq!(b.at(0, person(c.lan)).verdict, Known);
        assert_eq!((b.label(1).speaker, b.label(1).kind), (person(c.lan), Lie));
        assert_eq!(b.last(c.lan).verdict, Known);
        assert_eq!(b.last(c.mom).verdict, Wrong);
    }
}

// Ca 2: A8, mệnh đề «Ai làm vỡ chậu cây?». Cảnh 22.2 có «Giả vờ» rồi «Bằng chứng».
#[test]
fn the_design_example_fits_in_one_scene() {
    let c = Case::new();
    c.story();
    let pretend = *c.columns().last().unwrap();
    let r = TurnContent {
        kind: Pretend,
        to: vec![silent(person(c.minh)), silent(person(c.lan))],
        ..c.speech(c.old, c.minh, answer(c.m))
            .in_chapter(c.s.chapters[2])
            .in_scene(Some(c.s.s22_2))
    };
    c.s.update(c.p, pretend, &r).unwrap();
    let camera = c.s.evidence(person(c.old));
    let camera = c.s.create(c.p, &camera).unwrap();
    assert_eq!(c.columns()[5..], [pretend, camera]);
    let b = c.table();
    let bluff = b.at(5, person(c.old));
    assert_eq!(
        (bluff.verdict, bluff.held, bluff.shown),
        (Wrong, answer(c.d), answer(c.m))
    );
    let proven = b.at(6, person(c.old));
    assert_eq!((proven.verdict, proven.shown), (Known, Held::Truth));
    assert_eq!(b.at(6, person(c.mom)), b.at(5, person(c.mom)));
}

// Ca 3.
#[test]
fn reordering_recounts_the_table() {
    let c = Case::new();
    let place = c.scene(c.s.s20_2);
    let elsewhere = c.saw(c.scene(c.s.s20_3), c.minh);
    let [saw, lie, rebut] = c.evening(place);
    assert_eq!(c.table().label(1).kind, Lie);
    // Nói trước khi thấy thì là đoán sai, không phải nói dối. Gửi lại cho cùng kết quả.
    for _ in 0..2 {
        c.reorder(place, &[lie, saw, rebut]).unwrap();
        assert_eq!(c.columns(), [lie, saw, rebut, elsewhere]);
        // P-E41: giữ đúng các số chỗ đó đang có, không đánh lại từ 1.
        assert_eq!(c.sorts(&[lie, saw, rebut, elsewhere]), [2, 3, 4, 1]);
    }
    assert_eq!(c.table().label(0).kind, GuessWrong);
    // Việc mới vẫn đứng cuối.
    let last = c.saw(place, c.minh);
    assert_eq!(c.columns(), [lie, saw, rebut, last, elsewhere]);
}

// Ca 3: cùng `sort` thì theo ID, ở danh sách lẫn ở bảng.
#[test]
fn equal_sort_falls_back_to_the_id() {
    let c = Case::new();
    let place = Chapter(c.s.chapters[1]);
    let mut ids = [(); 6].map(|()| {
        let r = TurnContent {
            sort: Some(4),
            ..c.s.witness(Reader)
        };
        c.put(place, r)
    });
    ids.sort();
    assert_eq!(c.columns(), ids);
    assert_eq!(c.s.ids(c.p), ids);
}

// Hợp đồng `reorder_turns`: đủ mọi việc ở chỗ đang lưu, gồm việc đang ẩn.
#[test]
fn reordering_needs_every_turn_of_the_stored_place() {
    let c = Case::new();
    let place = c.scene(c.s.s20_2);
    let [saw, lie, rebut] = c.evening(place);
    let other = c.saw(Chapter(c.s.chapters[0]), c.minh);
    c.s.hide(c.p, lie, true).unwrap();
    let rows = c.s.rows();
    for wrong in [
        vec![],
        vec![saw, rebut],
        vec![saw, lie, rebut, other],
        vec![saw, lie, other],
        vec![saw, lie, Uuid::new_v4()],
    ] {
        super::super::super::conflict(c.reorder(place, &wrong).unwrap_err(), c.p);
    }
    rejects(c.reorder(place, &[saw, lie, rebut, saw]), "ids");
    // Việc ở cả Chương không lẫn với việc ở cảnh của Chương đó.
    super::super::super::conflict(
        c.reorder(Chapter(c.s.chapters[0]), &[saw, lie, rebut])
            .unwrap_err(),
        c.p,
    );
    // Chỗ không có việc nào.
    c.reorder(c.scene(c.s.s20_3), &[]).unwrap();
    c.reorder(BeforeStory, &[]).unwrap();
    assert_eq!(c.s.rows(), rows);

    // Timeline tắt vẫn theo chỗ đang lưu.
    *c.s.timeline_off.borrow_mut() = true;
    c.reorder(place, &[rebut, lie, saw]).unwrap();
    *c.s.timeline_off.borrow_mut() = false;
    assert_eq!(c.columns(), [other, rebut, saw]);

    c.s.set_archived(c.p, true);
    let e = c.reorder(place, &[saw, lie, rebut]).unwrap_err();
    super::super::super::conflict(e, c.p);
    c.s.set_archived(c.p, false);
    feature(&c.s.vault, c.s.story, "wiki.prop", false);
    let e = c.reorder(place, &[saw, lie, rebut]).unwrap_err();
    assert_eq!(e.code, "module.off");
}

// Hàng cũ chưa có Chương (trước migration 0002) đứng cùng cảnh với việc mới.
#[test]
fn a_row_without_a_chapter_shares_its_scene() {
    let c = Case::new();
    let place = c.scene(c.s.s20_2);
    let old = c.saw(place, c.lan);
    c.s.sql("UPDATE prop_turns SET chapter_id=NULL");
    let bare = NarrativePlace::Scene {
        chapter_id: None,
        scene_id: c.s.s20_2,
    };
    c.reorder(bare, &[old]).unwrap();
    let new = c.saw(place, c.minh);
    for place in [bare, place] {
        c.reorder(place, &[new, old]).unwrap();
        assert_eq!(c.columns(), [new, old]);
        c.reorder(place, &[old, new]).unwrap();
        assert_eq!(c.columns(), [old, new]);
    }
    // Sửa tại chỗ không đổi thứ tự dù nay mới có Chương.
    let r = TurnContent {
        place,
        ..c.s.witness(person(c.dung))
    };
    c.s.update(c.p, old, &r).unwrap();
    assert_eq!(c.columns(), [old, new]);
}

// Các việc ở «Nền» cũng đặt lại thứ tự được.
#[test]
fn turns_before_the_story_can_be_reordered() {
    let c = Case::new();
    let start = Chapter(c.s.chapters[0]);
    set_proposition_start(&c.s.vault, &c.s, c.s.context, c.p, start, BeforeStory, 9).unwrap();
    let [saw, lie, rebut] = c.evening(BeforeStory);
    let later = c.saw(start, c.minh);
    c.reorder(BeforeStory, &[rebut, lie, saw]).unwrap();
    assert_eq!(c.columns(), [rebut, lie, saw, later]);
}

// Ca 4.
#[test]
fn a_turn_arriving_in_a_place_stands_last() {
    let c = Case::new();
    let place = c.scene(c.s.s20_2);
    let early = c.saw(c.scene(c.s.s20_1), c.minh);
    let [saw, lie, rebut] = c.evening(place);
    let fourth = c.saw(place, c.dung);
    assert_eq!(c.columns(), [early, saw, lie, rebut, fourth]);

    // Việc tạo từ sớm mang số nhỏ nhất vẫn đứng cuối cảnh mới, kể cả khi việc cuối đang ẩn.
    c.s.hide(c.p, fourth, true).unwrap();
    let r = |place| TurnContent {
        place,
        ..c.s.witness(person(c.minh))
    };
    c.s.update(c.p, early, &r(place)).unwrap();
    c.s.hide(c.p, fourth, false).unwrap();
    assert_eq!(c.columns(), [saw, lie, rebut, fourth, early]);

    // Sửa tại chỗ giữ số, việc ở cuối cũng không tự tăng.
    let kept = c.sorts(&[saw, early]);
    let seen = TurnContent {
        place,
        ..c.s.witness(person(c.lan))
    };
    c.s.update(c.p, saw, &seen).unwrap();
    c.s.update(c.p, early, &r(place)).unwrap();
    assert_eq!(c.sorts(&[saw, early]), kept);

    // Gửi rõ `sort` thì theo số đó. Sang chỗ trống thì đứng đầu và cuối đều được.
    let front = TurnContent {
        sort: Some(0),
        ..r(place)
    };
    c.s.update(c.p, early, &r(Chapter(c.s.chapters[1])))
        .unwrap();
    assert_eq!(c.sorts(&[early]), [1]);
    c.s.update(c.p, early, &front).unwrap();
    assert_eq!(c.columns(), [early, saw, lie, rebut, fourth]);
}

// Ca 4, Timeline tắt: đổi Chương thì bỏ cảnh và đứng cuối Chương đó.
#[test]
fn moving_without_timeline_stands_last_in_the_chapter() {
    let c = Case::new();
    let target = Chapter(c.s.chapters[1]);
    let early = c.saw(c.scene(c.s.s20_1), c.minh);
    let [saw, lie, rebut] = c.evening(target);
    *c.s.timeline_off.borrow_mut() = true;
    let r = |place| TurnContent {
        place,
        ..c.s.witness(person(c.minh))
    };
    // Cùng Chương thì cảnh đã lưu còn nguyên nên không phải đổi chỗ.
    c.s.update(c.p, early, &r(Chapter(c.s.chapters[0])))
        .unwrap();
    assert_eq!(c.sorts(&[early]), [1]);
    c.s.update(c.p, early, &r(target)).unwrap();
    assert_eq!(c.columns(), [saw, lie, rebut, early]);
}

// Hết số an toàn ở chỗ đích thì từ chối theo trường, không ghi.
#[test]
fn a_full_place_refuses_an_automatic_number() {
    let c = Case::new();
    let place = Chapter(c.s.chapters[1]);
    let early = c.saw(c.scene(c.s.s20_1), c.minh);
    let r = TurnContent {
        sort: Some((1 << 53) - 1),
        ..c.s.witness(Reader)
    };
    c.put(place, r);
    let rows = c.s.rows();
    let moved = TurnContent {
        place,
        ..c.s.witness(person(c.minh))
    };
    rejects(c.s.update(c.p, early, &moved), "sort");
    assert_eq!(c.s.rows(), rows);
}

// Miền hỗ trợ: 200 việc một mệnh đề, 20 việc một cảnh.
#[test]
fn twenty_turns_in_each_of_ten_scenes() {
    let c = Case::new();
    let mut expected = vec![];
    for _ in 0..10 {
        let place = c.scene(c.s.scene(Some(c.s.chapters[0])));
        let mut ids = [(); 20].map(|()| c.saw(place, c.lan));
        ids.reverse();
        c.reorder(place, &ids).unwrap();
        expected.extend(ids);
    }
    assert_eq!(c.columns(), expected);
    assert_eq!(c.s.ids(c.p), expected);
}
