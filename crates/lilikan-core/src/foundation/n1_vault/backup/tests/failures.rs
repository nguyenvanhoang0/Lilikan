use std::{cell::Cell, num::NonZeroUsize};

use crate::common::{
    clock::Clock,
    file_ops::{Fault, with_faults},
};
use crate::foundation::n1_vault::jobs::JobPhase;

use super::*;

const RENAME: &str = "backup.rename_generation";
const OPEN_ASSET: &str = "package.open_asset";
const WRITE_ASSET: &str = "package.write_asset";
const READ_PACKAGE: &str = "package.read_file";

fn at(point: &'static str, attempt: usize, fault: Fault) -> (&'static str, NonZeroUsize, Fault) {
    (point, NonZeroUsize::new(attempt).unwrap(), fault)
}

// Nghiệm thu P-A16 ca 20: mở lô có ngân sách riêng sau một lượt mở manifest chậm.
#[test]
fn c20_package_open_retries_with_its_own_budget() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let req = manual(&fixture.destination, PackageScope::Library);
    let root = backup_root(&fixture.vault, &req);
    let pointer = fs::read(root.join("current.json")).unwrap();
    let package = open_package(&previous.package_directory(), &CodecRegistry::default()).unwrap();
    assert!(package.manifest.files[0].path.ends_with(".jsonl"));
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let codecs = CodecRegistry::default();
    let slow_open = at(
        READ_PACKAGE,
        1,
        Fault::Slow {
            clock: fixture.clock.clone(),
            millis: 3001,
        },
    );
    let started = fixture.clock.monotonic_elapsed();
    let (result, visits) = with_faults(
        &[
            slow_open.clone(),
            at(READ_PACKAGE, 2, Fault::SharingViolation),
        ],
        || backup.status(&req, &codecs),
    )
    .unwrap();
    assert!(
        result.is_ok(),
        "Second open had no retry: {result:?}, opens={visits:?}"
    );
    assert_eq!(visits[READ_PACKAGE], package.manifest.files.len() + 2);
    assert_eq!(
        (fixture.clock.monotonic_elapsed() - started).as_millis(),
        3101
    );
    assert_eq!(
        result.unwrap().generations.as_slice(),
        std::slice::from_ref(&previous)
    );

    let stage = root.join(format!(".tmp-{}", Uuid::new_v4()));
    fs::create_dir(&stage).unwrap();
    let mut locked = vec![slow_open];
    locked.extend((2..=6).map(|attempt| at(READ_PACKAGE, attempt, Fault::SharingViolation)));
    let started = fixture.clock.monotonic_elapsed();
    let (result, visits) = with_faults(&locked, || backup.status(&req, &codecs)).unwrap();
    assert_eq!(visits[READ_PACKAGE], 6);
    assert_eq!(
        (fixture.clock.monotonic_elapsed() - started).as_millis(),
        6001
    );
    let error = result.unwrap_err();
    assert_eq!(error.code, "op.timeout");
    let detail: serde_json::Value = serde_json::from_str(&error.detail.unwrap()).unwrap();
    assert_eq!(detail["reason"], "share_violation");
    assert_eq!(fs::read(root.join("current.json")).unwrap(), pointer);
    assert_eq!(coverage(&fixture.vault), [40]);
    assert!(previous.directory.is_dir());
    assert!(stage.is_dir());
}

// Vòng 2: khóa đọc tạm thời được thử lại. Hết thời gian thì hoãn toàn bộ việc dọn.
#[test]
fn review_r2_recovery_retries_locked_package_before_cleanup() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let req = manual(&fixture.destination, PackageScope::Library);
    let root = backup_root(&fixture.vault, &req);
    let pointer = fs::read(root.join("current.json")).unwrap();
    let stage = root.join(format!(".tmp-{}", Uuid::new_v4()));
    fs::create_dir(&stage).unwrap();
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let codecs = CodecRegistry::default();

    let schedule: Vec<_> = (1..=5)
        .map(|attempt| at(READ_PACKAGE, attempt, Fault::SharingViolation))
        .collect();
    let (result, visits) = with_faults(&schedule, || backup.status(&req, &codecs)).unwrap();
    assert_eq!(visits.get(READ_PACKAGE), Some(&5));
    let error = result.unwrap_err();
    assert_eq!(error.code, "op.timeout");
    let detail: serde_json::Value = serde_json::from_str(&error.detail.unwrap()).unwrap();
    assert_eq!(detail["reason"], "share_violation");
    assert!(stage.is_dir());
    assert!(previous.directory.is_dir());
    assert_eq!(coverage(&fixture.vault), [40]);
    assert_eq!(fs::read(root.join("current.json")).unwrap(), pointer);

    let (result, visits) = with_faults(&schedule[..1], || backup.status(&req, &codecs)).unwrap();
    assert!(visits[READ_PACKAGE] > 1);
    assert_eq!(result.unwrap().generations, [previous]);
    assert!(!stage.exists());
    assert_eq!(coverage(&fixture.vault), [40]);
}

fn no_temporary_file(root: &Path) {
    assert!(root.read_dir().unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".tmp-")
    }));
}

// Nghiệm thu P-A16 ca 5: khóa lần đổi tên thực, giữ mốc 40 sau 3.000 ms ảo.
#[test]
fn c05_rename_times_out_without_changing_coverage() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let clock = &fixture.clock;
    let cancel = AtomicBool::new(false);
    let faults: Vec<_> = (1..=5)
        .map(|attempt| at(RENAME, attempt, Fault::SharingViolation))
        .collect();
    let (result, visits) = with_faults(&faults, || {
        backup.run(Uuid::new_v4(), &req, &CodecRegistry::default(), &cancel)
    })
    .unwrap();
    let error = result.unwrap_err();
    assert_eq!(error.code, "op.timeout");
    assert!(error.retry);
    let detail: serde_json::Value = serde_json::from_str(&error.detail.unwrap()).unwrap();
    assert_eq!(detail["reason"], "share_violation");
    assert_eq!(visits.get(RENAME), Some(&5));
    assert_eq!(clock.monotonic_elapsed().as_millis(), 3000);
    let status = backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_eq!(status.generations, [previous]);
    assert_eq!(coverage(&fixture.vault), [40]);
    no_temporary_file(&backup_root(&fixture.vault, &req));
}

// Nghiệm thu P-A16 ca 6: tên đích bị Windows từ chối tại lúc mở tệp tạm.
#[test]
fn c06_path_rejection_names_the_destination_field() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let (result, visits) = with_faults(&[at(OPEN_ASSET, 1, Fault::PathTooLong)], || {
        backup.run(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
    })
    .unwrap();
    assert_eq!(visits.get(OPEN_ASSET), Some(&1));
    let error = result.unwrap_err();
    assert_eq!(error.code, "input.invalid");
    let fields = error.fields.unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].field, "destination");
    assert_eq!(fields[0].reason_key, "path_rejected");
    assert_eq!(
        backup
            .status(&req, &CodecRegistry::default())
            .unwrap()
            .generations,
        [previous]
    );
    assert_eq!(coverage(&fixture.vault), [40]);
}

// Nghiệm thu P-A16 ca 7: thấy đúng 400/1.000 byte trước khi Drop dọn vùng tạm.
#[test]
fn c07_partial_destination_write_fails_and_preserves_previous() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let job = Uuid::new_v4();
    let mut failed_length = None;
    let schedule = [at(WRITE_ASSET, 1, Fault::DiskFull { bytes_written: 400 })];
    let (result, visits) = with_faults(&schedule, || {
        backup.run_observed(
            job,
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if let Boundary::Capture(Phase::FailedAssetWrite(path)) = boundary {
                    failed_length = Some(path.metadata()?.len());
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
    })
    .unwrap();
    assert_eq!(failed_length, Some(400));
    assert_eq!(visits.get(WRITE_ASSET), Some(&1));
    assert_eq!(result.unwrap_err().code, "io.disk_full");
    assert_eq!(
        fixture.vault.job_status(job).unwrap().phase,
        JobPhase::Failed
    );
    let status = backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_eq!(status.state, BackupState::Failed);
    assert_eq!(status.generations, [previous]);
    assert_eq!(coverage(&fixture.vault), [40]);
    no_temporary_file(&backup_root(&fixture.vault, &req));

    // Lỗi thư mục đích không chặn giao dịch nghiệp vụ tiếp theo.
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE scopes SET created_utc_ms = 43 WHERE scope_kind = 'library'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(fixture.mark(), 42);
}

// Nghiệm thu P-A16 ca 8: hồi quy ánh xạ từ chối quyền ghi của Windows.
#[test]
fn c08_permission_denial_stops_at_the_open() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let (result, visits) = with_faults(&[at(OPEN_ASSET, 1, Fault::AccessDenied)], || {
        backup.run(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
    })
    .unwrap();
    assert_eq!(result.unwrap_err().code, "io.permission");
    assert_eq!(visits.get(OPEN_ASSET), Some(&1));
    assert_eq!(
        backup
            .status(&req, &CodecRegistry::default())
            .unwrap()
            .generations,
        [previous]
    );
    assert_eq!(coverage(&fixture.vault), [40]);
}

// Nghiệm thu P-A16 ca 10: lần thứ ba công bố một thế hệ đầy đủ.
#[test]
fn c10_transient_rename_lock_publishes_once() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let schedule = [
        at(RENAME, 1, Fault::SharingViolation),
        at(RENAME, 2, Fault::SharingViolation),
    ];
    let job = Uuid::new_v4();
    let (result, visits) = with_faults(&schedule, || {
        backup.run(
            job,
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
    })
    .unwrap();
    let generation = result.unwrap();
    assert_eq!(visits.get(RENAME), Some(&3));
    assert_eq!(fixture.clock.monotonic_elapsed().as_millis(), 300);
    assert_eq!(coverage(&fixture.vault), [40, 41]);
    assert_eq!(
        complete_staged_assets(&generation.directory.join(BACKUP_PACKAGE)),
        3
    );
    let status = backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_eq!(status.generations, [previous, generation.clone()]);
    assert_eq!(
        backup
            .run(
                job,
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false)
            )
            .unwrap(),
        generation
    );
    assert_eq!(coverage(&fixture.vault), [40, 41]);
}

// Nghiệm thu P-A16 ca 11: từ chối cả OneDrive và Dropbox trước ghi vào đích.
#[test]
fn c11_known_sync_targets_are_rejected_before_writes() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    for name in ["OneDrive - Tác giả", "Dropbox"] {
        let path = fixture._directory.0.join(name);
        fs::create_dir(&path).unwrap();
        let req = manual(&path, PackageScope::Library);
        let error = backup
            .run(
                Uuid::new_v4(),
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            )
            .unwrap_err();
        assert_eq!(error.code, "io.unreadable");
        let fields = error.fields.unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].field, "destination");
        assert_eq!(fields[0].reason_key, "synced_destination");
        assert_eq!(fs::read_dir(path).unwrap().count(), 0);
        assert_eq!(coverage(&fixture.vault), [40]);
    }
    assert!(previous.directory.is_dir());
}

// Nghiệm thu P-A16 ca kề N4: cạn từng ổ được kiểm trước khi chép.
#[test]
fn checks_each_volume_before_starting_to_copy() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let workspace = fixture.workspace.canonicalize().unwrap();
    let destination = fixture.destination.canonicalize().unwrap();
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    for (full, code) in [(&workspace, "db.disk_full"), (&destination, "io.disk_full")] {
        let result = backup.run_observed(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                assert!(matches!(
                    boundary,
                    Boundary::BeforeVerify
                        | Boundary::Capture(Phase::BeforeSnapshot)
                        | Boundary::Capture(Phase::AfterScope(_) | Phase::AfterMeasuredBatch)
                ));
                Ok(())
            },
            |path| Ok(if path == full { 0 } else { u64::MAX }),
        );
        assert_eq!(result.unwrap_err().code, code);
        assert_eq!(coverage(&fixture.vault), [40]);
        assert!(previous.directory.is_dir());
        no_temporary_file(&backup_root(&fixture.vault, &req));
    }
}

// Nghiệm thu P-A16 ca kề N1: ảnh bắt buộc thiếu thì bộ đọc không chấp nhận thế hệ mới.
#[test]
fn missing_asset_preserves_the_verified_generation() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let assets = fixture.workspace.join("assets");
    let prefix = fs::read_dir(assets)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let asset = fs::read_dir(prefix)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::remove_file(asset).unwrap();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let error = backup
        .run(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert_eq!(
        backup
            .status(&req, &CodecRegistry::default())
            .unwrap()
            .generations,
        [previous]
    );
    assert_eq!(coverage(&fixture.vault), [40]);
    no_temporary_file(&backup_root(&fixture.vault, &req));
}

fn failed_destination_probe(error: impl Fn() -> std::io::Error) -> crate::common::error::AppError {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let root = backup_root(&fixture.vault, &req);
    let before = fs::read(root.join("current.json")).unwrap();
    let chosen = fixture.destination.canonicalize().unwrap();
    let mut batches = 0;
    let result = backup.run_observed(
        Uuid::new_v4(),
        &req,
        &CodecRegistry::default(),
        &AtomicBool::new(false),
        &mut |boundary| {
            if matches!(boundary, Boundary::Capture(Phase::AfterBatch(_))) {
                batches += 1;
            }
            Ok(())
        },
        |path| {
            if path == chosen {
                Err(error())
            } else {
                Ok(u64::MAX)
            }
        },
    );
    assert_eq!(batches, 0);
    assert_eq!(coverage(&fixture.vault), [40]);
    assert_eq!(fs::read(root.join("current.json")).unwrap(), before);
    assert!(previous.directory.is_dir());
    no_temporary_file(&root);
    result.unwrap_err()
}

// Nghiệm thu P-A16 vòng 1 B5: từ chối tra dung lượng giữ nguyên lỗi quyền theo P-A23.
#[test]
fn review_r1_b5_preflight_maps_permission_denial() {
    let error = failed_destination_probe(|| std::io::ErrorKind::PermissionDenied.into());
    assert_eq!(error.code, "io.permission");
}

// Nghiệm thu P-A16 vòng 1 B5: đích mất trong lúc tra dung lượng có chẩn đoán target_lost.
#[test]
fn review_r1_b5_preflight_distinguishes_target_loss() {
    let error = failed_destination_probe(|| crate::common::file_ops::win32_test_error(21));
    assert_eq!(error.code, "io.unreadable");
    let diagnostic: serde_json::Value = serde_json::from_str(&error.detail.unwrap()).unwrap();
    assert_eq!(diagnostic["reason"], "target_lost");
}

#[test]
fn a_destination_lost_before_publication_is_not_created_again() {
    // P-E75 ca 5: thư mục mất sau khi đo chỗ trống. Dựng lại nó thì gói vào một thư mục giả ở chỗ cũ, và
    // thư mục thật không trở lại đó được.
    let f = Fixture::new();
    let away = f.destination.with_file_name("rút");
    let req = manual(&f.destination, PackageScope::Library);
    // Gói Toàn Thư viện có nhật ký đo nơi lưu hai lượt; lượt sau là bước cuối trước khi tạo thư mục.
    let measures = Cell::new(0);
    let measured = |path: &Path| {
        if path.ends_with("Bộ tệp") {
            measures.set(measures.get() + 1);
            if measures.get() == 2 {
                fs::rename(&f.destination, &away)?;
            }
        }
        Ok(u64::MAX)
    };
    let result = Backup::new(&f.vault, f.clock.as_ref()).run_observed(
        Uuid::new_v4(),
        &req,
        &CodecRegistry::default(),
        &AtomicBool::new(false),
        &mut |_| Ok(()),
        measured,
    );
    assert_eq!(result.unwrap_err().code, "io.unreadable");
    assert!(away.is_dir());
    assert!(!f.destination.exists());
}
