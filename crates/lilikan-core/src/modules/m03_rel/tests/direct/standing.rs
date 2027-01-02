//! Nghiệm thu P-G89 ca 4, 5, 6, 6b: chỗ vượt số hay vòng có từ trước không chặn lượt của người khác.
use super::*;
use RemovalMode::*;

const HOLD: &str = "đang giữ";
/// Loại không giới hạn, không xét vòng: nơi mượn để ghi cạnh rồi chuyển đi.
const FREE: &str = "bảo hộ";

impl Fixture {
    /// Cạnh mà lõi không cho thêm, như sau một lượt gộp hồ sơ.
    fn force(&self, name: &str, a: usize, b: usize, spans: Vec<Span>) -> Relation {
        let mut r = self.edge(FREE, a, b, spans);
        self.add(&r).unwrap();
        r.type_id = self.ty(name);
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE rel_relations SET type_id=?1 WHERE relation_id=?2",
                    params![r.type_id.as_bytes(), r.id.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        r
    }
    fn drop_as(&self, type_id: Uuid, mode: &RemovalMode) {
        remove_type(
            &self.vault,
            &self.wiki,
            OpId::new(),
            type_id,
            mode.clone(),
            6,
        )
        .unwrap();
    }
    fn lift(&self, type_id: Uuid) -> Result<i64, AppError> {
        restore_type(&self.vault, OpId::new(), type_id, 8)
    }
    /// Hai cách bỏ loại: gỡ hết, hay chuyển sang loại không giới hạn.
    fn modes(&self) -> [RemovalMode; 2] {
        let convert = Convert {
            to: self.ty(FREE),
            reversed: vec![],
            kept: vec![],
        };
        [RemoveAll, convert]
    }
    /// Quan hệ được nhớ ở lượt bỏ loại mới nhất.
    fn remembered(&self) -> std::collections::BTreeSet<Uuid> {
        let payload: String = self
            .vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT payload FROM core_events WHERE event_kind='rel.type_removed'
                     ORDER BY seq DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )?)
            })
            .unwrap();
        let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
        serde_json::from_value(payload["items"].clone()).unwrap()
    }
}

// Ca 4: món đồ 1 có hai người giữ, chuyển một cạnh của người khác, đồ khác.
#[test]
fn an_old_overflow_elsewhere_does_not_block_a_conversion() {
    let f = ready();
    f.force(HOLD, 0, 1, vec![]);
    f.force(HOLD, 2, 1, vec![f.span(1, 9)]);
    let r = f.edge(FREE, 0, 3, vec![f.span(2, 5)]);
    f.add(&r).unwrap();
    f.convert(&r, HOLD).unwrap();
    assert_eq!(f.read_edge(&r).type_id, f.ty(HOLD));
}

// Ca 5: thêm người thứ ba vào đúng món đồ đó thì từ chối, nêu đúng cặp đang chuyển.
#[test]
fn joining_an_old_overflow_names_the_incoming_pair() {
    let f = ready();
    f.force(HOLD, 0, 1, vec![]);
    f.force(HOLD, 2, 1, vec![]);
    let fine = f.edge(FREE, 0, 3, vec![f.span(1, 3)]);
    f.add(&fine).unwrap();
    let third = f.edge(FREE, 3, 1, vec![f.span(4, 6)]);
    create_relation(&f.vault, &f.wiki, &third, 4).unwrap();
    let error = f.reject("input.invalid", || f.convert(&fine, HOLD));
    assert_eq!(error.detail, Some(third.id.to_string()));
    assert_issue(error, "type_id", "max_count_exceeded");
}

/// Hai đầu và khoảng Chương, trống là suốt Truyện.
type Link = (usize, usize, Option<(usize, usize)>);

/// Một bộ quan hệ có sẵn ở đích và một quan hệ muốn đưa vào.
struct Plan {
    name: &'static str,
    old: Vec<Link>,
    new: Link,
    refused: bool,
}

// Bất biến 2: thêm một quan hệ và chuyển cả loại cho cùng một kết luận về số tối đa.
#[test]
fn adding_and_converting_agree_on_the_limit() {
    let plan = |name, old: &[_], new, refused| Plan {
        name,
        old: old.to_vec(),
        new,
        refused,
    };
    let pair = "đính ước";
    for p in [
        plan(HOLD, &[], (0, 1, None), false),
        plan(HOLD, &[(2, 1, None)], (0, 1, None), true),
        plan(HOLD, &[(2, 1, Some((1, 5)))], (0, 1, Some((5, 9))), true),
        plan(HOLD, &[(2, 1, Some((1, 5)))], (0, 1, Some((6, 9))), false),
        plan(HOLD, &[(0, 1, None), (2, 1, None)], (3, 2, None), false),
        plan(HOLD, &[(0, 1, None), (2, 1, None)], (3, 1, None), true),
        plan(
            HOLD,
            &[(0, 1, Some((1, 5))), (2, 1, Some((4, 8)))],
            (3, 1, Some((9, 12))),
            false,
        ),
        plan(
            HOLD,
            &[(0, 1, Some((1, 5))), (2, 1, Some((4, 8)))],
            (3, 1, Some((7, 12))),
            true,
        ),
        plan(
            pair,
            &[(0, 1, Some((1, 5))), (1, 2, Some((4, 8)))],
            (2, 3, Some((20, 25))),
            false,
        ),
        plan(pair, &[(0, 1, None), (1, 2, None)], (3, 1, None), true),
        plan(pair, &[(0, 1, None), (1, 2, None)], (2, 3, None), true),
    ] {
        let outcome = |converting: bool| {
            let f = ready();
            let mut custom = request(f.scope, Some(5));
            (custom.directed, custom.max_count) = (false, Some(1));
            custom.name = pair.into();
            create_relation_type(&f.vault, custom, 2).unwrap();
            let spans = |at: Option<(usize, usize)>| at.map(|(a, b)| f.span(a, b));
            for &(a, b, at) in &p.old {
                f.force(p.name, a, b, spans(at).into_iter().collect());
            }
            let (a, b, at) = p.new;
            let r = f.edge(FREE, a, b, spans(at).into_iter().collect());
            if !converting {
                let type_id = f.ty(p.name);
                return f.add(&Relation { type_id, ..r }).err();
            }
            f.add(&r).unwrap();
            // Loại không hướng nhận cạnh có hướng mà không cần chọn chiều.
            f.convert(&r, p.name).err()
        };
        let [added, converted] = [false, true].map(|converting| {
            let error = outcome(converting)?;
            assert_issue(error.clone(), "type_id", "max_count_exceeded");
            Some(error.code)
        });
        assert_eq!(added, converted, "{} {:?} {:?}", p.name, p.old, p.new);
        assert_eq!(added.is_some(), p.refused, "{} {:?}", p.name, p.new);
    }
}

// Ca 6: bỏ loại đang vượt số rồi lấy lại, gửi lại lượt bỏ không đổi gì.
#[test]
fn a_type_over_its_limit_can_come_back() {
    for mode in 0..2 {
        let f = ready();
        let a = f.force(HOLD, 0, 1, vec![]);
        let b = f.force(HOLD, 2, 1, vec![f.span(1, 9)]);
        let alone = f.force(HOLD, 0, 3, vec![f.span(2, 5)]);
        // Cùng món đồ nhưng khác lúc với `b`; cạnh `a` suốt Truyện nên vẫn chung chỗ vượt số.
        let later = f.force(HOLD, 3, 1, vec![f.span(20, 30)]);
        f.drop_as(a.type_id, &f.modes()[mode]);
        assert_eq!(f.lift(a.type_id).unwrap(), 0);
        assert_eq!(f.remembered(), [a.id, b.id, later.id].into());
        for r in [&a, &b, &alone, &later] {
            assert_eq!(f.read_edge(r), *r);
        }
        // Bỏ và lấy lại lần nữa vẫn được.
        f.drop_as(a.type_id, &f.modes()[mode]);
        assert_eq!(f.lift(a.type_id).unwrap(), 0);
    }
}

// Ca 6: quan hệ khác chen vào chỗ vượt số trong lúc loại đang bỏ thì vẫn từ chối.
#[test]
fn a_new_overlap_still_blocks_the_return() {
    let f = ready();
    let a = f.force(HOLD, 0, 1, vec![f.span(1, 9)]);
    f.force(HOLD, 2, 1, vec![f.span(5, 9)]);
    let later = f.force(HOLD, 3, 1, vec![f.span(20, 30)]);
    f.drop_as(a.type_id, &f.modes()[1]);
    replace_spans(&f.vault, f.context, later.id, &[f.span(8, 30)]).unwrap();
    let error = f.reject("input.invalid", || f.lift(a.type_id));
    assert_eq!(error.detail, Some(later.id.to_string()));
    assert_issue(error, "type_id", "max_count_exceeded");
    replace_spans(&f.vault, f.context, later.id, &later.spans).unwrap();
    assert_eq!(f.lift(a.type_id).unwrap(), 0);
}

// Ca 6, hồi quy, xanh trên mã cũ: sự kiện đã dọn thì như trước phiếu này.
#[test]
fn without_the_event_the_old_rule_applies() {
    let f = ready();
    let a = f.force(HOLD, 0, 1, vec![]);
    f.force(HOLD, 2, 1, vec![]);
    f.drop_as(a.type_id, &RemoveAll);
    f.vault
        .write(DbFile::Workspace, |tx| {
            Ok(tx.execute("DELETE FROM core_events", [])?)
        })
        .unwrap();
    let error = f.reject("input.invalid", || f.lift(a.type_id));
    assert_issue(error, "type_id", "max_count_exceeded");
}

// Ca 6b: vòng ba người có sẵn; chỉ các cạnh trên vòng được nhớ.
#[test]
fn a_type_with_an_old_cycle_can_come_back() {
    for mode in 0..2 {
        let f = ready();
        let ring = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| f.force(MASTER, a, b, vec![]));
        let branch = f.force(MASTER, 2, 3, vec![]);
        let type_id = branch.type_id;
        f.drop_as(type_id, &f.modes()[mode]);
        assert_eq!(f.lift(type_id).unwrap(), 0);
        assert_eq!(f.remembered(), ring.iter().map(|r| r.id).collect());
        for r in ring.iter().chain([&branch]) {
            assert_eq!(f.read_edge(r), *r);
        }
    }
}

// Ca 6b: hai vòng ở hai lúc khác nhau đều được nhớ; vòng mới bám vào cạnh cũ vẫn bị chặn.
#[test]
fn every_old_cycle_is_remembered_and_a_new_one_blocks() {
    let f = ready();
    let early = [(0, 1), (1, 0)].map(|(a, b)| f.force(MASTER, a, b, vec![f.span(1, 5)]));
    let late = [(2, 3), (3, 2)].map(|(a, b)| f.force(MASTER, a, b, vec![f.span(10, 15)]));
    let link = f.force(MASTER, 1, 2, vec![f.span(1, 15)]);
    let back = f.force(MASTER, 2, 0, vec![f.span(20, 25)]);
    f.drop_as(link.type_id, &f.modes()[1]);
    let expected = early.iter().chain(&late).map(|r| r.id).collect();
    assert_eq!(f.remembered(), expected);
    replace_spans(&f.vault, f.context, back.id, &[f.span(3, 25)]).unwrap();
    let error = f.reject("input.invalid", || f.lift(link.type_id));
    assert_issue(error, "target_id", "cycle");
    replace_spans(&f.vault, f.context, back.id, &back.spans).unwrap();
    assert_eq!(f.lift(link.type_id).unwrap(), 0);
}

// Ca 6, kề bên: loại không có gì sai thì không nhớ gì, và cạnh đã gỡ riêng không được kể.
#[test]
fn a_sound_type_remembers_nothing() {
    let f = ready();
    let a = f.force(HOLD, 0, 1, vec![]);
    let gone = f.force(HOLD, 2, 1, vec![]);
    remove_relation(&f.vault, f.context, OpId::new(), gone.id, &[], 5).unwrap();
    f.drop_as(a.type_id, &RemoveAll);
    assert!(f.remembered().is_empty());
    assert_eq!(f.lift(a.type_id).unwrap(), 0);
}
