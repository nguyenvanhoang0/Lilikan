//! Nghiệm thu P-F16 ở lõi: nơi đang dùng, nguồn của bản sao, tên phần bị bỏ.
use super::*;
use crate::modules::m02_wiki::{
    commands::{WikiProfileGetReq, WikiProfileGetRes, wiki_profile_get},
    lifecycle::purge_profile,
};

fn get(v: &Vault, profile_id: Uuid) -> WikiProfileGetRes {
    wiki_profile_get(v, WikiProfileGetReq { profile_id }).unwrap()
}

fn using(v: &Vault, id: Uuid) -> Vec<(Uuid, i64)> {
    get(v, id)
        .used_in
        .iter()
        .map(|story| (story.id, story.use_count))
        .collect()
}

fn request(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 7,
    }
}

// Ca 2, 4: số chỗ trỏ tới đếm theo từng Truyện, gồm cả chỗ trỏ vào hồ sơ đã gộp.
#[test]
fn counts_uses_per_story_across_merges() {
    let (dir, v) = setup();
    add_story(&v, B);
    assert!(using(&v, H).is_empty());
    add(&v, B, X).unwrap();
    reference_profile(&v, STORY, H, 6).unwrap();
    refs(&dir.workspace(), PLACE, "friend", &[H, X]);
    assert_eq!(using(&v, H), [(STORY, 1)]);
    merge_profiles(&v, OpId::new(), X, H, 7).unwrap();
    // B thêm X trước nên đứng đầu; ở STORY cả hai chỗ giờ cùng trỏ tới H.
    assert_eq!(using(&v, H), [(B, 0), (STORY, 2)]);
    assert_eq!(remove(&v, STORY, H).unwrap_err().code, "conflict.state");
    remove(&v, B, H).unwrap();
    assert_eq!(using(&v, H), [(STORY, 2)]);
}

// Ca 6: Truyện đã dùng hồ sơ qua ID cũ thì dùng lại không thêm quan hệ thứ hai.
#[test]
fn sharing_a_merged_profile_keeps_one_relation() {
    let (dir, v) = setup();
    add(&v, STORY, X).unwrap();
    merge_profiles(&v, OpId::new(), X, H, 7).unwrap();
    for id in [X, H] {
        add(&v, STORY, id).unwrap();
    }
    let count: i64 = dir
        .workspace()
        .query_row("SELECT count(*) FROM scope_shared_refs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(using(&v, H).len(), 1);
}

// Ca 5: hồ sơ ở Lưu trữ không dùng thêm, không sao chép được; gửi lại lượt đã xong vẫn nhận ra.
#[test]
fn an_archived_profile_is_neither_shared_nor_copied() {
    let (_dir, v) = setup();
    add_story(&v, B);
    copy(&v, H, B).unwrap();
    archive_profile(&v, &request(H)).unwrap();
    assert_eq!(add(&v, B, H).unwrap_err().code, "conflict.state");
    let refused = copy_profile(&v, OpId::new(), H, B, 8).unwrap_err();
    assert_eq!(refused.code, "conflict.state");
    assert!(matches!(
        copy(&v, H, B).unwrap().outcome,
        CopyOutcome::Replayed
    ));
}

// Ca 3: phần bị bỏ có tên ở nguồn; hồ sơ đã xóa vĩnh viễn thì tên trống.
#[test]
fn omissions_carry_names() {
    let (dir, v) = rich();
    dir.workspace()
        .execute(
            "UPDATE wiki_attribute_defs SET name = CASE scope_id WHEN ?1 THEN 'Vai' ELSE 'Khác' END
             WHERE attribute_code = 'role'",
            [LIB.as_bytes()],
        )
        .unwrap();
    let named = created(copy_profile(&v, OpId::new(), H, B, 6).unwrap());
    assert_eq!(named.omitted_refs[0].title, "X");
    assert!(
        named
            .omitted_fields
            .iter()
            .any(|field| field.code == "role" && field.name == "Vai")
    );
    archive_profile(&v, &request(X)).unwrap();
    purge_profile(&v, &request(X)).unwrap();
    let purged = created(copy_profile(&v, OpId::new(), H, B, 8).unwrap());
    assert_eq!(ref_ids(&purged), [X]);
    assert_eq!(purged.omitted_refs[0].title, "");
}

// Ca 3: «Sao chép từ…» theo nguồn hiện hành, kể cả khi nguồn đổi tên, gộp hay đã mất.
#[test]
fn a_copy_names_its_current_source() {
    let (_dir, v) = setup();
    add_story(&v, B);
    assert!(get(&v, X).copied_from.is_none());
    copy(&v, X, B).unwrap();
    let origin = || {
        let origin = get(&v, D).copied_from.unwrap();
        (origin.id, origin.title)
    };
    rename_profile(&v, OpId::new(), X, "X mới", 7).unwrap();
    assert_eq!(origin(), (Some(X), "X mới".into()));
    merge_profiles(&v, OpId::new(), X, H, 8).unwrap();
    assert_eq!(origin(), (Some(H), "Hạnh chung".into()));

    let (_dir, v) = setup();
    add_story(&v, B);
    copy(&v, X, B).unwrap();
    archive_profile(&v, &request(X)).unwrap();
    purge_profile(&v, &request(X)).unwrap();
    let origin = get(&v, D).copied_from.unwrap();
    assert_eq!((origin.id, origin.title), (None, String::new()));
}
