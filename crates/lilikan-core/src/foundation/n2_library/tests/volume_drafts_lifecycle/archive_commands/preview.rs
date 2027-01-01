// Nghiệm thu P-A83: số hỏi trước phải bằng điều lượt lưu trữ thật sự làm.
use super::*;

fn preview(v: &Vault, id: Uuid) -> Result<Value, AppError> {
    preview_with(v, id, &[])
}
fn preview_with(
    v: &Vault,
    id: Uuid,
    hooks: &[&dyn VolumeLifecycleHook],
) -> Result<Value, AppError> {
    vault_archive_preview(v, VaultArchivePreviewReq { object_id: id }, hooks).map(|r| json!(r))
}
fn code(v: &Vault, id: Uuid) -> String {
    preview(v, id).unwrap_err().code
}
/// Chuyển một bản thảo thành Doc thứ hai của Chương; app chưa có lệnh này.
fn add_doc(v: &Vault, c: ContextId, h: ChapterId, position: i64) -> DocId {
    let d = create_draft(v, c, None, "Phần sau");
    v.write(DbFile::Workspace, |tx| {
        tx.execute("DELETE FROM doc_placements WHERE doc_id=?1", [d.to_bytes()])?;
        tx.execute(
            "INSERT INTO chapter_docs(context_id,chapter_id,doc_id,role_code,position)
             VALUES (?1,?2,?3,'part',?4)",
            params![c.to_bytes(), h.to_bytes(), d.to_bytes(), position],
        )?;
        Ok(())
    })
    .unwrap();
    d
}
fn add_notes(v: &Vault, c: ContextId, h: ChapterId, count: usize) {
    v.write(DbFile::Workspace, |tx| {
        for _ in 0..count {
            tx.execute(
                "INSERT INTO chapter_notes(note_id,context_id,chapter_id,body,created_utc_ms,updated_utc_ms)
                 VALUES (?1,?2,?3,'Xem lại',4,4)",
                params![Uuid::new_v4().as_bytes(), c.to_bytes(), h.to_bytes()],
            )?;
        }
        Ok(())
    })
    .unwrap();
}
fn add_version(v: &Vault, s: StoryId, d: DocId) {
    v.write(DbFile::Workspace, |tx| {
        let id = Uuid::new_v4();
        crate::foundation::n1_vault::object_registry::create_object(
            tx,
            id,
            "doc_version",
            Some(s.0),
            4,
        )?;
        tx.execute(
            "INSERT INTO doc_versions(version_id,doc_id,version_no,created_utc_ms)
             SELECT ?1,?2,max(version_no)+1,4 FROM doc_versions WHERE doc_id=?2",
            params![id.as_bytes(), d.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
}
fn main_doc(v: &Vault, h: ChapterId) -> DocId {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT doc_id FROM chapter_docs WHERE chapter_id=?1 AND role_code='main'",
            [h.to_bytes()],
            |r| r.get(0).map(DocId::from_bytes),
        )?)
    })
    .unwrap()
}
fn rename(v: &Vault, sql: &str, id: Uuid) {
    v.write(DbFile::Workspace, |tx| {
        tx.execute(sql, [id.as_bytes()])?;
        Ok(())
    })
    .unwrap();
}
/// Dòng của mục ở trang Lưu trữ.
fn stored(v: &Vault, id: Uuid) -> Value {
    json!(list(v, json!({"limit":200})))["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["object_id"] == json!(id))
        .unwrap()
        .clone()
}

#[test]
fn a_new_chapter_carries_only_its_main_doc() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let h = chapter(v, s, None);
    let expected = |versions, number| {
        json!({"item_kind":"chapter","title":"","number":number,
               "attached":{"docs":1,"notes":0,"versions":versions},"extra":false})
    };
    assert_eq!(preview(v, h.0).unwrap(), expected(1, 1));
    // Nhiều phiên bản của bài chính không phải thứ cần hỏi trước.
    add_version(v, s, main_doc(v, h));
    assert_eq!(preview(v, h.0).unwrap(), expected(2, 1));
}

#[test]
fn chapter_numbers_match_the_archive_page() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let c = main_context(v, s);
    let gone = chapter(v, s, None);
    let notes_only = chapter(v, s, None);
    let both = chapter(v, s, None);
    save(v, gone.0).unwrap();
    add_notes(v, c, notes_only, 1);
    add_version(v, s, add_doc(v, c, both, 1));
    add_notes(v, c, both, 3);
    rename(
        v,
        "UPDATE chapters SET title='Bến cũ' WHERE chapter_id=?1",
        both.0,
    );
    // Chương đã ở Lưu trữ không còn chiếm số.
    let first = preview(v, notes_only.0).unwrap();
    assert_eq!(first["number"], 1);
    assert_eq!(first["extra"], true);
    let before = table_snapshot(v);
    let second = preview(v, both.0).unwrap();
    assert_eq!(table_snapshot(v), before);
    assert_eq!(
        second,
        json!({"item_kind":"chapter","title":"Bến cũ","number":2,
               "attached":{"docs":2,"notes":3,"versions":3},"extra":true})
    );
    save(v, both.0).unwrap();
    let row = stored(v, both.0);
    assert_eq!(row["attached"], second["attached"]);
    assert_eq!(row["number"], second["number"]);
    assert_eq!(row["title"], second["title"]);
}

#[test]
fn volume_counts_exactly_what_goes_with_it() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, b, alone) = setup(v);
    let gone = chapter(v, s, Some(b));
    add_notes(v, c, gone, 7);
    let a = chapter(v, s, Some(b));
    add_notes(v, c, a, 2);
    let h = chapter(v, s, Some(b));
    add_doc(v, c, h, 1);
    let outside = chapter(v, s, None);
    add_notes(v, c, outside, 5);
    let kept = create_draft(v, c, Some(b), "Đi cùng");
    add_version(v, s, kept);
    save(v, gone.0).unwrap();
    save(v, alone).unwrap();
    rename(
        v,
        "UPDATE volumes SET title='Mùa nước' WHERE volume_id=?1",
        b.0,
    );
    let seen = preview(v, b.0).unwrap();
    assert_eq!(
        seen,
        json!({"item_kind":"volume","title":"Mùa nước","chapters":2,"drafts":1,
               "attached":{"docs":3,"notes":2,"versions":3},"outcome":"archive"})
    );
    group(v, s, b);
    let page = list(v, json!({"limit":200}));
    let with = |kind: &str| {
        page.items
            .iter()
            .filter(|i| i.root_id == b.0 && i.item_kind == kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(json!(with("chapter").len()), seen["chapters"]);
    assert_eq!(json!(with("doc").len()), seen["drafts"]);
    let total = |f: fn(&ArchiveAttached) -> i64| -> i64 {
        with("chapter")
            .iter()
            .map(|i| f(i.attached.as_ref().unwrap()))
            .sum()
    };
    assert_eq!(
        json!({"docs":total(|a| a.docs),"notes":total(|a| a.notes),"versions":total(|a| a.versions)}),
        seen["attached"]
    );
}

#[test]
fn a_draft_counts_its_versions() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, _, _, d) = setup(v);
    add_version(v, s, DocId(d));
    let library = create_draft(v, library_context(v), None, "Nháp chung").0;
    for (id, title, versions) in [(d, "Cửa sông", 2), (library, "Nháp chung", 1)] {
        assert_eq!(
            preview(v, id).unwrap(),
            json!({"item_kind":"doc","title":title,"versions":versions})
        );
    }
}

/// Giữ một cảnh dự kiến cho tới khi Quyển được lưu trữ, như điểm nối của Timeline.
struct PlannedScene(Uuid, Cell<bool>);
impl VolumeLifecycleHook for PlannedScene {
    fn apply(
        &self,
        _: &Transaction<'_>,
        _: &VolumeLifecycleOperation<'_>,
    ) -> Result<Vec<VolumePlacement>, AppError> {
        Ok(self
            .1
            .replace(false)
            .then_some(VolumePlacement {
                object_id: self.0,
                object_kind: "tl_scene",
            })
            .into_iter()
            .collect())
    }
    fn holds_items(&self, _: &Transaction<'_>, _: VolumeId) -> Result<bool, AppError> {
        Ok(self.1.get())
    }
}

#[test]
fn outcome_matches_what_the_volume_delete_does() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Holds {
        Nothing,
        ArchivedChapter,
        ArchivedDraft,
        Scene,
    }
    for holds in [
        Holds::Nothing,
        Holds::ArchivedChapter,
        Holds::ArchivedDraft,
        Holds::Scene,
    ] {
        let t = TestVault::new();
        let v = t.vault();
        let s = story(v);
        let c = main_context(v, s);
        let b = volume(v, s);
        match holds {
            Holds::ArchivedChapter => save(v, chapter(v, s, Some(b)).0).unwrap(),
            Holds::ArchivedDraft => save(v, create_draft(v, c, Some(b), "A").0).unwrap(),
            _ => {}
        }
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
        let scene = PlannedScene(scene, Cell::new(holds == Holds::Scene));
        let hooks: &[&dyn VolumeLifecycleHook] = &[&scene];
        let seen = preview_with(v, b.0, hooks).unwrap();
        let archived = holds != Holds::Nothing;
        assert_eq!(
            seen,
            json!({"item_kind":"volume","title":"","chapters":0,"drafts":0,
                   "attached":{"docs":0,"notes":0,"versions":0},
                   "outcome":if archived {"archive"} else {"delete_empty"}}),
            "{holds:?}"
        );
        let del = delete_req(s, b, Some(VolumeDeleteMode::Archive));
        let done = lib_volume_delete_with_hooks(v, del, 10, hooks).unwrap();
        assert_eq!(done.archived, archived, "{holds:?}");
        if archived {
            assert_eq!(code(v, b.0), "notfound.archived");
            continue;
        }
        // Quyển trống đã xóa hẳn: không còn ở Lưu trữ, nhưng hoàn tác được đúng một lượt.
        assert_eq!(code(v, b.0), "notfound.object");
        let undo = LibVolumeDeleteUndoReq {
            op_id: OpId::new(),
            undo_of_op_id: del.op_id,
        };
        for _ in 0..2 {
            let res = lib_volume_delete_undo(v, undo, 11, hooks).unwrap();
            assert_eq!(res.volume_id, b);
        }
        assert_eq!(preview_with(v, b.0, hooks).unwrap(), seen);
        rejects(v, "conflict.state", || {
            let again = LibVolumeDeleteUndoReq {
                op_id: OpId::new(),
                ..undo
            };
            lib_volume_delete_undo(v, again, 12, hooks).map(|_| ())
        });
    }
}

#[test]
fn a_volume_the_archive_refuses_is_refused_in_advance() {
    for case in ["chapter", "draft", "missing"] {
        let t = TestVault::new();
        let v = t.vault();
        let (s, c, b, d) = setup(v);
        let h = chapter(v, s, Some(b));
        assert!(preview(v, b.0).is_ok());
        let branch = branch_context(v, s, c);
        v.write(DbFile::Workspace, |tx| {
            match case {
                "chapter" => tx.execute(
                    "INSERT INTO chapter_placements(context_id,chapter_id,story_id,volume_id,sort_key)
                     SELECT ?1,chapter_id,story_id,NULL,sort_key FROM chapter_placements WHERE chapter_id=?2",
                    params![branch.to_bytes(), h.to_bytes()],
                )?,
                "draft" => tx.execute(
                    "INSERT INTO doc_placements(context_id,doc_id,scope_id,volume_id,sort_key)
                     VALUES (?1,?2,?3,NULL,'b')",
                    params![branch.to_bytes(), d.as_bytes(), s.to_bytes()],
                )?,
                _ => tx.execute(
                    "UPDATE objects SET presence='missing' WHERE object_id=?1",
                    [h.to_bytes()],
                )?,
            };
            Ok(())
        })
        .unwrap();
        rejects(v, "conflict.state", || preview(v, b.0).map(|_| ()));
        rejects(v, "conflict.state", || {
            lib_volume_delete(v, delete_req(s, b, Some(VolumeDeleteMode::Archive)), 10).map(|_| ())
        });
    }
}

#[test]
fn wrong_targets_keep_the_codes_of_the_archive_command() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, c, b, d) = setup(v);
    let h = chapter(v, s, Some(b));
    let body = Editor::new(v.clone())
        .ed_doc_create(EdDocCreateReq {
            op_id: OpId::new(),
            context_id: c,
            volume_id: None,
            title: "Ý".into(),
            doc_kind: DocKind::Body,
            language_tag: "vi".into(),
        })
        .unwrap()
        .doc_id;
    let mut wrong = modules(v, s);
    // Truyện lưu trữ được từ P-G31, xem `src-tauri/src/tests/module_hooks/story_archive`.
    wrong.extend([body.0, main_doc(v, h).0]);
    for id in wrong {
        rejects(v, "input.invalid", || preview(v, id).map(|_| ()));
        rejects(v, "input.invalid", || save(v, id));
    }
    assert_eq!(code(v, Uuid::new_v4()), "notfound.object");
    save(v, h.0).unwrap();
    save(v, d).unwrap();
    group(v, s, b);
    for id in [h.0, d, b.0] {
        assert_eq!(code(v, id), "notfound.archived");
    }
}

#[test]
fn the_number_of_queries_does_not_grow_with_chapters() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let b = volume(v, s);
    let h = chapter(v, s, Some(b));
    let count = |id: Uuid| {
        v.read_transaction(DbFile::Workspace, |tx| {
            let n = Arc::new(AtomicUsize::new(0));
            let calls = n.clone();
            tx.authorizer(Some(move |ctx: AuthContext<'_>| {
                if matches!(ctx.action, AuthAction::Select) {
                    calls.fetch_add(1, Ordering::Relaxed);
                }
                Authorization::Allow
            }))?;
            let read = crate::foundation::n2_library::archive_preview::read_preview(tx, id, &[]);
            tx.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)?;
            Ok((json!(read?), n.load(Ordering::Relaxed)))
        })
        .unwrap()
    };
    let (_, volume_queries) = count(b.0);
    let (_, chapter_queries) = count(h.0);
    assert!(volume_queries > 0 && chapter_queries > 0);
    for _ in 1..60 {
        chapter(v, s, Some(b));
    }
    let (seen, after) = count(b.0);
    assert_eq!(seen["chapters"], 60);
    assert_eq!(after, volume_queries);
    assert_eq!(count(h.0).1, chapter_queries);
}
