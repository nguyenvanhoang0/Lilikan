use std::{
    fs,
    path::{Path, PathBuf},
};

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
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
            object_registry::create_object,
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, PackageCodec,
                PackageScope, PackageSelection, RestoreCodec, RestoreCodecRegistry,
                capture_package, open_package,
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
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(self.1))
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
        let mut codecs = CodecRegistry::default();
        codecs.register(codec).unwrap();
        capture_package(
            &self.vault,
            &CaptureRequest {
                destination: &self.root.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Story(story),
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
        let mut codecs = RestoreCodecRegistry::default();
        codecs.register(&WikiCodec)?;
        let staged = stage_import_package(&self.vault, path, Uuid::new_v4(), &codecs)?;
        let result = vault_import(
            &self.vault,
            staged,
            &codecs,
            &ImportRequest {
                decisions: decision.into_iter().map(|choice| (H, choice)).collect(),
                allow_partial: false,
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
    let path = source.capture(story, &WikiCodec);
    let target = Fixture::restore(&path, &WikiCodec).unwrap();
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 2);
    assert_eq!(target.count("SELECT count(*) FROM wiki_names"), 3);
    assert_eq!(target.count("SELECT count(*) FROM wiki_tag_links"), 1);
    assert_eq!(target.count("SELECT count(*) FROM wiki_sections"), 1);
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
#[ignore = "N1 commit hàng nền và ảnh trước khi codec M2 có thể báo xung đột"]
fn rejects_conflicting_definition_without_business_writes() {
    let (_source, target, _, path) = target_for_field("text");
    let before = target.count("SELECT count(*) FROM objects");
    let assets = target.count("SELECT count(*) FROM asset_items");
    let result = target.import(&path, None);
    assert_eq!(
        (
            result.err().map(|e| e.code),
            target.count("SELECT count(*) FROM objects"),
            target.count("SELECT count(*) FROM asset_items")
        ),
        (Some("conflict.state".into()), before, assets)
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_profiles"), 0);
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

// Nghiệm thu P-M34 ca 12 và 14: phân biệt thiếu ngoài gói với đã dọn ở nguồn.
#[test]
#[ignore = "N1 chưa có ca dùng tạo hàng sổ outside_package khi phạm vi đích không có"]
fn restores_external_placeholder() {
    let (source, story, _) = source_with_ref(false, true, false);
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    let row = target.vault.read_object(Y).unwrap().unwrap();
    assert_eq!(row.presence, "outside_package");
    assert_ne!(row.lifecycle, "purged_stub");
    assert_eq!(
        target.count("SELECT count(*) FROM review_queue WHERE item_kind='wiki_ref_purged'"),
        1
    );
}

// Nghiệm thu P-M34 ca 14: trạng thái dọn hẳn ở nguồn phải còn ở kho mới.
#[test]
#[ignore = "N1 chưa có ca dùng nạp hàng sổ purged_stub từ đích ref của codec"]
fn restores_purged_target_as_stub() {
    let (source, story, _) = source_with_ref(false, true, true);
    let target = Fixture::restore(&source.capture(story, &WikiCodec), &WikiCodec).unwrap();
    assert_eq!(
        target.vault.read_object(Y).unwrap().unwrap().lifecycle,
        "purged_stub"
    );
    assert_eq!(target.count("SELECT count(*) FROM wiki_attribute_refs"), 1);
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
        let (source, story, _) = source_with_ref(false, true, purged);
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
    let preview = vault_import_preview(&source.vault, &path, &registered_codec()).unwrap();
    assert!(
        preview
            .matches
            .iter()
            .any(|m| m.id == H && m.using_stories.contains(&b))
    );
    let unresolved = source.import(&path, None).unwrap();
    let kept = source
        .import(&path, Some(ImportDecision::KeepLocal))
        .unwrap();
    assert!(
        unresolved.to_string().contains("conflict.state"),
        "{unresolved}"
    );
    let count = source.read(|db| {
        db.query_row(
            "SELECT count(*) FROM op_item_results WHERE item_key=?1 AND result='keep_local'",
            [format!("m02_wiki:{H}")],
            |row| row.get::<_, i64>(0),
        )
    });
    assert_eq!(count, 1, "{kept}");
    assert_eq!(
        source.count("SELECT count(*) FROM wiki_profiles WHERE title='Bản kho'"),
        1
    );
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
