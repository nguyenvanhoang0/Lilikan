//! «Mùa gió chướng» với hai mệnh đề ngụ ý lẫn nhau, và các phép đọc trọn trạng thái để so kho.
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
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, ModuleRecords, PackageCodec,
                PackageScope, PackageSelection, RestoreCodecRegistry, capture_package,
                open_package,
            },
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
    modules::{m02_wiki::*, m04_tl::*, m06_prop::*},
};
pub use rusqlite::{Connection, Transaction, params};
use rusqlite::{ToSql, types::ValueRef};
pub use serde_json::{Value, json};
pub use uuid::Uuid;

pub use Reaction::{Believe, Doubt};
pub use TurnSubject::{Profile, Reader};

pub const PLACES: PropositionPlaces<'static, TimelineReadProvider> = PropositionPlaces {
    timeline: &TimelineReadProvider,
    hide: None,
};

pub struct Dir(pub PathBuf);
impl Dir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("lilikan-p-m86-{}", Uuid::new_v4()));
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

pub fn writers() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&PropositionPackageCodec).unwrap();
    codecs
}

pub fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&TimelineCodec).unwrap();
    codecs.register(&PropositionPackageCodec).unwrap();
    codecs
}

/// Phục hồi giữ ID nên bộ ID này dùng được ở mọi kho dựng từ cùng Truyện.
#[derive(Clone, Copy)]
pub struct Ids {
    pub story: StoryId,
    pub ctx: ContextId,
    pub ch: [ChapterId; 5],
    /// Cảnh ở Chương 1, 3, 5.
    pub scene: [Uuid; 3],
    pub hanh: Uuid,
    pub sau: Uuid,
    pub luc: Uuid,
    /// «Ai đốt ghe của ông Sáu?», bắt đầu ở cảnh của Chương 1.
    pub fire: Uuid,
    /// «Ai giữ chìa khóa kho?», bắt đầu ở Chương 1.
    pub key: Uuid,
    /// Đáp án «Thằng Tư» của `fire` (ba phiên bản) và «Lão Lục» lấy từ hồ sơ.
    pub tu: Uuid,
    pub luc_answer: Uuid,
    /// Đáp án «Ông Sáu» của `key`.
    pub keeper: Uuid,
    /// Hạnh nói dối ở Chương 3, Lão Lục ngụ ý ở Chương 5.
    pub lie: Uuid,
    pub hint: Uuid,
}

pub struct Case {
    pub v: Vault,
    pub dir: Dir,
    pub id: Ids,
}

/// Mỗi hàng là tên bảng rồi các ô. ID in dạng UUID.
pub type Rows = Vec<Vec<String>>;

impl Case {
    /// Truyện có Chương, cảnh, hồ sơ, chưa có mệnh đề. Các ID mệnh đề còn trống.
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
        let story = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let ctx = lib_story_get(&v, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        let none = Uuid::nil();
        let mut c = Self {
            v,
            dir,
            id: Ids {
                story,
                ctx,
                ch: [ChapterId(none); 5],
                scene: [none; 3],
                hanh: none,
                sau: none,
                luc: none,
                fire: none,
                key: none,
                tu: none,
                luc_answer: none,
                keeper: none,
                lie: none,
                hint: none,
            },
        };
        c.sql("UPDATE stories SET title='Mùa gió chướng'", &[]);
        for feature in ["wiki.prof", "wiki.prop", "tl.lin"] {
            c.feature(feature, true);
        }
        for i in 0..5 {
            let made = lib_chapter_create(
                &c.v,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: story,
                    context_id: Some(ctx),
                    volume_id: None,
                },
                2,
            )
            .unwrap();
            c.id.ch[i] = made.chapter_id;
            c.sql(
                "UPDATE chapters SET title=?2 WHERE chapter_id=?1",
                &[&made.chapter_id.to_bytes(), &format!("Chương {}", i + 1)],
            );
            if i % 2 == 0 {
                c.id.scene[i / 2] = c.scene(made.doc_id, &format!("Cảnh {}.1", i + 1));
            }
        }
        let profile = |title| {
            profile::create_profile(
                &c.v,
                &profile::NewProfile {
                    op_id: OpId::new(),
                    scope_id: story.0,
                    title,
                    type_codes: &["character"],
                },
                2,
            )
            .unwrap()
        };
        (c.id.hanh, c.id.sau, c.id.luc) = (profile("Hạnh"), profile("Ông Sáu"), profile("Lão Lục"));
        c
    }

    /// Đủ ca ở Mục tiêu, thêm: đáp án ba phiên bản, ngụ ý hai chiều, Độc giả, ghim.
    pub fn new() -> Self {
        let mut c = Self::plain();
        let i = c.id;
        c.id.fire = c.ask(
            "Ai đốt ghe của ông Sáu?",
            Some(i.scene[0]),
            &["Thằng Tư", "Sét đánh"],
            &[(i.sau, "subject"), (i.hanh, "knower")],
        );
        c.id.key = c.ask(
            "Ai giữ chìa khóa kho?",
            None,
            &["Ông Sáu", "Thủ kho"],
            &[(i.luc, "asker")],
        );
        c.id.tu = c.answer(c.id.fire, "Thằng Tư");
        c.id.keeper = c.answer(c.id.key, "Ông Sáu");
        let i = c.id;
        c.id.luc_answer = add_profile_answer(
            &c.v,
            &WikiReadProvider,
            i.ctx,
            i.fire,
            OpId::new(),
            i.luc,
            4,
        )
        .unwrap();
        set_final(&c.v, i.ctx, i.fire, c.id.luc_answer, true).unwrap();
        let i = c.id;
        c.id.lie = c.turn(
            i.fire,
            &c.say(1, i.hanh, &[(Profile(i.sau), Some(Believe))], i.tu, None),
        );
        c.id.hint = c.turn(
            i.fire,
            &TurnContent {
                answer: Some(SpokenAnswer {
                    answer_id: i.luc_answer,
                    negated: true,
                }),
                ..c.say(
                    2,
                    i.luc,
                    &[(Profile(i.hanh), Some(Doubt)), (Reader, Some(Believe))],
                    i.tu,
                    Some((i.key, i.keeper)),
                )
            },
        );
        c.turn(i.key, &c.witness(1));
        c.turn(
            i.key,
            &TurnContent {
                kind: TurnKind::Propaganda,
                ..c.say(
                    1,
                    i.luc,
                    &[(Reader, None), (Profile(i.sau), Some(Doubt))],
                    i.keeper,
                    Some((i.fire, i.tu)),
                )
            },
        );
        for text in ["Thằng Tư chèo đò", "Thằng Tư, con bà Ba"] {
            revise_answer(&c.v, i.ctx, i.fire, i.tu, text, 5).unwrap();
        }
        c.pin(i.fire, i.luc, 2);
        c.pin(i.key, i.hanh, 1);
        c
    }

    fn scene(&self, doc_id: DocId, title: &str) -> Uuid {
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

    pub fn ask(
        &self,
        question: &str,
        scene: Option<Uuid>,
        answers: &[&str],
        roles: &[(Uuid, &str)],
    ) -> Uuid {
        create_proposition(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: self.id.ctx,
                question: question.into(),
                note: String::new(),
                answers: answers.iter().map(|a| a.to_string()).collect(),
                participants: roles.iter().map(|&(who, r)| (who, r.into())).collect(),
                start: match scene {
                    Some(scene_id) => NarrativePlace::Scene {
                        chapter_id: Some(self.id.ch[0]),
                        scene_id,
                    },
                    None => NarrativePlace::Chapter(self.id.ch[0]),
                },
            },
            3,
        )
        .unwrap()
    }

    /// Mệnh đề có một đáp án, bắt đầu ở `start`.
    pub fn ask_at(&self, question: &str, start: NarrativePlace) -> Uuid {
        create_proposition(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: self.id.ctx,
                question: question.into(),
                note: String::new(),
                start,
                answers: vec!["Trong rương".into()],
                participants: vec![],
            },
            3,
        )
        .unwrap()
    }

    pub fn answer(&self, proposition: Uuid, text: &str) -> Uuid {
        let found = self.get(proposition).answers;
        found.iter().find(|a| a.text == text).unwrap().id
    }

    /// Lời nói ở cảnh thứ `at` của `Ids::scene`.
    pub fn say(
        &self,
        at: usize,
        from: Uuid,
        to: &[(TurnSubject, Option<Reaction>)],
        answer_id: Uuid,
        implied: Option<(Uuid, Uuid)>,
    ) -> TurnContent {
        TurnContent {
            kind: TurnKind::Say,
            sort: None,
            from: vec![Profile(from)],
            to: to
                .iter()
                .map(|&(subject, reaction)| Recipient { subject, reaction })
                .collect(),
            answer: Some(SpokenAnswer {
                answer_id,
                negated: false,
            }),
            implication: implied.map(|(proposition_id, answer_id)| Implication {
                proposition_id,
                answer_id,
            }),
            quote: String::new(),
            place: NarrativePlace::Scene {
                chapter_id: Some(self.id.ch[at * 2]),
                scene_id: self.id.scene[at],
            },
        }
    }

    /// Độc giả chứng kiến ở cả Chương thứ `chapter`, tính từ 0.
    pub fn witness(&self, chapter: usize) -> TurnContent {
        TurnContent {
            kind: TurnKind::Witness,
            from: vec![],
            answer: None,
            place: NarrativePlace::Chapter(self.id.ch[chapter]),
            ..self.say(0, self.id.hanh, &[(Reader, None)], self.id.tu, None)
        }
    }

    pub fn turn(&self, proposition: Uuid, content: &TurnContent) -> Uuid {
        self.turn_as(proposition, OpId::new(), content)
    }

    pub fn turn_as(&self, proposition: Uuid, op: OpId, content: &TurnContent) -> Uuid {
        create_turn(
            &self.v,
            &WikiReadProvider,
            &TimelineReadProvider,
            self.id.ctx,
            proposition,
            op,
            content,
        )
        .unwrap()
    }

    /// M6 chưa có lệnh ghim nên bộ thử ghi thẳng bảng của nó.
    pub fn pin(&self, proposition: Uuid, who: Uuid, sort: i64) {
        self.sql(
            "INSERT INTO prop_pins VALUES(?1, ?2, ?3, 'wiki_profile', ?4)",
            &[
                &self.id.ctx.to_bytes(),
                &bytes(proposition),
                &bytes(who),
                &sort,
            ],
        );
    }

    /// Đóng bỏ ngỏ ở cảnh thứ `at` của `Ids::scene`.
    pub fn close(&self, proposition: Uuid, at: usize) {
        close_proposition(
            &self.v,
            &TimelineReadProvider,
            self.id.ctx,
            proposition,
            ClosingPlace {
                chapter_id: self.id.ch[at * 2],
                scene_id: Some(self.id.scene[at]),
            },
            ClosingKind::LeftOpen,
            ClosingOptions::default(),
            6,
        )
        .unwrap();
    }

    pub fn archive(&self, proposition: Uuid, archived: bool) {
        set_archived(
            &self.v,
            &TimelineReadProvider,
            self.id.ctx,
            &operation(proposition),
            archived,
        )
        .unwrap();
    }

    fn chapter_op(&self, chapter: usize) -> LifecycleReq<ChapterId> {
        LifecycleReq {
            op_id: OpId::new(),
            story_id: self.id.story,
            context_id: Some(self.id.ctx),
            id: self.id.ch[chapter],
        }
    }
    pub fn archive_chapter(&self, chapter: usize) {
        archive_chapter(&self.v, self.chapter_op(chapter), 6, &[&PLACES]).unwrap();
    }
    pub fn archive_scene(&self, scene: usize, hide: bool) {
        let places = PropositionPlaces {
            hide: Some(hide),
            ..PLACES
        };
        let (scene, op) = (self.id.scene[scene], OpId::new());
        archive_scene_with_hooks(&self.v, self.id.ctx, scene, op, 6, &[&places]).unwrap();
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

    pub fn get(&self, id: Uuid) -> Proposition {
        self.write(|tx| get_proposition(tx, &TimelineReadProvider, self.id.ctx, id))
    }
    pub fn turns(&self, id: Uuid) -> Vec<Turn> {
        self.write(|tx| list_turns(tx, &TimelineReadProvider, self.id.ctx, id))
    }
    /// Điều tác giả đọc được của cả hai mệnh đề.
    pub fn seen(&self) -> Vec<(Proposition, Vec<Turn>)> {
        [self.id.fire, self.id.key]
            .map(|id| (self.get(id), self.turns(id)))
            .into()
    }

    /// Mọi hàng của mọi bảng `prop_*` và vòng đời của mệnh đề. Lượt mang thứ tự tạo trong mệnh
    /// đề thay cho `rowid`, là thứ gói phải giữ.
    pub fn state(&self) -> Rows {
        self.rows(None)
    }
    pub fn rows(&self, ctx: Option<ContextId>) -> Rows {
        let ctx = ctx.map(|ctx| ctx.to_bytes());
        self.v
            .read(DbFile::Workspace, |db| {
                let mut tables: Vec<(String, String)> = db
                    .prepare(
                        "SELECT name FROM sqlite_schema
                         WHERE type='table' AND name GLOB 'prop_*' ORDER BY name",
                    )?
                    .query_map([], |r| r.get::<_, String>(0))?
                    .map(|name| {
                        let name = name?;
                        let query = match name.as_str() {
                            "prop_turns" => "SELECT row_number() OVER (PARTITION BY proposition_id
                                 ORDER BY rowid), * FROM prop_turns WHERE ?1 IS NULL
                                 OR context_id=?1"
                                .into(),
                            "prop_turn_people" => "SELECT p.* FROM prop_turn_people p
                                 JOIN prop_turns USING(turn_id) WHERE ?1 IS NULL OR context_id=?1"
                                .into(),
                            "prop_turn_templates" | "prop_probe" => {
                                format!("SELECT * FROM {name} WHERE ?1 IS NULL")
                            }
                            _ => {
                                format!("SELECT * FROM {name} WHERE ?1 IS NULL OR context_id=?1")
                            }
                        };
                        Ok((name, query))
                    })
                    .collect::<Result<_, AppError>>()?;
                tables.push((
                    "objects".into(),
                    "SELECT object_id, owner_scope_id, lifecycle, presence FROM objects
                     JOIN contexts ON scope_id=owner_scope_id
                     WHERE kind='prop_proposition' AND (?1 IS NULL OR context_id=?1)"
                        .into(),
                ));
                let mut out = Rows::new();
                for (name, query) in tables {
                    let mut stmt = db.prepare(&query)?;
                    let width = stmt.column_count();
                    let mut rows = stmt.query([ctx])?;
                    while let Some(row) = rows.next()? {
                        let mut cells = vec![name.clone()];
                        for i in 0..width {
                            cells.push(match row.get_ref(i)? {
                                ValueRef::Blob(id) => Uuid::from_slice(id).unwrap().to_string(),
                                ValueRef::Text(text) => String::from_utf8_lossy(text).into(),
                                other => format!("{other:?}"),
                            });
                        }
                        out.push(cells);
                    }
                }
                out.sort();
                Ok(out)
            })
            .unwrap()
    }

    /// Như `rows` của một Truyện, thay ID bằng nhãn. Hai Truyện chỉ khác ID thì cho cùng kết
    /// quả; ID trỏ ra ngoài Truyện còn nguyên UUID nên lộ ngay khi so.
    pub fn labeled(&self, story: StoryId) -> Rows {
        let (ctx, labels) = self
            .v
            .read(DbFile::Workspace, |db| {
                let ctx = db.query_row(
                    "SELECT context_id FROM contexts WHERE scope_id=?1",
                    [story.to_bytes()],
                    |r| r.get(0).map(ContextId::from_bytes),
                )?;
                let labels = db
                    .prepare(
                        "SELECT ?1, 'truyện' UNION ALL SELECT ?2, 'nhánh'
                         UNION ALL SELECT chapter_id, title FROM chapters WHERE story_id=?1
                         UNION ALL SELECT object_id, kind || coalesce(w.title, s.title, question)
                         FROM objects LEFT JOIN wiki_profiles w ON profile_id=object_id
                         LEFT JOIN tl_scenes s ON scene_id=object_id
                         LEFT JOIN prop_propositions ON proposition_id=object_id
                         WHERE owner_scope_id=?1
                         AND kind IN ('wiki_profile', 'tl_scene', 'prop_proposition')
                         UNION ALL SELECT turn_id, 'lượt ' || question || row_number()
                         OVER (PARTITION BY proposition_id ORDER BY t.rowid)
                         FROM prop_turns t JOIN prop_propositions USING(context_id, proposition_id)
                         WHERE context_id=?2",
                    )?
                    .query_map([story.to_bytes(), ctx.to_bytes()], |r| {
                        Ok((Uuid::from_bytes(r.get(0)?).to_string(), r.get(1)?))
                    })?
                    .collect::<Result<BTreeMap<String, String>, _>>()?;
                Ok((ctx, labels))
            })
            .unwrap();
        let mut rows = self.rows(Some(ctx));
        for cell in rows.iter_mut().flatten() {
            if let Some(label) = labels.get(cell) {
                cell.clone_from(label);
            }
        }
        rows.sort();
        rows
    }

    /// Việc Cần xử lý theo lượt mất cảnh.
    pub fn reviews(&self) -> BTreeMap<Uuid, String> {
        self.v
            .read(DbFile::Workspace, |db| {
                Ok(db
                    .prepare(
                        "SELECT json_extract(payload, '$.turn_id'), state FROM review_queue
                         WHERE item_kind='turn_orphaned'",
                    )?
                    .query_map([], |r| {
                        let id: String = r.get(0)?;
                        Ok((Uuid::parse_str(&id).unwrap(), r.get(1)?))
                    })?
                    .collect::<Result<_, _>>()?)
            })
            .unwrap()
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
    pub fn package(&self) -> PathBuf {
        self.capture(PackageScope::Story(self.id.story.0), &writers())
            .unwrap()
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
    pub fn preview(&self, package: &Path) -> ImportPreview {
        vault_import_preview(&self.v, package, &writers(), &readers()).unwrap()
    }
    /// Các mệnh đề mà bản xem trước báo khác.
    pub fn differing(&self, package: &Path) -> Vec<Uuid> {
        let preview = self.preview(package);
        let mut ids: Vec<_> = preview
            .items
            .iter()
            .filter(|item| item.kind == "prop_proposition")
            .map(|item| item.id)
            .collect();
        ids.sort();
        let mut conflicts: Vec<_> = preview
            .matches
            .iter()
            .filter(|m| m.kind == "prop_proposition" && m.conflict.is_some())
            .map(|m| m.id)
            .collect();
        conflicts.sort();
        assert_eq!(ids, conflicts);
        ids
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
    /// ID ở bản sao, dùng để gọi API trên bản sao. Đáp án giữ ID, lượt không cần.
    pub fn copied(&self, story: StoryId) -> Ids {
        let owned =
            |sql: &str, id: Uuid| Uuid::from_bytes(self.one(sql, &[&story.to_bytes(), &bytes(id)]));
        let profile = |id| {
            owned(
                "SELECT object_id FROM objects JOIN wiki_profiles p ON p.profile_id=object_id
                 WHERE owner_scope_id=?1
                 AND title=(SELECT title FROM wiki_profiles WHERE profile_id=?2)",
                id,
            )
        };
        let proposition = |id| {
            owned(
                "SELECT object_id FROM objects JOIN prop_propositions p
                 ON p.proposition_id=object_id WHERE owner_scope_id=?1
                 AND question=(SELECT question FROM prop_propositions WHERE proposition_id=?2)",
                id,
            )
        };
        Ids {
            story,
            ctx: ContextId::from_bytes(self.one(
                "SELECT context_id FROM contexts WHERE scope_id=?1",
                &[&story.to_bytes()],
            )),
            hanh: profile(self.id.hanh),
            sau: profile(self.id.sau),
            luc: profile(self.id.luc),
            fire: proposition(self.id.fire),
            key: proposition(self.id.key),
            ..self.id
        }
    }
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
