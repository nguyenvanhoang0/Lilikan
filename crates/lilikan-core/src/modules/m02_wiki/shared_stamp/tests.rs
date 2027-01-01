use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
};

use rusqlite::{Connection, OpenFlags, params};
use serde_json::json;
use uuid::Uuid;

use crate::{
    common::{
        clock::TestClock,
        error::AppError,
        file_ops::TempDir,
        id::{ContextId, OpId},
    },
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy, BackupRequest, BackupState},
            opening::{VaultOpenReq, vault_open},
            package::{CodecRegistry, ModuleRecords, PackageCodec, PackageScope, PackageSelection},
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_doc},
    },
};

use super::shared_wiki_stamp;

const STORY: Uuid = Uuid::from_u128(0x10);
const FIRST: Uuid = Uuid::from_u128(0x20);
const SECOND: Uuid = Uuid::from_u128(0x21);
const ATTRIBUTE: Uuid = Uuid::from_u128(0x30);
const READ_COPY: &str = "LILIKAN_TEST_SHARED_WIKI_STAMP_COPY";
const EXPECTED_STAMP: &str = "LILIKAN_TEST_SHARED_WIKI_STAMP_EXPECTED";

struct Fixture {
    vault: Vault,
    database: PathBuf,
    destination: PathBuf,
    directory: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let directory = TempDir::new();
        let workspace = directory.0.join("workspace");
        let destination = directory.0.join("backup");
        fs::create_dir(&destination).unwrap();
        let (vault, _) = vault_open(VaultOpenReq {
            op_id: OpId::new(),
            workspace_directory: workspace.to_str().unwrap().into(),
            vault_folder: Some(destination.to_str().unwrap().into()),
        })
        .unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO objects (object_id,kind,owner_part,created_utc_ms,updated_utc_ms)
                     VALUES (?1,'story','n2',1,1)",
                    [STORY.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO scopes VALUES (?1,'story',1)",
                    [STORY.as_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO stories (story_id,title,created_utc_ms,updated_utc_ms)
                     VALUES (?1,'Truyện thử',1,1)",
                    [STORY.as_bytes()],
                )?;
                for profile in [SECOND, FIRST] {
                    tx.execute(
                        "INSERT INTO objects
                            (object_id,kind,owner_part,owner_scope_id,created_utc_ms,updated_utc_ms)
                         SELECT ?1,'wiki_profile','m02_wiki',scope_id,1,1
                         FROM scopes WHERE scope_kind = 'library'",
                        [profile.as_bytes()],
                    )?;
                    tx.execute(
                        "INSERT INTO wiki_profiles (profile_id,title,created_utc_ms,updated_utc_ms)
                         VALUES (?1,'Hồ sơ thử',1,1)",
                        [profile.as_bytes()],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        Self {
            vault,
            database: workspace.join("workspace.sqlite3"),
            destination,
            directory,
        }
    }

    fn refer_to(&self, profile: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO scope_shared_refs VALUES (?1,?2,'wiki_profile',1)",
                    params![STORY.as_bytes(), profile.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn change(&self, sql: &str, id: Uuid) {
        let rows = self
            .vault
            .write(
                DbFile::Workspace,
                |tx| Ok(tx.execute(sql, [id.as_bytes()])?),
            )
            .unwrap();
        assert_eq!(rows, 1);
    }

    fn stamp(&self) -> Option<String> {
        read_stamp(&self.database)
    }
}

fn read_stamp(database: &Path) -> Option<String> {
    let mut conn = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let tx = conn.transaction().unwrap();
    shared_wiki_stamp(&tx, STORY).unwrap()
}

// Nghiệm thu P-M15: chỉ tính hồ sơ Dùng chung; hồi quy, xanh trên mã cũ.
#[test]
fn returns_none_without_a_shared_wiki_reference() {
    let fixture = Fixture::new();
    assert_eq!(fixture.stamp(), None);
    fixture.change(
        "UPDATE objects SET owner_scope_id = (SELECT scope_id FROM scopes WHERE scope_kind = 'story')
         WHERE object_id = ?1",
        FIRST,
    );
    fixture.refer_to(FIRST);
    assert_eq!(fixture.stamp(), None);
}

// Nghiệm thu P-M15: đổi tiêu đề trong cùng mili giây vẫn đổi dấu.
#[test]
fn referenced_title_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let before = fixture.stamp();
    fixture.change(
        "UPDATE wiki_profiles SET title = 'Tên mới' WHERE profile_id = ?1",
        FIRST,
    );
    assert_ne!(fixture.stamp(), before);
}

// Nghiệm thu P-M15: đổi hồ sơ ngoài tập giữ dấu; hồi quy, xanh trên mã cũ.
#[test]
fn unreferenced_profile_does_not_change_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let before = fixture.stamp();
    fixture.change(
        "UPDATE wiki_profiles SET title = 'Tên mới', updated_utc_ms = 2 WHERE profile_id = ?1",
        SECOND,
    );
    assert_eq!(fixture.stamp(), before);
}

// Nghiệm thu P-M15: đổi giá trị và mốc của mục con đều đổi dấu.
#[test]
fn child_value_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    fixture.change(
        "INSERT INTO wiki_sections (profile_id,section_code) VALUES (?1,'overview')",
        FIRST,
    );
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO wiki_attributes
                    (attribute_id,profile_id,section_code,attribute_code,value,updated_utc_ms)
                 VALUES (?1,?2,'overview','name',json_quote('Tên cũ'),1)",
                params![ATTRIBUTE.as_bytes(), FIRST.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let before = fixture.stamp();
    fixture.change(
        "UPDATE wiki_attributes SET value = json_quote('Tên mới') WHERE attribute_id = ?1",
        ATTRIBUTE,
    );
    let after_value = fixture.stamp();
    fixture.change(
        "UPDATE wiki_attributes SET updated_utc_ms = 2 WHERE attribute_id = ?1",
        ATTRIBUTE,
    );
    assert_ne!(after_value, before);
    assert_ne!(fixture.stamp(), after_value);
}

// Nghiệm thu P-M15: đích của giá trị ref đổi dù JSON và mốc của trường giữ nguyên.
#[test]
fn child_reference_value_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO wiki_attributes
                    (attribute_id,profile_id,section_code,attribute_code,value,updated_utc_ms)
                 VALUES (?1,?2,'overview','related','[]',1)",
                params![ATTRIBUTE.as_bytes(), FIRST.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO wiki_attribute_refs (attribute_id,position,target_id,target_kind)
                 VALUES (?1,0,?2,'wiki_profile')",
                params![ATTRIBUTE.as_bytes(), SECOND.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let before = fixture.stamp();
    fixture.change(
        "DELETE FROM wiki_attribute_refs WHERE attribute_id = ?1",
        ATTRIBUTE,
    );
    assert_ne!(fixture.stamp(), before);
}

// Nghiệm thu P-M15: Lưu trữ đổi dấu ngay cả khi mốc không đổi.
#[test]
fn archive_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let before = fixture.stamp();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            let op = OpId::new().to_bytes();
            tx.execute(
                "INSERT INTO archive_ops (op_id,op_kind,root_object_id,requested_utc_ms)
                 VALUES (?1,'archive',?2,1)",
                params![op, FIRST.as_bytes()],
            )?;
            tx.execute(
                "UPDATE objects SET lifecycle = 'archived', archive_op_id = ?1 WHERE object_id = ?2",
                params![op, FIRST.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_ne!(fixture.stamp(), before);
    assert!(fixture.stamp().is_some());
}

// Nghiệm thu P-M15: thêm hồ sơ vào tập đã có đổi dấu.
#[test]
fn adding_reference_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let before = fixture.stamp();
    fixture.refer_to(SECOND);
    assert_ne!(fixture.stamp(), before);
}

// Nghiệm thu P-M15: bỏ một hồ sơ đổi dấu, bỏ hồ sơ cuối trả None.
#[test]
fn removing_reference_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    fixture.refer_to(SECOND);
    let before = fixture.stamp();
    let remove = |profile: Uuid| {
        fixture.change(
            "DELETE FROM scope_shared_refs WHERE object_id = ?1",
            profile,
        );
    };
    remove(FIRST);
    let remaining = fixture.stamp();
    remove(SECOND);
    assert_ne!(remaining, before);
    assert!(remaining.is_some());
    assert_eq!(fixture.stamp(), None);
}

// Nghiệm thu P-M15: các bảng con không có mốc riêng vẫn góp dữ liệu.
#[test]
fn profile_types_and_sections_change_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let before = fixture.stamp();
    fixture.change(
        "INSERT INTO wiki_profile_types (profile_id,type_code) VALUES (?1,'character')",
        FIRST,
    );
    let with_type = fixture.stamp();
    fixture.change(
        "INSERT INTO wiki_sections (profile_id,section_code) VALUES (?1,'overview')",
        FIRST,
    );
    assert_ne!(with_type, before);
    assert_ne!(fixture.stamp(), with_type);
}

// Nghiệm thu P-M15: dòng sổ còn được tính sau khi nội dung đã xóa.
#[test]
fn purged_profile_uses_registry_row() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let before = fixture.stamp();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM wiki_profiles WHERE profile_id = ?1",
                [FIRST.as_bytes()],
            )?;
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [FIRST.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let purged = fixture.stamp();
    assert_ne!(purged, before);
    assert!(purged.is_some());
}

// Nghiệm thu P-M15: cùng dữ liệu sinh cùng dấu trên bản sao ở tiến trình khác.
#[test]
fn stamp_is_stable_in_another_process() {
    if let Some(copy) = env::var_os(READ_COPY) {
        let actual = read_stamp(Path::new(&copy));
        assert!(actual.is_some(), "The copied shared profile has no stamp");
        assert_eq!(
            serde_json::to_string(&actual).unwrap(),
            env::var(EXPECTED_STAMP).unwrap()
        );
        return;
    }
    let fixture = Fixture::new();
    fixture.refer_to(SECOND);
    fixture.refer_to(FIRST);
    let expected = fixture.stamp();
    assert_eq!(fixture.stamp(), expected);

    let copy = fixture.directory.0.join("copy.sqlite3");
    Connection::open_with_flags(&fixture.database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
        .unwrap();
    let (_, module) = module_path!().split_once("::").unwrap();
    let output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("{module}::stamp_is_stable_in_another_process"),
        ])
        .env(READ_COPY, copy)
        .env(EXPECTED_STAMP, serde_json::to_string(&expected).unwrap())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}"
    );
}

// Codec tối thiểu để bộ thử công bố gói có hồ sơ được tham chiếu.
struct FixtureWikiCodec;

impl PackageCodec for FixtureWikiCodec {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        conn: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        assert!(selection.contains_object(FIRST));
        let (scope, title): ([u8; 16], String) = conn.query_row(
            "SELECT owner_scope_id, title
             FROM wiki_profiles JOIN objects ON object_id = profile_id WHERE profile_id = ?1",
            [FIRST.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(ModuleRecords {
            records: vec![json!({
                "kind": "wiki_profile",
                "codec_version": 1,
                "id": FIRST,
                "owner_scope_id": Uuid::from_bytes(scope),
                "title": title,
            })],
            ..ModuleRecords::default()
        })
    }
}

// Nghiệm thu P-M15: Backup::status báo pending dù mốc đã chụp giữ nguyên.
#[test]
fn backup_is_pending_when_shared_wiki_changes_at_the_same_commit() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    let commit_seq = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(
                conn.query_row("SELECT commit_seq FROM workspace_marks", [], |row| {
                    row.get::<_, i64>(0)
                })?,
            )
        })
        .unwrap();
    let read = |tx: &rusqlite::Transaction<'_>| {
        let actual: i64 = tx.query_row("SELECT commit_seq FROM workspace_marks", [], |row| {
            row.get(0)
        })?;
        assert_eq!(actual, commit_seq);
        shared_wiki_stamp(tx, STORY)
    };
    let request = BackupRequest {
        destination: &fixture.destination,
        scope: PackageScope::Story(STORY),
        policy: BackupPolicy::CatchUp,
        policy_version: 1,
        config_version: 1,
        tz_offset_min: 0,
        shared_dependencies: Some(&read),
        journal_last_write: None,
    };
    let clock = TestClock::new(100);
    let backup = Backup::new(&fixture.vault, &clock);
    let mut codecs = CodecRegistry::default();
    codecs.register(&FixtureWikiCodec).unwrap();
    let generation = backup
        .run(Uuid::new_v4(), &request, &codecs, &AtomicBool::new(false))
        .unwrap();
    assert_eq!(generation.commit_seq, commit_seq);
    assert_eq!(
        backup.status(&request, &codecs).unwrap().state,
        BackupState::UpToDate
    );

    // Chỉ đổi phụ thuộc để tái hiện ca 13, giữ nguyên mốc nguồn đã chụp.
    assert_eq!(
        Connection::open(&fixture.database)
            .unwrap()
            .execute(
                "UPDATE wiki_profiles SET title = 'Tên mới', updated_utc_ms = 2 WHERE profile_id = ?1",
                [FIRST.as_bytes()],
            )
            .unwrap(),
        1,
    );
    let pending = backup.status(&request, &codecs).unwrap();
    assert_eq!(pending.state, BackupState::Pending);
    assert_eq!(pending.generations[0].id, generation.id);
}

// Nghiệm thu P-K07: thêm bài và sửa chữ trong bài đều đổi dấu dù mốc của hồ sơ giữ nguyên.
#[test]
fn section_body_changes_stamp() {
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    fixture.change(
        "INSERT INTO wiki_sections (profile_id,section_code) VALUES (?1,'overview')",
        FIRST,
    );
    let before = fixture.stamp();
    let (target, revision) = fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            let context_id = tx.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0).map(ContextId::from_bytes),
            )?;
            let request = EdDocCreateReq {
                op_id: OpId::new(),
                context_id,
                volume_id: None,
                title: String::new(),
                doc_kind: DocKind::Body,
                language_tag: "vi".into(),
            };
            let doc_id = create_doc(tx, request)?.doc_id;
            tx.execute(
                "UPDATE wiki_sections SET body_doc_id = ?2 WHERE profile_id = ?1",
                params![FIRST.as_bytes(), doc_id.to_bytes()],
            )?;
            let target = DocTarget { context_id, doc_id };
            let revision = body::read(tx, target)?.revision_id;
            Ok((target, revision))
        })
        .unwrap();
    let empty = fixture.stamp();
    assert_ne!(empty, before);
    let content = json!({"type": "doc", "content": [{
        "type": "paragraph",
        "attrs": {"id": "p1"},
        "content": [{"type": "text", "text": "Ít nói"}],
    }]});
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            body::save(tx, target, OpId::new(), revision, content, &[], 5)
        })
        .unwrap();
    assert_ne!(fixture.stamp(), empty);
}

// Nghiệm thu P-G14: hồ sơ Dùng chung có từ trước giữ đúng dấu cũ; chỉ cờ «nhiều điều» bật mới đổi dấu.
#[test]
fn only_a_field_with_many_things_changes_the_stamp() {
    // Dấu của đúng dữ liệu này, tính bằng mã trước khi có cờ.
    const BEFORE_THE_FLAG: &str =
        "6fd256137bd7500f11b368992b41924759c2e58d0cdb422cd660dcc4f87820c3";
    let fixture = Fixture::new();
    fixture.refer_to(FIRST);
    fixture.change(
        "INSERT INTO wiki_attribute_defs (scope_id,attribute_code,name,value_kind,created_utc_ms)
         SELECT owner_scope_id,'health','Sức khỏe','text',1 FROM objects WHERE object_id=?1",
        FIRST,
    );
    fixture.change(
        "INSERT INTO wiki_attributes
            (attribute_id,profile_id,section_code,attribute_code,value,updated_utc_ms)
         VALUES (x'00000000000000000000000000000077',?1,'status','health',json_quote('khỏe'),1)",
        FIRST,
    );
    let before = fixture.stamp();
    assert_eq!(before.as_deref(), Some(BEFORE_THE_FLAG));
    let flag = |many: &str| {
        let set = format!(
            "UPDATE wiki_attribute_defs SET many={many} WHERE attribute_code='health'
               AND scope_id=(SELECT owner_scope_id FROM objects WHERE object_id=?1)"
        );
        fixture.change(&set, FIRST);
    };
    flag("1");
    assert_ne!(fixture.stamp(), before);
    flag("0");
    assert_eq!(fixture.stamp(), before);
}
