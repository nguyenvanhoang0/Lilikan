//! Nghiệm thu P-M35 qua bộ tệp và giao dịch thật.
use super::*;
use crate::foundation::{
    n1_vault::{
        import::{
            ImportComparison, ImportDecision, ImportLoadContext, ImportRequest,
            stage_import_package, vault_import,
        },
        object_registry::create_object,
        package::*,
        rebuild::*,
    },
    n3_editor::anchor,
};
use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, AppError>;
struct Destination(PathBuf, Uuid);
impl RestoreRegistry for Destination {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>> {
        Ok(None)
    }
    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration> {
        Ok(RestoreRegistration::Reserved(self.1))
    }
    fn publish(&self, w: VerifiedWorkspace<'_>) -> Result<()> {
        Ok(fs::rename(w.directory(), &self.0)?)
    }
}
struct Case {
    f: Fixture,
    dir: TempDir,
    key: TimelineKey,
    scene: Uuid,
    arc: Uuid,
}
impl Case {
    fn new() -> Self {
        Self::before_timeline(|_, _| {})
    }
    fn before_timeline(snapshot: impl FnOnce(&Fixture, &TempDir)) -> Self {
        let f = Fixture::new();
        f.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO vault_info(singleton, vault_id, format_version, created_utc_ms,
      created_app_version) SELECT 1, ?1, user_version, 1, ?2 FROM
      pragma_user_version",
                    params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
                )?;
                Ok(())
            })
            .unwrap();
        let dir = TempDir::new();
        snapshot(&f, &dir);
        let key = f.timeline();
        let scene = f.scene(key, "first");
        let arc = create_arc(&f.vault, f.context, OpId::new(), "arc", None, NOW).unwrap();
        add_arc_member(
            &f.vault,
            f.context,
            arc,
            OpId::new(),
            ArcTarget::Scene(scene),
        )
        .unwrap();
        Self {
            f,
            dir,
            key,
            scene,
            arc,
        }
    }
    fn write<T>(&self, run: impl FnOnce(&Transaction) -> Result<T>) -> T {
        self.f.vault.write(DbFile::Workspace, run).unwrap()
    }
    fn capture(&self, codec: &dyn PackageCodec) -> PathBuf {
        Self::capture_from(&self.f, &self.dir, codec)
    }
    fn capture_from(f: &Fixture, dir: &TempDir, codec: &dyn PackageCodec) -> PathBuf {
        let mut codecs = CodecRegistry::default();
        codecs.register(codec).unwrap();
        capture_package(
            &f.vault,
            &CaptureRequest {
                destination: &dir.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Story(f.story.0),
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &codecs,
            || false,
        )
        .unwrap()
        .directory
    }
    fn package(&self) -> PathBuf {
        self.capture(&TimelineCodec)
    }
    fn restore(&self, path: &Path) -> Result<Vault> {
        self.restore_at(path, &self.dir.0.join(Uuid::new_v4().to_string()))
    }
    fn restore_at(&self, path: &Path, root: &Path) -> Result<Vault> {
        let folder = root.to_path_buf();
        fs::create_dir(&folder)?;
        let dest = Destination(folder.join("workspace"), Uuid::new_v4());
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id: Uuid::new_v4(),
                package_directory: path,
                vault_folder: &folder,
                staging_root: &self.dir.0.join("staging"),
            },
            &readers(),
            &dest,
        )?;
        Vault::open(&dest.0)
    }
    fn roundtrip(&self) -> Vault {
        self.restore(&self.package()).unwrap()
    }
    fn anchors(&self) -> (Uuid, Uuid, Uuid, Uuid) {
        let (target, _, rev) = parts::doc(&self.f, self.f.context);
        self.write(|tx| {
            let create =
                |role| anchor::create(tx, target, role, "m04_tl", &parts::region(rev, 1, 8), NOW);
            let a = create("prose")?;
            let b = create("outline")?;
            let p = Uuid::new_v4();
            tx.execute(
                "INSERT INTO tl_scene_parts(context_id, scene_part_id, scene_id, part_order,
      description, prose_anchor_id, prose_binding_no, outline_anchor_id,
      outline_binding_no) VALUES(?1, ?2, ?3, 1, 'note', ?4, 1, ?5, 1)",
                params![
                    self.f.context.to_bytes(),
                    p.as_bytes(),
                    self.scene.as_bytes(),
                    a.as_bytes(),
                    b.as_bytes()
                ],
            )?;
            Ok((p, a, b, target.doc_id.0))
        })
    }
    fn mention(&self, chapter: Option<Uuid>, anchor: Option<Uuid>) -> Uuid {
        self.write(|tx| {
            let id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO tl_mentions(mention_id, context_id, subject_id, subject_kind,
      mention_code, chapter_id, scene_id, anchor_id, binding_no) VALUES(?1, ?2, ?3,
      'tl_scene', 'present', ?4, ?5, ?6, CASE WHEN ?6 IS NOT NULL THEN 1 END)",
                params![
                    id.as_bytes(),
                    self.f.context.to_bytes(),
                    self.scene.as_bytes(),
                    chapter.map(Uuid::into_bytes),
                    chapter.is_none().then_some(self.scene.into_bytes()),
                    anchor.map(Uuid::into_bytes)
                ],
            )?;
            Ok(id)
        })
    }
}
fn readers() -> RestoreCodecRegistry<'static> {
    let mut r = RestoreCodecRegistry::default();
    r.register(&TimelineCodec).unwrap();
    r
}
fn import(v: &Vault, p: &Path, d: &[(Uuid, ImportDecision)]) {
    let r = readers();
    let staged = stage_import_package(v, p, Uuid::new_v4(), &r).unwrap();
    vault_import(
        v,
        staged,
        &r,
        &ImportRequest {
            decisions: d.iter().copied().collect(),
            allow_partial: false,
        },
    )
    .unwrap();
}
fn count(v: &Vault, sql: &str) -> i64 {
    v.write(DbFile::Workspace, |tx| {
        Ok(tx.query_row(sql, [], |r| r.get(0))?)
    })
    .unwrap()
}
fn read(p: &Path) -> Result<VerifiedPackage> {
    let mut r = CodecRegistry::default();
    r.register(&TimelineCodec)?;
    open_package(p, &r)
}
// Gói cố tình sai vẫn cần kê khai và hash đúng. Chỉ kiểm bằng codec thật khi đọc.
struct Wire(Vec<Value>);
impl PackageCodec for Wire {
    fn name(&self) -> &str {
        "m04_tl"
    }
    fn capture(&self, _: &Connection, _: &PackageSelection) -> Result<ModuleRecords> {
        Ok(ModuleRecords {
            records: self.0.clone(),
            ..Default::default()
        })
    }
}
fn records(c: &Case) -> Vec<Value> {
    read(&c.package())
        .unwrap()
        .records
        .into_iter()
        .filter(|r| r["kind"].as_str().unwrap().starts_with("tl_"))
        .collect()
}
fn row<'a>(rows: &'a mut [Value], kind: &str) -> &'a mut Value {
    rows.iter_mut().find(|r| r["kind"] == kind).unwrap()
}

// Nghiệm thu P-M35 ca 1.
#[test]
fn three_scenes() {
    let c = Case::new();
    let vol = c.f.volume();
    let second = c.f.scene(c.key, "second");
    let third = c.f.scene(c.key, "third");
    c.write(|tx| {
        tx.execute(
            "UPDATE tl_scenes SET volume_id=?1 WHERE scene_id<>?2",
            params![vol.to_bytes(), third.as_bytes()],
        )?;
        Ok(())
    });
    let v = c.roundtrip();
    assert_eq!(read_timeline(&v, c.key).unwrap(), c.f.view(c.key));
    assert_ne!(second, third);
    assert_eq!(count(&v, "SELECT count(*) FROM tl_scenes"), 3);
}
// Nghiệm thu P-M35 ca 2.
#[test]
fn disabled() {
    let c = Case::new();
    cfg_module_set(
        &c.f.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(c.f.story),
            change: ModuleChange::Module {
                module_code: "m04_tl".into(),
                level: ModuleLevel::Off.into(),
            },
        },
        NOW,
    )
    .unwrap();
    assert_eq!(count(&c.roundtrip(), "SELECT count(*) FROM tl_scenes"), 1);
}
// Nghiệm thu P-M35 ca 3.
#[test]
fn two_arcs() {
    let c = Case::new();
    let id = create_arc(&c.f.vault, c.f.context, OpId::new(), "other", None, NOW).unwrap();
    add_arc_member(
        &c.f.vault,
        c.f.context,
        id,
        OpId::new(),
        ArcTarget::Scene(c.scene),
    )
    .unwrap();
    assert_eq!(
        count(
            &c.roundtrip(),
            "SELECT count(distinct arc_id) FROM tl_arc_members"
        ),
        2
    );
}
// Nghiệm thu P-M35 ca 4.
#[test]
fn missing_volume() {
    let c = Case::new();
    let mut rows = records(&c);
    row(&mut rows, "tl_scene")["outside_volume_id"] = json!(Uuid::new_v4());
    assert_eq!(
        count(
            &c.restore(&c.capture(&Wire(rows))).unwrap(),
            "SELECT count(*) FROM tl_scenes WHERE volume_id IS NULL"
        ),
        1
    );
}
// Nghiệm thu P-M35 ca 5.
#[test]
fn dependencies() {
    let c = Case::new();
    let (_, a, b, d) = c.anchors();
    let (t, _, rev) = parts::doc(&c.f, c.f.context);
    let m = c.write(|tx| anchor::create(tx, t, "prose", "m04_tl", &parts::region(rev, 0, 2), NOW));
    c.mention(None, Some(m));
    let p = c.capture(&Docs([d, t.doc_id.0]));
    let r = read(&p).unwrap();
    for doc in [d, t.doc_id.0] {
        assert!(
            r.records
                .iter()
                .any(|x| x["kind"] == "doc" && x["id"] == json!(doc))
        )
    }
    let v = c.restore(&p).unwrap();
    v.write(DbFile::Workspace, |tx| {
        let part = &super::super::parts::list(tx, c.f.context, c.scene)?[0];
        assert_eq!((part.prose, part.outline), (Some((a, 1)), Some((b, 1))));
        Ok(())
    })
    .unwrap();
}
// Nghiệm thu P-M35 ca 5b và 6. Ghi lại bằng N1 để tính hash và kê khai thật.
fn invalid_record(field: &str) {
    let c = Case::new();
    c.anchors();
    let mut rows = records(&c);
    let scene = row(&mut rows, "tl_scene");
    if field == "title" {
        scene[field] = json!(false)
    } else {
        scene["parts"][0][field] = json!(Uuid::new_v4())
    }
    let p = c.capture(&Wire(rows));
    let err = read(&p).err().unwrap();
    assert_eq!(err.code, "io.unreadable");
    assert!(err.detail.as_deref().unwrap().contains(field), "{err:?}");
    assert_eq!(c.restore(&p).err().unwrap().code, "io.unreadable");
}
#[test]
fn missing_anchor() {
    invalid_record("prose_anchor_id")
}
#[test]
fn bad_field() {
    invalid_record("title")
}
// Nghiệm thu P-M35 ca 5c.
#[test]
fn issue_and_mention() {
    let c = Case::new();
    let (p, _, _, _) = c.anchors();
    c.mention(None, None);
    use super::super::parts::{PartKey, Problem, Role, report};
    c.write(|tx| {
        report(
            tx,
            PartKey {
                context_id: c.f.context,
                part_id: p,
            },
            Role::Prose,
            Problem::Lost,
            NOW,
        )
    });
    let v = c.roundtrip();
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM tl_anchor_issues CROSS JOIN tl_mentions WHERE issue_code='lost'"
        ),
        1
    );
}
// Nghiệm thu P-M35 ca 7. Đổi dòng sổ sau kiểm gói để thực sự vào load.
struct Collision;
impl RestoreCodec for Collision {
    fn anchor_bindings(
        &self,
        row: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        RestoreCodec::anchor_bindings(&TimelineCodec, row)
    }

    fn matches_existing(&self, db: &Connection, v: &Value) -> Result<ImportComparison> {
        TimelineCodec.matches_existing(db, v)
    }
    fn external_objects(&self, row: &Value) -> Result<Vec<ExternalObject>> {
        TimelineCodec.external_objects(row)
    }

    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        RestoreCodec::reference_targets(&TimelineCodec, row)
    }

    fn import_parent(&self, v: &Value) -> Option<(&'static str, &'static str)> {
        TimelineCodec.import_parent(v)
    }

    fn name(&self) -> &str {
        "m04_tl"
    }
    fn validate(&self, v: &Value) -> Result<()> {
        RestoreCodec::validate(&TimelineCodec, v)
    }
    fn load(&self, tx: &Transaction, rows: &[Value]) -> Result<()> {
        let mut scenes = rows.iter().filter(|r| r["kind"] == "tl_scene");
        let first = serde_json::from_value::<Uuid>(scenes.next().unwrap()["id"].clone()).unwrap();
        let second = serde_json::from_value::<Uuid>(scenes.next().unwrap()["id"].clone()).unwrap();
        if tx.execute(
            "UPDATE objects SET kind='chapter' WHERE object_id=?1",
            [second.as_bytes()],
        )? == 0
        {
            create_object(tx, second, "chapter", None, NOW)?;
        }
        let result = TimelineCodec.load(tx, rows);
        assert_eq!(
            tx.query_row(
                "SELECT count(*) FROM tl_scenes WHERE scene_id=?1",
                [first.as_bytes()],
                |r| r.get::<_, i64>(0)
            )?,
            1
        );
        assert_eq!(result.as_ref().unwrap_err().code, "db.integrity");
        result
    }
    fn verify(&self, _: &Connection, _: &[Value]) -> Result<()> {
        unreachable!()
    }
}
#[test]
fn ledger_rollback() {
    let c = Case::new();
    c.f.scene(c.key, "other");
    let p = c.package();
    // Lỗi phải cuộn lui cả cảnh đầu, không chỉ ngăn công bố kho.
    let incoming: Vec<_> = records(&c)
        .into_iter()
        .filter(|r| r["kind"] == "tl_scene")
        .collect();
    let result = c.f.vault.write(DbFile::Workspace, |tx| {
        tx.execute("DELETE FROM tl_arc_members", [])?;
        tx.execute("DELETE FROM tl_scenes", [])?;
        Collision.load(tx, &incoming)
    });
    assert_eq!(result.unwrap_err().code, "db.integrity");
    assert_eq!(count(&c.f.vault, "SELECT count(*) FROM tl_scenes"), 2);
    assert_eq!(count(&c.f.vault, "SELECT count(*) FROM tl_arc_members"), 1);
    let mut r = RestoreCodecRegistry::default();
    r.register(&Collision).unwrap();
    let folder = c.dir.0.join("empty");
    fs::create_dir(&folder).unwrap();
    let dest = Destination(folder.join("workspace"), Uuid::new_v4());
    let err = vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: &p,
            vault_folder: &folder,
            staging_root: &c.dir.0.join("staging"),
        },
        &r,
        &dest,
    )
    .err()
    .unwrap();
    assert_eq!(err.code, "io.unreadable");
    assert!(!dest.0.exists());
}
// Nghiệm thu P-M35 ca 8.
#[test]
fn scene_first() {
    let c = Case::new();
    let p = c.package();
    let rows = read(&p).unwrap().records;
    let pos = |kind: &str| rows.iter().position(|r| r["kind"] == kind).unwrap();
    assert!(pos("tl_scene") < pos("tl_timeline"));
    let target = Case::new();
    let d = &target.f;
    let mut registry = RestoreCodecRegistry::default();
    registry.register(&Order).unwrap();
    let staged = stage_import_package(&d.vault, &p, Uuid::new_v4(), &registry).unwrap();
    vault_import(&d.vault, staged, &registry, &ImportRequest::default()).unwrap();
    assert_eq!(
        count(
            &d.vault,
            "SELECT count(*) FROM tl_scenes JOIN tl_timelines USING(context_id,timeline_id)"
        ),
        2
    );
}
// Nghiệm thu P-M35 ca 15.
#[test]
fn local_arc() {
    let c = Case::new();
    let dest = c.roundtrip();
    c.f.scene(c.key, "incoming");
    let p = c.package();
    dest.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO tl_arcs(context_id, arc_id, title) VALUES(?1, ?2, 'local') ON
         CONFLICT(context_id, arc_id) DO UPDATE SET title=excluded.title",
            params![c.f.context.to_bytes(), c.arc.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    let keep = [c.f.story.0, c.arc].map(|id| (id, ImportDecision::KeepLocal));
    import(&dest, &p, &keep);
    assert_eq!(
        count(&dest, "SELECT count(*) FROM tl_arcs WHERE title='local'"),
        1
    );
    assert_eq!(count(&dest, "SELECT count(*) FROM tl_scenes"), 2);
}
// Nghiệm thu P-M35 ca 16.
#[test]
fn local_builtin() {
    let c = Case::new();
    let rows = records(&c);
    let types: Vec<_> = rows
        .into_iter()
        .filter(|r| r["kind"] == "tl_scene_type")
        .collect();
    let total = types.len() as i64;
    c.write(|tx| {
        tx.execute("UPDATE tl_scene_types SET name='local' WHERE builtin=1", [])?;
        tx.execute(
            "DELETE FROM tl_scene_types WHERE type_code=?1",
            [types[0]["type_code"].as_str().unwrap()],
        )?;
        TimelineCodec.load_import(tx, &types, &ImportLoadContext::default())?;
        assert!(RestoreCodec::verify(&TimelineCodec, tx, &types).is_ok());
        Ok(())
    });
    assert_eq!(
        count(
            &c.f.vault,
            "SELECT count(*) FROM tl_scene_types WHERE name<>'local'"
        ),
        1
    );
    assert_eq!(
        count(&c.f.vault, "SELECT count(*) FROM tl_scene_types"),
        total
    );
}
// Nghiệm thu P-M35 ca 9e.
#[test]
fn chapter_mention() {
    let c = Case::new();
    let ch = c.f.chapter(None).0;
    let id = c.mention(Some(ch), None);
    let v = c.roundtrip();
    v.write(DbFile::Workspace, |tx| {
        assert_eq!(
            tx.query_row(
                "SELECT mention_id FROM tl_mentions WHERE scene_id IS NULL AND chapter_id=?1",
                [ch.as_bytes()],
                |r| r.get::<_, [u8; 16]>(0)
            )?,
            id.into_bytes()
        );
        Ok(())
    })
    .unwrap();
}
// Nghiệm thu P-M35 ca 10.
#[test]
fn absent_chapter() {
    let c = Case::new();
    let chapter = c.f.chapter(None);
    c.mention(Some(chapter.0), None);
    add_arc_member(
        &c.f.vault,
        c.f.context,
        c.arc,
        OpId::new(),
        ArcTarget::Chapter(chapter),
    )
    .unwrap();
    let mut rows = records(&c);
    for kind in ["tl_arc_member", "tl_chapter_mention"] {
        let mut missing = rows
            .iter()
            .find(|r| r["kind"] == kind && !r["chapter_id"].is_null())
            .unwrap()
            .clone();
        missing["id"] = json!(Uuid::new_v4());
        missing["chapter_id"] = Value::Null;
        missing["outside_chapter_id"] = json!(Uuid::new_v4());
        rows.push(missing)
    }
    let v = c.restore(&c.capture(&Wire(rows))).unwrap();
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM tl_arc_members JOIN tl_arcs USING(arc_id, context_id)
                 WHERE chapter_id IS NOT NULL"
        ),
        1
    );
    assert_eq!(count(&v, "SELECT count(*) FROM tl_mentions"), 1);
}
mod archived;
mod arcs;
mod kept_doc;
mod reconcile;
mod subjects;
mod volume_undo;

// Quan sát phụ thuộc tại biên M4, vì N1 cũng chọn các Doc thuộc Truyện.
struct Docs([Uuid; 2]);
impl PackageCodec for Docs {
    fn anchor_bindings(
        &self,
        row: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        PackageCodec::anchor_bindings(&TimelineCodec, row)
    }

    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        PackageCodec::reference_targets(&TimelineCodec, row)
    }

    fn validate(&self, v: &Value) -> Result<()> {
        PackageCodec::validate(&TimelineCodec, v)
    }
    fn capture_parent(&self, v: &Value) -> Option<(&'static str, &'static str)> {
        TimelineCodec.capture_parent(v)
    }

    fn name(&self) -> &str {
        "m04_tl"
    }
    fn capture(&self, db: &Connection, s: &PackageSelection) -> Result<ModuleRecords> {
        let captured = TimelineCodec.capture(db, s)?;
        assert_eq!(captured.document_ids, self.0.into_iter().collect());
        Ok(captured)
    }
}

// Kiểm đúng lô N1 đưa vào load_import, trước khi M4 xếp lại.
struct Order;
impl RestoreCodec for Order {
    fn anchor_bindings(
        &self,
        row: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        RestoreCodec::anchor_bindings(&TimelineCodec, row)
    }

    fn matches_existing(&self, db: &Connection, v: &Value) -> Result<ImportComparison> {
        TimelineCodec.matches_existing(db, v)
    }
    fn external_objects(&self, row: &Value) -> Result<Vec<ExternalObject>> {
        TimelineCodec.external_objects(row)
    }

    fn name(&self) -> &str {
        "m04_tl"
    }
    fn validate(&self, row: &Value) -> Result<()> {
        RestoreCodec::validate(&TimelineCodec, row)
    }
    fn import_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        TimelineCodec.import_parent(row)
    }
    fn reference_targets(&self, row: &Value) -> &'static [(&'static str, &'static str)] {
        RestoreCodec::reference_targets(&TimelineCodec, row)
    }
    fn load(&self, _: &Transaction, _: &[Value]) -> Result<()> {
        unreachable!()
    }
    fn load_import(&self, tx: &Transaction, rows: &[Value], ctx: &ImportLoadContext) -> Result<()> {
        let pos = |kind: &str| rows.iter().position(|v| v["kind"] == kind).unwrap();
        assert!(pos("tl_scene") < pos("tl_timeline"));
        TimelineCodec.load_import(tx, rows, ctx)
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<()> {
        TimelineCodec.verify(db, rows)
    }
}
mod incoming;
mod round_one;
mod story_copy;
