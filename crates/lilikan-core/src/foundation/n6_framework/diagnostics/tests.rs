//! Bộ thử ghi nhận chẩn đoán qua giao diện lõi, dùng tệp SQLite thật.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::Connection;
use uuid::Uuid;

use super::*;
use crate::foundation::n1_vault::storage::{DbFile, Vault, open_machine_file};

pub(super) struct TempDir(pub(super) PathBuf);

impl TempDir {
    pub(super) fn new() -> Self {
        Self(std::env::temp_dir().join(Uuid::new_v4().to_string()))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn recorder(directory: &Path) -> Recorder {
    recorder_of(directory, "0.1.0")
}

fn recorder_of(directory: &Path, app_version: &'static str) -> Recorder {
    Recorder::open(
        directory,
        Instant::now(),
        true,
        RunKind::Cold,
        app_version,
        NonZeroUsize::new(8).unwrap(),
        |_| {},
    )
}

fn submit(recorder: &Recorder, id: OpId, observation: DiagObservation) {
    assert!(
        recorder
            .cfg_diag_mark(CfgDiagMarkReq {
                op_id: id,
                observation
            })
            .unwrap()
            .accepted
    );
}

pub(super) fn database(directory: &TempDir) -> Connection {
    Connection::open(report_directory(&directory.0).join("diagnostics.sqlite3")).unwrap()
}

fn full_recorder() -> (Recorder, crossbeam_channel::Receiver<Event>) {
    let (sender, receiver) = bounded(1);
    let recorder = Recorder {
        start: Instant::now(),
        enabled: Arc::new(AtomicBool::new(true)),
        marks: Default::default(),
        finished: AtomicBool::new(false),
        missing: Arc::new(AtomicBool::new(false)),
        sender: Some(Arc::new(sender)),
        worker: None,
    };
    submit(
        &recorder,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::FirstWindow,
        },
    );
    (recorder, receiver)
}

// Nghiệm thu P-B16, ca 11: chờ có chỗ rồi chờ xác nhận của bộ ghi.
#[test]
fn b16_outcome_can_wait_for_space_and_acknowledgement() {
    let (recorder, receiver) = full_recorder();
    let (done, result) = bounded(1);
    thread::scope(|scope| {
        scope.spawn(move || {
            let deadline = Instant::now() + Duration::from_millis(500);
            done.send(recorder.finish_before(RunOutcome::ForcedClose, deadline))
                .unwrap();
        });
        assert_eq!(
            result.recv_timeout(Duration::from_millis(20)),
            Err(crossbeam_channel::RecvTimeoutError::Timeout)
        );

        assert!(matches!(receiver.recv().unwrap(), Event::Ready(..)));
        let Event::Finished(RunOutcome::ForcedClose, Some(receipt)) =
            receiver.recv_timeout(Duration::from_millis(500)).unwrap()
        else {
            panic!("expected forced close notification");
        };
        assert_eq!(
            result.try_recv(),
            Err(crossbeam_channel::TryRecvError::Empty)
        );
        receipt.send(()).unwrap();
        assert!(result.recv_timeout(Duration::from_millis(500)).unwrap());
    });
}

// Nghiệm thu P-B16, ca 10: hàng đầy suốt hạn thì không ghi kết cục.
#[test]
fn b16_outcome_does_not_enter_a_queue_that_stays_full() {
    let (recorder, receiver) = full_recorder();
    let deadline = Instant::now() + Duration::from_millis(20);
    assert!(!recorder.finish_before(RunOutcome::ForcedClose, deadline));
    assert!(Instant::now() >= deadline);
    assert!(matches!(receiver.recv().unwrap(), Event::Ready(..)));
    assert!(receiver.try_recv().is_err());
}

#[test]
fn b16_waiting_for_admission_leaves_only_the_original_receipt_budget() {
    let (recorder, receiver) = full_recorder();
    let (done, result) = bounded(1);
    let deadline = Instant::now() + Duration::from_millis(500);
    thread::scope(|scope| {
        scope.spawn(move || {
            done.send(recorder.finish_before(RunOutcome::ForcedClose, deadline))
                .unwrap();
        });

        // Giữ hàng qua phần lớn hạn. Tới lúc nhận được kết cục, bộ ghi vẫn chưa commit.
        let admission = deadline - Duration::from_millis(150);
        thread::sleep(admission.saturating_duration_since(Instant::now()));
        assert!(matches!(receiver.recv().unwrap(), Event::Ready(..)));
        let Event::Finished(_, Some(receipt)) =
            receiver.recv_timeout(Duration::from_millis(150)).unwrap()
        else {
            panic!("expected a pending outcome");
        };
        assert!(
            !result
                .recv_deadline(deadline + Duration::from_millis(200))
                .unwrap()
        );
        assert!(Instant::now() >= deadline);
        assert!(receipt.try_send(()).is_err());
    });
}

#[test]
fn b16_crash_outcome_is_committed_before_acknowledgement() {
    let directory = TempDir::new();
    let recorder = recorder(&directory.0);
    let deadline = Instant::now() + Duration::from_secs(2);
    assert!(recorder.finish_before(RunOutcome::Crash, deadline));
    let stored: String = database(&directory)
        .query_row("SELECT outcome FROM diag_runs", [], |row| row.get(0))
        .unwrap();
    assert_eq!(stored, "crash");
    recorder.shutdown();
}

#[test]
fn records_one_run_and_keeps_first_window_mark() {
    // Nghiệm thu P-C05: một dòng mỗi tiến trình, giữ lần báo mốc đầu.
    let dir = TempDir::new();
    let recorder = Recorder::start(
        &dir.0,
        Instant::now(),
        true,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::new(8).unwrap(),
    )
    .unwrap();
    assert!(
        Recorder::start(
            &dir.0,
            Instant::now(),
            true,
            RunKind::Warm,
            "0.1.0",
            NonZeroUsize::new(8).unwrap()
        )
        .is_none()
    );
    submit(
        &recorder,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::FirstWindow,
        },
    );
    let after_first = Stamp::now(recorder.start).elapsed_ms;
    assert!(
        !recorder
            .cfg_diag_mark(CfgDiagMarkReq {
                op_id: OpId::new(),
                observation: DiagObservation::Ready {
                    mark: ReadyMark::FirstWindow
                }
            })
            .unwrap()
            .accepted
    );
    for mark in [ReadyMark::LibraryReady, ReadyMark::ResumeEditable] {
        submit(&recorder, OpId::new(), DiagObservation::Ready { mark });
        assert!(
            !recorder
                .cfg_diag_mark(CfgDiagMarkReq {
                    op_id: OpId::new(),
                    observation: DiagObservation::Ready { mark },
                })
                .unwrap()
                .accepted
        );
    }
    recorder.finish(RunOutcome::Clean);
    recorder.shutdown();

    let conn = database(&dir);
    let run = conn
        .query_row("SELECT count(*), max(outcome) FROM diag_runs", [], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })
        .unwrap();
    assert_eq!(run, (1, "clean".into()));
    let (count, mark): (i64, i64) = conn
        .query_row(
            "SELECT count(*), max(value_ms) FROM diag_samples WHERE result_code = 'first_window'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(count, 1);
    assert!((0..=after_first).contains(&mark));
    let (marks, ready_matches): (i64, bool) = conn
        .query_row(
            "SELECT
            (SELECT count(*) FROM diag_samples WHERE sample_kind = 'HP-01'),
            ready_ms = (SELECT value_ms FROM diag_samples WHERE result_code = 'resume_editable')
         FROM diag_runs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((marks, ready_matches), (3, true));
}

#[test]
fn resume_distinguishes_wrong_doc_and_deduplicates_retries() {
    // Nghiệm thu P-C05: mở đúng Doc và sai Doc tạo kết quả khác nhau.
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let first = OpId::new();
    submit(
        &recorder,
        first,
        DiagObservation::Resume {
            sample: ResumeSample {
                entry: ResumeEntry::Manual,
                requested_utc_ms: Stamp::now(recorder.start).utc_ms,
                editable_ms: Some(0),
                first_useful_ms: None,
                result: ResumeResult::RightDocRightPosition,
            },
        },
    );
    submit(
        &recorder,
        first,
        DiagObservation::Resume {
            sample: ResumeSample {
                entry: ResumeEntry::Manual,
                requested_utc_ms: Stamp::now(recorder.start).utc_ms,
                editable_ms: Some(0),
                first_useful_ms: None,
                result: ResumeResult::RightDocRightPosition,
            },
        },
    );
    submit(
        &recorder,
        OpId::new(),
        DiagObservation::Resume {
            sample: ResumeSample {
                entry: ResumeEntry::Manual,
                requested_utc_ms: Stamp::now(recorder.start).utc_ms,
                editable_ms: None,
                first_useful_ms: None,
                result: ResumeResult::WrongDoc,
            },
        },
    );
    recorder.shutdown();
    let conn = database(&dir);
    let mut stmt = conn.prepare(
        "SELECT result_code, value_ms IS NOT NULL FROM diag_samples WHERE sample_kind = 'SD-02' ORDER BY result_code",
    ).unwrap();
    let results = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
        })
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(
        results,
        [
            ("manual.right_doc_right_position".into(), true),
            ("manual.wrong_doc".into(), false)
        ]
    );
}

#[test]
fn f28_diagnostics_live_in_their_own_folder() {
    // Nghiệm thu P-F28 hàng 4: thư mục báo lỗi chỉ có phần chẩn đoán; tệp cũ ở gốc để yên.
    let dir = TempDir::new();
    fs::create_dir_all(dir.0.join("vaults")).unwrap();
    fs::write(dir.0.join("diagnostics.sqlite3"), b"old").unwrap();
    recorder(&dir.0).shutdown();
    let names: Vec<_> = fs::read_dir(dir.0.join("diagnostics"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    assert!(names.contains(&"diagnostics.sqlite3".to_owned()));
    assert!(
        names
            .iter()
            .all(|name| name.starts_with("diagnostics.sqlite3"))
    );
    assert_eq!(fs::read(dir.0.join("diagnostics.sqlite3")).unwrap(), b"old");
}

#[test]
fn rejected_diagnostics_does_not_block_workspace_transactions() {
    // Nghiệm thu P-C05, A10-1 và A10-Q2: lỗi mở chẩn đoán chỉ làm bộ ghi báo thiếu.
    for case in ["corrupt", "foreign_metadata", "newer_format"] {
        let dir = TempDir::new();
        let reports = report_directory(&dir.0);
        fs::create_dir_all(&reports).unwrap();
        let path = reports.join("diagnostics.sqlite3");
        match case {
            "corrupt" => fs::write(&path, b"corrupt").unwrap(),
            "foreign_metadata" => Connection::open(&path)
                .unwrap()
                .execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 7;")
                .unwrap(),
            _ => open_machine_file(&reports, DbFile::Diagnostics)
                .unwrap()
                .pragma_update(None, "user_version", 2)
                .unwrap(),
        }
        let before = fs::read(&path).unwrap();
        let recorder = recorder(&dir.0);
        let missing = Arc::clone(&recorder.missing);
        let vault = Vault::open(dir.0.join("vault")).unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch(
                    "CREATE TABLE test_write (value TEXT); INSERT INTO test_write VALUES ('saved');",
                )?;
                Ok(())
            })
            .unwrap();
        recorder.shutdown();
        assert!(missing.load(Ordering::Relaxed), "{case}");
        assert!(fs::read(&path).unwrap() == before, "{case} changed");
        let saved: String = vault
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row("SELECT value FROM test_write", [], |row| row.get(0))?)
            })
            .unwrap();
        assert_eq!(saved, "saved");
    }
}

#[test]
fn removes_expired_rows_on_next_open() {
    // Nghiệm thu P-C05: dọn dữ liệu quá hạn khi mở bộ ghi lần kế.
    let dir = TempDir::new();
    let first = recorder(&dir.0);
    submit(
        &first,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::LibraryReady,
        },
    );
    first.shutdown();
    {
        let conn = database(&dir);
        conn.execute_batch(
            "UPDATE diag_samples SET recorded_utc_ms = 0; UPDATE diag_runs SET started_utc_ms = 0;",
        )
        .unwrap();
    }
    recorder(&dir.0).shutdown();
    let conn = database(&dir);
    let counts: (i64, i64) = conn
        .query_row(
            "SELECT (SELECT count(*) FROM diag_runs), (SELECT count(*) FROM diag_samples)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(counts, (1, 0));
}

#[test]
fn removes_expired_sample_when_recording_is_enabled_late() {
    // Nghiệm thu P-C05: dọn theo lúc mở SQLite, kể cả khi ghi nhận bật muộn.
    let dir = TempDir::new();
    let first = recorder(&dir.0);
    submit(
        &first,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::LibraryReady,
        },
    );
    first.shutdown();

    let start = Instant::now();
    let day_ms = 24 * 60 * 60 * 1_000;
    let now = Stamp::now(start).utc_ms;
    let started_utc_ms = now - 2 * day_ms;
    database(&dir)
        .execute(
            "UPDATE diag_samples SET recorded_utc_ms = ?1",
            [started_utc_ms - 13 * day_ms],
        )
        .unwrap();
    let recorder = Recorder::open_with_start(
        &dir.0,
        start,
        false,
        RunStart {
            kind: RunKind::Warm,
            app_version: "0.1.0",
            started: Stamp {
                utc_ms: started_utc_ms,
                elapsed_ms: 0,
            },
        },
        NonZeroUsize::MIN,
        |_| {},
    );
    recorder.set_enabled(true);
    submit(
        &recorder,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::FirstWindow,
        },
    );
    recorder.shutdown();

    let conn = database(&dir);
    let old_samples: i64 = conn
        .query_row(
            "SELECT count(*) FROM diag_samples WHERE result_code = 'library_ready'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(old_samples, 0, "a sample aged 15 days at SQLite open");
}

#[test]
fn migration_uses_open_time_and_run_keeps_start_time() {
    // Nghiệm thu P-C05: mở kho mới khi bật muộn có hai mốc lịch riêng.
    let dir = TempDir::new();
    let start = Instant::now();
    let before_open = Stamp::now(start).utc_ms;
    let started_utc_ms = before_open - 2 * 24 * 60 * 60 * 1_000;
    let recorder = Recorder::open_with_start(
        &dir.0,
        start,
        false,
        RunStart {
            kind: RunKind::Warm,
            app_version: "0.1.0",
            started: Stamp {
                utc_ms: started_utc_ms,
                elapsed_ms: 0,
            },
        },
        NonZeroUsize::MIN,
        |_| {},
    );
    recorder.set_enabled(true);
    submit(
        &recorder,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::FirstWindow,
        },
    );
    recorder.shutdown();
    let after_open = Stamp::now(start).utc_ms;

    let (applied, started): (i64, i64) = database(&dir)
        .query_row(
            "SELECT applied_utc_ms, started_utc_ms FROM schema_migrations CROSS JOIN diag_runs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!((before_open..=after_open).contains(&applied));
    assert_eq!(started, started_utc_ms);
}

#[test]
fn checkpoints_follow_the_outcome_batch_in_order() {
    // Nghiệm thu P-B52: tách được chờ hàng đợi, dọn WAL và mở giao dịch của lô kết cục.
    let dir = TempDir::new();
    let (sender, reached) = crossbeam_channel::unbounded();
    let recorder = Recorder::open(
        &dir.0,
        Instant::now(),
        true,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::MIN,
        move |checkpoint| {
            let name = match checkpoint {
                RecorderCheckpoint::BeforeReceive => "before_receive",
                RecorderCheckpoint::BatchReceived => "batch_received",
                RecorderCheckpoint::BeforeBegin => "before_begin",
                RecorderCheckpoint::BeforeOutcomeCommit => "before_outcome_commit",
            };
            let _ = sender.send(name);
        },
    );
    recorder.finish_before(
        RunOutcome::ForcedClose,
        Instant::now() + Duration::from_secs(60),
    );
    recorder.shutdown();
    assert_eq!(
        reached.iter().collect::<Vec<_>>(),
        [
            "before_receive",
            "batch_received",
            "before_begin",
            "before_outcome_commit",
            "before_receive",
        ]
    );
}

#[test]
fn full_queue_drops_and_flags_observation_without_waiting() {
    let (sender, receiver) = bounded(1);
    let dir = TempDir::new();
    let mut recorder = Recorder::open(
        &dir.0,
        Instant::now(),
        false,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::MIN,
        |_| {},
    );
    recorder.sender = Some(Arc::new(sender));
    recorder.set_enabled(true);
    submit(
        &recorder,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::FirstWindow,
        },
    );
    let response = recorder
        .cfg_diag_mark(CfgDiagMarkReq {
            op_id: OpId::new(),
            observation: DiagObservation::Ready {
                mark: ReadyMark::LibraryReady,
            },
        })
        .unwrap();
    assert!(!response.accepted);
    assert!(recorder.has_missing_observations());
    let started = Stamp::now(recorder.start);
    let missing = Arc::clone(&recorder.missing);
    recorder.shutdown();
    storage::record(
        &dir.0,
        RunStart {
            kind: RunKind::Cold,
            app_version: "0.1.0",
            started,
        },
        true,
        receiver,
        &missing,
        NonZeroUsize::MIN,
        |_| {},
    )
    .unwrap();
    let count: i64 = database(&dir)
        .query_row(
            "SELECT count(*) FROM diag_samples WHERE result_code = 'observation_missing'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn codes_match_catalog() {
    let catalog: toml::Table = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    ))
    .parse()
    .unwrap();
    let codes = &catalog["diagnostics"];
    assert_eq!(
        codes["search_index_close_slow"].as_str(),
        Some(SEARCH_CLOSE_SLOW)
    );
    for (key, expected) in [
        ("run_kind", RunKind::CODES),
        ("run_outcome", RunOutcome::CODES),
        ("ready_mark", ReadyMark::CODES),
        ("resume_result", ResumeResult::CODES),
        ("resume_entry", ResumeEntry::CODES),
        ("ui_recovery_result", UiRecovery::CODES),
    ] {
        let actual = codes[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }
}

#[test]
fn resume_persists_the_complete_observation_once() {
    // Nghiệm thu P-C05: nhận bản tóm tắt SD-02 đã ghép ở phía gọi.
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let requested_utc_ms = Stamp::now(recorder.start).utc_ms - 500;
    let mut request = serde_json::json!({
        "op_id": OpId::new(),
        "observation": {
            "kind": "resume",
            "result": "right_doc_right_position",
            "entry": "manual",
            "requested_utc_ms": requested_utc_ms,
            "editable_ms": 120,
            "first_useful_ms": 470
        }
    });
    for reported in [470, 900] {
        request["observation"]["first_useful_ms"] = reported.into();
        assert!(
            recorder
                .cfg_diag_mark(serde_json::from_value(request.clone()).unwrap())
                .unwrap()
                .accepted
        );
    }
    recorder.shutdown();

    let conn = database(&dir);
    let report = conn
        .query_row(
            "SELECT recorded_utc_ms, value_ms, value_num, result_code
         FROM diag_samples WHERE sample_kind = 'SD-02'",
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<f64>>(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        report,
        (
            requested_utc_ms,
            Some(120),
            Some(470.0),
            "manual.right_doc_right_position".into()
        )
    );
}

#[test]
fn rejects_negative_resume_durations_and_keeps_zero_and_null() {
    // Nghiệm thu P-C05: thời lượng âm bị từ chối, 0 và NULL giữ nghĩa riêng.
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let id = OpId::new();
    let request = |editable_ms, first_useful_ms| CfgDiagMarkReq {
        op_id: id,
        observation: DiagObservation::Resume {
            sample: ResumeSample {
                entry: ResumeEntry::Manual,
                requested_utc_ms: Stamp::now(recorder.start).utc_ms,
                editable_ms,
                first_useful_ms,
                result: ResumeResult::RightDocRightPosition,
            },
        },
    };
    for (editable, first_useful) in [(Some(-1), None), (Some(0), Some(-2))] {
        assert!(
            !recorder
                .cfg_diag_mark(request(editable, first_useful))
                .unwrap()
                .accepted
        );
    }
    assert!(
        recorder
            .cfg_diag_mark(request(Some(0), None))
            .unwrap()
            .accepted
    );
    recorder.shutdown();

    let values: (i64, Option<i64>, Option<f64>) = database(&dir)
        .query_row(
            "SELECT count(*), max(value_ms), max(value_num)
             FROM diag_samples WHERE sample_kind = 'SD-02'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(values, (1, Some(0), None));
}

#[test]
fn keeps_fresh_sample_when_its_run_is_old() {
    // Nghiệm thu P-C05: tuổi của phiên không được làm mất mẫu còn hạn.
    let dir = TempDir::new();
    let first = recorder(&dir.0);
    submit(
        &first,
        OpId::new(),
        DiagObservation::Ready {
            mark: ReadyMark::LibraryReady,
        },
    );
    first.shutdown();
    database(&dir)
        .execute("UPDATE diag_runs SET started_utc_ms = 0", [])
        .unwrap();
    recorder(&dir.0).shutdown();

    let counts: (i64, i64) = database(&dir)
        .query_row(
            "SELECT (SELECT count(*) FROM diag_samples), (SELECT count(*) FROM diag_runs)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(counts, (1, 2));
}

#[test]
fn opt_in_and_opt_out_apply_to_the_next_request() {
    // Nghiệm thu P-C05: thiết lập có hiệu lực với yêu cầu mới trong cùng tiến trình.
    let dir = TempDir::new();
    let recorder = Recorder::open(
        &dir.0,
        Instant::now(),
        false,
        RunKind::Cold,
        "0.1.0",
        NonZeroUsize::new(8).unwrap(),
        |_| {},
    );
    let send = |mark| {
        recorder
            .cfg_diag_mark(CfgDiagMarkReq {
                op_id: OpId::new(),
                observation: DiagObservation::Ready { mark },
            })
            .unwrap()
            .accepted
    };
    assert!(!send(ReadyMark::FirstWindow));
    assert!(!dir.0.exists());
    recorder.set_enabled(true);
    assert!(send(ReadyMark::FirstWindow));
    recorder.set_enabled(false);
    assert!(!send(ReadyMark::LibraryReady));
    recorder.set_enabled(true);
    assert!(send(ReadyMark::ResumeEditable));
    recorder.shutdown();

    let count: i64 = database(&dir)
        .query_row(
            "SELECT count(*) FROM diag_samples WHERE sample_kind = 'HP-01'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(count, 2);
}

fn search_samples(directory: &TempDir) -> Vec<(String, Option<i64>)> {
    let conn = database(directory);
    let mut stmt = conn
        .prepare(
            "SELECT result_code, value_ms FROM diag_samples
             WHERE sample_kind = 'search_index' ORDER BY rowid",
        )
        .unwrap();
    stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

// Nghiệm thu P-G26 ca 1, 6, bất biến 1: mỗi mẫu một dòng, chỉ nhận mã trong danh mục.
#[test]
fn search_index_samples_keep_only_known_codes() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let reporter = recorder.search_index_reporter();
    reporter.failed("io.unreadable");
    reporter.failed("io.unreadable");
    reporter.failed("Kho truyện của Sáu");
    reporter.close_slow(Duration::from_millis(620));
    recorder.shutdown();
    assert_eq!(
        search_samples(&dir),
        [
            ("io.unreadable".into(), None),
            ("io.unreadable".into(), None),
            ("internal.bug".into(), None),
            ("close_slow".into(), Some(620)),
        ]
    );
}

// Nghiệm thu P-G40 ca 8: mỗi mốc hỏng một dòng, chỉ có mã trong danh mục; đã tắt ghi thì không ghi.
#[test]
fn damaged_revision_samples_keep_only_known_codes() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    recorder.damaged_revision("db.integrity");
    recorder.damaged_revision("Chương 12");
    recorder.set_enabled(false);
    recorder.damaged_revision("io.unreadable");
    recorder.shutdown();
    let conn = database(&dir);
    let mut stmt = conn
        .prepare(
            "SELECT result_code FROM diag_samples
             WHERE sample_kind = 'damaged_revision' ORDER BY rowid",
        )
        .unwrap();
    let codes: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(codes, ["db.integrity", "internal.bug"]);
}

// Nghiệm thu P-G40 ca 8: hàng đợi đầy thì bỏ mẫu, không báo thiếu số đo mở app.
#[test]
fn a_full_queue_drops_damaged_revisions_without_flagging_marks() {
    let (recorder, receiver) = full_recorder();
    recorder.damaged_revision("db.integrity");
    assert!(!recorder.has_missing_observations());
    assert!(matches!(receiver.try_recv(), Ok(Event::Ready(..))));
    assert!(receiver.try_recv().is_err());
}

// Nghiệm thu P-G26 ca 7: hàng đợi đầy thì bỏ mẫu của chỉ mục, không báo thiếu số đo mở app.
#[test]
fn a_full_queue_drops_search_samples_without_flagging_marks() {
    let (recorder, receiver) = full_recorder();
    recorder.search_index_reporter().failed("db.busy");
    assert!(!recorder.has_missing_observations());
    assert!(matches!(receiver.try_recv(), Ok(Event::Ready(..))));
    assert!(receiver.try_recv().is_err());
}

// Nghiệm thu P-G26 ca 8: đã tắt ghi chẩn đoán thì tay cầm cấp từ trước cũng ngừng ghi.
#[test]
fn search_samples_follow_the_recording_choice() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let reporter = recorder.search_index_reporter();
    recorder.set_enabled(false);
    reporter.failed("db.busy");
    recorder.set_enabled(true);
    reporter.failed("io.permission");
    recorder.shutdown();
    assert_eq!(search_samples(&dir), [("io.permission".into(), None)]);
}

// Nghiệm thu P-G26 ca 9: tay cầm còn sống không giữ luồng ghi; sau khi đóng thì chỉ bỏ mẫu.
#[test]
fn a_live_search_reporter_does_not_hold_shutdown() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let reporter = recorder.search_index_reporter();
    let (done, finished) = bounded(1);
    thread::spawn(move || {
        recorder.shutdown();
        let _ = done.send(());
    });
    finished.recv_timeout(Duration::from_secs(10)).unwrap();
    reporter.failed("db.busy");
    SearchIndexReporter::default().failed("db.busy");
    assert!(search_samples(&dir).is_empty());
}

// Nghiệm thu P-G42 ca 14: màn báo và lượt tự tải lại mỗi thứ để một dòng, chỉ có loại; gửi lại không thêm dòng.
#[test]
fn ui_recovery_samples_keep_only_the_kind() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let request =
        serde_json::json!({"op_id": OpId::new(), "observation": {"kind": "startup_failed"}});
    for _ in 0..2 {
        let request = serde_json::from_value(request.clone()).unwrap();
        assert!(recorder.cfg_diag_mark(request).unwrap().accepted);
    }
    recorder
        .sample_reporter()
        .ui_recovery(UiRecovery::UnresponsiveReload);
    recorder.sample_reporter().crash_report_option_rejected();
    recorder.set_enabled(false);
    recorder
        .sample_reporter()
        .ui_recovery(UiRecovery::UnresponsiveReload);
    recorder.shutdown();

    let conn = database(&dir);
    let mut stmt = conn
        .prepare(
            "SELECT result_code, value_ms FROM diag_samples
             WHERE sample_kind = 'ui_recovery' ORDER BY rowid",
        )
        .unwrap();
    let samples: Vec<(String, Option<i64>)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        samples,
        [
            ("startup_failed".into(), None),
            ("unresponsive_reload".into(), None),
            ("contract.version".into(), None),
        ]
    );
}

fn coded_samples(directory: &TempDir) -> Vec<(String, String, i64, i64)> {
    let conn = database(directory);
    let mut stmt = conn
        .prepare(
            "SELECT sample_kind, result_code, value_ms, recorded_utc_ms FROM diag_samples
             ORDER BY rowid",
        )
        .unwrap();
    stmt.query_map([], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

// Nghiệm thu P-G41 ca 5, 6, 8: mỗi loại một dòng gồm mã trong danh mục và thời lượng; tự hủy không ghi.
#[test]
fn failure_samples_keep_kind_code_and_duration() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let reporter = recorder.sample_reporter();
    let started = Instant::now();
    let ended = started + Duration::from_millis(40);
    for (kind, code) in [
        (SampleKind::SaveRecovered, "db.busy"),
        (SampleKind::SaveUnrecovered, "Chương 12"),
        (SampleKind::BackupFailed, "op.cancelled"),
        (SampleKind::BackupFailed, "io.disk_full"),
        (SampleKind::RestoreFailed, "io.unreadable"),
    ] {
        reporter.failed(kind, code, started, ended);
    }
    recorder.shutdown();
    let rows: Vec<_> = coded_samples(&dir)
        .into_iter()
        .map(|(kind, code, value, _)| (kind, code, value))
        .collect();
    let row = |kind: &str, code: &str| (kind.to_owned(), code.to_owned(), 40);
    assert_eq!(
        rows,
        [
            row("save_recovered", "db.busy"),
            row("save_unrecovered", "internal.bug"),
            row("backup_failed", "io.disk_full"),
            row("restore_failed", "io.unreadable"),
        ]
    );
}

// Nghiệm thu P-F88 ca 20: đọc lại đúng bốn loại lỗi, cũ trước, trong hạn giữ; máy chưa ghi gì thì rỗng. Đọc được
// khi bộ ghi còn mở.
#[test]
fn failure_lines_list_recent_failures_only() {
    let dir = TempDir::new();
    assert_eq!(failure_lines(&dir.0).unwrap(), []);
    let recorder = recorder(&dir.0);
    let reporter = recorder.sample_reporter();
    let start = Instant::now();
    for (kind, code, ended) in [
        (SampleKind::RestoreFailed, "io.unreadable", 3_000),
        (SampleKind::SaveRecovered, "db.disk_full", 1_000),
        (SampleKind::SearchIndex, "db.busy", 1_500),
        (SampleKind::BackupFailed, "io.disk_full", 2_000),
    ] {
        reporter.failed(kind, code, start, start + Duration::from_millis(ended));
    }
    recorder.shutdown();
    let lines = failure_lines(&dir.0).unwrap();
    let mut found: Vec<_> = lines
        .iter()
        .map(|line| (line.kind, line.code.as_str(), line.duration_ms))
        .collect();
    found.sort_by_key(|(_, _, duration)| *duration);
    assert_eq!(
        found,
        [
            (SampleKind::SaveRecovered, "db.disk_full", 1_000),
            (SampleKind::BackupFailed, "io.disk_full", 2_000),
            (SampleKind::RestoreFailed, "io.unreadable", 3_000),
        ]
    );
    assert!(lines.is_sorted_by_key(|line| line.recorded_utc_ms));
    let after_retention = utc_now_ms() + 15 * 24 * 3_600_000;
    assert_eq!(
        super::storage::failure_lines(&dir.0, after_retention).unwrap(),
        []
    );
}

// Nghiệm thu P-U02 ca 2b, 7: lần giao diện sập, treo, không dựng được có dòng; tùy chọn của WebView2, ghi mỗi lần mở
// app, thì không, nên câu «chưa lần nào sập» còn nguyên. Mã lạ không lọt ra chữ được chép.
#[test]
fn ui_recovery_lines_skip_the_crash_report_option() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let reporter = recorder.sample_reporter();
    reporter.crash_report_option_rejected();
    recorder.shutdown();
    assert_eq!(failure_lines(&dir.0).unwrap(), []);
    let conn = database(&dir);
    for code in UiRecovery::CODES.iter().chain(&["C:\\Truyện của Lan"]) {
        conn.execute(
            "INSERT INTO diag_samples (sample_kind, sample_id, event_schema_version, metric_rule_version,
                                       result_code, recorded_utc_ms)
             VALUES ('ui_recovery', randomblob(16), 1, 1, ?1, ?2)",
            rusqlite::params![code, utc_now_ms()],
        )
        .unwrap();
    }
    let lines = failure_lines(&dir.0).unwrap();
    let mut found: Vec<_> = lines.iter().map(|line| line.code.as_str()).collect();
    let mut expected = UiRecovery::CODES.to_vec();
    found.sort_unstable();
    expected.sort_unstable();
    assert_eq!(found, expected);
}

// Nghiệm thu P-U02 ca 6: các dòng cùng mili giây giữ đúng thứ tự ghi, dù mã mẫu là ngẫu nhiên.
#[test]
fn failure_lines_of_one_millisecond_keep_their_order() {
    let dir = TempDir::new();
    recorder(&dir.0).shutdown();
    let conn = database(&dir);
    let now = utc_now_ms();
    for index in 0..20 {
        conn.execute(
            "INSERT INTO diag_samples (sample_kind, sample_id, event_schema_version, metric_rule_version,
                                       value_ms, result_code, recorded_utc_ms)
             VALUES ('ui_recovery', randomblob(16), 1, 1, ?1, 'crash_reload', ?2)",
            rusqlite::params![index, now],
        )
        .unwrap();
    }
    let lines = failure_lines(&dir.0).unwrap();
    let found: Vec<_> = lines.iter().map(|line| line.duration_ms).collect();
    assert_eq!(found, (0..20).collect::<Vec<_>>());
}

// Nghiệm thu P-U02 ca 3, 3b, 4: lượt trước bị tắt ngang có một dòng mang giờ bắt đầu, kể cả khi lượt sau đã là bản mới;
// đóng êm và lượt đang chạy thì không.
#[test]
fn abnormal_runs_skip_clean_and_current_ones() {
    let dir = TempDir::new();
    assert_eq!(abnormal_runs(&dir.0).unwrap(), []);
    let open = |version| recorder_of(&dir.0, version);
    let finish = |recorder: Recorder, outcome| {
        recorder.finish(outcome);
        recorder.shutdown();
    };
    open("1").shutdown(); // tắt ngang
    finish(open("1"), RunOutcome::Clean);
    finish(open("1"), RunOutcome::ForcedClose);
    finish(open("1"), RunOutcome::Crash);
    open("1").shutdown(); // tắt ngang, rồi tác giả cài bản 2
    open("2").shutdown(); // lượt đang chạy, chưa có kết cục
    // Kết cục lạ, ví dụ do bản app mới hơn ghi, chỉ mất dòng của nó chứ không làm hỏng cả báo lỗi.
    database(&dir)
        .execute(
            "INSERT INTO diag_runs (run_id, run_kind, app_version, platform, started_utc_ms, outcome)
             VALUES (randomblob(16), 'cold', '3', 'test', ?1, 'later_outcome')",
            [utc_now_ms()],
        )
        .unwrap();

    let runs = abnormal_runs(&dir.0).unwrap();
    let found: Vec<_> = runs.iter().map(|run| run.outcome).collect();
    assert_eq!(
        found,
        [
            RunOutcome::Unknown,
            RunOutcome::ForcedClose,
            RunOutcome::Crash,
            RunOutcome::Unknown
        ]
    );
    let starts: Vec<i64> = database(&dir)
        .prepare("SELECT started_utc_ms FROM diag_runs ORDER BY rowid")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let reported: Vec<_> = runs.iter().map(|run| run.started_utc_ms).collect();
    assert_eq!(reported, [starts[0], starts[2], starts[3], starts[4]]);
    let after_retention = utc_now_ms() + 15 * 24 * 3_600_000;
    assert_eq!(
        super::storage::abnormal_runs(&dir.0, after_retention).unwrap(),
        []
    );
}

// P-F88 ca 20b: «Sao chép báo lỗi» đọc liên tục, từ lúc tệp còn chưa có, không làm bộ ghi bỏ dòng nào.
#[test]
fn reading_failure_lines_never_drops_one() {
    const LINES: usize = 40;
    let dir = TempDir::new();
    let done = AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                failure_lines(&dir.0).unwrap();
                thread::sleep(Duration::from_millis(1));
            }
        });
        let recorder = recorder(&dir.0);
        let reporter = recorder.sample_reporter();
        let now = Instant::now();
        // Gửi theo nhịp của bộ ghi, không theo đồng hồ: hàng đợi đầy thì bỏ dòng là điều đã chốt (B05-Q2), nên đĩa
        // chậm không được làm ca này đỏ. Quá hạn thì thôi chờ, phép đếm ở cuối báo thiếu dòng.
        let queue = recorder.sender.as_ref().unwrap();
        let deadline = now + Duration::from_secs(60);
        for _ in 0..LINES {
            reporter.failed(SampleKind::RestoreFailed, "io.unreadable", now, now);
            while !queue.is_empty() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(1));
            }
        }
        recorder.shutdown();
        done.store(true, Ordering::Relaxed);
    });
    assert_eq!(failure_lines(&dir.0).unwrap().len(), LINES);
}

// Nghiệm thu P-G42 ca 14: hàng đợi đầy thì bỏ mẫu, không báo thiếu số đo mở app.
#[test]
fn a_full_queue_drops_ui_recovery_without_flagging_marks() {
    let (recorder, _receiver) = full_recorder();
    recorder
        .sample_reporter()
        .ui_recovery(UiRecovery::UnresponsiveReload);
    let request =
        serde_json::json!({"op_id": OpId::new(), "observation": {"kind": "startup_failed"}});
    let request = serde_json::from_value(request).unwrap();
    assert!(!recorder.cfg_diag_mark(request).unwrap().accepted);
    assert!(!recorder.has_missing_observations());
}

// Nghiệm thu P-G41 ca 5d: báo muộn thì dòng vẫn mang giờ của lượt lỗi cuối, không phải giờ báo.
#[test]
fn a_late_report_keeps_the_time_of_the_failure() {
    let dir = TempDir::new();
    let recorder = recorder(&dir.0);
    let failed_at = Instant::now();
    let before = utc_now_ms();
    thread::sleep(Duration::from_millis(300));
    recorder
        .sample_reporter()
        .failed(SampleKind::SaveUnrecovered, "db.busy", failed_at, failed_at);
    recorder.shutdown();
    let recorded = coded_samples(&dir)[0].3;
    assert!(
        (before - 50..before + 200).contains(&recorded),
        "{before} {recorded}"
    );
}

// Nghiệm thu P-G41 ca 7: hàng đợi đầy thì bỏ mẫu ngay, không chờ và không báo thiếu số đo mở app.
#[test]
fn a_full_queue_drops_failure_samples_without_waiting() {
    let (recorder, receiver) = full_recorder();
    let now = Instant::now();
    let reporter = recorder.sample_reporter();
    reporter.failed(SampleKind::SaveRecovered, "db.busy", now, now);
    assert!(!recorder.has_missing_observations());
    assert!(matches!(receiver.try_recv(), Ok(Event::Ready(..))));
    assert!(receiver.try_recv().is_err());
}
