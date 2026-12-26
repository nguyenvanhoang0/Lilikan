//! Nghiệm thu P-A71 trên kho thật, đổi việc sau khi hủy.
use super::*;
use crate::foundation::n1_vault::import::{ImportPreview, vault_import_preview};

fn cancel(
    v: &Vault,
    p: &Path,
    r: &RestoreCodecRegistry<'_>,
    batch: usize,
    choices: &[(Uuid, ImportDecision)],
) {
    let job = Uuid::new_v4();
    let staged = stage_import_package(v, p, job, r).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    v.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS cancellation(n); INSERT INTO cancellation VALUES(1)",
        )?;
        let commits = AtomicUsize::new(0);
        tx.commit_hook(Some(move || {
            // Cài hook, xếp việc, mở lượt chạy rồi mới tới lô dữ liệu.
            if commits.fetch_add(1, Ordering::SeqCst) == 2 + batch {
                flag.store(true, Ordering::SeqCst);
            }
            false
        }))?;
        Ok(())
    })
    .unwrap();
    let req = ImportRequest {
        decisions: choices.iter().copied().collect(),
        ..Default::default()
    };
    let result = vault_import_with_cancel(v, staged, r, &req, &cancel);
    v.write(DbFile::Workspace, |tx| {
        tx.commit_hook(None::<fn() -> bool>)?;
        Ok(())
    })
    .unwrap();
    let err = result.unwrap_err();
    assert_eq!(err.code, "op.cancelled", "{err:?}");
    let receipts = imported(v, job);
    let keys = &receipts["receipts"];
    assert!(keys.iter().any(|k| k.starts_with("story:")), "{keys:?}");
    assert_eq!(
        keys.iter().any(|k| k.starts_with("m04_tl:")),
        batch == 2,
        "{keys:?}"
    );
    assert!(!keys.iter().any(|k| k.starts_with("wiki:")));
    if batch == 2 {
        for kind in ["tl_arc", "tl_scene", "tl_timeline"] {
            let sql = format!(
                "SELECT count(*) FROM op_item_results WHERE hex(job_id)='{}' AND target_kind='{kind}' AND target_id IS NOT NULL AND result='take_incoming' AND item_key GLOB 'm04_tl:*'",
                job.simple().to_string().to_uppercase()
            );
            assert_eq!(count(v, &sql), 1, "{kind}: {keys:?}");
        }
    }
}
fn preview(v: &Vault, p: &Path) -> ImportPreview {
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    vault_import_preview(v, p, &codecs, &readers()).unwrap()
}
fn first(t: &Target, p: &Path) {
    let v = t.vault();
    cancel(v, p, &readers(), 1, &[]);
    assert_eq!(count(v, "SELECT count(*) FROM tl_scenes"), 0);
    assert_eq!(count(v, "SELECT count(*) FROM tl_timelines"), 0);
}
fn snapshot(v: &Vault) -> BTreeMap<&'static str, Vec<String>> {
    let mut data = imported(v, Uuid::nil());
    data.remove("receipts");
    data.insert("links",text_rows(v,"SELECT concat_ws('|',hex(s.scene_id),s.title,hex(t.timeline_id),t.name) FROM tl_scenes s JOIN tl_timelines t USING(context_id,timeline_id) ORDER BY 1"));
    data
}
fn reopen(archived: bool) {
    let c = Case::new();
    if archived {
        shelve_arc(&c);
    }
    let p = c.package();
    let control = Target::new();
    import(control.vault(), &p, &[]);
    let mut t = Target::new();
    first(&t, &p);
    t.reopen();
    let job = Uuid::new_v4();
    apply(t.vault(), &p, job, &[]).unwrap();
    t.reopen();
    assert_eq!(receipt(t.vault(), job)["unresolved_items"], json!([]));
    assert_eq!(snapshot(t.vault()), snapshot(control.vault()));
    assert_eq!(read_timeline(t.vault(), c.key).unwrap(), c.f.view(c.key));
}
// Ca 1.
#[test]
fn a71_reopen() {
    reopen(false)
}
// Ca 2.
#[test]
fn a71_archived_arc() {
    reopen(true)
}
// Ca 4. Sao chép là hồi quy xanh trên mã cũ.
#[test]
fn a71_copy_keep() {
    for decision in [ImportDecision::Copy, ImportDecision::KeepLocal] {
        let c = Case::new();
        let p = c.package();
        let t = Target::new();
        first(&t, &p);
        let v = t.vault();
        import(v, &p, &[(c.f.story.0, decision)]);
        assert_eq!(count(v, "SELECT count(*) FROM tl_arc_members"), 1);
        assert_eq!(count(v, "SELECT count(*) FROM tl_timelines"), 1);
        assert_eq!(
            count(v, "SELECT count(*) FROM stories"),
            if decision == ImportDecision::Copy {
                2
            } else {
                1
            }
        );
        assert_eq!(
            v.read(DbFile::Workspace, |db| Ok(db.query_row(
                "SELECT count(*) FROM tl_scenes WHERE scene_id=?1",
                [c.scene.as_bytes()],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
            i64::from(decision == ImportDecision::KeepLocal)
        );
    }
}
// Ca 5. Giữ tên Chương là hồi quy, kiểm thêm con dở.
#[test]
fn a71_chapter() {
    let c = Case::new();
    let ch = c.f.chapter(None);
    let p = c.package();
    let t = Target::new();
    first(&t, &p);
    let v = t.vault();
    edit(v, "UPDATE chapters SET title='local'");
    let job = Uuid::new_v4();
    apply(v, &p, job, &[]).unwrap();
    let unresolved = receipt(v, job)["unresolved_items"].clone();
    assert_eq!(unresolved.as_array().unwrap().len(), 1, "{unresolved}");
    assert!(unresolved.to_string().contains(&ch.0.to_string()));
    assert_eq!(
        count(v, "SELECT count(*) FROM chapters WHERE title='local'"),
        1
    );
    assert_eq!(count(v, "SELECT count(*) FROM tl_timelines"), 1);
}
fn edit(v: &Vault, sql: &str) {
    v.write(DbFile::Workspace, |tx| {
        tx.execute_batch(sql)?;
        Ok(())
    })
    .unwrap();
}
// Ca 6. Hồi quy xanh trên mã cũ.
#[test]
fn a71_local_scene() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    edit(&v, "UPDATE tl_scenes SET title='local'");
    cancel(
        &v,
        &p,
        &readers(),
        1,
        &[(c.scene, ImportDecision::KeepLocal)],
    );
    assert!(
        preview(&v, &p)
            .matches
            .iter()
            .any(|m| m.id == c.scene && m.conflict.is_some())
    );
    assert_eq!(
        apply(&v, &p, Uuid::new_v4(), &[]).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(
        count(&v, "SELECT count(*) FROM tl_scenes WHERE title='local'"),
        1
    );
}
// Ca 4–6 đối chứng. Kho dựng từ gói có con thật, không có biên nhận nhập.
#[test]
fn a71_local_group() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    edit(&v, "UPDATE tl_timelines SET name='local'");
    let keep = [(c.f.story.0, ImportDecision::KeepLocal)];
    cancel(&v, &p, &readers(), 1, &keep);
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM op_item_results WHERE item_key LIKE 'm04_tl:%'"
        ),
        0
    );
    assert!(
        preview(&v, &p)
            .matches
            .iter()
            .any(|m| m.id == c.f.story.0 && m.conflict.is_some())
    );
    assert_eq!(
        apply(&v, &p, Uuid::new_v4(), &[]).unwrap_err().code,
        "conflict.state"
    );
    import(&v, &p, &keep);
    assert_eq!(
        count(&v, "SELECT count(*) FROM tl_timelines WHERE name='local'"),
        1
    );
}
// Ca kề 4–6. Chính lượt dở tạo Truyện, nhưng tác giả đã tạo Timeline trùng đích.
#[test]
fn a71_edit_after_stop() {
    let c = Case::new();
    let p = c.package();
    let t = Target::new();
    first(&t, &p);
    let v = t.vault();
    let id = c.write(|tx| {
        Ok(
            tx.query_row("SELECT timeline_id FROM tl_timelines", [], |r| {
                r.get::<_, [u8; 16]>(0)
            })?,
        )
    });
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO tl_timelines VALUES(?1,?2,'story','local')",
            params![c.f.context.to_bytes(), id],
        )?;
        Ok(())
    })
    .unwrap();
    assert!(
        preview(v, &p)
            .matches
            .iter()
            .any(|m| m.id == c.f.story.0 && m.conflict.is_some())
    );
    assert_eq!(
        apply(v, &p, Uuid::new_v4(), &[]).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(
        count(v, "SELECT count(*) FROM tl_timelines WHERE name='local'"),
        1
    );
}
// Ca 7. Hồi quy xanh trên mã cũ.
#[test]
fn a71_purged() {
    let c = Case::new();
    let p = c.package();
    let t = Target::new();
    let v = t.vault();
    import(v, &p, &[]);
    edit(
        v,
        "DELETE FROM tl_arc_members; DELETE FROM tl_scenes; UPDATE objects SET lifecycle='purged_stub' WHERE kind='tl_scene'",
    );
    if let Err(error) = apply(v, &p, Uuid::new_v4(), &[]) {
        assert_eq!(error.code, "conflict.state");
    }
    assert_eq!(state(v, c.scene).0, "purged_stub");
    assert_eq!(count(v, "SELECT count(*) FROM tl_scenes"), 0);
}
// Ca 9.
#[test]
fn a71_other_package() {
    let c = Case::new();
    c.f.chapter(None);
    let t = Target::new();
    first(&t, &c.package());
    c.write(|tx| {
        tx.execute_batch("UPDATE tl_scenes SET title='next'; UPDATE chapters SET title='next'")?;
        Ok(())
    });
    let v = t.vault();
    let job = Uuid::new_v4();
    apply(v, &c.package(), job, &[]).unwrap();
    assert_eq!(
        count(v, "SELECT count(*) FROM tl_scenes WHERE title='next'"),
        1
    );
    assert_eq!(
        receipt(v, job)["unresolved_items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
// Ca 10.
#[test]
fn a71_preview() {
    let c = Case::new();
    let op = shelve_arc(&c);
    let p = c.package();
    let t = Target::new();
    first(&t, &p);
    assert_eq!(state(t.vault(), c.arc), archived(op));
    let view = preview(t.vault(), &p);
    assert!(
        !view
            .matches
            .iter()
            .any(|m| [c.scene, c.arc].contains(&m.id))
    );
    assert!(
        view.matches
            .iter()
            .any(|m| m.id == c.f.story.0 && m.conflict.is_none())
    );
}

// Lô riêng sau Timeline, cùng cha Truyện. Dùng bảng thử để kiểm bền qua mở lại.
struct Extra(Uuid, Uuid);
impl PackageCodec for Extra {
    fn name(&self) -> &str {
        "wiki"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords> {
        Ok(ModuleRecords {
            records: vec![
                json!({"kind":"test_child","codec_version":1,"id":self.0,"story_id":self.1}),
            ],
            ..Default::default()
        })
    }
}
impl RestoreCodec for Extra {
    fn name(&self) -> &str {
        "wiki"
    }
    fn import_parent(&self, _: &Value) -> Option<(&'static str, &'static str)> {
        Some(("story_id", "story"))
    }
    fn validate(&self, _: &Value) -> Result<()> {
        Ok(())
    }
    fn load(&self, tx: &Transaction, rows: &[Value]) -> Result<()> {
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["story_id"], json!(self.1));
        tx.execute(
            "INSERT INTO test_children VALUES(?1,?2)",
            params![self.0.as_bytes(), self.1.as_bytes()],
        )?;
        Ok(())
    }
    fn import_child_present(&self, db: &Connection, _: &Value) -> Result<Option<bool>> {
        Ok(Some(db.query_row(
            "SELECT EXISTS(SELECT 1 FROM test_children WHERE id=?1)",
            [self.0.as_bytes()],
            |r| r.get(0),
        )?))
    }
    fn verify(&self, db: &Connection, _: &[Value]) -> Result<()> {
        if db.query_row(
            "SELECT EXISTS(SELECT 1 FROM test_children WHERE id=?1 AND story=?2)",
            params![self.0.as_bytes(), self.1.as_bytes()],
            |r| r.get::<_, bool>(0),
        )? {
            Ok(())
        } else {
            Err(AppError::new("io.unreadable"))
        }
    }
}
fn interrupted(twice: bool) {
    let c = Case::new();
    shelve_arc(&c);
    let extra = Extra(Uuid::new_v4(), c.f.story.0);
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&extra).unwrap();
    let p = capture_package(
        &c.f.vault,
        &CaptureRequest {
            destination: &c.dir.0,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(c.f.story.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &codecs,
        || false,
    )
    .unwrap()
    .directory;
    let mut r = readers();
    r.register(&extra).unwrap();
    let run = |stop: bool| {
        let mut t = Target::new();
        let v = t.vault();
        edit(
            v,
            "CREATE TABLE test_children(id BLOB PRIMARY KEY,story BLOB REFERENCES stories(story_id))",
        );
        if stop {
            if twice {
                cancel(v, &p, &r, 1, &[]);
                assert_eq!(count(v, "SELECT count(*) FROM tl_scenes"), 0);
            }
            cancel(v, &p, &r, 2, &[]);
            assert_eq!(count(v, "SELECT count(*) FROM tl_scenes"), 1);
            assert_eq!(count(v, "SELECT count(*) FROM test_children"), 0);
            assert_eq!(read_timeline(v, c.key).unwrap(), c.f.view(c.key));
        }
        let job = Uuid::new_v4();
        let staged = stage_import_package(v, &p, job, &r).unwrap();
        vault_import(v, staged, &r, &ImportRequest::default()).unwrap();
        t.reopen();
        let v = t.vault();
        assert_eq!(receipt(v, job)["unresolved_items"], json!([]));
        assert_eq!(read_timeline(v, c.key).unwrap(), c.f.view(c.key));
        let mut data = snapshot(v);
        data.insert(
            "extra",
            text_rows(v, "SELECT hex(id)||hex(story) FROM test_children"),
        );
        assert_eq!(data["extra"].len(), 1);
        data
    };
    let expected = run(false);
    assert_eq!(run(true), expected);
}
// Ca 3.
#[test]
fn a71_second_batch() {
    interrupted(false)
}
// Ca 8.
#[test]
fn a71_two_stops() {
    interrupted(true)
}
