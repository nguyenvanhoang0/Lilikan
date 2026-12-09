use std::num::NonZeroUsize;

use super::{
    AssetObject, DbFile, GIF, TempDir, Vault, asset_count, fs, gif_path, stage_gif, store_gif,
};
use crate::common::breakpoint::{is_breakpoint, with_breakpoints};

const AFTER_TMP_WRITE: &str = "vault.after_tmp_write";

fn assert_gif_published(vault: &Vault, object: &AssetObject) {
    let path = gif_path(vault.directory());
    assert_eq!(path.file_name().unwrap().to_str().unwrap(), object.sha256);
    assert_eq!(fs::read(path).unwrap(), GIF);
    assert_eq!(asset_count(vault), 1);
}

// Nghiệm thu P-A14, ca 4: ngắt sau khi tệp tạm đã đồng bộ, trước đổi tên.
#[test]
fn stops_after_the_staged_bytes_are_written() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let staged = stage_gif(&vault);
    let mut entries = fs::read_dir(vault.directory().join("assets")).unwrap();
    let temporary = entries.next().unwrap().unwrap().path();
    assert!(entries.next().is_none());
    assert_eq!(fs::read(&temporary).unwrap(), GIF);

    let (_, visits) = with_breakpoints(&[(AFTER_TMP_WRITE, NonZeroUsize::MIN)], || {
        let result = vault.write(DbFile::Workspace, |tx| vault.publish_asset(tx, staged));
        assert_eq!(
            (
                result
                    .as_ref()
                    .is_err_and(|error| is_breakpoint(error, AFTER_TMP_WRITE)),
                fs::read(&temporary).ok().as_deref(),
                gif_path(vault.directory()).try_exists().unwrap(),
                asset_count(&vault),
            ),
            (true, Some(GIF), false, 0),
        );
    })
    .unwrap();
    assert_eq!(visits.get(AFTER_TMP_WRITE), Some(&1));

    // Lần mở sau dọn tệp tạm bỏ lại như sau khi tiến trình bị ngắt.
    drop(vault);
    let reopened = Vault::open(&directory.0).unwrap();
    assert!(!temporary.try_exists().unwrap());
    assert_gif_published(&reopened, &store_gif(&reopened));
}

// Nghiệm thu P-A14, ca 5: đi qua điểm một lần không đáp ứng lịch ngắt lần hai.
#[test]
fn reports_the_requested_occurrence_was_not_reached() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let error = with_breakpoints(&[(AFTER_TMP_WRITE, NonZeroUsize::new(2).unwrap())], || {
        assert_gif_published(&vault, &store_gif(&vault));
    })
    .unwrap_err();

    assert_eq!(
        error.detail.as_deref(),
        Some("Breakpoint not reached: vault.after_tmp_write expected 2, observed 1")
    );
}

// Nghiệm thu P-A14, ca 6: đi qua điểm trong ca không hẹn ngắt.
#[test]
fn records_the_visit_without_interrupting() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    let (_, visits) = with_breakpoints(&[], || {
        assert_gif_published(&vault, &store_gif(&vault));
    })
    .unwrap();
    assert_eq!(visits.get(AFTER_TMP_WRITE), Some(&1));
}

// Nghiệm thu P-A14, ca 6: hồi quy, xanh trên mã cũ.
#[test]
fn publishes_without_a_breakpoint_scope() {
    let directory = TempDir::new();
    let vault = Vault::open(&directory.0).unwrap();
    assert_gif_published(&vault, &store_gif(&vault));
}
