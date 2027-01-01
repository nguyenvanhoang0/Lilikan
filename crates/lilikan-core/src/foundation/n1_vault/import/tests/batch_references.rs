//! Nghiệm thu P-C46: SQLite tự từ chối lô có tham chiếu treo lúc chốt, không quét cả kho sau mỗi lô.
use std::{
    cell::Cell,
    num::NonZeroUsize,
    sync::{Mutex, mpsc},
    thread::JoinHandle,
    time::{Duration, Instant},
};

use rusqlite::{
    Connection, Transaction, params,
    trace::{TraceEvent, TraceEventCodes},
};

use super::*;
use crate::{
    common::breakpoint::{is_breakpoint, with_breakpoints},
    foundation::{
        n1_vault::{
            import::ImportResult,
            jobs::JobPhase,
            package::{ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
            storage::notify_on_next_enqueue,
        },
        n2_library::{LibChapterCreateReq, create_chapter_fixture},
    },
};

/// Lô mô-đun của gói. Nhận thì thêm một hàng con trước, hàng cha sau, trong cùng lô.
struct Notes {
    id: Uuid,
    /// Lượt ghi của người khác, xếp hàng trong lúc lô này đang giữ quyền ghi.
    save_during_load: Option<Vault>,
    saving: Mutex<Option<JoinHandle<()>>>,
}

impl Notes {
    fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            save_during_load: None,
            saving: Mutex::default(),
        }
    }
}

impl PackageCodec for Notes {
    fn name(&self) -> &str {
        "test_notes"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: vec![json!({ "kind": "test_note", "codec_version": 1, "id": self.id })],
            ..Default::default()
        })
    }
}

impl RestoreCodec for Notes {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn check_conflicts(
        &self,
        _: &Connection,
        _: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        Ok(vec![])
    }
    fn load(&self, tx: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        let parent = Uuid::new_v4();
        for (id, parent) in [(self.id, Some(parent)), (parent, None)] {
            tx.execute(
                "INSERT INTO test_notes VALUES (?1, ?2)",
                params![id.as_bytes(), parent.map(Uuid::into_bytes)],
            )?;
        }
        if let Some(vault) = self.save_during_load.clone() {
            let (queued, waiting) = mpsc::channel();
            *self.saving.lock().unwrap() = Some(std::thread::spawn(move || {
                notify_on_next_enqueue(queued);
                vault
                    .write(DbFile::Workspace, |tx| {
                        tx.execute(
                            "INSERT INTO test_saves SELECT count(*) FROM import_receipts",
                            [],
                        )?;
                        Ok(())
                    })
                    .unwrap();
            }));
            waiting.recv().unwrap();
        }
        Ok(())
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

/// Ba lô của một lượt nhập, theo hàng biên nhận chỉ lô đó ghi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Batch {
    Core,
    Module,
    Last,
}

impl Batch {
    const ALL: [Self; 3] = [Self::Core, Self::Module, Self::Last];

    fn receipt(self) -> &'static str {
        match self {
            Self::Core => "op_item_results WHEN NEW.target_kind = 'story'",
            Self::Module => "op_item_results WHEN NEW.item_key LIKE 'test_notes:%'",
            Self::Last => "import_receipts",
        }
    }
}

const DANGLING_OBJECT: &str =
    "INSERT INTO objects(object_id, kind, owner_part, lifecycle, archive_op_id, created_utc_ms,
     updated_utc_ms) VALUES (randomblob(16), 'tl_arc', 'm04_tl', 'archived', randomblob(16), 1, 1);";
const DANGLING_ITEM: &str =
    "INSERT INTO archive_op_items SELECT randomblob(16), object_id, 'root', 'active'
     FROM objects LIMIT 1;";

struct Import {
    _source: Fixture,
    target: Fixture,
    notes: Notes,
    package: PathBuf,
}

impl Import {
    fn new() -> Self {
        let (source, target, notes) = (Fixture::new(), Fixture::new(), Notes::new());
        target.initialize_vault_id();
        let import = Self {
            package: capture(&source, &notes),
            _source: source,
            target,
            notes,
        };
        import.sql(
            "CREATE TABLE test_notes(id BLOB PRIMARY KEY, parent BLOB REFERENCES test_notes(id));
             CREATE TABLE test_saves(receipts INTEGER);",
        );
        import
    }

    fn sql(&self, sql: &str) {
        self.target
            .vault()
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
            .unwrap();
    }

    /// Lô được chọn tự sinh một dòng trỏ tới thứ không có, ngoài tầm của bộ đọc gói.
    fn leave_dangling(&self, batch: Batch, insert: &str) {
        self.sql(&format!(
            "CREATE TRIGGER test_dangling AFTER INSERT ON {} BEGIN {insert} END;",
            batch.receipt()
        ));
    }

    /// Dòng treo có từ trước, do một kết nối không bật khóa ngoại để lại.
    fn orphan(&self, insert: &str) {
        let db =
            Connection::open(self.target.vault().directory().join("workspace.sqlite3")).unwrap();
        db.pragma_update(None, "foreign_keys", false).unwrap();
        db.execute_batch(insert).unwrap();
    }

    fn run(&self, job: Uuid) -> Result<ImportResult, AppError> {
        let mut codecs = RestoreCodecRegistry::default();
        codecs.register(&self.notes).unwrap();
        let staged = stage_import_package(self.target.vault(), &self.package, job, &codecs)?;
        vault_import(
            self.target.vault(),
            staged,
            &codecs,
            &ImportRequest::default(),
        )
    }

    /// Lượt nhập bị ngắt giữa lô lõi và lô mô-đun.
    fn interrupt(&self, job: Uuid) {
        let point = "import.after_batch_commit";
        let (result, _) =
            with_breakpoints(&[(point, NonZeroUsize::MIN)], || self.run(job)).unwrap();
        assert!(is_breakpoint(&result.unwrap_err(), point));
        assert_eq!(self.counts(), [1, 0, 0]);
    }

    fn count(&self, sql: &str) -> i64 {
        self.target
            .vault()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(sql, [], |r| r.get(0))?)
            })
            .unwrap()
    }

    /// Hàng của từng lô: Truyện, ghi chú của mô-đun, biên nhận cuối.
    fn counts(&self) -> [i64; 3] {
        ["stories", "test_notes", "import_receipts"]
            .map(|table| self.count(&format!("SELECT count(*) FROM {table}")))
    }

    fn dangling(&self) -> i64 {
        self.count("SELECT count(*) FROM pragma_foreign_key_check")
    }
}

fn capture(source: &Fixture, notes: &Notes) -> PathBuf {
    let story = lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0;
    let mut writers = CodecRegistry::default();
    writers.register(notes).unwrap();
    resume::capture(source, story, &writers)
}

thread_local! {
    static SCANS: Cell<usize> = const { Cell::new(0) };
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

fn observe(event: TraceEvent<'_>) {
    if let TraceEvent::Stmt(_, sql) = event {
        STATEMENTS.set(STATEMENTS.get() + 1);
        // Câu con của bảng ảo bắt đầu bằng `--`; chỉ đếm câu gọi.
        if sql.contains("foreign_key_check") && !sql.starts_with("--") {
            SCANS.set(SCANS.get() + 1);
        }
    }
}

/// Số lần kết nối ghi quét khóa ngoại của cả kho trong lúc chạy.
fn scans<T>(vault: &Vault, run: impl FnOnce() -> T) -> (T, usize) {
    let trace = |hook: Option<fn(TraceEvent<'_>)>| {
        vault
            .write(DbFile::Workspace, |tx| {
                tx.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, hook);
                Ok(())
            })
            .unwrap();
    };
    trace(Some(observe));
    SCANS.set(0);
    STATEMENTS.set(0);
    let result = run();
    let found = SCANS.get();
    assert!(STATEMENTS.get() > 0, "the writer was not observed");
    trace(None);
    (result, found)
}

// Nghiệm thu P-C46 ca 1, 3: lô sạch không quét cả kho lần nào, nên thời gian không theo số mốc lưu. Hàng con
// trước hàng cha trong cùng lô vẫn được.
#[test]
fn a_clean_import_never_scans_the_whole_vault() {
    let import = Import::new();
    let (result, scans) = scans(import.target.vault(), || import.run(Uuid::new_v4()));
    assert_eq!(result.unwrap().status.phase, JobPhase::Done);
    assert_eq!(import.counts(), [1, 2, 1]);
    assert_eq!(scans, 0);
    assert_eq!(import.dangling(), 0);
}

// Nghiệm thu P-C46 ca 2, Bất biến 1, 2: lô nào treo thì từ chối đúng lô đó, nêu bảng, và không để lại hàng nào
// của lô. Hồi quy, xanh trên mã cũ.
#[test]
fn a_dangling_batch_is_rejected_whole_and_named() {
    for (batch, kept) in Batch::ALL
        .into_iter()
        .zip([[0, 0, 0], [1, 0, 0], [1, 2, 0]])
    {
        let import = Import::new();
        import.leave_dangling(batch, DANGLING_OBJECT);
        let job = Uuid::new_v4();
        let error = import.run(job).unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{batch:?} {error:?}");
        assert!(
            format!("{error:?}").contains("from objects to archive_ops"),
            "{batch:?} {error:?}"
        );
        assert_eq!(import.counts(), kept, "{batch:?}");
        assert_eq!(import.dangling(), 0, "{batch:?}");
        let status = import.target.vault().job_status(job).unwrap();
        assert_eq!(status.phase, JobPhase::Failed, "{batch:?}");
        // Kết nối ghi đã ra khỏi giao dịch bị từ chối: sửa xong thì chạy tiếp được.
        import.sql("DROP TRIGGER test_dangling");
        assert_eq!(import.run(job).unwrap().status.phase, JobPhase::Done);
        assert_eq!(import.counts(), [1, 2, 1], "{batch:?}");
    }
}

// Nghiệm thu P-C46 ca 4, Bất biến 1: chạy tiếp lượt dở thì lô sau vẫn được kiểm như lượt đầu. Hồi quy, xanh
// trên mã cũ.
#[test]
fn a_resumed_import_still_rejects_dangling_batches() {
    for (batch, kept) in [(Batch::Module, [1, 0, 0]), (Batch::Last, [1, 2, 0])] {
        let mut import = Import::new();
        import.leave_dangling(batch, DANGLING_OBJECT);
        let job = Uuid::new_v4();
        import.interrupt(job);
        resume::reopen(&mut import.target);
        for _ in 0..2 {
            let error = import.run(job).unwrap_err();
            assert_eq!(error.code, "io.unreadable", "{batch:?} {error:?}");
            assert_eq!(import.counts(), kept, "{batch:?}");
        }
    }
}

// Nghiệm thu P-C46 ca 5: dòng treo có từ trước, không liên quan tới gói, không chặn lượt nhập, kể cả khi chạy
// tiếp sau khi ngắt và khi gửi lại lượt đã xong.
#[test]
fn an_unrelated_orphan_does_not_block_the_import() {
    for interrupted in [false, true] {
        let import = Import::new();
        import.orphan(DANGLING_OBJECT);
        let job = Uuid::new_v4();
        if interrupted {
            import.interrupt(job);
        }
        for _ in 0..2 {
            assert_eq!(import.run(job).unwrap().status.phase, JobPhase::Done);
            assert_eq!(import.counts(), [1, 2, 1], "{interrupted}");
            assert_eq!(import.dangling(), 1, "{interrupted}");
        }
    }
}

// Nghiệm thu P-C46 ca 5b, Bất biến 2: kho treo sẵn mà gói cũng treo thì vẫn từ chối và nêu bảng của lô, không
// nêu dòng cũ. Thử cả hai chiều vì SQLite quét các bảng theo thứ tự riêng, và cả khi hai dòng cùng bảng.
#[test]
fn a_dangling_batch_is_named_apart_from_old_orphans() {
    let (object, item) = (
        (DANGLING_OBJECT, "from objects to archive_ops"),
        (DANGLING_ITEM, "from archive_op_items to archive_ops"),
    );
    for (old, new) in [(object, item), (item, object), (object, object)] {
        for batch in Batch::ALL {
            let import = Import::new();
            // Dòng mục Lưu trữ cần một đối tượng có thật để chỉ treo đúng một đầu.
            lib_story_create(
                import.target.vault(),
                LibStoryCreateReq { op_id: OpId::new() },
                1,
            )
            .unwrap();
            import.orphan(old.0);
            import.leave_dangling(batch, new.0);
            let error = import.run(Uuid::new_v4()).unwrap_err();
            assert_eq!(error.code, "io.unreadable", "{batch:?} {error:?}");
            assert!(format!("{error:?}").contains(new.1), "{batch:?} {error:?}");
            assert_eq!(import.dangling(), 1, "{batch:?}");
        }
    }
}

// Nghiệm thu P-C46 ca 6: lượt tự lưu xếp hàng giữa một lô thì được ghi ngay khi lô đó xong, trước lô cuối, nên
// chờ nhiều nhất một lô. Hồi quy, xanh trên mã cũ; phần thời gian ở ca đo bên dưới.
#[test]
fn a_save_queued_during_a_batch_runs_before_the_next_batch() {
    let mut import = Import::new();
    import.notes.save_during_load = Some(import.target.vault().clone());
    import.run(Uuid::new_v4()).unwrap();
    let saving = import.notes.saving.lock().unwrap().take().unwrap();
    saving.join().unwrap();
    assert_eq!(import.count("SELECT receipts FROM test_saves"), 0);
    assert_eq!(import.counts(), [1, 2, 1]);
    import.notes.save_during_load = None;
}

// Ca đo P-C46 ca 1, 6 ở kho 1.000 Chương, 300.000 mốc lưu:
// cargo test --release -p lilikan-core --lib batch_references -- --ignored --nocapture
#[test]
#[ignore = "measures a 300,000-revision vault"]
#[expect(clippy::print_stdout, reason = "kết quả đo là đầu ra")]
fn import_time_does_not_follow_the_number_of_revisions() {
    for revisions in [3_000, 300_000] {
        let import = Import::new();
        let story_id = lib_story_create(
            import.target.vault(),
            LibStoryCreateReq { op_id: OpId::new() },
            1,
        )
        .unwrap()
        .story_id;
        for _ in 0..1_000 {
            let req = LibChapterCreateReq {
                op_id: OpId::new(),
                story_id,
                context_id: None,
                volume_id: None,
            };
            create_chapter_fixture(import.target.vault(), req, 1).unwrap();
        }
        import.sql(&format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {revisions} / 1000)
             INSERT INTO doc_revisions(revision_id, doc_id, version_id, context_id, content_key, save_kind,
               saved_utc_ms, write_seq)
             SELECT randomblob(16), doc_id, version_id, context_id, content_key, 'auto', 1, write_seq + i
             FROM doc_revisions CROSS JOIN n"
        ));
        let vault = import.target.vault().clone();
        let (stop, stopped) = mpsc::channel::<()>();
        let saves = std::thread::spawn(move || {
            let mut longest = Duration::ZERO;
            while stopped.try_recv() == Err(mpsc::TryRecvError::Empty) {
                let start = Instant::now();
                vault
                    .write(DbFile::Workspace, |tx| {
                        tx.execute("INSERT INTO test_saves VALUES (1)", [])?;
                        Ok(())
                    })
                    .unwrap();
                longest = longest.max(start.elapsed());
                std::thread::sleep(Duration::from_millis(5));
            }
            longest
        });
        let start = Instant::now();
        import.run(Uuid::new_v4()).unwrap();
        let elapsed = start.elapsed();
        stop.send(()).unwrap();
        println!(
            "{revisions} revisions: import {elapsed:?}, longest save {:?}",
            saves.join().unwrap()
        );
    }
}
