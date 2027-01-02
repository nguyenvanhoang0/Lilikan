// Nghiệm thu P-G80: dời Quyển thì các Chương bên trong đi theo. Số ở cuối tên là hàng của Bảng ca.
use super::{
    chapter_moves::{
        code, context, delete, operations, raw_placements, refused, request, set_archived, shift,
        single, titled, volumes,
    },
    narrative::{Fail, Log, history, replay, snapshot},
    volume_order::{assert_unique_keys, keys, move_to, named},
    *,
};
use crate::common::error::AppError;

/// Truyện có `volumes` Quyển đủ tên. Chương và Quyển trong bộ thử gọi theo chỗ lúc đầu, từ 0.
struct Book<'a> {
    v: &'a Vault,
    s: StoryId,
    volumes: Vec<VolumeId>,
    ids: Vec<ChapterId>,
}

/// Chương ngoài Quyển trong `places`.
const OUT: usize = usize::MAX;

impl<'a> Book<'a> {
    /// `places` là Quyển của từng Chương theo thứ tự kể, nên dựng được cả mạch xen kẽ.
    fn new(v: &'a Vault, volumes: usize, places: &[usize]) -> Self {
        let s = story(v);
        let volumes: Vec<_> = (0..volumes)
            .map(|i| named(v, s, &format!("Quyển {i}")))
            .collect();
        let ids: Vec<_> = places.iter().map(|_| titled(v, s, None)).collect();
        v.write(DbFile::Workspace, |tx| {
            for (id, place) in ids.iter().zip(places) {
                tx.execute(
                    "UPDATE chapter_placements SET volume_id = ?2 WHERE chapter_id = ?1",
                    params![id.to_bytes(), volumes.get(*place).map(|id| id.to_bytes())],
                )?;
            }
            Ok(())
        })
        .unwrap();
        Self { v, s, volumes, ids }
    }

    /// Cùng Truyện trên kho vừa mở lại.
    fn of(v: &'a Vault, s: StoryId, volumes: &[VolumeId], ids: &[ChapterId]) -> Self {
        Self {
            v,
            s,
            volumes: volumes.to_vec(),
            ids: ids.to_vec(),
        }
    }

    fn request(&self, volume: usize, before: Option<usize>) -> LibVolumeChaptersMoveReq {
        let context_id = context(self.v, self.s);
        LibVolumeChaptersMoveReq {
            op_id: OpId::new(),
            story_id: self.s,
            context_id,
            stamp: self.stamp(),
            volume_id: self.volumes[volume],
            before_volume_id: before.map(|i| self.volumes[i]),
        }
    }

    fn stamp(&self) -> String {
        let context_id = context(self.v, self.s);
        self.v
            .read(DbFile::Workspace, |db| narrative_stamp(db, context_id))
            .unwrap()
    }

    /// Dời rồi kiểm phần trả về đúng với kho và ba bất biến của phiếu.
    fn shift(&self, volume: usize, before: Option<usize>) -> LibVolumeChaptersMoveReq {
        let old = self.chapters();
        let count = operations(self.v);
        let req = self.request(volume, before);
        let res = lib_volume_chapters_move(self.v, req.clone(), 30, &[]).unwrap();
        let new = self.chapters();
        assert_eq!(
            res.volumes,
            lib_story_get(self.v, LibStoryGetReq { story_id: self.s })
                .unwrap()
                .volumes
        );
        assert_eq!((&res.chapters, res.stamp), (&new, self.stamp()));
        assert_eq!(operations(self.v), count + 1);
        assert_unique_keys(self.v, self.s);

        let kept = |list: &[Chapter], inside: bool| -> Vec<_> {
            list.iter()
                .filter(|c| (c.volume_id == Some(req.volume_id)) == inside)
                .map(|c| (c.chapter_id, c.volume_id, c.doc_id, c.title.clone()))
                .collect()
        };
        for inside in [false, true] {
            assert_eq!(kept(&new, inside), kept(&old, inside));
        }
        req
    }

    fn undo(&self, req: &LibVolumeChaptersMoveReq) -> Result<(), AppError> {
        undo_move_chapters(self.v, OpId::new(), req.op_id, 40, &[], &[])
    }

    fn chapters(&self) -> Vec<Chapter> {
        chapters(self.v, self.s, None)
    }

    fn order(&self) -> Vec<usize> {
        self.chapters()
            .iter()
            .map(|c| self.ids.iter().position(|id| *id == c.chapter_id).unwrap())
            .collect()
    }

    fn volume_order(&self) -> Vec<usize> {
        volumes(self.v, self.s)
            .iter()
            .map(|b| self.volumes.iter().position(|id| id == b).unwrap())
            .collect()
    }

    /// Thứ tự, khóa, số Chương và khóa Quyển, để so trước với sau một Hoàn tác.
    fn state(&self) -> (Vec<Chapter>, Vec<VolumeId>, Vec<String>) {
        (
            self.chapters(),
            volumes(self.v, self.s),
            keys(self.v, self.s),
        )
    }
}

/// Số sự kiện đổi chỗ của một lượt: Chương, rồi Quyển.
fn moved_events(v: &Vault, op_id: OpId) -> (i64, i64) {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT count(*) FILTER (WHERE object_kind = 'chapter' AND context_id IS NOT NULL),
                    count(*) FILTER (WHERE object_kind = 'volume' AND context_id IS NULL)
             FROM core_events WHERE event_kind = 'structure.moved'
               AND json_extract(payload, '$.op_id') = ?1",
            [op_id.0.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?)
    })
    .unwrap()
}

#[test]
fn second_volume_goes_first_with_its_chapters_and_back_01() {
    let mut t = TestVault::new();
    let mut places = [0; 20];
    places[10..].fill(1);
    let Book {
        s, volumes, ids, ..
    } = Book::new(t.vault(), 2, &places);
    let shelf = Book::of(t.vault(), s, &volumes, &ids);
    let before = shelf.state();
    let req = shelf.shift(1, Some(0));
    let shelf = Book::of(t.reopen(), s, &volumes, &ids);
    assert_eq!(shelf.volume_order(), [1, 0]);
    let order: Vec<_> = (10..20).chain(0..10).collect();
    assert_eq!(shelf.order(), order);
    let numbers: Vec<_> = shelf.chapters().iter().map(|c| c.chapter_no).collect();
    assert_eq!(numbers, (1..=20).map(Some).collect::<Vec<_>>());

    assert_eq!(moved_events(shelf.v, req.op_id), (10, 1));
    history(shelf.v, req.op_id, "group_move", None);
    let back = LibChaptersMoveUndoReq {
        op_id: OpId::new(),
        move_op_id: req.op_id,
    };
    lib_chapters_move_undo(shelf.v, back, 40, &[], &[]).unwrap();
    assert_eq!(moved_events(shelf.v, back.op_id), (10, 1));
    history(shelf.v, back.op_id, "group_move", Some(req.op_id));
    let shelf = Book::of(t.reopen(), s, &volumes, &ids);
    assert_eq!(shelf.state(), before);
    replay(shelf.v, || {
        lib_chapters_move_undo(shelf.v, back, 41, &[], &[]).map(|_| ())
    });
}

#[test]
fn volume_going_down_stands_right_after_the_one_it_passes_02() {
    let t = TestVault::new();
    // Chương 11, 12 ở giữa và một Chương ở cuối đều ngoài Quyển.
    let book = Book::new(t.vault(), 2, &[0, 0, OUT, OUT, 1, 1, OUT]);
    let before = book.state();
    let req = book.shift(0, None);
    assert_eq!(book.volume_order(), [1, 0]);
    assert_eq!(book.order(), [2, 3, 4, 5, 0, 1, 6]);
    book.undo(&req).unwrap();
    assert_eq!(book.state(), before);

    // Xuống giữa danh sách: đứng sau Quyển vừa vượt, không phải cuối mạch.
    let book = Book::new(t.vault(), 3, &[0, OUT, 1, OUT, 2]);
    book.shift(0, Some(2));
    assert_eq!(book.volume_order(), [1, 0, 2]);
    assert_eq!(book.order(), [1, 2, 0, 3, 4]);
}

#[test]
fn empty_volumes_are_not_anchors_03() {
    let t = TestVault::new();
    let v = t.vault();
    for (count, places, (volume, target), volume_order, order) in [
        // Mọi Quyển sau chỗ mới đều trống: theo Quyển có Chương đứng ngay trước chỗ mới.
        (
            4,
            vec![0, OUT, 3],
            (3, Some(1)),
            vec![0, 3, 1, 2],
            vec![0, 2, 1],
        ),
        // Sau chỗ mới còn Quyển có Chương: bỏ qua Quyển trống mà lấy Quyển đó.
        (
            4,
            vec![0, 2, 3],
            (3, Some(1)),
            vec![0, 3, 1, 2],
            vec![0, 2, 1],
        ),
        (
            3,
            vec![OUT, 0, 2],
            (2, Some(0)),
            vec![2, 0, 1],
            vec![0, 2, 1],
        ),
        // Đi xuống qua Quyển trống: Quyển có Chương đứng ngay trước chỗ mới, bỏ qua Quyển trống.
        (
            4,
            vec![0, 1, 3],
            (0, Some(3)),
            vec![1, 2, 0, 3],
            vec![1, 0, 2],
        ),
        // Đi xuống mà trước chỗ mới không Quyển nào có Chương: theo Quyển kề sau, như chiều lên.
        (
            3,
            vec![0, OUT, 2],
            (0, Some(2)),
            vec![1, 0, 2],
            vec![1, 0, 2],
        ),
        // Đi lên mà hai bên chỗ mới đều có Chương: theo Quyển kề sau, nên Chương ngoài Quyển đứng trước.
        (
            3,
            vec![0, OUT, 1, 2],
            (2, Some(1)),
            vec![0, 2, 1],
            vec![0, 1, 3, 2],
        ),
    ] {
        let book = Book::new(v, count, &places);
        let before = book.state();
        let req = book.shift(volume, target);
        assert_eq!(book.volume_order(), volume_order, "{places:?}");
        assert_eq!(book.order(), order, "{places:?}");
        book.undo(&req).unwrap();
        assert_eq!(book.state(), before, "{places:?}");
    }
}

#[test]
fn only_the_volume_moves_when_every_other_one_is_empty_03b() {
    let mut t = TestVault::new();
    let v = t.vault();
    for target in [Some(0), None] {
        let book = Book::new(v, 4, &[OUT, 2, OUT, 2]);
        let before = book.state();
        let log = Log::default();
        let req = book.request(2, target);
        let res = lib_volume_chapters_move(v, req.clone(), 30, &[&log]).unwrap();
        assert_eq!(res.chapters, before.0);
        assert_eq!(moved_events(v, req.op_id), (0, 1));
        assert_eq!(book.chapters(), before.0);
        assert_ne!(volumes(v, book.s), before.1);
        replay(v, || {
            lib_volume_chapters_move(v, req.clone(), 31, &[&log]).map(|_| ())
        });
        // Lượt chỉ có hàng Quyển không được nhận nhầm là lượt xóa Quyển.
        refused(v, "conflict.state", || {
            undo_volume_delete(v, OpId::new(), req.op_id, 32, &[])
        });
        let back = OpId::new();
        replay(v, || {
            undo_move_chapters(v, back, req.op_id, 40, &[&log], &[])
        });
        assert_eq!(moved_events(v, back), (0, 1));
        assert_eq!(book.state(), before);
        assert!(log.0.borrow().is_empty());
        refused(v, "conflict.state", || book.undo(&req));
    }

    // Quyển dời tiếp thì giữ chỗ mới, không còn thì không hoàn tác được.
    let book = Book::new(t.reopen(), 3, &[2]);
    let req = book.shift(2, Some(0));
    move_to(book.v, book.s, book.volumes[2], Some(book.volumes[1]));
    book.undo(&req).unwrap();
    assert_eq!(book.volume_order(), [0, 2, 1]);
    let req = book.shift(2, Some(0));
    delete(book.v, book.s, book.volumes[2]);
    refused(book.v, "conflict.state", || book.undo(&req));
}

#[test]
fn scattered_chapters_come_together_04() {
    let t = TestVault::new();
    let v = t.vault();
    for (places, (volume, target), order) in [
        // Xuống: mốc là Chương ngay sau Chương cuối của Quyển 1, không phải Chương của chính nhóm.
        (vec![0, 1, 0, 2], (0, Some(2)), vec![1, 0, 2, 3]),
        (vec![0, 1, 0], (0, None), vec![1, 0, 2]),
        (
            vec![0, 1, 0, 1, OUT, 0],
            (0, Some(2)),
            vec![1, 3, 0, 2, 5, 4],
        ),
        // Lên: trước Chương đầu của Quyển đích, kể cả khi Chương của nhóm đang đứng trước đó.
        (vec![0, 2, 1, 2, 0], (2, Some(0)), vec![1, 3, 0, 2, 4]),
        (vec![2, 0, 2, 1], (2, Some(1)), vec![1, 0, 2, 3]),
        // Thứ tự đọc đang lệch danh sách: chiều vẫn theo danh sách.
        (vec![0, 2, 1], (0, Some(2)), vec![1, 2, 0]),
    ] {
        let book = Book::new(v, 3, &places);
        let before = book.state();
        let req = book.shift(volume, target);
        assert_eq!(book.order(), order, "{places:?}");
        book.undo(&req).unwrap();
        assert_eq!(book.state(), before, "{places:?}");
    }
}

#[test]
fn volume_without_active_chapters_is_refused_05() {
    let t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 3, &[0, 1]);
    let refuse = |req: LibVolumeChaptersMoveReq| {
        let before = snapshot(v);
        let error = lib_volume_chapters_move(v, req, 30, &[]).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        let fields = error.fields.unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].field, "volume_id");
        assert_eq!(snapshot(v), before);
    };
    refuse(book.request(2, Some(0)));
    // Xét trước ca 6: Quyển trống đang ở đúng chỗ đó.
    refuse(book.request(2, None));
    set_archived(v, book.s, book.ids[1], false);
    refuse(book.request(1, Some(0)));
}

#[test]
fn place_already_held_is_refused_06() {
    let t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 2, &[0, 1]);
    for (volume, target) in [(0, Some(0)), (0, Some(1)), (1, None)] {
        let req = book.request(volume, target);
        refused(v, "input.invalid", || {
            lib_volume_chapters_move(v, req, 30, &[])
        });
    }
    let other = Book::new(v, 1, &[0]);
    for (volume_id, before_volume_id, expected) in [
        (book.volumes[0], Some(other.volumes[0]), "input.invalid"),
        (other.volumes[0], None, "input.invalid"),
        (book.volumes[1], Some(VolumeId::new()), "notfound.object"),
        (VolumeId::new(), None, "notfound.object"),
    ] {
        let req = LibVolumeChaptersMoveReq {
            volume_id,
            before_volume_id,
            ..book.request(0, None)
        };
        refused(v, expected, || lib_volume_chapters_move(v, req, 30, &[]));
    }
}

#[test]
fn stale_preview_is_refused_07() {
    let t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 2, &[0, 0, 1]);
    let old = book.request(1, Some(0));
    single(
        v,
        book.s,
        book.ids[1],
        Some(book.volumes[0]),
        Some(book.ids[0]),
    );
    refused(v, "conflict.stale", || {
        lib_volume_chapters_move(v, old, 30, &[])
    });
    let old = book.request(1, Some(0));
    titled(v, book.s, None);
    refused(v, "conflict.stale", || {
        lib_volume_chapters_move(v, old, 30, &[])
    });
}

#[test]
fn undo_after_something_moved_on_08() {
    let t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 3, &[0, 0, 1, 1, 2]);
    let req = book.shift(1, Some(0));
    single(v, book.s, book.ids[3], Some(book.volumes[1]), None);
    refused(v, "conflict.state", || book.undo(&req));

    // Chỉ Quyển dời tiếp: Chương về chỗ cũ, Quyển giữ chỗ mới.
    let book = Book::new(v, 3, &[0, 0, 1, 1, 2]);
    let told = book.chapters();
    let req = book.shift(1, Some(0));
    move_to(v, book.s, book.volumes[1], None);
    book.undo(&req).unwrap();
    assert_eq!(book.chapters(), told);
    assert_eq!(book.volume_order(), [0, 2, 1]);

    // Cả Quyển lẫn Chương dời tiếp thì hoàn tác lượt sau trước.
    let book = Book::new(v, 3, &[0, 0, 1, 1, 2]);
    let before = book.state();
    let first = book.shift(1, Some(0));
    let second = book.shift(1, None);
    refused(v, "conflict.state", || book.undo(&first));
    book.undo(&second).unwrap();
    book.undo(&first).unwrap();
    assert_eq!(book.state(), before);
}

/// Khóa của mọi Chương, kể cả Chương đang ở Lưu trữ.
fn places(book: &Book<'_>) -> Vec<(ChapterId, Option<VolumeId>, String)> {
    raw_placements(book.v, context(book.v, book.s))
}

#[test]
fn archived_chapters_follow_their_volume_09() {
    let t = TestVault::new();
    let v = t.vault();
    // Cất Chương đầu, giữa, cuối, hai Chương liền nhau; lên và xuống.
    for (places_of, hidden, (volume, target), moved, whole) in [
        (
            vec![0, 0, 1, 1, 1],
            vec![3],
            (1, Some(0)),
            vec![2, 4, 0, 1],
            vec![2, 3, 4, 0, 1],
        ),
        (
            vec![0, 0, 1, 1, 1],
            vec![2],
            (1, Some(0)),
            vec![3, 4, 0, 1],
            vec![2, 3, 4, 0, 1],
        ),
        (
            vec![0, 0, 1, 1, 1],
            vec![4],
            (1, Some(0)),
            vec![2, 3, 0, 1],
            vec![2, 3, 4, 0, 1],
        ),
        (
            vec![0, 0, 0, 0, 1, OUT],
            vec![1, 2],
            (0, None),
            vec![4, 0, 3, 5],
            vec![4, 0, 1, 2, 3, 5],
        ),
        (vec![0, 0, 1], vec![1], (0, None), vec![2, 0], vec![2, 0, 1]),
    ] {
        let book = Book::new(v, 2, &places_of);
        for index in &hidden {
            set_archived(v, book.s, book.ids[*index], false);
        }
        let before = (book.state(), places(&book));
        let log = Log::default();
        let req = book.request(volume, target);
        let res = lib_volume_chapters_move(v, req.clone(), 30, &[&log]).unwrap();
        // Chương ở Lưu trữ không vào phần trả về, không tính là Chương được dời.
        assert_eq!(res.chapters, book.chapters());
        assert_eq!(book.order(), moved);
        let [NarrativeKind::Moved(told)] = &log.0.borrow()[..] else {
            panic!("expected one move");
        };
        assert!(hidden.iter().all(|i| !told.contains(&book.ids[*i])));

        // Hoàn tác khi chúng vẫn ở Lưu trữ.
        book.undo(&req).unwrap();
        assert_eq!((book.state(), places(&book)), before);

        // Lấy lại thì về đúng chỗ trong Quyển đã dời.
        book.shift(volume, target);
        for index in &hidden {
            set_archived(v, book.s, book.ids[*index], true);
        }
        assert_eq!(book.order(), whole);
    }

    // Chương ở Lưu trữ của Quyển khác giữ khóa.
    let book = Book::new(v, 2, &[0, 0, 1]);
    set_archived(v, book.s, book.ids[1], false);
    let key = |index: usize| {
        let all = places(&book);
        all.into_iter().find(|(id, ..)| *id == book.ids[index])
    };
    let before = key(1);
    book.shift(1, Some(0));
    assert_eq!(key(1), before);
}

#[test]
fn undo_returns_chapters_restored_in_between_09b() {
    let mut t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 2, &[0, 0, 1, 1, 1, 1]);
    let old = book.state();
    let keys_before = places(&book);
    for index in [3, 4] {
        set_archived(v, book.s, book.ids[index], false);
    }
    let req = book.shift(1, Some(0));
    set_archived(v, book.s, book.ids[3], true);
    assert_eq!(book.order(), [2, 3, 5, 0, 1]);
    // Chương đã lấy lại đổi chỗ trong mạch kể nên mô-đun phải nghe tên nó.
    let log = Log::default();
    let back = OpId::new();
    replay(v, || {
        undo_move_chapters(v, back, req.op_id, 40, &[&log], &[])
    });
    let told = [2, 3, 5].map(|i| book.ids[i]).to_vec();
    assert_eq!(*log.0.borrow(), [NarrativeKind::Moved(told)]);
    assert_eq!(book.order(), [0, 1, 2, 3, 5]);
    assert_eq!(places(&book), keys_before);
    set_archived(v, book.s, book.ids[4], true);
    assert_eq!(book.state(), old);

    // Lấy lại rồi dời đi nơi khác: Chương đó ở yên chỗ tác giả đặt, phần còn lại vẫn về.
    let book = Book::new(t.reopen(), 2, &[0, 0, 1, 1, 1]);
    let v = book.v;
    set_archived(v, book.s, book.ids[3], false);
    let req = book.shift(1, Some(0));
    set_archived(v, book.s, book.ids[3], true);
    single(v, book.s, book.ids[3], None, Some(book.ids[1]));
    book.undo(&req).unwrap();
    assert_eq!(book.order(), [0, 3, 1, 2, 4]);

    // Khóa cũ đã có Chương khác giữ thì đứng ngay trước, không trùng khóa.
    let book = Book::new(v, 2, &[0, 1, 1, 1, OUT]);
    set_archived(v, book.s, book.ids[2], false);
    let req = book.shift(1, Some(0));
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE chapter_placements SET sort_key = ?2 WHERE chapter_id = ?1",
            params![book.ids[4].to_bytes(), {
                let all: String = tx.query_row(
                    "SELECT json_extract(before, '$.sort_key') FROM structure_op_items
                     WHERE op_id = ?1 AND object_id = ?2",
                    params![req.op_id.to_bytes(), book.ids[2].to_bytes()],
                    |row| row.get(0),
                )?;
                all
            }],
        )?;
        Ok(())
    })
    .unwrap();
    book.undo(&req).unwrap();
    set_archived(v, book.s, book.ids[2], true);
    assert_eq!(book.order(), [0, 1, 2, 4, 3]);
    let mut all: Vec<_> = places(&book).into_iter().map(|(.., key)| key).collect();
    all.dedup();
    assert_eq!(all.len(), 5);
}

#[test]
fn resent_request_writes_once_10() {
    let mut t = TestVault::new();
    let Book {
        s, volumes, ids, ..
    } = Book::new(t.vault(), 3, &[0, 1, 2]);
    let v = t.reopen();
    let book = Book { v, s, volumes, ids };
    let req = book.request(2, Some(0));
    let send = |req: &LibVolumeChaptersMoveReq| lib_volume_chapters_move(v, req.clone(), 30, &[]);
    let first = send(&req).unwrap();
    replay(v, || send(&req).map(|res| assert_eq!(res, first)));
    // Thêm Chương thì dấu đã khác, Quyển cũng đang ở đúng chỗ xin: vẫn là thành công.
    titled(v, s, None);
    replay(v, || {
        send(&req).map(|res| {
            assert_eq!(res.chapters, book.chapters());
            assert_eq!(res.stamp, book.stamp());
        })
    });
    // Dấu đọc lại trước khi gửi lại không làm thành lượt khác.
    let reread = LibVolumeChaptersMoveReq {
        stamp: book.stamp(),
        ..req.clone()
    };
    replay(v, || send(&reread).map(|_| ()));
    for wrong in [
        LibVolumeChaptersMoveReq {
            before_volume_id: Some(book.volumes[1]),
            ..req.clone()
        },
        LibVolumeChaptersMoveReq {
            before_volume_id: None,
            ..req.clone()
        },
        LibVolumeChaptersMoveReq {
            volume_id: book.volumes[1],
            ..req.clone()
        },
    ] {
        refused(v, "conflict.state", || send(&wrong));
    }
    book.undo(&req).unwrap();
    replay(v, || send(&req).map(|_| ()));
    assert_eq!(book.volume_order(), [0, 1, 2]);

    // Mã của ba lệnh dời không dùng lẫn cho nhau.
    let group = request(
        v,
        s,
        MoveVolume::Existing(book.volumes[2]),
        &[(book.ids[2], Some(book.ids[0]))],
    );
    shift(v, &group).unwrap();
    let list_only = move_to(v, s, book.volumes[0], None);
    for op_id in [group.op_id, list_only] {
        let taken = LibVolumeChaptersMoveReq {
            op_id,
            ..book.request(2, Some(0))
        };
        refused(v, "conflict.state", || send(&taken));
    }
    let taken = MoveChapters {
        op_id: req.op_id,
        ..group
    };
    refused(v, "conflict.state", || shift(v, &taken));
    let taken = LibVolumeMoveReq {
        op_id: req.op_id,
        story_id: s,
        volume_id: req.volume_id,
        before_volume_id: req.before_volume_id,
    };
    refused(v, "conflict.state", || lib_volume_move(v, taken, 31));
}

#[test]
fn interruption_leaves_nothing_behind_11() {
    let t = TestVault::new();
    let v = t.vault();
    let mut places = [0; 20];
    places[10..].fill(1);
    let book = Book::new(v, 2, &places);
    let sql = |sql: &str| {
        v.write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
            .unwrap();
    };
    let halfway = book.ids[15].0.simple();
    for (table, condition) in [
        (
            "chapter_placements",
            format!("NEW.chapter_id = x'{halfway}'"),
        ),
        ("volumes", "1".into()),
    ] {
        sql(&format!(
            "CREATE TRIGGER cut BEFORE UPDATE ON {table} WHEN {condition}
             BEGIN SELECT RAISE(ABORT, 'test interruption'); END;"
        ));
        let before = snapshot(v);
        let req = book.request(1, Some(0));
        let result = lib_volume_chapters_move(v, req, 30, &[]);
        assert_ne!(code(result), "input.invalid");
        assert_eq!(snapshot(v), before, "{table}");
        sql("DROP TRIGGER cut;");
    }
    let req = book.request(1, Some(0));
    refused(v, "conflict.state", || {
        lib_volume_chapters_move(v, req, 30, &[&Fail])
    });
    book.shift(1, Some(0));
}

/// Dời Quyển khi các Chương `hidden` đang ở Lưu trữ: thứ tự kể ngay sau đó, rồi sau khi lấy lại hết.
/// Hoàn tác trả đúng khóa cũ ở cả hai lúc. Mô-đun nghe tên nhóm đúng khi thứ tự kể đổi.
fn check_archived_anchor(
    v: &Vault,
    (volumes, places_of): (usize, &[usize]),
    hidden: &[usize],
    (volume, target): (usize, Option<usize>),
    (moved, whole): (&[usize], &[usize]),
) {
    let book = Book::new(v, volumes, places_of);
    let full = (book.state(), places(&book));
    for index in hidden {
        set_archived(v, book.s, book.ids[*index], false);
    }
    let before = (book.state(), places(&book));
    let req = book.shift(volume, target);
    assert_eq!(book.order(), moved, "{places_of:?}");
    book.undo(&req).unwrap();
    assert_eq!((book.state(), places(&book)), before, "{places_of:?}");

    let log = Log::default();
    let req = book.request(volume, target);
    lib_volume_chapters_move(v, req.clone(), 30, &[&log]).unwrap();
    let group: Vec<_> = (0..places_of.len())
        .filter(|index| places_of[*index] == volume && !hidden.contains(index))
        .map(|index| book.ids[index])
        .collect();
    let told = if moved.is_sorted() {
        vec![]
    } else {
        vec![NarrativeKind::Moved(group)]
    };
    assert_eq!(*log.0.borrow(), told, "{places_of:?}");
    for index in hidden {
        set_archived(v, book.s, book.ids[*index], true);
    }
    assert_eq!(book.order(), whole, "{places_of:?}");
    book.undo(&req).unwrap();
    assert_eq!((book.state(), places(&book)), full, "{places_of:?}");
}

#[test]
fn archived_edge_of_the_passed_volume_is_an_anchor_09c() {
    let t = TestVault::new();
    let v = t.vault();
    // Ví dụ của Quyết định TL: cất A1, đưa Quyển 2 lên trước, lấy lại A1.
    let two = (2, &[0, 0, 0, 1, 1, 1][..]);
    let up = (1, Some(0));
    let whole = &[3, 4, 5, 0, 1, 2][..];
    check_archived_anchor(v, two, &[0], up, (&[3, 4, 5, 1, 2], whole));
    check_archived_anchor(v, two, &[0, 1], up, (&[3, 4, 5, 2], whole));
    // Chương cất không ở mép thì mốc vẫn là Chương đang dùng.
    check_archived_anchor(v, two, &[1], up, (&[3, 4, 5, 0, 2], whole));
    // Cả Chương đầu của nhóm lẫn của Quyển đích đều đang cất.
    check_archived_anchor(v, two, &[0, 3], up, (&[4, 5, 1, 2], whole));
    // Đi xuống: sau Chương cuối đang cất của Quyển vừa vượt.
    let down = (0, None);
    check_archived_anchor(v, two, &[5], down, (&[3, 4, 0, 1, 2], whole));
    check_archived_anchor(v, two, &[2, 5], down, (&[3, 4, 0, 1], whole));
    let apart = (2, &[0, 1, OUT, 1, OUT][..]);
    check_archived_anchor(v, apart, &[3], down, (&[1, 2, 0, 4], &[1, 2, 3, 0, 4]));
    let apart = (2, &[OUT, 0, OUT, 0, 1][..]);
    check_archived_anchor(v, apart, &[1], up, (&[0, 4, 2, 3], &[0, 4, 1, 2, 3]));
    // Chương cất của Quyển đứng sau chỗ mới không lọt lên trước nhóm.
    let three = (3, &[0, 1, 2, 2][..]);
    let between = (0, Some(2));
    check_archived_anchor(v, three, &[2], between, (&[1, 0, 3], &[1, 0, 2, 3]));
    check_archived_anchor(v, three, &[2, 3], between, (&[1, 0], &[1, 0, 2, 3]));
}

// Quyển chỉ còn Chương cất không phải Quyển trống, nên vẫn là mốc như Quyển có Chương.
#[test]
fn volume_with_only_archived_chapters_is_an_anchor_09c() {
    let t = TestVault::new();
    let v = t.vault();
    let three = (3, &[0, 1, 1, 2][..]);
    let (up, down) = ((2, Some(1)), (0, Some(2)));
    check_archived_anchor(v, three, &[1, 2], up, (&[0, 3], &[0, 3, 1, 2]));
    check_archived_anchor(v, three, &[1, 2], down, (&[0, 3], &[1, 2, 0, 3]));
    let two = (2, &[0, 0, 1][..]);
    check_archived_anchor(v, two, &[0, 1], (1, Some(0)), (&[2], &[2, 0, 1]));
    check_archived_anchor(v, two, &[2], (0, None), (&[0, 1], &[2, 0, 1]));
}

// Hợp đồng: báo mô-đun một lần, theo thứ tự kể mới, như lượt dời nhóm.
#[test]
fn modules_hear_once() {
    let t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 2, &[0, 0, 1, 1]);
    let log = Log::default();
    let req = book.request(1, Some(0));
    lib_volume_chapters_move(v, req.clone(), 30, &[&log]).unwrap();
    undo_move_chapters(v, OpId::new(), req.op_id, 40, &[&log], &[]).unwrap();
    let told = NarrativeKind::Moved(vec![book.ids[2], book.ids[3]]);
    assert_eq!(*log.0.borrow(), [told.clone(), told]);
}

// Bất biến 1, 2, 3 trên chuỗi lượt dời bất kỳ: `Book::shift` kiểm từng lượt, ở đây kiểm nhóm liền nhau.
#[test]
fn random_moves_keep_groups_together_and_undo_to_the_start() {
    let t = TestVault::new();
    let v = t.vault();
    let book = Book::new(v, 5, &[0, OUT, 1, 0, 3, OUT, 1, 3, 0, OUT, 3, 1, 0, 1]);
    set_archived(v, book.s, book.ids[3], false);
    set_archived(v, book.s, book.ids[13], false);
    let start = (book.state(), places(&book));
    let mut state = 80_u64;
    let mut pick = |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((state >> 33) % u64::try_from(limit).unwrap()).unwrap()
    };
    let mut done = vec![];
    for _ in 0..60 {
        let volume = [0, 1, 3][pick(3)];
        let target = Some(pick(6)).filter(|i| *i < 5);
        let listed = book.volume_order();
        let at = listed.iter().position(|i| *i == volume).unwrap();
        if target == Some(volume) || listed.get(at + 1).copied() == target {
            continue;
        }
        done.push(book.shift(volume, target));
        let order = book.chapters();
        let inside = |c: &Chapter| c.volume_id == Some(book.volumes[volume]);
        let first = order.iter().position(inside).unwrap();
        assert!(order[first..first + 3].iter().all(inside));
        // Quyển kề có Chương trong danh sách đứng đúng phía trong mạch kể của nó.
        let listed = book.volume_order();
        assert_eq!(
            listed.iter().position(|i| Some(*i) == target),
            target.and(Some(listed.iter().position(|i| *i == volume).unwrap() + 1))
        );
    }
    assert!(done.len() > 30);
    for req in done.iter().rev() {
        book.undo(req).unwrap();
    }
    assert_eq!((book.state(), places(&book)), start);
}

// Nghiệm thu P-G80 ca 12, chạy tay với --ignored --nocapture.
#[test]
#[ignore = "3000 chapters, timing only"]
fn moves_a_volume_of_500_in_3000_chapters_12() {
    let t = TestVault::new();
    let places: Vec<_> = (0..3000).map(|i| i / 500).collect();
    let book = Book::new(t.vault(), 6, &places);
    let before = book.state();
    let req = book.request(5, Some(0));
    let clock = std::time::Instant::now();
    lib_volume_chapters_move(book.v, req.clone(), 30, &[]).unwrap();
    let moved = clock.elapsed();
    let clock = std::time::Instant::now();
    book.undo(&req).unwrap();
    eprintln!("move {moved:?}, undo {:?}", clock.elapsed());
    assert_eq!(book.state(), before);
}
