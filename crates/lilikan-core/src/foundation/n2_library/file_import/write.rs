//! Ghi cả lượt nhập trong một giao dịch của việc nền.

use std::{collections::HashMap, sync::atomic::AtomicBool};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::{
    FileImportDestination, FileImportKind, VaultFileImportReq, check_cancel,
    plan::{Prepared, limited},
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            jobs::JobBatch,
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibChapterCreateReq,
            chapter::{insert_chapter, last_key_in_volume, link_main_doc, previous_key},
            place_draft,
            storage::{require_volume, sort_key_between, story_context},
            story::create_new_story,
            update::checked_title,
            volume::add_volume,
        },
        n3_editor::{ImportedDoc, create_imported_doc, default_doc_language},
        n6_framework::configuration::{CfgScopeSetReq, ScopeTarget, set_scope_setting},
    },
};

/// Loại Chương không mang số, thêm vào Truyện ở lần dùng đầu.
const UNNUMBERED: &str = "unnumbered";

/// Báo sớm đích không dùng được, trước khi đọc tệp dài. Lượt ghi kiểm lại trong giao dịch.
pub(super) fn check_destination(
    vault: &Vault,
    destination: &FileImportDestination,
) -> Result<(), AppError> {
    vault.read(DbFile::Workspace, |conn| existing_story(conn, destination))?;
    Ok(())
}

fn existing_story(
    conn: &Connection,
    destination: &FileImportDestination,
) -> Result<Option<(StoryId, ContextId)>, AppError> {
    let Some(story_id) = destination.story_id() else {
        return Ok(None);
    };
    let context_id = story_context(conn, story_id, None)?;
    if let FileImportDestination::Volume { volume_id, .. } = destination {
        require_volume(conn, story_id, *volume_id)?;
    }
    Ok(Some((story_id, context_id)))
}

/// Những gì lượt nhập đã tạo, ghi vào `import_receipts.result` để bỏ lượt nhập về sau.
#[derive(Default)]
struct Created {
    volumes: Vec<VolumeId>,
    chapters: Vec<ChapterId>,
    drafts: Vec<Uuid>,
    chapter_revisions: Vec<Uuid>,
    draft_revisions: Vec<Uuid>,
}

pub(super) fn write(
    tx: &Transaction<'_>,
    request: &VaultFileImportReq,
    prepared: &Prepared,
    cancel: &AtomicBool,
    now: UtcMs,
) -> Result<JobBatch, AppError> {
    breakpoint!("file_import.before");
    let (story_id, context_id) = match existing_story(tx, &request.destination)? {
        Some(found) => found,
        None => new_story(tx, &request.destination, prepared, now)?,
    };
    let mut created = Created::default();
    let mut add = |title: &str| -> Result<VolumeId, AppError> {
        let volume_id = add_volume(tx, OpId::new(), (story_id, context_id), now)?;
        tx.execute(
            "UPDATE volumes SET title = ?2 WHERE volume_id = ?1",
            params![volume_id.to_bytes(), title],
        )?;
        created.volumes.push(volume_id);
        Ok(volume_id)
    };
    // Chỗ của mục không nằm trong Quyển nào của tệp.
    let outside = match &request.destination {
        FileImportDestination::Volume { volume_id, .. } => Some(*volume_id),
        FileImportDestination::NewVolume { title, .. } if prepared.volumes.is_empty() => {
            Some(add(&checked_title(title.as_deref().unwrap_or_default())?)?)
        }
        _ => None,
    };
    let volumes = prepared
        .volumes
        .iter()
        .map(|title| title.as_deref().map(&mut add).transpose())
        .collect::<Result<Vec<_>, _>>()?;

    let is_draft = |kind| kind == FileImportKind::Draft;
    let chapters = prepared.items.iter().filter(|item| !is_draft(item.kind));
    let mut keys = chapter_keys(tx, context_id, outside, chapters.count())?.into_iter();
    let mut languages: HashMap<Option<VolumeId>, String> = HashMap::new();
    for item in &prepared.items {
        check_cancel(cancel)?;
        let volume_id = match item.volume {
            Some(index) => volumes.get(index).copied().flatten(),
            None => outside,
        };
        if let std::collections::hash_map::Entry::Vacant(entry) = languages.entry(volume_id) {
            entry.insert(default_doc_language(tx, context_id, volume_id)?);
        }
        let doc = ImportedDoc {
            context_id,
            scope_id: story_id.0,
            title: if is_draft(item.kind) { &item.title } else { "" },
            language_tag: languages.get(&volume_id).map_or("", String::as_str),
            content: &item.content,
            label: &item.label,
        };
        let (doc_id, revision_id) = create_imported_doc(tx, &doc, request.op_id, now)?;
        if is_draft(item.kind) {
            place_draft(tx, context_id, doc_id, story_id, volume_id)?;
            created.drafts.push(doc_id.0);
            created.draft_revisions.push(revision_id);
            continue;
        }
        let chapter = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: Some(context_id),
            volume_id,
        };
        let chapter_id = ChapterId(chapter.op_id.0);
        let sort_key = keys
            .next()
            .ok_or_else(|| AppError::new("internal.bug").with_detail("Missing chapter key"))?;
        insert_chapter(tx, chapter, context_id, &item.title, &sort_key, now)?;
        link_main_doc(tx, context_id, chapter_id, doc_id)?;
        if item.kind == FileImportKind::Unnumbered {
            set_unnumbered(tx, story_id, chapter_id)?;
        }
        created.chapters.push(chapter_id);
        created.chapter_revisions.push(revision_id);
        breakpoint!("file_import.chapter");
    }
    record_receipt(tx, request, prepared, (story_id, &created), now)?;
    breakpoint!("file_import.after");
    let item_count = u32::try_from(prepared.items.len())
        .map_err(|_| AppError::new("internal.bug").with_detail("Import item count overflow"))?;
    Ok(JobBatch::Done {
        item_count,
        receipt: Some(json!({
            "story_id": story_id,
            "volume_ids": created.volumes,
            "first_chapter_id": created.chapters.first(),
        })),
    })
}

fn new_story(
    tx: &Transaction<'_>,
    destination: &FileImportDestination,
    prepared: &Prepared,
    now: UtcMs,
) -> Result<(StoryId, ContextId), AppError> {
    let FileImportDestination::NewStory {
        title,
        language_tag,
    } = destination
    else {
        return Err(AppError::new("internal.bug").with_detail("Destination story is missing"));
    };
    let title = match title.as_deref().map(checked_title).transpose()? {
        Some(title) if !title.is_empty() => title,
        _ => limited(&prepared.stem),
    };
    let story_id = create_new_story(tx, OpId::new(), now)?.story_id;
    tx.execute(
        "UPDATE stories SET title = ?2 WHERE story_id = ?1",
        params![story_id.to_bytes(), title],
    )?;
    if let Some(language_tag) = language_tag.as_deref().filter(|tag| !tag.is_empty()) {
        let setting = CfgScopeSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story_id),
            key: "lang.default".to_owned(),
            value: json!(language_tag),
        };
        set_scope_setting(tx, setting, now)?;
    }
    Ok((story_id, story_context(tx, story_id, None)?))
}

/// Khóa thứ tự cho cả lượt: sau Chương cuối của Quyển đích, hoặc cuối Truyện.
fn chapter_keys(
    conn: &Connection,
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    count: usize,
) -> Result<Vec<String>, AppError> {
    let last = match volume_id {
        Some(volume_id) => last_key_in_volume(conn, context_id, volume_id)?,
        None => None,
    };
    let (lower, upper) = match last {
        Some(last) => {
            // Chương kế có thể thuộc Quyển khác hoặc đang Lưu trữ.
            let next: Option<String> = conn.query_row(
                "SELECT MIN(sort_key) FROM chapter_placements WHERE context_id = ?1 AND sort_key > ?2",
                params![context_id.to_bytes(), last],
                |row| row.get(0),
            )?;
            (Some(last), next)
        }
        None => (previous_key(conn, context_id, None, None)?, None),
    };
    let mut keys = Vec::with_capacity(count);
    spread(lower.as_deref(), upper.as_deref(), count, &mut keys)?;
    Ok(keys)
}

// Chia đôi khoảng thay vì nối đuôi: khóa chỉ dài thêm theo log của số Chương.
fn spread(
    lower: Option<&str>,
    upper: Option<&str>,
    count: usize,
    keys: &mut Vec<String>,
) -> Result<(), AppError> {
    if count == 0 {
        return Ok(());
    }
    let before = count / 2;
    let middle = sort_key_between(lower, upper)?;
    spread(lower, Some(&middle), before, keys)?;
    keys.push(middle.clone());
    spread(Some(&middle), upper, count - before - 1, keys)
}

fn set_unnumbered(
    tx: &Transaction<'_>,
    story_id: StoryId,
    chapter_id: ChapterId,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering, builtin)
         VALUES (?1, ?2, 'Không số', 1, 'none', 1)
         ON CONFLICT (story_id, kind_id) DO NOTHING",
        params![story_id.to_bytes(), UNNUMBERED],
    )?;
    tx.execute(
        "UPDATE chapters SET kind_id = ?2 WHERE chapter_id = ?1",
        params![chapter_id.to_bytes(), UNNUMBERED],
    )?;
    Ok(())
}

fn record_receipt(
    tx: &Transaction<'_>,
    request: &VaultFileImportReq,
    prepared: &Prepared,
    (story_id, created): (StoryId, &Created),
    now: UtcMs,
) -> Result<(), AppError> {
    // Mốc đầu của các Chương rồi tới của các bản thảo, cùng thứ tự với hai danh sách trên.
    let revisions = [
        created.chapter_revisions.as_slice(),
        &created.draft_revisions,
    ]
    .concat();
    let result = json!({
        "story_id": story_id,
        "volume_ids": created.volumes,
        "chapter_ids": created.chapters,
        "draft_ids": created.drafts,
        "initial_revision_ids": revisions,
        "drop_blank_paragraphs": request.drop_blank_paragraphs,
    });
    tx.execute(
        "INSERT INTO import_receipts
         (receipt_id, job_id, source_kind, source_name, source_hash, target_scope_id, result, imported_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            Uuid::new_v4().as_bytes(),
            request.op_id.to_bytes(),
            prepared.source_kind,
            prepared.source_name,
            prepared.source_hash,
            story_id.to_bytes(),
            result.to_string(),
            now,
        ],
    )?;
    Ok(())
}

/// Danh sách của một lượt nhập tệp, đọc lại từ biên nhận.
#[derive(serde::Deserialize)]
pub(super) struct ImportedItems {
    pub story_id: StoryId,
    pub volume_ids: Vec<VolumeId>,
    pub chapter_ids: Vec<ChapterId>,
    pub draft_ids: Vec<Uuid>,
    pub initial_revision_ids: Vec<Uuid>,
}

pub(super) fn read_receipt(
    conn: &Connection,
    import_id: OpId,
) -> Result<Option<ImportedItems>, AppError> {
    let result: Option<String> = conn
        .query_row(
            "SELECT result FROM import_receipts
             WHERE job_id = ?1 AND source_kind IN ('docx', 'md', 'txt')",
            [import_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?;
    result
        .map(|result| serde_json::from_str(&result))
        .transpose()
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}
