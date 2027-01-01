//! P-G13 · Chuyển người giữ trong một lượt và hoàn tác. Số Chương tính từ 1.
use super::ranks::{Line, flag};
use super::*;
use crate::common::id::{ChapterId, StoryId};
use crate::foundation::n2_library::{LifecycleReq, archive_chapter};

pub(super) const HOLD: &str = "đang giữ";
pub(super) const HANH: usize = 0;
pub(super) const SAU: usize = 1;
pub(super) const LETTER: usize = 2;
pub(super) const BA: usize = 3;

impl Fixture {
    pub(super) fn line(&self) -> Line {
        Line(Uuid::nil(), [Uuid::nil(); 2])
    }
    pub(super) fn range(&self, first: usize, last: usize) -> Span {
        self.span(first - 1, last - 1)
    }
    pub(super) fn since(&self, first: usize) -> Span {
        Span {
            period: Period::Between {
                start: Bound::Chapter(self.chapters[first - 1]),
                end: Bound::Ongoing,
            },
            ..self.range(first, first)
        }
    }
    /// `who` giữ lá thư ở các khoảng này.
    pub(super) fn holds(&self, who: usize, spans: Vec<Span>) -> Uuid {
        self.add(&self.edge(HOLD, who, LETTER, spans)).unwrap()
    }
    fn ask(&self, name: &str, kept: usize, receiver: usize, chapter: usize) -> Transfer {
        Transfer {
            context: self.context,
            type_id: self.ty(name),
            kept: self.wiki.0[kept],
            receiver: self.wiki.0[receiver],
            from_chapter: self.chapters[chapter - 1],
        }
    }
    fn send(&self, op: OpId, ask: Transfer) -> Result<Transferred, AppError> {
        transfer_relation(&self.vault, &self.wiki, &self.line(), op, ask, 5)
    }
    pub(super) fn give(&self, receiver: usize, chapter: usize) -> Result<Transferred, AppError> {
        self.send(OpId::new(), self.ask(HOLD, LETTER, receiver, chapter))
    }
    fn take_back(&self, op: OpId, target: OpId) -> Result<(Uuid, Vec<Uuid>), AppError> {
        undo_transfer(&self.vault, &self.line(), op, target, 6)
    }
    pub(super) fn periods(&self, id: Uuid) -> Vec<Period> {
        let r = get_relation(&self.vault, self.context, id).unwrap();
        r.spans.into_iter().map(|s| s.period).collect()
    }
    pub(super) fn is_active(&self, id: Uuid) -> bool {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(
                    c.prepare("SELECT 1 FROM objects WHERE object_id=? AND lifecycle='active'")?
                        .exists([id.as_bytes()])?,
                )
            })
            .unwrap()
    }
}

/// Lý do và khoảng đang có trong lỗi trạng thái.
fn blocked(f: &Fixture, receiver: usize, chapter: usize) -> (String, Option<Uuid>) {
    let error = f.reject("conflict.state", || f.give(receiver, chapter));
    let fields = error.fields.unwrap();
    assert_eq!(fields[0].field, "from_chapter_id");
    let relation = fields.iter().find(|i| i.field == "relation_id");
    (
        fields[0].reason_key.clone(),
        relation.map(|i| Uuid::parse_str(&i.reason_key).unwrap()),
    )
}

// Nghiệm thu P-G13 ca 1: Cha Hạnh giữ tới Chương 8, Ông Sáu giữ từ Chương 9; Hoàn tác trả đúng cũ.
#[test]
fn hands_over_and_undoes_in_one_step() {
    let f = ready();
    let old = f.holds(HANH, vec![f.since(1)]);
    let before = get_relation(&f.vault, f.context, old).unwrap();
    let op = OpId::new();
    let ask = f.ask(HOLD, LETTER, SAU, 9);
    let done = f.send(op, ask).unwrap();
    assert_eq!(
        done,
        Transferred {
            already_held: false,
            previous: Some(old),
            current: op.0
        }
    );
    assert_eq!(f.periods(old), [f.range(1, 8).period]);
    assert_eq!(f.periods(done.current), [f.since(9).period]);

    // Ca 10: gửi lại cùng mã trả kết quả cũ, khác yêu cầu thì từ chối.
    let after = f.snapshot();
    assert_eq!(f.send(op, ask).unwrap(), done);
    f.reject("conflict.state", || {
        f.send(op, f.ask(HOLD, LETTER, SAU, 10))
    });
    assert_eq!(f.snapshot(), after);

    let undo = OpId::new();
    assert_eq!(f.take_back(undo, op).unwrap(), (f.context, vec![old]));
    assert_eq!(f.periods(old), [f.since(1).period]);
    assert!(!f.is_active(done.current));
    assert_eq!(f.take_back(undo, op).unwrap(), (f.context, vec![old]));
    f.reject("conflict.state", || f.take_back(OpId::new(), op));
    // Hoàn tác của hoàn tác không có.
    f.reject("conflict.state", || f.take_back(OpId::new(), undo));
    // Khoảng cũ trở lại nguyên vẹn, kể cả mã khoảng.
    let back = get_relation(&f.vault, f.context, old).unwrap();
    assert_eq!(back, before);
}

// Nghiệm thu P-G13 ca 1: quan hệ đã đổi tiếp thì không hoàn tác được.
#[test]
fn refuses_to_undo_after_later_changes() {
    let f = ready();
    let old = f.holds(HANH, vec![f.since(1)]);
    let first = f.give(SAU, 9).unwrap();
    replace_spans(&f.vault, f.context, old, &[f.range(1, 5)]).unwrap();
    f.reject("conflict.state", || {
        f.take_back(OpId::new(), OpId(first.current))
    });

    // Lượt chuyển sau đã cắt khoảng của người nhận trước.
    let second = f.give(BA, 20).unwrap();
    f.reject("conflict.state", || {
        f.take_back(OpId::new(), OpId(first.current))
    });
    f.take_back(OpId::new(), OpId(second.current)).unwrap();
    assert_eq!(f.periods(first.current), [f.since(9).period]);

    // Lượt tạo quan hệ thường không phải lượt chuyển.
    f.reject("conflict.state", || f.take_back(OpId::new(), OpId(old)));
}

// Nghiệm thu P-G13 ca 2: chưa ai giữ thì thêm; người đang giữ thì báo, không ghi.
#[test]
fn starts_a_first_holding_or_reports_the_holder() {
    let f = ready();
    let first = f.give(SAU, 9).unwrap();
    assert_eq!(first.previous, None);
    assert_eq!(f.periods(first.current), [f.since(9).period]);
    let before = f.snapshot();
    let same = f.give(SAU, 12).unwrap();
    assert!(same.already_held);
    assert_eq!(same.current, first.current);
    assert_eq!(f.snapshot(), before);
    // Lượt đầu tiên không có khoảng cũ: hoàn tác chỉ cất quan hệ vừa tạo.
    let (_, left) = f.take_back(OpId::new(), OpId(first.current)).unwrap();
    assert!(left.is_empty() && !f.is_active(first.current));
}

// Nghiệm thu P-G13 ca 3.
#[test]
fn points_to_the_span_that_starts_here_or_later() {
    let f = ready();
    let old = f.holds(HANH, vec![f.since(9)]);
    assert_eq!(blocked(&f, SAU, 9), ("span_starts_here".into(), Some(old)));
    assert_eq!(blocked(&f, SAU, 4), ("before_first_span".into(), Some(old)));
    f.give(SAU, 10).unwrap();
    assert_eq!(f.periods(old), [f.range(9, 9).period]);
}

// Nghiệm thu P-G13 ca 3b.
#[test]
fn refuses_to_move_a_place_into_its_own_inside() {
    let f = ready();
    f.add(&f.edge("nằm trong", 1, 0, vec![])).unwrap();
    let ask = f.ask("nằm trong", 0, 1, 9);
    assert_issue(
        f.reject("input.invalid", || f.send(OpId::new(), ask)),
        "target_id",
        "cycle",
    );
}

// Nghiệm thu P-G13 ca 4: khoảng cũ hết ở Chương 15, Chú Ba giữ từ Chương 20.
#[test]
fn stops_before_the_next_recorded_holder() {
    let f = ready();
    let old = f.holds(HANH, vec![f.range(3, 15)]);
    f.holds(BA, vec![f.since(20)]);
    let done = f.give(SAU, 9).unwrap();
    assert_eq!(f.periods(old), [f.range(3, 8).period]);
    assert_eq!(f.periods(done.current), [f.range(9, 19).period]);
}

// Nghiệm thu P-G13 ca 4, kề bên: người giữ về sau là chính người giữ cũ; chỗ trống giữa hai lần giữ.
#[test]
fn stops_before_the_old_holder_returns_and_fills_an_open_place() {
    let f = ready();
    let old = f.holds(HANH, vec![f.range(1, 12), f.since(20)]);
    let gap = f.give(BA, 15).unwrap();
    assert_eq!(gap.previous, None);
    assert_eq!(f.periods(gap.current), [f.range(15, 19).period]);
    let done = f.give(SAU, 9).unwrap();
    assert_eq!(f.periods(done.current), [f.range(9, 14).period]);
    assert_eq!(f.periods(old), [f.range(1, 8).period, f.since(20).period]);
}

// Nghiệm thu P-G13 ca 5.
#[test]
fn explains_an_uncertain_holder() {
    let f = ready();
    let open = |start: Bound, end: Bound| Span {
        period: Period::Between { start, end },
        ..f.range(1, 1)
    };
    let end = Bound::Chapter(f.chapters[19]);
    let old = f.holds(HANH, vec![open(Bound::Unknown, end)]);
    assert_eq!(blocked(&f, SAU, 9), ("uncertain_span".into(), Some(old)));
    // «Trước truyện» đã qua, không cản và không đổi.
    let past = Span {
        period: Period::BeforeStory,
        ..f.range(1, 1)
    };
    replace_spans(&f.vault, f.context, old, &[past]).unwrap();
    let done = f.give(SAU, 9).unwrap();
    assert_eq!(done.previous, None);
    assert_eq!(f.periods(old), [Period::BeforeStory]);
    assert_eq!(f.periods(done.current), [f.since(9).period]);
}

// Nghiệm thu P-G13 ca 6.
#[test]
fn accepts_only_directed_types_that_allow_one() {
    let f = ready();
    f.add(&f.edge("sở hữu", HANH, LETTER, vec![])).unwrap();
    f.send(OpId::new(), f.ask("sở hữu", LETTER, SAU, 9))
        .unwrap();
    for code in ["spouse", "ally", "loyal", "mentor", "parent", "love"] {
        let name: String = f
            .vault
            .read(DbFile::Workspace, |c| {
                let sql = "SELECT name FROM rel_types WHERE builtin_code=?";
                Ok(c.query_row(sql, [code], |r| r.get(0))?)
            })
            .unwrap();
        let ask = f.ask(&name, SAU, HANH, 9);
        assert_issue(
            f.reject("input.invalid", || f.send(OpId::new(), ask)),
            "type_id",
            "invalid",
        );
    }
    // Mốc là Chương đang dùng, không phải cảnh hay ID lạ.
    let mut ask = f.ask(HOLD, LETTER, SAU, 9);
    ask.from_chapter = Uuid::new_v4();
    assert_issue(
        f.reject("input.invalid", || f.send(OpId::new(), ask)),
        "from_chapter_id",
        "invalid",
    );
}

// Nghiệm thu P-G13 ca 6b: giữ nhân vật, đổi nơi.
#[test]
fn moves_a_character_to_another_place() {
    let f = ready();
    let old = f.add(&f.edge("đang ở", 0, 1, vec![f.since(1)])).unwrap();
    assert_issue(
        f.invalid(&f.edge("đang ở", 0, 3, vec![f.since(9)])),
        "type_id",
        "max_count_exceeded",
    );
    let op = OpId::new();
    let done = f.send(op, f.ask("đang ở", 0, 3, 9)).unwrap();
    let new = get_relation(&f.vault, f.context, done.current).unwrap();
    assert_eq!((new.source, new.target), (f.wiki.0[0], f.wiki.0[3]));
    assert_eq!(f.periods(old), [f.range(1, 8).period]);
    f.take_back(OpId::new(), op).unwrap();
    assert_eq!(f.periods(old), [f.since(1).period]);
}

// Nghiệm thu P-G13 ca 7e: người nhận từng giữ thì thêm khoảng vào quan hệ cũ.
#[test]
fn adds_a_span_to_the_receivers_earlier_relation() {
    let f = ready();
    let sau = f.holds(SAU, vec![f.range(1, 3)]);
    let hanh = f.holds(HANH, vec![f.since(4)]);
    let op = OpId::new();
    let done = f.send(op, f.ask(HOLD, LETTER, SAU, 9)).unwrap();
    assert_eq!(done.current, sau);
    assert_eq!(f.periods(sau), [f.range(1, 3).period, f.since(9).period]);
    f.take_back(OpId::new(), op).unwrap();
    assert!(f.is_active(sau));
    assert_eq!(f.periods(sau), [f.range(1, 3).period]);
    assert_eq!(f.periods(hanh), [f.since(4).period]);
}

// Nghiệm thu P-G13 ca 7f: suốt Truyện thành từ Chương đầu; chuyển ngay Chương đầu thì «Trước truyện».
#[test]
fn cuts_a_whole_story_holding() {
    let f = ready();
    let old = f.holds(HANH, vec![]);
    let op = OpId::new();
    f.send(op, f.ask(HOLD, LETTER, SAU, 9)).unwrap();
    assert_eq!(f.periods(old), [f.range(1, 8).period]);
    f.take_back(OpId::new(), op).unwrap();
    assert!(f.periods(old).is_empty());
    let done = f.give(SAU, 1).unwrap();
    assert_eq!(f.periods(old), [Period::BeforeStory]);
    assert_eq!(f.periods(done.current), [f.since(1).period]);
}

// Nghiệm thu P-G13 ca 10.
#[test]
fn needs_the_feature_to_be_on() {
    let f = ready();
    f.holds(HANH, vec![f.since(1)]);
    let op = OpId::new();
    f.send(op, f.ask(HOLD, LETTER, SAU, 9)).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.rel", false);
            Ok(())
        })
        .unwrap();
    f.reject("module.off", || f.give(BA, 12));
    f.reject("module.off", || f.take_back(OpId::new(), op));
}

// P-G13 Hợp đồng: Chương ở Lưu trữ không chiếm chỗ khi kiểm trùng người.
#[test]
fn archived_chapters_do_not_count_as_shared_time() {
    let f = ready();
    f.holds(HANH, vec![f.range(1, 8)]);
    let req = LifecycleReq {
        op_id: OpId::new(),
        story_id: StoryId(f.scope),
        context_id: None,
        id: ChapterId(f.chapters[7]),
    };
    archive_chapter(&f.vault, req, 3, &[]).unwrap();
    // Cha Hạnh còn giữ các Chương đang kể, nên Chương 7 và 3 đến 5 vẫn có người.
    for span in [f.since(7), f.range(3, 5), f.range(5, 8)] {
        f.invalid(&f.edge(HOLD, SAU, LETTER, vec![span]));
    }
    // Chỉ chung Chương 8 đã cất thì không tính là cùng lúc.
    f.holds(SAU, vec![f.range(8, 10)]);
    f.invalid(&f.edge(HOLD, BA, LETTER, vec![f.range(9, 9)]));
    // Khoảng nằm trọn trong Chương đã cất không chiếm Chương nào.
    f.holds(BA, vec![f.range(8, 8)]);
    // Đảo đầu đuôi vẫn bị từ chối khi một biên đã cất.
    f.invalid(&f.edge("kính trọng", SAU, BA, vec![f.range(8, 2)]));
    f.reject("input.invalid", || {
        f.send(OpId::new(), f.ask(HOLD, LETTER, BA, 8))
    });
}
