//! Gộp hồ sơ rồi đi qua gói.
use super::fixture::*;

fn merge(c: &Case, source: Uuid, destination: Uuid) -> Uuid {
    let hooks: [&dyn lilikan_core::contracts::profile_merge::ProfileMergeHook; 1] =
        [&PropositionMerge];
    lifecycle::merge_profiles_with_hooks(&c.v, OpId::new(), source, destination, 5, &hooks)
        .unwrap()
        .merge_id
}
fn undo(c: &Case, merge: Uuid) {
    lifecycle::undo_merge_with_hooks(&c.v, merge, 6, &[&PropositionMerge]).unwrap()
}

/// Lão Lục có mặt ở người, lượt, đáp án, ghim; chỗ trùng với ông Sáu và chỗ không trùng.
/// Ở «Ai đốt ghe», Lão Lục chỉ có mặt trong lượt, không ở danh sách người tham gia.
fn case() -> Case {
    let c = Case::new();
    let i = c.id;
    add_participant(&c.v, &WikiReadProvider, i.ctx, i.key, i.sau, "asker").unwrap();
    c.pin(i.fire, i.sau, 7);
    c
}

// Nghiệm thu P-M86: ca 17.
#[test]
fn merge_can_be_undone_in_the_restored_vault() {
    let c = case();
    let before = c.state();
    let id = merge(&c, c.id.luc, c.id.sau);
    assert_ne!(c.state(), before);
    let restored = c.twin();
    assert_eq!(restored.state(), c.state());
    undo(&restored, id);
    assert_eq!(restored.reopen().state(), before);
}

// Nghiệm thu P-M86: ca 21.
#[test]
fn merge_can_be_undone_in_a_copied_story_without_touching_the_original() {
    let c = case();
    let separate = c.labeled(c.id.story);
    let id = merge(&c, c.id.luc, c.id.sau);
    let merged = c.rows(Some(c.id.ctx));
    let story = c.copy_story();
    let copy: [u8; 16] = c.one(
        "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
        &[&bytes(id)],
    );
    undo(&c, Uuid::from_bytes(copy));
    assert_eq!(c.labeled(story), separate);
    assert_eq!(c.rows(Some(c.id.ctx)), merged);
    // Truyện gốc vẫn hoàn tác được phần của nó.
    undo(&c, id);
    assert_eq!(c.labeled(c.id.story), separate);
    assert_eq!(c.labeled(story), separate);
}

// Nghiệm thu P-M86: ca 21. Nhật ký trước phiếu này không ghi mệnh đề của lượt: bản sao bỏ phần
// M6 của nhật ký, bản gốc vẫn hoàn tác như cũ.
#[test]
fn older_merge_log_is_dropped_from_the_copy_only() {
    let c = case();
    let separate = c.labeled(c.id.story);
    let id = merge(&c, c.id.luc, c.id.sau);
    let log = "SELECT moved_links FROM wiki_merges WHERE merge_id=?1";
    let raw: String = c.one(log, &[&bytes(id)]);
    let mut old: Value = serde_json::from_str(&raw).unwrap();
    for row in old["parts"]["m06_prop"]["turn_people"]
        .as_array_mut()
        .unwrap()
    {
        row.as_object_mut().unwrap().remove("proposition").unwrap();
    }
    c.sql(
        "UPDATE wiki_merges SET moved_links=?2 WHERE merge_id=?1",
        &[&bytes(id), &old.to_string()],
    );
    let story = c.copy_story();
    let merged = c.labeled(story);
    let copy: [u8; 16] = c.one(
        "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
        &[&bytes(id)],
    );
    let copied: Value = serde_json::from_str(&c.one::<String>(log, &[&copy])).unwrap();
    assert!(copied["parts"].get("m06_prop").is_none_or(Value::is_null));
    undo(&c, Uuid::from_bytes(copy));
    assert_eq!(c.labeled(story), merged);
    undo(&c, id);
    assert_eq!(c.labeled(c.id.story), separate);
}

// Nghiệm thu P-A89: Phần 2 hàng 5. Máy đã gộp Lão Lục vào ông Sáu, gói thì chưa.
#[test]
fn taking_a_proposition_about_a_merged_profile_is_refused_before_writing() {
    let theirs = case();
    let ours = theirs.twin();
    let i = ours.id;
    merge(&ours, i.luc, i.sau);
    theirs.ask_at("Câu hỏi chỉ có ở gói", NarrativePlace::Chapter(i.ch[0]));
    let package = theirs.package();
    let before = ours.state();
    let mut choices = vec![(i.fire, TakeIncoming)];
    choices.extend(
        ours.preview(&package)
            .items
            .iter()
            .filter_map(|item| (item.id != i.fire).then_some((item.id, KeepLocal))),
    );
    let error = ours.import(&package, &choices).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(error.detail.as_deref(), Some(i.luc.to_string().as_str()));
    // Câu hỏi mới của gói cũng chưa vào.
    assert_eq!(ours.state(), before);

    choices[0].1 = KeepLocal;
    ours.import(&package, &choices).unwrap();
}
