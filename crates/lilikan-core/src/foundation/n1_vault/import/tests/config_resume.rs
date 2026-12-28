//! Nghiệm thu P-A67 ca 10: ngắt giữa hai lô khi có dòng cấu hình và ngoại lệ trỏ đối tượng mô-đun.

use std::num::NonZeroUsize;

use rusqlite::{Connection, Transaction, params};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        id::OpId,
    },
    foundation::{
        n1_vault::{
            import::{ImportDecision, ImportRequest, stage_import_package, vault_import},
            jobs::JobPhase,
            object_registry::create_object,
            package::{
                ModuleRecords, PackageCodec, PackageSelection, RestoreCodec, RestoreCodecRegistry,
            },
        },
        n2_library::{LibStoryCreateReq, lib_story_create},
    },
};

struct ObjCodec {
    kind: &'static str,
    story: Uuid,
    obj: Uuid,
}

impl PackageCodec for ObjCodec {
    fn name(&self) -> &str {
        "test_cfg_obj"
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: vec![json!({
                "kind": self.kind,
                "codec_version": 1,
                "id": self.obj,
                "owner_scope_id": self.story,
            })],
            ..Default::default()
        })
    }
}

impl RestoreCodec for ObjCodec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }

    fn check_conflicts(
        &self,
        _: &Connection,
        _: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        Ok(vec![])
    }

    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            let id: Uuid = serde_json::from_value(record["id"].clone()).unwrap();
            let story: Uuid = serde_json::from_value(record["owner_scope_id"].clone()).unwrap();
            if crate::foundation::n1_vault::object_registry::read_object(tx, id)?.is_none() {
                create_object(tx, id, "idea", Some(story), 5)?;
            }
        }
        Ok(())
    }

    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

fn items(fixture: &Fixture, job: Uuid) -> Vec<(String, String)> {
    fixture
        .vault()
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare(
                "SELECT item_key, result FROM op_item_results WHERE job_id = ?1 ORDER BY item_key",
            )?;
            let rows = stmt
                .query_map([job.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(rows)
        })
        .unwrap()
}

fn init_vault_info(vault: &Vault) {
    vault
        .write(DbFile::Workspace, |tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, 1, ?3)",
                params![Uuid::new_v4().as_bytes(), version, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A67 ca 10: ngắt sau lô lõi (đã ghi feature_override) trước lô mô-đun
// và lô hoãn chứa policy_exception trỏ đối tượng mô-đun; chạy tiếp cùng kết quả,
// mỗi dòng đúng một biên nhận.
#[test]
fn c10_interrupted_between_batches_keeps_one_receipt_per_config_row() {
    let source = Fixture::new();
    init_vault_info(source.vault());
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    let obj = Uuid::new_v4();
    let exc = Uuid::new_v4();
    let context: Uuid = source
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 LIMIT 1",
                [story.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            create_object(tx, obj, "idea", Some(story), 5)?;
            tx.execute(
                "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
                 VALUES (?1, 'story', 'm07.props', 0, 0, 10)",
                [story.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO policy_exceptions
                 (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
                  evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
                 VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'idea', 'stamp-pkg', 'pkg', 10, NULL)",
                params![exc.as_bytes(), context.as_bytes(), obj.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let codec = ObjCodec {
        story,
        obj,
        kind: "idea",
    };
    let mut cap_codecs = CodecRegistry::default();
    cap_codecs.register(&codec).unwrap();
    let package = resume::capture(&source, story, &cap_codecs);

    let mut restore_codecs = RestoreCodecRegistry::default();
    restore_codecs.register(&codec).unwrap();

    let make_target = || {
        let dir = std::env::temp_dir().join(format!("lilikan-p-a67-{}", Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let ws = dir.join("workspace");
        let vault = Vault::open(&ws).unwrap();
        init_vault_info(&vault);
        let init_staged =
            stage_import_package(&vault, &package, Uuid::new_v4(), &restore_codecs).unwrap();
        vault_import(
            &vault,
            init_staged,
            &restore_codecs,
            &ImportRequest::default(),
        )
        .unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE feature_overrides SET enabled = 1, updated_utc_ms = 20 WHERE target_id = ?1",
                    [story.as_bytes()],
                )?;
                tx.execute(
                    "UPDATE policy_exceptions SET revoked_utc_ms = 9 WHERE exception_id = ?1",
                    [exc.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        drop(vault);
        let vault = Vault::open(&ws).unwrap();
        (dir, vault)
    };

    let req = ImportRequest {
        decisions: [(story, ImportDecision::TakeIncoming)].into(),
        allow_partial: false,
    };

    let (clean_dir, clean_vault) = make_target();
    let clean_job = Uuid::new_v4();
    let clean_staged =
        stage_import_package(&clean_vault, &package, clean_job, &restore_codecs).unwrap();
    let clean_res = vault_import(&clean_vault, clean_staged, &restore_codecs, &req).unwrap();
    assert_eq!(clean_res.status.phase, JobPhase::Done);
    let clean_receipt = clean_res.status.receipt.unwrap();

    let (dir, vault) = make_target();
    let job = Uuid::new_v4();
    let staged = stage_import_package(&vault, &package, job, &restore_codecs).unwrap();
    let point = "import.after_batch_commit";
    let (err, hits) = with_breakpoints(&[(point, NonZeroUsize::new(1).unwrap())], || {
        vault_import(&vault, staged, &restore_codecs, &req)
    })
    .unwrap();
    assert!(is_breakpoint(&err.unwrap_err(), point));
    assert_eq!(hits[point], 1);

    let ws = dir.join("workspace");
    drop(vault);
    let vault = Vault::open(&ws).unwrap();
    let staged = stage_import_package(&vault, &package, job, &restore_codecs).unwrap();
    let resumed = vault_import(&vault, staged, &restore_codecs, &req).unwrap();
    assert_eq!(resumed.status.phase, JobPhase::Done);
    assert_eq!(resumed.status.receipt.unwrap(), clean_receipt);
    assert_eq!(clean_receipt["unresolved_items"], json!([]));

    let fixture_like = Fixture {
        root: dir.clone(),
        vault: Some(vault),
    };
    let clean_like = Fixture {
        root: clean_dir.clone(),
        vault: Some(clean_vault),
    };
    let resumed_items = items(&fixture_like, job);
    assert_eq!(resumed_items, items(&clean_like, clean_job));
    assert_eq!(
        resumed_items
            .iter()
            .filter(|(k, _)| k.starts_with("feature_override:"))
            .count(),
        1
    );
    assert_eq!(
        resumed_items
            .iter()
            .filter(|(k, _)| k.starts_with("policy_exception:"))
            .count(),
        1
    );
    assert!(
        resumed_items
            .iter()
            .filter(
                |(k, _)| k.starts_with("feature_override:") || k.starts_with("policy_exception:")
            )
            .all(|(_, r)| r == "take_incoming"),
        "{resumed_items:?}"
    );
    drop(fixture_like);
    drop(clean_like);
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(clean_dir);
}

// Hồi quy vòng 1 PR #848 (Bất biến 4, 8 · ca 10): nhập Truyện mới không chọn gì,
// ngắt sau lô lõi (đã ghi story:, scope:, feature_override:, chưa có object: trong gói)
// rồi chạy tiếp vẫn phải nạp policy_exception như chạy một mạch.
#[test]
fn c10_new_story_interrupted_between_batches_loads_policy_exception() {
    let source = Fixture::new();
    init_vault_info(source.vault());
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    let obj = Uuid::new_v4();
    let exc = Uuid::new_v4();
    let context: Uuid = source
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 LIMIT 1",
                [story.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            create_object(tx, obj, "idea", Some(story), 5)?;
            tx.execute(
                "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
                 VALUES (?1, 'story', 'm07.props', 0, 0, 10)",
                [story.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO policy_exceptions
                 (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
                  evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
                 VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'idea', 'stamp-pkg', 'pkg', 10, NULL)",
                params![exc.as_bytes(), context.as_bytes(), obj.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let codec = ObjCodec {
        story,
        obj,
        kind: "idea",
    };
    let mut cap_codecs = CodecRegistry::default();
    cap_codecs.register(&codec).unwrap();
    let package = resume::capture(&source, story, &cap_codecs);

    let mut restore_codecs = RestoreCodecRegistry::default();
    restore_codecs.register(&codec).unwrap();

    let make_empty_target = || {
        let dir = std::env::temp_dir().join(format!("lilikan-p-a67-new-{}", Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let ws = dir.join("workspace");
        let vault = Vault::open(&ws).unwrap();
        init_vault_info(&vault);
        (dir, vault)
    };

    let req = ImportRequest::default();

    let (clean_dir, clean_vault) = make_empty_target();
    let clean_job = Uuid::new_v4();
    let clean_staged =
        stage_import_package(&clean_vault, &package, clean_job, &restore_codecs).unwrap();
    let clean_res = vault_import(&clean_vault, clean_staged, &restore_codecs, &req).unwrap();
    assert_eq!(clean_res.status.phase, JobPhase::Done);
    let clean_receipt = clean_res.status.receipt.unwrap();
    assert_eq!(clean_receipt["unresolved_items"], json!([]));

    let (dir, vault) = make_empty_target();
    let job = Uuid::new_v4();
    let staged = stage_import_package(&vault, &package, job, &restore_codecs).unwrap();
    let point = "import.after_batch_commit";
    let (err, hits) = with_breakpoints(&[(point, NonZeroUsize::new(1).unwrap())], || {
        vault_import(&vault, staged, &restore_codecs, &req)
    })
    .unwrap();
    assert!(is_breakpoint(&err.unwrap_err(), point));
    assert_eq!(hits[point], 1);

    let ws = dir.join("workspace");
    drop(vault);
    let vault = Vault::open(&ws).unwrap();
    let staged = stage_import_package(&vault, &package, job, &restore_codecs).unwrap();
    let resumed = vault_import(&vault, staged, &restore_codecs, &req).unwrap();
    assert_eq!(resumed.status.phase, JobPhase::Done);
    assert_eq!(resumed.status.receipt.unwrap(), clean_receipt);

    let fixture_like = Fixture {
        root: dir.clone(),
        vault: Some(vault),
    };
    let clean_like = Fixture {
        root: clean_dir.clone(),
        vault: Some(clean_vault),
    };
    let resumed_items = items(&fixture_like, job);
    assert_eq!(resumed_items, items(&clean_like, clean_job));
    assert!(
        resumed_items
            .iter()
            .filter(
                |(k, _)| k.starts_with("feature_override:") || k.starts_with("policy_exception:")
            )
            .all(|(_, r)| r == "take_incoming"),
        "{resumed_items:?}"
    );
    assert_eq!(
        fixture_like
            .vault()
            .read(DbFile::Workspace, |db| Ok(db.query_row(
                "SELECT count(*) FROM policy_exceptions WHERE exception_id = ?1",
                [exc.as_bytes()],
                |row| row.get::<_, i64>(0),
            )?))
            .unwrap(),
        1
    );
    drop(fixture_like);
    drop(clean_like);
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(clean_dir);
}

// Ca kề bên vòng 1 PR #848: Quyển mới dưới Truyện đã có ở máy, ngắt giữa hai lô không chọn gì;
// policy_exception của Truyện cũ vẫn phải báo conflict.state như chạy một mạch.
#[test]
fn c10_new_volume_under_existing_story_keeps_existing_story_exception_unresolved() {
    use crate::foundation::n2_library::{LibVolumeCreateReq, lib_volume_create};

    let source = Fixture::new();
    init_vault_info(source.vault());
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let base_pkg = resume::capture(&source, story.0, &CodecRegistry::default());

    let _vol = lib_volume_create(
        source.vault(),
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        2,
    )
    .unwrap();
    let obj = Uuid::new_v4();
    let exc = Uuid::new_v4();
    let context: Uuid = source
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 LIMIT 1",
                [story.0.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            create_object(tx, obj, "idea", Some(story.0), 5)?;
            tx.execute(
                "INSERT INTO policy_exceptions
                 (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
                  evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
                 VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'idea', 'stamp-pkg', 'pkg', 10, NULL)",
                params![exc.as_bytes(), context.as_bytes(), obj.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let codec = ObjCodec {
        kind: "idea",
        story: story.0,
        obj,
    };
    let mut cap_codecs = CodecRegistry::default();
    cap_codecs.register(&codec).unwrap();
    let package = resume::capture(&source, story.0, &cap_codecs);

    let mut restore_codecs = RestoreCodecRegistry::default();
    restore_codecs.register(&codec).unwrap();

    let make_target_with_story = || {
        let dir = std::env::temp_dir().join(format!("lilikan-p-a67-vol-{}", Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let ws = dir.join("workspace");
        let vault = Vault::open(&ws).unwrap();
        init_vault_info(&vault);
        let base_staged =
            stage_import_package(&vault, &base_pkg, Uuid::new_v4(), &restore_codecs).unwrap();
        vault_import(
            &vault,
            base_staged,
            &restore_codecs,
            &ImportRequest::default(),
        )
        .unwrap();
        drop(vault);
        let vault = Vault::open(&ws).unwrap();
        (dir, vault)
    };

    let req = ImportRequest::default();

    let (clean_dir, clean_vault) = make_target_with_story();
    let clean_job = Uuid::new_v4();
    let clean_staged =
        stage_import_package(&clean_vault, &package, clean_job, &restore_codecs).unwrap();
    let clean_res = vault_import(&clean_vault, clean_staged, &restore_codecs, &req).unwrap();
    assert_eq!(clean_res.status.phase, JobPhase::Done);
    let clean_receipt = clean_res.status.receipt.unwrap();
    let clean_unresolved = clean_receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(clean_unresolved.len(), 1, "{clean_unresolved:?}");
    assert!(
        clean_unresolved[0]["item_key"]
            .as_str()
            .unwrap()
            .starts_with("policy_exception:")
    );

    let (dir, vault) = make_target_with_story();
    let job = Uuid::new_v4();
    let staged = stage_import_package(&vault, &package, job, &restore_codecs).unwrap();
    let point = "import.after_batch_commit";
    let (err, hits) = with_breakpoints(&[(point, NonZeroUsize::new(1).unwrap())], || {
        vault_import(&vault, staged, &restore_codecs, &req)
    })
    .unwrap();
    assert!(is_breakpoint(&err.unwrap_err(), point));
    assert_eq!(hits[point], 1);

    let ws = dir.join("workspace");
    drop(vault);
    let vault = Vault::open(&ws).unwrap();
    let staged = stage_import_package(&vault, &package, job, &restore_codecs).unwrap();
    let resumed = vault_import(&vault, staged, &restore_codecs, &req).unwrap();
    assert_eq!(resumed.status.phase, JobPhase::Done);
    assert_eq!(resumed.status.receipt.unwrap(), clean_receipt);

    let fixture_like = Fixture {
        root: dir.clone(),
        vault: Some(vault),
    };
    let clean_like = Fixture {
        root: clean_dir.clone(),
        vault: Some(clean_vault),
    };
    assert_eq!(items(&fixture_like, job), items(&clean_like, clean_job));
    assert_eq!(
        fixture_like
            .vault()
            .read(DbFile::Workspace, |db| Ok(db.query_row(
                "SELECT count(*) FROM policy_exceptions WHERE exception_id = ?1",
                [exc.as_bytes()],
                |row| row.get::<_, i64>(0),
            )?))
            .unwrap(),
        0
    );
    drop(fixture_like);
    drop(clean_like);
    let _ = fs::remove_dir_all(dir);
    let _ = fs::remove_dir_all(clean_dir);
}

// Nghiệm thu P-A64, quyết định TL 28/12: sổ khai loại mới trước khi N1 biết tên loại.
#[test]
fn preview_unfamiliar_object_kind() {
    let f = Fixture::new();
    init_vault_info(f.vault());
    let story = lib_story_create(f.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    let obj = Uuid::new_v4();
    let codec = ObjCodec {
        kind: "future_item",
        story,
        obj,
    };
    let mut writers = CodecRegistry::default();
    writers.register(&codec).unwrap();
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&codec).unwrap();
    let path = resume::capture(&f, story, &writers);
    let mut core = fs::read(path.join(CORE)).unwrap();
    serde_json::to_writer(&mut core,&json!({
        "kind":"object","codec_version":1,"object_id":obj,"object_kind":codec.kind,
        "owner_part":"test_cfg_obj","owner_scope_id":story,"lifecycle":"active","archive_op_id":null,
        "presence":"present","created_utc_ms":1,"updated_utc_ms":2
    })).unwrap();
    core.push(b'\n');
    rewrite(&path, CORE, "records", &core);
    let preview = || vault_import_preview(f.vault(), &path, &writers, &readers).unwrap();
    let first = preview();
    assert_eq!((first.new_count, first.same_count), (1, 1));
    f.vault().write(DbFile::Workspace,|tx|{
        tx.execute("INSERT INTO objects (object_id,kind,owner_part,owner_scope_id,lifecycle,presence,created_utc_ms,updated_utc_ms)
        VALUES (?1,?2,'test_cfg_obj',?3,'active','present',1,3)",params![obj.as_bytes(),codec.kind,story.as_bytes()])?;
        Ok(())
    }).unwrap();
    let next = preview();
    assert_eq!(next.items.len(), 1);
    let item = &next.items[0];
    assert_eq!((item.id, item.kind.as_str()), (obj, codec.kind));
    assert!(item.title.is_none() && !item.take_incoming_allowed);
}
