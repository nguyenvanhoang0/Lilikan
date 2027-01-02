//! Sao chép cả Truyện, và hoàn tác gộp ở bản sao.
use super::fixture::*;

// Nghiệm thu P-M85: ca 11. So bằng nhãn: ID nào còn trỏ về Truyện gốc sẽ lộ ra ở phép so.
#[test]
fn a_copied_story_has_its_own_facts() {
    let c = Case::new();
    let source = c.all();
    let story = c.copy_story();
    let c = c.reopen();
    assert_eq!(c.rows(Some(c.id.ctx)), source);
    assert_eq!(c.labeled(story), c.labeled(c.id.story));
    let copied = c.rows(Some(c.context_of(story)));
    assert_eq!(copied.len(), source.len());
    let ids: Vec<_> = source.iter().map(|row| &row[0]).collect();
    assert!(copied.iter().all(|row| !ids.contains(&&row[0])));
}

// Nghiệm thu P-M85: Hợp đồng. Bản sao giữ nguyên ID cảnh ngoài gói.
#[test]
fn a_copied_story_keeps_the_id_of_a_missing_scene() {
    let c = Case::plain();
    let scene = Uuid::new_v4();
    c.write(|tx| {
        create_object(tx, scene, "tl_scene", Some(c.id.story.0), 3)?;
        tx.execute(
            "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",
            [bytes(scene)],
        )?;
        Ok(())
    });
    c.from(c.id.sau, JOB, "\"chèo đò\"", Scene(c.id.scene[0]));
    c.sql(
        "UPDATE moc_fact_states SET start_scene_id=?1",
        &[&bytes(scene)],
    );
    let story = c.copy_story();
    let copied = c.rows(Some(c.context_of(story)));
    assert_eq!(copied.len(), 1);
    assert!(copied[0].contains(&scene.to_string()));
}

/// Lão Lục có dữ kiện ở cảnh, có bằng chứng, có việc Cần xử lý đang mở, và một quan hệ trùng.
fn merged() -> (Case, Uuid, Rows) {
    let c = Case::new();
    let i = c.id;
    let home = c.span(
        i.luc,
        HOME,
        "\"Lò rèn\"",
        Scene(i.scene[0]),
        Scene(i.scene[1]),
    );
    c.sql(
        "UPDATE moc_fact_states SET evidence_id=(SELECT evidence_id FROM relation_evidence)
         WHERE fact_id=?1",
        &[&bytes(home)],
    );
    c.from(i.luc, JOB, "\"thợ rèn\"", c.at(2));
    c.span(i.luc, "cao", "\"cao\"", c.at(1), c.at(8));
    archive_chapter(
        &c.v,
        LifecycleReq {
            op_id: OpId::new(),
            story_id: i.story,
            context_id: Some(i.ctx),
            id: i.ch[7],
        },
        6,
        &[&FactsShift(&TimelineReadProvider, &WikiReadProvider)],
    )
    .unwrap();
    assert!(!c.reviews().is_empty());
    let separate = c.labeled(i.story);
    let merge = c.merge(i.luc, i.sau);
    let log: String = c.one("SELECT moved_links FROM wiki_merges", &[]);
    for part in ["review_id", "relation_after", "\"moved\""] {
        assert!(log.contains(part), "{part}");
    }
    (c, merge, separate)
}

fn copied_merge(c: &Case, merge: Uuid) -> Uuid {
    Uuid::from_bytes(c.one(
        "SELECT merge_id FROM wiki_merges WHERE merge_id<>?1",
        &[&bytes(merge)],
    ))
}

// Nghiệm thu P-M85: ca 16.
#[test]
fn undoing_a_merge_in_the_copy_leaves_the_original_alone() {
    let (c, merge, separate) = merged();
    let story = c.copy_story();
    assert_eq!(c.labeled(story), c.labeled(c.id.story));
    let original = (c.rows(Some(c.id.ctx)), c.reviews());
    c.undo(copied_merge(&c, merge));
    assert_eq!(c.labeled(story), separate);
    assert_eq!((c.rows(Some(c.id.ctx)), c.reviews()), original);
    // Truyện gốc vẫn hoàn tác được phần của nó.
    c.undo(merge);
    assert_eq!(c.labeled(c.id.story), separate);
    assert_eq!(c.labeled(story), separate);
}

// Nghiệm thu P-M85: Hợp đồng `remap_merge_part`. Dòng của bản ghi không được sao chép phải rời
// nhật ký bản sao, nếu không hoàn tác ở đó sẽ sửa Truyện gốc.
#[test]
fn the_copied_log_keeps_only_copied_rows() {
    let (c, _, _) = merged();
    let log: String = c.one("SELECT moved_links FROM wiki_merges", &[]);
    let log: Value = serde_json::from_str(&log).unwrap();
    let part = &log["parts"]["m07_moc"];
    let entries = part.as_array().unwrap();
    assert!(entries.len() > 3);
    let remap =
        |ids: &dyn Fn(Uuid) -> Option<Uuid>| FactPackageCodec.remap_merge_part(part, ids).unwrap();
    assert_eq!(remap(&|_| None), None);
    let id = |entry: &Value| {
        let row = entry.get("after").unwrap_or(&entry["relation_after"]);
        Uuid::parse_str(row["id"].as_str().unwrap()).unwrap()
    };
    let (only, new) = (id(&entries[0]), Uuid::new_v4());
    let left = remap(&|old| (old == only).then_some(new)).unwrap();
    let left = left.as_array().unwrap();
    assert_eq!((left.len(), id(&left[0])), (1, new));
    assert_eq!(left[0]["after"]["profile"], entries[0]["after"]["profile"]);

    let empty = FactPackageCodec.remap_merge_part(&json!(null), &|_| None);
    assert_eq!(empty.unwrap(), None);
    let broken = FactPackageCodec.remap_merge_part(&json!([{"after": 1}]), &Some);
    assert_eq!(broken.unwrap_err().code, "io.unreadable");
}
