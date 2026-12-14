use std::{fs, num::NonZeroUsize, path::PathBuf, process::Command, sync::mpsc, time::Duration};

use serde_json::Value;

use super::{Fixture, add_images, assert_no_staging, request, workspace_request};
use crate::{
    common::{
        clock::{Clock, TestClock},
        error::AppError,
        file_ops::{Fault, with_faults},
    },
    foundation::n1_vault::{
        opening::vault_open,
        package::{CodecRegistry, ModuleRecords, PackageCodec, PackageSelection},
        rebuild::{folder::rebuild_folder, vault_rebuild_folder},
    },
};

const RENAME: &str = "rebuild.rename_tmp";
const COPY_CHUNK: &str = "rebuild.copy_chunk";

// Nghiệm thu P-A17, ca 12: lỗi chạm lần ghi đích sau khi đã chép một khối,
// và lỗi đổi tên chạm lúc bộ tệp đã xác thực.
#[test]
fn preserves_the_empty_destination_and_source_on_file_faults() {
    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("new");
    let (vault, _) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();
    let expected = add_images(&vault);
    let codecs = CodecRegistry::default();
    let cases = [
        (
            COPY_CHUNK,
            2,
            1,
            Fault::DiskFull { bytes_written: 1 },
            "io.disk_full",
        ),
        (COPY_CHUNK, 2, 5, Fault::SharingViolation, "op.timeout"),
        (
            RENAME,
            1,
            1,
            Fault::DiskFull { bytes_written: 0 },
            "io.disk_full",
        ),
    ];
    for (point, first, attempts, fault, expected_code) in cases {
        let schedule: Vec<_> = (first..first + attempts)
            .map(|at| (point, NonZeroUsize::new(at).unwrap(), fault.clone()))
            .collect();
        let clock = TestClock::new(1);
        let (result, visits) = with_faults(&schedule, || {
            rebuild_folder(&vault, &request(&destination), &codecs, &clock)
        })
        .unwrap();
        assert_eq!(visits[point], first + attempts - 1);
        let error = result.err().unwrap();
        assert_eq!(error.code, expected_code);
        if expected_code == "op.timeout" {
            let details: Value = serde_json::from_str(error.detail.as_deref().unwrap()).unwrap();
            assert_eq!(details["reason"], "share_violation");
            assert_eq!(clock.monotonic_elapsed(), Duration::from_secs(3));
        }
        assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
        assert_no_staging(&fixture.0);
        assert_no_staging(vault.directory());
        for (hash, bytes) in &expected {
            let (_, mut source) = vault.read_asset(hash).unwrap();
            let mut stored = Vec::new();
            std::io::Read::read_to_end(&mut source, &mut stored).unwrap();
            assert_eq!(&stored, bytes);
        }
    }
    assert!(vault_rebuild_folder(&vault, &request(&destination), &codecs).is_ok());
}

struct PauseCapture {
    started: mpsc::SyncSender<()>,
    resume: std::sync::Mutex<mpsc::Receiver<()>>,
}

impl PackageCodec for PauseCapture {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        _workspace: &rusqlite::Connection,
        _selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        self.started.send(()).unwrap();
        self.resume
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(30))
            .unwrap();
        Ok(ModuleRecords::default())
    }
}

struct StopCapture;

impl PackageCodec for StopCapture {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        _workspace: &rusqlite::Connection,
        _selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        // Tiến trình dừng sau khi hai vùng dựng đã được tạo, không chạy Drop.
        std::process::exit(71)
    }
}

#[test]
fn retry_cleans_the_abandoned_folder_staging() {
    const CHILD_ROOT: &str = "LILIKAN_TEST_ABANDONED_FOLDER_STAGE";
    if let Some(root) = std::env::var_os(CHILD_ROOT) {
        let root = PathBuf::from(root);
        let (vault, _) = vault_open(workspace_request(&root, "workspace", None)).unwrap();
        let mut codecs = CodecRegistry::default();
        codecs.register(&StopCapture).unwrap();
        vault_rebuild_folder(&vault, &request(&root.join("new")), &codecs).unwrap();
        panic!("Capture did not stop the child process");
    }

    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("new");
    let (vault, _) =
        vault_open(workspace_request(&fixture.0, "workspace", Some(&original))).unwrap();
    let workspace = vault.directory().to_owned();
    drop(vault);
    let test = format!(
        "{}::retry_cleans_the_abandoned_folder_staging",
        module_path!().split_once("::").unwrap().1
    );
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test])
        .env(CHILD_ROOT, &fixture.0)
        .output()
        .unwrap();
    assert_eq!(child.status.code(), Some(71), "{:?}", child);
    for directory in [&fixture.0, &workspace] {
        assert!(fs::read_dir(directory).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".tmp-")
        }));
    }
    assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
    // Một vùng dựng ở khóa đích khác không thuộc lần chạy này.
    let unrelated = fixture.folder(".tmp-unrelated");
    fs::write(unrelated.join("keep"), b"untouched").unwrap();
    let (vault, _) = vault_open(workspace_request(&fixture.0, "workspace", None)).unwrap();
    vault_rebuild_folder(&vault, &request(&destination), &CodecRegistry::default()).unwrap();
    assert_eq!(fs::read(unrelated.join("keep")).unwrap(), b"untouched");
    fs::remove_dir_all(unrelated).unwrap();
    assert_no_staging(&fixture.0);
    assert_no_staging(&workspace);
}

// Nghiệm thu P-A17, ca 13: A giữ khóa thật sau khi vùng tạm đã có, B chạy tiến trình riêng.
#[test]
fn excludes_another_process_before_it_stages_the_same_destination() {
    const CHILD_ROOT: &str = "LILIKAN_REBUILD_FOLDER_TEST_ROOT";
    if let Some(path) = std::env::var_os(CHILD_ROOT) {
        let root = PathBuf::from(path);
        let destination = root.join("new");
        let (vault, _) =
            vault_open(workspace_request(&root, "second", Some(&root.join("old")))).unwrap();
        let error = vault_rebuild_folder(&vault, &request(&destination), &CodecRegistry::default())
            .err()
            .unwrap();
        assert_eq!(error.code, "vault.locked");
        assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
        fs::write(root.join("child-verified"), b"vault.locked").unwrap();
        return;
    }

    let fixture = Fixture::new();
    let original = fixture.folder("old");
    let destination = fixture.folder("new");
    let (vault, _) = vault_open(workspace_request(&fixture.0, "first", Some(&original))).unwrap();
    let (started, ready) = mpsc::sync_channel(0);
    let (resume, paused) = mpsc::channel();
    let pause = PauseCapture {
        started,
        resume: std::sync::Mutex::new(paused),
    };
    let mut codecs = CodecRegistry::default();
    codecs.register(&pause).unwrap();
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| vault_rebuild_folder(&vault, &request(&destination), &codecs));
        ready.recv_timeout(Duration::from_secs(30)).unwrap();
        let staging_count = || {
            fs::read_dir(&fixture.0)
                .unwrap()
                .filter(|entry| {
                    entry
                        .as_ref()
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".tmp-")
                })
                .count()
        };
        assert_eq!(staging_count(), 1);
        let path = concat!(
            module_path!(),
            "::excludes_another_process_before_it_stages_the_same_destination",
        );
        // Bộ chạy thử bỏ tên crate ở đầu đường dẫn.
        let name = path.split_once("::").unwrap().1;
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name])
            .env(CHILD_ROOT, &fixture.0)
            .output();
        assert_eq!(staging_count(), 1);
        resume.send(()).unwrap();
        worker.join().unwrap().unwrap();
        let result = result.unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert_eq!(
            fs::read(fixture.0.join("child-verified")).unwrap(),
            b"vault.locked"
        );
    });
    assert_no_staging(&fixture.0);
}
