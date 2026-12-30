use super::super::m80::add;
use super::*;

// Nghiệm thu P-G22, ca 10: lần đã sửa giữ giá trị mới, lần đã bỏ vẫn bỏ ở cả ba đường.
#[test]
fn corrections_travel_with_the_package() {
    let (f, t, ch, r) = sample();
    let s = f.scope(ch, t, "vi");
    let edited = add(&f, s, 1, 10, 420, 20, Some(r)).unwrap();
    let wrong = add(&f, s, 2, 11, 420, 21, Some(r)).unwrap();
    let batch = OpId::new();
    let items = [BatchPublication {
        chapter_id: f.chapter().0,
        revisions: &[],
        published_utc_ms: 12,
        tz_offset_min: 420,
    }];
    let request = PublicationBatch {
        context_id: f.context_id,
        language_tag: "vi",
        target_id: t,
        items: &items,
    };
    record_publications(&f.vault, batch, &request, 22).unwrap();
    let link = PublicationEdit {
        published: Some((9, 0)),
        published_link: Some("https://example.com/1"),
        revisions: None,
    };
    update_publication(&f.vault, edited, &link, 23).unwrap();
    let pick = PublicationPick::Publication(wrong);
    void_publications(&f.vault, f.context_id, pick, 24).unwrap();

    let out = TempDir::new();
    let p = export(&f, &out);
    let restored = restore_with_pub(&p, &out.0);
    let dir = TempDir::new();
    let imported = Vault::open(&dir.0).unwrap();
    // Nhập lại lần hai không sinh khác biệt giả.
    for _ in 0..2 {
        import_with_pub(&imported, &p, &ImportRequest::default()).unwrap();
    }
    rename_target(&f.vault, t, "local").unwrap();
    let copy = ImportRequest {
        decisions: [(f.story_id.0, ImportDecision::Copy)].into(),
        ..Default::default()
    };
    import_with_pub(&f.vault, &p, &copy).unwrap();
    for vault in [&restored, &imported, &f.vault] {
        let context = vault
            .read(DbFile::Workspace, |db| {
                let sql = "SELECT c.context_id FROM contexts c JOIN pub_targets t ON t.story_id = c.scope_id
                           WHERE t.name = 'T1' AND c.context_kind = 'main'";
                Ok(db.query_row(sql, [], |row| row.get(0).map(ContextId::from_bytes))?)
            })
            .unwrap();
        let read = || {
            let req = commands::PubStoryProgressGetReq {
                context_id: context,
            };
            commands::pub_story_progress_get(vault, req).unwrap()
        };
        let records = read().records;
        let seen: Vec<_> = records
            .iter()
            .map(|r| (r.published_utc_ms, r.published_link.as_deref()))
            .collect();
        assert_eq!(seen, [(9, link.published_link), (12, None)]);
        // Mã lượt còn dùng được và chỉ chạm Truyện này, kể cả khi bản sao mang cùng mã.
        let live = "SELECT count(*) FROM pub_records WHERE voided_utc_ms IS NULL";
        let before = count(vault, live);
        let batch = PublicationPick::Batch(batch.0);
        void_publications(vault, context, batch, 30).unwrap();
        assert_eq!(count(vault, live), before - 1);
        assert_eq!(read().records.len(), 1);
    }
}

// Nghiệm thu P-G22, ca 10: gói sai kiểu ở hai trường mới bị từ chối.
#[test]
fn refuses_malformed_corrections() {
    invalid_row("voided_utc_ms", json!("hôm qua"));
    invalid_row("batch_id", json!("không phải ID"));
}
