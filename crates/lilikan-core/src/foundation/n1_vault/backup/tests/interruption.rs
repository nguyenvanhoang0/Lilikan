use std::process;

use super::*;

const CHILD_WORKSPACE: &str = "LILIKAN_A16_INTERRUPTED_WORKSPACE";
const CHILD_DESTINATION: &str = "LILIKAN_A16_INTERRUPTED_DESTINATION";
const CHILD_JOB: &str = "LILIKAN_A16_INTERRUPTED_JOB";
const INTERRUPTED: i32 = 42;

fn interrupted_child(name: &str, workspace: &Path, dest: &Path, job: Uuid) {
    let output = child_test(module_path!(), name)
        .env(CHILD_WORKSPACE, workspace)
        .env(CHILD_DESTINATION, dest)
        .env(CHILD_JOB, job.to_string())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(INTERRUPTED),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

fn backup_child(observe: &mut super::super::Observe<'_>) -> bool {
    let Some(workspace) = env::var_os(CHILD_WORKSPACE) else {
        return false;
    };
    let vault = Vault::open(workspace).unwrap();
    let dest = PathBuf::from(env::var_os(CHILD_DESTINATION).unwrap());
    let req = manual(&dest, PackageScope::Library);
    let clock = TestClock::new(100);
    let job = Uuid::parse_str(&env::var(CHILD_JOB).unwrap()).unwrap();
    Backup::new(&vault, &clock)
        .run_observed(
            job,
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            observe,
            |path| fs2::available_space(path),
        )
        .unwrap();
    panic!("Expected interruption before backup completed");
}

// Nghiệm thu P-A16 ca 2: tiến trình dừng sau khi ảnh thứ hai đã flush.
#[test]
fn c02_reopen_removes_stage_after_two_flushed_assets() {
    let mut flushed = 0;
    assert!(!backup_child(&mut |boundary| {
        if matches!(boundary, Boundary::Capture(Phase::AfterAsset)) {
            flushed += 1;
            if flushed == 2 {
                process::exit(INTERRUPTED);
            }
        }
        Ok(())
    }));

    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let root = backup_root(
        &fixture.vault,
        &manual(&fixture.destination, PackageScope::Library),
    );
    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
        clock,
    } = fixture;
    drop(vault);
    let job = Uuid::new_v4();
    let stage = root.join(format!(".tmp-{job}"));
    interrupted_child(
        "c02_reopen_removes_stage_after_two_flushed_assets",
        &workspace,
        &destination,
        job,
    );
    assert_eq!(complete_staged_assets(&stage.join(BACKUP_PACKAGE)), 2);
    let journal_scratch = workspace.join(".tmp-backup-journal.sqlite3");
    assert!(journal_scratch.is_file());

    let reopened = Vault::open(&workspace).unwrap();
    let req = manual(&destination, PackageScope::Library);
    let status = recover(&reopened, &clock, &req).unwrap();
    assert_eq!(coverage(&reopened), [40]);
    assert_eq!(status.generations, [previous]);
    assert!(!stage.exists());
    assert!(!journal_scratch.exists());
}

// Nghiệm thu P-A16 ca 3: ngắt sau đổi tên, trước chỉ dấu và trước hàng độ phủ.
#[test]
fn c03_reopen_reconciles_published_generation_once() {
    assert!(!backup_child(&mut |boundary| {
        if matches!(boundary, Boundary::AfterRename) {
            process::exit(INTERRUPTED);
        }
        Ok(())
    }));

    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let root = backup_root(
        &fixture.vault,
        &manual(&fixture.destination, PackageScope::Library),
    );
    let before = fs::read(root.join("current.json")).unwrap();
    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
        clock,
    } = fixture;
    drop(vault);
    let job = Uuid::new_v4();
    interrupted_child(
        "c03_reopen_reconciles_published_generation_once",
        &workspace,
        &destination,
        job,
    );
    let generation = publications::Generation { number: 2, id: job };
    let published = root.join(generation.name());
    assert_eq!(complete_staged_assets(&published.join(BACKUP_PACKAGE)), 3);
    assert_eq!(fs::read(root.join("current.json")).unwrap(), before);

    for expected in [&[40_i64][..], &[40, 41][..]] {
        let reopened = Vault::open(&workspace).unwrap();
        assert_eq!(coverage(&reopened), expected);
        let req = manual(&destination, PackageScope::Library);
        let status = recover(&reopened, &clock, &req).unwrap();
        assert_eq!(coverage(&reopened), [40, 41]);
        assert_eq!(status.generations.first(), Some(&previous));
        assert_eq!(status.generations.last().unwrap().id, job);
        let pointer: publications::Generation =
            serde_json::from_slice(&fs::read(root.join("current.json")).unwrap()).unwrap();
        assert_eq!(pointer, generation);
    }

    let reopened = Vault::open(&workspace).unwrap();
    let backup = Backup::new(&reopened, clock.as_ref());
    let req = manual(&destination, PackageScope::Library);
    let replayed = backup
        .run(
            job,
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
        .unwrap();
    assert_eq!(replayed.id, job);
    assert_eq!(replayed.directory, published);
    assert_eq!(coverage(&reopened), [40, 41]);
    assert_eq!(backup.status(&req).unwrap().generations.len(), 2);
}

// Nghiệm thu P-A16 vòng 2, P-G59: lỗi đọc ở thế hệ đã đổi tên hoãn hòa giải và dọn của riêng thế hệ đó.
#[cfg(unix)]
#[test]
fn review_r2_recovery_preserves_new_generation_on_real_permission_error() {
    use std::{num::NonZeroUsize, os::unix::fs::PermissionsExt};

    use crate::common::file_ops::{Fault, with_faults};

    assert!(!backup_child(&mut |boundary| {
        if matches!(boundary, Boundary::AfterRename) {
            process::exit(INTERRUPTED);
        }
        Ok(())
    }));

    let fixture = Fixture::new();
    let req = manual(&fixture.destination, PackageScope::Library);
    let root = backup_root(&fixture.vault, &req);
    let prior: Vec<_> = (37..=41)
        .map(|mark| {
            set_mark(&fixture.vault, mark);
            publish(&fixture, &req)
        })
        .collect();
    set_mark(&fixture.vault, 42);
    let pointer_before = fs::read(root.join("current.json")).unwrap();
    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
        clock,
    } = fixture;
    drop(vault);

    let job = Uuid::new_v4();
    interrupted_child(
        "review_r2_recovery_preserves_new_generation_on_real_permission_error",
        &workspace,
        &destination,
        job,
    );
    let sixth = root.join(publications::Generation { number: 6, id: job }.name());
    assert!(open_package(&sixth.join(BACKUP_PACKAGE), &CodecRegistry::default()).is_ok());
    let manifest = sixth.join(BACKUP_PACKAGE).join("manifest.json");
    let access = fs::metadata(&manifest).unwrap().permissions();
    fs::set_permissions(&manifest, fs::Permissions::from_mode(0o000)).unwrap();

    let stage = root.join(format!(".tmp-{}", Uuid::new_v4()));
    fs::create_dir(&stage).unwrap();
    let reopened = Vault::open(&workspace).unwrap();
    let req = manual(&destination, PackageScope::Library);
    let recovered = || recover(&reopened, &clock, &req);
    let result = match fs::File::open(&manifest) {
        Err(error) => {
            assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
            recovered()
        }
        Ok(_) => {
            // Tài khoản root đọc được mode 000. Tiêm lỗi tại chính chỗ mở tệp.
            const OPEN: &str = "package.read_file";
            let before: usize = prior
                .iter()
                .map(|older| {
                    open_package(&older.package_directory(), &CodecRegistry::default())
                        .unwrap()
                        .manifest
                        .files
                        .len()
                        + 1
                })
                .sum();
            let at = NonZeroUsize::new(before + 1).unwrap();
            let (result, visits) =
                with_faults(&[(OPEN, at, Fault::PermissionDenied)], recovered).unwrap();
            assert_eq!(visits.get(OPEN), Some(&at.get()));
            result
        }
    };
    if manifest.is_file() {
        fs::set_permissions(&manifest, access).unwrap();
    }
    assert!(sixth.is_dir(), "Recovery deleted the unreadable generation");
    let status = result.unwrap();
    assert_eq!(status.generations, prior);
    assert_eq!(status.unreadable[0].number, 6);
    assert_eq!(fs::read(root.join("current.json")).unwrap(), pointer_before);
    assert_eq!(coverage(&reopened), [37, 38, 39, 40, 41]);

    for _ in 0..2 {
        let status = recovered().unwrap();
        assert_eq!(status.generations.len(), 5);
        assert_eq!(status.generations.last().unwrap().id, job);
        assert_eq!(status.coverage.unwrap().commit_seq, 42);
        assert_eq!(coverage(&reopened), [37, 38, 39, 40, 41, 42]);
        assert!(!stage.exists());
        assert!(prior.last().unwrap().directory.is_dir());
        assert!(!prior.first().unwrap().directory.exists());
    }
}
