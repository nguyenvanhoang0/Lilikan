//! Nghiệm thu P-A42 qua bộ đọc gói và hàng ghi thật.
use super::*;
use lilikan_core::foundation::n1_vault::import::ImportConflict;
use std::sync::Mutex;

#[derive(Default)]
struct Family {
    loads: Mutex<Vec<Vec<Value>>>,
    verifies: Mutex<Vec<Vec<Value>>>,
    fail_after_parent: bool,
}

impl RestoreCodec for Family {
    fn name(&self) -> &str {
        "wiki"
    }
    fn validate(&self, r: &Value) -> Result<(), AppError> {
        WikiProfileRecord::from_package_record(r).map(|_| ())
    }
    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        self.loads.lock().unwrap().push(records.to_vec());
        let mut ordered = records.to_vec();
        ordered.sort_by_key(|r| r["title"] == "child");
        for r in ordered {
            let child = r["title"] == "child";
            // SQLite hoãn kiểm FK đến commit nên kiểm cha ngay khi nạp con.
            if child
                && !tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM family WHERE name='parent')",
                    [],
                    |row| row.get::<_, bool>(0),
                )?
            {
                return Err(AppError::new("io.unreadable").with_detail("missing parent"));
            }
            load_wiki_profile(tx, &WikiProfileRecord::from_package_record(&r)?)?;
            tx.execute(
                "INSERT INTO family VALUES (?1,?2)",
                params![r["title"].as_str(), child.then_some("parent")],
            )?;
            if self.fail_after_parent && !child {
                return Err(AppError::new("io.unreadable").with_detail("after parent insert"));
            }
        }
        Ok(())
    }
    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        self.verifies.lock().unwrap().push(records.to_vec());
        Wiki(vec![]).verify(db, records)
    }
}

fn family(keep: bool, fail: bool) {
    let source = Fixture::new();
    let story = source.story();
    let target = Fixture::new();
    let mut ids = [Uuid::new_v4(), Uuid::new_v4()];
    ids.sort();
    if fail {
        ids.reverse();
    }
    let [child, parent] = ids;
    let wiki = Wiki(vec![
        profile(story.0, child, "child"),
        profile(story.0, parent, "parent"),
    ]);
    let mut writers = CodecRegistry::default();
    writers.register(&wiki).unwrap();
    let path = source.package(story, &writers);
    if keep {
        let base = source.package(story, &CodecRegistry::default());
        target
            .import_with_owner(&base, &RestoreCodecRegistry::default(), &[], false)
            .unwrap();
    }
    target
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TABLE family(name TEXT PRIMARY KEY,parent TEXT REFERENCES family(name))",
            )?;
            if keep {
                load_wiki_profile(
                    tx,
                    &WikiProfileRecord::from_package_record(&profile(story.0, child, "local"))?,
                )?;
            }
            Ok(())
        })
        .unwrap();
    let family = Family {
        fail_after_parent: fail,
        ..Default::default()
    };
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&family).unwrap();
    let decisions = if keep {
        vec![(child, "keep_local")]
    } else {
        vec![]
    };
    let result = target.import_with_owner(&path, &readers, &decisions, false);
    let loads = family.loads.lock().unwrap().clone();
    assert_eq!(
        loads[0][0]["title"],
        if keep || fail { "parent" } else { "child" }
    );
    if fail {
        assert_eq!(
            result.unwrap_err().detail.as_deref(),
            Some("after parent insert")
        );
        assert_eq!(target.number("SELECT count(*) FROM family"), 0);
        assert_eq!(target.number("SELECT count(*) FROM wiki_profiles"), 0);
        assert_eq!(
            target.number("SELECT count(*) FROM op_item_results WHERE item_key LIKE 'wiki:%'"),
            0
        );
        assert_eq!(target.number("SELECT count(*) FROM import_receipts"), 0);
        assert_eq!(target.number("SELECT count(*) FROM stories"), 1);
        return;
    }
    result.unwrap();
    let expected = wiki.0[usize::from(keep)..].to_vec();
    assert_eq!(loads, vec![expected.clone()]);
    assert_eq!(family.verifies.lock().unwrap().last(), Some(&expected));
    assert_eq!(family.verifies.lock().unwrap().len(), 1 + usize::from(keep));
    for (id, outcome) in [
        (child, if keep { "keep_local" } else { "take_incoming" }),
        (parent, "take_incoming"),
    ] {
        assert_eq!(
            target.read(|db| db.query_row(
                "SELECT result FROM op_item_results WHERE item_key=?1",
                [format!("wiki:{id}")],
                |r| r.get::<_, String>(0)
            )),
            outcome
        );
    }
    if keep {
        assert_eq!(
            target.number("SELECT count(*) FROM wiki_profiles WHERE title='local'"),
            1
        );
    }
    family.verifies.lock().unwrap().clear();
    target
        .import_with_owner(&path, &readers, &decisions, false)
        .unwrap();
    assert_eq!(family.loads.lock().unwrap().len(), 1);
    assert_eq!(
        *family.verifies.lock().unwrap(),
        wiki.0.iter().map(|r| vec![r.clone()]).collect::<Vec<_>>()
    );
}

// Nghiệm thu P-A42 ca 1 và nhóm bỏ qua hết.
#[test]
fn child_first() {
    family(false, false)
}
// Nghiệm thu P-A42 ca 2, hồi quy, xanh trên mã cũ.
#[test]
fn keep_child() {
    family(true, false)
}
// Nghiệm thu P-A42 ca 3, hồi quy, xanh trên mã cũ.
#[test]
fn rollback_group() {
    family(false, true)
}

struct Fields(Mutex<Vec<Vec<Value>>>);
impl RestoreCodec for Fields {
    fn check_conflicts(
        &self,
        db: &Connection,
        records: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        self.0.lock().unwrap().push(records.to_vec());
        let mut conflicts = Vec::new();
        for field in records[0]["fields"].as_array().unwrap() {
            let code = field["code"].as_str().unwrap();
            let kind: String =
                db.query_row("SELECT kind FROM local_fields WHERE code=?1", [code], |r| {
                    r.get(0)
                })?;
            if field["kind"] != kind {
                conflicts.push(ImportConflict {
                    module: "m02_wiki".into(),
                    field_code: code.into(),
                    field_label: field["name"].as_str().unwrap().into(),
                    local_kind: kind,
                    incoming_kind: field["kind"].as_str().unwrap().into(),
                    reason_key: "field_kind".into(),
                });
            }
        }
        Ok(conflicts)
    }
    fn name(&self) -> &str {
        "wiki"
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, _: &Transaction<'_>, _: &[Value]) -> Result<(), AppError> {
        panic!("unexpected module write")
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<(), AppError> {
        Ok(())
    }
}

fn field_package(target: &Fixture) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/phat-trien/hop-dong/mau-bo-tep/goi-truyen");
    let path = target.root.0.join("package");
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json")).unwrap()).unwrap();
    for file in manifest["files"].as_array_mut().unwrap() {
        let name = file["path"].as_str().unwrap();
        let to = path.join(name);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        let mut bytes = fs::read(root.join(name)).unwrap();
        if file["codec"] == "wiki" {
            let mut record: Value = serde_json::from_slice(&bytes).unwrap();
            record["fields"] = json!([{"name":"Nhóm máu","code":"blood_group","kind":"choice"},{"name":"Màu mắt","code":"eye_color","kind":"choice"}]);
            bytes = format!("{record}\n").into_bytes();
            file["bytes"] = json!(bytes.len());
            file["sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        }
        fs::write(to, bytes).unwrap();
    }
    fs::write(path.join("manifest.json"), manifest.to_string()).unwrap();
    path
}

fn conflict_case(compatible: bool, attempts: usize) {
    let target = Fixture::new();
    let path = field_package(&target);
    target
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("CREATE TABLE local_fields(code TEXT,kind TEXT)", [])?;
            tx.execute(
                "INSERT INTO local_fields VALUES ('blood_group',?1), ('eye_color',?1)",
                [if compatible { "choice" } else { "text" }],
            )?;
            Ok(())
        })
        .unwrap();
    let fields = Fields(Mutex::default());
    let mut readers = RestoreCodecRegistry::default();
    readers.register(&fields).unwrap();
    let wiki = Wiki(vec![]);
    let mut writers = CodecRegistry::default();
    writers.register(&wiki).unwrap();
    let preview = vault_import_preview(&target.vault, &path, &writers, &readers).unwrap();
    let preview_checks = fields.0.lock().unwrap().len();
    let before = business_snapshot(&target);
    if compatible {
        target
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE local_fields SET kind='text'", [])?;
                Ok(())
            })
            .unwrap();
    }
    let job = Uuid::new_v4();
    let expected = json!({"module":"m02_wiki","field_code":"blood_group","field_label":"Nhóm máu","local_kind":"text","incoming_kind":"choice","reason_key":"field_kind"});
    if compatible {
        assert!(preview.conflicts.is_empty())
    } else {
        assert_eq!(preview.conflicts.len(), 2);

        assert_eq!(json!(preview.conflicts[0]), expected);
        assert_eq!(preview.conflicts[1].field_code, "eye_color");
    }
    for _ in 0..attempts {
        let staged = stage_import_package(&target.vault, &path, job, &readers).unwrap();
        let proof = staged.directory().with_extension("request");
        let err =
            vault_import(&target.vault, staged, &readers, &ImportRequest::default()).unwrap_err();
        assert_eq!(err.code, "conflict.state");
        assert_eq!(
            serde_json::from_str::<Value>(&err.detail.unwrap()).unwrap(),
            expected
        );
        assert!(proof.is_file());
        assert_eq!(
            target.vault.job_status(job).unwrap().phase,
            JobPhase::Failed
        );
    }
    assert_eq!(
        target.number(
            "SELECT count(*) FROM op_attempts WHERE result='failed' AND error_code='conflict.state'"
        ),
        attempts as i64
    );
    if !compatible {
        assert_eq!(preview_checks, 1, "{preview:?}");
    }
    assert_eq!(target.number("SELECT count(*) FROM asset_objects"), 0);
    assert_eq!(business_snapshot(&target), before);
    assert_eq!(target.number("SELECT count(*) FROM wiki_profiles"), 0);
    assert_eq!(target.number("SELECT count(*) FROM op_item_results"), 0);
    assert_eq!(target.number("SELECT count(*) FROM import_receipts"), 0);
    assert_eq!(
        fs::read_dir(target.root.0.join("workspace/assets"))
            .unwrap()
            .count(),
        0
    );
    let calls = fields.0.lock().unwrap();
    assert_eq!(calls.len(), 1 + attempts, "{preview:?}");
    assert!(calls.iter().all(|group| group == &calls[0]));
}

// Nghiệm thu P-A42 ca 6.
#[test]
fn changed_after_preview() {
    conflict_case(true, 1)
}
// Nghiệm thu P-A42 ca 7.
#[test]
fn retry_conflict() {
    conflict_case(true, 2)
}
// Nghiệm thu P-A42 ca 9.
#[test]
fn preview_conflict() {
    conflict_case(false, 1)
}
