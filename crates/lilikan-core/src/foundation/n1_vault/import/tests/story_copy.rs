//! Nghiệm thu P-A58. Mỗi ca chụp gói từ kho thật trước khi nhập lại.
use super::super::resume::ImportProof;
use super::*;
use crate::foundation::{
    n1_vault::{
        archive::{self as lifecycle, ArchiveOperation},
        rebuild::restore_package_fixture,
    },
    n2_library::{LibVolumeCreateReq, lib_volume_create},
};
use rusqlite::{params, types::Value as Cell};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

struct Story {
    f: Fixture,
    story: Uuid,
    chapter: Uuid,
    root: Uuid,
    children: Vec<Uuid>,
    path: PathBuf,
}

fn operation(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 10,
    }
}

fn seed(volume: bool, rich: bool) -> Story {
    let f = Fixture::new();
    f.initialize_vault_id();
    let v = f.vault();
    let s = lib_story_create(v, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let add = |volume_id| {
        let created = lib_chapter_create(
            v,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: s,
                context_id: None,
                volume_id,
            },
            3,
        )
        .unwrap();
        // N2 dùng lại Chương cuối nếu chưa có tiêu đề hay nội dung.
        assert!(!created.reused);
        v.write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapters SET title='Chapter' WHERE chapter_id=?1",
                [created.chapter_id.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
        created
    };
    let a = add(None);
    let (root, children) = if volume {
        let vol = lib_volume_create(
            v,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: s,
            },
            2,
        )
        .unwrap()
        .volume_id;
        v.write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE volumes SET title='Quyển đầu' WHERE volume_id=?1",
                [vol.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
        (
            vol.0,
            vec![add(Some(vol)).chapter_id.0, add(Some(vol)).chapter_id.0],
        )
    } else {
        (add(None).chapter_id.0, vec![])
    };
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO work_progress
             SELECT randomblob(16), context_id, ?1, 'vi', 'draft_done', doc_id, working_revision_id, 4, NULL, NULL
             FROM doc_heads WHERE doc_id = ?2",
            params![a.chapter_id.0.as_bytes(), a.doc_id.0.as_bytes()],
        )?;
        lifecycle::archive(tx, &operation(root), &children)
    }).unwrap();
    if rich {
        extras(&f, s.0);
    }
    let path = resume::capture(&f, s.0, &CodecRegistry::default());
    Story {
        f,
        story: s.0,
        chapter: a.chapter_id.0,
        root,
        children,
        path,
    }
}

fn extras(f: &Fixture, s: Uuid) {
    let asset = shared_ref_provenance::seed_library_asset(f.vault(), &f.root, 5);
    f.vault().write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "INSERT INTO chapter_notes(note_id, context_id, chapter_id, body, created_utc_ms, updated_utc_ms)
             SELECT randomblob(16), context_id, chapter_id, 'chapter', 5, 5 FROM work_progress;
             INSERT INTO text_anchors
             SELECT randomblob(16), doc_id, context_id, 1, 'note', 'n3', 5 FROM work_progress;
             INSERT INTO anchor_revisions
             SELECT anchor_id, 1, a.doc_id, p.revision_id, 'p', 0, 'p', 0, NULL, 'exact', 5
             FROM text_anchors a JOIN work_progress p USING(doc_id);
             INSERT INTO doc_notes
             SELECT randomblob(16), doc_id, context_id, anchor_id, 'doc', 0, 5, 5 FROM text_anchors;
             INSERT INTO check_dismissals
             SELECT randomblob(16), context_id, 'here', doc_id, 'repeat:gió', json_array('p'), 'gió', '', 5 FROM work_progress
             UNION ALL
             SELECT randomblob(16), context_id, 'story', NULL, 'repeat:bỗng', '[]', 'bỗng', '', 5 FROM work_progress;
             INSERT INTO policy_exceptions
             SELECT randomblob(16), 'ed.repeat_words', 1, context_id, chapter_id, 'chapter', 'stamp', NULL, 5, NULL
             FROM work_progress;
             INSERT INTO format_role_sets SELECT randomblob(16), story_id, 'Story', 0, 5 FROM stories;
             UPDATE docs SET format_set_id = (SELECT set_id FROM format_role_sets WHERE name = 'Story')
             WHERE doc_id IN (SELECT doc_id FROM work_progress);
             INSERT INTO kit_applies SELECT randomblob(16), story_id, 'story', '{}', NULL, 5, NULL FROM stories;",
        )?;
        tx.execute(
            "INSERT INTO asset_uses VALUES(randomblob(16), ?1, NULL, 'reference', ?2, 'story', NULL, 0)",
            params![asset.as_bytes(), s.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO relation_evidence
             SELECT randomblob(16), context_id, ?1, 'asset', anchor_id, 1, 'explicit', NULL, 5 FROM text_anchors",
            [asset.as_bytes()],
        )?;
        Ok(())
    }).unwrap();
}

fn rows(v: &Vault, query: &str) -> Vec<Vec<Cell>> {
    v.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare(query)?;
        let n = stmt.column_count();
        Ok(stmt
            .query_map([], |r| (0..n).map(|i| r.get(i)).collect())?
            .collect::<Result<_, _>>()?)
    })
    .unwrap()
}
fn table_rows(v: &Vault, table: &str) -> Vec<Vec<Cell>> {
    rows(v, &format!("SELECT * FROM {table} ORDER BY 1,2"))
}
fn blob(id: Uuid) -> Cell {
    Cell::Blob(id.as_bytes().to_vec())
}
fn mapped(proof: &ImportProof, id: Uuid) -> Uuid {
    proof.copy_id(id, None)
}
fn copy_request(id: Uuid) -> ImportRequest {
    ImportRequest {
        decisions: [(id, ImportDecision::Copy)].into(),
        ..Default::default()
    }
}
fn clean(f: &Fixture, job: Uuid) {
    let items = resume::items(f, job);
    assert!(!items.is_empty());
    assert!(
        items.iter().all(|(_, r, _)| r != "conflict.state"),
        "{items:?}"
    );
}
fn copy(f: &Fixture, path: &Path, id: Uuid) -> (ImportProof, Uuid) {
    let job = Uuid::new_v4();
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(f.vault(), path, job, &codecs).unwrap();
    let req = copy_request(id);
    let proof = ImportProof::new(f.vault(), &staged, &req).unwrap();
    vault_import(f.vault(), staged, &codecs, &req).unwrap();
    (proof, job)
}

const TABLES: &[&str] = &[
    "work_progress",
    "chapter_notes",
    "doc_notes",
    "check_dismissals",
    "text_anchors",
    "anchor_revisions",
    "relation_evidence",
    "policy_exceptions",
    "kit_applies",
    "asset_uses",
    "format_role_sets",
    "archive_ops",
    "archive_op_items",
];
type Snapshot = BTreeMap<String, Vec<Vec<Cell>>>;
fn snapshot(v: &Vault) -> Snapshot {
    TABLES
        .iter()
        .map(|&t| (t.into(), table_rows(v, t)))
        .collect()
}

fn check_rows(before: &Snapshot, v: &Vault, p: &ImportProof, keep: &[Cell], original: bool) {
    for (table, source) in before {
        assert!(!source.is_empty(), "{table}");
        let actual = table_rows(v, table);
        assert_eq!(
            actual.len(),
            source.len() * (1 + usize::from(original)),
            "{table}"
        );
        for row in source {
            if original {
                assert!(actual.contains(row), "original {table}");
            }
            let expected: Vec<_> = row
                .iter()
                .map(|c| {
                    if let Cell::Blob(b) = c
                        && !keep.contains(c)
                    {
                        return blob(mapped(p, Uuid::from_slice(b).unwrap()));
                    }
                    c.clone()
                })
                .collect();
            assert!(
                actual.contains(&expected),
                "copy {table}: {expected:?} vs {actual:?}"
            );
        }
    }
}
fn one(v: &Vault, sql: &str) -> Cell {
    let data = rows(v, sql);
    assert_eq!(data.len(), 1, "{sql}");
    data[0][0].clone()
}
fn asset(v: &Vault) -> Cell {
    one(v, "SELECT asset_id FROM asset_items")
}

// Nghiệm thu P-A58 ca 1, 8.
fn progress(chapter_only: bool) {
    let mut s = seed(false, false);
    let v = s.f.vault();
    let before = BTreeMap::from([("work_progress".into(), table_rows(v, "work_progress"))]);
    let context = one(v, "SELECT context_id FROM work_progress");
    let (p, job) = copy(
        &s.f,
        &s.path,
        if chapter_only { s.chapter } else { s.story },
    );
    resume::reopen(&mut s.f);
    let keep = if chapter_only { vec![context] } else { vec![] };
    check_rows(&before, s.f.vault(), &p, &keep, true);
    clean(&s.f, job);
}
#[test]
fn story_progress() {
    progress(false)
}
#[test]
fn chapter_progress() {
    progress(true)
}

// Nghiệm thu P-A58 ca 5, 11. Hai đường đến cùng ngoại lệ chỉ được tạo một dòng.
fn all(existing: bool) {
    let s = seed(false, true);
    let empty = Fixture::new();
    empty.initialize_vault_id();
    let f = if existing { &s.f } else { &empty };
    let before = snapshot(s.f.vault());
    let keep = asset(s.f.vault());
    let (p, job) = copy(f, &s.path, s.story);
    check_rows(&before, f.vault(), &p, &[keep], existing);
    clean(f, job);
}
#[test]
fn all_children() {
    all(true)
}
#[test]
fn empty_destination() {
    all(false)
}

fn restored(path: &Path) -> Snapshot {
    let dest = Fixture::new();
    let (_, vault) = restore_package_fixture(path, &dest.root);
    snapshot(&vault)
}

// Nghiệm thu P-A58 ca 2.
#[test]
fn both_backups() {
    let s = seed(false, false);
    let (p, _) = copy(&s.f, &s.path, s.story);
    for id in [s.story, mapped(&p, s.story)] {
        let path = resume::capture(&s.f, id, &CodecRegistry::default());
        let data = restored(&path);
        assert_eq!(data["archive_ops"].len(), 1);
        assert_eq!(data["archive_op_items"].len(), 1);
        assert_eq!(data["work_progress"].len(), 1);
    }
}

// Nghiệm thu P-A58 ca 3.
#[test]
fn unarchive_each_side() {
    for reverse in [false, true] {
        let s = seed(false, false);
        let (p, _) = copy(&s.f, &s.path, s.story);
        let mut ids = [s.root, mapped(&p, s.root)];
        if reverse {
            ids.reverse();
        }
        let v = s.f.vault();
        v.write(DbFile::Workspace, |tx| {
            lifecycle::restore(tx, &operation(ids[0]), |_, _| Ok(()))
        })
        .unwrap();
        assert_eq!(
            one(
                v,
                "SELECT object_id FROM objects WHERE lifecycle='archived'"
            ),
            blob(ids[1])
        );
    }
}

// Nghiệm thu P-A58 ca 4, 14 và chép trực tiếp gốc Quyển. undo_of_op_id rỗng là hồi quy.
fn groups(volume: bool, direct: bool) {
    let s = seed(volume, false);
    let v = s.f.vault();
    let before: Snapshot = ["archive_ops", "archive_op_items"]
        .into_iter()
        .map(|t| (t.into(), table_rows(v, t)))
        .collect();
    assert_eq!(before["archive_op_items"].len(), 1 + s.children.len());
    let (p, job) = copy(&s.f, &s.path, if direct { s.root } else { s.story });
    check_rows(&before, v, &p, &[], true);
    let members = rows(v,
        "SELECT i.object_id FROM archive_op_items i
         JOIN objects o USING(object_id) JOIN archive_ops a USING(op_id)
         WHERE o.archive_op_id = i.op_id AND (i.item_role = 'root') = (i.object_id = a.root_object_id)
         AND a.undo_of_op_id IS NULL",
    );
    assert_eq!(members.len(), 2 * (1 + s.children.len()));
    clean(&s.f, job);
}
#[test]
fn story_with_volume() {
    groups(true, false)
}
#[test]
fn volume_root() {
    groups(true, true)
}
#[test]
fn chapter_root() {
    groups(false, true)
}

// Nghiệm thu P-A58 ca 9. Chỉ sổ công việc và dấu giao dịch được phép đổi.
fn business(v: &Vault) -> Snapshot {
    rows(
        v,
        "SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%'
         AND name NOT IN ('op_jobs','op_attempts','workspace_marks')",
    )
    .into_iter()
    .map(|row| {
        let Cell::Text(t) = &row[0] else {
            unreachable!()
        };
        (
            t.clone(),
            rows(v, &format!("SELECT * FROM [{t}] ORDER BY 1")),
        )
    })
    .collect()
}
#[test]
fn child_without_root() {
    for partial in [true, false] {
        let s = seed(true, false);
        let v = s.f.vault();
        let before = business(v);
        let codecs = RestoreCodecRegistry::default();
        let staged = stage_import_package(v, &s.path, Uuid::new_v4(), &codecs).unwrap();
        let req = ImportRequest {
            allow_partial: partial,
            ..copy_request(s.children[0])
        };
        let err = vault_import(v, staged, &codecs, &req).unwrap_err();
        assert_eq!(err.code, "conflict.state");
        assert!(err.detail.unwrap().contains(&s.root.to_string()));
        let after = business(v);
        for (t, r) in before {
            assert_eq!(r, after[&t], "{t}");
        }
    }
}

// Nghiệm thu P-A58 ca 6.
#[test]
fn previous_kit() {
    let s = seed(false, true);
    let v = s.f.vault();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO kit_applies
             SELECT randomblob(16), target_id, target_kind, kit, apply_id, 6, NULL FROM kit_applies",
            [],
        )?;
        Ok(())
    }).unwrap();
    let path = resume::capture(&s.f, s.story, &CodecRegistry::default());
    let before = BTreeMap::from([("kit_applies".into(), table_rows(v, "kit_applies"))]);
    let (p, _) = copy(&s.f, &path, s.story);
    check_rows(&before, v, &p, &[], true);
}

// Nghiệm thu P-A58 ca 7. Bộ Thư viện là hồi quy, xanh trên mã cũ.
#[test]
fn format_sets() {
    let s = seed(false, true);
    let v = s.f.vault();
    v.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "INSERT INTO format_role_sets
             SELECT randomblob(16), scope_id, 'Shared', 0, 6 FROM scopes WHERE scope_kind='library';
             UPDATE docs SET format_set_id=(SELECT set_id FROM format_role_sets WHERE name='Shared')
             WHERE doc_id NOT IN (SELECT doc_id FROM work_progress);",
        )?;
        Ok(())
    })
    .unwrap();
    let path = resume::capture(&s.f, s.story, &CodecRegistry::default());
    let links = rows(
        v,
        "SELECT d.doc_id,f.set_id,f.name FROM docs d JOIN format_role_sets f ON d.format_set_id=f.set_id ORDER BY f.name",
    );
    assert_eq!(links.len(), 2);
    let (p, _) = copy(&s.f, &path, s.story);
    let after = rows(v, "SELECT doc_id,format_set_id FROM docs");
    assert_eq!(
        one(
            v,
            "SELECT count(*) FROM format_role_sets WHERE name='Shared'"
        ),
        Cell::Integer(1)
    );
    for row in links {
        let id = |c: &Cell| {
            let Cell::Blob(b) = c else { unreachable!() };
            blob(mapped(&p, Uuid::from_slice(b).unwrap()))
        };
        let set = if row[2] == Cell::Text("Shared".into()) {
            row[1].clone()
        } else {
            id(&row[1])
        };
        assert!(after.contains(&vec![id(&row[0]), set]));
    }
    assert_eq!(table_rows(v, "format_role_sets").len(), 3);
}

// Nghiệm thu P-A58 ca 10. Hủy ở commit có Truyện mới, mở kho lại để kiểm lô đã bền.
#[test]
fn resume_core() {
    let mut s = seed(false, true);
    let v = s.f.vault();
    let before = snapshot(v);
    let keep = asset(v);
    let codecs = RestoreCodecRegistry::default();
    let job = Uuid::new_v4();
    let req = copy_request(s.story);
    let staged = stage_import_package(v, &s.path, job, &codecs).unwrap();
    let p = ImportProof::new(v, &staged, &req).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let signal = cancel.clone();
    v.write(DbFile::Workspace, |tx| {
        // Tính cả giao dịch cài hook, xếp việc và mở lượt trước commit lõi.
        let mut commits = 0;
        tx.commit_hook(Some(move || {
            commits += 1;
            if commits == 4 {
                signal.store(true, Ordering::SeqCst);
            }
            false
        }))?;
        Ok(())
    })
    .unwrap();
    let err = vault_import_with_cancel(v, staged, &codecs, &req, &cancel).unwrap_err();
    assert_eq!(err.code, "op.cancelled");
    assert!(cancel.load(Ordering::SeqCst));
    resume::reopen(&mut s.f);
    let v = s.f.vault();
    let committed = snapshot(v);
    let receipts = resume::items(&s.f, job);
    assert!(!receipts.is_empty());
    assert!(rows(v, "SELECT story_id FROM stories").contains(&vec![blob(mapped(&p, s.story))]));
    let staged = stage_import_package(v, &s.path, job, &codecs).unwrap();
    vault_import(v, staged, &codecs, &req).unwrap();
    assert_eq!(committed, snapshot(v));
    let final_items = resume::items(&s.f, job);
    assert!(receipts.iter().all(|r| final_items.contains(r)));
    check_rows(&before, v, &p, &[keep], true);
    clean(&s.f, job);
}

// Nghiệm thu P-A58 ca 12. Hồi quy, xanh trên mã cũ.
#[test]
fn non_copy() {
    let s = seed(false, true);
    let expected = snapshot(s.f.vault());
    assert_eq!(restored(&s.path), expected);
    for decision in [
        None,
        Some(ImportDecision::KeepLocal),
        Some(ImportDecision::TakeIncoming),
    ] {
        let empty = Fixture::new();
        empty.initialize_vault_id();
        let f = if decision.is_some() { &s.f } else { &empty };
        let codecs = RestoreCodecRegistry::default();
        let staged = stage_import_package(f.vault(), &s.path, Uuid::new_v4(), &codecs).unwrap();
        let req = ImportRequest {
            decisions: decision.map(|d| (s.story, d)).into_iter().collect(),
            ..Default::default()
        };
        vault_import(f.vault(), staged, &codecs, &req).unwrap();
        assert_eq!(snapshot(f.vault()), expected);
    }
}

// Nghiệm thu P-C33 dòng 2 (P-A58 ca 12): gói không ghi đè tên Truyện ở máy. Chọn Lấy thì
// Truyện phải còn ở mục chờ, để báo cáo không coi tên của gói là đã nhận.
#[test]
fn renamed_story_keeps_local_title() {
    for take in [false, true] {
        let s = seed(false, false);
        let v = s.f.vault();
        v.write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title='Local'", [])?;
            Ok(())
        })
        .unwrap();
        let codecs = RestoreCodecRegistry::default();
        let staged = stage_import_package(v, &s.path, Uuid::new_v4(), &codecs).unwrap();
        let (choice, pending) = if take {
            let key = format!("story:{}", json!({"story_id":s.story}));
            (ImportDecision::TakeIncoming, vec![json!(key)])
        } else {
            (ImportDecision::KeepLocal, vec![])
        };
        let req = ImportRequest {
            decisions: [(s.story, choice)].into(),
            ..Default::default()
        };
        let result = vault_import(v, staged, &codecs, &req).unwrap();
        assert_eq!(
            one(v, "SELECT title FROM stories"),
            Cell::Text("Local".into())
        );
        let report = result.status.receipt.unwrap();
        let items = report["unresolved_items"].as_array().unwrap();
        let keys: Vec<_> = items.iter().map(|i| i["item_key"].clone()).collect();
        assert_eq!(keys, pending);
    }
}

// Nghiệm thu P-A58 ca 13. Lấy khóa từ chính lược đồ đã di trú.
#[test]
fn rules_cover_uuid_keys() {
    use super::super::{
        reconcile::{CopyRule, copy_rule},
        records::table_names,
    };
    let f = Fixture::new();
    let mut kinds = Vec::new();
    for (kind, t) in table_names() {
        let pk = rows(
            f.vault(),
            &format!("SELECT type FROM pragma_table_info('{t}') WHERE pk>0"),
        );
        if pk == [vec![Cell::Text("BLOB".into())]] {
            kinds.push(kind);
        }
    }
    let mut rules: BTreeMap<_, _> = kinds
        .iter()
        .filter_map(|&k| copy_rule(k).map(|r| (k, r)))
        .collect();
    let missing = |rules: &BTreeMap<_, _>| {
        kinds
            .iter()
            .copied()
            .filter(|k| !rules.contains_key(k))
            .collect::<Vec<_>>()
    };
    assert_eq!(missing(&rules), Vec::<&str>::new());
    rules.remove("kit_apply");
    assert_eq!(missing(&rules), ["kit_apply"]);
    assert!(matches!(copy_rule("branch_meta"), Some(CopyRule::Borrowed)));
}

// Ca kề 5. Ngoại lệ chỉ theo một đường; đích không chép giữ ID.
#[test]
fn exception_one_parent() {
    for context_only in [true, false] {
        let s = seed(false, true);
        let v = s.f.vault();
        let (id, keep) = if context_only {
            v.write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE policy_exceptions SET object_id=(SELECT asset_id FROM asset_items),
                     object_kind='asset'",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
            (s.story, asset(v))
        } else {
            (s.chapter, one(v, "SELECT context_id FROM work_progress"))
        };
        let path = resume::capture(&s.f, s.story, &CodecRegistry::default());
        let before = BTreeMap::from([(
            "policy_exceptions".into(),
            table_rows(v, "policy_exceptions"),
        )]);
        let (p, job) = copy(&s.f, &path, id);
        check_rows(&before, v, &p, &[keep], true);
        clean(&s.f, job);
    }
}

// Nghiệm thu P-A58 ca 9. Gói chỉ có lõi, chọn gốc hoặc cả Truyện vẫn hợp lệ.
#[test]
fn preview_requires_archive_root_for_each_lone_child() {
    let s = seed(true, false);
    let empty = Fixture::new();
    empty.initialize_vault_id();
    let expected = s
        .children
        .iter()
        .map(|&source_id| ImportCopyRestriction {
            source_id,
            parent_id: s.root,
            parent_kind: "volume".into(),
            reason_key: "conflict.state".into(),
        })
        .collect::<BTreeSet<_>>();
    for target in [&s.f, &empty] {
        let restrictions = basic_preview(target, &s.path).unwrap().copy_restrictions;
        assert_eq!(restrictions.len(), expected.len());
        assert_eq!(restrictions.into_iter().collect::<BTreeSet<_>>(), expected);
    }
}

// Nghiệm thu P-A64 ca 7: Chương khác tên đi theo Quyển trong Lưu trữ.
#[test]
fn preview_archived_chapter() {
    for keep in [true, false] {
        let s = seed(true, false);
        s.f.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title='Local' WHERE chapter_id=?1",
                    [s.children[0].as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        let p = basic_preview(&s.f, &s.path).unwrap();
        let block = p
            .items
            .iter()
            .find(|i| i.id == s.children[0])
            .unwrap()
            .copy_blocked
            .as_ref()
            .unwrap();
        assert_eq!(block.parent_id, s.root);
        assert_eq!(block.parent_kind, "volume");
        assert_eq!(block.parent_title.as_deref(), Some("Quyển đầu"));
        assert_eq!(block.reason_key, "conflict.state");
        let readers = RestoreCodecRegistry::default();
        let staged = stage_import_package(s.f.vault(), &s.path, Uuid::new_v4(), &readers).unwrap();
        let req = ImportRequest {
            decisions: keep
                .then_some((s.children[0], ImportDecision::KeepLocal))
                .into_iter()
                .collect(),
            allow_partial: false,
        };
        let report = vault_import(s.f.vault(), staged, &readers, &req)
            .unwrap()
            .status
            .receipt
            .unwrap();
        let pending = report["unresolved_items"].as_array().unwrap();
        assert_eq!(pending.len(), usize::from(!keep));
        if !keep {
            assert_eq!(
                pending[0]["item_key"],
                format!("chapter:{}", json!({"chapter_id":s.children[0]}))
            );
        }
    }
}
