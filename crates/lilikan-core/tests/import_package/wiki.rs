use lilikan_core::{
    foundation::n1_vault::{
        import::stage_import_package,
        package::{
            ModuleRecords, PackageCodec, PackageSelection, RestoreCodec, RestoreCodecRegistry,
        },
    },
    modules::m02_wiki::{WikiProfileRecord, load_wiki_profile},
};
use rusqlite::Transaction;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::*;

struct Wiki(Vec<Value>);

impl PackageCodec for Wiki {
    fn name(&self) -> &str {
        "wiki"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.0.clone(),
            ..ModuleRecords::default()
        })
    }
    fn validate(&self, record: &Value) -> Result<(), AppError> {
        WikiProfileRecord::from_package_record(record).map(|_| ())
    }
}

impl RestoreCodec for Wiki {
    fn name(&self) -> &str {
        "wiki"
    }
    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }
    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            load_wiki_profile(tx, &WikiProfileRecord::from_package_record(record)?)?;
        }
        Ok(())
    }
    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            let id: Uuid = serde_json::from_value(record["id"].clone()).unwrap();
            let matches: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM wiki_profiles WHERE profile_id = ?1 AND title = ?2)",
                params![id.as_bytes(), record["title"].as_str().unwrap()],
                |row| row.get(0),
            )?;
            if !matches {
                return Err(
                    AppError::new("io.unreadable").with_detail("Wiki profile does not match")
                );
            }
        }
        Ok(())
    }
}

fn profile(scope: Uuid, id: Uuid, title: &str) -> Value {
    json!({
        "kind": "wiki_profile", "codec_version": 1, "id": id, "owner_scope_id": scope,
        "profile_type": "character", "title": title, "created_utc_ms": 1, "updated_utc_ms": 1,
    })
}

// Nghiệm thu P-A25 ca 6: cảnh báo là hồi quy xanh; phần hiểu được cần được ghi theo lựa chọn.
#[test]
fn c06_imports_supported_subset_and_keeps_source() {
    let source = Fixture::new();
    let story = source.story();
    let wiki = Wiki(vec![profile(story.0, Uuid::new_v4(), "Hạnh")]);
    let mut codecs = CodecRegistry::default();
    codecs.register(&wiki).unwrap();
    let path = source.package(story, &codecs);
    let file = path.join("records/modules/wiki/000001.jsonl");
    let original = fs::read(&file).unwrap();
    let target = Fixture::new();
    let result = target
        .import(&path, &CodecRegistry::default(), &[], true)
        .unwrap();
    assert_eq!(result.unsupported_codecs, ["wiki"]);
    assert_eq!(fs::read(&file).unwrap(), original);
    assert_eq!(
        target.number("SELECT count(*) FROM stories"),
        1,
        "approved subset must be imported"
    );
    assert_eq!(target.number("SELECT count(*) FROM wiki_profiles"), 0);
    let (stored, version): (String, i64) = target.read(|db| {
        db.query_row(
            "SELECT payload, codec_version FROM pkg_foreign_records WHERE module_code = 'wiki'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    });
    assert_eq!(
        stored.as_bytes(),
        original.strip_suffix(b"\n").unwrap_or(&original)
    );
    assert_eq!(version, 1);
}

// Ghim như lệnh tắt của tác giả: Truyện mới bật sẵn Wiki (P-C24).
fn disable_wiki(fixture: &Fixture, story: StoryId) {
    fixture.vault.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
             VALUES (?1, 'story', 'm02_wiki', 'off', 1, 1)", [story.to_bytes()],
        )?;
        Ok(())
    }).unwrap();
}

// Nghiệm thu P-A25 ca 7: gọi chủ bảng Wiki, tôn trọng thiết lập đang tắt.
#[test]
// Nghiệm thu P-A42 ca 5 và 8, hồi quy, xanh trên mã cũ.
fn c07_loads_wiki_while_disabled() {
    use lilikan_core::foundation::n6_framework::configuration::{
        CfgScopeGetReq, ModuleLevel, ScopeTarget, cfg_scope_get,
    };

    let fixture = Fixture::new();
    let story = fixture.story();
    disable_wiki(&fixture, story);
    let wiki = Wiki(vec![profile(story.0, Uuid::new_v4(), "Hạnh")]);
    let mut codecs = CodecRegistry::default();
    codecs.register(&wiki).unwrap();
    let path = fixture.package(story, &codecs);
    let mut restore = RestoreCodecRegistry::default();
    restore.register(&wiki).unwrap();
    fixture
        .import_with_owner(&path, &restore, &[], false)
        .unwrap();
    assert_eq!(
        fixture.number("SELECT count(*) FROM wiki_profiles"),
        1,
        "owner codec must write the profile"
    );
    fixture
        .import_with_owner(&path, &restore, &[], false)
        .unwrap();
    assert_eq!(
        fixture.number(
            "SELECT count(*) FROM op_item_results WHERE item_key LIKE 'wiki:%' AND result='reuse'"
        ),
        1
    );
    assert_eq!(fixture.number("SELECT count(*) FROM module_preferences WHERE module_code = 'm02_wiki' AND level = 'off'"), 1);
    let settings = cfg_scope_get(
        &fixture.vault,
        CfgScopeGetReq {
            target: ScopeTarget::Story(story),
        },
    )
    .unwrap();
    assert_eq!(settings.modules["m02_wiki"].value, ModuleLevel::Off);
    assert_eq!(fixture.number(
        "SELECT count(*) FROM event_consumers WHERE consumer_key = 'search' AND state = 'rebuild_needed'"
    ), 1);
    assert!(index_notices(&fixture) > 0);
}

// Nghiệm thu P-A25 ca 8: danh sách hai Truyện dùng Wiki chung là hồi quy xanh.
#[test]
fn c08_shared_wiki_decisions_are_per_item() {
    let fixture = Fixture::new();
    let story = fixture.story();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE stories SET title = 'Truyện đầu' WHERE story_id = ?1",
                [story.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let another = fixture.story();
    assert_ne!(story, another);
    let scope = fixture.read(|db| {
        db.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get::<_, [u8; 16]>(0),
        )
    });
    let keep = Uuid::new_v4();
    let copy = Uuid::new_v4();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            for id in [keep, copy] {
                let local = profile(Uuid::from_bytes(scope), id, "Bản kho");
                load_wiki_profile(tx, &WikiProfileRecord::from_package_record(&local)?)?;
                for source in [story, another] {
                    tx.execute(
                        "INSERT INTO scope_shared_refs VALUES (?1, ?2, 'wiki_profile', 1)",
                        params![source.to_bytes(), id.as_bytes()],
                    )?;
                }
            }
            Ok(())
        })
        .unwrap();
    let wiki = Wiki(vec![
        profile(Uuid::from_bytes(scope), keep, "Nguồn giữ"),
        profile(Uuid::from_bytes(scope), copy, "Nguồn chép"),
    ]);
    let mut codecs = CodecRegistry::default();
    codecs.register(&wiki).unwrap();
    let path = fixture.package(story, &codecs);
    let mut preview_readers = RestoreCodecRegistry::default();
    preview_readers.register(&wiki).unwrap();
    let preview = vault_import_preview(&fixture.vault, &path, &codecs, &preview_readers).unwrap();
    let mut stories = [story.0, another.0];
    stories.sort();
    for id in [keep, copy] {
        assert!(
            preview
                .matches
                .iter()
                .any(|item| item.id == id && item.using_stories == stories)
        );
    }
    let mut restore = RestoreCodecRegistry::default();
    restore.register(&wiki).unwrap();
    fixture
        .import_with_owner(
            &path,
            &restore,
            &[(keep, "keep_local"), (copy, "copy")],
            false,
        )
        .unwrap();
    assert_eq!(
        fixture.number("SELECT count(*) FROM wiki_profiles WHERE title = 'Nguồn chép'"),
        1,
        "copy decision must apply only to the second profile"
    );
    assert_eq!(
        fixture.number("SELECT count(*) FROM wiki_profiles WHERE title = 'Bản kho'"),
        2
    );
    assert_eq!(
        fixture.number("SELECT count(*) FROM wiki_profiles WHERE title = 'Nguồn giữ'"),
        0
    );
}

// Nghiệm thu P-A25 ca 6 (vùng tạm): giữ nguyên tệp codec lạ và xác định đúng kê khai đã dùng.
#[test]
fn staging_keeps_verified_bytes_and_reports_unknown_codec() {
    let source = Fixture::new();
    let story = source.story();
    let wiki = Wiki(vec![profile(story.0, Uuid::new_v4(), "Hạnh")]);
    let mut capture_codecs = CodecRegistry::default();
    capture_codecs.register(&wiki).unwrap();
    let path = source.package(story, &capture_codecs);
    let manifest = fs::read(path.join("manifest.json")).unwrap();
    let batch = Path::new("records/modules/wiki/000001.jsonl");
    let original_batch = fs::read(path.join(batch)).unwrap();

    let target = Fixture::new();
    let job_id = Uuid::new_v4();
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(&target.vault, &path, job_id, &codecs).unwrap();
    assert_eq!(staged.manifest().scope, PackageScope::Story(story.0));
    assert_eq!(
        staged.manifest_sha256(),
        <[u8; 32]>::from(Sha256::digest(manifest))
    );
    assert_eq!(staged.unsupported_codecs(), ["wiki"]);
    assert_eq!(
        fs::read(staged.directory().join(batch)).unwrap(),
        original_batch
    );
    assert_eq!(fs::read(path.join(batch)).unwrap(), original_batch);
    assert_eq!(target.number("SELECT count(*) FROM stories"), 0);
    assert_eq!(target.number("SELECT count(*) FROM import_receipts"), 0);
    let repeated = stage_import_package(&target.vault, &path, job_id, &codecs);
    assert_eq!(repeated.err().unwrap().code, "conflict.state");

    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&wiki).unwrap();
    let staged = stage_import_package(&target.vault, &path, Uuid::new_v4(), &codecs).unwrap();
    assert!(staged.unsupported_codecs().is_empty());
}

// Kiểm gói hỏng trước khi tạo vùng tạm hoặc sửa dữ liệu kho đích.
#[test]
fn staging_rejects_package_with_changed_payload() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let batch = package.path.join("content/000001.jsonl");
    let mut bytes = fs::read(&batch).unwrap();
    bytes[0] ^= 1;
    fs::write(&batch, bytes).unwrap();
    let target = Fixture::new();
    let job_id = Uuid::new_v4();
    let staged = stage_import_package(
        &target.vault,
        &package.path,
        job_id,
        &RestoreCodecRegistry::default(),
    );
    assert_eq!(staged.err().unwrap().code, "io.unreadable");
    assert!(
        !target
            .root
            .0
            .join("workspace")
            .join(format!(".tmp-{job_id}"))
            .exists()
    );
    assert_eq!(target.number("SELECT count(*) FROM stories"), 0);
}

// Ca kề bên P-A25 ca 1: gói mẫu v2 có byte ảnh, cấu hình, lịch sử và hồ sơ của chủ bảng.
#[test]
fn imports_d03_package_with_assets_and_module_data() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/phat-trien/hop-dong/mau-bo-tep/goi-truyen");
    let target = Fixture::new();
    let wiki = Wiki(vec![]);
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&wiki).unwrap();
    target
        .import_with_owner(&root, &codecs, &[], false)
        .unwrap();
    assert_eq!(target.number("SELECT count(*) FROM asset_objects"), 3);
    assert_eq!(target.number("SELECT count(*) FROM wiki_profiles"), 1);
    assert!(target.number("SELECT count(*) FROM doc_revisions") > 1);
    let hashes = target.read(|db| {
        let mut stmt = db.prepare("SELECT sha256 FROM asset_objects ORDER BY sha256")?;
        stmt.query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()
    });
    for hash in hashes {
        let (_, mut file) = target.vault.read_asset(&hash).unwrap();
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut bytes).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), hash);
    }
}

mod groups;
