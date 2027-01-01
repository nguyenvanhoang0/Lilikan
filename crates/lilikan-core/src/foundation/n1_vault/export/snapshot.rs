//! Chụp nguồn xuất trước khi xử lý tệp và giữ dữ liệu của những mục chưa công bố.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use super::{
    ExportScope,
    files::{Destination, inspect_destination, markdown_hash},
    markdown::to_markdown,
    naming::{chapter_labels, file_names, folded},
};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, DocId, StoryId},
    },
    foundation::n4_versions::{find_revision, read_content, read_main_tip},
};

// Khóa rỗng dành cho yêu cầu chụp. Khóa của từng mục là số thứ tự kể từ 0.
const MANIFEST_KEY: &str = "";

#[derive(Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct Selection {
    pub directory: PathBuf,
    pub story_id: StoryId,
    pub context_id: Option<ContextId>,
    pub scope: ExportScope,
    pub include_archived: bool,
    #[serde(default)]
    pub replace_existing: bool,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Manifest {
    pub selection: Selection,
    pub context_id: ContextId,
    pub item_count: i64,
    // Số tệp lấy từ Lưu trữ; việc lưu trước P-G29 không có trường này.
    #[serde(default)]
    pub archived_count: i64,
}

pub(super) struct Snapshot {
    pub(super) manifest: Manifest,
    pub(super) items: Vec<(ChapterId, Item)>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Item {
    pub file_name: String,
    // Dòng đầu của tệp: tên Chương, hoặc nhãn theo số khi Chương chưa có tên.
    pub title: String,
    pub doc_id: DocId,
    pub role: String,
    pub language: String,
    pub revision_id: Uuid,
    // Giữ cây gốc theo mốc để thử lại cả khi lịch sử đã được rút gọn.
    // Khi cả việc xong, giữ ID mốc và băm, bỏ bản sao cây.
    pub content: Option<Value>,
    pub sha256: Option<String>,
    // Quyền thay gắn với tên và băm của tệp đích lúc chốt yêu cầu mới.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace_hash: Option<String>,
}

impl Manifest {
    pub(super) fn load(conn: &Connection, job_id: Uuid) -> Result<Option<Self>, AppError> {
        read_record(conn, job_id, MANIFEST_KEY)
    }

    pub(super) fn capture(
        conn: &Connection,
        job_id: Uuid,
        selection: Selection,
    ) -> Result<Option<Snapshot>, AppError> {
        if let Some(previous) = Self::load(conn, job_id)? {
            previous.require_same_selection(&selection)?;
            return Ok(None);
        }

        let context_id = select_context(conn, &selection)?;
        let chapters = select_chapters(conn, &selection, context_id)?;
        let item_count = i64::try_from(chapters.len()).map_err(record_error)?;
        let labels = chapter_labels(conn, context_id)?;
        let mut names = file_names(&selection.directory, &labels);
        let labels: HashMap<_, _> = labels.into_iter().collect();
        let mut archived_count = 0;
        let mut items = Vec::with_capacity(chapters.len());
        for chapter in chapters {
            let label = labels.get(&chapter.id).ok_or_else(invalid_snapshot)?;
            let file_name = names.remove(&chapter.id).ok_or_else(invalid_snapshot)??;
            archived_count += i64::from(label.is_archived());
            let title = label.heading();
            let doc_id = chapter.doc_id.ok_or_else(|| {
                AppError::new("notfound.object")
                    .with_detail(format!("Chapter {} has no main document", chapter.id.0))
            })?;
            let (revision_id, content) =
                capture_main(conn, context_id, doc_id, selection.include_archived)?;
            let replace_hash = if selection.replace_existing
                && let Destination::File(existing) =
                    inspect_destination(&selection.directory.join(&file_name))?
            {
                let markdown = to_markdown(&title, content.clone())?;
                (existing != markdown_hash(markdown.as_bytes())).then_some(existing)
            } else {
                None
            };
            let item = Item {
                file_name,
                title,
                doc_id,
                role: chapter.role.ok_or_else(invalid_snapshot)?,
                language: chapter.language.ok_or_else(invalid_snapshot)?,
                revision_id,
                content: Some(content),
                sha256: None,
                replace_hash,
            };
            items.push((chapter.id, item));
        }
        Ok(Some(Snapshot {
            manifest: Self {
                selection,
                context_id,
                item_count,
                archived_count,
            },
            items,
        }))
    }

    fn require_same_selection(&self, selection: &Selection) -> Result<(), AppError> {
        if self.selection != *selection {
            return Err(AppError::new("conflict.state")
                .with_detail("Export job ID belongs to another request"));
        }
        Ok(())
    }
}

/// Tệp của các lượt xuất trước còn nguyên trong thư mục đích mà lượt này không ghi (P-G29, ca 3).
/// Xuất cả Truyện so với mọi lượt; xuất một Quyển hay một Chương chỉ so với lượt của chính nó.
pub(super) fn leftover_files(
    conn: &Connection,
    job_id: Uuid,
    manifest: &Manifest,
    names: &[String],
) -> Result<Vec<String>, AppError> {
    let selection = &manifest.selection;
    let jobs = conn
        .prepare(
            "SELECT job_id FROM op_jobs
             WHERE job_kind = 'vault_export' AND scope_id = ?1 AND phase = 'done' AND job_id <> ?2",
        )?
        .query_map(
            params![selection.story_id.to_bytes(), job_id.as_bytes()],
            |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    // Một tên có thể qua nhiều lượt với nội dung khác nhau: khớp băm của lượt nào cũng là tệp ta ghi.
    let mut earlier = BTreeMap::<String, HashSet<String>>::new();
    for job in jobs {
        let Some(previous) = Manifest::load(conn, job)? else {
            continue;
        };
        if previous.context_id != manifest.context_id
            || previous.selection.directory != selection.directory
            || (selection.scope != ExportScope::Story
                && previous.selection.scope != selection.scope)
        {
            continue;
        }
        for index in 0..previous.item_count {
            let item = Item::load(conn, job, index)?;
            if let Some(hash) = item.sha256 {
                earlier.entry(item.file_name).or_default().insert(hash);
            }
        }
    }
    if earlier.is_empty() {
        return Ok(Vec::new());
    }
    let current: HashSet<_> = names.iter().map(|name| folded(name)).collect();
    let mut leftovers = Vec::new();
    for (name, hashes) in earlier {
        if current.contains(&folded(&name)) {
            continue;
        }
        // Lượt xuất đã xong, nên tệp cũ không đọc được thì chỉ thôi nhắc, không làm hỏng việc.
        if let Ok(Destination::File(actual)) = inspect_destination(&selection.directory.join(&name))
            && hashes.contains(&actual)
        {
            leftovers.push(name);
        }
    }
    Ok(leftovers)
}

impl Snapshot {
    pub(super) fn save(self, tx: &Transaction<'_>, job_id: Uuid) -> Result<(), AppError> {
        // Hai lời gọi cùng ID có thể đã chụp ở hai giao dịch đọc. Chỉ giữ mốc ghi trước.
        if let Some(previous) = Manifest::load(tx, job_id)? {
            return previous.require_same_selection(&self.manifest.selection);
        }
        for (index, (chapter_id, item)) in self.items.into_iter().enumerate() {
            tx.execute(
                "INSERT INTO op_item_results (job_id, item_key, result, target_id, target_kind)
                 VALUES (?1, ?2, ?3, ?4, 'chapter')",
                params![
                    job_id.as_bytes(),
                    index.to_string(),
                    encode(&item)?,
                    chapter_id.to_bytes()
                ],
            )?;
        }
        tx.execute(
            "INSERT INTO op_item_results (job_id, item_key, result) VALUES (?1, ?2, ?3)",
            params![job_id.as_bytes(), MANIFEST_KEY, encode(&self.manifest)?],
        )?;
        Ok(())
    }
}

impl Item {
    pub(super) fn load(conn: &Connection, job_id: Uuid, index: i64) -> Result<Self, AppError> {
        read_record(conn, job_id, &index.to_string())?.ok_or_else(invalid_snapshot)
    }

    pub(super) fn record_publication(
        tx: &Transaction<'_>,
        job_id: Uuid,
        index: i64,
        hash: &str,
    ) -> Result<(), AppError> {
        tx.execute(
            "UPDATE op_item_results SET result = json_set(result, '$.sha256', ?3)
             WHERE job_id = ?1 AND item_key = ?2",
            params![job_id.as_bytes(), index.to_string(), hash],
        )?;
        Ok(())
    }
}

pub(super) fn release_content(tx: &Transaction<'_>, job_id: Uuid) -> Result<(), AppError> {
    // Giữ bản sao cho tới khi việc hoàn tất để bù tệp mất lúc thử lại.
    tx.execute(
        "UPDATE op_item_results SET result = json_remove(result, '$.content')
         WHERE job_id = ?1 AND item_key <> ?2",
        params![job_id.as_bytes(), MANIFEST_KEY],
    )?;
    Ok(())
}

/// Truyện ở Lưu trữ trả `notfound.archived`, đã xóa trả `notfound.object`.
pub(super) fn require_active_story(conn: &Connection, story_id: StoryId) -> Result<(), AppError> {
    let story = conn
        .query_row(
            "SELECT lifecycle FROM objects WHERE object_id = ?1 AND kind = 'story'
             AND presence = 'present'",
            [story_id.to_bytes()],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    match story.as_deref() {
        Some("active") => Ok(()),
        Some("archived") => Err(AppError::new("notfound.archived")),
        _ => Err(AppError::new("notfound.object")),
    }
}

fn select_context(conn: &Connection, selection: &Selection) -> Result<ContextId, AppError> {
    require_active_story(conn, selection.story_id)?;

    let context = conn
        .query_row(
            "SELECT c.context_id FROM contexts c JOIN objects o ON o.object_id = c.context_id
             WHERE c.scope_id = ?1 AND o.presence = 'present' AND o.lifecycle = 'active'
             AND CASE WHEN ?2 IS NULL THEN c.context_kind = 'main' ELSE c.context_id = ?2 END",
            params![
                selection.story_id.to_bytes(),
                selection.context_id.map(|id| id.to_bytes())
            ],
            |row| row.get::<_, [u8; 16]>(0).map(ContextId::from_bytes),
        )
        .optional()?;
    context.ok_or_else(|| {
        if selection.context_id.is_some() {
            AppError::new("input.invalid").with_detail("Context is not active in this story")
        } else {
            AppError::new("db.integrity").with_detail("Story has no active main context")
        }
    })
}

struct ChapterSource {
    id: ChapterId,
    doc_id: Option<DocId>,
    role: Option<String>,
    language: Option<String>,
}

fn select_chapters(
    conn: &Connection,
    selection: &Selection,
    context_id: ContextId,
) -> Result<Vec<ChapterSource>, AppError> {
    let (chapter, volume) = match selection.scope {
        ExportScope::Chapter(id) => (Some(id.to_bytes()), None),
        ExportScope::Volume(id) => (None, Some(id.to_bytes())),
        ExportScope::Story => (None, None),
    };
    if let Some(volume) = volume {
        let lifecycle = conn
            .query_row(
                "SELECT o.lifecycle FROM volumes v JOIN objects o ON o.object_id = v.volume_id
                 WHERE v.volume_id = ?1 AND v.story_id = ?2 AND v.detached = 0
                   AND o.presence = 'present'",
                params![volume, selection.story_id.to_bytes()],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        match lifecycle.as_deref() {
            Some("active") => {}
            Some("archived") if selection.include_archived => {}
            Some("archived") => return Err(AppError::new("notfound.archived")),
            _ => return Err(AppError::new("notfound.object")),
        }
    }

    // Danh sách N2 chỉ đọc mục đang hoạt động. Lượt xuất cần cùng một mốc
    // cho vị trí, mục được chọn từ Lưu trữ, Doc chính và các tip N4.
    let mut stmt = conn.prepare(
        "SELECT p.chapter_id, d.doc_id, link.role_code, d.language_tag
         FROM chapter_placements p
         JOIN chapters c ON c.chapter_id = p.chapter_id
         JOIN objects o ON o.object_id = c.chapter_id
         LEFT JOIN volumes v ON v.volume_id = p.volume_id
         LEFT JOIN objects vo ON vo.object_id = p.volume_id
         LEFT JOIN chapter_docs link ON link.context_id = p.context_id
             AND link.chapter_id = p.chapter_id AND link.doc_id = (
                 SELECT main.doc_id FROM chapter_docs main
                 WHERE main.context_id = p.context_id AND main.chapter_id = p.chapter_id
                   AND main.role_code = 'main' ORDER BY main.position, main.doc_id LIMIT 1
             )
         LEFT JOIN docs d ON d.doc_id = link.doc_id
         WHERE p.context_id = ?1 AND c.detached = 0 AND o.presence = 'present'
           AND (o.lifecycle = 'active' OR (?4 AND o.lifecycle = 'archived'))
           AND (?2 IS NULL OR p.chapter_id = ?2)
           AND (?3 IS NULL OR p.volume_id = ?3)
           AND (p.volume_id IS NULL OR (
               v.detached = 0 AND vo.presence = 'present'
               AND (vo.lifecycle = 'active' OR (?4 AND vo.lifecycle = 'archived'))
           ))
         ORDER BY p.sort_key, p.chapter_id",
    )?;
    let rows = stmt
        .query_map(
            params![
                context_id.to_bytes(),
                chapter,
                volume,
                selection.include_archived
            ],
            |row| {
                Ok(ChapterSource {
                    id: ChapterId::from_bytes(row.get(0)?),
                    doc_id: row.get::<_, Option<[u8; 16]>>(1)?.map(DocId::from_bytes),
                    role: row.get(2)?,
                    language: row.get(3)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(chapter) = chapter
        && rows.is_empty()
    {
        let archived = conn.query_row(
            "SELECT EXISTS (
                SELECT 1 FROM chapter_placements p
                JOIN objects o ON o.object_id = p.chapter_id
                LEFT JOIN objects vo ON vo.object_id = p.volume_id
                WHERE p.context_id = ?1 AND p.chapter_id = ?2
                  AND (o.lifecycle = 'archived' OR vo.lifecycle = 'archived')
            )",
            params![context_id.to_bytes(), chapter],
            |row| row.get::<_, bool>(0),
        )?;
        return Err(AppError::new(if archived {
            "notfound.archived"
        } else {
            "notfound.object"
        }));
    }
    Ok(rows)
}

fn capture_main(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    include_archived: bool,
) -> Result<(Uuid, Value), AppError> {
    let revision = match read_main_tip(conn, context, doc) {
        Err(error) if include_archived && error.code == "notfound.archived" => {
            let id = conn
                .query_row(
                    "SELECT t.revision_id FROM doc_heads h JOIN doc_version_tips t
                 ON t.context_id = h.context_id AND t.doc_id = h.doc_id
                 AND t.version_id = h.main_version_id
                 JOIN objects o ON o.object_id = h.doc_id
                 WHERE h.context_id = ?1 AND h.doc_id = ?2 AND o.presence = 'present'",
                    params![context.to_bytes(), doc.to_bytes()],
                    |row| row.get::<_, [u8; 16]>(0).map(Uuid::from_bytes),
                )
                .optional()?
                .ok_or(error)?;
            find_revision(conn, id)?.ok_or_else(invalid_snapshot)?
        }
        result => result?,
    };
    Ok((
        revision.revision_id,
        read_content(conn, &revision.content_key)?,
    ))
}

fn read_record<T: DeserializeOwned>(
    conn: &Connection,
    job_id: Uuid,
    key: &str,
) -> Result<Option<T>, AppError> {
    let raw = conn
        .query_row(
            "SELECT result FROM op_item_results WHERE job_id = ?1 AND item_key = ?2",
            params![job_id.as_bytes(), key],
            |row| row.get::<_, String>(0),
        )
        .optional()?;
    raw.map(|value| serde_json::from_str(&value).map_err(record_error))
        .transpose()
}

fn encode(value: &impl Serialize) -> Result<String, AppError> {
    serde_json::to_string(value).map_err(record_error)
}

fn record_error(error: impl std::fmt::Display) -> AppError {
    AppError::new("db.integrity").with_detail(format!("Invalid export record: {error}"))
}

pub(super) fn invalid_snapshot() -> AppError {
    AppError::new("db.integrity").with_detail("Missing export snapshot data")
}
