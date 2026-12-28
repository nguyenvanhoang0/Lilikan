//! Nghiệm thu P-C28: bộ kho lớn mẫu và bộ đo, chỉ dùng hàm công khai của lõi.
//!
//! Các ca đo để `#[ignore]`, chạy riêng từng cỡ ở `--release`:
//!
//! ```sh
//! cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture medium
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
#[path = "large_vault/vault.rs"]
mod vault;
#[path = "large_vault/words.rs"]
mod words;

use corpus::{Manuscript, Pattern, Size, Tally, count, plain};
use measure::{Limits, Plan, queries, repeat, verify};
use report::Group;
use vault::{Audit, LargeVault, needed_space, require_space};
use words::{ABSENT_WORD, RARE_PHRASE, SAVE_MARK, Vocabulary};

/// Kho tí hon cho lượt thử thường ngày; đủ mọi tính chất của cỡ lớn.
const TINY: Size = Size {
    name: "tiny",
    docs: 24,
    words: 5_000,
    stories: 3,
    largest_story: 10,
    long_chapter_words: 600,
    rare_every: 5,
    ..Size::SMALL
};

/// Nhỏ hơn nữa, cho ca chỉ cần có một kho thật.
const MINI: Size = Size {
    name: "mini",
    docs: 6,
    words: 1_500,
    stories: 2,
    largest_story: 4,
    ..TINY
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

// Nghiệm thu P-C28: cùng hạt giống thì cùng số bản, số từ và tổng kiểm; khác hạt giống thì khác.
#[test]
fn same_seed_builds_the_same_content() {
    let audit = |size: &Size| build(size).audit();
    let first = audit(&MINI);
    assert_eq!((first.docs, first.words), (MINI.docs, MINI.words));
    assert_eq!(audit(&MINI), first);
    let other: Audit = audit(&Size {
        seed: MINI.seed + 1,
        ..MINI
    });
    assert_eq!((other.docs, other.words), (first.docs, first.words));
    assert_ne!(other.sha256, first.sha256);
}

// Nghiệm thu P-C28: số đoạn và số Chương của từng truy vấn mẫu khớp số đếm độc lập, và mọi phép
// đo chạy được từ đầu tới cuối trên kho thật.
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
    report::print(&TINY, &audit, groups.as_slice(), large.folder());
    // Bốn truy vấn đo hai kiểu, cộng bốn tổng mọi Truyện và tám phép còn lại.
    assert_eq!(groups.as_slice().len(), 20);
    let [common, rare, unaccented, absent] = large.stories[0].expected[..] else {
        panic!("one tally per query");
    };
    assert!(rare.segments == 2 && common.segments > rare.segments);
    assert!(unaccented.segments > common.segments);
    assert_eq!(absent, Tally::default());
}

// Mở lại khi còn ai giữ kho cũ thì nhận lại đúng kho đó, và số đo mở kho gần bằng 0.
#[test]
fn vault_closes_before_reopening_and_is_removed_after_a_failure() {
    let mut large = build(&MINI);
    large.rebuild_index();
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
    verify(&large, &MINI);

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
    report::print(size, &audit, groups.as_slice(), large.folder());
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
