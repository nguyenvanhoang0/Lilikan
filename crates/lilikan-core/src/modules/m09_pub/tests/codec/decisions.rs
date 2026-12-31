//! P-M36, vòng 1. Chuỗi thuộc đúng đích, quyết định nhập không làm mất mốc N2.
use super::*;
use std::collections::BTreeMap;

fn decision(target: Uuid, action: ImportDecision) -> ImportRequest {
    ImportRequest {
        decisions: [(target, action)].into(),
        ..Default::default()
    }
}

// Nghiệm thu P-M36: 17, B1. Copy phải có mạch riêng, kể cả khi mọi sự kiện cùng thời điểm.
#[test]
fn probe_copy_chain() {
    copy_chain(false, false);
}

#[test]
fn copy_story_chain() {
    copy_chain(true, false);
}

#[test]
fn copy_chain_overlapping_edition_id() {
    copy_chain(false, true);
}

fn copy_chain(story: bool, overlap: bool) {
    let (f, t, ch, r) = sample();
    let s = f.scope(ch, t, "vi");
    let first = f.append_publication(s, 1, None, "publish", 7, Some(r));
    let second = f.append_publication(s, 2, Some(first), "unpublish", 7, None);
    if overlap {
        // Edition và lần đăng được phép trùng UUID. Cả hai đều đi theo bản sao.
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO pub_editions VALUES (?1,?2,'Other','vi')",
                    params![first.as_bytes(), t.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, t, "Local").unwrap();
    let source = if story { f.story_id.0 } else { t };
    import_with_pub(&f.vault, &p, &decision(source, ImportDecision::Copy)).unwrap();
    if story {
        assert_eq!(
            count(&f.vault, "SELECT count(DISTINCT story_id) FROM pub_targets"),
            2
        );
    }
    if overlap {
        assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_editions"), 2);
    }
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

// Nghiệm thu P-M36: 16. Bỏ qua xem trước vẫn chặn trước lô nghiệp vụ đầu.
#[test]
fn probe_copy_ready() {
    blocked_copy(false);
}
#[test]
fn copy_story_with_readiness_is_blocked() {
    blocked_copy(true);
}

fn blocked_copy(story: bool) {
    let (f, t, _out, p) = ready_target();
    let source = if story { f.story_id.0 } else { t };
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&PubPackageCodec).unwrap();
    let staged = stage_import_package(&f.vault, &p, Uuid::new_v4(), &codecs).unwrap();
    let before = snapshot(&f);
    let err = vault_import(
        &f.vault,
        staged,
        &codecs,
        &decision(source, ImportDecision::Copy),
    )
    .unwrap_err();
    assert_eq!(err.code, "conflict.state");
    let fields = err.fields.unwrap();
    assert_eq!(fields[0].field, "decisions");
    assert_eq!(fields[0].reason_key, "pub_readiness");
    assert!(err.detail.unwrap().contains(&t.to_string()));
    assert_eq!(before, snapshot(&f));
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
fn snapshot(t: &Fixture) -> BTreeMap<String, Vec<Vec<rusqlite::types::Value>>> {
    t.vault
        .read(DbFile::Workspace, |db| {
            let mut tables = db.prepare(
                "SELECT name FROM sqlite_master WHERE type='table'
             AND name NOT IN ('op_jobs','op_attempts','op_item_results')
             AND name NOT LIKE 'sqlite_%'",
            )?;
            let mut data = BTreeMap::new();
            for name in tables.query_map([], |r| r.get::<_, String>(0))? {
                let name = name?;
                let mut stmt = db.prepare(&format!("SELECT * FROM \"{name}\""))?;
                let n = stmt.column_count();
                let values = stmt
                    .query_map([], |r| {
                        (0..n)
                            .map(|i| r.get(i))
                            .collect::<rusqlite::Result<Vec<_>>>()
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                data.insert(name, values);
            }
            Ok(data)
        })
        .unwrap()
}

#[test]
fn only_target_with_readiness_and_its_story_are_blocked() {
    let (f, t, _out, _p) = ready_target();
    let other = create_target(&f.vault, f.story_id, "T2", 20).unwrap();
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, other, "Local T2").unwrap();
    let mut capture = CodecRegistry::default();
    capture.register(&PubPackageCodec).unwrap();
    let mut restore = RestoreCodecRegistry::default();
    let probe = Probe::default();
    restore.register(&probe).unwrap();
    let preview = vault_import_preview(&f.vault, &p, &capture, &restore).unwrap();
    // Phiếu P-E28: Truyện giống hệt không thành mục nào nhưng vẫn báo vì sao không chép được cả Truyện.
    assert!(preview.items.iter().all(|item| item.id != f.story_id.0));
    let story = preview.story_copy_blocked.unwrap();
    assert_eq!(
        (story.parent_id, story.reason_key.as_str()),
        (t, "pub_readiness")
    );
    let rules = preview.copy_restrictions;
    assert_eq!(rules.len(), 2);
    assert_eq!(
        rules.iter().map(|r| r.source_id).collect::<BTreeSet<_>>(),
        [t, f.story_id.0].into()
    );
    assert!(rules.iter().all(|r| r.parent_id == t
        && r.parent_kind == "pub_target"
        && r.reason_key == "pub_readiness"));
    import_with_pub(&f.vault, &p, &decision(other, ImportDecision::Copy)).unwrap();
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_targets"), 3);
    assert_eq!(count(&f.vault, "SELECT count(*) FROM pub_readiness"), 1);
}

#[test]
fn empty_target_follows_copied_story() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "T1", 3).unwrap();
    let out = TempDir::new();
    let p = export(&f, &out);
    rename_target(&f.vault, target, "Local").unwrap();
    import_with_pub(&f.vault, &p, &decision(f.story_id.0, ImportDecision::Copy)).unwrap();
    assert_eq!(
        count(
            &f.vault,
            "SELECT count(DISTINCT story_id) FROM pub_targets WHERE is_default=1"
        ),
        2
    );
    assert_eq!(
        default_target(&f.vault, f.story_id).unwrap().unwrap().name,
        "Local"
    );
    assert_eq!(
        count(&f.vault, "SELECT count(*) FROM pub_targets WHERE name='T1'"),
        1
    );
}

#[test]
fn target_owner_must_match_story() {
    let (f, t, _, _) = sample();
    let out = TempDir::new();
    let p = export(&f, &out);
    let mut row = read_batch(&p, &manifest_batch_path(&p, "records/modules/m09_pub/")).remove(0);
    assert_eq!(row["id"], json!(t));
    row["owner_scope_id"] = json!(Uuid::new_v4());
    assert_eq!(
        RestoreCodec::validate(&PubPackageCodec, &row)
            .unwrap_err()
            .code,
        "io.unreadable"
    );
}

// P-A64 vòng 1 C: tên cha lấy từ codec, kể cả khi cha chính là mục bị chặn.
#[test]
fn a64_readiness_uses_incoming_parent_name() {
    for keep in [true, false] {
        let (f, t, _out, p) = ready_target();
        let mut capture = CodecRegistry::default();
        capture.register(&PubPackageCodec).unwrap();
        let mut restore = RestoreCodecRegistry::default();
        restore.register(&PubPackageCodec).unwrap();
        let preview = vault_import_preview(&f.vault, &p, &capture, &restore).unwrap();
        let item = preview.items.iter().find(|i| i.id == t).unwrap();
        assert_eq!(item.title.as_deref(), Some("T1"));
        let block = item.copy_blocked.as_ref().unwrap();
        assert_eq!(block.parent_id, t);
        assert_eq!(block.parent_kind, "pub_target");
        assert_eq!(block.reason_key, "pub_readiness");
        assert_eq!(block.parent_title.as_deref(), Some("T1"));
        init_vault_info(&f.vault);
        let staged = stage_import_package(&f.vault, &p, Uuid::new_v4(), &restore).unwrap();
        let req = if keep {
            decision(item.id, ImportDecision::KeepLocal)
        } else {
            ImportRequest::default()
        };
        let result = vault_import(&f.vault, staged, &restore, &req);
        if keep {
            assert_eq!(
                result.unwrap().status.receipt.unwrap()["unresolved_items"],
                json!([])
            );
        } else {
            let error = result.unwrap_err();
            assert_eq!(error.code, "conflict.state");
            assert_eq!(error.detail, Some(format!("Module record differs for {t}")));
        }
    }
}
