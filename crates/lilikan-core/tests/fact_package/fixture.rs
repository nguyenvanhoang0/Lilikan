//! Ông Sáu bỏ nghề ở Chương 9, quan hệ sư phụ với Hạnh «thân thiết» từ Chương 3.
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub use lilikan_core::{
    common::{error::AppError, id::*},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            import::{
                ImportDecision::{self, *},
                ImportPreview, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
            },
            object_registry::create_object,
            package::*,
            rebuild::*,
            storage::{DbFile, Vault},
        },
        n2_library::*,
        n3_editor::{
            DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            anchor::{AnchorRange, Boundary},
        },
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiPackageCodec, WikiReadProvider, lifecycle, profile},
        m03_rel::{
            Relation, RelationMerge, RelationPackageCodec, RelationReader, create_relation,
            seed_types,
        },
        m04_tl::{
            SceneFields, TimelineCodec, TimelineReadProvider, archive_scene_with_hooks,
            create_scene_from_text, restore_scene,
        },
        m07_facts::{Bound::*, *},
    },
};
pub use rusqlite::{Connection, Transaction, params};
use rusqlite::{ToSql, types::ValueRef};
pub use serde_json::{Value, json};
pub use uuid::Uuid;

pub const JOB: &str = "nghe";
pub const HOME: &str = "noi_o";

pub struct Dir(pub PathBuf);
impl Dir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("lilikan-p-m85-{}", Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}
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
    fn reserve(&self, source: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        // Phục hồi Toàn Thư viện giữ ID kho, gói một Truyện nhận ID mới.
        let id = source.source_vault_id.unwrap_or_else(Uuid::new_v4);
        Ok(RestoreRegistration::Reserved(id))
    }
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

pub fn writers_with(facts: Option<&dyn PackageCodec>) -> CodecRegistry<'_> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&RelationPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    if let Some(facts) = facts {
        codecs.register(facts).unwrap();
    }
    codecs
}
pub fn writers() -> CodecRegistry<'static> {
    writers_with(Some(&FactPackageCodec))
}
pub fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&RelationPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&FactPackageCodec).unwrap();
    codecs
}

/// Phục hồi giữ ID nên bộ ID này dùng được ở mọi kho dựng từ cùng Truyện.
#[derive(Clone, Copy)]
pub struct Ids {
    pub story: StoryId,
    pub ctx: ContextId,
    pub ch: [ChapterId; 10],
    /// Cảnh ở Chương 3 và 6.
    pub scene: [Uuid; 2],
    pub sau: Uuid,
    pub hanh: Uuid,
    pub luc: Uuid,
    /// Sư phụ của Hạnh: ông Sáu, Lão Lục.
    pub mentor: [Uuid; 2],
}

pub struct Case {
    pub v: Vault,
    pub dir: Dir,
    pub id: Ids,
}

/// Mỗi hàng là tên bảng rồi các ô. ID in dạng UUID.
pub type Rows = Vec<Vec<String>>;

impl Case {
    /// Truyện có Chương, cảnh, hồ sơ, quan hệ, chưa có dữ kiện nào.
    pub fn plain() -> Self {
        let dir = Dir::new();
        crate::template::seed(&dir.0.join("workspace"));
        let v = Vault::open(dir.0.join("workspace")).unwrap();
        v.write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_info(singleton, vault_id, format_version, created_utc_ms,
                 created_app_version) SELECT 1, ?1, user_version, 1, ?2 FROM pragma_user_version",
                params![Uuid::new_v4().as_bytes(), env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        })
        .unwrap();
        let none = Uuid::nil();
        let mut c = Self {
            v,
            dir,
            id: Ids {
                story: StoryId(none),
                ctx: ContextId(none),
                ch: [ChapterId(none); 10],
                scene: [none; 2],
                sau: none,
                hanh: none,
                luc: none,
                mentor: [none; 2],
            },
        };
        (c.id.story, c.id.ctx) = c.new_story();
        for feature in ["wiki.prof", "wiki.time", "wiki.rel", "tl.lin"] {
            c.feature(feature, true);
        }
        for i in 0..10 {
            let made = lib_chapter_create(
                &c.v,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: c.id.story,
                    context_id: Some(c.id.ctx),
                    volume_id: None,
                },
                2,
            )
            .unwrap();
            c.id.ch[i] = made.chapter_id;
            // N2 mở lại Chương cuối nếu còn trống.
            c.sql(
                "UPDATE chapters SET title=?2 WHERE chapter_id=?1",
                &[&made.chapter_id.to_bytes(), &format!("Chương {}", i + 1)],
            );
            if let Some(at) = [2, 5].iter().position(|n| *n == i) {
                c.id.scene[at] = c.scene_in(made.doc_id, &format!("Cảnh {}.1", i + 1));
            }
        }
        let [sau, hanh, luc] = ["Ông Sáu", "Hạnh", "Lão Lục"].map(|title| c.profile(title));
        (c.id.sau, c.id.hanh, c.id.luc) = (sau, hanh, luc);
        seed_types(&c.v, c.id.story.0, 2).unwrap();
        // Hai thầy cùng dạy một trò, để gộp hai thầy thì sinh quan hệ trùng.
        c.sql(
            "UPDATE rel_types SET max_count=2 WHERE builtin_code='mentor'",
            &[],
        );
        c.id.mentor = [
            c.relation(sau, hanh, "Sáu dạy"),
            c.relation(luc, hanh, "Lục dạy"),
        ];
        c
    }

    /// Đủ ca ở Mục tiêu, thêm mọi dạng biên ở cả hai bảng, một bản đã gỡ, một bản có bằng chứng
    /// và một giá trị «tác giả chưa quyết».
    pub fn new() -> Self {
        let c = Self::plain();
        let i = c.id;
        c.from(i.sau, JOB, "\"chèo đò\"", c.at(1));
        c.from(i.sau, JOB, "\"bỏ nghề\"", c.at(9));
        c.value_from(i.mentor[0], "\"thân thiết\"", c.at(3));
        c.span(
            i.sau,
            HOME,
            "\"Bến Gió\"",
            Scene(i.scene[0]),
            Scene(i.scene[1]),
        );
        c.span(i.hanh, HOME, "\"Chợ Đêm\"", Unknown, c.at(4));
        // Khoảng trắng và thứ tự khóa phải còn nguyên, vì hoàn tác gộp so từng ký tự.
        c.span(
            i.hanh,
            "cao",
            "{\"v\": 150,  \"t\": \"number\", \"unit\": \"cm\"}",
            c.at(2),
            Unknown,
        );
        c.from(i.hanh, JOB, "null", c.at(4));
        let removed = c.span(i.sau, HOME, "\"Xóm Chài\"", c.at(7), c.at(8));
        c.facts(i.sau, HOME, |f| f.remove_fact(removed, 77));
        c.value_span(i.mentor[1], "\"xa cách\"", Scene(i.scene[0]), Unknown);
        c.value_span(i.mentor[1], "\"nghi ngờ\"", Unknown, Scene(i.scene[1]));
        let proof = c.evidence();
        c.sql(
            "UPDATE moc_fact_states SET evidence_id=?1, basis_code='anchor' WHERE value='\"Bến Gió\"'",
            &[&bytes(proof)],
        );
        c.sql(
            "UPDATE moc_relation_states SET evidence_id=?1 WHERE value='\"xa cách\"'",
            &[&bytes(proof)],
        );
        c
    }

    pub fn new_story(&self) -> (StoryId, ContextId) {
        let story_id = lib_story_create(&self.v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        // N2 mở lại Truyện mới nhất nếu còn trống.
        self.sql(
            "UPDATE stories SET title='Mùa gió chướng' WHERE story_id=?1",
            &[&story_id.to_bytes()],
        );
        let story = lib_story_get(&self.v, LibStoryGetReq { story_id }).unwrap();
        (story_id, story.context_id)
    }

    pub fn profile(&self, title: &str) -> Uuid {
        profile::create_profile(
            &self.v,
            &profile::NewProfile {
                op_id: OpId::new(),
                scope_id: self.id.story.0,
                title,
                type_codes: &["character"],
            },
            2,
        )
        .unwrap()
    }

    fn relation(&self, source: Uuid, target: Uuid, note: &str) -> Uuid {
        let type_id = self.one(
            "SELECT type_id FROM rel_types WHERE builtin_code='mentor'",
            &[],
        );
        create_relation(
            &self.v,
            &WikiReadProvider,
            &Relation {
                id: Uuid::new_v4(),
                context: self.id.ctx.0,
                type_id: Uuid::from_bytes(type_id),
                source,
                target,
                note: Some(note.into()),
                variant: None,
                important: None,
                spans: vec![],
            },
            3,
        )
        .unwrap()
    }

    fn scene_in(&self, doc_id: DocId, title: &str) -> Uuid {
        let target = DocTarget {
            doc_id,
            context_id: self.id.ctx,
        };
        let editor = Editor::new(self.v.clone());
        let pane_id = "pane".to_string();
        let head = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: pane_id.clone(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap();
        let revision_id = editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                edit_token: editor.acquire_edit_rights(target, &pane_id).unwrap(),
                pane_id,
                expected_rev: head.revision_id,
                save_kind: SaveKind::Auto,
                content: json!({"type": "doc", "content": [{"type": "paragraph",
                    "attrs": {"id": "p"}, "content": [{"type": "text", "text": title}]}]}),
            })
            .unwrap()
            .revision_id;
        let at = |offset| Boundary {
            paragraph_id: "p".into(),
            offset,
        };
        create_scene_from_text(
            &self.v,
            self.id.ctx,
            OpId::new(),
            "Mạch chính",
            SceneFields {
                title,
                summary: None,
                type_code: None,
            },
            target,
            AnchorRange {
                revision_id,
                start: at(0),
                end: at(4),
            },
            2,
        )
        .unwrap()
    }

    /// Bằng chứng ở đoạn văn của cảnh Chương 3, gắn vào chính Chương đó: N1 nhập bằng chứng trỏ
    /// đối tượng mô-đun sau mọi mô-đun, nên dữ kiện chưa thể đi cùng bằng chứng loại ấy.
    fn evidence(&self) -> Uuid {
        let id = Uuid::new_v4();
        self.sql(
            "INSERT INTO relation_evidence(evidence_id, context_id, link_object_id, link_kind,
             anchor_id, binding_no, basis_role, note, created_utc_ms)
             SELECT ?1, context_id, ?2, 'chapter', prose_anchor_id, prose_binding_no,
             'explicit', 'bằng chứng', 3 FROM tl_scene_parts WHERE scene_id=?3",
            &[
                &bytes(id),
                &self.id.ch[2].to_bytes(),
                &bytes(self.id.scene[0]),
            ],
        );
        id
    }

    pub fn feature(&self, key: &str, on: bool) {
        cfg_module_set(
            &self.v,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(self.id.story),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: on.into(),
                },
            },
            2,
        )
        .unwrap();
    }

    /// Chương thứ `n`, đếm từ 1.
    pub fn at(&self, n: usize) -> Bound {
        Chapter(self.id.ch[n - 1])
    }

    pub fn facts<T>(
        &self,
        profile_id: Uuid,
        attribute_code: &str,
        run: impl FnOnce(&Facts) -> Result<T, AppError>,
    ) -> T {
        self.write(|tx| {
            run(&Facts {
                tx,
                timeline: &TimelineReadProvider,
                wiki: &WikiReadProvider,
                context_id: self.id.ctx,
                profile_id,
                attribute_code,
            })
        })
    }
    pub fn from(&self, profile: Uuid, attribute: &str, value: &str, start: Bound) -> Uuid {
        let write = |f: &Facts| f.record_from(OpId::new(), value, start, 4);
        self.facts(profile, attribute, write).fact_id
    }
    pub fn span(&self, who: Uuid, attribute: &str, value: &str, a: Bound, b: Bound) -> Uuid {
        let write = |f: &Facts| f.record_span(OpId::new(), value, a, b, 4);
        self.facts(who, attribute, write).fact_id
    }
    pub fn value_from(&self, relation: Uuid, value: &str, start: Bound) -> Uuid {
        let rel = RelationReader(&WikiReadProvider);
        let ctx = self.id.ctx;
        self.write(|tx| {
            record_relation_from(
                tx,
                &TimelineReadProvider,
                &rel,
                ctx,
                relation,
                start,
                value,
                4,
            )
        })
    }
    pub fn value_span(&self, relation: Uuid, value: &str, a: Bound, b: Bound) -> Uuid {
        let rel = RelationReader(&WikiReadProvider);
        let ctx = self.id.ctx;
        self.write(|tx| {
            record_relation_span(
                tx,
                &TimelineReadProvider,
                &rel,
                ctx,
                relation,
                a,
                b,
                value,
                4,
            )
        })
    }

    /// Điều tác giả đọc được: mọi thuộc tính, quan hệ ở mọi Chương và Lịch sử kèm bản đã gỡ.
    pub fn seen(&self) -> Vec<String> {
        let i = self.id;
        let mut out = vec![];
        for who in [i.sau, i.hanh, i.luc] {
            for n in 1..=10 {
                for attribute in [JOB, HOME, "cao"] {
                    let state =
                        self.facts(who, attribute, |f| f.state_at(self.at(n), Phase::During));
                    out.push(format!("{who} {n} {attribute} {state:?}"));
                }
                let relations = self.write(|tx| {
                    relations_at(
                        tx,
                        &TimelineReadProvider,
                        &RelationReader(&WikiReadProvider),
                        i.ctx,
                        who,
                        self.at(n),
                        Phase::During,
                        None,
                    )
                });
                out.push(format!("{who} {n} {relations:?}"));
            }
            for item in self.history(who) {
                out.push(format!("{item:?}"));
            }
        }
        out
    }
    pub fn history(&self, who: Uuid) -> Vec<HistoryItem> {
        let ctx = self.id.ctx;
        self.write(|tx| {
            history(
                tx,
                &TimelineReadProvider,
                &WikiReadProvider,
                ctx,
                who,
                None,
                true,
            )
        })
    }
    pub fn state(&self, who: Uuid, attribute: &str, chapter: usize) -> Status {
        self.facts(who, attribute, |f| {
            f.state_at(self.at(chapter), Phase::During)
        })
        .status
    }

    pub fn archive_chapter(&self, n: usize) {
        archive_chapter(&self.v, self.chapter_op(n), 6, &[]).unwrap();
    }
    pub fn restore_chapter(&self, n: usize) {
        restore_chapter(&self.v, self.chapter_op(n), false, 7, &[]).unwrap();
    }
    fn chapter_op(&self, n: usize) -> LifecycleReq<ChapterId> {
        LifecycleReq {
            op_id: OpId::new(),
            story_id: self.id.story,
            context_id: Some(self.id.ctx),
            id: self.id.ch[n - 1],
        }
    }
    pub fn archive_scene(&self, at: usize) {
        let i = self.id;
        archive_scene_with_hooks(&self.v, i.ctx, i.scene[at], OpId::new(), 6, &[]).unwrap();
    }
    /// Xét lại cả ngữ cảnh như sau khi nhập, trả số hàng đã ghi.
    pub fn recheck(&self) -> i64 {
        self.write(|tx| {
            let changes = || tx.query_row("SELECT total_changes()", [], |r| r.get::<_, i64>(0));
            let before = changes()?;
            FactsShift(&TimelineReadProvider, &WikiReadProvider).recalculate(
                tx,
                self.id.ctx,
                20,
            )?;
            Ok(changes()? - before)
        })
    }
    pub fn rename(&self, id: Uuid, title: &str) {
        self.sql(
            "UPDATE wiki_profiles SET title=?2 WHERE profile_id=?1",
            &[&bytes(id), &title],
        );
    }

    pub fn write<T>(&self, run: impl FnOnce(&Transaction) -> Result<T, AppError>) -> T {
        self.v.write(DbFile::Workspace, run).unwrap()
    }
    pub fn sql(&self, sql: &str, args: &[&dyn ToSql]) {
        self.write(|tx| {
            assert_ne!(tx.execute(sql, args)?, 0, "{sql}");
            Ok(())
        });
    }
    pub fn one<T: rusqlite::types::FromSql>(&self, sql: &str, args: &[&dyn ToSql]) -> T {
        self.v
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(sql, args, |r| r.get(0))?)
            })
            .unwrap()
    }
    pub fn dump(&self, sql: &str, args: &[&dyn ToSql]) -> Rows {
        self.v
            .read(DbFile::Workspace, |db| {
                let mut stmt = db.prepare(sql)?;
                let width = stmt.column_count();
                let mut rows = stmt.query(args)?;
                let mut out = Rows::new();
                while let Some(row) = rows.next()? {
                    let mut cells = vec![];
                    for i in 0..width {
                        cells.push(match row.get_ref(i)? {
                            ValueRef::Blob(id) => Uuid::from_slice(id).unwrap().to_string(),
                            ValueRef::Text(text) => String::from_utf8_lossy(text).into(),
                            other => format!("{other:?}"),
                        });
                    }
                    out.push(cells);
                }
                Ok(out)
            })
            .unwrap()
    }

    /// Mọi cột của mọi hàng ở hai bảng, trong một ngữ cảnh hoặc cả kho.
    pub fn rows(&self, ctx: Option<ContextId>) -> Rows {
        let ctx = ctx.map(|ctx| ctx.to_bytes());
        ["moc_fact_states", "moc_relation_states"]
            .iter()
            .flat_map(|table| {
                let sql =
                    format!("SELECT * FROM {table} WHERE ?1 IS NULL OR context_id=?1 ORDER BY 1");
                self.dump(&sql, &[&ctx])
            })
            .collect()
    }
    pub fn all(&self) -> Rows {
        self.rows(None)
    }
    /// Các hàng của một hồ sơ hoặc quan hệ.
    pub fn of(&self, parent: Uuid) -> Rows {
        let parent = parent.to_string();
        let mut rows = self.all();
        rows.retain(|row| row.contains(&parent));
        rows
    }
    pub fn reviews(&self) -> Rows {
        self.dump("SELECT * FROM review_queue ORDER BY 1", &[])
    }

    /// Như `rows` của một Truyện, bỏ khóa chính và thay ID bằng nhãn. Hai Truyện chỉ khác ID thì
    /// cho cùng kết quả; ID trỏ ra ngoài Truyện còn nguyên UUID nên lộ ngay khi so.
    pub fn labeled(&self, story: StoryId) -> Rows {
        let ctx = self.context_of(story);
        let labels: BTreeMap<_, _> = self
            .dump(
                "SELECT ?2, 'nhánh'
                 UNION ALL SELECT chapter_id, title FROM chapters WHERE story_id=?1
                 UNION ALL SELECT object_id, kind || coalesce(w.title, s.title, r.scope_note)
                 FROM objects LEFT JOIN wiki_profiles w ON profile_id=object_id
                 LEFT JOIN tl_scenes s ON scene_id=object_id
                 LEFT JOIN rel_relations r ON relation_id=object_id
                 WHERE owner_scope_id=?1 AND kind IN ('wiki_profile', 'tl_scene', 'rel_relation')
                 UNION ALL SELECT evidence_id, note FROM relation_evidence WHERE context_id=?2",
                &[&story.to_bytes(), &ctx.to_bytes()],
            )
            .into_iter()
            .map(|row| (row[0].clone(), row[1].clone()))
            .collect();
        let mut rows = self.rows(Some(ctx));
        for row in &mut rows {
            row.remove(0);
            for cell in row {
                if let Some(label) = labels.get(cell) {
                    cell.clone_from(label);
                }
            }
        }
        rows.sort();
        rows
    }
    pub fn context_of(&self, story: StoryId) -> ContextId {
        ContextId::from_bytes(self.one(
            "SELECT context_id FROM contexts WHERE scope_id=?1",
            &[&story.to_bytes()],
        ))
    }

    pub fn capture(
        &self,
        scope: PackageScope,
        codecs: &CodecRegistry<'_>,
    ) -> Result<PathBuf, AppError> {
        capture_package(
            &self.v,
            &CaptureRequest {
                destination: &self.dir.0,
                job_id: Uuid::new_v4(),
                scope,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            codecs,
            || false,
        )
        .map(|package| package.directory)
    }
    pub fn try_package(&self) -> Result<PathBuf, AppError> {
        self.capture(PackageScope::Story(self.id.story.0), &writers())
    }
    pub fn package(&self) -> PathBuf {
        self.try_package().unwrap()
    }
    /// Bản ghi của M7 trong gói của Truyện này.
    pub fn records(&self) -> Vec<Value> {
        let mut records = open_package(&self.package(), &writers()).unwrap().records;
        records.retain(|r| {
            r["kind"]
                .as_str()
                .is_some_and(|kind| kind.starts_with("moc_"))
        });
        records
    }

    /// Dựng kho mới từ gói rồi mở lại.
    pub fn restore(&self, package: &Path) -> Result<Self, AppError> {
        let dir = Dir::new();
        let (folder, workspace) = (dir.0.join("vault"), dir.0.join("workspace"));
        fs::create_dir(&folder)?;
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id: Uuid::new_v4(),
                package_directory: package,
                vault_folder: &folder,
                staging_root: &dir.0.join("staging"),
            },
            &readers(),
            &Destination(workspace.clone()),
        )?;
        Ok(Self {
            v: Vault::open(&workspace)?,
            dir,
            id: self.id,
        }
        .reopen())
    }
    /// Kho thứ hai của cùng Truyện.
    pub fn twin(&self) -> Self {
        self.restore(&self.package()).unwrap()
    }
    pub fn reopen(self) -> Self {
        let Self { v, dir, id } = self;
        drop(v);
        Self {
            v: Vault::open(dir.0.join("workspace")).unwrap(),
            dir,
            id,
        }
    }

    pub fn import(
        &self,
        package: &Path,
        decisions: &[(Uuid, ImportDecision)],
    ) -> Result<(), AppError> {
        let codecs = readers();
        let staged = stage_import_package(&self.v, package, Uuid::new_v4(), &codecs)?;
        vault_import(
            &self.v,
            staged,
            &codecs,
            &ImportRequest {
                decisions: decisions.iter().copied().collect(),
                allow_partial: false,
            },
        )
        .map(drop)
    }
    /// Các mục bản xem trước báo khác, kèm trường lỗi.
    pub fn differing(&self, package: &Path) -> Vec<(Uuid, Option<String>)> {
        let preview: ImportPreview =
            vault_import_preview(&self.v, package, &writers(), &readers()).unwrap();
        preview
            .matches
            .into_iter()
            .filter_map(|m| Some((m.id, m.conflict?)))
            .map(|(id, error)| (id, error.fields.map(|fields| fields[0].field.clone())))
            .collect()
    }

    /// Chép cả Truyện vào chính kho này, trả Truyện mới.
    pub fn copy_story(&self) -> StoryId {
        self.import(&self.package(), &[(self.id.story.0, Copy)])
            .unwrap();
        StoryId::from_bytes(self.one(
            "SELECT story_id FROM stories WHERE story_id<>?1",
            &[&self.id.story.to_bytes()],
        ))
    }

    /// Gộp hồ sơ thật, cả quan hệ và dữ kiện.
    pub fn merge(&self, source: Uuid, destination: Uuid) -> Uuid {
        lifecycle::merge_profiles_with_hooks(
            &self.v,
            OpId::new(),
            source,
            destination,
            5,
            &[
                &RelationMerge(&WikiReadProvider),
                &FactsMerge(&TimelineReadProvider, &WikiReadProvider),
            ],
        )
        .unwrap()
        .merge_id
    }
    pub fn undo(&self, merge: Uuid) {
        lifecycle::undo_merge_with_hooks(
            &self.v,
            merge,
            6,
            &[
                &RelationMerge(&WikiReadProvider),
                &FactsMerge(&TimelineReadProvider, &WikiReadProvider),
            ],
        )
        .unwrap()
    }

    /// Đổi một hàng thành dạng codec chưa mang được.
    pub fn spoil(&self, id: Uuid, change: &str) {
        self.sql(
            &format!("UPDATE moc_fact_states SET {change} WHERE fact_id=?1"),
            &[&bytes(id)],
        );
    }
}

pub const TO_WORLD: &str =
    "start_mode='world', start_world_min=5, start_chapter_id=NULL, start_scene_id=NULL";
pub const TO_LINE: &str = "line_id=randomblob(16)";

/// Mã lỗi và các cặp trường, khóa lý do.
pub fn refusal(error: AppError) -> (String, Vec<(String, String)>) {
    let fields = error.fields.unwrap_or_default();
    (
        error.code,
        fields
            .into_iter()
            .map(|f| (f.field, f.reason_key))
            .collect(),
    )
}
pub fn unreadable(fields: &[&str], reason: &str) -> (String, Vec<(String, String)>) {
    let pair = |f: &&str| (f.to_string(), reason.to_string());
    ("io.unreadable".into(), fields.iter().map(pair).collect())
}

pub fn bytes(id: Uuid) -> [u8; 16] {
    id.into_bytes()
}
pub fn operation(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 7,
    }
}
