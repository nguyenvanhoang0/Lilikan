use super::*;
use crate::modules::m10_tr::{RecordReviewReq, SourceReview, record_review};

fn review(f: &Fixture, now: i64) -> Uuid {
    let request = RecordReviewReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        translated_version_id: f.versions(f.en_doc)[0].version_id,
        source_revision_id: f.versions(f.vi_doc)[0].tip_revision_id,
        translated_revision_id: f.versions(f.en_doc)[0].tip_revision_id,
    };
    record_review(&f.vault, &request, now).unwrap()
}

/// Hai lượt rà, lượt sau mang giờ nhỏ hơn. Trả ID theo thứ tự ghi.
fn reviewed() -> (Fixture, [Uuid; 2]) {
    let f = Fixture::new();
    f.save(f.vi_doc, "Mốc r3");
    f.save(f.en_doc, "First draft");
    let en = f.versions(f.en_doc)[0].version_id;
    set_source(&f.vault, &f.request(en, &f.versions(f.vi_doc)[0]), 10).unwrap();
    f.save(f.vi_doc, "Mốc r7");
    let first = review(&f, 1_000);
    f.save(f.vi_doc, "Mốc r9");
    let second = review(&f, 500);
    (f, [first, second])
}

pub(in super::super) fn story_package(f: &Fixture, out: &TempDir) -> PathBuf {
    let scope = PackageScope::Story(f.story_id.0);
    capture_with_m10(&f.vault, &out.0, scope, HistoryPolicy::Automatic).unwrap()
}

fn choose(id: Uuid, decision: ImportDecision) -> ImportRequest {
    ImportRequest {
        decisions: [(id, decision)].into(),
        ..Default::default()
    }
}

/// Xuất Truyện rồi nhập lại vào chính kho đó bằng Sao chép.
pub(in super::super) fn copy_story(f: &Fixture) {
    let out = TempDir::new();
    let path = story_package(f, &out);
    import_with_m10(&f.vault, &path, &choose(f.story_id.0, ImportDecision::Copy)).unwrap();
}

/// ID theo thứ tự ghi của mọi lượt rà.
fn ids(vault: &Vault) -> Vec<Uuid> {
    vault
        .read(DbFile::Workspace, |db| {
            let mut query = db.prepare("SELECT review_id FROM tr_reviews ORDER BY write_order")?;
            let rows = query.query_map([], |r| r.get(0).map(Uuid::from_bytes))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

fn latest(vault: &Vault, f: &Fixture) -> (Option<SourceStatus>, Option<SourceReview>) {
    let mut rows = list_sources(vault, f.context_id, f.en_doc).unwrap();
    let source = rows.remove(0).source.unwrap();
    (source.status, source.review)
}

// Nghiệm thu P-M74 ca 15: sao lưu rồi phục hồi.
#[test]
fn restore_keeps_reviews_in_write_order() {
    let (f, order) = reviewed();
    let before = latest(&f.vault, &f);
    assert_eq!(before.0, Some(SourceStatus::Current));
    let out = TempDir::new();
    let path = capture_with_m10(
        &f.vault,
        &out.0,
        PackageScope::Library,
        HistoryPolicy::Automatic,
    )
    .unwrap();
    let root = TempDir::new();
    let restored = restore_with_m10(&path, &root.0);
    assert_eq!(ids(&restored), order);
    assert_eq!(latest(&restored, &f), before);
    assert_eq!(before.1.unwrap().review_id, order[1]);
}

// Nghiệm thu P-M74 ca 15: nhập vào kho khác, kể cả khi gói xếp lượt rà trước liên kết.
#[test]
fn import_keeps_reviews_in_any_record_order() {
    let (f, order) = reviewed();
    let before = latest(&f.vault, &f);
    let out = TempDir::new();
    let path = story_package(&f, &out);
    let batch = manifest_batch_path(&path, "records/modules/m10_tr/");
    let mut records = read_batch(&path, &batch);
    records.sort_by_key(|row| {
        (
            row["kind"] != "tr_review",
            -row["write_order"].as_i64().unwrap_or(0),
        )
    });
    assert_eq!(records[0]["id"], json!(order[1]));
    rewrite_batch(&path, &batch, &records);

    let target = Fixture::new();
    import_with_m10(&target.vault, &path, &ImportRequest::default()).unwrap();
    assert_eq!(ids(&target.vault), order);
    assert_eq!(latest(&target.vault, &f), before);
}

// Nghiệm thu P-M74 ca 15: Sao chép Truyện đổi đủ năm khóa và giữ nguyên lượt rà gốc.
#[test]
fn copying_the_story_remaps_all_five_keys() {
    let (f, order) = reviewed();
    copy_story(&f);
    type Row = ([u8; 16], [[u8; 16]; 5], i64);
    let rows: Vec<Row> = f
        .vault
        .read(DbFile::Workspace, |db| {
            // Bản chép phải nối trọn trong nhóm mới: liên kết, hai Doc và hai mốc.
            let mut query = db.prepare(
                "SELECT v.review_id, v.source_binding_id, v.source_doc_id, v.source_revision_id,
                        v.translated_doc_id, v.translated_revision_id, v.write_order
                 FROM tr_reviews v
                 JOIN tr_sources s ON s.source_binding_id = v.source_binding_id
                      AND s.source_doc_id = v.source_doc_id AND s.translated_doc_id = v.translated_doc_id
                 JOIN doc_revisions a ON a.doc_id = v.source_doc_id AND a.revision_id = v.source_revision_id
                      AND a.context_id = s.context_id
                 JOIN doc_revisions b ON b.doc_id = v.translated_doc_id AND b.revision_id = v.translated_revision_id
                      AND b.context_id = s.context_id
                 ORDER BY v.write_order",
            )?;
            let rows = query.query_map([], |r| {
                Ok((
                    r.get(0)?,
                    [r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?],
                    r.get(6)?,
                ))
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap();
    assert_eq!(rows.len(), 4);
    for position in 1..=2 {
        let (original, copied): (Vec<&Row>, Vec<&Row>) = rows
            .iter()
            .filter(|row| row.2 == position)
            .partition(|row| order.contains(&Uuid::from_bytes(row.0)));
        assert_eq!((original.len(), copied.len()), (1, 1));
        for key in 0..5 {
            assert_ne!(original[0].1[key], copied[0].1[key], "key {key}");
        }
    }
}

// Nghiệm thu P-M74 ca 16: gói cũ không có lượt rà. Hồi quy, xanh trên mã cũ.
#[test]
fn a_package_without_reviews_still_imports() {
    let f = Fixture::new();
    save_story_a_scenario(&f);
    let out = TempDir::new();
    let path = story_package(&f, &out);
    let target = Fixture::new();
    import_with_m10(&target.vault, &path, &ImportRequest::default()).unwrap();
    assert!(ids(&target.vault).is_empty());
    assert_eq!(stored_rows(&target.vault).len(), 2);
}

// Nghiệm thu P-M74 ca 16: lượt rà trái với gói bị từ chối trước khi ghi dòng nào.
#[test]
fn a_broken_review_record_rejects_the_package_without_writes() {
    use crate::foundation::n1_vault::package::RestoreCodec;

    let (f, order) = reviewed();
    let vi_v1 = f.versions(f.vi_doc)[0].tip_revision_id;
    f.add_version(f.vi_doc);
    let vi_v2 = f.save(f.vi_doc, "VI v2");
    let mut external = f.request(f.add_version(f.en_doc), &f.versions(f.vi_doc)[0]);
    external.source = SourceReference::External(ExternalSource {
        label: "Bản in".into(),
        url: None,
    });
    let external = set_source(&f.vault, &external, 20).unwrap();
    let out = TempDir::new();
    let path = story_package(&f, &out);
    let batch = manifest_batch_path(&path, "records/modules/m10_tr/");
    let good = read_batch(&path, &batch);
    let at = good
        .iter()
        .position(|row| row["id"] == json!(order[0]))
        .unwrap();
    // Ba dòng cuối trỏ bản ghi có thật trong gói, chỉ sai chỗ: trình đọc cho qua, codec phải chặn.
    for (field, value) in [
        ("source_binding_id", json!(Uuid::new_v4())),
        ("source_binding_id", json!(external)),
        ("source_revision_id", json!(vi_v2)),
        ("translated_revision_id", json!(vi_v1)),
    ] {
        let mut records = good.clone();
        records[at][field] = value;
        rewrite_batch(&path, &batch, &records);
        let target = Fixture::new();
        let error = import_with_m10(&target.vault, &path, &ImportRequest::default()).unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{field}: {error:?}");
        assert!(stored_rows(&target.vault).is_empty(), "{field}");
        assert!(ids(&target.vault).is_empty(), "{field}");
    }

    RestoreCodec::validate(&TrPackageCodec, &good[at]).unwrap();
    for (field, value) in [
        ("write_order", json!(-1)),
        ("write_order", Value::Null),
        ("codec_version", json!(2)),
        ("extra", json!(1)),
    ] {
        let mut record = good[at].clone();
        record[field] = value;
        let error = RestoreCodec::validate(&TrPackageCodec, &record).unwrap_err();
        assert_eq!(error.code, "io.unreadable", "{field}");
    }
}

// Ca kề: phạm vi rà chưa có người đọc, nên gói từ chối thay vì biến thành rà cả Doc.
#[test]
fn a_scoped_review_is_not_exported_as_a_whole_review() {
    let (f, order) = reviewed();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE tr_reviews SET review_scope = '{}' WHERE review_id = ?1",
                [order[0].as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let scope = PackageScope::Story(f.story_id.0);
    let error = capture_with_m10(&f.vault, &out.0, scope, HistoryPolicy::Full).unwrap_err();
    assert_eq!(error.code, "io.unreadable");
}

// Ca kề: Giữ bản máy để nguyên lượt rà của máy; Lấy bản gói thì nhóm lượt rà theo gói.
#[test]
fn reimport_follows_the_decision_for_the_translation() {
    let (f, order) = reviewed();
    let out = TempDir::new();
    let path = story_package(&f, &out);
    import_with_m10(&f.vault, &path, &ImportRequest::default()).unwrap();
    assert_eq!(ids(&f.vault), order);

    let local = review(&f, 2_000);
    let doc = f.en_doc.0;
    import_with_m10(&f.vault, &path, &choose(doc, ImportDecision::KeepLocal)).unwrap();
    assert_eq!(ids(&f.vault), [order[0], order[1], local]);
    import_with_m10(&f.vault, &path, &choose(doc, ImportDecision::TakeIncoming)).unwrap();
    assert_eq!(ids(&f.vault), order);
}

// Ca kề: Lấy bản gói cho Doc đã sửa ở cả hai kho. N1 ghi nội dung gói thành mốc mới, không nạp
// mốc của gói, nên lượt rà trỏ mốc đó không có chỗ gắn. Gói vẫn nhập được, các lượt khác giữ đủ.
#[test]
fn import_leaves_out_reviews_of_revisions_the_vault_did_not_take() {
    let (f, order) = reviewed();
    let base = TempDir::new();
    let base_path = story_package(&f, &base);
    let target = Fixture::new();
    import_with_m10(&target.vault, &base_path, &ImportRequest::default()).unwrap();

    f.save(f.en_doc, "Edited on the first machine");
    review(&f, 3_000);
    let out = TempDir::new();
    let path = story_package(&f, &out);
    let request = choose(f.en_doc.0, ImportDecision::TakeIncoming);
    import_with_m10(&target.vault, &path, &request).unwrap();
    assert_eq!(ids(&target.vault), order);
    let (status, review) = latest(&target.vault, &f);
    assert_eq!(status, Some(SourceStatus::Current));
    assert!(review.unwrap().translation_changed);
    // Nhập lại cùng gói không đòi quyết định mới và không đổi gì.
    import_with_m10(&target.vault, &path, &request).unwrap();
    assert_eq!(ids(&target.vault), order);
}
