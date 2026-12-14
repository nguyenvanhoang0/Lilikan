use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, BufRead as _, BufReader},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::{Duration, Instant},
};

use super::{Fault, TempDir, file_len, open, rename, sync_all, with_faults, write_all};
use crate::common::{
    clock::{Clock, TestClock},
    error::AppError,
};

const RENAME: &str = "vault.rename_tmp";
const OPEN: &str = "test.open";
const WRITE: &str = "test.write";
const SYNC: &str = "test.sync";
const FILE_LEN: &str = "test.file_len";
const FIRST: NonZeroUsize = NonZeroUsize::MIN;
const ATTEMPTS: usize = 3;
const LONG_PATH_UNITS: usize = 270;

impl TempDir {
    fn rename_paths(&self) -> (PathBuf, PathBuf) {
        let source = self.0.join("temporary");
        let destination = self.0.join("published");
        fs::write(&source, b"staged bytes").unwrap();
        (source, destination)
    }
}

fn nth(attempt: usize) -> NonZeroUsize {
    NonZeroUsize::new(attempt).unwrap()
}

fn retry_rename(from: &Path, to: &Path) -> (io::Result<()>, Vec<Option<i32>>) {
    let mut attempts = Vec::new();
    loop {
        let result = rename(RENAME, from, to);
        let code = result.as_ref().err().and_then(io::Error::raw_os_error);
        attempts.push(code);
        if code != Some(32) || attempts.len() == ATTEMPTS {
            return (result, attempts);
        }
    }
}

// Nghiệm thu P-A21, ca 1: khóa trả mã 32 trước khi đụng tệp nguồn hay tệp đích.
#[test]
fn sharing_violation_preserves_both_names() {
    let directory = TempDir::new();
    let (source, destination) = directory.rename_paths();
    fs::write(&destination, b"current bytes").unwrap();

    let (result, visits) = with_faults(&[(RENAME, FIRST, Fault::SharingViolation)], || {
        rename(RENAME, &source, &destination)
    })
    .unwrap();

    assert_eq!(
        result.err().and_then(|error| error.raw_os_error()),
        Some(32)
    );
    assert_eq!(visits[RENAME], 1);
    assert_eq!(fs::read(source).unwrap(), b"staged bytes");
    assert_eq!(fs::read(destination).unwrap(), b"current bytes");
}

// Nghiệm thu P-A21, ca 2: cùng bộ gọi thử gặp hai lần khóa rồi đổi tên thật.
#[test]
fn retries_two_sharing_violations_before_renaming() {
    let directory = TempDir::new();
    let (source, destination) = directory.rename_paths();
    let ((result, attempts), visits) = with_faults(
        &[
            (RENAME, FIRST, Fault::SharingViolation),
            (RENAME, nth(2), Fault::SharingViolation),
        ],
        || retry_rename(&source, &destination),
    )
    .unwrap();

    assert_eq!(attempts, [Some(32), Some(32), None]);
    result.unwrap();
    assert_eq!(visits[RENAME], 3);
    assert!(!source.exists());
    assert_eq!(fs::read(destination).unwrap(), b"staged bytes");
}

// Nghiệm thu P-A21, ca 3: khóa cả ngân sách thử mà tên đích vẫn chưa công bố.
#[test]
fn reports_io_error_when_sharing_violations_exhaust_attempts() {
    let directory = TempDir::new();
    let (source, destination) = directory.rename_paths();
    let schedule = (1..=ATTEMPTS)
        .map(|attempt| (RENAME, nth(attempt), Fault::SharingViolation))
        .collect::<Vec<_>>();
    let ((result, attempts), visits) =
        with_faults(&schedule, || retry_rename(&source, &destination)).unwrap();

    assert_eq!(attempts, [Some(32); ATTEMPTS]);
    let error = AppError::from(result.unwrap_err());
    assert!(error.code.starts_with("io."), "{error:?}");
    assert_eq!(visits[RENAME], ATTEMPTS);
    assert_eq!(fs::read(source).unwrap(), b"staged bytes");
    assert!(!destination.exists());
}

// Nghiệm thu P-A21, ca 4: đọc lại đúng tiền tố trước khi dọn vùng tạm.
#[test]
fn writes_the_exact_prefix_before_reported_disk_full() {
    let directory = TempDir::new();
    let (source, destination) = directory.rename_paths();
    fs::write(&destination, b"current bytes").unwrap();
    let bytes: Vec<_> = (0..1_000).map(|index| (index % 251) as u8).collect();
    let mut file = File::create(&source).unwrap();
    let (result, visits) = with_faults(
        &[(WRITE, FIRST, Fault::DiskFull { bytes_written: 400 })],
        || write_all(WRITE, &mut file, &bytes),
    )
    .unwrap();
    drop(file);

    let prefix = fs::read(source).unwrap();
    assert_eq!(
        (
            prefix.len(),
            result.err().and_then(|error| error.raw_os_error())
        ),
        (400, Some(112))
    );
    assert_eq!(prefix, bytes[..400]);
    assert_eq!(visits[WRITE], 1);
    assert_eq!(fs::read(destination).unwrap(), b"current bytes");
}

// Nghiệm thu P-A21, ca 5: cùng bộ gọi thử dừng ngay khi đích từ chối ghi.
#[test]
fn does_not_retry_access_denied() {
    let directory = TempDir::new();
    let (source, destination) = directory.rename_paths();
    let ((result, attempts), visits) = with_faults(&[(RENAME, FIRST, Fault::AccessDenied)], || {
        retry_rename(&source, &destination)
    })
    .unwrap();

    assert_eq!(attempts, [Some(5)]);
    assert_eq!(result.unwrap_err().raw_os_error(), Some(5));
    assert_eq!(visits[RENAME], 1);
    assert_eq!(fs::read(source).unwrap(), b"staged bytes");
    assert!(!destination.exists());
}

fn long_path_fixture(base: &Path) -> io::Result<(TempDir, PathBuf)> {
    // Trên Windows, đường chính tắc có tiền tố hỗ trợ đường dài.
    let directory = fs::canonicalize(base)?.join(format!("lilikan-{}", uuid::Uuid::new_v4()));
    let units = directory
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "fixture path is not Unicode"))?
        .encode_utf16()
        .count();
    let file_units = LONG_PATH_UNITS
        .checked_sub(units + 1)
        .filter(|units| (1..=255).contains(units))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{units}-unit directory cannot fit a {LONG_PATH_UNITS}-unit fixture"),
            )
        })?;
    fs::create_dir(&directory)?;
    let path = directory.join("b".repeat(file_units));
    Ok((TempDir(directory), path))
}

// Nghiệm thu P-A21 ca 6 và P-A27 việc 2: cùng đường dẫn dài qua hai lượt mở.
#[test]
fn returns_path_error_before_opening_a_supported_long_path() -> Result<(), String> {
    let build_base = Path::new(env!("OUT_DIR"));
    let temp_base = std::env::temp_dir();
    let (_directory, path) = long_path_fixture(build_base).or_else(|build_error| {
        long_path_fixture(&temp_base).map_err(|temp_error| {
            format!(
                "Cannot create the UTF-16 fixture in OUT_DIR {build_base:?} ({build_error}) \
                 or the system temp directory {temp_base:?} ({temp_error})"
            )
        })
    })?;
    assert_eq!(
        path.to_str().unwrap().encode_utf16().count(),
        LONG_PATH_UNITS
    );
    fs::write(&path, b"complete").unwrap();

    // Nếu open thật được gọi với các tùy chọn này thì byte cũ sẽ mất.
    let mut options = OpenOptions::new();
    options.read(true).write(true).truncate(true);
    let (result, visits) = with_faults(&[(OPEN, FIRST, Fault::PathTooLong)], || {
        open(OPEN, &options, &path)
    })
    .unwrap();

    assert_eq!(
        (
            result.err().and_then(|error| error.raw_os_error()),
            fs::read(&path).unwrap(),
        ),
        (Some(206), b"complete".to_vec())
    );
    assert_eq!(visits[OPEN], 1);

    let file = open(OPEN, &options, &path).unwrap();
    assert_eq!(file_len(FILE_LEN, &file).unwrap(), 0);
    Ok(())
}

// Nghiệm thu P-A21, ca 7: một lượt ghi tiến đồng hồ P-A14 nhưng không ngủ thật.
#[test]
fn advances_test_clock_for_slow_write() {
    let directory = TempDir::new();
    let mut file = File::create(directory.0.join("temporary")).unwrap();
    let clock = Arc::new(TestClock::new(1_000));
    let start = Instant::now();
    let (result, visits) = with_faults(
        &[(
            WRITE,
            FIRST,
            Fault::Slow {
                clock: Arc::clone(&clock),
                millis: 5_000,
            },
        )],
        || write_all(WRITE, &mut file, b"staged bytes"),
    )
    .unwrap();
    let elapsed = start.elapsed();

    assert_eq!(clock.monotonic_elapsed(), Duration::from_millis(5_000));
    assert_eq!(clock.utc_now_ms().unwrap(), 6_000);
    assert!(elapsed < Duration::from_secs(1), "{elapsed:?}");
    result.unwrap();
    assert_eq!(visits[WRITE], 1);
    assert_eq!(
        fs::read(directory.0.join("temporary")).unwrap(),
        b"staged bytes"
    );
}

// Nghiệm thu P-A21, ca 8: một lần đổi tên thật không đủ cho lịch lần hai.
#[test]
fn reports_unreached_file_fault_after_a_real_rename() {
    let directory = TempDir::new();
    let (source, destination) = directory.rename_paths();
    let result = with_faults(&[(RENAME, nth(2), Fault::SharingViolation)], || {
        rename(RENAME, &source, &destination).unwrap();
    });

    assert_eq!(fs::read(destination).unwrap(), b"staged bytes");
    assert!(!source.exists());
    let error = result.expect_err("visit two should be reported missing");
    assert_eq!(error.code, "internal.bug");
    assert_eq!(
        error.detail.as_deref(),
        Some("File fault not reached: vault.rename_tmp expected 2, observed 1")
    );
}

// Nghiệm thu P-A21: cùng tên và lượt trong lịch lồng không tiêu lượt của lịch ngoài.
#[test]
fn restores_outer_schedule_when_inner_scope_panics() {
    let directory = TempDir::new();
    let file = File::create(directory.0.join("temporary")).unwrap();
    let (_, visits) = with_faults(&[(FILE_LEN, nth(2), Fault::AccessDenied)], || {
        assert_eq!(file_len(FILE_LEN, &file).unwrap(), 0);
        let panic = std::panic::catch_unwind(|| {
            with_faults(&[(FILE_LEN, FIRST, Fault::PathTooLong)], || {
                let code = file_len(FILE_LEN, &file)
                    .err()
                    .and_then(|error| error.raw_os_error());
                std::panic::panic_any(code);
            })
        });
        assert_eq!(
            panic.unwrap_err().downcast_ref::<Option<i32>>(),
            Some(&Some(206))
        );
        assert_eq!(
            file_len(FILE_LEN, &file).unwrap_err().raw_os_error(),
            Some(5)
        );
    })
    .unwrap();
    assert_eq!(visits[FILE_LEN], 2);
}

// Nghiệm thu P-A21, ca 9: hồi quy, xanh trên mã cũ; lịch rỗng chuyển tiếp đủ các thao tác.
#[test]
fn empty_schedule_passes_operations_through() {
    let directory = TempDir::new();
    let temporary = directory.0.join("temporary");
    let published = directory.0.join("published");
    let (_, visits) = with_faults(&[], || {
        let mut file = open(
            OPEN,
            OpenOptions::new().write(true).create_new(true),
            &temporary,
        )
        .unwrap();
        write_all(WRITE, &mut file, b"complete").unwrap();
        sync_all(SYNC, &file).unwrap();
        assert_eq!(file_len(FILE_LEN, &file).unwrap(), 8);
        drop(file);
        rename(RENAME, &temporary, &published).unwrap();
    })
    .unwrap();

    assert!(!temporary.exists());
    assert_eq!(fs::read(published).unwrap(), b"complete");
    assert_eq!(
        visits,
        BTreeMap::from([(OPEN, 1), (WRITE, 1), (SYNC, 1), (FILE_LEN, 1), (RENAME, 1)])
    );
}

// Nghiệm thu P-A21, ca 10: hồi quy, xanh trên mã cũ; bản thường bỏ cả mô-đun giả lập.
#[test]
fn normal_build_omits_file_fault_registry() {
    let directory = TempDir::new();
    let ir_path = directory.0.join("lilikan_core.ll");
    let mut emit = OsString::from("--emit=llvm-ir=");
    emit.push(&ir_path);
    // Biên dịch toàn crate ngoài cfg(test) và dùng IR để kiểm ký hiệu trên cả hai hệ.
    let result = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "rustc",
            "--offline",
            "--locked",
            "--lib",
            "--",
            "-Ccodegen-units=1",
            "-Cdebuginfo=0",
        ])
        .arg(emit)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let ir = BufReader::new(File::open(ir_path).unwrap());
    let mut saw_asset_symbol = false;
    for line in ir.lines().map(|line| line.unwrap()) {
        if line.starts_with("define ") || line.starts_with('@') {
            saw_asset_symbol |= line.contains("publish_asset");
            assert!(!line.contains("FILE_FAULT_REGISTRY") && !line.contains("file_ops"));
        }
    }
    assert!(
        saw_asset_symbol,
        "missing publish_asset in the compiled library"
    );
}
