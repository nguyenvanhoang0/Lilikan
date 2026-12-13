use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use uuid::Uuid;

use super::{RestoreFixture, RestoreVaultRequest, fixture_codecs, vault_backup_restore};
use crate::foundation::n1_vault::{
    opening::vault_open,
    package::{CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, capture_package},
    rebuild::tests::{add_draft, workspace_request},
    storage::{DbFile, Vault},
};

fn capture(vault: &Vault, destination: &Path) -> PathBuf {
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
