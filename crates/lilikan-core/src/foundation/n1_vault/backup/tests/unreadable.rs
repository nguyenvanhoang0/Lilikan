//! P-G59: một bản cũ không đọc được thì vẫn có bản mới; hỏi trạng thái chỉ đọc kê khai.

use std::{num::NonZeroUsize, sync::Mutex, time::Duration};

use super::{workflow::add_story, *};
use crate::{
    common::{
        UtcMs,
        clock::Clock,
        error::AppError,
        file_ops::{Fault, with_faults},
    },
    foundation::n1_vault::backup::{GenerationJournal, UnreadableGeneration, UnreadableReason},
};

const READ_PACKAGE: &str = "package.read_file";

fn backup(f: &Fixture) -> Backup<'_> {
    Backup::new(&f.vault, f.clock.as_ref())
}

fn run(f: &Fixture, req: &BackupRequest<'_>) -> Result<BackupGeneration, AppError> {
    backup(f).run(
        Uuid::new_v4(),
        req,
        &CodecRegistry::default(),
        &AtomicBool::new(false),
    )
}

fn listed(f: &Fixture, req: &BackupRequest<'_>) -> BackupStatus {
    backup(f).status(req).unwrap()
}

fn read_failed(generation: &BackupGeneration) -> UnreadableGeneration {
    UnreadableGeneration {
        number: number(generation),
        published_utc_ms: Some(generation.published_utc_ms),
        reason: UnreadableReason::ReadFailed,
    }
}

/// Chạy một lượt mà tệp thứ `file` (từ 1, kê khai là tệp đầu) của từng bản trong `broken` bị từ chối đọc.
fn run_refusing(
    f: &Fixture,
    req: &BackupRequest<'_>,
    broken: &[(&BackupGeneration, usize)],
) -> Result<BackupGeneration, AppError> {
    let mut folders = folders(f, req);
    folders.sort_unstable_by_key(|(generation, _)| *generation);
    let mut reads = 0;
    let mut schedule = Vec::new();
    for (_, path) in folders {
        if let Some((_, file)) = broken.iter().find(|(item, _)| item.directory == path) {
            reads += file;
            let at = NonZeroUsize::new(reads).unwrap();
            schedule.push((READ_PACKAGE, at, Fault::AccessDenied));
        } else {
            let package = open_package(&path.join(BACKUP_PACKAGE), &CodecRegistry::default());
            reads += package.unwrap().manifest.files.len() + 1;
        }
    }
    assert_eq!(schedule.len(), broken.len());
    with_faults(&schedule, || run(f, req)).unwrap().0
}

fn folders(f: &Fixture, req: &BackupRequest<'_>) -> Vec<(publications::Generation, PathBuf)> {
    let root = backup_root(&f.vault, req);
    if !root.exists() {
        return Vec::new();
    }
    publications::generation_folders(&root, StagingIo(None))
        .unwrap()
        .complete
}

fn number(generation: &BackupGeneration) -> u64 {
    let name = generation.directory.file_name().unwrap().to_str().unwrap();
    name.split_once('-').unwrap().0.parse().unwrap()
}

/// Mọi tệp và thư mục của phạm vi, để so trước với sau.
fn snapshot(path: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.push((path.clone(), None));
            found.extend(snapshot(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            found.push((path, Some(bytes)));
        }
    }
    found.sort();
    found
}

fn break_content(generation: &BackupGeneration) {
    let package = generation.package_directory();
    let manifest = open_package(&package, &CodecRegistry::default())
        .unwrap()
        .manifest;
    fs::write(package.join(&manifest.files[0].path), b"{}\n").unwrap();
}

// Ca 1, 4c: lỗi đọc ở tệp thứ hai của bản cũ nhất, thư mục vẫn liệt kê được.
#[test]
fn an_unreadable_old_generation_does_not_stop_the_next_one() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    let (oldest, second) = (publish(&f, &req), publish(&f, &req));
    let newest = run_refusing(&f, &req, &[(&oldest, 2)]).unwrap();
    assert_eq!(number(&newest), 3);
    for kept in [&oldest, &second, &newest] {
        assert!(kept.directory.is_dir());
    }
    assert!(open_package(&oldest.package_directory(), &CodecRegistry::default()).is_ok());
    let status = listed(&f, &req);
    assert_eq!(status.state, BackupState::UpToDate);
    assert_eq!(status.generations, [second, newest]);
    assert_eq!(status.unreadable, [read_failed(&oldest)]);
}

// Ca 2: bản mới nhất không đọc được thì không có gì để so, kể cả khi lượt tự động và chữ không đổi.
#[test]
fn an_unreadable_newest_generation_counts_as_changed_content() {
    let f = Fixture::new();
    let scope = add_story(&f, "Mới nhất");
    let req = BackupRequest {
        policy: BackupPolicy::SessionEnd,
        ..manual(&f.destination, scope)
    };
    let first = publish(&f, &req);
    assert_eq!(publish(&f, &req), first, "nothing to back up");
    let second = run_refusing(&f, &req, &[(&first, 1)]).unwrap();
    assert_eq!((number(&first), number(&second)), (1, 2));
    assert!(first.directory.is_dir());
}

// Ca 4: hai bản bị từ chối đọc không chiếm chỗ của bản lành và không bị dọn.
#[test]
fn unreadable_generations_are_neither_counted_nor_pruned() {
    let limits = support::limits().unwrap();
    for (library, policy, retain) in [
        (false, BackupPolicy::Manual, limits.retain),
        (true, BackupPolicy::FullLibrary, limits.retain),
        (true, BackupPolicy::CatchUp, limits.retain_automatic_library),
    ] {
        let f = Fixture::new();
        let scope = if library {
            PackageScope::Library
        } else {
            add_story(&f, "Vượt số bản")
        };
        // Cấu hình khác nhau thì lượt tự động vẫn ra bản mới.
        let capture = |version: usize, broken: &[(&BackupGeneration, usize)]| {
            let req = BackupRequest {
                policy,
                config_version: u32::try_from(version).unwrap(),
                ..manual(&f.destination, scope)
            };
            run_refusing(&f, &req, broken).unwrap()
        };
        let old: Vec<_> = (1..=retain).map(|version| capture(version, &[])).collect();
        let broken = [(&old[0], 1), (&old[1], 2)];
        // Hạn mức có thể chỉ là 2 bản, nên bản lành chỉ kể từ sau hai bản hỏng.
        let new: Vec<_> = (1..=retain)
            .map(|version| capture(retain + version, &broken))
            .collect();
        assert!(old[0].directory.is_dir() && old[1].directory.is_dir());
        assert!(old[2..].iter().all(|item| !item.directory.exists()));
        assert!(new.iter().all(|item| item.directory.is_dir()), "{policy:?}");
    }
}

/// Đồng hồ dời nơi lưu đi đúng lúc lượt đọc chờ thử lại.
struct Unplug {
    clock: TestClock,
    from: PathBuf,
    to: PathBuf,
    done: Mutex<bool>,
}

impl Clock for Unplug {
    fn utc_now_ms(&self) -> Result<UtcMs, AppError> {
        self.clock.utc_now_ms()
    }

    fn monotonic_elapsed(&self) -> Duration {
        self.clock.monotonic_elapsed()
    }

    fn wait(&self, elapsed: Duration) {
        let mut done = self.done.lock().unwrap();
        if !std::mem::replace(&mut *done, true) {
            fs::rename(&self.from, &self.to).unwrap();
        }
        self.clock.wait(elapsed);
    }
}

// Ca 6: rút ổ ngay sau khi đọc xong tệp đầu của bản cũ.
#[test]
fn a_destination_lost_while_checking_stops_without_writing() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    let old = publish(&f, &req);
    let away = f.destination.with_file_name("rút");
    let before = snapshot(&f.destination);
    let clock = Unplug {
        clock: TestClock::new(100),
        from: f.destination.clone(),
        to: away.clone(),
        done: Mutex::new(false),
    };
    let second = NonZeroUsize::new(2).unwrap();
    let (result, _) = with_faults(&[(READ_PACKAGE, second, Fault::SharingViolation)], || {
        Backup::new(&f.vault, &clock).run(
            Uuid::new_v4(),
            &req,
            &CodecRegistry::default(),
            &AtomicBool::new(false),
        )
    })
    .unwrap();
    assert_eq!(result.unwrap_err().code, "io.unreadable");
    assert!(!f.destination.exists());
    fs::rename(&away, &f.destination).unwrap();
    assert_eq!(snapshot(&f.destination), before);
    assert_eq!(coverage(&f.vault), [old.commit_seq]);
}

// Ca 8: có chỉ dấu hỏng và vùng tạm để dọn mà lượt hỏi vẫn không đụng gì, không mở tệp nào trong gói trừ kê khai.
#[test]
fn asking_for_the_status_reads_manifests_and_writes_nothing() {
    for library in [true, false] {
        let f = Fixture::new();
        let scope = if library {
            PackageScope::Library
        } else {
            add_story(&f, "Chỉ hỏi")
        };
        let req = manual(&f.destination, scope);
        let all: Vec<_> = (0..3).map(|_| publish(&f, &req)).collect();
        let root = backup_root(&f.vault, &req);
        fs::write(root.join("current.json"), b"not a pointer").unwrap();
        fs::create_dir(root.join(format!(".tmp-{}", Uuid::new_v4()))).unwrap();
        let (before, covered) = (snapshot(&root), coverage(&f.vault));
        let (status, visits) = with_faults(&[], || backup(&f).status(&req)).unwrap();
        assert_eq!(status.unwrap().generations, all);
        assert_eq!(visits.get(READ_PACKAGE), None);
        assert_eq!(snapshot(&root), before);
        assert_eq!(coverage(&f.vault), covered);
    }
}

// Ca 4b: lượt dọn hụt để lại một bản quá hạn mức; hỏi mười lần vẫn còn đủ.
#[test]
fn asking_for_the_status_never_prunes() {
    let f = Fixture::new();
    let scope = add_story(&f, "Vượt hạn mức");
    let req = manual(&f.destination, scope);
    let retain = support::limits().unwrap().retain;
    let mut all: Vec<_> = (0..retain).map(|_| publish(&f, &req)).collect();
    let held = [(
        "backup.rename_pruned",
        NonZeroUsize::MIN,
        Fault::AccessDenied,
    )];
    all.push(with_faults(&held, || publish(&f, &req)).unwrap().0);
    for _ in 0..10 {
        let status = backup(&f).status(&req);
        assert_eq!(status.unwrap().generations, all);
    }
    assert!(all.iter().all(|item| item.directory.is_dir()));
}

// Ca 1b, 5: mở lại kho thì ghi chú còn và không tệp nào trong gói bị đọc lại. Lượt sao lưu kế đọc được bản đó thì
// hết ghi chú.
#[test]
fn the_note_survives_reopening_until_the_generation_is_read_again() {
    let f = Fixture::new();
    let scope = add_story(&f, "Mở lại");
    let old = publish(&f, &manual(&f.destination, scope));
    let new = run_refusing(&f, &manual(&f.destination, scope), &[(&old, 2)]).unwrap();
    let Fixture {
        vault,
        workspace,
        destination,
        clock,
        _directory,
    } = f;
    drop(vault);
    let f = Fixture {
        vault: Vault::open(&workspace).unwrap(),
        workspace,
        destination,
        clock,
        _directory,
    };
    let req = manual(&f.destination, scope);
    let (status, visits) = with_faults(&[], || listed(&f, &req)).unwrap();
    assert_eq!(visits.get(READ_PACKAGE), None);
    assert_eq!(status.unreadable, [read_failed(&old)]);
    assert_eq!(status.generations, std::slice::from_ref(&new));

    let next = publish(&f, &req);
    let status = listed(&f, &req);
    assert!(status.unreadable.is_empty());
    assert_eq!(status.generations, [old, new, next]);
}

// Ca 3: tệp công bố và kê khai của bản cũ đều không đọc được, cả lúc sao lưu lẫn lúc hỏi.
#[test]
fn a_generation_without_a_readable_manifest_is_named_by_its_number() {
    const READ_METADATA: &str = "backup.read_file";
    let refuse = |reads: &[usize]| -> Vec<_> {
        reads
            .iter()
            .map(|at| {
                (
                    READ_METADATA,
                    NonZeroUsize::new(*at).unwrap(),
                    Fault::AccessDenied,
                )
            })
            .collect()
    };
    let f = Fixture::new();
    let scope = add_story(&f, "Mất kê khai");
    let req = manual(&f.destination, scope);
    let old = publish(&f, &req);
    // Lượt kiểm đọc tệp công bố, rồi lượt lấy giờ đọc lại đúng tệp đó.
    let new = with_faults(&refuse(&[1, 2]), || run(&f, &req)).unwrap().0;
    let new = new.unwrap();
    assert_eq!(number(&new), 2);
    assert!(old.directory.is_dir());
    let (status, _) = with_faults(&refuse(&[1, 2]), || listed(&f, &req)).unwrap();
    let unnamed = UnreadableGeneration {
        published_utc_ms: None,
        ..read_failed(&old)
    };
    assert_eq!(status.unreadable, [unnamed]);
    assert_eq!(status.generations, [new]);
}

// Ca 2, kề bên: chỉ dấu còn trỏ vào bản không đọc được thì nhịp của Toàn Thư viện không coi là đã có bản.
#[test]
fn the_library_is_due_when_its_newest_generation_cannot_be_read() {
    let f = Fixture::new();
    add_story(&f, "Có nội dung");
    publish(&f, &manual(&f.destination, PackageScope::Library));
    assert!(!backup(&f).library_is_due(&f.destination).unwrap());
    // Chỉ dấu là tệp đầu, tệp công bố là tệp thứ hai.
    let second = NonZeroUsize::new(2).unwrap();
    let faults = [("backup.read_file", second, Fault::AccessDenied)];
    let (due, _) = with_faults(&faults, || backup(&f).library_is_due(&f.destination)).unwrap();
    assert!(due.unwrap());
}

// Ca 4, kề bên: gói bị gói sau thay chỗ mà không đọc được thì vẫn không bị dọn.
#[test]
fn a_replaced_generation_that_cannot_be_read_is_kept() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    let (old, new) = (publish(&f, &req), publish(&f, &req));
    let path = new.directory.join("publication.json");
    let mut info: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    info["replaces"] = serde_json::json!({"number": 1, "id": old.id});
    fs::write(&path, info.to_string()).unwrap();
    let next = run_refusing(&f, &req, &[(&old, 2)]).unwrap();
    assert!(old.directory.is_dir());
    assert_eq!(listed(&f, &req).unreadable, [read_failed(&old)]);
    // Đọc lại được thì luật thay chỗ có hiệu lực như cũ.
    publish(&f, &req);
    assert!(!old.directory.exists() && next.directory.is_dir());
}

// Ca 7: bản sai băm vẫn theo luật dọn cũ, và lượt hỏi nêu nó là hỏng chứ không phải chưa kiểm được.
#[test]
fn a_damaged_generation_is_listed_apart_and_pruned_first() {
    let f = Fixture::new();
    let scope = add_story(&f, "Sai băm");
    let req = manual(&f.destination, scope);
    let retain = support::limits().unwrap().retain;
    let all: Vec<_> = (0..retain - 1).map(|_| publish(&f, &req)).collect();
    break_content(&all[1]);
    publish(&f, &req);
    let status = listed(&f, &req);
    let invalid = UnreadableGeneration {
        reason: UnreadableReason::Invalid,
        ..read_failed(&all[1])
    };
    assert_eq!(status.unreadable, [invalid]);
    publish(&f, &req);
    assert!(all[0].directory.is_dir() && !all[1].directory.exists());
    assert!(listed(&f, &req).unreadable.is_empty());
}

// Ca 7: riêng nhật ký không đọc được thì gói truyện vẫn dùng được, chỉ nhật ký bị coi là hỏng.
#[test]
fn an_unreadable_journal_leaves_the_stories_usable() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    let old = publish(&f, &req);
    // Tệp công bố, kê khai, rồi nhật ký.
    let third = NonZeroUsize::new(3).unwrap();
    let faults = [("backup.read_file", third, Fault::AccessDenied)];
    let new = with_faults(&faults, || run(&f, &req)).unwrap().0.unwrap();
    let status = listed(&f, &req);
    assert!(status.unreadable.is_empty());
    let journal_damaged = BackupGeneration {
        journal: GenerationJournal::Damaged,
        ..old
    };
    assert_eq!(status.generations, [journal_damaged, new]);
}

// Ca 8b: ngắt ngay sau khi công bố. Lượt hỏi không ghi độ phủ; lượt sao lưu kế ghi đúng một lần.
#[test]
fn an_interrupted_publication_is_recorded_once_by_the_next_backup() {
    let f = Fixture::new();
    let previous = seed_publication_40(&f);
    let req = manual(&f.destination, PackageScope::Library);
    let job = Uuid::new_v4();
    let stopped = backup(&f).run_observed(
        job,
        &req,
        &CodecRegistry::default(),
        &AtomicBool::new(false),
        &mut |boundary| match boundary {
            Boundary::AfterRename => Err(AppError::new("op.cancelled")),
            _ => Ok(()),
        },
        |path| fs2::available_space(path),
    );
    assert_eq!(stopped.unwrap_err().code, "op.cancelled");
    let status = listed(&f, &req);
    assert_eq!(coverage(&f.vault), [40]);
    assert_eq!(status.state, BackupState::Pending);
    let found: Vec<_> = status
        .generations
        .iter()
        .map(|item| (item.id, item.checked))
        .collect();
    assert_eq!(found, [(previous.id, true), (job, false)]);
    set_mark(&f.vault, 42);
    for expected in [&[40, 41, 42][..], &[40, 41, 42, 42]] {
        publish(&f, &req);
        assert_eq!(coverage(&f.vault), expected);
    }
}

// Ca 8c: bản mới nhất còn ở nơi lưu đã bị lượt trước thấy là sai băm, thì giờ lấy ở bản tốt liền trước.
#[test]
fn a_known_damaged_newest_generation_is_not_the_latest_backup() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    let (good, damaged) = (publish(&f, &req), publish(&f, &req));
    break_content(&damaged);
    let newest = publish(&f, &req);
    // Tác giả tự xóa bản vừa tạo ở ngoài app.
    fs::remove_dir_all(&newest.directory).unwrap();
    let status = listed(&f, &req);
    assert_eq!(status.generations, std::slice::from_ref(&good));
    assert_eq!(status.coverage.unwrap().generation_id, good.id);
    assert_eq!(status.state, BackupState::Pending);
}

// Kết quả kiểm chỉ lấy của đúng thư mục: bản thảo độc lập chung `scope_id` với Toàn Thư viện, và nơi lưu cũ.
#[test]
fn checks_are_taken_from_the_same_folder_only() {
    let f = Fixture::new();
    let library = manual(&f.destination, PackageScope::Library);
    let old = publish(&f, &library);
    run_refusing(&f, &library, &[(&old, 2)]).unwrap();
    let (_, target) = independent_doc(&f.vault);
    publish(
        &f,
        &manual(&f.destination, PackageScope::LibraryItem(target.doc_id.0)),
    );
    let elsewhere = f.destination.with_file_name("Nơi khác");
    fs::create_dir(&elsewhere).unwrap();
    let moved = publish(&f, &manual(&elsewhere, PackageScope::Library));
    assert_eq!(listed(&f, &library).unreadable, [read_failed(&old)]);
    let status = listed(&f, &manual(&elsewhere, PackageScope::Library));
    assert!(status.unreadable.is_empty());
    assert_eq!(status.generations, [moved]);
}

// Bất biến 4: biên nhận của bản app cũ không có kết quả kiểm, nên chưa nói được là đã kiểm.
#[test]
fn a_receipt_without_checks_claims_nothing() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    publish(&f, &req);
    assert!(listed(&f, &req).generations[0].checked);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE op_jobs SET receipt = json_remove(receipt, '$.checks')",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    let status = listed(&f, &req);
    assert!(!status.generations[0].checked);
    assert_eq!(status.state, BackupState::UpToDate);
}

// Ca 10: lượt không có gì mới chỉ khác lượt trước khi danh sách bản hỏng đổi.
#[test]
fn an_outcome_tells_whether_the_problems_changed() {
    let f = Fixture::new();
    let scope = add_story(&f, "Không có gì mới");
    let req = BackupRequest {
        policy: BackupPolicy::SessionEnd,
        ..manual(&f.destination, scope)
    };
    let next = || {
        let outcome = backup(&f)
            .run_with_outcome(
                Uuid::new_v4(),
                &req,
                &CodecRegistry::default(),
                &AtomicBool::new(false),
            )
            .unwrap();
        (outcome.created, outcome.problems_changed)
    };
    assert_eq!(next(), (true, false));
    let old = listed(&f, &req).generations.remove(0);
    set_mark(&f.vault, 50);
    assert_eq!(next(), (false, false));
    publish(
        &f,
        &BackupRequest {
            policy: BackupPolicy::Manual,
            ..manual(&f.destination, scope)
        },
    );
    let second = NonZeroUsize::new(2).unwrap();
    let refuse_old = [(READ_PACKAGE, second, Fault::AccessDenied)];
    assert_eq!(with_faults(&refuse_old, next).unwrap().0, (false, true));
    assert_eq!(with_faults(&refuse_old, next).unwrap().0, (false, false));
    assert_eq!(next(), (false, true));
    assert!(old.directory.is_dir());
}

// Ca 8d: nhật ký đổi trên đĩa mà chưa có lượt kiểm nào thì lượt hỏi không biết, vì không đọc tệp đó. Lượt sao lưu
// kế thấy hỏng, và lần mở sau vẫn nói hỏng theo biên nhận.
#[test]
fn a_journal_is_judged_by_the_last_check_not_by_the_status() {
    let f = Fixture::new();
    let req = manual(&f.destination, PackageScope::Library);
    let first = publish(&f, &req);
    fs::write(first.directory.join(publications::JOURNAL), b"broken").unwrap();
    let listed = |vault: &Vault| {
        let status = Backup::new(vault, f.clock.as_ref()).status(&req);
        status.unwrap().generations
    };
    assert_eq!(listed(&f.vault)[0].journal, first.journal);
    publish(&f, &req);
    assert_eq!(listed(&f.vault)[0].journal, GenerationJournal::Damaged);
    fs::remove_file(first.directory.join(publications::JOURNAL)).unwrap();
    assert_eq!(listed(&f.vault)[0].journal, GenerationJournal::Missing);
}
