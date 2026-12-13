use std::{
    cell::Cell,
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc::channel,
    },
    thread,
    time::{Duration, Instant},
};

use super::*;

fn add_story(fixture: &Fixture, title: &str) -> PackageScope {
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
    let backup = Backup::new(&fixture.vault, fixture.clock.as_ref());
    let job = Uuid::new_v4();
    let mut saw_six = false;
    let new = backup
        .run_observed(
            job,
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
            &mut |boundary| {
                if matches!(boundary, Boundary::BeforePrune) {
                    assert_eq!(pointer(&root).id, job);
                    assert!(initial.directory.is_dir());
                    assert_eq!(
                        fs::read_dir(&root)
                            .unwrap()
                            .filter(|entry| entry.as_ref().unwrap().path().is_dir())
                            .count(),
                        6
                    );
                    saw_six = true;
                }
                Ok(())
            },
            |path| fs2::available_space(path),
        )
        .unwrap();
    assert!(saw_six);
    assert!(!initial.directory.exists());
    let status = backup.status(&req, &CodecRegistry::default()).unwrap();
    assert_eq!(status.generations.len(), 5);
    assert_eq!(status.generations.last(), Some(&new));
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
    let generation = publish(&fixture, &req);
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
