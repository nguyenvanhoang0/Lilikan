//! Nghiệm thu P-K14: dấu «Để sau», «Bỏ qua» và Chương đã duyệt Wiki đi qua sao lưu, nhập, Sao chép.
//! Hai bảng dựng bằng SQL vì chưa mã nào ghi chúng (P-K05, P-E48).
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{error::AppError, id::*},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            import::{
                ImportDecision, ImportPreview, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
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
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n6_framework::configuration::*,
    },
    modules::m02_wiki::{
        WikiPackageCodec,
        catalog::initialize_scope,
        lifecycle::{merge_profiles, purge_profile},
        profile::{NewProfile, archive_profile, create_profile},
    },
};
use rusqlite::{Connection, params, types::Value as Cell};
use serde_json::json;
use uuid::Uuid;

use ImportDecision::{Copy, KeepLocal, TakeIncoming};

const PANE: &str = "main";
/// Phần «Bỏ qua» của P-E48 dùng khóa không mang ID hồ sơ.
const OTHER_KEY: &str = "name:người lạ";
const MARKS: &str = "SELECT * FROM wiki_suggestion_marks ORDER BY context_id,doc_id,suggestion_key";
const REVIEWS: &str = "SELECT * FROM wiki_chapter_reviews ORDER BY context_id,chapter_id,doc_id";

type Rows = Vec<Vec<Cell>>;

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

struct Machine {
    vault: Vault,
    editor: Editor,
    dir: Dir,
}

impl Machine {
    fn open(dir: Dir) -> Self {
        template::seed(&dir.0.join("workspace"));
        let vault = Vault::open(dir.0.join("workspace")).unwrap();
        let editor = Editor::new(vault.clone());
        Self { vault, editor, dir }
    }

    fn empty() -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-k14-{}", Uuid::new_v4())));
        fs::create_dir(&dir.0).unwrap();
        let machine = Self::open(dir);
        machine.write(|tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton,vault_id,format_version,created_utc_ms,
                    created_app_version) VALUES (1,?1,?2,1,'0.1.0')",
                params![Uuid::new_v4().as_bytes(), version],
            )?;
            Ok(())
        });
        machine
    }

    fn write<T>(&self, write: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, AppError>) -> T {
        self.vault.write(DbFile::Workspace, write).unwrap()
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> Result<T, AppError>) -> T {
        self.vault.read(DbFile::Workspace, read).unwrap()
    }

    fn id_of(&self, sql: &str, arg: Uuid) -> Uuid {
        self.read(|db| {
            Ok(db.query_row(sql, [arg.as_bytes()], |row| {
                row.get(0).map(Uuid::from_bytes)
            })?)
        })
    }

    fn rows(&self, sql: &str) -> Rows {
        self.read(|db| {
            let mut statement = db.prepare(sql)?;
            let width = statement.column_count();
            let rows = statement.query_map([], |row| (0..width).map(|i| row.get(i)).collect())?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Cả hai bảng, để một phép so bắt được mọi cột.
    fn state(&self) -> (Rows, Rows) {
        (self.rows(MARKS), self.rows(REVIEWS))
    }

    /// (khóa, dấu, hạn) của một Doc.
    fn marks(&self, doc: DocId) -> BTreeSet<(String, String, Option<i64>)> {
        self.read(|db| {
            let mut query = db.prepare(
                "SELECT suggestion_key,mark,until_utc_ms FROM wiki_suggestion_marks WHERE doc_id=?1",
            )?;
            let rows = query.query_map([doc.0.as_bytes()], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// (revision đã duyệt, giờ duyệt) của một Doc.
    fn reviews(&self, doc: DocId) -> Vec<(Uuid, i64)> {
        self.read(|db| {
            let mut query = db.prepare(
                "SELECT reviewed_revision_id,reviewed_utc_ms FROM wiki_chapter_reviews
                 WHERE doc_id=?1",
            )?;
            let rows = query.query_map([doc.0.as_bytes()], |r| {
                Ok((r.get(0).map(Uuid::from_bytes)?, r.get(1)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    fn enable(&self, target: ScopeTarget, scope: Uuid) {
        let request = CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: true.into(),
            },
        };
        cfg_module_set(&self.vault, request, 1).unwrap();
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

    fn rev(&self, target: DocTarget) -> Uuid {
        let request = EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: PANE.into(),
            is_main_pane: false,
            workspace_key: None,
        };
        self.editor.ed_doc_open(request).unwrap().revision_id
    }

    fn save(&self, target: DocTarget, text: &str) -> Uuid {
        let content = json!({"type": "doc", "content": [{
            "type": "paragraph", "attrs": {"id": "p0"},
            "content": [{"type": "text", "text": text}],
        }]});
        let edit_token = self.editor.acquire_edit_rights(target, PANE).unwrap();
        let request = EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token,
            expected_rev: self.rev(target),
            save_kind: SaveKind::Manual,
            content,
        };
        self.editor.ed_doc_save(request).unwrap();
        self.editor.release_edit_rights(edit_token).unwrap();
        self.rev(target)
    }

    fn chapter(&self, story: Uuid, text: &str) -> DocTarget {
        let context = "SELECT context_id FROM contexts WHERE scope_id=?1 AND context_kind='main'";
        let context_id = ContextId(self.id_of(context, story));
        let request = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: StoryId(story),
            context_id: Some(context_id),
            volume_id: None,
        };
        let doc_id = lib_chapter_create(&self.vault, request, 3).unwrap().doc_id;
        let target = DocTarget { doc_id, context_id };
        self.save(target, text);
        target
    }

    fn mark(&self, at: DocTarget, key: &str, mark: &str, until: Option<i64>) {
        self.write(|tx| {
            tx.execute(
                "INSERT INTO wiki_suggestion_marks VALUES (?1,?2,?3,?4,?5)
                 ON CONFLICT DO UPDATE SET mark=excluded.mark,until_utc_ms=excluded.until_utc_ms",
                params![
                    at.context_id.0.as_bytes(),
                    at.doc_id.0.as_bytes(),
                    key,
                    mark,
                    until
                ],
            )?;
            Ok(())
        });
    }

    fn review(&self, at: DocTarget, revision: Uuid, when: i64) {
        self.write(|tx| {
            tx.execute(
                "INSERT INTO wiki_chapter_reviews
                 SELECT ?1,chapter_id,?2,?3,?4 FROM chapter_docs
                 WHERE doc_id=?2 AND context_id=?1
                 ON CONFLICT DO UPDATE SET reviewed_revision_id=excluded.reviewed_revision_id,
                    reviewed_utc_ms=excluded.reviewed_utc_ms",
                params![
                    at.context_id.0.as_bytes(),
                    at.doc_id.0.as_bytes(),
                    revision.as_bytes(),
                    when
                ],
            )?;
            Ok(())
        });
        assert!(self.reviews(at.doc_id).contains(&(revision, when)));
    }

    /// Gói mang lượt duyệt mà revision đã dọn: kho thường không cho, nên tắt khóa ngoại.
    fn forget_reviewed_revision(&self, doc: DocId) {
        let db = Connection::open(self.dir.0.join("workspace/workspace.sqlite3")).unwrap();
        db.pragma_update(None, "foreign_keys", false).unwrap();
        let changed = db.execute(
            "UPDATE wiki_chapter_reviews SET reviewed_revision_id=?2 WHERE doc_id=?1",
            params![doc.0.as_bytes(), Uuid::new_v4().as_bytes()],
        );
        assert_eq!(changed.unwrap(), 1);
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
        capture_package(&self.vault, &request, &writers(), || false)
            .unwrap()
            .directory
    }

    fn restore(package: &Path) -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-k14-{}", Uuid::new_v4())));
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

    /// Chọn cho mọi mục khác nhau: theo `choices`, còn lại Giữ. Trả biên nhận từng mục (kết quả, đích).
    fn import(&self, package: &Path, choices: &[(Uuid, ImportDecision)]) -> Receipt {
        let items = self.preview(package).items;
        let mut decisions: BTreeMap<_, _> = items.iter().map(|i| (i.id, KeepLocal)).collect();
        decisions.extend(choices.iter().copied());
        let job = Uuid::new_v4();
        let staged = stage_import_package(&self.vault, package, job, &readers()).unwrap();
        let request = ImportRequest {
            decisions,
            allow_partial: false,
        };
        let result = vault_import(&self.vault, staged, &readers(), &request).unwrap();
        let receipt = result.status.receipt.unwrap();
        assert_eq!(receipt["unresolved_items"], json!([]));
        let broken = self.rows("PRAGMA foreign_key_check");
        assert_eq!(broken, Rows::new());
        self.read(|db| {
            let mut query = db.prepare(
                "SELECT item_key,result,target_id IS NOT NULL FROM op_item_results WHERE job_id=?1",
            )?;
            let rows = query.query_map([job.as_bytes()], |r| {
                Ok((r.get(0)?, (r.get(1)?, r.get(2)?)))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }
}

type Receipt = BTreeMap<String, (String, bool)>;

/// Kết quả của mọi bản ghi thuộc một loại.
fn results(receipt: &Receipt, kind: &str) -> Vec<(String, bool)> {
    let prefix = format!("m02_wiki:{kind}:");
    receipt
        .iter()
        .filter(|(key, _)| key.starts_with(&prefix))
        .map(|(_, result)| result.clone())
        .collect()
}

fn writers() -> CodecRegistry<'static> {
    let mut codecs = CodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs
}

fn readers() -> RestoreCodecRegistry<'static> {
    let mut codecs = RestoreCodecRegistry::default();
    codecs.register(&WikiPackageCodec).unwrap();
    codecs
}

fn cand(profile: Uuid) -> String {
    format!("cand:{profile}")
}

fn row(key: String, mark: &str, until: Option<i64>) -> (String, String, Option<i64>) {
    (key, mark.to_owned(), until)
}

/// Các bản ghi của M2 trong gói, theo từng tệp.
fn wiki_files(package: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![package.join("records/modules/m02_wiki")];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(fs::read_dir(path).unwrap().map(|e| e.unwrap().path()));
        } else {
            let name = path.strip_prefix(package).unwrap().to_owned();
            files.insert(name, fs::read(path).unwrap());
        }
    }
    files
}

/// Truyện có Lan riêng, Ông Sáu ở Thư viện, Chương 19 đã duyệt và Chương 20 có ba dấu.
struct Case {
    m: Machine,
    story: Uuid,
    lan: Uuid,
    sau: Uuid,
    c19: DocTarget,
    c20: DocTarget,
    reviewed: Uuid,
}

impl Case {
    fn new() -> Self {
        let m = Machine::empty();
        let request = LibStoryCreateReq { op_id: OpId::new() };
        let story = lib_story_create(&m.vault, request, 1).unwrap().story_id;
        let library = "SELECT scope_id FROM scopes WHERE scope_kind='library' AND ?1 IS NOT NULL";
        let library = m.id_of(library, Uuid::nil());
        m.enable(ScopeTarget::Library(LibraryId(library)), library);
        m.enable(ScopeTarget::Story(story), story.0);
        let story = story.0;
        let lan = m.profile(story, "Lan");
        let sau = m.profile(library, "Ông Sáu");
        m.write(|tx| add_shared_ref(tx, story, sau, "wiki_profile", 2));
        let c19 = m.chapter(story, "Chương 19");
        let c20 = m.chapter(story, "Chương 20");
        let reviewed = m.rev(c19);
        m.review(c19, reviewed, 40);
        m.mark(c20, &cand(lan), "later", Some(900));
        m.mark(c20, &cand(sau), "dismissed", None);
        m.mark(c20, OTHER_KEY, "dismissed", None);
        Self {
            m,
            story,
            lan,
            sau,
            c19,
            c20,
            reviewed,
        }
    }

    fn package(&self) -> PathBuf {
        self.m.capture(PackageScope::Story(self.story))
    }

    /// Mục mà tác giả chọn Giữ hay Lấy cho một Chương.
    fn item(&self, at: DocTarget) -> Uuid {
        let chapter = "SELECT chapter_id FROM chapter_docs WHERE doc_id=?1";
        self.m.id_of(chapter, at.doc_id.0)
    }

    /// Máy thứ hai có cùng Truyện ở thời điểm này.
    fn twin(&self) -> Machine {
        Machine::restore(&self.m.capture(PackageScope::Library))
    }
}

// Ca 1, Bất biến 1.
#[test]
fn restores_marks_and_reviews_byte_for_byte() {
    let case = Case::new();
    // Duyệt xong rồi viết tiếp: mốc đã duyệt không còn là đầu Chương.
    case.m.save(case.c19, "Chương 19 viết thêm");
    let package = case.m.capture(PackageScope::Library);
    let here = Machine::restore(&package);
    assert_eq!(here.state(), case.m.state());
    assert_eq!(
        here.marks(case.c20.doc_id),
        BTreeSet::from([
            row(cand(case.lan), "later", Some(900)),
            row(cand(case.sau), "dismissed", None),
            row(OTHER_KEY.into(), "dismissed", None),
        ])
    );
    assert_eq!(here.reviews(case.c19.doc_id), [(case.reviewed, 40)]);
    let files = wiki_files(&package);
    assert!(!files.is_empty());
    assert_eq!(wiki_files(&here.capture(PackageScope::Library)), files);
}

// Ca 1 theo đường nhập một Truyện vào kho chưa có gì.
#[test]
fn importing_a_story_brings_its_marks_and_reviews() {
    let case = Case::new();
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.state(), case.m.state());
}

// Ca 2.
#[test]
fn importing_the_same_package_again_changes_nothing() {
    let case = Case::new();
    let package = case.package();
    let here = Machine::empty();
    here.import(&package, &[]);
    assert!(here.preview(&package).items.is_empty());
    here.import(&package, &[]);
    assert_eq!(here.state(), case.m.state());
}

/// Máy và gói cùng đổi dấu ở Chương 20 và cùng duyệt lại Chương 19.
fn diverged(case: &Case) -> Machine {
    let here = case.twin();
    here.mark(case.c20, &cand(case.lan), "dismissed", None);
    here.mark(case.c20, "name:của máy", "dismissed", None);
    here.review(case.c19, case.reviewed, 70);
    case.m.mark(case.c20, &cand(case.lan), "later", Some(950));
    case.m.review(case.c19, case.reviewed, 80);
    here
}

// Ca 3, Bất biến 2.
#[test]
fn taking_the_chapter_takes_the_marks_of_the_package() {
    let case = Case::new();
    let here = diverged(&case);
    let package = case.package();
    let waiting: BTreeSet<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
    let docs = [case.item(case.c19), case.item(case.c20)];
    assert_eq!(waiting, BTreeSet::from(docs));
    here.import(&package, &docs.map(|doc| (doc, TakeIncoming)));
    assert_eq!(here.state(), case.m.state());
    assert!(here.preview(&package).items.is_empty());
}

// Ca 3 khi bản văn cũng khác: dấu vẫn theo gói, và chỉ ở Chương được Lấy.
#[test]
fn taking_a_changed_chapter_takes_its_marks_only() {
    let case = Case::new();
    let here = diverged(&case);
    case.m.save(case.c20, "Chương 20 gói viết thêm");
    here.save(case.c20, "Chương 20 máy viết thêm");
    let reviews = here.rows(REVIEWS);
    here.import(&case.package(), &[(case.item(case.c20), TakeIncoming)]);
    assert_eq!(here.rows(MARKS), case.m.rows(MARKS));
    assert_eq!(here.rows(REVIEWS), reviews);
}

// Kề bên ca 3 và 5: Lấy Chương đã đổi thì N1 chưa đưa mốc cũ của gói vào. Hàng duyệt bị bỏ và nêu
// ra, không trỏ sang bản khác, không giữ lượt của máy.
#[test]
fn taking_a_changed_chapter_never_reviews_another_revision() {
    let case = Case::new();
    let here = case.twin();
    here.save(case.c19, "Chương 19 máy viết thêm");
    here.review(case.c19, here.rev(case.c19), 70);
    let seen = case.m.save(case.c19, "Chương 19 gói sửa một");
    case.m.review(case.c19, seen, 80);
    case.m.save(case.c19, "Chương 19 gói sửa hai");
    let package = case.package();
    let choice = [(case.item(case.c19), TakeIncoming)];
    let receipt = here.import(&package, &choice);
    let found = here.reviews(case.c19.doc_id);
    let result = results(&receipt, "wiki_chapter_review");
    assert_eq!(found, []);
    assert_eq!(result, [("keep_local".to_owned(), false)]);
    // Đầu đã giống gói thì lần nhập sau mang được mốc cũ, và lượt duyệt theo đúng mốc đó.
    here.import(&package, &choice);
    assert_eq!(here.reviews(case.c19.doc_id), [(seen, 80)]);
    assert!(here.preview(&package).items.is_empty());
}

// Kề bên ca 3: duyệt ở chính đầu Chương. N1 ghi đầu của gói bằng ID mới, lượt duyệt đi theo.
#[test]
fn taking_a_changed_chapter_keeps_the_review_of_its_head() {
    let case = Case::new();
    let here = case.twin();
    here.save(case.c19, "Chương 19 máy viết thêm");
    let seen = case.m.save(case.c19, "Chương 19 gói viết thêm");
    case.m.review(case.c19, seen, 80);
    let package = case.package();
    here.import(&package, &[(case.item(case.c19), TakeIncoming)]);
    let head = here.rev(case.c19);
    assert_ne!(head, seen);
    assert_eq!(here.reviews(case.c19.doc_id), [(head, 80)]);
    assert!(here.preview(&package).items.is_empty());
}

// Ca 3, Bất biến 2: Giữ.
#[test]
fn keeping_the_chapter_keeps_the_marks_of_this_machine() {
    let case = Case::new();
    let here = diverged(&case);
    let before = here.state();
    let receipt = here.import(&case.package(), &[]);
    assert_eq!(here.state(), before);
    let kept = results(&receipt, "wiki_suggestion_mark");
    assert_eq!(kept.len(), 3);
    assert!(kept.iter().all(|(result, _)| result == "keep_local"));
}

// Ca 4, Bất biến 2.
#[test]
fn copying_a_story_points_marks_and_reviews_at_the_copy() {
    let case = Case::new();
    let before = case.m.state();
    case.m.import(&case.package(), &[(case.story, Copy)]);
    let after = case.m.state();
    assert_eq!(after.0.len(), 2 * before.0.len());
    assert_eq!(after.1.len(), 2 * before.1.len());
    assert!(before.0.iter().all(|row| after.0.contains(row)));
    assert!(before.1.iter().all(|row| after.1.contains(row)));

    let copy = case.m.id_of(
        "SELECT story_id FROM stories WHERE story_id<>?1",
        case.story,
    );
    let lan = case.m.id_of(
        "SELECT object_id FROM objects WHERE owner_scope_id=?1 AND kind='wiki_profile'",
        copy,
    );
    assert_ne!(lan, case.lan);
    let doc = |table: &str| {
        case.m.id_of(
            &format!(
                "SELECT m.doc_id FROM {table} m JOIN contexts c USING (context_id)
                 WHERE c.scope_id=?1"
            ),
            copy,
        )
    };
    let c20 = DocId(doc("wiki_suggestion_marks"));
    assert_ne!(c20, case.c20.doc_id);
    // Hồ sơ Dùng chung giữ ID, khóa không mang hồ sơ giữ nguyên.
    assert_eq!(
        case.m.marks(c20),
        BTreeSet::from([
            row(cand(lan), "later", Some(900)),
            row(cand(case.sau), "dismissed", None),
            row(OTHER_KEY.into(), "dismissed", None),
        ])
    );
    let [(revision, when)] = case.m.reviews(DocId(doc("wiki_chapter_reviews")))[..] else {
        panic!("one review in the copy");
    };
    assert_ne!(revision, case.reviewed);
    assert_eq!(when, 40);
}

// Bất biến 2: chép riêng một hồ sơ không kéo dấu của Chương cũ sang hồ sơ mới.
#[test]
fn copying_one_profile_leaves_marks_alone() {
    let case = Case::new();
    let here = case.twin();
    case.m.write(|tx| {
        tx.execute(
            "UPDATE wiki_profiles SET summary='Bản trong gói',updated_utc_ms=9 WHERE profile_id=?1",
            [case.lan.as_bytes()],
        )?;
        Ok(())
    });
    let before = here.state();
    here.import(&case.package(), &[(case.lan, Copy)]);
    assert_eq!(here.state(), before);
}

// Ca 5: cả cha mới lẫn bản sao đều bỏ hàng duyệt, và biên nhận nêu ra.
#[test]
fn a_review_of_a_pruned_revision_is_dropped_and_reported() {
    let case = Case::new();
    case.m.forget_reviewed_revision(case.c19.doc_id);
    let package = case.package();
    let here = Machine::empty();
    let receipt = here.import(&package, &[]);
    assert_eq!(here.rows(REVIEWS), Rows::new());
    assert_eq!(here.rows(MARKS), case.m.rows(MARKS));
    let dropped = [("keep_local".to_owned(), false)];
    assert_eq!(results(&receipt, "wiki_chapter_review"), dropped);
    let marks = results(&receipt, "wiki_suggestion_mark");
    assert_eq!(marks, vec![("take_incoming".to_owned(), true); 3]);

    let receipt = here.import(&package, &[(case.story, Copy)]);
    assert_eq!(here.rows(REVIEWS), Rows::new());
    assert_eq!(here.rows(MARKS).len(), 6);
    assert_eq!(results(&receipt, "wiki_chapter_review"), dropped);
}

// Ca 5 ở đường dựng lại kho.
#[test]
fn restoring_drops_a_review_of_a_pruned_revision() {
    let case = Case::new();
    case.m.forget_reviewed_revision(case.c19.doc_id);
    let here = case.twin();
    assert_eq!(here.rows(REVIEWS), Rows::new());
    assert_eq!(here.rows(MARKS), case.m.rows(MARKS));
}

// Ca 6: hồi quy, xanh trên mã cũ. Gói cũ không có bản ghi nào của hai bảng.
#[test]
fn a_package_without_marks_leaves_this_machine_alone() {
    let case = Case::new();
    let here = case.twin();
    case.m.write(|tx| {
        tx.execute_batch("DELETE FROM wiki_suggestion_marks; DELETE FROM wiki_chapter_reviews;")?;
        Ok(())
    });
    case.m.save(case.c20, "Chương 20 gói viết thêm");
    let package = case.package();
    let before = here.state();
    here.import(&package, &[(case.item(case.c20), TakeIncoming)]);
    assert_eq!(here.state(), before);
    assert_eq!(Machine::restore(&package).state(), Default::default());
}

// Ca 7: khóa giữ ID gốc, chuyển hướng tới hồ sơ hiện hành đi cùng gói.
#[test]
fn a_mark_on_a_merged_profile_keeps_its_original_id() {
    let case = Case::new();
    let library = "SELECT owner_scope_id FROM objects WHERE object_id=?1";
    let kept = case.m.profile(case.m.id_of(library, case.sau), "Lão Sáu");
    merge_profiles(&case.m.vault, OpId::new(), case.sau, kept, 5).unwrap();
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    assert_eq!(here.rows(MARKS), case.m.rows(MARKS));
    let current = "SELECT to_profile_id FROM wiki_redirects WHERE from_profile_id=?1";
    assert_eq!(here.id_of(current, case.sau), kept);
}

// Bất biến 3: hồ sơ đã xóa vĩnh viễn ở máy. Lượt nhập vẫn chạy, chỉ bỏ đúng dấu đó.
#[test]
fn a_mark_on_a_profile_purged_here_is_dropped() {
    let case = Case::new();
    let here = Machine::empty();
    here.import(&case.package(), &[]);
    here.write(|tx| {
        tx.execute("DELETE FROM wiki_suggestion_marks", [])?;
        Ok(())
    });
    let operation = |now| ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: case.lan,
        reason: None,
        now,
    };
    archive_profile(&here.vault, &operation(6)).unwrap();
    purge_profile(&here.vault, &operation(7)).unwrap();
    let package = case.package();
    here.import(&package, &[(case.item(case.c20), TakeIncoming)]);
    let left = BTreeSet::from([
        row(cand(case.sau), "dismissed", None),
        row(OTHER_KEY.into(), "dismissed", None),
    ]);
    assert_eq!(here.marks(case.c20.doc_id), left);
    // Dấu không bao giờ nạp được thì lượt nhập sau không hỏi lại Chương.
    let waiting: Vec<_> = here.preview(&package).items.iter().map(|i| i.id).collect();
    assert!(!waiting.contains(&case.item(case.c20)));
}

// Bất biến 3 ở lúc chụp: Truyện xuất riêng không có hồ sơ đích thì bỏ dấu và nêu hồ sơ thiếu.
#[test]
fn a_story_package_drops_marks_missing_their_profile() {
    let case = Case::new();
    case.m.write(|tx| {
        tx.execute(
            "DELETE FROM scope_shared_refs WHERE object_id=?1",
            [case.sau.as_bytes()],
        )?;
        Ok(())
    });
    let package = case.package();
    let here = Machine::empty();
    let missing = here.preview(&package).missing_endpoints;
    let missing: Vec<_> = missing.into_iter().map(|end| (end.id, end.kind)).collect();
    assert_eq!(missing, [(case.sau, "wiki_profile".to_owned())]);
    here.import(&package, &[]);
    let left = BTreeSet::from([
        row(cand(case.lan), "later", Some(900)),
        row(OTHER_KEY.into(), "dismissed", None),
    ]);
    assert_eq!(here.marks(case.c20.doc_id), left);
}
