// Nghiệm thu P-A96 phần 2: thứ tự Quyển trong danh sách.
use rusqlite::Transaction;

use super::{
    chapter_moves::{code, delete, refused, request, shift, titled, undo, volumes},
    empty_items::rebuild::restore_from_files,
    narrative::{history, snapshot},
    volume_drafts_lifecycle::archive_commands::{back, group},
    *,
};
use crate::common::error::AppError;

pub(super) fn move_req(
    story_id: StoryId,
    volume_id: VolumeId,
    before_volume_id: Option<VolumeId>,
) -> LibVolumeMoveReq {
    LibVolumeMoveReq {
        op_id: OpId::new(),
        story_id,
        volume_id,
        before_volume_id,
    }
}

pub(super) fn move_to(v: &Vault, s: StoryId, id: VolumeId, before: Option<VolumeId>) -> OpId {
    let req = move_req(s, id, before);
    let res = lib_volume_move(v, req, 30).unwrap();
    assert_eq!(
        res.volumes,
        lib_story_get(v, LibStoryGetReq { story_id: s })
            .unwrap()
            .volumes
    );
    req.op_id
}

/// Quyển có tên, để không bị mở lại như Quyển trống.
pub(super) fn named(v: &Vault, s: StoryId, title: &str) -> VolumeId {
    let id = volume(v, s);
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE volumes SET title = ?2 WHERE volume_id = ?1",
            params![id.to_bytes(), title],
        )?;
        Ok(())
    })
    .unwrap();
    id
}

pub(super) fn keys(v: &Vault, s: StoryId) -> Vec<String> {
    v.read(DbFile::Workspace, |db| {
        Ok(db
            .prepare("SELECT sort_key FROM volumes WHERE story_id = ?1 ORDER BY sort_key")?
            .query_map([s.to_bytes()], |row| row.get(0))?
            .collect::<Result<_, _>>()?)
    })
    .unwrap()
}

/// Bất biến 2: mọi Quyển, kể cả ở Lưu trữ, có khóa riêng.
pub(super) fn assert_unique_keys(v: &Vault, s: StoryId) {
    let all = keys(v, s);
    let mut unique = all.clone();
    unique.dedup();
    assert_eq!(unique, all);
}

fn outside(v: &Vault, s: StoryId, count: usize) -> Vec<ChapterId> {
    (0..count).map(|_| titled(v, s, None)).collect()
}

/// Gom các Chương liền nhau vào Quyển mới, giữ chỗ kể.
fn gathering(v: &Vault, s: StoryId, ids: &[ChapterId]) -> MoveChapters {
    let all: Vec<_> = chapters(v, s, None).iter().map(|c| c.chapter_id).collect();
    let last = all.iter().position(|id| Some(id) == ids.last()).unwrap();
    let next = all.get(last + 1).copied();
    let moves: Vec<_> = ids.iter().map(|id| (*id, next)).collect();
    request(v, s, MoveVolume::New, &moves)
}

fn gather(v: &Vault, s: StoryId, ids: &[ChapterId]) -> (VolumeId, bool, MoveChapters) {
    let req = gathering(v, s, ids);
    let res = shift(v, &req).unwrap();
    (res.volume_id.unwrap(), res.volume_created, req)
}

#[test]
fn volume_gathered_later_takes_its_place_in_the_story_01() {
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids = outside(v, s, 12);
    let (second, created, _) = gather(v, s, &ids[6..]);
    assert!(created);
    let told = chapters(v, s, None);
    let (first, created, req) = gather(v, s, &ids[..6]);
    assert!(created);
    assert_eq!(volumes(t.reopen(), s), [first, second]);
    let v = t.vault();
    history(v, req.op_id, "gather", None);
    assert_unique_keys(v, s);
    // Chương 7–12 không đổi thứ tự, số hay Quyển.
    assert_eq!(chapters(v, s, None)[6..], told[6..]);

    // Quyển tiền truyện tạo sau đưa lên đầu.
    let prequel = volume(v, s);
    assert_eq!(volumes(v, s), [first, second, prequel]);
    move_to(v, s, prequel, Some(first));
    assert_eq!(volumes(t.reopen(), s), [prequel, first, second]);
}

#[test]
fn gathered_volume_is_placed_after_the_chapters_have_moved_01() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let old = named(v, s, "Cũ");
    let one = titled(v, s, Some(old));
    let two = titled(v, s, Some(old));
    let later = titled(v, s, None);
    // Chương 1 rời Quyển cũ, nên Quyển cũ nay bắt đầu từ Chương 2, sau nhóm được gom.
    let (new, _, req) = gather(v, s, &[one]);
    assert_eq!(volumes(v, s), [new, old]);
    undo(v, &req).unwrap();
    assert_eq!(volumes(v, s), [old]);
    // Quyển không Chương không làm mốc: nhóm đứng ngay trước Quyển đầu tiên kể sau nó.
    let blank = named(v, s, "Chưa viết");
    move_to(v, s, blank, Some(old));
    let (new, _, _) = gather(v, s, &[one]);
    assert_eq!(volumes(v, s), [blank, new, old]);
    let (last, _, _) = gather(v, s, &[later]);
    assert_eq!(volumes(v, s), [blank, new, old, last]);
    assert_eq!(chapters(v, s, Some(old))[0].chapter_id, two);
}

#[test]
fn moving_a_volume_and_back_leaves_every_chapter_alone_02() {
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids: Vec<_> = ["Một", "Hai", "Ba"].map(|title| named(v, s, title)).into();
    for id in &ids {
        titled(v, s, Some(*id));
    }
    let details = lib_story_get(v, LibStoryGetReq { story_id: s }).unwrap();
    let told = chapters(v, s, None);
    let up = move_to(v, s, ids[2], Some(ids[0]));
    history(v, up, "move", None);
    assert_eq!(volumes(t.reopen(), s), [ids[2], ids[0], ids[1]]);
    assert_eq!(chapters(t.vault(), s, None), told);
    move_to(t.vault(), s, ids[2], None);
    let v = t.reopen();
    let after = lib_story_get(v, LibStoryGetReq { story_id: s }).unwrap();
    assert_eq!(after.volumes, details.volumes);

    move_to(v, s, ids[0], Some(ids[2]));
    assert_eq!(volumes(v, s), [ids[1], ids[0], ids[2]]);
    move_to(v, s, ids[0], Some(ids[1]));
    assert_eq!(volumes(v, s), ids);
    assert_eq!(chapters(v, s, None), told);
    assert_unique_keys(v, s);
}

#[test]
fn places_that_change_nothing_are_refused_03() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [a, b] = ["Một", "Hai"].map(|title| named(v, s, title));
    let other = named(v, story(v), "Truyện khác");
    for (id, before, expected) in [
        (a, Some(a), "input.invalid"),
        (a, Some(b), "input.invalid"),
        (b, None, "input.invalid"),
        (a, Some(other), "input.invalid"),
        (other, None, "input.invalid"),
        (a, Some(VolumeId::new()), "notfound.object"),
        (VolumeId::new(), None, "notfound.object"),
    ] {
        refused(v, expected, || {
            lib_volume_move(v, move_req(s, id, before), 30)
        });
    }
}

#[test]
fn archived_volume_between_returns_to_its_relative_place_04() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [a, hidden, b, c] = ["A", "Ẩn", "B", "C"].map(|title| named(v, s, title));
    titled(v, s, Some(hidden));
    group(v, s, hidden);
    // A đang đứng ngay trước B trong danh sách, dù có Quyển ẩn ở giữa.
    refused(v, "input.invalid", || {
        lib_volume_move(v, move_req(s, a, Some(b)), 30)
    });
    refused(v, "notfound.archived", || {
        lib_volume_move(v, move_req(s, a, Some(hidden)), 30)
    });
    move_to(v, s, c, Some(b));
    assert_eq!(volumes(v, s), [a, c, b]);
    assert_unique_keys(v, s);
    back(v, hidden.0).unwrap();
    assert_eq!(volumes(v, s), [a, hidden, c, b]);

    // Quyển ẩn ở cuối: Quyển xuống cuối không trùng khóa với nó.
    move_to(v, s, hidden, None);
    group(v, s, hidden);
    move_to(v, s, a, None);
    assert_eq!(volumes(v, s), [c, b, a]);
    assert_unique_keys(v, s);
    back(v, hidden.0).unwrap();
    assert_eq!(volumes(v, s), [c, b, hidden, a]);
}

// Hồi quy, xanh trên mã cũ: Quyển mới còn trống ở cuối danh sách, kể cả sau khi đã đổi chỗ.
#[test]
fn new_blank_volume_goes_last_05() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [a, b] = ["Một", "Hai"].map(|title| named(v, s, title));
    move_to(v, s, a, None);
    let blank = volume(v, s);
    assert_eq!(volumes(v, s), [b, a, blank]);
}

/// Mô-đun còn giữ một mục trong Quyển, như hồ sơ Wiki hay ý tưởng.
struct Holds(VolumeId);

impl VolumeLifecycleHook for Holds {
    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        Ok(Vec::new())
    }

    fn holds_items(&self, _: &Transaction<'_>, volume_id: VolumeId) -> Result<bool, AppError> {
        Ok(volume_id == self.0)
    }
}

#[test]
fn untitled_volume_with_module_items_is_not_reopened_06() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let ids = outside(v, s, 2);
    let held = volume(v, s);
    let hook = Holds(held);
    let hooks: &[&dyn VolumeLifecycleHook] = &[&hook];

    let req = gathering(v, s, &ids[..1]);
    let gathered = move_chapters_with_hooks(v, req.clone(), 10, &[], hooks).unwrap();
    assert!(gathered.volume_created);
    assert_eq!(volumes(v, s), [held, gathered.volume_id.unwrap()]);
    undo(v, &req).unwrap();

    let create = LibVolumeCreateReq {
        op_id: OpId::new(),
        story_id: s,
    };
    let made = lib_volume_create_with_hooks(v, create, 10, hooks).unwrap();
    assert!(!made.reused);
    assert_eq!(volumes(v, s), [held, made.volume_id]);
    // Quyển thật sự trống vẫn được mở lại, dù Quyển còn mục đứng trước nó.
    let again = LibVolumeCreateReq {
        op_id: OpId::new(),
        story_id: s,
    };
    let reused = lib_volume_create_with_hooks(v, again, 11, hooks).unwrap();
    assert_eq!((reused.volume_id, reused.reused), (made.volume_id, true));
}

#[test]
fn repeated_move_writes_once_07() {
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [a, b, c] = ["Một", "Hai", "Ba"].map(|title| named(v, s, title));
    let req = move_req(s, c, Some(a));
    let first = lib_volume_move(v, req, 30).unwrap();
    let before = snapshot(v);
    let v = t.reopen();
    assert_eq!(lib_volume_move(v, req, 31).unwrap(), first);
    assert_eq!(snapshot(v), before);
    for wrong in [
        LibVolumeMoveReq {
            before_volume_id: Some(b),
            ..req
        },
        LibVolumeMoveReq {
            volume_id: b,
            before_volume_id: None,
            ..req
        },
    ] {
        refused(v, "conflict.state", || lib_volume_move(v, wrong, 32));
    }

    // Mã của lượt dời Chương không phải lượt đổi chỗ Quyển, và ngược lại.
    let ids = outside(v, s, 2);
    let chapter_move = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id: s,
        context_id: None,
        chapter_id: ids[1],
        volume_id: None,
        before_chapter_id: Some(ids[0]),
    };
    lib_chapter_move(v, chapter_move, 33).unwrap();
    let mixed = LibVolumeMoveReq {
        op_id: chapter_move.op_id,
        ..move_req(s, a, None)
    };
    refused(v, "conflict.state", || lib_volume_move(v, mixed, 34));
    let mixed = LibChapterMoveReq {
        op_id: req.op_id,
        ..chapter_move
    };
    refused(v, "conflict.state", || lib_chapter_move(v, mixed, 35));
    let undo_volume_move = MoveChapters {
        op_id: req.op_id,
        ..gathering(v, s, &ids[..1])
    };
    refused(v, "conflict.state", || undo(v, &undo_volume_move));
}

#[test]
fn restored_files_keep_the_order_07() {
    let t = TestVault::new();
    let (restored, (s, expected)) = restore_from_files(&t, |v| {
        let s = story(v);
        let [a, b, c] = ["Một", "Hai", "Ba"].map(|title| named(v, s, title));
        move_to(v, s, c, Some(a));
        (s, [c, a, b])
    });
    assert_eq!(volumes(&restored, s), expected);
}

#[test]
fn reopened_blank_volume_is_placed_and_returned_08() {
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let later = named(v, s, "Sau");
    let ids = outside(v, s, 3);
    titled(v, s, Some(later));
    let blank = volume(v, s);
    let told = chapters(v, s, None);
    let before = keys(v, s);
    let (used, created, req) = gather(v, s, &ids[..2]);
    assert_eq!((used, created), (blank, false));
    assert_eq!(volumes(t.reopen(), s), [blank, later]);
    let v = t.vault();
    history(v, req.op_id, "group_move", None);
    let back = OpId::new();
    undo_move_chapters(v, back, req.op_id, 20, &[], &[]).unwrap();
    assert_eq!(volumes(t.reopen(), s), [later, blank]);
    let v = t.vault();
    assert_eq!(keys(v, s), before);
    assert_eq!(chapters(v, s, None), told);
    history(v, back, "group_move", Some(req.op_id));
    let written = snapshot(v);
    undo_move_chapters(v, back, req.op_id, 21, &[], &[]).unwrap();
    assert_eq!(snapshot(v), written);

    // Chọn thẳng Quyển trống trong danh sách thì giữ chỗ của nó.
    let mut direct = gathering(v, s, &ids[..2]);
    direct.volume = MoveVolume::Existing(blank);
    shift(v, &direct).unwrap();
    assert_eq!(volumes(v, s), [later, blank]);
}

#[test]
fn undo_leaves_a_volume_that_was_moved_again_08() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [first, second] = ["Một", "Hai"].map(|title| named(v, s, title));
    let ids = outside(v, s, 1);
    titled(v, s, Some(first));
    titled(v, s, Some(second));
    let blank = volume(v, s);
    // Chương ngoài Quyển đứng sau `Hai` theo khóa tạo; đưa nó lên đầu để Quyển trống lên đầu theo.
    let told = chapters(v, s, None);
    let (used, _, req) = gather(v, s, &ids);
    assert_eq!(used, blank);
    assert_eq!(volumes(v, s), [blank, first, second]);
    move_to(v, s, blank, Some(second));
    undo(v, &req).unwrap();
    assert_eq!(volumes(v, s), [first, blank, second]);
    assert_eq!(chapters(v, s, None), told);
}

#[test]
fn undo_places_the_volume_before_the_one_that_took_its_key_08() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [first, second] = ["Một", "Hai"].map(|title| named(v, s, title));
    let ids = outside(v, s, 1);
    titled(v, s, Some(first));
    titled(v, s, Some(second));
    let blank = volume(v, s);
    let last_key = keys(v, s).pop();
    let (_, _, req) = gather(v, s, &ids);
    move_to(v, s, first, None);
    // Quyển Một nay giữ đúng khóa cũ của Quyển trống.
    assert_eq!(keys(v, s).pop(), last_key);
    undo(v, &req).unwrap();
    assert_eq!(volumes(v, s), [second, blank, first]);
    assert_unique_keys(v, s);
}

#[test]
fn deleted_volume_returns_even_when_its_place_is_taken_09() {
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let [a, b, c] = ["Một", "Hai", "Ba"].map(|title| named(v, s, title));
    let last_key = keys(v, s).pop();
    let deleted = delete(v, s, c);
    move_to(v, s, a, None);
    assert_eq!(keys(v, s).pop(), last_key);
    let req = LibVolumeDeleteUndoReq {
        op_id: OpId::new(),
        undo_of_op_id: deleted.op_id,
    };
    let res = lib_volume_delete_undo(v, req, 40, &[]);
    assert_eq!(res.map(|res| res.volume_id), Ok(c));
    assert_eq!(volumes(t.reopen(), s), [b, c, a]);
    assert_unique_keys(t.vault(), s);

    // Chỗ cũ còn trống thì về đúng khóa cũ.
    let v = t.vault();
    let before = keys(v, s);
    let deleted = delete(v, s, c);
    let req = LibVolumeDeleteUndoReq {
        op_id: OpId::new(),
        undo_of_op_id: deleted.op_id,
    };
    lib_volume_delete_undo(v, req, 41, &[]).unwrap();
    assert_eq!(keys(v, s), before);
    assert_eq!(
        code(lib_volume_move(v, move_req(s, c, Some(a)), 42)),
        "input.invalid"
    );
}
