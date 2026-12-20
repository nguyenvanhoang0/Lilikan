use std::{env, fs, path::Path, process::Command};

use super::{DbFile, TempDir, Vault};
use crate::{
    common::id::OpId,
    foundation::n1_vault::opening::{
        VaultFolderState, VaultOpenReq, VaultStatusReq, vault_open, vault_status,
    },
};

fn request(workspace: &Path, folder: Option<&Path>) -> VaultOpenReq {
    VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: workspace.to_str().unwrap().into(),
        vault_folder: folder.map(|path| path.to_str().unwrap().into()),
    }
}

fn child_test(name: &str) -> Command {
    let (_, module) = module_path!().split_once("::").unwrap();
    let mut child = Command::new(env::current_exe().unwrap());
    child.args(["--exact", &format!("{module}::{name}")]);
    child
}

// Nghiệm thu P-A09: mở lần đầu tạo bản làm việc; mở lại giữ ID, đường dẫn và sổ migration.
#[test]
fn initializes_and_reopens_without_reapplying_migrations() {
    let workspace = TempDir::new();
    let folder = TempDir::new();
    let (vault, first) = vault_open(request(&workspace.0, Some(&folder.0))).unwrap();
    assert!(first.vault_id.is_some());
    assert!(first.status.folder_exists);
    assert_eq!(first.status.folder_state, Some(VaultFolderState::Ok));
    assert!(fs::read_dir(&folder.0).unwrap().next().is_none());
    for database in [DbFile::Workspace, DbFile::Journal, DbFile::Index] {
        assert!(workspace.0.join(database.name()).is_file());
        vault
            .write(database, |tx| {
                let count: i64 =
                    tx.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                        row.get(0)
                    })?;
                assert!(count > 0);
                tx.execute("UPDATE schema_migrations SET applied_utc_ms = 0", [])?;
                Ok(())
            })
            .unwrap();
    }
    drop(vault);

    let (vault, reopened) = vault_open(request(&workspace.0, None)).unwrap();
    assert_eq!(reopened, first);
    for database in [DbFile::Workspace, DbFile::Journal, DbFile::Index] {
        vault
            .read(database, |conn| {
                let reapplied: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM schema_migrations WHERE applied_utc_ms <> 0",
                    [],
                    |row| row.get(0),
                )?;
                assert_eq!(reapplied, 0);
                Ok(())
            })
            .unwrap();
    }
}

// Nghiệm thu P-A09: tiến trình thứ hai nhận vault.locked cho cùng bản làm việc.
#[test]
fn another_process_cannot_open_until_the_owner_closes() {
    const WORKSPACE: &str = "LILIKAN_TEST_PROCESS_LOCK_DIRECTORY";
    const EXPECT_LOCKED: &str = "LILIKAN_TEST_PROCESS_LOCK_EXPECT_LOCKED";
    if let Some(workspace) = env::var_os(WORKSPACE) {
        let opened = Vault::open(workspace);
        if env::var_os(EXPECT_LOCKED).is_some() {
            if let Ok(vault) = &opened {
                vault
                    .write(DbFile::Workspace, super::insert_test_row)
                    .unwrap();
            }
            assert_eq!(opened.err().unwrap().code, "vault.locked");
        } else {
            assert!(opened.is_ok());
        }
        return;
    }

    let workspace = TempDir::new();
    let vault = Vault::open(&workspace.0).unwrap();
    super::create_test_write_table(&vault);
    let same_process = Vault::open(workspace.0.join(".")).unwrap();
    let mut child = child_test("another_process_cannot_open_until_the_owner_closes");
    child
        .env(WORKSPACE, workspace.0.join("."))
        .env(EXPECT_LOCKED, "1");
    for handle in [vault, same_process] {
        let before = fs::read(workspace.0.join(DbFile::Workspace.name())).unwrap();
        let blocked = child.output().unwrap();
        assert!(
            blocked.status.success(),
            "{}",
            String::from_utf8_lossy(&blocked.stdout)
        );
        assert_eq!(super::test_row_count(&handle), 0);
        assert_eq!(
            fs::read(workspace.0.join(DbFile::Workspace.name())).unwrap(),
            before
        );
        drop(handle);
    }
    let available = child.env_remove(EXPECT_LOCKED).output().unwrap();
    assert!(
        available.status.success(),
        "{}",
        String::from_utf8_lossy(&available.stdout)
    );
}

// Nghiệm thu P-A09: đích bộ tệp mất sau đổi tên và bản làm việc vẫn mở được.
#[test]
fn reports_renamed_folder_without_disabling_workspace() {
    let workspace = TempDir::new();
    let parent = TempDir::new();
    let folder = parent.0.join("vault");
    fs::create_dir(&folder).unwrap();
    let (vault, first) = vault_open(request(&workspace.0, Some(&folder))).unwrap();
    fs::rename(&folder, parent.0.join("moved")).unwrap();

    let missing = vault_status(&vault, VaultStatusReq::default()).unwrap();
    assert!(!missing.folder_exists);
    assert_eq!(missing.vault_folder, first.status.vault_folder);
    assert_eq!(missing.folder_state, Some(VaultFolderState::Missing));
    assert_eq!(
        missing.folder_error.as_ref().unwrap().code,
        "vault.not_found"
    );
    assert!(!missing.read_only);
    drop(vault);

    let (vault, reopened) = vault_open(request(&workspace.0, None)).unwrap();
    assert_eq!(reopened.status, missing);
    vault.write(DbFile::Workspace, |_tx| Ok(())).unwrap();
    assert!(!folder.exists());
}

#[test]
fn unknown_capabilities_distinguish_optional_read_only_and_required_to_open() {
    let workspace = TempDir::new();
    let folder = TempDir::new();
    let (vault, _) = vault_open(request(&workspace.0, Some(&folder.0))).unwrap();
    let add_capability = |vault: &Vault, need_to_open, need_to_write| {
        vault.write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities VALUES ('future.testing', 'future', 1, ?1, ?2, 'future', 1)
                 ON CONFLICT(capability_key) DO UPDATE SET
                 need_to_open = excluded.need_to_open, need_to_write = excluded.need_to_write",
                rusqlite::params![need_to_open, need_to_write],
            )?;
            Ok(())
        }).unwrap();
    };
    add_capability(&vault, false, false);
    drop(vault);

    let (vault, optional) = vault_open(request(&workspace.0, None)).unwrap();
    assert_eq!(optional.unknown_capabilities, ["future.testing"]);
    assert!(!optional.status.read_only);
    add_capability(&vault, false, true);
    drop(vault);

    let (vault, read_only) = vault_open(request(&workspace.0, None)).unwrap();
    assert_eq!(read_only.unknown_capabilities, ["future.testing"]);
    assert!(read_only.status.read_only);
    assert_eq!(
        vault
            .write::<()>(DbFile::Workspace, |_| panic!(
                "Ran a write in a read-only vault"
            ))
            .unwrap_err()
            .code,
        "vault.read_only"
    );
    drop(vault);

    let conn = rusqlite::Connection::open(workspace.0.join(DbFile::Workspace.name())).unwrap();
    conn.execute("UPDATE vault_capabilities SET need_to_open = 1", [])
        .unwrap();
    drop(conn);
    assert_eq!(
        vault_open(request(&workspace.0, None)).err().unwrap().code,
        "vault.format_newer"
    );
}

#[test]
fn clears_only_interrupted_asset_staging_when_opening() {
    let workspace = TempDir::new();
    let assets = workspace.0.join("assets");
    fs::create_dir(&assets).unwrap();
    let staged = assets.join(format!(".{}.tmp", uuid::Uuid::new_v4()));
    let other = assets.join("notes.tmp");
    let published = assets.join("00").join("00-real-asset");
    fs::create_dir(published.parent().unwrap()).unwrap();
    for path in [&staged, &other, &published] {
        fs::write(path, b"asset bytes").unwrap();
    }
    let _vault = Vault::open(&workspace.0).unwrap();
    assert!(!staged.exists());
    assert!(other.exists());
    assert!(published.exists());
}

#[cfg(unix)]
#[test]
fn reports_retargeted_folder_link_while_workspace_is_open() {
    let workspace = TempDir::new();
    let first = TempDir::new();
    let second = TempDir::new();
    let parent = TempDir::new();
    let link = parent.0.join("vault");
    std::os::unix::fs::symlink(&first.0, &link).unwrap();
    let (vault, opened) = vault_open(request(&workspace.0, Some(&link))).unwrap();
    assert_eq!(opened.status.folder_state, Some(VaultFolderState::Ok));
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&second.0, &link).unwrap();

    let status = vault_status(&vault, VaultStatusReq::default()).unwrap();
    assert_eq!(status.folder_state, Some(VaultFolderState::Missing));
    assert_eq!(status.folder_error.unwrap().code, "vault.not_found");
}
