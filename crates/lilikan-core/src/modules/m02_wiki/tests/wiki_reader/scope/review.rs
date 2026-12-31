//! Hồi quy vòng 1 P-M27. ID tìm thấy có thể khác ID lưu trong quan hệ N2.
use super::*;

fn stored(c: &Connection, story: Uuid) -> Vec<Uuid> {
    c.prepare("SELECT object_id FROM scope_shared_refs WHERE using_scope_id=?1 AND object_kind='wiki_profile' ORDER BY object_id").unwrap().query_map([story.as_bytes()],|r|Ok(Uuid::from_bytes(r.get(0)?))).unwrap().collect::<Result<_,_>>().unwrap()
}

#[test]
fn unlink_search_result() {
    // B1: một cặp cũ, gỡ đúng ID do tìm tên trả về.
    let (dir, v) = setup();
    add(&v, STORY, X).unwrap();
    merge_profiles(&v, OpId::new(), X, H, 7).unwrap();
    let c = dir.workspace();
    let result = WikiReadProvider.find_by_name(&c, find("X")).unwrap();
    assert_eq!(result[0].profile_id, H);
    remove(&v, STORY, result[0].profile_id).unwrap();
    visible(&c, "Hà", H, false);
    assert!(stored(&c, STORY).is_empty());
    remove(&v, STORY, H).unwrap();
}

#[test]
fn unlink_redirect_in_use() {
    // B1: kiểm từng loại chỗ dùng trước khi gỡ bất kỳ cặp nào.
    let (dir, v) = setup();
    add_story(&v, B);
    for id in [X, Y] {
        add(&v, STORY, id).unwrap();
    }
    add(&v, B, X).unwrap();
    merge_profiles(&v, OpId::new(), X, Y, 7).unwrap();
    merge_profiles(&v, OpId::new(), Y, H, 8).unwrap();
    let c = dir.workspace();
    c.execute(
        "UPDATE wiki_text_links SET profile_id=?1 WHERE profile_id=?2",
        params![X.as_bytes(), OTHER_PROFILE.as_bytes()],
    )
    .unwrap();
    let blocked = |kind: &str| {
        let e = remove(&v, STORY, H).unwrap_err();
        assert_eq!(e.code, "conflict.state");
        let fields = e.fields.unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].field, kind);
        assert_eq!(fields[0].reason_key, "in_use");
        assert_eq!(stored(&c, STORY), [X, Y]);
    };
    blocked("text_link");
    c.execute(
        "UPDATE wiki_text_links SET confirm_code='rejected', profile_id=NULL WHERE profile_id=?1",
        [X.as_bytes()],
    )
    .unwrap();
    refs(&c, PLACE, "friend", &[H]);
    blocked("attribute_ref");
    c.execute(
        "DELETE FROM wiki_attribute_refs WHERE target_id=?1",
        [H.as_bytes()],
    )
    .unwrap();
    add(&v, STORY, H).unwrap();
    remove(&v, STORY, X).unwrap();
    assert!(stored(&c, STORY).is_empty());
    assert_eq!(stored(&c, B), [X]);
}

#[test]
fn copy_current_profile() {
    // B2: nhận diện lượt gửi lại bằng ID trong yêu cầu ban đầu.
    let (dir, v) = setup();
    add_story(&v, B);
    add(&v, B, X).unwrap();
    let mut c = dir.workspace();
    define(&c, LIB, "friends", "ref", Some("wiki_profile"));
    refs(&c, H, "friends", &[H]);
    merge_profiles(&v, OpId::new(), X, H, 7).unwrap();
    rename_profile(&v, OpId::new(), H, "Hạnh mới", 8).unwrap();
    let result = copy_profile(&v, OpId(D), X, B, 9).unwrap();
    let p = get_profile(&v, result.id).unwrap();
    assert_eq!(p.title, "Hạnh mới");
    // Đổi tên còn giữ tên cũ làm bí danh. Thứ tự ID mới không xác định.
    let source = get_profile(&v, X).unwrap();
    assert_eq!(p.aliases.len(), source.aliases.len());
    assert!(p.aliases.iter().any(|a| a.text == "Hà"));
    for alias in &source.aliases {
        assert!(
            p.aliases
                .iter()
                .any(|a| a.text == alias.text && a.id != alias.id)
        );
    }
    assert_eq!(values(&c, "friends"), [(0, D)]);
    merge_profiles(&v, OpId::new(), H, Y, 10).unwrap();
    let retry = copy_profile(&v, OpId(D), X, B, 11).unwrap();
    assert_eq!(retry.id, D);
    assert!(matches!(retry.outcome, CopyOutcome::Replayed));
    assert_eq!(copy(&v, H, B).unwrap_err().code, "conflict.state");
    let stamps = list_provenance(&c.transaction().unwrap(), D).unwrap();
    assert_eq!(stamps.len(), 1);
    assert_eq!(stamps[0].source_object_id, Some(X));
    assert_eq!(get_profile(&v, D).unwrap(), p);
}

#[test]
fn replay_report() {
    // Chốt TL: phân biệt không có báo cáo với có báo cáo rỗng.
    for rich_source in [false, true] {
        let (dir, v) = if rich_source {
            rich()
        } else {
            let pair = setup();
            add_story(&pair.1, B);
            pair
        };
        let first = copy(&v, H, B).unwrap();
        let retry = copy(&v, H, B).unwrap();
        assert_eq!(first.id, retry.id);
        let Omissions {
            omitted_refs: targets,
            omitted_fields: mut fields,
            omitted_citations: citations,
        } = created(first);
        assert!(citations.is_empty());
        fields.sort();
        if rich_source {
            assert_eq!(targets, [X, X]);
            assert_eq!(fields, ["other", "role"]);
        } else {
            assert!(targets.is_empty() && fields.is_empty());
        }
        assert!(matches!(retry.outcome, CopyOutcome::Replayed));
        let c = dir.workspace();
        let counts: (i64, i64, i64) = c
            .query_row(
                "SELECT (SELECT count(*) FROM wiki_profiles WHERE profile_id=?1),
                 (SELECT count(*) FROM provenance WHERE dest_object_id=?1),
                 (SELECT count(*) FROM core_events WHERE object_id=?1)",
                [D.as_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(counts, (1, 1, 1));
    }
}
