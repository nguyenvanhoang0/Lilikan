use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use std::{env, fs};

use super::{AppError, DbFile, TempDir, Vault};
use sha2::{Digest, Sha256};

use crate::foundation::n1_vault::assets::{AssetInput, AssetObject, StagedAsset};

const GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff\x21\xf9\x04\x01\x00\x00\x00\x00\x2c\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02\x44\x01\x00\x3b";

fn gif_input() -> AssetInput<'static> {
    AssetInput {
        byte_size: GIF.len() as u64,
        mime_type: "image/gif",
        sha256: None,
    }
}

fn validate_gif(reader: &mut dyn Read, mime_type: &str) -> Result<(), AppError> {
    let mut header = [0; b"GIF89a".len()];
    reader.read_exact(&mut header)?;
    if mime_type != "image/gif" || &header != b"GIF89a" {
        return Err(AppError::new("io.unreadable").with_detail("Invalid GIF type"));
    }
    Ok(())
}

fn stage_gif(vault: &Vault) -> StagedAsset {
    vault.stage_asset(GIF, gif_input(), validate_gif).unwrap()
}

fn store_gif(vault: &Vault) -> AssetObject {
    let staged = stage_gif(vault);
    vault
        .write(DbFile::Workspace, |tx| vault.publish_asset(tx, staged))
        .unwrap()
}

fn asset_count(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row("SELECT count(*) FROM asset_objects", [], |row| row.get(0))?)
        })
        .unwrap()
}

fn gif_path(directory: &Path) -> PathBuf {
    let sha256 = format!("{:x}", Sha256::digest(GIF));
    directory.join("assets").join(&sha256[..2]).join(sha256)
}

// Nghiệm thu P-A06: hai lần nhập cùng ảnh dùng một byte theo hash.
#[test]
fn repeated_import_reuses_one_file_and_row() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let first = store_gif(&vault);
    assert_eq!(first, store_gif(&vault));
    assert_eq!(asset_count(&vault), 1);
    let path = gif_path(&directory.0);
    assert_eq!(fs::read_dir(directory.0.join("assets")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    assert_eq!(fs::read(path).unwrap(), GIF);
    let (object, mut file) = vault.read_asset(&first.sha256).unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).unwrap();
    assert_eq!(object, first);
    assert_eq!(bytes, GIF);
}

#[test]
fn reading_missing_or_changed_bytes_reports_unreadable() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let object = store_gif(&vault);
    let path = gif_path(&directory.0);

    let mut changed = GIF.to_vec();
    changed[0] = 0;
    fs::write(&path, &changed).unwrap();
    assert_eq!(
        vault.read_asset(&object.sha256).unwrap_err().code,
        "io.unreadable"
    );
    fs::remove_file(path).unwrap();
    assert_eq!(
        vault.read_asset(&object.sha256).unwrap_err().code,
        "io.unreadable"
    );
    assert_eq!(asset_count(&vault), 1);
}

#[test]
fn rejects_unverified_input_before_publishing() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    for input in [
        AssetInput {
            byte_size: 1,
            ..gif_input()
        },
        AssetInput {
            byte_size: GIF.len() as u64 + 1,
            ..gif_input()
        },
        AssetInput {
            sha256: Some("wrong"),
            ..gif_input()
        },
        AssetInput {
            mime_type: "image/png",
            ..gif_input()
        },
    ] {
        let result = vault.stage_asset(GIF, input, validate_gif);
        assert!(matches!(result, Err(error) if error.code == "io.unreadable"));
    }
    assert_eq!(fs::read_dir(directory.0.join("assets")).unwrap().count(), 0);
    assert_eq!(asset_count(&vault), 0);
}

// Nghiệm thu P-A06: ngắt trước công bố không để tệp byte dở, ngắt sau công bố dùng lại byte đủ.
#[test]
fn recovers_after_interrupting_asset_write_or_publication() {
    const CHILD_DIRECTORY: &str = "LILIKAN_TEST_ASSET_DIRECTORY";
    const EXIT_AFTER_PUBLISH: &str = "LILIKAN_TEST_EXIT_AFTER_ASSET_PUBLISH";
    const INTERRUPTED_WRITE: i32 = 75;
    const INTERRUPTED_PUBLICATION: i32 = 76;

    struct ExitOnRead;
    impl Read for ExitOnRead {
        fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
            process::exit(INTERRUPTED_WRITE);
        }
    }

    if let Some(directory) = env::var_os(CHILD_DIRECTORY) {
        let vault = Vault::open(PathBuf::from(directory)).unwrap();
        if env::var_os(EXIT_AFTER_PUBLISH).is_some() {
            let staged = stage_gif(&vault);
            vault
                .write::<()>(DbFile::Workspace, |tx| {
                    vault.publish_asset(tx, staged)?;
                    tx.cache_flush()?;
                    process::exit(INTERRUPTED_PUBLICATION);
                })
                .unwrap();
            return;
        }
        let source = GIF[..b"GIF89a".len()].chain(ExitOnRead);
        let _ = vault.stage_asset(source, gif_input(), validate_gif);
        return;
    }

    let directory = TempDir::new();
    let (_, test_module) = module_path!().split_once("::").unwrap();
    let test_name =
        format!("{test_module}::recovers_after_interrupting_asset_write_or_publication");
    let mut child = Command::new(env::current_exe().unwrap());
    child
        .args(["--exact", &test_name])
        .env(CHILD_DIRECTORY, &directory.0);
    let interrupted = child.output().unwrap();
    assert_eq!(interrupted.status.code(), Some(INTERRUPTED_WRITE));
    assert!(!gif_path(&directory.0).exists());
    let temp = fs::read_dir(directory.0.join("assets"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    assert_eq!(fs::read(temp.path()).unwrap(), b"GIF89a");

    let interrupted = child.env(EXIT_AFTER_PUBLISH, "1").output().unwrap();
    assert_eq!(
        interrupted.status.code(),
        Some(INTERRUPTED_PUBLICATION),
        "{}",
        String::from_utf8_lossy(&interrupted.stdout)
    );
    assert_eq!(fs::read(gif_path(&directory.0)).unwrap(), GIF);
    let vault = Vault::open(&directory.0).unwrap();
    assert_eq!(asset_count(&vault), 0);
    let object = store_gif(&vault);
    assert_eq!(vault.read_asset(&object.sha256).unwrap().0, object);
}
