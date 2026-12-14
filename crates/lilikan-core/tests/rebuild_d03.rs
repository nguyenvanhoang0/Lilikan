use std::{
    collections::{BTreeMap, BTreeSet},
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
use uuid::{Uuid, uuid};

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

// Đáp án độc lập trong bảng «Đối chiếu gói Truyện với SQLite» của P-D03.
fn assert_d03_oracle(db: &Connection) -> rusqlite::Result<()> {
    let library = uuid!("00000000-0000-0000-0000-000000000001");
    let story = uuid!("00000000-0000-0000-0000-000000000010");
    let main_context = uuid!("00000000-0000-0000-0000-000000000011");
    let docs = [
        uuid!("00000000-0000-0000-0000-000000000014"),
        uuid!("66587c41-95b0-4240-8e35-000000000114"),
        uuid!("66587c41-95b0-4240-8e35-000000000214"),
    ];
    let original_revision = uuid!("00000000-0000-0000-0000-000000000016");
    let heads = [
        uuid!("66587c41-95b0-4240-8e35-000000000116"),
        uuid!("66587c41-95b0-4240-8e35-000000000216"),
        uuid!("66587c41-95b0-4240-8e35-000000000316"),
    ];
    let keys = [
        "1:65b3c2c75d353c2166c9776751aecbafba47ba62cbbf2d88c164ed63fc481604",
        "1:97894dbf60d50ca194f53a08f368858a69553d1dcea8424c7a948e2f7c5c83ea",
        "1:e2945f4b58d296df1c0a1106521b81f94ef063f29168a778a8aa07a270724333",
    ];
    let shared = uuid!("66587c41-95b0-4240-8e35-000000000218");
    let structure: [(&str, &[Uuid]); 7] = [
        (
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            &[library],
        ),
        ("SELECT story_id FROM stories", &[story]),
        (
            "SELECT context_id FROM contexts",
            &[uuid!("00000000-0000-0000-0000-000000000002"), main_context],
        ),
        (
            "SELECT volume_id FROM volumes",
            &[
                uuid!("66587c41-95b0-4240-8e35-000000000112"),
                uuid!("00000000-0000-0000-0000-000000000012"),
            ],
        ),
        (
            "SELECT chapter_id FROM chapters",
            &[
                uuid!("00000000-0000-0000-0000-000000000013"),
                uuid!("66587c41-95b0-4240-8e35-000000000113"),
                uuid!("66587c41-95b0-4240-8e35-000000000213"),
            ],
        ),
        ("SELECT doc_id FROM docs", &docs),
        (
            "SELECT version_id FROM doc_versions",
            &[
                uuid!("00000000-0000-0000-0000-000000000015"),
                uuid!("66587c41-95b0-4240-8e35-000000000115"),
                uuid!("66587c41-95b0-4240-8e35-000000000215"),
            ],
        ),
    ];
    for (query, expected) in structure {
        let actual = db
            .prepare(query)?
            .query_map([], |row| row.get(0).map(Uuid::from_bytes))?
            .collect::<Result<BTreeSet<_>, _>>()?;
        assert_eq!(actual, expected.iter().copied().collect(), "{query}");
    }

    let working_heads = db
        .prepare("SELECT doc_id, context_id, working_revision_id FROM doc_heads")?
        .query_map([], |row| {
            Ok((
                (Uuid::from_bytes(row.get(0)?), Uuid::from_bytes(row.get(1)?)),
                Uuid::from_bytes(row.get(2)?),
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    assert_eq!(
        working_heads,
        docs.into_iter()
            .zip(heads)
            .map(|(doc, head)| ((doc, main_context), head))
            .collect()
    );

    let revisions = db
        .prepare("SELECT revision_id, content_key FROM doc_revisions")?
        .query_map([], |row| {
            Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let expected = [original_revision]
        .into_iter()
        .chain(heads)
        .zip([keys[0]].into_iter().chain(keys))
        .map(|(revision, key)| (revision, key.to_owned()))
        .collect();
    assert_eq!(revisions, expected);
    let content = db
        .prepare("SELECT content_key FROM content_blobs")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<BTreeSet<_>, _>>()?;
    assert_eq!(content, keys.into_iter().map(str::to_owned).collect());

    let assets = db
        .prepare("SELECT asset_id, sha256 FROM asset_versions")?
        .query_map([], |row| {
            Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let expected: BTreeMap<_, _> = [
        (
            uuid!("00000000-0000-0000-0000-000000000018"),
            "d3f71b3bc10f9c97954f448e565def1c1424392ad2a9254a74b744da18490feb",
        ),
        (
            uuid!("66587c41-95b0-4240-8e35-000000000118"),
            "f6b793f87dadea3db49ecd6b7377796dc4d742ea72282a3a1895f12e61e3bc35",
        ),
        (
            shared,
            "6d5bade090ea0673f2e7e911e0453234d7b300cbcf94c3829dcc6ca865adef93",
        ),
    ]
    .map(|(asset, hash)| (asset, hash.to_owned()))
    .into();
    assert_eq!(assets, expected);
    let shared_ref = db.query_row(
        "SELECT object_id FROM scope_shared_refs WHERE using_scope_id = ?1 AND object_kind = 'asset'",
        [story.as_bytes()],
        |row| row.get(0).map(Uuid::from_bytes),
    )?;
    assert_eq!(shared_ref, shared);
    Ok(())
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
            assert_d03_oracle(db)?;
            Ok(())
        })
        .unwrap();
}
