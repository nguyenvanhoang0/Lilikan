//! Nghiệm thu P-M35 qua bộ tệp và giao dịch thật.
use super::*;
use crate::foundation::{
    n1_vault::{
        import::{
            ImportDecision, ImportLoadContext, ImportRequest, stage_import_package, vault_import,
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
        let f = Fixture::new();
        f.vault.write(DbFile::Workspace,|tx|{
 tx.execute("INSERT INTO vault_info(singleton,vault_id,format_version,created_utc_ms,created_app_version) SELECT 1,?1,user_version,1,?2 FROM pragma_user_version",params![Uuid::new_v4().as_bytes(),env!("CARGO_PKG_VERSION")])?;
 Ok(())}).unwrap();
        let key = f.timeline();
        let scene = f.scene(key, "first");
        let arc = create_arc(&f.vault, f.context, OpId::new(), "arc", None).unwrap();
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
            dir: TempDir::new(),
            key,
            scene,
            arc,
        }
    }
    fn write<T>(&self, run: impl FnOnce(&Transaction) -> Result<T>) -> T {
        self.f.vault.write(DbFile::Workspace, run).unwrap()
    }
    fn capture(&self, codec: &dyn PackageCodec) -> PathBuf {
        let mut codecs = CodecRegistry::default();
        codecs.register(codec).unwrap();
        capture_package(
            &self.f.vault,
            &CaptureRequest {
                destination: &self.dir.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Story(self.f.story.0),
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
        let folder = self.dir.0.join(Uuid::new_v4().to_string());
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
        self.write(|tx|{
 let create=|role|anchor::create(tx,target,role,"m04_tl",&parts::region(rev,1,8),NOW);
 let a=create("prose")?;let b=create("outline")?;let p=Uuid::new_v4();
 tx.execute("INSERT INTO tl_scene_parts(context_id,scene_part_id,scene_id,part_order,description,prose_anchor_id,prose_binding_no,outline_anchor_id,outline_binding_no) VALUES(?1,?2,?3,1,'note',?4,1,?5,1)",params![self.f.context.to_bytes(),p.as_bytes(),self.scene.as_bytes(),a.as_bytes(),b.as_bytes()])?;
 Ok((p,a,b,target.doc_id.0))})
    }
    fn mention(&self, chapter: Option<Uuid>, anchor: Option<Uuid>) -> Uuid {
        self.write(|tx|{let id=Uuid::new_v4();
 tx.execute("INSERT INTO tl_mentions(mention_id,context_id,subject_id,subject_kind,mention_code,chapter_id,scene_id,anchor_id,binding_no) VALUES(?1,?2,?3,'tl_scene','present',?4,?5,?6,CASE WHEN ?6 IS NOT NULL THEN 1 END)",params![id.as_bytes(),self.f.context.to_bytes(),self.scene.as_bytes(),chapter.map(Uuid::into_bytes),chapter.is_none().then_some(self.scene.into_bytes()),anchor.map(Uuid::into_bytes)])?;Ok(id)})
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
    let id = create_arc(&c.f.vault, c.f.context, OpId::new(), "other", None).unwrap();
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
    let p = c.package();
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
    import(&d.vault, &p, &[]);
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
    dest.write(DbFile::Workspace,|tx|{tx.execute("INSERT INTO tl_arcs(context_id,arc_id,title) VALUES(?1,?2,'local') ON CONFLICT(context_id,arc_id) DO UPDATE SET title=excluded.title",params![c.f.context.to_bytes(),c.arc.as_bytes()])?;Ok(())}).unwrap();
    import(&dest, &p, &[(c.f.story.0, ImportDecision::KeepLocal)]);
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
            "SELECT count(*) FROM tl_arc_members JOIN tl_arcs USING(arc_id,context_id) WHERE chapter_id IS NOT NULL"
        ),
        1
    );
    assert_eq!(count(&v, "SELECT count(*) FROM tl_mentions"), 1);
}
// Nghiệm thu P-M35 ca 9–9d. Gói đầu tạo kho đích trước khi cảnh thứ hai xuất hiện.
fn reconcile(mode: &str) {
    let c = Case::new();
    let (t, _, rev) = parts::doc(&c.f, c.f.context);
    let chapter = c.f.chapter(None);
    c.write(|tx|{
        tx.execute("DELETE FROM doc_placements WHERE context_id=?1 AND doc_id=?2",params![c.f.context.to_bytes(),t.doc_id.to_bytes()])?;
        tx.execute("INSERT INTO chapter_docs(context_id,chapter_id,doc_id,role_code) VALUES(?1,?2,?3,'part')",params![c.f.context.to_bytes(),chapter.to_bytes(),t.doc_id.to_bytes()])?;
        Ok(())
    });
    let create =
        |role| c.write(|tx| anchor::create(tx, t, role, "m04_tl", &parts::region(rev, 0, 4), NOW));
    let b = create("outline");
    let existing = (mode != "missing").then(|| create("prose"));
    let dest = c.roundtrip();
    let a = existing.unwrap_or_else(|| create("prose"));
    let scene = c.f.scene(c.key, "incoming");
    let part = Uuid::new_v4();
    c.write(|tx|{
 let binding=anchor::relink(tx,a,"m04_tl",&parts::region(rev,2,6),anchor::Attachment::Relinked,NOW)?;
 tx.execute("INSERT INTO tl_scene_parts(context_id,scene_part_id,scene_id,part_order,description,prose_anchor_id,prose_binding_no,outline_anchor_id,outline_binding_no) VALUES(?1,?2,?3,1,'keep',?4,?5,?6,1)",params![c.f.context.to_bytes(),part.as_bytes(),scene.as_bytes(),a.as_bytes(),binding,b.as_bytes()])?;Ok(())});
    use crate::foundation::n3_editor::{EdDocOpenReq, EdDocSaveReq, Editor, SaveKind};
    let e = Editor::new(dest.clone());
    let pane = "local";
    let open = e
        .ed_doc_open(EdDocOpenReq {
            target: t,
            pane_id: pane.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    let token = e.acquire_edit_rights(t, pane).unwrap();
    e.ed_doc_save(EdDocSaveReq{op_id:OpId::new(),target:t,pane_id:pane.into(),edit_token:token,expected_rev:open.revision_id,save_kind:SaveKind::Manual,content:json!({"type":"doc","content":[{"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"local content"}]}]})}).unwrap();
    e.release_edit_rights(token).unwrap();
    dest.write(DbFile::Workspace, |tx| {
        if mode == "lost" {
            tx.execute(
                "UPDATE anchor_revisions SET attachment_code='lost' WHERE anchor_id=?1",
                [a.as_bytes()],
            )?;
        }
        Ok(())
    })
    .unwrap();
    let p = c.package();
    let decisions = [
        (chapter.0, ImportDecision::KeepLocal),
        (c.f.story.0, ImportDecision::KeepLocal),
    ];
    let empty = matches!(mode, "lost" | "missing");
    for i in 0..2 {
        import(&dest, &p, &decisions);
        dest.write(DbFile::Workspace,|tx|{
 let list=super::super::parts::list(tx,c.f.context,scene)?;assert_eq!(list.len(),1);
 assert_eq!(list[0].description.as_deref(),Some("keep"));assert_eq!(list[0].outline,Some((b,1)));assert_eq!(list[0].prose,(!empty).then_some((a,1)));
 if empty{
 assert_eq!(tx.query_row("SELECT count(*) FROM review_queue WHERE item_kind='anchor_relink' AND dedupe_key=?1 AND target_id=?2 AND state=?3",params![format!("anchor:{a}"),scene.as_bytes(),if i==0{"open"}else{"done"}],|r|r.get::<_,i64>(0))?,1);
 tx.execute("UPDATE review_queue SET state='done',resolved_utc_ms=9 WHERE item_kind='anchor_relink'",[])?;
 }else{
 assert_eq!(tx.query_row("SELECT count(*) FROM tl_anchor_issues WHERE original_anchor_id=?1 AND original_binding_no=1 AND scene_part_id=?2 AND anchor_role='prose' AND (resolved_utc_ms IS NOT NULL)=?3",params![a.as_bytes(),part.as_bytes(),mode=="resolved"&&i==1],|r|r.get::<_,i64>(0))?,1);
 assert_eq!(tx.query_row("SELECT count(*) FROM anchor_revisions WHERE attachment_code='lost' AND anchor_id=?1",[a.as_bytes()],|r|r.get::<_,i64>(0))?,1);
 if mode=="resolved"{tx.execute("UPDATE tl_anchor_issues SET resolution_code='unlink',resolved_utc_ms=9",[])?;}
 }
 Ok(())}).unwrap();
        if mode == "once" {
            break;
        }
    }
}
#[test]
fn kept_doc() {
    reconcile("once")
}
#[test]
fn absent_anchor() {
    reconcile("missing")
}
#[test]
fn lost_only() {
    reconcile("lost")
}
#[test]
fn repeat_import() {
    reconcile("again")
}
#[test]
fn resolved_issue() {
    reconcile("resolved")
}
// Nghiệm thu P-M35 ca 5d.
fn endpoint(purged: bool) {
    let c = Case::new();
    let other = create_story(&c.f.vault).0;
    let id = Uuid::new_v4();
    c.write(|tx|{create_object(tx,id,"wiki_profile",Some(other.0),NOW)?;
 if purged{tx.execute("UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1",[id.as_bytes()])?;}
 tx.execute("INSERT INTO tl_lanes(context_id,lane_id,lane_kind,name,subject_id,subject_kind) VALUES(?1,?2,'pov','lane',?3,'wiki_profile')",params![c.f.context.to_bytes(),Uuid::new_v4().as_bytes(),id.as_bytes()])?;Ok(())});
    let v = c.roundtrip();
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM tl_lanes JOIN objects ON subject_id=object_id WHERE presence='outside_package'"
        ),
        1
    );
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM objects WHERE lifecycle='purged_stub'"
        ),
        i64::from(purged)
    );
    assert_eq!(
        count(
            &v,
            "SELECT count(*) FROM review_queue WHERE item_kind IN ('wiki_ref_outside_package','wiki_ref_purged')"
        ),
        1
    );
}
#[test]
fn outside() {
    endpoint(false)
}
#[test]
fn purged() {
    endpoint(true)
}
// Nghiệm thu P-M35 ca kề 5. Copy một Doc có neo mà phần cảnh mới trỏ tới.
#[test]
fn copy_nested() {
    let c = Case::new();
    let (t, _, rev) = parts::doc(&c.f, c.f.context);
    let a = c.write(|tx| anchor::create(tx, t, "prose", "m04_tl", &parts::region(rev, 0, 4), NOW));
    let dest = c.roundtrip();
    let scene = c.f.scene(c.key, "copy");
    c.write(|tx|{tx.execute("INSERT INTO tl_scene_parts(context_id,scene_part_id,scene_id,part_order,prose_anchor_id,prose_binding_no) VALUES(?1,?2,?3,1,?4,1)",params![c.f.context.to_bytes(),Uuid::new_v4().as_bytes(),scene.as_bytes(),a.as_bytes()])?;Ok(())});
    dest.write(DbFile::Workspace, |tx| {
        tx.execute(
            "UPDATE docs SET title='local' WHERE doc_id=?1",
            [t.doc_id.to_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    import(
        &dest,
        &c.package(),
        &[
            (t.doc_id.0, ImportDecision::Copy),
            (c.f.story.0, ImportDecision::KeepLocal),
        ],
    );
    dest.write(DbFile::Workspace,|tx|{assert_eq!(tx.query_row("SELECT count(*) FROM tl_scene_parts p JOIN text_anchors a ON a.anchor_id=p.prose_anchor_id WHERE a.anchor_id<>?1 AND a.doc_id<>?2 AND scene_id=?3",params![a.as_bytes(),t.doc_id.to_bytes(),scene.as_bytes()],|r|r.get::<_,i64>(0))?,1);Ok(())}).unwrap();
}
// Nghiệm thu P-M35 ca 5d. Đóng vai codec Wiki ở biên đăng ký.
struct Shared(Uuid);
impl PackageCodec for Shared {
    fn name(&self) -> &str {
        "m02_wiki"
    }
    fn capture(&self, _: &Connection, s: &PackageSelection) -> Result<ModuleRecords> {
        assert!(s.contains_object(self.0));
        Ok(ModuleRecords {
            records: vec![json!({"kind":"wiki_profile","codec_version":1,"id":self.0})],
            ..Default::default()
        })
    }
}
#[test]
fn library_subject() {
    let c = Case::new();
    let id = Uuid::new_v4();
    c.write(|tx|{let scope=tx.query_row("SELECT scope_id FROM scopes WHERE scope_kind='library'",[],|r|r.get(0).map(Uuid::from_bytes))?;
 create_object(tx,id,"wiki_profile",Some(scope),NOW)?;
 crate::foundation::n2_library::shared_refs::add_shared_ref(tx,c.f.story.0,id,"wiki_profile",NOW)?;
 tx.execute("INSERT INTO tl_lanes(context_id,lane_id,lane_kind,name,subject_id,subject_kind) VALUES(?1,?2,'pov','lane',?3,'wiki_profile')",params![c.f.context.to_bytes(),Uuid::new_v4().as_bytes(),id.as_bytes()])?;Ok(())});
    let mut codecs = CodecRegistry::default();
    let wiki = Shared(id);
    codecs.register(&wiki).unwrap();
    codecs.register(&TimelineCodec).unwrap();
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
    .unwrap();
    let rows = open_package(&p.directory, &codecs).unwrap().records;
    assert!(
        rows.iter()
            .any(|v| v["kind"] == "scope_shared_ref" && v["object_id"] == json!(id))
    );
    assert!(
        rows.iter()
            .any(|v| v["kind"] == "wiki_profile" && v["id"] == json!(id))
    );
    let lane = rows.iter().find(|v| v["kind"] == "tl_lane").unwrap();
    assert_eq!(lane["subject_id"], json!(id));
    assert!(
        PackageCodec::reference_targets(&TimelineCodec, lane)
            .contains(&("subject_id", "wiki_profile"))
    );
}
