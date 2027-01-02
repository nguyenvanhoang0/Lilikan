//! N1 chụp một mốc Chương và xuất Markdown theo lô một tệp (P-A19).

mod files;
pub(super) mod markdown;
mod naming;
mod package_archive;
mod snapshot;
mod tree;

pub(super) use naming::{ExportGroup, read_prefix};
pub use package_archive::{PackageExport, PackageExportRequest};

use std::{
    num::NonZeroU32,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use self::{
    files::{Destination, inspect_destination, markdown_hash, occupied, output_directory, publish},
    markdown::to_markdown,
    naming::chapter_labels,
    snapshot::{
        Item, Manifest, Selection, Snapshot, invalid_snapshot, leftover_files, release_content,
    },
};
use super::{
    jobs::{JobBatch, JobPhase, JobRequest, JobStatus},
    storage::{DbFile, Vault},
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId, VolumeId},
    },
    foundation::n4_versions::{find_visible_revision, read_content},
};

/// Phạm vi xuất trong một Truyện ở nhánh được yêu cầu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum ExportScope {
    /// Một Chương.
    Chapter(ChapterId),
    /// Các Chương của một Quyển.
    Volume(VolumeId),
    /// Mọi Chương của Truyện trong phạm vi đã chọn.
    Story,
}

/// Ý định xuất. Giữ `job_id` cho cùng yêu cầu để tiếp tục sau khi bị ngắt.
pub struct MarkdownExportRequest {
    pub job_id: Uuid,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub scope: ExportScope,
    pub include_archived: bool,
    pub directory: PathBuf,
    /// Cho phép thay tệp trùng của yêu cầu mới. Để false khi chưa xác nhận.
    pub replace_existing: bool,
}

impl MarkdownExportRequest {
    fn selection(&self) -> Result<Selection, AppError> {
        Ok(Selection {
            directory: output_directory(&self.directory)?,
            story_id: self.story_id,
            context_id: self.context_id,
            scope: self.scope,
            include_archived: self.include_archived,
            replace_existing: self.replace_existing,
        })
    }
}

/// Lượt xuất Markdown đã chốt mốc. Kho chỉ đọc giữ mốc trong bộ nhớ, kho thường đã ghi vào kho.
pub struct MarkdownExport {
    job_id: Uuid,
    held: Option<Snapshot>,
}

impl MarkdownExport {
    /// Công bố các tệp. Hủy giữa hai tệp trả `op.cancelled`; tệp đích khác nội dung trả
    /// `conflict.state`. Ở kho chỉ đọc không ghi gì vào kho.
    pub fn run(self, vault: &Vault, cancel: &AtomicBool) -> Result<JobStatus, AppError> {
        match self.held {
            Some(snapshot) => run_in_memory(vault, self.job_id, snapshot, cancel),
            None => vault.run_markdown_export(self.job_id, cancel),
        }
    }
}

impl Vault {
    /// Như `enqueue_markdown_export`, nhưng kho chỉ đọc vẫn xuất được: mốc và tiến độ nằm trong
    /// bộ nhớ của lượt này (P-A90, ca 13).
    pub fn prepare_markdown_export(
        &self,
        req: MarkdownExportRequest,
    ) -> Result<MarkdownExport, AppError> {
        let job_id = req.job_id;
        let held = if self.is_read_only() {
            let selection = req.selection()?;
            let held = self.read(DbFile::Workspace, |conn| {
                Manifest::capture(conn, job_id, selection)
            })?;
            Some(held.ok_or_else(|| {
                AppError::new("vault.read_only").with_detail("Export job is stored in this vault")
            })?)
        } else {
            self.enqueue_markdown_export(req)?;
            None
        };
        Ok(MarkdownExport { job_id, held })
    }

    /// Thư mục của lượt xuất Markdown đã xong mà kho còn ghi, để mở lại sau khi khởi động.
    /// Không phải việc xuất hay chưa xong trả `conflict.state`; ID lạ trả `notfound.object`.
    pub fn markdown_export_directory(&self, job_id: Uuid) -> Result<PathBuf, AppError> {
        let status = self.job_status(job_id)?;
        let manifest = self.read(DbFile::Workspace, |conn| {
            let kind: String = conn.query_row(
                "SELECT job_kind FROM op_jobs WHERE job_id = ?1",
                [job_id.as_bytes()],
                |row| row.get(0),
            )?;
            if kind == "vault_export" {
                Manifest::load(conn, job_id)
            } else {
                Ok(None)
            }
        })?;
        manifest
            .filter(|_| status.phase == JobPhase::Done)
            .map(|manifest| manifest.selection.directory)
            .ok_or_else(|| {
                AppError::new("conflict.state").with_detail("Job is not a finished export")
            })
    }

    /// Chốt mốc nguồn và băm đích được phép thay trước khi ghi tệp. Trả ID việc đã lưu.
    /// Đích hoặc dữ liệu sai trả lỗi theo danh mục; tái dùng ID khác yêu cầu trả `conflict.state`.
    pub fn enqueue_markdown_export(&self, req: MarkdownExportRequest) -> Result<Uuid, AppError> {
        let selection = req.selection()?;
        let snapshot = self.read(DbFile::Workspace, |conn| {
            Manifest::capture(conn, req.job_id, selection)
        })?;
        self.enqueue_job(JobRequest {
            job_id: req.job_id,
            job_kind: "vault_export",
            scope_id: Some(req.story_id.0),
            format_code: Some("md"),
        })?;
        if let Some(snapshot) = snapshot {
            self.write(DbFile::Workspace, |tx| snapshot.save(tx, req.job_id))?;
        }
        Ok(req.job_id)
    }

    /// Tiếp tục chính mốc đã chốt, công bố từng tệp và ghi tiến độ theo lô.
    /// Hủy ở biên lô trả `op.cancelled`. Tệp đích khác nội dung trả `conflict.state`.
    pub fn run_markdown_export(
        &self,
        job_id: Uuid,
        cancel: &AtomicBool,
    ) -> Result<JobStatus, AppError> {
        let manifest = self.read(DbFile::Workspace, |conn| {
            Manifest::load(conn, job_id)?.ok_or_else(|| {
                AppError::new("notfound.object").with_detail("Unknown Markdown export job")
            })
        })?;
        let mut checked = false;
        let status = self.run_job(job_id, cancel, |tx, index| {
            if !checked {
                let missing = preflight(tx, job_id, &manifest, index)?;
                restore_missing_files(tx, job_id, &manifest, &missing)?;
                checked = true;
            }
            if index == manifest.item_count {
                let receipt =
                    export_receipt(tx, job_id, &manifest, &stored_names(tx, job_id, &manifest)?)?;
                return Ok(JobBatch::Done {
                    item_count: 0,
                    receipt,
                });
            }
            let item = Item::load(tx, job_id, index)?;
            let content = item.content.ok_or_else(invalid_snapshot)?;
            let bytes = to_markdown(&item.title, content)?;
            let hash = publish(
                &manifest.selection.directory,
                &item.file_name,
                job_id,
                bytes.as_bytes(),
                None,
                item.replace_hash.as_deref(),
            )?;
            Item::record_publication(tx, job_id, index, &hash)?;
            #[cfg(test)]
            if crate::common::breakpoint::hit("markdown_export.cancel_at_boundary").is_err() {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            if index + 1 == manifest.item_count {
                release_content(tx, job_id)?;
                let receipt =
                    export_receipt(tx, job_id, &manifest, &stored_names(tx, job_id, &manifest)?)?;
                Ok(JobBatch::Done {
                    item_count: 1,
                    receipt,
                })
            } else {
                Ok(JobBatch::More(NonZeroU32::MIN))
            }
        })?;
        if !checked {
            self.read(DbFile::Workspace, |conn| {
                let missing = preflight(conn, job_id, &manifest, status.item_count)?;
                if let Some((_, name)) = missing.first() {
                    let path = manifest.selection.directory.join(name);
                    return Err(AppError::new("io.unreadable").with_detail(format!(
                        "Published export file is missing: {}",
                        path.display()
                    )));
                }
                Ok(())
            })?;
        }
        Ok(status)
    }

    /// Dựng Markdown của một Doc ở đúng revision đã lưu bằng bộ chuyển của P-A19.
    /// Kiểm revision thuộc `(context_id, doc_id)`; chỉ trả `story_id`, `chapter_id`,
    /// `include_archived` và dùng `chapters.title` khi Doc là Doc chính được chọn bởi
    /// `ORDER BY position, doc_id LIMIT 1`.
    pub fn chapter_markdown(
        &self,
        context_id: ContextId,
        doc_id: DocId,
        revision_id: Uuid,
    ) -> Result<ChapterMarkdown, AppError> {
        self.read(DbFile::Workspace, |conn| {
            let revision = find_visible_revision(conn, context_id, doc_id, revision_id)?
                .ok_or_else(|| {
                    AppError::new("notfound.object")
                        .with_detail("Revision does not belong to this document and context")
                })?;
            let (doc_title, doc_lifecycle) = conn
                .query_row(
                    "SELECT d.title, o.lifecycle FROM docs d
                     JOIN objects o ON o.object_id = d.doc_id
                     WHERE d.doc_id = ?1 AND o.presence = 'present'",
                    [doc_id.to_bytes()],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )
                .optional()?
                .ok_or_else(|| AppError::new("notfound.object"))?;
            let main_chapter = main_chapter_for_doc(conn, context_id, doc_id)?;
            let (title, story_id, chapter_id, include_archived) = match main_chapter {
                Some((story_id, chapter_id, chapter_title, container_archived)) => (
                    chapter_title,
                    Some(story_id),
                    Some(chapter_id),
                    Some(container_archived || doc_lifecycle == "archived"),
                ),
                None => (doc_title, None, None, None),
            };
            let content = read_content(conn, &revision.content_key)?;
            // Chương chưa tên có cùng dòng đầu với tệp xuất (P-G29, ca 2). Chương có tên thì dòng đầu là tên, không
            // cần nhãn của cả Truyện.
            let heading = match chapter_id.filter(|_| title.trim().is_empty()) {
                Some(id) => chapter_labels(conn, context_id)?
                    .into_iter()
                    .find_map(|(chapter, label)| (chapter == id).then(|| label.heading())),
                None => None,
            };
            let markdown = to_markdown(heading.as_deref().unwrap_or(&title), content)?;
            Ok(ChapterMarkdown {
                markdown,
                revision_id: revision.revision_id,
                title,
                story_id,
                chapter_id,
                include_archived,
            })
        })
    }
}

/// Chuỗi Markdown của một Doc ở một revision đã lưu kèm Chương và cờ Lưu trữ nếu Doc là Doc chính.
#[derive(Debug, PartialEq, Eq)]
pub struct ChapterMarkdown {
    pub markdown: String,
    pub revision_id: Uuid,
    pub title: String,
    pub story_id: Option<StoryId>,
    pub chapter_id: Option<ChapterId>,
    pub include_archived: Option<bool>,
}

fn stored_names(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
) -> Result<Vec<String>, AppError> {
    (0..manifest.item_count)
        .map(|index| Ok(Item::load(conn, job_id, index)?.file_name))
        .collect()
}

// Cùng thứ tự với lượt ghi vào kho: xét mọi tệp trùng trước, rồi mới công bố tệp đầu tiên.
fn run_in_memory(
    vault: &Vault,
    job_id: Uuid,
    Snapshot { manifest, items }: Snapshot,
    cancel: &AtomicBool,
) -> Result<JobStatus, AppError> {
    let directory = &manifest.selection.directory;
    let mut conflicts = Vec::new();
    for (_, item) in &items {
        if matches!(destination_of(directory, item, false)?, Expected::Conflict) {
            conflicts.push(item.file_name.clone());
        }
    }
    if !conflicts.is_empty() {
        return Err(occupied(conflicts));
    }
    let mut names = Vec::with_capacity(items.len());
    for (_, item) in items {
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::new("op.cancelled"));
        }
        let content = item.content.ok_or_else(invalid_snapshot)?;
        let bytes = to_markdown(&item.title, content)?;
        publish(
            directory,
            &item.file_name,
            job_id,
            bytes.as_bytes(),
            None,
            item.replace_hash.as_deref(),
        )?;
        names.push(item.file_name);
    }
    let receipt = vault.read(DbFile::Workspace, |conn| {
        export_receipt(conn, job_id, &manifest, &names)
    })?;
    Ok(JobStatus {
        phase: JobPhase::Done,
        item_count: manifest.item_count,
        receipt,
    })
}

enum Expected {
    Free,
    Missing,
    Conflict,
}

// Đích có thể trống, đã đúng nội dung, hoặc là tệp mà tác giả đã đồng ý thay.
fn destination_of(directory: &Path, item: &Item, published: bool) -> Result<Expected, AppError> {
    Ok(
        match inspect_destination(&directory.join(&item.file_name))? {
            Destination::Missing if published => Expected::Missing,
            Destination::Missing => Expected::Free,
            Destination::Other => Expected::Conflict,
            Destination::File(actual) => {
                let expected = match &item.sha256 {
                    Some(hash) => hash.clone(),
                    None => {
                        let content = item.content.clone().ok_or_else(invalid_snapshot)?;
                        markdown_hash(to_markdown(&item.title, content)?.as_bytes())
                    }
                };
                let can_replace =
                    !published && item.replace_hash.as_deref() == Some(actual.as_str());
                if actual == expected || can_replace {
                    Expected::Free
                } else {
                    Expected::Conflict
                }
            }
        },
    )
}

/// Biên nhận của lượt đã xong. Khóa trống thì không ghi; không có khóa nào thì trả `None`.
fn export_receipt(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
    names: &[String],
) -> Result<Option<Value>, AppError> {
    let mut receipt = serde_json::Map::new();
    if matches!(manifest.selection.scope, ExportScope::Chapter(_))
        && let [name] = names
    {
        // Việc xuất một Chương ghi nguyên tên tệp đã làm sạch hay rút gọn (P-B51, TL 22/12).
        receipt.insert("file_name".into(), name.as_str().into());
    }
    let leftovers = leftover_files(conn, job_id, manifest, names)?;
    if !leftovers.is_empty() {
        receipt.insert("leftover_files".into(), leftovers.into());
    }
    if manifest.archived_count > 0 {
        receipt.insert("archived_count".into(), manifest.archived_count.into());
    }
    Ok((!receipt.is_empty()).then_some(Value::Object(receipt)))
}

fn main_chapter_for_doc(
    conn: &Connection,
    context_id: ContextId,
    doc_id: DocId,
) -> Result<Option<(StoryId, ChapterId, String, bool)>, AppError> {
    conn.query_row(
        "SELECT c.story_id, c.chapter_id, c.title,
                (co.lifecycle = 'archived' OR COALESCE(vo.lifecycle, 'active') = 'archived')
         FROM chapter_docs link
         JOIN chapter_placements p
           ON p.context_id = link.context_id AND p.chapter_id = link.chapter_id
         JOIN chapters c ON c.chapter_id = link.chapter_id
         JOIN objects co ON co.object_id = c.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = p.volume_id
         WHERE link.context_id = ?1
           AND link.doc_id = ?2
           AND c.detached = 0
           AND co.presence = 'present'
           AND (p.volume_id IS NULL OR (v.detached = 0 AND vo.presence = 'present'))
           AND link.doc_id = (
               SELECT main.doc_id FROM chapter_docs main
               WHERE main.context_id = link.context_id
                 AND main.chapter_id = link.chapter_id
                 AND main.role_code = 'main'
               ORDER BY main.position, main.doc_id
               LIMIT 1
           )",
        params![context_id.to_bytes(), doc_id.to_bytes()],
        |row| {
            Ok((
                StoryId::from_bytes(row.get(0)?),
                ChapterId::from_bytes(row.get(1)?),
                row.get(2)?,
                row.get(3)?,
            ))
        },
    )
    .optional()
    .map_err(Into::into)
}

fn preflight(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
    completed: i64,
) -> Result<Vec<(i64, String)>, AppError> {
    if !(0..=manifest.item_count).contains(&completed) {
        return Err(invalid_snapshot());
    }
    let directory = &manifest.selection.directory;
    let mut missing = Vec::new();
    let mut conflicts = Vec::new();
    for index in 0..manifest.item_count {
        let item = Item::load(conn, job_id, index)?;
        let published = index < completed;
        if published && item.sha256.is_none() {
            return Err(invalid_snapshot());
        }
        match destination_of(directory, &item, published)? {
            Expected::Missing => missing.push((index, item.file_name)),
            Expected::Free => {}
            Expected::Conflict => conflicts.push(item.file_name),
        }
    }
    if !conflicts.is_empty() {
        return Err(occupied(conflicts));
    }
    Ok(missing)
}

fn restore_missing_files(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
    missing: &[(i64, String)],
) -> Result<(), AppError> {
    for (index, name) in missing {
        let item = Item::load(conn, job_id, *index)?;
        let hash = item.sha256.ok_or_else(invalid_snapshot)?;
        let content = item.content.ok_or_else(invalid_snapshot)?;
        let bytes = to_markdown(&item.title, content)?;
        publish(
            &manifest.selection.directory,
            name,
            job_id,
            bytes.as_bytes(),
            Some(&hash),
            None,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod test_support {
    use std::fs;

    use rusqlite::params;
    use serde_json::{Value, json};

    use super::*;
    use crate::{
        common::id::OpId,
        foundation::{
            n2_library::{
                LibChapterCreateReq, LibChapterCreateRes, LibChapterMoveReq, LibStoryCreateReq,
                LibStoryGetReq, lib_chapter_create, lib_chapter_move, lib_story_create,
                lib_story_get,
            },
            n3_editor::{DocTarget, EdDocSaveReq, Editor, SaveKind},
            n4_versions::read_main_tip,
        },
    };

    const FIXTURES: &str = include_str!("tests/expected.json");

    pub(super) fn expected(case: &str) -> String {
        serde_json::from_str::<Value>(FIXTURES).unwrap()[case]
            .as_str()
            .unwrap()
            .to_owned()
    }

    pub(super) fn assert_markdown(case: &str, content: Value) {
        let actual = to_markdown("Ra khơi", content).unwrap();
        assert_eq!(actual, expected(case));
        if let Some(output) = std::env::var_os("LILIKAN_EXPORT_TEST_FIXTURES") {
            fs::write(PathBuf::from(output).join(case), actual).unwrap();
        }
    }

    pub(super) fn doc(blocks: Vec<Value>) -> Value {
        json!({"type": "doc", "content": blocks})
    }

    pub(super) fn paragraph(id: &str, children: Vec<Value>) -> Value {
        json!({"type": "paragraph", "attrs": {"id": id}, "content": children})
    }

    pub(super) fn text(value: &str) -> Value {
        json!({"type": "text", "text": value})
    }

    pub(super) fn plain() -> Value {
        doc(vec![paragraph("one", vec![text("Ren trả kiếm.")])])
    }

    pub(super) fn scene() -> Value {
        doc(vec![
            paragraph("one", vec![text("trước")]),
            json!({"type": "sceneBreak"}),
            paragraph("two", vec![text("sau")]),
        ])
    }

    pub(super) fn unicode() -> Value {
        doc(vec![paragraph(
            "one",
            vec![text("a\u{302}\u{301} | ấ 👩‍💻\u{a0}X\u{202f}Y\u{2007}Z")],
        )])
    }

    pub(super) struct TestDirectory(pub(super) PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("lilikan-export-{}", Uuid::new_v4()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    pub(super) struct StoryFixture {
        pub(super) _root: TestDirectory,
        pub(super) vault: Vault,
        pub(super) output: PathBuf,
        pub(super) story_id: StoryId,
        pub(super) context_id: ContextId,
        pub(super) first: LibChapterCreateRes,
        pub(super) second: LibChapterCreateRes,
        pub(super) third: LibChapterCreateRes,
    }

    impl StoryFixture {
        pub(super) fn new() -> Self {
            let root = TestDirectory::new();
            let output = root.0.join("export");
            fs::create_dir(&output).unwrap();
            let vault = Vault::open(root.0.join("vault")).unwrap();
            let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
                .unwrap()
                .story_id;
            let context_id = lib_story_get(&vault, LibStoryGetReq { story_id })
                .unwrap()
                .context_id;
            let create = |title: &str, content| {
                let chapter = lib_chapter_create(
                    &vault,
                    LibChapterCreateReq {
                        op_id: OpId::new(),
                        story_id,
                        context_id: None,
                        volume_id: None,
                    },
                    2,
                )
                .unwrap();
                vault
                    .write(DbFile::Workspace, |tx| {
                        tx.execute(
                            "UPDATE chapters SET title = ?1 WHERE chapter_id = ?2",
                            params![title, chapter.chapter_id.to_bytes()],
                        )?;
                        Ok(())
                    })
                    .unwrap();
                save(&vault, context_id, chapter.doc_id, content);
                chapter
            };
            let second = create("Chương 2: Ra khơi?", plain());
            let first = create("Gặp lại", unicode());
            let third = create("Gặp lại", scene());
            lib_chapter_move(
                &vault,
                LibChapterMoveReq {
                    op_id: OpId::new(),
                    story_id,
                    context_id: None,
                    chapter_id: first.chapter_id,
                    volume_id: None,
                    before_chapter_id: Some(second.chapter_id),
                },
                3,
            )
            .unwrap();
            Self {
                _root: root,
                vault,
                output,
                story_id,
                context_id,
                first,
                second,
                third,
            }
        }

        pub(super) fn request(&self) -> MarkdownExportRequest {
            MarkdownExportRequest {
                job_id: Uuid::new_v4(),
                story_id: self.story_id,
                context_id: None,
                scope: ExportScope::Story,
                include_archived: false,
                directory: self.output.clone(),
                replace_existing: false,
            }
        }

        pub(super) fn run(&self, request: MarkdownExportRequest) -> JobStatus {
            let job = self.vault.enqueue_markdown_export(request).unwrap();
            self.vault
                .run_markdown_export(job, &AtomicBool::new(false))
                .unwrap()
        }

        pub(super) fn names(&self) -> Vec<String> {
            let mut names = fs::read_dir(&self.output)
                .unwrap()
                .map(|file| file.unwrap().file_name().into_string().unwrap())
                .collect::<Vec<_>>();
            names.sort();
            names
        }
    }

    pub(super) fn save(
        vault: &Vault,
        context_id: ContextId,
        doc_id: crate::common::id::DocId,
        content: Value,
    ) {
        let editor = Editor::new(vault.clone());
        let expected_rev = vault
            .read(DbFile::Workspace, |conn| {
                Ok(read_main_tip(conn, context_id, doc_id)?.revision_id)
            })
            .unwrap();
        let target = DocTarget { context_id, doc_id };
        let pane_id = "export-test";
        let edit_token = editor.acquire_edit_rights(target, pane_id).unwrap();
        editor
            .ed_doc_save(EdDocSaveReq {
                op_id: OpId::new(),
                target,
                pane_id: pane_id.to_owned(),
                edit_token,
                expected_rev,
                save_kind: SaveKind::Auto,
                content,
            })
            .unwrap();
    }
}

#[cfg(test)]
mod tests;
