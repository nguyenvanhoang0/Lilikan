use std::io::ErrorKind;
use std::num::NonZeroUsize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use super::{
    DbFile, TempDir, Vault, create_test_write_table, insert_test_row, mark, seed, seeded_rows,
    test_row_count, workspace_commit_seq,
};
use crate::common::{
    breakpoint::{breakpoint, is_breakpoint, with_breakpoints},
    clock::TestClock,
};

const CHILD_DIR: &str = "LILIKAN_TEST_WORKSPACE_MARK_DIRECTORY";
const CHILD_POINT: &str = "LILIKAN_TEST_WORKSPACE_MARK_POINT";
const READY_FILE: &str = "workspace-mark-ready";

// Nghiệm thu P-A22, ca 7: ngắt sau ghi, hoàn tác và dùng lại kết nối.
#[test]
fn panic_rolls_back_and_the_reused_writer_advances_once() {
    const POINT: &str = "vault.workspace_test_after_row";
    const INTERRUPTED: &str = "workspace test interrupted after writing";
    let directory = TempDir::with_vault();
    let vault = Vault::open_with_clock(&directory.0, Arc::new(TestClock::new(1))).unwrap();
    create_test_write_table(&vault);
    seed(&vault, 41);
    with_breakpoints(&[(POINT, NonZeroUsize::MIN)], || {
        let panic = catch_unwind(AssertUnwindSafe(|| {
            let _ = vault.write(DbFile::Workspace, |tx| -> Result<(), _> {
                insert_test_row(tx)?;
                let stop = crate::common::breakpoint::hit(POINT).unwrap_err();
                assert!(is_breakpoint(&stop, POINT));
                std::panic::panic_any(INTERRUPTED);
            });
        }));
        assert_eq!(
            panic.unwrap_err().downcast_ref::<&str>(),
            Some(&INTERRUPTED)
        );
    })
    .unwrap();
    assert_eq!((mark(&vault), test_row_count(&vault)), (41, 0));
    vault.write(DbFile::Workspace, insert_test_row).unwrap();
    assert_eq!((mark(&vault), test_row_count(&vault)), (42, 1));
}

// Nghiệm thu P-A22, ca 8: tiến trình chết sau commit và trước khi trả kết quả.
#[test]
fn interruption_after_commit_preserves_both_mark_and_row() {
    interrupted_write("vault.after_workspace_commit", "committed", (42, 1));
}

// Nghiệm thu P-A22, ca 9: đã cập nhật mốc trong giao dịch, ngắt trước commit.
#[test]
fn interruption_before_commit_preserves_neither_mark_nor_row() {
    interrupted_write("vault.before_workspace_commit", "42", (41, 0));
}

fn interrupted_write(point: &'static str, reached: &str, expected: (i64, i64)) {
    if let Some(directory) = env::var_os(CHILD_DIR) {
        let vault =
            Vault::open_with_clock(PathBuf::from(directory), Arc::new(TestClock::new(1))).unwrap();
        let result = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
            vault.write(DbFile::Workspace, insert_test_row)
        });
        panic!("child returned before it was stopped: {result:?}");
    }

    let (directory, vault) = seeded_rows(41);
    drop(vault);
    let (_, module) = module_path!().split_once("::").unwrap();
    let name = if point == "vault.before_workspace_commit" {
        "interruption_before_commit_preserves_neither_mark_nor_row"
    } else {
        "interruption_after_commit_preserves_both_mark_and_row"
    };
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::{name}")])
        .env(CHILD_DIR, &directory.0)
        .env(CHILD_POINT, point)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    let ready = directory.0.join(READY_FILE);
    let signal = loop {
        match fs::read_to_string(&ready) {
            Ok(value) => break value,
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => break error.to_string(),
        }
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            break String::new();
        }
        thread::sleep(Duration::from_millis(10));
    };
    let killed = child.kill();
    let status = child.wait().unwrap();
    assert!(
        killed.is_ok() && !status.success(),
        "child must be killed at {point}"
    );
    let reopened = Vault::open(&directory.0).unwrap();
    let pair = (mark(&reopened), test_row_count(&reopened));
    assert_eq!((signal.as_str(), pair), (reached, expected));
}

pub(in crate::foundation::n1_vault::storage) fn before_workspace_commit(
    tx: &rusqlite::Transaction<'_>,
) -> Result<(), crate::common::error::AppError> {
    breakpoint!("vault.before_workspace_commit", {
        if let Some(directory) = env::var_os(CHILD_DIR)
            && env::var(CHILD_POINT).as_deref() == Ok("vault.before_workspace_commit")
        {
            let observed = workspace_commit_seq(tx).unwrap();
            assert_eq!(
                tx.query_row("SELECT count(*) FROM test_writes", [], |row| row
                    .get::<_, i64>(0))
                    .unwrap(),
                1
            );
            tx.cache_flush().unwrap();
            signal_and_wait(PathBuf::from(directory), &observed.to_string());
        }
    });
    Ok(())
}

pub(in crate::foundation::n1_vault::storage) fn after_workspace_commit()
-> Result<(), crate::common::error::AppError> {
    breakpoint!("vault.after_workspace_commit", {
        if let Some(directory) = env::var_os(CHILD_DIR)
            && env::var(CHILD_POINT).as_deref() == Ok("vault.after_workspace_commit")
        {
            signal_and_wait(PathBuf::from(directory), "committed");
        }
    });
    Ok(())
}

fn signal_and_wait(directory: PathBuf, value: &str) -> ! {
    let temporary = directory.join("workspace-mark-ready.tmp");
    fs::write(&temporary, value).unwrap();
    fs::rename(temporary, directory.join(READY_FILE)).unwrap();
    loop {
        thread::park();
    }
}
