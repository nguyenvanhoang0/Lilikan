#![cfg(test)]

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
            import::{ImportPreview, vault_import_preview},
            package::{CaptureRequest, CodecRegistry, HistoryPolicy, PackageScope},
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

#[path = "import_package/wiki.rs"]
mod wiki;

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

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("lilikan-p-a25-{}", Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let vault = Vault::open(root.join("workspace")).unwrap();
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
        lilikan_core::foundation::n1_vault::package::capture_package(
            &self.vault,
            &CaptureRequest {
                destination: &self.root.0,
                job_id: Uuid::new_v4(),
                scope: PackageScope::Story(story.0),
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

    // Đối chứng P-A18. Các xác nhận bên dưới đọc kết quả nghiệp vụ từ SQLite.
    fn import(
        &self,
        path: &Path,
        codecs: &CodecRegistry<'_>,
        _decisions: &[(Uuid, &str)],
        _allow_partial: bool,
    ) -> Result<ImportPreview, AppError> {
        vault_import_preview(&self.vault, path, codecs)
    }
}

struct ChapterPackage {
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
        Self { chapter, doc, path }
    }

    fn edit_local(&self, fixture: &Fixture) -> Uuid {
        let editor = Editor::new(fixture.vault.clone());
        let pane = "import-test";
        let head = editor
            .ed_doc_open(EdDocOpenReq {
                target: self.doc,
                pane_id: pane.into(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap();
        editor.ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(), target: self.doc, pane_id: pane.into(),
            edit_token: editor.acquire_edit_rights(self.doc, pane).unwrap(),
            expected_rev: head.revision_id, save_kind: SaveKind::Manual,
            content: json!({"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Bản giữ lại"}]}]}),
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
    assert!(target.number("SELECT count(*) FROM import_receipts") > 0);
    assert_eq!(
        target.number("SELECT count(*) FROM import_receipts"),
        target.number("SELECT count(*) FROM op_item_results")
    );
    assert!(index_notices(&target) > 0);
}

// Nghiệm thu P-A25 ca kề bên ca 1: lỗi chính ở bước ghi biên nhận làm lùi mục.
#[test]
fn receipt_failure_rolls_back_the_item() {
    let source = Fixture::new();
    let package = ChapterPackage::capture(&source);
    let target = Fixture::new();
    target
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER reject_import_receipt BEFORE INSERT ON import_receipts
             BEGIN SELECT RAISE(ABORT, 'p-a25 receipt trigger'); END;",
            )?;
            Ok(())
        })
        .unwrap();
    let failure = target
        .import(&package.path, &CodecRegistry::default(), &[], false)
        .expect_err("SQLite receipt trigger must be reached");
    assert!(
        failure
            .detail
            .unwrap_or_default()
            .contains("p-a25 receipt trigger")
    );
    assert_eq!(target.number("SELECT count(*) FROM stories"), 0);
    assert_eq!(target.number("SELECT count(*) FROM import_receipts"), 0);
    assert_eq!(index_notices(&target), 0);
}

// Nghiệm thu P-A25 ca 2: lượt cập nhật không nhân đôi hàng nghiệp vụ hay khóa nội dung.
#[test]
fn c02_same_package_reuses_every_item() {
    let fixture = Fixture::new();
    let package = ChapterPackage::capture(&fixture);
    let before = head(&fixture);
    let codecs = CodecRegistry::default();
    let preview = vault_import_preview(&fixture.vault, &package.path, &codecs).unwrap();
    assert!(
        preview
            .matches
            .iter()
            .any(|item| item.id == package.chapter && !item.can_reuse)
    );
    fixture.import(&package.path, &codecs, &[], false).unwrap();
    fixture.import(&package.path, &codecs, &[], false).unwrap();
    assert_eq!(head(&fixture), before);
    assert_eq!(fixture.number("SELECT count(*) FROM chapters"), 1);
    assert_eq!(fixture.number("SELECT count(*) FROM doc_revisions"), 1);
    assert!(
        fixture.number("SELECT count(*) FROM import_receipts WHERE result = 'reuse'") > 0,
        "import should positively classify the unchanged rows"
    );
    assert_eq!(
        fixture.number("SELECT count(*) FROM import_receipts WHERE result <> 'reuse'"),
        0
    );
    assert_eq!(index_notices(&fixture), 0);
}

// Nghiệm thu P-A25 ca 3: giữ đầu hiện tại là hồi quy xanh; biên nhận mới phải ghi quyết định.
#[test]
fn c03_keep_local_records_the_skip() {
    let fixture = Fixture::new();
    let package = ChapterPackage::capture(&fixture);
    let old = package.edit_local(&fixture);
    fixture
        .import(
            &package.path,
            &CodecRegistry::default(),
            &[(package.doc.doc_id.0, "keep_local")],
            false,
        )
        .unwrap();
    assert_eq!(head(&fixture).0, old);
    assert!(
        fixture.number("SELECT count(*) FROM import_receipts WHERE result = 'keep_local'") > 0,
        "the skipped document must have a receipt"
    );
}

// Nghiệm thu P-A25 ca 4: nối một revision mới, giữ ID bản đang sửa và lịch sử.
#[test]
fn c04_take_incoming_appends_a_revision() {
    let fixture = Fixture::new();
    let package = ChapterPackage::capture(&fixture);
    let incoming_key = head(&fixture).2;
    let local = package.edit_local(&fixture);
    let version = head(&fixture).1;
    fixture
        .import(
            &package.path,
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
    assert_eq!(fixture.number("SELECT count(*) FROM doc_revisions"), 3);
}

// Nghiệm thu P-A25 ca 5: giữ Chương và Doc gốc, ánh xạ Doc và liên kết của Chương sao chép.
#[test]
fn c05_copy_remaps_internal_endpoints() {
    let fixture = Fixture::new();
    let package = ChapterPackage::capture(&fixture);
    package.edit_local(&fixture);
    fixture
        .import(
            &package.path,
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
}
