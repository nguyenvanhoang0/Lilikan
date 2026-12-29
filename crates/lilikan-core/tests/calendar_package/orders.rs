//! Ghép quan hệ thứ tự của gói vào máy theo cặp sự kiện.
use super::*;
use EventOrder::{After, Before, Same};

impl Machine {
    fn order(&self, left: Uuid, right: Uuid, order: Option<EventOrder>) {
        self.run(|tx| set_event_order(tx, self.ctx, left, right, order, 9))
    }
    fn rename(&self, event: Uuid, title: &str) {
        self.run(|tx| update_event(tx, self.ctx, event, title, None))
    }
    fn orders(&self) -> Vec<(Uuid, Uuid, String)> {
        self.run(|tx| {
            Ok(tx
                .prepare(
                    "SELECT left_event_id,right_event_id,constraint_code FROM cal_event_constraints
                     WHERE context_id=? ORDER BY 1,2",
                )?
                .query_map([self.ctx.to_bytes()], |r| {
                    let id = |i| r.get(i).map(Uuid::from_bytes);
                    Ok((id(0)?, id(1)?, r.get(2)?))
                })?
                .collect::<Result<_, _>>()?)
        })
    }
}

fn before(left: Uuid, right: Uuid) -> (Uuid, Uuid, String) {
    (left, right, "before".into())
}

// Ca 8, 16: hai sự kiện của một cặp, mỗi bên mới, giữ hoặc lấy bản gói. Ở máy cặp đang là
// B trước A, trong gói là A trước B.
#[test]
fn pair_follows_both_event_choices() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Side {
        New,
        Keep,
        Take,
    }
    use Side::*;
    for left in [New, Side::Keep, Side::Take] {
        for right in [New, Side::Keep, Side::Take] {
            let (source, _) = Machine::new();
            let mut ids = [Uuid::nil(); 2];
            for (id, side) in ids.iter_mut().zip([left, right]) {
                if side != New {
                    *id = source.event("Cũ");
                }
            }
            let target = source.twin();
            for (id, side) in ids.iter_mut().zip([left, right]) {
                if side == New {
                    *id = source.event("Mới");
                } else {
                    source.rename(*id, "Gói");
                }
            }
            let [a, b] = ids;
            source.order(a, b, Some(Before));
            let known = left != New && right != New;
            if known {
                target.order(a, b, Some(After));
            }
            let decisions: Vec<_> = ids
                .into_iter()
                .zip([left, right])
                .filter(|(_, side)| *side != New)
                .map(|(id, side)| (id, if side == Side::Keep { KEEP } else { TAKE }))
                .collect();
            let job = target.import(&source.pack(), &decisions);
            let from_package = !known || (left, right) == (Side::Take, Side::Take);
            let expected = if from_package {
                before(a, b)
            } else {
                before(b, a)
            };
            assert_eq!(target.orders(), [expected], "{left:?} {right:?}");
            let result = if from_package {
                "take_incoming"
            } else {
                "keep_local"
            };
            assert_eq!(target.receipts(job, "cal_event_constraint"), [result]);
        }
    }
}
const KEEP: ImportDecision = ImportDecision::KeepLocal;
const TAKE: ImportDecision = ImportDecision::TakeIncoming;

// Hai đầu cùng lấy bản gói mà gói không có cặp: cặp ở máy bị bỏ. Lấy một đầu thì giữ.
#[test]
fn package_without_pair_removes_it_only_when_both_taken() {
    for (both, left) in [(true, 0), (false, 1)] {
        let (source, _) = Machine::new();
        let ids = [source.event("A"), source.event("B")];
        let target = source.twin();
        target.order(ids[0], ids[1], Some(Same));
        for id in ids {
            source.rename(id, "Đổi");
        }
        let second = if both { TAKE } else { KEEP };
        target.import(&source.pack(), &[(ids[0], TAKE), (ids[1], second)]);
        assert_eq!(target.orders().len(), left);
    }
}

// Hai máy tự đặt cùng một cặp thì hai ID khác nhau; lấy một đầu không được sinh hàng thứ hai.
#[test]
fn equal_pair_is_not_duplicated() {
    for order in [Before, Same] {
        let (source, _) = Machine::new();
        let [a, b] = ["A", "B"].map(|t| source.event(t));
        let target = source.twin();
        for m in [&source, &target] {
            m.order(a, b, Some(order));
        }
        source.rename(a, "Đổi");
        let ours = target.rows()["cal_event_constraints"].clone();
        target.import(&source.pack(), &[(a, TAKE)]);
        assert_eq!(target.rows()["cal_event_constraints"], ours);
    }
}

// Ca 9: gói có A trước B, máy có B trước C, C trước A.
#[test]
fn drops_only_pairs_that_close_a_cycle() {
    let (source, _) = Machine::new();
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|t| source.event(t));
    let target = source.twin();
    source.order(a, b, Some(Before));
    source.order(a, d, Some(Before));
    source.rename(a, "Đổi");
    target.order(b, c, Some(Before));
    target.order(c, a, Some(Before));
    let package = source.pack();

    let ours = target.orders();
    target.import(&package, &[(a, KEEP)]);
    assert_eq!(target.orders(), ours);

    let job = target.import(&package, &[(a, TAKE)]);
    let orders = target.orders();
    assert!(!orders.contains(&before(a, b)), "closes the cycle");
    assert!(orders.contains(&before(a, d)), "unrelated pair stays");
    assert!(ours.iter().all(|pair| orders.contains(pair)));
    let mut results = target.receipts(job, "cal_event_constraint");
    // Cặp bị bỏ không có đối tượng đích, nhưng vẫn có dòng biên nhận.
    results.sort();
    assert_eq!(results, ["keep_local", "take_incoming"]);

    // Bản sao không chung sự kiện với máy nên đủ cả hai cặp của gói.
    target.import(&package, &[(source.story.0, Copy)]);
    let copied = target.count("SELECT count(*) FROM cal_event_constraints") - 3;
    assert_eq!(copied, 2);
}

// «Đồng thời» nối hai đầu của một chuỗi «trước» cũng khép vòng, theo cả hai chiều lưu.
#[test]
fn same_time_can_close_a_cycle() {
    for flip in [false, true] {
        let (source, _) = Machine::new();
        let [a, b, c] = ["A", "B", "C"].map(|t| source.event(t));
        let target = source.twin();
        let (first, last) = if flip { (c, a) } else { (a, c) };
        target.order(first, b, Some(Before));
        target.order(b, last, Some(Before));
        source.order(a, c, Some(Same));
        source.rename(a, "Đổi");
        let ours = target.orders();
        target.import(&source.pack(), &[(a, TAKE)]);
        assert_eq!(target.orders(), ours);
    }
}

// Ca 15: cặp tác giả đã gỡ ở máy không sống lại khi giữ, hay khi cả hai sự kiện giống hệt.
#[test]
fn removed_pair_stays_removed() {
    let (source, _) = Machine::new();
    let [a, b] = ["A", "B"].map(|t| source.event(t));
    source.order(a, b, Some(Before));
    let target = source.twin();
    let package = source.pack();
    target.order(a, b, None);
    target.import(&package, &[]);
    assert!(target.orders().is_empty());
    target.rename(a, "Máy");
    target.import(&package, &[(a, KEEP), (source.story.0, KEEP)]);
    assert!(target.orders().is_empty());
}

// Miền hỗ trợ: chuỗi 10.000 sự kiện, ghép ngược từ cuối nên mỗi cặp phải đi hết phần đã ghép.
#[test]
fn merges_long_chain() {
    let (source, _) = Machine::new();
    let seed = |m: &Machine| {
        m.run(|tx| {
            let ctx = m.ctx.to_bytes();
            tx.execute(
                "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i<9999)
                 INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,created_utc_ms,
                 updated_utc_ms) SELECT unhex(printf('%032x',i+1)),'cal_event','m05_cal',?1,1,1
                 FROM n",
                [m.story.to_bytes()],
            )?;
            tx.execute(
                "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i<9999)
                 INSERT INTO cal_events(context_id,event_id,title)
                 SELECT ?1,unhex(printf('%032x',i+1)),'E' FROM n",
                [ctx],
            )?;
            tx.execute(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM n WHERE i<9999)
                 INSERT INTO cal_event_constraints(constraint_id,context_id,left_event_id,
                 right_event_id,constraint_code) SELECT unhex(printf('%032x',i+100000)),?1,
                 unhex(printf('%032x',i+1)),unhex(printf('%032x',i)),'before' FROM n",
                [ctx],
            )?;
            Ok(())
        })
    };
    let target = source.twin();
    seed(&source);
    target.import(&source.pack(), &[]);
    assert_eq!(target.orders().len(), 9999);
}
