//! Ca P-G26: chỉ mục lỗi thì để lại dấu, tự thử lại và không chặn kho.

use std::path::{Path, PathBuf};

use lilikan_core::foundation::n6_framework::diagnostics::{Recorder, RunKind};

use super::*;

const CHILD: &str = "LILIKAN_G26_TEST_CHILD";
/// Khóa của bản ghi cấu trúc trong bảng `_data` của FTS5.
const FTS_STRUCTURE: i64 = 10;

/// Bộ ghi chẩn đoán chỉ mở được một lần mỗi tiến trình, nên ca cần nó chạy trong tiến trình con.
fn in_child(test: &str, body: impl FnOnce()) {
    if std::env::var_os(CHILD).is_some() {
        body();
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("tests::search::faults::{test}")])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && report.contains("1 passed"),
        "{report}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

struct Desk {
    app: Harness,
    vault_id: Value,
    root: PathBuf,
    target: Value,
    rev: Value,
    /// Chương thứ hai, chỉ dùng khi ca cần chữ không đổi trong lúc chỉ mục kẹt.
    other: Value,
}

impl Desk {
    /// Mở kho có hai Chương trên bộ ghi chẩn đoán thật ở `root/machine`.
    fn recorded(root: &Path, refuse_thread: bool) -> Self {
        let recorder = Recorder::start(
            &root.join("machine"),
            Instant::now(),
            true,
            RunKind::Cold,
            "test",
            std::num::NonZeroUsize::new(64).unwrap(),
        );
        assert!(recorder.is_some(), "recorder starts once per process");
        Self::open(root, recorder, refuse_thread)
    }

    fn open(root: &Path, recorder: Option<Recorder>, refuse_thread: bool) -> Self {
        let folder = root.join("Kho truyện");
        std::fs::create_dir_all(&folder).unwrap();
        let state = AppState::new(
            root.join("data"),
            Box::new(move || Some(folder.clone())),
            recorder,
        );
        state
            .refuse_search_thread
            .store(refuse_thread, Ordering::Release);
        let app = Harness::start(state);
        let opened = app.open_vault();
        assert_eq!(opened["status"], "opened");
        let docs = app.create_story(2).docs;
        let (target, other) = (docs[0].clone(), docs[1].clone());
        let rev = app.open_main(&target)["revision_id"].clone();
        Self {
            app,
            vault_id: opened["vault_id"].clone(),
            root: root.to_path_buf(),
            target,
            rev,
            other,
        }
    }

    fn save(&mut self, text: &str) {
        self.rev = save_chapter(&self.app, &self.target, &self.rev, text);
    }

    /// Lưu rồi đợi mọi lượt chỉ mục đã nhận chạy xong, dù kết quả là gì.
    fn save_and_settle(&mut self, text: &str) {
        self.save(text);
        self.settle();
    }

    fn settle(&self) -> usize {
        let probe = self.app.state().session().unwrap().search_probe();
        let start = Instant::now();
        loop {
            let done = probe.completed.load(Ordering::Acquire);
            if done == probe.sent.load(Ordering::Acquire) {
                return done;
            }
            assert!(start.elapsed() < WAIT, "worker did not become idle");
            std::thread::yield_now();
        }
    }

    /// `(updating, stalled)` như màn Tìm kiếm nhận.
    fn status(&self) -> (Value, Value) {
        let status = self.app.call("search_status", json!({}));
        (status["updating"].clone(), status["stalled"].clone())
    }

    fn hits(&self, query: &str) -> usize {
        let result = self.app.call(
            "search_query",
            json!({
                "query": query, "limit": 10, "doc_kinds": ["chapter"],
                "scope": { "kind": "context", "context_id": self.target["context_id"] },
            }),
        );
        result["hits"].as_array().unwrap().len()
    }

    /// Số lượt chỉ mục mà một lượt tìm gây ra.
    fn tries(&self, query: &str) -> usize {
        let before = self.settle();
        self.hits(query);
        self.settle() - before
    }

    /// Mọi lượt ghi chỉ mục lỗi `db.integrity` khi cờ còn bật.
    fn fail_commits(&self) -> Arc<AtomicBool> {
        // Lượt đầu dựng chỉ mục phải xong thì móc mới nằm trên kết nối ghi sẽ dùng về sau.
        self.settle();
        let failing = Arc::new(AtomicBool::new(false));
        let fail = failing.clone();
        let session = self.app.state().session().unwrap();
        session
            .vault
            .write(DbFile::Index, |tx| {
                tx.commit_hook(Some(move || fail.load(Ordering::SeqCst)))?;
                Ok(())
            })
            .unwrap();
        failing
    }

    /// Đóng kho sau khi ghi một năng lực lạ, để lượt mở sau chỉ đọc.
    fn close_as_read_only(&self) {
        let session = self.app.state().session().unwrap();
        session
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_capabilities
                        (capability_key, owner_part, format_version, need_to_write,
                         first_app_version, added_utc_ms)
                     VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        drop(session);
        self.settle();
        self.app.state().close_vault();
    }

    fn index_path(&self) -> PathBuf {
        self.root
            .join("data/vaults")
            .join(self.vault_id.as_str().unwrap())
            .join("index.sqlite3")
    }

    /// Thay bản ghi cấu trúc FTS5 trong tệp chỉ mục và trả bản cũ.
    fn swap_structure(&self, block: &[u8]) -> Vec<u8> {
        let db = rusqlite::Connection::open(self.index_path()).unwrap();
        db.busy_timeout(WAIT).unwrap();
        let old = db
            .query_row(
                "SELECT block FROM search_postings_data WHERE id = ?1",
                [FTS_STRUCTURE],
                |row| row.get(0),
            )
            .unwrap();
        db.execute(
            "UPDATE search_postings_data SET block = ?1 WHERE id = ?2",
            rusqlite::params![block, FTS_STRUCTURE],
        )
        .unwrap();
        old
    }

    /// Đóng kho rồi chốt bộ ghi, trả các mẫu của chỉ mục theo thứ tự ghi.
    fn finish(self) -> Vec<(String, Option<i64>)> {
        self.app.state().close_vault();
        self.app.state().finish_recorder();
        samples(&self.root.join("machine"))
    }
}

fn samples(directory: &Path) -> Vec<(String, Option<i64>)> {
    let db = rusqlite::Connection::open(directory.join("diagnostics/diagnostics.sqlite3")).unwrap();
    let mut rows = db
        .prepare(
            "SELECT result_code, value_ms FROM diag_samples
             WHERE sample_kind = 'search_index' ORDER BY rowid",
        )
        .unwrap();
    rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn flag(value: bool) -> Value {
    json!(value)
}

// Nghiệm thu P-G26 ca 1: mỗi đợt lỗi một dòng mã; lỗi liền nhau cùng mã không thêm dòng.
#[test]
fn each_run_of_failures_leaves_one_coded_line() {
    in_child("each_run_of_failures_leaves_one_coded_line", || {
        let root = tempfile::tempdir().unwrap();
        let mut desk = Desk::recorded(root.path(), false);
        desk.save_and_settle("Bến Gió");
        for _ in 0..2 {
            let good = desk.swap_structure(b"broken");
            desk.save_and_settle("Mùa đông");
            desk.save_and_settle("Mùa hạ");
            desk.swap_structure(&good);
            desk.save_and_settle("Mùa xuân");
            assert_eq!(desk.status().0, flag(false));
        }
        let unreadable = || ("io.unreadable".to_string(), None);
        assert_eq!(desk.finish(), [unreadable(), unreadable()]);
    });
}

// Nghiệm thu P-G26 ca 2, 3: lượt gần nhất lỗi thì `updating` và `stalled` cùng đúng, tìm vẫn ra
// chỉ mục cũ; lượt lưu sau bắt kịp.
#[test]
fn a_failed_run_is_stalled_until_the_next_save_catches_up() {
    let root = tempfile::tempdir().unwrap();
    let mut desk = Desk::open(root.path(), None, false);
    let rev = desk.app.open_main(&desk.other)["revision_id"].clone();
    save_chapter(&desk.app, &desk.other, &rev, "Bến Gió");
    // Mở Chương kia đã chuyển quyền sửa của khung sang nó.
    desk.rev = desk.app.open_main(&desk.target)["revision_id"].clone();
    desk.settle();
    assert_eq!(desk.status().0, flag(false));

    let failing = desk.fail_commits();
    failing.store(true, Ordering::SeqCst);
    desk.save_and_settle("Mùa đông");
    assert_eq!(desk.status(), (flag(true), flag(true)));
    assert_eq!(desk.hits("Bến Gió"), 1);
    desk.settle();

    failing.store(false, Ordering::SeqCst);
    desk.save_and_settle("Mùa xuân");
    assert_eq!(desk.status(), (flag(false), flag(false)));
    assert_eq!((desk.hits("Mùa xuân"), desk.hits("Mùa đông")), (1, 0));
}

// Nghiệm thu P-G26 ca 4: hệ điều hành từ chối tạo luồng thì kho vẫn mở, viết, lưu và đóng được;
// lượt lưu kế và lần mở kho sau thử tạo lại.
#[test]
fn a_refused_thread_does_not_block_the_vault() {
    in_child("a_refused_thread_does_not_block_the_vault", || {
        let root = tempfile::tempdir().unwrap();
        let mut desk = Desk::recorded(root.path(), true);
        let refused = desk.app.state().refuse_search_thread.clone();
        desk.save("Bến Gió");
        assert_eq!(desk.status(), (flag(true), flag(true)));

        refused.store(false, Ordering::Release);
        desk.save_and_settle("Mùa đông");
        assert_eq!(desk.status(), (flag(false), flag(false)));
        assert_eq!(desk.hits("Mùa đông"), 1);

        // Chỉ mục đã đủ mà không có luồng: vẫn báo kẹt, vì chữ sắp lưu sẽ không vào chỉ mục.
        // P-C36: cũng không ai kiểm đủ tệp chỉ mục của lượt mở này, nên còn «đang cập nhật».
        refused.store(true, Ordering::Release);
        desk.app.state().close_vault();
        assert_eq!(desk.app.open_vault()["status"], "opened");
        assert_eq!(desk.status(), (flag(true), flag(true)));

        desk.app.state().close_vault();
        refused.store(false, Ordering::Release);
        assert_eq!(desk.app.open_vault()["status"], "opened");
        desk.settle();
        assert_eq!(desk.status(), (flag(false), flag(false)));

        let refusals = desk.finish();
        assert_eq!(refusals, vec![("internal.bug".to_string(), None); 2]);
    });
}

/// `[tim] thu_lai_chi_muc_ket`.
fn retry_gap() -> Duration {
    let millis = crate::default_parameter("tim", "thu_lai_chi_muc_ket").unwrap();
    Duration::from_millis(millis.try_into().unwrap())
}

// Nghiệm thu P-G26 ca 5, 11: đọc trạng thái không đánh thức luồng; mỗi câu tìm mới thử lại một lần,
// cách lần thử trước đủ lâu.
#[test]
fn each_new_query_retries_once_and_not_too_soon() {
    let root = tempfile::tempdir().unwrap();
    let mut desk = Desk::open(root.path(), None, false);
    let failing = desk.fail_commits();
    failing.store(true, Ordering::SeqCst);
    desk.save_and_settle("Mùa đông");
    let session = desk.app.state().session().unwrap();
    // Màn đọc trạng thái mỗi 250 ms: 60 giây là 240 lượt.
    let before = desk.settle();
    for _ in 0..240 {
        assert_eq!(desk.status(), (flag(true), flag(true)));
    }
    assert_eq!(desk.settle(), before);

    let tries = |queries: [&str; 3]| queries.map(|query| desk.tries(query));
    assert_eq!(tries(["Mùa", "Mùa", "đông"]), [1, 0, 0]);
    let second = Duration::from_secs(1);
    session.age_search_retry(retry_gap() - second);
    assert_eq!(desk.tries("đông"), 0);
    session.age_search_retry(second);
    // Câu cũ, câu cũ thừa khoảng trắng và ô rỗng không phải câu mới. Câu đến quá sớm vẫn còn lượt.
    assert_eq!(tries(["Mùa", " Mùa ", "  "]), [0, 0, 0]);
    assert_eq!(tries(["đông", "đông", "hạ"]), [1, 0, 0]);
    session.age_search_retry(retry_gap());
    assert_eq!(tries(["Mùa", "đông", "hạ"]), [0, 0, 1]);

    // Hết kẹt thì không thử; kẹt lần mới thì câu cũ có lại lượt, vẫn phải đủ khoảng cách.
    failing.store(false, Ordering::SeqCst);
    desk.save_and_settle("Mùa hạ");
    session.age_search_retry(retry_gap() - second);
    assert_eq!(desk.tries("xuân"), 0);
    failing.store(true, Ordering::SeqCst);
    desk.save_and_settle("Mùa xuân");
    assert_eq!(desk.tries("Mùa"), 0);
    session.age_search_retry(second);
    assert_eq!(desk.tries("Mùa"), 1);
}

// Nghiệm thu P-G26 ca 12: lỗi hết sau một phút, tác giả chỉ đọc rồi tìm câu khác thì chỉ mục bắt
// kịp mà không phải lưu hay mở lại app. Chưa có luồng thì lượt đó tạo luồng.
#[test]
fn a_reader_recovers_by_searching_something_else() {
    for refuse_thread in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut desk = Desk::open(root.path(), None, refuse_thread);
        let refused = desk.app.state().refuse_search_thread.clone();
        let failing = (!refuse_thread).then(|| desk.fail_commits());
        if let Some(failing) = &failing {
            failing.store(true, Ordering::SeqCst);
        }
        desk.save("Mùa đông");
        if !refuse_thread {
            desk.settle();
        }
        desk.hits("Bến Gió");
        if !refuse_thread {
            desk.settle();
        }
        assert_eq!(desk.status(), (flag(true), flag(true)));

        if let Some(failing) = &failing {
            failing.store(false, Ordering::SeqCst);
        }
        refused.store(false, Ordering::Release);
        let session = desk.app.state().session().unwrap();
        session.age_search_retry(Duration::from_secs(60));
        desk.hits("Mùa đông");
        desk.settle();
        assert_eq!(desk.status(), (flag(false), flag(false)), "{refuse_thread}");
        assert_eq!(desk.hits("Mùa đông"), 1);
    }
}

// Nghiệm thu P-G26 ca 6: đóng quá hạn để lại `close_slow` kèm thời gian.
#[test]
fn a_slow_close_leaves_its_duration() {
    in_child("a_slow_close_leaves_its_duration", || {
        let root = tempfile::tempdir().unwrap();
        let mut desk = Desk::recorded(root.path(), false);
        desk.settle();
        let limit = crate::default_parameter("tim", "cho_dong_worker_tim").unwrap();
        let hold = Duration::from_millis(limit as u64 + 100);
        let (hit, held) = mpsc::channel();
        let session = desk.app.state().session().unwrap();
        session
            .vault
            .write(DbFile::Index, |tx| {
                tx.commit_hook(Some(move || {
                    let _ = hit.send(());
                    std::thread::sleep(hold);
                    false
                }))?;
                Ok(())
            })
            .unwrap();
        // Lượt ghi gắn móc ở trên cũng đi qua móc khi commit.
        held.recv_timeout(WAIT).unwrap();
        drop(session);
        desk.save("Mùa đông");
        held.recv_timeout(WAIT).unwrap();
        let samples = desk.finish();
        assert_eq!(samples.len(), 1, "{samples:?}");
        assert_eq!(samples[0].0, "close_slow");
        assert!(samples[0].1.unwrap() >= limit, "{samples:?}");
    });
}

// Nghiệm thu P-G26 ca 8: không mở được nhật ký chẩn đoán thì vẫn viết, tìm và đóng như thường.
#[test]
fn an_unwritable_log_changes_nothing_for_the_author() {
    in_child("an_unwritable_log_changes_nothing_for_the_author", || {
        let root = tempfile::tempdir().unwrap();
        let log = root.path().join("machine/diagnostics/diagnostics.sqlite3");
        std::fs::create_dir_all(&log).unwrap();
        let mut desk = Desk::recorded(root.path(), false);
        let failing = desk.fail_commits();
        failing.store(true, Ordering::SeqCst);
        desk.save_and_settle("Mùa đông");
        assert_eq!(desk.status(), (flag(true), flag(true)));
        failing.store(false, Ordering::SeqCst);
        desk.save_and_settle("Mùa xuân");
        assert_eq!(desk.hits("Mùa xuân"), 1);
        desk.app.state().close_vault();
        desk.app.state().finish_recorder();
        assert!(log.is_dir());
    });
}

// Nghiệm thu P-G26 ca 9: lệnh còn giữ phiên kho không giữ bộ ghi mở lúc thoát.
#[test]
fn a_held_session_does_not_keep_the_recorder_open() {
    in_child("a_held_session_does_not_keep_the_recorder_open", || {
        let root = tempfile::tempdir().unwrap();
        let desk = Desk::recorded(root.path(), false);
        let held = desk.app.state().session().unwrap();
        desk.app.state().close_vault();
        let (done, finished) = mpsc::channel();
        std::thread::scope(|scope| {
            let handle = desk.app._app.handle();
            scope.spawn(move || {
                tauri::Manager::state::<AppState>(handle).finish_recorder();
                let _ = done.send(());
            });
            let closed = finished.recv_timeout(WAIT);
            drop(held);
            closed.unwrap();
        });
    });
}

// Nghiệm thu P-G26 ca 10: kho chỉ đọc không có luồng, kẹt khi và chỉ khi chỉ mục chưa đủ.
#[test]
fn a_read_only_vault_is_stalled_only_while_its_index_is_behind() {
    for behind in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let mut desk = Desk::open(root.path(), None, false);
        desk.fail_commits().store(behind, Ordering::SeqCst);
        desk.save_and_settle("Mùa đông");
        desk.close_as_read_only();
        desk.app.open_vault();
        let session = desk.app.state().session().unwrap();
        assert!(session.vault.is_read_only());
        for _ in 0..2 {
            assert_eq!(desk.status(), (flag(behind), flag(behind)));
            desk.hits("Mùa đông");
        }
    }
}

// Nghiệm thu P-G16 Phần 2 ca 5d: kho chỉ đọc mà chỉ mục lùi, khác phiên bản hoặc chưa có mốc đều báo kẹt,
// vẫn tìm được từ phần đang có.
#[test]
fn a_read_only_vault_is_stalled_by_every_kind_of_stale_index() {
    for change in [
        "indexed_seq = indexed_seq - 1",
        "analyzer_version = 1",
        "indexed_seq = NULL",
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut desk = Desk::open(root.path(), None, false);
        desk.save_and_settle("Mùa đông");
        desk.close_as_read_only();
        rusqlite::Connection::open(desk.index_path())
            .unwrap()
            .execute(&format!("UPDATE search_meta SET {change}"), [])
            .unwrap();
        desk.app.open_vault();
        assert!(desk.app.state().session().unwrap().vault.is_read_only());
        assert_eq!(desk.status(), (flag(true), flag(true)), "{change}");
        assert_eq!(desk.hits("Mùa đông"), 1, "{change}");
        assert_eq!(desk.status(), (flag(true), flag(true)), "{change}");
    }
}

/// Độn chỉ mục tới khi phép kiểm đủ dài gấp đôi hạn đóng, để lượt đóng chắc chắn rơi vào giữa.
fn slow_down_index_check(vault: &Vault, limit: Duration) {
    let mut last = 1_000_000;
    let mut rows = 4_000;
    loop {
        let check = vault
            .write(DbFile::Index, |tx| {
                // Hàng không có nguồn: phép kiểm đọc tới, lượt tìm thì không thấy.
                tx.execute(
                    "WITH RECURSIVE
                       word(w) AS (SELECT 1 UNION ALL SELECT w + 1 FROM word WHERE w < 60),
                       filler(body) AS (SELECT group_concat('t' || w, ' ') FROM word),
                       n(i) AS (SELECT ?1 UNION ALL SELECT i + 1 FROM n WHERE i < ?2)
                     INSERT INTO search_postings (rowid, body, body_folded)
                     SELECT i, i || ' ' || body, i || ' ' || body FROM n, filler",
                    [last + 1, last + rows],
                )?;
                Ok(())
            })
            .and_then(|()| {
                vault.read(DbFile::Index, |index| {
                    let start = Instant::now();
                    let checked: String =
                        index.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
                    assert_eq!(checked, "ok");
                    Ok(start.elapsed())
                })
            })
            .unwrap();
        if check > limit * 2 {
            return;
        }
        last += rows;
        rows *= 2;
    }
}

// Nghiệm thu P-C36 ca 4, 6: đóng giữa phép kiểm thì xong trong hạn và không để lại dòng lỗi nào;
// mở lại, không gõ gì, vẫn tìm được ngay và hết «đang cập nhật» khi kiểm xong.
#[test]
fn closing_during_the_index_check_is_quiet_and_the_next_opening_settles() {
    in_child(
        "closing_during_the_index_check_is_quiet_and_the_next_opening_settles",
        || {
            let root = tempfile::tempdir().unwrap();
            let mut desk = Desk::recorded(root.path(), false);
            desk.save_and_settle("Mùa đông");
            let limit = crate::default_parameter("tim", "cho_dong_worker_tim").unwrap();
            let session = desk.app.state().session().unwrap();
            slow_down_index_check(&session.vault, Duration::from_millis(limit as u64));
            drop(session);
            desk.app.state().close_vault();

            desk.app.open_vault();
            assert_eq!(desk.hits("Mùa đông"), 1);
            assert_eq!(desk.status(), (flag(true), flag(false)));
            desk.app.state().close_vault();

            desk.app.open_vault();
            assert_eq!(desk.hits("Mùa đông"), 1);
            desk.settle();
            assert_eq!(desk.status(), (flag(false), flag(false)));
            assert_eq!(desk.hits("Mùa đông"), 1);
            assert_eq!(desk.finish(), []);
        },
    );
}
