//! Nghiệm thu P-A68: gói nhập có Arc, cảnh, Quyển đang ở Lưu trữ.
use std::{
    collections::BTreeMap,
    num::NonZeroUsize,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

use sha2::{Digest, Sha256};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::ChapterId,
    },
    foundation::{
        n1_vault::import::vault_import_with_cancel,
        n2_library::{
            LibVolumeDeleteReq, LifecycleReq, VolumeDeleteMode, VolumeLifecycleHook,
            lib_volume_delete, lib_volume_delete_with_hooks, restore_volume,
        },
    },
};
use round_one::apply;

const AFTER_BATCH: &str = "import.after_batch_commit";
const SHELVED_AT: UtcMs = 31;

/// Kho đích trống, mở lại được để kiểm phần đã bền.
struct Target {
    vault: Option<Vault>,
    dir: TempDir,
}
impl Target {
    fn new() -> Self {
        let dir = TempDir::new();
        let vault = Vault::open(dir.0.join("vault")).unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_info(singleton, vault_id, format_version, created_utc_ms,
                     created_app_version) SELECT 1, ?1, user_version, 1, ?2 FROM pragma_user_version",
                    params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
                )?;
                Ok(())
            })
            .unwrap();
        Self {
            vault: Some(vault),
            dir,
        }
    }
    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }
    fn reopen(&mut self) {
        drop(self.vault.take());
        self.vault = Some(Vault::open(self.dir.0.join("vault")).unwrap());
    }
}

fn shelve_arc(c: &Case) -> OpId {
    let op = OpId::new();
    archive_arc(&c.f.vault, c.f.context, c.arc, op, SHELVED_AT).unwrap();
    op
}
fn shelve_scene(c: &Case, scene: Uuid) -> OpId {
    let op = OpId::new();
    archive_scene(&c.f.vault, c.f.context, scene, op, SHELVED_AT).unwrap();
    op
}
/// Vòng đời và lượt Lưu trữ hiện tại của một đối tượng.
fn state(v: &Vault, id: Uuid) -> (String, Option<Uuid>) {
    let object = v.read_object(id).unwrap().unwrap();
    (object.lifecycle, object.archive_op_id)
}
fn archived(op: OpId) -> (String, Option<Uuid>) {
    ("archived".into(), Some(op.0))
}
fn active() -> (String, Option<Uuid>) {
    ("active".into(), None)
}
fn text_rows(v: &Vault, sql: &str) -> Vec<String> {
    v.read(DbFile::Workspace, |db| {
        let mut query = db.prepare(sql)?;
        let rows = query.query_map([], |row| row.get(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    })
    .unwrap()
}
/// Hai bảng Lưu trữ, đủ gốc, vai trò, trạng thái trước và giờ.
fn operations(v: &Vault) -> Vec<String> {
    text_rows(
        v,
        "SELECT concat_ws('|', hex(a.op_id), a.op_kind, hex(a.root_object_id), a.requested_utc_ms,
                a.done_utc_ms, hex(i.object_id), i.item_role, i.prev_lifecycle)
         FROM archive_ops a LEFT JOIN archive_op_items i USING(op_id) ORDER BY 1",
    )
}
/// Mọi phần của Truyện mà ca ngắt phải giữ như lượt chạy một mạch.
fn imported(v: &Vault, job: Uuid) -> BTreeMap<&'static str, Vec<String>> {
    BTreeMap::from([
        ("operations", operations(v)),
        (
            "objects",
            text_rows(
                v,
                "SELECT concat_ws('|', hex(object_id), kind, lifecycle, hex(archive_op_id), presence,
                 created_utc_ms, updated_utc_ms) FROM objects
                 WHERE owner_scope_id IN (SELECT story_id FROM stories) ORDER BY 1",
            ),
        ),
        (
            "members",
            text_rows(
                v,
                "SELECT concat_ws('|', hex(arc_id), hex(scene_id), hex(chapter_id))
                 FROM tl_arc_members ORDER BY 1",
            ),
        ),
        (
            "receipts",
            text_rows(
                v,
                &format!(
                    "SELECT concat_ws('|', item_key, result, hex(target_id)) FROM op_item_results
                     WHERE hex(job_id)='{}' ORDER BY 1",
                    job.simple().to_string().to_uppercase()
                ),
            ),
        ),
    ])
}
fn receipt(v: &Vault, job: Uuid) -> Value {
    v.job_status(job).unwrap().receipt.unwrap()
}

// Ca 1.
#[test]
fn archived_arc_imports_and_restores_after_reopen() {
    let c = Case::new();
    let whole = c.f.view(c.key);
    let op = shelve_arc(&c);
    let mut t = Target::new();
    apply(t.vault(), &c.package(), Uuid::new_v4(), &[]).unwrap();
    t.reopen();
    let v = t.vault();
    assert_eq!(state(v, c.arc), archived(op));
    assert_eq!(operations(v), operations(&c.f.vault));
    assert_eq!(read_timeline(v, c.key).unwrap(), c.f.view(c.key));
    restore_arc(v, c.f.context, c.arc, OpId::new(), NOW).unwrap();
    assert_eq!(read_timeline(v, c.key).unwrap(), whole);
}

// Ca 2, phần cảnh.
#[test]
fn archived_scene_imports_and_restores_after_reopen() {
    let c = Case::new();
    let whole = c.f.view(c.key);
    let op = shelve_scene(&c, c.scene);
    let mut t = Target::new();
    apply(t.vault(), &c.package(), Uuid::new_v4(), &[]).unwrap();
    t.reopen();
    let v = t.vault();
    assert_eq!(state(v, c.scene), archived(op));
    assert_eq!(operations(v), operations(&c.f.vault));
    restore_scene(v, c.f.context, c.scene, OpId::new(), NOW).unwrap();
    assert_eq!(read_timeline(v, c.key).unwrap(), whole);
}

// Ca 3, phần Arc và cảnh: nhóm của bản sao tách hẳn nhóm của bản gốc.
#[test]
fn copied_story_gets_its_own_archive_operation() {
    for scene in [false, true] {
        let c = Case::new();
        let (id, kind, op) = if scene {
            (c.scene, "tl_scene", shelve_scene(&c, c.scene))
        } else {
            (c.arc, "tl_arc", shelve_arc(&c))
        };
        let v = &c.f.vault;
        let before = operations(v);
        let choice = [(c.f.story.0, ImportDecision::Copy)];
        apply(v, &c.package(), Uuid::new_v4(), &choice).unwrap();

        let (copy, context) = v
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT o.object_id, c.context_id FROM objects o
                     JOIN contexts c ON c.scope_id=o.owner_scope_id
                     WHERE o.kind=?1 AND o.object_id<>?2",
                    params![kind, id.as_bytes()],
                    |r| {
                        Ok((
                            Uuid::from_bytes(r.get(0)?),
                            ContextId::from_bytes(r.get(1)?),
                        ))
                    },
                )?)
            })
            .unwrap();
        let (lifecycle, copy_op) = state(v, copy);
        assert_eq!(lifecycle, "archived", "{kind}");
        assert_ne!(copy_op, Some(op.0), "{kind}");
        let after = operations(v);
        assert_eq!(after.len(), 2, "{kind}");
        assert!(before.iter().all(|row| after.contains(row)), "{kind}");

        if scene {
            restore_scene(v, context, copy, OpId::new(), NOW).unwrap();
        } else {
            restore_arc(v, context, copy, OpId::new(), NOW).unwrap();
        }
        assert_eq!(state(v, copy), active(), "{kind}");
        assert_eq!(state(v, id), archived(op), "{kind}");
    }
}

// Ca 4.
#[test]
fn volume_and_scene_operations_stay_separate() {
    let c = Case::new();
    let volume = c.f.volume();
    let chapter: ChapterId = c.f.chapter(Some(volume));
    let scene_op = shelve_scene(&c, c.scene);
    let volume_op = OpId::new();
    lib_volume_delete(
        &c.f.vault,
        LibVolumeDeleteReq {
            op_id: volume_op,
            story_id: c.f.story,
            volume_id: volume,
            context_id: Some(c.f.context),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        },
        SHELVED_AT,
    )
    .unwrap();
    let t = Target::new();
    let v = t.vault();
    apply(v, &c.package(), Uuid::new_v4(), &[]).unwrap();
    assert_eq!(operations(v), operations(&c.f.vault));
    let group = state(&c.f.vault, volume.0);
    assert_eq!(state(v, volume.0), group);
    assert_eq!(state(v, chapter.0), group);
    assert_ne!(group.1, Some(scene_op.0));

    restore_volume(
        v,
        LifecycleReq {
            op_id: OpId::new(),
            story_id: c.f.story,
            context_id: Some(c.f.context),
            id: volume,
        },
        NOW,
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(state(v, volume.0), active());
    assert_eq!(state(v, chapter.0), active());
    assert_eq!(state(v, c.scene), archived(scene_op));
}

// Nghiệm thu P-G33 ca 6, hồi quy, xanh trên mã cũ: gói không mang lịch sử cấu trúc nên khôi phục
// Quyển ở kho phục hồi chỉ đưa Quyển và Chương về, cảnh dự kiến ở lại Truyện.
#[test]
fn restoring_a_volume_in_a_restored_vault_leaves_scenes_in_the_story() {
    let c = Case::new();
    let volume = c.f.volume();
    let chapter = c.f.chapter(Some(volume));
    let position = ScenePosition {
        volume_id: Some(volume),
        before_scene_id: None,
    };
    move_scene(&c.f.vault, c.f.context, c.scene, position).unwrap();
    let request = LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id: c.f.story,
        volume_id: volume,
        context_id: Some(c.f.context),
        mode: Some(VolumeDeleteMode::Archive),
        hide_turns: None,
    };
    let hooks: &[&dyn VolumeLifecycleHook] = &[&TimelineVolumeLifecycle];
    lib_volume_delete_with_hooks(&c.f.vault, request, SHELVED_AT, hooks).unwrap();
    let v = &c.restore(&c.package()).unwrap();
    assert_eq!(state(v, volume.0).0, "archived");
    let request = LifecycleReq {
        op_id: OpId::new(),
        story_id: c.f.story,
        context_id: Some(c.f.context),
        id: volume,
    };
    restore_volume(v, request, NOW, hooks, &[]).unwrap();
    assert_eq!(state(v, volume.0), active());
    assert_eq!(state(v, chapter.0), active());
    let home: Option<[u8; 16]> = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT volume_id FROM tl_scenes WHERE scene_id = ?1",
                [c.scene.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(home, None);
}

// Ca 5: gói chỉ mang lượt đang giữ Arc, không mang lượt đã khôi phục.
#[test]
fn last_archive_operation_is_the_one_imported() {
    let c = Case::new();
    let first = shelve_arc(&c);
    restore_arc(&c.f.vault, c.f.context, c.arc, OpId::new(), NOW).unwrap();
    let last = shelve_arc(&c);
    assert_ne!(first, last);
    let t = Target::new();
    let v = t.vault();
    apply(v, &c.package(), Uuid::new_v4(), &[]).unwrap();
    assert_eq!(state(v, c.arc), archived(last));
    assert_eq!(operations(v).len(), 1);
    let undo = OpId::new();
    restore_arc(v, c.f.context, c.arc, undo, NOW).unwrap();
    let undone: Uuid = v
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT undo_of_op_id FROM archive_ops WHERE op_id=?1",
                [undo.to_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    assert_eq!(undone, last.0);
}

// Ca 6, hồi quy, xanh trên mã cũ: nhập gói không tự đưa Arc đang dùng vào Lưu trữ.
#[test]
fn active_local_arc_is_never_archived_by_import() {
    let c = Case::new();
    let v = c.restore(&c.package()).unwrap();
    shelve_arc(&c);
    let p = c.package();
    // Nghiệm thu P-A64 ca 14.
    let preview = preview_archive(&v, &p);
    assert_eq!(preview.items.len(), 1);
    assert_eq!(preview.items[0].id, c.arc);
    assert_eq!(preview.items[0].kind, "tl_arc");
    for (choices, waiting) in [
        (vec![], true),
        (vec![(c.arc, ImportDecision::KeepLocal)], false),
    ] {
        let job = Uuid::new_v4();
        apply(&v, &p, job, &choices).unwrap();
        assert_eq!(state(&v, c.arc), active());
        let unresolved = receipt(&v, job)["unresolved_items"].to_string();
        assert_eq!(
            unresolved.contains(&c.arc.to_string()),
            waiting,
            "{unresolved}"
        );
    }
}

// Ca 7.
#[test]
fn importing_the_same_package_again_writes_nothing() {
    let c = Case::new();
    shelve_arc(&c);
    let p = c.package();
    let t = Target::new();
    let v = t.vault();
    apply(v, &p, Uuid::new_v4(), &[]).unwrap();
    let job = Uuid::new_v4();
    let business = |v| {
        let mut rows = imported(v, job);
        rows.remove("receipts");
        rows
    };
    let before = business(v);
    apply(v, &p, job, &[]).unwrap();
    assert_eq!(business(v), before);
    assert_eq!(receipt(v, job)["unresolved_items"], json!([]));
}

// Ca 8: ngắt sau lô đầu, sau lô mô-đun; và gọi lại sau lô cuối.
#[test]
fn interrupted_import_resumes_to_the_same_result() {
    let c = Case::new();
    let op = shelve_arc(&c);
    let p = c.package();
    let job = Uuid::new_v4();
    let expected = {
        let t = Target::new();
        apply(t.vault(), &p, job, &[]).unwrap();
        let done = imported(t.vault(), job);
        apply(t.vault(), &p, job, &[]).unwrap();
        assert_eq!(imported(t.vault(), job), done, "after the last batch");
        done
    };
    assert_eq!(expected["operations"], operations(&c.f.vault));
    for at in [1, 2] {
        let mut t = Target::new();
        let (result, hits) =
            with_breakpoints(&[(AFTER_BATCH, NonZeroUsize::new(at).unwrap())], || {
                apply(t.vault(), &p, job, &[])
            })
            .unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), AFTER_BATCH));
        assert_eq!(hits[AFTER_BATCH], at);
        t.reopen();
        // Bất biến 2: lô đã bền có đủ lượt và mục, không tham chiếu treo.
        assert_eq!(operations(t.vault()), expected["operations"], "batch {at}");
        assert_eq!(state(t.vault(), c.arc), archived(op), "batch {at}");
        assert_eq!(
            count(t.vault(), "SELECT count(*) FROM pragma_foreign_key_check"),
            0
        );
        apply(t.vault(), &p, job, &[]).unwrap();
        assert_eq!(imported(t.vault(), job), expected, "batch {at}");
    }
}

// Ca 9: hủy thật bằng cờ, đúng sau lô đầu, rồi chạy lại đúng việc đó.
#[test]
fn cancelled_import_resumes_with_the_same_job() {
    let c = Case::new();
    let op = shelve_arc(&c);
    let p = c.package();
    let job = Uuid::new_v4();
    let t = Target::new();
    let v = t.vault();
    let codecs = readers();
    let staged = stage_import_package(v, &p, job, &codecs).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    v.write(DbFile::Workspace, |tx| {
        tx.execute_batch("CREATE TEMP TABLE cancel_test(value INTEGER)")?;
        let commits = AtomicUsize::new(0);
        tx.commit_hook(Some(move || {
            // Ba giao dịch đầu cài hook, xếp việc và mở lượt chạy.
            if commits.fetch_add(1, Ordering::SeqCst) == 3 {
                flag.store(true, Ordering::SeqCst);
            }
            false
        }))?;
        Ok(())
    })
    .unwrap();
    let error = vault_import_with_cancel(v, staged, &codecs, &ImportRequest::default(), &cancel)
        .unwrap_err();
    assert_eq!(error.code, "op.cancelled", "{error:?}");
    v.write(DbFile::Workspace, |tx| {
        tx.commit_hook(None::<fn() -> bool>)?;
        Ok(())
    })
    .unwrap();
    assert_eq!(count(v, "SELECT count(*) FROM stories"), 1);
    assert_eq!(count(v, "SELECT count(*) FROM tl_arcs"), 0);

    apply(v, &p, job, &[]).unwrap();
    assert_eq!(state(v, c.arc), archived(op));
    assert_eq!(operations(v), operations(&c.f.vault));
    assert_eq!(read_timeline(v, c.key).unwrap(), c.f.view(c.key));
}

// Bỏ bản ghi khỏi gói rồi tính lại hash, để bộ đọc chỉ còn lý do là nhóm Lưu trữ thiếu.
fn drop_records(path: &Path, kinds: &[&str]) {
    let file = path.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let files = manifest["files"].as_array_mut().unwrap();
    // Lô rỗng bị từ chối vì lý do khác, nên bỏ hẳn tệp khỏi kê khai.
    files.retain_mut(|entry| {
        let name = entry["path"].as_str().unwrap().to_owned();
        if !name.starts_with("records/references/") {
            return true;
        }
        let kept = fs::read_to_string(path.join(&name))
            .unwrap()
            .lines()
            .filter(|line| {
                let row: Value = serde_json::from_str(line).unwrap();
                !kinds.contains(&row["kind"].as_str().unwrap())
            })
            .map(|line| format!("{line}\n"))
            .collect::<String>();
        if kept.is_empty() {
            fs::remove_file(path.join(name)).unwrap();
            return false;
        }
        entry["bytes"] = json!(kept.len());
        entry["sha256"] = json!(format!("{:x}", Sha256::digest(&kept)));
        fs::write(path.join(name), kept).unwrap();
        true
    });
    fs::write(file, serde_json::to_vec(&manifest).unwrap()).unwrap();
}

// Ca 10, hồi quy, xanh trên mã cũ: bộ đọc chặn trước khi có việc nhập.
#[test]
fn package_missing_archive_records_is_rejected_by_the_reader() {
    for (kinds, reason) in [
        (&["archive_op"][..], "Invalid archive item"),
        (&["archive_op_item"][..], "Missing archive root"),
        (
            &["archive_op", "archive_op_item"][..],
            "Missing archive item",
        ),
    ] {
        let c = Case::new();
        shelve_arc(&c);
        let p = c.package();
        drop_records(&p, kinds);
        let t = Target::new();
        let error = apply(t.vault(), &p, Uuid::new_v4(), &[]).unwrap_err();
        assert_eq!(error.code, "io.unreadable");
        assert!(format!("{error:?}").contains(reason), "{error:?}");
        assert_eq!(count(t.vault(), "SELECT count(*) FROM op_jobs"), 0);
        assert_eq!(count(t.vault(), "SELECT count(*) FROM stories"), 0);
    }
}

// Ca 12, hồi quy, xanh trên mã cũ.
#[test]
fn backup_of_archived_arc_still_restores() {
    let c = Case::new();
    let op = shelve_arc(&c);
    let v = c.roundtrip();
    assert_eq!(state(&v, c.arc), archived(op));
    assert_eq!(operations(&v), operations(&c.f.vault));
}

// Miền hỗ trợ: gói Toàn Thư viện nhập vào kho cùng ID, Truyện mới có cảnh và Arc ở Lưu trữ.
#[test]
fn library_package_brings_a_new_story_with_archived_items() {
    let c = Case::new();
    let library = |c: &Case| {
        let mut codecs = CodecRegistry::default();
        codecs.register(&TimelineCodec).unwrap();
        capture_package(
            &c.f.vault,
            &CaptureRequest {
                destination: &c.dir.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Library,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &codecs,
            || false,
        )
        .unwrap()
        .directory
    };
    // Gói Toàn Thư viện chỉ phục hồi và nhập vào kho mang đúng ID nguồn.
    let id: [u8; 16] =
        c.write(|tx| Ok(tx.query_row("SELECT vault_id FROM vault_info", [], |r| r.get(0))?));
    let folder = c.dir.0.join("same-library");
    fs::create_dir(&folder).unwrap();
    let dest = Destination(folder.join("workspace"), Uuid::from_bytes(id));
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &library(&c),
            vault_folder: &folder,
            staging_root: &c.dir.0.join("staging"),
        },
        &readers(),
        &dest,
    )
    .unwrap();
    let v = Vault::open(&dest.0).unwrap();

    let source = &c.f.vault;
    let (_, context) = create_story(source);
    let key = create_timeline(source, context, OpId::new(), "Tuyến hai")
        .unwrap()
        .key;
    let scene = c.f.scene(key, "second story");
    let arc = create_arc(source, context, OpId::new(), "second arc", None, NOW).unwrap();
    add_arc_member(source, context, arc, OpId::new(), ArcTarget::Scene(scene)).unwrap();
    let whole = read_timeline(source, key).unwrap();
    let (arc_op, scene_op) = (OpId::new(), OpId::new());
    archive_arc(source, context, arc, arc_op, SHELVED_AT).unwrap();
    archive_scene(source, context, scene, scene_op, SHELVED_AT).unwrap();

    apply(&v, &library(&c), Uuid::new_v4(), &[]).unwrap();
    assert_eq!(state(&v, arc), archived(arc_op));
    assert_eq!(state(&v, scene), archived(scene_op));
    assert_eq!(operations(&v), operations(source));
    restore_arc(&v, context, arc, OpId::new(), NOW).unwrap();
    restore_scene(&v, context, scene, OpId::new(), NOW).unwrap();
    assert_eq!(read_timeline(&v, key).unwrap(), whole);
}

mod retry;

fn preview_archive(v: &Vault, p: &Path) -> crate::foundation::n1_vault::import::ImportPreview {
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    crate::foundation::n1_vault::import::vault_import_preview(v, p, &codecs, &readers()).unwrap()
}

// Nghiệm thu P-A64 ca 14: cùng một gói ở ba trạng thái đích.
#[test]
fn preview_archive_directions() {
    let c = Case::new();
    let live = c.package();
    shelve_arc(&c);
    shelve_scene(&c, c.scene);
    let archived = c.package();
    let empty = Target::new();
    let new = preview_archive(empty.vault(), &archived);
    assert!(new.items.is_empty());
    assert_eq!(new.same_count, 0);
    for omitted in [None, Some(c.arc), Some(c.scene)] {
        let dest = c.restore(&live).unwrap();
        let active = preview_archive(&dest, &archived);
        assert_eq!(active.items.len(), 2, "{:?}", active.items);
        for id in [c.arc, c.scene] {
            assert!(
                active
                    .items
                    .iter()
                    .any(|i| i.id == id && !i.identity_conflict)
            );
        }
        let decisions = active
            .items
            .iter()
            .filter(|i| Some(i.id) != omitted)
            .map(|i| (i.id, ImportDecision::KeepLocal))
            .collect::<Vec<_>>();
        let job = Uuid::new_v4();
        apply(&dest, &archived, job, &decisions).unwrap();
        let report = receipt(&dest, job);
        let pending = report["unresolved_items"].as_array().unwrap();
        assert_eq!(pending.len(), usize::from(omitted.is_some()), "{pending:?}");
        if let Some(id) = omitted {
            assert_eq!(
                pending[0]["item_key"],
                format!("object:{}", serde_json::json!({"object_id":id}))
            );
        }
    }
    let reverse = preview_archive(&c.f.vault, &live);
    assert!(reverse.items.is_empty(), "{:?}", reverse.items);
    assert_eq!(reverse.same_count, new.new_count);
}
