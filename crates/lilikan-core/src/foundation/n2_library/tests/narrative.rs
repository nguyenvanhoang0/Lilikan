use super::*;
use crate::{
    common::{error::AppError, id::ContextId},
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive, restore},
        n5_search::{
            SearchIndex, SearchProjectors, SearchQueryReq, SearchScope, search_query,
            update_search_index,
        },
    },
};
use rusqlite::Transaction;
use std::{cell::RefCell, num::NonZeroU32};
type ResultOf<T = ()> = Result<T, AppError>;

// OLD
#[derive(Clone, Copy)]
struct LifecycleReq<T> {
    op_id: OpId,
    story_id: StoryId,
    context_id: Option<ContextId>,
    id: T,
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum NarrativeKind {
    Moved(ChapterId),
    Archived(Vec<ChapterId>),
    Restored(Vec<ChapterId>),
}
struct NarrativeChange {
    op_id: OpId,
    story_id: StoryId,
    context_id: ContextId,
    now: i64,
    kind: NarrativeKind,
}
trait NarrativeChangeHook {
    fn apply(&self, tx: &Transaction<'_>, change: &NarrativeChange) -> ResultOf;
}
type Hooks<'a> = &'a [&'a dyn NarrativeChangeHook];
fn old(v: &Vault, id: Uuid, op_id: OpId, back: bool) -> ResultOf {
    v.write(DbFile::Workspace, |tx| {
        let req = ArchiveOperation {
            op_id,
            root_object_id: id,
            reason: None,
            now: 10,
        };
        if back {
            restore(tx, &req, |_, _| Ok(()))
        } else {
            archive(tx, &req, &[])
        }
    })
}
fn archive_chapter(v: &Vault, r: LifecycleReq<ChapterId>, _: i64, _: Hooks) -> ResultOf {
    old(v, r.id.0, r.op_id, false)
}
fn restore_chapter(v: &Vault, r: LifecycleReq<ChapterId>, _: bool, _: i64, _: Hooks) -> ResultOf {
    old(v, r.id.0, r.op_id, true)
}
fn restore_volume(v: &Vault, r: LifecycleReq<VolumeId>, _: i64, _: Hooks) -> ResultOf {
    old(v, r.id.0, r.op_id, true)
}
fn lib_chapter_move_with_hooks(
    v: &Vault,
    r: LibChapterMoveReq,
    t: i64,
    _: Hooks,
) -> ResultOf<LibChapterMoveRes> {
    lib_chapter_move(v, r, t)
}
fn lib_volume_delete_with_narrative_hooks(
    v: &Vault,
    r: LibVolumeDeleteReq,
    t: i64,
    h: &[&dyn VolumeLifecycleHook],
    _: Hooks,
) -> ResultOf<LibVolumeDeleteRes> {
    lib_volume_delete_with_hooks(v, r, t, h)
}
// END
fn request<T>(story_id: StoryId, id: T) -> LifecycleReq<T> {
    LifecycleReq {
        story_id,
        id,
        op_id: OpId::new(),
        context_id: None,
    }
}
fn group(story_id: StoryId, volume_id: VolumeId) -> LibVolumeDeleteReq {
    LibVolumeDeleteReq {
        story_id,
        volume_id,
        op_id: OpId::new(),
        context_id: None,
        mode: Some(VolumeDeleteMode::Archive),
    }
}
fn setup(v: &Vault) -> (StoryId, VolumeId, ChapterId, ChapterId) {
    let s = story(v);
    let b = volume(v, s);
    (s, b, chapter(v, s, Some(b)), chapter(v, s, Some(b)))
}
fn movement(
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
fn history(v: &Vault, op: OpId, kind: &str, undo: Option<OpId>) {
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
fn snapshot(v: &Vault) -> Vec<Vec<Vec<rusqlite::types::Value>>> {
    v.read(DbFile::Workspace, |db| {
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
    })
    .unwrap()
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
        restore_volume(t.reopen(), request(s, b), 14, &[]).unwrap();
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
    let (s, b, c, _) = setup(v);
    let ctx = lib_story_get(v, LibStoryGetReq { story_id: s })
        .unwrap()
        .context_id;
    let side = updates::inherited_branch(v, s, ctx, chapters(v, s, None)[0].doc_id.unwrap());
    v.write(DbFile::Workspace,|tx|{tx.execute("INSERT INTO chapter_placements SELECT ?1,chapter_id,story_id,volume_id,sort_key FROM chapter_placements WHERE chapter_id=?2",params![side.to_bytes(),c.to_bytes()])?;Ok(())}).unwrap();
    rejected(v, || archive_chapter(v, request(s, c), 10, &[]));
    let r = LifecycleReq {
        context_id: Some(side),
        ..request(s, c)
    };
    rejected(v, || archive_chapter(v, r, 10, &[]));
    rejected(v, || restore_chapter(v, r, false, 10, &[]));
    rejected(v, || {
        restore_volume(
            v,
            LifecycleReq {
                context_id: Some(side),
                ..request(s, b)
            },
            10,
            &[],
        )
    });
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
    restore_volume(v, r, 12, &[]).unwrap();
    assert_eq!(ids(v, s), [d]);
    history(v, r.op_id, "volume_restore", Some(g.op_id));
}
fn ids(v: &Vault, s: StoryId) -> Vec<ChapterId> {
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
struct Log(RefCell<Vec<NarrativeKind>>);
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
            NarrativeKind::Moved(id) => assert_eq!(visible.last(), Some(id)),
            NarrativeKind::Archived(ids) => assert!(ids.iter().all(|id| !visible.contains(id))),
            NarrativeKind::Restored(ids) => assert!(ids.iter().all(|id| visible.contains(id))),
        }
        self.0.borrow_mut().push(change.kind.clone());
        Ok(())
    }
}
struct Fail;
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
    archive_chapter(v, request(s, d), 11, h).unwrap();
    restore_chapter(v, request(s, d), false, 12, h).unwrap();
    archive_chapter(v, request(s, d), 13, &[]).unwrap();
    lib_volume_delete_with_narrative_hooks(v, group(s, b), 14, &[], h).unwrap();
    restore_volume(v, request(s, b), 15, h).unwrap();
    assert_eq!(
        *log.0.borrow(),
        [
            Moved(c),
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
    restore_volume(v, r, 11, &[&Fail]).unwrap();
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
    assert_eq!(*log.0.borrow(), [NarrativeKind::Moved(c)]);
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
        _ => restore_volume(v, request(s, b), 11, h),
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
    v.write(DbFile::Workspace,|tx|{tx.execute("INSERT INTO vault_info(singleton,vault_id,format_version,created_utc_ms,created_app_version) VALUES(1,?1,1,1,'test')",[Uuid::new_v4().as_bytes()])?;Ok(())}).unwrap();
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
                query: "quỳnh".into(),
                scope: SearchScope::Context(ctx),
                limit,
                doc_kinds: None,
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
        restore_volume(&v, g, 12, &[]).unwrap();
    }
    assert!(!ids(&v, s).contains(&c));
    let r = request(s, c);
    restore_chapter(&v, r, false, 13, &[]).unwrap();
    assert_eq!(chapters(&v, s, None), original);
    history(&v, g.op_id, "volume_restore", None);
    history(&v, r.op_id, "chapter_restore", None);
}

// Nghiệm thu P-A60 ca 12.
fn replay(v: &Vault, action: impl Fn() -> ResultOf) {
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
    replay(v, || restore_volume(v, u, 13, &[]));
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
    let (s, b, c, d) = setup(v);
    let m = movement(s, c, None);
    lib_chapter_move(v, m, 9).unwrap();
    let r = LifecycleReq {
        op_id: m.op_id,
        ..request(s, c)
    };
    rejected(v, || archive_chapter(v, r, 10, &[]));
    archive_chapter(v, request(s, c), 10, &[]).unwrap();
    rejected(v, || restore_chapter(v, r, false, 11, &[]));
    lib_volume_delete(v, group(s, b), 12).unwrap();
    assert!(!ids(v, s).contains(&d));
    rejected(v, || {
        restore_volume(
            v,
            LifecycleReq {
                op_id: m.op_id,
                ..request(s, b)
            },
            13,
            &[],
        )
    });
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
    rejected(v, || restore_volume(v, r, 12, &[]));
}
