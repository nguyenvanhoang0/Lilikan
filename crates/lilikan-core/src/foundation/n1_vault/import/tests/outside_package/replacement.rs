//! Nghiệm thu P-A48 với cha có sổ đối tượng và con không có dòng sổ riêng.
use super::super::resume::{items, reopen};
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
struct Codec {
    base: Fake,
    fail: bool,
    wrote: AtomicBool,
    groups: Mutex<Vec<bool>>,
    cancel: AtomicBool,
    interrupt: AtomicBool,
}

impl RestoreCodec for Codec {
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
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        (row["kind"] == "test_child").then_some(("profile_id", KIND))
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        self.base.load(tx, rows)
    }
    fn load_import(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        assert!(!context.takes_incoming(Z));
        self.write_batch(tx, rows, false, context)
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replacements: &std::collections::BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        assert_eq!(replacements, &std::collections::BTreeSet::from([Z]));
        self.write_batch(tx, rows, true, context)
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        for row in rows {
            if row["kind"] == "test_child" {
                if !children(db)?.contains(&record_id(row)) {
                    return Err(AppError::new("io.unreadable"));
                }
            } else {
                self.base.verify(db, std::slice::from_ref(row))?;
            }
        }
        if self.interrupt.swap(false, Ordering::SeqCst) {
            self.cancel.store(true, Ordering::SeqCst);
        }
        Ok(())
    }
}
impl Codec {
    fn write_batch(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        replace: bool,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        assert_eq!(replace, title(tx)?.is_some());
        self.groups.lock().unwrap().push(context.takes_incoming(Z));
        for row in rows {
            if row["kind"] == "test_child" {
                tx.execute(
                    "INSERT INTO test_children VALUES (?1,?2)",
                    params![record_id(row).as_bytes(), Z.as_bytes()],
                )?;
            } else if replace {
                assert_eq!(record_id(row), Z);
                tx.execute(
                    "UPDATE wiki_profiles SET title=?1 WHERE profile_id=?2",
                    params![row["title"].as_str(), record_id(row).as_bytes()],
                )?;
                assert_eq!(title(tx)?.as_deref(), Some("Profile"));
                self.wrote.store(true, Ordering::SeqCst);
            } else {
                self.load(tx, std::slice::from_ref(row))?;
            }
        }
        if self.fail {
            // Hai con mới và con cũ cùng nhìn thấy trước khi giao dịch quay lui.
            assert_eq!(children(tx)?.len(), 3);
            return Err(AppError::new("io.unreadable").with_detail("injected after replacement"));
        }
        Ok(())
    }
}

fn title(db: &Connection) -> rusqlite::Result<Option<String>> {
    db.query_row(
        "SELECT title FROM wiki_profiles WHERE profile_id=?1",
        [Z.as_bytes()],
        |r| r.get(0),
    )
    .optional()
}
fn children(db: &Connection) -> rusqlite::Result<Vec<Uuid>> {
    db.prepare("SELECT id FROM test_children WHERE parent=?1 ORDER BY id")?
        .query_map([Z.as_bytes()], |r| {
            r.get::<_, [u8; 16]>(0).map(Uuid::from_bytes)
        })?
        .collect()
}
struct Case {
    source: Packages,
    target: Fixture,
    path: PathBuf,
    job: Uuid,
    ids: Vec<Uuid>,
    codec: Codec,
}
impl Case {
    fn new(existing: bool, count: usize) -> Self {
        let source = Packages::new(OWNER);
        let target = target();
        if existing {
            import(target.vault(), &source.b_with_ledger(), &Fake::default()).unwrap();
        }
        target.vault().write(DbFile::Workspace,|tx|{
            tx.execute_batch("CREATE TABLE test_children(id BLOB PRIMARY KEY, parent BLOB REFERENCES wiki_profiles(profile_id));
            UPDATE wiki_profiles SET title='Local'")?;
            Ok(())
        }).unwrap();
        let mut ids = (0..count).map(|_| Uuid::new_v4()).collect::<Vec<_>>();
        ids.sort();
        let mut rows = vec![profile(Z, source.b)];
        rows.extend(
            ids.iter()
                .map(|id| json!({"kind":"test_child","codec_version":1,"id":id,"profile_id":Z})),
        );
        let path = source.with_ledger(source.capture(PackageScope::Story(source.b), rows));
        Self {
            source,
            target,
            path,
            job: Uuid::new_v4(),
            ids,
            codec: Codec::default(),
        }
    }
    fn run(
        &self,
        codec: &dyn RestoreCodec,
        choice: Option<ImportDecision>,
    ) -> Result<ImportResult, AppError> {
        let mut readers = RestoreCodecRegistry::default();
        readers.register(codec).unwrap();
        let vault = self.target.vault();
        let staged = stage_import_package(vault, &self.path, self.job, &readers)?;
        let request = ImportRequest {
            decisions: choice.into_iter().map(|c| (Z, c)).collect(),
            ..Default::default()
        };
        vault_import_with_cancel(vault, staged, &readers, &request, &self.codec.cancel)
    }
    fn take(&self) -> Result<ImportResult, AppError> {
        self.run(&self.codec, Some(ImportDecision::TakeIncoming))
    }
    fn state(&self) -> (Option<String>, Vec<Uuid>) {
        self.target
            .vault()
            .read(DbFile::Workspace, |db| Ok((title(db)?, children(db)?)))
            .unwrap()
    }
    fn results(&self) -> Vec<(String, String, Option<[u8; 16]>)> {
        items(&self.target, self.job)
            .into_iter()
            .filter(|i| i.0.starts_with("wiki:"))
            .collect()
    }
    fn parent(&self, result: &str) {
        assert!(self.results().contains(&(
            format!("wiki:{Z}"),
            result.into(),
            Some(*Z.as_bytes())
        )));
    }
}

// Nghiệm thu P-A48 ca 1.
#[test]
fn replaces_in_place() {
    let c = Case::new(true, 0);
    let result = c.take();
    assert_eq!(c.state().0.as_deref(), Some("Profile"), "{result:?}");
    assert!(
        result.unwrap().status.receipt.unwrap()["unresolved_items"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    c.parent("take_incoming");
}

// Nghiệm thu P-A48 ca 2.
#[test]
fn replaces_group_and_resumes_after_commit() {
    let mut c = Case::new(true, 2);
    c.codec.interrupt.store(true, Ordering::SeqCst);
    let result = c.take();
    assert_eq!(*c.codec.groups.lock().unwrap(), [true], "{result:?}");
    assert_eq!(result.unwrap_err().code, "op.cancelled");
    assert_eq!(c.state(), (Some("Profile".into()), c.ids.clone()));
    let before = items(&c.target, c.job);
    assert_eq!(c.results().len(), 3);
    reopen(&mut c.target);
    c.codec.cancel.store(false, Ordering::SeqCst);
    let report = c.take().unwrap().status.receipt.unwrap();
    assert_eq!(items(&c.target, c.job), before);
    assert_eq!(c.state().1, c.ids);
    assert_eq!(*c.codec.groups.lock().unwrap(), [true]);
    let group = &report["parent_results"][0];
    assert_eq!(group["id"], json!(Z));
    let rows = group["children"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for id in c.ids {
        assert!(rows.iter().any(|r| r["id"] == json!(id)
            && r["target_id"] == json!(id)
            && r["result"] == "take_incoming"));
    }
}

// Nghiệm thu P-A48 ca 3, hồi quy, xanh trên mã cũ.
#[test]
fn keeps_local() {
    let c = Case::new(true, 2);
    c.run(&c.codec, Some(ImportDecision::KeepLocal)).unwrap();
    c.parent("keep_local");
    assert_eq!(c.state(), (Some("Local".into()), vec![]));
}
// Nghiệm thu P-A48 ca 4, hồi quy, xanh trên mã cũ.
#[test]
fn requires_choice() {
    let c = Case::new(true, 0);
    assert_eq!(
        c.run(&c.codec, None).unwrap().status.receipt.unwrap()["unresolved_items"][0]["outcome"]["code"],
        "conflict.state"
    );
    assert_eq!(c.state().0.as_deref(), Some("Local"));
}
// Nghiệm thu P-A48 ca 5.
#[test]
fn rolls_back_after_write() {
    let mut c = Case::new(true, 2);
    c.codec.fail = true;
    c.target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO test_children VALUES (?1,?2)",
                params![Uuid::new_v4().as_bytes(), Z.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let before = c.state();
    let result = c.take();
    assert!(c.codec.wrote.load(Ordering::SeqCst), "{result:?}");
    let error = result.unwrap_err();
    assert_eq!(error.detail.as_deref(), Some("injected after replacement"));
    assert_eq!(c.state(), before);
    assert!(c.results().is_empty());
}
// Nghiệm thu P-A48 ca 6, hồi quy, xanh trên mã cũ.
#[test]
fn reuses_same() {
    let c = Case::new(true, 0);
    c.target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE wiki_profiles SET title='Profile'", [])?;
            Ok(())
        })
        .unwrap();
    c.take().unwrap();
    c.parent("reuse");
    assert!(c.codec.groups.lock().unwrap().is_empty());
}

#[test]
fn adds_for_absent_parent() {
    let c = Case::new(false, 2);
    c.take().unwrap();
    assert_eq!(*c.codec.groups.lock().unwrap(), [false]);
    assert_eq!(c.state().1, c.ids);
}

#[test]
fn legacy_codec_rejects_entire_mixed_batch() {
    let mut c = Case::new(true, 0);
    let source = &c.source;
    let new = Uuid::new_v4();
    seed(
        source.source.vault(),
        new,
        KIND,
        OWNER,
        Some(source.b),
        "active",
        "present",
    );
    c.path = source.with_ledger(source.capture(
        PackageScope::Story(source.b),
        vec![profile(new, source.b), profile(Z, source.b)],
    ));
    let codec = Fake::default();
    let result = c.run(&codec, Some(ImportDecision::TakeIncoming));
    assert!(codec.loaded.lock().unwrap().is_empty());
    assert_eq!(result.unwrap_err().code, "conflict.state");
    assert_eq!(c.state().0.as_deref(), Some("Local"));
    assert!(c.results().is_empty());
    assert!(
        c.target
            .vault()
            .read(DbFile::Workspace, |db| Ok(ledger(db, new)?.is_none()))
            .unwrap()
    );
}

mod matching;
