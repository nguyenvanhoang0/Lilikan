// Nghiệm thu P-A74: dùng chung dữ liệu và ảnh chụp P-A66.
use super::*;
use crate::foundation::n2_library::*;
pub(super) type ResultOp = Result<(), AppError>;
fn put(v: &Vault, e: &Editor, id: Uuid, op: OpId, undo: Option<OpId>) -> ResultOp {
    vault_archive(
        v,
        e,
        VaultArchiveReq {
            object_id: id,
            op_id: op,
            undo_of_op_id: undo,
            hide_turns: None,
        },
        10,
        &[],
        &[],
    )
    .map(|_| ())
}
pub(in crate::foundation::n2_library::tests) fn get(
    v: &Vault,
    id: Uuid,
    op: OpId,
    outside: bool,
) -> ResultOp {
    vault_restore(
        v,
        VaultRestoreReq {
            object_id: id,
            op_id: op,
            outside_volume: outside,
        },
        12,
        &[],
        &[],
    )
    .map(|_| ())
}
pub(super) fn save(v: &Vault, id: Uuid) -> ResultOp {
    put(v, &Editor::new(v.clone()), id, OpId::new(), None)
}
pub(in crate::foundation::n2_library::tests) fn back(v: &Vault, id: Uuid) -> ResultOp {
    get(v, id, OpId::new(), false)
}
fn setup(v: &Vault) -> (StoryId, ContextId, VolumeId, Uuid) {
    let s = story(v);
    let c = main_context(v, s);
    let b = volume(v, s);
    (s, c, b, create_draft(v, c, Some(b), "Cửa sông").0)
}
pub(in crate::foundation::n2_library::tests) fn group(v: &Vault, s: StoryId, b: VolumeId) {
    lib_volume_delete(v, delete_req(s, b, Some(VolumeDeleteMode::Archive)), 10).unwrap();
}
pub(super) fn status(v: &Vault, id: Uuid) -> String {
    v.read_object(id).unwrap().unwrap().lifecycle
}
pub(super) fn rejects(v: &Vault, code: &str, f: impl FnOnce() -> ResultOp) {
    let before = table_snapshot(v);
    let err = f().unwrap_err();
    assert_eq!(err.code, code);
    if code == "input.invalid" {
        assert_eq!(err.fields.unwrap()[0].field, "object_id");
    }
    assert_eq!(before, table_snapshot(v));
}
// Hồi quy, xanh trên mã cũ ở N1: các ca 2, 5, 6, 10, 14 và 15.

#[test]
fn locations_02() {
    let t = TestVault::new();
    let v = t.vault();
    let (_, c, b, _) = setup(v);
    for (ctx, vol) in [(library_context(v), None), (c, None), (c, Some(b))] {
        let d = create_draft(v, ctx, vol, "A");
        let resume = save_draft_with_resume(v, ctx, d, "Bản thảo giữ nguyên");
        read_anchor(v, ctx, d);
        let old = draft_placement(v, ctx, d);
        let snapshot = doc_snapshot(v, ctx, d);
        let unchanged = || {
            assert_eq!(doc_snapshot(v, ctx, d), snapshot);
            assert_eq!(draft_placement(v, ctx, d), old);
            let point = v.read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT version_id,revision_id,scroll_ratio FROM local_resume_points
                     WHERE doc_id=?1 AND context_id=?2 AND workspace_key='pane-draft' AND resume_kind='doc'",
                    params![d.to_bytes(), ctx.to_bytes()],
                    |r| Ok((
                        r.get::<_, [u8; 16]>(0)?,
                        r.get::<_, [u8; 16]>(1)?,
                        r.get::<_, Option<f64>>(2)?,
                    )),
                )?)
            }).unwrap();
            assert_eq!(
                point,
                (
                    resume.version_id.into_bytes(),
                    resume.revision_id.into_bytes(),
                    resume.scroll_ratio
                )
            );
        };
        save(v, d.0).unwrap();
        assert_eq!(status(v, d.0), "archived");
        unchanged();
        get(v, d.0, OpId::new(), true).unwrap();
        unchanged();
    }
}
fn outside_case(ch: bool) {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, b, d) = setup(v);
    let id = if ch { chapter(v, s, Some(b)).0 } else { d };
    let pos = || {
        v.read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                if ch {
                    "SELECT volume_id,sort_key FROM chapter_placements WHERE chapter_id=?1"
                } else {
                    "SELECT volume_id,sort_key FROM doc_placements WHERE doc_id=?1"
                },
                [id.as_bytes()],
                |r| Ok((r.get::<_, Option<[u8; 16]>>(0)?, r.get::<_, String>(1)?)),
            )?)
        })
        .unwrap()
    };
    let old = pos();
    save(v, id).unwrap();
    group(v, s, b);
    rejects(v, "conflict.state", || back(v, id));
    let r = OpId::new();
    get(v, id, r, true).unwrap();
    assert_eq!(pos(), (None, old.1.clone()));
    put(v, &Editor::new(v.clone()), id, OpId::new(), Some(r)).unwrap();
    assert_eq!(pos(), old);
    assert_eq!(status(v, id), "archived");
    assert_eq!(main_context(v, s), c);
}

#[test]
fn draft_03() {
    outside_case(false)
}

#[test]
fn chapter_04() {
    outside_case(true)
}

#[test]
fn grouped_05() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, b, d) = setup(v);
    let h = chapter(v, s, Some(b));
    group(v, s, b);
    for id in [h.0, d] {
        for flag in [true, false] {
            rejects(v, "conflict.state", || get(v, id, OpId::new(), flag));
        }
    }
}

#[test]
fn volume_06() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, b, d) = setup(v);
    let h = chapter(v, s, Some(b));
    save(v, d).unwrap();
    group(v, s, b);
    back(v, b.0).unwrap();
    assert_eq!(status(v, h.0), "active");
    assert_eq!(status(v, d), "archived");
}

#[test]
fn editing_07() {
    let t = TestVault::new();
    let v = t.vault();
    let (_, context_id, _, d) = setup(v);
    let e = Editor::new(v.clone());
    let _token = e
        .acquire_edit_rights(
            DocTarget {
                context_id,
                doc_id: DocId(d),
            },
            "pane",
        )
        .unwrap();
    rejects(v, "conflict.edit_rights", || {
        put(v, &e, d, OpId::new(), None)
    });
}

#[test]
fn invalid_docs_08() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, context_id, _, _) = setup(v);
    let h = chapter(v, s, None);
    let body = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT doc_id FROM chapter_docs WHERE chapter_id=?1",
                [h.to_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let other = Editor::new(v.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "outline".into(),
            doc_kind: DocKind::Outline,
            language_tag: "vi".into(),
        })
        .unwrap();
    for id in [body, other.doc_id.0] {
        rejects(v, "input.invalid", || save(v, id));
        rejects(v, "input.invalid", || back(v, id));
    }
}

#[test]
fn states_10() {
    let t = TestVault::new();
    let v = t.vault();
    let (_, _, _, d) = setup(v);
    rejects(v, "conflict.state", || back(v, d));
    save(v, d).unwrap();
    rejects(v, "notfound.archived", || save(v, d));
    rejects(v, "notfound.object", || back(v, Uuid::new_v4()));
    rejects(v, "notfound.object", || save(v, Uuid::new_v4()));
}

#[test]
fn backup_14() {
    let t = TestVault::new();
    let (v, d) = restore_from_files(&t, |v| {
        let (_, _, _, d) = setup(v);
        save(v, d).unwrap();
        d
    });
    assert_eq!(status(&v, d), "archived");
    back(&v, d).unwrap();
    assert_eq!(status(&v, d), "active");
}

#[test]
fn search_15() {
    use crate::foundation::n5_search::*;
    let t = TestVault::new();
    let v = t.vault();
    let (_, c, _, d) = setup(v);
    v.write(DbFile::Workspace, |tx| {
tx.execute(
            "INSERT INTO vault_info(singleton,vault_id,format_version,created_utc_ms,created_app_version)
             VALUES(1,?1,1,1,?2)",
            params![Uuid::new_v4().as_bytes(),env!("CARGO_PKG_VERSION")])?;
        Ok(())
    }).unwrap();
    let index = SearchIndex::bind(v, SearchProjectors::default()).unwrap();
    save_draft_with_resume(v, c, DocId(d), "sôngbiển");
    let hits = || {
        update_search_index(&index, 200.try_into().unwrap(), 30).unwrap();
        assert!(!search_status(v).unwrap().updating);
        search_query(
            v,
            SearchQueryReq {
                scope: SearchScope::Context(c),
                query: "sôngbiển",
                limit: 10.try_into().unwrap(),
                doc_kinds: None,
                sources: None,
            },
        )
        .unwrap()
        .hits
        .len()
    };
    assert_eq!(hits(), 1);
    save(v, d).unwrap();
    assert_eq!(hits(), 0);
    back(v, d).unwrap();
    assert_eq!(hits(), 1);
}

#[test]
fn replay() {
    let mut t = TestVault::new();
    let v = t.vault();
    let (_, _, b, d) = setup(v);
    let a = OpId::new();
    let r = OpId::new();
    let u = OpId::new();
    let send = |v: &Vault, op, undo| put(v, &Editor::new(v.clone()), d, op, undo);
    send(v, a, None).unwrap();
    let v = t.reopen();
    send(v, a, None).unwrap();
    rejects(v, "conflict.state", || send(v, a, Some(r)));
    get(v, d, r, false).unwrap();
    send(v, u, Some(r)).unwrap();
    let v = t.reopen();
    let before = table_snapshot(v);
    send(v, u, Some(r)).unwrap();
    assert_eq!(table_snapshot(v), before);
    rejects(v, "conflict.state", || send(v, u, None));
    rejects(v, "conflict.state", || send(v, u, Some(OpId::new())));
    rejects(v, "conflict.state", || get(v, b.0, u, false));
    rejects(v, "conflict.state", || get(v, d, u, false));
}

#[test]
fn rollback() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, b, d) = setup(v);
    save(v, d).unwrap();
    group(v, s, b);
    v.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "CREATE TRIGGER stop_move AFTER UPDATE OF volume_id ON doc_placements
             WHEN NEW.volume_id IS NULL BEGIN
             SELECT RAISE(ABORT,'stop_move'); END;",
        )?;
        Ok(())
    })
    .unwrap();
    let before = table_snapshot(v);
    assert!(get(v, d, OpId::new(), true).is_err());
    assert_eq!(before, table_snapshot(v));
}
fn archived_object(tx: &Transaction<'_>, s: StoryId, kind: &str) -> Result<Uuid, AppError> {
    archived_object_as(tx, s, kind, Uuid::new_v4())
}

fn archived_object_as(
    tx: &Transaction<'_>,
    s: StoryId,
    kind: &str,
    id: Uuid,
) -> Result<Uuid, AppError> {
    crate::foundation::n1_vault::object_registry::create_object(tx, id, kind, Some(s.0), 1)?;
    archive(
        tx,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: id,
            reason: None,
            now: 10,
        },
        &[],
    )?;
    Ok(id)
}

fn modules(v: &Vault, s: StoryId) -> Vec<Uuid> {
    v.write(DbFile::Workspace, |tx| {
        ["wiki_profile", "idea", "tl_scene"]
            .into_iter()
            .map(|kind| archived_object(tx, s, kind))
            .collect()
    })
    .unwrap()
}

#[test]
fn wrong_kind_09() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, b, _) = setup(v);
    rejects(v, "input.invalid", || save(v, b.0));
    for id in modules(v, s) {
        rejects(v, "input.invalid", || save(v, id));
        rejects(v, "input.invalid", || back(v, id));
    }
}

#[test]
fn moved_again() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, b, d) = setup(v);
    save(v, d).unwrap();
    group(v, s, b);
    let r = OpId::new();
    get(v, d, r, true).unwrap();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE doc_placements SET sort_key=sort_key||'Z' WHERE doc_id=?1",
            [d.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    rejects(v, "conflict.state", || {
        put(v, &Editor::new(v.clone()), d, OpId::new(), Some(r))
    });
}

#[test]
fn replay_wrong_restore() {
    let mut t = TestVault::new();
    let v = t.vault();
    let (_, _, _, d) = setup(v);
    save(v, d).unwrap();
    let old = OpId::new();
    get(v, d, old, false).unwrap();
    save(v, d).unwrap();
    let r = OpId::new();
    get(v, d, r, false).unwrap();
    let u = OpId::new();
    put(v, &Editor::new(v.clone()), d, u, Some(r)).unwrap();
    let v = t.reopen();
    rejects(v, "conflict.state", || {
        put(v, &Editor::new(v.clone()), d, u, Some(old))
    });
}

#[test]
fn replay_as_regular() {
    let mut t = TestVault::new();
    let v = t.vault();
    let (_, _, _, d) = setup(v);
    save(v, d).unwrap();
    let r = OpId::new();
    get(v, d, r, false).unwrap();
    let u = OpId::new();
    put(v, &Editor::new(v.clone()), d, u, Some(r)).unwrap();
    let v = t.reopen();
    rejects(v, "conflict.state", || {
        put(v, &Editor::new(v.clone()), d, u, None)
    });
}
fn list(v: &Vault, req: Value) -> VaultArchiveListRes {
    vault_archive_list(v, serde_json::from_value(req).unwrap(), &[]).unwrap()
}

#[test]
fn reopen_01() {
    let mut t = TestVault::new();
    let v = t.vault();
    let (s, c, b, d) = setup(v);
    let h = chapter(v, s, Some(b));
    save(v, h.0).unwrap();
    save(t.reopen(), d).unwrap();
    let v = t.reopen();
    let rows = list(v, json!({"limit":24})).items;
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row.archived_utc_ms, 10);
        assert_eq!(row.volume.unwrap().volume_id, b);
        assert_eq!(row.root_id, row.object_id);
    }
    back(v, d).unwrap();
    assert_eq!(draft_placement(t.reopen(), c, DocId(d)).unwrap().0, Some(b));
}
struct Names(&'static str, ContextId);
impl ReviewTargetNames for Names {
    fn kind(&self) -> &str {
        self.0
    }
    fn titles(
        &self,
        _: &rusqlite::Connection,
        targets: &[ReviewTarget],
    ) -> Result<ReviewTitles, AppError> {
        assert!(targets.iter().all(|t| t.0 == Some(self.1)));
        Ok(targets.iter().map(|t| (*t, self.0.to_owned())).collect())
    }
}

#[test]
fn names_11_13() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, b, d) = setup(v);
    let a = chapter(v, s, Some(b));
    let h = chapter(v, s, Some(b));
    save(v, d).unwrap();
    group(v, s, b);
    let ids = modules(v, s);
    let names = [
        Names("wiki_profile", c),
        Names("idea", c),
        Names("tl_scene", c),
    ];
    let sources: Vec<&dyn ReviewTargetNames> = names.iter().map(|n| n as _).collect();
    let read = |req| vault_archive_list(v, serde_json::from_value(req).unwrap(), &sources).unwrap();
    let page = read(json!({"limit":20}));
    assert_eq!(page.items.len(), 7);
    let grouped: Vec<_> = page
        .items
        .iter()
        .filter(|i| i.root_id == b.0)
        .map(|i| i.object_id)
        .collect();
    assert_eq!(grouped, [b.0, a.0, h.0]);
    let data = json!(page);
    let ch = data["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["object_id"] == json!(h))
        .unwrap();
    // Chương thứ hai của lượt mang số 2 (P-E20).
    assert_eq!(ch["number"], 2);
    assert_eq!(ch["volume"]["number"], 1);
    assert_eq!(page.counts.iter().map(|c| c.count).sum::<i64>(), 7);
    for (id, n) in ids.iter().zip(names.iter()) {
        assert_eq!(
            page.items
                .iter()
                .find(|i| i.object_id == *id)
                .unwrap()
                .title,
            n.0
        );
    }
    for id in [a.0, h.0] {
        let row = page.items.iter().find(|i| i.object_id == id).unwrap();
        assert_eq!(row.root_id, b.0);
        assert_eq!(row.attached.as_ref().unwrap().docs, 1);
    }
    let filtered = read(json!({"limit":1,"item_kinds":["doc"],"scope_id":s}));
    assert_eq!(filtered.items[0].title, "Cửa sông");
    assert_eq!(filtered.items[0].root_id, d);
    assert_eq!(filtered.counts.len(), 6);
    assert!(
        read(json!({"limit":1,"scope_id":Uuid::new_v4()}))
            .items
            .is_empty()
    );
}

#[test]
fn pages_12() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, b, d) = setup(v);
    let later = create_draft(v, c, Some(b), "Bản sau").0;
    let h = chapter(v, s, Some(b));
    group(v, s, b);
    let mut ids = vec![b.0, d, h.0, later];
    v.write(DbFile::Workspace, |tx| {
        // ID nhỏ nhất nên luôn là hàng đầu, và chưa có tên như các hàng khác: trang nào cũng phải đọc dòng đầu. Để ID
        // ngẫu nhiên thì có lượt Quyển đứng đầu, trang một hàng ít hơn ba câu SQL (P-C48, ca 5).
        ids.push(archived_object_as(tx, s, "doc", Uuid::from_u128(1))?);
        for _ in 5..1000 {
            ids.push(archived_object(tx, s, "doc")?);
        }
        Ok(())
    })
    .unwrap();
    ids.sort_by_key(|id| {
        if *id == h.0 {
            (b.0, 1)
        } else if *id == d {
            (b.0, 2)
        } else if *id == later {
            (b.0, 3)
        } else {
            (*id, 0)
        }
    });
    let mut seen = vec![];
    let mut after = Value::Null;
    let split = ids
        .iter()
        .position(|id| [b.0, d, h.0].contains(id))
        .unwrap()
        + 1;
    loop {
        let limit = if seen.len() < split {
            (split - seen.len()).min(200)
        } else {
            200
        };
        let page = list(v, json!({"limit":limit,"after":after}));
        assert_eq!(page.counts.is_empty(), !seen.is_empty());
        if seen.len() + page.items.len() == split {
            assert_eq!(page.items.last().unwrap().object_id, b.0);
            assert_eq!(json!(page.next)["root_id"], json!(b));
        }
        for row in page.items {
            assert_eq!(
                row.root_id,
                if [h.0, d, later].contains(&row.object_id) {
                    b.0
                } else {
                    row.object_id
                }
            );
            seen.push(row.object_id);
        }
        assert!(seen.len() <= 1000);
        if page.next.is_none() {
            break;
        }
        after = json!(page.next);
    }
    assert_eq!(seen, ids);
    let count = |limit| {
        v.read(DbFile::Workspace, |conn| {
            let n = Arc::new(AtomicUsize::new(0));
            let calls = n.clone();
            conn.authorizer(Some(move |ctx: AuthContext<'_>| {
                if matches!(ctx.action, AuthAction::Select) {
                    calls.fetch_add(1, Ordering::Relaxed);
                }
                Authorization::Allow
            }))?;
            let page = crate::foundation::n2_library::archive_list::read_page(
                conn,
                serde_json::from_value(json!({"limit":limit})).unwrap(),
                &[],
            );
            conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
            assert_eq!(page?.items.len(), limit);
            Ok(n.load(Ordering::Relaxed))
        })
        .unwrap()
    };
    let one = count(1);
    assert!(one > 0);
    assert_eq!(one, count(200));
}

// B1: cùng Doc, dời trước lượt khôi phục vẫn hoàn tác được, dời sau thì không.
fn undo_across_move(move_first: bool, when: i64, in_volume: bool) {
    let t = TestVault::new();
    let v = t.vault();
    let (story_id, c, b, _) = setup(v);
    let from_context_id = library_context(v);
    let d = create_draft(v, from_context_id, None, "Bản thư viện");
    let editor = Editor::new(v.clone());
    let volume_id = in_volume.then_some(b);
    let relocate = || {
        lib_draft_move(
            &editor,
            LibDraftMoveReq {
                op_id: OpId::new(),
                doc_id: d,
                from_context_id,
                story_id,
                volume_id,
            },
            when,
            &[],
        )
        .unwrap();
        assert_eq!(draft_placement(v, c, d).unwrap().0, volume_id);
    };
    if move_first {
        relocate();
    }
    save(v, d.0).unwrap();
    let r = OpId::new();
    get(v, d.0, r, false).unwrap();
    let undo = || put(v, &editor, d.0, OpId::new(), Some(r));
    if move_first {
        undo().unwrap();
        assert_eq!(status(v, d.0), "archived");
    } else {
        relocate();
        rejects(v, "conflict.state", undo);
        assert_eq!(status(v, d.0), "active");
    }
}

#[test]
fn undo_after_library_move() {
    undo_across_move(false, 13, true);
}
#[test]
fn undo_after_move_same_time() {
    undo_across_move(false, 12, false);
}
#[test]
fn undo_after_move_clock_backwards() {
    undo_across_move(false, 11, true);
}
#[test]
fn undo_unchanged_after_earlier_move() {
    undo_across_move(true, 12, true);
}

#[test]
fn undo_after_conversion() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, context_id, b, id) = setup(v);
    save(v, id).unwrap();
    group(v, s, b);
    let r = OpId::new();
    get(v, id, r, true).unwrap();
    lib_draft_to_chapter(
        v,
        LibDraftToChapterReq {
            op_id: OpId::new(),
            context_id,
            doc_id: DocId(id),
            volume_id: None,
            after_chapter_id: None,
        },
        12,
    )
    .unwrap();
    rejects(v, "conflict.state", || {
        put(v, &Editor::new(v.clone()), id, OpId::new(), Some(r))
    });
}

#[test]
fn replay_outside_flag() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, b, id) = setup(v);
    save(v, id).unwrap();
    group(v, s, b);
    let r = OpId::new();
    get(v, id, r, true).unwrap();
    let before = table_snapshot(v);
    get(v, id, r, true).unwrap();
    assert_eq!(before, table_snapshot(v));
    rejects(v, "conflict.state", || get(v, id, r, false));
}

#[test]
fn active_numbering() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let first = volume(v, s);
    chapter(v, s, Some(first));
    let second = volume(v, s);
    let [a, b, c, d] = std::array::from_fn(|_| chapter(v, s, Some(second)));
    save(v, a.0).unwrap();
    group(v, s, first);
    save(v, d.0).unwrap();
    let number = || {
        let page = list(v, json!({"limit":20}));
        let item = page.items.iter().find(|i| i.object_id == d.0).unwrap();
        (item.number, item.volume.as_ref().unwrap().number)
    };
    assert_eq!(number(), (Some(3), 1));
    lib_chapter_move(
        v,
        LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: s,
            context_id: None,
            chapter_id: b,
            volume_id: Some(second),
            before_chapter_id: None,
        },
        14,
    )
    .unwrap();
    assert_eq!(number(), (Some(2), 1));
    assert_eq!(status(v, c.0), "active");
}

#[test]
fn failed_title_keeps_row() {
    struct Broken;
    impl ReviewTargetNames for Broken {
        fn kind(&self) -> &str {
            "wiki_profile"
        }
        fn titles(
            &self,
            _: &rusqlite::Connection,
            targets: &[ReviewTarget],
        ) -> Result<ReviewTitles, AppError> {
            assert_eq!(targets.len(), 1);
            Err(AppError::new("internal.bug"))
        }
    }
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let id = modules(v, s)[0];
    let page = vault_archive_list(
        v,
        serde_json::from_value(json!({"limit":10})).unwrap(),
        &[&Broken],
    )
    .unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].object_id, id);
    assert_eq!(page.items[0].title, "");
    assert_eq!(page.counts[0].count, 1);
}

mod doc;
mod preview;
