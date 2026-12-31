//! Bảng ca P-E90 ở lõi: nhận ra kho theo gói trong thư mục, và nối xong dùng được ngay.

use super::*;
use crate::{common::error::AppError, foundation::n1_vault::opening::VaultFolderState};

fn publish(vault: &Vault, destination: &Path, scope: PackageScope) -> BackupGeneration {
    Backup::new(vault, &crate::common::clock::TestClock::new(1))
        .run(
            Uuid::new_v4(),
            &BackupRequest {
                destination,
                scope,
                policy: BackupPolicy::Manual,
                policy_version: 1,
                config_version: 1,
                tz_offset_min: 0,
                shared_dependencies: None,
                journal_last_write: None,
            },
            &CodecRegistry::default(),
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap()
}

fn open(fixture: &Fixture, workspace: &str, folder: Option<&Path>) -> (Vault, Uuid) {
    let (vault, opened) = vault_open(workspace_request(&fixture.0, workspace, folder)).unwrap();
    (vault, opened.vault_id.unwrap())
}

fn folder_state(vault: &Vault) -> (Option<String>, Option<VaultFolderState>) {
    let status = vault_status(vault, VaultStatusReq::default()).unwrap();
    assert_eq!(
        status.folder_exists,
        status.folder_state == Some(VaultFolderState::Ok)
    );
    (status.vault_folder, status.folder_state)
}

fn at(folder: &Path, state: VaultFolderState) -> (Option<String>, Option<VaultFolderState>) {
    (folder.to_str().map(str::to_owned), Some(state))
}

fn relink(vault: &Vault, folder: &Path) -> Result<Uuid, AppError> {
    vault_folder_relink(vault, folder, &CodecRegistry::default())
}

fn reasons(error: &AppError) -> Vec<&str> {
    error
        .fields
        .iter()
        .flatten()
        .map(|field| field.reason_key.as_str())
        .collect()
}

// Nghiệm thu P-E90, ca 2: thư mục dời đi khi kho đang mở, nối xong thì cùng phiên thấy ngay thư mục mới.
#[test]
fn relinking_takes_effect_in_the_same_session() {
    let fixture = Fixture::new();
    let old = fixture.folder("old");
    let new = fixture.0.join("new");
    let (vault, id) = open(&fixture, "workspace", Some(&old));
    publish_library(&vault, &old);
    fs::rename(&old, &new).unwrap();
    assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Missing));

    assert_eq!(relink(&vault, &new).unwrap(), id);
    assert_eq!(folder_state(&vault), at(&new, VaultFolderState::Ok));

    // Lần dời kế tiếp trong cùng phiên cũng vậy.
    let again = fixture.0.join("again");
    fs::rename(&new, &again).unwrap();
    assert_eq!(folder_state(&vault), at(&new, VaultFolderState::Missing));
    relink(&vault, &again).unwrap();
    assert_eq!(folder_state(&vault), at(&again, VaultFolderState::Ok));
}

// Nghiệm thu P-E90, ca 3: chỉ có gói của một mục, không có gói Toàn Thư viện, vẫn là bộ tệp của kho.
#[test]
fn a_package_of_one_item_identifies_the_vault() {
    let fixture = Fixture::new();
    let old = fixture.folder("old");
    let new = fixture.folder("new");
    let (vault, id) = open(&fixture, "workspace", Some(&old));
    let (doc, _) = add_draft(&vault);
    let first = publish(&vault, &new, PackageScope::LibraryItem(doc));
    fs::remove_dir(&old).unwrap();

    // Gói không còn đọc được thì không đủ để nhận, và lý do là gói hỏng chứ không phải chưa có gói.
    let manifest = first.package_directory().join("manifest.json");
    let bytes = fs::read(&manifest).unwrap();
    fs::write(&manifest, b"{}").unwrap();
    let error = relink(&vault, &new).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(reasons(&error).is_empty(), "{error:?}");
    assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Missing));

    fs::write(&manifest, bytes).unwrap();
    assert_eq!(relink(&vault, &new).unwrap(), id);
    assert_eq!(folder_state(&vault), at(&new, VaultFolderState::Ok));
}

// Nghiệm thu P-E90, ca 4: từ chối đúng lý do và không ghi gì.
#[test]
fn a_folder_without_a_backup_of_this_vault_is_refused_with_its_reason() {
    let fixture = Fixture::new();
    let old = fixture.folder("old");
    let (vault, id) = open(&fixture, "workspace", Some(&old));
    let (foreign, _) = open(&fixture, "foreign", Some(&fixture.folder("foreign-folder")));
    let (doc, _) = add_draft(&foreign);
    let other = fixture.folder("other");
    publish(&foreign, &other, PackageScope::LibraryItem(doc));
    let empty = fixture.folder("empty");
    let named = fixture.folder("named");
    let own = named.join("backup").join(id.to_string());
    fs::create_dir_all(own.join("library").join(library_scope(&vault).to_string())).unwrap();
    fs::remove_dir(&old).unwrap();

    for (folder, code, reason) in [
        (&empty, "io.unreadable", vec!["no_backup"]),
        (&named, "io.unreadable", vec!["no_backup"]),
        (&other, "vault.id_mismatch", vec![]),
    ] {
        let error = relink(&vault, folder).unwrap_err();
        assert_eq!(error.code, code);
        assert_eq!(reasons(&error), reason);
        assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Missing));
    }
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);
}

// Nghiệm thu P-E90, ca 9: đúng đường dẫn cũ nhưng chỉ có gói của kho khác thì là mất thư mục, và nối sang
// chỗ mới không bị chặn vì «thư mục cũ còn».
#[test]
fn a_folder_holding_only_another_vault_counts_as_missing() {
    let fixture = Fixture::new();
    let old = fixture.folder("vault");
    let moved = fixture.0.join("moved");
    let (vault, _) = open(&fixture, "workspace", Some(&old));
    publish_library(&vault, &old);
    let (foreign, _) = open(&fixture, "foreign", Some(&fixture.folder("foreign-folder")));
    fs::rename(&old, &moved).unwrap();
    fs::create_dir(&old).unwrap();
    // Thư mục trống trùng tên thì không phân biệt được (ngoài miền).
    assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Ok));
    publish_library(&foreign, &old);
    assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Missing));
    drop(vault);

    let (vault, _) = open(&fixture, "workspace", None);
    assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Missing));
    relink(&vault, &moved).unwrap();
    assert_eq!(folder_state(&vault), at(&moved, VaultFolderState::Ok));

    // Hai kho cùng sao lưu vào một chỗ: còn gói của kho này thì thư mục vẫn là của nó.
    publish_library(&foreign, &moved);
    assert_eq!(folder_state(&vault), at(&moved, VaultFolderState::Ok));
}

// Nghiệm thu P-E90, ca 9 (hồi quy): kho mới tạo cạnh bản sao lưu của kho khác, chưa sao lưu lần nào, vẫn còn thư mục.
#[test]
fn a_new_vault_beside_another_backup_keeps_its_folder() {
    let fixture = Fixture::new();
    let shared = fixture.folder("shared");
    let (foreign, _) = open(&fixture, "foreign", Some(&fixture.folder("foreign-folder")));
    publish_library(&foreign, &shared);
    let (vault, _) = open(&fixture, "workspace", Some(&shared));
    assert_eq!(folder_state(&vault), at(&shared, VaultFolderState::Ok));
    publish_library(&vault, &shared);
    assert_eq!(folder_state(&vault), at(&shared, VaultFolderState::Ok));
}

// Nghiệm thu P-E90, bất biến 1 (hồi quy): thư mục cũ còn thì không đổi đích.
#[test]
fn the_folder_is_kept_while_it_is_still_there() {
    let fixture = Fixture::new();
    let old = fixture.folder("old");
    let new = fixture.folder("new");
    let (vault, _) = open(&fixture, "workspace", Some(&old));
    publish_library(&vault, &new);
    assert_eq!(relink(&vault, &new).unwrap_err().code, "conflict.state");
    assert_eq!(folder_state(&vault), at(&old, VaultFolderState::Ok));
}
