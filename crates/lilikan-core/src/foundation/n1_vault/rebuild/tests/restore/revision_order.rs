use rusqlite::params;

use super::{
    Fixture, Registry, RestoreVaultRequest, Uuid, Vault, package_fixture::rewrite_records,
};
use crate::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::{
            import::{
                ImportRequest, ImportResult, stage_import_package, vault_import,
                vault_import_preview,
            },
            opening::vault_open,
            package::{
                CaptureRequest, CapturedPackage, CodecRegistry, HistoryPolicy, PackageDiagnostic,
                PackageScope, RestoreCodecRegistry, capture_package,
            },
            rebuild::{RestoredVault, vault_backup_restore},
            storage::DbFile,
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, LibStoryGetReq, lib_chapter_create,
            lib_story_create, lib_story_get,
        },
        n3_editor::DocTarget,
        n4_versions::{VerListReq, prune_history, ver_list, write_fixture_revisions},
    },
};
use std::path::Path;

const R1: Uuid = Uuid::from_u128(30);
const R2: Uuid = Uuid::from_u128(20);
const R3: Uuid = Uuid::from_u128(10);
const AUTOSAVE: Uuid = Uuid::from_u128(40);
const EARLY: i64 = 7_200_000;
const LATE: i64 = 14_400_000;

pub(crate) fn capture_story(vault: &Vault, root: &Path, story: StoryId) -> CapturedPackage {
    capture_package(
        vault,
        &CaptureRequest {
            destination: root,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap()
}

pub(crate) fn restore_package_fixture(package: &Path, root: &Path) -> (RestoredVault, Vault) {
    let destination = root.join("destination");
    std::fs::create_dir(&destination).unwrap();
    let registry = Registry(root);
    let result = vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: package,
            vault_folder: &destination,
            staging_root: &root.join("staging"),
        },
        &RestoreCodecRegistry::default(),
        &registry,
    )
    .unwrap();
    let vault = registry.opened(result.vault_id);
    (result, vault)
}

pub(crate) fn write_pruned_pair(vault: &Vault, target: DocTarget) -> [Uuid; 2] {
    write_fixture_revisions(
        vault,
        target,
        &[
            (R1, "manual", LATE),
            (AUTOSAVE, "auto", EARLY),
            (R2, "manual", EARLY),
        ],
        false,
    );
    let defaults: toml::Value = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    )))
    .unwrap();
    let hours = defaults["lich_su"]["moc_ky_thuat_cua_so"]["gia_tri"]
        .as_integer()
        .unwrap();
    assert_eq!(
        prune_history(vault, LATE + (hours + 1) * 3_600_000)
            .unwrap()
            .revisions_deleted,
        1
    );
    assert!(!list(vault, target).contains(&AUTOSAVE));
    [R1, R2]
}

struct StoryFixture {
    vault: Vault,
    story: StoryId,
    target: DocTarget,
    root: Fixture,
}

impl StoryFixture {
    fn new() -> Self {
        let root = Fixture::new();
        let vault = open(&root);
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1).unwrap();
        let context_id = lib_story_get(
            &vault,
            LibStoryGetReq {
                story_id: story.story_id,
            },
        )
        .unwrap()
        .context_id;
        let chapter = lib_chapter_create(
            &vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story.story_id,
                context_id: None,
                volume_id: None,
            },
            1,
        )
        .unwrap();
        Self {
            vault,
            story: story.story_id,
            target: DocTarget {
                context_id,
                doc_id: chapter.doc_id,
            },
            root,
        }
    }

    fn pair(&self) {
        write_fixture_revisions(
            &self.vault,
            self.target,
            &[(R1, "manual", LATE), (R2, "manual", EARLY)],
            false,
        );
    }

    fn story_package(&self) -> CapturedPackage {
        capture_story(&self.vault, &self.root.0, self.story)
    }
}

fn open(root: &Fixture) -> Vault {
    let folder = root.folder("vault");
    vault_open(super::super::workspace_request(
        &root.0,
        "workspace",
        Some(&folder),
    ))
    .unwrap()
    .0
}

fn list(vault: &Vault, at: DocTarget) -> Vec<Uuid> {
    ver_list(
        vault,
        VerListReq {
            context_id: at.context_id,
            doc_id: at.doc_id,
        },
    )
    .unwrap()
    .revisions
    .into_iter()
    .map(|rev| rev.revision_id)
    .collect()
}

fn selected(vault: &Vault, at: DocTarget, ids: &[Uuid]) -> Vec<Uuid> {
    list(vault, at)
        .into_iter()
        .filter(|id| ids.contains(id))
        .collect()
}

fn import(vault: &Vault, path: &Path, job: Uuid) -> ImportResult {
    let codecs = RestoreCodecRegistry::default();
    let staged = stage_import_package(vault, path, job, &codecs).unwrap();
    vault_import(vault, staged, &codecs, &ImportRequest::default()).unwrap()
}

// Nghiệm thu P-A38 ca 1: Toàn Thư viện qua sao lưu và phục hồi khi thứ tự UTC và UUID đều ngược.
#[test]
fn p_a38_restores_full_library_in_write_order() {
    let source = StoryFixture::new();
    source.pair();
    let expected = [R1, R2];
    assert_eq!(selected(&source.vault, source.target, &expected), expected);
    let generation = super::super::publish_library(&source.vault, &source.root.folder("backup"));
    let root = Fixture::new();
    let (_, restored) = restore_package_fixture(&generation.package_directory(), &root.0);
    assert_eq!(selected(&restored, source.target, &expected), expected);
}

// Nghiệm thu P-A38 ca 2: nhập Truyện vào kho khác qua vùng tạm và giao dịch nhập.
#[test]
fn p_a38_imports_story_in_write_order() {
    let source = StoryFixture::new();
    source.pair();
    let package = source.story_package();
    let root = Fixture::new();
    let target = open(&root);
    import(&target, &package.directory, Uuid::new_v4());
    assert_eq!(selected(&target, source.target, &[R1, R2]), [R1, R2]);
}

// Nghiệm thu P-A38 ca 3: cùng UTC, thứ tự UUID đảo cả ba revision.
#[test]
fn p_a38_restores_equal_utc_in_write_order() {
    let source = StoryFixture::new();
    write_fixture_revisions(
        &source.vault,
        source.target,
        &[
            (R1, "manual", LATE),
            (R2, "manual", LATE),
            (R3, "manual", LATE),
        ],
        false,
    );
    let package = source.story_package();
    let root = Fixture::new();
    let (_, restored) = restore_package_fixture(&package.directory, &root.0);
    let expected = [R1, R2, R3];
    assert_eq!(selected(&restored, source.target, &expected), expected);
}

// Nghiệm thu P-A38 ca 4: vẫn đọc đúng khi cha kỹ thuật của r2 đã bị dọn.
#[test]
fn p_a38_restores_in_write_order_after_pruning_parent() {
    let source = StoryFixture::new();
    let expected = write_pruned_pair(&source.vault, source.target);
    let package = source.story_package();
    let root = Fixture::new();
    let (_, restored) = restore_package_fixture(&package.directory, &root.0);
    assert_eq!(selected(&restored, source.target, &expected), expected);
    assert!(!list(&restored, source.target).contains(&AUTOSAVE));
}

// Nghiệm thu P-A38 ca 5: hồi quy xanh trên mã cũ, VACUUM INTO sau khi dọn revision giữa hai lần ghi.
#[test]
fn p_a38_keeps_write_order_after_vacuum_into() {
    let source = StoryFixture::new();
    let expected = write_pruned_pair(&source.vault, source.target);
    let copy = source.root.folder("vacuum");
    rusqlite::Connection::open(source.vault.directory().join("workspace.sqlite3"))
        .unwrap()
        .execute(
            "VACUUM INTO ?1",
            [copy.join("workspace.sqlite3").to_str().unwrap()],
        )
        .unwrap();
    // VACUUM INTO mở bản sao ở chế độ DELETE. Đặt WAL trước khi mở qua N1 (MHT-02).
    rusqlite::Connection::open(copy.join("workspace.sqlite3"))
        .unwrap()
        .pragma_update(None, "journal_mode", "WAL")
        .unwrap();
    let copied = Vault::open(copy).unwrap();
    assert_eq!(
        list(&copied, source.target),
        list(&source.vault, source.target)
    );
    assert_eq!(selected(&copied, source.target, &expected), expected);
}

// Nghiệm thu P-A38 ca 8: gói v2 cũ, cha trước con dù UUID và UTC đều ngược.
#[test]
fn p_a38_uses_parent_order_for_legacy_packages() {
    let source = StoryFixture::new();
    source.pair();
    let package = source.story_package();
    rewrite_records(&package.directory, |record| {
        if record["kind"] == "doc_revision" {
            record.as_object_mut().unwrap().remove("write_seq");
        }
    });
    let root = Fixture::new();
    let (result, restored) = restore_package_fixture(&package.directory, &root.0);
    assert_eq!(selected(&restored, source.target, &[R1, R2]), [R1, R2]);
    assert_eq!(
        result.diagnostic,
        Some(PackageDiagnostic::LegacyRevisionOrder)
    );
    let destination = Fixture::new();
    let imported = open(&destination);
    let result = import(&imported, &package.directory, Uuid::new_v4());
    assert_eq!(selected(&imported, source.target, &[R1, R2]), [R1, R2]);
    assert_eq!(
        result.diagnostic,
        Some(PackageDiagnostic::LegacyRevisionOrder)
    );
}

// Nghiệm thu P-A38 ca 10: Doc đích có lịch sử riêng, nhóm mới nối tiếp, nhập lại dùng đúng ID.
#[test]
fn p_a38_appends_and_reuses_revisions_when_sequences_differ() {
    let source = StoryFixture::new();
    let seed = source.story_package();
    let root = Fixture::new();
    let target = open(&root);
    import(&target, &seed.directory, Uuid::new_v4());
    let local = Uuid::from_u128(50);
    write_fixture_revisions(&target, source.target, &[(local, "manual", EARLY)], true);
    write_fixture_revisions(
        &source.vault,
        source.target,
        &[(R1, "manual", LATE), (R2, "manual", EARLY)],
        true,
    );
    let package = source.story_package();
    let job = Uuid::new_v4();
    let before = sequences(&target, &[local]);
    import(&target, &package.directory, job);
    let expected = [local, R1, R2];
    assert_eq!(selected(&target, source.target, &expected), expected);
    let assigned = sequences(&target, &expected);
    assert_eq!(assigned[0], before[0]);
    assert!(assigned.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(
        assigned[1..]
            .iter()
            .zip(sequences(&source.vault, &[R1, R2]))
            .all(|(target, source)| *target != source)
    );
    import(&target, &package.directory, job);
    assert_eq!(sequences(&target, &expected), assigned);
    let preview = vault_import_preview(
        &target,
        &package.directory,
        &CodecRegistry::default(),
        &RestoreCodecRegistry::default(),
    )
    .unwrap();
    let matches: Vec<_> = preview
        .matches
        .iter()
        .filter(|item| item.kind == "doc_revision")
        .collect();
    assert_eq!(matches.len(), 3);
    for id in [R1, R2] {
        assert!(
            matches
                .iter()
                .any(|item| item.id == id && item.can_reuse && item.conflict.is_none())
        );
    }
    assert!(
        matches
            .iter()
            .all(|item| item.can_reuse && item.conflict.is_none())
    );
    let repeated = Uuid::new_v4();
    import(&target, &package.directory, repeated);
    target.read(DbFile::Workspace, |db| {
        let mut stmt = db.prepare("SELECT result FROM op_item_results WHERE job_id = ?1 AND target_kind = 'doc_revision'")?;
        let results = stmt.query_map(params![repeated.as_bytes()], |row| row.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        assert_eq!(results, ["reuse", "reuse", "reuse"]);
        Ok(())
    }).unwrap();
    assert_eq!(selected(&target, source.target, &expected), expected);
    assert_eq!(sequences(&target, &expected), assigned);
}

fn sequences(vault: &Vault, ids: &[Uuid]) -> Vec<i64> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut query =
                db.prepare("SELECT write_seq FROM doc_revisions WHERE revision_id = ?1")?;
            Ok(ids
                .iter()
                .map(|id| query.query_row([id.as_bytes()], |row| row.get(0)))
                .collect::<rusqlite::Result<_>>()?)
        })
        .unwrap()
}
