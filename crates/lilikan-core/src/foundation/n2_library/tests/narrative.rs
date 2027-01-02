use super::*;
use crate::{
    common::error::AppError,
    foundation::n5_search::{
        SearchIndex, SearchProjectors, SearchQueryReq, SearchScope, search_query,
        update_search_index,
    },
};
use rusqlite::Transaction;
use std::{cell::RefCell, num::NonZeroU32};
pub(super) type ResultOf<T = ()> = Result<T, AppError>;

pub(super) fn request<T>(story_id: StoryId, id: T) -> LifecycleReq<T> {
    LifecycleReq {
        story_id,
        id,
        op_id: OpId::new(),
        context_id: None,
    }
}
pub(super) fn group(story_id: StoryId, volume_id: VolumeId) -> LibVolumeDeleteReq {
    LibVolumeDeleteReq {
        story_id,
        volume_id,
        op_id: OpId::new(),
        context_id: None,
        mode: Some(VolumeDeleteMode::Archive),
        hide_turns: None,
    }
}
fn setup(v: &Vault) -> (StoryId, VolumeId, ChapterId, ChapterId) {
    let s = story(v);
    let b = volume(v, s);
    (s, b, chapter(v, s, Some(b)), chapter(v, s, Some(b)))
}
pub(super) fn movement(
    story_id: StoryId,
    chapter_id: ChapterId,
    volume_id: Option<VolumeId>,
) -> LibChapterMoveReq {
    LibChapterMoveReq {
        op_id: OpId::new(),
        story_id,
        chapter_id,
        volume_id,
        context_id: None,
        before_chapter_id: None,
    }
}
pub(super) fn history(v: &Vault, op: OpId, kind: &str, undo: Option<OpId>) {
    let row: (String, Option<[u8; 16]>) = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT op_kind,undo_of_op_id FROM structure_ops WHERE op_id=?1",
                [op.to_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(row, (kind.into(), undo.map(|id| id.to_bytes())));
}
pub(super) type Tables = Vec<Vec<Vec<rusqlite::types::Value>>>;
pub(super) fn snapshot(v: &Vault) -> Tables {
    v.read(DbFile::Workspace, tables).unwrap()
}
pub(super) fn tables(db: &rusqlite::Connection) -> ResultOf<Tables> {
    let mut tables = vec![];
    for table in [
        "objects",
        "archive_ops",
        "archive_op_items",
        "structure_ops",
        "structure_op_items",
        "core_events",
        "chapter_placements",
        "doc_heads",
        "chapter_docs",
        "volumes",
    ] {
        let mut stmt = db.prepare(&format!("SELECT * FROM {table}"))?;
        let width = stmt.column_count();
        let mut rows = stmt
            .query_map([], |r| {
                (0..width)
                    .map(|i| r.get(i))
                    .collect::<rusqlite::Result<Vec<rusqlite::types::Value>>>()
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.sort_by_cached_key(|r| format!("{r:?}"));
        tables.push(rows);
    }
    Ok(tables)
}
fn rejected(v: &Vault, f: impl FnOnce() -> ResultOf) {
    let before = snapshot(v);
    let result = f();
    assert_eq!(before, snapshot(v));
    assert_eq!(result.unwrap_err().code, "conflict.state");
}

// Nghiệm thu P-A60 ca 1, 2.
fn sequence(move_last: bool) {
    let mut t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let b = volume(v, s);
    let ids: Vec<_> = (0..14).map(|_| chapter(v, s, Some(b))).collect();
    let original = chapters(v, s, None);
    let a = request(s, ids[12]);
    archive_chapter(v, a, 10, &[]).unwrap();
    let v = t.reopen();
    let active = chapters(v, s, None);
    assert_eq!(
        (active[12].chapter_id, active[12].chapter_no),
        (ids[13], Some(13))
    );
    if move_last {
        lib_chapter_move(
            v,
            LibChapterMoveReq {
                before_chapter_id: Some(ids[0]),
                ..movement(s, ids[13], Some(b))
            },
            11,
        )
        .unwrap();
    }
    let r = request(s, a.id);
    restore_chapter(t.reopen(), r, false, 12, &[]).unwrap();
    let v = t.reopen();
    let after = chapters(v, s, None);
    if move_last {
        assert_eq!(after[0].chapter_id, ids[13]);
        assert_eq!(after[12].chapter_id, ids[11]);
        assert_eq!(
            (after[13].chapter_id, after[13].chapter_no),
            (a.id, Some(14))
        );
    } else {
        assert_eq!(after, original);
        let g = group(s, b);
        lib_volume_delete(v, g, 13).unwrap();
        assert!(chapters(t.reopen(), s, None).is_empty());
        restore_volume(t.reopen(), request(s, b), 14, &[], &[]).unwrap();
        assert_eq!(chapters(t.reopen(), s, None), original);
    }
    history(t.vault(), r.op_id, "chapter_restore", Some(a.op_id));
}
#[test]
fn reopen() {
    sequence(false)
}
#[test]
fn reorder() {
    sequence(true)
}

// Nghiệm thu P-A60 ca 3.
#[test]
fn branch() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, c, _) = setup(v);
    let ctx = lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id;
    let side = updates::inherited_branch(v, s, ctx, chapters(v, s, None)[0].doc_id.unwrap());
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO chapter_placements SELECT ?1,chapter_id,story_id,volume_id,sort_key
             FROM chapter_placements WHERE chapter_id=?2",
            params![side.to_bytes(), c.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    rejected(v, || archive_chapter(v, request(s, c), 10, &[]));
}

// Nghiệm thu P-A60 ca 4, phần N1 hồi quy, xanh trên mã cũ.
#[test]
fn separate() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, d) = setup(v);
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    let g = group(s, b);
    lib_volume_delete(v, g, 11).unwrap();
    let r = request(s, b);
    restore_volume(v, r, 12, &[], &[]).unwrap();
    assert_eq!(ids(v, s), [d]);
    history(v, r.op_id, "volume_restore", Some(g.op_id));
}
pub(super) fn ids(v: &Vault, s: StoryId) -> Vec<ChapterId> {
    chapters(v, s, None).iter().map(|c| c.chapter_id).collect()
}
// Nghiệm thu P-A60 ca 5.
#[test]
fn outside() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let key = chapters(v, s, None)[0].sort_key.clone();
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    lib_volume_delete(v, group(s, b), 11).unwrap();
    rejected(v, || restore_chapter(v, request(s, c), false, 12, &[]));
    restore_chapter(v, request(s, c), true, 13, &[]).unwrap();
    let restored = chapters(v, s, None).remove(0);
    assert_eq!((restored.volume_id, restored.sort_key), (None, key));
}
// Nghiệm thu P-A60 ca 5b, hồi quy, xanh trên mã cũ.
#[test]
fn grouped() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    lib_volume_delete(v, group(s, b), 11).unwrap();
    rejected(v, || restore_chapter(v, request(s, c), true, 12, &[]));
}
// Nghiệm thu P-A60 ca 6, vị trí hồi quy, xanh trên mã cũ.
#[test]
fn deleted() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let a = request(s, c);
    archive_chapter(v, a, 10, &[]).unwrap();
    lib_volume_delete(
        v,
        LibVolumeDeleteReq {
            mode: None,
            ..group(s, b)
        },
        11,
    )
    .unwrap();
    let r = request(s, c);
    restore_chapter(v, r, false, 12, &[]).unwrap();
    assert_eq!(chapters(v, s, None)[0].volume_id, None);
    history(v, r.op_id, "chapter_restore", Some(a.op_id));
}

#[derive(Default)]
pub(super) struct Log(pub(super) RefCell<Vec<NarrativeKind>>);
impl NarrativeChangeHook for Log {
    fn apply(&self, tx: &Transaction<'_>, change: &NarrativeChange) -> ResultOf {
        let visible: Vec<_> = chapter::read_chapters(tx, change.context_id)?
            .into_iter()
            .map(|c| c.chapter_id)
            .collect();
        assert_eq!(
            storage::story_context(tx, change.story_id, None)?,
            change.context_id
        );
        assert!(change.now >= 10);
        assert!(tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM structure_ops WHERE op_id=?1)",
            [change.op_id.to_bytes()],
            |r| r.get::<_, bool>(0)
        )?);
        match &change.kind {
            NarrativeKind::Moved(ids) => {
                let told: Vec<_> = visible.iter().filter(|id| ids.contains(id)).collect();
                assert_eq!(told, ids.iter().collect::<Vec<_>>());
            }
            NarrativeKind::Archived(ids) => assert!(ids.iter().all(|id| !visible.contains(id))),
            NarrativeKind::Restored(ids) => assert!(ids.iter().all(|id| visible.contains(id))),
        }
        self.0.borrow_mut().push(change.kind.clone());
        Ok(())
    }
}
pub(super) struct Fail;
impl NarrativeChangeHook for Fail {
    fn apply(&self, _: &Transaction<'_>, _: &NarrativeChange) -> ResultOf {
        Err(AppError::new("conflict.state"))
    }
}
struct Planned(Uuid);
impl VolumeLifecycleHook for Planned {
    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &VolumeLifecycleOperation<'_>,
    ) -> ResultOf<Vec<VolumePlacement>> {
        Ok(vec![VolumePlacement {
            object_id: self.0,
            object_kind: "tl_scene",
        }])
    }
}
// Nghiệm thu P-A60 ca 7.
#[test]
fn notifications() {
    use NarrativeKind::*;
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, d) = setup(v);
    let e = chapter(v, s, Some(b));
    let log = Log::default();
    let h: &[&dyn NarrativeChangeHook] = &[&log];
    lib_chapter_move_with_hooks(v, movement(s, c, Some(b)), 10, h).unwrap();
    let a = request(s, d);
    let r = request(s, d);
    replay(v, || archive_chapter(v, a, 11, h));
    replay(v, || restore_chapter(v, r, true, 12, h));
    assert_eq!(chapters(v, s, None)[0].volume_id, Some(b));
    archive_chapter(v, request(s, d), 13, &[]).unwrap();
    let g = group(s, b);
    let u = request(s, b);
    replay(v, || {
        lib_volume_delete_with_narrative_hooks(v, g, 14, &[], h).map(|_| ())
    });
    replay(v, || restore_volume(v, u, 15, &[], h));
    assert_eq!(
        *log.0.borrow(),
        [
            Moved(vec![c]),
            Archived(vec![d]),
            Restored(vec![d]),
            Archived(vec![e, c]),
            Restored(vec![e, c])
        ]
    );
}
#[test]
fn planned_only() {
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
    let g = group(s, b);
    assert!(
        lib_volume_delete_with_narrative_hooks(v, g, 10, &[&Planned(scene)], &[&Fail])
            .unwrap()
            .archived
    );
    let r = request(s, b);
    restore_volume(v, r, 11, &[], &[&Fail]).unwrap();
    history(v, r.op_id, "volume_restore", Some(g.op_id));
}
// Nghiệm thu P-A60 ca 8.
#[test]
fn quiet() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let log = Log::default();
    let m = movement(s, c, Some(b));
    for r in [m, m, movement(s, c, Some(b)), movement(s, c, None)] {
        lib_chapter_move_with_hooks(v, r, 10, &[&log]).unwrap();
    }
    lib_volume_delete_with_narrative_hooks(
        v,
        LibVolumeDeleteReq {
            mode: None,
            ..group(s, b)
        },
        11,
        &[],
        &[&log],
    )
    .unwrap();
    assert_eq!(*log.0.borrow(), [NarrativeKind::Moved(vec![c])]);
}
// Nghiệm thu P-A60 ca 9.
fn rollback(case: u8) {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let log = Log::default();
    let h: &[&dyn NarrativeChangeHook] = &[&log, &Fail];
    if case == 2 {
        lib_volume_delete(v, group(s, b), 10).unwrap();
    }
    rejected(v, || match case {
        0 => lib_chapter_move_with_hooks(v, movement(s, c, None), 11, h).map(|_| ()),
        1 => archive_chapter(v, request(s, c), 11, h),
        _ => restore_volume(v, request(s, b), 11, &[], h),
    });
    assert_eq!(log.0.borrow().len(), 1);
}
#[test]
fn move_failure() {
    rollback(0)
}
#[test]
fn archive_failure() {
    rollback(1)
}
#[test]
fn restore_failure() {
    rollback(2)
}

// Nghiệm thu P-A60 ca 10, vế ẩn hồi quy, xanh trên mã cũ.
#[test]
fn search() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, c, _) = setup(v);
    let ctx = lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id;
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_info
                (singleton,vault_id,format_version,created_utc_ms,created_app_version)
             VALUES(1,?1,1,1,'test')",
            [Uuid::new_v4().as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let doc = chapters(v, s, None)[0].doc_id.unwrap();
    empty_items::chapters::save_chapter_content(
        v,
        s,
        doc,
        json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p1"},"content":[{"type":"text","text":"quỳnh"}]}]}),
    );
    let index = SearchIndex::bind(v, SearchProjectors::default()).unwrap();
    let limit = NonZeroU32::new(100).unwrap();
    let find = |now| {
        update_search_index(&index, limit, now).unwrap();
        search_query(
            v,
            SearchQueryReq {
                query: "quỳnh",
                scope: SearchScope::Context(ctx),
                limit,
                doc_kinds: None,
                sources: None,
            },
        )
        .unwrap()
        .hits
        .into_iter()
        .any(|h| h.source_id == doc.0)
    };
    assert!(find(10));
    archive_chapter(v, request(s, c), 11, &[]).unwrap();
    assert!(!find(12));
    let log = Log::default();
    restore_chapter(v, request(s, c), false, 13, &[&log]).unwrap();
    assert!(find(14));
    assert_eq!(*log.0.borrow(), [NarrativeKind::Restored(vec![c])]);
}

// Nghiệm thu P-A60 ca 11.
#[test]
fn package() {
    let t = TestVault::new();
    let (v, (s, b, c, original)) = empty_items::rebuild::restore_from_files(&t, |v| {
        let (s, b, c, _) = setup(v);
        let original = chapters(v, s, None);
        archive_chapter(v, request(s, c), 10, &[]).unwrap();
        lib_volume_delete(v, group(s, b), 11).unwrap();
        (s, b, c, original)
    });
    assert!(ids(&v, s).is_empty());
    let g = request(s, b);
    for _ in 0..2 {
        restore_volume(&v, g, 12, &[], &[]).unwrap();
    }
    assert!(!ids(&v, s).contains(&c));
    let r = request(s, c);
    restore_chapter(&v, r, false, 13, &[]).unwrap();
    assert_eq!(chapters(&v, s, None), original);
    history(&v, g.op_id, "volume_restore", None);
    history(&v, r.op_id, "chapter_restore", None);
}

// Nghiệm thu P-A60 ca 12.
pub(super) fn replay(v: &Vault, action: impl Fn() -> ResultOf) {
    action().unwrap();
    let before = snapshot(v);
    action().unwrap();
    assert_eq!(before, snapshot(v));
}
#[test]
fn retry() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let other = story(v);
    let a = request(s, c);
    let r = request(s, c);
    let g = group(s, b);
    let u = request(s, b);
    replay(v, || archive_chapter(v, a, 10, &[]));
    replay(v, || restore_chapter(v, r, false, 11, &[]));
    replay(v, || {
        lib_volume_delete_with_narrative_hooks(v, g, 12, &[], &[]).map(|_| ())
    });
    replay(v, || restore_volume(v, u, 13, &[], &[]));
    rejected(v, || restore_chapter(v, r, true, 11, &[]));
    rejected(v, || {
        archive_chapter(
            v,
            LifecycleReq {
                story_id: other,
                ..a
            },
            10,
            &[],
        )
    });
    rejected(v, || restore_chapter(v, a, false, 10, &[]));
}
#[test]
fn reused_move() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, c, _) = setup(v);
    let m = movement(s, c, None);
    lib_chapter_move(v, m, 9).unwrap();
    let r = LifecycleReq {
        op_id: m.op_id,
        ..request(s, c)
    };
    rejected(v, || archive_chapter(v, r, 10, &[]));
}
// Nghiệm thu P-A60 ca 3, tách nhánh phụ khỏi ca có hai vị trí.
fn side_context(case: u8) {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let ctx = lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id;
    let side = updates::inherited_branch(v, s, ctx, chapters(v, s, None)[0].doc_id.unwrap());
    let r = LifecycleReq {
        context_id: Some(side),
        ..request(s, c)
    };
    match case {
        0 => rejected(v, || archive_chapter(v, r, 10, &[])),
        1 => {
            archive_chapter(v, request(s, c), 10, &[]).unwrap();
            rejected(v, || restore_chapter(v, r, false, 11, &[]));
        }
        _ => {
            lib_volume_delete(v, group(s, b), 10).unwrap();
            rejected(v, || {
                restore_volume(
                    v,
                    LifecycleReq {
                        context_id: Some(side),
                        ..request(s, b)
                    },
                    11,
                    &[],
                    &[],
                )
            });
        }
    }
}
#[test]
fn side_archive() {
    side_context(0)
}
#[test]
fn side_restore() {
    side_context(1)
}
#[test]
fn side_volume() {
    side_context(2)
}
// Nghiệm thu P-A60 ca 12, từng lần đụng mã dời đều có đích hợp lệ.
#[test]
fn collision_chapter_restore() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, c, _) = setup(v);
    let m = movement(s, c, None);
    lib_chapter_move(v, m, 9).unwrap();
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    rejected(v, || {
        restore_chapter(
            v,
            LifecycleReq {
                op_id: m.op_id,
                ..request(s, c)
            },
            false,
            11,
            &[],
        )
    });
}
#[test]
fn collision_volume_restore() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let m = movement(s, c, None);
    lib_chapter_move(v, m, 9).unwrap();
    lib_volume_delete(v, group(s, b), 10).unwrap();
    rejected(v, || {
        restore_volume(
            v,
            LifecycleReq {
                op_id: m.op_id,
                ..request(s, b)
            },
            11,
            &[],
            &[],
        )
    });
}
#[test]
fn deletion_undo() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, _, _) = setup(v);
    let g = LibVolumeDeleteReq {
        mode: None,
        ..group(s, b)
    };
    lib_volume_delete(v, g, 10).unwrap();
    let r = request(s, b);
    undo_volume_delete(v, r.op_id, g.op_id, 11, &[]).unwrap();
    rejected(v, || restore_volume(v, r, 12, &[], &[]));
}

// Nghiệm thu P-A60 ca 12, đổi loại ngay trên đường gọi Quyển cũ.
#[test]
fn archive_is_not_delete() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, _, _) = setup(v);
    let g = group(s, b);
    lib_volume_delete(v, g, 10).unwrap();
    rejected(v, || {
        lib_volume_delete(v, LibVolumeDeleteReq { mode: None, ..g }, 11).map(|_| ())
    });
}

#[test]
fn collision_volume_archive() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let m = movement(s, c, None);
    lib_chapter_move(v, m, 10).unwrap();
    rejected(v, || {
        lib_volume_delete(
            v,
            LibVolumeDeleteReq {
                op_id: m.op_id,
                ..group(s, b)
            },
            11,
        )
        .map(|_| ())
    });
}

// Nghiệm thu P-A60 ca 12 kề bên, Quyển rỗng bị xóa ngay cả khi chọn Lưu trữ.
#[test]
fn empty_volume_replay() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let g = group(s, volume(v, s));
    replay(v, || {
        lib_volume_delete(v, g, 10).map(|result| assert!(!result.archived))
    });
    rejected(v, || {
        lib_volume_delete(v, LibVolumeDeleteReq { mode: None, ..g }, 11).map(|_| ())
    });
}

fn restored(v: &Vault, outside: bool) -> (LifecycleReq<ChapterId>, VolumeId, ChapterId, String) {
    let (s, b, c, d) = setup(v);
    let key = chapters(v, s, None)[0].sort_key.clone();
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    if outside {
        lib_volume_delete(v, group(s, b), 11).unwrap();
    }
    let r = request(s, c);
    restore_chapter(v, r, outside, 12, &[]).unwrap();
    (r, b, d, key)
}
fn archived_at(v: &Vault, c: ChapterId, b: Option<VolumeId>, key: String) {
    let row:(Option<[u8;16]>,String,String)=v.read(DbFile::Workspace,|db|Ok(db.query_row(
 "SELECT volume_id,sort_key,lifecycle FROM chapter_placements JOIN objects ON chapter_id=object_id WHERE chapter_id=?1",[c.to_bytes()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?)).unwrap();
    assert_eq!(row, (b.map(|id| id.to_bytes()), key, "archived".into()));
}

// Nghiệm thu P-A63 ca 1.
#[test]
fn undo_reopens() {
    let mut t = TestVault::new();
    let v = t.vault();
    let (s, b, c, _) = setup(v);
    let key = chapters(v, s, None)[0].sort_key.clone();
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    lib_volume_delete(t.reopen(), group(s, b), 11).unwrap();
    let r = request(s, c);
    restore_chapter(t.reopen(), r, true, 12, &[]).unwrap();
    let u = request(s, c);
    undo_restore_chapter(t.reopen(), u, r.op_id, 13, &[]).unwrap();
    let v = t.reopen();
    archived_at(v, c, Some(b), key.clone());
    history(v, u.op_id, "chapter_archive", Some(r.op_id));
    restore_volume(v, request(s, b), 14, &[], &[]).unwrap();
    restore_chapter(t.reopen(), request(s, c), false, 15, &[]).unwrap();
    let first = chapters(t.reopen(), s, Some(b)).remove(0);
    assert_eq!((first.chapter_id, first.sort_key), (c, key));
}
// Nghiệm thu P-A63 ca 2.
#[test]
fn undo_requires_permission_again() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, _, _, _) = restored(v, true);
    undo_restore_chapter(v, request(r.story_id, r.id), r.op_id, 13, &[]).unwrap();
    rejected(v, || {
        restore_chapter(v, request(r.story_id, r.id), false, 14, &[])
    });
}
// Nghiệm thu P-A63 ca 3, hồi quy, xanh trên mã cũ.
#[test]
fn undo_active_volume() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, b, _, key) = restored(v, false);
    undo_restore_chapter(v, request(r.story_id, r.id), r.op_id, 13, &[]).unwrap();
    archived_at(v, r.id, Some(b), key);
}
// Nghiệm thu P-A63 ca 4.
#[test]
fn undo_after_volume_restore() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, b, _, key) = restored(v, true);
    restore_volume(v, request(r.story_id, b), 13, &[], &[]).unwrap();
    undo_restore_chapter(v, request(r.story_id, r.id), r.op_id, 14, &[]).unwrap();
    archived_at(v, r.id, Some(b), key);
}
// Nghiệm thu P-A63 ca 5.
#[test]
fn undo_after_move() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let d = chapter(v, s, None);
    let b = volume(v, s);
    let c = chapter(v, s, Some(b));
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    lib_volume_delete(v, group(s, b), 11).unwrap();
    let r = request(s, c);
    restore_chapter(v, r, true, 12, &[]).unwrap();
    let mut m = movement(s, c, None);
    m.before_chapter_id = Some(d);
    lib_chapter_move(v, m, 13).unwrap();
    assert_eq!(chapters(v, s, None)[0].chapter_id, c);
    rejected(v, || {
        undo_restore_chapter(v, request(s, c), r.op_id, 14, &[])
    });
}
// Nghiệm thu P-A63 ca 6.
#[test]
fn undo_retry() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, _, _, _) = restored(v, true);
    let u = request(r.story_id, r.id);
    undo_restore_chapter(v, u, r.op_id, 13, &[]).unwrap();
    let before = snapshot(v);
    undo_restore_chapter(v, u, r.op_id, 14, &[&Fail]).unwrap();
    assert_eq!(before, snapshot(v));
    rejected(v, || {
        undo_restore_chapter(v, request(r.story_id, r.id), r.op_id, 15, &[])
    });
    rejected(v, || undo_restore_chapter(v, u, OpId::new(), 16, &[]));
    rejected(v, || archive_chapter(v, u, 17, &[]));
}
// Nghiệm thu P-A63 ca 7.
#[test]
fn undo_wrong_target() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, _, d, _) = restored(v, false);
    let s = r.story_id;
    let a = request(s, d);
    archive_chapter(v, a, 13, &[]).unwrap();
    let other = request(s, d);
    restore_chapter(v, other, false, 14, &[]).unwrap();
    for id in [OpId::new(), other.op_id, a.op_id] {
        rejected(v, || undo_restore_chapter(v, request(s, r.id), id, 15, &[]));
    }
}
// Nghiệm thu P-C33 dòng 8 (P-A63 ca 7): lượt khôi phục có trỏ về lượt lưu trữ của cùng Chương,
// nên nhận nhầm lượt gốc là hoàn tác được. Ca trên chỉ thử lượt của Chương khác.
#[test]
fn undo_refuses_the_original_archive_of_the_same_chapter() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, c, _) = setup(v);
    let archived = request(s, c);
    archive_chapter(v, archived, 10, &[]).unwrap();
    restore_chapter(v, request(s, c), false, 11, &[]).unwrap();
    rejected(v, || {
        undo_restore_chapter(v, request(s, c), archived.op_id, 12, &[])
    });
}
// Nghiệm thu P-A63 ca 8.
#[test]
fn undo_hook() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, b, _, key) = restored(v, true);
    let u = request(r.story_id, r.id);
    let log = Log::default();
    rejected(v, || {
        undo_restore_chapter(v, u, r.op_id, 13, &[&log, &Fail])
    });
    assert_eq!(log.0.take(), [NarrativeKind::Archived(vec![r.id])]);
    undo_restore_chapter(v, u, r.op_id, 14, &[&log]).unwrap();
    assert_eq!(log.0.take(), [NarrativeKind::Archived(vec![r.id])]);
    archived_at(v, r.id, Some(b), key);
}
// Nghiệm thu P-A63 ca 9, hồi quy, xanh trên mã cũ.
#[test]
fn undo_in_reverse() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, c, d) = setup(v);
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    lib_volume_delete(v, group(s, b), 11).unwrap();
    restore_volume(v, request(s, b), 12, &[], &[]).unwrap();
    let r = request(s, c);
    restore_chapter(v, r, false, 13, &[]).unwrap();
    undo_restore_chapter(v, request(s, c), r.op_id, 14, &[]).unwrap();
    lib_volume_delete(v, group(s, b), 15).unwrap();
    restore_volume(v, request(s, b), 16, &[], &[]).unwrap();
    assert_eq!(
        chapters(v, s, None)
            .iter()
            .map(|x| x.chapter_id)
            .collect::<Vec<_>>(),
        [d]
    );
    restore_chapter(v, request(s, c), false, 17, &[]).unwrap();
}
// Nghiệm thu P-A63 bất biến 2, hai lượt cùng mốc giờ.
#[test]
fn undo_stale_restore() {
    let t = TestVault::new();
    let v = t.vault();
    let (r, _, _, _) = restored(v, true);
    let s = r.story_id;
    archive_chapter(v, request(s, r.id), 12, &[]).unwrap();
    restore_chapter(v, request(s, r.id), false, 12, &[]).unwrap();
    rejected(v, || {
        undo_restore_chapter(v, request(s, r.id), r.op_id, 13, &[])
    });
}
// Nghiệm thu P-A63 bất biến 3, hồi quy, xanh trên mã cũ.
#[test]
fn undo_missing_volume() {
    for outside in [false, true] {
        let t = TestVault::new();
        let v = t.vault();
        let (r, b, _, key) = restored(v, outside);
        let s = r.story_id;
        if outside {
            restore_volume(v, request(s, b), 13, &[], &[]).unwrap();
        }
        lib_volume_delete(
            v,
            LibVolumeDeleteReq {
                mode: None,
                ..group(s, b)
            },
            14,
        )
        .unwrap();
        undo_restore_chapter(v, request(s, r.id), r.op_id, 15, &[]).unwrap();
        archived_at(v, r.id, None, key);
    }
}
// Nghiệm thu P-A63 bất biến 2, cờ đặt ngoài bị bỏ qua khi Quyển đang dùng.
#[test]
fn undo_changed_volume() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, _, c) = setup(v);
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    let r = request(s, c);
    restore_chapter(v, r, true, 11, &[]).unwrap();
    let old = chapters(v, s, Some(b))[1].sort_key.clone();
    lib_chapter_move(v, movement(s, c, None), 12).unwrap();
    assert_eq!(chapters(v, s, None)[1].sort_key, old);
    rejected(v, || {
        undo_restore_chapter(v, request(s, c), r.op_id, 13, &[])
    });
}
