use std::collections::HashSet;

use super::{
    narrative::{Fail, Log, history, replay, snapshot},
    *,
};
use crate::common::{error::AppError, id::ContextId};

fn context(v: &Vault, s: StoryId) -> ContextId {
    lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id
}

fn request(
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

fn shift(v: &Vault, req: &MoveChapters) -> Result<MovedChapters, AppError> {
    move_chapters(v, req.clone(), 10, &[])
}

fn undo(v: &Vault, req: &MoveChapters) -> Result<(), AppError> {
    undo_move_chapters(v, OpId::new(), req.op_id, 20, &[], &[])
}

fn single(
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

fn delete(v: &Vault, s: StoryId, b: VolumeId) -> LibVolumeDeleteReq {
    let req = LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id: s,
        volume_id: b,
        context_id: None,
        mode: None,
    };
    lib_volume_delete(v, req, 15).unwrap();
    req
}

fn volumes(v: &Vault, s: StoryId) -> Vec<VolumeId> {
    let res = lib_story_get(v, LibStoryGetReq { story_id: s }).unwrap();
    res.volumes.iter().map(|b| b.volume_id).collect()
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code.to_string()
}

/// Từ chối mà không đổi hàng nào.
fn refused<T: std::fmt::Debug>(v: &Vault, expected: &str, f: impl FnOnce() -> Result<T, AppError>) {
    let before = snapshot(v);
    assert_eq!(code(f()), expected);
    assert_eq!(snapshot(v), before);
}

fn operations(v: &Vault) -> i64 {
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
fn titled(v: &Vault, s: StoryId, b: Option<VolumeId>) -> ChapterId {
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

/// Mạch kể so được giữa hai Truyện: số thứ tự lúc tạo của Chương, của Quyển, khóa và số Chương.
fn shape(
    v: &Vault,
    s: StoryId,
    ids: &[ChapterId],
    books: &[VolumeId],
) -> Vec<(usize, Option<usize>, String, [Option<i64>; 2])> {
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

fn shelf(v: &Vault, count: usize) -> (StoryId, Vec<ChapterId>, Vec<VolumeId>) {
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
