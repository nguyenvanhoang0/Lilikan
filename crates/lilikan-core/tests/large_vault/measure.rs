//! Các phép đo của phiếu P-C28 trên một kho đã dựng.

use std::{
    fs,
    num::NonZeroU32,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

use lilikan_core::{
    common::clock::SystemClock,
    foundation::{
        n1_vault::{
            backup::{Backup, BackupPolicy, BackupRequest},
            package::{CodecRegistry, PackageScope},
        },
        n3_editor::{EdResumeGetReq, ResumeScope},
        n5_search::{SearchCounts, SearchQueryRes, run_search_index},
    },
};
use serde_json::Value;
use uuid::Uuid;

use super::{
    corpus::{Size, Tally, paragraph},
    report::{Group, Groups},
    setting,
    vault::{Audit, LargeVault, NOW, StoryPlan, folder_bytes},
    words::{ABSENT_WORD, RARE_PHRASE, SAVE_MARK},
};

/// Bốn nhóm truy vấn: từ hay gặp nhất, cụm hiếm, không dấu, không có kết quả.
pub fn queries() -> [(&'static str, String); 4] {
    [
        ("common word", "và".into()),
        ("rare phrase", RARE_PHRASE.join(" ")),
        ("unaccented", "va".into()),
        ("no result", ABSENT_WORD.into()),
    ]
}

/// Số lượt và trần thời gian của một nhóm.
#[derive(Clone, Copy)]
pub struct Limits {
    pub runs: usize,
    pub budget: Duration,
}

/// Số lượt của mọi nhóm trong một lần đo.
pub struct Plan {
    pub measured: Limits,
    pub warm_up: Limits,
    /// Kho vừa mở, và phép cộng mọi Truyện vốn chỉ là ước lượng.
    pub few: Limits,
    /// Việc nặng ghi cả kho: dựng lại chỉ mục, sao lưu.
    pub heavy: Limits,
}

impl Plan {
    /// Theo Hợp đồng P-C28: 100 lượt, trần 5 phút; làm nóng 20 lượt hoặc 1 phút; kho vừa mở 5 lần.
    pub fn full() -> Self {
        let budget = Duration::from_secs(300);
        let runs = usize::try_from(setting("hieu_nang", "mau_p95")).unwrap();
        Self {
            measured: Limits { runs, budget },
            warm_up: Limits {
                runs: 20,
                budget: Duration::from_secs(60),
            },
            few: Limits { runs: 5, budget },
            heavy: Limits { runs: 3, budget },
        }
    }
}

/// Lặp tới khi đủ lượt hoặc tổng thời gian đo chạm trần. Lượt đang chạy luôn được chạy hết,
/// nên truy vấn dài hơn cả trần vẫn cho một số.
pub fn repeat(limits: Limits, mut run: impl FnMut(usize) -> Duration) -> Vec<Duration> {
    let mut samples = Vec::new();
    let mut spent = Duration::ZERO;
    while samples.len() < limits.runs && spent < limits.budget {
        let sample = run(samples.len());
        spent += sample;
        samples.push(sample);
    }
    samples
}

fn timed<T>(action: impl FnOnce() -> T) -> (Duration, T) {
    let started = Instant::now();
    let result = action();
    (started.elapsed(), result)
}

/// Kết quả tìm phải khớp số đếm độc lập; sai thì mọi số đo sau đó vô nghĩa.
/// Trên trần đếm thì chỉ được nói là «hơn», không kèm số Chương.
pub fn check_counts(query: &str, story: &StoryPlan, expected: Tally, result: &SearchQueryRes) {
    let cap = u64::try_from(setting("hieu_nang", "tim_tran_dem")).unwrap();
    let capped = expected.segments > cap;
    let expected = SearchCounts {
        segments: expected.segments.min(cap),
        chapters_matched: if capped { 0 } else { expected.chapters },
        chapters_in_scope: story.docs.len() as u64,
        drafts_matched: 0,
    };
    assert_eq!(result.counts, expected, "counts for {query:?}");
    assert_eq!(result.counts_capped, capped, "cap for {query:?}");
}

/// Kho phải có đúng số bản và số từ của cỡ đã chọn, và mọi truy vấn mẫu phải khớp số đếm.
fn verify(large: &LargeVault, size: &Size) -> Audit {
    let audit = large.audit();
    assert_eq!((audit.docs, audit.words), (size.docs, size.words));
    for story in &large.stories {
        for ((_, query), expected) in queries().iter().zip(&story.expected) {
            check_counts(query, story, *expected, &large.query(query, story).1);
        }
    }
    audit
}

/// Chạy đủ bảng phép đo. Thứ tự cố định: các phép ghi chạy sau cùng vì chúng đổi nội dung kho.
pub fn run(large: &mut LargeVault, size: &Size, plan: &Plan) -> (Audit, Groups) {
    let mut groups = Groups::default();
    groups.push(
        Group::new(
            "rebuild index",
            repeat(plan.heavy, |_| {
                let elapsed = large.rebuild_index();
                assert!(!large.is_updating(), "rebuild was timed before it finished");
                elapsed
            }),
        )
        .note("first run builds it"),
    );
    let audit = verify(large, size);
    eprintln!("index is ready and matches the independent counts");
    for index in 0..queries().len() {
        search(large, index, plan, &mut groups);
    }
    if large.stories.len() > 1 {
        for index in 0..queries().len() {
            groups.push(every_story(large, index, plan));
        }
    }
    open_latest_chapter(large, plan, &mut groups);

    let largest = &large.stories[0];
    let list = repeat(plan.measured, |_| {
        let (elapsed, chapters) = timed(|| large.chapters(largest));
        assert_eq!(chapters.len(), size.largest_story);
        elapsed
    });
    groups.push(Group::new("list chapters", list).note(format!("{} chapters", size.largest_story)));

    save_and_catch_up(large, size, plan, &mut groups);
    back_up(large, plan, &mut groups);
    (audit, groups)
}

/// Một nhóm truy vấn trên Truyện lớn nhất, đo riêng lúc kho vừa mở và sau khi làm nóng.
fn search(large: &mut LargeVault, index: usize, plan: &Plan, groups: &mut Groups) {
    let (kind, query) = &queries()[index];
    let once = |large: &LargeVault| {
        let story = &large.stories[0];
        let (elapsed, result) = large.query(query, story);
        check_counts(query, story, story.expected[index], &result);
        elapsed
    };
    let fresh = repeat(plan.few, |_| {
        large.reopen();
        once(large)
    });
    repeat(plan.warm_up, |_| once(large));
    let warm = repeat(plan.measured, |_| once(large));
    let note = format!("{} segments", large.stories[0].expected[index].segments);
    let target = setting("hieu_nang", "tim_p95");
    groups.push(Group::new(format!("search {kind}, fresh vault"), fresh).note(&note));
    groups.push(
        Group::new(format!("search {kind}, warm"), warm)
            .target(target)
            .note(note),
    );
}

/// Gọi lần lượt từng Truyện rồi cộng. Chỉ là ước lượng: lõi chưa có lệnh tìm mọi Truyện.
fn every_story(large: &LargeVault, index: usize, plan: &Plan) -> Group {
    let (kind, query) = &queries()[index];
    let samples = repeat(plan.few, |_| {
        large
            .stories
            .iter()
            .map(|story| large.query(query, story).0)
            .sum()
    });
    Group::new(format!("search {kind}, sum of all stories"), samples).note("estimate, no target")
}

/// Mở kho, hỏi bản mở gần nhất rồi đọc bản đó, như lúc khởi động. Không gồm phần WebView.
fn open_latest_chapter(large: &mut LargeVault, plan: &Plan, groups: &mut Groups) {
    let latest = large.stories[0].target(0);
    large.read(latest, true);
    let mut open = Vec::new();
    let whole = repeat(plan.measured, |_| {
        let opening = large.reopen();
        open.push(opening);
        let (reading, ()) = timed(|| {
            let request = EdResumeGetReq {
                workspace_key: "large-vault".into(),
                scope: ResumeScope::Space,
            };
            let resume = large.editor().ed_resume_get(request).unwrap();
            assert_eq!(resume.recent[0].target, latest);
            let (_, content) = large.read(resume.recent[0].target, true);
            assert!(!content["content"].as_array().unwrap().is_empty());
        });
        opening + reading
    });
    groups.push(Group::new("open vault", open));
    groups.push(
        Group::new("open vault and latest chapter", whole)
            .target(setting("hieu_nang", "mo_nguoi"))
            .note("core only, no WebView"),
    );
}

/// Thêm một đoạn có từ đánh dấu, để đếm được đúng các bản vừa lưu sau khi chỉ mục bắt kịp.
fn mark(mut content: Value) -> Value {
    let text = format!("{SAVE_MARK} {}", Uuid::new_v4());
    let paragraphs = content["content"].as_array_mut().unwrap();
    paragraphs.push(paragraph(Uuid::new_v4(), &text));
    content
}

fn save_and_catch_up(large: &LargeVault, size: &Size, plan: &Plan, groups: &mut Groups) {
    let long = large.stories[0].target(size.long_doc());
    // Mỗi lượt một Chương khác, nên số bản văn phải bắt kịp đúng bằng số lượt lưu.
    let mut ordinary = large
        .stories
        .iter()
        .flat_map(|story| (0..story.docs.len()).map(|chapter| story.target(chapter)))
        .filter(|target| *target != long);
    let saves = repeat(plan.measured, |_| {
        let target = ordinary.next().expect("vault has too few chapters");
        large.edit(target, mark)
    });

    let batch = u32::try_from(setting("tim", "lo_cap_nhat_chi_muc")).unwrap();
    let catch_up = || {
        let cancel = AtomicBool::new(false);
        let batch = NonZeroU32::new(batch).unwrap();
        timed(|| run_search_index(large.search(), batch, NOW, &cancel).unwrap()).0
    };
    let caught_up = catch_up();
    let marked: u64 = large
        .stories
        .iter()
        .map(|story| large.query(SAVE_MARK, story).1.counts.chapters_matched)
        .sum();
    assert_eq!(
        marked,
        saves.len() as u64,
        "chapters found after catching up"
    );

    let long_saves = repeat(plan.measured, |_| large.edit(long, mark));
    catch_up();
    let catch_up_name = format!("index catches up after {} saves", saves.len());
    groups.push(Group::new("save a 1,000-word chapter", saves));
    groups.push(
        Group::new("save the long chapter", long_saves)
            .note(format!("{} words", size.long_chapter_words)),
    );
    groups.push(Group::new(catch_up_name, vec![caught_up]));
}

/// Gói Toàn Thư viện tự động (P-A92): dung lượng, độ trễ lưu khi đang chụp, và thời gian từ lúc bật cờ hủy
/// tới lúc lượt chụp trả lại quyền cho lượt tay. `cancel_after` là các lúc bật cờ, tính từ đầu lượt.
pub fn automatic_library(large: &LargeVault, saves: usize, cancel_after: &[Duration]) -> Groups {
    let destination = large.folder().join("automatic");
    fs::create_dir(&destination).unwrap();
    let vault = large.vault().clone();
    let run = |cancel: &AtomicBool| {
        let request = BackupRequest {
            destination: &destination,
            scope: PackageScope::Library,
            policy: BackupPolicy::CatchUp,
            policy_version: 1,
            config_version: 1,
            tz_offset_min: 0,
            shared_dependencies: None,
        };
        let clock = SystemClock::default();
        let codecs = CodecRegistry::default();
        Backup::new(&vault, &clock).run(Uuid::new_v4(), &request, &codecs, cancel)
    };
    let never = AtomicBool::new(false);
    let mut groups = Groups::default();

    let (alone, first) = timed(|| run(&never).unwrap());
    let megabytes = folder_bytes(&first.package_directory()) as f64 / 1e6;
    groups.push(
        Group::new("automatic library package", vec![alone])
            .note(format!("package {megabytes:.1} MB")),
    );

    // Có thay đổi thì lượt sau mới chụp thật. Lưu rải đều trong lúc chụp, không dồn vào đoạn đầu.
    let story = &large.stories[0];
    large.edit(story.target(0), mark);
    let pause = alone / u32::try_from(saves + 1).unwrap();
    let mut during = 0;
    let samples = thread::scope(|scope| {
        let capture = scope.spawn(|| run(&never).unwrap());
        let samples: Vec<_> = (0..saves)
            .map(|index| {
                let elapsed = large.edit(story.target(1 + index % (story.docs.len() - 1)), mark);
                during += usize::from(!capture.is_finished());
                thread::sleep(pause);
                elapsed
            })
            .collect();
        assert_ne!(capture.join().unwrap().id, first.id);
        samples
    });
    groups.push(
        Group::new("save during automatic library", samples)
            .target(100)
            .note(format!("{during} of {saves} while capturing")),
    );

    let mut stopped = 0;
    let samples = cancel_after
        .iter()
        .map(|&after| {
            let cancel = AtomicBool::new(false);
            thread::scope(|scope| {
                let capture = scope.spawn(|| run(&cancel));
                thread::sleep(after);
                let (elapsed, result) = timed(|| {
                    cancel.store(true, Ordering::Release);
                    capture.join().unwrap()
                });
                stopped += usize::from(result.is_err_and(|error| error.code == "op.cancelled"));
                eprintln!("cancelled after {after:?}: returned in {elapsed:?}");
                elapsed
            })
        })
        .collect();
    groups.push(
        Group::new("cancel automatic library", samples)
            .target(2_000)
            .note(format!("{stopped} of {} cancelled", cancel_after.len())),
    );
    groups
}

fn back_up(large: &LargeVault, plan: &Plan, groups: &mut Groups) {
    let destination = large.folder().join("backup");
    let clock = SystemClock::default();
    let mut bytes = 0;
    let samples = repeat(plan.heavy, |_| {
        fs::create_dir(&destination).unwrap();
        let request = BackupRequest {
            destination: &destination,
            scope: PackageScope::Library,
            policy: BackupPolicy::FullLibrary,
            policy_version: 1,
            config_version: 1,
            tz_offset_min: 0,
            shared_dependencies: None,
        };
        let codecs = CodecRegistry::default();
        let cancel = AtomicBool::new(false);
        let (elapsed, generation) = timed(|| {
            Backup::new(large.vault(), &clock)
                .run(Uuid::new_v4(), &request, &codecs, &cancel)
                .unwrap()
        });
        bytes = folder_bytes(&generation.package_directory());
        // Thư mục con do ca này vừa tạo trong thư mục tạm; dọn để ổ không phải giữ nhiều gói.
        fs::remove_dir_all(&destination).unwrap();
        elapsed
    });
    let workspace = folder_bytes(&large.folder().join("workspace"));
    groups.push(Group::new("back up the library", samples).note(format!(
        "package {:.1} MB, vault {:.1} MB",
        bytes as f64 / 1e6,
        workspace as f64 / 1e6
    )));
}
