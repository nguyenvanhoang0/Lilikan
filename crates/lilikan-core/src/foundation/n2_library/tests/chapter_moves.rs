use std::collections::{HashMap, HashSet};

use super::{
    narrative::{Fail, Log, history, replay, snapshot},
    *,
};
use crate::common::{error::AppError, id::ContextId};

pub(super) fn context(v: &Vault, s: StoryId) -> ContextId {
    lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id
}

pub(super) fn request(
    v: &Vault,
    s: StoryId,
    volume: MoveVolume,
    moves: &[(ChapterId, Option<ChapterId>)],
) -> MoveChapters {
    let context_id = context(v, s);
    MoveChapters {
        op_id: OpId::new(),
        story_id: s,
        context_id,
        stamp: v
            .read(DbFile::Workspace, |db| narrative_stamp(db, context_id))
            .unwrap(),
        volume,
        moves: moves.to_vec(),
    }
}

pub(super) fn shift(v: &Vault, req: &MoveChapters) -> Result<LibChaptersMoveRes, AppError> {
    move_chapters(v, req.clone(), 10, &[])
}

pub(super) fn undo(v: &Vault, req: &MoveChapters) -> Result<(), AppError> {
    undo_move_chapters(v, OpId::new(), req.op_id, 20, &[], &[])
}

pub(super) fn single(
    v: &Vault,
    s: StoryId,
    c: ChapterId,
    volume_id: Option<VolumeId>,
    before: Option<ChapterId>,
) {
    let req = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id: s,
        chapter_id: c,
        volume_id,
        context_id: None,
        before_chapter_id: before,
    };
    lib_chapter_move(v, req, 15).unwrap();
}

pub(super) fn delete(v: &Vault, s: StoryId, b: VolumeId) -> LibVolumeDeleteReq {
    let req = LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id: s,
        volume_id: b,
        context_id: None,
        mode: None,
        hide_turns: None,
    };
    lib_volume_delete(v, req, 15).unwrap();
    req
}

pub(super) fn volumes(v: &Vault, s: StoryId) -> Vec<VolumeId> {
    let res = lib_story_get(v, LibStoryGetReq { story_id: s }).unwrap();
    res.volumes.iter().map(|b| b.volume_id).collect()
}

pub(super) fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code.to_string()
}

/// Từ chối mà không đổi hàng nào.
pub(super) fn refused<T: std::fmt::Debug>(
    v: &Vault,
    expected: &str,
    f: impl FnOnce() -> Result<T, AppError>,
) {
    let before = snapshot(v);
    assert_eq!(code(f()), expected);
    assert_eq!(snapshot(v), before);
}

pub(super) fn operations(v: &Vault) -> i64 {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row("SELECT count(*) FROM structure_ops", [], |r| r.get(0))?)
    })
    .unwrap()
}

/// Truyện có một Quyển đủ tên với hai Chương, rồi hai Chương ngoài Quyển.
fn setup(v: &Vault) -> (StoryId, VolumeId, [ChapterId; 4]) {
    let s = story(v);
    let b = volume(v, s);
    let inside = [chapter(v, s, Some(b)), chapter(v, s, Some(b))];
    let outside = titled_pair(v, s);
    (s, b, [inside[0], inside[1], outside[0], outside[1]])
}

fn titled_pair(v: &Vault, s: StoryId) -> [ChapterId; 2] {
    [(); 2].map(|()| titled(v, s, None))
}

/// Chương có tên, để lượt thêm sau không mở lại Chương trống.
pub(super) fn titled(v: &Vault, s: StoryId, b: Option<VolumeId>) -> ChapterId {
    let id = chapter(v, s, b);
    rename(v, "chapters", "chapter_id", id.0);
    id
}

fn rename(v: &Vault, table: &str, key: &str, id: Uuid) {
    let sql = format!("UPDATE {table} SET title = 'Tên' WHERE {key} = ?1");
    v.write(DbFile::Workspace, |tx| {
        Ok(tx.execute(&sql, [id.as_bytes()])?)
    })
    .unwrap();
}

/// Gom hai Chương ngoài Quyển vào Quyển mới.
fn gather(
    v: &Vault,
) -> (
    StoryId,
    [ChapterId; 4],
    MoveChapters,
    VolumeId,
    Vec<Chapter>,
) {
    let (s, _, ids) = setup(v);
    let before = chapters(v, s, None);
    let req = request(v, s, MoveVolume::New, &[(ids[2], None), (ids[3], None)]);
    let res = shift(v, &req).unwrap();
    assert!(res.volume_created);
    (s, ids, req, res.volume_id.unwrap(), before)
}

// Nghiệm thu P-A65 ca 1.
#[test]
fn gathers_into_a_new_volume_and_back_across_reopen() {
    let mut t = TestVault::new();
    let (s, b, ids) = setup(t.vault());
    let before = chapters(t.vault(), s, None);
    let v = t.reopen();
    let req = request(v, s, MoveVolume::New, &[(ids[2], None), (ids[3], None)]);
    let count = operations(v);
    let res = shift(v, &req).unwrap();
    let new = res.volume_id.unwrap();
    assert!(res.volume_created);

    let v = t.reopen();
    assert_eq!(volumes(v, s), [b, new]);
    let inside = chapters(v, s, Some(new));
    assert_eq!(
        inside.iter().map(|c| c.chapter_id).collect::<Vec<_>>(),
        ids[2..]
    );
    assert_eq!(operations(v), count + 1);
    history(v, req.op_id, "gather", None);

    let op = OpId::new();
    undo_move_chapters(v, op, req.op_id, 20, &[], &[]).unwrap();
    let v = t.reopen();
    assert_eq!(chapters(v, s, None), before);
    assert_eq!(volumes(v, s), [b]);
    assert_eq!(operations(v), count + 2);
    history(v, op, "group_move", Some(req.op_id));
}

type Step = (usize, Option<usize>, String, [Option<i64>; 2]);

/// Mạch kể so được giữa hai Truyện: số thứ tự lúc tạo của Chương, của Quyển, khóa và số Chương.
fn shape(v: &Vault, s: StoryId, ids: &[ChapterId], books: &[VolumeId]) -> Vec<Step> {
    let context = context(v, s);
    v.read(DbFile::Workspace, |db| chapter::read_chapters(db, context))
        .unwrap()
        .into_iter()
        .map(|c| {
            (
                ids.iter().position(|id| *id == c.chapter_id).unwrap(),
                c.volume_id
                    .map(|b| books.iter().position(|id| *id == b).unwrap()),
                c.sort_key,
                [c.position_no, c.chapter_no],
            )
        })
        .collect()
}

pub(super) fn shelf(v: &Vault, count: usize) -> (StoryId, Vec<ChapterId>, Vec<VolumeId>) {
    let s = story(v);
    rename(v, "stories", "story_id", s.0);
    let books: Vec<_> = (0..3)
        .map(|_| {
            let b = volume(v, s);
            rename(v, "volumes", "volume_id", b.0);
            b
        })
        .collect();
    let ids = (0..count)
        .map(|i| titled(v, s, books.get(i * 4 / count).copied()))
        .collect();
    (s, ids, books)
}

// Nghiệm thu P-A65 ca 2.
#[test]
fn interleaved_group_equals_single_moves() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, a, ab) = shelf(v, 12);
    let (r, b, bb) = shelf(v, 12);
    // Bước sau đứng trước một Chương vừa được dời ở bước trước.
    let steps = [
        (9, Some(1)),
        (4, Some(1)),
        (11, Some(4)),
        (0, Some(9)),
        (6, None),
    ];
    let moves = steps.map(|(c, before)| (a[c], before.map(|i: usize| a[i])));
    shift(v, &request(v, s, MoveVolume::Existing(ab[0]), &moves)).unwrap();
    for (c, before) in steps {
        single(v, r, b[c], Some(bb[0]), before.map(|i: usize| b[i]));
    }
    assert_eq!(shape(v, s, &a, &ab), shape(v, r, &b, &bb));
    let order: Vec<_> = shape(v, s, &a, &ab).into_iter().map(|c| c.0).collect();
    assert_eq!(order, [0, 9, 11, 4, 1, 2, 3, 5, 7, 8, 10, 6]);
}

// Nghiệm thu P-A65: 200 lượt nhóm bằng chuỗi lệnh lẻ, rồi hoàn tác ngược về đầu.
#[test]
fn random_groups_equal_single_moves_and_undo_to_the_start() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, a, ab) = shelf(v, 24);
    let (r, b, bb) = shelf(v, 24);
    let start = chapters(v, s, None);
    let mut state = 65_u64;
    let mut pick = |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((state >> 33) % u64::try_from(limit).unwrap()).unwrap()
    };
    let mut done = vec![];
    for _ in 0..200 {
        let book = pick(4);
        let mut used = HashSet::new();
        let steps: Vec<_> = (0..=pick(5))
            .map(|_| (pick(24), Some(pick(25)).filter(|i| *i < 24)))
            .filter(|(c, before)| *before != Some(*c) && used.insert(*c))
            .collect();
        if steps.is_empty() {
            continue;
        }
        let moves: Vec<_> = steps
            .iter()
            .map(|(c, before)| (a[*c], before.map(|i| a[i])))
            .collect();
        let target = ab
            .get(book)
            .map_or(MoveVolume::None, |b| MoveVolume::Existing(*b));
        let req = request(v, s, target, &moves);
        shift(v, &req).unwrap();
        for (c, before) in steps {
            single(v, r, b[c], bb.get(book).copied(), before.map(|i| b[i]));
        }
        assert_eq!(shape(v, s, &a, &ab), shape(v, r, &b, &bb));
        done.push(req);
    }
    assert!(done.len() > 150);
    for req in done.iter().rev() {
        undo(v, req).unwrap();
    }
    assert_eq!(chapters(v, s, None), start);
}

// Nghiệm thu P-A65 ca 3.
#[test]
fn foreign_chapter_cancels_every_step() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, ids) = setup(v);
    let other = story(v);
    let foreign = chapter(v, other, None);
    let steps = [
        (ids[2], None),
        (ids[3], None),
        (foreign, None),
        (ids[0], None),
        (ids[1], None),
    ];
    let req = request(v, s, MoveVolume::New, &steps);
    refused(v, "notfound.object", || shift(v, &req));
}

// Nghiệm thu P-A65 ca 4.
#[test]
fn stale_preview_is_refused_but_a_rename_is_not() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, ids) = setup(v);
    let steps = [(ids[2], None), (ids[3], None)];
    let old = request(v, s, MoveVolume::New, &steps);
    let added = titled(v, s, None);
    refused(v, "conflict.stale", || shift(v, &old));

    let old = request(v, s, MoveVolume::New, &steps);
    archive_chapter(
        v,
        LifecycleReq {
            op_id: OpId::new(),
            story_id: s,
            context_id: None,
            id: added,
        },
        11,
        &[],
    )
    .unwrap();
    refused(v, "conflict.stale", || shift(v, &old));

    // Chỉ đổi Quyển, khóa thứ tự giữ nguyên.
    let old = request(v, s, MoveVolume::New, &steps);
    single(v, s, ids[1], None, Some(ids[2]));
    refused(v, "conflict.stale", || shift(v, &old));

    let named = request(v, s, MoveVolume::New, &steps);
    rename(v, "chapters", "chapter_id", ids[0].0);
    rename(v, "volumes", "volume_id", b.0);
    shift(v, &named).unwrap();
}

// Nghiệm thu P-A65 ca 5, thêm Chương đã Lưu trữ và Quyển cũ không còn.
#[test]
fn undo_refuses_when_a_chapter_moved_on() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, ids, req, new, _) = gather(v);
    single(v, s, ids[2], Some(new), None);
    refused(v, "conflict.state", || undo(v, &req));

    let (s, ids, req, _, _) = gather(v);
    archive_chapter(
        v,
        LifecycleReq {
            op_id: OpId::new(),
            story_id: s,
            context_id: None,
            id: ids[3],
        },
        11,
        &[],
    )
    .unwrap();
    refused(v, "conflict.state", || undo(v, &req));

    let (s, b, ids) = setup(v);
    let req = request(v, s, MoveVolume::None, &[(ids[0], None), (ids[1], None)]);
    shift(v, &req).unwrap();
    delete(v, s, b);
    refused(v, "conflict.state", || undo(v, &req));
}

// Nghiệm thu P-A65 ca 6, thêm bản thảo và Chương đang Lưu trữ trong Quyển mới.
#[test]
fn undo_keeps_a_new_volume_that_holds_something() {
    let t = TestVault::new();
    let v = t.vault();
    for case in 0..3 {
        let (s, ids, req, new, before) = gather(v);
        match case {
            0 | 1 => {
                let extra = titled(v, s, Some(new));
                if case == 1 {
                    let id = LifecycleReq {
                        op_id: OpId::new(),
                        story_id: s,
                        context_id: None,
                        id: extra,
                    };
                    archive_chapter(v, id, 11, &[]).unwrap();
                }
            }
            _ => {
                let context = context(v, s);
                v.write(DbFile::Workspace, |tx| {
                    crate::foundation::n3_editor::create_doc(
                        tx,
                        crate::foundation::n3_editor::EdDocCreateReq {
                            op_id: OpId::new(),
                            context_id: context,
                            volume_id: Some(new),
                            title: "Bản thảo".into(),
                            doc_kind: crate::foundation::n3_editor::DocKind::Prose,
                            language_tag: "vi".into(),
                        },
                    )
                })
                .unwrap();
            }
        }
        undo(v, &req).unwrap();
        let after: Vec<_> = chapters(v, s, None)
            .into_iter()
            .filter(|c| ids.contains(&c.chapter_id))
            .collect();
        assert_eq!(after, before);
        assert!(volumes(v, s).contains(&new), "case {case}");
    }
}

// Nghiệm thu P-A65 ca 7.
#[test]
fn undo_keeps_a_named_new_volume() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, req, new, before) = gather(v);
    rename(v, "volumes", "volume_id", new.0);
    undo(v, &req).unwrap();
    assert_eq!(chapters(v, s, None), before);
    assert!(volumes(v, s).contains(&new));
}

// Nghiệm thu P-A65 ca 8.
#[test]
fn new_volume_reuses_the_empty_one() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, ids) = setup(v);
    let empty = volume(v, s);
    let before = chapters(v, s, None);
    let req = request(v, s, MoveVolume::New, &[(ids[2], None), (ids[3], None)]);
    let res = shift(v, &req).unwrap();
    assert_eq!((res.volume_id, res.volume_created), (Some(empty), false));
    history(v, req.op_id, "group_move", None);
    undo(v, &req).unwrap();
    assert_eq!(chapters(v, s, None), before);
    assert_eq!(volumes(v, s), [b, empty]);
}

// Nghiệm thu P-A65 ca 9, Bất biến 7: báo một lần, theo thứ tự kể sau khi dời.
#[test]
fn modules_hear_once_and_only_when_the_order_changes() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, ids) = setup(v);
    let log = Log::default();
    let count = operations(v);
    let quiet = request(
        v,
        s,
        MoveVolume::Existing(b),
        &[(ids[2], Some(ids[3])), (ids[3], None)],
    );
    move_chapters(v, quiet.clone(), 10, &[&log]).unwrap();
    undo_move_chapters(v, OpId::new(), quiet.op_id, 11, &[&log], &[]).unwrap();
    assert!(log.0.borrow().is_empty());
    assert_eq!(operations(v), count + 2);

    let loud = request(
        v,
        s,
        MoveVolume::New,
        &[(ids[3], Some(ids[0])), (ids[2], Some(ids[3]))],
    );
    move_chapters(v, loud.clone(), 12, &[&log]).unwrap();
    undo_move_chapters(v, OpId::new(), loud.op_id, 13, &[&log], &[]).unwrap();
    let told = NarrativeKind::Moved(vec![ids[2], ids[3]]);
    assert_eq!(*log.0.borrow(), [told.clone(), told]);
}

// Nghiệm thu P-A65 ca 10.
#[test]
fn hook_failure_rolls_back_the_whole_round() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, ids) = setup(v);
    let req = request(
        v,
        s,
        MoveVolume::New,
        &[(ids[3], Some(ids[0])), (ids[2], None)],
    );
    refused(v, "conflict.state", || {
        move_chapters(v, req.clone(), 10, &[&Fail])
    });
    shift(v, &req).unwrap();
    refused(v, "conflict.state", || {
        undo_move_chapters(v, OpId::new(), req.op_id, 11, &[&Fail], &[])
    });
    undo(v, &req).unwrap();
}

// Nghiệm thu P-A65 ca 11.
#[test]
fn invalid_steps_are_refused() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, ids) = setup(v);
    let archived = LifecycleReq {
        op_id: OpId::new(),
        story_id: s,
        context_id: None,
        id: ids[0],
    };
    archive_chapter(v, archived, 10, &[]).unwrap();
    for (steps, expected) in [
        (vec![(ids[2], None), (ids[0], None)], "notfound.archived"),
        (
            vec![(ids[2], None), (ids[3], Some(ids[0]))],
            "notfound.archived",
        ),
        (vec![(ids[2], None), (ids[2], None)], "input.invalid"),
        (vec![(ids[2], Some(ids[2]))], "input.invalid"),
        (vec![], "input.invalid"),
    ] {
        let req = request(v, s, MoveVolume::New, &steps);
        refused(v, expected, || shift(v, &req));
    }
}

// Nghiệm thu P-A65 ca 12, 21, và mã lượt lạ.
#[test]
fn a_round_is_undone_only_once() {
    let t = TestVault::new();
    let v = t.vault();
    let (_, _, req, _, _) = gather(v);
    let op = OpId::new();
    undo_move_chapters(v, op, req.op_id, 20, &[], &[]).unwrap();
    for target in [op, req.op_id, OpId::new()] {
        refused(v, "conflict.state", || {
            undo_move_chapters(v, OpId::new(), target, 21, &[], &[])
        });
    }
}

// Nghiệm thu P-A65 ca 13: giống dời lẻ, kể cả khi lượt dời đã được hoàn tác.
#[test]
fn pending_volume_undo_leaves_regrouped_chapters() {
    let t = TestVault::new();
    let v = t.vault();
    for undone in [false, true] {
        let (s, b, ids) = setup(v);
        // Giữ chỗ phía sau để Quyển mới không nhận đúng khóa mà Quyển đã xóa để lại.
        let next = volume(v, s);
        rename(v, "volumes", "volume_id", next.0);
        let deletion = delete(v, s, b);
        let req = request(v, s, MoveVolume::New, &[(ids[0], None)]);
        shift(v, &req).unwrap();
        if undone {
            undo(v, &req).unwrap();
        }
        let place = |id| {
            let all = chapters(v, s, None);
            all.into_iter()
                .find(|c| c.chapter_id == id)
                .unwrap()
                .volume_id
        };
        let moved = place(ids[0]);
        undo_volume_delete(v, OpId::new(), deletion.op_id, 30, &[]).unwrap();
        assert_eq!(place(ids[0]), moved);
        assert_eq!(place(ids[1]), Some(b));
    }
}

// Nghiệm thu P-A65 ca 18.
#[test]
fn repeated_op_id_returns_the_first_result() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, ids) = setup(v);
    let req = request(v, s, MoveVolume::New, &[(ids[2], None), (ids[3], None)]);
    let first = shift(v, &req).unwrap();
    assert!(first.volume_created);
    // Dấu nay đã khác dấu trong yêu cầu, và còn đổi thêm vì có Chương mới.
    titled(v, s, None);
    replay(v, || shift(v, &req).map(|res| assert_eq!(res, first)));
    for changed in [
        MoveChapters {
            volume: MoveVolume::Existing(b),
            ..req.clone()
        },
        MoveChapters {
            moves: vec![(ids[2], None)],
            ..req.clone()
        },
        MoveChapters {
            moves: vec![(ids[2], Some(ids[0])), (ids[3], None)],
            ..req.clone()
        },
        MoveChapters {
            story_id: story(v),
            ..req.clone()
        },
    ] {
        refused(v, "conflict.state", || shift(v, &changed));
    }

    let op = OpId::new();
    replay(v, || undo_move_chapters(v, op, req.op_id, 20, &[], &[]));
    replay(v, || shift(v, &req).map(|res| assert_eq!(res, first)));
    let next = request(v, s, MoveVolume::Existing(b), &[(ids[2], None)]);
    shift(v, &next).unwrap();
    refused(v, "conflict.state", || {
        undo_move_chapters(v, op, next.op_id, 20, &[], &[])
    });
    refused(v, "conflict.state", || {
        undo_move_chapters(v, next.op_id, req.op_id, 20, &[], &[])
    });
    let taken = MoveChapters {
        op_id: op,
        ..request(v, s, MoveVolume::None, &[(ids[2], None)])
    };
    refused(v, "conflict.state", || shift(v, &taken));
}

// Nghiệm thu P-A65 ca 20, Bất biến 11.
#[test]
fn volume_deletion_and_group_moves_do_not_mix() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, ids, req, new, _) = gather(v);
    let op = OpId::new();
    undo_move_chapters(v, op, req.op_id, 20, &[], &[]).unwrap();
    assert!(!volumes(v, s).contains(&new));
    for id in [op, req.op_id] {
        refused(v, "conflict.state", || {
            undo_volume_delete(v, OpId::new(), id, 21, &[])
        });
    }
    // Mã của lượt hoàn tác không được coi là lượt xóa Quyển gửi lại.
    let resent = LibVolumeDeleteReq {
        op_id: op,
        story_id: s,
        volume_id: new,
        context_id: None,
        mode: None,
        hide_turns: None,
    };
    refused(v, "conflict.state", || lib_volume_delete(v, resent, 22));

    // Dời tiếp không đánh dấu vào hàng của lượt hoàn tác, chỉ vào lượt xóa Quyển.
    let rows = |op: OpId| {
        v.read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT after FROM structure_op_items WHERE op_id = ?1 ORDER BY item_no",
            )?;
            let rows = stmt.query_map([op.to_bytes()], |r| r.get::<_, String>(0))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
    };
    let before = rows(op);
    single(v, s, ids[2], None, None);
    assert_eq!(rows(op), before);

    let (s, b, _) = setup(v);
    let deletion = delete(v, s, b);
    refused(v, "conflict.state", || {
        undo_move_chapters(v, OpId::new(), deletion.op_id, 23, &[], &[])
    });
}

// Nghiệm thu P-A65: 500 Chương trong Truyện 3.000 Chương, chạy tay với --ignored --nocapture.
#[test]
#[ignore = "3000 chapters, timing only"]
fn moves_500_of_3000_chapters() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids: Vec<_> = (0..3000).map(|_| titled(v, s, None)).collect();
    let before = chapters(v, s, None);
    let moves: Vec<_> = (0..500).map(|i| (ids[i * 6 + 1], Some(ids[0]))).collect();
    let req = request(v, s, MoveVolume::New, &moves);
    let clock = std::time::Instant::now();
    shift(v, &req).unwrap();
    let moved = clock.elapsed();
    let clock = std::time::Instant::now();
    undo(v, &req).unwrap();
    eprintln!("move {moved:?}, undo {:?}", clock.elapsed());
    assert_eq!(chapters(v, s, None), before);
}

pub(super) fn raw_placements(
    v: &Vault,
    context_id: ContextId,
) -> Vec<(ChapterId, Option<VolumeId>, String)> {
    v.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare(
            "SELECT chapter_id, volume_id, sort_key
             FROM chapter_placements
             WHERE context_id = ?1
             ORDER BY sort_key, chapter_id",
        )?;
        let rows = stmt.query_map([context_id.to_bytes()], |row| {
            Ok((
                ChapterId::from_bytes(row.get(0)?),
                row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
                row.get::<_, String>(2)?,
            ))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    })
    .unwrap()
}

fn assert_unique_keys(rows: &[(ChapterId, Option<VolumeId>, String)]) {
    let unique: HashSet<_> = rows.iter().map(|(_, _, key)| key.as_str()).collect();
    assert_eq!(unique.len(), rows.len(), "duplicate sort_key in {rows:?}");
}

fn op_after_keys(v: &Vault, op_id: OpId) -> HashMap<ChapterId, (Option<VolumeId>, String)> {
    v.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare(
            "SELECT object_id, after
             FROM structure_op_items
             WHERE op_id = ?1 AND object_kind = 'chapter' AND neighbors IS NOT NULL",
        )?;
        let rows = stmt.query_map([op_id.to_bytes()], |row| {
            Ok((ChapterId::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
        })?;
        let mut out = HashMap::new();
        for row in rows {
            let (id, after) = row?;
            let value: serde_json::Value = serde_json::from_str(&after).unwrap();
            let volume_id = value["volume_id"]
                .as_str()
                .map(|raw| VolumeId(Uuid::parse_str(raw).unwrap()));
            let sort_key = value["sort_key"].as_str().unwrap().to_owned();
            out.insert(id, (volume_id, sort_key));
        }
        Ok(out)
    })
    .unwrap()
}

fn chapter_keys(v: &Vault, s: StoryId) -> Vec<(ChapterId, String)> {
    chapters(v, s, None)
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter.sort_key))
        .collect()
}

pub(super) fn set_archived(v: &Vault, s: StoryId, id: ChapterId, restore: bool) {
    let req = LifecycleReq {
        op_id: OpId::new(),
        story_id: s,
        context_id: None,
        id,
    };
    if restore {
        restore_chapter(v, req, false, 12, &[]).unwrap();
    } else {
        archive_chapter(v, req, 11, &[]).unwrap();
    }
}

/// Dựng 4 Chương ngoài Quyển với khóa đầu `O`, `f`, `r`, `x` và dời Chương 3, 4 lên đầu.
fn move_last_pair_to_front(v: &Vault) -> (StoryId, [ChapterId; 4], MoveChapters) {
    let s = story(v);
    let ids = [(); 4].map(|()| titled(v, s, None));
    assert_eq!(
        chapter_keys(v, s)
            .into_iter()
            .map(|(_, key)| key)
            .collect::<Vec<_>>(),
        ["O", "f", "r", "x"]
    );
    let req = request(
        v,
        s,
        MoveVolume::None,
        &[(ids[2], Some(ids[0])), (ids[3], Some(ids[0]))],
    );
    shift(v, &req).unwrap();
    (s, ids, req)
}

// Nghiệm thu P-A70 ca 1.
#[test]
fn undo_replaces_both_taken_keys_across_reopen() {
    let mut t = TestVault::new();
    let (s, ids, req) = move_last_pair_to_front(t.vault());
    let c5 = titled(t.vault(), s, None);
    let c6 = titled(t.vault(), s, None);
    let op = OpId::new();
    undo_move_chapters(t.vault(), op, req.op_id, 20, &[], &[]).unwrap();

    let v = t.reopen();
    let ctx = context(v, s);
    let rows = raw_placements(v, ctx);
    assert_unique_keys(&rows);
    assert_eq!(
        chapter_keys(v, s),
        [
            (ids[0], "O".into()),
            (ids[1], "f".into()),
            (ids[2], "l".into()),
            (c5, "r".into()),
            (ids[3], "u".into()),
            (c6, "x".into()),
        ]
    );
    let after = op_after_keys(v, op);
    assert_eq!(after.get(&ids[2]), Some(&(None, "l".into())));
    assert_eq!(after.get(&ids[3]), Some(&(None, "u".into())));
}

// Nghiệm thu P-A70 ca 2.
#[test]
fn move_after_undo_with_replaced_keys_lands_between_chapters() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, ids, req) = move_last_pair_to_front(v);
    let c5 = titled(v, s, None);
    let c6 = titled(v, s, None);
    undo(v, &req).unwrap();

    single(v, s, ids[0], None, Some(c5));
    assert_eq!(
        chapters(v, s, None)
            .into_iter()
            .map(|chapter| chapter.chapter_id)
            .collect::<Vec<_>>(),
        [ids[1], ids[2], ids[0], c5, ids[3], c6]
    );
    assert_unique_keys(&raw_placements(v, context(v, s)));
}

// Nghiệm thu P-A70 ca 3.
#[test]
fn undo_keeps_free_old_key_and_replaces_taken_one() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, ids, req) = move_last_pair_to_front(v);
    let c5 = titled(v, s, None);
    undo(v, &req).unwrap();

    assert_unique_keys(&raw_placements(v, context(v, s)));
    assert_eq!(
        chapter_keys(v, s),
        [
            (ids[0], "O".into()),
            (ids[1], "f".into()),
            (ids[2], "l".into()),
            (c5, "r".into()),
            (ids[3], "x".into()),
        ]
    );
}

// Nghiệm thu P-A70 ca 4.
#[test]
fn undo_respects_archived_holder_until_restored() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, ids, req) = move_last_pair_to_front(v);
    let c5 = titled(v, s, None);
    set_archived(v, s, c5, false);
    undo(v, &req).unwrap();

    assert_unique_keys(&raw_placements(v, context(v, s)));
    set_archived(v, s, c5, true);
    assert_unique_keys(&raw_placements(v, context(v, s)));
    assert_eq!(
        chapter_keys(v, s),
        [
            (ids[0], "O".into()),
            (ids[1], "f".into()),
            (ids[2], "l".into()),
            (c5, "r".into()),
            (ids[3], "x".into()),
        ]
    );
}

// Ca kề bên P-A70 (Quyết định TL mục 1a): hàng detached = 1 và purged_stub vẫn giữ chỗ.
#[test]
fn undo_treats_detached_and_purged_rows_as_occupied() {
    for mode in ["detached", "purged_stub"] {
        let t = TestVault::new();
        let v = t.vault();
        let (s, ids, req) = move_last_pair_to_front(v);
        let c5 = titled(v, s, None);
        v.write(DbFile::Workspace, |tx| {
            match mode {
                "detached" => tx.execute(
                    "UPDATE chapters SET detached = 1 WHERE chapter_id = ?1",
                    [c5.to_bytes()],
                )?,
                _ => tx.execute(
                    "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                    [c5.to_bytes()],
                )?,
            };
            Ok(())
        })
        .unwrap();

        undo(v, &req).unwrap();
        let rows = raw_placements(v, context(v, s));
        assert_unique_keys(&rows);
        let by_id: HashMap<_, _> = rows.into_iter().map(|(id, _, key)| (id, key)).collect();
        assert_eq!(by_id.get(&ids[2]).map(String::as_str), Some("l"), "{mode}");
        assert_eq!(by_id.get(&c5).map(String::as_str), Some("r"), "{mode}");
        assert_eq!(by_id.get(&ids[3]).map(String::as_str), Some("x"), "{mode}");
    }
}

// Nghiệm thu P-A70 ca 5 (hồi quy, xanh trên mã cũ).
#[test]
fn undo_treats_key_held_by_same_group_as_free() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids = [(); 4].map(|()| titled(v, s, None));
    let req = request(
        v,
        s,
        MoveVolume::None,
        &[(ids[2], Some(ids[0])), (ids[3], None)],
    );
    shift(v, &req).unwrap();
    let moved_four = chapters(v, s, None)
        .into_iter()
        .find(|chapter| chapter.chapter_id == ids[3])
        .unwrap();
    assert_eq!(moved_four.sort_key, "r");

    undo(v, &req).unwrap();
    assert_unique_keys(&raw_placements(v, context(v, s)));
    assert_eq!(
        chapter_keys(v, s),
        [
            (ids[0], "O".into()),
            (ids[1], "f".into()),
            (ids[2], "r".into()),
            (ids[3], "x".into()),
        ]
    );
}

// Nghiệm thu P-A70 ca 6 (hồi quy gửi lại cùng op_id; đỏ trên mã cũ nếu kiểm không trùng khóa).
#[test]
fn undo_with_new_key_replay_is_idempotent() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, req) = move_last_pair_to_front(v);
    let _c5 = titled(v, s, None);
    let op = OpId::new();
    undo_move_chapters(v, op, req.op_id, 20, &[], &[]).unwrap();

    let ctx = context(v, s);
    let expected_rows = raw_placements(v, ctx);
    assert_unique_keys(&expected_rows);
    let expected_ops = operations(v);
    replay(v, || undo_move_chapters(v, op, req.op_id, 20, &[], &[]));
    assert_eq!(raw_placements(v, ctx), expected_rows);
    assert_eq!(operations(v), expected_ops);
}

// Nghiệm thu P-A70 ca 7.
#[test]
fn undo_replaces_taken_key_inside_former_volume() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let b = volume(v, s);
    rename(v, "volumes", "volume_id", b.0);
    let ids = [(); 3].map(|()| titled(v, s, Some(b)));
    let req = request(v, s, MoveVolume::None, &[(ids[2], Some(ids[0]))]);
    shift(v, &req).unwrap();
    let c4 = titled(v, s, None);
    let op = OpId::new();
    undo_move_chapters(v, op, req.op_id, 20, &[], &[]).unwrap();

    assert_unique_keys(&raw_placements(v, context(v, s)));
    let returned = chapters(v, s, None)
        .into_iter()
        .find(|chapter| chapter.chapter_id == ids[2])
        .unwrap();
    assert_eq!(returned.volume_id, Some(b));
    assert_eq!(returned.sort_key, "l");
    let holder = chapters(v, s, None)
        .into_iter()
        .find(|chapter| chapter.chapter_id == c4)
        .unwrap();
    assert_eq!(holder.sort_key, "r");
    let after = op_after_keys(v, op);
    assert_eq!(after.get(&ids[2]), Some(&(Some(b), "l".into())));
}

// Nghiệm thu P-A70 ca 8 (Quyết định TL mục 2).
#[test]
fn second_move_undo_with_new_key_conflicts_first_undo() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids = [(); 3].map(|()| titled(v, s, None));
    let first = request(v, s, MoveVolume::None, &[(ids[0], None)]);
    shift(v, &first).unwrap();
    let second = request(v, s, MoveVolume::None, &[(ids[0], Some(ids[1]))]);
    shift(v, &second).unwrap();
    let c4 = titled(v, s, None);
    let holder = chapters(v, s, None)
        .into_iter()
        .find(|chapter| chapter.chapter_id == c4)
        .unwrap();
    assert_eq!(holder.sort_key, "x");

    undo(v, &second).unwrap();
    assert_unique_keys(&raw_placements(v, context(v, s)));
    refused(v, "conflict.state", || undo(v, &first));
}

// Nghiệm thu P-A70 ca 9.
#[test]
fn random_undo_after_add_or_archive_never_duplicates_keys() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, books) = shelf(v, 20);
    let ctx = context(v, s);
    let mut state = 70_u64;
    let mut pick = |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((state >> 33) % u64::try_from(limit).unwrap()).unwrap()
    };
    let mut occupied_hits = 0usize;
    let mut archived_hits = 0usize;

    for round in 0..200 {
        let active = chapters(v, s, None);
        let active_ids: Vec<_> = active.iter().map(|chapter| chapter.chapter_id).collect();
        let old_keys: HashMap<_, _> = active
            .iter()
            .map(|chapter| (chapter.chapter_id, chapter.sort_key.clone()))
            .collect();
        let mut group = Vec::new();
        let mut used = HashSet::new();
        let mut moves = Vec::new();
        // Đưa Chương cuối vào nửa số vòng để lượt thêm mới thường trùng khóa cũ.
        if round % 2 == 0 {
            let tail = *active_ids.last().unwrap();
            let anchor = active_ids[pick(active_ids.len() - 1)];
            used.insert(tail);
            group.push(tail);
            moves.push((tail, Some(anchor)));
        }
        for _ in 0..pick(4) {
            let chapter = active_ids[pick(active_ids.len())];
            if !used.insert(chapter) {
                continue;
            }
            let anchor = if round % 2 == 0 {
                Some(active_ids[pick(active_ids.len())])
            } else {
                Some(pick(active_ids.len() + 1))
                    .filter(|index| *index < active_ids.len())
                    .map(|index| active_ids[index])
            };
            if anchor == Some(chapter) {
                continue;
            }
            group.push(chapter);
            moves.push((chapter, anchor));
        }
        if moves.is_empty() {
            continue;
        }
        let target = books
            .get(pick(books.len() + 1))
            .map_or(MoveVolume::None, |book| MoveVolume::Existing(*book));
        let req = request(v, s, target, &moves);
        shift(v, &req).unwrap();

        let action = round % 3;
        let mut archived_holder = None;
        let mut restore_after = None;
        if action == 0 {
            titled(v, s, None);
        } else if action == 1 {
            let added = titled(v, s, None);
            set_archived(v, s, added, false);
            archived_holder = Some(added);
            restore_after = Some(added);
        } else if let Some(candidate) = active_ids.iter().copied().find(|id| !used.contains(id)) {
            set_archived(v, s, candidate, false);
            archived_holder = Some(candidate);
        }

        let before_undo = raw_placements(v, ctx);
        let non_group: HashMap<_, _> = before_undo
            .iter()
            .filter(|(id, _, _)| !used.contains(id))
            .map(|(id, _, key)| (*id, key.clone()))
            .collect();
        let non_group_keys: HashSet<_> = non_group.values().map(String::as_str).collect();
        let hit = group
            .iter()
            .any(|id| non_group_keys.contains(old_keys[id].as_str()));
        if hit {
            occupied_hits += 1;
            if let Some(holder) = archived_holder
                && let Some(holder_key) = non_group.get(&holder)
                && group.iter().any(|id| old_keys[id] == *holder_key)
            {
                archived_hits += 1;
            }
        }

        undo(v, &req).unwrap();
        let after_undo = raw_placements(v, ctx);
        assert_unique_keys(&after_undo);
        let after_by_id: HashMap<_, _> = after_undo
            .into_iter()
            .map(|(id, _, key)| (id, key))
            .collect();
        for (id, expected_key) in &non_group {
            assert_eq!(after_by_id.get(id), Some(expected_key), "round {round}");
        }
        if let Some(added) = restore_after {
            set_archived(v, s, added, true);
            assert_unique_keys(&raw_placements(v, ctx));
        }
    }
    assert!(occupied_hits > 30, "occupied_hits={occupied_hits}");
    assert!(archived_hits > 15, "archived_hits={archived_hits}");
}

// Đo thời gian P-A70 (Quyết định TL mục 3): 500 trên 3.000 Chương đều bị giữ khóa cũ.
#[test]
#[ignore = "3000 chapters, 500 occupied keys, timing only"]
fn undo_500_of_3000_occupied_chapters() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids: Vec<_> = (0..3000).map(|_| titled(v, s, None)).collect();
    let old_keys: HashSet<_> = chapters(v, s, None)[2500..]
        .iter()
        .map(|chapter| chapter.sort_key.clone())
        .collect();
    let moves: Vec<_> = ids[2500..].iter().map(|id| (*id, Some(ids[0]))).collect();
    let req = request(v, s, MoveVolume::None, &moves);
    shift(v, &req).unwrap();
    let added: Vec<_> = (0..500).map(|_| titled(v, s, None)).collect();
    let added_set: HashSet<_> = added.iter().copied().collect();
    let occupied = chapters(v, s, None)
        .into_iter()
        .filter(|chapter| added_set.contains(&chapter.chapter_id))
        .filter(|chapter| old_keys.contains(&chapter.sort_key))
        .count();
    assert_eq!(occupied, 500);

    let clock = std::time::Instant::now();
    undo(v, &req).unwrap();
    let elapsed = clock.elapsed();
    let rows = raw_placements(v, context(v, s));
    assert_eq!(rows.len(), 3500);
    assert_unique_keys(&rows);
    eprintln!("undo_500_of_3000_occupied_chapters: {elapsed:?}");
}

// Nghiệm thu P-E11: dấu đi cùng danh sách cả Truyện, đủ để gọi lệnh dời; danh sách hẹp không có dấu.
#[test]
fn story_list_carries_the_stamp_for_the_move_command() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, ids) = setup(v);
    let list = |scope, volume_id| {
        let req = LibChapterListReq {
            story_id: s,
            context_id: None,
            scope,
            volume_id,
        };
        lib_chapter_list(v, req).unwrap()
    };
    assert_eq!(list(ChapterListScope::OutsideVolume, None).stamp, None);
    assert_eq!(list(ChapterListScope::Volume, Some(b)).stamp, None);
    let before = list(ChapterListScope::Story, None);
    let req = LibChaptersMoveReq {
        op_id: OpId::new(),
        story_id: s,
        context_id: context(v, s),
        stamp: before.stamp.clone().unwrap(),
        volume: MoveVolume::Existing(b),
        moves: vec![ChapterMove {
            chapter_id: ids[3],
            before_chapter_id: Some(ids[2]),
        }],
    };
    let res = lib_chapters_move(v, req.clone(), 10, &[], &[]).unwrap();
    assert_eq!((res.volume_id, res.volume_created), (Some(b), false));
    let after = list(ChapterListScope::Story, None);
    assert_ne!(after.stamp, before.stamp);
    let order: Vec<_> = after.chapters.iter().map(|c| c.chapter_id).collect();
    assert_eq!(order, [ids[0], ids[1], ids[3], ids[2]]);

    let late = LibChaptersMoveReq {
        op_id: OpId::new(),
        ..req.clone()
    };
    refused(v, "conflict.stale", || {
        lib_chapters_move(v, late, 11, &[], &[])
    });
    let undo = LibChaptersMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: req.op_id,
    };
    lib_chapters_move_undo(v, undo, 20, &[], &[]).unwrap();
    assert_eq!(list(ChapterListScope::Story, None), before);
}

// Nghiệm thu P-E11: dạng JSON của Quyển đích mà giao diện gửi.
#[test]
fn target_volume_is_tagged_by_kind() {
    let id = VolumeId::new();
    for (volume, expected) in [
        (
            MoveVolume::Existing(id),
            json!({ "kind": "existing", "volume_id": id }),
        ),
        (MoveVolume::New, json!({ "kind": "new" })),
        (MoveVolume::None, json!({ "kind": "none" })),
    ] {
        assert_eq!(serde_json::to_value(volume).unwrap(), expected);
        assert_eq!(
            serde_json::from_value::<MoveVolume>(expected).unwrap(),
            volume
        );
    }
}
