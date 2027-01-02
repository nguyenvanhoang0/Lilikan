#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use std::{
    fs,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            import::{
                ImportDecision, ImportRequest, ImportResult, stage_import_package, vault_import,
                vault_import_preview,
            },
            jobs::JobPhase,
            package::{
                CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope, RestoreCodecRegistry,
            },
            rebuild::{
                RestoreIdentity, RestoreRegistration, RestoreRegistry, RestoreVaultRequest,
                VerifiedWorkspace, vault_backup_restore,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibChapterCreateReq, LibStoryCreateReq, lib_chapter_create, lib_story_create,
        },
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
    },
};
use rusqlite::{Connection, params};
use serde_json::json;
use uuid::Uuid;

#[path = "import_package/reconciliation.rs"]
mod reconciliation;

#[path = "import_package/incoming.rs"]
mod incoming;

#[path = "import_package/received_titles.rs"]
mod received_titles;

#[path = "import_package/wiki.rs"]
mod wiki;

#[path = "import_package/config.rs"]
mod config;

#[path = "import_package/shelf.rs"]
mod shelf;

#[path = "import_package/story_copy.rs"]
mod story_copy;

struct TestDirectory(PathBuf);

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Fixture {
    vault: Vault,
    root: TestDirectory,
}

struct TestRegistry(PathBuf, Uuid);

impl RestoreRegistry for TestRegistry {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, _: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(self.1))
    }

    fn publish(&self, workspace: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Ok(fs::rename(workspace.directory(), &self.0)?)
    }
}

impl Fixture {
    fn from_package(package: &Path) -> Result<Self, AppError> {
        Self::from_package_with(package, Uuid::new_v4(), &RestoreCodecRegistry::default())
    }

    fn from_package_with(
        package: &Path,
        vault_id: Uuid,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<Self, AppError> {
        let root =
            TestDirectory(std::env::temp_dir().join(format!("lilikan-p-a25-{}", Uuid::new_v4())));
        let folder = root.0.join("vault");
        fs::create_dir_all(&folder)?;
        let registry = TestRegistry(root.0.join("workspace"), vault_id);
        vault_backup_restore(
            &RestoreVaultRequest {
                job_id: Uuid::new_v4(),
                package_directory: package,
                vault_folder: &folder,
                staging_root: &root.0.join("staging"),
            },
            codecs,
            &registry,
        )?;
        Ok(Self {
            vault: Vault::open(&registry.0)?,
            root,
        })
    }

    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("lilikan-p-a25-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        template::seed(&root.join("workspace"));
        let vault = Vault::open(root.join("workspace")).unwrap();
        vault.write(DbFile::Workspace, |tx| {
            let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            tx.execute(
                "INSERT INTO vault_info (singleton, vault_id, format_version, created_utc_ms, created_app_version)
                 VALUES (1, ?1, ?2, 1, ?3)",
                params![Uuid::new_v4().as_bytes(), version, env!("CARGO_PKG_VERSION")],
            )?;
            Ok(())
        }).unwrap();
        Self {
            vault,
            root: TestDirectory(root),
        }
    }

    fn story(&self) -> StoryId {
        lib_story_create(&self.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id
    }

    fn package(&self, story: StoryId, codecs: &CodecRegistry<'_>) -> PathBuf {
        self.capture_scope(PackageScope::Story(story.0), codecs)
    }

    fn capture_scope(&self, scope: PackageScope, codecs: &CodecRegistry<'_>) -> PathBuf {
        lilikan_core::foundation::n1_vault::package::capture_package(
            &self.vault,
            &CaptureRequest {
                destination: &self.root.0,
                job_id: Uuid::new_v4(),
                scope,
                history: HistoryPolicy::Full,
                policy_version: 1,
                config_version: 1,
            },
            codecs,
            || false,
        )
        .unwrap()
        .directory
    }

    fn read<T>(&self, read: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> T {
        self.vault
            .read(DbFile::Workspace, |db| Ok(read(db)?))
            .unwrap()
    }

    fn number(&self, sql: &str) -> i64 {
        self.read(|db| db.query_row(sql, [], |row| row.get(0)))
    }

    fn import(
        &self,
        path: &Path,
        _: &CodecRegistry<'_>,
        decisions: &[(Uuid, &str)],
        allow_partial: bool,
    ) -> Result<ImportResult, AppError> {
        self.import_with_owner(
            path,
            &RestoreCodecRegistry::default(),
            decisions,
            allow_partial,
        )
    }

    fn import_with_owner(
        &self,
        path: &Path,
        codecs: &RestoreCodecRegistry<'_>,
        decisions: &[(Uuid, &str)],
        allow_partial: bool,
    ) -> Result<ImportResult, AppError> {
        let decisions = decisions
            .iter()
            .map(|&(id, decision)| {
                let decision = match decision {
                    "keep_local" => ImportDecision::KeepLocal,
                    "take_incoming" => ImportDecision::TakeIncoming,
                    "copy" => ImportDecision::Copy,
                    _ => {
                        return Err(
                            AppError::new("internal.bug").with_detail("Unknown test decision")
                        );
                    }
                };
                Ok((id, decision))
            })
            .collect::<Result<_, _>>()?;
        let staged = stage_import_package(&self.vault, path, Uuid::new_v4(), codecs)?;
        vault_import(
            &self.vault,
            staged,
            codecs,
            &ImportRequest {
                decisions,
                allow_partial,
            },
        )
    }
}

struct ChapterPackage {
    story: StoryId,
    chapter: Uuid,
    doc: DocTarget,
    path: PathBuf,
}

impl ChapterPackage {
    fn capture(fixture: &Fixture) -> Self {
        let story = fixture.story();
        let chapter = lib_chapter_create(
            &fixture.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: story,
                context_id: None,
                volume_id: None,
            },
            2,
        )
        .unwrap()
        .chapter_id
        .0;
        let doc = fixture.read(|db| {
            db.query_row("SELECT context_id, doc_id FROM doc_heads", [], |row| {
                Ok(DocTarget {
                    context_id: ContextId::from_bytes(row.get(0)?),
                    doc_id: DocId::from_bytes(row.get(1)?),
                })
            })
        });
        let path = fixture.package(story, &CodecRegistry::default());
        Self {
            story,
            chapter,
            doc,
            path,
        }
    }

    fn edit_local(&self, fixture: &Fixture) -> Uuid {
        self.edit_with_kind(fixture, SaveKind::Manual)
    }

    fn edit_with_kind(&self, fixture: &Fixture, save_kind: SaveKind) -> Uuid {
        self.edit_text(fixture, save_kind, "Bản giữ lại")
    }

    fn edit_text(&self, fixture: &Fixture, save_kind: SaveKind, text: &str) -> Uuid {
        let editor = Editor::new(fixture.vault.clone());
        let pane = "import-test";
        let head = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target: self.doc,
                pane_id: pane.into(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap();
        editor.ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(), target: self.doc, pane_id: pane.into(),
            edit_token: editor.acquire_edit_rights(self.doc, pane).unwrap(),
            expected_rev: head.revision_id, save_kind,
            content: json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":text}]}]}),
        }).unwrap().revision_id
    }
}

fn head(fixture: &Fixture) -> (Uuid, Uuid, String) {
    fixture.read(|db| {
        db.query_row(
            "SELECT r.revision_id, r.version_id, r.content_key FROM doc_heads h
         JOIN doc_revisions r ON r.revision_id = h.working_revision_id",
            [],
            |row| {
                Ok((
                    Uuid::from_bytes(row.get(0)?),
                    Uuid::from_bytes(row.get(1)?),
                    row.get(2)?,
                ))
            },
        )
    })
}

fn index_notices(fixture: &Fixture) -> i64 {
    fixture.number("SELECT count(*) FROM core_events WHERE event_kind = 'import.completed'")
}

// Nghiệm thu P-A25 ca 1: dữ liệu, biên nhận và dấu báo chỉ mục bền sau lượt nhập.
#[test]
fn c01_imports_into_empty_workspace() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let target = Fixture::new();
    target
        .import(&package.path, &CodecRegistry::default(), &[], false)
        .unwrap();
    assert_eq!(
        target.number("SELECT count(*) FROM chapters"),
        1,
        "import must write the chapter"
    );
    assert_eq!(target.number("SELECT count(*) FROM doc_heads"), 1);
    assert_eq!(target.number("SELECT count(*) FROM import_receipts"), 1);
    assert_eq!(
        target.number("SELECT count(*) FROM op_item_results"),
        target.number("SELECT item_count FROM op_jobs")
    );
    assert!(index_notices(&target) > 0);
}

fn business_snapshot(fixture: &Fixture) -> (Vec<i64>, Vec<String>) {
    let counts = [
        "objects",
        "scopes",
        "stories",
        "contexts",
        "chapters",
        "chapter_docs",
        "chapter_placements",
        "docs",
        "doc_placements",
        "doc_versions",
        "doc_revisions",
        "doc_version_tips",
        "doc_heads",
        "content_blobs",
        "core_events",
    ]
    .map(|table| fixture.number(&format!("SELECT count(*) FROM {table}")))
    .to_vec();
    let keys = fixture.read(|db| {
        let mut stmt = db.prepare("SELECT content_key FROM content_blobs ORDER BY content_key")?;
        stmt.query_map([], |row| row.get(0))?.collect()
    });
    (counts, keys)
}

// Nghiệm thu P-A25 ca 2: lượt cập nhật không nhân đôi hàng nghiệp vụ hay khóa nội dung.
#[test]
fn c02_same_package_reuses_every_item() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let fixture = Fixture::new();
    let codecs = CodecRegistry::default();
    fixture.import(&package.path, &codecs, &[], false).unwrap();
    assert_eq!(
        fixture.number("SELECT count(*) FROM chapters"),
        1,
        "first import must write business rows"
    );
    let before = business_snapshot(&fixture);
    let preview = vault_import_preview(
        &fixture.vault,
        &package.path,
        &codecs,
        &RestoreCodecRegistry::default(),
    )
    .unwrap();
    assert!(
        preview
            .matches
            .iter()
            .any(|item| item.id == package.chapter && !item.can_reuse)
    );
    fixture.import(&package.path, &codecs, &[], false).unwrap();
    assert_eq!(business_snapshot(&fixture), before);
    assert_eq!(fixture.number("SELECT count(*) FROM import_receipts"), 2);
    let jobs = fixture.read(|db| {
        let mut stmt = db.prepare("SELECT job_id FROM import_receipts ORDER BY rowid")?;
        stmt.query_map([], |row| row.get::<_, Vec<u8>>(0))?
            .collect::<Result<Vec<_>, _>>()
    });
    let counts = |job: &Vec<u8>, reuse| {
        fixture.read(|db|
        db.query_row("SELECT count(*) FROM op_item_results WHERE job_id = ?1 AND (?2 = 0 OR result = 'reuse')",
            params![job, reuse], |row| row.get::<_, i64>(0)))
    };
    assert!(counts(&jobs[0], 0) > 0);
    assert_eq!(counts(&jobs[1], 1), counts(&jobs[0], 0));
    assert_eq!(counts(&jobs[1], 1), counts(&jobs[1], 0));
}

// Nghiệm thu P-A25 ca 3: giữ đầu hiện tại là hồi quy xanh; biên nhận mới phải ghi quyết định.
#[test]
fn c03_keep_local_records_the_skip() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let fixture = Fixture::from_package(&package.path).unwrap();
    let old = head(&fixture).0;
    assert_ne!(package.edit_local(&source), old);
    let incoming = source.package(package.story, &CodecRegistry::default());
    fixture
        .import(
            &incoming,
            &CodecRegistry::default(),
            &[(package.doc.doc_id.0, "keep_local")],
            false,
        )
        .unwrap();
    assert_eq!(head(&fixture).0, old);
    assert!(
        fixture.number("SELECT count(*) FROM op_item_results WHERE result = 'keep_local'") > 0,
        "the skipped document must have a receipt"
    );
}

// Nghiệm thu P-A25 ca 4: nối một revision mới, giữ ID bản đang sửa và lịch sử.
#[test]
fn c04_take_incoming_appends_a_revision() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let fixture = Fixture::from_package(&package.path).unwrap();
    let (local, version, _) = head(&fixture);
    assert_ne!(package.edit_local(&source), local);
    let incoming_key = head(&source).2;
    let incoming = source.package(package.story, &CodecRegistry::default());
    fixture
        .import(
            &incoming,
            &CodecRegistry::default(),
            &[(package.doc.doc_id.0, "take_incoming")],
            false,
        )
        .unwrap();
    let (new, new_version, key) = head(&fixture);
    assert_ne!(new, local, "take_incoming must publish a new revision");
    assert_eq!((new_version, key), (version, incoming_key));
    let parent = fixture.read(|db| {
        db.query_row(
            "SELECT parent_revision_id FROM doc_revisions WHERE revision_id = ?1",
            [new.as_bytes()],
            |row| row.get::<_, [u8; 16]>(0),
        )
    });
    assert_eq!(parent, *local.as_bytes());
    assert_eq!(fixture.number("SELECT count(*) FROM doc_revisions"), 2);
}

// Nghiệm thu P-A25 ca 5: giữ Chương và Doc gốc, ánh xạ Doc và liên kết của Chương sao chép.
#[test]
fn c05_copy_remaps_internal_endpoints() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let fixture = Fixture::from_package(&package.path).unwrap();
    assert_ne!(package.edit_local(&source), head(&fixture).0);
    let incoming = source.package(package.story, &CodecRegistry::default());
    fixture
        .import(
            &incoming,
            &CodecRegistry::default(),
            &[(package.chapter, "copy")],
            false,
        )
        .unwrap();
    assert_eq!(
        fixture.number("SELECT count(*) FROM chapters"),
        2,
        "copy should allocate a chapter ID"
    );
    assert_eq!(fixture.number("SELECT count(*) FROM docs"), 2);
    assert_eq!(
        fixture.number("SELECT count(DISTINCT doc_id) FROM chapter_docs"),
        2
    );
    assert!(fixture.read(|db| db.query_row(
        "SELECT EXISTS(SELECT 1 FROM chapter_docs WHERE chapter_id = ?1 AND doc_id = ?2)",
        params![package.chapter.as_bytes(), package.doc.doc_id.to_bytes()],
        |row| row.get::<_, bool>(0),
    )));
    let (copied_doc, content): ([u8; 16], String) = fixture.read(|db| {
        db.query_row(
            "SELECT link.doc_id, r.content_key FROM chapter_docs link
         JOIN doc_heads h ON h.doc_id = link.doc_id AND h.context_id = link.context_id
         JOIN doc_revisions r ON r.revision_id = h.working_revision_id
         WHERE link.chapter_id <> ?1",
            [package.chapter.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    });
    assert_ne!(copied_doc, package.doc.doc_id.to_bytes());
    assert_eq!(content, head(&source).2);
}

// Ca kề bên P-A25 ca 1: giữ phạm vi Thư viện duy nhất khi nhận Truyện từ kho khác.
#[test]
fn imports_a_story_into_an_unrelated_library() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let target = Fixture::new();
    target.story();
    let library = target.read(|db| {
        db.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get::<_, Vec<u8>>(0),
        )
    });
    target
        .import(&package.path, &CodecRegistry::default(), &[], false)
        .unwrap();
    assert_eq!(target.number("SELECT count(*) FROM stories"), 2);
    assert_eq!(
        target.number("SELECT count(*) FROM scopes WHERE scope_kind = 'library'"),
        1
    );
    assert_eq!(
        target.read(|db| db.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get::<_, Vec<u8>>(0),
        )),
        library
    );
}

// Nghiệm thu P-A25 ca 4 kề bên: trùng ID revision là xung đột định danh.
#[test]
fn revision_identity_conflict_leaves_the_item_and_imports_independent_items() {
    use sha2::{Digest, Sha256};

    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let fixture = Fixture::from_package(&package.path).unwrap();
    let old = head(&fixture);
    // Đặt cùng tên ở hai bản để lượt Thêm ở nguồn tạo một Chương độc lập.
    for target in [&source, &fixture] {
        target
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title = 'Chương đầu' WHERE chapter_id = ?1",
                    [package.chapter.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
    }
    let next = lib_chapter_create(
        &source.vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: package.story,
            context_id: None,
            volume_id: None,
        },
        40,
    )
    .unwrap();
    assert_ne!(next.doc_id, package.doc.doc_id);
    let incoming = source.package(package.story, &CodecRegistry::default());
    let manifest = incoming.join("manifest.json");
    let mut header: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    let mut updated = false;
    for entry in header["files"].as_array_mut().unwrap() {
        let relative = entry["path"].as_str().unwrap();
        if !relative.starts_with("records/documents/") {
            continue;
        }
        let path = incoming.join(relative);
        let mut output = String::new();
        let mut changed = false;
        for line in fs::read_to_string(&path).unwrap().lines() {
            let mut row: serde_json::Value = serde_json::from_str(line).unwrap();
            if row["kind"] == "doc_revision" && row["id"] == old.0.to_string() {
                row["saved_utc_ms"] = json!(row["saved_utc_ms"].as_i64().unwrap() + 1);
                changed = true;
            }
            output.push_str(&row.to_string());
            output.push('\n');
        }
        if changed {
            fs::write(&path, &output).unwrap();
            entry["bytes"] = json!(output.len());
            entry["sha256"] = json!(format!("{:x}", Sha256::digest(output.as_bytes())));
            updated = true;
        }
    }
    assert!(updated);
    fs::write(&manifest, header.to_string()).unwrap();
    let result = fixture
        .import(
            &incoming,
            &CodecRegistry::default(),
            &[(package.doc.doc_id.0, "take_incoming")],
            false,
        )
        .unwrap();
    let receipt = result.status.receipt.unwrap();
    // Nghiệm thu P-G46: ca 7, trùng định danh có lý do riêng và gom về Chương chứa Doc.
    assert_eq!(
        receipt["leftover_items"],
        json!([{
            "kind": "chapter", "id": package.chapter, "title": "Chương đầu", "chapter_no": 1,
            "story_title": null, "reason": "identity",
        }])
    );
    assert!(
        receipt["unresolved_items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| {
                let key = item["item_key"].as_str().unwrap();
                key.starts_with("doc_revision:")
                    && key.contains(&old.0.to_string())
                    && item["outcome"]
                        == json!({"code": "conflict.state", "detail": {"kind": "identity"}})
            })
    );
    let revision = fixture.read(|db| {
        db.query_row(
            "SELECT working_revision_id FROM doc_heads WHERE doc_id = ?1",
            [package.doc.doc_id.to_bytes()],
            |row| row.get::<_, [u8; 16]>(0),
        )
    });
    assert_eq!(Uuid::from_bytes(revision), old.0);
    assert_eq!(fixture.number("SELECT count(*) FROM chapters"), 2);
    assert_eq!(fixture.number("SELECT count(*) FROM doc_revisions"), 2);
    assert!(fixture.number(
        "SELECT count(*) FROM op_item_results WHERE result LIKE '%conflict.state%' AND result LIKE '%identity%'",
    ) > 0);
}
