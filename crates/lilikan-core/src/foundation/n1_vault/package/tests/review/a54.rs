//! Nghiệm thu P-A54 với codec giả khai cha ngoài các loại dựng sẵn của N1.
use super::*;
use crate::foundation::n1_vault::{
    archive::archive,
    import::{
        ImportDecision, ImportLoadContext, ImportRequest, stage_import_package, vault_import,
    },
    package::{RestoreCodec, RestoreCodecRegistry, open_package},
    rebuild::{
        RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
        VerifiedWorkspace, vault_backup_restore,
    },
};
use rusqlite::{Connection, Transaction};
use std::collections::BTreeSet;

const P: Uuid = Uuid::from_u128(701);
const Q: Uuid = Uuid::from_u128(702);
const R: Uuid = Uuid::from_u128(703);
struct Wire(Vec<Value>);
impl PackageCodec for Wire {
    fn capture_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        self.import_parent(row)
    }
    fn name(&self) -> &str {
        "wiki"
    }
    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        if row["kind"] == "test_child" {
            &[("profile_id", "wiki_profile")]
        } else {
            &[]
        }
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.0.clone(),
            ..Default::default()
        })
    }
}
fn id(row: &Value, key: &str) -> Uuid {
    serde_json::from_value(row[key].clone()).unwrap()
}
impl RestoreCodec for Wire {
    fn supports_incoming(
        &self,
        _: &Connection,
        _: &Value,
        _: &[Value],
    ) -> Result<crate::foundation::n1_vault::package::IncomingSupport, AppError> {
        Ok(crate::foundation::n1_vault::package::IncomingSupport::Allowed)
    }
    fn name(&self) -> &str {
        "wiki"
    }
    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        if row["kind"] == "test_child" {
            &[("profile_id", "wiki_profile")]
        } else {
            &[]
        }
    }
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        (row["kind"] == "test_child").then_some(("profile_id", "wiki_profile"))
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        tx.execute_batch("CREATE TABLE IF NOT EXISTS test_children(id BLOB PRIMARY KEY,parent BLOB REFERENCES objects(object_id))")?;
        for row in rows {
            let key = id(row, "id");
            if row["kind"] == "test_child" {
                tx.execute(
                    "INSERT INTO test_children VALUES(?1,?2)",
                    params![key.as_bytes(), id(row, "profile_id").as_bytes()],
                )?;
            } else {
                // Gói cũ không mang dòng sổ riêng cho hồ sơ độc lập.
                if !tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1)",
                    [key.as_bytes()],
                    |r| r.get::<_, bool>(0),
                )? {
                    assert!(
                        !rows.iter().any(|r| r["kind"] == "test_child"),
                        "missing parent ledger before loading children"
                    );
                    create_object(
                        tx,
                        key,
                        "wiki_profile",
                        Some(id(row, "owner_scope_id")),
                        100,
                    )?;
                }
                tx.execute("INSERT INTO wiki_profiles(profile_id,title,created_utc_ms,updated_utc_ms) VALUES(?1,?2,100,100)",params![key.as_bytes(),row["title"].as_str()])?;
            }
        }
        Ok(())
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replace: &BTreeSet<Uuid>,
        _: &ImportLoadContext,
    ) -> Result<(), AppError> {
        assert_eq!(replace, &BTreeSet::from([P]));
        for row in rows {
            if row["kind"] == "wiki_profile" {
                assert_eq!(id(row, "id"), P);
                tx.execute(
                    "UPDATE wiki_profiles SET title=?1 WHERE profile_id=?2",
                    params![row["title"].as_str(), P.as_bytes()],
                )?;
            } else {
                self.load(tx, std::slice::from_ref(row))?;
            }
        }
        Ok(())
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        for row in rows {
            let key = id(row, "id");
            let found = if row["kind"] == "test_child" {
                db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM test_children WHERE id=?1 AND parent=?2)",
                    params![key.as_bytes(), id(row, "profile_id").as_bytes()],
                    |r| r.get::<_, bool>(0),
                )?
            } else {
                db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM wiki_profiles WHERE profile_id=?1 AND title=?2)",
                    params![key.as_bytes(), row["title"].as_str()],
                    |r| r.get(0),
                )?
            };
            if !found {
                return Err(AppError::new("io.unreadable"));
            }
        }
        Ok(())
    }
}
fn profile(scope: Uuid) -> Value {
    json!({"kind":"wiki_profile","id":P,"codec_version":1,"owner_scope_id":scope,"title":"Incoming","created_utc_ms":100,"updated_utc_ms":100})
}
fn children() -> Vec<Value> {
    [Q, R]
        .map(|child| json!({"kind":"test_child","codec_version":1,"id":child,"profile_id":P}))
        .to_vec()
}
fn emit(f: &Fixture, v: &Vault, scope: Scope, rows: Vec<Value>) -> (PathBuf, Vec<Value>) {
    let wire = Wire(rows);
    let mut codecs = CodecRegistry::default();
    codecs.register(&wire).unwrap();
    let path = capture_package(v, &request(f, scope), &codecs, || false)
        .unwrap()
        .directory;
    let records = open_package(&path, &codecs).unwrap().records;
    (path, records)
}
fn operation(root: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: root,
        reason: None,
        now: 110,
    }
}
fn group(collision: bool) {
    let f = Fixture::new();
    let lib = fixture::LIBRARY;
    let op = operation(P);
    f.vault
        .write(DbFile::Workspace, |tx| {
            for key in [P, Q, R] {
                create_object(tx, key, "wiki_profile", Some(lib), 100)?;
            }
            archive(tx, &op, &[Q])?;
            archive(tx, &operation(R), &[])
        })
        .unwrap();
    let mut rows = vec![profile(lib)];
    if collision {
        rows.push(json!({"kind":"revision","codec_version":1,"id":R}));
    }
    let (_, out) = emit(&f, &f.vault, Scope::Story(STORY), rows);
    let ops: Vec<_> = out.iter().filter(|r| r["kind"] == "archive_op").collect();
    assert_eq!(ops.len(), 1);
    assert_eq!(id(ops[0], "root_object_id"), P);
    assert_eq!(id(ops[0], "op_id"), op.op_id.0);
    for kind in ["archive_op_item", "object"] {
        let mut members = Vec::new();
        for row in out.iter().filter(|r| r["kind"] == kind) {
            let key = id(row, "object_id");
            if kind == "object" {
                assert_eq!(row["lifecycle"], "archived");
                assert_eq!(row["object_kind"], "wiki_profile");
                assert_eq!(id(row, "archive_op_id"), op.op_id.0);
            } else {
                assert_eq!(id(row, "op_id"), op.op_id.0);
            }
            members.push(key);
        }
        members.sort();
        assert_eq!(members, [P, Q]);
    }
    let shared: Vec<_> = out
        .iter()
        .filter(|r| r["kind"] == "scope_shared_ref")
        .collect();
    assert_eq!(shared.len(), f.hashes.len());
    assert!(shared.iter().all(|r| r["object_kind"] == "asset"));
}
// Nghiệm thu P-A54 ca 2.
#[test]
fn captures_whole_group() {
    group(false)
}
// Nghiệm thu P-A54 ca 3.
#[test]
fn skips_revision_collision() {
    group(true)
}

fn parent_package(f: &Fixture, archived: bool) -> (Uuid, PathBuf, Vec<Value>) {
    let (v, _) = open_vault(f, "source");
    let story = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    v.write(DbFile::Workspace, |tx| {
        create_object(tx, P, "wiki_profile", Some(story), 100)?;
        if archived {
            archive(tx, &operation(P), &[])?;
        }
        Ok(())
    })
    .unwrap();
    let mut records = vec![profile(story)];
    records.extend(children());
    let (path, rows) = emit(f, &v, Scope::Story(story), records);
    (story, path, rows)
}
static READER: Wire = Wire(Vec::new());
fn readers() -> RestoreCodecRegistry<'static> {
    let mut reg = RestoreCodecRegistry::default();
    reg.register(&READER).unwrap();
    reg
}
struct Registry(PathBuf);
impl RestoreRegistry for Registry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(Uuid::new_v4()))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(w.directory(), &self.0)?)
    }
}
fn import(v: &Vault, path: &Path, choice: Option<ImportDecision>) -> Result<(), AppError> {
    let codecs = readers();
    let staged = stage_import_package(v, path, Uuid::new_v4(), &codecs)?;
    vault_import(
        v,
        staged,
        &codecs,
        &ImportRequest {
            decisions: choice.into_iter().map(|c| (P, c)).collect(),
            ..Default::default()
        },
    )?;
    Ok(())
}
fn state(v: &Vault) -> Vec<(Uuid, String, i64)> {
    v.read(DbFile::Workspace,|db|{
 let mut stmt=db.prepare("SELECT profile_id,title,(SELECT count(*) FROM test_children WHERE parent=profile_id) FROM wiki_profiles ORDER BY title")?;
 Ok(stmt.query_map([],|r|Ok((Uuid::from_bytes(r.get(0)?),r.get(1)?,r.get(2)?)))?.collect::<Result<_,_>>()?)
 }).unwrap()
}
// Nghiệm thu P-A54 ca 4: hai con chung một cha.
#[test]
fn exact_parent() {
    let f = Fixture::new();
    let (scope, _, rows) = parent_package(&f, false);
    let ledger: Vec<_> = rows
        .iter()
        .filter(|r| r["kind"] == "object" && r["object_id"] == json!(P))
        .collect();
    assert_eq!(ledger.len(), 1);
    let row = ledger[0];
    assert_eq!(row["object_kind"], "wiki_profile");
    assert_eq!(row["owner_part"], "m02_wiki");
    assert_eq!(row["owner_scope_id"], json!(scope));
    assert_eq!(row["lifecycle"], "active");
    assert_eq!(row["presence"], "present");
    assert_eq!(row["created_utc_ms"], 100);
    assert_eq!(row["updated_utc_ms"], 100);
}
// Nghiệm thu P-A54 ca 4: phục hồi độc lập với nhập.
#[test]
fn restore_parent() {
    let f = Fixture::new();
    let (_, path, _) = parent_package(&f, false);
    let reg = Registry(f.root.join("restored"));
    let folder = f.root.join("folder");
    fs::create_dir(&folder).unwrap();
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &path,
            vault_folder: &folder,
            staging_root: &f.root.join("staging"),
        },
        &readers(),
        &reg,
    )
    .unwrap();
    assert_eq!(
        state(&Vault::open(&reg.0).unwrap()),
        [(P, "Incoming".into(), 2)]
    );
}
// Nghiệm thu P-A54 ca 4: nhập lần đầu.
#[test]
fn first_import() {
    let f = Fixture::new();
    let (_, path, _) = parent_package(&f, false);
    let (v, _) = open_vault(&f, "target");
    import(&v, &path, None).unwrap();
    assert_eq!(state(&v), [(P, "Incoming".into(), 2)]);
}
fn decide(choice: ImportDecision) {
    let f = Fixture::new();
    let (story, path, _) = parent_package(&f, false);
    let (v, _) = open_vault(&f, "target");
    // Nhập Truyện trước để cha ở máy có cùng phạm vi với bản gói.
    let source = Vault::open(f.root.join("source")).unwrap();
    let (baseline, _) = emit(&f, &source, Scope::Story(story), vec![profile(story)]);
    import(&v, &baseline, None).unwrap();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE wiki_profiles SET title='Local' WHERE profile_id=?1",
            [P.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(state(&v), [(P, "Local".into(), 0)]);
    import(&v, &path, Some(choice)).unwrap();
    let result = state(&v);
    let local = (P, "Local".into(), 0);
    match choice {
        ImportDecision::KeepLocal => assert_eq!(result, [local]),
        ImportDecision::TakeIncoming => assert_eq!(result, [(P, "Incoming".into(), 2)]),
        ImportDecision::Copy => {
            assert_eq!(result.len(), 2);
            assert_ne!(result[0].0, P);
            assert_eq!(result, [(result[0].0, "Incoming".into(), 2), local]);
        }
    }
}
// Nghiệm thu P-A54 ca 5: mỗi quyết định dùng kho đích riêng.
#[test]
fn keep_local() {
    decide(ImportDecision::KeepLocal)
}
#[test]
fn take_incoming() {
    decide(ImportDecision::TakeIncoming)
}
#[test]
fn copy_parent() {
    decide(ImportDecision::Copy)
}

// Nghiệm thu P-A54 ca 6, hồi quy xanh trên mã cũ.
#[test]
fn excludes_other_story() {
    let f = Fixture::new();
    f.vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, P, "wiki_profile", Some(fixture::OTHER), 100)
        })
        .unwrap();
    let (_, rows) = emit(&f, &f.vault, Scope::Story(STORY), vec![]);
    assert!(
        !rows
            .iter()
            .any(|r| r["id"] == json!(P) || r["object_id"] == json!(P))
    );
}
// Nghiệm thu P-A54 ca 7, hồi quy xanh trên mã cũ.
#[test]
fn archived_parent_once() {
    let f = Fixture::new();
    let (_, _, rows) = parent_package(&f, true);
    let ledger: Vec<_> = rows
        .iter()
        .filter(|r| r["kind"] == "object" && r["object_id"] == json!(P))
        .collect();
    assert_eq!(ledger.len(), 1);
    assert_eq!(ledger[0]["lifecycle"], "archived");
}
// Nghiệm thu P-A54 ca 8: chỉ bỏ dòng sổ cha, giữ lô và kê khai hợp lệ.
#[test]
fn rejects_missing_parent() {
    let f = Fixture::new();
    let (_, path, _) = parent_package(&f, false);
    let mut manifest = load_manifest(&path);
    let mut removed = 0;
    for file in manifest["files"].as_array_mut().unwrap() {
        let name = file["path"].as_str().unwrap();
        if !name.starts_with("records/core") {
            continue;
        }
        let batch = path.join(name);
        let raw = fs::read_to_string(&batch).unwrap();
        let kept: String = raw
            .split_inclusive('\n')
            .filter(|line| {
                let row: Value = serde_json::from_str(line).unwrap();
                row["kind"] != "object" || row["object_id"] != json!(P)
            })
            .collect();
        removed += raw.lines().count() - kept.lines().count();
        file["bytes"] = json!(kept.len());
        file["sha256"] = json!(format!("{:x}", Sha256::digest(kept.as_bytes())));
        fs::write(batch, kept).unwrap();
    }
    fs::write(
        path.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    let (v, _) = open_vault(&f, "target");
    let err = import(&v, &path, None).unwrap_err();
    assert_eq!(err.code, "io.unreadable");
    assert!(
        err.detail
            .as_deref()
            .unwrap_or_default()
            .contains("Missing import parent wiki_profile"),
        "{err:?}"
    );
    assert_eq!(removed, 1);
}
// Nghiệm thu P-A54 ca 8, dạng gói cũ không có khai báo cha.
#[test]
fn reads_legacy_profile() {
    let f = Fixture::new();
    f.vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, P, "wiki_profile", Some(STORY), 100)
        })
        .unwrap();
    let (_, rows) = emit(&f, &f.vault, Scope::Story(STORY), vec![profile(STORY)]);
    assert!(
        rows.iter()
            .any(|r| r["kind"] == "wiki_profile" && r["id"] == json!(P))
    );
    assert!(
        !rows
            .iter()
            .any(|r| r["kind"] == "object" && r["object_id"] == json!(P))
    );
}
// Gói Truyện có trước P-A54, chép nguyên byte từ mẫu D03: hồ sơ đứng riêng, không có dòng sổ.
// Mã băm cũng ghi cứng, để bộ ghi và bộ đọc cùng đổi thì ca vẫn thấy gói cũ hỏng.
const LEGACY_FILES: [(&str, &str); 3] = [
    (
        "manifest.json",
        r#"{"format_version":2,"min_reader_format_version":2,"package_id":"66587c41-95b0-4240-8e35-000000000503",
"kind":"story","scope":{"kind":"story","id":"00000000-0000-0000-0000-000000000010"},
"created_utc_ms":2,"snapshot_commit_seq":2,"policy_version":1,"config_version":1,"history_level":"full",
"external_endpoints":[],"module_codecs":{"wiki":"records/modules/wiki"},"files":[
{"path":"records/core/000001.jsonl","kind":"records","bytes":1271,"sha256":"657e3bf973cf7d06d178854df706717282e319ecdf997ff70bca24dd389a2f2a"},
{"path":"records/modules/wiki/000001.jsonl","kind":"records","bytes":224,"sha256":"84649cdad12c1d09c3f2fd2be14e0e346724a6b7cf2688f6129a223a45c35713","codec":"wiki"}]}"#,
    ),
    (
        "records/core/000001.jsonl",
        r#"{"codec_version":1,"created_utc_ms":1,"id":"00000000-0000-0000-0000-000000000001","kind":"library"}
{"codec_version":1,"created_utc_ms":1,"kind":"scope","scope_id":"00000000-0000-0000-0000-000000000001","scope_kind":"library"}
{"codec_version":1,"context_kind":"library","created_utc_ms":1,"id":"00000000-0000-0000-0000-000000000002","kind":"context","name":null,"scope_id":"00000000-0000-0000-0000-000000000001"}
{"codec_version":1,"created_utc_ms":1,"id":"00000000-0000-0000-0000-000000000010","kind":"story","title":"Mùa gió chướng","updated_utc_ms":1}
{"codec_version":1,"created_utc_ms":1,"kind":"scope","scope_id":"00000000-0000-0000-0000-000000000010","scope_kind":"story"}
{"codec_version":1,"context_kind":"main","created_utc_ms":1,"id":"00000000-0000-0000-0000-000000000011","kind":"context","name":"Nhánh chính","scope_id":"00000000-0000-0000-0000-000000000010"}
{"builtin":1,"codec_version":1,"counts_in_order":1,"kind":"chapter_kind","kind_id":"main","name":"Chương","numbering":"main_seq","sort":0,"story_id":"00000000-0000-0000-0000-000000000010"}
{"builtin":1,"codec_version":1,"counts_in_order":1,"kind":"chapter_kind","kind_id":"side","name":"Ngoại truyện","numbering":"main_seq","sort":0,"story_id":"00000000-0000-0000-0000-000000000010"}
"#,
    ),
    (
        "records/modules/wiki/000001.jsonl",
        r#"{"codec_version":1,"created_utc_ms":1,"id":"00000000-0000-0000-0000-000000000021","kind":"wiki_profile","owner_scope_id":"00000000-0000-0000-0000-000000000010","profile_type":"character","title":"Hạnh","updated_utc_ms":1}
"#,
    ),
];

// Nghiệm thu P-C33 dòng 5 (P-A54 ca 8): gói cũ ghi cố định, không qua bộ ghi hôm nay.
#[test]
fn reads_frozen_legacy_package() {
    let f = Fixture::new();
    let path = f.destination.join("legacy");
    for (name, text) in LEGACY_FILES {
        let file = path.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let (v, _) = open_vault(&f, "target");
    import(&v, &path, None).unwrap();
    let id = Uuid::from_u128(0x21);
    assert_eq!(state(&v), [(id, "Hạnh".into(), 0)]);
    let ledger = v.read_object(id).unwrap().unwrap();
    assert_eq!(ledger.kind, "wiki_profile");
    assert_eq!(ledger.owner_scope_id, Some(Uuid::from_u128(0x10)));
}
// Nghiệm thu P-A54 ca 9, hồi quy xanh trên mã cũ.
#[test]
fn library_item_unchanged() {
    let f = Fixture::new();
    f.vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, P, "wiki_profile", Some(fixture::LIBRARY), 100)?;
            archive(tx, &operation(P), &[])
        })
        .unwrap();
    let (_, before) = emit(&f, &f.vault, Scope::LibraryItem(DRAFT), vec![]);
    let mut extra = children();
    extra.push(profile(fixture::LIBRARY));
    let (_, mut after) = emit(&f, &f.vault, Scope::LibraryItem(DRAFT), extra);
    after.retain(|r| !matches!(r["kind"].as_str(), Some("test_child" | "wiki_profile")));
    assert_eq!(before, after);
}
