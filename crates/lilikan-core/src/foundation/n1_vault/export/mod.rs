//! N1 chụp một mốc Chương và xuất Markdown theo lô một tệp (P-A19).

mod files;
mod markdown;
mod snapshot;

use std::{collections::HashMap, num::NonZeroU32, path::PathBuf, sync::atomic::AtomicBool};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use self::{
    files::{Destination, inspect_destination, markdown_hash, occupied, output_directory, publish},
    markdown::to_markdown,
    snapshot::{Item, Manifest, Selection, invalid_snapshot, release_content},
};
use super::{
    jobs::{JobBatch, JobRequest, JobStatus},
    storage::{DbFile, Vault},
};
use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, StoryId, VolumeId},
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

impl Vault {
    /// Chốt vị trí, Doc, ngôn ngữ và revision trước khi ghi tệp. Trả ID việc đã lưu.
    /// Đích hoặc dữ liệu sai trả lỗi theo danh mục; tái dùng ID khác yêu cầu trả `conflict.state`.
    pub fn enqueue_markdown_export(&self, req: MarkdownExportRequest) -> Result<Uuid, AppError> {
        let selection = Selection {
            directory: output_directory(&req.directory)?,
            story_id: req.story_id,
            context_id: req.context_id,
            scope: req.scope,
            include_archived: req.include_archived,
            replace_existing: req.replace_existing,
        };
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
        let mut replacements = HashMap::new();
        let status = self.run_job(job_id, cancel, |tx, index| {
            if !checked {
                let plan = preflight(tx, job_id, &manifest, index)?;
                restore_missing_files(tx, job_id, &manifest, &plan.missing)?;
                replacements = plan.replacements;
                checked = true;
            }
            if index == manifest.item_count {
                return Ok(JobBatch::Done {
                    item_count: 0,
                    receipt: None,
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
                replacements.get(&index).map(String::as_str),
            )?;
            Item::record_publication(tx, job_id, index, &hash)?;
            #[cfg(test)]
            if crate::common::breakpoint::hit("markdown_export.cancel_at_boundary").is_err() {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            if index + 1 == manifest.item_count {
                release_content(tx, job_id)?;
                Ok(JobBatch::Done {
                    item_count: 1,
                    receipt: None,
                })
            } else {
                Ok(JobBatch::More(NonZeroU32::MIN))
            }
        })?;
        if !checked {
            self.read(DbFile::Workspace, |conn| {
                let plan = preflight(conn, job_id, &manifest, status.item_count)?;
                if let Some((_, name)) = plan.missing.first() {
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
}

#[derive(Default)]
struct PublicationPlan {
    missing: Vec<(i64, String)>,
    replacements: HashMap<i64, String>,
}

fn preflight(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
    completed: i64,
) -> Result<PublicationPlan, AppError> {
    if !(0..=manifest.item_count).contains(&completed) {
        return Err(invalid_snapshot());
    }
    let directory = &manifest.selection.directory;
    let mut plan = PublicationPlan::default();
    let mut conflicts = Vec::new();
    for index in 0..manifest.item_count {
        let item = Item::load(conn, job_id, index)?;
        let published = index < completed;
        if published && item.sha256.is_none() {
            return Err(invalid_snapshot());
        }
        match inspect_destination(&directory.join(&item.file_name))? {
            Destination::Missing if published => plan.missing.push((index, item.file_name)),
            Destination::Missing => {}
            Destination::Other => conflicts.push(item.file_name),
            Destination::File(actual) => {
                let expected = match item.sha256 {
                    Some(hash) => hash,
                    None => {
                        let content = item.content.ok_or_else(invalid_snapshot)?;
                        markdown_hash(to_markdown(&item.title, content)?.as_bytes())
                    }
                };
                if actual != expected {
                    if manifest.selection.replace_existing && !published {
                        plan.replacements.insert(index, actual);
                    } else {
                        conflicts.push(item.file_name);
                    }
                }
            }
        }
    }
    if !conflicts.is_empty() {
        return Err(occupied(conflicts));
    }
    Ok(plan)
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
