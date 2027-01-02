//! Nghiệm thu P-G72: phục hồi gói Toàn Thư viện kèm các gói Truyện, bản thảo rời mới hơn.
//! Đặt ở đây vì cần cả codec Ý tưởng (M1) lẫn Wiki (M2) trên kho thật.
#![cfg(test)]

use std::{
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{error::AppError, id::*},
    foundation::{
        n1_vault::{
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
                capture_package,
            },
            rebuild::{
                NewerPackages, RestoreIdentity, RestoreRegistration, RestoreRegistry,
                RestoreVaultRequest, RestoredVault, VerifiedWorkspace, vault_backup_restore_latest,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{shared_refs::add_shared_ref, *},
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind,
        },
        n6_framework::configuration::*,
    },
    modules::{
        m01_idea::{
            CreateIdea, EditIdea, IdeaDraftMoves, IdeaPackageCodec, attach_idea_use, create_idea,
            edit_idea, read_idea,
        },
        m02_wiki::{
            WikiAnchorSave, WikiPackageCodec,
            catalog::initialize_scope,
            profile::{NewProfile, create_profile},
        },
    },
};
use rusqlite::{Connection, types::Value as Cell};
use serde_json::json;
use uuid::Uuid;

const PANE: &str = "main";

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

/// Máy của tác giả, hoặc máy mới sau khi phục hồi.
struct Machine {
    vault: Vault,
    editor: Editor,
    dir: Dir,
}

impl Machine {
    fn open(dir: Dir) -> Self {
        let vault = Vault::open(dir.0.join("workspace")).unwrap();
        let editor = Editor::new_with_anchor_hooks(vault.clone(), vec![Box::new(WikiAnchorSave)]);
        Self { vault, editor, dir }
    }

    fn empty() -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-g72-{}", Uuid::new_v4())));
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
        self.save(target, text, SaveKind::Manual);
    }

    fn save(&self, target: DocTarget, text: &str, save_kind: SaveKind) {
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
                save_kind,
                content,
            })
            .unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
    }

    fn story(&self) -> Uuid {
        let req = LibStoryCreateReq { op_id: OpId::new() };
        let story = lib_story_create(&self.vault, req, 1).unwrap().story_id;
        self.enable(ScopeTarget::Story(story), story.0);
        story.0
    }

    fn main_context(&self, scope: Uuid) -> ContextId {
        let sql = "SELECT context_id FROM contexts WHERE scope_id=?1 AND parent_context_id IS NULL";
        ContextId(self.id_of(sql, scope))
    }

    fn volume(&self, story: Uuid) -> VolumeId {
        let req = LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(story),
        };
        lib_volume_create(&self.vault, req, 1).unwrap().volume_id
    }

    fn chapter(&self, story: Uuid, volume: VolumeId, text: &str) -> (ChapterId, DocTarget) {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(story),
            context_id: None,
            volume_id: Some(volume),
        };
        let made = lib_chapter_create(&self.vault, req, 2).unwrap();
        let target = DocTarget {
            doc_id: made.doc_id,
            context_id: self.main_context(story),
        };
        self.write(target, text);
        (made.chapter_id, target)
    }

    fn draft(&self, scope: Uuid, text: &str) -> DocTarget {
        let context_id = self.main_context(scope);
        let req = EdDocCreateReq {
            op_id: OpId::new(),
            context_id,
            volume_id: None,
            title: "Bến đò".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        };
        let doc_id = self.editor.ed_doc_create(req).unwrap().doc_id;
        let target = DocTarget { doc_id, context_id };
        self.write(target, text);
        target
    }

    fn move_draft(&self, draft: DocTarget, story: Uuid) -> DocTarget {
        let req = LibDraftsMoveReq {
            op_id: OpId::new(),
            from_context_id: draft.context_id,
            story_id: StoryId(story),
            volume_id: None,
            moves: vec![DraftMove {
                doc_id: draft.doc_id,
                before_doc_id: None,
            }],
        };
        let context_id = lib_drafts_move(&self.editor, req, 5, &[&IdeaDraftMoves])
            .unwrap()
            .context_id;
        DocTarget {
            doc_id: draft.doc_id,
            context_id,
        }
    }

    fn idea(&self, scope_id: Uuid) -> Uuid {
        let request = CreateIdea {
            op_id: OpId::new(),
            scope_id,
            title: Some("Lá thư"),
            body: "Ông Sáu giấu thư.",
        };
        create_idea(&self.vault, request, 3).unwrap()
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

    fn attach(&self, idea: Uuid, doc: DocTarget) {
        attach_idea_use(&self.vault, OpId::new(), idea, doc.doc_id.0, 4).unwrap();
    }

    fn capture(&self, scope: PackageScope) -> PathBuf {
        let request = CaptureRequest {
            destination: &self.dir.0,
            job_id: Uuid::new_v4(),
            scope,
            history: HistoryPolicy::Automatic,
            policy_version: 1,
            config_version: 1,
        };
        let captured = capture_package(&self.vault, &request, &writers(), || false).unwrap();
        captured.directory
    }

    fn library_package(&self) -> PathBuf {
        self.capture(PackageScope::Library)
    }

    fn story_package(&self, story: Uuid) -> PathBuf {
        self.capture(PackageScope::Story(story))
    }

    /// Mọi hàng của mọi bảng dữ liệu, để so cả kho chứ không chỉ chỗ vừa sửa.
    fn contents(&self) -> Vec<(String, Vec<String>)> {
        let names = self.rows(
            "SELECT name FROM sqlite_schema WHERE type='table' AND sql LIKE '%STRICT%' ORDER BY name",
        );
        let mut tables = Vec::new();
        for name in names {
            let [Cell::Text(name)] = &name[..] else {
                panic!("table name")
            };
            if !DATA.iter().any(|prefix| name.starts_with(prefix)) {
                continue;
            }
            let filter = if name == "doc_revisions" {
                " WHERE save_kind<>'auto'"
            } else {
                ""
            };
            let mut rows: Vec<_> = self
                .rows(&format!("SELECT * FROM {name}{filter}"))
                .iter()
                .map(|row| format!("{row:?}"))
                .collect();
            rows.sort();
            tables.push((name.clone(), rows));
        }
        tables
    }

    /// Kho đã ghép phải giống hệt kho dựng từ một gói Toàn Thư viện chụp ngay lúc này ở máy cũ.
    fn assert_same(&self, old: &Self) {
        assert_eq!(
            self.rows("PRAGMA foreign_key_check"),
            Vec::<Vec<Cell>>::new()
        );
        let (expected, _) = restore(&old.library_package(), &[]);
        for (left, right) in self.contents().iter().zip(expected.contents()) {
            assert_eq!(left.0, right.0);
            let extra: Vec<_> = left.1.iter().filter(|row| !right.1.contains(row)).collect();
            let lost: Vec<_> = right.1.iter().filter(|row| !left.1.contains(row)).collect();
            assert!(
                left.1 == right.1,
                "{}\nextra: {extra:#?}\nlost: {lost:#?}",
                left.0
            );
        }
    }

    fn text(&self, target: DocTarget) -> String {
        let opened = self.editor.ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: false,
            workspace_key: None,
        });
        serde_json::to_string(&opened.unwrap().content).unwrap()
    }

    fn uses(&self, idea: Uuid) -> usize {
        self.rows(&format!(
            "SELECT 1 FROM idea_uses WHERE hex(idea_id)='{:X}'",
            idea.simple()
        ))
        .len()
    }
}

/// Bảng giữ dữ liệu của tác giả.
const DATA: [&str; 14] = [
    "objects",
    "scopes",
    "contexts",
    "stories",
    "volumes",
    "chapter",
    "doc",
    "idea",
    "wiki_",
    "archive_",
    "scope_shared",
    "asset",
    "content_blobs",
    "text_anchors",
];

fn writers() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs
}

fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&IdeaPackageCodec).unwrap();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs
}

fn newer(scope: PackageScope, generations: &[&Path]) -> NewerPackages {
    NewerPackages {
        scope,
        generations: generations.iter().map(|path| path.to_path_buf()).collect(),
    }
}

fn restore(library: &Path, newer: &[NewerPackages]) -> (Machine, RestoredVault) {
    let dir = Dir(std::env::temp_dir().join(format!("lilikan-g72-{}", Uuid::new_v4())));
    let folder = dir.0.join("vault");
    fs::create_dir_all(&folder).unwrap();
    let request = RestoreVaultRequest {
        job_id: Uuid::new_v4(),
        package_directory: library,
        vault_folder: &folder,
        staging_root: &dir.0.join("staging"),
    };
    let destination = Destination(dir.0.join("workspace"), Uuid::new_v4());
    let restored = vault_backup_restore_latest(&request, newer, &readers(), &destination).unwrap();
    (Machine::open(dir), restored)
}

/// Làm hỏng một tệp bản ghi mà kê khai đã ghi mã băm.
fn corrupt(package: &Path) {
    let file = package.join("records/core/000001.jsonl");
    let mut bytes = fs::read(&file).unwrap();
    bytes[10] ^= 1;
    fs::write(file, bytes).unwrap();
}

fn story_scope(story: Uuid) -> PackageScope {
    PackageScope::Story(story)
}

// Ca 1, 3: buổi hai sửa Chương 1, thêm Chương 2 và tạo Truyện mới, tất cả sau gói Toàn Thư viện.
#[test]
fn chapters_and_stories_written_after_the_library_backup_come_back() {
    let old = Machine::empty();
    let story = old.story();
    let volume = old.volume(story);
    let (_, first) = old.chapter(story, volume, "Buổi một.");
    let library = old.library_package();

    old.write(first, "Buổi hai sửa Chương 1.");
    let (_, second) = old.chapter(story, volume, "Buổi hai thêm Chương 2.");
    let created = old.story();
    let (_, opening) = old.chapter(created, old.volume(created), "Truyện mới tối qua.");
    let packages = [
        newer(story_scope(story), &[&old.story_package(story)]),
        newer(story_scope(created), &[&old.story_package(created)]),
    ];

    let (new, restored) = restore(&library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (2, 0));
    assert!(new.text(first).contains("Buổi hai sửa"));
    assert!(new.text(second).contains("thêm Chương 2"));
    assert!(new.text(opening).contains("Truyện mới"));
    new.assert_same(&old);
}

// Ca 4, hồi quy: không có gói mới hơn thì kho đúng như gói Toàn Thư viện.
#[test]
fn a_package_that_is_not_newer_is_ignored() {
    let old = Machine::empty();
    let story = old.story();
    let (_, chapter) = old.chapter(story, old.volume(story), "Buổi một.");
    let before = old.story_package(story);
    old.write(chapter, "Buổi hai.");
    let library = old.library_package();
    let (new, restored) = restore(&library, &[newer(story_scope(story), &[&before])]);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (0, 0));
    new.assert_same(&old);
}

// Ca 5, 5b: gói hỏng không làm hỏng lượt phục hồi; còn thế hệ trước thì lùi về thế hệ đó.
#[test]
fn a_damaged_package_only_loses_its_own_part() {
    let old = Machine::empty();
    let (broken, good) = (old.story(), old.story());
    let (_, lost) = old.chapter(broken, old.volume(broken), "Gói cả kho.");
    let (_, kept) = old.chapter(good, old.volume(good), "Gói cả kho.");
    let library = old.library_package();
    old.write(lost, "Tám giờ tối.");
    old.write(kept, "Chín giờ tối.");
    let earlier = old.story_package(broken);
    let healthy = old.story_package(good);
    old.write(lost, "Mười giờ tối.");
    let latest = old.story_package(broken);
    corrupt(&latest);

    let good_only = newer(story_scope(good), &[&healthy]);
    let (new, restored) = restore(
        &library,
        &[newer(story_scope(broken), &[&latest]), good_only],
    );
    assert_eq!(restored.merged.len(), 1);
    assert_eq!(restored.skipped.len(), 1);
    assert_eq!(restored.skipped[0].scope, story_scope(broken));
    assert_eq!(restored.skipped[0].error.code, "io.unreadable");
    assert!(new.text(lost).contains("Gói cả kho"));
    assert!(new.text(kept).contains("Chín giờ"));

    let both = newer(story_scope(broken), &[&latest, &earlier]);
    let (new, restored) = restore(&library, &[both, newer(story_scope(good), &[&healthy])]);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (2, 0));
    assert_eq!(restored.merged[0].directory, earlier);
    assert!(restored.merged[0].fallback_from.is_some());
    assert!(new.text(lost).contains("Tám giờ"));
    assert!(new.text(kept).contains("Chín giờ"));
}

// Ca 11b: gói đọc được nhưng bộ đã ghép không dựng được thì chỉ bỏ phần của Truyện đó.
#[test]
fn a_story_that_cannot_be_merged_keeps_the_library_backup() {
    let old = Machine::empty();
    let stories: Vec<_> = (0..3).map(|_| old.story()).collect();
    let chapters: Vec<_> = stories
        .iter()
        .map(|story| old.chapter(*story, old.volume(*story), "Gói cả kho.").1)
        .collect();
    let idea = old.idea(old.library());
    let library = old.library_package();
    for chapter in &chapters {
        old.write(*chapter, "Tối qua.");
    }
    let packages: Vec<_> = stories
        .iter()
        .map(|story| old.story_package(*story))
        .collect();
    clash(&packages[1], stories[1], idea);
    let requests: Vec<_> = stories
        .iter()
        .zip(&packages)
        .map(|(story, package)| newer(story_scope(*story), &[package]))
        .collect();

    let (new, restored) = restore(&library, &requests);
    let merged: Vec<_> = restored.merged.iter().map(|item| item.scope).collect();
    assert_eq!(merged, [story_scope(stories[0]), story_scope(stories[2])]);
    assert_eq!(restored.skipped.len(), 1);
    assert_eq!(restored.skipped[0].scope, story_scope(stories[1]));
    assert!(new.text(chapters[0]).contains("Tối qua"));
    assert!(new.text(chapters[1]).contains("Gói cả kho"));
    assert!(new.text(chapters[2]).contains("Tối qua"));
}

/// Đổi Quyển đầu của gói thành Quyển mang ID của một ý có sẵn trong kho: gói lẻ vẫn hợp lệ,
/// nhưng ghép vào gói Toàn Thư viện thì một ID có hai loại.
fn clash(package: &Path, story: Uuid, taken: Uuid) {
    use sha2::{Digest, Sha256};
    let manifest_path = package.join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    let core = fs::read_to_string(package.join("records/core/000001.jsonl")).unwrap();
    let volume = core
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .find(|row| row["kind"] == "volume" && row["story_id"] == story.to_string())
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["kind"] != "records" {
            continue;
        }
        let path = package.join(entry["path"].as_str().unwrap());
        let text = fs::read_to_string(&path)
            .unwrap()
            .replace(&volume, &taken.to_string());
        entry["sha256"] = json!(format!("{:x}", Sha256::digest(&text)));
        entry["bytes"] = json!(text.len());
        fs::write(path, text).unwrap();
    }
    fs::write(manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
}

// Ca 11c: hồ sơ Dùng chung có trong hai gói thì lấy bản của gói chụp sau, bất kể thứ tự truyền vào.
#[test]
fn a_shared_profile_comes_from_the_latest_package() {
    let old = Machine::empty();
    let (one, two) = (old.story(), old.story());
    let profile = old.profile(old.library(), "Ông Sáu");
    old.share_profile(one, profile);
    old.share_profile(two, profile);
    let library = old.library_package();
    let rename = |title: &str| {
        old.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute("UPDATE wiki_profiles SET title=?1", [title])?;
                Ok(())
            })
            .unwrap();
    };
    rename("Ông Sáu Lèo");
    let earlier = old.story_package(one);
    rename("Ông Sáu Bến Đò");
    let latest = old.story_package(two);
    let (new, restored) = restore(
        &library,
        &[
            newer(story_scope(two), &[&latest]),
            newer(story_scope(one), &[&earlier]),
        ],
    );
    assert_eq!((restored.merged.len(), restored.skipped.len()), (2, 0));
    new.assert_same(&old);
}

/// Ý «Lá thư» của Thư viện gắn ở một Bản thảo của mỗi Truyện và ở một bản thảo độc lập.
struct Letter {
    old: Machine,
    stories: [Uuid; 2],
    loose: DocTarget,
    idea: Uuid,
    library: PathBuf,
}

impl Letter {
    fn new() -> Self {
        let old = Machine::empty();
        let stories = [old.story(), old.story()];
        let idea = old.idea(old.library());
        for story in stories {
            old.attach(idea, old.draft(story, "Cảnh đọc thư."));
        }
        let loose = old.draft(old.library(), "Nháp về lá thư.");
        old.attach(idea, loose);
        let library = old.library_package();
        Self {
            old,
            stories,
            loose,
            idea,
            library,
        }
    }

    fn write_evening(&self, story: Uuid) -> PathBuf {
        let draft = self.old.draft(story, "Cảnh đốt thư.");
        self.old.attach(self.idea, draft);
        self.old.story_package(story)
    }
}

// Ca 11d: tối qua chỉ viết Truyện A; chỗ dùng ý ở Truyện B và ở bản thảo độc lập còn nguyên, chữ của ý theo gói A.
#[test]
fn uses_in_an_untouched_story_survive() {
    let case = Letter::new();
    case.old.rewrite_idea(case.idea, "Ông Sáu đốt thư.");
    let package = case.write_evening(case.stories[0]);
    let packages = [newer(story_scope(case.stories[0]), &[&package])];
    let (new, restored) = restore(&case.library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (1, 0));
    assert_eq!(new.uses(case.idea), 4);
    new.assert_same(&case.old);
}

// Ca 11e: cả hai Truyện đều có gói mới hơn; chỗ dùng của Truyện nào theo gói của Truyện đó.
#[test]
fn uses_follow_the_package_of_their_own_story() {
    let case = Letter::new();
    let first = case.write_evening(case.stories[0]);
    let second = case.write_evening(case.stories[1]);
    let packages = [
        newer(story_scope(case.stories[1]), &[&second]),
        newer(story_scope(case.stories[0]), &[&first]),
    ];
    let (new, restored) = restore(&case.library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (2, 0));
    assert_eq!(new.uses(case.idea), 5);
    new.assert_same(&case.old);
}

// Kề ca 11d và 12: bản thảo độc lập đang gắn ý vào Truyện thì chỗ gắn đi theo nó, không còn chỗ cũ ở Thư viện.
#[test]
fn a_use_follows_its_draft_into_a_story() {
    let case = Letter::new();
    case.old.move_draft(case.loose, case.stories[0]);
    let package = case.write_evening(case.stories[0]);
    let packages = [newer(story_scope(case.stories[0]), &[&package])];
    let (new, restored) = restore(&case.library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (1, 0));
    assert_eq!(new.uses(case.idea), 4);
    new.assert_same(&case.old);
}

// Ca 2, 12, 12b: bản thảo rời đã vào Truyện chỉ có một chỗ đứng; phải lùi qua gói Truyện hỏng
// thì lấy gói bản thảo rời.
#[test]
fn a_draft_moved_into_a_story_has_one_place() {
    let old = Machine::empty();
    let story = old.story();
    let library_scope = old.library();
    let moving = old.draft(library_scope, "Gói cả kho.");
    let staying = old.draft(library_scope, "Gói cả kho.");
    let library = old.library_package();

    old.write(staying, "Bản thảo ở lại, tám giờ.");
    let stayed = old.capture(PackageScope::LibraryItem(staying.doc_id.0));
    old.write(moving, "Tám giờ rưỡi, còn ở Thư viện.");
    let loose = old.capture(PackageScope::LibraryItem(moving.doc_id.0));
    let moved = old.move_draft(moving, story);
    old.write(moved, "Chín giờ rưỡi, đã vào Truyện.");
    let package = old.story_package(story);

    let packages = [
        newer(story_scope(story), &[&package]),
        newer(PackageScope::LibraryItem(moving.doc_id.0), &[&loose]),
        newer(PackageScope::LibraryItem(staying.doc_id.0), &[&stayed]),
    ];
    let (new, restored) = restore(&library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (3, 0));
    assert!(new.text(moved).contains("Chín giờ rưỡi"));
    assert!(new.text(staying).contains("tám giờ"));
    new.assert_same(&old);

    // Mỗi Doc có đúng một đầu ở một ngữ cảnh, nên hai Doc là hai hàng.
    let places = "SELECT 1 FROM doc_heads";
    // Không có gói bản thảo rời vẫn không để lại bản thứ hai ở Thư viện.
    let (new, _) = restore(&library, &packages[..1]);
    assert_eq!(new.rows(places).len(), 2);

    corrupt(&package);
    let (new, restored) = restore(&library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (2, 1));
    assert!(new.text(moving).contains("Tám giờ rưỡi"));
    assert_eq!(new.rows(places).len(), 2);
}

// Ca 13: thứ tự, Quyển và Lưu trữ theo gói mới hơn.
#[test]
fn moved_and_archived_chapters_follow_the_newer_package() {
    let old = Machine::empty();
    let story = old.story();
    let (left, right) = (old.volume(story), old.volume(story));
    let chapters: Vec<_> = (1..=5)
        .map(|no| old.chapter(story, left, &format!("Chương {no}.")).0)
        .collect();
    let library = old.library_package();
    let shift = |chapter: ChapterId, volume: VolumeId, before: Option<ChapterId>| {
        let req = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: StoryId(story),
            context_id: None,
            chapter_id: chapter,
            volume_id: Some(volume),
            before_chapter_id: before,
        };
        lib_chapter_move(&old.vault, req, 6).unwrap();
    };
    for chapter in &chapters[2..] {
        shift(*chapter, left, Some(chapters[0]));
    }
    shift(chapters[1], right, None);
    let req = VaultArchiveReq {
        op_id: OpId::new(),
        object_id: chapters[3].0,
        undo_of_op_id: None,
        hide_turns: None,
    };
    vault_archive(&old.vault, &old.editor, req, 7, &[], &[]).unwrap();
    let packages = [newer(story_scope(story), &[&old.story_package(story)])];
    let (new, restored) = restore(&library, &packages);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (1, 0));
    new.assert_same(&old);
}

// Bất biến 2, 3: mốc tự lưu mà gói Truyện đã lược vẫn còn, và không gói nguồn nào đổi một byte.
#[test]
fn history_of_the_library_backup_is_kept_and_sources_are_untouched() {
    let old = Machine::empty();
    let story = old.story();
    let (_, chapter) = old.chapter(story, old.volume(story), "Bản một.");
    for text in ["Tự lưu một.", "Tự lưu hai.", "Tự lưu ba."] {
        old.save(chapter, text, SaveKind::Auto);
    }
    let count = |machine: &Machine| machine.rows("SELECT 1 FROM doc_revisions").len();
    let autos = "SELECT revision_id FROM doc_revisions WHERE save_kind='auto' ORDER BY revision_id";
    let before = count(&old);
    let saved = old.rows(autos);
    assert!(saved.len() >= 2);
    let request = CaptureRequest {
        destination: &old.dir.0,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Library,
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    let library = capture_package(&old.vault, &request, &writers(), || false)
        .unwrap()
        .directory;
    old.write(chapter, "Bản hai.");
    let package = old.story_package(story);
    let bytes = || [files(&library), files(&package)];
    let source = bytes();
    let (new, restored) = restore(&library, &[newer(story_scope(story), &[&package])]);
    assert_eq!((restored.merged.len(), restored.skipped.len()), (1, 0));
    assert!(new.text(chapter).contains("Bản hai"));
    assert_eq!(new.rows(autos), saved);
    assert_eq!(count(&new), before + 1);
    assert_eq!(bytes(), source);
}

fn files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let (mut found, mut pending) = (Vec::new(), vec![root.to_owned()]);
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(
                fs::read_dir(path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        } else {
            let bytes = fs::read(&path).unwrap();
            found.push((path, bytes));
        }
    }
    found.sort();
    found
}
