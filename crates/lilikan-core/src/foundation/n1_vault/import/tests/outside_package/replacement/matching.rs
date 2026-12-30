//! Nghiệm thu P-A55 trên lô thật, với hậu kiểm chỉ xét sự có mặt.
use super::*;
use crate::common::id::StoryId;
use std::sync::{Arc, atomic::AtomicUsize};

#[derive(Default)]
struct Reader {
    fail_on: Option<&'static str>,
    compared: Mutex<Vec<Value>>,
    loaded: Mutex<Vec<(Uuid, Option<Uuid>)>>,
    verified: AtomicUsize,
}

fn busy() -> AppError {
    AppError::new("db.busy").with_detail("injected during comparison")
}

impl RestoreCodec for Reader {
    fn supports_incoming(
        &self,
        _: &Connection,
        _: &Value,
        _: &[Value],
    ) -> Result<crate::foundation::n1_vault::package::IncomingSupport, AppError> {
        Ok(crate::foundation::n1_vault::package::IncomingSupport::Allowed)
    }
    fn name(&self) -> &str {
        "wiki"
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        (row["kind"] == "test_child").then_some(("profile_id", KIND))
    }
    fn matches_existing(&self, db: &Connection, row: &Value) -> Result<ImportComparison, AppError> {
        self.compared.lock().unwrap().push(row.clone());
        if self.fail_on.is_some_and(|kind| row["kind"] == kind) {
            return Err(busy());
        }
        let id = record_id(row);
        let same = if row["kind"] == "test_child" {
            let parent: Uuid = serde_json::from_value(row["profile_id"].clone()).unwrap();
            db.query_row(
                "SELECT title=?1 AND parent=?2 FROM test_children WHERE id=?3",
                params![row["title"].as_str(), parent.as_bytes(), id.as_bytes()],
                |r| r.get::<_, bool>(0),
            )
            .optional()?
            .unwrap_or(false)
        } else {
            db.query_row(
                "SELECT title=?1 AND flag=?2 FROM wiki_profiles WHERE profile_id=?3",
                params![row["title"].as_str(), row["flag"].as_bool(), id.as_bytes()],
                |r| r.get::<_, bool>(0),
            )
            .optional()?
            .unwrap_or(false)
        };
        Ok(if same {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        Fake::default().load(tx, rows)
    }
    fn load_import(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        self.load_import_with_replacements(tx, rows, &Default::default(), ctx)
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replace: &std::collections::BTreeSet<Uuid>,
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        for row in rows {
            let id = record_id(row);
            self.loaded
                .lock()
                .unwrap()
                .push((id, ctx.copy_source_id(id)));
            if row["kind"] == "test_child" {
                let parent: Uuid = serde_json::from_value(row["profile_id"].clone()).unwrap();
                tx.execute(
                    "INSERT INTO test_children VALUES (?1,?2,?3)",
                    params![id.as_bytes(), parent.as_bytes(), row["title"].as_str()],
                )?;
            } else if replace.contains(&id) {
                tx.execute(
                    "UPDATE wiki_profiles SET title=?1,flag=?2 WHERE profile_id=?3",
                    params![row["title"].as_str(), row["flag"].as_bool(), id.as_bytes()],
                )?;
            } else {
                self.load(tx, std::slice::from_ref(row))?;
            }
        }
        Ok(())
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        self.verified.fetch_add(1, Ordering::SeqCst);
        for row in rows {
            let sql = if row["kind"] == "test_child" {
                "SELECT 1 FROM test_children WHERE id=?1"
            } else {
                "SELECT 1 FROM wiki_profiles WHERE profile_id=?1"
            };
            if db
                .query_row(sql, [record_id(row).as_bytes()], |_| Ok(()))
                .optional()?
                .is_none()
            {
                return Err(AppError::new("io.unreadable"));
            }
        }
        Ok(())
    }
}

fn prepare(existing: bool, child: bool) -> (Case, Uuid) {
    let mut c = Case::new(existing, usize::from(child));
    let s = &c.source;
    let chapter = lib_chapter_create(
        s.source.vault(),
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(s.b),
            context_id: None,
            volume_id: None,
        },
        25,
    )
    .unwrap()
    .chapter_id
    .0;
    let mut parent = profile(Z, s.b);
    parent["flag"] = json!(false);
    let mut rows = vec![parent];
    if child {
        rows.push(json!({
            "kind":"test_child", "codec_version":1, "id":c.ids[0],
            "profile_id":Z, "title":"Incoming"
        }));
    }
    c.target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "ALTER TABLE wiki_profiles ADD COLUMN flag INTEGER DEFAULT 0;
            ALTER TABLE test_children ADD COLUMN title TEXT;",
            )?;
            if child {
                tx.execute_batch("UPDATE wiki_profiles SET title='Profile'")?;
                tx.execute(
                    "INSERT INTO test_children VALUES (?1,?2,'Old')",
                    params![c.ids[0].as_bytes(), Z.as_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
    c.path = s.with_ledger(s.capture(PackageScope::Story(s.b), rows));
    (c, chapter)
}

fn compare_paths(child: bool, flag: bool, fail_read: bool) {
    let (c, chapter) = prepare(true, child);
    let vault = c.target.vault();
    if flag {
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch("UPDATE wiki_profiles SET title='Profile',flag=1")?;
                Ok(())
            })
            .unwrap();
    }
    let counts = || {
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT (SELECT count(*) FROM objects), (SELECT count(*) FROM chapters),
                    (SELECT count(*) FROM wiki_profiles), (SELECT count(*) FROM test_children)",
                    [],
                    |r| Ok([r.get::<_, i64>(0)?, r.get(1)?, r.get(2)?, r.get(3)?]),
                )?)
            })
            .unwrap()
    };
    let before = (c.state(), counts());
    let failing = if child { "test_child" } else { KIND };
    let reader = Reader {
        fail_on: fail_read.then_some(failing),
        ..Default::default()
    };
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&reader).unwrap();
    let mut writers = CodecRegistry::default();
    writers.register(&c.codec.base).unwrap();
    let preview = vault_import_preview(vault, &c.path, &writers, &readers);
    let seen = std::mem::take(&mut *reader.compared.lock().unwrap());
    let applied = c.run(&reader, None);
    let untouched = vault
        .read(DbFile::Workspace, |db| Ok(ledger(db, chapter)?.is_none()))
        .unwrap();
    assert!(untouched, "core batch ran before conflict: {applied:?}");
    assert_eq!((c.state(), counts()), before);
    assert!(!seen.is_empty());
    assert_eq!(seen, *reader.compared.lock().unwrap());
    if fail_read {
        assert_eq!(preview.unwrap_err(), busy());
        assert_eq!(applied.unwrap_err(), busy());
        // Chỉ con của cha đã khớp mới được so, nên lỗi phải đến từ đúng loại này.
        assert_eq!(seen.last().unwrap()["kind"], failing);
        return;
    }
    let preview = preview.unwrap();
    // Nghiệm thu P-A64 ca 5, 6: thân hoặc con lệch đều hỏi đúng cha.
    assert_eq!(preview.items.iter().filter(|i| i.id == Z).count(), 1);
    assert_eq!(preview.child_groups.len(), usize::from(child));
    let item = preview
        .matches
        .iter()
        .find(|m| m.id == Z && m.kind == KIND)
        .unwrap();
    assert!(!item.can_reuse);
    let error = item.conflict.as_ref().unwrap();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(&applied.unwrap_err(), error);
    if child {
        assert_eq!(
            error.fields.as_ref().unwrap()[0].reason_key,
            "child_records"
        );
    }
}

// Nghiệm thu P-A55 ca 1.
#[test]
fn standalone_name() {
    compare_paths(false, false, false)
}
// Nghiệm thu P-A55 ca 2.
#[test]
fn child_name() {
    compare_paths(true, false, false)
}
// Nghiệm thu P-A55 ca 5.
#[test]
fn flag_without_children() {
    compare_paths(false, true, false)
}
// Nghiệm thu P-A55 ca 7.
#[test]
fn read_error() {
    compare_paths(false, false, true)
}

// Nghiệm thu P-C33 dòng 3 (P-A55 ca 7): cha khớp, chỉ con không đọc được. Nuốt lỗi ở đây
// sẽ biến khóa tạm thời thành xung đột mà tác giả phải chọn.
#[test]
fn child_read_error() {
    compare_paths(true, false, true)
}

// Nghiệm thu P-A55 ca 4 và 10, hai kho độc lập.
#[test]
fn choices() {
    for (choice, title, result) in [
        (ImportDecision::TakeIncoming, "Profile", "take_incoming"),
        (ImportDecision::KeepLocal, "Local", "keep_local"),
    ] {
        let (c, _) = prepare(true, false);
        let reader = Reader::default();
        c.run(&reader, Some(choice)).unwrap();
        assert_eq!(c.state().0.as_deref(), Some(title));
        c.parent(result);
        if choice == ImportDecision::TakeIncoming {
            assert_eq!(*reader.loaded.lock().unwrap(), [(Z, None)]);
            assert_eq!(reader.verified.load(Ordering::SeqCst), 1);
        } else {
            assert!(reader.loaded.lock().unwrap().is_empty());
        }
    }
}

// Nghiệm thu P-A55 ca 3, 10, hồi quy, xanh trên mã cũ.
#[test]
fn unchanged() {
    let (mut c, _) = prepare(false, false);
    let reader = Reader::default();
    c.run(&reader, None).unwrap();
    let state = c.state();
    for _ in 0..2 {
        c.job = Uuid::new_v4();
        c.run(&reader, None).unwrap();
        c.parent("reuse");
        assert_eq!(state, c.state());
    }
    assert_eq!(*reader.loaded.lock().unwrap(), [(Z, None)]);
}

// Nghiệm thu P-A55 ca 6 và 10, hồi quy, xanh trên mã cũ.
#[test]
fn legacy_and_restore() {
    let c = Case::new(true, 0);
    let row = profile(Z, c.source.b);
    c.target
        .vault()
        .read(DbFile::Workspace, |db| {
            assert_eq!(
                c.codec.matches_existing(db, &row)?,
                ImportComparison::LegacyDifference
            );
            let mut local = row.clone();
            local["title"] = json!("Local");
            assert_eq!(
                c.codec.matches_existing(db, &local)?,
                ImportComparison::Same
            );
            Ok(())
        })
        .unwrap();
    let restored = restore(&c.target, &c.path, &c.codec.base).unwrap();
    assert!(z(&restored).is_some());
    assert_eq!(ImportLoadContext::default().copy_source_id(Z), None);
}

fn copies(stop: Option<usize>) {
    let (mut c, chapter) = prepare(true, true);
    let reader = Reader::default();
    let choice = Some(ImportDecision::Copy);
    let mut prior = Vec::new();
    if let Some(batch) = stop {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let mut registry = RestoreCodecRegistry::default();
        registry.register(&reader).unwrap();
        let vault = c.target.vault();
        let staged = stage_import_package(vault, &c.path, c.job, &registry).unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch("CREATE TEMP TABLE cancel_test(value INTEGER)")?;
                let commits = AtomicUsize::new(0);
                tx.commit_hook(Some(move || {
                    // Ba giao dịch đầu cài hook, xếp việc và mở lượt chạy.
                    if commits.fetch_add(1, Ordering::SeqCst) == 3 + batch {
                        flag.store(true, Ordering::SeqCst);
                    }
                    false
                }))?;
                Ok(())
            })
            .unwrap();
        let request = ImportRequest {
            decisions: [(Z, ImportDecision::Copy)].into(),
            allow_partial: false,
        };
        let error =
            vault_import_with_cancel(vault, staged, &registry, &request, &cancel).unwrap_err();
        assert_eq!(error.code, "op.cancelled", "{error:?}");
        reopen(&mut c.target);
        prior = items(&c.target, c.job);
        assert!(prior.iter().any(|r| r.2 == Some(*chapter.as_bytes())));
        assert_eq!(c.results().len(), batch * 2);
        assert_eq!(reader.loaded.lock().unwrap().len(), batch * 2);
    }
    c.run(&reader, choice).unwrap();
    let receipt = items(&c.target, c.job);
    for item in prior {
        assert!(receipt.contains(&item));
    }
    let results = c.results();
    assert_eq!(results.len(), 2);
    let copied = |source: Uuid| {
        let item = results
            .iter()
            .find(|r| r.0.ends_with(&source.to_string()))
            .unwrap();
        assert_eq!(item.1, "copy");
        let id = Uuid::from_bytes(item.2.unwrap());
        assert_ne!(id, source);
        id
    };
    let parent = copied(Z);
    let child = copied(c.ids[0]);
    assert_eq!(c.state(), (Some("Profile".into()), c.ids.clone()));
    c.target
        .vault()
        .read(DbFile::Workspace, |db| {
            let counts: (i64, i64, i64) = db.query_row(
                "SELECT (SELECT count(*) FROM wiki_profiles),(SELECT count(*) FROM test_children),
            (SELECT count(*) FROM test_children WHERE id=?1 AND parent=?2 AND title='Incoming')",
                params![child.as_bytes(), parent.as_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            assert_eq!(counts, (2, 2, 1));
            Ok(())
        })
        .unwrap();
    let loaded = reader.loaded.lock().unwrap();
    assert_eq!(loaded.len(), 2);
    assert!(loaded.contains(&(child, None)));
    assert!(loaded.contains(&(parent, Some(Z))), "{loaded:?}");
}

// Nghiệm thu P-A55 ca 8.
#[test]
fn copy_lookup() {
    copies(None)
}
// Nghiệm thu P-A55 ca 9.
#[test]
fn resume_before_codec() {
    copies(Some(0))
}
// Nghiệm thu P-A55 ca 9.
#[test]
fn resume_after_codec() {
    copies(Some(1))
}
