//! Nghiệm thu P-C28: bộ kho lớn mẫu và bộ đo, chỉ dùng hàm công khai của lõi.
//!
//! Các ca đo để `#[ignore]`, chạy riêng từng cỡ ở `--release`:
//!
//! ```sh
//! cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture medium
//! cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture automatic_library
//! cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture search_two_million
//! cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture restore_two_million
//! ```
//!
//! `large` khớp cả hai biến thể cỡ lớn. Kho nằm trong thư mục tạm; đổi ổ bằng `TMPDIR`
//! (Windows: `TEMP`). Cách đọc số: `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md`.
#![cfg(test)]

use std::{
    collections::HashSet,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

#[path = "large_vault/corpus.rs"]
mod corpus;
#[path = "large_vault/measure.rs"]
mod measure;
#[path = "large_vault/report.rs"]
mod report;
#[path = "large_vault/restore.rs"]
mod restore;
#[path = "large_vault/search.rs"]
mod search;
#[path = "large_vault/vault.rs"]
mod vault;
#[path = "large_vault/words.rs"]
mod words;

use corpus::{Manuscript, Pattern, Size, Tally, count, plain};
use measure::{Limits, Plan, queries, repeat};
use report::{Group, Machine};
use vault::{Audit, LargeVault, needed_space, require_space};
use words::{ABSENT_WORD, RARE_PHRASE, SAVE_MARK, Vocabulary};

/// Kho tí hon cho lượt thử thường ngày; đủ mọi tính chất của cỡ lớn.
const TINY: Size = Size {
    name: "tiny",
    docs: 9,
    words: 2_000,
    stories: 2,
    largest_story: 6,
    long_chapter_words: 400,
    rare_every: 5,
    ..Size::SMALL
};

/// Số nguyên trong `tham_so_mac_dinh.toml`.
fn setting(group: &str, name: &str) -> i64 {
    let settings: toml::Value = toml::from_str(include_str!(
        "../../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    ))
    .unwrap();
    settings[group][name]["gia_tri"].as_integer().unwrap()
}

fn build(size: &Size) -> LargeVault {
    let queries = queries();
    let queries: Vec<_> = queries.iter().map(|(_, query)| query.as_str()).collect();
    LargeVault::build(size, &queries)
}

/// Sinh lại toàn bộ chữ của một cỡ mà không cần kho.
fn written(size: &Size) -> Audit {
    let vocabulary = Vocabulary::new();
    Audit::of((0..size.docs).map(|doc| Manuscript::write(size, &vocabulary, doc).content()))
}

// Nghiệm thu P-C28: cùng hạt giống thì cùng số bản, số từ và tổng kiểm; khác hạt giống thì khác.
// Tạo kho mới chậm, nên ở đây chỉ so chữ sinh ra; ca dựng kho bên dưới so tổng kiểm đọc từ kho
// với đúng chữ này.
#[test]
fn same_seed_writes_the_same_content() {
    let first = written(&TINY);
    assert_eq!((first.docs, first.words), (TINY.docs, TINY.words));
    assert_eq!(written(&TINY), first);
    let reseeded = Size {
        seed: TINY.seed + 1,
        ..TINY
    };
    let other = written(&reseeded);
    assert_eq!((other.docs, other.words), (first.docs, first.words));
    assert_ne!(other.sha256, first.sha256);

    // Chương dài có số từ cố định, nên chữ chỉ khác khi chính các từ theo hạt giống.
    let vocabulary = Vocabulary::new();
    let long = |size: &Size| -> Vec<String> {
        let manuscript = Manuscript::write(size, &vocabulary, size.long_doc());
        manuscript.texts().map(str::to_owned).collect()
    };
    assert_ne!(long(&reseeded), long(&TINY));
}

// Nghiệm thu P-C28: nội dung trong kho đúng bằng chữ sinh ra, số đoạn và số Chương của từng truy vấn
// mẫu khớp số đếm độc lập, và mọi phép đo chạy được từ đầu tới cuối trên kho thật.
// Kho tạo mới là phần chậm nhất của tệp này, nên hai phép kiểm đóng kho dùng chung kho ở đây.
#[test]
fn tiny_vault_matches_counts_and_runs_every_measurement() {
    let mut large = build(&TINY);
    let quick = |runs| Limits {
        runs,
        budget: Duration::from_secs(60),
    };
    let plan = Plan {
        measured: quick(2),
        warm_up: quick(1),
        few: quick(1),
        heavy: quick(1),
    };
    let (audit, groups) = measure::run(&mut large, &TINY, &plan);
    report::print(&TINY, &audit, groups.as_slice(), &Machine::unread());
    assert_eq!(audit, written(&TINY));
    // Bốn truy vấn đo hai kiểu, cộng bốn tổng mọi Truyện và tám phép còn lại.
    assert_eq!(groups.as_slice().len(), 20);
    let [common, rare, unaccented, absent] = large.stories[0].expected[..] else {
        panic!("one tally per query");
    };
    assert!(rare.segments == 2 && common.segments > rare.segments);
    assert!(unaccented.segments > common.segments);
    assert_eq!(absent, Tally::default());

    check_reopen_waits_for_the_last_holder(&mut large);
    let (_, result) = large.query("và", &large.stories[0]);
    assert_eq!(result.counts.segments, common.segments);
    // P-A92: gói tự động, lưu khi đang chụp, hủy. Chạy sau cùng vì để lại chữ chưa vào chỉ mục, mà mở lại
    // kho thì chờ chỉ mục bắt kịp.
    let automatic = measure::automatic_library(&large, 2, &[Duration::ZERO]);
    assert_eq!(automatic.as_slice().len(), 3);
    // P-G72 ca 11: gói Truyện mới hơn, và gói mới hơn bị hỏng.
    assert_eq!(restore::later_packages(&large).as_slice().len(), 4);
    check_folder_is_removed_after_a_failure(large);
}

/// Mở lại khi còn ai giữ kho cũ thì nhận lại đúng kho đó, và số đo mở kho gần bằng 0.
fn check_reopen_waits_for_the_last_holder(large: &mut LargeVault) {
    let previous = large.vault().clone();
    let released = Arc::new(AtomicBool::new(false));
    let releasing = Arc::clone(&released);
    let holder = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        releasing.store(true, Ordering::SeqCst);
        drop(previous);
    });
    large.reopen();
    assert!(released.load(Ordering::SeqCst), "reopened while still held");
    holder.join().unwrap();
}

fn check_folder_is_removed_after_a_failure(large: LargeVault) {
    let folder = large.folder().to_owned();
    let failed = catch_unwind(AssertUnwindSafe(move || {
        let _large = large;
        panic!("a check failed");
    }));
    assert!(failed.is_err() && !folder.exists());
}

#[test]
fn missing_disk_space_is_reported_before_building() {
    let folder = std::env::temp_dir();
    require_space(&folder, 0).unwrap();
    let message = require_space(&folder, 2_000_000_000_000_000_000).unwrap_err();
    assert!(message.contains("needs 2000000000000 MB"), "{message}");
    assert_eq!(needed_space(&Size::LARGE), 2_000_000_000);
}

#[test]
fn every_size_has_the_promised_shape() {
    for (size, largest) in [
        (Size::SMALL, 30),
        (Size::MEDIUM, 300),
        (Size::LARGE, 3_000),
        (Size::LARGE_SINGLE_STORY, 20_000),
    ] {
        let chapters = size.chapters_per_story();
        assert_eq!(chapters.len(), size.stories, "{}", size.name);
        assert!(chapters[0] == largest && chapters.iter().all(|&count| count <= largest));
    }
}

// Bộ đếm phải đếm đoạn chứ không đếm lần xuất hiện, bỏ qua dấu câu và tự chọn khớp dấu.
#[test]
fn independent_counter_follows_the_search_rules() {
    let vocabulary = Vocabulary::new();
    let patterns = ["và", "va", "trăng khuyết bến cũ"].map(Pattern::new);
    let mut tallies = vec![Tally::default(); patterns.len()];
    let sample = Manuscript::from_texts(&[
        "Và gió, và mưa, và nắng.",
        "Trăng khuyết, bến cũ… Vá áo!",
        "Bến cũ trăng khuyết.",
        "Vang vọng.",
    ]);
    assert_eq!(count(&sample, &patterns, &mut tallies), 18);
    let tally = |segments, chapters| Tally { segments, chapters };
    assert_eq!(tallies, [tally(1, 1), tally(2, 1), tally(1, 1)]);

    let words: HashSet<_> = vocabulary
        .words()
        .iter()
        .map(|word| word.to_lowercase())
        .collect();
    assert_eq!(words.len(), vocabulary.words().len(), "duplicate word");
    // Chữ có dấu nào sót khỏi bảng bỏ dấu sẽ còn lại ngoài ASCII.
    assert!(words.iter().all(|word| plain(word).is_ascii()));
    assert!(RARE_PHRASE.iter().all(|word| words.contains(*word)));
    assert!(!words.contains(ABSENT_WORD) && !words.contains(SAVE_MARK));
}

#[test]
fn groups_stop_at_the_budget_and_name_p95_only_with_enough_runs() {
    let second = Duration::from_secs(1);
    let limits = Limits {
        runs: 100,
        budget: 5 * second,
    };
    assert_eq!(repeat(limits, |_| second).len(), 5);
    assert_eq!(repeat(limits, |_| 60 * second).len(), 1);
    assert_eq!(repeat(limits, |_| second / 1_000).len(), 100);

    let steps = |count: u32| Group::new("steps", (1..=count).rev().map(|n| n * second).collect());
    let full = steps(100);
    assert_eq!(
        (full.p50(), full.p95(), full.max()),
        (50_000.0, Some(95_000.0), 100_000.0)
    );
    let short = steps(99);
    assert_eq!((short.p50(), short.p95()), (50_000.0, None));
}

/// Hai phép đo chạy cùng lúc sẽ làm sai số của nhau.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn measure(size: &Size) {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    if cfg!(debug_assertions) {
        eprintln!("WARNING: not a --release build, this will be slow and the numbers useless");
    }
    let mut large = build(size);
    let (audit, groups) = measure::run(&mut large, size, &Plan::full());
    let machine = Machine::read(large.folder());
    report::print(size, &audit, groups.as_slice(), &machine);
}

#[test]
#[ignore = "measurement, run with --release"]
fn small() {
    measure(&Size::SMALL);
}

#[test]
#[ignore = "measurement, run with --release"]
fn medium() {
    measure(&Size::MEDIUM);
}

/// Phép đo của P-A92, khoảng hai phút sau khi dựng xong kho. Tên không chứa `medium` để không chạy kèm.
#[test]
#[ignore = "measurement, run with --release"]
fn automatic_library_two_million_words() {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let large = build(&Size::MEDIUM);
    let runs = usize::try_from(setting("hieu_nang", "mau_p95")).unwrap();
    let cancel_after = [0.1, 1.0, 3.0, 6.0, 9.0, 12.0, 15.0].map(Duration::from_secs_f64);
    let groups = measure::automatic_library(&large, runs, &cancel_after);
    let machine = Machine::read(large.folder());
    report::print(&Size::MEDIUM, &large.audit(), groups.as_slice(), &machine);
}

#[test]
#[ignore = "measurement, about an hour with --release"]
fn large_ten_stories() {
    measure(&Size::LARGE);
}

#[test]
#[ignore = "measurement, about an hour with --release"]
fn large_single_story() {
    measure(&Size::LARGE_SINGLE_STORY);
}

/// Phép đo của P-C35: chỉ tìm kiếm, thêm phạm vi hẹp, lọc loại và ô tìm ở trang Ý tưởng. Mỗi nhóm tối đa
/// nửa phút, nên cỡ vừa xong trong vài phút.
fn measure_search(size: &Size) {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let large = build(size);
    let volume = search::add_cases(&large, size);
    large.rebuild_index();
    let limits = Limits {
        runs: usize::try_from(setting("hieu_nang", "mau_p95")).unwrap(),
        budget: Duration::from_secs(30),
    };
    let groups = search::run(&large, volume, limits);
    let machine = Machine::read(large.folder());
    report::print(size, &large.audit(), groups.as_slice(), &machine);
}

#[test]
#[ignore = "measurement, run with --release"]
fn search_two_million_words() {
    measure_search(&Size::MEDIUM);
}

#[test]
#[ignore = "measurement, run with --release"]
fn search_twenty_million_words_ten_stories() {
    measure_search(&Size::LARGE);
}

#[test]
#[ignore = "measurement, run with --release"]
fn search_twenty_million_words_single_story() {
    measure_search(&Size::LARGE_SINGLE_STORY);
}

/// Phép đo ca 11 của P-G72: 40 Truyện có gói mới hơn gói Toàn Thư viện.
fn measure_restore(size: &Size) {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let large = build(size);
    let groups = restore::later_packages(&large);
    let machine = Machine::read(large.folder());
    report::print(size, &large.audit(), groups.as_slice(), &machine);
}

#[test]
#[ignore = "measurement, run with --release"]
fn restore_two_million_words_forty_later_packages() {
    measure_restore(&Size {
        name: "medium_forty_one_stories",
        stories: 41,
        ..Size::MEDIUM
    });
}

#[test]
#[ignore = "measurement, run with --release"]
fn restore_twenty_million_words_forty_later_packages() {
    measure_restore(&Size {
        name: "large_forty_one_stories",
        stories: 41,
        ..Size::LARGE
    });
}
