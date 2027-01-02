//! Nghiệm thu P-M84: quan hệ đi qua sao lưu, dựng kho và nhập thật, cùng codec Wiki và Timeline.
#![cfg(test)]

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{error::AppError, id::*},
    foundation::{
        n1_vault::{import::*, package::*, rebuild::*, storage::*},
        n2_library::*,
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiPackageCodec, WikiReadProvider, lifecycle::*, profile::*},
        m03_rel::*,
        m04_tl::{TimelineCodec, commands::*},
    },
};
use rusqlite::{params, types::Value as Sql};
use serde_json::{Value, json};
use uuid::Uuid;

#[path = "relation_package/imports.rs"]
mod imports;
#[path = "relation_package/progress.rs"]
mod progress;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Destination(PathBuf);
impl RestoreRegistry for Destination {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        // Gói Toàn Thư viện giữ danh tính kho nguồn.
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap_or_else(Uuid::new_v4),
        ))
    }
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

fn capture_codecs(relations: &dyn PackageCodec) -> CodecRegistry<'_> {
    let mut codecs = CodecRegistry::default();
    for codec in [
        &WikiPackageCodec as &dyn PackageCodec,
        relations,
        &TimelineCodec,
    ] {
        codecs.register(codec).unwrap();
    }
    codecs
}

fn restore_codecs() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&RelationPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs
}

fn new_dir() -> Dir {
    let dir = Dir(std::env::temp_dir().join(format!("lilikan-p-m84-{}", Uuid::new_v4())));
    fs::create_dir(&dir.0).unwrap();
    dir
}

/// Kho trống có danh tính, đủ để nhập gói.
fn empty_vault(dir: &Dir) -> Vault {
    let v = Vault::open(dir.0.join("workspace")).unwrap();
    v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO vault_info(singleton,vault_id,format_version,created_utc_ms,
             created_app_version) SELECT 1,?1,user_version,1,?2 FROM pragma_user_version",
            params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
        )?;
        Ok(())
    })
    .unwrap();
    v
}

/// Mọi hàng của một câu truy vấn, dùng để so hai kho.
fn dump(v: &Vault, sql: &str) -> Vec<Vec<Sql>> {
    v.read(DbFile::Workspace, |db| {
        let mut statement = db.prepare(sql)?;
        let columns = statement.column_count();
        Ok(statement
            .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())?
            .collect::<rusqlite::Result<_>>()?)
    })
    .unwrap()
}

fn exec(v: &Vault, sql: &str, args: impl rusqlite::Params) -> usize {
    v.write(DbFile::Workspace, |tx| Ok(tx.execute(sql, args)?))
        .unwrap()
}

/// Dữ liệu của M3 kèm vòng đời, theo thứ tự ghi của khoảng.
fn relation_rows(v: &Vault) -> Vec<Vec<Vec<Sql>>> {
    [
        "SELECT t.*,lifecycle,archive_op_id FROM rel_types t JOIN objects ON object_id=type_id ORDER BY type_id",
        "SELECT r.*,lifecycle,archive_op_id FROM rel_relations r JOIN objects ON object_id=relation_id ORDER BY relation_id",
        "SELECT * FROM rel_spans ORDER BY relation_id,rowid",
        "SELECT * FROM rel_type_changes ORDER BY op_id,relation_id",
    ]
    .map(|sql| dump(v, sql))
    .into()
}

fn type_id(v: &Vault, story: StoryId, name: &str) -> Uuid {
    v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT type_id FROM rel_types WHERE scope_id=?1 AND name=?2",
            params![story.0.as_bytes(), name],
            |row| row.get(0).map(Uuid::from_bytes),
        )?)
    })
    .unwrap()
}

fn restore(package: &Path) -> Result<(Vault, Dir), AppError> {
    let dir = new_dir();
    let folder = dir.0.join("vault");
    fs::create_dir(&folder).unwrap();
    let destination = Destination(dir.0.join("workspace"));
    vault_backup_restore(
        &RestoreVaultRequest {
            job_id: Uuid::new_v4(),
            package_directory: package,
            vault_folder: &folder,
            staging_root: &dir.0.join("staging"),
        },
        &restore_codecs(),
        &destination,
    )?;
    Ok((Vault::open(&destination.0)?, dir))
}

struct Case {
    v: Vault,
    dir: Dir,
    story: StoryId,
    context: ContextId,
    /// Lão Lục, Hạnh, Ông lái đò.
    p: [Uuid; 3],
    ch: [Uuid; 3],
}

impl Case {
    fn new() -> Self {
        let case = Self::unseeded();
        seed_types(&case.v, case.story.0, 2).unwrap();
        case
    }

    /// Truyện chưa có loại quan hệ nào.
    fn unseeded() -> Self {
        let dir = new_dir();
        let v = empty_vault(&dir);
        let story = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = lib_story_get(&v, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        let ch = std::array::from_fn(|n| {
            let chapter = lib_chapter_create(
                &v,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: story,
                    context_id: Some(context),
                    volume_id: None,
                },
                1,
            )
            .unwrap()
            .chapter_id
            .0;
            // N2 mở lại Chương cuối nếu còn trống.
            exec(
                &v,
                "UPDATE chapters SET title=?1 WHERE chapter_id=?2",
                params![format!("Chương {n}"), chapter.as_bytes()],
            );
            chapter
        });
        let mut case = Self {
            v,
            dir,
            story,
            context,
            p: [Uuid::nil(); 3],
            ch,
        };
        for key in ["wiki.prof", "wiki.rel", "tl.lin", "tl.world"] {
            case.feature(key, true);
        }
        case.p = ["Lão Lục", "Hạnh", "Ông lái đò"].map(|title| {
            create_profile(
                &case.v,
                &NewProfile {
                    op_id: OpId::new(),
                    scope_id: story.0,
                    title,
                    type_codes: &["character"],
                },
                1,
            )
            .unwrap()
        });
        case
    }

    fn feature(&self, key: &str, on: bool) {
        cfg_module_set(
            &self.v,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.story),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: on.into(),
                },
            },
            2,
        )
        .unwrap();
    }

    fn ty(&self, name: &str) -> Uuid {
        type_id(&self.v, self.story, name)
    }

    fn custom(&self, name: &str) -> Uuid {
        create_relation_type(
            &self.v,
            CreateRelationType {
                scope_id: self.story.0,
                family_no: Some(17),
                name: name.into(),
                from_types: vec!["character".into()],
                to_types: vec!["character".into()],
                half_edge: false,
                directed: false,
                inverse_name: None,
                max_count: None,
                max_side: None,
                variants: Some(vec!["cứu mạng".into()]),
                important: true,
                must_coexist: false,
                acyclic: false,
                transitive: false,
                min_age_gap: None,
            },
            2,
        )
        .unwrap()
    }

    fn edge(&self, type_id: Uuid, a: usize, b: usize, spans: Vec<Span>) -> Uuid {
        self.edge_with(type_id, a, b, spans, None)
    }

    fn edge_with(
        &self,
        type_id: Uuid,
        a: usize,
        b: usize,
        spans: Vec<Span>,
        variant: Option<&str>,
    ) -> Uuid {
        create_relation(
            &self.v,
            &WikiReadProvider,
            &Relation {
                id: Uuid::new_v4(),
                context: self.context.0,
                type_id,
                source: self.p[a],
                target: self.p[b],
                note: Some("nhận ở bến đò".into()),
                variant: variant.map(str::to_owned),
                important: Some(false),
                spans,
            },
            3,
        )
        .unwrap()
    }

    fn scene(&self) -> Uuid {
        tl_scene_create(
            &self.v,
            TlSceneCreateReq {
                op_id: OpId::new(),
                context_id: self.context,
                timeline_id: None,
                timeline_name: Some("Chính".into()),
                fields: TlSceneFields {
                    title: "Bến đò".into(),
                    summary: None,
                    type_code: None,
                },
                position: TlScenePosition {
                    volume_id: None,
                    before_scene_id: None,
                },
            },
            3,
        )
        .unwrap()
        .scene_id
    }

    /// Ca ở Mục tiêu: sư phụ từ Chương 2 đến Chương 9, cùng một loại tự đặt.
    fn story_of_the_ferry(&self) -> [Uuid; 2] {
        let mentor = self.edge(self.ty("sư phụ của"), 0, 1, vec![self.chapters(0, 1)]);
        let debt = self.custom("nợ ơn");
        [mentor, self.edge_with(debt, 1, 2, vec![], Some("cứu mạng"))]
    }

    fn chapters(&self, a: usize, b: usize) -> Span {
        span(Bound::Chapter(self.ch[a]), Bound::Chapter(self.ch[b]))
    }

    fn capture_with(
        &self,
        scope: PackageScope,
        codec: &dyn PackageCodec,
    ) -> Result<PathBuf, AppError> {
        capture(&self.v, &self.dir, scope, codec)
    }

    fn package(&self) -> PathBuf {
        self.capture_with(PackageScope::Story(self.story.0), &RelationPackageCodec)
            .unwrap()
    }

    fn read(&self, v: &Vault, relation: Uuid) -> Relation {
        get_relation(v, self.context.0, relation).unwrap()
    }
}

fn capture(
    v: &Vault,
    dir: &Dir,
    scope: PackageScope,
    codec: &dyn PackageCodec,
) -> Result<PathBuf, AppError> {
    Ok(capture_package(
        v,
        &CaptureRequest {
            destination: &dir.0,
            job_id: Uuid::new_v4(),
            scope,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &capture_codecs(codec),
        || false,
    )?
    .directory)
}

fn span(start: Bound, end: Bound) -> Span {
    Span {
        id: Uuid::new_v4(),
        period: Period::Between { start, end },
        note: Some("giữ nguyên".into()),
        end_reason: None,
    }
}

fn reason(error: &AppError) -> (&str, &str, &str) {
    let field = &error.fields.as_ref().unwrap()[0];
    (&error.code, &field.field, &field.reason_key)
}

// Nghiệm thu P-M84: ca 1 và ca 4. Hai công tắc tắt vẫn chụp, vẫn nạp.
#[test]
fn restores_the_ferry_story_from_both_scopes() {
    for (scope, off) in [("story", false), ("library", false), ("story", true)] {
        let f = Case::new();
        let edges = f.story_of_the_ferry();
        if off {
            f.feature("wiki.rel", false);
            f.feature("wiki.prof", false);
        }
        let scope = match scope {
            "story" => PackageScope::Story(f.story.0),
            _ => PackageScope::Library,
        };
        let (v, _dir) = restore(&f.capture_with(scope, &RelationPackageCodec).unwrap()).unwrap();
        assert_eq!(relation_rows(&v), relation_rows(&f.v));
        for edge in edges {
            assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
        }
        for profile in f.p {
            let list = |v| list_relations(v, f.context.0, profile).unwrap();
            assert_eq!(list(&v), list(&f.v));
        }
        assert_eq!(list_relations(&v, f.context.0, f.p[1]).unwrap().len(), 2);
    }
}

// Nghiệm thu P-M84: ca 2.
#[test]
fn restores_builtin_types_without_relations() {
    let f = Case::new();
    let (v, _dir) = restore(&f.package()).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    assert_eq!(
        dump(&v, "SELECT 1 FROM rel_types WHERE builtin=1").len(),
        34
    );
}

// Nghiệm thu P-M84: ca 3. Ba phút lẻ kiểm số thực đi qua JSON không lệch.
#[test]
fn restores_every_span_mode_in_order() {
    let f = Case::new();
    let scene = f.scene();
    let edge = f.edge(
        f.ty("kính trọng"),
        0,
        1,
        vec![
            span(Bound::World(-1.0e-7 / 3.0), Bound::World(0.1 + 0.2)),
            span(Bound::Scene(scene), Bound::Ongoing),
            span(Bound::Unknown, Bound::Chapter(f.ch[2])),
            span(Bound::World(1440.0), Bound::Unknown),
            f.chapters(0, 1),
        ],
    );
    let (v, _dir) = restore(&f.package()).unwrap();
    assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
}

// Nghiệm thu P-M84: ca 5.
#[test]
fn restores_both_attitudes_of_one_removal() {
    let f = Case::new();
    let kind = f.ty("kính trọng");
    let edges = [f.edge(kind, 0, 1, vec![]), f.edge(kind, 1, 0, vec![])];
    remove_relation(&f.v, f.context.0, OpId::new(), edges[0], &edges[1..], 5).unwrap();
    let (v, _dir) = restore(&f.package()).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    let shown = |v: &Vault| list_relations(v, f.context.0, f.p[0]).unwrap().len();
    assert_eq!(shown(&v), 0);
    restore_removed(&v, f.context.0, OpId::new(), edges[0], 6).unwrap();
    assert_eq!(shown(&v), 2);
}

/// Chuyển «nợ ơn» không hướng sang «kính trọng»-không-nửa-cạnh có hướng, đảo chiều một quan hệ.
fn convert(f: &Case) -> (Uuid, Uuid, Uuid) {
    let [_, edge] = f.story_of_the_ferry();
    let from = f.ty("nợ ơn");
    let to = f.ty("hứa / thề với");
    remove_type(
        &f.v,
        &WikiReadProvider,
        OpId::new(),
        from,
        RemovalMode::Convert {
            to,
            reversed: vec![edge],
            kept: vec![],
        },
        5,
    )
    .unwrap();
    (edge, from, to)
}

// Nghiệm thu P-M84: ca 6, kèm Bất biến 3: nhật ký của lượt đã khôi phục không đi theo.
#[test]
fn restores_a_converted_type_with_its_live_log_only() {
    let f = Case::new();
    let (edge, from, to) = convert(&f);
    let converted = f.read(&f.v, edge);
    assert_eq!(converted.type_id, to);
    assert_eq!((converted.source, converted.target), (f.p[2], f.p[1]));
    let (v, _dir) = restore(&f.package()).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    restore_type(&v, OpId::new(), from, 6).unwrap();
    let back = f.read(&v, edge);
    assert_eq!(back.type_id, from);
    assert_eq!((back.source, back.target), (f.p[1], f.p[2]));
    assert_eq!(back.variant.as_deref(), Some("cứu mạng"));

    restore_type(&f.v, OpId::new(), from, 6).unwrap();
    assert_eq!(dump(&f.v, "SELECT 1 FROM rel_type_changes").len(), 1);
    let (v, _dir) = restore(&f.package()).unwrap();
    assert!(dump(&v, "SELECT 1 FROM rel_type_changes").is_empty());
    assert_eq!(f.read(&v, edge), back);
}

// Nghiệm thu P-M84: ca 7. Kho chưa có lệnh xóa vĩnh viễn nên bộ thử dựng thẳng trạng thái.
#[test]
fn keeps_relations_whose_endpoint_is_outside() {
    for purged in [false, true] {
        let f = Case::new();
        let [edge, _] = f.story_of_the_ferry();
        let other = lib_story_create(&f.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        exec(
            &f.v,
            "UPDATE objects SET owner_scope_id=?1,lifecycle=?2 WHERE object_id=?3",
            params![
                other.0.as_bytes(),
                if purged { "purged_stub" } else { "active" },
                f.p[0].as_bytes()
            ],
        );
        let (v, _dir) = restore(&f.package()).unwrap();
        assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
        let row = v.read_object(f.p[0]).unwrap().unwrap();
        assert_eq!(row.presence, "outside_package");
        assert_eq!(row.lifecycle, if purged { "purged_stub" } else { "active" });
    }
}

// Nghiệm thu P-M84: ca 8 và Bất biến 1.
#[test]
fn refuses_tables_and_columns_it_does_not_carry() {
    let f = Case::new();
    let [edge, _] = f.story_of_the_ferry();
    let refuse = || {
        f.capture_with(PackageScope::Story(f.story.0), &RelationPackageCodec)
            .unwrap_err()
    };
    exec(&f.v, "CREATE TABLE rel_probe(x INTEGER)", []);
    f.package();
    exec(&f.v, "INSERT INTO rel_probe VALUES(1)", []);
    assert_eq!(
        reason(&refuse()),
        ("io.unreadable", "rel_probe", "unsupported_table")
    );
    exec(&f.v, "DROP TABLE rel_probe", []);

    exec(
        &f.v,
        "UPDATE rel_relations SET proposition_id=source_id,proposition_kind=source_kind
         WHERE relation_id=?1",
        [edge.as_bytes()],
    );
    assert_eq!(
        reason(&refuse()),
        (
            "io.unreadable",
            "rel_relations.proposition_id",
            "unsupported_table"
        )
    );
    // Cột này chỉ xét trong phạm vi đang chụp.
    let other = lib_story_create(&f.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    f.capture_with(PackageScope::Story(other.0), &RelationPackageCodec)
        .unwrap();

    exec(
        &f.v,
        "UPDATE rel_relations SET proposition_id=NULL,proposition_kind=NULL",
        [],
    );
    f.package();
    // Kho chưa có lệnh ghi mục tiêu nên bộ thử dựng thẳng hàng (đổi ở P-M96).
    exec(
        &f.v,
        "INSERT INTO rel_goals(goal_id,context_id,holder_id,holder_kind,wanted_type_id,
         wanted_target_id,wanted_target_kind,from_mode)
         VALUES(?1,?2,?3,'wiki_profile',?4,?5,'wiki_profile','unknown')",
        params![
            Uuid::new_v4().as_bytes(),
            f.context.to_bytes(),
            f.p[0].as_bytes(),
            f.ty("sư phụ của").as_bytes(),
            f.p[1].as_bytes()
        ],
    );
    assert_eq!(
        reason(&refuse()),
        ("io.unreadable", "rel_goals", "unsupported_table")
    );
}

/// Ghi gói có kê khai đúng nhưng bản ghi M3 đã bị sửa.
struct Altered<F>(F);
impl<F: Fn(&mut Value) + Send + Sync> PackageCodec for Altered<F> {
    fn name(&self) -> &str {
        "m03_rel"
    }
    fn capture(
        &self,
        db: &rusqlite::Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut captured = RelationPackageCodec.capture(db, selection)?;
        for record in &mut captured.records {
            (self.0)(record);
        }
        Ok(captured)
    }
    // Thứ tự bản ghi trong gói theo cha của nó, nên phải giống bộ mã thật.
    fn capture_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        RelationPackageCodec.capture_parent(record)
    }
}

// Nghiệm thu P-M84: ca 9. Kho nhập không có hàng nào của gói.
#[test]
fn refuses_malformed_records_before_writing() {
    let f = Case::new();
    f.story_of_the_ferry();
    type Edit = fn(&mut Value);
    let edits: [Edit; 14] = [
        |r| r["spans"][0]["end_reason"] = json!(1),
        |r| r["spans"][0]["end_reason"] = json!(""),
        |r| r["spans"][0]["end_reason"] = Value::Null,
        |r| {
            r["spans"][0]["end_reason"] = json!("death");
            r["spans"][0]["end_mode"] = json!("ongoing");
            r["spans"][0]["end_chapter_id"] = Value::Null;
        },
        |r| r["spans"][0]["before_story"] = json!(1),
        |r| r["spans"][0]["before_story"] = json!(true),
        |r| drop(r.as_object_mut().unwrap().remove("secret")),
        |r| r["spans"][0]["start_mode"] = json!("calendar"),
        |r| r["spans"][0]["start_mode"] = json!("scene"),
        |r| {
            r["spans"][0]["start_mode"] = json!("ongoing");
            r["spans"][0]["start_chapter_id"] = Value::Null;
        },
        |r| r["spans"][0]["end_world_min"] = json!(3.5),
        |r| r["spans"][0]["span_id"] = json!("x"),
        |r| r["target_kind"] = json!("idea"),
        |r| r["outside_source_id"] = r["source_id"].clone(),
    ];
    for (index, edit) in edits.into_iter().enumerate() {
        let path = f
            .capture_with(
                PackageScope::Story(f.story.0),
                &Altered(move |record: &mut Value| {
                    if record["kind"] == "rel_relation"
                        && record["spans"].as_array().is_some_and(|s| !s.is_empty())
                    {
                        edit(record);
                    }
                }),
            )
            .unwrap();
        assert_eq!(
            restore(&path).err().unwrap().code,
            "io.unreadable",
            "{index}"
        );
        let dir = new_dir();
        let target = empty_vault(&dir);
        let error = stage_import_package(&target, &path, Uuid::new_v4(), &restore_codecs()).err();
        assert_eq!(error.unwrap().code, "io.unreadable", "{index}");
        assert!(dump(&target, "SELECT 1 FROM stories").is_empty());
    }
}

// Nghiệm thu P-M84: ca 15.
#[test]
fn accepts_packages_without_relations() {
    let f = Case::unseeded();
    let path = f.package();
    let (v, _dir) = restore(&path).unwrap();
    assert!(dump(&v, "SELECT 1 FROM rel_types").is_empty());
    let dir = new_dir();
    let target = empty_vault(&dir);
    imports::import(&target, &path, &[]).unwrap();
    assert_eq!(dump(&target, "SELECT 1 FROM wiki_profiles").len(), 3);
}

/// Gói ghi trước P-G06: khoảng không có trường `before_story`.
fn older_package(f: &Case) -> PathBuf {
    let codec = Altered(|record: &mut Value| {
        let spans = record.get_mut("spans").and_then(Value::as_array_mut);
        for span in spans.into_iter().flatten() {
            span.as_object_mut().unwrap().remove("before_story");
        }
    });
    f.capture_with(PackageScope::Story(f.story.0), &codec)
        .unwrap()
}

// Nghiệm thu P-G06: 6. Phục hồi, nhập vào kho chưa có rồi kho đã có quan hệ đó, cả gói cũ.
#[test]
fn carries_relations_before_the_story() {
    let f = Case::new();
    let both = vec![
        Span {
            id: Uuid::new_v4(),
            period: Period::BeforeStory,
            note: Some("mười năm trước".into()),
            end_reason: None,
        },
        f.chapters(1, 2),
    ];
    let edge = f.edge(f.ty("vợ chồng"), 0, 1, both);
    let path = f.package();
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
    let dir = new_dir();
    let target = empty_vault(&dir);
    for _ in 0..2 {
        imports::import(&target, &path, &[]).unwrap();
        assert_eq!(relation_rows(&target), relation_rows(&f.v));
    }
}

// Nghiệm thu P-G06: 6, vế gói cũ. Nhập lại vào kho đã có không coi là khác.
#[test]
fn reads_packages_written_before_the_flag() {
    let f = Case::new();
    f.story_of_the_ferry();
    let unknown = vec![span(Bound::Unknown, Bound::Unknown)];
    let edge = f.edge(f.ty("kính trọng"), 0, 1, unknown);
    let path = older_package(&f);
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
    let dir = new_dir();
    let target = empty_vault(&dir);
    for _ in 0..2 {
        imports::import(&target, &path, &[]).unwrap();
        assert_eq!(relation_rows(&target), relation_rows(&f.v));
    }
}

/// Bản ghi quan hệ của M3 trong gói, đúng như gói mang.
fn packed_relations(f: &Case) -> Vec<Value> {
    let seen = std::sync::Mutex::new(vec![]);
    let codec = Altered(|record: &mut Value| {
        if record["kind"] == "rel_relation" {
            seen.lock().unwrap().push(record.clone());
        }
    });
    f.capture_with(PackageScope::Story(f.story.0), &codec)
        .unwrap();
    seen.into_inner().unwrap()
}

// Nghiệm thu P-G83: 12. Phục hồi, nhập vào kho chưa có rồi kho đã có quan hệ đó.
#[test]
fn carries_the_reason_a_relation_ended() {
    let f = Case::new();
    let died = |span: Span| Span {
        end_reason: Some("death".into()),
        ..span
    };
    let scene = Bound::Scene(f.scene());
    let spans = vec![
        died(Span {
            period: Period::BeforeStory,
            ..f.chapters(0, 1)
        }),
        f.chapters(0, 1),
        died(span(Bound::Chapter(f.ch[0]), Bound::Unknown)),
        died(span(scene.clone(), scene)),
    ];
    let edge = f.edge(f.ty("vợ chồng"), 0, 1, spans);
    let path = f.package();
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(relation_rows(&v), relation_rows(&f.v));
    assert_eq!(f.read(&v, edge), f.read(&f.v, edge));
    let dir = new_dir();
    let target = empty_vault(&dir);
    for _ in 0..2 {
        imports::import(&target, &path, &[]).unwrap();
        assert_eq!(f.read(&target, edge), f.read(&f.v, edge));
    }
    let packed = packed_relations(&f);
    let reasons: Vec<_> = packed[0]["spans"]
        .as_array()
        .unwrap()
        .iter()
        .map(|span| span.get("end_reason").cloned())
        .collect();
    let death = Some(json!("death"));
    assert_eq!(reasons, [death.clone(), None, death.clone(), death]);
}

// Nghiệm thu P-G83: 12. Không dùng tới lý do thì gói vẫn đúng dạng trước P-G83: gói cũ đọc được ở
// đây và bản app cũ đọc được gói mới. Mã của bản app mới hơn thì giữ nguyên.
#[test]
fn packages_without_a_reason_keep_the_old_shape() {
    let f = Case::new();
    f.story_of_the_ferry();
    for record in packed_relations(&f) {
        for span in record["spans"].as_array().unwrap() {
            assert!(span.get("end_reason").is_none());
        }
    }
    let codec = Altered(|record: &mut Value| {
        let spans = record.get_mut("spans").and_then(Value::as_array_mut);
        for span in spans.into_iter().flatten() {
            span["end_reason"] = json!("exile");
        }
    });
    let path = f
        .capture_with(PackageScope::Story(f.story.0), &codec)
        .unwrap();
    let (v, _dir) = restore(&path).unwrap();
    assert_eq!(
        dump(&v, "SELECT DISTINCT end_reason FROM rel_spans"),
        [[Sql::Text("exile".into())]]
    );
}
