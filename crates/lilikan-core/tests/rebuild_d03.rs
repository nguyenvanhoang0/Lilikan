use std::{
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{error::AppError, id::StoryId},
    foundation::{
        n1_vault::{
            package::{RestoreCodec, RestoreCodecRegistry},
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::{CfgScopeGetReq, ModuleLevel, ScopeTarget, cfg_scope_get},
    },
    modules::m02_wiki::{WikiProfileRecord, load_wiki_profile},
};
use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

const D03: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/hop-dong/mau-bo-tep/goi-truyen"
);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> std::io::Result<Self> {
        let root = std::env::temp_dir().join(format!("lilikan-d03-{}", Uuid::new_v4()));
        fs::create_dir(&root)?;
        Ok(Self(root))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// Ca 1 chỉ mở một lượt công bố. Các ca gửi lại và sổ thử trên đĩa
// của A17 nằm ở bộ thử N1, với điểm ngắt đúng biên.
struct Registry<'a> {
    workspace: &'a Path,
    id: Uuid,
}

impl RestoreRegistry for Registry<'_> {
    fn lookup(&self, _identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        assert!(identity.source_vault_id.is_none());
        Ok(RestoreRegistration::Reserved(self.id))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        assert_eq!(workspace.vault_id(), self.id);
        assert!(!self.workspace.exists());
        Ok(fs::rename(workspace.directory(), self.workspace)?)
    }
}

// Ghép tại bên gọi để N1 điều phối nạp mà không phụ thuộc mô-đun.
struct WikiCodec;

impl RestoreCodec for WikiCodec {
    fn name(&self) -> &str {
        "wiki"
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        WikiProfileRecord::from_package_record(record).map(|_| ())
    }

    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            load_wiki_profile(tx, &WikiProfileRecord::from_package_record(record)?)?;
        }
        Ok(())
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            let invalid = |field: &str| {
                AppError::new("io.unreadable")
                    .with_detail(format!("Invalid Wiki profile field: {field}"))
            };
            let text = |field: &str| record[field].as_str().ok_or_else(|| invalid(field));
            let id = |field: &str| Uuid::parse_str(text(field)?).map_err(|_| invalid(field));
            let time = |field: &str| record[field].as_i64().ok_or_else(|| invalid(field));
            let created = time("created_utc_ms")?;
            let expected = WikiSnapshot {
                scope: id("owner_scope_id")?,
                title: text("title")?.to_owned(),
                profile_type: text("profile_type")?.to_owned(),
                created,
                updated: time("updated_utc_ms")?,
                object_created: created,
                object_updated: created,
            };
            if read_wiki(db, id("id")?)? != expected {
                return Err(AppError::new("io.unreadable")
                    .with_detail("Restored Wiki profile differs from package"));
            }
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
struct WikiSnapshot {
    scope: Uuid,
    title: String,
    profile_type: String,
    created: i64,
    updated: i64,
    object_created: i64,
    object_updated: i64,
}

fn read_wiki(db: &Connection, id: Uuid) -> Result<WikiSnapshot, AppError> {
    Ok(db.query_row(
        "SELECT o.owner_scope_id, p.title, t.type_code,
                p.created_utc_ms, p.updated_utc_ms, o.created_utc_ms, o.updated_utc_ms
         FROM wiki_profiles p JOIN wiki_profile_types t USING (profile_id)
         JOIN objects o ON o.object_id = p.profile_id
         WHERE p.profile_id = ?1 AND o.kind = 'wiki_profile'",
        [id.as_bytes()],
        |row| {
            Ok(WikiSnapshot {
                scope: Uuid::from_bytes(row.get(0)?),
                title: row.get(1)?,
                profile_type: row.get(2)?,
                created: row.get(3)?,
                updated: row.get(4)?,
                object_created: row.get(5)?,
                object_updated: row.get(6)?,
            })
        },
    )?)
}

// Nghiệm thu P-A17 ca 1. Bộ tệp và đáp án do P-D03 cung cấp.
#[test]
fn restores_d03_with_a_real_wiki_profile() {
    let fixture = Fixture::new().unwrap();
    let destination = fixture.0.join("folder");
    fs::create_dir(&destination).unwrap();
    let workspace = fixture.0.join("workspace");
    let registry = Registry {
        workspace: &workspace,
        id: Uuid::new_v4(),
    };
    let request = RestoreVaultRequest {
        job_id: Uuid::new_v4(),
        package_directory: Path::new(D03),
        vault_folder: &destination,
        staging_root: &fixture.0.join("staging"),
    };

    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiCodec).unwrap();
    let restored = vault_backup_restore(&request, &codecs, &registry).unwrap();
    assert_eq!(restored.vault_id, registry.id);
    assert!(restored.unsupported_codecs.is_empty());

    let vault = Vault::open(&workspace).unwrap();
    let owner_scope = Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap();
    let configuration = cfg_scope_get(
        &vault,
        CfgScopeGetReq {
            target: ScopeTarget::Story(StoryId(owner_scope)),
        },
    )
    .unwrap();
    assert_eq!(configuration.modules["m02_wiki"].value, ModuleLevel::Off);
    vault
        .read(DbFile::Workspace, |db| {
            let profile_id = Uuid::parse_str("00000000-0000-0000-0000-000000000021").unwrap();
            assert_eq!(
                read_wiki(db, profile_id)?,
                WikiSnapshot {
                    scope: owner_scope,
                    title: "Hạnh".to_owned(),
                    profile_type: "character".to_owned(),
                    created: 1,
                    updated: 1,
                    object_created: 1,
                    object_updated: 1,
                }
            );
            let report: (i64, i64, i64, i64) = db.query_row(
                "SELECT commit_seq, (SELECT count(*) FROM doc_revisions),
                    (SELECT count(*) FROM content_blobs), (SELECT count(*) FROM asset_versions)
             FROM workspace_marks",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )?;
            assert_eq!(report, (3, 4, 3, 3));
            Ok(())
        })
        .unwrap();
}
