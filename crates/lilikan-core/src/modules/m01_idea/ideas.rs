//! Ghi nhanh, sửa, đọc và liệt kê Ý tưởng.

use std::{collections::HashSet, num::NonZeroU32};

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use super::{
    idea_target, invalid, record_idea_changed, require_quick, root_context, scope_target,
    tags::linked_tags,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{DocId, OpId},
    },
    foundation::{
        n1_vault::{
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_doc},
        n6_framework::configuration::{CfgScopeGetReq, cfg_scope_get},
    },
};

// Hợp đồng P-M16: tiêu đề thay thế lấy tối đa 80 ký tự đầu.
const DISPLAY_TITLE_LENGTH: usize = 80;

/// Ý mới thuộc Thư viện hoặc Truyện. Nội dung bắt buộc, tiêu đề để trống được.
#[derive(Clone, Copy)]
pub struct CreateIdea<'a> {
    pub op_id: OpId,
    pub scope_id: Uuid,
    pub title: Option<&'a str>,
    pub body: &'a str,
}

/// Ghi lại tiêu đề và nội dung theo revision mà tác giả đã đọc.
#[derive(Clone, Copy)]
pub struct EditIdea<'a> {
    pub op_id: OpId,
    pub id: Uuid,
    pub expected_rev: Uuid,
    pub title: Option<&'a str>,
    pub body: &'a str,
}

/// Khóa trang theo ngày sửa và ID để không bỏ qua ý có cùng mốc thời gian.
#[derive(Clone, Copy)]
pub struct IdeaCursor {
    pub updated_utc_ms: UtcMs,
    pub id: Uuid,
}

/// Lọc theo một phạm vi và tag. `archived` chọn riêng các ý Lưu trữ khi bật.
#[derive(Clone, Copy)]
pub struct ListIdeas {
    pub scope_id: Uuid,
    pub tag_id: Option<Uuid>,
    pub archived: bool,
    pub cursor: Option<IdeaCursor>,
    pub limit: NonZeroU32,
}

/// Dòng danh sách trong phạm vi đã chọn, đủ để mở chi tiết hoặc lấy trang kế.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdeaSummary {
    pub id: Uuid,
    pub display_title: String,
    pub updated_utc_ms: UtcMs,
}

impl IdeaSummary {
    /// Con trỏ sau dòng này để lấy trang tiếp theo với cùng bộ lọc.
    pub fn cursor(&self) -> IdeaCursor {
        IdeaCursor {
            id: self.id,
            updated_utc_ms: self.updated_utc_ms,
        }
    }
}

/// Ý đọc từ một snapshot, gồm chữ gốc, tag và mốc dùng để sửa.
/// Dữ liệu cũ không có Doc vẫn giữ tiêu đề và tag, với revision rỗng.
pub struct Idea {
    pub id: Uuid,
    pub scope_id: Uuid,
    pub title: String,
    pub body: String,
    pub revision_id: Option<Uuid>,
    pub tags: Vec<super::Tag>,
    pub archived: bool,
}

/// Tạo đối tượng, Doc đã có nội dung và sự kiện trong cùng giao dịch.
/// Nội dung rỗng hoặc ký tự điều khiển sai trả `input.invalid`; tắt ghi trả `conflict.state`.
pub fn create_idea(vault: &Vault, request: CreateIdea<'_>, now: UtcMs) -> Result<Uuid, AppError> {
    let title = check_text(request.title, request.body)?;
    vault.write(DbFile::Workspace, |tx| {
        require_quick(tx, request.scope_id)?;
        let id = request.op_id.0;
        if tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM ideas WHERE idea_id = ?1)",
            [id.as_bytes()],
            |row| row.get(0),
        )? {
            let existing = read_record(tx, id)?;
            if existing.scope_id == request.scope_id
                && existing.title == title
                && existing.body == request.body
            {
                return Ok(id);
            }
            return Err(
                AppError::new("conflict.state").with_detail("Idea creation op_id already used")
            );
        }
        let context_id =
            root_context(tx, request.scope_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
        let config = cfg_scope_get(
            vault,
            CfgScopeGetReq {
                target: scope_target(tx, request.scope_id)?,
            },
        )?;
        let language_tag = config
            .settings
            .get("lang.default")
            .and_then(|setting| setting.value.as_str())
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid lang.default"))?
            .to_owned();
        create_object(tx, id, "idea", Some(request.scope_id), now)?;
        let doc = create_doc(
            tx,
            EdDocCreateReq {
                op_id: OpId::new(),
                context_id,
                volume_id: None,
                title: String::new(),
                doc_kind: DocKind::Body,
                language_tag,
            },
        )?;
        let target = DocTarget {
            context_id,
            doc_id: doc.doc_id,
        };
        let revision = body::read(tx, target)?.revision_id;
        body::save(
            tx,
            target,
            request.op_id,
            revision,
            encode(doc.doc_id, request.body),
            now,
        )?;
        tx.execute(
            "INSERT INTO ideas (idea_id, title, body_doc_id, created_utc_ms, updated_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![id.as_bytes(), title, doc.doc_id.to_bytes(), now],
        )?;
        record_idea_changed(tx, id, request.scope_id, request.op_id, now)?;
        Ok(id)
    })
}

/// Ghi tiêu đề và Doc cùng giao dịch. Mốc không còn hiện hành trả `conflict.stale`.
/// Ý Lưu trữ trả `notfound.archived`; tắt ghi trả `conflict.state`.
pub fn edit_idea(vault: &Vault, request: EditIdea<'_>, now: UtcMs) -> Result<Uuid, AppError> {
    let title = check_text(request.title, request.body)?;
    vault.write(DbFile::Workspace, |tx| {
        let idea = idea_target(tx, request.id)?;
        require_quick(tx, idea.scope_id)?;
        if idea.archived {
            return Err(AppError::new("notfound.archived"));
        }
        let doc_id = idea.doc_id.ok_or_else(|| {
            AppError::new("conflict.state").with_detail("Idea has no body document")
        })?;
        let context_id =
            root_context(tx, idea.scope_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
        let doc = DocTarget { context_id, doc_id };
        let previous = body::read(tx, doc)?;
        let revision = body::save(
            tx,
            doc,
            request.op_id,
            request.expected_rev,
            encode(doc_id, request.body),
            now,
        )?;
        let changed_title = tx.execute(
            "UPDATE ideas SET title = ?2 WHERE idea_id = ?1 AND title <> ?2",
            params![request.id.as_bytes(), title],
        )? != 0;
        if changed_title {
            record_idea_changed(tx, request.id, idea.scope_id, request.op_id, now)?;
        } else if previous.revision_id != revision {
            tx.execute(
                "UPDATE ideas SET updated_utc_ms = ?2 WHERE idea_id = ?1",
                params![request.id.as_bytes(), now],
            )?;
        }
        Ok(revision)
    })
}

/// Đọc ý, Doc và tag từ một snapshot, kể cả khi ý Lưu trữ hoặc tính năng tắt.
pub fn read_idea(vault: &Vault, id: Uuid) -> Result<Idea, AppError> {
    vault.read(DbFile::Workspace, |conn| read_record(conn, id))
}

/// Lấy trang theo phạm vi, ngày sửa giảm dần và ID giảm dần nếu trùng ngày sửa.
pub fn list_ideas(vault: &Vault, request: ListIdeas) -> Result<Vec<IdeaSummary>, AppError> {
    vault.read(DbFile::Workspace, |conn| collect_page(conn, request, None))
}

fn read_record(conn: &Connection, id: Uuid) -> Result<Idea, AppError> {
    let idea = idea_target(conn, id)?;
    let title = conn.query_row(
        "SELECT title FROM ideas WHERE idea_id = ?1",
        [id.as_bytes()],
        |row| row.get(0),
    )?;
    let (revision_id, text) = if let Some(doc_id) = idea.doc_id {
        let context_id =
            root_context(conn, idea.scope_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
        let doc = body::read(conn, DocTarget { context_id, doc_id })?;
        (Some(doc.revision_id), decode(&doc.content))
    } else {
        (None, String::new())
    };
    Ok(Idea {
        id,
        scope_id: idea.scope_id,
        title,
        body: text,
        revision_id,
        tags: linked_tags(conn, id)?,
        archived: idea.archived,
    })
}

pub(super) fn collect_page(
    conn: &Connection,
    request: ListIdeas,
    matches: Option<&HashSet<Uuid>>,
) -> Result<Vec<IdeaSummary>, AppError> {
    scope_target(conn, request.scope_id)?;
    let context_id = root_context(conn, request.scope_id)?;
    let mut statement = conn.prepare(
        "SELECT i.idea_id, i.title, i.body_doc_id, i.updated_utc_ms
         FROM ideas i JOIN objects o ON o.object_id = i.idea_id
         WHERE o.owner_scope_id = ?1 AND o.presence = 'present' AND o.lifecycle = ?2
           AND (?3 IS NULL OR EXISTS (SELECT 1 FROM idea_tag_links l
                                       WHERE l.idea_id = i.idea_id AND l.tag_id = ?3))
           AND (?4 IS NULL OR (i.updated_utc_ms, i.idea_id) < (?4, ?5))
         ORDER BY i.updated_utc_ms DESC, i.idea_id DESC",
    )?;
    let mut rows = statement.query(params![
        request.scope_id.as_bytes(),
        if request.archived {
            "archived"
        } else {
            "active"
        },
        request.tag_id.map(|id| *id.as_bytes()),
        request.cursor.map(|cursor| cursor.updated_utc_ms),
        request.cursor.map(|cursor| *cursor.id.as_bytes()),
    ])?;
    let mut ideas = Vec::new();
    while let Some(row) = rows.next()? {
        let id = Uuid::from_bytes(row.get(0)?);
        if matches.is_some_and(|ids| !ids.contains(&id)) {
            continue;
        }
        let title: String = row.get(1)?;
        let doc_id = row.get::<_, Option<[u8; 16]>>(2)?.map(DocId::from_bytes);
        let display_title = if title.is_empty() {
            match (context_id, doc_id) {
                (Some(context_id), Some(doc_id)) => {
                    let doc = body::read(conn, DocTarget { context_id, doc_id })?;
                    decode(&doc.content)
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .graphemes(true)
                        .take(DISPLAY_TITLE_LENGTH)
                        .collect()
                }
                _ => String::new(),
            }
        } else {
            title
        };
        ideas.push(IdeaSummary {
            id,
            display_title,
            updated_utc_ms: row.get(3)?,
        });
        if ideas.len() == request.limit.get() as usize {
            break;
        }
    }
    Ok(ideas)
}

fn check_text<'a>(title: Option<&'a str>, body: &str) -> Result<&'a str, AppError> {
    let title = title.unwrap_or_default();
    if body.trim().is_empty() {
        return Err(invalid("body", "required"));
    }
    for (name, text) in [("title", title), ("body", body)] {
        let mut chars = text.chars().peekable();
        while let Some(character) = chars.next() {
            if character.is_control()
                && !matches!(character, '\t' | '\n')
                && !(character == '\r' && chars.peek() == Some(&'\n'))
            {
                return Err(invalid(name, "invalid"));
            }
        }
    }
    Ok(if title.trim().is_empty() { "" } else { title })
}

fn encode(doc: DocId, text: &str) -> Value {
    // ID theo Doc và dòng để lặp lại cùng nội dung không tạo thêm revision.
    let content = text
        .split('\n')
        .enumerate()
        .map(|(line, text)| {
            let children = if text.is_empty() {
                Vec::new()
            } else {
                vec![json!({ "type": "text", "text": text })]
            };
            json!({
                "type": "paragraph",
                "attrs": { "id": format!("{}:{line}", doc.0) },
                "content": children,
            })
        })
        .collect::<Vec<_>>();
    json!({ "type": "doc", "content": content })
}

fn decode(doc: &Value) -> String {
    let mut lines = Vec::new();
    if let Some(children) = doc["content"].as_array() {
        for paragraph in children {
            let text: String = paragraph["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|node| node["text"].as_str())
                .collect();
            lines.push(text);
        }
    }
    lines.join("\n")
}
