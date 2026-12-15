use super::*;
use serde_json::Value;

fn latest_job(fixture: &Fixture) -> Uuid {
    fixture.read(|db| {
        db.query_row(
            "SELECT job_id FROM import_receipts ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

fn results(fixture: &Fixture, job: Uuid) -> Vec<(String, String)> {
    fixture.read(|db| {
        let mut query = db.prepare(
            "SELECT item_key, result FROM op_item_results WHERE job_id = ?1 ORDER BY item_key",
        )?;
        query
            .query_map([job.as_bytes()], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    })
}

fn assert_reused(fixture: &Fixture, expected_head: &(Uuid, Uuid, String), revision_count: i64) {
    let results = results(fixture, latest_job(fixture));
    assert!(!results.is_empty());
    let other = results
        .iter()
        .filter(|(_, result)| result != "reuse")
        .collect::<Vec<_>>();
    assert!(other.is_empty(), "Unexpected item outcomes: {other:?}");
    assert_eq!(&head(fixture), expected_head);
    assert_eq!(
        fixture.number("SELECT count(*) FROM doc_revisions"),
        revision_count
    );
}

// Nghiệm thu P-A25 ca 2a: cùng hash do hai lượt lưu độc lập.
#[test]
fn c02_reuses_equivalent_working_content_with_independent_revision_ids() {
    let source = Fixture::new();
    let chapter = ChapterPackage::capture(&source);
    let target = Fixture::from_package(&chapter.path).unwrap();
    assert_ne!(chapter.edit_local(&source), chapter.edit_local(&target));
    let local = head(&target);
    assert_eq!(local.2, head(&source).2);
    let codecs = CodecRegistry::default();
    let package = source.package(chapter.story, &codecs);
    target.import(&package, &codecs, &[], false).unwrap();
    assert_reused(&target, &local, 2);
}

// Nghiệm thu P-A25 ca 2b: lượt nhận nội dung đã tạo revision cục bộ.
#[test]
fn c02_reuses_the_local_revision_created_by_take_incoming() {
    let source = Fixture::new();
    let chapter = ChapterPackage::capture(&source);
    let target = Fixture::from_package(&chapter.path).unwrap();
    let incoming = chapter.edit_local(&source);
    let codecs = CodecRegistry::default();
    let package = source.package(chapter.story, &codecs);
    let decisions = [(chapter.doc.doc_id.0, "take_incoming")];
    target.import(&package, &codecs, &decisions, false).unwrap();
    let accepted = head(&target);
    assert_ne!(accepted.0, incoming);
    assert_eq!(accepted.2, head(&source).2);
    target.import(&package, &codecs, &decisions, false).unwrap();
    assert_reused(&target, &accepted, 2);
}

fn assert_receipt(fixture: &Fixture, imported: ImportResult) -> Value {
    assert_eq!(imported.status.phase, JobPhase::Done);
    let receipt = imported.status.receipt.unwrap();
    let job = latest_job(fixture);
    assert_eq!(
        fixture.vault.job_status(job).unwrap().receipt.as_ref(),
        Some(&receipt)
    );
    let stored: String = fixture.read(|db| {
        db.query_row(
            "SELECT result FROM import_receipts WHERE job_id = ?1",
            [job.as_bytes()],
            |row| row.get(0),
        )
    });
    assert_eq!(serde_json::from_str::<Value>(&stored).unwrap(), receipt);
    receipt
}

// Nghiệm thu P-A25 ca 3a: mục chưa quyết định được báo trong biên nhận Done.
#[test]
fn c03_completion_receipt_reports_persisted_unresolved_items() {
    let source = Fixture::new();
    let chapter = ChapterPackage::capture(&source);
    let target = Fixture::from_package(&chapter.path).unwrap();
    let local = head(&target);
    assert_ne!(chapter.edit_local(&source), local.0);
    let codecs = CodecRegistry::default();
    let package = source.package(chapter.story, &codecs);

    let unresolved = target.import(&package, &codecs, &[], false).unwrap();
    let unresolved_job = latest_job(&target);
    let receipt = assert_receipt(&target, unresolved);
    let expected = results(&target, unresolved_job)
        .into_iter()
        .filter(|(_, result)| result == "conflict.state")
        .map(|(key, _)| json!({"item_key": key, "outcome": {"code": "conflict.state"}}))
        .collect::<Vec<_>>();
    assert!(
        expected
            .iter()
            .any(|item| item["item_key"].as_str().unwrap().starts_with("doc_head:"))
    );
    assert_eq!(receipt["unresolved_items"], json!(expected));

    let kept = target
        .import(
            &package,
            &codecs,
            &[(chapter.doc.doc_id.0, "keep_local")],
            false,
        )
        .unwrap();
    let kept_job = latest_job(&target);
    assert!(
        results(&target, kept_job)
            .iter()
            .any(|(_, result)| result == "keep_local")
    );
    assert_eq!(assert_receipt(&target, kept)["unresolved_items"], json!([]));
    assert_eq!(
        target.vault.job_status(unresolved_job).unwrap().receipt,
        Some(receipt)
    );
    assert_eq!(head(&target), local);
    assert_eq!(target.number("SELECT count(*) FROM doc_revisions"), 1);
}

// Nghiệm thu P-A25 ca 3b: cùng nội dung vẫn giữ xung đột metadata nếu chọn nhận.
#[test]
fn c03_take_incoming_keeps_metadata_conflicts_visible() {
    let source = Fixture::new();
    let chapter = ChapterPackage::capture(&source);
    let target = Fixture::from_package(&chapter.path).unwrap();
    assert_ne!(chapter.edit_local(&source), chapter.edit_local(&target));
    let local = head(&target);
    assert_eq!(local.2, head(&source).2);
    source
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE chapters SET title = 'Lời mở' WHERE chapter_id = ?1",
                [chapter.chapter.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let codecs = CodecRegistry::default();
    let package = source.package(chapter.story, &codecs);
    let receipt = assert_receipt(
        &target,
        target
            .import(
                &package,
                &codecs,
                &[(chapter.chapter, "take_incoming")],
                false,
            )
            .unwrap(),
    );
    assert_eq!(
        receipt["unresolved_items"],
        json!([{
            "item_key": format!("chapter:{{\"chapter_id\":\"{}\"}}", chapter.chapter),
            "outcome": {"code": "conflict.state"}
        }])
    );
    assert_eq!(head(&target), local);
    let title: String =
        target.read(|db| db.query_row("SELECT title FROM chapters", [], |row| row.get(0)));
    assert!(title.is_empty());
    let kept = target
        .import(&package, &codecs, &[(chapter.chapter, "keep_local")], false)
        .unwrap();
    assert_eq!(assert_receipt(&target, kept)["unresolved_items"], json!([]));
    assert!(
        results(&target, latest_job(&target))
            .iter()
            .any(|(key, result)| key.starts_with("chapter:") && result == "keep_local")
    );
}

// Nghiệm thu P-A25 ca 9: chỉ gói Toàn Thư viện cùng mã kho được hòa giải.
#[test]
fn c09_full_library_requires_the_same_vault_before_writing_a_job() {
    let seed = Fixture::new();
    let chapter = ChapterPackage::capture(&seed);
    let source = Fixture::from_package(&chapter.path).unwrap();
    let target = Fixture::from_package(&chapter.path).unwrap();
    let codecs = CodecRegistry::default();
    let package = source.capture_scope(PackageScope::Library, &codecs);
    let vault_id = |fixture: &Fixture| {
        fixture.read(|db| {
            db.query_row("SELECT vault_id FROM vault_info", [], |row| {
                row.get::<_, [u8; 16]>(0)
            })
        })
    };
    assert_ne!(vault_id(&source), vault_id(&target));
    let before = business_snapshot(&target);
    let error = target.import(&package, &codecs, &[], false).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(target.number("SELECT count(*) FROM op_jobs"), 0);
    assert_eq!(target.number("SELECT count(*) FROM op_item_results"), 0);
    assert_eq!(target.number("SELECT count(*) FROM import_receipts"), 0);
    assert_eq!(business_snapshot(&target), before);

    let local = head(&source);
    source.import(&package, &codecs, &[], false).unwrap();
    assert_reused(&source, &local, 1);
}

// Ca kề bên B1: mốc phiên mới vẫn cần quyết định khi revision chỉ trùng nội dung.
#[test]
fn c02_reports_a_checkpoint_for_a_reused_source_revision() {
    let source = Fixture::new();
    let chapter = ChapterPackage::capture(&source);
    let target = Fixture::from_package(&chapter.path).unwrap();
    assert_ne!(
        chapter.edit_with_kind(&source, SaveKind::SessionEnd),
        chapter.edit_local(&target)
    );
    assert_eq!(source.number("SELECT count(*) FROM doc_checkpoints"), 1);
    let local = head(&target);
    assert_eq!(local.2, head(&source).2);
    let codecs = CodecRegistry::default();
    let package = source.package(chapter.story, &codecs);
    let result = target.import(&package, &codecs, &[], false).unwrap();
    let receipt = assert_receipt(&target, result);
    let items = receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert!(
        items[0]["item_key"]
            .as_str()
            .unwrap()
            .starts_with("doc_checkpoint:")
    );
    assert_eq!(items[0]["outcome"]["code"], "conflict.state");
    assert_eq!(target.number("SELECT count(*) FROM doc_checkpoints"), 0);
    assert_eq!(target.number("SELECT count(*) FROM doc_revisions"), 2);
    assert_eq!(head(&target), local);
}
