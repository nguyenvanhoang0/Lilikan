use super::*;
use crate::{
    common::id::{ContextId, StoryId},
    foundation::{
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n4_versions::{VerCreateReq, ver_create},
    },
};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Child {
    id: Uuid,
    doc_id: Uuid,
    context_id: Uuid,
    version_id: Uuid,
    historical_version_id: Uuid,
    source_id: Uuid,
    note: String,
    active: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    revisions: Vec<RevisionRef>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct RevisionRef {
    doc_id: Uuid,
}

#[derive(Default)]
struct ChildCodec {
    records: Vec<Child>,
    loads: Mutex<Vec<Vec<Value>>>,
    verifies: Mutex<Vec<Vec<Value>>>,
    cancel_after_verify: Mutex<Option<Arc<AtomicBool>>>,
    declare_nested: bool,
    /// Con mà codec quyết định không nạp.
    skips: Vec<Uuid>,
    /// Codec khai rằng thiếu con vẫn đúng, kể cả khi cha là mới.
    may_skip: bool,
}

impl PackageCodec for ChildCodec {
    fn name(&self) -> &str {
        "test_sources"
    }

    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        self.targets()
    }

    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        Ok(ModuleRecords {
            records: self
                .records
                .iter()
                .map(|child| {
                    let mut row = json!(child);
                    row["kind"] = json!("test_source");
                    row["codec_version"] = json!(1);
                    row
                })
                .collect(),
            ..Default::default()
        })
    }
}

impl RestoreCodec for ChildCodec {
    fn name(&self) -> &str {
        PackageCodec::name(self)
    }

    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        self.targets()
    }

    fn import_parent(&self, _: &Value) -> Option<(&'static str, &'static str)> {
        Some(("doc_id", "doc"))
    }

    fn may_skip_child(&self, kind: &str) -> bool {
        self.may_skip && kind == "test_source"
    }

    fn import_working_version(&self, _: &Value) -> Option<(&'static str, &'static str)> {
        Some(("version_id", "context_id"))
    }

    fn load_import(
        &self,
        tx: &rusqlite::Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        let groups = records
            .iter()
            .map(|record| serde_json::from_value::<Child>(record.clone()).unwrap())
            .filter(|row| context.takes_incoming(row.doc_id))
            .map(|row| (row.doc_id, row.context_id, row.version_id))
            .collect::<std::collections::BTreeSet<_>>();
        for (doc, context, version) in groups {
            tx.execute(
                "UPDATE test_sources SET active=0 WHERE doc_id=?1 AND context_id=?2 AND version_id=?3",
                params![doc.as_bytes(), context.as_bytes(), version.as_bytes()],
            )?;
        }
        let mut kept = Vec::new();
        for record in records {
            let id = serde_json::from_value(record["id"].clone()).unwrap();
            if self.skips.contains(&id) {
                context.skip_record("test_source", id);
            } else {
                kept.push(record.clone());
            }
        }
        self.load(tx, &kept)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        let _: Child = serde_json::from_value(record.clone()).unwrap();
        Ok(())
    }

    fn load(&self, tx: &rusqlite::Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        self.loads.lock().unwrap().push(records.to_vec());
        for record in records {
            insert_child(tx, &serde_json::from_value(record.clone()).unwrap())?;
        }
        Ok(())
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        self.verifies.lock().unwrap().push(records.to_vec());
        let rows = children(db)?;
        for record in records {
            if !rows.contains(&serde_json::from_value(record.clone()).unwrap()) {
                return Err(AppError::new("io.unreadable").with_detail("Child differs"));
            }
        }
        if let Some(cancel) = self.cancel_after_verify.lock().unwrap().take() {
            cancel.store(true, Ordering::SeqCst);
        }
        Ok(())
    }
}

impl ChildCodec {
    fn targets(&self) -> &'static [(&'static str, &'static str)] {
        const TOP_LEVEL: &[(&str, &str)] = &[
            ("doc_id", "doc"),
            ("context_id", "context"),
            ("version_id", "doc_version"),
            ("historical_version_id", "doc_version"),
            ("source_id", "story"),
        ];
        const NESTED: &[(&str, &str)] = &[
            ("doc_id", "doc"),
            ("context_id", "context"),
            ("version_id", "doc_version"),
            ("historical_version_id", "doc_version"),
            ("source_id", "story"),
            ("revisions[].doc_id", "doc"),
        ];
        if self.declare_nested {
            NESTED
        } else {
            TOP_LEVEL
        }
    }
}

fn insert_child(db: &Connection, child: &Child) -> rusqlite::Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO test_sources VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            child.id.as_bytes(),
            child.doc_id.as_bytes(),
            child.context_id.as_bytes(),
            child.version_id.as_bytes(),
            child.historical_version_id.as_bytes(),
            child.source_id.as_bytes(),
            child.note,
            child.active,
            serde_json::to_string(&child.revisions).unwrap(),
        ],
    )?;
    Ok(())
}

fn children(db: &Connection) -> rusqlite::Result<Vec<Child>> {
    let mut query = db.prepare("SELECT * FROM test_sources ORDER BY id")?;
    query
        .query_map([], |row| {
            Ok(Child {
                id: Uuid::from_bytes(row.get(0)?),
                doc_id: Uuid::from_bytes(row.get(1)?),
                context_id: Uuid::from_bytes(row.get(2)?),
                version_id: Uuid::from_bytes(row.get(3)?),
                historical_version_id: Uuid::from_bytes(row.get(4)?),
                source_id: Uuid::from_bytes(row.get(5)?),
                note: row.get(6)?,
                active: row.get(7)?,
                revisions: serde_json::from_str(&row.get::<_, String>(8)?).unwrap(),
            })
        })?
        .collect()
}

struct Package {
    source: Fixture,
    base: PathBuf,
    path: PathBuf,
    doc: DocTarget,
    base_version: Uuid,
    incoming_key: String,
    codec: ChildCodec,
}

impl Package {
    fn new() -> Self {
        let source = Fixture::new();
        let story_id = story(&source);
        let chapter = lib_chapter_create(
            source.vault(),
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: StoryId(story_id),
                context_id: None,
                volume_id: None,
            },
            2,
        )
        .unwrap();
        let (context_id, version_id) = source
            .vault()
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT context_id, main_version_id FROM doc_heads",
                    [],
                    |r| {
                        Ok((
                            ContextId::from_bytes(r.get(0)?),
                            Uuid::from_bytes(r.get(1)?),
                        ))
                    },
                )?)
            })
            .unwrap();
        let doc = DocTarget {
            doc_id: chapter.doc_id,
            context_id,
        };
        let base = capture(&source, story_id, &CodecRegistry::default());
        edit(&source, doc, "Incoming");
        let incoming_key = head(&source, doc).1;
        let codec = ChildCodec {
            records: [true, false]
                .into_iter()
                .map(|active| Child {
                    id: Uuid::new_v4(),
                    doc_id: doc.doc_id.0,
                    context_id: doc.context_id.0,
                    version_id,
                    historical_version_id: version_id,
                    source_id: story_id,
                    note: doc.doc_id.0.to_string(),
                    active,
                    revisions: Vec::new(),
                })
                .collect(),
            ..Default::default()
        };
        let mut writers = CodecRegistry::default();
        writers.register(&codec).unwrap();
        let path = capture(&source, story_id, &writers);
        Self {
            source,
            base,
            path,
            doc,
            base_version: version_id,
            incoming_key,
            codec,
        }
    }

    fn with_cross_version() -> Self {
        let mut package = Self::new();
        let version = ver_create(
            package.source.vault(),
            VerCreateReq {
                op_id: OpId::new(),
                context_id: package.doc.context_id,
                doc_id: package.doc.doc_id,
                expected_rev: head(&package.source, package.doc).0,
                source_revision_id: None,
                label: None,
            },
            30,
        )
        .unwrap()
        .version_id;
        assert_ne!(version, package.base_version);
        edit(&package.source, package.doc, "Version two");
        package.incoming_key = head(&package.source, package.doc).1;
        for child in &mut package.codec.records {
            child.version_id = version;
            child.historical_version_id = version;
        }
        let mut writers = CodecRegistry::default();
        writers.register(&package.codec).unwrap();
        package.path = capture(
            &package.source,
            package.codec.records[0].source_id,
            &writers,
        );
        package
    }

    fn target(&self, existing: bool, collide: bool) -> (Fixture, Child) {
        let target = Fixture::new();
        target.initialize_vault_id();
        let mut local = self.codec.records[0].clone();
        if !collide {
            local.id = Uuid::new_v4();
        }
        local.note = "Local".into();
        local.version_id = self.base_version;
        local.historical_version_id = self.base_version;
        if existing {
            receive(
                &target,
                &self.base,
                Uuid::new_v4(),
                &RestoreCodecRegistry::default(),
                &ImportRequest::default(),
            )
            .unwrap();
            edit(&target, self.doc, "Local");
        }
        target
            .vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch(
                    "CREATE TABLE test_sources (
                id BLOB PRIMARY KEY, doc_id BLOB NOT NULL,
                context_id BLOB NOT NULL REFERENCES contexts(context_id),
                version_id BLOB NOT NULL, historical_version_id BLOB NOT NULL,
                source_id BLOB NOT NULL REFERENCES stories(story_id),
                note TEXT NOT NULL, active INTEGER NOT NULL, revisions TEXT NOT NULL,
                FOREIGN KEY (doc_id, version_id) REFERENCES doc_versions(doc_id, version_id)
            )",
                )?;
                if existing {
                    insert_child(tx, &local)?;
                }
                Ok(())
            })
            .unwrap();
        (target, local)
    }

    fn apply(
        &self,
        target: &Fixture,
        job: Uuid,
        decision: Option<ImportDecision>,
    ) -> Result<ImportResult, AppError> {
        receive(
            target,
            &self.path,
            job,
            &self.readers(),
            &self.request(decision),
        )
    }

    fn readers(&self) -> RestoreCodecRegistry<'_> {
        let mut readers = RestoreCodecRegistry::default();
        readers.register(&self.codec).unwrap();
        readers
    }

    fn request(&self, decision: Option<ImportDecision>) -> ImportRequest {
        ImportRequest {
            decisions: decision
                .into_iter()
                .map(|choice| (self.doc.doc_id.0, choice))
                .collect(),
            ..Default::default()
        }
    }

    fn assert_incoming(&self, target: &Fixture, local: &Child) {
        assert_eq!(head(target, self.doc).1, self.incoming_key);
        let mut inactive = local.clone();
        inactive.active = false;
        let mut expected = self.codec.records.clone();
        for child in &mut expected {
            child.version_id = local.version_id;
        }
        expected.push(inactive);
        expected.sort_by_key(|row| row.id);
        assert_eq!(rows(target), expected);
    }
}

fn edit(target: &Fixture, doc: DocTarget, text: &str) {
    let editor = Editor::new(target.vault().clone());
    let pane_id = "import-test";
    let open = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: doc,
            pane_id: pane_id.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    editor.ed_doc_save(EdDocSaveReq {
        op_id: OpId::new(),
        target: doc,
        pane_id: pane_id.into(),
        edit_token: editor.acquire_edit_rights(doc, pane_id).unwrap(),
        expected_rev: open.revision_id,
        save_kind: SaveKind::Manual,
        content: json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]}),
    }).unwrap();
}

fn head(target: &Fixture, doc: DocTarget) -> (Uuid, String) {
    target
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT h.working_revision_id, r.content_key FROM doc_heads h
                         JOIN doc_revisions r ON r.revision_id=h.working_revision_id
                         WHERE h.doc_id=?1 AND h.context_id=?2",
                params![doc.doc_id.0.as_bytes(), doc.context_id.0.as_bytes()],
                |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
            )?)
        })
        .unwrap()
}

fn rows(target: &Fixture) -> Vec<Child> {
    target
        .vault()
        .read(DbFile::Workspace, |db| Ok(children(db)?))
        .unwrap()
}

fn receipt(target: &Fixture, job: Uuid) -> (i64, Value) {
    target
        .vault()
        .read(DbFile::Workspace, |db| {
            let (count, report): (i64, String) = db.query_row(
                "SELECT count(*), result FROM import_receipts WHERE job_id=?1",
                [job.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            Ok((count, serde_json::from_str(&report).unwrap()))
        })
        .unwrap()
}

fn assert_parent_result(package: &Package, import: &ImportResult, result: &str) {
    let report = import.status.receipt.as_ref().unwrap();
    let groups = report["parent_results"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["kind"], "doc");
    assert_eq!(groups[0]["id"], package.doc.doc_id.0.to_string());
    let children = groups[0]["children"].as_array().unwrap();
    assert_eq!(children.len(), 2);
    for source in &package.codec.records {
        let child = children
            .iter()
            .find(|child| child["id"] == source.id.to_string())
            .unwrap();
        assert_eq!(child["kind"], "test_source");
        assert_eq!(child["result"], result);
    }
}

// Nghiệm thu P-A45 ca 1: Lấy Doc và cả nhóm con, chỉ một nguồn hoạt động.
#[test]
fn replaces_the_parent_group_when_taking_incoming() {
    let package = Package::new();
    let (target, local) = package.target(true, false);
    let job = Uuid::new_v4();
    let result = package
        .apply(&target, job, Some(ImportDecision::TakeIncoming))
        .unwrap();
    let loads = package.codec.loads.lock().unwrap();
    assert_eq!(loads.iter().map(Vec::len).collect::<Vec<_>>(), [2]);
    assert_eq!(*package.codec.verifies.lock().unwrap(), *loads);
    package.assert_incoming(&target, &local);
    assert_parent_result(&package, &result, "take_incoming");
    for child in &package.codec.records {
        assert!(items(&target, job).contains(&(
            format!("test_sources:test_source:{}", child.id),
            "take_incoming".to_owned(),
            Some(*child.id.as_bytes()),
        )));
    }
}

// Nghiệm thu P-K04 Bất biến 4: cha được Lấy thì codec bỏ được một con, biên nhận ghi `keep_local`.
#[test]
fn a_taken_parent_lets_the_codec_skip_one_child() {
    let mut package = Package::new();
    let (target, _) = package.target(true, false);
    let [skipped, loaded] = [0, 1].map(|index| package.codec.records[index].id);
    package.codec.skips = vec![skipped];
    let job = Uuid::new_v4();
    let result = package
        .apply(&target, job, Some(ImportDecision::TakeIncoming))
        .unwrap();
    let ids: Vec<_> = rows(&target).into_iter().map(|child| child.id).collect();
    assert!(ids.contains(&loaded) && !ids.contains(&skipped));
    assert_eq!(package.codec.verifies.lock().unwrap()[0].len(), 1);
    let items = items(&target, job);
    for (id, outcome, bytes) in [
        (skipped, "keep_local", None),
        (loaded, "take_incoming", Some(*loaded.as_bytes())),
    ] {
        let key = format!("test_sources:test_source:{id}");
        assert!(items.contains(&(key, outcome.to_owned(), bytes)));
        let children = result.status.receipt.as_ref().unwrap()["parent_results"][0]["children"]
            .as_array()
            .unwrap();
        let child = children.iter().find(|child| child["id"] == json!(id));
        assert_eq!(child.unwrap()["result"], outcome);
    }
}

// Nghiệm thu P-K04 Bất biến 4: hồi quy, xanh trên mã cũ. Cha mới luôn đủ dữ liệu, bỏ con là lỗi.
#[test]
fn skipping_a_child_of_a_new_parent_is_still_a_bug() {
    let mut package = Package::new();
    let (target, _) = package.target(false, false);
    package.codec.skips = vec![package.codec.records[0].id];
    let error = package.apply(&target, Uuid::new_v4(), None).unwrap_err();
    assert_eq!(error.code, "internal.bug");
    assert_eq!(rows(&target), []);
}

// Nghiệm thu P-K14 ca 5: codec cho bỏ loại con này thì cha mới vẫn nạp, biên nhận ghi `keep_local`.
#[test]
fn a_new_parent_can_lose_a_child_the_codec_may_skip() {
    let mut package = Package::new();
    let (target, _) = package.target(false, false);
    let [skipped, loaded] = [0, 1].map(|index| package.codec.records[index].id);
    package.codec.skips = vec![skipped];
    package.codec.may_skip = true;
    let job = Uuid::new_v4();
    package.apply(&target, job, None).unwrap();
    let ids: Vec<_> = rows(&target).into_iter().map(|child| child.id).collect();
    assert!(ids.contains(&loaded) && !ids.contains(&skipped));
    let key = format!("test_sources:test_source:{skipped}");
    assert!(items(&target, job).contains(&(key, "keep_local".to_owned(), None)));
}

// Nghiệm thu P-A45 ca 2: Giữ Doc máy và dữ liệu con trên máy.
#[test]
fn keeps_local_children_without_loading_the_group() {
    let package = Package::new();
    let (target, local) = package.target(true, false);
    let before = head(&target, package.doc);
    let result = package
        .apply(&target, Uuid::new_v4(), Some(ImportDecision::KeepLocal))
        .unwrap();
    assert_parent_result(&package, &result, "keep_local");
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(&target), [local]);
    assert_eq!(head(&target, package.doc), before);
}

// Nghiệm thu P-A45 ca 3: Chờ quyết định Doc, chưa nạp bản ghi con.
#[test]
fn reports_an_undecided_parent_without_loading_children() {
    let package = Package::new();
    let (target, local) = package.target(true, false);
    let before = head(&target, package.doc);
    let mut writers = CodecRegistry::default();
    writers.register(&package.codec).unwrap();
    let preview = target
        .preview(|vault| vault_import_preview(vault, &package.path, &writers, &package.readers()))
        .unwrap();
    assert!(
        preview
            .matches
            .iter()
            .any(|row| row.id == package.doc.doc_id.0)
    );
    assert_eq!(preview.child_groups.len(), 1);
    let group = &preview.child_groups[0];
    assert_eq!((&*group.kind, group.id), ("doc", package.doc.doc_id.0));
    assert_eq!(
        group
            .children
            .iter()
            .map(|child| child.id)
            .collect::<std::collections::BTreeSet<_>>(),
        package.codec.records.iter().map(|child| child.id).collect()
    );
    let result = package.apply(&target, Uuid::new_v4(), None).unwrap();
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(&target), [local]);
    assert_eq!(head(&target, package.doc), before);
    assert_parent_result(&package, &result, "conflict.state");
    let expected_key = format!("doc:{}", package.doc.doc_id.0);
    let report = result.status.receipt.unwrap();
    let unresolved = report["unresolved_items"].as_array().unwrap();
    assert_eq!(
        unresolved
            .iter()
            .filter(|item| item["item_key"] == expected_key)
            .count(),
        1
    );
    assert!(unresolved.iter().all(|item| {
        !item["item_key"]
            .as_str()
            .unwrap()
            .starts_with("test_sources:")
    }));
}

// Nghiệm thu P-A45 ca 4: ID con và phiên bản đi theo bản sao Doc.
#[test]
fn copies_child_identity_and_only_declared_mapped_references() {
    let package = Package::new();
    let (target, local) = package.target(true, true);
    let job = Uuid::new_v4();
    let preceding = open_package(&package.path, &CodecRegistry::default())
        .unwrap()
        .records
        .len();
    let point = "import.after_item_result";
    let hit = NonZeroUsize::new(preceding + 1).unwrap();
    let (interrupted, visits) = with_breakpoints(&[(point, hit)], || {
        package.apply(&target, job, Some(ImportDecision::Copy))
    })
    .unwrap();
    assert!(is_breakpoint(&interrupted.unwrap_err(), point));
    assert_eq!(visits[point], hit.get());
    let first = package
        .apply(&target, job, Some(ImportDecision::Copy))
        .unwrap();
    let loads = package.codec.loads.lock().unwrap();
    assert_eq!(loads.len(), 2);
    assert_eq!(loads[0], loads[1]);
    drop(loads);
    assert_parent_result(&package, &first, "copy");
    let data = rows(&target);
    assert_eq!(data.len(), 3);
    assert!(data.contains(&local));
    for child in data.iter().filter(|child| child.doc_id != local.doc_id) {
        assert!(!package.codec.records.iter().any(|old| old.id == child.id));
        assert_ne!(child.version_id, local.version_id);
        assert_eq!(child.source_id, local.source_id);
        assert_eq!(child.note, package.doc.doc_id.0.to_string());
    }
    assert_eq!(
        data.iter()
            .filter(|child| child.doc_id != local.doc_id)
            .count(),
        2
    );
    let replay = package
        .apply(&target, job, Some(ImportDecision::Copy))
        .unwrap();
    assert_eq!(replay.status.receipt, first.status.receipt);
    assert_eq!(rows(&target), data);
}

// Nghiệm thu P-A45 ca 5: Hồi quy, xanh trên mã cũ. Cha mới nhận cả nhóm.
#[test]
fn adds_children_for_a_new_parent() {
    let package = Package::new();
    let (target, _) = package.target(false, false);
    package.apply(&target, Uuid::new_v4(), None).unwrap();
    let mut expected = package.codec.records.clone();
    expected.sort_by_key(|row| row.id);
    assert_eq!(rows(&target), expected);
    let loads = package.codec.loads.lock().unwrap();
    assert_eq!(loads.iter().map(Vec::len).collect::<Vec<_>>(), [2]);
    assert_eq!(*package.codec.verifies.lock().unwrap(), *loads);
}

// Nghiệm thu P-A45 ca 6: Hồi quy, xanh trên mã cũ. Codec mặc định vẫn nạp như mục mới.
#[test]
fn loads_a_codec_group_that_does_not_declare_a_parent() {
    let source = Fixture::new();
    let (path, codec) = package(&source);
    let target = receiver();
    let base = capture(&source, codec.story, &CodecRegistry::default());
    receive(
        &target,
        &base,
        Uuid::new_v4(),
        &RestoreCodecRegistry::default(),
        &ImportRequest::default(),
    )
    .unwrap();
    receive(
        &target,
        &path,
        Uuid::new_v4(),
        &readers(&codec),
        &ImportRequest::default(),
    )
    .unwrap();
    let loads = codec.loads.lock().unwrap();
    assert_eq!(loads.iter().map(Vec::len).collect::<Vec<_>>(), [3]);
    assert_eq!(*codec.verifies.lock().unwrap(), *loads);
    assert_eq!(
        target
            .vault()
            .read(DbFile::Workspace, |db| Ok(business_rows(db)))
            .unwrap(),
        (1, 3)
    );
}

// Nghiệm thu P-A45 ca 7: Rớt lô con sau ghi, giữ lô cha và tiếp tục cùng việc.
#[test]
fn resumes_after_rolling_back_the_child_batch_with_parent_committed() {
    assert_resumes_child_batch(Package::new(), "");
}

// Nghiệm thu P-A45 ca 7, R1: Mở lại sau lô cha nhận nội dung vào phiên bản khác.
#[test]
fn working_version_on_resume_uses_the_committed_parent_receipt() {
    assert_resumes_child_batch(Package::with_cross_version(), "");
}

// Nghiệm thu P-G28 ca 1, 9, kề P-A45 ca 7: nhận tên, giữ ngôn ngữ không làm Doc thành Doc mới, nên bản ghi con
// vẫn thay bản cũ, cả khi mở lại sau lô cha.
#[test]
fn taking_a_title_still_replaces_the_children_after_a_resume() {
    for change in [
        "UPDATE docs SET title='Local'",
        "UPDATE docs SET language_tag='en'",
        "UPDATE docs SET title='Local',language_tag='en'",
    ] {
        assert_resumes_child_batch(Package::new(), change);
    }
}

fn assert_resumes_child_batch(package: Package, change: &str) {
    let (mut target, local) = package.target(true, false);
    let (uninterrupted, _) = package.target(true, false);
    for fixture in [&target, &uninterrupted] {
        fixture
            .vault()
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(change)?))
            .unwrap();
    }
    uninterrupted
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE test_sources SET id=?1", [local.id.as_bytes()])?;
            Ok(())
        })
        .unwrap();
    let decision = Some(ImportDecision::TakeIncoming);
    let job = Uuid::new_v4();
    let preceding = open_package(&package.path, &CodecRegistry::default())
        .unwrap()
        .records
        .len();
    let point = "import.after_item_result";
    let hit = NonZeroUsize::new(preceding + 1).unwrap();
    let (result, visits) =
        with_breakpoints(&[(point, hit)], || package.apply(&target, job, decision)).unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(visits[point], hit.get());
    assert_eq!(
        package
            .codec
            .loads
            .lock()
            .unwrap()
            .iter()
            .map(Vec::len)
            .collect::<Vec<_>>(),
        [2]
    );
    reopen(&mut target);
    assert_eq!(rows(&target), std::slice::from_ref(&local));
    assert_eq!(items(&target, job).len(), preceding);
    let committed_parent = head(&target, package.doc);
    let committed_revisions = revision_count(&target, package.doc);
    assert_eq!(committed_parent.1, package.incoming_key);
    let cancel = Arc::new(AtomicBool::new(false));
    *package.codec.cancel_after_verify.lock().unwrap() = Some(Arc::clone(&cancel));
    let codecs = package.readers();
    let staged = stage_import_package(target.vault(), &package.path, job, &codecs).unwrap();
    let interrupted = vault_import_with_cancel(
        target.vault(),
        staged,
        &codecs,
        &package.request(decision),
        &cancel,
    )
    .unwrap_err();
    assert_eq!(interrupted.code, "op.cancelled");
    assert_eq!(items(&target, job).len(), preceding + 2);
    assert_eq!(head(&target, package.doc), committed_parent);
    package.assert_incoming(&target, &local);

    reopen(&mut target);
    let loaded_batches = package.codec.loads.lock().unwrap().len();
    let final_result = package.apply(&target, job, decision).unwrap();
    assert_eq!(package.codec.loads.lock().unwrap().len(), loaded_batches);
    assert_eq!(head(&target, package.doc), committed_parent);
    assert_eq!(revision_count(&target, package.doc), committed_revisions);
    let uninterrupted_job = Uuid::new_v4();
    package
        .apply(&uninterrupted, uninterrupted_job, decision)
        .unwrap();
    assert_eq!(rows(&target), rows(&uninterrupted));
    let completed = receipt(&target, job);
    assert_eq!(completed.0, 1);
    assert_eq!(completed, receipt(&uninterrupted, uninterrupted_job));
    assert_eq!(final_result.status.receipt, Some(completed.1));
    package.assert_incoming(&target, &local);
}

// Điều kiện duyệt P-A45: Yêu cầu lấy gói không giải được xung đột siêu dữ liệu của Doc.
#[test]
fn does_not_load_children_when_parent_take_incoming_is_unresolved() {
    let package = Package::new();
    let (target, local) = package.target(true, false);
    target
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET count_rule='chars' WHERE doc_id=?1",
                [package.doc.doc_id.0.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let result = package
        .apply(&target, Uuid::new_v4(), Some(ImportDecision::TakeIncoming))
        .unwrap();
    assert!(package.codec.loads.lock().unwrap().is_empty());
    assert_eq!(rows(&target), [local]);
    assert_parent_result(&package, &result, "conflict.state");
    let expected_key = format!("doc:{}", package.doc.doc_id.0);
    let report = result.status.receipt.unwrap();
    let unresolved = report["unresolved_items"].as_array().unwrap();
    assert_eq!(
        unresolved
            .iter()
            .filter(|item| item["item_key"] == expected_key)
            .count(),
        1
    );
    assert!(unresolved.iter().all(|item| {
        !item["item_key"]
            .as_str()
            .unwrap()
            .starts_with("test_sources:")
    }));
}

// Nghiệm thu P-A45 ca 1, R1: Chỉ tham chiếu phiên bản làm việc đi theo đầu đã nhận.
#[test]
fn working_version_on_take_incoming_uses_the_local_destination() {
    let package = Package::with_cross_version();
    let (target, local) = package.target(true, false);
    let decision = Some(ImportDecision::TakeIncoming);
    let job = Uuid::new_v4();
    let before = revision_count(&target, package.doc);
    let result = package.apply(&target, job, decision).unwrap();
    package.assert_incoming(&target, &local);
    assert_eq!(revision_count(&target, package.doc), before + 1);
    assert_parent_result(&package, &result, "take_incoming");
    assert_eq!(receipt(&target, job).0, 1);

    let head_after = head(&target, package.doc);
    let replay = package.apply(&target, job, decision).unwrap();
    assert_eq!(replay.status.receipt, result.status.receipt);
    assert_eq!(head(&target, package.doc), head_after);
    assert_eq!(revision_count(&target, package.doc), before + 1);
    package.assert_incoming(&target, &local);
}

fn revision_count(target: &Fixture, doc: DocTarget) -> i64 {
    target
        .vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM doc_revisions WHERE doc_id=?1",
                [doc.doc_id.0.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

#[path = "same_parent.rs"]
mod same_parent;

// Nghiệm thu P-A64 ca 4: cùng một Chương có và không có mốc phiên ở nguồn.
#[test]
fn preview_text_with_session_checkpoint() {
    let package = Package::new();
    let story = package.codec.records[0].source_id;
    for checkpoint in [false, true] {
        if checkpoint {
            package.source.vault().write(DbFile::Workspace,|tx|{
                tx.execute("INSERT INTO doc_checkpoints (checkpoint_id,doc_id,revision_id,checkpoint_kind,created_utc_ms)
                    SELECT randomblob(16),doc_id,working_revision_id,'session_end',5 FROM doc_heads WHERE doc_id=?1",[package.doc.doc_id.0.as_bytes()])?;
                Ok(())
            }).unwrap();
        }
        let path = capture(&package.source, story, &CodecRegistry::default());
        for keep in [true, false] {
            let (target, _) = package.target(true, false);
            let p = basic_preview(&target, &path).unwrap();
            assert_eq!(p.items.len(), 1, "{:?}", p.items);
            let chapter = &p.items[0];
            assert_eq!(chapter.kind, "chapter");
            assert!(chapter.local_utc_ms.is_some() && chapter.incoming_utc_ms.is_some());
            assert!(chapter.take_incoming_allowed);

            let req = ImportRequest {
                decisions: keep
                    .then_some((chapter.id, ImportDecision::KeepLocal))
                    .into_iter()
                    .collect(),
                allow_partial: false,
            };
            let result = receive(
                &target,
                &path,
                Uuid::new_v4(),
                &RestoreCodecRegistry::default(),
                &req,
            )
            .unwrap();
            let report = result.status.receipt.unwrap();
            let pending = report["unresolved_items"].as_array().unwrap();
            assert_eq!(pending.is_empty(), keep);
            if !keep {
                let key = format!(
                    "doc_head:{}",
                    json!({"context_id":package.doc.context_id.0,"doc_id":package.doc.doc_id.0})
                );
                assert!(pending.iter().any(|i| i["item_key"] == key), "{pending:?}");
            }
        }
    }
}
