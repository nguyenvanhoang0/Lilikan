// Nghiệm thu P-A81: hoàn tác lượt khôi phục Quyển qua `vault_archive`.
// Cảnh dự kiến, ý tưởng (ca 6) và khung đang soạn (ca 7) thử qua IPC ở src-tauri, vì cần mô-đun thật.
use super::{
    super::narrative::{Fail, Log, history},
    archive_commands::{ResultOp, back, get, group, rejects, save, status},
    *,
};
use crate::foundation::n2_library::*;

/// «Mùa gió chướng»: Quyển 1 có Chương 1–3, Quyển 2 có Chương 4–6 và một bản thảo.
struct Volumes {
    test: TestVault,
    story: StoryId,
    context: ContextId,
    first: VolumeId,
    second: VolumeId,
    chapters: Vec<ChapterId>,
    draft: DocId,
}
impl Volumes {
    fn new() -> Self {
        let test = TestVault::new();
        let v = test.vault();
        let s = story(v);
        let context = main_context(v, s);
        let first = volume(v, s);
        for _ in 0..3 {
            chapter(v, s, Some(first));
        }
        let second = volume(v, s);
        let chapters = (0..3).map(|_| chapter(v, s, Some(second))).collect();
        let draft = create_draft(v, context, Some(second), "Ghi chép cửa sông");
        Self {
            story: s,
            context,
            first,
            second,
            chapters,
            draft,
            test,
        }
    }
    fn v(&self) -> &Vault {
        self.test.vault()
    }
    /// Đưa Quyển 2 vào Lưu trữ rồi khôi phục; trả mã lượt khôi phục.
    fn restored(&self) -> OpId {
        group(self.v(), self.story, self.second);
        self.restore()
    }
    fn restore(&self) -> OpId {
        let op = OpId::new();
        get(self.v(), self.second.0, op, false).unwrap();
        op
    }
    fn undo(&self, target: OpId) -> ResultOp {
        undo(self.v(), self.second, OpId::new(), Some(target), &[])
    }
    fn refused(&self, target: OpId) {
        rejects(self.v(), "conflict.state", || self.undo(target));
        assert_eq!(status(self.v(), self.second.0), "active");
    }
    fn members(&self) -> Vec<Uuid> {
        let mut ids: Vec<_> = self.chapters.iter().map(|c| c.0).collect();
        ids.extend([self.draft.0, self.second.0]);
        ids
    }
    fn all(&self, lifecycle: &str) {
        for id in self.members() {
            assert_eq!(status(self.v(), id), lifecycle);
        }
    }
    /// Chương của Quyển 2 kèm số đang hiện.
    fn told(&self) -> Vec<(ChapterId, Option<i64>)> {
        chapters(self.v(), self.story, Some(self.second))
            .into_iter()
            .map(|c| (c.chapter_id, c.chapter_no))
            .collect()
    }
    fn move_chapter(&self, id: ChapterId, to: Option<VolumeId>, before: Option<ChapterId>) {
        lib_chapter_move(
            self.v(),
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: None,
                chapter_id: id,
                volume_id: to,
                before_chapter_id: before,
            },
            20,
        )
        .unwrap();
    }
}

fn undo(
    v: &Vault,
    volume: VolumeId,
    op: OpId,
    target: Option<OpId>,
    hooks: &[&dyn VolumeLifecycleHook],
) -> ResultOp {
    vault_archive(
        v,
        &Editor::new(v.clone()),
        VaultArchiveReq {
            op_id: op,
            object_id: volume.0,
            undo_of_op_id: target,
            hide_turns: None,
        },
        30,
        hooks,
        &[],
    )
    .map(|_| ())
}

fn count(v: &Vault, sql: &str) -> i64 {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(sql, [], |r| r.get(0))?)
    })
    .unwrap()
}

#[test]
fn undo_archives_the_restored_set_01() {
    let mut f = Volumes::new();
    let numbered = f.told();
    assert_eq!(
        numbered.iter().map(|c| c.1).collect::<Vec<_>>(),
        [Some(4), Some(5), Some(6)]
    );
    let r = f.restored();
    f.test.reopen();
    f.all("active");
    let u = OpId::new();
    undo(f.v(), f.second, u, Some(r), &[]).unwrap();
    f.test.reopen();
    f.all("archived");
    assert_eq!(chapters(f.v(), f.story, None).len(), 3);
    history(f.v(), u, "volume_archive", Some(r));
    // Biên nhận N1 trỏ lượt được hoàn tác; sự kiện báo đủ mục như lượt Lưu trữ thường.
    let (target, payload): ([u8; 16], String) = f
        .v()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT a.undo_of_op_id,(SELECT payload FROM core_events
                   WHERE event_kind='object.archived' ORDER BY seq DESC LIMIT 1)
                 FROM archive_ops a WHERE a.op_id=?1",
                [u.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(target, r.to_bytes());
    let payload: Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(payload["op_id"], json!(u));
    let mut told: Vec<Uuid> = serde_json::from_value(payload["items"].clone()).unwrap();
    let mut members = f.members();
    told.sort();
    members.sort();
    assert_eq!(told, members);

    let again = f.restore();
    history(f.v(), again, "volume_restore", Some(u));
    f.test.reopen();
    f.all("active");
    assert_eq!(f.told(), numbered);
    assert_eq!(
        draft_placement(f.v(), f.context, f.draft).unwrap().0,
        Some(f.second)
    );
    // Lượt khôi phục mới lại hoàn tác được.
    f.undo(again).unwrap();
    f.all("archived");
}

#[test]
fn emptied_volume_is_kept_02() {
    let f = Volumes::new();
    let v = f.v();
    // Bản thảo nằm ở Lưu trữ riêng, nên dời hết Chương là Quyển không còn mục nào đang dùng.
    save(v, f.draft.0).unwrap();
    let r = f.restored();
    for id in f.chapters.clone() {
        f.move_chapter(id, None, None);
    }
    assert!(f.told().is_empty());
    f.refused(r);
    assert_eq!(count(v, "SELECT count(*) FROM volumes"), 2);
}

/// Giữ một cảnh dự kiến trong Quyển, để Quyển không có Chương vẫn vào Lưu trữ thay vì bị xóa.
struct Planned(Uuid);
impl VolumeLifecycleHook for Planned {
    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        Ok(vec![VolumePlacement {
            object_id: self.0,
            object_kind: "tl_scene",
        }])
    }
}
fn empty_volume() -> (TestVault, StoryId, VolumeId) {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let b = volume(v, s);
    let scene = Uuid::new_v4();
    v.write(DbFile::Workspace, |tx| {
        crate::foundation::n1_vault::object_registry::create_object(
            tx,
            scene,
            "tl_scene",
            Some(s.0),
            4,
        )
    })
    .unwrap();
    let req = delete_req(s, b, Some(VolumeDeleteMode::Archive));
    assert!(
        lib_volume_delete_with_hooks(v, req, 10, &[&Planned(scene)])
            .unwrap()
            .archived
    );
    (t, s, b)
}

#[test]
fn empty_volume_goes_back_03() {
    let (t, _, b) = empty_volume();
    let v = t.vault();
    for _ in 0..2 {
        let r = OpId::new();
        get(v, b.0, r, false).unwrap();
        undo(v, b, OpId::new(), Some(r), &[]).unwrap();
        assert_eq!(status(v, b.0), "archived");
    }
    assert_eq!(
        count(v, "SELECT count(*) FROM archive_ops WHERE op_kind='purge'"),
        0
    );
    assert_eq!(count(v, "SELECT count(*) FROM volumes"), 1);
}

#[test]
fn added_chapter_blocks_04() {
    let f = Volumes::new();
    let r = f.restored();
    let added = chapter(f.v(), f.story, Some(f.second));
    f.refused(r);
    // Chương thêm đã tự vào Lưu trữ thì Quyển lại đúng tập của lượt.
    save(f.v(), added.0).unwrap();
    f.undo(r).unwrap();
    f.all("archived");
}

#[test]
fn swapped_chapters_block_05() {
    let f = Volumes::new();
    let r = f.restored();
    let [a, b, _] = f.chapters[..] else {
        panic!("expected three chapters")
    };
    f.move_chapter(b, Some(f.second), Some(a));
    f.refused(r);
    // Trả lại đúng thứ tự: khóa đã khác nhưng dãy như lúc vừa khôi phục.
    f.move_chapter(a, Some(f.second), Some(b));
    f.undo(r).unwrap();
    f.all("archived");
}

#[test]
fn moved_to_another_volume_blocks() {
    let f = Volumes::new();
    let r = f.restored();
    f.move_chapter(f.chapters[2], Some(f.first), None);
    f.refused(r);
}

#[test]
fn swapped_drafts_block() {
    let f = Volumes::new();
    let other = create_draft(f.v(), f.context, Some(f.second), "Bản nháp thứ hai");
    // Đọc thẳng khóa thứ tự: `lib_draft_list` xếp theo giờ sửa, không theo vị trí.
    let order = || {
        f.v()
            .read(DbFile::Workspace, |db| {
                Ok(db
                    .prepare(
                        "SELECT doc_id FROM doc_placements WHERE volume_id=?1 ORDER BY sort_key",
                    )?
                    .query_map([f.second.to_bytes()], |r| r.get(0).map(DocId::from_bytes))?
                    .collect::<Result<Vec<_>, _>>()?)
            })
            .unwrap()
    };
    assert_eq!(order(), [f.draft, other]);
    let r = f.restored();
    // Chưa lệnh nào đổi thứ tự bản thảo trong Quyển, nên đưa bản đầu xuống cuối ngay trong kho.
    f.v()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE doc_placements SET sort_key=
                   (SELECT max(sort_key) FROM doc_placements WHERE volume_id=?2)||'V'
                 WHERE doc_id=?1",
                params![f.draft.to_bytes(), f.second.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(order(), [other, f.draft]);
    f.refused(r);
}

#[test]
fn resend_08() {
    let mut f = Volumes::new();
    let r = f.restored();
    let u = OpId::new();
    undo(f.v(), f.second, u, Some(r), &[]).unwrap();
    f.test.reopen();
    let v = f.v();
    let before = table_snapshot(v);
    undo(v, f.second, u, Some(r), &[]).unwrap();
    assert_eq!(table_snapshot(v), before);
    for (target, code) in [
        (Some(OpId::new()), "conflict.state"),
        (Some(u), "conflict.state"),
        (None, "input.invalid"),
    ] {
        rejects(v, code, || undo(v, f.second, u, target, &[]));
    }
    // Mã lượt đã dùng cho việc khác, hoặc cho Quyển khác.
    rejects(v, "conflict.state", || undo(v, f.second, r, Some(r), &[]));
    rejects(v, "conflict.state", || undo(v, f.first, u, Some(r), &[]));
    // Gửi lại sau khi Quyển đã về lần nữa vẫn không lưu trữ thêm.
    f.restore();
    let before = table_snapshot(v);
    undo(v, f.second, u, Some(r), &[]).unwrap();
    assert_eq!(table_snapshot(v), before);
    f.all("active");
}

#[test]
fn plain_volume_archive_is_invalid_09() {
    // Hồi quy, xanh trên mã cũ.
    let f = Volumes::new();
    f.restored();
    rejects(f.v(), "input.invalid", || {
        undo(f.v(), f.second, OpId::new(), None, &[])
    });
}

/// Ghi một thay đổi rồi mới báo lỗi, để thấy cả phần của điểm nối cũng quay lui.
struct WriteThenFail;
impl VolumeLifecycleHook for WriteThenFail {
    fn apply(
        &self,
        tx: &Transaction<'_>,
        operation: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        assert!(matches!(operation.action, VolumeLifecycleAction::Archive));
        tx.execute(
            "UPDATE volumes SET title='Dở dang' WHERE volume_id=?1",
            [operation.volume_id.to_bytes()],
        )?;
        Err(AppError::new("conflict.state"))
    }
}

#[test]
fn failed_hook_rolls_back_10() {
    let f = Volumes::new();
    let r = f.restored();
    let v = f.v();
    rejects(v, "conflict.state", || {
        undo(v, f.second, OpId::new(), Some(r), &[&WriteThenFail])
    });
    let req = || LifecycleReq {
        op_id: OpId::new(),
        story_id: f.story,
        context_id: None,
        id: f.second,
    };
    // Điểm nối mạch kể chạy cuối, khi mọi phần của N1 và N2 đã ghi.
    let log = Log::default();
    rejects(v, "conflict.state", || {
        undo_restore_volume(v, req(), r, 30, &[], &[&log, &Fail])
    });
    assert_eq!(log.0.take(), [NarrativeKind::Archived(f.chapters.clone())]);
    f.all("active");
    undo_restore_volume(v, req(), r, 30, &[], &[&log]).unwrap();
    f.all("archived");
}

#[test]
fn older_restore_is_stale_11() {
    let f = Volumes::new();
    let first = f.restored();
    let second = f.restored();
    assert_eq!(f.told().len(), 3);
    f.refused(first);
    f.undo(second).unwrap();
    for target in [first, second] {
        rejects(f.v(), "conflict.state", || f.undo(target));
    }
    f.all("archived");
}

#[test]
fn separately_archived_chapter_is_left_alone_12() {
    let f = Volumes::new();
    let v = f.v();
    let alone = chapter(v, f.story, Some(f.second));
    save(v, alone.0).unwrap();
    let own = v.read_object(alone.0).unwrap().unwrap().archive_op_id;
    let r = f.restored();
    assert_eq!(status(v, alone.0), "archived");
    f.undo(r).unwrap();
    f.all("archived");
    let after = v.read_object(alone.0).unwrap().unwrap();
    assert_eq!(after.archive_op_id, own);
    // Tác giả khôi phục riêng Chương đó thì tính là thêm vào.
    let r = f.restore();
    assert_eq!(status(v, alone.0), "archived");
    back(v, alone.0).unwrap();
    f.refused(r);
}

#[test]
fn member_archived_alone_blocks_until_it_returns() {
    let f = Volumes::new();
    let r = f.restored();
    for id in [f.chapters[1].0, f.draft.0] {
        save(f.v(), id).unwrap();
        f.refused(r);
        back(f.v(), id).unwrap();
    }
    f.undo(r).unwrap();
    f.all("archived");
}

#[test]
fn added_draft_blocks_13() {
    let f = Volumes::new();
    let r = f.restored();
    create_draft(f.v(), f.context, Some(f.second), "Thêm sau");
    f.refused(r);
}

#[test]
fn restores_without_recorded_items_are_refused() {
    // Lượt có từ trước bản này: chỉ có một dòng cho Quyển, kể cả khi Quyển rỗng.
    let (t, _, b) = empty_volume();
    let v = t.vault();
    let r = OpId::new();
    get(v, b.0, r, false).unwrap();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE structure_op_items SET after='{\"lifecycle\":\"active\"}' WHERE op_id=?1",
            [r.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    rejects(v, "conflict.state", || {
        undo(v, b, OpId::new(), Some(r), &[])
    });

    // Hoàn tác lượt xóa Quyển cũng ghi `volume_restore` nhưng không phải lượt khôi phục.
    let f = Volumes::new();
    let deletion = delete_req(f.story, f.second, None);
    lib_volume_delete(f.v(), deletion, 10).unwrap();
    let r = OpId::new();
    undo_volume_delete(f.v(), r, deletion.op_id, 11, &[]).unwrap();
    f.refused(r);
    // Lượt lạ và lượt khôi phục của mục khác.
    f.refused(OpId::new());
    save(f.v(), f.chapters[0].0).unwrap();
    let other = OpId::new();
    get(f.v(), f.chapters[0].0, other, false).unwrap();
    f.refused(other);
}
