use std::cell::RefCell;
use std::num::NonZeroU32;
use std::sync::{
    Arc, Mutex, TryLockError,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread;

use rusqlite::params;

use crate::foundation::n1_vault::storage::{DbFile, Vault};
use crate::foundation::n5_search::{SearchIndex, run_search_index, search_status};

use super::support::{block_database_write, event_head};
use super::{NOW, WAIT, Workspace, save};

const LIMIT: NonZeroU32 = NonZeroU32::new(100).unwrap();
const EVENT_COUNT: i64 = 250;
const SAVED_WHILE_BLOCKED: [&str; 3] = ["cánh đồng", "con đường", "bến đò"];

type Observation = (i64, bool);
type Observer = Box<dyn FnMut()>;

thread_local! {
    static BATCH_OBSERVER: RefCell<Option<Observer>> = RefCell::new(None);
    static BATCH_WAIT: RefCell<Option<mpsc::Sender<()>>> = const { RefCell::new(None) };
}

pub(in crate::foundation::n5_search) fn observe_batch() {
    BATCH_OBSERVER.with_borrow_mut(|observer| {
        if let Some(observer) = observer {
            observer();
        }
    });
}

pub(in crate::foundation::n5_search) fn observe_batch_wait(lock: &Mutex<()>) {
    if let Some(queued) = BATCH_WAIT.with(|wait| wait.borrow_mut().take()) {
        assert!(matches!(lock.try_lock(), Err(TryLockError::WouldBlock)));
        queued.send(()).unwrap();
    }
}

// Ca 7 · Đỏ trên mã cũ: gọi một lượt chỉ xử lý tới con trỏ 100.
#[test]
fn drains_three_batches_while_an_editor_saves() {
    let workspace = Workspace::new();
    let observations = Arc::new(Mutex::new(Vec::new()));
    let cancel = Arc::new(AtomicBool::new(false));
    run_blocked(&workspace, &observations, &cancel, false).unwrap();

    assert_eq!(
        *observations.lock().unwrap(),
        [(100, true), (200, true), (250, false)]
    );
    assert!(workspace.query(SAVED_WHILE_BLOCKED[0]).is_empty());
    assert!(workspace.query(SAVED_WHILE_BLOCKED[1]).is_empty());
    assert_eq!(workspace.query(SAVED_WHILE_BLOCKED[2]).len(), 1);

    // Ca kề bên · Đã nghỉ, bên gọi có thể chạy lượt mới khi có sự kiện.
    push_unknown_events(workspace.vault(), 1);
    assert!(search_status(workspace.vault()).unwrap().updating);
    run_search_index(workspace.search(), LIMIT, NOW, &cancel).unwrap();
    assert_eq!(workspace.cursor(), EVENT_COUNT + 1);
    assert!(!search_status(workspace.vault()).unwrap().updating);
}

// Ca 8 · Đỏ trên mã cũ: cờ hủy bật tại biên lô, nhưng lượt chạy không trả op.cancelled.
#[test]
fn cancels_at_first_batch_boundary_and_resumes_from_its_cursor() {
    let workspace = Workspace::new();
    let observations = Arc::new(Mutex::new(Vec::new()));
    let cancel = Arc::new(AtomicBool::new(false));
    let result = run_blocked(&workspace, &observations, &cancel, true);
    assert_eq!(*observations.lock().unwrap(), [(100, true)]);
    assert_eq!(workspace.cursor(), 100);
    assert_eq!(result.unwrap_err().code, "op.cancelled");

    cancel.store(false, Ordering::Relaxed);
    observations.lock().unwrap().clear();
    install_observer(&workspace, &observations, &cancel, false);
    let result = run_search_index(workspace.search(), LIMIT, NOW, &cancel);
    BATCH_OBSERVER.with(|observer| observer.borrow_mut().take());
    result.unwrap();
    assert_eq!(*observations.lock().unwrap(), [(200, true), (250, false)]);
}

// Nghiệm thu P-C11 B1: Hủy sau khi B đã chạm khóa N5 do A giữ.
#[test]
fn review_round_one_cancelled_waiter_does_not_start_another_batch() {
    assert_cancelled_waiter_keeps_cursor(&SAVED_WHILE_BLOCKED);
}

// Nghiệm thu P-C11 B1 kề bên: Cờ hủy vẫn có hiệu lực nếu A đã xử lý hết việc.
#[test]
fn cancelled_waiter_stops_when_the_other_batch_catches_up() {
    assert_cancelled_waiter_keeps_cursor(&SAVED_WHILE_BLOCKED[..1]);
}

fn assert_cancelled_waiter_keeps_cursor(texts: &[&str]) {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    workspace.update();
    let before = workspace.cursor();
    for text in texts {
        save(&editor, target, text);
    }
    let vault = workspace.vault();
    let head = event_head(vault);
    let cancel = Arc::new(AtomicBool::new(false));
    let limit = NonZeroU32::MIN;
    let search = workspace.search();
    let waiter_index = SearchIndex::for_vault(vault).unwrap();
    thread::scope(|scope| {
        let (result, waiter) = block_database_write(
            &workspace,
            DbFile::Index,
            || super::super::update_search_index(search, limit, NOW),
            |_| {
                let (signal, queued) = mpsc::channel();
                let cancel = &cancel;
                let waiter = scope.spawn(move || {
                    BATCH_WAIT.with(|wait| wait.replace(Some(signal)));
                    run_search_index(&waiter_index, limit, NOW, cancel)
                });
                queued.recv_timeout(WAIT).unwrap();
                cancel.store(true, Ordering::Relaxed);
                waiter
            },
        );
        result.unwrap();
        assert_eq!(waiter.join().unwrap().unwrap_err().code, "op.cancelled");
    });
    assert_eq!(workspace.cursor(), before + 1);
    let pending = vault.read_core_events("search", LIMIT).unwrap().events;
    assert_eq!(
        pending.iter().map(|event| event.seq).collect::<Vec<_>>(),
        (before + 2..=head).collect::<Vec<_>>()
    );
    cancel.store(false, Ordering::Relaxed);
    run_search_index(search, limit, NOW, &cancel).unwrap();
    assert_eq!(workspace.cursor(), event_head(vault));
    assert_eq!(workspace.query(texts.last().unwrap()).len(), 1);
}

#[test]
fn respects_pause_and_keeps_allocated_head_after_pruning() {
    let workspace = Workspace::new();
    workspace.update();
    let vault = workspace.vault();
    let cancel = Arc::new(AtomicBool::new(false));
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'paused' WHERE consumer_key = 'search'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    push_unknown_events(vault, 3);
    run_search_index(workspace.search(), LIMIT, NOW, &cancel).unwrap();
    assert_eq!(workspace.cursor(), 0);
    assert!(!search_status(vault).unwrap().updating);

    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE event_consumers SET state = 'running' WHERE consumer_key = 'search'",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let keep_ms: i64 = env!("LILIKAN_EVENT_RETENTION_MS").parse().unwrap();
    assert_eq!(vault.prune_core_events(NOW + keep_ms + 1).unwrap(), 3);
    assert_eq!(event_head(vault), 3);
    assert!(search_status(vault).unwrap().updating);
    run_search_index(workspace.search(), LIMIT, NOW, &cancel).unwrap();
    assert_eq!(workspace.cursor(), 3);
    assert!(!search_status(vault).unwrap().updating);
    push_unknown_events(vault, 1);
    run_search_index(workspace.search(), LIMIT, NOW, &cancel).unwrap();
    assert_eq!(workspace.cursor(), 4);
}

fn run_blocked(
    workspace: &Workspace,
    observations: &Arc<Mutex<Vec<Observation>>>,
    cancel: &Arc<AtomicBool>,
    cancel_after_batch: bool,
) -> Result<(), crate::common::error::AppError> {
    workspace.update();
    assert_eq!(workspace.cursor(), 0);
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    let vault = workspace.vault();
    let before_saves = EVENT_COUNT - SAVED_WHILE_BLOCKED.len() as i64;
    push_unknown_events(vault, before_saves - 1);
    assert_eq!(event_head(vault), before_saves);
    let (result, _) = block_database_write(
        workspace,
        DbFile::Index,
        || {
            install_observer(workspace, observations, cancel, cancel_after_batch);
            run_search_index(workspace.search(), LIMIT, NOW, cancel)
        },
        |_| {
            assert_eq!(workspace.cursor(), 0);
            assert!(search_status(vault).unwrap().updating);
            for text in SAVED_WHILE_BLOCKED {
                save(&editor, target, text);
            }
            assert_eq!(event_head(vault), EVENT_COUNT);
        },
    );
    result
}

fn install_observer(
    workspace: &Workspace,
    observations: &Arc<Mutex<Vec<Observation>>>,
    cancel: &Arc<AtomicBool>,
    cancel_after_batch: bool,
) {
    let vault = Vault::open(&workspace.directory).unwrap();
    let observations = Arc::clone(observations);
    let cancel = Arc::clone(cancel);
    BATCH_OBSERVER.with(|observer| {
        observer.replace(Some(Box::new(move || {
            let (_, cursor) = vault
                .read(DbFile::Workspace, super::super::index::consumer_state)
                .unwrap()
                .unwrap();
            observations
                .lock()
                .unwrap()
                .push((cursor, search_status(&vault).unwrap().updating));
            if cancel_after_batch {
                cancel.store(true, Ordering::Relaxed);
            }
        })));
    });
}

fn push_unknown_events(vault: &Vault, count: i64) {
    vault
        .write(DbFile::Workspace, |tx| {
            let mut insert = tx.prepare(
                "INSERT INTO core_events (event_kind, committed_utc_ms) VALUES ('xyz.changed', ?1)",
            )?;
            for _ in 0..count {
                insert.execute(params![NOW])?;
            }
            Ok(())
        })
        .unwrap();
}

thread_local! {
    static BEFORE_COMMIT: RefCell<Option<Observer>> = RefCell::new(None);
}

pub(in crate::foundation::n5_search) fn before_commit() {
    if let Some(mut observe) = BEFORE_COMMIT.take() {
        observe();
    }
}

// Nghiệm thu P-B54 ca 7: hủy sau khi đã ghi đủ dòng trong giao dịch Index.
#[test]
fn b54_cancel_before_incremental_commit() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    workspace.update();
    let cursor = workspace.cursor();
    let snapshot = || {
        workspace
            .vault()
            .read(DbFile::Index, |db| Ok(super::support::index_snapshot(db)))
            .unwrap()
    };
    let before = snapshot();
    save(&editor, target, "Đường mới");
    let (entered, waiting) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let result = thread::scope(|scope| {
        let updating = scope.spawn(|| {
            BEFORE_COMMIT.set(Some(Box::new(move || {
                entered.send(()).unwrap();
                resume.recv_timeout(WAIT).unwrap();
            })));
            run_search_index(workspace.search(), LIMIT, NOW, &cancel)
        });
        waiting.recv_timeout(WAIT).unwrap();
        cancel.store(true, Ordering::Release);
        release.send(()).unwrap();
        updating.join().unwrap()
    });
    assert_eq!(
        snapshot(),
        before,
        "Index published, cursor {}",
        workspace.cursor()
    );
    assert_eq!(workspace.cursor(), cursor);
    assert_eq!(result.unwrap_err().code, "op.cancelled");
}

thread_local! {
    static AFTER_EVENT: RefCell<Option<Observer>> = RefCell::new(None);
}

pub(in crate::foundation::n5_search) fn after_event() {
    AFTER_EVENT.with_borrow_mut(|hook| {
        if let Some(observe) = hook {
            observe();
        }
    });
}

// Nghiệm thu P-B54 ca 7 kề bên: hủy giữa hai sự kiện trước khi mở giao dịch Index.
#[test]
fn b54_cancel_between_events() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let target = workspace.create_doc(&editor, "Bản thảo");
    workspace.update();
    let cursor = workspace.cursor();
    save(&editor, target, "Một");
    save(&editor, target, "Hai");
    let cancel = Arc::new(AtomicBool::new(false));
    let (seen, events) = mpsc::channel();
    let (release, resume) = mpsc::channel();
    let result = thread::scope(|scope| {
        let updating = scope.spawn(|| {
            let mut first = true;
            AFTER_EVENT.set(Some(Box::new(move || {
                seen.send(()).unwrap();
                if first {
                    first = false;
                    resume.recv_timeout(WAIT).unwrap();
                }
            })));
            run_search_index(workspace.search(), LIMIT, NOW, &cancel)
        });
        events.recv_timeout(WAIT).unwrap();
        cancel.store(true, Ordering::Release);
        release.send(()).unwrap();
        updating.join().unwrap()
    });
    assert!(
        events.try_recv().is_err(),
        "processed another event after cancellation"
    );
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(workspace.cursor(), cursor);
}
