// Nghiệm thu P-A96 phần 1: chỗ đứng và số của Chương mới.
use super::{
    chapter_moves::set_archived, empty_items::chapters::save_chapter_content, narrative::snapshot,
    *,
};

fn create(vault: &Vault, story_id: StoryId, volume_id: Option<VolumeId>) -> LibChapterCreateRes {
    lib_chapter_create(vault, create_req(story_id, volume_id), 5).unwrap()
}

fn create_req(story_id: StoryId, volume_id: Option<VolumeId>) -> LibChapterCreateReq {
    LibChapterCreateReq {
        op_id: OpId::new(),
        story_id,
        context_id: None,
        volume_id,
    }
}

/// Chương đã viết, để lượt tạo sau không mở lại nó.
fn written(vault: &Vault, story_id: StoryId, volume_id: Option<VolumeId>) -> ChapterId {
    let created = create(vault, story_id, volume_id);
    write(vault, story_id, &created);
    created.chapter_id
}

fn write(vault: &Vault, story_id: StoryId, created: &LibChapterCreateRes) {
    save_chapter_content(
        vault,
        story_id,
        created.doc_id,
        json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"a"}]}]}),
    );
}

fn order(vault: &Vault, story_id: StoryId) -> Vec<ChapterId> {
    chapters(vault, story_id, None)
        .iter()
        .map(|chapter| chapter.chapter_id)
        .collect()
}

fn keys(vault: &Vault, story_id: StoryId) -> Vec<(ChapterId, String)> {
    chapters(vault, story_id, None)
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter.sort_key))
        .collect()
}

/// Quyển 1 có Chương 1, 2; Quyển 2 có Chương 3, 4.
fn two_volumes(vault: &Vault) -> (StoryId, [VolumeId; 2], [ChapterId; 4]) {
    let story_id = story(vault);
    let first = volume(vault, story_id);
    let one = written(vault, story_id, Some(first));
    let two = written(vault, story_id, Some(first));
    let second = volume(vault, story_id);
    let three = written(vault, story_id, Some(second));
    let four = written(vault, story_id, Some(second));
    (story_id, [first, second], [one, two, three, four])
}

#[test]
fn new_chapter_follows_the_last_one_of_its_volume_01() {
    let mut test = TestVault::new();
    let (story_id, [first, _], [one, two, three, four]) = two_volumes(test.vault());
    let before = keys(test.vault(), story_id);
    let events = |vault: &Vault| -> i64 {
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT count(*) FROM core_events WHERE event_kind = 'structure.moved'",
                    [],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    };
    let moves = events(test.vault());
    let created = create(test.vault(), story_id, Some(first));

    let vault = test.reopen();
    assert_eq!(
        order(vault, story_id),
        [one, two, created.chapter_id, three, four]
    );
    let numbers: Vec<_> = chapters(vault, story_id, None)
        .iter()
        .map(|chapter| chapter.chapter_no)
        .collect();
    assert_eq!(numbers, [Some(1), Some(2), Some(3), Some(4), Some(5)]);
    assert_eq!((created.chapter_no, created.renumbered_count), (Some(3), 2));
    // Bất biến 1: khóa của Chương đã có không đổi, và không lượt dời nào được báo.
    let mut after = keys(vault, story_id);
    after.retain(|(id, _)| *id != created.chapter_id);
    assert_eq!(after, before);
    assert_eq!(events(vault), moves);
}

// Hồi quy, xanh trên mã cũ: ca 2, 3, 4 vẫn ở cuối mạch và không đổi số Chương nào. Ca 3 (Quyển trống) nay
// theo luật của P-G74, ở `empty_volume.rs`; Quyển trống ở cuối danh sách thì hai luật cho cùng chỗ.
#[test]
fn new_chapter_stays_at_the_end_without_a_later_volume_02_03_04() {
    for case in ["last volume", "no volume", "empty volume", "outside"] {
        let test = TestVault::new();
        let vault = test.vault();
        let (story_id, target) = if case == "no volume" {
            let story_id = story(vault);
            written(vault, story_id, None);
            (story_id, None)
        } else {
            let (story_id, [_, second], _) = two_volumes(vault);
            let target = match case {
                "last volume" => Some(second),
                "empty volume" => Some(volume(vault, story_id)),
                _ => None,
            };
            (story_id, target)
        };
        let before = order(vault, story_id);
        let created = create(vault, story_id, target);
        assert_eq!(
            order(vault, story_id),
            [before.as_slice(), &[created.chapter_id]].concat(),
            "{case}"
        );
        assert_eq!(
            (created.chapter_no, created.renumbered_count),
            (Some(before.len() as i64 + 1), 0),
            "{case}"
        );
    }
}

#[test]
fn blank_last_chapter_of_the_volume_is_reopened_05() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let first = volume(vault, story_id);
    let one = written(vault, story_id, Some(first));
    let blank = create(vault, story_id, Some(first));
    let second = volume(vault, story_id);
    let three = written(vault, story_id, Some(second));

    let before = snapshot(vault);
    let reopened = create(vault, story_id, Some(first));
    assert_eq!(
        (reopened.reused, reopened.chapter_id, reopened.doc_id),
        (true, blank.chapter_id, blank.doc_id)
    );
    assert_eq!(
        (reopened.chapter_no, reopened.renumbered_count),
        (Some(2), 0)
    );
    assert_eq!(snapshot(vault), before);

    // Chương trống của Quyển 1 không phải Chương cuối của mạch, nên lượt ngoài Quyển không nhận nó.
    let outside = create(vault, story_id, None);
    assert!(!outside.reused);

    write(vault, story_id, &blank);
    let next = create(vault, story_id, Some(first));
    assert!(!next.reused);
    assert_eq!(
        order(vault, story_id),
        [
            one,
            blank.chapter_id,
            next.chapter_id,
            three,
            outside.chapter_id
        ]
    );
}

#[test]
fn volume_interleaved_with_outside_chapters_uses_its_last_told_one_06() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let mixed = volume(vault, story_id);
    let one = written(vault, story_id, Some(mixed));
    let [two, three, four] = [(); 3].map(|()| written(vault, story_id, None));
    // Đưa Chương 3 vào Quyển, giữ chỗ kể: Quyển có Chương 1 và 3.
    lib_chapter_move(
        vault,
        LibChapterMoveReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            chapter_id: three,
            volume_id: Some(mixed),
            before_chapter_id: Some(four),
        },
        6,
    )
    .unwrap();
    let created = create(vault, story_id, Some(mixed));
    assert_eq!(
        order(vault, story_id),
        [one, two, three, created.chapter_id, four]
    );
    assert_eq!((created.chapter_no, created.renumbered_count), (Some(4), 1));
}

#[test]
fn archived_next_chapter_returns_after_the_new_one_07() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, [first, _], [one, two, three, four]) = two_volumes(vault);
    set_archived(vault, story_id, three, false);
    let created = create(vault, story_id, Some(first));
    assert_eq!((created.chapter_no, created.renumbered_count), (Some(3), 1));
    set_archived(vault, story_id, three, true);
    assert_eq!(
        order(vault, story_id),
        [one, two, created.chapter_id, three, four]
    );
    let mut unique: Vec<_> = keys(vault, story_id)
        .into_iter()
        .map(|(_, key)| key)
        .collect();
    unique.dedup();
    assert_eq!(unique.len(), 5);
}

#[test]
fn repeated_op_id_keeps_one_chapter_in_place_08() {
    let mut test = TestVault::new();
    let (story_id, [first, _], _) = two_volumes(test.vault());
    let req = create_req(story_id, Some(first));
    let created = lib_chapter_create(test.vault(), req, 5).unwrap();
    write(test.vault(), story_id, &created);
    let vault = test.reopen();
    let before = snapshot(vault);
    assert_eq!(lib_chapter_create(vault, req, 6).unwrap(), created);
    assert_eq!(snapshot(vault), before);

    // Gửi lại sau khi mạch đã đổi: số tính theo thứ tự hiện có.
    let next = create(vault, story_id, Some(first));
    let again = lib_chapter_create(vault, req, 7).unwrap();
    assert_eq!(again.chapter_id, created.chapter_id);
    assert_eq!((again.chapter_no, again.renumbered_count), (Some(3), 3));
    assert_eq!(next.renumbered_count, 2);
    set_archived(vault, story_id, created.chapter_id, false);
    let archived = lib_chapter_create(vault, req, 8).unwrap();
    assert_eq!((archived.chapter_no, archived.renumbered_count), (None, 0));
}

#[test]
fn only_chapters_in_the_same_number_sequence_are_counted() {
    let test = TestVault::new();
    let vault = test.vault();
    let (story_id, [first, _], [_, _, three, four]) = two_volumes(vault);
    let set = |sql: &str, id: Option<ChapterId>| {
        vault
            .write(DbFile::Workspace, |tx| {
                match id {
                    Some(id) => tx.execute(sql, [id.to_bytes()])?,
                    None => tx.execute(sql, [story_id.to_bytes()])?,
                };
                Ok(())
            })
            .unwrap();
    };
    set(
        "INSERT INTO chapter_kinds (story_id, kind_id, name, numbering)
         VALUES (?1, 'extra', 'Ngoại truyện', 'own_seq')",
        None,
    );
    set(
        "UPDATE chapters SET kind_id = 'extra' WHERE chapter_id = ?1",
        Some(three),
    );
    let created = create(vault, story_id, Some(first));
    assert_eq!((created.chapter_no, created.renumbered_count), (Some(3), 1));
    write(vault, story_id, &created);
    let last = chapters(vault, story_id, None).pop().unwrap();
    assert_eq!((last.chapter_id, last.chapter_no), (four, Some(4)));

    set(
        "UPDATE chapter_kinds SET numbering = 'none' WHERE story_id = ?1 AND kind_id = 'main'",
        None,
    );
    let unnumbered = create(vault, story_id, Some(first));
    assert_eq!(
        (unnumbered.chapter_no, unnumbered.renumbered_count),
        (None, 0)
    );
}

// Nghiệm thu P-A96 miền MHT-05: 3.000 Chương, chèn vào giữa vẫn là một Chương mới.
#[test]
fn inserts_into_the_middle_of_3000_chapters() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let first = volume(vault, story_id);
    let head = written(vault, story_id, Some(first));
    vault
        .write(DbFile::Workspace, |tx| {
            for number in 0..2_998_u32 {
                let id = Uuid::new_v4();
                crate::foundation::n1_vault::object_registry::create_object(
                    tx,
                    id,
                    "chapter",
                    Some(story_id.0),
                    1,
                )?;
                tx.execute(
                    "INSERT INTO chapters (chapter_id, story_id, title, created_utc_ms)
                     VALUES (?1, ?2, 'Tên', 1)",
                    params![id.as_bytes(), story_id.to_bytes()],
                )?;
                tx.execute(
                    "INSERT INTO chapter_placements (context_id, chapter_id, story_id, sort_key)
                     SELECT context_id, ?1, story_id, ?3 FROM chapter_placements
                     WHERE chapter_id = ?2",
                    params![id.as_bytes(), head.to_bytes(), format!("z{number:05}")],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let created = create(vault, story_id, Some(first));
    assert_eq!(
        (created.chapter_no, created.renumbered_count),
        (Some(2), 2_998)
    );
}
