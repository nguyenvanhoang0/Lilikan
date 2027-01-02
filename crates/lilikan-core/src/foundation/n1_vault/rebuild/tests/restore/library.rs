use std::{
    collections::BTreeSet,
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{RestoreFixture, RestoreVaultRequest, fixture_codecs, vault_backup_restore};
use crate::{
    common::id::{LibraryId, OpId},
    foundation::{
        n1_vault::{
            opening::vault_open,
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package,
            },
            rebuild::tests::{add_draft, cursor, index_generation, workspace_request},
            storage::{DbFile, Vault},
        },
        n2_library::{LibStoryCreateReq, create_story_fixture},
        n5_search::{SearchIndex, SearchProjectors, search_status, update_search_index},
    },
};

pub(super) fn capture(vault: &Vault, destination: &Path) -> PathBuf {
    capture_package(
        vault,
        &CaptureRequest {
            destination,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap()
    .directory
}

// Nghiệm thu P-A17, ca kề. Kho có ID từ kê khai phải giữ ID, và không
// được đăng ký lần hai dưới đường dẫn khác.
#[test]
fn restores_a_library_with_the_manifest_id_and_rejects_another_destination_for_it() {
    let mut fixture = RestoreFixture::new("goi-truyen");
    let folder = fixture.root.folder("original");
    let snapshots = fixture.root.folder("snapshots");
    let (source, opened) = vault_open(workspace_request(
        &fixture.root.0,
        "original-workspace",
        Some(&folder),
    ))
    .unwrap();
    let (doc, revision) = add_draft(&source);
    fixture.source = capture(&source, &snapshots);
    drop(source);

    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(Some(result.vault_id), opened.vault_id);
    let restored = fixture.registry().opened(result.vault_id);
    let reopened_revision = restored
        .read(DbFile::Workspace, |db| {
            Ok(Uuid::from_bytes(db.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
                [doc.as_bytes()],
                |row| row.get(0),
            )?))
        })
        .unwrap();
    assert_eq!(reopened_revision, revision);
    let before = fs::read_dir(&fixture.staging)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect::<BTreeSet<_>>();
    let other = fixture.root.folder("different-destination");
    let changed = RestoreVaultRequest {
        job_id: Uuid::new_v4(),
        vault_folder: &other,
        ..fixture.request()
    };
    let error = vault_backup_restore(&changed, &fixture_codecs(), &fixture.registry()).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(fixture.registry().registered(), 1);
    assert_eq!(
        fs::read_dir(&fixture.staging)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<BTreeSet<_>>(),
        before
    );
}

// Nghiệm thu P-A17, ca 14. Hai Truyện và nháp có hai đầu tham chiếu vẫn
// dùng ID cũ và giữ bộ mặc định Thư viện đã nhận.
#[test]
fn restores_two_stories_and_their_shared_draft() {
    let mut fixture = RestoreFixture::new("goi-truyen");
    let folder = fixture.root.folder("original");
    let snapshots = fixture.root.folder("snapshots");
    let (source, opened) = vault_open(workspace_request(
        &fixture.root.0,
        "original-workspace",
        Some(&folder),
    ))
    .unwrap();
    let library = source
        .read(DbFile::Workspace, |db| {
            Ok(LibraryId::from_bytes(db.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
                [],
                |row| row.get(0),
            )?))
        })
        .unwrap();
    let stories: BTreeSet<_> =
        [(10, "en"), (20, "vi")]
            .into_iter()
            .map(|(now, language)| {
                source
                    .write(DbFile::Workspace, |tx| {
                        tx.execute(
                    "INSERT INTO scope_settings VALUES (?1, 'library', 'lang.default', ?2, ?3)
                     ON CONFLICT(target_id, setting_key) DO UPDATE
                     SET value = excluded.value, updated_utc_ms = excluded.updated_utc_ms",
                    params![library.to_bytes(), serde_json::json!(language).to_string(), now],
                )?;
                        Ok(())
                    })
                    .unwrap();
                create_story_fixture(&source, LibStoryCreateReq { op_id: OpId::new() }, now)
                    .unwrap()
                    .story_id
                    .0
            })
            .collect();
    let (draft, _) = add_draft(&source);
    source
        .write(DbFile::Workspace, |tx| {
            for story in &stories {
                tx.execute(
                    "INSERT INTO scope_shared_refs VALUES (?1, ?2, 'doc', 1)",
                    params![story.as_bytes(), draft.as_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
    fixture.source = capture(&source, &snapshots);
    let defaults = source.read(DbFile::Workspace, received_defaults).unwrap();
    // Mỗi Truyện: 10 thiết lập (hai khóa của P-G69), 13 quy tắc, 6 tính năng của bộ mặc định (P-C24, P-F62) và tên bộ.
    assert_eq!(defaults.len(), 60);
    let language_values: BTreeSet<_> = defaults
        .iter()
        .filter(|row| row.key == "lang.default")
        .map(|row| row.value.as_str())
        .collect();
    assert_eq!(language_values, BTreeSet::from(["\"en\"", "\"vi\""]));
    drop(source);

    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(Some(result.vault_id), opened.vault_id);
    let restored = fixture.registry().opened(result.vault_id);
    restored
        .read(DbFile::Workspace, |db| {
            let mut select = db.prepare(
                "SELECT r.using_scope_id FROM scope_shared_refs r
            JOIN stories s ON s.story_id = r.using_scope_id JOIN docs d ON d.doc_id = r.object_id
            WHERE d.doc_id = ?1 AND r.object_kind = 'doc'",
            )?;
            let rows =
                select.query_map([draft.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?;
            assert_eq!(rows.collect::<Result<BTreeSet<_>, _>>()?, stories);
            assert_eq!(received_defaults(db)?, defaults);
            let changes: i64 = db.query_row(
                "SELECT count(*) FROM core_events WHERE event_kind = 'scope.level_changed'",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(changes, 0);
            Ok(())
        })
        .unwrap();
}

#[derive(Debug, PartialEq, Eq)]
struct ReceivedDefault {
    story: Uuid,
    key: String,
    value: String,
    version: i64,
    received_at: i64,
}

fn received_defaults(
    db: &Connection,
) -> Result<Vec<ReceivedDefault>, crate::common::error::AppError> {
    let mut statement = db.prepare(
        "SELECT story_id, setting_key, value, defaults_version, received_utc_ms
         FROM story_received_defaults ORDER BY story_id, setting_key",
    )?;
    let defaults = statement
        .query_map([], |row| {
            Ok(ReceivedDefault {
                story: Uuid::from_bytes(row.get(0)?),
                key: row.get(1)?,
                value: row.get(2)?,
                version: row.get(3)?,
                received_at: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(defaults)
}

// Nghiệm thu P-A17, ca kề cấu hình. Gói đọc được và có checksum đúng;
// chỉ FK hoặc kiểu N6 bị làm sai. Không công bố dù đã nạp phần cấu trúc.
#[test]
fn rejects_invalid_configuration_without_registering_a_vault() {
    use super::package_fixture::rewrite_records;
    use serde_json::json;

    for (field, replacement, expected_detail) in [
        (
            "target_id",
            json!(Uuid::new_v4()),
            "Invalid foreign key after restore in scope_settings",
        ),
        (
            "updated_utc_ms",
            json!("not-a-time"),
            "Invalid value for scope_settings.updated_utc_ms",
        ),
    ] {
        let mut fixture = RestoreFixture::new("goi-truyen");
        let folder = fixture.root.folder("original");
        let snapshots = fixture.root.folder("snapshots");
        let (source, _) = vault_open(workspace_request(
            &fixture.root.0,
            "original-workspace",
            Some(&folder),
        ))
        .unwrap();
        let library = crate::foundation::n1_vault::rebuild::tests::library_scope(&source);
        source.write(DbFile::Workspace, |tx| {
            tx.execute("INSERT INTO scope_settings VALUES (?1, 'library', 'lang.default', '\"vi\"', 1)",
                params![library.as_bytes()])?;
            Ok(())
        }).unwrap();
        fixture.source = capture(&source, &snapshots);
        let mut changed = 0;
        rewrite_records(&fixture.source, |row| {
            if row["kind"] == "scope_setting" {
                row[field] = replacement.clone();
                changed += 1;
            }
        });
        assert_eq!(changed, 1);
        let error =
            vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry())
                .unwrap_err();
        assert_eq!(error.code, "io.unreadable");
        assert_eq!(error.detail.as_deref(), Some(expected_detail));
        assert_eq!(fixture.registry().registered(), 0);
        assert!(!fixture.stage().exists());
    }
}

// Nghiệm thu P-G16 Phần 2 ca 6: kho phục hồi giữ ID của kho cũ nên ID không phân biệt được hai chỉ mục.
// Chỉ mục phải mới tinh, kể cả khi lượt dựng dở trước để lại tệp của kho cũ trong vùng tạm.
#[test]
fn a_restored_library_never_starts_from_the_old_index() {
    let mut fixture = RestoreFixture::new("goi-truyen");
    let folder = fixture.root.folder("original");
    let snapshots = fixture.root.folder("snapshots");
    let (source, opened) = vault_open(workspace_request(
        &fixture.root.0,
        "original-workspace",
        Some(&folder),
    ))
    .unwrap();
    add_draft(&source);
    let limit = NonZeroU32::new(100).unwrap();
    let index = SearchIndex::bind(&source, SearchProjectors::default()).unwrap();
    update_search_index(&index, limit, 1).unwrap();
    assert_eq!(index_generation(&source), 1);
    fixture.source = capture(&source, &snapshots);
    drop((index, source));
    fs::create_dir_all(fixture.stage()).unwrap();
    fs::copy(
        fixture.root.0.join("original-workspace/index.sqlite3"),
        fixture.stage().join("index.sqlite3"),
    )
    .unwrap();

    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_eq!(Some(result.vault_id), opened.vault_id);
    let restored = fixture.registry().opened(result.vault_id);
    let status = search_status(&restored).unwrap();
    assert_eq!((status.updating, status.generation), (true, None));

    let index = SearchIndex::bind(&restored, SearchProjectors::default()).unwrap();
    update_search_index(&index, limit, 1).unwrap();
    let mark: i64 = restored
        .read(DbFile::Index, |db| {
            Ok(db.query_row("SELECT indexed_seq FROM search_meta", [], |row| row.get(0))?)
        })
        .unwrap();
    assert_eq!(cursor(&restored), ("running".to_owned(), mark));
    assert!(!search_status(&restored).unwrap().updating);
}
