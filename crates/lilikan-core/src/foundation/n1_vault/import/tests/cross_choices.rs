//! Nghiệm thu P-A89, Phần 1. Codec thử: bản ghi A «cần» một phần của bản ghi B.
use super::{
    resume::{capture, copy_rules::snapshot, items, reopen, story},
    *,
};
use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
use crate::foundation::n1_vault::{
    import::{ImportChoices, ImportLoadContext},
    object_registry::create_object,
    package::{IncomingSupport, ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
};
use rusqlite::{Connection, Transaction, params};
use std::{collections::BTreeSet, num::NonZeroUsize, time::Instant};

const A: Uuid = Uuid::from_u128(201);
const B: Uuid = Uuid::from_u128(202);
const NEW: Uuid = Uuid::from_u128(203);
const KIND: &str = "pub_target";
const TAKE: ImportDecision = ImportDecision::TakeIncoming;
const KEEP: ImportDecision = ImportDecision::KeepLocal;

struct Needs {
    name: &'static str,
    rows: Vec<Value>,
}

fn row(id: Uuid, story: Uuid, needs: &[(Uuid, &str)], parts: &[&str]) -> Value {
    let needs: Vec<_> = needs
        .iter()
        .map(|(on, part)| json!({"on":on,"part":part}))
        .collect();
    json!({"id":id,"kind":KIND,"codec_version":1,"owner_scope_id":story,"needs":needs,"parts":parts})
}

fn uuid_at(value: &Value) -> Uuid {
    serde_json::from_value(value.clone()).unwrap()
}

fn stored(db: &Connection, id: Uuid) -> Result<Option<Value>, AppError> {
    Ok(db
        .prepare("SELECT payload FROM test_needs WHERE id=?1")?
        .query_map([id.to_string()], |r| r.get::<_, String>(0))?
        .next()
        .transpose()?
        .map(|text| serde_json::from_str(&text).unwrap()))
}

fn missing(
    db: &Connection,
    record: &Value,
    from_package: impl Fn(Uuid) -> bool,
) -> Result<Option<Uuid>, AppError> {
    for need in record["needs"].as_array().unwrap() {
        let on = uuid_at(&need["on"]);
        if from_package(on) {
            continue;
        }
        let has =
            stored(db, on)?.is_some_and(|b| b["parts"].as_array().unwrap().contains(&need["part"]));
        if !has {
            return Ok(Some(on));
        }
    }
    Ok(None)
}

impl PackageCodec for Needs {
    fn name(&self) -> &str {
        self.name
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.rows.clone(),
            ..Default::default()
        })
    }
}

impl RestoreCodec for Needs {
    fn name(&self) -> &str {
        self.name
    }
    fn supports_incoming(
        &self,
        _: &Connection,
        _: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::Allowed)
    }
    fn check_choices(
        &self,
        db: &Connection,
        incoming: &[&Value],
        choices: &ImportChoices<'_>,
    ) -> Result<Option<Uuid>, AppError> {
        for record in incoming {
            if let Some(id) = missing(db, record, |id| choices.takes_package(KIND, id))? {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        &[("owner_scope_id", "scope"), ("needs[].on", KIND)]
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn matches_existing(&self, db: &Connection, r: &Value) -> Result<ImportComparison, AppError> {
        Ok(if stored(db, uuid_at(&r["id"]))?.as_ref() == Some(r) {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        for r in rows {
            let key = uuid_at(&r["id"]);
            if !tx
                .prepare("SELECT 1 FROM objects WHERE object_id=?1")?
                .exists([key.as_bytes()])?
            {
                create_object(tx, key, KIND, Some(uuid_at(&r["owner_scope_id"])), 1)?;
            }
            tx.execute(
                "INSERT OR REPLACE INTO test_needs VALUES(?1,?2)",
                params![key.to_string(), r.to_string()],
            )?;
        }
        // Codec thật cũng từ chối ở đây, sau khi các lô trước đã ghi.
        for r in rows {
            if let Some(id) = missing(tx, r, |_| false)? {
                return Err(AppError::new("conflict.state").with_detail(format!("late {id}")));
            }
        }
        Ok(())
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        rows: &[Value],
        _: &BTreeSet<Uuid>,
        _: &ImportLoadContext,
    ) -> Result<(), AppError> {
        self.load(tx, rows)
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

/// Gói có A cần «kim đan» của B, B có đủ, và một bản ghi mới ở codec chạy trước.
struct Case {
    story: Uuid,
    path: PathBuf,
    codecs: [Needs; 2],
    _source: Fixture,
}

impl Case {
    fn new() -> Self {
        Self::with(|story| {
            vec![
                row(A, story, &[(B, "kim đan")], &[]),
                row(B, story, &[], &["trúc cơ", "kim đan"]),
            ]
        })
    }

    fn with(rows: impl FnOnce(Uuid) -> Vec<Value>) -> Self {
        let source = Fixture::new();
        let story = story(&source);
        let codecs = [
            Needs {
                name: "test_a",
                rows: vec![row(NEW, story, &[], &[])],
            },
            Needs {
                name: "test_b",
                rows: rows(story),
            },
        ];
        let mut writers = CodecRegistry::default();
        for codec in &codecs {
            writers.register(codec).unwrap();
        }
        let path = capture(&source, story, &writers);
        Self {
            story,
            path,
            codecs,
            _source: source,
        }
    }

    fn readers(&self) -> RestoreCodecRegistry<'_> {
        let mut readers = RestoreCodecRegistry::default();
        for codec in &self.codecs {
            readers.register(codec).unwrap();
        }
        readers
    }

    /// Máy có A khác gói, và B với các phần nêu ở `parts`.
    fn target(&self, parts: &[&str]) -> Fixture {
        let t = Fixture::new();
        t.initialize_vault_id();
        t.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch("CREATE TABLE test_needs(id TEXT PRIMARY KEY, payload TEXT)")?;
                Ok(())
            })
            .unwrap();
        self.put(&t, row(A, self.story, &[], &["bản máy"]));
        self.put(&t, row(B, self.story, &[], parts));
        t
    }

    fn put(&self, t: &Fixture, record: Value) {
        t.vault()
            .write(DbFile::Workspace, |tx| {
                let id = uuid_at(&record["id"]);
                if !tx
                    .prepare("SELECT 1 FROM objects WHERE object_id=?1")?
                    .exists([id.as_bytes()])?
                {
                    create_object(tx, id, KIND, None, 1)?;
                }
                tx.execute(
                    "INSERT OR REPLACE INTO test_needs VALUES(?1,?2)",
                    params![id.to_string(), record.to_string()],
                )?;
                Ok(())
            })
            .unwrap();
    }

    fn run(
        &self,
        t: &Fixture,
        job: Uuid,
        choices: &[(Uuid, ImportDecision)],
    ) -> Result<ImportResult, AppError> {
        let readers = self.readers();
        let staged = stage_import_package(t.vault(), &self.path, job, &readers)?;
        let request = ImportRequest {
            decisions: choices.iter().copied().collect(),
            ..Default::default()
        };
        vault_import(t.vault(), staged, &readers, &request)
    }
}

fn payload(t: &Fixture, id: Uuid) -> Option<Value> {
    t.vault()
        .read(DbFile::Workspace, |db| stored(db, id))
        .unwrap()
}

fn assert_blocked_by(error: &AppError, id: Uuid) {
    assert_eq!(error.code, "conflict.state", "{error:?}");
    assert_eq!(error.detail, Some(id.to_string()));
}

// Nghiệm thu P-A89: ca 1. Trên mã cũ, Truyện và bản ghi của codec chạy trước đã vào kho.
#[test]
fn refuses_before_writing_when_the_kept_side_lacks_a_part() {
    let c = Case::new();
    let t = c.target(&["trúc cơ"]);
    let before = snapshot(&t);
    let job = Uuid::new_v4();
    let error = c.run(&t, job, &[(A, TAKE), (B, KEEP)]).unwrap_err();
    assert_eq!(snapshot(&t), before);
    assert!(items(&t, job).is_empty());
    assert_blocked_by(&error, B);
}

// Nghiệm thu P-A89: ca 2, 3. Hồi quy, xanh trên mã cũ.
#[test]
fn accepts_choices_that_fit_together() {
    let c = Case::new();
    let full = ["kim đan", "bản máy"];
    for (parts, a, b) in [
        (&full[..], TAKE, KEEP),
        (&["trúc cơ"][..], TAKE, TAKE),
        (&["trúc cơ"][..], KEEP, KEEP),
    ] {
        let t = c.target(parts);
        c.run(&t, Uuid::new_v4(), &[(A, a), (B, b)]).unwrap();
        for (id, choice, package) in [(A, a, 0), (B, b, 1)] {
            let from_package = payload(&t, id).as_ref() == Some(&c.codecs[1].rows[package]);
            assert_eq!(from_package, choice == TAKE, "{id}");
        }
        assert!(payload(&t, NEW).is_some());
    }
}

// Nghiệm thu P-A89: ca 4. Hồi quy, xanh trên mã cũ. Máy thiếu phần cần tới nhưng B cũng đi theo.
#[test]
fn copying_the_story_takes_both_sides() {
    let c = Case::new();
    let t = c.target(&["trúc cơ"]);
    c.run(&t, Uuid::new_v4(), &[(c.story, ImportDecision::Copy)])
        .unwrap();
    assert_eq!(payload(&t, B).unwrap()["parts"], json!(["trúc cơ"]));
}

// Nghiệm thu P-A89: ca 5. Trên mã cũ, lô của codec chạy trước vẫn được ghi thêm rồi mới từ chối.
#[test]
fn checks_again_when_the_vault_changed_while_stopped() {
    let c = Case::new();
    let mut t = c.target(&["kim đan"]);
    let job = Uuid::new_v4();
    let choices = [(A, TAKE), (B, KEEP)];
    let point = "import.after_batch_commit";
    let (result, _) = with_breakpoints(&[(point, NonZeroUsize::new(1).unwrap())], || {
        c.run(&t, job, &choices)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    reopen(&mut t);
    c.put(&t, row(B, c.story, &[], &[]));
    let durable = items(&t, job);
    assert!(!durable.is_empty());
    let before = snapshot(&t);
    let error = c.run(&t, job, &choices).unwrap_err();
    assert_eq!(items(&t, job), durable);
    assert_eq!(snapshot(&t), before);
    assert_blocked_by(&error, B);
    // Tác giả sửa xong thì chính lượt đó đi tiếp được.
    c.put(&t, row(B, c.story, &[], &["kim đan"]));
    c.run(&t, job, &choices).unwrap();
    assert_eq!(payload(&t, A).as_ref(), Some(&c.codecs[1].rows[0]));
}

// Nghiệm thu P-A89: ca 6. `cargo test --release -p lilikan-core -- --ignored measures_the_choice --nocapture`
#[test]
#[ignore = "số đo"]
#[allow(clippy::print_stdout, reason = "ca đo in số ra màn hình")]
fn measures_the_choice_check() {
    let ids: Vec<_> = (0..5_000u128)
        .map(|n| Uuid::from_u128(10_000 + n))
        .collect();
    let c = Case::with(|story| {
        ids.iter()
            .enumerate()
            .map(|(n, &id)| row(id, story, &[(ids[(n + 1) % ids.len()], "x")], &["x"]))
            .collect()
    });
    let t = c.target(&[]);
    for &id in &ids {
        c.put(&t, row(id, c.story, &[], &["x", "máy"]));
    }
    let choices: Vec<_> = ids.iter().map(|&id| (id, TAKE)).collect();
    let start = Instant::now();
    c.run(&t, Uuid::new_v4(), &choices).unwrap();
    println!("5000 items: {:?}", start.elapsed());
}
