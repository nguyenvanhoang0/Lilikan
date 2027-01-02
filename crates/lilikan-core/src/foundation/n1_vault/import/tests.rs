use std::{
    fs,
    path::{Path, PathBuf},
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::*;
use crate::{
    common::{file_ops::with_faults, id::OpId},
    foundation::{
        n1_vault::{
            package::{CaptureRequest, HistoryPolicy, PackageManifest, capture_package},
            storage::{DbFile, workspace_commit_seq},
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, lib_chapter_create, lib_story_create,
        },
        n4_versions::ContentBlob,
    },
};

const STORY: Uuid = Uuid::from_u128(10);
const ENDPOINT: Uuid = Uuid::from_u128(20);
const CORE: &str = "records/core/000001.jsonl";

struct Fixture {
    vault: Option<Vault>,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("lilikan-p-a18-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let vault = Vault::open(root.join("vault")).unwrap();
        Self {
            vault: Some(vault),
            root,
        }
    }

    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }

    fn workspace(&self) -> (Vec<u8>, i64) {
        let sequence = self
            .vault()
            .read_transaction(DbFile::Workspace, workspace_commit_seq)
            .unwrap();
        (
            fs::read(self.root.join("vault/workspace.sqlite3")).unwrap(),
            sequence,
        )
    }

    fn initialize_vault_id(&self) {
        self.vault().write(DbFile::Workspace, |tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, 1, ?3)",
                rusqlite::params![Uuid::new_v4().as_bytes(), version, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        }).unwrap();
    }

    fn preview<T>(&self, call: impl FnOnce(&Vault) -> T) -> T {
        let before = self.workspace();
        let result = call(self.vault());
        assert_eq!(self.workspace(), before);
        result
    }

    fn package(&self) -> PathBuf {
        let package = self.root.join("package");
        fs::create_dir(&package).unwrap();
        let manifest = json!({
            "format_version": 2,
            "min_reader_format_version": 2,
            "package_id": Uuid::new_v4(),
            "kind": "story",
            "scope": {"kind":"story", "id": STORY},
            "created_utc_ms": 1,
            "snapshot_commit_seq": 41,
            "policy_version": 1,
            "config_version": 1,
            "history_level":"full",
            "external_endpoints": [{"id": ENDPOINT, "kind":"story", "reason":"out_of_scope"}],
            "files": [],
            "module_codecs": {},
        });
        write_manifest(&package, &manifest);
        write_title(&package, "Tiếng Việt".as_bytes());
        package
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        drop(self.vault.take());
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn manifest(package: &Path) -> Value {
    serde_json::from_slice(&fs::read(package.join("manifest.json")).unwrap()).unwrap()
}

fn write_manifest(package: &Path, value: &Value) {
    fs::write(
        package.join("manifest.json"),
        serde_json::to_vec(value).unwrap(),
    )
    .unwrap();
}

fn entry(path: &str, kind: &str, bytes: &[u8]) -> Value {
    json!({
        "path": path, "kind": kind, "bytes": bytes.len(),
        "sha256": format!("{:x}", Sha256::digest(bytes))
    })
}

fn rewrite(package: &Path, path: &str, kind: &str, bytes: &[u8]) {
    let full = package.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, bytes).unwrap();
    let mut header = manifest(package);
    let files = header["files"].as_array_mut().unwrap();
    let new = entry(path, kind, bytes);
    if let Some(previous) = files.iter_mut().find(|file| file["path"] == path) {
        *previous = new;
    } else {
        files.push(new);
    }
    write_manifest(package, &header);
}

fn write_title(package: &Path, title: &[u8]) {
    let mut bytes = format!(
        "{{\"codec_version\":1,\"kind\":\"scope\",\"scope_id\":\"{STORY}\",\"scope_kind\":\"story\"}}\n{{\"codec_version\":1,\"id\":\"{STORY}\",\"kind\":\"story\",\"title\":\""
    ).into_bytes();
    bytes.extend_from_slice(title);
    bytes.extend_from_slice(b"\"}\n");
    rewrite(package, CORE, "records", &bytes);
}

fn basic_preview(fixture: &Fixture, package: &Path) -> Result<ImportPreview, AppError> {
    fixture.preview(|vault| {
        vault_import_preview(
            vault,
            package,
            &CodecRegistry::default(),
            &RestoreCodecRegistry::default(),
        )
    })
}

// Nghiệm thu P-A18 ca 1: đích ngoài gói được đối chiếu với kho trống.
#[test]
fn c01_preview_reports_scope_mark_and_missing_endpoint() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let result = basic_preview(&fixture, &package).unwrap();
    assert_eq!(result.scope, PackageScope::Story(STORY));
    assert_eq!(result.snapshot_commit_seq, 41);
    assert_eq!(result.missing_endpoints.len(), 1);
    assert_eq!(result.missing_endpoints[0].id, ENDPOINT);
    assert!(result.matches.is_empty());
    // Nghiệm thu P-A64 ca 3.
    assert_eq!(result.new_count, 1);
    assert_eq!(result.story_title.as_deref(), Some("Tiếng Việt"));
    assert_eq!(result.package_utc_ms, 1);
    lib_story_create(
        fixture.vault(),
        LibStoryCreateReq {
            op_id: OpId(ENDPOINT),
        },
        1,
    )
    .unwrap();
    assert!(
        basic_preview(&fixture, &package)
            .unwrap()
            .missing_endpoints
            .is_empty()
    );
}

// Nghiệm thu P-A18 ca 2: ID revision trùng, payload trùng và payload khác.
#[test]
fn c02_revision_identity_conflict_keeps_local_revision() {
    let fixture = Fixture::new();
    let vault = fixture.vault();
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    lib_chapter_create(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id: None,
        },
        2,
    )
    .unwrap();
    let request = CaptureRequest {
        destination: &fixture.root,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Story(story.0),
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    let package = capture_package(vault, &request, &CodecRegistry::default(), || false).unwrap();
    let header: PackageManifest = package.manifest;
    let local_revision = || {
        vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(
                    "SELECT revision_id, content_key FROM doc_revisions",
                    [],
                    |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?)),
                )?)
            })
            .unwrap()
    };
    let (revision, old_key) = local_revision();
    let identical = basic_preview(&fixture, &package.directory).unwrap();
    let matching = identical
        .matches
        .iter()
        .find(|row| row.id == revision)
        .unwrap();
    assert!(matching.can_reuse);
    assert!(matching.conflict.is_none());
    let tree = json!({"type":"doc","attrs":{"label":"Khác"}});
    let content = ContentBlob::from_content(tree.clone()).unwrap();
    let (schema, hash) = content.key().split_once(':').unwrap();
    let file = header
        .files
        .iter()
        .find(|file| file.path.starts_with("content/"))
        .unwrap();
    rewrite(&package.directory, &file.path, "content", format!(
        "{}\n", json!({"content_key":content.key(), "schema_version":schema.parse::<u32>().unwrap(), "sha256":hash,"tree":tree})
    ).as_bytes());

    for file in header
        .files
        .iter()
        .filter(|file| file.path.starts_with("records/documents/"))
    {
        let raw = fs::read_to_string(package.directory.join(&file.path)).unwrap();
        let mut records = Vec::new();
        for line in raw.lines() {
            let mut record: Value = serde_json::from_str(line).unwrap();
            if record["kind"] == "doc_revision" {
                assert_eq!(record["id"], revision.to_string());
                assert_eq!(record["content_key"], old_key);
                record["content_key"] = json!(content.key());
            }
            records.push(format!("{record}\n"));
        }
        rewrite(
            &package.directory,
            &file.path,
            "records",
            records.concat().as_bytes(),
        );
    }
    let result = basic_preview(&fixture, &package.directory).unwrap();
    assert_eq!(local_revision(), (revision, old_key));
    // Nghiệm thu P-A64 ca 1, 2, 11.
    assert_eq!(
        (
            identical.new_count,
            identical.same_count,
            identical.items.len()
        ),
        (0, 2, 0)
    );
    assert_eq!(result.items.len(), 1);
    assert!(result.items[0].identity_conflict);
    assert!(!result.items[0].take_incoming_allowed);
    assert!(result.items[0].title.is_none());
    let matching = result
        .matches
        .iter()
        .filter(|row| row.id == revision)
        .collect::<Vec<_>>();
    assert_eq!(matching.len(), 1);
    assert!(!matching[0].can_reuse);
    let conflict = matching[0].conflict.as_ref().unwrap();
    assert_eq!(conflict.code, "conflict.state");
    let detail: Value = serde_json::from_str(conflict.detail.as_deref().unwrap()).unwrap();
    assert_eq!(detail["kind"], "identity");
}

// Nghiệm thu P-A18 ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn c03_missing_asset_reports_its_path() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let image = b"image";
    let hash = format!("{:x}", Sha256::digest(image));
    let path = format!("assets/{}/{hash}", &hash[..2]);
    rewrite(&package, &path, "asset", image);
    assert!(basic_preview(&fixture, &package).is_ok());
    fs::remove_file(package.join(&path)).unwrap();
    let error = basic_preview(&fixture, &package).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(error.detail.unwrap().contains(&path));
}

// Nghiệm thu P-A18 ca 4: chỉ đổi phiên bản ở manifest.
#[test]
fn c04_newer_format_has_the_catalog_error() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let mut header = manifest(&package);
    header["format_version"] = json!(3);
    write_manifest(&package, &header);
    assert_eq!(
        basic_preview(&fixture, &package).unwrap_err().code,
        "vault.format_newer"
    );
}

// Nghiệm thu P-A18 ca 5: đường dẫn thư mục là ca hồi quy, xanh trên mã cũ.
#[test]
fn c05_rejects_unsafe_manifest_path_before_opening_payload() {
    let fixture = Fixture::new();
    let package = fixture.package();
    assert!(basic_preview(&fixture, &package).is_ok());
    for path in ["assets/../../x", "/outside", "assets/CON.txt"] {
        let mut header = manifest(&package);
        header["files"][0]["path"] = json!(path);
        write_manifest(&package, &header);
        let error = basic_preview(&fixture, &package).unwrap_err();
        assert_eq!(error.code, "io.unreadable");
        let detail = error.detail.unwrap();
        assert!(detail.contains(path), "{detail}");
        assert!(detail.contains("path"), "{detail}");
    }
}

// Hồi quy P-A18, đổi nghĩa ở P-A28: ZIP rỗng thiếu manifest bị từ chối, không đọc
// tệp nào qua đường thư mục, không tạo gì cạnh nguồn.
#[test]
fn rejects_empty_zip_without_manifest() {
    let fixture = Fixture::new();
    let archive = fixture.root.join("package.zip");
    // Bản ghi cuối của một ZIP rỗng.
    let mut bytes = [0; 22];
    bytes[..4].copy_from_slice(b"PK\x05\x06");
    fs::write(&archive, bytes).unwrap();
    let before = fs::read_dir(&fixture.root).unwrap().count();
    let (result, visits) = with_faults(&[], || basic_preview(&fixture, &archive)).unwrap();
    assert_eq!(result.unwrap_err().code, "io.unreadable");
    assert!(!visits.contains_key("package.read_file"));
    assert_eq!(fs::read(&archive).unwrap(), bytes);
    assert_eq!(fs::read_dir(&fixture.root).unwrap().count(), before);
}

fn metered_preview(
    fixture: &Fixture,
    package: &Path,
    bytes: u64,
    files: u64,
) -> Result<ImportPreview, AppError> {
    fixture.preview(|vault| {
        preview_with_limits(
            vault,
            package,
            &CodecRegistry::default(),
            &RestoreCodecRegistry::default(),
            Limits {
                bytes,
                files,
                version: 2,
                ratio: 20,
            },
        )
    })
}

fn assert_limit_before_payload(
    fixture: &Fixture,
    package: &Path,
    bytes: u64,
    files: u64,
    path: &str,
) {
    let before = fs::read_dir(&fixture.root).unwrap().count();
    let (result, visits) =
        with_faults(&[], || metered_preview(fixture, package, bytes, files)).unwrap();
    let error = result.unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let detail: Value = serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
    assert_eq!(detail["reason"], "limit");
    assert_eq!(detail["path"], path);
    assert!(!visits.contains_key("package.read_file"));
    assert_eq!(fs::read_dir(&fixture.root).unwrap().count(), before);
}

// Nghiệm thu P-A18 ca 6a: đúng trần byte thì đọc, vượt một byte thì dừng.
#[test]
fn c06a_checks_byte_cap_before_opening_payload() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let bytes = fs::metadata(package.join("manifest.json")).unwrap().len()
        + fs::metadata(package.join(CORE)).unwrap().len();
    let files = Limits::from_catalog().unwrap().files;
    assert!(metered_preview(&fixture, &package, bytes, files).is_ok());
    assert_limit_before_payload(&fixture, &package, bytes - 1, files, CORE);
}

// Nghiệm thu P-A18 ca 6b: đúng trần số tệp thì đọc, vượt một tệp thì dừng.
#[test]
fn c06b_checks_file_cap_before_opening_payload() {
    let fixture = Fixture::new();
    let package = fixture.package();
    let bytes = Limits::from_catalog().unwrap().bytes;
    assert!(metered_preview(&fixture, &package, bytes, 2).is_ok());
    assert_limit_before_payload(&fixture, &package, bytes, 1, "manifest.json");
}

// Nghiệm thu P-A18 ca 7: lô mẫu có SHA-256 và độ dài khớp kê khai.
// TCVN3: `printf 'Tiếng Việt' | iconv -f UTF-8 -t TCVN` cho hai byte dấu D5, D6.
// VNI-Windows: dựng «Tieáng Vieät» theo hai cặp e + E1 (ế) và e + E4 (ệ) của bảng VNI.
#[test]
fn c07_distinguishes_legacy_samples_from_invalid_utf8_and_unicode() {
    let fixture = Fixture::new();
    let package = fixture.package();
    for unicode in ["Tiếng Việt", "Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t"] {
        write_title(&package, unicode.as_bytes());
        let before = fs::read(package.join(CORE)).unwrap();
        assert!(basic_preview(&fixture, &package).is_ok());
        assert_eq!(fs::read(package.join(CORE)).unwrap(), before);
    }
    for (bytes, expected) in [
        (&b"bad \xff input"[..], "io.unreadable"),
        (&b"ba\x80d tex\x81t"[..], "io.unreadable"),
        (&b"Ti\xd5ng"[..], "io.unreadable"),
        (&b"Ti\xd5ng Vi\xd6t"[..], "io.legacy_encoding"),
        (&b"Tie\xe1ng Vie\xe4t"[..], "io.legacy_encoding"),
    ] {
        write_title(&package, bytes);
        assert_eq!(
            basic_preview(&fixture, &package).unwrap_err().code,
            expected
        );
    }
    let header = manifest(&package);
    let bytes = header["files"][0]["bytes"].as_u64().unwrap();
    for (field, invalid) in [
        ("bytes", json!(bytes + 1)),
        ("sha256", json!("0".repeat(64))),
    ] {
        let mut malformed = header.clone();
        malformed["files"][0][field] = invalid;
        write_manifest(&package, &malformed);
        assert_eq!(
            basic_preview(&fixture, &package).unwrap_err().code,
            "io.unreadable"
        );
    }
}

mod legacy_cases;
mod zip_cases;

mod batch_references;
mod dangling_reference;
mod receipt_batches;

mod outside_package;
mod resume;
mod shared_ref_provenance;

// Nghiệm thu P-A43 ca 2: chạm hòa giải trước khi lỗi trình đọc che mất.
#[test]
fn p_a43_copy_plan_distinguishes_an_object_from_a_revision() {
    use crate::foundation::n1_vault::package::{RestorePackage, VerifiedPackage};

    use super::{apply::ImportDecision, reconcile::Reconciliation, records::CompareRows};

    let fixture = Fixture::new();
    let header = serde_json::from_value(manifest(&fixture.package())).unwrap();
    let id = Uuid::new_v4();
    let doc = Uuid::new_v4();
    let revision = json!({
        "kind": "doc_revision", "id": id, "doc_id": doc, "context_id": Uuid::new_v4(),
    });
    let idea = json!({ "kind": "idea", "id": id, "body_revision_id": id });
    let source = RestorePackage {
        package: VerifiedPackage {
            module_ranges: Default::default(),
            manifest: header,
            records: vec![json!({ "kind": "doc", "id": doc }), revision.clone()],
            content: Default::default(),
            unsupported_codecs: Vec::new(),
        },
        manifest_sha256: Default::default(),
        revision_order: Default::default(),
        module_records: [("test_idea".to_owned(), vec![idea.clone()])].into(),
    };
    fixture
        .vault()
        .read(DbFile::Workspace, |db| {
            let decisions = [(id, ImportDecision::Copy), (doc, ImportDecision::Copy)].into();
            let plan = Reconciliation::inspect(
                db,
                super::reconcile::ImportRows {
                    core: &source.package.records,
                    modules: &source.module_records,
                },
                &decisions,
                &mut CompareRows::default(),
                &Default::default(),
                &RestoreCodecRegistry::default(),
                &|_, _| Uuid::new_v4(),
            )?;
            let copied_idea = plan.remap(&idea);
            let copied_revision = plan.remap(&revision);
            assert_ne!(copied_idea["id"], idea["id"]);
            assert_ne!(copied_revision["id"], revision["id"]);
            assert_ne!(copied_idea["id"], copied_revision["id"]);
            Ok(())
        })
        .unwrap();
}
mod check_dismissals;
mod config_resume;
mod draft_origins;
mod kept_doc_compare;
mod removed_versions;
mod story_copy;
