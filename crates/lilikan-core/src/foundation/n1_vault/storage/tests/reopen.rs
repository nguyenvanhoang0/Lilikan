//! Nghiệm thu P-A41: điều khiển đúng khoảng từ khi dừng bộ ghi đến khi nhả khóa.

use std::{
    cell::RefCell,
    path::PathBuf,
    sync::{atomic::AtomicBool, mpsc},
    thread,
    time::Duration,
};

use super::super::{VaultSlot, lock_workspace};
use super::{DbFile, TempDir, Uuid, Vault, jobs::*};
use crate::foundation::n1_vault::jobs::JobPhase;

const WAIT: Duration = Duration::from_secs(30);

struct Gate {
    path: PathBuf,
    joined: Vec<DbFile>,
    stopped: mpsc::Sender<()>,
    proceed: mpsc::Receiver<()>,
    unlocked: mpsc::Sender<()>,
}

thread_local! {
    static CLOSE: RefCell<Option<Gate>> = const { RefCell::new(None) };
    static OPEN: RefCell<Option<mpsc::Sender<()>>> = const { RefCell::new(None) };
}

pub(in crate::foundation::n1_vault::storage) struct BeforeUnlock;
pub(in crate::foundation::n1_vault::storage) struct AfterUnlock;

pub(in crate::foundation::n1_vault::storage) fn writer_joined(file: DbFile) {
    CLOSE.with_borrow_mut(|gate| {
        if let Some(gate) = gate {
            gate.joined.push(file);
        }
    });
}

impl Drop for BeforeUnlock {
    fn drop(&mut self) {
        CLOSE.with_borrow(|gate| {
            if let Some(gate) = gate {
                // Cả hai luồng đã kết thúc nhưng khóa vẫn phải còn.
                assert!(gate.joined.contains(&DbFile::Workspace));
                assert!(gate.joined.contains(&DbFile::Journal));
                assert_eq!(lock_workspace(&gate.path).unwrap_err().code, "vault.locked");
                gate.stopped.send(()).unwrap();
                let _ = gate.proceed.recv_timeout(WAIT);
            }
        });
    }
}

impl Drop for AfterUnlock {
    fn drop(&mut self) {
        if let Some(gate) = CLOSE.with(RefCell::take) {
            // Mở một mô tả tệp độc lập để chứng minh khóa thực sự đã nhả.
            drop(lock_workspace(&gate.path).unwrap());
            gate.unlocked.send(()).unwrap();
        }
    }
}

pub(in crate::foundation::n1_vault::storage) fn observe_open(slot: &VaultSlot) {
    if let Some(proceed) = OPEN.with(RefCell::take) {
        if slot.try_lock().is_err() {
            proceed.send(()).unwrap();
        } else {
            OPEN.set(Some(proceed));
        }
    }
}

// Nghiệm thu P-A41 ca 2, 5: việc cuối ghi xong, dừng bộ ghi, nhả khóa rồi mở đúng một lần.
#[test]
fn reopens_once_while_the_last_job_handle_is_closing() {
    let directory = TempDir::new();
    let path = directory.0.canonicalize().unwrap();
    let vault = Vault::open(&path).unwrap();
    create_items_table(&vault);
    let id = Uuid::new_v4();
    enqueue(&vault, id);
    let worker = vault.clone();
    let (started, running) = mpsc::channel();
    let (finish, resume) = mpsc::channel();
    let (stopped, joined) = mpsc::channel();
    let (proceed, release) = mpsc::channel();
    let (unlocked, released) = mpsc::channel();
    let job = thread::spawn(move || {
        let status = worker
            .run_job(id, &AtomicBool::new(false), |tx, item| {
                started.send(()).unwrap();
                resume.recv_timeout(WAIT).unwrap();
                record_item(tx, item)?;
                Ok(done(1))
            })
            .unwrap();
        assert_eq!(status.phase, JobPhase::Done);
        assert_eq!(count_items(&worker), 1);
        CLOSE.set(Some(Gate {
            joined: Vec::new(),
            path,
            stopped,
            proceed: release,
            unlocked,
        }));
        drop(worker);
    });
    running.recv_timeout(WAIT).unwrap();
    drop(vault);
    assert_eq!(
        lock_workspace(&directory.0).unwrap_err().code,
        "vault.locked"
    );
    finish.send(()).unwrap();
    joined.recv_timeout(WAIT).unwrap();
    OPEN.set(Some(proceed));
    let result = Vault::open(directory.0.join("."));
    let missed = OPEN.with(RefCell::take).is_some();
    released.recv_timeout(WAIT).unwrap();
    job.join().unwrap();
    let reopened = result.unwrap();
    assert!(!missed, "open missed the closing slot");
    assert_eq!(count_items(&reopened), 1);
    assert_eq!(reopened.job_status(id).unwrap().phase, JobPhase::Done);
}

// Nghiệm thu P-A41 ca 3: mỗi lượt có tên riêng trong nhật ký CI Ubuntu.
// Chỉ chạy đúng hai ca gốc, kiểm cả tên để lọc sai không thể xanh giả.
#[cfg(target_os = "linux")]
mod ubuntu {
    use std::{env, process::Command};

    fn run_pair() {
        const ASSET: &str = "foundation::n1_vault::storage::tests::assets::breakpoint::stops_before_reusing_a_published_file_without_a_row";
        const BACKUP: &str = "foundation::n1_vault::backup::tests::publication_time::reopening_preserves_publication_times";
        let result = Command::new(env::current_exe().unwrap())
            .args(["--exact", ASSET, BACKUP, "--format=pretty"])
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&result.stdout);
        assert!(
            result.status.success()
                && [ASSET, BACKUP]
                    .iter()
                    .all(|name| log.contains(&format!("test {name} ... ok"))),
            "{log}\n{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    macro_rules! iterations {
        ($($name:ident),*) => {$(
            #[test]
            fn $name() { run_pair(); }
        )*};
    }

    iterations!(
        pair_01, pair_02, pair_03, pair_04, pair_05, pair_06, pair_07, pair_08, pair_09, pair_10,
        pair_11, pair_12, pair_13, pair_14, pair_15, pair_16, pair_17, pair_18, pair_19, pair_20,
        pair_21, pair_22, pair_23, pair_24, pair_25, pair_26, pair_27, pair_28, pair_29, pair_30
    );
}
