//! Nghiệm thu P-C31: mục tiêu số chữ chỉ tính chữ gõ, đọc trên nhật ký do N6 ghi thật.

use super::super::GoalScope;
use super::goal_tests::{OTHER_STORY, STORY_SCOPE, daily, progress, seed_goal, seed_other_story};
use super::{
    DOC, DbFile, DocId, Edit, EditPlace, Journey, LIBRARY, MINUTE_MS, START, STORY, Scope,
    SessionRecorder, SpanRetention, TransactionKind, Vault, finish_session, observation,
    open_vault,
};
use TransactionKind::{Import, Paste, Typing, Undo};

// Tuần bắt đầu thứ Hai 14/12; mốc viết là 11:50 giờ địa phương của từng ngày.
const MONDAY: &str = "2026-12-14";
const TUESDAY: &str = "2026-12-15";
const WEDNESDAY: &str = "2026-12-16";
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;
const WEDNESDAY_MS: i64 = START - 12 * HOUR_MS;
const TUESDAY_MS: i64 = WEDNESDAY_MS - DAY_MS;
const MONDAY_MS: i64 = TUESDAY_MS - DAY_MS;

const A: Scope = Scope::Story(STORY);
const B: Scope = Scope::Story(OTHER_STORY);

/// Một phiên trọn, mỗi giao dịch cách nhau một giây.
fn write(vault: &Vault, start_ms: i64, scope: Scope, edits: &[(TransactionKind, u32, u32)]) {
    let mut recorder = SessionRecorder::open(vault).unwrap();
    for (delta, &(kind, added, removed)) in (0_i64..).zip(edits) {
        let doc = match scope {
            Scope::Standalone(id) => id,
            _ => DOC,
        };
        recorder.record_edit(
            observation(start_ms + delta * 1_000),
            Edit {
                doc,
                place: EditPlace::Text(scope),
                version_id: None,
                kind,
                added,
                removed,
            },
        );
    }
    finish_session(&mut recorder);
}

/// Đưa nhật ký về trước migration 0006 rồi mở lại, để các hàng đang có thành hàng của cách cũ.
fn upgrade_from_previous_app(directory: &std::path::Path, vault: Vault) -> Vault {
    vault
        .write(DbFile::Journal, |tx| {
            let upgraded: bool = tx.query_row(
                "SELECT EXISTS (SELECT 1 FROM pragma_table_info('act_daily_totals')
                                WHERE name = 'words_typed')",
                [],
                |row| row.get(0),
            )?;
            if upgraded {
                tx.execute_batch(
                    "ALTER TABLE act_daily_totals DROP COLUMN words_typed;
                     DELETE FROM schema_migrations WHERE owner = 'nen' AND seq = 6;",
                )?;
            }
            Ok(())
        })
        .unwrap();
    drop(vault);
    Vault::open(directory).unwrap()
}

fn words(vault: &Vault, scope: GoalScope, day: &str) -> Option<f64> {
    let goal = seed_goal(vault, "words", "day", scope);
    daily(&Journey::new(vault, LIBRARY), goal, day).value
}

// Ca 1: gõ 400, dán 800 thì mục tiêu ghi 400. Nhập cũng không tính.
#[test]
fn counts_typed_words_without_pasted_or_imported_ones() {
    let (_dir, vault) = open_vault();
    write(
        &vault,
        WEDNESDAY_MS,
        A,
        &[(Typing, 400, 0), (Paste, 800, 0), (Import, 50, 0)],
    );
    assert_eq!(words(&vault, STORY_SCOPE, WEDNESDAY), Some(400.0));
    // Bất biến 3: cột cũ vẫn cộng mọi loại.
    let added: i64 = vault
        .read(DbFile::Journal, |db| {
            Ok(db.query_row(
                "SELECT words_added FROM act_daily_totals WHERE scope_kind = 'story'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(added, 1_250);
}

// Ca 2: hồi quy, xanh trên mã cũ. Ngày trước nâng cấp vẫn gồm chữ dán.
#[test]
fn keeps_the_number_of_days_before_the_upgrade() {
    let (dir, vault) = open_vault();
    write(&vault, MONDAY_MS, A, &[(Typing, 400, 0), (Paste, 1_000, 0)]);
    let vault = upgrade_from_previous_app(&dir.0, vault);
    for scope in [STORY_SCOPE, GoalScope::All] {
        assert_eq!(words(&vault, scope, MONDAY), Some(1_400.0));
    }
}

// Ca 3: ngày nâng cấp theo cách cũ trọn ngày, ngày sau theo cách mới.
#[test]
fn upgrade_day_keeps_counting_the_old_way_until_midnight() {
    let (dir, vault) = open_vault();
    write(&vault, TUESDAY_MS, A, &[(Typing, 500, 0)]);
    let vault = upgrade_from_previous_app(&dir.0, vault);
    let edits = [(Typing, 100, 0), (Paste, 50, 0)];
    write(&vault, TUESDAY_MS + HOUR_MS, A, &edits);
    write(&vault, WEDNESDAY_MS, A, &edits);
    for scope in [STORY_SCOPE, GoalScope::All] {
        assert_eq!(words(&vault, scope, TUESDAY), Some(650.0));
        assert_eq!(words(&vault, scope, WEDNESDAY), Some(100.0));
    }
}

// Ca 4: hoàn tác rồi làm lại không cộng lần nữa.
#[test]
fn redo_does_not_count_the_same_words_twice() {
    let (_dir, vault) = open_vault();
    write(
        &vault,
        WEDNESDAY_MS,
        A,
        &[(Typing, 10, 0), (Undo, 0, 10), (Undo, 10, 0)],
    );
    assert_eq!(words(&vault, STORY_SCOPE, WEDNESDAY), Some(10.0));
}

// Ca 6: dọn quãng tạo hàng trước, sau đó mới có chữ của ngày đó.
#[test]
fn counts_typed_words_on_a_row_created_by_pruning() {
    let (dir, vault) = open_vault();
    // Chỉ còn quãng của hai ngày; ngày thứ Hai thuộc cách cũ và còn hàng cả Thư viện.
    for day in [MONDAY_MS, TUESDAY_MS] {
        write(&vault, day, A, &[(Typing, 1, 0), (Typing, 1, 0)]);
    }
    let clear = |vault: &Vault, filter: &str| {
        vault
            .write(DbFile::Journal, |tx| {
                Ok(tx.execute(&format!("DELETE FROM act_daily_totals WHERE {filter}"), [])?)
            })
            .unwrap()
    };
    assert_eq!(clear(&vault, "day = '2026-12-15'"), 2);
    assert_eq!(clear(&vault, "scope_kind = 'story'"), 1);
    let vault = upgrade_from_previous_app(&dir.0, vault);
    let pruned = SessionRecorder::open(&vault)
        .unwrap()
        .prune_spans(
            observation(WEDNESDAY_MS + 120 * DAY_MS),
            SpanRetention::ThreeMonths,
        )
        .unwrap();
    assert_eq!(pruned, 2);
    // Hàng do dọn quãng tạo ra: ngày cũ để trống, ngày chưa có số ghi 0.
    let typed: Vec<(String, String, Option<i64>)> = vault
        .read(DbFile::Journal, |db| {
            let mut query = db.prepare(
                "SELECT day, scope_kind, words_typed FROM act_daily_totals
                 ORDER BY day, scope_kind",
            )?;
            Ok(query
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap();
    let row = |day: &str, kind: &str, typed| (day.to_owned(), kind.to_owned(), typed);
    assert_eq!(
        typed,
        [
            row(MONDAY, "all", None),
            row(MONDAY, "story", None),
            row(TUESDAY, "all", Some(0)),
            row(TUESDAY, "story", Some(0)),
        ]
    );

    let edits = [(Typing, 10, 0), (Paste, 5, 0)];
    write(&vault, MONDAY_MS + HOUR_MS, A, &edits);
    write(&vault, TUESDAY_MS + HOUR_MS, A, &edits);
    assert_eq!(words(&vault, STORY_SCOPE, MONDAY), Some(15.0));
    assert_eq!(words(&vault, GoalScope::All, MONDAY), Some(17.0));
    for scope in [STORY_SCOPE, GoalScope::All] {
        assert_eq!(words(&vault, scope, TUESDAY), Some(10.0));
    }
}

// Ca 7: tuần gồm ngày cũ, ngày nâng cấp và ngày mới.
#[test]
fn weekly_goal_reads_each_day_its_own_way() {
    let (dir, vault) = open_vault();
    write(&vault, MONDAY_MS, A, &[(Typing, 400, 0), (Paste, 1_000, 0)]);
    write(&vault, TUESDAY_MS, A, &[(Typing, 500, 0)]);
    let vault = upgrade_from_previous_app(&dir.0, vault);
    let edits = [(Typing, 100, 0), (Paste, 50, 0)];
    write(&vault, TUESDAY_MS + HOUR_MS, A, &edits);
    write(&vault, WEDNESDAY_MS, A, &edits);

    let goal = seed_goal(&vault, "words", "week", STORY_SCOPE);
    let week = progress(&Journey::new(&vault, LIBRARY), goal, WEDNESDAY);
    let values: Vec<_> = week.days.iter().map(|day| day.value.unwrap()).collect();
    assert_eq!(values, [1_400.0, 650.0, 100.0, 0.0, 0.0, 0.0, 0.0]);
}

// Ca 8: Truyện và cả Thư viện cùng cách mới; bản thảo độc lập vào cả Thư viện.
#[test]
fn library_goal_includes_words_typed_in_standalone_drafts() {
    let (_dir, vault) = open_vault();
    let edits = [(Typing, 30, 0), (Paste, 70, 0)];
    write(&vault, WEDNESDAY_MS, A, &edits);
    let draft = Scope::Standalone(DocId::new());
    write(&vault, WEDNESDAY_MS + HOUR_MS, draft, &edits);
    assert_eq!(words(&vault, STORY_SCOPE, WEDNESDAY), Some(30.0));
    assert_eq!(words(&vault, GoalScope::All, WEDNESDAY), Some(60.0));
}

// Ca 10: Truyện mở lần đầu sau khi nâng cấp cũng theo cách cũ trong ngày đó.
#[test]
fn story_first_opened_on_the_upgrade_day_matches_the_library() {
    let (dir, vault) = open_vault();
    seed_other_story(&vault);
    write(&vault, TUESDAY_MS, A, &[(Typing, 500, 0)]);
    let vault = upgrade_from_previous_app(&dir.0, vault);
    let edits = [(Typing, 100, 0), (Paste, 50, 0)];
    write(&vault, TUESDAY_MS + HOUR_MS, A, &edits);
    write(&vault, TUESDAY_MS + 2 * HOUR_MS, B, &edits);
    assert_eq!(words(&vault, STORY_SCOPE, TUESDAY), Some(650.0));
    let other = GoalScope::Story(OTHER_STORY);
    assert_eq!(words(&vault, other, TUESDAY), Some(150.0));
    assert_eq!(words(&vault, GoalScope::All, TUESDAY), Some(800.0));
}
