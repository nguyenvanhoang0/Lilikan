use super::*;
use crate::foundation::n2_library::{
    LibProgressConfirmManyReq, LibProgressConfirmManyUndoReq, LibProgressConfirmReq,
    lib_progress_confirm, lib_progress_confirm_many, lib_progress_confirm_many_undo,
};

const LIVE: &str = "SELECT count(*) FROM work_progress WHERE revoked_utc_ms IS NULL";

fn batches(vault: &Vault) -> Vec<(Uuid, i64)> {
    vault
        .read(DbFile::Workspace, |db| {
            let sql = "SELECT batch_id, count(*) FROM work_progress WHERE batch_id IS NOT NULL
                       GROUP BY batch_id, context_id ORDER BY min(rowid)";
            Ok(db
                .prepare(sql)?
                .query_map([], |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap()
}

fn undo(vault: &Vault, batch: Uuid) -> Result<(), AppError> {
    let req = LibProgressConfirmManyUndoReq {
        target_op_id: OpId(batch),
    };
    lib_progress_confirm_many_undo(vault, req, 90).map(|_| ())
}

// Nghiệm thu P-G61, ca 9b: nhãn và mã lượt còn đủ ở cả ba đường, mỗi bản hoàn tác được riêng.
#[test]
fn a_labelled_batch_travels_with_the_package() {
    let (f, _, first, rev) = sample();
    let second = f.chapter().0;
    // Nhãn lẻ có trước, sẽ trở lại khi hoàn tác lượt.
    let single = LibProgressConfirmReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_id: first,
        language_tag: "vi".into(),
        stage_code: "edited".into(),
        doc_id: Some(rev.doc_id),
        revision_id: Some(rev.revision_id),
    };
    lib_progress_confirm(&f.vault, single, 20).unwrap();
    let req = LibProgressConfirmManyReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_ids: vec![first, second],
        stage_code: "edited".into(),
    };
    lib_progress_confirm_many(&f.vault, req.clone(), 30).unwrap();
    let batch = req.op_id.0;

    let out = TempDir::new();
    let package = export(&f, &out);
    let restored = restore_with_pub(&package, &out.0);
    let dir = TempDir::new();
    let imported = Vault::open(&dir.0).unwrap();
    // Nhập lại lần hai không sinh khác biệt giả.
    for _ in 0..2 {
        import_with_pub(&imported, &package, &ImportRequest::default()).unwrap();
    }
    for vault in [&restored, &imported] {
        assert_eq!(batches(vault), [(batch, 2)]);
        assert_eq!(count(vault, LIVE), 2);
        // Gửi lại cùng lượt ở kho mới vẫn là một kết quả.
        lib_progress_confirm_many(vault, req.clone(), 80).unwrap();
        undo(vault, batch).unwrap();
        assert_eq!(count(vault, LIVE), 1);
    }

    // Bản sao trong cùng kho có mã lượt riêng, nên hoàn tác bên này không chạm bên kia.
    let copy = ImportRequest {
        decisions: [(f.story_id.0, ImportDecision::Copy)].into(),
        ..Default::default()
    };
    import_with_pub(&f.vault, &package, &copy).unwrap();
    let both = batches(&f.vault);
    assert_eq!(both.len(), 2);
    assert_eq!(both[0], (batch, 2));
    assert_eq!(both[1].1, 2);
    assert_ne!(both[1].0, batch);
    assert_eq!(count(&f.vault, LIVE), 4);
    for (id, left) in [(batch, 3), (both[1].0, 2)] {
        undo(&f.vault, id).unwrap();
        assert_eq!(count(&f.vault, LIVE), left);
    }
}

// Nghiệm thu P-G61: gói không có lượt nào giữ nguyên dạng cũ, để bản app chưa có cột mới còn đọc được.
#[test]
fn a_single_label_keeps_the_old_package_shape() {
    let (f, target, chapter, rev) = sample();
    f.confirm(f.scope(chapter, target, "vi"), "edited", rev);
    let rows = |f: &Fixture| -> Vec<Value> {
        let out = TempDir::new();
        let package = export(f, &out);
        let text = read_batch(
            &package,
            &manifest_batch_path(&package, "records/references"),
        );
        text.into_iter()
            .filter(|row| row["kind"] == "work_progress")
            .collect()
    };
    let before = rows(&f);
    assert_eq!(before.len(), 1);
    assert!(before[0].get("batch_id").is_none());
    let req = LibProgressConfirmManyReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_ids: vec![chapter],
        stage_code: "writing".into(),
    };
    lib_progress_confirm_many(&f.vault, req.clone(), 30).unwrap();
    let carried = rows(&f);
    let batch = json!(req.op_id);
    assert_eq!(
        carried
            .iter()
            .filter(|row| row.get("batch_id") == Some(&batch))
            .count(),
        1
    );
}

// Nghiệm thu P-G61, ca 9b: kho có nhãn từ trước nâng cấp đúng, nhãn cũ không thuộc lượt nào.
#[test]
fn upgrades_a_vault_with_labels() {
    let (f, target, chapter, rev) = sample();
    f.confirm(f.scope(chapter, target, "vi"), "edited", rev);
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace/nen/0022_n2_luot_dat_nhan.sql"
    ));
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "DROP INDEX ix_work_progress_batch;
                 ALTER TABLE work_progress DROP COLUMN batch_id;",
            )?;
            Ok(tx.execute_batch(sql)?)
        })
        .unwrap();
    assert!(batches(&f.vault).is_empty());
    assert_eq!(count(&f.vault, LIVE), 1);
    let req = LibProgressConfirmManyReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_ids: vec![chapter],
        stage_code: "edited".into(),
    };
    lib_progress_confirm_many(&f.vault, req.clone(), 30).unwrap();
    undo(&f.vault, req.op_id.0).unwrap();
    assert_eq!(count(&f.vault, LIVE), 1);
}
