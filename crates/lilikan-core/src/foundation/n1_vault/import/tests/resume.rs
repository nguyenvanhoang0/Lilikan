use std::{
    num::NonZeroUsize,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use rusqlite::{Connection, params};

use super::*;
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        clock::{Clock, TestClock},
        file_ops::Fault,
    },
    foundation::n1_vault::{
        import::{
            ImportDecision, ImportRequest, ImportResult, apply::vault_import_with_cancel,
            stage_import_package, staging::stage_with_clock, vault_import,
        },
        jobs::JobPhase,
        package::{
            ModuleRecords, PackageCodec, PackageSelection, RestoreCodec, RestoreCodecRegistry,
            open_package,
        },
    },
};

struct Links {
    conflict: bool,
    checks: Mutex<Vec<Vec<Value>>>,
    loads: Mutex<Vec<Vec<Value>>>,
    verifies: Mutex<Vec<Vec<Value>>>,
    name: &'static str,
    story: Uuid,
    ids: Vec<Uuid>,
    target: Option<Uuid>,
}

impl Links {
    fn new(name: &'static str, story: Uuid, count: usize, target: Option<Uuid>) -> Self {
        Self {
            conflict: false,
            checks: Mutex::default(),
            loads: Mutex::default(),
            verifies: Mutex::default(),
            name,
            story,
            ids: (0..count).map(|_| Uuid::new_v4()).collect(),
            target,
        }
    }
}

impl PackageCodec for Links {
    fn name(&self) -> &str {
        self.name
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self
                .ids
                .iter()
                .map(|id| {
                    json!({
                        "kind": "test_link", "codec_version": 1,
                        "id": id, "owner_scope_id": self.story, "target_id": self.target,
                    })
                })
                .collect(),
            ..Default::default()
        })
    }
}

impl RestoreCodec for Links {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        link_ids(record);
        Ok(())
    }

    fn check_conflicts(
        &self,
        _: &Connection,
        records: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        self.checks.lock().unwrap().push(records.to_vec());
        if self.conflict {
            return Ok(vec![ImportConflict {
                module: self.name.into(),
                field_code: "blood_group".into(),
                field_label: "Nhóm máu".into(),
                local_kind: "text".into(),
                incoming_kind: "option".into(),
                reason_key: "field_kind".into(),
            }]);
        }
        Ok(vec![])
    }

    fn load(&self, tx: &rusqlite::Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        self.loads.lock().unwrap().push(records.to_vec());
        for record in records {
            let (id, story, target) = link_ids(record);
            tx.execute(
                "INSERT INTO test_import_links VALUES (?1, ?2, ?3)",
                params![
                    id.as_bytes(),
                    story.as_bytes(),
                    target.map(|id| *id.as_bytes())
                ],
            )?;
        }
        Ok(())
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        self.verifies.lock().unwrap().push(records.to_vec());
        for record in records {
            let (id, story, target) = link_ids(record);
            let exists: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM test_import_links WHERE id=?1 AND story=?2 AND target IS ?3)",
                params![id.as_bytes(), story.as_bytes(), target.map(|id| *id.as_bytes())],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(AppError::new("io.unreadable"));
            }
        }
        Ok(())
    }
}

fn link_ids(record: &Value) -> (Uuid, Uuid, Option<Uuid>) {
    let id = |field: &str| record[field].as_str().unwrap().parse().unwrap();
    (
        id("id"),
        id("owner_scope_id"),
        record["target_id"]
            .as_str()
            .map(|text| text.parse().unwrap()),
    )
}

fn story(source: &Fixture) -> Uuid {
    lib_story_create(source.vault(), LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id
        .0
}

fn package(source: &Fixture) -> (PathBuf, Links) {
    let links = Links::new("test_links", story(source), 3, None);
    let mut writers = CodecRegistry::default();
    writers.register(&links).unwrap();
    (capture(source, links.story, &writers), links)
}

pub(super) fn capture(source: &Fixture, story: Uuid, writers: &CodecRegistry<'_>) -> PathBuf {
    capture_package(
        source.vault(),
        &CaptureRequest {
            destination: &source.root,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        writers,
        || false,
    )
    .unwrap()
    .directory
}

fn packages_with_linked_batches(
    source: &Fixture,
    target: &Fixture,
    overlap: bool,
) -> (PathBuf, Links, Links) {
    let story = story(source);
    let base = capture(source, story, &CodecRegistry::default());
    receive(
        target,
        &base,
        Uuid::new_v4(),
        &RestoreCodecRegistry::default(),
        &ImportRequest::default(),
    )
    .unwrap();
    let mut anchors = Links::new("test_anchors", story, 2, None);
    if overlap {
        // P-A42 × P-A43: cùng UUID với Truyện, biên nhận phải phân biệt loại.
        anchors.ids[1] = story;
    }
    let links = Links::new("test_links", story, 3, Some(anchors.ids[0]));
    let mut writers = CodecRegistry::default();
    writers.register(&anchors).unwrap();
    writers.register(&links).unwrap();
    (capture(source, story, &writers), anchors, links)
}

fn receiver() -> Fixture {
    let target = Fixture::new();
    target.initialize_vault_id();
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TABLE test_import_links (
            id BLOB PRIMARY KEY, story BLOB NOT NULL REFERENCES stories(story_id),
            target BLOB REFERENCES test_import_links(id)
        )",
            )?;
            Ok(())
        })
        .unwrap();
    target
}

pub(super) fn reopen(target: &mut Fixture) {
    drop(target.vault.take());
    target.vault = Some(Vault::open(target.root.join("vault")).unwrap());
}

fn readers(links: &Links) -> RestoreCodecRegistry<'_> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(links).unwrap();
    codecs
}

fn receive(
    target: &Fixture,
    path: &Path,
    job: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
    request: &ImportRequest,
) -> Result<ImportResult, AppError> {
    let staged = stage_import_package(target.vault(), path, job, codecs)?;
    vault_import(target.vault(), staged, codecs, request)
}

type Item = (String, String, Option<[u8; 16]>);

pub(super) fn items(target: &Fixture, job: Uuid) -> Vec<Item> {
    target.vault().read(DbFile::Workspace, |db| {
        let mut query = db.prepare(
            "SELECT item_key, result, target_id FROM op_item_results WHERE job_id=?1 ORDER BY item_key"
        )?;
        Ok(query.query_map([job.as_bytes()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?.collect::<Result<_, _>>()?)
    }).unwrap()
}

fn business_rows(db: &Connection) -> (i64, i64) {
    db.query_row(
        "SELECT (SELECT count(*) FROM stories), (SELECT count(*) FROM test_import_links)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

fn assert_copied_links(target: &Fixture, before: &[Item], job: Uuid, source: Uuid) {
    let first_key = format!("test_anchors:{source}");
    assert_eq!(
        before
            .iter()
            .filter(|(key, _, _)| key.starts_with("test_anchors:"))
            .count(),
        2
    );
    let copied = before.iter().find(|(key, _, _)| key == &first_key).unwrap();
    assert_eq!(copied.1, "copy");
    let copied = Uuid::from_bytes(copied.2.unwrap());
    assert_ne!(copied, source);
    let done = items(target, job);
    assert_eq!(done.len(), before.len() + 3);
    assert!(before.iter().all(|item| done.contains(item)));
    target
        .vault()
        .read(DbFile::Workspace, |db| {
            assert_eq!(business_rows(db), (1, 5));
            assert_eq!(
                db.query_row(
                    "SELECT count(*) FROM test_import_links WHERE target = ?1",
                    [copied.as_bytes()],
                    |row| row.get::<_, i64>(0)
                )?,
                3
            );
            assert_eq!(
                db.query_row(
                    "SELECT count(*) FROM core_events WHERE event_kind='import.completed'",
                    [],
                    |row| row.get::<_, i64>(0),
                )?,
                2
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A26 ca 1: lô chứa bản sao đã bền, lô phụ thuộc bị ngắt sau lần ghi biên nhận đầu.
#[test]
fn resumes_committed_copy_after_reopening() {
    let source = Fixture::new();
    let mut target = receiver();
    let (path, anchors, links) = packages_with_linked_batches(&source, &target, false);
    let mut codecs = readers(&links);
    codecs.register(&anchors).unwrap();
    let job = Uuid::new_v4();
    let request = ImportRequest {
        decisions: [(anchors.ids[0], ImportDecision::Copy)].into(),
        ..Default::default()
    };
    let preceding = open_package(&path, &CodecRegistry::default())
        .unwrap()
        .records
        .len()
        + anchors.ids.len();
    let point = "import.after_item_result";
    let (result, visits) = with_breakpoints(
        &[(point, NonZeroUsize::new(preceding + 1).unwrap())],
        || receive(&target, &path, job, &codecs, &request),
    )
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], preceding + 1);
    reopen(&mut target);
    let before = items(&target, job);
    assert_eq!(before.len(), preceding);
    assert_eq!(
        target
            .vault()
            .read(DbFile::Workspace, |db| Ok(business_rows(db)))
            .unwrap(),
        (1, 2)
    );
    let altered = ImportRequest {
        decisions: [(anchors.ids[0], ImportDecision::KeepLocal)].into(),
        ..Default::default()
    };
    assert_eq!(
        receive(&target, &path, job, &codecs, &altered)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    let other_package = capture(&source, anchors.story, &CodecRegistry::default());
    assert_eq!(
        receive(&target, &other_package, job, &codecs, &request)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(items(&target, job), before);
    assert_eq!(
        receive(&target, &path, job, &codecs, &request)
            .unwrap()
            .status
            .phase,
        JobPhase::Done
    );
    assert_copied_links(&target, &before, job, anchors.ids[0]);
}

// Nghiệm thu P-A26 ca 2: dừng sau commit cuối, trước dọn và trước trả kết quả.
#[test]
fn replays_final_receipt_before_and_after_cleanup() {
    let source = Fixture::new();
    let (path, links) = package(&source);
    let codecs = readers(&links);
    let mut target = receiver();
    let job = Uuid::new_v4();
    let directory = target.vault().directory().join(format!(".tmp-{job}"));
    let request = ImportRequest::default();
    let point = "import.after_final_commit";
    let (result, visits) = with_breakpoints(&[(point, NonZeroUsize::MIN)], || {
        receive(&target, &path, job, &codecs, &request)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], 1);
    assert!(directory.is_dir());

    reopen(&mut target);
    let before = target.vault().job_status(job).unwrap();
    assert_eq!(before.phase, JobPhase::Done);
    assert!(before.receipt.is_some());
    let committed_mark = target.workspace().1;
    let set_mark = |mark| {
        target
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE workspace_marks SET commit_seq=?1", [mark])?;
                Ok(())
            })
            .unwrap();
    };
    set_mark(0);
    assert_eq!(
        receive(&target, &path, job, &codecs, &request)
            .unwrap_err()
            .code,
        "db.integrity"
    );
    assert!(directory.is_dir());
    set_mark(committed_mark);
    {
        let writer =
            Connection::open(target.vault().directory().join("workspace.sqlite3")).unwrap();
        writer.pragma_update(None, "foreign_keys", false).unwrap();
        let orphan = Uuid::new_v4();
        writer
            .execute(
                "INSERT INTO test_import_links VALUES (?1, ?2, NULL)",
                params![orphan.as_bytes(), Uuid::new_v4().as_bytes()],
            )
            .unwrap();
        assert_eq!(
            receive(&target, &path, job, &codecs, &request)
                .unwrap_err()
                .code,
            "io.unreadable"
        );
        assert!(directory.is_dir());
        writer
            .execute(
                "DELETE FROM test_import_links WHERE id=?1",
                [orphan.as_bytes()],
            )
            .unwrap();
    }
    for _ in 0..2 {
        let replay = receive(&target, &path, job, &codecs, &request).unwrap();
        assert_eq!(replay.status.receipt, before.receipt);
        assert_eq!(replay.status.item_count, before.item_count);
        assert!(!directory.exists());
        assert!(path.join("manifest.json").is_file());
    }
}

// Nghiệm thu P-A26 ca 3: cờ bật tại commit lô đầu, trước khi vào lô ghi các liên kết.
#[test]
// Nghiệm thu P-A42 ca 4 và 10, hồi quy, xanh trên mã cũ.
fn cancels_at_committed_batch_boundary_and_then_resumes() {
    let source = Fixture::new();
    let mut target = receiver();
    let (path, anchors, links) = packages_with_linked_batches(&source, &target, true);
    let mut codecs = readers(&links);
    codecs.register(&anchors).unwrap();
    let job = Uuid::new_v4();
    let staged = stage_import_package(target.vault(), &path, job, &codecs).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let commits = Arc::new(AtomicUsize::new(0));
    let flags = Arc::clone(&cancel);
    let counter = Arc::clone(&commits);
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute("CREATE TEMP TABLE cancel_test (value INTEGER)", [])?;
            tx.commit_hook(Some(move || {
                // Đếm giao dịch cài hook, đưa job vào hàng, mở lần chạy rồi đến lô nguồn và lô hai mục.
                if counter.fetch_add(1, Ordering::SeqCst) == 4 {
                    flags.store(true, Ordering::SeqCst);
                }
                false
            }))?;
            Ok(())
        })
        .unwrap();
    let request = ImportRequest {
        decisions: [(anchors.ids[0], ImportDecision::Copy)].into(),
        ..Default::default()
    };
    let result = vault_import_with_cancel(target.vault(), staged, &codecs, &request, &cancel);
    assert!(cancel.load(Ordering::SeqCst));
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    reopen(&mut target);
    assert_eq!(
        target.vault().job_status(job).unwrap().phase,
        JobPhase::Cancelled
    );
    let before = items(&target, job);
    assert!(
        before
            .iter()
            .any(|item| item.0 == format!("test_anchors:test_link:{}", anchors.story))
    );
    assert_eq!(
        target
            .vault()
            .read(DbFile::Workspace, |db| Ok(business_rows(db)))
            .unwrap(),
        (1, 2)
    );
    receive(&target, &path, job, &codecs, &request).unwrap();
    // Bản sao chỉ xuất hiện khi nạp. Nhóm đã bền không kiểm lại.
    let checks = anchors.checks.lock().unwrap();
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].len(), 2);
    assert!(checks[0].iter().any(|r| link_ids(r).0 == anchors.ids[0]));
    let loads = anchors.loads.lock().unwrap();
    assert_eq!(loads.len(), 1);
    assert_eq!(loads[0].len(), 2);
    assert!(loads[0].iter().all(|r| link_ids(r).0 != anchors.ids[0]));
    assert_eq!(*loads, *anchors.verifies.lock().unwrap());
    let pending = links.checks.lock().unwrap();
    assert_eq!(pending.len(), 2);
    assert_eq!(pending[0], pending[1]);
    assert_eq!(pending[0].len(), 3);
    assert_copied_links(&target, &before, job, anchors.ids[0]);
    assert_eq!(
        target
            .vault()
            .read(DbFile::Workspace, |db| Ok(db.query_row(
                "SELECT count(*) FROM import_receipts WHERE job_id=?1",
                [job.as_bytes()],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        1
    );
}

// Nghiệm thu P-A26 ca 4: lỗi đầy sau khi chép 7 byte vào tệp đích thật.
#[test]
fn staging_disk_full_is_a_workspace_error_after_partial_copy() {
    let source = Fixture::new();
    let story = story(&source);
    lib_chapter_create(
        source.vault(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: crate::common::id::StoryId(story),
            context_id: None,
            volume_id: None,
        },
        2,
    )
    .unwrap();
    let path = capture(&source, story, &CodecRegistry::default());
    let codecs = RestoreCodecRegistry::default();
    let mut target = receiver();
    let before = target.workspace();
    let clock = TestClock::new(1);
    let job = Uuid::new_v4();
    let point = "import.stage_copy";
    let (stage, visits) = with_faults(
        &[(
            point,
            NonZeroUsize::MIN,
            Fault::DiskFull { bytes_written: 7 },
        )],
        || stage_with_clock(target.vault(), &path, job, &codecs, &clock),
    )
    .unwrap();
    assert_eq!(visits[point], 1);
    assert!(
        fs::read_dir(target.vault().directory())
            .unwrap()
            .all(|entry| !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".tmp-"))
    );
    assert_eq!(target.workspace(), before);
    let error = stage.err().unwrap();
    assert_eq!(error.code, "db.disk_full");
    assert!(error.retry);
    let counts = |target: &Fixture| {
        target
            .vault()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT (SELECT count(*) FROM op_jobs), (SELECT count(*) FROM op_item_results),
                        (SELECT count(*) FROM import_receipts), (SELECT count(*) FROM chapters)",
                    [],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    };
    assert_eq!(counts(&target), (0, 0, 0, 0));

    reopen(&mut target);
    let request = ImportRequest::default();
    let first = receive(&target, &path, job, &codecs, &request)
        .unwrap()
        .status;
    assert_eq!(first.phase, JobPhase::Done);
    assert!(first.item_count > 0);
    assert_eq!(counts(&target), (1, first.item_count, 1, 1));
    let committed = target.workspace().1;
    let replay = receive(&target, &path, job, &codecs, &request)
        .unwrap()
        .status;
    assert_eq!(replay.receipt, first.receipt);
    assert_eq!(counts(&target), (1, first.item_count, 1, 1));
    assert_eq!(target.workspace().1, committed);
    open_package(&path, &CodecRegistry::default()).unwrap();
}

// Nghiệm thu P-A26 ca 4: khóa đường chép theo đúng ngân sách thử lại P-A23.
#[test]
fn staging_sharing_violation_uses_the_package_retry_budget() {
    let source = Fixture::new();
    let (path, links) = package(&source);
    let codecs = readers(&links);
    let mut target = receiver();
    let before = target.workspace();
    let clock = TestClock::new(1);
    let point = "import.stage_copy";
    let job = Uuid::new_v4();
    const ATTEMPTS: usize = 5;
    let schedule = (1..=ATTEMPTS)
        .map(|hit| {
            (
                point,
                NonZeroUsize::new(hit).unwrap(),
                Fault::SharingViolation,
            )
        })
        .collect::<Vec<_>>();
    let (stage, visits) = with_faults(&schedule, || {
        stage_with_clock(target.vault(), &path, job, &codecs, &clock)
    })
    .unwrap();
    assert_eq!(visits[point], ATTEMPTS);
    assert_eq!(clock.monotonic_elapsed(), Duration::from_secs(3));
    assert_eq!(target.workspace(), before);
    let error = stage.err().unwrap();
    assert_eq!(error.code, "op.timeout");
    assert_eq!(
        error.detail.as_deref(),
        Some(r#"{"reason":"share_violation"}"#)
    );

    reopen(&mut target);
    let result = receive(&target, &path, job, &codecs, &ImportRequest::default()).unwrap();
    assert_eq!(result.status.phase, JobPhase::Done);
}

// Nghiệm thu P-A26 ca kề bên: tên vùng tạm đã có mà thiếu căn cứ.
#[test]
fn staging_preserves_an_existing_directory_without_proof() {
    let source = Fixture::new();
    let (path, links) = package(&source);
    let target = receiver();
    let job = Uuid::new_v4();
    let directory = target.vault().directory().join(format!(".tmp-{job}"));
    fs::create_dir(&directory).unwrap();
    let existing = directory.join("existing");
    fs::write(&existing, b"keep").unwrap();

    let result = stage_import_package(target.vault(), &path, job, &readers(&links));
    assert_eq!(result.err().unwrap().code, "conflict.state");
    assert_eq!(fs::read(existing).unwrap(), b"keep");
}

#[derive(Default)]
struct CommitObservations {
    previous: (i64, i64),
    business: usize,
}

impl CommitObservations {
    fn observe(&mut self, db: &Connection) {
        let current = db
            .query_row(
                "SELECT (SELECT count(*) FROM stories), (SELECT count(*) FROM pkg_foreign_records)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        self.business += usize::from(current != self.previous);
        self.previous = current;
    }
}

// Nghiệm thu P-A26 ca 5: đếm dữ liệu đã commit qua kết nối đọc độc lập, kể cả trước lượt lặp.
#[test]
fn counts_business_commits_and_replays_without_advancing_the_mark() {
    let source = Fixture::new();
    let (path, _) = package(&source);
    let codecs = RestoreCodecRegistry::default();
    let target = receiver();
    let observations = Arc::new(Mutex::new(CommitObservations::default()));
    let observer = Arc::clone(&observations);
    let db_path = target.vault().directory().join("workspace.sqlite3");
    let reader =
        Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE workspace_marks SET commit_seq = 41", [])?;
            tx.commit_hook(Some(move || {
                observer.lock().unwrap().observe(&reader);
                false
            }))?;
            Ok(())
        })
        .unwrap();
    let committed = || {
        let reader =
            Connection::open_with_flags(&db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap();
        let mut counts = observations.lock().unwrap();
        counts.observe(&reader);
        counts.business
    };
    let request = ImportRequest {
        allow_partial: true,
        ..Default::default()
    };
    let job = Uuid::new_v4();
    let first = receive(&target, &path, job, &codecs, &request).unwrap();
    let k = committed();
    assert_eq!(k, 2);
    assert_eq!(target.workspace().1, 41 + k as i64);
    // Hồi quy, xanh trên mã cũ khi gửi lại theo chế độ cập nhật với job mới.
    receive(&target, &path, Uuid::new_v4(), &codecs, &request).unwrap();
    assert_eq!(committed(), k);
    assert_eq!(target.workspace().1, 41 + k as i64);
    let replay = receive(&target, &path, job, &codecs, &request).unwrap();
    assert_eq!(replay.status.receipt, first.status.receipt);
    assert_eq!(committed(), k);
    assert_eq!(target.workspace().1, 41 + k as i64);
}

// Nghiệm thu P-A42 ca kề 9: hai nhóm gốc qua cả ZIP và thư mục, không dừng ở lỗi đầu.
#[test]
fn preview_reports_each_module_in_both_formats() {
    let source = Fixture::new();
    let target = receiver();
    let (path, mut anchors, mut links) = packages_with_linked_batches(&source, &target, false);
    anchors.conflict = true;
    links.conflict = true;
    let mut writers = CodecRegistry::default();
    let mut restore = RestoreCodecRegistry::default();
    for codec in [&anchors, &links] {
        writers.register(codec).unwrap();
        restore.register(codec).unwrap();
    }
    let archive = super::zip_cases::archive_package(&source, &path);
    for package in [&path, &archive] {
        let preview = vault_import_preview(target.vault(), package, &writers, &restore).unwrap();
        assert_eq!(preview.conflicts.len(), 2);
        // Nghiệm thu P-A64 ca 10: gộp xung đột của lô phụ vào Truyện.
        assert!(
            preview
                .items
                .iter()
                .any(|i| i.id == links.story && !i.take_incoming_allowed)
        );
        for (conflict, codec) in preview.conflicts.iter().zip([&anchors, &links]) {
            assert_eq!(conflict.module, codec.name);
            let mut ids = codec.ids.clone();
            ids.sort();
            let mut checks = codec.checks.lock().unwrap();
            assert_eq!(checks.len(), 1);
            assert_eq!(
                checks
                    .pop()
                    .unwrap()
                    .iter()
                    .map(|r| link_ids(r).0)
                    .collect::<Vec<_>>(),
                ids
            );
        }
    }
}

#[path = "parent_children.rs"]
mod parent_children;

#[path = "copy_rules.rs"]
mod copy_rules;

// Nghiệm thu P-A64 ca 1–4, 13: đo cùng gói trước và sau từng lựa chọn. Ba mục bị khóa vì Doc đã dời:
// đổi tên thì nay nhận được (P-G28).
#[test]
fn preview_counts_and_decisions_agree() {
    let source = Fixture::new();
    let s = story(&source);
    let codecs = RestoreCodecRegistry::default();
    let capture_story = || capture(&source, s, &CodecRegistry::default());
    let mut chapters = Vec::new();
    let mut base = None;
    for i in 0..137 {
        if i == 123 {
            base = Some(capture_story());
        }
        let c = lib_chapter_create(
            source.vault(),
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: crate::common::id::StoryId(s),
                context_id: None,
                volume_id: None,
            },
            i + 2,
        )
        .unwrap();
        source
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title='Chapter' WHERE chapter_id=?1",
                    [c.chapter_id.0.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        chapters.push(c);
    }
    let path = capture_story();
    let base = base.unwrap();
    let empty = basic_preview(&receiver(), &base).unwrap();
    assert_eq!(empty.new_count, 124);
    let prepare = || {
        let target = receiver();
        receive(
            &target,
            &base,
            Uuid::new_v4(),
            &codecs,
            &ImportRequest::default(),
        )
        .unwrap();
        target
            .vault()
            .write(DbFile::Workspace, |tx| {
                // Đổi vòng Doc của ba Chương đầu.
                for c in &chapters[..3] {
                    tx.execute(
                        "DELETE FROM chapter_docs WHERE chapter_id=?1",
                        [c.chapter_id.0.as_bytes()],
                    )?;
                }
                for (i, c) in chapters[..3].iter().enumerate() {
                    tx.execute(
                        "INSERT INTO chapter_docs (context_id,chapter_id,doc_id,role_code)
                         SELECT context_id,chapter_id,?2,'main' FROM chapter_placements
                         WHERE chapter_id=?1",
                        params![
                            c.chapter_id.0.as_bytes(),
                            chapters[(i + 1) % 3].doc_id.0.as_bytes()
                        ],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        target
    };
    let mut conflict_revision = None;
    // Giữ nguyên bản máy bất biến. Sửa tải của đúng một revision trong gói thử.
    let header: PackageManifest = serde_json::from_value(manifest(&path)).unwrap();
    for file in header
        .files
        .iter()
        .filter(|file| file.path.starts_with("records/documents/"))
    {
        let mut bytes = Vec::new();
        for line in fs::read_to_string(path.join(&file.path)).unwrap().lines() {
            let mut row: Value = serde_json::from_str(line).unwrap();
            if row["kind"] == "doc_revision" && row["doc_id"] == json!(chapters[3].doc_id.0) {
                conflict_revision = Some(row["id"].clone());
                row["saved_utc_ms"] = json!(999);
            }
            serde_json::to_writer(&mut bytes, &row).unwrap();
            bytes.push(b'\n');
        }
        rewrite(&path, &file.path, "records", &bytes);
    }
    let revision_key = format!(
        "doc_revision:{}",
        json!({"revision_id":conflict_revision.unwrap()})
    );
    let choices = chapters[..3]
        .iter()
        .map(|c| c.chapter_id.0)
        .collect::<Vec<_>>();
    // Giữ đủ trước. Mỗi lần bỏ đúng một lựa chọn trên bản đích dựng lại từ cùng gói nền.
    for omitted in std::iter::once(None).chain(choices.iter().copied().map(Some)) {
        let target = prepare();
        let preview = basic_preview(&target, &path).unwrap();
        assert_eq!(
            (preview.new_count, preview.same_count, preview.items.len()),
            (14, 120, 4)
        );
        let mut req = ImportRequest::default();
        for (index, item) in preview.items.iter().enumerate() {
            assert_eq!(item.id, chapters[index].chapter_id.0);
            assert_eq!(item.chapter_no, Some(index as i64 + 1));
            assert!(!item.take_incoming_allowed);
            assert_eq!(item.identity_conflict, index == 3);
            assert_eq!(
                item.take_incoming_blocked.as_deref(),
                Some(if index == 3 {
                    "identity_conflict"
                } else {
                    "doc_moved"
                })
            );
            if !item.identity_conflict {
                assert_eq!((item.local_utc_ms, item.incoming_utc_ms), (None, None));
                if Some(item.id) != omitted {
                    req.decisions.insert(item.id, ImportDecision::KeepLocal);
                }
            }
        }
        let receipt = receive(&target, &path, Uuid::new_v4(), &codecs, &req)
            .unwrap()
            .status
            .receipt
            .unwrap();
        let pending = receipt["unresolved_items"].as_array().unwrap();
        let (identity, regular): (Vec<_>, Vec<_>) = pending
            .iter()
            .partition(|v| v["outcome"]["detail"]["kind"] == "identity");
        assert_eq!(identity.len(), 1, "{pending:?}");
        assert_eq!(identity[0]["item_key"], revision_key);
        assert_eq!(regular.is_empty(), omitted.is_none(), "{pending:?}");
        if let Some(id) = omitted {
            let doc = chapters
                .iter()
                .find(|c| c.chapter_id.0 == id)
                .unwrap()
                .doc_id
                .0
                .to_string();
            assert!(
                regular
                    .iter()
                    .all(|item| item["item_key"].as_str().unwrap().contains(&doc)),
                "{pending:?}"
            );
        }
    }
}

// Nghiệm thu P-A64 ca 13: cấu hình có quyết định theo Truyện.
#[test]
fn preview_feature_change() {
    for keep in [true, false] {
        let f = Fixture::new();
        f.initialize_vault_id();
        let s = story(&f);
        f.vault().write(DbFile::Workspace,|tx|{
        tx.execute("INSERT INTO feature_overrides (target_id,target_kind,feature_key,enabled,pinned,updated_utc_ms) VALUES (?1,'story','m07.props',0,0,10)",[s.as_bytes()])?;
        Ok(())
    }).unwrap();
        let path = capture(&f, s, &CodecRegistry::default());
        f.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE feature_overrides SET enabled=1", [])?;
                Ok(())
            })
            .unwrap();
        let p = basic_preview(&f, &path).unwrap();
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.items[0].id, s);
        assert!(p.items[0].take_incoming_allowed);

        let req = ImportRequest {
            decisions: keep
                .then_some((p.items[0].id, ImportDecision::KeepLocal))
                .into_iter()
                .collect(),
            allow_partial: false,
        };
        let report = receive(
            &f,
            &path,
            Uuid::new_v4(),
            &RestoreCodecRegistry::default(),
            &req,
        )
        .unwrap()
        .status
        .receipt
        .unwrap();
        let pending = report["unresolved_items"].as_array().unwrap();
        assert_eq!(pending.len(), usize::from(!keep));
        if !keep {
            assert_eq!(
                pending[0]["item_key"],
                format!(
                    "feature_override:{}",
                    json!({"target_id":s,"feature_key":"m07.props"})
                )
            );
        }
    }
}

// Nghiệm thu P-A64 ca 9: lô không có bộ đọc không làm tăng số mục.
#[test]
fn preview_unknown_module() {
    let f = Fixture::new();
    let (path, links) = package(&f);
    let p = basic_preview(&f, &path).unwrap();
    assert_eq!(p.unsupported_codecs, [links.name]);
    assert_eq!((p.new_count, p.same_count, p.items.len()), (0, 1, 0));
}

// Nghiệm thu P-G46: ca 3, hồi quy, xanh trên mã cũ. Biên nhận nói đã lấy mà kho không có lần ghi nào.
// Ca 6: chạy tiếp sau khi ngắt vẫn trả đúng Truyện đích, kể cả khi đích là bản sao.
#[test]
fn a_resumed_import_names_its_target_but_never_trusts_an_unwritten_receipt() {
    for copied in [false, true] {
        let source = Fixture::new();
        let (path, links) = package(&source);
        let codecs = readers(&links);
        let story = source.vault().read(DbFile::Workspace, |db| {
            Ok(db
                .query_row("SELECT story_id FROM stories", [], |row| row.get(0))
                .map(Uuid::from_bytes)?)
        });
        let story = story.unwrap();
        let mut target = receiver();
        let mark = target.workspace().1;
        let job = Uuid::new_v4();
        let request = ImportRequest {
            decisions: copied
                .then_some((story, ImportDecision::Copy))
                .into_iter()
                .collect(),
            ..ImportRequest::default()
        };
        for (point, nth) in [
            ("import.after_batch_commit", 1),
            ("import.after_final_commit", 1),
        ] {
            let stops = [(point, NonZeroUsize::new(nth).unwrap())];
            let (result, _) =
                with_breakpoints(&stops, || receive(&target, &path, job, &codecs, &request))
                    .unwrap();
            assert!(is_breakpoint(&result.unwrap_err(), point));
            reopen(&mut target);
        }
        let committed = target.workspace().1;
        let set_mark = |mark| {
            target
                .vault()
                .write(DbFile::Workspace, |tx| {
                    tx.execute("UPDATE workspace_marks SET commit_seq=?1", [mark])?;
                    Ok(())
                })
                .unwrap();
        };
        set_mark(mark);
        assert_eq!(
            receive(&target, &path, job, &codecs, &request)
                .unwrap_err()
                .code,
            "db.integrity"
        );
        set_mark(committed);
        let stored = target.vault().read(DbFile::Workspace, |db| {
            Ok(db
                .query_row("SELECT story_id FROM stories", [], |row| row.get(0))
                .map(Uuid::from_bytes)?)
        });
        let stored = stored.unwrap();
        assert_eq!(stored != story, copied);
        for _ in 0..2 {
            let replay = receive(&target, &path, job, &codecs, &request).unwrap();
            assert_eq!(replay.target_scope_id, Some(stored));
        }
    }
}
