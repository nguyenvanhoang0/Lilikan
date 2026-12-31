//! Nghiệm thu P-A44 bằng bộ đọc, bộ dựng và hàng ghi thật.
use std::sync::Mutex;

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::*;
use crate::foundation::n1_vault::{
    package::{
        ExternalEndpoint, ExternalObject, ModuleRecords, PackageCodec, PackageSelection,
        RestoreCodec,
    },
    rebuild::{
        RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
        VerifiedWorkspace, vault_backup_restore,
    },
};

const Z: Uuid = Uuid::from_u128(42);
const OWNER: &str = "m02_wiki";
const KIND: &str = "wiki_profile";

#[derive(Debug, PartialEq, Eq)]
struct Ledger {
    kind: String,
    owner: String,
    scope: Option<[u8; 16]>,
    lifecycle: String,
    presence: String,
    created: i64,
    updated: i64,
}

fn ledger(db: &Connection, id: Uuid) -> rusqlite::Result<Option<Ledger>> {
    db.query_row(
        "SELECT kind, owner_part, owner_scope_id, lifecycle, presence, created_utc_ms,
                updated_utc_ms FROM objects WHERE object_id=?1",
        [id.as_bytes()],
        |r| {
            Ok(Ledger {
                kind: r.get(0)?,
                owner: r.get(1)?,
                scope: r.get(2)?,
                lifecycle: r.get(3)?,
                presence: r.get(4)?,
                created: r.get(5)?,
                updated: r.get(6)?,
            })
        },
    )
    .optional()
}

fn z(vault: &Vault) -> Option<Ledger> {
    vault
        .read(DbFile::Workspace, |db| Ok(ledger(db, Z)?))
        .unwrap()
}

fn seed(
    vault: &Vault,
    id: Uuid,
    kind: &str,
    owner: &str,
    scope: Option<Uuid>,
    lifecycle: &str,
    presence: &str,
) {
    vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO objects(object_id, kind, owner_part, owner_scope_id,
                 lifecycle, presence, created_utc_ms, updated_utc_ms) VALUES (?1,?2,?3,?4,?5,?6,100,120)",
            params![id.as_bytes(),kind,owner,scope.as_ref().map(Uuid::as_bytes),lifecycle,presence],
        )?;
        Ok(())
    }).unwrap();
}

#[derive(Default)]
struct Fake {
    check_bindings: bool,
    answers: Mutex<Vec<(Uuid, bool)>>,
    records: Vec<Value>,
    observed: Mutex<Vec<(Uuid, Ledger)>>,
    loaded: Mutex<Vec<Uuid>>,
    checked: Mutex<Vec<Uuid>>,
    fail_after_load: bool,
}

impl PackageCodec for Fake {
    fn anchor_bindings(
        &self,
        _: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        if self.check_bindings {
            &[
                ("parts[]", "anchor_id", "binding_no", "doc_id"),
                ("", "anchor_id", "binding_no", "doc_id"),
            ]
        } else {
            &[]
        }
    }

    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        _: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let records = self
            .records
            .iter()
            .filter(|row| {
                selection.contains_object(record_id(row))
                    || (row["profile_id"] == json!(Z) && selection.contains_object(Z))
            })
            .cloned()
            .collect::<Vec<_>>();
        Ok(ModuleRecords {
            external_endpoints: records
                .iter()
                .filter_map(|row| {
                    endpoint(row).map(|end| ExternalEndpoint {
                        id: end.id,
                        kind: end.kind,
                        reason: "out_of_scope".into(),
                    })
                })
                .collect(),
            records,
            ..Default::default()
        })
    }
}

fn record_id(record: &Value) -> Uuid {
    serde_json::from_value(record["id"].clone()).unwrap()
}

fn endpoint(record: &Value) -> Option<ExternalObject> {
    let value = &record["external"];
    value.is_object().then(|| ExternalObject {
        id: serde_json::from_value(value["id"].clone()).unwrap(),
        kind: value["kind"].as_str().unwrap().to_string(),
        owner_scope_id: serde_json::from_value(value["scope"].clone()).unwrap(),
        purged: value["purged"].as_bool().unwrap(),
    })
}

impl RestoreCodec for Fake {
    fn anchor_bindings(
        &self,
        _: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        if self.check_bindings {
            &[
                ("parts[]", "anchor_id", "binding_no", "doc_id"),
                ("", "anchor_id", "binding_no", "doc_id"),
            ]
        } else {
            &[]
        }
    }

    fn name(&self) -> &str {
        "wiki"
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        assert_eq!(record["kind"], KIND);
        let _ = endpoint(record);
        Ok(())
    }

    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        Ok(endpoint(record).into_iter().collect())
    }

    fn check_conflicts(
        &self,
        _: &Connection,
        records: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        self.checked
            .lock()
            .unwrap()
            .extend(records.iter().map(record_id));
        Ok(vec![])
    }

    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        &[("subject", "doc")]
    }
    fn load_import(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        for row in rows {
            if let Some(id) = row["subject"].as_str() {
                let id = Uuid::parse_str(id).unwrap();
                self.answers
                    .lock()
                    .unwrap()
                    .push((id, ctx.keeps_local_doc(id)));
            }
        }
        self.load(tx, rows)
    }
    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        let mut ordered = records.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|record| endpoint(record).is_none());
        for record in ordered {
            let id = record_id(record);
            self.loaded.lock().unwrap().push(id);
            if let Some(end) = endpoint(record) {
                let row = ledger(tx, end.id)?.ok_or_else(|| {
                    AppError::new("internal.bug").with_detail(
                        "codec could not see the external ledger row before writing the reference",
                    )
                })?;
                self.observed.lock().unwrap().push((id, row));
                tx.execute_batch(
                    "CREATE TABLE IF NOT EXISTS test_refs (
                    source BLOB PRIMARY KEY REFERENCES objects(object_id),
                    target BLOB REFERENCES objects(object_id)
                ) STRICT",
                )?;
                tx.execute(
                    "INSERT INTO test_refs VALUES (?1,?2)",
                    params![id.as_bytes(), end.id.as_bytes()],
                )?;
            }
            if ledger(tx, id)?.is_none() {
                let scope = serde_json::from_value(record["owner_scope_id"].clone()).unwrap();
                crate::foundation::n1_vault::object_registry::create_object(
                    tx, id, KIND, scope, 100,
                )?;
            }
            tx.execute(
                "INSERT INTO wiki_profiles(profile_id,title,created_utc_ms,updated_utc_ms)
                        VALUES (?1,?2,100,120)",
                params![id.as_bytes(), record["title"].as_str()],
            )?;
        }
        if self.fail_after_load {
            return Err(AppError::new("io.unreadable").with_detail("injected after codec write"));
        }
        Ok(())
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            let found: Option<String> = db
                .query_row(
                    "SELECT title FROM wiki_profiles WHERE profile_id=?1",
                    [record_id(record).as_bytes()],
                    |row| row.get(0),
                )
                .optional()?;
            if found.as_deref() != record["title"].as_str() {
                return Err(
                    AppError::new("io.unreadable").with_detail("Missing or different profile")
                );
            }
        }
        Ok(())
    }
}

fn story(vault: &Vault) -> Uuid {
    crate::foundation::n2_library::create_story_fixture(
        vault,
        LibStoryCreateReq { op_id: OpId::new() },
        1,
    )
    .unwrap()
    .story_id
    .0
}

fn target() -> Fixture {
    let fixture = Fixture::new();
    fixture.initialize_vault_id();
    fixture
}

struct Packages {
    source: Fixture,
    a: Uuid,
    b: Uuid,
    owner: String,
}

impl Packages {
    fn new(owner: &str) -> Self {
        let source = Fixture::new();
        source.initialize_vault_id();
        let a = story(source.vault());
        let b = story(source.vault());
        seed(source.vault(), Z, KIND, owner, Some(b), "active", "present");
        Self {
            source,
            a,
            b,
            owner: owner.into(),
        }
    }

    fn a(&self, purged: bool) -> (Uuid, PathBuf) {
        self.a_in(self.a, purged)
    }

    fn a_in(&self, source: Uuid, purged: bool) -> (Uuid, PathBuf) {
        let id = Uuid::new_v4();
        seed(
            self.source.vault(),
            id,
            KIND,
            OWNER,
            Some(source),
            "active",
            "present",
        );
        (
            id,
            self.capture(
                PackageScope::Story(source),
                vec![reference(id, source, self.b, KIND, purged)],
            ),
        )
    }

    fn b(&self) -> PathBuf {
        self.capture(PackageScope::Story(self.b), vec![profile(Z, self.b)])
    }

    fn b_with_ledger(&self) -> PathBuf {
        self.with_ledger(self.b())
    }

    fn with_ledger(&self, package: PathBuf) -> PathBuf {
        let mut core = fs::read(package.join(CORE)).unwrap();
        core.extend(serde_json::to_vec(&json!({
            "kind":"object","codec_version":1,"object_id":Z,"object_kind":KIND,
            "owner_part":OWNER,"owner_scope_id":self.b,"lifecycle":"active","archive_op_id":null,
            "presence":"present","created_utc_ms":100,"updated_utc_ms":120
        })).unwrap());
        core.push(b'\n');
        rewrite(&package, CORE, "records", &core);
        package
    }

    fn both(&self, kind: &str) -> PathBuf {
        let id = Uuid::new_v4();
        seed(
            self.source.vault(),
            id,
            KIND,
            OWNER,
            Some(self.a),
            "active",
            "present",
        );
        self.capture(
            PackageScope::Library,
            vec![
                reference(id, self.a, self.b, kind, false),
                live_profile(Z, self.b, &self.owner),
            ],
        )
    }

    fn capture(&self, scope: PackageScope, records: Vec<Value>) -> PathBuf {
        let codec = Fake {
            records,
            ..Default::default()
        };
        let mut writers = CodecRegistry::default();
        writers.register(&codec).unwrap();
        capture_package(
            self.source.vault(),
            &CaptureRequest {
                destination: &self.source.root,
                job_id: Uuid::new_v4(),
                scope,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &writers,
            || false,
        )
        .unwrap()
        .directory
    }
}

fn profile(id: Uuid, scope: Uuid) -> Value {
    json!({"id":id,"kind":KIND,"codec_version":1,"title":"Profile",
           "owner_scope_id":scope,"created_utc_ms":100,"updated_utc_ms":120})
}

fn live_profile(id: Uuid, scope: Uuid, owner: &str) -> Value {
    let mut record = profile(id, scope);
    record["owner_part"] = json!(owner);
    record
}

fn reference(id: Uuid, source_scope: Uuid, scope: Uuid, kind: &str, purged: bool) -> Value {
    let mut profile = profile(id, source_scope);
    profile["external"] = json!({"id":Z,"kind":kind,"scope":scope,"purged":purged});
    profile
}

fn readers(codec: &Fake) -> RestoreCodecRegistry<'_> {
    let mut registry = RestoreCodecRegistry::default();
    registry.register(codec).unwrap();
    registry
}

fn import(vault: &Vault, path: &Path, codec: &Fake) -> Result<ImportResult, AppError> {
    let codecs = readers(codec);
    let staged = stage_import_package(vault, path, Uuid::new_v4(), &codecs)?;
    vault_import(vault, staged, &codecs, &ImportRequest::default())
}

fn preview(vault: &Vault, path: &Path, codec: &Fake) -> ImportPreview {
    let mut writers = CodecRegistry::default();
    writers.register(codec).unwrap();
    vault_import_preview(vault, path, &writers, &readers(codec)).unwrap()
}

struct Registry(PathBuf);
impl RestoreRegistry for Registry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap_or_else(Uuid::new_v4),
        ))
    }
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

fn restore(target: &Fixture, path: &Path, codec: &Fake) -> Result<Vault, AppError> {
    let registry = Registry(target.root.join("restored"));
    let folder = target.root.join("folder");
    fs::create_dir(&folder)?;
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: path,
            vault_folder: &folder,
            staging_root: &target.root.join("staging"),
        },
        &readers(codec),
        &registry,
    )?;
    Vault::open(&registry.0)
}

fn refs(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM test_refs WHERE target=?1",
                [Z.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

fn outcome(vault: &Vault) -> String {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT result FROM op_item_results WHERE item_key=?1",
                [format!("wiki:{Z}")],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A44 ca 1.
#[test]
fn p_a44_01_restores_external_reference() {
    let packages = Packages::new(OWNER);
    let (source, a) = packages.a(false);
    let target = target();
    let codec = Fake::default();
    let vault = restore(&target, &a, &codec).unwrap();
    let row = z(&vault).unwrap();
    assert_eq!(
        (&*row.kind, &*row.owner, &*row.presence, row.scope),
        (KIND, OWNER, "outside_package", None)
    );
    assert_eq!(*codec.observed.lock().unwrap(), vec![(source, row)]);
    assert_eq!(refs(&vault), 1);
}

// Nghiệm thu P-A44 ca 2.
#[test]
fn p_a44_02_reconnects_existing_row() {
    let packages = Packages::new(OWNER);
    let b = packages.b();
    let target = target();
    seed(
        target.vault(),
        Z,
        KIND,
        OWNER,
        None,
        "active",
        "outside_package",
    );
    target.vault().write(DbFile::Workspace, |tx| {
        tx.execute("UPDATE objects SET created_utc_ms=1, updated_utc_ms=2 WHERE object_id=?1", [Z.as_bytes()])?;
        tx.execute_batch("CREATE TABLE test_refs (source BLOB PRIMARY KEY, target BLOB REFERENCES objects(object_id))")?;
        tx.execute("INSERT INTO test_refs VALUES (?1,?1)", [Z.as_bytes()])?;
        Ok(())
    }).unwrap();
    import(target.vault(), &b, &Fake::default()).unwrap();
    let row = z(target.vault()).unwrap();
    assert_eq!(
        (&*row.presence, row.scope, row.created, row.updated),
        ("present", Some(*packages.b.as_bytes()), 100, 120)
    );
    assert_eq!(refs(target.vault()), 1);
    assert_eq!(outcome(target.vault()), "take_incoming");
}

// Nghiệm thu P-A44 ca 2 trên đường dựng lại.
#[test]
fn p_a44_02_restore_upgrades_before_codec() {
    let packages = Packages::new(OWNER);
    let target = target();
    let codec = Fake::default();
    let vault = restore(&target, &packages.both(KIND), &codec).unwrap();
    let row = z(&vault).unwrap();
    assert_eq!(
        (&*row.presence, row.scope, row.created, row.updated),
        ("present", Some(*packages.b.as_bytes()), 100, 120)
    );
    assert_eq!(codec.observed.lock().unwrap()[0].1, row);
    assert_eq!(refs(&vault), 1);
}

// Nghiệm thu P-A44 ca 2 qua cả phục hồi và nhập, kể cả thử lại sau lỗi ở lô codec.
#[test]
fn p_a44_02_restore_then_import_rolls_back_module_batch() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(false);
    let b = packages.b_with_ledger();
    let target = target();
    let vault = restore(&target, &a, &Fake::default()).unwrap();
    let before = z(&vault);
    let failing = Fake {
        fail_after_load: true,
        ..Default::default()
    };
    let codecs = readers(&failing);
    let job = Uuid::new_v4();
    let staged = stage_import_package(&vault, &b, job, &codecs).unwrap();
    let error = vault_import(&vault, staged, &codecs, &ImportRequest::default()).unwrap_err();
    assert_eq!(error.detail.as_deref(), Some("injected after codec write"));
    assert_eq!(z(&vault), before);
    assert_eq!(refs(&vault), 1);
    let codec = Fake::default();
    let codecs = readers(&codec);
    let staged = stage_import_package(&vault, &b, job, &codecs).unwrap();
    vault_import(&vault, staged, &codecs, &ImportRequest::default()).unwrap();
    let row = z(&vault).unwrap();
    assert_eq!(
        (&*row.presence, row.scope, row.created, row.updated),
        ("present", Some(*packages.b.as_bytes()), 100, 120)
    );
    assert_eq!(outcome(&vault), "take_incoming");
    assert_eq!(refs(&vault), 1);
}

// Nghiệm thu P-A44 ca 3.
#[test]
fn p_a44_03_restores_external_purged_stub() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(true);
    let target = target();
    let codec = Fake::default();
    let vault = restore(&target, &a, &codec).unwrap();
    let row = z(&vault).unwrap();
    assert_eq!(
        (&*row.lifecycle, &*row.presence),
        ("purged_stub", "outside_package")
    );
    assert_eq!(codec.observed.lock().unwrap()[0].1, row);
}

// Nghiệm thu P-A44 ca 4, hồi quy xanh trên mã cũ.
#[test]
fn p_a44_04_reuses_live_target() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(false);
    let target = target();
    seed(target.vault(), Z, KIND, OWNER, None, "active", "present");
    let before = z(target.vault()).unwrap();
    import(target.vault(), &a, &Fake::default()).unwrap();
    assert_eq!(z(target.vault()), Some(before));
    assert_eq!(refs(target.vault()), 1);
}

// Nghiệm thu P-A44 ca 5.
#[test]
fn p_a44_05_rejects_wrong_kind_before_codec() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(false);
    let target = target();
    seed(
        target.vault(),
        Z,
        "chapter",
        "n2",
        None,
        "purged_stub",
        "present",
    );
    let before = z(target.vault());
    let codec = Fake::default();
    let result = import(target.vault(), &a, &codec);
    assert_eq!(result.unwrap_err().code, "db.integrity");
    assert!(codec.loaded.lock().unwrap().is_empty());
    assert_eq!(z(target.vault()), before);
}

#[test]
fn p_a44_05_restore_rejects_kind_before_codec() {
    let target = target();
    let codec = Fake::default();
    let packages = Packages::new(OWNER);
    let result = restore(&target, &packages.both("chapter"), &codec);
    assert_eq!(result.err().unwrap().code, "io.unreadable");
    assert!(codec.loaded.lock().unwrap().is_empty());
    assert!(!target.root.join("restored").exists());
}

// Nghiệm thu P-A44 ca 6. Kết quả missing_endpoints là hồi quy xanh trên mã cũ.
#[test]
fn p_a44_06_distinguishes_missing_endpoint_and_reconnectable_payload() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(false);
    let target = target();
    seed(
        target.vault(),
        Z,
        KIND,
        OWNER,
        None,
        "active",
        "outside_package",
    );
    let codec = Fake::default();
    assert_eq!(
        preview(target.vault(), &a, &codec).missing_endpoints[0].id,
        Z
    );
    let preview = preview(target.vault(), &packages.b(), &codec);
    let matched = preview.matches.iter().find(|item| item.id == Z).unwrap();
    assert_eq!(matched.local_state, Some(ImportLocalState::Placeholder));
}

// Nghiệm thu P-A44 ca 7.
#[test]
fn p_a44_07_two_imports_share_placeholder() {
    let packages = Packages::new(OWNER);
    let target = target();
    let codec = Fake::default();
    // Hai nguồn khác nhau để mỗi gói chứa đúng tập hồ sơ được chọn.
    let (first, a) = packages.a(false);
    let (second, next) = packages.a_in(story(packages.source.vault()), false);
    import(target.vault(), &a, &codec).unwrap();
    import(target.vault(), &next, &codec).unwrap();
    let row = z(target.vault()).unwrap();
    assert_eq!(
        *codec.observed.lock().unwrap(),
        vec![(first, row), (second, z(target.vault()).unwrap())]
    );
    assert_eq!(refs(target.vault()), 2);
}

// Nghiệm thu P-A44 ca 8.
#[test]
fn p_a44_08_sets_existing_source_scope() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(false);

    for existing in [false, true] {
        let target = target();
        let codec = Fake::default();
        target
            .vault()
            .write(DbFile::Workspace, |tx| {
                crate::foundation::n1_vault::object_registry::create_object(
                    tx,
                    packages.b,
                    "story",
                    Some(packages.b),
                    10,
                )?;
                tx.execute(
                    "INSERT INTO scopes(scope_id,scope_kind,created_utc_ms) VALUES (?1,'story',10)",
                    [packages.b.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        if existing {
            seed(
                target.vault(),
                Z,
                KIND,
                OWNER,
                None,
                "active",
                "outside_package",
            );
        }
        import(target.vault(), &a, &codec).unwrap();
        let row = z(target.vault()).unwrap();
        assert_eq!(row.scope, Some(*packages.b.as_bytes()));
        assert_eq!(codec.observed.lock().unwrap()[0].1, row);
    }
}

// Nghiệm thu P-A44 ca 8 khi lượt nhập sau dùng lại bản ghi chứa ref.
#[test]
fn p_a44_08_reused_reference_enriches_placeholder_scope() {
    let packages = Packages::new(OWNER);
    let (_, a) = packages.a(false);
    let target = target();
    let codec = Fake::default();
    import(target.vault(), &a, &codec).unwrap();
    assert_eq!(z(target.vault()).unwrap().scope, None);
    let scope_only = packages.capture(
        PackageScope::Story(packages.b),
        vec![profile(Z, packages.b)],
    );
    // Dùng bản ghi nền của B để nạp phạm vi nhưng chưa nạp đối tượng thật Z.
    let header = manifest(&scope_only);
    let mut base = header.clone();
    let files = base["files"].as_array_mut().unwrap();
    for file in files.iter().filter(|file| !file["codec"].is_null()) {
        fs::remove_file(scope_only.join(file["path"].as_str().unwrap())).unwrap();
    }
    files.retain(|file| file["codec"].is_null());
    base["module_codecs"] = json!({});
    write_manifest(&scope_only, &base);
    import(target.vault(), &scope_only, &codec).unwrap();
    import(target.vault(), &a, &codec).unwrap();
    assert_eq!(codec.loaded.lock().unwrap().len(), 1);
    assert_eq!(
        z(target.vault()).unwrap().scope,
        Some(*packages.b.as_bytes())
    );
    assert_eq!(refs(target.vault()), 1);
}

// Nghiệm thu P-A44 ca 9.
#[test]
fn p_a44_09_rejects_wrong_owner_before_reconnect_or_keep() {
    let packages = Packages::new(OWNER);
    let b = packages.b();
    for (lifecycle, presence) in [("active", "outside_package"), ("purged_stub", "present")] {
        let target = target();
        seed(
            target.vault(),
            Z,
            KIND,
            "m03_rel",
            None,
            lifecycle,
            presence,
        );
        let before = z(target.vault());
        let codec = Fake::default();
        assert_eq!(
            import(target.vault(), &b, &codec).unwrap_err().code,
            "db.integrity"
        );
        assert!(codec.loaded.lock().unwrap().is_empty());
        assert_eq!(z(target.vault()), before);
    }
}

// Nghiệm thu P-C33 dòng 6 (P-A44 ca 9): cùng loại và phần sở hữu nhưng khác phạm vi.
// Nối lại sẽ chuyển đối tượng sang Truyện khác, nên cả hai đường nối đều phải từ chối.
#[test]
fn p_a44_09_rejects_wrong_scope_before_reconnect() {
    let packages = Packages::new(OWNER);
    for package in [packages.b(), packages.b_with_ledger()] {
        let target = target();
        let other = story(target.vault());
        seed(
            target.vault(),
            Z,
            KIND,
            OWNER,
            Some(other),
            "active",
            "outside_package",
        );
        let before = z(target.vault());
        let codec = Fake::default();
        assert_eq!(
            import(target.vault(), &package, &codec).unwrap_err().code,
            "db.integrity"
        );
        assert!(codec.loaded.lock().unwrap().is_empty());
        assert_eq!(z(target.vault()), before);
    }
}

#[test]
fn p_a44_09_restore_rejects_owner_before_codec() {
    let target = target();
    let codec = Fake::default();
    let mismatched = Packages::new("m03_rel");
    let result = restore(&target, &mismatched.both(KIND), &codec);
    assert_eq!(result.err().unwrap().code, "io.unreadable");
    assert!(codec.loaded.lock().unwrap().is_empty());
    assert!(!target.root.join("restored").exists());
}

// Nghiệm thu P-A44 ca 10.
#[test]
fn p_a44_10_preserves_both_purged_states() {
    let packages = Packages::new(OWNER);
    let b = packages.b();
    for presence in ["present", "outside_package"] {
        let target = target();
        seed(
            target.vault(),
            Z,
            KIND,
            OWNER,
            None,
            "purged_stub",
            presence,
        );
        let before = z(target.vault());
        let codec = Fake::default();
        let preview = preview(target.vault(), &b, &codec);
        // Nghiệm thu P-A64 ca 8.
        assert!(!preview.items.iter().any(|i| i.id == Z));
        assert_eq!(
            preview.new_count + preview.same_count + preview.items.len(),
            1
        );
        let matched = preview.matches.iter().find(|item| item.id == Z).unwrap();
        let preview_state = matched.local_state;
        assert!(matched.conflict.is_none());
        import(target.vault(), &b, &codec).unwrap();
        assert_eq!(preview_state, Some(ImportLocalState::Purged));
        assert!(codec.loaded.lock().unwrap().is_empty());
        assert!(codec.checked.lock().unwrap().is_empty());
        assert_eq!(z(target.vault()), before);
        assert_eq!(outcome(target.vault()), "keep_local");
    }
}

mod choices;
mod replacement;

mod anchors;
