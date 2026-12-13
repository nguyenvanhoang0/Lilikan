use std::process;

use super::*;

// Nghiệm thu P-A16 ca 2: bỏ qua Drop sau khi ảnh thứ hai đã được flush.
#[test]
fn c02_reopen_removes_stage_after_two_flushed_assets() {
    const CHILD_WORKSPACE: &str = "LILIKAN_A16_INTERRUPTED_WORKSPACE";
    const CHILD_DESTINATION: &str = "LILIKAN_A16_INTERRUPTED_DESTINATION";
    const CHILD_JOB: &str = "LILIKAN_A16_INTERRUPTED_JOB";
    const INTERRUPTED: i32 = 42;
    if let Some(workspace) = env::var_os(CHILD_WORKSPACE) {
        let vault = Vault::open(workspace).unwrap();
        let destination = PathBuf::from(env::var_os(CHILD_DESTINATION).unwrap());
        let job = Uuid::parse_str(&env::var(CHILD_JOB).unwrap()).unwrap();
        let stage = destination.join(format!(".tmp-{job}"));
        let _capture = capture_package(
            &vault,
            &request(&destination, job),
            &CodecRegistry::default(),
            || {
                if complete_staged_assets(&stage) == 2 {
                    process::exit(INTERRUPTED);
                }
                false
            },
        )
        .unwrap();
        panic!("Expected stop after two complete assets");
    }

    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
    } = fixture;
    drop(vault);
    let job = Uuid::new_v4();
    let stage = destination.join(format!(".tmp-{job}"));
    let output = child_test(
        module_path!(),
        "c02_reopen_removes_stage_after_two_flushed_assets",
    )
    .env(CHILD_WORKSPACE, &workspace)
    .env(CHILD_DESTINATION, &destination)
    .env(CHILD_JOB, job.to_string())
    .output()
    .unwrap();
    assert_eq!(
        output.status.code(),
        Some(INTERRUPTED),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(complete_staged_assets(&stage), 2);
    let reopened = Vault::open(&workspace).unwrap();
    assert_eq!(coverage(&reopened), [40]);
    assert!(open_package(&previous, &CodecRegistry::default()).is_ok());
    assert!(!stage.exists());
}

// Nghiệm thu P-A16 ca 3: mã cũ có đủ byte 41 ở tên đích mà chưa có độ phủ.
#[test]
fn c03_reopen_reconciles_published_generation_once() {
    const CHILD_WORKSPACE: &str = "LILIKAN_A16_PUBLISHED_WORKSPACE";
    const CHILD_DESTINATION: &str = "LILIKAN_A16_PUBLISHED_DESTINATION";
    const INTERRUPTED: i32 = 43;
    if let Some(workspace) = env::var_os(CHILD_WORKSPACE) {
        let vault = Vault::open(workspace).unwrap();
        let destination = PathBuf::from(env::var_os(CHILD_DESTINATION).unwrap());
        let capture = capture_package(
            &vault,
            &request(&destination, Uuid::new_v4()),
            &CodecRegistry::default(),
            || false,
        )
        .unwrap();
        assert_eq!(capture.manifest.snapshot_commit_seq, 41);
        fs::rename(capture.directory, destination.join("41")).unwrap();
        assert_eq!(coverage(&vault), [40]);
        process::exit(INTERRUPTED);
    }

    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    fixture.add_assets();
    fixture.vault.write(DbFile::Workspace, |tx| {
        tx.execute("INSERT INTO core_events (seq, event_kind, committed_utc_ms) VALUES (41, 'doc.created', 1)", [])?;
        tx.execute("UPDATE workspace_marks SET commit_seq = 41", [])?;
        Ok(())
    }).unwrap();
    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
    } = fixture;
    assert_eq!(coverage(&vault), [40]);
    drop(vault);
    let output = child_test(
        module_path!(),
        "c03_reopen_reconciles_published_generation_once",
    )
    .env(CHILD_WORKSPACE, &workspace)
    .env(CHILD_DESTINATION, &destination)
    .output()
    .unwrap();
    assert_eq!(
        output.status.code(),
        Some(INTERRUPTED),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let published = destination.join("41");
    assert_eq!(complete_staged_assets(&published), 3);
    assert!(open_package(&published, &CodecRegistry::default()).is_ok());
    let first_open = coverage(&Vault::open(&workspace).unwrap());
    let second_open = coverage(&Vault::open(&workspace).unwrap());
    assert!(open_package(&previous, &CodecRegistry::default()).is_ok());
    assert_eq!((first_open, second_open), (vec![40, 41], vec![40, 41]));
}
