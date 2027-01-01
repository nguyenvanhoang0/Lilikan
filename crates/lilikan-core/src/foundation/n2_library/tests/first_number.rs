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
