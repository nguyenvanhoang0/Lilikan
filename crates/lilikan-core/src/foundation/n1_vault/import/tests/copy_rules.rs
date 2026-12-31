//! Nghiệm thu P-A57. Codec giả lưu nguyên JSON để kiểm cả liên kết và ID sau mở lại.
use super::*;
use crate::{
    common::id::ContextId,
    foundation::{
        n1_vault::{
            archive::{ArchiveOperation, archive},
            object_registry::create_object,
            rebuild::*,
        },
        n3_editor::{DocKind, EdDocCreateReq, create_doc},
    },
};
use rusqlite::Transaction;

const A: Uuid = Uuid::from_u128(101);
const B: Uuid = Uuid::from_u128(102);
const X: Uuid = Uuid::from_u128(103);
const Y: Uuid = Uuid::from_u128(104);
const LOCAL: Uuid = Uuid::from_u128(105);
const ROOT: &str = "pub_target";
const REASON: &str = "child_records";

#[derive(Default)]
struct Codec {
    rows: Vec<Value>,
    missing_parent: bool,
    required: bool,
    legacy: bool,
    owns_docs: bool,
}

impl PackageCodec for Codec {
    fn name(&self) -> &str {
        "test_copy"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self.rows.clone(),
            ..Default::default()
        })
    }
}

fn id(v: &Value) -> Uuid {
    serde_json::from_value(v.clone()).unwrap()
}

impl RestoreCodec for Codec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }
    fn import_parent(&self, r: &Value) -> Option<(&'static str, &'static str)> {
        (r["kind"] != ROOT && !self.missing_parent).then_some(("parent_id", ROOT))
    }
    fn parent_copy_block_reason(&self, r: &Value) -> Option<&'static str> {
        (r["kind"] == "blocked").then_some(REASON)
    }
    fn optional_reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        if self.legacy {
            &[]
        } else {
            &[
                ("peer_id", "link"),
                ("links[].items[].peer_id", "link"),
                ("wrong_id", "story"),
                ("shared_id", "story"),
                ("local_id", "link"),
            ]
        }
    }
    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        if self.owns_docs {
            &[("bodies[].doc_id", "doc")]
        } else if self.required {
            &[("local_id", "link")]
        } else {
            &[]
        }
    }
    fn owned_documents(&self, r: &Value) -> &'static [&'static str] {
        if self.owns_docs && r["kind"] == ROOT {
            &["bodies[].doc_id"]
        } else {
            &[]
        }
    }
    fn validate(&self, _: &Value) -> Result<(), AppError> {
        Ok(())
    }
    fn load(&self, tx: &Transaction<'_>, rows: &[Value]) -> Result<(), AppError> {
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS test_copy(id TEXT PRIMARY KEY, payload TEXT)",
        )?;
        for r in rows {
            let key = id(&r["id"]);
            if r["kind"] == ROOT
                && !tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1)",
                    [key.as_bytes()],
                    |r| r.get::<_, bool>(0),
                )?
            {
                create_object(tx, key, ROOT, Some(id(&r["owner_scope_id"])), 1)?;
            }
            tx.execute(
                "INSERT OR REPLACE INTO test_copy VALUES(?1,?2)",
                params![key.to_string(), r.to_string()],
            )?;
        }
        Ok(())
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        for r in rows {
            if !db.query_row(
                "SELECT EXISTS(SELECT 1 FROM test_copy WHERE id=?1 AND payload=?2)",
                params![r["id"].as_str(), r.to_string()],
                |r| r.get::<_, bool>(0),
            )? {
                return Err(AppError::new("io.unreadable"));
            }
        }
        Ok(())
    }
}

struct Case {
    source: Fixture,
    story: Uuid,
    path: PathBuf,
    codec: Codec,
}

impl Case {
    fn new(block: bool) -> Self {
        let source = Fixture::new();
        let story = story(&source);
        Self::capture(source, story, block, &[])
    }
    /// `docs` là các Doc mà gốc B sở hữu.
    fn capture(source: Fixture, story: Uuid, block: bool, docs: &[Uuid]) -> Self {
        let mut rows = vec![];
        if block {
            rows.push(json!({"id":A,"kind":ROOT,"owner_scope_id":story}));
            rows.push(json!({"id":Uuid::new_v4(),"kind":"blocked","parent_id":A}));
        }
        rows.push(json!({"id":B,"kind":ROOT,"owner_scope_id":story,"peer_id":X,"old_id":X}));
        for (key, peer) in [(X, Y), (Y, X)] {
            rows.push(json!({"id":key,"kind":"link","parent_id":B,"peer_id":peer,"old_id":X}));
        }
        for row in &mut rows {
            if row["id"] == json!(B) && !docs.is_empty() {
                row["bodies"] = docs.iter().map(|doc| json!({"doc_id":doc})).collect();
            }
            row["codec_version"] = json!(1);
            if !row["peer_id"].is_null() {
                row["links"] =
                    json!([{"items":[{"peer_id":row["peer_id"]},{"peer_id":LOCAL},{"peer_id":B}]}]);
                row["local_id"] = json!(LOCAL);
                row["wrong_id"] = json!(B);
                row["shared_id"] = json!(X);
            }
        }
        let codec = Codec {
            rows,
            owns_docs: !docs.is_empty(),
            ..Default::default()
        };
        let mut w = CodecRegistry::default();
        w.register(&codec).unwrap();
        let path = capture(&source, story, &w);
        // Thêm dòng sổ cho cha mô-đun như gói có bản ghi con của P-A45.
        let mut core = fs::read(path.join(CORE)).unwrap();
        for row in codec.rows.iter().filter(|r| r["kind"] == ROOT) {
            core.extend(serde_json::to_vec(&json!({
                "kind":"object","codec_version":1,"object_id":row["id"],"object_kind":ROOT,
                "owner_part":"m09_pub","owner_scope_id":story,"lifecycle":"active","archive_op_id":null,
                "presence":"present","created_utc_ms":1,"updated_utc_ms":1
            })).unwrap());
            core.push(b'\n');
        }
        rewrite(&path, CORE, "records", &core);
        Self {
            source,
            story,
            path,
            codec,
        }
    }
    fn readers(&self) -> RestoreCodecRegistry<'_> {
        let mut r = RestoreCodecRegistry::default();
        r.register(&self.codec).unwrap();
        r
    }
    fn preview(&self, t: &Fixture) -> Result<ImportPreview, AppError> {
        let mut w = CodecRegistry::default();
        w.register(&self.codec).unwrap();
        t.preview(|v| vault_import_preview(v, &self.path, &w, &self.readers()))
    }
    fn run(&self, t: &Fixture, job: Uuid, req: &ImportRequest) -> Result<ImportResult, AppError> {
        receive(t, &self.path, job, &self.readers(), req)
    }
    fn target(&self) -> Fixture {
        let t = empty();
        t.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch("CREATE TABLE test_copy(id TEXT PRIMARY KEY, payload TEXT)")?;
                tx.execute(
                    "INSERT INTO test_copy VALUES(?1,?2)",
                    params![
                        LOCAL.to_string(),
                        json!({"kind":"link","id":LOCAL}).to_string()
                    ],
                )?;
                Ok(())
            })
            .unwrap();
        self.run(&t, Uuid::new_v4(), &ImportRequest::default())
            .unwrap();
        t
    }
}

fn empty() -> Fixture {
    let t = Fixture::new();
    t.initialize_vault_id();
    t
}

fn request(key: Uuid) -> ImportRequest {
    ImportRequest {
        decisions: [(key, ImportDecision::Copy)].into(),
        ..Default::default()
    }
}

fn rows(t: &Fixture) -> Vec<Value> {
    t.vault()
        .read(DbFile::Workspace, |db| {
            let mut stmt = db.prepare("SELECT payload FROM test_copy ORDER BY id")?;
            Ok(stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .map(|s| serde_json::from_str(&s.unwrap()).unwrap())
                .collect())
        })
        .unwrap()
}

pub(in super::super) fn snapshot(
    t: &Fixture,
) -> BTreeMap<String, Vec<Vec<rusqlite::types::Value>>> {
    t.vault()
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

fn rejected(c: &Case, t: &Fixture, key: Uuid, partial: bool) {
    let mut req = request(key);
    req.allow_partial = partial;
    let readers = c.readers();
    let job = Uuid::new_v4();
    let staged = stage_import_package(t.vault(), &c.path, job, &readers).unwrap();
    let before = snapshot(t);
    let result = vault_import(t.vault(), staged, &readers, &req);
    let err = result.expect_err("copy unexpectedly accepted");
    assert_eq!(err.code, "conflict.state", "{err:?}");
    let field = &err.fields.unwrap()[0];
    assert_eq!(field.field, "decisions");
    assert_eq!(field.reason_key, REASON);
    let detail = err.detail.unwrap();
    assert!(detail.contains(ROOT) && detail.contains(&A.to_string()));
    assert_eq!(before, snapshot(t));
    assert!(items(t, job).is_empty());
    let code = t
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT error_code FROM op_attempts WHERE job_id=?1",
                [job.as_bytes()],
                |r| r.get::<_, String>(0),
            )?)
        })
        .unwrap();
    assert_eq!(code, "conflict.state");
}

// Nghiệm thu P-A57 ca 1, 3, 6. Gọi thẳng, không xem trước.
#[test]
fn direct() {
    let c = Case::new(true);
    rejected(&c, &c.target(), A, false)
}
#[test]
fn inherited() {
    let c = Case::new(true);
    rejected(&c, &c.target(), c.story, false)
}
#[test]
fn partial() {
    let c = Case::new(true);
    rejected(&c, &c.target(), A, true)
}

fn check_preview(c: &Case, t: &Fixture, ids: &[Uuid]) {
    let expected = ids
        .iter()
        .map(|&source_id| ImportCopyRestriction {
            source_id,
            parent_kind: ROOT.into(),
            parent_id: A,
            reason_key: REASON.into(),
        })
        .collect::<BTreeSet<_>>();
    let actual = c.preview(t).unwrap().copy_restrictions;
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual.into_iter().collect::<BTreeSet<_>>(), expected);
}
// Nghiệm thu P-A57 ca 4.
#[test]
fn preview() {
    let c = Case::new(true);
    for t in [empty(), c.target()] {
        check_preview(&c, &t, &[A, c.story]);
    }
}

// Nghiệm thu P-A57 ca 2, hồi quy xanh trên mã cũ.
#[test]
fn sibling() {
    let c = Case::new(true);
    let t = c.target();
    let before = rows(&t);
    c.run(&t, Uuid::new_v4(), &request(B)).unwrap();
    let after = rows(&t);
    assert!(before.iter().all(|r| after.contains(r)));
    assert_eq!(after.iter().filter(|r| r["kind"] == ROOT).count(), 3);
    assert_eq!(after.iter().filter(|r| r["kind"] == "blocked").count(), 1);
}

fn drafts<const N: usize>(source: &Fixture, story: Uuid) -> [Uuid; N] {
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            let context_id = tx.query_row(
                "SELECT context_id FROM contexts WHERE scope_id=?1 AND parent_context_id IS NULL",
                [story.as_bytes()],
                |r| r.get(0).map(Uuid::from_bytes),
            )?;
            let mut docs = [Uuid::nil(); N];
            for doc in &mut docs {
                let request = EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id: ContextId(context_id),
                    volume_id: None,
                    title: String::new(),
                    doc_kind: DocKind::Body,
                    language_tag: "vi".into(),
                };
                *doc = create_doc(tx, request)?.doc_id.0;
            }
            Ok(docs)
        })
        .unwrap()
}

fn doc_count(t: &Fixture) -> i64 {
    t.vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row("SELECT count(*) FROM docs", [], |r| r.get(0))?)
        })
        .unwrap()
}

// Nghiệm thu P-K11, Hợp đồng: một bản ghi sở hữu nhiều Doc nằm trong mảng.
#[test]
fn owned_documents_follow_the_copy() {
    let source = Fixture::new();
    let story = story(&source);
    let docs = drafts::<2>(&source, story);
    let c = Case::capture(source, story, false, &docs);
    let t = c.target();
    let (before, count) = (rows(&t), doc_count(&t));
    let mut req = request(B);
    req.decisions.insert(docs[0], ImportDecision::KeepLocal);
    c.run(&t, Uuid::new_v4(), &req).unwrap();
    assert_eq!(doc_count(&t), count + 2);
    let after = rows(&t);
    assert!(before.iter().all(|r| after.contains(r)));
    let owned = after
        .iter()
        .filter(|r| r["kind"] == ROOT)
        .flat_map(|r| r["bodies"].as_array().unwrap())
        .map(|body| id(&body["doc_id"]))
        .collect::<BTreeSet<_>>();
    assert_eq!(owned.len(), 4);
}

// P-K11: Doc đi theo vẫn chịu luật tách nhóm Lưu trữ, xem trước phải báo cùng kết quả.
#[test]
fn owned_document_in_an_archive_group_restricts_the_copy() {
    let source = Fixture::new();
    let story = story(&source);
    let [doc, root] = drafts::<2>(&source, story);
    source
        .vault()
        .write(DbFile::Workspace, |tx| {
            let request = ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: root,
                reason: None,
                now: 5,
            };
            archive(tx, &request, &[doc])
        })
        .unwrap();
    let c = Case::capture(source, story, false, &[doc]);
    let t = c.target();
    let restricted = c.preview(&t).unwrap().copy_restrictions;
    assert_eq!(
        restricted
            .iter()
            .map(|r| (r.source_id, r.parent_id))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([(B, root), (doc, root)])
    );
    let error = c.run(&t, Uuid::new_v4(), &request(B)).unwrap_err();
    assert_eq!(error.code, "conflict.state");
}

struct Registry;
impl RestoreRegistry for Registry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(Uuid::new_v4()))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        fs::rename(w.directory(), w.identity().vault_folder.join("workspace")).unwrap();
        Ok(())
    }
}

// Nghiệm thu P-A57 ca 5, hồi quy xanh trên mã cũ.
#[test]
fn non_copy() {
    let c = Case::new(true);
    let t = c.target();
    let original = rows(&t);
    for d in [ImportDecision::KeepLocal, ImportDecision::TakeIncoming] {
        let mut req = request(A);
        req.decisions.insert(A, d);
        c.run(&t, Uuid::new_v4(), &req).unwrap();
        assert_eq!(rows(&t), original);
    }
    let folder = c.source.root.join("restored");
    let staging = c.source.root.join("staging");
    fs::create_dir(&folder).unwrap();
    fs::create_dir(&staging).unwrap();
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &c.path,
            vault_folder: &folder,
            staging_root: &staging,
        },
        &c.readers(),
        &Registry,
    )
    .unwrap();
    Vault::open(folder.join("workspace"))
        .unwrap()
        .read(DbFile::Workspace, |db| c.codec.verify(db, &c.codec.rows))
        .unwrap();
}

fn copied(c: &Case, key: Uuid) -> (Vec<Value>, Uuid, Uuid, Uuid) {
    copied_into(c, &c.target(), key)
}

fn copied_into(c: &Case, t: &Fixture, key: Uuid) -> (Vec<Value>, Uuid, Uuid, Uuid) {
    let before = rows(t);
    let job = Uuid::new_v4();
    let req = request(key);
    let staged = stage_import_package(t.vault(), &c.path, job, &c.readers()).unwrap();
    let proof =
        crate::foundation::n1_vault::import::resume::ImportProof::new(t.vault(), &staged, &req)
            .unwrap();
    vault_import(t.vault(), staged, &c.readers(), &req).unwrap();
    let after = rows(t);
    assert!(before.iter().all(|r| after.contains(r)));
    let new = after
        .into_iter()
        .filter(|r| !before.contains(r))
        .collect::<Vec<_>>();
    assert_eq!(new.len(), 3);
    (
        new,
        proof.copy_id(B, None),
        proof.copy_id(X, None),
        proof.copy_id(Y, None),
    )
}

fn check_links(new: &[Value], b: Uuid, x: Uuid, y: Uuid, nested: bool) {
    for (key, peer) in [(b, x), (x, y), (y, x)] {
        let row = new.iter().find(|r| r["id"] == json!(key)).unwrap();
        if key != b {
            assert_eq!(row["parent_id"], json!(b));
        }
        if nested {
            assert_eq!(
                row["links"],
                json!([{"items":[{"peer_id":peer},{"peer_id":LOCAL},{"peer_id":B}]}])
            );
        } else {
            assert_eq!(row["peer_id"], json!(peer));
        }
    }
}

// Nghiệm thu P-A57 ca 7 và 10.
#[test]
fn direct_links() {
    let c = Case::new(false);
    let (r, b, x, y) = copied(&c, B);
    check_links(&r, b, x, y, false)
}
#[test]
fn story_links() {
    let c = Case::new(false);
    let (r, b, x, y) = copied(&c, c.story);
    check_links(&r, b, x, y, false)
}
#[test]
fn nested_links() {
    let c = Case::new(false);
    let (r, b, x, y) = copied(&c, B);
    check_links(&r, b, x, y, true)
}

// Nghiệm thu P-A57 ca 8, hồi quy xanh trên mã cũ.
#[test]
fn local_only() {
    let c = Case::new(false);
    let all = rows(&c.target());
    assert!(c.codec.rows.iter().all(|r| all.contains(r)));
}

// Nghiệm thu P-A57 ca 9 (hồi quy trên con) và 9b (cha).
#[test]
fn wrong_kind() {
    let c = Case::new(false);
    let (new, _, _, _) = copied(&c, B);
    for r in new
        .iter()
        .filter(|r| r["kind"] != ROOT)
        .chain(new.iter().filter(|r| r["kind"] == ROOT))
    {
        assert_eq!(r["wrong_id"], json!(B));
        assert_eq!(r["local_id"], json!(LOCAL));
    }
}

// Nghiệm thu P-C33 dòng 1 (P-A57 ca 9): X là liên kết ở gói nhưng là Truyện ở máy.
// Bản sao của liên kết X không được kéo theo tham chiếu tới Truyện trùng ID.
#[test]
fn copy_keeps_reference_to_local_object_of_other_kind() {
    let c = Case::new(false);
    let t = c.target();
    let local = crate::foundation::n2_library::create_story_fixture(
        t.vault(),
        LibStoryCreateReq { op_id: OpId(X) },
        1,
    )
    .unwrap();
    assert_eq!(local.story_id.0, X);
    let before = snapshot(&t);
    let (new, _, copy, _) = copied_into(&c, &t, B);
    assert_ne!(copy, X);
    assert!(new.iter().any(|r| r["id"] == json!(copy)));
    assert!(new.iter().all(|r| r["shared_id"] == json!(X)), "{new:?}");
    let after = snapshot(&t);
    for table in ["objects", "stories"] {
        assert!(before[table].iter().all(|r| after[table].contains(r)));
    }
}

// Nghiệm thu P-A57 ca 11, hồi quy xanh trên mã cũ.
#[test]
fn required() {
    for legacy in [true, false] {
        let mut c = Case::new(false);
        c.codec.legacy = legacy;
        c.codec.required = true;
        let err = c
            .run(&empty(), Uuid::new_v4(), &ImportRequest::default())
            .unwrap_err();
        assert_eq!(err.code, "io.unreadable");
    }
}

// Nghiệm thu P-A57 ca 12, hồi quy xanh trên mã cũ.
#[test]
fn legacy() {
    for legacy in [true, false] {
        let mut c = Case::new(false);
        c.codec.legacy = legacy;
        let (new, b, x, _) = copied(&c, B);
        for r in new {
            assert_eq!(r["old_id"], json!(if r["id"] == json!(b) { x } else { X }));
        }
    }
}

// Nghiệm thu P-A57 ca 13. Cùng kho logic, gói, yêu cầu và việc cho cả lượt đối chứng.
fn interrupted(at: usize) {
    let c = Case::new(false);
    let job = Uuid::new_v4();
    let vault_id = Uuid::new_v4();
    let req = request(c.story);
    let target = || {
        let t = c.target();
        t.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE vault_info SET vault_id=?1", [vault_id.as_bytes()])?;
                Ok(())
            })
            .unwrap();
        t
    };
    let good = target();
    c.run(&good, job, &req).unwrap();
    let mut t = target();
    let before = rows(&t);
    let point = "import.after_batch_commit";
    let (result, hits) = with_breakpoints(&[(point, NonZeroUsize::new(at).unwrap())], || {
        c.run(&t, job, &req)
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(hits[point], at);
    reopen(&mut t);
    assert_eq!(
        t.vault()
            .read(DbFile::Workspace, |db| Ok(db.query_row(
                "SELECT COUNT(*) FROM stories",
                [],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        2
    );
    assert_eq!(rows(&t).len(), before.len() + if at == 1 { 0 } else { 3 });
    let durable = items(&t, job);
    assert!(!durable.is_empty());
    c.run(&t, job, &req).unwrap();
    assert_eq!(rows(&t), rows(&good));
    let receipts = items(&t, job);
    assert!(durable.iter().all(|r| receipts.contains(r)));
    let new = rows(&t)
        .into_iter()
        .filter(|r| !before.contains(r))
        .collect::<Vec<_>>();
    assert_eq!(new.len(), 3);
    let mapped = |key: Uuid| {
        let row = receipts
            .iter()
            .find(|r| r.0.starts_with("test_copy:") && r.0.ends_with(&key.to_string()))
            .unwrap();
        Uuid::from_bytes(row.2.unwrap())
    };
    check_links(&new, mapped(B), mapped(X), mapped(Y), false);
}
#[test]
fn after_core() {
    interrupted(1)
}
#[test]
fn after_codec() {
    interrupted(2)
}

// Nghiệm thu P-A57 ca 14, quyết định trực tiếp bị bỏ qua, sao chép Truyện vẫn lan xuống A.
fn placeholder_target() -> Fixture {
    let t = empty();
    t.vault()
        .write(DbFile::Workspace, |tx| {
            create_object(tx, A, ROOT, None, 1)?;
            tx.execute(
                "UPDATE objects SET presence='outside_package' WHERE object_id=?1",
                [A.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    t
}
#[test]
fn placeholder_story() {
    let c = Case::new(true);
    rejected(&c, &placeholder_target(), c.story, false);
}
#[test]
fn placeholder_preview() {
    let c = Case::new(true);
    check_preview(&c, &placeholder_target(), &[c.story]);
}
// Hồi quy, xanh trên mã cũ.
#[test]
fn placeholder_direct() {
    let c = Case::new(true);
    let t = placeholder_target();
    c.run(&t, Uuid::new_v4(), &request(A)).unwrap();
    assert_eq!(rows(&t).iter().filter(|r| r["kind"] == ROOT).count(), 2);
    assert!(rows(&t).iter().any(|r| r["id"] == json!(A)));
}

// Nghiệm thu P-A57, điều kiện duyệt kế hoạch. Không suy cha từ UUID.
#[test]
fn missing_parent() {
    let mut c = Case::new(true);
    c.codec.missing_parent = true;
    let t = empty();
    let staged = stage_import_package(t.vault(), &c.path, Uuid::new_v4(), &c.readers()).unwrap();
    let before = snapshot(&t);
    let result = vault_import(t.vault(), staged, &c.readers(), &ImportRequest::default());
    assert_eq!(result.unwrap_err().code, "io.unreadable");
    assert_eq!(snapshot(&t), before);
    assert_eq!(c.preview(&t).unwrap_err().code, "io.unreadable");
}
