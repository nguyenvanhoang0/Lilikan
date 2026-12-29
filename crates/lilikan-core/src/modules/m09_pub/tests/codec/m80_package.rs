use super::super::m80::add;
use super::*;
use crate::foundation::n1_vault::import::ImportComparison;

// Nghiệm thu P-M80, ca 8: đọc lịch sử ở kho đích, kể cả ID đã đổi.
#[test]
fn transfer() {
    let (f, t, ch, _) = sample();
    let s = f.scope(ch, t, "vi");
    for (id, time) in [(2, 15), (1, 12)] {
        add(&f, s, id, time, 420, 20, None).unwrap();
    }
    let out = TempDir::new();
    let p = export(&f, &out);
    let restored = restore_with_pub(&p, &out.0);
    let dir = TempDir::new();
    let imported = Vault::open(&dir.0).unwrap();
    import_with_pub(&imported, &p, &ImportRequest::default()).unwrap();
    rename_target(&f.vault, t, "local").unwrap();
    import_with_pub(
        &f.vault,
        &p,
        &ImportRequest {
            decisions: [(f.story_id.0, ImportDecision::Copy)].into(),
            ..Default::default()
        },
    )
    .unwrap();
    for v in [&restored, &imported, &f.vault] {
        let scope = v
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT context_id,chapter_id,target_id
                 FROM pub_records JOIN pub_targets USING(target_id) WHERE name='T1'",
                    [],
                    |row| {
                        Ok(PublicationScope {
                            context_id: ContextId::from_bytes(row.get(0)?),
                            chapter_id: ChapterId::from_bytes(row.get(1)?),
                            target_id: Uuid::from_bytes(row.get(2)?),
                            language_tag: "vi",
                        })
                    },
                )?)
            })
            .unwrap();
        let history = list_publications(v, scope).unwrap();
        assert_eq!(
            history
                .iter()
                .map(|r| r.published_utc_ms)
                .collect::<Vec<_>>(),
            [12, 15]
        );
        for (r, time) in history.into_iter().zip([21, 20]) {
            let row = json!(commands::PubRecord::from(r));
            assert_eq!(row["recorded_utc_ms"], time);
            assert_eq!(row["tz_offset_min"], 420);
        }
    }
}
// Nghiệm thu P-C33 dòng 24 (P-M80 ca 8): ID của v1 lớn hơn v2 và cùng giờ đăng, nên chỉ giờ ghi
// mang theo gói mới cho biết v2 đăng sau. Bản sẵn sàng nằm giữa v1, v2 và chưa từng đăng: nếu v1
// thành lần mới nhất thì nó hiện lại ở Bản cập nhật chờ đăng. Bản đã đăng thì luôn bị loại.
#[test]
fn restore_keeps_the_second_revision_as_published() {
    let (f, t, ch, v1) = sample();
    let s = f.scope(ch, t, "vi");
    add(&f, s, 2, 12, 420, 20, Some(v1)).unwrap();
    let ready = f.save(v1.doc_id, "ready");
    confirm_readiness(&f.vault, s, ready, 21).unwrap();
    let v2 = f.save(v1.doc_id, "v2");
    add(&f, s, 1, 12, 420, 22, Some(v2)).unwrap();
    let out = TempDir::new();
    let restored = restore_with_pub(&export(&f, &out), &out.0);
    let revisions: Vec<_> = list_publications(&restored, s)
        .unwrap()
        .into_iter()
        .map(|p| p.revisions.unwrap())
        .collect();
    assert_eq!(revisions, [[v2], [v1]]);
    let marker = restored
        .read(DbFile::Workspace, |db| {
            current_progress(db, s.context_id, s.chapter_id, s.language_tag)
        })
        .unwrap()
        .into_iter()
        .find(|m| m.stage_code == "published")
        .unwrap();
    assert_eq!(marker.revision_id, Some(v2.revision_id));
    let summary = summarize_progress(&restored, f.context_id, "vi", t).unwrap();
    assert_eq!(summary.published, 1);
    assert!(summary.pending_updates.is_empty());
}
// Nghiệm thu P-M80, ca 9: gói v1 thiếu khóa nhập hai lần không cần quyết định.
#[test]
fn old_package() {
    let (f, t, ch, _) = sample();
    f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 7, None);
    let out = TempDir::new();
    let p = export(&f, &out);
    let mut row = read_batch(&p, &manifest_batch_path(&p, "records/modules/m09_pub/")).remove(0);
    assert!(row.get("recorded_utc_ms").is_none() && row.get("tz_offset_min").is_none());
    let dir = TempDir::new();
    let v = Vault::open(&dir.0).unwrap();
    for _ in 0..2 {
        import_with_pub(&v, &p, &ImportRequest::default()).unwrap();
    }
    row["recorded_utc_ms"] = Value::Null;
    row["tz_offset_min"] = Value::Null;
    assert!(
        v.read(DbFile::Workspace, |db| Ok(PubPackageCodec
            .matches_existing(db, &row)?
            == ImportComparison::Same))
            .unwrap()
    );
}
// Nghiệm thu P-M80, ca 10: chỉ đổi giờ ghi, chọn cả đích.
#[test]
fn recorded_conflict() {
    let (f, t, ch, _) = sample();
    add(&f, f.scope(ch, t, "vi"), 1, 7, 0, 10, None).unwrap();
    let out = TempDir::new();
    let p = export(&f, &out);
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE pub_records SET recorded_utc_ms=11", [])?;
            Ok(())
        })
        .unwrap();
    assert!(import_with_pub(&f.vault, &p, &ImportRequest::default()).is_err());
    for (action, time) in [
        (ImportDecision::KeepLocal, 11),
        (ImportDecision::TakeIncoming, 10),
    ] {
        import_with_pub(
            &f.vault,
            &p,
            &ImportRequest {
                decisions: [(t, action)].into(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            count(&f.vault, "SELECT recorded_utc_ms FROM pub_records"),
            time
        );
    }
}
// Nghiệm thu P-M80, ca 12: chặn ngay tại codec.
#[test]
fn invalid_offset() {
    let (f, t, ch, r) = sample();
    let mut row = publication(&f, t, ch, r);
    for offset in [-841, 841] {
        row["tz_offset_min"] = json!(offset);
        assert_eq!(
            PubPackageCodec.validate(&row).unwrap_err().code,
            "io.unreadable"
        );
    }
}
