use std::num::NonZeroUsize;

use super::{
    AppError, AssetObject, DbFile, GIF, TempDir, Vault, asset_count, fs, gif_path, stage_gif,
    store_gif,
};
use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
use crate::common::file_ops::{Fault, with_faults};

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
    let directory = TempDir::with_vault();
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

// Nghiệm thu P-A27, việc 1: ngắt trước khi dùng lại tệp đích còn sau rollback.
#[test]
fn stops_before_reusing_a_published_file_without_a_row() {
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let destination = gif_path(vault.directory());
    let rollback = vault.write::<()>(DbFile::Workspace, |tx| {
        vault.publish_asset(tx, stage_gif(&vault))?;
        Err(AppError::new("internal.bug").with_detail("Force rollback"))
    });
    assert_eq!(
        rollback.unwrap_err().detail.as_deref(),
        Some("Force rollback")
    );
    let original_bytes = fs::read(&destination).unwrap();
    assert_eq!(original_bytes, GIF);
    assert_eq!(asset_count(&vault), 0);

    let staged = stage_gif(&vault);
    let temporary = fs::read_dir(vault.directory().join("assets"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .find(|entry| entry.file_type().unwrap().is_file())
        .unwrap()
        .path();
    assert_eq!(fs::read(&temporary).unwrap(), GIF);

    let (result, visits) = with_breakpoints(&[(AFTER_TMP_WRITE, NonZeroUsize::MIN)], || {
        vault.write(DbFile::Workspace, |tx| vault.publish_asset(tx, staged))
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), AFTER_TMP_WRITE));
    assert_eq!(visits.get(AFTER_TMP_WRITE), Some(&1));
    assert_eq!(fs::read(&destination).unwrap(), original_bytes);
    assert_eq!(fs::read(&temporary).unwrap(), GIF);
    assert_eq!(asset_count(&vault), 0);

    drop(vault);
    let reopened = Vault::open(&directory.0).unwrap();
    assert!(!temporary.try_exists().unwrap());
    assert_eq!(fs::read(&destination).unwrap(), original_bytes);
    assert_eq!(asset_count(&reopened), 0);
    assert_gif_published(&reopened, &store_gif(&reopened));
}

// Nghiệm thu P-A14, ca 5: đi qua điểm một lần không đáp ứng lịch ngắt lần hai.
#[test]
fn reports_the_requested_occurrence_was_not_reached() {
    let directory = TempDir::with_vault();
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
    let directory = TempDir::with_vault();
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
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    assert_gif_published(&vault, &store_gif(&vault));
}

// Nghiệm thu P-A21, ca 9: hồi quy, xanh trên mã cũ; đối chiếu thứ tự ở đường N1 thật.
#[test]
fn preserves_publication_order_with_an_empty_file_fault_schedule() {
    let publish = || {
        let directory = TempDir::with_vault();
        let vault = Vault::open(&directory.0).unwrap();
        let staged = stage_gif(&vault);
        let temporary = fs::read_dir(vault.directory().join("assets"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let destination = gif_path(vault.directory());
        let (result, visits) = with_breakpoints(&[(AFTER_TMP_WRITE, NonZeroUsize::MIN)], || {
            vault.write(DbFile::Workspace, |tx| vault.publish_asset(tx, staged))
        })
        .unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), AFTER_TMP_WRITE));
        assert_eq!(visits[AFTER_TMP_WRITE], 1);
        assert_eq!(fs::read(temporary).unwrap(), GIF);
        assert!(!destination.exists());
        assert_eq!(asset_count(&vault), 0);

        // Chặn đúng lúc SQLite chuẩn bị chèn để kiểm byte đã ở tên hash trước đó.
        let staged = stage_gif(&vault);
        let rejected = vault
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch(
                    "CREATE TEMP TRIGGER reject_asset_insert BEFORE INSERT ON asset_objects
                     BEGIN SELECT RAISE(ABORT, 'test asset insert'); END;",
                )?;
                vault.publish_asset(tx, staged)
            })
            .unwrap_err();
        assert_eq!(rejected.detail.as_deref(), Some("test asset insert"));
        assert_eq!(fs::read(&destination).unwrap(), GIF);
        assert_eq!(asset_count(&vault), 0);

        fs::remove_file(destination).unwrap();
        assert_gif_published(&vault, &store_gif(&vault));
    };

    publish();
    with_faults(&[], publish).unwrap();
}

// Nghiệm thu P-A21: tiêm lỗi vào đúng lượt đổi tên của luồng công bố ảnh N1.
#[test]
fn propagates_file_fault_at_asset_rename_before_inserting() {
    let os_error = std::io::Error::from_raw_os_error(32);
    assert_eq!(
        asset_rename_failure(Fault::SharingViolation),
        AppError::from(os_error)
    );
}

// Nghiệm thu P-A21, B1: từ chối tại biên đổi tên phải ra đúng lỗi quyền.
#[test]
fn reports_permission_denied_at_asset_rename() {
    let error = asset_rename_failure(Fault::PermissionDenied);
    assert_eq!(error.code, "io.permission");
    assert!(!error.retry);
}

// Nghiệm thu P-A21, B1: mã thô vẫn được diễn giải theo hệ điều hành.
#[cfg(any(target_os = "linux", windows))]
#[test]
fn interprets_raw_access_denied_using_the_host_error_mapping() {
    let error = asset_rename_failure(Fault::AccessDenied);
    let expected = if cfg!(windows) {
        "io.permission"
    } else {
        "io.unreadable"
    };
    assert_eq!(error.code, expected);
}

fn asset_rename_failure(fault: Fault) -> AppError {
    const RENAME: &str = "vault.rename_tmp";
    let directory = TempDir::with_vault();
    let vault = Vault::open(&directory.0).unwrap();
    let staged = stage_gif(&vault);
    let ((result, breakpoints), faults) =
        with_faults(&[(RENAME, NonZeroUsize::MIN, fault)], || {
            with_breakpoints(&[], || {
                vault.write(DbFile::Workspace, |tx| vault.publish_asset(tx, staged))
            })
            .unwrap()
        })
        .unwrap();

    assert_eq!(breakpoints[AFTER_TMP_WRITE], 1);
    assert_eq!(faults[RENAME], 1);
    assert!(!gif_path(vault.directory()).exists());
    assert_eq!(asset_count(&vault), 0);
    result.unwrap_err()
}
