//! Phép kiểm tệp chỉ mục lúc mở và ở nền (P-C36).

use std::{
    cell::RefCell,
    fs,
    sync::{Arc, atomic::AtomicBool},
};

use rusqlite::Connection;

use super::{
    super::{DbFile, Vault},
    TempDir,
};
use crate::common::error::AppError;

thread_local! {
    static ON_STEP: RefCell<Option<Box<dyn FnMut()>>> = const { RefCell::new(None) };
}

/// Gọi `observe` mỗi lần phép kiểm đủ trên luồng này xem cờ hủy, trước khi đọc cờ.
pub(in crate::foundation) fn on_index_check_step(observe: impl FnMut() + 'static) {
    ON_STEP.set(Some(Box::new(observe)));
}

pub(in crate::foundation::n1_vault::storage) fn observe_step() {
    ON_STEP.with_borrow_mut(|observe| {
        if let Some(observe) = observe {
            observe();
        }
    });
}

fn garbage_file_error(directory: &std::path::Path) -> AppError {
    let path = directory.join("other.sqlite3");
    fs::write(&path, [0xA5; 4096]).unwrap();
    let error = Connection::open(&path)
        .unwrap()
        .query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))
        .unwrap_err();
    error.into()
}

// Nghiệm thu P-C36 bất biến 2: tệp khác hỏng trong lúc đọc chỉ mục thì không quy cho chỉ mục.
#[test]
fn another_corrupt_file_does_not_condemn_the_index() {
    let directory = TempDir::new();
    let vault = Vault::open(directory.0.join("workspace")).unwrap();
    assert!(vault.index_needs_check());

    let error = vault
        .read_index(|_| Err::<(), _>(garbage_file_error(&directory.0)))
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    let error = vault
        .read(DbFile::Index, |_| {
            Err::<(), _>(garbage_file_error(&directory.0))
        })
        .unwrap_err();
    assert_eq!(error.code, "io.unreadable");

    assert!(vault.read_index(|_| Ok(())).unwrap().is_some());
    assert!(vault.index_needs_check());
    vault
        .check_index(&Arc::new(AtomicBool::new(false)))
        .unwrap();
    assert!(!vault.index_needs_check());
    assert!(vault.read_index(|_| Ok(())).unwrap().is_some());
}
