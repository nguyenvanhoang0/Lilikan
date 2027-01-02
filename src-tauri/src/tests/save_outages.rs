//! Bảng ca P-G41, phần lưu: mỗi đợt lỗi lưu của một bài để lại đúng một dòng chẩn đoán.

use std::{sync::mpsc, thread, time::Duration};

use lilikan_core::foundation::{n1_vault::storage::DbFile, n6_framework::diagnostics::RunOutcome};

use super::*;

const TITLE: &str = "Bến Gió Lặng";
const TEXT: &str = "Mất ngón út bàn tay trái";
/// Tên luồng của lượt lưu mà `Desk::hang_save` giữ lại.
const HUNG_SAVE: &str = "hung save";

struct Desk {
    app: Harness,
    docs: Vec<Value>,
    /// Mốc làm việc của bài đang giữ quyền sửa, là bài đầu tiên.
    rev: Value,
}

impl Desk {
    fn open(root: &Path, recorder: Recorder, save_limit: Option<Duration>) -> Self {
        let folder = root.join("Kho truyện");
        std::fs::create_dir_all(&folder).unwrap();
        let mut state = AppState::new(
            root.join("data"),
            Box::new(move || Some(folder.clone())),
            Some(recorder),
        );
        if save_limit.is_some() {
            state.save_limit = save_limit;
        }
        let app = Harness::start(state);
        app.open_vault();
        let docs = app.create_story(2).docs;
        let rev = app.open_main(&docs[0])["revision_id"].clone();
        Self { app, docs, rev }
    }

    fn try_save(&self, doc: usize, pane: &str, rev: &Value, text: &str) -> Result<Value, Value> {
        let target = &self.docs[doc];
        self.app.invoke(
            "ed_doc_save",
            json!({ "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
                    "pane_id": pane, "expected_rev": rev, "save_kind": "auto",
                    "content": text_content(text) }),
        )
    }

    fn save(&mut self, text: &str) {
        let saved = self.try_save(0, PANE_ID, &self.rev, text).unwrap();
        self.rev = saved["revision_id"].clone();
    }

    /// Bài đầu đã đổi ở nơi khác.
    fn fail_stale(&self) {
        let error = self
            .try_save(0, PANE_ID, &json!(Uuid::new_v4()), TEXT)
            .unwrap_err();
        assert_eq!(error["code"], "conflict.stale", "{error}");
    }

    /// Khung không giữ quyền sửa của bài.
    fn fail_rights(&self, doc: usize) {
        let error = self.try_save(doc, "side", &self.rev, TEXT).unwrap_err();
        assert_eq!(error["code"], "conflict.edit_rights", "{error}");
    }

    /// Mọi lượt ghi bản làm việc chờ `hold` rồi mới commit; `refuse` thì hủy commit đó.
    fn slow_commits(&self, hold: Duration, refuse: bool) {
        let vault = self.app.state().session().unwrap().vault.clone();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.commit_hook(Some(move || {
                    thread::sleep(hold);
                    refuse
                }))?;
                Ok(())
            })
            // Chính lượt gắn móc cũng đi qua móc.
            .map_or_else(|error| assert!(refuse, "{error:?}"), |()| assert!(!refuse));
    }

    /// Một lượt lưu bắt đầu ở luồng khác rồi đứng lại lúc commit, như khi ổ đĩa treo. Trả về khi lượt đó đã
    /// đứng; `Hung::release` cho nó chạy tiếp và trả kết quả.
    fn hang_save(&self) -> Hung {
        let (entered, wait_entered) = mpsc::channel();
        let (release, held) = mpsc::channel::<()>();
        let vault = self.app.state().session().unwrap().vault.clone();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.commit_hook(Some(move || {
                    // Việc nền của kho cũng ghi bản làm việc. Giữ nhầm lượt đó thì lượt lưu bắt đầu muộn hơn
                    // lúc bộ thử tưởng, nên chỉ giữ lượt ghi trên luồng lưu. Hết người giữ thì không chặn nữa.
                    if thread::current().name() == Some(HUNG_SAVE) {
                        let _ = entered.send(());
                        let _ = held.recv();
                    }
                    false
                }))?;
                Ok(())
            })
            .unwrap();
        // Một lượt ghi khác chen vào trước lượt lưu thì đi qua.
        vault.write(DbFile::Workspace, |_| Ok(())).unwrap();
        let target = &self.docs[0];
        let req = serde_json::from_value(json!({
            "op_id": op(), "context_id": target["context_id"], "doc_id": target["doc_id"],
            "pane_id": PANE_ID, "expected_rev": self.rev, "save_kind": "auto",
            "content": text_content(TEXT),
        }))
        .unwrap();
        let handle = self.app._app.handle().clone();
        let save = thread::Builder::new()
            .name(HUNG_SAVE.into())
            .spawn(move || crate::editor::ed_doc_save(handle.state::<AppState>(), req).is_ok())
            .unwrap();
        wait_entered.recv_timeout(Duration::from_secs(15)).unwrap();
        Hung { release, save }
    }

    fn exit_after_incident(&self) {
        let deadline = Instant::now() + Duration::from_secs(10);
        let state = self.app.state();
        state.finish_incident(RunOutcome::ForcedClose, deadline, |confirmed| {
            assert!(confirmed);
        });
    }

    fn finish(self) {
        self.app.state().close_vault();
        self.app.state().finish_recorder();
    }
}

struct Hung {
    release: mpsc::Sender<()>,
    save: thread::JoinHandle<bool>,
}

impl Hung {
    fn release(self) {
        drop(self.release);
        assert!(self.save.join().unwrap());
    }
}

fn line(kind: &str, code: &str) -> (String, String) {
    (kind.to_owned(), code.to_owned())
}

// Nghiệm thu P-G41 ca 1, 4: năm lượt lỗi trong 40 giây, mã đổi giữa chừng, rồi lưu được: một dòng, mã đầu.
#[test]
fn a_recovered_outage_leaves_one_line_with_its_length() {
    with_recorder(
        "tests::save_outages::a_recovered_outage_leaves_one_line_with_its_length",
        |root, recorder| {
            let mut desk = Desk::open(root, recorder, None);
            desk.save("Mở đầu");
            desk.fail_stale();
            let session = desk.app.state().session().unwrap();
            session.save_outages.age(Duration::from_secs(40));
            for _ in 0..2 {
                desk.fail_stale();
                desk.fail_rights(0);
            }
            desk.save(TEXT);
            // Đã khép: lượt lưu được kế tiếp và lúc đóng kho không thêm dòng.
            desk.save("Mùa đông");
            drop(session);
            desk.finish();
            let lines = failure_lines(root);
            assert_eq!(
                failure_codes(root),
                [line("save_recovered", "conflict.stale")]
            );
            assert!((40_000..60_000).contains(&lines[0].2), "{lines:?}");
        },
    );
}

// Nghiệm thu P-G41 ca 1: lưu được mà chữ không đổi cũng khép đợt; lỗi lần nữa là đợt khác.
#[test]
fn an_unchanged_save_closes_the_outage() {
    with_recorder(
        "tests::save_outages::an_unchanged_save_closes_the_outage",
        |root, recorder| {
            let mut desk = Desk::open(root, recorder, None);
            desk.save(TEXT);
            for _ in 0..2 {
                desk.fail_stale();
                let before = desk.rev.clone();
                desk.save(TEXT);
                assert_eq!(desk.rev, before);
            }
            desk.finish();
            let recovered = line("save_recovered", "conflict.stale");
            assert_eq!(failure_codes(root), [recovered.clone(), recovered]);
        },
    );
}

// Nghiệm thu P-G41 ca 2, 3, 5d, 5e: đóng kho khi hai bài cùng lỗi thì mỗi bài một dòng «chưa qua», kể cả
// bài chỉ lỗi một lượt; thời gian chỉ tính tới lượt lỗi cuối.
#[test]
fn closing_the_vault_reports_each_open_outage_until_its_last_failure() {
    with_recorder(
        "tests::save_outages::closing_the_vault_reports_each_open_outage_until_its_last_failure",
        |root, recorder| {
            let desk = Desk::open(root, recorder, None);
            let started = Instant::now();
            desk.fail_stale();
            thread::sleep(Duration::from_millis(20));
            desk.fail_stale();
            let failing = started.elapsed();
            desk.fail_rights(1);
            // Tác giả đã bỏ phần chưa lưu, app còn mở thêm một lúc.
            thread::sleep(failing + Duration::from_millis(300));
            desk.finish();
            assert_eq!(
                failure_codes(root),
                [
                    line("save_unrecovered", "conflict.stale"),
                    line("save_unrecovered", "conflict.edit_rights"),
                ]
            );
            let lines = failure_lines(root);
            assert!(
                (20..=failing.as_millis() as u64).contains(&lines[0].2),
                "{lines:?}"
            );
            assert_eq!(lines[1].2, 0);
        },
    );
}

// Nghiệm thu P-G41 ca 5b: lưu được nhưng quá hạn mà màn đã báo lỗi thì cũng một dòng. Lõi trả lỗi thì giữ
// mã thật; đang có đợt mở thì giữ mã đầu.
#[test]
fn a_save_that_finishes_too_late_counts_as_an_outage() {
    with_recorder(
        "tests::save_outages::a_save_that_finishes_too_late_counts_as_an_outage",
        |root, recorder| {
            // Mọi lượt lưu được ở ca này đều cố ý quá hạn, nên máy chậm không đổi kết quả.
            let limit = Duration::from_millis(100);
            let hold = limit + Duration::from_millis(50);
            let mut desk = Desk::open(root, recorder, Some(limit));
            desk.slow_commits(hold, false);
            desk.save(TEXT);
            desk.fail_stale();
            desk.save("Mùa đông");
            desk.slow_commits(hold, true);
            let error = desk.try_save(0, PANE_ID, &desk.rev, "Mùa thu").unwrap_err();
            assert_eq!(error["code"], "db.integrity");
            desk.finish();
            assert_eq!(
                failure_codes(root),
                [
                    line("save_recovered", "op.timeout"),
                    line("save_recovered", "conflict.stale"),
                    line("save_unrecovered", "db.integrity"),
                ]
            );
            assert!(failure_lines(root)[0].2 >= 150);
        },
    );
}

// Nghiệm thu P-G41 ca 5b: hạn thật lấy từ `[luu] cho_ket_qua_toi_da`.
#[test]
fn the_save_limit_comes_from_the_defaults() {
    let root = tempfile::tempdir().unwrap();
    let state = AppState::new(root.path().to_path_buf(), Box::new(|| None), None);
    let limit = crate::default_parameter("luu", "cho_ket_qua_toi_da").unwrap();
    assert_eq!(
        state.save_limit.unwrap().as_millis(),
        u128::try_from(limit).unwrap()
    );
}

// Nghiệm thu P-G41 ca 5c: đường đóng dự phòng không đóng kho mà vẫn ghi đợt đang mở, cùng kết cục.
#[test]
fn the_fallback_exit_keeps_the_open_outage() {
    with_recorder(
        "tests::save_outages::the_fallback_exit_keeps_the_open_outage",
        |root, recorder| {
            let desk = Desk::open(root, recorder, None);
            desk.fail_stale();
            desk.exit_after_incident();
            assert_eq!(
                failure_codes(root),
                [line("save_unrecovered", "conflict.stale")]
            );
        },
    );
}

// Nghiệm thu P-G41, bổ sung của TL 31/12: ổ đĩa treo, lượt lưu chưa trả kết quả mà đã quá hạn lúc đóng dự
// phòng thì vẫn một dòng, tính từ lúc lượt đó bắt đầu.
#[test]
fn the_fallback_exit_reports_a_hung_save() {
    with_recorder(
        "tests::save_outages::the_fallback_exit_reports_a_hung_save",
        |root, recorder| {
            let desk = Desk::open(root, recorder, Some(Duration::from_millis(100)));
            let hung = desk.hang_save();
            thread::sleep(Duration::from_millis(150));
            desk.exit_after_incident();
            hung.release();
            assert_eq!(
                failure_codes(root),
                [line("save_unrecovered", "op.timeout")]
            );
            assert!(failure_lines(root)[0].2 >= 150);
        },
    );
}

// Nghiệm thu P-G41, bổ sung của TL 31/12: lượt treo sau một lượt lỗi vẫn thuộc đợt đó, giữ mã đầu; lượt đó
// trả về sau khi kho đã đóng thì không thêm dòng.
#[test]
fn a_hung_save_joins_the_open_outage_when_the_vault_closes() {
    with_recorder(
        "tests::save_outages::a_hung_save_joins_the_open_outage_when_the_vault_closes",
        |root, recorder| {
            let desk = Desk::open(root, recorder, Some(Duration::from_millis(100)));
            desk.fail_stale();
            let hung = desk.hang_save();
            thread::sleep(Duration::from_millis(150));
            let session = desk.app.state().session().unwrap();
            session.save_outages.close();
            hung.release();
            drop(session);
            desk.finish();
            assert_eq!(
                failure_codes(root),
                [line("save_unrecovered", "conflict.stale")]
            );
            assert!(failure_lines(root)[0].2 >= 150);
        },
    );
}

// Kề ca lượt lưu treo: lượt đang chạy mà chưa quá hạn thì đóng dự phòng không tính là lỗi.
#[test]
fn a_save_still_within_its_limit_is_not_an_outage() {
    with_recorder(
        "tests::save_outages::a_save_still_within_its_limit_is_not_an_outage",
        |root, recorder| {
            let desk = Desk::open(root, recorder, Some(Duration::from_secs(600)));
            let hung = desk.hang_save();
            desk.exit_after_incident();
            hung.release();
            assert!(failure_lines(root).is_empty());
        },
    );
}

// Nghiệm thu P-G41 ca 5c, bất biến 1: một lượt lưu đang giữ danh sách thì đường đóng dự phòng bỏ đợt đó
// thay vì chờ, và kết cục vẫn được ghi.
#[test]
fn the_fallback_exit_never_waits_for_a_save() {
    with_recorder(
        "tests::save_outages::the_fallback_exit_never_waits_for_a_save",
        |root, recorder| {
            let desk = Desk::open(root, recorder, None);
            desk.fail_stale();
            let session = desk.app.state().session().unwrap();
            let handle = desk.app._app.handle().clone();
            let (done, finished) = mpsc::channel();
            session.save_outages.while_held(|| {
                thread::spawn(move || {
                    let deadline = Instant::now() + Duration::from_secs(10);
                    handle.state::<AppState>().finish_incident(
                        RunOutcome::ForcedClose,
                        deadline,
                        |confirmed| done.send(confirmed).unwrap(),
                    );
                });
                assert!(finished.recv_timeout(Duration::from_secs(20)).unwrap());
            });
            assert!(failure_lines(root).is_empty());
        },
    );
}

// Nghiệm thu P-G41 ca 7: không mở được tệp chẩn đoán thì vẫn lưu lại được và đóng như thường.
#[test]
fn an_unwritable_log_does_not_disturb_saving() {
    let test = "tests::save_outages::an_unwritable_log_does_not_disturb_saving";
    with_recorder(test, |root, recorder| {
        // Bộ ghi đã ngừng: tay cầm của phiên kho không còn nơi gửi.
        recorder.shutdown();
        let folder = root.join("Kho truyện");
        std::fs::create_dir_all(&folder).unwrap();
        let app = Harness::with_picker(&root.join("data"), Some(folder));
        app.open_vault();
        let docs = app.create_story(1).docs;
        let rev = app.open_main(&docs[0])["revision_id"].clone();
        let mut desk = Desk { app, docs, rev };
        desk.fail_stale();
        desk.save(TEXT);
        desk.fail_stale();
        desk.finish();
        assert!(failure_lines(root).is_empty());
    });
}

// Nghiệm thu P-F77 ca 8o: bộ ghi đang chạy thật mà tệp chẩn đoán bị khóa rồi từ chối ghi. Mọi lượt lưu xong khi
// khóa còn giữ, nên lượt lưu không chờ bộ ghi.
#[test]
fn a_log_that_refuses_writes_does_not_delay_saving() {
    with_recorder(
        "tests::save_outages::a_log_that_refuses_writes_does_not_delay_saving",
        |root, recorder| {
            let mut desk = Desk::open(root, recorder, None);
            let log =
                rusqlite::Connection::open(root.join("machine/diagnostics/diagnostics.sqlite3"))
                    .unwrap();
            log.busy_timeout(Duration::from_secs(15)).unwrap();
            log.execute_batch(
                "BEGIN EXCLUSIVE;
                 CREATE TRIGGER refuse_samples BEFORE INSERT ON diag_samples
                 BEGIN SELECT RAISE(ABORT, 'refused'); END;",
            )
            .unwrap();
            for text in [TEXT, "Mùa đông"] {
                desk.fail_stale();
                desk.save(text);
            }
            log.execute_batch("COMMIT").unwrap();
            desk.fail_stale();
            desk.save("Mùa xuân");
            let reopened = desk.app.open_main(&desk.docs[0]);
            assert_eq!(reopened["revision_id"], desk.rev);
            desk.finish();
            assert!(failure_lines(root).is_empty());
        },
    );
}

// Nghiệm thu P-G41 ca 8: tệp chẩn đoán không có chữ, tên Truyện, ID hay đường dẫn.
#[test]
fn the_log_holds_nothing_from_the_story() {
    with_recorder(
        "tests::save_outages::the_log_holds_nothing_from_the_story",
        |root, recorder| {
            let mut desk = Desk::open(root, recorder, None);
            let story = desk.app.create_story(1).id;
            desk.app.call(
                "lib_story_update",
                json!({ "op_id": op(), "story_id": story, "title": TITLE }),
            );
            desk.fail_stale();
            desk.save(TEXT);
            desk.fail_stale();
            desk.fail_rights(1);
            let docs = desk.docs.clone();
            desk.finish();
            assert_eq!(failure_lines(root).len(), 3);

            let mut bytes = Vec::new();
            for directory in ["machine", "machine/diagnostics"] {
                for entry in std::fs::read_dir(root.join(directory)).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_file() {
                        bytes.extend(std::fs::read(path).unwrap());
                    }
                }
            }
            let holds = |needle: &[u8]| bytes.windows(needle.len()).any(|part| part == needle);
            assert!(holds(b"save_unrecovered"));
            for text in [TITLE, TEXT, "Kho truyện", root.to_str().unwrap()] {
                assert!(!holds(text.as_bytes()), "{text}");
            }
            let targets = docs
                .iter()
                .flat_map(|doc| [&doc["doc_id"], &doc["context_id"]]);
            for id in targets.chain([&story]) {
                let id: Uuid = serde_json::from_value(id.clone()).unwrap();
                assert!(!holds(id.as_bytes()));
                assert!(!holds(id.to_string().as_bytes()));
            }
        },
    );
}
