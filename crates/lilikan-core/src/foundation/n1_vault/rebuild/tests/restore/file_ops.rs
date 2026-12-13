use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    time::Duration,
};

use uuid::Uuid;

use super::{
    AppError, D03, Registry, RestoreFixture, RestoreIdentity, RestoreRegistration, RestoreRegistry,
    RestoreVaultRequest, VerifiedWorkspace, assert_d03, fixture_codecs, vault_backup_restore,
};

// Nghiệm thu P-A17, ca 12. Hai lỗi xảy ra trên lần ghi ảnh vào Workspace thật.
#[test]
fn restores_no_vault_when_destination_write_fails() {
    use crate::{
        common::{
            clock::{Clock, TestClock},
            file_ops::{Fault, with_faults},
        },
        foundation::n1_vault::rebuild::restore::restore_vault,
    };
    use std::num::NonZeroUsize;

    let fixture = RestoreFixture::new("goi-truyen");
    let source_before = fs::read(fixture.source.join("manifest.json")).unwrap();
    const COPY: &str = "rebuild.copy_chunk";
    for (fault, attempts, code) in [
        (Fault::DiskFull { bytes_written: 5 }, 1, "io.disk_full"),
        (Fault::SharingViolation, 5, "op.timeout"),
    ] {
        let clock = TestClock::new(1);
        let faults: Vec<_> = (2..2 + attempts)
            .map(|at| (COPY, NonZeroUsize::new(at).unwrap(), fault.clone()))
            .collect();
        let (result, visits) = with_faults(&faults, || {
            restore_vault(
                &fixture.request(),
                &fixture_codecs(),
                &fixture.registry(),
                &clock,
            )
        })
        .unwrap();
        let error = result.unwrap_err();
        assert_eq!(error.code, code);
        assert_eq!(visits[COPY], attempts + 1);
        if code == "op.timeout" {
            let detail: serde_json::Value =
                serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
            assert_eq!(detail["reason"], "share_violation");
            assert_eq!(clock.monotonic_elapsed().as_millis(), 3000);
        }
        assert_eq!(fixture.registry().registered(), 0);
        assert!(!fixture.stage().exists());
        assert_eq!(
            fs::read(fixture.source.join("manifest.json")).unwrap(),
            source_before
        );
    }
    let result =
        vault_backup_restore(&fixture.request(), &fixture_codecs(), &fixture.registry()).unwrap();
    assert_d03(&fixture.registry().opened(result.vault_id));
}

struct PausePublication<'a> {
    registry: Registry<'a>,
    started: mpsc::SyncSender<PathBuf>,
    resume: mpsc::Receiver<()>,
}

impl RestoreRegistry for PausePublication<'_> {
    fn lookup(&self, identity: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        self.registry.lookup(identity)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        self.registry.reserve(identity)
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        self.started.send(workspace.directory().to_owned()).unwrap();
        self.resume.recv_timeout(Duration::from_secs(30)).unwrap();
        self.registry.publish(workspace)
    }
}

// Nghiệm thu P-A17, ca 13. A giữ bản dựng đã đọc kiểm, B chưa được tạo Workspace tạm.
#[test]
fn excludes_a_second_process_before_it_writes_for_the_same_vault_folder() {
    const CHILD_ROOT: &str = "LILIKAN_TEST_RESTORE_PROCESS_ROOT";
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        let root = PathBuf::from(root);
        let job = Uuid::new_v4();
        let source = Path::new(D03).join("goi-truyen");
        let staging = root.join("staging");
        let result = vault_backup_restore(
            &RestoreVaultRequest {
                job_id: job,
                package_directory: &source,
                vault_folder: &root.join("destination"),
                staging_root: &staging,
            },
            &fixture_codecs(),
            &Registry(&root),
        );
        assert_eq!(result.unwrap_err().code, "vault.locked");
        assert!(!staging.join(job.to_string()).exists());
        assert!(
            Registry(&root)
                .entries()
                .iter()
                .all(|entry| entry.job != job)
        );
        fs::write(root.join("restore-child"), b"vault.locked").unwrap();
        return;
    }

    let fixture = RestoreFixture::new("goi-truyen");
    let (start, ready) = mpsc::sync_channel(0);
    let (resume, pause) = mpsc::channel();
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            vault_backup_restore(
                &fixture.request(),
                &fixture_codecs(),
                &PausePublication {
                    registry: fixture.registry(),
                    started: start,
                    resume: pause,
                },
            )
        });
        let stage = ready.recv_timeout(Duration::from_secs(30)).unwrap();
        assert_eq!(stage, fixture.stage().canonicalize().unwrap());
        assert!(stage.join("workspace.sqlite3").is_file());
        assert_eq!(fixture.registry().registered(), 0);
        let path = concat!(
            module_path!(),
            "::excludes_a_second_process_before_it_writes_for_the_same_vault_folder",
        );
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", path.split_once("::").unwrap().1])
            .env(CHILD_ROOT, &fixture.root.0)
            .output();
        resume.send(()).unwrap();
        let result = worker.join().unwrap().unwrap();
        let output = output.unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        assert_eq!(
            fs::read(fixture.root.0.join("restore-child")).unwrap(),
            b"vault.locked"
        );
        assert_d03(&fixture.registry().opened(result.vault_id));
    });
    assert_eq!(fixture.registry().registered(), 1);
    assert!(!fixture.stage().exists());
}
