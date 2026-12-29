//! Bảng ca P-A92 ở lõi: nhịp theo đồng hồ, giữ thế hệ, và dừng giữa lúc đo.

use super::*;
use crate::common::error::AppError;
use crate::foundation::n1_vault::object_registry::create_object;

const HOUR_MS: i64 = 3_600_000;

/// Ghi một đối tượng của Thư viện mà không đi qua mô-đun: phần nền không phụ thuộc mô-đun.
fn library_object(f: &Fixture, kind: &str) {
    f.vault
        .write(DbFile::Workspace, |tx| {
            let scope: [u8; 16] = tx.query_row(
                "SELECT scope_id FROM scopes WHERE scope_kind='library'",
                [],
                |row| row.get(0),
            )?;
            create_object(tx, Uuid::new_v4(), kind, Some(Uuid::from_bytes(scope)), 1)
        })
        .unwrap();
}

fn request_with(f: &Fixture, policy: BackupPolicy) -> BackupRequest<'_> {
    BackupRequest {
        policy,
        ..manual(&f.destination, PackageScope::Library)
    }
}

/// Thêm ảnh vào Thư viện. `add_assets` đặt lại mốc nên phải đẩy mốc lên, không thì gói cũ coi như còn phủ.
fn change(f: &Fixture) {
    let mark = f.mark();
    f.add_assets();
    set_mark(&f.vault, mark.max(41) + 1);
}

/// Đổi kho để lượt kế tiếp không trùng gói cũ, rồi công bố theo chính sách.
fn publish_changed(f: &Fixture, policy: BackupPolicy) -> BackupGeneration {
    change(f);
    publish(f, &request_with(f, policy))
}

fn is_due(f: &Fixture) -> bool {
    Backup::new(&f.vault, f.clock.as_ref())
        .library_is_due(&f.destination)
        .unwrap()
}

fn on_disk(f: &Fixture) -> usize {
    let root = backup_root(&f.vault, &request_with(f, BackupPolicy::CatchUp));
    fs::read_dir(root)
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().is_dir())
        .count()
}

// Nghiệm thu P-A92 ca 2, 11, 14: kho trống không tới nhịp; một đối tượng ở Thư viện là đủ.
#[test]
fn only_a_vault_with_content_is_due() {
    let f = Fixture::new();
    assert!(!is_due(&f));
    let (_editor, target) = independent_doc(&f.vault);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let id = target.doc_id.0;
            tx.execute("UPDATE docs SET title='' WHERE doc_id=?1", [id.as_bytes()])?;
            Ok(())
        })
        .unwrap();
    assert!(!is_due(&f), "an empty draft is not content");
    library_object(&f, "asset");
    assert!(is_due(&f));
}

// Nghiệm thu P-A92 ca 3, 4, 9, 10.
#[test]
fn the_interval_follows_the_last_publication_even_when_the_clock_moves_back() {
    for policy in [BackupPolicy::CatchUp, BackupPolicy::FullLibrary] {
        let f = Fixture::new();
        f.clock.set_utc_ms(1_000 * HOUR_MS);
        publish_changed(&f, policy);
        assert!(!is_due(&f));
        f.clock.set_utc_ms(1_024 * HOUR_MS - 1);
        assert!(!is_due(&f));
        f.clock.set_utc_ms(1_024 * HOUR_MS);
        assert!(is_due(&f));

        // Lùi đồng hồ: tạo đúng một gói theo giờ mới, rồi theo nhịp như thường.
        f.clock.set_utc_ms(900 * HOUR_MS);
        assert!(is_due(&f));
        publish_changed(&f, BackupPolicy::CatchUp);
        assert!(!is_due(&f));
        f.clock.set_utc_ms(923 * HOUR_MS);
        assert!(!is_due(&f));
        // Đồng hồ trở lại đúng giờ: thêm một gói, không dồn.
        f.clock.set_utc_ms(1_025 * HOUR_MS);
        assert!(is_due(&f));
        publish_changed(&f, BackupPolicy::CatchUp);
        assert!(!is_due(&f));
    }
}

// Ca kề bên của ca 3: chỉ dấu thiếu hay hỏng thì tạo lại, không báo lỗi.
#[test]
fn an_unreadable_pointer_or_publication_makes_the_library_due() {
    let f = Fixture::new();
    let generation = publish_changed(&f, BackupPolicy::CatchUp);
    let root = generation.directory.parent().unwrap();
    for path in [
        root.join("current.json"),
        generation.directory.join("publication.json"),
    ] {
        let saved = fs::read(&path).unwrap();
        assert!(!is_due(&f));
        fs::write(&path, b"{").unwrap();
        assert!(is_due(&f));
        fs::remove_file(&path).unwrap();
        assert!(is_due(&f));
        fs::write(&path, saved).unwrap();
    }
    fs::rename(&generation.directory, root.join("moved")).unwrap();
    assert!(is_due(&f));
    let missing = f.destination.join("missing");
    let error = Backup::new(&f.vault, f.clock.as_ref())
        .library_is_due(&missing)
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
}

// Nghiệm thu P-A92 ca 5: gói tự động dùng lại được cả gói tạo tay.
#[test]
fn an_unchanged_library_reuses_the_last_package() {
    for policy in [BackupPolicy::CatchUp, BackupPolicy::FullLibrary] {
        let f = Fixture::new();
        let first = publish_changed(&f, policy);
        set_mark(&f.vault, 50);
        let again = publish(&f, &request_with(&f, BackupPolicy::CatchUp));
        assert_eq!(again, first);
        assert_eq!(on_disk(&f), 1);
    }
}

// Nghiệm thu P-A92 ca 13: gói tự động và gói tạo tay không đẩy nhau.
#[test]
fn thirty_automatic_and_six_manual_packages_leave_two_and_five() {
    let f = Fixture::new();
    let mut manual_packages = Vec::new();
    let mut automatic = Vec::new();
    for round in 0..6 {
        automatic.extend((0..5).map(|_| publish_changed(&f, BackupPolicy::CatchUp)));
        manual_packages.push(publish_changed(&f, BackupPolicy::FullLibrary));
        assert_eq!(on_disk(&f), 2 + (round + 1).min(5));
    }
    assert!(manual_packages.iter().skip(1).all(|g| g.directory.is_dir()));
    assert!(!manual_packages[0].directory.exists());
    assert!(automatic.iter().rev().take(2).all(|g| g.directory.is_dir()));
    let status = Backup::new(&f.vault, f.clock.as_ref())
        .status(
            &request_with(&f, BackupPolicy::FullLibrary),
            &CodecRegistry::default(),
        )
        .unwrap();
    assert_eq!(status.generations.len(), 7);
}

// Ca kề bên của ca 13: gói hỏng tính vào phần tự động khi mất chính sách, và không đẩy gói lành ra.
#[test]
fn a_damaged_package_never_pushes_out_a_good_one() {
    for keeps_policy in [true, false] {
        let f = Fixture::new();
        let by_hand = publish_changed(&f, BackupPolicy::FullLibrary);
        let good = publish_changed(&f, BackupPolicy::CatchUp);
        let damaged = publish_changed(&f, BackupPolicy::CatchUp);
        fs::write(damaged.package_directory().join("manifest.json"), b"{").unwrap();
        if !keeps_policy {
            fs::write(damaged.directory.join("publication.json"), b"{").unwrap();
        }
        let newest = publish_changed(&f, BackupPolicy::CatchUp);
        assert!(!damaged.directory.exists());
        for kept in [&by_hand, &good, &newest] {
            assert!(kept.directory.is_dir());
        }
    }
}

// Nghiệm thu P-A92 ca 7, 12: hủy lúc đang đo thì dừng ở lô kế, chưa ghi gì ra nơi lưu, gói cũ còn nguyên.
#[test]
fn cancelling_while_measuring_stops_before_anything_is_written() {
    let f = Fixture::new();
    let before = publish_changed(&f, BackupPolicy::CatchUp);
    change(&f);
    let cancel = AtomicBool::new(false);
    let mut measured = 0;
    let error = run_cancellable(&f, &cancel, |boundary| {
        match boundary {
            Boundary::Capture(Phase::AfterMeasuredBatch) => {
                measured += 1;
                cancel.store(true, std::sync::atomic::Ordering::Release);
            }
            Boundary::Capture(Phase::AfterBatch(_)) => panic!("wrote after cancelling"),
            _ => {}
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!((error.code, measured), ("op.cancelled".into(), 1));
    assert_eq!(on_disk(&f), 1);
    assert!(before.directory.is_dir());
}

// Ca kề bên của ca 12: đang đọc kiểm các gói cũ cũng dừng được.
#[test]
fn cancelling_while_checking_old_packages_stops_before_the_next_one() {
    let f = Fixture::new();
    publish_changed(&f, BackupPolicy::CatchUp);
    publish_changed(&f, BackupPolicy::CatchUp);
    change(&f);
    let cancel = AtomicBool::new(false);
    let mut checked = 0;
    let error = run_cancellable(&f, &cancel, |boundary| {
        match boundary {
            Boundary::BeforeVerify => {
                checked += 1;
                cancel.store(true, std::sync::atomic::Ordering::Release);
            }
            Boundary::Capture(_) => panic!("captured after cancelling"),
            _ => {}
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!((error.code, checked), ("op.cancelled".into(), 1));
    assert_eq!(on_disk(&f), 2);
}

fn run_cancellable(
    f: &Fixture,
    cancel: &AtomicBool,
    mut observe: impl FnMut(Boundary<'_>) -> Result<(), AppError>,
) -> Result<BackupGeneration, AppError> {
    Backup::new(&f.vault, f.clock.as_ref()).run_observed(
        Uuid::new_v4(),
        &request_with(f, BackupPolicy::CatchUp),
        &CodecRegistry::default(),
        cancel,
        &mut observe,
        |path| fs2::available_space(path),
    )
}
