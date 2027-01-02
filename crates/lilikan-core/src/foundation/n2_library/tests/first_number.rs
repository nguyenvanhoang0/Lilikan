//! Nghiệm thu P-G69: số của Chương đầu tiên theo Truyện. Tên ca theo số ở Bảng ca.

use super::{empty_items::archive_item, *};
use crate::foundation::n6_framework::configuration::{CfgScopeSetReq, ScopeTarget, cfg_scope_set};

fn set_first(vault: &Vault, story_id: StoryId, value: Value) {
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(story_id),
        key: "lib.first_chapter_no".into(),
        value,
    };
    cfg_scope_set(vault, req, 50).unwrap();
}

/// Số hiện và thứ tự kể của từng Chương.
fn numbers(vault: &Vault, story_id: StoryId) -> Vec<(Option<i64>, Option<i64>)> {
    chapters(vault, story_id, None)
        .into_iter()
        .map(|item| (item.chapter_no, item.position_no))
        .collect()
}

/// Hai loại đầu và giữa Truyện thuộc dãy riêng.
fn as_extras(vault: &Vault, story_id: StoryId, ids: &[ChapterId]) {
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering, sort)
                 VALUES (?1, 'side', 'Side', 0, 'own_seq', 2)",
                [story_id.to_bytes()],
            )?;
            for id in ids {
                tx.execute(
                    "UPDATE chapters SET kind_id = 'side' WHERE chapter_id = ?1",
                    [id.to_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
}

// Ca 4, Bất biến 1, 2: chỉ dãy chính cộng thêm; ngoại truyện và thứ tự kể đứng yên; bỏ giá trị thì như cũ.
#[test]
fn case_4_only_the_main_sequence_starts_at_the_first_number() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let other = story(vault);
    let ids: Vec<_> = (0..5).map(|_| chapter(vault, story_id, None)).collect();
    chapter(vault, other, None);
    as_extras(vault, story_id, &[ids[1], ids[3]]);
    let plain = [
        (Some(1), Some(1)),
        (Some(1), None),
        (Some(2), Some(2)),
        (Some(2), None),
        (Some(3), Some(3)),
    ];
    assert_eq!(numbers(vault, story_id), plain);
    set_first(vault, story_id, json!(41));
    let shifted = [
        (Some(41), Some(1)),
        (Some(1), None),
        (Some(42), Some(2)),
        (Some(2), None),
        (Some(43), Some(3)),
    ];
    assert_eq!(numbers(vault, story_id), shifted);
    // Truyện khác không đổi.
    assert_eq!(numbers(vault, other), [(Some(1), Some(1))]);
    set_first(vault, story_id, json!(0));
    assert_eq!(numbers(vault, story_id)[0].0, Some(0));
    set_first(vault, story_id, Value::Null);
    assert_eq!(numbers(vault, story_id), plain);
}

// Hợp đồng `lib_chapter_list`: giao diện nhận số đầu kể cả khi danh sách rỗng.
#[test]
fn the_chapter_list_carries_the_first_number() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let first = || {
        let req = LibChapterListReq {
            story_id,
            context_id: None,
            volume_id: None,
            scope: ChapterListScope::Story,
        };
        lib_chapter_list(vault, req).unwrap().first_chapter_no
    };
    assert_eq!(first(), 1);
    set_first(vault, story_id, json!(41));
    assert_eq!(first(), 41);
}

// Chương ở Lưu trữ mang số của Truyện, Chương phía sau dồn lên từ đó.
#[test]
fn archived_chapters_keep_counting_from_the_first_number() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let ids: Vec<_> = (0..3).map(|_| chapter(vault, story_id, None)).collect();
    set_first(vault, story_id, json!(41));
    let archived = |id: ChapterId| {
        let req = serde_json::from_value(json!({"limit": 200})).unwrap();
        vault_archive_list(vault, req, &[])
            .unwrap()
            .items
            .into_iter()
            .find(|item| item.object_id == id.0)
            .and_then(|item| item.number)
    };
    vault
        .write(DbFile::Workspace, |tx| archive_item(tx, ids[1].0))
        .unwrap();
    assert_eq!(archived(ids[1]), Some(42));
    assert_eq!(numbers(vault, story_id)[1].0, Some(42));
}

// Ca 10 (MHT-05): đo tay với --release --ignored --nocapture. So câu đang dùng với cùng câu đã bỏ phần số đầu, xen kẽ
// từng lượt để máy bận ảnh hưởng hai bên như nhau.
#[test]
#[ignore = "3000 chapters, timing only"]
fn case_10_reading_3000_chapters_stays_within_a_tenth() {
    use std::time::{Duration, Instant};
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    for _ in 0..3_000 {
        chapter(vault, story_id, None);
    }
    set_first(vault, story_id, json!(41));
    let sql = |offset: &str| {
        format!(
            "SELECT c.chapter_id, c.title, CASE k.numbering
               WHEN 'main_seq' THEN COUNT(*) FILTER (WHERE k.numbering = 'main_seq') OVER story{offset}
               WHEN 'own_seq' THEN COUNT(*) OVER kind END
             FROM chapter_placements p
             JOIN chapters c ON c.chapter_id = p.chapter_id
             JOIN chapter_kinds k ON k.story_id = c.story_id AND k.kind_id = c.kind_id
             JOIN objects o ON o.object_id = c.chapter_id
             WHERE c.story_id = ?1 AND c.detached = 0 AND o.lifecycle = 'active'
             WINDOW story AS (ORDER BY p.sort_key, c.chapter_id),
                    kind AS (PARTITION BY c.kind_id ORDER BY p.sort_key, c.chapter_id)
             ORDER BY p.sort_key, c.chapter_id"
        )
    };
    let per_row = sql(concat!(" + ", main_offset_sql!("c.story_id")));
    let once = sql(concat!(" + ", main_offset_sql!("?1")));
    let plain = sql("");
    let read = |sql: &str| -> Duration {
        vault
            .read(DbFile::Workspace, |db| {
                let start = Instant::now();
                let mut stmt = db.prepare(sql)?;
                let rows = stmt.query_map([story_id.to_bytes()], |row| row.get::<_, i64>(2))?;
                assert_eq!(rows.count(), 3_000);
                Ok(start.elapsed())
            })
            .unwrap()
    };
    let mut spent = [Vec::new(), Vec::new(), Vec::new()];
    for _ in 0..60 {
        for (sql, spent) in [&plain, &once, &per_row].into_iter().zip(&mut spent) {
            spent.push(read(sql));
        }
    }
    let [plain, once, per_row] = spent.map(|mut spent| {
        spent.sort();
        spent[spent.len() / 2].as_secs_f64() * 1e3
    });
    let started = Instant::now();
    assert_eq!(numbers(vault, story_id)[2_999].0, Some(3_040));
    eprintln!(
        "plain {plain:.2} ms, once {once:.2} ms, per row {per_row:.2} ms, whole read {:.2} ms",
        started.elapsed().as_secs_f64() * 1e3
    );
}
