use std::{
    cell::Cell,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};

use super::*;
use crate::common::{UtcMs, clock::Clock, error::AppError};

pub(super) fn add_story(fixture: &Fixture, title: &str) -> PackageScope {
    let id = Uuid::new_v4();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO objects (object_id,kind,owner_part,created_utc_ms,updated_utc_ms)
                    VALUES (?1,'story','n2',1,1)",
                [id.as_bytes()],
            )?;
            tx.execute("INSERT INTO scopes VALUES (?1,'story',1)", [id.as_bytes()])?;
            tx.execute(
                "INSERT INTO stories (story_id,title,created_utc_ms,updated_utc_ms)
                    VALUES (?1,?2,1,1)",
                params![id.as_bytes(), title],
            )?;
            Ok(())
        })
        .unwrap();
    PackageScope::Story(id)
}

fn pointer(root: &Path) -> publications::Generation {
    serde_json::from_slice(&fs::read(root.join("current.json")).unwrap()).unwrap()
}

// Nghiệm thu P-A16 ca 13: dấu ngoài đổi dù mốc Workspace không đổi.
#[test]
fn c13_dependency_stamp_change_requires_catch_up() {
    let fixture = Fixture::new();
    let scope = add_story(&fixture, "Truyện");
    set_mark(&fixture.vault, 41);
    let stamp = AtomicU32::new(7);
    let read = |tx: &rusqlite::Transaction<'_>| {
        assert_eq!(workspace_commit_seq(tx)?, 41);
        Ok(Some(stamp.load(Ordering::Relaxed).to_string()))
    };
    let request = BackupRequest {
        policy: BackupPolicy::CatchUp,
        shared_dependencies: Some(&read),
        journal_last_write: None,
        ..manual(&fixture.destination, scope)
    };
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let initial = publish(&fixture, &request);
    assert_eq!(
        backup
            .status(&request, &CodecRegistry::default())
            .unwrap()
            .state,
        BackupState::UpToDate
    );
    assert_eq!(publish(&fixture, &request), initial);

    stamp.store(8, Ordering::Relaxed);
    assert_eq!(fixture.mark(), 41);
    assert_eq!(
        backup
            .status(&request, &CodecRegistry::default())
            .unwrap()
            .state,
        BackupState::Pending
    );
    let next = publish(&fixture, &request);
    assert_ne!(initial.id, next.id);
    assert_eq!(next.commit_seq, 41);
    let marks = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            let mut stmt = conn.prepare(
                "SELECT shared_deps_stamp FROM backup_publications ORDER BY shared_deps_stamp",
            )?;
            Ok(stmt
                .query_map([], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap();
    assert_eq!(marks, ["7", "8"]);
}

// Nghiệm thu P-A16 ca 14: giữ thế hệ cũ đến khi chỉ dấu mới đã đọc kiểm.
#[test]
fn c14_prunes_only_after_new_pointer_can_be_read() {
    let fixture = Fixture::new();
    let scope = add_story(&fixture, "Giữ thế hệ");
    let req = manual(&fixture.destination, scope);
    let root = backup_root(&fixture.vault, &req);
    let initial = publish(&fixture, &req);
    for _ in 1..5 {
        publish(&fixture, &req);
    }
    set_mark(&fixture.vault, 42);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let publication = backup.queue.publication(&root);
    let job = Uuid::new_v4();
    let mut saw_six = false;
    let (new, status) = thread::scope(|threads| {
        let (start_read, start) = channel();
        let (reader_started, ready) = channel();
        let backup = &backup;
        let req = &req;
        let vault = &fixture.vault;
        let clock = fixture.clock.as_ref();
        let reader = threads.spawn(move || {
            start.recv_timeout(Duration::from_secs(10)).unwrap();
            assert!(publication.try_read().is_err());
            reader_started.send(()).unwrap();
            Backup::new(vault, clock)
                .status(req, &CodecRegistry::default())
                .unwrap()
        });
        let new = backup
            .run_observed(
                job,
                req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
                &mut |boundary| {
                    if matches!(boundary, Boundary::BeforePrune) {
                        assert_eq!(pointer(&root).id, job);
                        assert_eq!(coverage(&fixture.vault).last(), Some(&42));
                        assert!(initial.directory.is_dir());
                        assert_eq!(
                            fs::read_dir(&root)
                                .unwrap()
                                .filter(|entry| entry.as_ref().unwrap().path().is_dir())
                                .count(),
                            6
                        );
                        start_read.send(()).unwrap();
                        ready.recv_timeout(Duration::from_secs(10)).unwrap();
                        saw_six = true;
                    }
                    Ok(())
                },
                |path| fs2::available_space(path),
            )
            .unwrap();
        (new, reader.join().unwrap())
    });
    assert!(saw_six);
    assert!(!initial.directory.exists());
    assert_eq!(status.generations.len(), 5);
    assert_eq!(status.generations.last(), Some(&new));
    assert_eq!(status.coverage.unwrap().generation_id, new.id);
}

// Nghiệm thu P-A16 ca 15: hỏng chỉ dấu và gói mới nhất, chọn gói hợp lệ liền trước.
#[test]
fn c15_bad_pointer_skips_corrupt_newer_bundle() {
    let fixture = Fixture::new();
    let scope = add_story(&fixture, "Kiểm lại");
    let req = manual(&fixture.destination, scope);
    let first = publish(&fixture, &req);
    let second = publish(&fixture, &req);
    let broken = publish(&fixture, &req);
    let root = backup_root(&fixture.vault, &req);
    fs::write(root.join("current.json"), b"not a pointer").unwrap();
    fs::write(
        broken.directory.join(BACKUP_PACKAGE).join("manifest.json"),
        b"invalid",
    )
    .unwrap();
    let status = Backup::new(&fixture.vault, fixture.clock.as_ref())
        .status(&req, &CodecRegistry::default())
        .unwrap();
    assert_eq!(pointer(&root).id, second.id);
    assert_eq!(status.generations, [first, second]);
    assert!(broken.directory.exists());
}

// Nghiệm thu P-A16 ca 16: hai phạm vi cùng kho dùng chung hàng đợi, kể cả hai yêu cầu một Truyện.
#[test]
fn c16_serializes_same_and_different_story_jobs() {
    for same_story in [true, false] {
        let fixture = Fixture::new();
        let first = add_story(&fixture, "Truyện 1");
        let second = if same_story {
            first
        } else {
            add_story(&fixture, "Truyện 2")
        };
        let fixture = &fixture;
        let first_request = BackupRequest {
            policy: BackupPolicy::SessionEnd,
            ..manual(&fixture.destination, first)
        };
        let second_request = BackupRequest {
            policy: BackupPolicy::SessionEnd,
            ..manual(&fixture.destination, second)
        };
        let shared = Backup::new(&fixture.vault, fixture.clock.as_ref());
        let (at_first_tx, first_started) = channel();
        let (release, wait_for_release) = channel();
        thread::scope(|scope| {
            let a = scope.spawn(move || {
                Backup::new(&fixture.vault, fixture.clock.as_ref())
                    .run_observed(
                        Uuid::new_v4(),
                        &first_request,
                        &CodecRegistry::default(),
                        &AtomicBool::new(false),
                        &mut |boundary| {
                            if matches!(boundary, Boundary::Capture(Phase::BeforeSnapshot)) {
                                at_first_tx.send(()).unwrap();
                                wait_for_release
                                    .recv_timeout(Duration::from_secs(5))
                                    .unwrap();
                            }
                            Ok(())
                        },
                        |path| fs2::available_space(path),
                    )
                    .unwrap()
            });
            first_started.recv_timeout(Duration::from_secs(5)).unwrap();
            let status = shared
                .status(
                    &manual(&fixture.destination, first),
                    &CodecRegistry::default(),
                )
                .unwrap();
            assert_eq!(status.state, BackupState::Running);
            let b = scope.spawn(move || publish(fixture, &second_request));
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                let state = super::super::lock(&shared.queue.state);
                if !state.waiting.is_empty() {
                    assert_eq!(state.active, Some((first, true)));
                    break;
                }
                drop(state);
                assert!(Instant::now() < deadline);
                thread::yield_now();
            }
            release.send(()).unwrap();
            let (first, second) = (a.join().unwrap(), b.join().unwrap());
            assert_eq!(first.id == second.id, same_story);
        });
    }
}

// Nghiệm thu P-A16 ca 17: sao chụp SQLite riêng cho nhật ký WAL tới mốc 90.
#[test]
fn c17_library_journal_is_separate_and_does_not_advance_coverage() {
    let fixture = Fixture::new();
    let req = manual(&fixture.destination, PackageScope::Library);
    let vault_id = support::source(&fixture.vault, req.scope).unwrap().vault_id;
    fixture
        .vault
        .write(DbFile::Journal, |tx| {
            tx.execute(
                "INSERT INTO journal_info VALUES (1,?1,1,90)
             ON CONFLICT(singleton) DO UPDATE SET created_utc_ms = 90",
                [vault_id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let mut journal_advanced = false;
    let generation = backup
        .run_observed(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if matches!(boundary, Boundary::Capture(Phase::AfterBatch(_))) && !journal_advanced
                {
                    fixture.vault.write(DbFile::Journal, |tx| {
                        tx.execute("UPDATE journal_info SET created_utc_ms = 91", [])?;
                        Ok(())
                    })?;
                    journal_advanced = true;
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap();
    assert!(journal_advanced);
    let journal = rusqlite::Connection::open_with_flags(
        generation.directory.join(publications::JOURNAL),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let stamp: i64 = journal
        .query_row("SELECT created_utc_ms FROM journal_info", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(stamp, 90);
    let current: i64 = fixture
        .vault
        .read(DbFile::Journal, |conn| {
            Ok(
                conn.query_row("SELECT created_utc_ms FROM journal_info", [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(current, 91);
    assert_eq!(coverage(&fixture.vault), [41]);
    let stories = add_story(&fixture, "Chỉ Truyện");
    let story = publish(&fixture, &manual(&fixture.destination, stories));
    let opened = open_package(
        &story.directory.join(BACKUP_PACKAGE),
        &CodecRegistry::default(),
    )
    .unwrap();
    assert!(
        !opened
            .manifest
            .files
            .iter()
            .any(|file| file.path.contains("journal"))
    );
    assert!(!story.directory.join(publications::JOURNAL).exists());
}

// Nghiệm thu P-A16 ca 18: Viết tiếp đã mở trong khi lần bù còn bị giữ trước chụp.
#[test]
fn c18_resume_returns_before_background_catch_up_finishes() {
    let fixture = Fixture::new();
    let (editor, target) = independent_doc(&fixture.vault);
    let scope = PackageScope::LibraryItem(target.doc_id.0);
    let (schedule, queued) = channel();
    let (started, wait_started) = channel();
    let (release, wait_release) = channel();
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let req = BackupRequest {
        policy: BackupPolicy::CatchUp,
        ..manual(&fixture.destination, scope)
    };
    assert_eq!(
        backup
            .status(&req, &CodecRegistry::default())
            .unwrap()
            .state,
        BackupState::Pending
    );
    let fixture = &fixture;
    thread::scope(|scope| {
        let req = &req;
        let worker = scope.spawn(move || {
            queued.recv_timeout(Duration::from_secs(5)).unwrap();
            Backup::new(&fixture.vault, fixture.clock.as_ref())
                .run_observed(
                    Uuid::new_v4(),
                    req,
                    &CodecRegistry::default(),
                    &AtomicBool::new(false),
                    &mut |boundary| {
                        if matches!(boundary, Boundary::Capture(Phase::BeforeSnapshot)) {
                            started.send(()).unwrap();
                            wait_release.recv_timeout(Duration::from_secs(5)).unwrap();
                        }
                        Ok(())
                    },
                    |path| fs2::available_space(path),
                )
                .unwrap()
        });
        let resumed = Cell::new(false);
        let opened = backup
            .after_resume(
                || {
                    let open = editor.ed_doc_open(open_doc(target))?;
                    resumed.set(true);
                    Ok(open)
                },
                || {
                    assert!(resumed.get());
                    schedule.send(()).unwrap();
                },
            )
            .unwrap();
        assert_ne!(opened.revision_id, Uuid::nil());
        wait_started.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(coverage(&fixture.vault).is_empty());
        release.send(()).unwrap();
        assert_eq!(worker.join().unwrap().commit_seq, fixture.mark());
    });
    assert_eq!(
        backup
            .status(&req, &CodecRegistry::default())
            .unwrap()
            .state,
        BackupState::UpToDate
    );
}

// Nghiệm thu P-A16 N4: Windows đọc cùng thế hệ qua hai dạng chữ của đích dài có dấu.
#[cfg(windows)]
#[test]
fn long_unicode_windows_paths_keep_one_generation() {
    let fixture = Fixture::new();
    let prefix = fixture.destination.join("thư mục dài".repeat(22));
    let selected = prefix.join("Đích có dấu");
    fs::create_dir_all(&selected).unwrap();
    let scope = add_story(&fixture, "Đường dài");
    let generation = publish(&fixture, &manual(&selected, scope));
    assert!(
        generation
            .package_directory()
            .join("manifest.json")
            .to_string_lossy()
            .encode_utf16()
            .count()
            > 260
    );
    let alias = prefix.join("ĐÍCH CÓ DẤU");
    let req = manual(&alias, scope);
    let status = Backup::new(&fixture.vault, fixture.clock.as_ref())
        .status(&req, &CodecRegistry::default())
        .unwrap();
    assert_eq!(status.generations, [generation]);
}

fn generation_bytes(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                generation_bytes(&entry.path())
            } else {
                entry.metadata().unwrap().len()
            }
        })
        .sum()
}

// Nghiệm thu P-A16 vòng 1 B1: thiếu đúng một byte thì chưa được ghi lô.
#[test]
fn review_r1_b1_destination_one_byte_short_never_writes_batch() {
    let fixture = Fixture::new();
    let scope = add_story(&fixture, "Kích thước tuần tự");
    let req = manual(&fixture.destination, scope);
    let previous = publish(&fixture, &req);
    let root = backup_root(&fixture.vault, &req);
    let manifest = generation_bytes(&previous.directory);
    let marker = fs::metadata(root.join("current.json")).unwrap().len();
    let required = manifest + marker;
    let workspace = fixture.workspace.canonicalize().unwrap();
    let destination = fixture.destination.canonicalize().unwrap();
    let workspace_reserve = || {
        ["workspace.sqlite3", "workspace.sqlite3-wal"]
            .into_iter()
            .filter_map(|name| fs::metadata(workspace.join(name)).ok().map(|m| m.len()))
            .max()
            .unwrap()
    };
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let mut batches = 0;
    let stopped = backup.run_observed(
        Uuid::new_v4(),
        &req,
        &CodecRegistry::default(),
        &AtomicBool::new(false),
        &mut |boundary| {
            if matches!(boundary, Boundary::Capture(Phase::AfterBatch(_))) {
                batches += 1;
            }
            Ok(())
        },
        |path| {
            Ok(if path == destination {
                workspace_reserve() + required - 1
            } else {
                u64::MAX
            })
        },
    );
    assert_eq!(batches, 0);
    assert_eq!(stopped.unwrap_err().code, "io.disk_full");
    assert_eq!(pointer(&root).id, previous.id);
    assert_eq!(coverage(&fixture.vault), [previous.commit_seq]);
    assert_eq!(
        backup
            .run_observed(
                Uuid::new_v4(),
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
                &mut |_| Ok(()),
                |path| Ok(if path == destination {
                    workspace_reserve() + required
                } else {
                    u64::MAX
                }),
            )
            .unwrap()
            .commit_seq,
        previous.commit_seq,
    );
}

// Nghiệm thu P-A16 vòng 1 B2: thư mục thế hệ hỏng cũng tính vào giới hạn trên đĩa.
#[test]
fn review_r1_b2_managed_corruption_counts_towards_retention() {
    let fixture = Fixture::new();
    let scope = add_story(&fixture, "Giới hạn trên đĩa");
    let req = manual(&fixture.destination, scope);
    let root = backup_root(&fixture.vault, &req);
    let mut prior: Vec<_> = (0..5).map(|_| publish(&fixture, &req)).collect();
    let damaged = prior.pop().unwrap();
    fs::write(
        damaged.package_directory().join("manifest.json"),
        b"invalid",
    )
    .unwrap();
    let guard = prior.last().unwrap();
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let job = Uuid::new_v4();
    let mut saw_prior_at_prune = false;
    let newest = backup
        .run_observed(
            job,
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if matches!(boundary, Boundary::BeforePrune) {
                    assert_eq!(pointer(&root).id, job);
                    saw_prior_at_prune = damaged.directory.is_dir() && guard.directory.is_dir();
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap();
    let on_disk = fs::read_dir(&root)
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().is_dir())
        .count();
    assert_eq!(on_disk, 5);
    assert!(saw_prior_at_prune);
    assert!(!damaged.directory.exists());
    let verified = backup
        .status(&req, &CodecRegistry::default())
        .unwrap()
        .generations;
    assert_eq!(&verified[verified.len() - 2..], &[guard.clone(), newest]);
}

// Nghiệm thu P-A16 vòng 1 B3: đọc danh sách đang chạy giữ thế hệ cũ, rồi thấy thế hệ vừa chốt.
#[test]
fn review_r1_b3_running_status_keeps_verified_generation_and_coverage() {
    let fixture = Fixture::new();
    let prior = seed_publication_40(&fixture);
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let mut seen = 0;
    let root = backup_root(&fixture.vault, &req);
    let before = fs::read(root.join("current.json")).unwrap();
    let published = backup
        .run_observed(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if matches!(
                    boundary,
                    Boundary::Capture(Phase::BeforeSnapshot | Phase::AfterAsset)
                        | Boundary::AfterRename
                ) {
                    let status = backup.status(&req, &CodecRegistry::default())?;
                    assert_eq!(status.state, BackupState::Running);
                    assert_eq!(status.generations.as_slice(), std::slice::from_ref(&prior));
                    let verified = status.coverage.unwrap();
                    assert_eq!(verified.generation_id, prior.id);
                    assert_eq!(verified.commit_seq, 40);
                    assert_eq!(verified.scope, req.scope);
                    assert_eq!(
                        verified.source_vault_id,
                        support::source(&fixture.vault, req.scope)?.vault_id
                    );
                    assert_eq!(verified.policy_version, req.policy_version);
                    assert_eq!(fs::read(root.join("current.json"))?, before);
                    assert_eq!(coverage(&fixture.vault), [40]);
                    seen += 1;
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap();
    assert_eq!(seen, 5);
    let status = backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_eq!(status.coverage.as_ref().unwrap().commit_seq, 41);
    assert_eq!(status.generations, [prior, published]);
    assert_eq!(coverage(&fixture.vault), [40, 41]);
}

// Nghiệm thu P-A16 vòng 1 B4: attempt đã chạy bền trước snapshot và không giữ giao dịch trong lúc chép.
#[test]
fn review_r1_b4_job_attempt_runs_during_io_and_finalizes_once() {
    use crate::foundation::n1_vault::jobs::JobPhase;
    let fixture = Fixture::new();
    fixture.add_assets();
    let req = manual(&fixture.destination, PackageScope::Library);
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let job = Uuid::new_v4();
    let mut allowed_commit = false;
    let published = backup.run_observed(
        job, &req, &CodecRegistry::default(), &AtomicBool::new(false),
        &mut |boundary| {
            if matches!(boundary, Boundary::Capture(Phase::BeforeSnapshot | Phase::AfterAsset)) {
                assert_eq!(fixture.vault.job_status(job)?.phase, JobPhase::Running);
                let active = fixture.vault.read(DbFile::Workspace, |conn| {
                    Ok(conn.query_row(
                        "SELECT count(*) FROM op_attempts WHERE job_id = ?1 AND started_utc_ms IS NOT NULL AND ended_utc_ms IS NULL",
                        [job.as_bytes()], |row| row.get::<_, i64>(0),
                    )?)
                })?;
                assert_eq!(active, 1);
            }
            if matches!(boundary, Boundary::Capture(Phase::AfterAsset)) && !allowed_commit {
                fixture.vault.write(DbFile::Workspace, |tx| {
                    tx.execute("UPDATE scopes SET created_utc_ms = 42 WHERE scope_kind = 'library'", [])?;
                    Ok(())
                })?;
                allowed_commit = true;
            }
            Ok(())
        },
        |path| fs2::available_space(path),
    ).unwrap();
    assert!(allowed_commit);
    assert_eq!(fixture.vault.job_status(job).unwrap().phase, JobPhase::Done);
    assert_eq!(
        backup
            .run(
                job,
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false)
            )
            .unwrap(),
        published
    );
    let attempts = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT count(*), count(ended_utc_ms) FROM op_attempts WHERE job_id = ?1",
                [job.as_bytes()],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(attempts, (1, 1));
    assert_eq!(fixture.mark(), 42);
    assert_eq!(coverage(&fixture.vault), [41]);
}

// Nghiệm thu P-A16 vòng 2 B3: đọc trước lần đầu worker nạp danh sách đã xác thực.
#[test]
fn review_r2_b3_cold_running_list_reads_committed_coverage_without_recovery() {
    let fixture = Fixture::new();
    let previous = seed_publication_40(&fixture);
    let req = manual(&fixture.destination, PackageScope::Library);
    let root = backup_root(&fixture.vault, &req);
    let saved_pointer = fs::read(root.join("current.json")).unwrap();
    let pending = publications::Generation {
        number: 2,
        id: Uuid::new_v4(),
    };
    let interrupted = Backup::new(&fixture.vault, fixture.clock.as_ref()).run_observed(
        pending.id,
        &req,
        &CodecRegistry::default(),
        &AtomicBool::new(false),
        &mut |boundary| match boundary {
            Boundary::AfterRename => Err(AppError::new("op.cancelled")),
            _ => Ok(()),
        },
        |path| fs2::available_space(path),
    );
    assert_eq!(interrupted.unwrap_err().code, "op.cancelled");
    assert!(root.join(pending.name()).is_dir());
    assert_eq!(fs::read(root.join("current.json")).unwrap(), saved_pointer);
    let stage = root.join(format!(".tmp-{}", Uuid::new_v4()));
    fs::create_dir(&stage).unwrap();
    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
        clock,
    } = fixture;
    drop(vault);

    let reopened = Vault::open(&workspace).unwrap();
    let req = manual(&destination, PackageScope::Library);
    let job = Uuid::new_v4();
    let (stopped, wait_for_stop) = channel();
    let (release, resume) = channel();
    let worker_clock = PauseClock {
        at_retry: false,
        stopped,
        resume: Mutex::new(resume),
        first: AtomicBool::new(true),
        clock: TestClock::new(100),
    };
    let backup = Backup::new(&reopened, clock.as_ref());
    let saved_coverage = coverage(&reopened);
    let (statuses, pending_stage, ptr_during_copy, marks_during_copy, phase) =
        thread::scope(|threads| {
            let vault = &reopened;
            let req = &req;
            let worker = threads.spawn(move || {
                Backup::new(vault, &worker_clock).run(
                    job,
                    req,
                    &CodecRegistry::default(),
                    &AtomicBool::new(false),
                )
            });
            wait_for_stop.recv_timeout(Duration::from_secs(10)).unwrap();
            let phase = reopened.job_status(job).unwrap().phase;
            let listing = backup.status(req, &CodecRegistry::default());
            let ptr_during_copy = fs::read(root.join("current.json")).unwrap();
            // Cùng khoảng trống công bố, sau khi ghi chỉ dấu nhưng trước khi ghi độ phủ.
            fs::write(
                root.join("current.json"),
                serde_json::to_vec(&pending).unwrap(),
            )
            .unwrap();
            let listing_after_pointer = backup.status(req, &CodecRegistry::default());
            fs::write(root.join("current.json"), &saved_pointer).unwrap();
            let observed = (
                [listing, listing_after_pointer],
                stage.is_dir(),
                ptr_during_copy,
                coverage(&reopened),
                phase,
            );
            release.send(()).unwrap();
            worker.join().unwrap().unwrap();
            observed
        });
    assert_eq!(phase, crate::foundation::n1_vault::jobs::JobPhase::Running);
    for status in statuses {
        let status = status.unwrap();
        assert_eq!(status.state, BackupState::Running);
        assert_eq!(
            status.generations.as_slice(),
            std::slice::from_ref(&previous)
        );
        let verified = status.coverage.unwrap();
        assert_eq!(verified.generation_id, previous.id);
        assert_eq!(verified.commit_seq, 40);
    }
    assert_eq!(ptr_during_copy, saved_pointer);
    assert_eq!(marks_during_copy, saved_coverage);
    assert!(pending_stage);
}

struct PauseClock {
    at_retry: bool,
    stopped: Sender<()>,
    resume: Mutex<Receiver<()>>,
    first: AtomicBool,
    clock: TestClock,
}

impl PauseClock {
    fn pause(&self) {
        if self.first.swap(false, Ordering::Relaxed) {
            self.stopped.send(()).unwrap();
            self.resume
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(15))
                .unwrap();
        }
    }
}

impl Clock for PauseClock {
    fn utc_now_ms(&self) -> Result<UtcMs, AppError> {
        self.clock.utc_now_ms()
    }

    fn monotonic_elapsed(&self) -> Duration {
        if !self.at_retry {
            self.pause();
        }
        self.clock.monotonic_elapsed()
    }

    fn wait(&self, elapsed: Duration) {
        if self.at_retry {
            self.pause();
        }
        self.clock.wait(elapsed);
    }
}

// Nghiệm thu P-A16 ca 21: đọc lạnh chờ thử lại manifest cũ nhất trước khi dọn.
#[test]
fn c21_running_list_keeps_its_generations_until_read_finishes() {
    use crate::common::file_ops::{Fault, with_faults};
    use std::{collections::BTreeMap, num::NonZeroUsize};

    let fixture = Fixture::new();
    let req = manual(&fixture.destination, PackageScope::Library);
    let root = backup_root(&fixture.vault, &req);
    let prior: Vec<_> = (37..=41)
        .map(|mark| {
            set_mark(&fixture.vault, mark);
            publish(&fixture, &req)
        })
        .collect();
    set_mark(&fixture.vault, 42);
    let oldest = &prior[0].directory;
    let original_pointer = pointer(&root);
    let open_counts: BTreeMap<_, _> = prior
        .iter()
        .map(|generation| {
            let package =
                open_package(&generation.package_directory(), &CodecRegistry::default()).unwrap();
            (
                generation.directory.clone(),
                package.manifest.files.len() + 1,
            )
        })
        .collect();
    // Cùng thứ tự duyệt thư mục với lượt xác thực. Tiêm vào đúng manifest của bản đầu.
    let before_oldest: usize = root
        .read_dir()
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .take_while(|path| path != oldest)
        .filter_map(|path| open_counts.get(&path))
        .sum();

    let Fixture {
        vault,
        workspace,
        destination,
        _directory,
        clock,
    } = fixture;
    drop(vault);
    let reopened = Vault::open(&workspace).unwrap();
    let req = manual(&destination, PackageScope::Library);
    let job = Uuid::new_v4();
    let (worker_waiting, worker_stopped) = channel();
    let (resume_worker, worker_resume) = channel();
    let (read_waiting, read_stopped) = channel();
    let (resume_read, read_resume) = channel();
    let worker_clock = PauseClock {
        at_retry: false,
        stopped: worker_waiting,
        resume: Mutex::new(worker_resume),
        first: AtomicBool::new(true),
        clock: TestClock::new(100),
    };
    let read_clock = PauseClock {
        at_retry: true,
        stopped: read_waiting,
        resume: Mutex::new(read_resume),
        first: AtomicBool::new(true),
        clock: TestClock::new(100),
    };

    let (listed, before_unblock, oldest_before_unblock, published) = thread::scope(|threads| {
        let (done, publication) = channel();
        let vault = &reopened;
        let req = &req;
        let worker = threads.spawn(move || {
            let result = Backup::new(vault, &worker_clock).run(
                job,
                req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            );
            done.send(()).unwrap();
            result.unwrap()
        });
        worker_stopped
            .recv_timeout(Duration::from_secs(10))
            .unwrap();
        assert_eq!(
            reopened.job_status(job).unwrap().phase,
            crate::foundation::n1_vault::jobs::JobPhase::Running
        );
        let reader = threads.spawn(move || {
            let (result, visits) = with_faults(
                &[(
                    "package.read_file",
                    NonZeroUsize::new(before_oldest + 1).unwrap(),
                    Fault::SharingViolation,
                )],
                || Backup::new(vault, &read_clock).status(req, &CodecRegistry::default()),
            )
            .unwrap();
            assert!(visits["package.read_file"] > before_oldest);
            result
        });
        read_stopped.recv_timeout(Duration::from_secs(10)).unwrap();
        resume_worker.send(()).unwrap();
        let _ = publication.recv_timeout(Duration::from_secs(2));
        let before_unblock = pointer(&root);
        let oldest_before_unblock = oldest.is_dir();
        resume_read.send(()).unwrap();
        (
            reader.join().unwrap(),
            before_unblock,
            oldest_before_unblock,
            worker.join().unwrap(),
        )
    });

    assert!(
        listed.is_ok(),
        "Cold listing failed across prune: {listed:?}, pointer={before_unblock:?}, oldest_exists={oldest_before_unblock}"
    );
    assert_eq!(before_unblock, original_pointer);
    assert!(oldest_before_unblock);
    let listed = listed.unwrap();
    assert_eq!(listed.generations, prior);
    let covered = listed.coverage.unwrap();
    assert_eq!(covered.commit_seq, 41);
    assert_eq!(covered.generation_id, prior[4].id);

    let after = Backup::new(&reopened, clock.as_ref())
        .status(&req, &CodecRegistry::default())
        .unwrap();
    assert_eq!(
        after.generations,
        [&prior[1..], std::slice::from_ref(&published)].concat()
    );
    assert_eq!(after.coverage.unwrap().commit_seq, 42);
    assert!(!oldest.is_dir());
}
