// Nghiệm thu P-E20: số Chương ở Lưu trữ là số nó mang nếu cả lượt được khôi phục.
use super::*;
use crate::foundation::{n1_vault::object_registry::create_object, n2_library::*};

const NOW: i64 = 10;

/// Số Chương trong Lưu trữ theo ID, đọc qua lệnh thật.
fn numbers(v: &Vault, ids: &[ChapterId]) -> Vec<Option<i64>> {
    let req = serde_json::from_value(json!({"limit":200})).unwrap();
    let page = vault_archive_list(v, req, &[]).unwrap();
    ids.iter()
        .map(|id| {
            let rows: Vec<_> = page.items.iter().filter(|i| i.object_id == id.0).collect();
            assert_eq!(rows.len(), 1);
            rows[0].number
        })
        .collect()
}

fn archive_volume(v: &Vault, s: StoryId, b: VolumeId) {
    lib_volume_delete(v, delete_req(s, b, Some(VolumeDeleteMode::Archive)), NOW).unwrap();
}

fn archive_one(v: &Vault, id: ChapterId) {
    let req = VaultArchiveReq {
        object_id: id.0,
        op_id: OpId::new(),
        undo_of_op_id: None,
        hide_turns: None,
    };
    vault_archive(v, &Editor::new(v.clone()), req, NOW, &[], &[]).unwrap();
}

fn restore_one(v: &Vault, id: Uuid) {
    let req = VaultRestoreReq {
        object_id: id,
        op_id: OpId::new(),
        outside_volume: false,
    };
    vault_restore(v, req, NOW + 1, &[], &[]).unwrap();
}

/// Quyển 1 có Chương 1 đến 3, Quyển 2 có Chương 4 đến 6.
fn two_volumes(v: &Vault) -> (StoryId, VolumeId, [ChapterId; 3], [ChapterId; 3]) {
    let s = story(v);
    let first = volume(v, s);
    let one = std::array::from_fn(|_| chapter(v, s, Some(first)));
    let second = volume(v, s);
    let two = std::array::from_fn(|_| chapter(v, s, Some(second)));
    (s, second, one, two)
}

fn own_seq(v: &Vault, s: StoryId, ids: &[ChapterId]) {
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering, sort)
             VALUES (?1, 'side', 'Side', 0, 'own_seq', 2)",
            [s.to_bytes()],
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

#[test]
fn volume_chapters_keep_their_own_numbers() {
    let mut t = TestVault::new();
    let (s, b, _, two) = two_volumes(t.vault());
    archive_volume(t.vault(), s, b);
    let v = t.reopen();
    assert_eq!(numbers(v, &two), [Some(4), Some(5), Some(6)]);
    // Khôi phục cả lượt thì Chương mang đúng các số vừa hiện.
    restore_one(v, b.0);
    let back: Vec<_> = chapters(v, s, Some(b))
        .iter()
        .map(|c| (c.chapter_id, c.chapter_no))
        .collect();
    assert_eq!(
        back,
        [(two[0], Some(4)), (two[1], Some(5)), (two[2], Some(6))]
    );
}

#[test]
fn own_sequence_counts_apart_within_the_batch() {
    let t = TestVault::new();
    let v = t.vault();
    let s = story(v);
    let outside = chapter(v, s, None);
    let b = volume(v, s);
    let [a, x, c, y, d] = std::array::from_fn(|_| chapter(v, s, Some(b)));
    own_seq(v, s, &[x, y]);
    archive_volume(v, s, b);
    assert_eq!(numbers(v, &[a, c, d]), [Some(2), Some(3), Some(4)]);
    assert_eq!(numbers(v, &[x, y]), [Some(1), Some(2)]);
    assert_eq!(chapters(v, s, None)[0].chapter_id, outside);
}

// Hồi quy, xanh trên mã cũ: hai lượt riêng không đếm lẫn nhau.
#[test]
fn separate_batches_do_not_count_each_other() {
    let t = TestVault::new();
    let v = t.vault();
    let (_, _, _, two) = two_volumes(v);
    archive_one(v, two[0]);
    archive_one(v, two[1]);
    assert_eq!(numbers(v, &two[..2]), [Some(4), Some(4)]);
}

#[test]
fn an_earlier_batch_stays_out_of_the_volume_batch() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, _, two) = two_volumes(v);
    archive_one(v, two[1]);
    archive_volume(v, s, b);
    assert_eq!(numbers(v, &two), [Some(4), Some(4), Some(5)]);
}

#[test]
fn numbers_follow_a_chapter_moved_later() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, one, two) = two_volumes(v);
    let last = chapter(v, s, None);
    archive_volume(v, s, b);
    assert_eq!(numbers(v, &two), [Some(4), Some(5), Some(6)]);
    // Chương 1 dời xuống cuối Truyện, sau chỗ cũ của Quyển đang ở Lưu trữ.
    let req = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id: s,
        context_id: None,
        chapter_id: one[0],
        volume_id: None,
        before_chapter_id: Some(last),
    };
    lib_chapter_move(v, req, NOW + 2).unwrap();
    assert_eq!(numbers(v, &two), [Some(3), Some(4), Some(5)]);
}

#[test]
fn a_branch_with_the_same_chapters_adds_nothing() {
    let t = TestVault::new();
    let v = t.vault();
    let (s, b, _, two) = two_volumes(v);
    let main = main_context(v, s);
    v.write(DbFile::Workspace, |tx| {
        let branch = ContextId::new();
        create_object(tx, branch.0, "context", Some(s.0), 4)?;
        tx.execute(
            "INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
             VALUES(?1,?2,?3,'branch',4)",
            params![branch.to_bytes(), s.to_bytes(), main.to_bytes()],
        )?;
        tx.execute(
            "INSERT INTO chapter_placements(context_id,chapter_id,story_id,volume_id,sort_key)
             SELECT ?1,chapter_id,story_id,volume_id,sort_key FROM chapter_placements WHERE context_id=?2",
            params![branch.to_bytes(), main.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    archive_volume(v, s, b);
    assert_eq!(numbers(v, &two), [Some(4), Some(5), Some(6)]);
}
