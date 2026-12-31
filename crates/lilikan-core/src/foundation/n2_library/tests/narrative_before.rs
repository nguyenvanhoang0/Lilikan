//! Nghiệm thu P-G62 ở Chương và Quyển: mô-đun được gọi trước và sau khi mạch kể đổi.
//! Mô-đun giả giữ thứ tự cũ ở lần gọi trước rồi đối chiếu ở lần gọi sau.
use std::{
    any::Any,
    cell::{Cell, RefCell},
    time::Instant,
};

use rusqlite::{
    Transaction,
    trace::{TraceEvent, TraceEventCodes},
};

use super::{
    chapter_moves::{refused, request as group_move, set_archived, shelf, titled},
    narrative::{ResultOf, Tables, group, ids, movement, request, snapshot, tables},
    *,
};
use crate::common::{error::AppError, id::ContextId};

/// Một lời gọi. `held` là thứ tự mà chính mô-đun đó đọc được ở lần gọi trước.
#[derive(Clone, Debug, PartialEq)]
enum Call {
    Before {
        name: u8,
        chapters: Vec<ChapterId>,
        order: Vec<ChapterId>,
    },
    After {
        name: u8,
        kind: NarrativeKind,
        held: Vec<ChapterId>,
        order: Vec<ChapterId>,
    },
}

struct Keeper<'a> {
    name: u8,
    /// Các bảng ngay trước lượt: lần gọi trước phải thấy đúng như vậy.
    start: Tables,
    calls: &'a RefCell<Vec<Call>>,
}

fn order(tx: &Transaction<'_>, context_id: ContextId) -> ResultOf<Vec<ChapterId>> {
    let chapters = chapter::read_chapters(tx, context_id)?;
    Ok(chapters.into_iter().map(|c| c.chapter_id).collect())
}

impl NarrativeChangeHook for Keeper<'_> {
    fn before(
        &self,
        tx: &Transaction<'_>,
        context_id: ContextId,
        chapters: &[ChapterId],
    ) -> ResultOf<Option<Box<dyn Any>>> {
        assert_eq!(
            tables(tx)?,
            self.start,
            "something was written before the call"
        );
        let order = order(tx, context_id)?;
        self.calls.borrow_mut().push(Call::Before {
            name: self.name,
            chapters: chapters.to_vec(),
            order: order.clone(),
        });
        Ok(Some(Box::new((self.name, order))))
    }
    fn apply(&self, _: &Transaction<'_>, _: &NarrativeChange) -> ResultOf {
        unreachable!("the library calls apply_after")
    }
    fn apply_after(
        &self,
        tx: &Transaction<'_>,
        change: &NarrativeChange,
        held: Option<Box<dyn Any>>,
    ) -> ResultOf {
        let held = held.expect("the first call kept something");
        let (name, held) = *held.downcast::<(u8, Vec<ChapterId>)>().unwrap();
        assert_eq!(name, self.name);
        self.calls.borrow_mut().push(Call::After {
            name,
            kind: change.kind.clone(),
            held,
            order: order(tx, change.context_id)?,
        });
        Ok(())
    }
}

/// Chạy một lượt với hai mô-đun cùng nghe.
fn listen<T>(v: &Vault, run: impl FnOnce(&[&dyn NarrativeChangeHook]) -> ResultOf<T>) -> Vec<Call> {
    let calls = RefCell::default();
    let [first, second] = [1, 2].map(|name| Keeper {
        name,
        start: snapshot(v),
        calls: &calls,
    });
    run(&[&first, &second]).unwrap();
    calls.into_inner()
}

/// Lượt đổi mạch kể: mỗi mô-đun đúng một cặp, mọi lần gọi trước đứng trước mọi lần gọi sau.
/// `foretold` là danh sách mô-đun nhận ở lần gọi trước.
fn pair<T>(
    v: &Vault,
    s: StoryId,
    foretold: &[ChapterId],
    kind: NarrativeKind,
    run: impl FnOnce(&[&dyn NarrativeChangeHook]) -> ResultOf<T>,
) {
    let old = ids(v, s);
    let calls = listen(v, run);
    let new = ids(v, s);
    assert_ne!(old, new);
    let before = [1, 2].map(|name| Call::Before {
        name,
        chapters: foretold.to_vec(),
        order: old.clone(),
    });
    let after = [1, 2].map(|name| Call::After {
        name,
        kind: kind.clone(),
        held: old.clone(),
        order: new.clone(),
    });
    assert_eq!(calls, [before, after].concat());
}

/// Chỉ còn các lần gọi trước.
fn only_before(calls: &[Call]) -> bool {
    calls.len() == 2 && calls.iter().all(|call| matches!(call, Call::Before { .. }))
}

fn moved(ids: &[ChapterId]) -> NarrativeKind {
    NarrativeKind::Moved(ids.to_vec())
}

// Nghiệm thu P-G62 ca 1: kho ba Quyển và ba Chương ngoài Quyển.
#[test]
fn moves_call_each_module_before_and_after() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, books) = shelf(v, 12);

    // Một Chương, sang Quyển khác.
    let one = LibChapterMoveReq {
        before_chapter_id: Some(c[4]),
        ..movement(s, c[7], Some(books[1]))
    };
    pair(v, s, &[c[7]], moved(&[c[7]]), |h| {
        lib_chapter_move_with_hooks(v, one, 10, h)
    });

    // Nhiều Chương: danh sách theo thứ tự kể sau khi dời, không theo thứ tự các bước.
    let steps = [(c[10], Some(c[1])), (c[2], Some(c[10])), (c[5], None)];
    let many = group_move(v, s, MoveVolume::Existing(books[0]), &steps);
    let told = [c[2], c[10], c[5]];
    pair(v, s, &told, moved(&told), |h| {
        move_chapters(v, many.clone(), 11, h)
    });

    // Mọi Chương của Quyển 3, dời lên đầu Truyện và gom vào Quyển mới.
    let inside: Vec<_> = chapters(v, s, Some(books[2]))
        .iter()
        .map(|chapter| chapter.chapter_id)
        .collect();
    assert_eq!(inside, [c[6], c[8]]);
    let first = ids(v, s)[0];
    let steps: Vec<_> = inside.iter().map(|id| (*id, Some(first))).collect();
    let whole = group_move(v, s, MoveVolume::New, &steps);
    pair(v, s, &inside, moved(&inside), |h| {
        move_chapters(v, whole.clone(), 12, h)
    });
}

// Nghiệm thu P-G62 ca 5: hoàn tác là lượt mới, có đủ cặp gọi. Khóa cũ của Chương dời đi đã bị
// Chương khác giữ nên lượt hoàn tác phải xin khóa mới.
#[test]
fn undoing_a_move_has_its_own_pair() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, _) = shelf(v, 8);
    let steps = [(c[7], Some(c[0])), (c[6], Some(c[7]))];
    let there = group_move(v, s, MoveVolume::None, &steps);
    let told = [c[6], c[7]];
    pair(v, s, &told, moved(&told), |h| {
        move_chapters(v, there.clone(), 10, h)
    });
    titled(v, s, None);
    titled(v, s, None);
    let undo = OpId::new();
    let back =
        |h: &[&dyn NarrativeChangeHook]| undo_move_chapters(v, undo, there.op_id, 11, h, &[]);
    pair(v, s, &told, moved(&told), back);
    assert_eq!(listen(v, back), []);
}

// Nghiệm thu P-G62 ca 4, 5, kề bên: khóa cũ đang do Chương khác giữ. Hoàn tác đặt Chương ngay
// trước Chương đó, mà nó vốn đang đứng ở đấy, nên không gọi mô-đun nào. Mã Chương ngẫu nhiên, nếu
// xếp theo mã thì đúng một nửa số lần, nên lặp ở nhiều Truyện.
#[test]
fn undoing_to_a_taken_key_next_door_is_quiet() {
    let t = TestVault::new();
    let v = t.vault();
    for _ in 0..12 {
        let s = story(v);
        let [holder, other, away] = [(); 3].map(|()| titled(v, s, None));
        let key = |id| {
            let all = chapters(v, s, None);
            all.into_iter()
                .find(|c| c.chapter_id == id)
                .unwrap()
                .sort_key
        };
        let former = key(away);
        let there = group_move(v, s, MoveVolume::None, &[(away, Some(holder))]);
        move_chapters(v, there.clone(), 10, &[]).unwrap();
        lib_chapter_move(v, movement(s, holder, None), 11).unwrap();
        let front = LibChapterMoveReq {
            before_chapter_id: Some(away),
            ..movement(s, other, None)
        };
        lib_chapter_move(v, front, 12).unwrap();
        assert_eq!(key(holder), former);
        let still = [other, away, holder];
        assert_eq!(ids(v, s), still);

        let calls = listen(v, |h| {
            undo_move_chapters(v, OpId::new(), there.op_id, 13, h, &[])
        });
        assert_eq!(calls, []);
        assert_eq!(ids(v, s), still);
    }
}

// Nghiệm thu P-G62 ca 2: lần gọi trước chưa tính được Chương nào đổi nên danh sách rỗng.
#[test]
fn archives_and_restores_call_each_module_before_and_after() {
    use NarrativeKind::{Archived, Restored};
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, books) = shelf(v, 8);
    let one = || request(s, c[0]);
    let book = || request(s, books[0]);
    let single = vec![c[0]];

    pair(v, s, &[], Archived(single.clone()), |h| {
        archive_chapter(v, one(), 10, h)
    });
    let back = one();
    pair(v, s, &[], Restored(single.clone()), |h| {
        restore_chapter(v, back, false, 11, h)
    });
    pair(v, s, &[], Archived(single.clone()), |h| {
        undo_restore_chapter(v, one(), back.op_id, 12, h)
    });
    pair(v, s, &[], Restored(single), |h| {
        restore_chapter(v, one(), false, 13, h)
    });

    let inside = c[..2].to_vec();
    pair(v, s, &[], Archived(inside.clone()), |h| {
        lib_volume_delete_with_narrative_hooks(v, group(s, books[0]), 14, &[], h)
    });
    let back = book();
    pair(v, s, &[], Restored(inside.clone()), |h| {
        restore_volume(v, back, 15, &[], h)
    });
    pair(v, s, &[], Archived(inside.clone()), |h| {
        undo_restore_volume(v, book(), back.op_id, 16, &[], h)
    });
    pair(v, s, &[], Restored(inside), |h| {
        restore_volume(v, book(), 17, &[], h)
    });
}

// Nghiệm thu P-G62 ca 4: lượt không đổi mạch kể và lần gửi lại không gọi lần nào.
#[test]
fn quiet_moves_and_replays_call_nobody() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, books) = shelf(v, 8);
    // Đứng ngay trước Chương vốn đứng sau; rồi chỉ đổi Quyển, chỗ kể giữ nguyên.
    for volume in [books[0], books[1]] {
        let still = LibChapterMoveReq {
            before_chapter_id: Some(c[2]),
            ..movement(s, c[1], Some(volume))
        };
        assert_eq!(
            listen(v, |h| lib_chapter_move_with_hooks(v, still, 10, h)),
            []
        );
    }
    // Đi vòng trong nhóm rồi về đúng thứ tự cũ.
    let steps = [(c[5], Some(c[3])), (c[4], Some(c[5]))];
    let round = group_move(v, s, MoveVolume::None, &steps);
    let round = MoveChapters {
        moves: vec![(c[4], Some(c[5])), (c[3], Some(c[4]))],
        ..round
    };
    assert_eq!(listen(v, |h| move_chapters(v, round.clone(), 11, h)), []);
    assert_eq!(
        listen(v, |h| undo_move_chapters(
            v,
            OpId::new(),
            round.op_id,
            12,
            h,
            &[]
        )),
        []
    );

    let one = movement(s, c[0], None);
    let many = group_move(v, s, MoveVolume::None, &[(c[1], None)]);
    let (away, back) = (request(s, c[3]), request(s, c[3]));
    let (cut, regained) = (group(s, books[2]), request(s, books[2]));
    let run = |h: &[&dyn NarrativeChangeHook], step: usize| match step {
        0 => move_chapters(v, many.clone(), 13, h).map(drop),
        1 => lib_chapter_move_with_hooks(v, one, 13, h).map(drop),
        2 => archive_chapter(v, away, 13, h),
        3 => restore_chapter(v, back, false, 13, h),
        4 => lib_volume_delete_with_narrative_hooks(v, cut, 13, &[], h).map(drop),
        _ => restore_volume(v, regained, 13, &[], h),
    };
    for step in 0..6 {
        assert_eq!(listen(v, |h| run(h, step)).len(), 4, "step {step}");
        assert_eq!(listen(v, |h| run(h, step)), [], "step {step}");
    }
}

// Nghiệm thu P-G62 Bất biến 2: thứ đã giữ bị bỏ khi Quyển trống bị xóa hẳn hoặc khi lượt không
// làm Chương nào đổi.
#[test]
fn what_was_kept_is_dropped_when_nothing_changed() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, books) = shelf(v, 8);
    let empty = volume(v, s);
    let calls = listen(v, |h| {
        let gone = lib_volume_delete_with_narrative_hooks(v, group(s, empty), 10, &[], h)?;
        assert!(!gone.archived);
        Ok(())
    });
    assert!(only_before(&calls), "{calls:?}");

    // Quyển 1 chỉ còn Chương đang Lưu trữ: cất rồi lấy lại Quyển không đổi mạch kể.
    for id in &c[..2] {
        set_archived(v, s, *id, false);
    }
    let calls = listen(v, |h| {
        lib_volume_delete_with_narrative_hooks(v, group(s, books[0]), 11, &[], h)
    });
    assert!(only_before(&calls), "{calls:?}");
    let calls = listen(v, |h| restore_volume(v, request(s, books[0]), 12, &[], h));
    assert!(only_before(&calls), "{calls:?}");
}

/// Lỗi ở lần gọi trước.
struct Refuse;
impl NarrativeChangeHook for Refuse {
    fn before(
        &self,
        _: &Transaction<'_>,
        _: ContextId,
        _: &[ChapterId],
    ) -> ResultOf<Option<Box<dyn Any>>> {
        Err(AppError::new("db.busy"))
    }
    fn apply(&self, _: &Transaction<'_>, _: &NarrativeChange) -> ResultOf {
        unreachable!("the round stopped at the first call")
    }
}

// Nghiệm thu P-G62 ca 6 và Bất biến 4: lỗi ở lần gọi trước đi nguyên mã, không gì được ghi.
#[test]
fn an_error_in_the_first_call_writes_nothing() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, books) = shelf(v, 8);
    let done = group_move(v, s, MoveVolume::New, &[(c[7], Some(c[0]))]);
    move_chapters(v, done.clone(), 10, &[]).unwrap();
    set_archived(v, s, c[2], false);
    lib_volume_delete(v, group(s, books[2]), 11).unwrap();

    let h: &[&dyn NarrativeChangeHook] = &[&Refuse];
    let many = group_move(v, s, MoveVolume::New, &[(c[1], None)]);
    refused(v, "db.busy", || {
        lib_chapter_move_with_hooks(v, movement(s, c[0], None), 12, h)
    });
    refused(v, "db.busy", || move_chapters(v, many.clone(), 12, h));
    refused(v, "db.busy", || {
        undo_move_chapters(v, OpId::new(), done.op_id, 12, h, &[])
    });
    refused(v, "db.busy", || archive_chapter(v, request(s, c[0]), 12, h));
    refused(v, "db.busy", || {
        restore_chapter(v, request(s, c[2]), false, 12, h)
    });
    refused(v, "db.busy", || {
        lib_volume_delete_with_narrative_hooks(v, group(s, books[0]), 12, &[], h)
    });
    refused(v, "db.busy", || {
        restore_volume(v, request(s, books[2]), 12, &[], h)
    });
}

// Nghiệm thu P-G62 ca 1, 4 và 5 với 200 lượt ngẫu nhiên: thứ tự tính trước khi ghi luôn khớp thứ
// tự đọc sau khi ghi, kể cả khi có Chương Lưu trữ hay Chương mới giữ khóa cũ.
#[test]
fn the_foretold_order_always_matches_the_written_one() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, books) = shelf(v, 16);
    let mut state = 62_u64;
    let mut pick = |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((state >> 33) % u64::try_from(limit).unwrap()).unwrap()
    };
    let check = |run: &dyn Fn(&[&dyn NarrativeChangeHook]) -> ResultOf| {
        let old = ids(v, s);
        let calls = listen(v, run);
        if ids(v, s) == old {
            assert_eq!(calls, []);
            return false;
        }
        let [
            Call::Before { chapters, .. },
            _,
            Call::After { kind, .. },
            _,
        ] = &calls[..]
        else {
            panic!("expected one pair per module, got {calls:?}");
        };
        assert_eq!(*kind, moved(chapters));
        true
    };
    let (mut loud, mut quiet, mut undone) = (0, 0, 0);
    for round in 0..200 {
        let now = ids(v, s);
        let mut steps: Vec<(ChapterId, Option<ChapterId>)> = vec![];
        for _ in 0..=pick(4) {
            let (id, anchor) = (now[pick(now.len())], now.get(pick(now.len() + 1)).copied());
            if anchor != Some(id) && steps.iter().all(|(used, _)| *used != id) {
                steps.push((id, anchor));
            }
        }
        if steps.is_empty() {
            continue;
        }
        let target = books
            .get(pick(4))
            .map_or(MoveVolume::None, |book| MoveVolume::Existing(*book));
        let req = group_move(v, s, target, &steps);
        if check(&|h| move_chapters(v, req.clone(), 10, h).map(drop)) {
            loud += 1;
        } else {
            quiet += 1;
        }
        let bystander = now[pick(now.len())];
        let free = steps.iter().all(|(id, _)| *id != bystander);
        match pick(3) {
            0 if free => set_archived(v, s, bystander, false),
            1 if round % 4 == 0 => {
                titled(v, s, None);
            }
            _ => {}
        }
        if pick(2) == 0 {
            check(&|h| undo_move_chapters(v, OpId::new(), req.op_id, 11, h, &[]));
            undone += 1;
        }
    }
    assert!(
        loud > 100 && quiet > 5 && undone > 50,
        "{loud} {quiet} {undone}"
    );
}

// Nghiệm thu P-G62 ca 4, kề bên: kho cũ có hai Chương trùng khóa thì Chương dời tới đứng trước cả
// hai, nên dời vào trước Chương thứ hai có khi không đổi gì.
#[test]
fn chapters_sharing_a_key_are_foretold_as_written() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, _) = shelf(v, 4);
    v.write(DbFile::Workspace, |tx| {
        Ok(tx.execute(
            "UPDATE chapter_placements SET sort_key =
                 (SELECT sort_key FROM chapter_placements WHERE chapter_id = ?1)
             WHERE chapter_id = ?2",
            params![c[2].to_bytes(), c[3].to_bytes()],
        )?)
    })
    .unwrap();
    let tied = ids(v, s);
    let to_second = |id| LibChapterMoveReq {
        before_chapter_id: Some(tied[3]),
        ..movement(s, id, None)
    };
    let run = |id| listen(v, |h| lib_chapter_move_with_hooks(v, to_second(id), 10, h));
    assert_eq!(run(tied[1]), []);
    assert_eq!(ids(v, s), tied);
    assert_eq!(run(tied[0]).len(), 4);
    assert_eq!(ids(v, s), [tied[1], tied[0], tied[2], tied[3]]);
}

/// Mô-đun như mọi mô-đun đang có: chỉ khai `apply`.
struct Plain(Cell<usize>);
impl NarrativeChangeHook for Plain {
    fn apply(&self, _: &Transaction<'_>, _: &NarrativeChange) -> ResultOf {
        self.0.set(self.0.get() + 1);
        Ok(())
    }
}

thread_local! { static STATEMENTS: Cell<usize> = const { Cell::new(0) }; }

/// Số câu SQL của một lượt.
fn statements<T>(v: &Vault, run: impl FnOnce() -> ResultOf<T>) -> usize {
    let trace = |hook: Option<fn(TraceEvent<'_>)>| {
        v.write(DbFile::Workspace, |tx| {
            let events = hook.map_or(TraceEventCodes::empty(), |_| {
                TraceEventCodes::SQLITE_TRACE_STMT
            });
            tx.trace_v2(events, hook);
            Ok(())
        })
        .unwrap();
    };
    trace(Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)));
    STATEMENTS.set(0);
    run().unwrap();
    let count = STATEMENTS.get();
    trace(None);
    count
}

// Nghiệm thu P-G62 ca 7 và Bất biến 3 (hồi quy, xanh trên mã cũ): mô-đun chỉ khai `apply` vẫn
// được gọi một lần mỗi lượt. Lượt dời không thêm câu SQL nào, Lưu trữ và khôi phục vẫn thêm đúng
// hai lần đọc mạch kể như trước phiếu này.
#[test]
fn modules_without_a_first_call_cost_nothing_more() {
    let t = TestVault::new();
    let v = t.vault();
    let count = |hooks: &[&dyn NarrativeChangeHook]| {
        let (s, c, books) = shelf(v, 8);
        let one = LibChapterMoveReq {
            before_chapter_id: Some(c[1]),
            ..movement(s, c[5], None)
        };
        let steps = [(c[7], Some(c[0])), (c[6], Some(c[7]))];
        let many = group_move(v, s, MoveVolume::None, &steps);
        let moves = [
            statements(v, || move_chapters(v, many.clone(), 10, hooks)),
            statements(v, || {
                undo_move_chapters(v, OpId::new(), many.op_id, 11, hooks, &[])
            }),
            statements(v, || lib_chapter_move_with_hooks(v, one, 12, hooks)),
        ];
        let lifecycles = [
            statements(v, || archive_chapter(v, request(s, c[4]), 13, hooks)),
            statements(v, || restore_chapter(v, request(s, c[4]), false, 14, hooks)),
            statements(v, || {
                lib_volume_delete_with_narrative_hooks(v, group(s, books[0]), 15, &[], hooks)
            }),
            statements(v, || {
                restore_volume(v, request(s, books[0]), 16, &[], hooks)
            }),
        ];
        (moves, lifecycles)
    };
    let (moves, lifecycles) = count(&[]);
    assert!(moves.iter().chain(&lifecycles).all(|count| *count > 5));
    let plain = Plain(Cell::new(0));
    assert_eq!(count(&[&plain]), (moves, lifecycles.map(|count| count + 2)));
    assert_eq!(plain.0.get(), 7);
}

// Đo thời gian P-G62 ca 7: dời 500 trong 3.000 Chương, chạy tay với --ignored --nocapture.
#[test]
#[ignore = "3000 chapters, timing only"]
fn foretelling_500_of_3000_chapters() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, _) = shelf(v, 3000);
    let steps: Vec<_> = (0..500).map(|i| (c[i * 6 + 1], Some(c[0]))).collect();
    let plain = Plain(Cell::new(0));
    let hooks: [&[&dyn NarrativeChangeHook]; 2] = [&[], &[&plain]];
    for round in 0..3 {
        let times = hooks.map(|hooks| {
            let req = group_move(v, s, MoveVolume::None, &steps);
            let clock = Instant::now();
            move_chapters(v, req.clone(), 10, hooks).unwrap();
            let there = clock.elapsed();
            let clock = Instant::now();
            undo_move_chapters(v, OpId::new(), req.op_id, 11, hooks, &[]).unwrap();
            (there, clock.elapsed())
        });
        eprintln!(
            "round {round}: (move, undo) without {:?}, with {:?}",
            times[0], times[1]
        );
    }
}
