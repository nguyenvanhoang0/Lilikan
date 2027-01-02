use std::{
    fs,
    path::{Path, PathBuf},
};

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    common::{
        error::AppError,
        id::{ContextId, LibraryId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            assets::AssetInput,
            import::{
                ImportDecision, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
            },
            jobs::JobPhase,
            object_registry::create_object,
            package::{
                CaptureRequest, CodecRegistry, ExternalObject, HistoryPolicy, ModuleRecords,
                PackageCodec, PackageManifest, PackageScope, PackageSelection, RestoreCodec,
                RestoreCodecRegistry, capture_package, open_package,
            },
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, lib_story_create, shared_refs::add_shared_ref},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            create_doc,
        },
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
};

use super::{
    LegacyWikiCodec, WikiPackageCodec as WikiCodec, WikiProfileRecord, load_wiki_profile,
    shared_wiki_stamp,
};

mod archived;
mod bodies;
mod copies;
mod definitions;
mod incoming;
mod merged_fields;
mod placement;
mod unlabeled;

const H: Uuid = Uuid::from_u128(21);
const Y: Uuid = Uuid::from_u128(22);
const FIELD: Uuid = Uuid::from_u128(30);
const SOURCE_OPTION: Uuid = Uuid::from_u128(31);
const LOCAL_OPTION: Uuid = Uuid::from_u128(41);
const CODE: &str = "blood_group";

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("lilikan-m34-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

struct Fixture {
    vault: Vault,
    root: Temp,
}

struct Destination(PathBuf, Uuid);
impl RestoreRegistry for Destination {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        // Gói Thư viện giữ ID kho nguồn; gói Truyện nhận ID mới.
        let id = identity.source_vault_id.unwrap_or(self.1);
        Ok(RestoreRegistration::Reserved(id))
    }
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

impl Fixture {
    fn new() -> Self {
        let root = Temp::new();
        let vault = Vault::open(root.0.join("workspace")).unwrap();
        vault.write(DbFile::Workspace, |tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, 1, ?3)",
                params![Uuid::new_v4().as_bytes(), version, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        }).unwrap();
        Self { vault, root }
    }

    fn story(&self) -> Uuid {
        let story = lib_story_create(&self.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id
            .0;
        self.write(|tx| {
            tx.execute(
                "UPDATE stories SET title='Truyện thử' WHERE story_id=?1",
                [story.as_bytes()],
            )?;
            Ok(())
        });
        story
    }

    fn library(&self) -> Uuid {
        self.read(|db| {
            db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                [],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )
        })
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> T {
        self.vault
            .read(DbFile::Workspace, |db| Ok(read(db)?))
            .unwrap()
    }

    fn count(&self, sql: &str) -> i64 {
        self.read(|db| db.query_row(sql, [], |row| row.get(0)))
    }

    fn write(&self, f: impl FnOnce(&Transaction<'_>) -> Result<(), AppError>) {
        self.vault.write(DbFile::Workspace, f).unwrap();
    }

    fn capture(&self, story: Uuid, codec: &dyn PackageCodec) -> PathBuf {
        self.capture_scope(PackageScope::Story(story), codec)
    }

    fn capture_scope(&self, scope: PackageScope, codec: &dyn PackageCodec) -> PathBuf {
        let mut codecs = CodecRegistry::default();
        codecs.register(codec).unwrap();
        capture_package(
            &self.vault,
            &CaptureRequest {
                destination: &self.root.0,
                job_id: Uuid::new_v4(),
                scope,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &codecs,
            || false,
        )
        .unwrap()
        .directory
    }

    fn restore(path: &Path, codec: &dyn RestoreCodec) -> Result<Self, AppError> {
        let mut codecs = RestoreCodecRegistry::default();
        codecs.register(codec)?;
        Self::restore_with(path, &codecs)
    }

    fn restore_with(path: &Path, codecs: &RestoreCodecRegistry<'_>) -> Result<Self, AppError> {
        let root = Temp::new();
        let folder = root.0.join("vault");
        fs::create_dir(&folder)?;
        let registry = Destination(root.0.join("workspace"), Uuid::new_v4());
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id: Uuid::new_v4(),
                package_directory: path,
                vault_folder: &folder,
                staging_root: &root.0.join("staging"),
            },
            codecs,
            &registry,
        )?;
        Ok(Self {
            vault: Vault::open(&registry.0)?,
            root,
        })
    }

    fn body(&self, scope: Uuid) -> DocTarget {
        self.vault
            .write(DbFile::Workspace, |tx| {
                let context_id = tx.query_row(
                    "SELECT context_id FROM contexts WHERE scope_id=?1",
                    [scope.as_bytes()],
                    |row| row.get(0).map(ContextId::from_bytes),
                )?;
                let created = create_doc(
                    tx,
                    EdDocCreateReq {
                        op_id: OpId::new(),
                        context_id,
                        volume_id: None,
                        title: "Thân Wiki".into(),
                        doc_kind: DocKind::Material,
                        language_tag: "vi".into(),
                    },
                )?;
                Ok(DocTarget {
                    context_id,
                    doc_id: created.doc_id,
                })
            })
            .unwrap()
    }

    fn cover(&self, scope: Uuid) -> Uuid {
        let bytes = fs::read(
            d03()
                .join("assets/6d/6d5bade090ea0673f2e7e911e0453234d7b300cbcf94c3829dcc6ca865adef93"),
        )
        .unwrap();
        let staged = self
            .vault
            .stage_asset(
                bytes.as_slice(),
                AssetInput {
                    byte_size: bytes.len() as u64,
                    mime_type: "image/png",
                    sha256: None,
                },
                |_, _| Ok(()),
            )
            .unwrap();
        let id = Uuid::new_v4();
        self.write(|tx| {
            let asset = self.vault.publish_asset(tx, staged)?;
            create_object(tx, id, "asset", Some(scope), 1)?;
            tx.execute(
                "INSERT INTO asset_items (asset_id,owner_scope_id,display_name,created_utc_ms)
                VALUES (?1,?2,'Bìa',1)",
                params![id.as_bytes(), scope.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO asset_versions (asset_id,ver,sha256,created_utc_ms)
                VALUES (?1,1,?2,1)",
                params![id.as_bytes(), asset.sha256],
            )?;
            Ok(())
        });
        id
    }

    fn import(&self, path: &Path, decision: Option<ImportDecision>) -> Result<Value, AppError> {
        self.import_job(path, decision.map(|choice| (H, choice)), Uuid::new_v4())
    }

    fn import_job(
        &self,
        path: &Path,
        decision: Option<(Uuid, ImportDecision)>,
        job: Uuid,
    ) -> Result<Value, AppError> {
        self.import_with(path, decision, job, false)
    }

    /// `allow_partial` cho nhập phần còn lại khi có mục khác nhau mà chưa chọn.
    fn import_with(
        &self,
        path: &Path,
        decision: Option<(Uuid, ImportDecision)>,
        job: Uuid,
        allow_partial: bool,
    ) -> Result<Value, AppError> {
        let mut codecs = RestoreCodecRegistry::default();
        codecs.register(&WikiCodec)?;
        let staged = stage_import_package(&self.vault, path, job, &codecs)?;
        let result = vault_import(
            &self.vault,
            staged,
            &codecs,
            &ImportRequest {
                decisions: decision.into_iter().collect(),
                allow_partial,
            },
        )?;
        Ok(result.status.receipt.unwrap())
    }
}

// Tạo gói có kê khai và hash thật để chạm biên nạp ngay trên mã cũ.
struct Wire(Vec<Value>);
impl PackageCodec for Wire {
    fn name(&self) -> &str {
        "m02_wiki"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.0.clone(),
            ..Default::default()
        })
    }
}

fn base(scope: Uuid, id: Uuid, title: &str) -> Value {
    json!({ "kind":"wiki_profile", "codec_version":1, "id":id, "owner_scope_id":scope,
        "title":title, "profile_type":"character", "created_utc_ms":1, "updated_utc_ms":7 })
}

fn profile(tx: &Transaction<'_>, scope: Uuid, id: Uuid, title: &str) -> Result<(), AppError> {
    load_wiki_profile(
        tx,
        &WikiProfileRecord::from_package_record(&base(scope, id, title))?,
    )
}

fn names_and_tag(tx: &Transaction<'_>, scope: Uuid, id: Uuid) -> Result<(), AppError> {
    for (name, role) in [("Hạnh", "primary"), ("Hạt", "alias"), ("Hồng", "alias")] {
        tx.execute(
            "INSERT INTO wiki_names VALUES (?1, ?2, 'vi', ?3, ?4, 'confirmed')",
            params![Uuid::new_v4().as_bytes(), id.as_bytes(), name, role],
        )?;
    }
    let tag = Uuid::new_v4();
    tx.execute(
        "INSERT INTO wiki_tags (tag_id,scope_id,name) VALUES (?1,?2,'Chính')",
        params![tag.as_bytes(), scope.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO wiki_tag_links VALUES (?1,?2)",
        params![id.as_bytes(), tag.as_bytes()],
    )?;
    Ok(())
}

fn ref_field(tx: &Transaction<'_>, scope: Uuid, target: Uuid) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_sections (profile_id,section_code) VALUES (?1,'appearance')",
        [H.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO wiki_attribute_defs
        (scope_id,attribute_code,name,value_kind,ref_kind,created_utc_ms)
        VALUES (?1,'contact','Liên hệ','ref','wiki_profile',1)",
        [scope.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO wiki_attributes VALUES (?1,?2,'appearance','contact','[]',0,7)",
        params![FIELD.as_bytes(), H.as_bytes()],
    )?;
    tx.execute(
        "INSERT INTO wiki_attribute_refs VALUES (?1,0,?2,'wiki_profile')",
        params![FIELD.as_bytes(), target.as_bytes()],
    )?;
    Ok(())
}

fn blood_group(
    tx: &Transaction<'_>,
    scope: Uuid,
    profile: Uuid,
    option: Uuid,
    name: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
         VALUES (?1,?2,'Nhóm máu','option',1) ON CONFLICT DO NOTHING",
        params![scope.as_bytes(), CODE],
    )?;
    tx.execute(
        "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name)
         VALUES (?1,?2,?3,?4) ON CONFLICT DO NOTHING",
        params![option.as_bytes(), scope.as_bytes(), CODE, name],
    )?;
    tx.execute(
        "INSERT INTO wiki_attributes VALUES (?1,?2,'appearance',?3,?4,0,7)",
        params![
            Uuid::new_v4().as_bytes(),
            profile.as_bytes(),
            CODE,
            json!(option).to_string()
        ],
    )?;
    Ok(())
}

fn read_blood_group(fixture: &Fixture, profile: Uuid) -> (String, String, Uuid, String) {
    let (name, kind, value, label): (String, String, String, String) = fixture.read(|db| {
        db.query_row(
            "SELECT d.name,d.value_kind,a.value,w.name FROM wiki_attributes a
             JOIN objects o ON o.object_id=a.profile_id
             JOIN wiki_attribute_defs d ON d.scope_id=o.owner_scope_id AND d.attribute_code=a.attribute_code
             JOIN wiki_attribute_options w ON w.scope_id=d.scope_id AND w.attribute_code=d.attribute_code
                AND lower(hex(w.option_id))=replace(json_extract(a.value,'$'),'-','')
             WHERE a.profile_id=?1 AND a.attribute_code=?2",
            params![profile.as_bytes(), CODE],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
    });
    (name, kind, serde_json::from_str(&value).unwrap(), label)
}

fn source_with_ref(library: bool, external: bool, purged: bool) -> (Fixture, Uuid, Uuid) {
    let source = Fixture::new();
    let a = source.story();
    let owner = if library {
        source.library()
    } else if external {
        source.story()
    } else {
        a
    };
    source.write(|tx| {
        profile(tx, a, H, "Hạnh")?;
        if purged {
            create_object(tx, Y, "wiki_profile", Some(owner), 1)?;
            tx.execute(
                "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
                [Y.as_bytes()],
            )?;
        } else {
            profile(tx, owner, Y, "Lão Lục")?;
        }
        names_and_tag(tx, a, H)?;
        ref_field(tx, a, Y)
    });
    (source, a, owner)
}

fn registered_codec() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    codecs
}

fn preview(target: &Fixture, path: &Path) -> crate::foundation::n1_vault::import::ImportPreview {
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&WikiCodec).unwrap();
    vault_import_preview(&target.vault, path, &registered_codec(), &readers).unwrap()
}

fn field_record(story: Uuid) -> Value {
    let mut record = base(story, H, "Hạnh");
    record["types"] = json!(["character"]);
    record["names"] = json!([]);
    record["sections"] = json!([]);
    record["tags"] = json!([]);
    record["redirects"] = json!([]);
    record["summary"] = Value::Null;
    record["body_doc_id"] = Value::Null;
    record["cover_asset_id"] = Value::Null;
    record["attributes"] = json!([{
        "attribute_id":FIELD,"section_code":"appearance","attribute_code":CODE,"position":0,
        "value":SOURCE_OPTION,"updated_utc_ms":7,
        "definition":{"name":"Nhóm máu","value_kind":"option","ref_kind":null,
            "unit":null,"function_key":null,"time_varying":0,"hidden":0,"builtin":0,
            "sort":0,"created_utc_ms":1},
        "option":{"option_id":SOURCE_OPTION,"name":"O","sort":0,"hidden":0,"builtin":0},
        "refs":[]
    }]);
    record
}

fn target_for_field(kind: &str) -> (Fixture, Fixture, Uuid, PathBuf) {
    let source = Fixture::new();
    let story = source.story();
    let base_path = source.capture(story, &Wire(vec![]));
    let dest = Fixture::restore(&base_path, &WikiCodec).unwrap();
    dest.write(|tx| {
        tx.execute("INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
            VALUES (?1,?2,'Nhóm máu',?3,1)", params![story.as_bytes(),CODE,kind])?;
        if kind == "option" {
            tx.execute("INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name)
                VALUES (?1,?2,?3,'O')", params![LOCAL_OPTION.as_bytes(),story.as_bytes(),CODE])?;
        }
        Ok(())
    });
    source.write(|tx| profile(tx, story, H, "Hạnh"));
    source.cover(story);
    let path = source.capture(story, &Wire(vec![field_record(story)]));
    (source, dest, story, path)
}

// Nghiệm thu P-M34 ca 1: bản chụp và bản dựng giữ dữ liệu Wiki và ID.
#[test]
fn restores_names_tags_and_reference() {
    let (source, story, _) = source_with_ref(false, false, false);
    source.write(|tx| blood_group(tx, story, H, SOURCE_OPTION, "O"));
    let path = source.capture(story, &WikiCodec);
    let target = Fixture::restore(&path, &WikiCodec).unwrap();
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 2);
    assert_eq!(target.count("SELECT count(*) FROM wiki_names"), 3);
    assert_eq!(target.count("SELECT count(*) FROM wiki_tag_links"), 1);
    assert_eq!(target.count("SELECT count(*) FROM wiki_sections"), 1);
    assert_eq!(
        read_blood_group(&target, H),
        (
            "Nhóm máu".into(),
            "option".into(),
            SOURCE_OPTION,
            "O".into()
        )
    );
    assert_eq!(
        target.read(
            |db| db.query_row("SELECT target_id FROM wiki_attribute_refs", [], |r| r
                .get::<_, [u8; 16]>(0))
        ),
        *Y.as_bytes()
    );
}

// Nghiệm thu P-M34 ca 2: tắt Wiki không ngăn chụp hoặc nạp.
#[test]
fn restores_while_wiki_is_off() {
    let (source, story, _) = source_with_ref(false, false, false);
    source.write(|tx| {
        tx.execute("INSERT INTO module_preferences (target_id,target_kind,module_code,level,updated_utc_ms)
            VALUES (?1,'story','m02_wiki','off',1)", [story.as_bytes()])?;
        Ok(())
    });
    let path = source.capture(story, &WikiCodec);
    let target = Fixture::restore(&path, &WikiCodec).unwrap();
    for fixture in [source, target] {
        assert_eq!(fixture.count("SELECT count(*) FROM module_preferences WHERE module_code='m02_wiki' AND level='off'"),1);
        assert_eq!(fixture.count("SELECT count(*) FROM wiki_profiles"), 2);
    }
}

// Nghiệm thu P-M34 ca 3: chuyển hướng cần cả hàng nhật ký gộp.
#[test]
fn restores_redirect_and_merge() {
    let (source, story, _) = source_with_ref(false, false, false);
    source.write(|tx| {
        let merge = Uuid::from_u128(52);
        tx.execute(
            "INSERT INTO wiki_merges VALUES (?1,?2,?3,'{}',?4,'[]',11,NULL)",
            params![
                merge.as_bytes(),
                H.as_bytes(),
                Y.as_bytes(),
                json!({"wiki_attribute_refs":[[FIELD,0]]}).to_string()
            ],
        )?;
        tx.execute(
            "UPDATE wiki_attribute_refs SET target_id=?1 WHERE attribute_id=?2",
            params![H.as_bytes(), FIELD.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_redirects VALUES (?1,?2,?3)",
            params![Y.as_bytes(), H.as_bytes(), merge.as_bytes()],
        )?;
        Ok(())
    });
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(
        super::lifecycle::resolve_profile(&target.vault, Y).unwrap(),
        H
    );
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_merges WHERE merged_utc_ms=11"),
        1
    );
    // Bật Wiki ở cả hai cấp để gọi ca dùng hoàn tác của tác giả.
    for scope in [
        ScopeTarget::Library(LibraryId(target.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        super::tests::set_wiki_level(&target.vault, scope, ModuleLevel::Basic);
    }
    super::lifecycle::undo_merge(&target.vault, Uuid::from_u128(52), 12).unwrap();
    assert_eq!(
        super::lifecycle::resolve_profile(&target.vault, Y).unwrap(),
        Y
    );
    let target_id = target.read(|db| {
        db.query_row("SELECT target_id FROM wiki_attribute_refs", [], |row| {
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })
    });
    assert_eq!(target_id, Y);
}

#[test]
fn restores_redirect_after_kept_profile_is_purged() {
    let (source, story, _) = source_with_ref(false, false, false);
    check_restored_redirect_after_purge(&source, story);
}

#[test]
fn restores_redirect_after_purge_without_an_attribute_reference() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| profile(tx, story, Y, "Y"));
    assert_eq!(source.count("SELECT count(*) FROM wiki_attribute_refs"), 0);
    check_restored_redirect_after_purge(&source, story);
}

fn check_restored_redirect_after_purge(source: &Fixture, story: Uuid) {
    use super::lifecycle::{merge_profiles, purge_profile, resolve_profile};
    use super::profile::archive_profile;
    use crate::foundation::n1_vault::archive::ArchiveOperation;

    let x = Uuid::from_u128(65);
    source.write(|tx| profile(tx, story, x, "Hồ sơ gộp"));
    for scope in [
        ScopeTarget::Library(LibraryId(source.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        super::tests::set_wiki_level(&source.vault, scope, ModuleLevel::Basic);
    }
    let merge = merge_profiles(&source.vault, OpId::new(), x, Y, 8).unwrap();
    let mut operation = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: Y,
        reason: None,
        now: 9,
    };
    archive_profile(&source.vault, &operation).unwrap();
    operation.op_id = OpId::new();
    operation.now = 10;
    purge_profile(&source.vault, &operation).unwrap();
    assert_eq!(resolve_profile(&source.vault, x).unwrap(), Y);

    let restored = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(resolve_profile(&restored.vault, x).unwrap(), Y);
    assert_eq!(restored.count("SELECT count(*) FROM wiki_merges"), 1);
    assert_eq!(restored.count("SELECT count(*) FROM wiki_redirects"), 1);
    assert_eq!(
        restored.read(|db| db.query_row(
            "SELECT o.lifecycle,p.title,p.summary,p.body_doc_id,p.cover_asset_id
             FROM objects o JOIN wiki_profiles p ON p.profile_id=o.object_id
             WHERE o.object_id=?1",
            [Y.as_bytes()],
            |row| Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<Vec<u8>>>(3)?,
                row.get::<_, Option<Vec<u8>>>(4)?
            )),
        )),
        ("purged_stub".into(), String::new(), None, None, None)
    );
    assert_eq!(restored.read(|db| db.query_row(
        "SELECT merge_id,merged_utc_ms FROM wiki_merges WHERE kept_profile_id=?1 AND merged_profile_id=?2",
        params![Y.as_bytes(), x.as_bytes()],
        |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, i64>(1)?)),
    )), (merge, 8));
}

// Nghiệm thu P-M34 ca 4: ref kéo hồ sơ Thư viện và liên kết Dùng chung.
#[test]
fn takes_library_target_and_shared_link() {
    let (source, story, _) = source_with_ref(true, false, false);
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 2);
    assert_eq!(
        target.count("SELECT count(*) FROM scope_shared_refs WHERE object_kind='wiki_profile'"),
        1
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_attribute_refs"), 1);
}

// Nghiệm thu P-M34 ca 5: xung đột kiểu ở biên nhập, dữ liệu nghiệp vụ nguyên.
#[test]
fn rejects_conflicting_definition_without_business_writes() {
    for kind in ["text", "option"] {
        let (_source, target, _, path) = target_for_field(kind);
        let before_change = preview(&target, &path);
        if kind == "option" {
            assert!(before_change.conflicts.is_empty());
            target.write(|tx| {
                tx.execute(
                    "UPDATE wiki_attribute_defs SET value_kind='text' WHERE attribute_code=?1",
                    [CODE],
                )?;
                Ok(())
            });
        }
        let business = || {
            (
                target.count("SELECT count(*) FROM objects"),
                target.count("SELECT count(*) FROM asset_items"),
                target.count("SELECT count(*) FROM asset_objects"),
                target.count("SELECT count(*) FROM wiki_profiles"),
            )
        };
        let before = business();
        let job = Uuid::new_v4();
        for _ in 0..2 {
            let error = target.import_job(&path, None, job).unwrap_err();
            assert_eq!(
                (error.code.as_str(), business()),
                ("conflict.state", before)
            );
            assert_eq!(
                target.vault.job_status(job).unwrap().phase,
                JobPhase::Failed
            );
        }
        // Nghiệm thu P-A64 ca 10: chỉ hồ sơ chứa trường xung đột.
        let report = preview(&target, &path);
        assert!(
            report
                .items
                .iter()
                .any(|i| i.kind == "wiki_profile" && !i.take_incoming_allowed)
        );
        let conflicts = report.conflicts;
        assert_eq!(conflicts.len(), 1);
        let conflict = &conflicts[0];
        assert_eq!(
            (
                conflict.module.as_str(),
                conflict.field_code.as_str(),
                conflict.reason_key.as_str()
            ),
            ("m02_wiki", CODE, "field_kind")
        );
        // Phiếu P-E28: màn nêu được tên trường ở máy và hai kiểu.
        assert_eq!(
            (
                conflict.field_label.as_str(),
                conflict.local_kind.as_str(),
                conflict.incoming_kind.as_str()
            ),
            ("Nhóm máu", "text", "option")
        );
        assert_eq!(target.count("SELECT count(*) FROM op_item_results"), 0);
    }
}

// Ca kề P-M34 ca 5: mã trường của Thư viện đích được kiểm trước khi ánh xạ ID.
#[test]
fn checks_field_kind_in_the_destination_library_before_remapping() {
    let source = Fixture::new();
    let story = source.story();
    let library = source.library();
    source.write(|tx| {
        profile(tx, library, H, "Hạnh")?;
        add_shared_ref(tx, story, H, "wiki_profile", 1)
    });
    let mut record = field_record(library);
    record["owner_scope_kind"] = json!("library");
    let path = source.capture(story, &Wire(vec![record]));

    let target = Fixture::new();
    target.story();
    let local_library = target.library();
    assert_ne!(library, local_library);
    target.write(|tx| {
        tx.execute("INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
            VALUES (?1,?2,'Nhóm máu','text',1)", params![local_library.as_bytes(),CODE])?;
        Ok(())
    });
    let before = target.count("SELECT count(*) FROM objects");
    let report = preview(&target, &path);
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.items[0].id, H);
    assert!(!report.items[0].take_incoming_allowed);
    let error = target.import(&path, None).unwrap_err();
    assert_eq!(
        (
            error.code.as_str(),
            target.count("SELECT count(*) FROM objects")
        ),
        ("conflict.state", before)
    );
    assert_eq!(report.conflicts.len(), 1);
    assert_eq!(report.conflicts[0].field_code, CODE);
}

// Nghiệm thu P-M34 ca 6: nhập dùng lại tùy chọn theo tên.
#[test]
fn imports_option_using_destination_id() {
    let (_source, target, _, path) = target_for_field("option");
    target.import(&path, None).unwrap();
    let value: String =
        target.read(|db| db.query_row("SELECT value FROM wiki_attributes", [], |r| r.get(0)));
    assert_eq!(serde_json::from_str::<Uuid>(&value).unwrap(), LOCAL_OPTION);
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_attribute_options"),
        1
    );
}

#[test]
fn import_keeps_ambiguous_local_option_names_as_a_conflict() {
    let (_source, target, story, path) = target_for_field("option");
    target.write(|tx| {
        tx.execute(
            "INSERT INTO wiki_attribute_options (option_id,scope_id,attribute_code,name)
             VALUES (?1,?2,?3,'O')",
            params![Uuid::from_u128(66).as_bytes(), story.as_bytes(), CODE],
        )?;
        Ok(())
    });
    assert_eq!(
        target.import(&path, None).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_attribute_options"),
        2
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_attributes"), 0);
}

#[test]
fn restores_distinct_options_with_the_same_label() {
    let (source, story, _) = source_with_ref(false, false, false);
    source.write(|tx| {
        blood_group(tx, story, H, SOURCE_OPTION, "O")?;
        blood_group(tx, story, Y, LOCAL_OPTION, "O")
    });
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(read_blood_group(&target, H).2, SOURCE_OPTION);
    assert_eq!(read_blood_group(&target, Y).2, LOCAL_OPTION);
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_attribute_options"),
        2
    );
}

#[test]
fn import_remaps_occupied_option_id_once_and_replays() {
    let source = Fixture::new();
    let story = source.story();
    let base_path = source.capture(story, &WikiCodec);
    let target = Fixture::restore(&base_path, &WikiCodec).unwrap();
    let existing = Uuid::from_u128(67);
    // ID bị chiếm ở trường của phạm vi khác. Cùng ID ở cùng trường là cùng lựa chọn (P-G46 ca 8).
    let library = target.library();
    target.write(|tx| {
        profile(tx, library, existing, "Hồ sơ đích")?;
        blood_group(tx, library, existing, SOURCE_OPTION, "AB")
    });
    source.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        profile(tx, story, Y, "Lục")?;
        blood_group(tx, story, H, SOURCE_OPTION, "O")?;
        blood_group(tx, story, Y, SOURCE_OPTION, "O")
    });
    let path = source.capture(story, &WikiCodec);
    let job = Uuid::new_v4();
    target.import_job(&path, None, job).unwrap();
    let option = read_blood_group(&target, H);
    assert_ne!(option.2, SOURCE_OPTION);
    assert_eq!(option.3, "O");
    assert_eq!(read_blood_group(&target, Y), option);
    assert_eq!(read_blood_group(&target, existing).2, SOURCE_OPTION);
    assert_eq!(read_blood_group(&target, existing).3, "AB");
    target.import_job(&path, None, job).unwrap();
    target.import(&path, None).unwrap();
    assert_eq!(read_blood_group(&target, H), option);
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_attribute_options"),
        2
    );
}

// Nghiệm thu P-M34 ca 7: sai trường đi tới codec đã đăng ký trước vùng tạm.
#[test]
fn rejects_malformed_profile_with_valid_package_hash() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| profile(tx, story, H, "Hạnh"));
    let mut record = base(story, H, "Hạnh");
    record["updated_utc_ms"] = json!("7");
    let path = source.capture(story, &Wire(vec![record]));
    let target = Fixture::new();
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    let job = Uuid::new_v4();
    let result = stage_import_package(&target.vault, &path, job, &codecs);
    assert_eq!(result.err().map(|e| e.code), Some("io.unreadable".into()));
    assert_eq!(target.count("SELECT count(*) FROM stories"), 0);
    assert_eq!(
        fs::read_dir(target.root.0.join("workspace"))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(&job.to_string()))
            .count(),
        0
    );
}

// Nghiệm thu P-M34 ca 8: lỗi loại ở loader làm mất cả ghi trước nó.
#[test]
fn rolls_back_previous_write_on_mismatched_object() {
    let target = Fixture::new();
    let story = target.story();
    target.write(|tx| create_object(tx, Y, "idea", Some(story), 1));
    let result = target.vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE stories SET title='sentinel' WHERE story_id=?1",
            [story.as_bytes()],
        )?;
        WikiCodec.load(tx, &[base(story, H, "Hạnh"), base(story, Y, "Lão Lục")])
    });
    let scrub = Vault::open(target.root.0.join("workspace")).unwrap();
    let count = scrub
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM stories WHERE title='sentinel'",
                [],
                |r| r.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(
        (result.err().map(|e| e.code), count),
        (Some("db.integrity".into()), 0)
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
}

// Nghiệm thu P-M34 ca 9: dấu đổi dù mốc hồ sơ giữ nguyên.
#[test]
fn shared_stamp_includes_alias_and_tag_content() {
    let (source, story, library) = source_with_ref(true, false, false);
    let doc = source.body(library);
    let cover = source.cover(library);
    source.write(|tx| {
        add_shared_ref(tx, story, Y, "wiki_profile", 1)?;
        names_and_tag(tx, library, Y)?;
        tx.execute(
            "UPDATE wiki_profiles SET body_doc_id=?2,cover_asset_id=?3 WHERE profile_id=?1",
            params![Y.as_bytes(), doc.doc_id.to_bytes(), cover.as_bytes()],
        )?;
        Ok(())
    });
    let stamp = || {
        source
            .vault
            .write(DbFile::Workspace, |tx| shared_wiki_stamp(tx, story))
            .unwrap()
    };
    let before = stamp();
    source.write(|tx| {
        tx.execute(
            "UPDATE wiki_names SET name_text='Lục nhỏ' WHERE profile_id=?1 AND name_role='alias'",
            [Y.as_bytes()],
        )?;
        Ok(())
    });
    let alias = stamp();
    source.write(|tx| {
        tx.execute(
            "UPDATE wiki_tags SET name='Chính mới' WHERE tag_id IN
            (SELECT tag_id FROM wiki_tag_links WHERE profile_id=?1)",
            [Y.as_bytes()],
        )?;
        Ok(())
    });
    let tag = stamp();
    let editor = Editor::new(source.vault.clone());
    let pane = "m34-body";
    let head = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: doc,
            pane_id: pane.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    editor.ed_doc_save(EdDocSaveReq {
        op_id:OpId::new(),target:doc,pane_id:pane.into(),edit_token:editor.acquire_edit_rights(doc,pane).unwrap(),
        expected_rev:head.revision_id,save_kind:SaveKind::Manual,
        content:json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Mới"}]}]}),
    }).unwrap();
    let body = stamp();
    source.write(|tx| {
        tx.execute(
            "INSERT INTO asset_versions (asset_id,ver,sha256,created_utc_ms)
            SELECT asset_id,2,sha256,1 FROM asset_versions WHERE asset_id=?1 AND ver=1",
            [cover.as_bytes()],
        )?;
        tx.execute(
            "UPDATE asset_items SET current_ver=2 WHERE asset_id=?1",
            [cover.as_bytes()],
        )?;
        Ok(())
    });
    let image = stamp();
    assert_ne!(before, alias);
    assert_ne!(alias, tag);
    assert_ne!(tag, body);
    assert_ne!(body, image);
}

#[test]
fn shared_stamp_changes_when_a_used_option_is_renamed() {
    let (source, story, library) = source_with_ref(true, false, false);
    source.write(|tx| {
        add_shared_ref(tx, story, Y, "wiki_profile", 1)?;
        blood_group(tx, library, Y, SOURCE_OPTION, "O")
    });
    let stamp = || {
        source
            .vault
            .write(DbFile::Workspace, |tx| shared_wiki_stamp(tx, story))
            .unwrap()
    };
    let before = stamp();
    source.write(|tx| {
        tx.execute(
            "UPDATE wiki_attribute_options SET name='AB' WHERE option_id=?1",
            [SOURCE_OPTION.as_bytes()],
        )?;
        Ok(())
    });
    assert_ne!(before, stamp());
    let renamed = stamp();
    source.write(|tx| {
        tx.execute(
            "UPDATE wiki_attribute_defs SET name='Nhóm máu mới' WHERE scope_id=?1 AND attribute_code=?2",
            params![library.as_bytes(), CODE],
        )?;
        Ok(())
    });
    assert_ne!(renamed, stamp());
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(
        read_blood_group(&target, Y),
        (
            "Nhóm máu mới".into(),
            "option".into(),
            SOURCE_OPTION,
            "AB".into()
        )
    );
}

// Nghiệm thu P-M34 ca 12 và 14: phân biệt thiếu ngoài gói với đã dọn ở nguồn.
#[test]
fn restores_external_placeholder() {
    let (source, story, owner) = source_with_ref(false, true, false);
    let (target, incoming) = restore_with_external_target(&source, story, owner);
    let row = target.vault.read_object(Y).unwrap().unwrap();
    assert_eq!(row.presence, "outside_package");
    assert_eq!(row.lifecycle, "active");
    assert_eq!(row.owner_scope_id, None);
    assert_eq!(external_reference(&target), Y);
    assert_eq!(
        target.count("SELECT count(*) FROM review_queue WHERE item_kind='wiki_ref_purged'"),
        0
    );
    let job = Uuid::new_v4();
    for _ in 0..2 {
        target.import_job(&incoming, None, job).unwrap();
    }
    let row = target.vault.read_object(Y).unwrap().unwrap();
    assert_eq!(row.presence, "present");
    assert_eq!(row.owner_scope_id, Some(owner));
    assert_eq!(external_reference(&target), Y);
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 2);
}

#[test]
fn restores_selected_placeholder_without_a_wiki_profile_record() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| {
        create_object(tx, Y, "wiki_profile", Some(story), 1)?;
        tx.execute(
            "UPDATE objects SET presence='outside_package' WHERE object_id=?1",
            [Y.as_bytes()],
        )?;
        Ok(())
    });
    let path = source.capture(story, &WikiCodec);
    let package = open_package(&path, &registered_codec()).unwrap();
    assert!(
        !package
            .records
            .iter()
            .any(|row| row["kind"] == "wiki_profile")
    );
    let target = Fixture::restore(&path, &WikiCodec).unwrap();
    let row = target.vault.read_object(Y).unwrap().unwrap();
    assert_eq!(row.owner_scope_id, Some(story));
    assert_eq!(row.presence, "outside_package");
    assert_eq!(row.lifecycle, "active");
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
}

struct UnknownEndpointKind;

impl RestoreCodec for UnknownEndpointKind {
    fn name(&self) -> &str {
        RestoreCodec::name(&WikiCodec)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        RestoreCodec::validate(&WikiCodec, record)
    }

    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        let mut endpoints = WikiCodec.external_objects(record)?;
        for endpoint in &mut endpoints {
            endpoint.kind = "unknown_kind".into();
        }
        Ok(endpoints)
    }

    fn load(&self, _: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        panic!("An endpoint with an unknown kind must fail before load");
    }

    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        panic!("An endpoint with an unknown kind must fail before verify");
    }
}

#[test]
fn restore_rejects_endpoint_kind_missing_from_object_catalog() {
    let (source, story, _) = source_with_ref(false, true, false);
    let path = source.capture(story, &WikiCodec);
    let error = Fixture::restore(&path, &UnknownEndpointKind).err().unwrap();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.detail.as_deref(), Some("Unknown kind: unknown_kind"));
}

#[test]
fn rejects_package_declaring_a_live_profile_as_purged() {
    let (source, story, _) = source_with_ref(false, false, false);
    let valid = source.capture(story, &WikiCodec);
    let mut records: Vec<_> = open_package(&valid, &registered_codec())
        .unwrap()
        .records
        .into_iter()
        .filter(|record| record["kind"] == "wiki_profile")
        .collect();
    let profile = records
        .iter_mut()
        .find(|record| record["id"] == H.to_string())
        .unwrap();
    profile["attributes"][0]["refs"][0]["state"] = json!("purged_stub");
    let path = source.capture(story, &Wire(records));
    assert_eq!(
        Fixture::restore(&path, &WikiCodec).err().unwrap().code,
        "io.unreadable"
    );
    assert_eq!(
        Fixture::new().import(&path, None).unwrap_err().code,
        "io.unreadable"
    );
}

fn restore_with_external_target(source: &Fixture, story: Uuid, owner: Uuid) -> (Fixture, PathBuf) {
    let path = source.capture(story, &WikiCodec);
    let target = Fixture::restore(&path, &WikiCodec).unwrap();
    (target, source.capture(owner, &WikiCodec))
}

fn external_reference(vault: &Fixture) -> Uuid {
    vault.read(|db| {
        db.query_row("SELECT target_id FROM wiki_attribute_refs", [], |row| {
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })
    })
}

// Nghiệm thu P-M34 ca 12: việc riêng của đích ngoài gói đóng khi nối lại.
#[test]
fn closes_external_wiki_review_after_reconnection() {
    let (source, story, owner) = source_with_ref(false, true, false);
    let (target, incoming) = restore_with_external_target(&source, story, owner);
    let item = || {
        target.read(|db| {
            db.query_row(
                "SELECT item_id,state,resolved_utc_ms,scope_id,target_id,payload
         FROM review_queue WHERE item_kind='wiki_ref_outside_package'",
                [],
                |row| {
                    Ok((
                        Uuid::from_bytes(row.get(0)?),
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                        Uuid::from_bytes(row.get(3)?),
                        Uuid::from_bytes(row.get(4)?),
                        row.get::<_, String>(5)?,
                    ))
                },
            )
        })
    };
    let (id, state, resolved, scope, owner, payload) = item();
    assert_eq!(
        (state.as_str(), resolved, scope, owner),
        ("open", None, story, H)
    );
    assert_eq!(
        serde_json::from_str::<Value>(&payload).unwrap(),
        json!({"attribute_id":FIELD,"outside_profile_id":Y})
    );

    let job = Uuid::new_v4();
    for _ in 0..2 {
        target.import_job(&incoming, None, job).unwrap();
    }
    let (closed_id, state, resolved, _, _, _) = item();
    assert_eq!((closed_id, state.as_str()), (id, "done"));
    assert!(resolved.is_some());
    assert_eq!(target.count("SELECT count(*) FROM review_queue"), 1);
}

// Nghiệm thu P-M34 ca 14: trạng thái dọn hẳn ở nguồn phải còn ở kho mới.
#[test]
fn restores_purged_target_as_stub() {
    let (source, story, _) = source_with_ref(false, true, true);
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(
        target.vault.read_object(Y).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_attribute_refs"), 1);
    assert_eq!(
        target.count(
            "SELECT count(*) FROM review_queue WHERE item_kind='wiki_ref_purged' AND state='open'"
        ),
        1
    );
}

// Nghiệm thu P-M34 ca 13: nhập khi đích đã có đối tượng ở Truyện khác.
#[test]
fn import_reconnects_external_target() {
    let (source, story, owner) = source_with_ref(false, true, false);
    let target = Fixture::restore(&source.capture(owner, &WikiCodec), &WikiCodec).unwrap();
    let path = source.capture(story, &WikiCodec);
    target.import(&path, None).unwrap();
    let reference = target.read(|db| {
        db.query_row("SELECT target_id FROM wiki_attribute_refs", [], |row| {
            row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })
    });
    assert_eq!(reference, Y);
    assert_eq!(target.count("SELECT count(*) FROM review_queue"), 0);
}

// Nghiệm thu P-M34 ca 12/14: gói kê khai đúng hai trạng thái trước bước nạp.
#[test]
fn capture_distinguishes_external_target_from_purged_stub() {
    for (purged, state) in [(false, "outside_package"), (true, "purged_stub")] {
        let (source, story, owner) = source_with_ref(false, true, purged);
        let path = source.capture(story, &WikiCodec);
        let verified = open_package(&path, &registered_codec()).unwrap();
        assert_eq!(verified.manifest.external_endpoints.len(), 1);
        assert_eq!(verified.manifest.external_endpoints[0].id, Y);
        assert!(
            !verified
                .records
                .iter()
                .any(|entry| entry["id"] == Y.to_string())
        );
        let profile = verified
            .records
            .iter()
            .find(|entry| entry["id"] == H.to_string())
            .unwrap();
        assert_eq!(profile["attributes"][0]["refs"][0]["state"], state);
        let endpoints = WikiCodec.external_objects(profile).unwrap();
        assert_eq!(endpoints.len(), 1);
        assert_eq!(endpoints[0].id, Y);
        assert_eq!(endpoints[0].kind, "wiki_profile");
        assert_eq!(endpoints[0].owner_scope_id, Some(owner));
        assert_eq!(endpoints[0].purged, purged);
    }
}

// Nghiệm thu P-M34 ca 15: danh mục tùy biến mang cả hàng gốc để đổi tên.
#[test]
fn restores_custom_type_catalog() {
    let (source, story, _) = source_with_ref(false, false, false);
    source.write(|tx| {
        tx.execute("INSERT INTO wiki_type_catalog (scope_id,type_code,name) VALUES (?1,'linh_thu','Linh thú')",[story.as_bytes()])?;
        tx.execute("INSERT INTO wiki_profile_types VALUES (?1,'linh_thu')",[H.as_bytes()])?;
        Ok(())
    });
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    target.write(|tx| {
        assert_eq!(
            tx.execute(
                "UPDATE wiki_type_catalog SET name='Linh thú mới' WHERE type_code='linh_thu'",
                []
            )?,
            1
        );
        Ok(())
    });
}

// Nghiệm thu P-M34 ca 16: quyết định giữ kho chỉ khi tác giả chọn.
#[test]
fn import_conflict_receipt_requires_explicit_keep_local() {
    for keep in [true, false] {
        let source = Fixture::new();
        let a = source.story();
        let b = source.story();
        let library = source.library();
        source.write(|tx| {
            profile(tx, library, H, "Bản kho")?;
            add_shared_ref(tx, a, H, "wiki_profile", 1)?;
            add_shared_ref(tx, b, H, "wiki_profile", 1)
        });
        let path = source.capture(a, &Wire(vec![base(library, H, "Bản gói")]));
        let preview = preview(&source, &path);
        // Nghiệm thu P-A64 ca 5: cả hai Truyện dùng hồ sơ.
        let item = preview.items.iter().find(|i| i.id == H).unwrap();
        assert_eq!(item.title.as_deref(), Some("Bản gói"));
        assert_eq!(item.using_stories.len(), 2);
        assert!(item.using_stories.iter().any(|s| s.id == a));
        assert!(item.using_stories.iter().any(|s| s.id == b));
        assert!(item.take_incoming_allowed);
        assert!(
            preview
                .matches
                .iter()
                .any(|m| m.id == H && m.using_stories.contains(&b))
        );

        let choice = keep.then_some((H, ImportDecision::KeepLocal));
        let kept = source
            .import_with(&path, choice, Uuid::new_v4(), true)
            .unwrap();
        let pending = kept["unresolved_items"].as_array().unwrap();
        assert_eq!(pending.len(), usize::from(!keep));
        if !keep {
            assert_eq!(pending[0]["item_key"], format!("m02_wiki:{H}"));
            assert_eq!(pending[0]["outcome"]["code"], "conflict.state");
        }
        let count = source.read(|db| {
            db.query_row(
                "SELECT count(*) FROM op_item_results WHERE item_key=?1 AND result='keep_local'",
                [format!("m02_wiki:{H}")],
                |row| row.get::<_, i64>(0),
            )
        });
        assert_eq!(count, i64::from(keep), "{kept}");
        assert_eq!(
            source.count("SELECT count(*) FROM wiki_profiles WHERE title='Bản kho'"),
            1
        );
    }
}

// Nghiệm thu P-M34 theo TL: hồ sơ đứng trước danh mục trong lô nhập.
#[test]
fn imports_profile_before_custom_catalog() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| profile(tx, story, H, "Hạnh"));
    let mut record = field_record(story);
    record["attributes"] = json!([]);
    record["types"] = json!(["character", "linh_thu"]);
    let catalog = json!({"kind":"wiki_catalog","codec_version":1,"id":Uuid::from_u128(81),
        "owner_scope_id":story,"types":[{"type_code":"linh_thu","name":"Linh thú","builtin":0,"hidden":0}],"sections":[]});
    let path = source.capture(story, &Wire(vec![catalog, record]));
    let pack = open_package(&path, &registered_codec()).unwrap();
    let order: Vec<_> = pack
        .records
        .iter()
        .filter_map(|r| r["kind"].as_str())
        .filter(|k| matches!(*k, "wiki_catalog" | "wiki_profile"))
        .collect();
    assert_eq!(order, ["wiki_profile", "wiki_catalog"]);
    let target = Fixture::new();
    target.import(&path, None).unwrap();
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_profile_types WHERE type_code='linh_thu'"),
        1
    );
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_type_catalog WHERE type_code='linh_thu'"),
        1
    );
}

// Nghiệm thu P-M34 ca 18: P-A42 đã nạp nhóm, codec phải tự xếp cha trước con.
#[test]
fn imports_merge_sent_before_both_profiles() {
    let (source, story, _) = source_with_ref(false, false, false);
    let merge = Uuid::from_u128(52);
    source.write(|tx| {
        tx.execute("INSERT INTO wiki_type_catalog (scope_id,type_code,name) VALUES (?1,'linh_thu','Linh thú')",[story.as_bytes()])?;
        tx.execute("INSERT INTO wiki_profile_types VALUES (?1,'linh_thu')",[H.as_bytes()])?;
        Ok(())
    });
    super::tests::set_wiki_level(
        &source.vault,
        ScopeTarget::Library(LibraryId(source.library())),
        ModuleLevel::Basic,
    );
    super::tests::set_wiki_level(
        &source.vault,
        ScopeTarget::Story(StoryId(story)),
        ModuleLevel::Basic,
    );
    super::lifecycle::merge_profiles(&source.vault, OpId(merge), Y, H, 11).unwrap();
    let path = source.capture(story, &WikiCodec);

    // Đảo thứ tự của lô nghiệp vụ và cập nhật kê khai để đọc qua đường nhập thật.
    let manifest_path = path.join("manifest.json");
    let mut manifest: PackageManifest =
        serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    let file = manifest
        .files
        .iter_mut()
        .find(|entry| entry.codec.as_deref() == Some("m02_wiki"))
        .unwrap();
    let batch = path.join(&file.path);
    let raw = fs::read_to_string(&batch).unwrap();
    let mut records = raw
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    records.sort_by_key(|record| match record["kind"].as_str() {
        Some("wiki_merge") => 0,
        Some("wiki_profile") => 1,
        Some("wiki_catalog") => 2,
        _ => panic!("Unexpected Wiki record {record}"),
    });
    let raw = records
        .iter()
        .map(|record| format!("{record}\n"))
        .collect::<String>();
    file.bytes = raw.len() as u64;
    file.sha256 = format!("{:x}", Sha256::digest(raw.as_bytes()));
    fs::write(batch, raw).unwrap();
    fs::write(manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();

    let verified = open_package(&path, &registered_codec()).unwrap();
    assert_eq!(
        verified
            .records
            .iter()
            .find(|record| record["kind"].as_str().unwrap().starts_with("wiki_"))
            .unwrap()["kind"],
        "wiki_merge"
    );
    let target = Fixture::new();
    target.import(&path, None).unwrap();
    assert_eq!(
        super::lifecycle::resolve_profile(&target.vault, Y).unwrap(),
        H
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_attribute_refs WHERE target_id IN (SELECT profile_id FROM wiki_profiles WHERE title='Hạnh')"), 1);
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_type_catalog WHERE type_code='linh_thu'"),
        1
    );
    assert_eq!(target.count("SELECT count(*) FROM op_item_results WHERE item_key LIKE 'm02_wiki:%' AND result='take_incoming'"), 4);
}

fn d03() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/phat-trien/hop-dong/mau-bo-tep/goi-truyen")
}

// Nghiệm thu P-M34 ca 10: hồi quy, xanh với bộ đọc D03 trên mã cũ.
#[test]
fn restores_unchanged_d03_package() {
    let mut preview = registered_codec();
    preview.register(&LegacyWikiCodec).unwrap();
    assert!(
        open_package(&d03(), &preview)
            .unwrap()
            .unsupported_codecs
            .is_empty()
    );
    let mut restore = RestoreCodecRegistry::default();
    restore.register(&WikiCodec).unwrap();
    restore.register(&LegacyWikiCodec).unwrap();
    let target = Fixture::restore_with(&d03(), &restore).unwrap();
    let row = target
        .vault
        .read_object(Uuid::from_u128(0x21))
        .unwrap()
        .unwrap();
    assert_eq!(
        (row.owner_scope_id, row.created_utc_ms, row.kind.as_str()),
        (Some(Uuid::from_u128(0x10)), 1, "wiki_profile")
    );
    assert_eq!(
        target.count("SELECT count(*) FROM wiki_profile_types WHERE type_code='character'"),
        1
    );
}

// Nghiệm thu P-M34 ca 11: thân và bìa của cả hồ sơ riêng và Dùng chung.
#[test]
fn restores_documents_and_cover_bytes() {
    let (source, story, library) = source_with_ref(true, false, false);
    for (id, scope) in [(H, story), (Y, library)] {
        let body = source.body(scope);
        let cover = source.cover(scope);
        source.write(|tx| {
            tx.execute(
                "UPDATE wiki_profiles SET body_doc_id=?2,cover_asset_id=?3 WHERE profile_id=?1",
                params![id.as_bytes(), body.doc_id.to_bytes(), cover.as_bytes()],
            )?;
            Ok(())
        });
    }
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(
        target.count(
            "SELECT count(*) FROM wiki_profiles p JOIN doc_heads h ON h.doc_id=p.body_doc_id
        JOIN asset_versions a ON a.asset_id=p.cover_asset_id"
        ),
        2
    );
    let hash = target.read(|db| {
        db.query_row("SELECT sha256 FROM asset_versions LIMIT 1", [], |row| {
            row.get::<_, String>(0)
        })
    });
    assert_eq!(target.vault.read_asset(&hash).unwrap().0.sha256, hash);
}

// Nghiệm thu P-M34 ca 4/9: Y tự đi theo ref vẫn là phụ thuộc của lượt sao lưu.
#[test]
fn stamp_covers_library_target_without_a_saved_shared_link() {
    let (source, story, _) = source_with_ref(true, false, false);
    let changed = source
        .vault
        .write(DbFile::Workspace, |tx| {
            let before = shared_wiki_stamp(tx, story)?;
            tx.execute(
                "UPDATE wiki_profiles SET title='Tên mới' WHERE profile_id=?1",
                [Y.as_bytes()],
            )?;
            Ok((before, shared_wiki_stamp(tx, story)?))
        })
        .unwrap();
    assert!(changed.0.is_some());
    assert_ne!(changed.0, changed.1);
}

// Nghiệm thu P-A54 ca 1: chỉ H được dùng chung, Y đi theo liên kết Thư viện.
#[test]
fn a54_restores_indirect_library_archive() {
    use crate::foundation::n1_vault::archive::{ArchiveOperation, archive, restore};
    let source = Fixture::new();
    let story = source.story();
    let library = source.library();
    let op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: Y,
        reason: None,
        now: 10,
    };
    source.write(|tx| {
        profile(tx, library, H, "Hạnh")?;
        profile(tx, library, Y, "Lão Lục")?;
        ref_field(tx, library, Y)?;
        add_shared_ref(tx, story, H, "wiki_profile", 1)?;
        archive(tx, &op, &[])
    });
    let path = source.capture(story, &WikiCodec);
    let rows = open_package(&path, &registered_codec()).unwrap().records;
    let of_kind = |kind: &str| {
        rows.iter()
            .filter(|r| r["kind"] == kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(of_kind("scope_shared_ref").len(), 1);
    assert_eq!(of_kind("scope_shared_ref")[0]["object_id"], json!(H));
    let ops = of_kind("archive_op");
    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0]["root_object_id"], json!(Y));
    assert_eq!(ops[0]["op_id"], json!(op.op_id.0));
    let items = of_kind("archive_op_item");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["object_id"], json!(Y));
    assert_eq!(items[0]["op_id"], json!(op.op_id.0));
    let ledger = of_kind("object");
    assert_eq!(
        ledger.iter().filter(|r| r["object_id"] == json!(Y)).count(),
        1
    );
    assert!(ledger.iter().any(|r| r["object_id"] == json!(Y)
        && r["archive_op_id"] == json!(op.op_id.0)
        && r["lifecycle"] == "archived"));
    let target = Fixture::restore(&path, &WikiCodec).unwrap();
    assert_eq!(target.count("SELECT count(*) FROM scope_shared_refs"), 1);
    assert_eq!(
        target.vault.read_object(Y).unwrap().unwrap().archive_op_id,
        Some(op.op_id.0)
    );
    target.write(|tx| {
        restore(
            tx,
            &ArchiveOperation {
                op_id: OpId::new(),
                now: 11,
                ..op
            },
            |_, _| Ok(()),
        )
    });
    assert_eq!(
        target.vault.read_object(Y).unwrap().unwrap().archive_op_id,
        None
    );
    assert_eq!(
        target
            .count("SELECT count(*) FROM objects WHERE kind='wiki_profile' AND lifecycle='active'"),
        2
    );
}
mod gender;

// Nghiệm thu P-M57: 11. Ca 10 hồi quy, xanh trên mã cũ ở restores_redirect_and_merge.
#[test]
fn empty_merge_parts_survive_restore() {
    let (source, story, _) = source_with_ref(false, false, false);
    for scope in [
        ScopeTarget::Library(LibraryId(source.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        super::tests::set_wiki_level(&source.vault, scope, ModuleLevel::Basic);
    }
    let merge = super::lifecycle::merge_profiles(&source.vault, OpId::new(), Y, H, 11).unwrap();
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    for fixture in [&source, &target] {
        assert_eq!(
            fixture.count(
                "SELECT count(*) FROM wiki_merges WHERE json_extract(moved_links,'$.parts')='{}'"
            ),
            1
        );
    }

    // Wiki mang nguyên phần nhật ký mà bộ phục hồi chưa có điểm nối để đọc.
    source.write(|tx| {
        tx.execute(
            "UPDATE wiki_merges SET moved_links=json_set(moved_links,
                '$.parts.m07_moc',json_array(1),'$.order',json_array('m07_moc'))",
            [],
        )?;
        Ok(())
    });
    let restored = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    for scope in [
        ScopeTarget::Library(LibraryId(restored.library())),
        ScopeTarget::Story(StoryId(story)),
    ] {
        super::tests::set_wiki_level(&restored.vault, scope, ModuleLevel::Basic);
    }
    assert_eq!(
        super::lifecycle::undo_merge(&restored.vault, merge, 12)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(
        super::lifecycle::resolve_profile(&restored.vault, Y).unwrap(),
        H
    );
}

// Nghiệm thu P-K12: 5. Gói chỉ có Wiki mang nguyên danh sách cần xem, cả dạng cũ và dạng mới.
#[test]
fn review_list_survives_restore_in_both_forms() {
    use super::lifecycle::{merge_profiles, merge_profiles_with_hooks, undo_merge};
    let id = "00000000-0000-0000-0000-000000000012";
    for (list, read) in [
        (json!([id]), json!([{"kind": "unknown", "id": id}])),
        (
            json!([{"kind": "relation", "id": id}]),
            json!([{"kind": "relation", "id": id}]),
        ),
    ] {
        let (source, story, _) = source_with_ref(false, false, false);
        let enable = |f: &Fixture| {
            for scope in [
                ScopeTarget::Library(LibraryId(f.library())),
                ScopeTarget::Story(StoryId(story)),
            ] {
                super::tests::set_wiki_level(&f.vault, scope, ModuleLevel::Basic);
            }
        };
        enable(&source);
        let op = OpId::new();
        merge_profiles(&source.vault, op, Y, H, 11).unwrap();
        source.write(|tx| {
            tx.execute(
                "UPDATE wiki_merges SET moved_links=json_set(moved_links,'$.needs_review',json(?1))",
                [list.to_string()],
            )?;
            Ok(())
        });
        let restored = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
        enable(&restored);
        let stored = restored.read(|db| {
            db.query_row(
                "SELECT json_extract(moved_links,'$.needs_review') FROM wiki_merges",
                [],
                |row| row.get::<_, String>(0),
            )
        });
        assert_eq!(stored.parse::<Value>().unwrap(), list);
        let again = merge_profiles_with_hooks(&restored.vault, op, Y, H, 12, &[]).unwrap();
        assert_eq!(json!(again.needs_review), read);
        undo_merge(&restored.vault, op.0, 13).unwrap();
        assert_eq!(
            super::lifecycle::resolve_profile(&restored.vault, Y).unwrap(),
            Y
        );
    }
}

// Nghiệm thu P-M83: 8. Thứ tự nguồn trong gói ngược với thứ tự gộp.
#[test]
fn merge_order_survives_restore_and_import() {
    use super::lifecycle::{merge_profiles, resolve_profile, undo_merge};
    let (source, story, _) = source_with_ref(false, false, false);
    let other = Uuid::from_u128(23);
    source.write(|tx| profile(tx, story, other, "Bà Ba"));
    let enable = |f: &Fixture| {
        for scope in [
            ScopeTarget::Library(LibraryId(f.library())),
            ScopeTarget::Story(StoryId(story)),
        ] {
            super::tests::set_wiki_level(&f.vault, scope, ModuleLevel::Basic);
        }
    };
    enable(&source);
    let first = merge_profiles(&source.vault, OpId(Uuid::from_u128(52)), other, H, 11).unwrap();
    let middle = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    enable(&middle);
    let last = merge_profiles(&middle.vault, OpId(Uuid::from_u128(51)), Y, H, 10).unwrap();
    let path = middle.capture(story, &WikiCodec);
    let restored = Fixture::restore(&path, &WikiCodec).unwrap();
    let imported = Fixture::new();
    imported.import(&path, None).unwrap();
    for f in [&imported, &restored] {
        enable(f);
        let error = undo_merge(&f.vault, first, 12).unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail, Some(last.to_string()));
        assert_eq!(
            f.count("SELECT count(*) FROM wiki_merges WHERE undone_utc_ms IS NULL"),
            2
        );
        for id in [other, Y] {
            assert_eq!(resolve_profile(&f.vault, id).unwrap(), H);
        }
        undo_merge(&f.vault, last, 13).unwrap();
        undo_merge(&f.vault, first, 14).unwrap();
        for id in [other, Y] {
            assert_eq!(resolve_profile(&f.vault, id).unwrap(), id);
        }
        let target = f.read(|db| {
            db.query_row(
                "SELECT target_id FROM wiki_attribute_refs WHERE attribute_id=?1",
                [FIELD.as_bytes()],
                |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
            )
        });
        assert_eq!(target, Y);
    }
}

// P-A64 vòng 1 B: cùng mã, chỉ phạm vi có định nghĩa khác kiểu bị chặn.
#[test]
fn a64_field_conflict_belongs_to_destination_scope() {
    let source = Fixture::new();
    let a = source.story();
    let b = source.story();
    let base = source.capture_scope(PackageScope::Library, &Wire(vec![]));
    let dest = Fixture::restore(&base, &WikiCodec).unwrap();
    source.write(|tx| {
        profile(tx, a, H, "Hạnh")?;
        profile(tx, b, Y, "Yến")
    });
    let mut second = field_record(b);
    second["id"] = json!(Y);
    second["title"] = json!("Yến");
    second["attributes"][0]["attribute_id"] = json!(Uuid::new_v4());
    second["attributes"][0]["value"] = json!(LOCAL_OPTION);
    second["attributes"][0]["option"]["option_id"] = json!(LOCAL_OPTION);
    let path = source.capture_scope(PackageScope::Library, &Wire(vec![field_record(a), second]));
    for (left, right, expected) in [
        ("text", "option", vec![H]),
        ("option", "text", vec![Y]),
        ("text", "text", vec![H, Y]),
        ("option", "option", vec![]),
    ] {
        dest.write(|tx|{
            for (scope,kind) in [(a,left),(b,right)] {
                tx.execute("INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
                    VALUES (?1,?2,'Nhóm máu',?3,1) ON CONFLICT(scope_id,attribute_code) DO UPDATE SET value_kind=excluded.value_kind",params![scope.as_bytes(),CODE,kind])?;
            }
            Ok(())
        });
        let report = preview(&dest, &path);
        assert_eq!(report.conflicts.len(), expected.len());
        assert_eq!(
            report.items.iter().map(|i| i.id).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(report.new_count, 2 - expected.len());
        assert!(report.items.iter().all(|i| !i.take_incoming_allowed));
    }
}

// P-A64 vòng 1 A: Giữ không vượt qua bước kiểm kiểu trường.
#[test]
fn a64_field_conflict_precedes_explicit_keep() {
    for kind in ["text", "option"] {
        let (_source, target, _, path) = target_for_field(kind);
        let report = preview(&target, &path);
        let result = target.import(&path, Some(ImportDecision::KeepLocal));
        if kind == "text" {
            assert_eq!(report.conflicts.len(), 1);
            assert_eq!(report.conflicts[0].field_code, CODE);
            assert_eq!(
                report.items.iter().find(|i| i.id == H).unwrap().kind,
                "wiki_profile"
            );
            let error = result.unwrap_err();
            assert_eq!(error.code, "conflict.state");
            assert_eq!(
                serde_json::from_str::<Value>(&error.detail.unwrap()).unwrap()["field_code"],
                CODE
            );
            assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
        } else {
            assert!(report.conflicts.is_empty());
            assert_eq!(result.unwrap()["unresolved_items"], json!([]));
            assert_eq!(read_blood_group(&target, H).1, "option");
        }
    }
}

// Nghiệm thu P-G14: 7, 9. Cờ «nhiều điều» đi theo gói; gói cũ không có cờ thì là một giá trị.
#[test]
fn the_many_flag_travels_and_old_packages_read_as_single() {
    let source = Fixture::new();
    let story = source.story();
    source.write(|tx| {
        profile(tx, story, H, "Hạnh")?;
        tx.execute(
            "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms,many)
             VALUES (?1,'health','Sức khỏe','text',1,1)",
            [story.as_bytes()],
        )?;
        tx.execute(
            "INSERT INTO wiki_attributes VALUES (?1,?2,'status','health','\"khỏe\"',0,7)",
            params![FIELD.as_bytes(), H.as_bytes()],
        )?;
        Ok(())
    });
    source.cover(story);
    let restored = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    let flags = "SELECT many FROM wiki_attribute_defs WHERE attribute_code='health'";
    assert_eq!(restored.count(flags), 1);

    let mut old = field_record(story);
    let field = &mut old["attributes"][0];
    field["attribute_code"] = json!("health");
    field["value"] = json!("khỏe");
    field["definition"]["value_kind"] = json!("text");
    field["option"] = Value::Null;
    assert_eq!(field["definition"].get("many"), None);
    let source = Fixture::new();
    let story = source.story();
    old["owner_scope_id"] = json!(story);
    source.write(|tx| profile(tx, story, H, "Hạnh"));
    source.cover(story);
    let path = source.capture(story, &Wire(vec![old]));
    let restored = Fixture::restore(&path, &WikiCodec).unwrap();
    assert_eq!(restored.count(flags), 0);
}
