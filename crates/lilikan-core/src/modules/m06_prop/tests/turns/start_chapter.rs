//! Nghiệm thu P-M64: Chương hiện hành của điểm bắt đầu, trên kho thật với cổng đọc giả.
//! Trong các ca, Chương 20 là Chương đã lưu và Chương 22 là nơi cảnh được dời tới.
use super::*;

fn in_chapter(chapter: ChapterId) -> Filter {
    Filter {
        chapter: Some(chapter),
        ..Filter::default()
    }
}

impl Story {
    fn listed(&self, filter: Filter) -> Vec<Uuid> {
        self.list(filter).unwrap().iter().map(|p| p.id).collect()
    }
    /// Chương mà cả hai hàm đọc cùng trả; khác nhau thì ca đỏ (Bất biến 2).
    fn shown(&self, proposition: Uuid) -> Option<ChapterId> {
        let one = self.get(proposition).unwrap();
        let all = self.list(Filter::default()).unwrap();
        assert_eq!(all.iter().find(|p| p.id == proposition), Some(&one));
        one.chapter
    }
    /// Mệnh đề chỉ ra ở bộ lọc của đúng Chương này, hoặc không ra ở Chương nào.
    fn found_only_in(&self, proposition: Uuid, expected: Option<ChapterId>) {
        assert_eq!(self.shown(proposition), expected);
        for chapter in self.chapters {
            assert_eq!(
                self.listed(in_chapter(chapter)).contains(&proposition),
                expected == Some(chapter)
            );
        }
    }
    /// Điểm bắt đầu đã lưu của mọi mệnh đề, để chứng minh thao tác không ghi.
    fn starts(&self) -> Vec<[Option<[u8; 16]>; 3]> {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.prepare(
                    "SELECT proposition_id, start_chapter_id, start_scene_id
                     FROM prop_propositions ORDER BY proposition_id",
                )?
                .query_map([], |r| Ok([r.get(0)?, r.get(1)?, r.get(2)?]))?
                .collect::<Result<_, _>>()?)
            })
            .unwrap()
    }
    /// Đưa hàng về dạng chỉ lưu cảnh, như mệnh đề 2A của dữ liệu mẫu.
    fn forget_chapter(&self, proposition: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE prop_propositions SET start_chapter_id=NULL WHERE proposition_id=?1",
                    [proposition.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }
}

// Nghiệm thu P-M64 ca 1 (hồi quy, xanh trên mã cũ).
#[test]
fn unmoved_scene_keeps_the_stored_chapter() {
    let f = Story::new();
    f.found_only_in(f.pot(), Some(f.chapters[0]));
}

// Nghiệm thu P-M64 ca 2.
#[test]
fn moved_scene_is_filtered_by_its_new_chapter() {
    let f = Story::new();
    let pot = f.pot();
    f.move_scene(f.s20_1, Some(f.chapters[2]));
    f.found_only_in(pot, Some(f.chapters[2]));
}

// Nghiệm thu P-M64 ca 3, 5: mệnh đề 2A của dữ liệu mẫu chỉ lưu cảnh.
#[test]
fn scene_only_row_uses_the_chapter_of_its_scene() {
    let (f, chapter, _, question) = sample();
    f.found_only_in(question, Some(chapter));
    *f.timeline_off.borrow_mut() = true;
    f.found_only_in(question, None);
    assert_eq!(f.listed(Filter::default()), [question]);
}

// Nghiệm thu P-M64 ca 4.
#[test]
fn timeline_switch_changes_the_shown_chapter_without_writing() {
    let f = Story::new();
    let pot = f.pot();
    f.move_scene(f.s20_1, Some(f.chapters[2]));
    let rows = f.starts();
    for (off, chapter) in [(false, 2), (true, 0), (false, 2)] {
        *f.timeline_off.borrow_mut() = off;
        f.found_only_in(pot, Some(f.chapters[chapter]));
        assert_eq!(f.starts(), rows);
    }
}

// Nghiệm thu P-M64 ca 6: hàng có Chương lưu là hồi quy, hàng chỉ có cảnh cũng vậy.
#[test]
fn scene_outside_the_narrative_uses_the_stored_chapter() {
    // Cảnh ở Lưu trữ và cảnh trong Chương đã Lưu trữ đều vắng mặt trong thứ tự kể.
    let hide: [fn(&Story); 3] = [
        |f| f.move_scene(f.s20_1, None),
        |f| f.cut.borrow_mut().push(f.s20_1),
        |f| f.placed.borrow_mut().retain(|(scene, _)| *scene != f.s20_1),
    ];
    for hide in hide {
        let f = Story::new();
        let pot = f.pot();
        f.move_scene(f.s20_1, Some(f.chapters[2]));
        hide(&f);
        f.found_only_in(pot, Some(f.chapters[0]));
        f.forget_chapter(pot);
        f.found_only_in(pot, None);
    }
}

// Nghiệm thu P-M64 ca 7, 12: chỉ dùng Chương thì không gọi cổng, nên không chịu lỗi của cổng.
#[test]
fn chapter_starts_never_ask_the_timeline() {
    let f = Story::new();
    let ids = ["A", "B"].map(|question| f.proposition(question, None, &["Dũng"]));
    f.units_error.set(Some("db.integrity"));
    f.units_calls.set(0);
    for id in ids {
        f.found_only_in(id, Some(f.chapters[0]));
    }
    assert_eq!(f.list(Filter::default()).unwrap().len(), 2);
    assert_eq!(f.get(Uuid::new_v4()).unwrap_err().code, "notfound.object");
    assert_eq!(f.units_calls.get(), 0);
}

// Nghiệm thu P-M64 ca 8.
#[test]
fn chapter_filter_combines_with_the_others_in_creation_order() {
    let f = Story::new();
    let [lan, tu] = ["Lan", "Tư"].map(|title| f.profile(title));
    let add = |question: &str, scene, chapter, who, now| {
        let r = CreateProposition {
            op_id: OpId::new(),
            context_id: f.context,
            question: question.into(),
            note: String::new(),
            answers: vec!["Dũng".into()],
            participants: vec![(who, "subject".into())],
            start: place(Some(chapter), scene),
        };
        create_proposition(&f.vault, &f, &f, &r, now).unwrap()
    };
    let [stored, moved_to] = [f.chapters[0], f.chapters[2]];
    // Tạo muộn hơn nhưng ghi trước, để thứ tự không trùng thứ tự ghi.
    let late = add("Muộn", Some(f.s20_1), stored, lan, 9);
    let early = add("Sớm", None, moved_to, lan, 3);
    let same_time = add("Cùng lúc", Some(f.s22_2), moved_to, lan, 9);
    let closed = add("Đã đóng", Some(f.s20_1), stored, lan, 4);
    set_closed(&f.vault, f.context, closed, true).unwrap();
    add("Người khác", Some(f.s20_1), stored, tu, 5);
    add("Chương khác", Some(f.s20_2), stored, lan, 6);
    f.move_scene(f.s20_1, Some(moved_to));

    let mut tied = [late, same_time];
    tied.sort();
    let filter = Filter {
        closed: Some(false),
        subject: Some(lan),
        chapter: Some(moved_to),
        ..Filter::default()
    };
    assert_eq!(f.listed(filter), [early, tied[0], tied[1]]);
}

// Nghiệm thu P-M64 ca 9.
#[test]
fn a_real_timeline_error_reaches_the_caller() {
    let f = Story::new();
    let pot = f.pot();
    f.proposition("Chỉ có Chương", None, &["Dũng"]);
    f.units_error.set(Some("db.integrity"));
    for filter in [Filter::default(), in_chapter(f.chapters[0])] {
        assert_eq!(f.list(filter).unwrap_err().code, "db.integrity");
    }
    assert_eq!(f.get(pot).unwrap_err().code, "db.integrity");
}

// Nghiệm thu P-M64 ca 10.
#[test]
fn thirty_propositions_ask_the_timeline_once() {
    let f = Story::new();
    for i in 0..30 {
        f.proposition(&format!("Câu {i}"), Some(f.s20_1), &["Dũng"]);
    }
    f.units_calls.set(0);
    assert_eq!(f.list(in_chapter(f.chapters[0])).unwrap().len(), 30);
    assert_eq!(f.units_calls.get(), 1);
}

// Nghiệm thu P-M64 ca 11 (hồi quy): đường ghi so với Chương đã lưu.
#[test]
fn create_can_be_resent_after_the_scene_moves() {
    let f = Story::new();
    let r = CreateProposition {
        op_id: OpId::new(),
        context_id: f.context,
        question: "Ai làm vỡ chậu cây?".into(),
        note: String::new(),
        answers: vec!["Dũng".into()],
        participants: vec![],
        start: place(Some(f.chapters[0]), Some(f.s20_1)),
    };
    let create = |r: &CreateProposition| create_proposition(&f.vault, &f, &f, r, 2);
    let id = create(&r).unwrap();
    f.move_scene(f.s20_1, Some(f.chapters[2]));
    let rows = f.starts();
    assert_eq!(create(&r).unwrap(), id);
    // Chương đang hiện không phải nội dung đã gửi.
    let shown = CreateProposition {
        start: place(Some(f.chapters[2]), None),
        ..r
    };
    assert_eq!(create(&shown).unwrap_err().code, "conflict.state");
    assert_eq!(f.starts(), rows);
}
