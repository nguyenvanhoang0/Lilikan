//! Nghiệm thu P-K04: liên kết tên trong bản văn và lượt đưa ý đi qua sao lưu, nhập, Sao chép.
//! Đặt ở đây vì cần cả codec Ý tưởng (M1) lẫn Wiki (M2).
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::wiki::v1::{IdeaAdoption, IdeaAdoptionsRequest, WikiProvider},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            import::{
                ImportDecision, ImportPreview, ImportRequest, stage_import_package,
                vault_import_preview, vault_import_with_anchors,
            },
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
                capture_package,
            },
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{shared_refs::add_shared_ref, *},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
            anchor::{self, AnchorSaveHook, Boundary},
        },
        n6_framework::configuration::*,
    },
    modules::{
        m01_idea::{
            CreateIdea, EditIdea, IdeaPackageCodec, create_idea, edit_idea, read_idea, share_idea,
            unshare_idea,
        },
        m02_wiki::{
            AdoptIdea, AdoptionRef, AdoptionSource, AdoptionTarget, IdeaPart, SeenDoc,
            WikiAnchorSave, WikiPackageCodec, WikiReadProvider, adopt_idea,
            catalog::initialize_scope,
            lifecycle::{merge_profiles, purge_profile},
            profile::{NewProfile, add_alias, archive_profile, create_profile, remove_alias},
            remove_adoption, restore_adoption,
            text_links::{
                DecideTextLink, DecidedTextLink, LinkDecision, LinkPlace, PlaceDecision, TextSpan,
                decide_text_link, list_text_links,
            },
        },
        m03_rel::RelationPackageCodec,
    },
};
use rusqlite::{Connection, types::Value as Cell};
use serde_json::{Value, json};
use uuid::Uuid;

use ImportDecision::{Copy, KeepLocal, TakeIncoming};

const PANE: &str = "main";
const CHAPTER: &str = "Ông Sáu chống sào. Hạnh nhóm bếp, bé Hạt ngủ. Người lạ đứng nhìn.";
const QUOTE: &str = "Ông Sáu giấu thư";
const IDEA: &str = "Ông Sáu giấu thư vì sợ Hạnh bỏ đi.";

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Destination(PathBuf, Uuid);

impl RestoreRegistry for Destination {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }
    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        let id = identity.source_vault_id.unwrap_or(self.1);
        Ok(RestoreRegistration::Reserved(id))
    }
    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

/// Một máy. `editor` có điểm nối của Wiki để neo dời theo lượt lưu như ở app.
struct Machine {
    vault: Vault,
    editor: Editor,
    dir: Dir,
}

impl Machine {
    fn open(dir: Dir) -> Self {
        template::seed(&dir.0.join("workspace"));
        let vault = Vault::open(dir.0.join("workspace")).unwrap();
        let editor = Editor::new_with_anchor_hooks(vault.clone(), vec![Box::new(WikiAnchorSave)]);
        Self { vault, editor, dir }
    }

    fn empty() -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-k04-{}", Uuid::new_v4())));
        fs::create_dir(&dir.0).unwrap();
        let machine = Self::open(dir);
        machine
            .vault
            .write(DbFile::Workspace, |tx| {
                let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
                tx.execute(
                    "INSERT INTO vault_info (singleton,vault_id,format_version,created_utc_ms,
                        created_app_version) VALUES (1,?1,?2,1,'0.1.0')",
                    rusqlite::params![Uuid::new_v4().as_bytes(), version],
                )?;
                Ok(())
            })
            .unwrap();
        machine
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> Result<T, AppError>) -> T {
        self.vault.read(DbFile::Workspace, read).unwrap()
    }

    fn run(&self, sql: &str, id: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                assert_eq!(tx.execute(sql, [id.as_bytes()])?, 1);
                Ok(())
            })
            .unwrap();
    }

    fn library(&self) -> Uuid {
        let sql = "SELECT scope_id FROM scopes WHERE scope_kind='library' AND ?1 IS NOT NULL";
        self.id_of(sql, Uuid::nil())
    }

    fn id_of(&self, sql: &str, arg: Uuid) -> Uuid {
        self.read(|db| {
            Ok(db.query_row(sql, [arg.as_bytes()], |row| {
                row.get(0).map(Uuid::from_bytes)
            })?)
        })
    }

    fn rows(&self, sql: &str) -> Vec<Vec<Cell>> {
        self.read(|db| {
            let mut statement = db.prepare(sql)?;
            let width = statement.column_count();
            let rows = statement.query_map([], |row| (0..width).map(|i| row.get(i)).collect())?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    fn links(&self) -> Vec<Vec<Cell>> {
        self.rows("SELECT * FROM wiki_text_links ORDER BY link_id")
    }

    fn adoption_rows(&self) -> Vec<Vec<Cell>> {
        self.rows("SELECT * FROM wiki_adoptions ORDER BY adoption_id")
    }

    fn enable(&self, target: ScopeTarget, scope: Uuid) {
        for feature_key in ["idea.quick", "wiki.prof"] {
            cfg_module_set(
                &self.vault,
                CfgModuleSetReq {
                    op_id: OpId::new(),
                    target,
                    change: ModuleChange::Feature {
                        feature_key: feature_key.into(),
                        enabled: true.into(),
                    },
                },
                1,
            )
            .unwrap();
        }
        initialize_scope(&self.vault, scope, 1).unwrap();
    }

    fn profile(&self, scope_id: Uuid, title: &str) -> Uuid {
        let request = NewProfile {
            op_id: OpId::new(),
            scope_id,
            title,
            type_codes: &["character"],
        };
        create_profile(&self.vault, &request, 2).unwrap()
    }

    fn share_profile(&self, story: Uuid, profile: Uuid) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                add_shared_ref(tx, story, profile, "wiki_profile", 2)
            })
            .unwrap();
    }

    fn unshare(&self, id: Uuid) {
        self.run("DELETE FROM scope_shared_refs WHERE object_id=?1", id);
    }

    fn rev(&self, target: DocTarget) -> Uuid {
        self.editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target,
                pane_id: PANE.into(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap()
            .revision_id
    }

    fn write(&self, target: DocTarget, text: &str) {
        let content = json!({"type": "doc", "content": [{
            "type": "paragraph", "attrs": {"id": "p0"},
            "content": [{"type": "text", "text": text}],
        }]});
        let edit_token = self.editor.acquire_edit_rights(target, PANE).unwrap();
        self.editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: PANE.into(),
                edit_token,
                expected_rev: self.rev(target),
                save_kind: SaveKind::Manual,
                content,
            })
            .unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
    }

    fn chapter(&self, story: Uuid) -> DocTarget {
        let context = "SELECT context_id FROM contexts WHERE scope_id=?1 AND context_kind='main'";
        let context_id = ContextId(self.id_of(context, story));
        let doc_id = self
            .editor
            .ed_doc_create(EdDocCreateReq {
                op_id: OpId::new(),
                context_id,
                volume_id: None,
                title: "Chương 12".into(),
                doc_kind: DocKind::Prose,
                language_tag: "vi".into(),
            })
            .unwrap()
            .doc_id;
        let target = DocTarget { doc_id, context_id };
        self.write(target, CHAPTER);
        target
    }

    fn decide(
        &self,
        target: DocTarget,
        place: LinkPlace,
        profile: Option<Uuid>,
    ) -> DecidedTextLink {
        let request = DecideTextLink {
            op_id: OpId::new(),
            target,
            expected_rev: self.rev(target),
            place,
            decision: match profile {
                Some(profile_id) => LinkDecision::Confirm { profile_id },
                None => LinkDecision::Reject,
            },
        };
        decide_text_link(&self.vault, &request, 10).unwrap()
    }

    fn link(&self, target: DocTarget, word: &str, profile: Option<Uuid>) -> DecidedTextLink {
        let before = &CHAPTER[..CHAPTER.find(word).unwrap()];
        let start = before.chars().count() as i64;
        let point = |offset| Boundary {
            paragraph_id: "p0".into(),
            offset,
        };
        let span = TextSpan {
            start: point(start),
            end: point(start + word.chars().count() as i64),
        };
        self.decide(target, LinkPlace::New(span), profile)
    }

    /// Hồ sơ hiện hành theo thứ tự trong Chương; `None` là chỗ đã từ chối.
    fn places(&self, target: DocTarget) -> Vec<Option<Uuid>> {
        let list = self.read(|db| list_text_links(db, target));
        list.links
            .into_iter()
            .map(|link| match link.decision {
                PlaceDecision::Confirmed(profile) => Some(profile.profile_id),
                PlaceDecision::Rejected => None,
            })
            .collect()
    }

    fn idea(&self, scope_id: Uuid) -> Uuid {
        let request = CreateIdea {
            op_id: OpId::new(),
            scope_id,
            title: Some("Lá thư"),
            body: IDEA,
        };
        create_idea(&self.vault, request, 3).unwrap()
    }

    /// Đưa đoạn trích của ý vào hồ sơ.
    fn adopt(&self, idea_id: Uuid, profile_id: Uuid) -> Uuid {
        let doc_id = DocId(self.id_of("SELECT body_doc_id FROM ideas WHERE idea_id=?1", idea_id));
        let context = "SELECT context_id FROM doc_heads WHERE doc_id=?1";
        let context_id = ContextId(self.id_of(context, doc_id.0));
        let target = DocTarget { doc_id, context_id };
        let order = self.read(|db| anchor::paragraph_order(db, target));
        let paragraph_id = order.into_keys().next().unwrap();
        let point = |offset: usize| Boundary {
            paragraph_id: paragraph_id.clone(),
            offset: offset as i64,
        };
        let source = AdoptionSource {
            idea_id,
            doc: Some(SeenDoc {
                doc_id,
                revision_id: read_idea(&self.vault, idea_id)
                    .unwrap()
                    .revision_id
                    .unwrap(),
            }),
            part: Some(IdeaPart {
                start: point(0),
                end: point(QUOTE.chars().count()),
            }),
        };
        let request = AdoptIdea {
            op_id: OpId::new(),
            source: &source,
            target: AdoptionTarget::Existing { profile_id },
            fields: &[],
            aliases: &[],
        };
        adopt_idea(&self.vault, &request, 4).unwrap().adoption_id
    }

    /// Gỡ hoặc lấy lại một lượt, từ Truyện đang mở.
    fn set_removed(&self, story: Uuid, adoption_id: Uuid, removed: bool, now: i64) {
        let context = "SELECT context_id FROM contexts WHERE scope_id=?1 AND context_kind='main'";
        let request = AdoptionRef {
            op_id: OpId::new(),
            context_id: ContextId(self.id_of(context, story)),
            adoption_id,
        };
        let act = if removed {
            remove_adoption
        } else {
            restore_adoption
        };
        act(&self.vault, &request, now).unwrap();
    }

    fn rewrite_idea(&self, id: Uuid, body: &str) {
        let idea = read_idea(&self.vault, id).unwrap();
        let request = EditIdea {
            op_id: OpId::new(),
            id,
            expected_rev: idea.revision_id.unwrap(),
            expected_title: "Lá thư",
            title: Some("Lá thư"),
            body,
        };
        edit_idea(&self.vault, request, &[&WikiAnchorSave], 9).unwrap();
    }

    fn adoptions(&self, idea: Uuid) -> Vec<IdeaAdoption> {
        let request = IdeaAdoptionsRequest {
            idea_ids: vec![idea],
        };
        self.read(|db| WikiReadProvider.idea_adoptions(db, request))
    }

    fn capture(&self, scope: PackageScope) -> PathBuf {
        capture_package(
            &self.vault,
            &CaptureRequest {
                destination: &self.dir.0,
                job_id: Uuid::new_v4(),
                scope,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            &writers(),
            || false,
        )
        .unwrap()
        .directory
    }

    fn restore(package: &Path) -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-k04-{}", Uuid::new_v4())));
        let folder = dir.0.join("vault");
        fs::create_dir_all(&folder).unwrap();
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id: Uuid::new_v4(),
                package_directory: package,
                vault_folder: &folder,
                staging_root: &dir.0.join("staging"),
            },
            &readers(),
            &Destination(dir.0.join("workspace"), Uuid::new_v4()),
        )
        .unwrap();
        Self::open(dir)
    }

    fn preview(&self, package: &Path) -> ImportPreview {
        vault_import_preview(&self.vault, package, &writers(), &readers()).unwrap()
    }

    /// Chọn cho mọi mục khác nhau: theo `choices`, còn lại Giữ. Trả ID việc và báo cáo.
    fn import(&self, package: &Path, choices: &[(Uuid, ImportDecision)]) -> (Uuid, Value) {
        let mut decisions: BTreeMap<_, _> = self
            .preview(package)
            .items
            .iter()
            .map(|item| (item.id, KeepLocal))
            .collect();
        decisions.extend(choices.iter().copied());
        let job = Uuid::new_v4();
        let staged = stage_import_package(&self.vault, package, job, &readers()).unwrap();
        let request = ImportRequest {
            decisions,
            allow_partial: false,
        };
        // Cùng điểm nối với `editor`, như lệnh nhập của app.
        let hooks: [&dyn AnchorSaveHook; 1] = [&WikiAnchorSave];
        let cancel = AtomicBool::new(false);
        let result =
            vault_import_with_anchors(&self.vault, staged, &readers(), &request, &hooks, &cancel)
                .unwrap();
        let receipt = result.status.receipt.unwrap();
        assert_eq!(receipt["unresolved_items"], json!([]));
        self.assert_intact();
        (job, receipt)
    }

    fn assert_intact(&self) {
        assert_eq!(
            self.rows("PRAGMA foreign_key_check"),
            Vec::<Vec<Cell>>::new()
        );
    }
}

fn writers() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&RelationPackageCodec).unwrap();
    codecs
}

fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs.register(&RelationPackageCodec).unwrap();
    codecs
}

/// Mọi tệp bản ghi và nội dung của gói, trừ kê khai có ID việc và giờ tạo.
fn payload(package: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![package.join("records/modules"), package.join("content")];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(fs::read_dir(path).unwrap().map(|e| e.unwrap().path()));
        } else {
            let name = path.strip_prefix(package).unwrap().to_owned();
            files.insert(name, fs::read(path).unwrap());
        }
    }
    assert!(files.len() >= 3, "{:?}", files.keys());
    files
}

/// Truyện có Hạnh (bí danh Hạt) riêng và Ông Sáu ở Thư viện.
struct Case {
    m: Machine,
    story: Uuid,
    hanh: Uuid,
    sau: Uuid,
    chapter: DocTarget,
}

impl Case {
    fn new() -> Self {
        let m = Machine::empty();
        let story = lib_story_create(&m.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let library = m.library();
        m.enable(ScopeTarget::Library(LibraryId(library)), library);
        m.enable(ScopeTarget::Story(story), story.0);
        let story = story.0;
        let hanh = m.profile(story, "Hạnh");
        add_alias(&m.vault, OpId::new(), hanh, "Hạt", 2).unwrap();
        let sau = m.profile(library, "Ông Sáu");
        m.share_profile(story, sau);
        let chapter = m.chapter(story);
        Self {
            m,
            story,
            hanh,
            sau,
            chapter,
        }
    }

    /// Ba tên đã xác nhận, một tên từ chối.
    fn linked() -> Self {
        let case = Self::new();
        for (word, profile) in [
            ("Ông Sáu", Some(case.sau)),
            ("Hạnh", Some(case.hanh)),
            ("Hạt", Some(case.hanh)),
            ("Người lạ", None),
        ] {
            case.m.link(case.chapter, word, profile);
        }
        case
    }

    fn places(&self) -> Vec<Option<Uuid>> {
        vec![Some(self.sau), Some(self.hanh), Some(self.hanh), None]
    }

    fn package(&self) -> PathBuf {
        self.m.capture(PackageScope::Story(self.story))
    }

    /// Máy thứ hai có cùng Truyện ở thời điểm này.
    fn twin(&self) -> Machine {
        Machine::restore(&self.m.capture(PackageScope::Library))
    }

    fn missing(&self) -> Vec<(Uuid, String)> {
        Machine::empty()
            .preview(&self.package())
            .missing_endpoints
            .into_iter()
            .map(|end| (end.id, end.kind))
            .collect()
    }
}

// Ca 1, Bất biến 1.
#[test]
fn restores_every_decision_and_adopted_idea_byte_for_byte() {
    let case = Case::linked();
    let idea = case.m.idea(case.story);
    case.m.adopt(idea, case.hanh);
    let package = case.m.capture(PackageScope::Library);
    let here = Machine::restore(&package);
    assert_eq!(here.places(case.chapter), case.places());
    assert_eq!(here.links(), case.m.links());
    assert_eq!(here.adoption_rows(), case.m.adoption_rows());
    let [adopted] = <[_; 1]>::try_from(here.adoptions(idea)).unwrap();
    assert_eq!(adopted.profile_id, case.hanh);
    assert!(adopted.anchor.unwrap().span.is_some());
    let named = "SELECT count(*) FROM wiki_text_links WHERE name_id IS NOT NULL";
    assert_eq!(here.rows(named), [[Cell::Integer(3)]]);
    assert_eq!(
        payload(&here.capture(PackageScope::Library)),
        payload(&package)
    );
    here.assert_intact();
}

/// Chép cả Truyện rồi trả Truyện mới. Hàng của Truyện cũ phải nguyên.
fn copy_story(case: &Case) -> Uuid {
    let (links, adoptions) = (case.m.links(), case.m.adoption_rows());
    let package = case.package();
    case.m.import(&package, &[(case.story, Copy)]);
    for (before, after) in [(links, case.m.links()), (adoptions, case.m.adoption_rows())] {
        assert_eq!(after.len(), 2 * before.len());
        assert!(before.iter().all(|row| after.contains(row)));
    }
    let other = "SELECT story_id FROM stories WHERE story_id<>?1";
    case.m.id_of(other, case.story)
}

// Ca 2, Bất biến 2.
#[test]
fn copying_a_story_points_its_links_at_the_copy() {
    let case = Case::linked();
    let idea = case.m.idea(case.story);
    case.m.adopt(idea, case.hanh);
    case.m.adopt(idea, case.sau);
    let copy = copy_story(&case);

    // Hồ sơ của mỗi liên kết ở bản sao: riêng thì thuộc Truyện mới, Dùng chung thì giữ ID.
    let m = &case.m;
    let targets = m.read(|db| {
        let mut query = db.prepare(
            "SELECT p.owner_scope_id,l.profile_id,n.profile_id FROM wiki_text_links l
             JOIN contexts c USING (context_id) JOIN objects p ON p.object_id=l.profile_id
             JOIN wiki_names n USING (name_id) WHERE c.scope_id=?1
             UNION ALL SELECT p.owner_scope_id,w.profile_id,w.profile_id FROM wiki_adoptions w
             JOIN objects i ON i.object_id=w.idea_id JOIN objects p ON p.object_id=w.profile_id
             WHERE i.owner_scope_id=?1",
        )?;
        let id = |row: &rusqlite::Row<'_>, i| row.get(i).map(Uuid::from_bytes);
        let rows = query.query_map([copy.as_bytes()], |row| {
            Ok((id(row, 0)?, id(row, 1)?, id(row, 2)?))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    });
    assert_eq!(targets.len(), 5);
    for &(owner, profile, named) in &targets {
        assert_eq!(profile, named);
        assert_ne!(profile, case.hanh);
        assert!(owner == copy || profile == case.sau);
    }
    let shared = targets.iter().filter(|row| row.1 == case.sau).count();
    assert_eq!(shared, 2);
    assert_eq!(m.places(case.chapter), case.places());

    // Bản sao tự đủ: chụp rồi phục hồi riêng nó không cần gì của Truyện cũ.
    let again = Machine::empty();
    again.import(&m.capture(PackageScope::Story(copy)), &[]);
    assert_eq!(again.links().len(), 4);
    assert_eq!(again.adoption_rows().len(), 2);
}

// Ca 12, Bất biến 2.
#[test]
fn copies_a_story_that_only_uses_shared_profiles() {
    let case = Case::new();
    case.m.link(case.chapter, "Ông Sáu", Some(case.sau));
    let idea = case.m.idea(case.story);
    case.m.adopt(idea, case.sau);
    copy_story(&case);
    let distinct =
        "SELECT count(DISTINCT profile_id),count(DISTINCT operation_id) FROM wiki_adoptions";
    assert_eq!(
        case.m.rows(distinct),
        [[Cell::Integer(1), Cell::Integer(2)]]
    );
    let linked = "SELECT count(DISTINCT profile_id),count(*) FROM wiki_text_links";
    assert_eq!(case.m.rows(linked), [[Cell::Integer(1), Cell::Integer(2)]]);
}

// Kề bên ca 2: chép riêng một hồ sơ không kéo liên kết của Chương cũ sang hồ sơ mới.
#[test]
fn copying_one_profile_leaves_links_alone() {
    let case = Case::linked();
    let here = case.twin();
    case.m.run(
        "UPDATE wiki_profiles SET summary='Bản trong gói',updated_utc_ms=9 WHERE profile_id=?1",
        case.hanh,
    );
    let before = here.links();
    let package = case.package();
    let waiting: Vec<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
    assert_eq!(waiting, [case.hanh]);
    here.import(&package, &[(case.hanh, Copy)]);
    assert_eq!(here.links(), before);
}

// Ca 3, Bất biến 4.
#[test]
fn keeping_the_chapter_keeps_its_own_links() {
    let case = Case::linked();
    let here = case.twin();
    case.m
        .write(case.chapter, &format!("{CHAPTER} Gói viết thêm."));
    case.m.link(case.chapter, "bếp", Some(case.hanh));
    case.m.run(
        "UPDATE wiki_profiles SET summary='Bản trong gói',updated_utc_ms=9 WHERE profile_id=?1",
        case.hanh,
    );
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));
    let before = here.links();
    here.import(
        &case.package(),
        &[
            (case.chapter.doc_id.0, KeepLocal),
            (case.hanh, TakeIncoming),
        ],
    );
    assert_eq!(here.links(), before);
    let summary = "SELECT count(*) FROM wiki_profiles WHERE summary='Bản trong gói'";
    assert_eq!(here.rows(summary), [[Cell::Integer(1)]]);
}

// Ca 4, Bất biến 3.
#[test]
fn a_story_package_drops_only_rows_missing_an_endpoint() {
    let case = Case::linked();
    let idea = case.m.idea(case.m.library());
    share_idea(&case.m.vault, idea, case.story, 3).unwrap();
    case.m.adopt(idea, case.sau);
    assert_eq!(case.missing(), []);
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.links(), case.m.links());
    assert_eq!(here.adoptions(idea).len(), 1);

    // Thiếu ý: chỉ mất lượt đưa ý.
    unshare_idea(&case.m.vault, idea, case.story).unwrap();
    assert_eq!(case.missing(), [(idea, "idea".to_owned())]);
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.adoption_rows(), Vec::<Vec<Cell>>::new());
    assert_eq!(here.places(case.chapter), case.places());

    // Thiếu hồ sơ: mất đúng liên kết tới nó, chỗ đã từ chối còn.
    share_idea(&case.m.vault, idea, case.story, 3).unwrap();
    case.m.unshare(case.sau);
    assert_eq!(case.missing(), [(case.sau, "wiki_profile".to_owned())]);
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.adoption_rows(), Vec::<Vec<Cell>>::new());
    assert_eq!(here.places(case.chapter), case.places()[1..]);
}

// Kề bên ca 4: ý và hồ sơ của Truyện khác không bị nêu tên ở gói này.
#[test]
fn a_story_package_does_not_mention_other_stories() {
    let case = Case::linked();
    let m = &case.m;
    let other = lib_story_create(&m.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    m.enable(ScopeTarget::Story(other), other.0);
    m.share_profile(other.0, case.sau);
    m.adopt(m.idea(other.0), case.sau);
    m.link(m.chapter(other.0), "Ông Sáu", Some(case.sau));
    assert_eq!(case.missing(), []);
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.links().len(), 4);
}

// Ca 6 và 9.
#[test]
fn links_follow_a_merged_profile() {
    let case = Case::linked();
    let m = &case.m;
    let me = m.profile(case.story, "Người mẹ");
    merge_profiles(&m.vault, OpId::new(), case.hanh, me, 5).unwrap();
    // Đích Dùng chung mà Truyện chưa dùng.
    let lai = m.profile(m.library(), "Người lái đò");
    merge_profiles(&m.vault, OpId::new(), case.sau, lai, 5).unwrap();
    m.read(|db| {
        let used = "SELECT 1 FROM scope_shared_refs WHERE object_id=?1";
        assert!(!db.prepare(used)?.exists([lai.as_bytes()])?);
        Ok(())
    });
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(
        here.places(case.chapter),
        [Some(lai), Some(me), Some(me), None]
    );
    assert_eq!(here.links(), m.links());
}

// Ca 7.
#[test]
fn an_adopted_idea_loses_only_the_source_this_machine_lacks() {
    for choice in [KeepLocal, TakeIncoming] {
        let case = Case::new();
        let idea = case.m.idea(case.story);
        let here = case.twin();
        case.m.rewrite_idea(idea, &format!("{IDEA} Gói viết thêm."));
        let adoption = case.m.adopt(idea, case.hanh);
        here.rewrite_idea(idea, &format!("{IDEA} Máy viết thêm."));
        let body = here.id_of("SELECT body_doc_id FROM ideas WHERE idea_id=?1", idea);
        here.import(&case.package(), &[(idea, TakeIncoming), (body, choice)]);
        let [adopted] = <[_; 1]>::try_from(here.adoptions(idea)).unwrap();
        assert_eq!(
            (adopted.adoption_id, adopted.profile_id),
            (adoption, case.hanh)
        );
        // P-A86: lấy cả thân ý thì đoạn đã đưa vào đi theo, chỉ revision của gói không vào kho.
        let has_anchor = i64::from(choice == TakeIncoming);
        assert_eq!(adopted.anchor.is_some(), choice == TakeIncoming);
        let sources = "SELECT source_doc_id,source_revision_id,source_anchor_id IS NOT NULL
                       FROM wiki_adoptions";
        assert_eq!(
            here.rows(sources),
            [[Cell::Null, Cell::Null, Cell::Integer(has_anchor)]]
        );
        // Hàng thiếu nguồn vẫn sao lưu và phục hồi được.
        let again = Machine::restore(&here.capture(PackageScope::Library));
        assert_eq!(again.adoption_rows(), here.adoption_rows());
    }
}

// Ca 8.
#[test]
fn a_link_outlives_the_alias_this_machine_removed() {
    let case = Case::new();
    let here = case.twin();
    let alias = "SELECT name_id FROM wiki_names WHERE profile_id=?1 AND name_role='alias'";
    let alias = here.id_of(alias, case.hanh);
    remove_alias(&here.vault, OpId::new(), case.hanh, alias, 8).unwrap();
    case.m.link(case.chapter, "Hạt", Some(case.hanh));
    let package = case.package();
    here.import(
        &package,
        &[
            (case.hanh, KeepLocal),
            (case.chapter.doc_id.0, TakeIncoming),
        ],
    );
    assert_eq!(here.places(case.chapter), [Some(case.hanh)]);
    let names = "SELECT name_id FROM wiki_text_links";
    assert_eq!(here.rows(names), [[Cell::Null]]);
    // Nhập lại không hỏi về Chương nữa: tên đã trống ở máy không phải là khác nhau.
    let waiting: Vec<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
    assert_eq!(waiting, [case.hanh]);
}

// Kề bên ca 8: hồ sơ máy đã xóa vĩnh viễn không làm hỏng lượt nhập, chỗ đó coi như chưa quyết định.
#[test]
fn a_link_to_a_profile_purged_here_does_not_break_the_import() {
    let case = Case::new();
    let here = case.twin();
    let operation = |now| ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: case.hanh,
        reason: None,
        now,
    };
    archive_profile(&here.vault, &operation(6)).unwrap();
    purge_profile(&here.vault, &operation(7)).unwrap();
    let chapter = case.m.chapter(case.story);
    case.m.link(chapter, "Hạnh", Some(case.hanh));
    case.m.link(chapter, "Ông Sáu", Some(case.sau));
    let idea = case.m.idea(case.story);
    case.m.adopt(idea, case.hanh);
    here.import(&case.package(), &[]);
    assert_eq!(here.places(chapter), [Some(case.sau)]);
    assert_eq!(here.adoptions(idea), []);
}

// Ca 10, Bất biến 4. Từ P-A86 tên chỉ nối ở gói cũng vào kho, tên nối ở cả hai bên theo gói.
#[test]
fn taking_a_changed_chapter_loads_every_link_of_the_package() {
    let case = Case::new();
    let first = case.m.link(case.chapter, "Ông Sáu", Some(case.sau));
    let here = case.twin();
    let own = here.link(case.chapter, "Người lạ", None);
    here.write(case.chapter, &format!("{CHAPTER} Máy viết thêm."));

    let again = LinkPlace::Anchor(first.anchor_id);
    case.m.decide(case.chapter, again, Some(case.hanh));
    case.m
        .write(case.chapter, &format!("{CHAPTER} Gói viết thêm."));
    let later = ["Hạnh", "Hạt"].map(|word| {
        let link = case.m.link(case.chapter, word, Some(case.hanh));
        link.link_id.unwrap()
    });

    let doc = case.chapter.doc_id.0;
    let (job, receipt) = here.import(&case.package(), &[(doc, TakeIncoming)]);
    let expected = BTreeSet::from([
        (first.link_id.unwrap(), Some(case.hanh)),
        (own.link_id.unwrap(), None),
        (later[0], Some(case.hanh)),
        (later[1], Some(case.hanh)),
    ]);
    let found = here.read(|db| {
        let mut query = db.prepare("SELECT link_id,profile_id FROM wiki_text_links")?;
        let rows = query.query_map([], |row| {
            let profile: Option<[u8; 16]> = row.get(1)?;
            Ok((
                row.get(0).map(Uuid::from_bytes)?,
                profile.map(Uuid::from_bytes),
            ))
        })?;
        Ok(rows.collect::<Result<BTreeSet<_>, _>>()?)
    });
    assert_eq!(found, expected);

    let results = [
        (first.link_id.unwrap(), "take_incoming"),
        (later[0], "take_incoming"),
        (later[1], "take_incoming"),
    ];
    let children = receipt["parent_results"][0]["children"].as_array().unwrap();
    assert_eq!(children.len(), results.len());
    for (id, result) in results {
        let child = children.iter().find(|child| child["id"] == json!(id));
        assert_eq!(child.unwrap()["result"], result);
        assert_eq!(item_result(&here, job, id), result);
    }
}

fn item_result(m: &Machine, job: Uuid, id: Uuid) -> String {
    m.read(|db| {
        Ok(db.query_row(
            "SELECT result FROM op_item_results WHERE job_id=?1 AND item_key LIKE '%' || ?2",
            rusqlite::params![job.as_bytes(), id.to_string()],
            |row| row.get(0),
        )?)
    })
}

// Ca 11, Bất biến 4.
#[test]
fn taking_an_unchanged_chapter_replaces_the_same_binding() {
    let case = Case::linked();
    let here = case.twin();
    let first = case.m.read(|db| list_text_links(db, case.chapter)).links[0].anchor_id;
    let again = LinkPlace::Anchor(first);
    case.m.decide(case.chapter, again, Some(case.hanh));
    // Tên mới xác nhận ở cùng revision có neo đi theo gói.
    case.m.link(case.chapter, "bếp", Some(case.sau));
    let package = case.package();
    let doc = case.chapter.doc_id.0;
    here.import(&package, &[(doc, TakeIncoming)]);
    assert_eq!(here.links(), case.m.links());
    let hanh = Some(case.hanh);
    assert_eq!(
        here.places(case.chapter),
        [hanh, hanh, Some(case.sau), hanh, None]
    );
    assert!(here.preview(&package).items.is_empty());
}

#[path = "wiki_placed_package/citations.rs"]
mod citations;

#[path = "wiki_placed_package/take_over.rs"]
mod take_over;
#[path = "wiki_placed_package/taken_chapter.rs"]
mod taken_chapter;

// P-K50 ca 7: sao lưu rồi phục hồi, và nhập gói vào máy trống, lượt đã gỡ vẫn đã gỡ.
#[test]
fn a_removed_adoption_stays_removed_after_restore_and_import() {
    let case = Case::new();
    let idea = case.m.idea(case.story);
    let wrong = case.m.adopt(idea, case.hanh);
    let right = case.m.adopt(idea, case.sau);
    case.m.set_removed(case.story, wrong, true, 20);
    let empty = Machine::empty();
    empty.import(&case.package(), &[]);
    for here in [case.twin(), empty] {
        assert_eq!(here.adoption_rows(), case.m.adoption_rows());
        let [left] = <[_; 1]>::try_from(here.adoptions(idea)).unwrap();
        assert_eq!(left.adoption_id, right);
        // Hàng đi theo gói nên ở máy kia vẫn lấy lại được.
        here.set_removed(case.story, wrong, false, 21);
        assert_eq!(here.adoptions(idea).len(), 2);
        here.assert_intact();
    }
}

// P-K50 ca 7: gói và máy khác nhau ở trạng thái gỡ, cả hai chiều. Lượt nhập chỉ hỏi ở hồ sơ, và
// trạng thái theo lựa chọn đó.
#[test]
fn a_removal_follows_the_choice_made_for_its_profile() {
    for removed_here in [true, false] {
        for choice in [KeepLocal, TakeIncoming] {
            let case = Case::new();
            let idea = case.m.idea(case.story);
            let adoption = case.m.adopt(idea, case.hanh);
            let here = case.twin();
            let changed = if removed_here { &here } else { &case.m };
            changed.set_removed(case.story, adoption, true, 20);
            let package = case.package();
            let asked: Vec<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
            assert_eq!(asked, [case.hanh]);
            here.import(&package, &[(case.hanh, choice)]);
            let removed = removed_here == (choice == KeepLocal);
            assert_eq!(
                here.adoptions(idea).is_empty(),
                removed,
                "removed here: {removed_here}, choice: {choice:?}"
            );
            assert_eq!(here.adoption_rows().len(), 1);
        }
    }
}

// Kề bên ca 7: ý trong gói cũng khác. Lấy ý mà Giữ hồ sơ thì lượt đã gỡ không sống lại; Giữ ý mà
// Lấy hồ sơ thì lượt trở lại.
#[test]
fn taking_the_idea_does_not_bring_a_removed_adoption_back() {
    for (idea_choice, profile_choice, left) in [
        (TakeIncoming, KeepLocal, 0),
        (KeepLocal, TakeIncoming, 1),
        (TakeIncoming, TakeIncoming, 1),
    ] {
        let case = Case::new();
        let idea = case.m.idea(case.story);
        let adoption = case.m.adopt(idea, case.hanh);
        let here = case.twin();
        here.set_removed(case.story, adoption, true, 20);
        case.m.rewrite_idea(idea, &format!("{IDEA} Gói viết thêm."));
        here.import(
            &case.package(),
            &[(idea, idea_choice), (case.hanh, profile_choice)],
        );
        assert_eq!(
            here.adoptions(idea).len(),
            left,
            "{idea_choice:?}, {profile_choice:?}"
        );
    }
}

// Kề bên ca 7: lượt của hồ sơ đã gộp theo lựa chọn của hồ sơ hiện hành.
#[test]
fn a_removal_on_a_merged_profile_follows_the_current_one() {
    let case = Case::new();
    let idea = case.m.idea(case.story);
    let adoption = case.m.adopt(idea, case.hanh);
    let me = case.m.profile(case.story, "Người mẹ");
    merge_profiles(&case.m.vault, OpId::new(), case.hanh, me, 5).unwrap();
    let here = case.twin();
    case.m.set_removed(case.story, adoption, true, 20);
    here.import(&case.package(), &[(me, TakeIncoming)]);
    assert!(here.adoptions(idea).is_empty());
}

// Kề bên ca 7: gói Truyện thiếu một đầu của lượt đã gỡ thì không báo thiếu.
#[test]
fn a_removed_adoption_never_reports_a_missing_endpoint() {
    let case = Case::new();
    let idea = case.m.idea(case.story);
    let adoption = case.m.adopt(idea, case.sau);
    case.m.set_removed(case.story, adoption, true, 20);
    case.m.unshare(case.sau);
    assert_eq!(case.missing(), []);
}
