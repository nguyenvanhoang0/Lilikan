//! P-M36, vòng 1. Chuỗi thuộc đúng đích, quyết định nhập không làm mất mốc N2.
use super::*;

fn decision(target: Uuid, action: ImportDecision) -> ImportRequest {
    ImportRequest {
        decisions: [(target, action)].into(),
        ..Default::default()
    }
}

// B1: Copy phải có mạch riêng, kể cả khi mọi sự kiện cùng thời điểm.
#[test]
fn probe_copy_chain() {
    let (f, t, ch, r) = sample();
    let s = f.scope(ch, t, "vi");
    let first = f.append_publication(s, 1, None, "publish", 7, Some(r));
    let second = f.append_publication(s, 2, Some(first), "unpublish", 7, None);
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, t, "Local").unwrap();
    import_with_pub(&f.vault, &p, &decision(t, ImportDecision::Copy)).unwrap();
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_records"), 4);
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(DISTINCT a.target_id) FROM pub_records a
       JOIN pub_records b ON b.publication_id=a.replaces_publication_id
       WHERE a.target_id=b.target_id AND a.record_kind='unpublish' AND b.record_kind='publish'"
        ),
        2
    );
    f.vault.read(DbFile::Workspace,|c|{
        let intact:bool=c.query_row("SELECT EXISTS(SELECT 1 FROM pub_records a JOIN pub_records b
           ON a.replaces_publication_id=b.publication_id
           WHERE a.publication_id=?1 AND b.publication_id=?2 AND a.target_id=?3 AND b.target_id=?3)",
           params![second.as_bytes(),first.as_bytes(),t.as_bytes()],|r|r.get(0))?;
        assert!(intact);
        Ok(())
    }).unwrap();
}

#[test]
fn local_predecessor_must_share_effective_target() {
    let (f, t, ch, r) = sample();
    let other = create_target(&f.vault, f.story_id, "T2", 5).unwrap();
    let first = f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 7, Some(r));
    let mut row = publication(&f, other, ch, r);
    row["replaces_publication_id"] = json!(first);
    let import = |row| {
        f.vault.write(DbFile::Workspace, |tx| {
            PubPackageCodec.load_import(tx, &[row], &ImportLoadContext::default())
        })
    };
    assert_eq!(import(row.clone()).unwrap_err().code, "io.unreadable");
    row["target_id"] = json!(t);
    import(row).unwrap();
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_records"), 2);
}

#[test]
fn predecessor_from_another_target_in_batch_is_rejected() {
    let (f, t, ch, r) = sample();
    let other = create_target(&f.vault, f.story_id, "T2", 5).unwrap();
    let first = publication(&f, t, ch, r);
    let mut next = publication(&f, other, ch, r);
    next["replaces_publication_id"] = first["id"].clone();
    assert_eq!(load(&f, &[next, first]).unwrap_err().code, "io.unreadable");
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_records"), 0);
}

fn ready_target() -> (Fixture, Uuid, TempDir, PathBuf) {
    let (f, t, ch, r) = sample();
    let s = f.scope(ch, t, "vi");
    f.confirm(s, "draft_done", r);
    f.confirm(s, "edited", r);
    confirm_readiness(&f.vault, s, r, 15).unwrap();
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, t, "Local").unwrap();
    (f, t, out, p)
}

#[test]
fn probe_copy_ready() {
    let (f, t, _out, p) = ready_target();
    let before = count(&f.vault, "SELECT count(*) FROM work_progress");
    // Gọi thẳng để kiểm đường không qua xem trước.
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&PubPackageCodec).unwrap();
    let staged = stage_import_package(&f.vault, &p, Uuid::new_v4(), &codecs).unwrap();
    let err = vault_import(
        &f.vault,
        staged,
        &codecs,
        &decision(t, ImportDecision::Copy),
    )
    .unwrap_err();
    assert_eq!(
        count(&f.vault, "SELECT count(*) FROM work_progress"),
        before
    );
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_readiness JOIN pub_targets USING(target_id) WHERE name='Local'"
        ),
        1
    );
    assert_eq!(err.code, "conflict.state");
}

#[test]
fn readiness_allows_keep_and_take() {
    let (f, t, _out, p) = ready_target();
    for (action, name) in [
        (ImportDecision::KeepLocal, "Local"),
        (ImportDecision::TakeIncoming, "T1"),
    ] {
        import_with_pub(&f.vault, &p, &decision(t, action)).unwrap();
        assert_eq!(
            default_target(&f.vault, f.story_id).unwrap().unwrap().name,
            name
        );
        assert_eq!(
            count(
                &f.vault,
                "SELECT count(*) FROM pub_readiness JOIN work_progress USING(progress_id)"
            ),
            1
        );
    }
}

#[test]
fn missing_default_preserves_destination() {
    let (f, t, _, _) = sample();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE pub_targets SET is_default=0", [])?;
            Ok(())
        })
        .unwrap();
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, t, "Local").unwrap();
    let err =
        import_with_pub(&f.vault, &p, &decision(t, ImportDecision::TakeIncoming)).unwrap_err();
    assert_eq!(err.code, "io.unreadable");
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_targets WHERE name='Local' AND is_default=0"
        ),
        1
    );
}

// Đối chứng: không có mốc Sẵn sàng đăng, Copy riêng đích vẫn hợp lệ.
#[test]
fn copy_without_readiness() {
    let (f, t, ch, r) = sample();
    f.append_publication(f.scope(ch, t, "vi"), 1, None, "publish", 7, Some(r));
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, t, "Local").unwrap();
    import_with_pub(&f.vault, &p, &decision(t, ImportDecision::Copy)).unwrap();
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(DISTINCT target_id) FROM pub_records"
        ),
        2
    );
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_readiness"), 0);
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(*) FROM pub_targets WHERE name='Local'"
        ),
        1
    );
}
