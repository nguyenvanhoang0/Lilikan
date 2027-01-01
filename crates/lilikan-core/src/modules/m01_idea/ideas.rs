//! Ghi nhanh, sửa, đọc và liệt kê Ý tưởng.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet, VecDeque},
    num::NonZeroU32,
};

use rusqlite::{Connection, Transaction, params};
use serde_json::{Value, json};
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use super::{
    IDEA_CHANGED, idea_target, invalid, record_idea_changed, require_quick, root_context,
    scope_target, tags::linked_tags,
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
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, anchor::AnchorSaveHook, body, create_doc},
        n5_search::search_status,
        n6_framework::configuration::{CfgScopeGetReq, ScopeTarget, cfg_scope_get},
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
    /// Tiêu đề lưu trong kho mà bên gọi đã đọc, kể cả chuỗi rỗng.
    pub expected_title: &'a str,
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

/// Nguồn của ý trong danh sách của phạm vi đang đọc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdeaSource {
    Owned,
    Shared,
}

/// Dòng danh sách trong phạm vi đã chọn, đủ để mở chi tiết hoặc lấy trang kế.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdeaSummary {
    pub id: Uuid,
    pub display_title: String,
    pub source: IdeaSource,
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
    pub lifecycle_code: String,
    pub archived: bool,
}

/// Tạo đối tượng, Doc đã có nội dung và sự kiện trong cùng giao dịch.
/// Nội dung rỗng hoặc ký tự điều khiển sai trả `input.invalid`; tắt ghi trả `module.off`.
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
        let doc_id = create_idea_body(vault, tx, request.scope_id, request.op_id, now, |doc_id| {
            encode(doc_id, request.op_id, request.body, None)
        })?;
        insert_idea(tx, id, request.scope_id, title, Some(doc_id), now)?;
        Ok(id)
    })
}

pub(super) fn create_idea_body(
    vault: &Vault,
    tx: &Transaction<'_>,
    scope_id: Uuid,
    op_id: OpId,
    now: UtcMs,
    content: impl FnOnce(DocId) -> Value,
) -> Result<DocId, AppError> {
    let context_id = root_context(tx, scope_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
    let config = cfg_scope_get(
        vault,
        CfgScopeGetReq {
            target: scope_target(tx, scope_id)?,
        },
    )?;
    let language_tag = config
        .settings
        .get("lang.default")
        .and_then(|setting| setting.value.as_str())
        .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid lang.default"))?
        .to_owned();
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
    // Doc vừa tạo trong giao dịch này nên chưa thể có neo nào cần dò.
    body::save(tx, target, op_id, revision, content(doc.doc_id), &[], now)?;
    Ok(doc.doc_id)
}

pub(super) fn insert_idea(
    tx: &Transaction<'_>,
    id: Uuid,
    scope_id: Uuid,
    title: &str,
    doc_id: Option<DocId>,
    now: UtcMs,
) -> Result<(), AppError> {
    create_object(tx, id, "idea", Some(scope_id), now)?;
    tx.execute(
        "INSERT INTO ideas (idea_id, title, body_doc_id, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id.as_bytes(), title, doc_id.map(|id| id.to_bytes()), now],
    )?;
    record_idea_changed(tx, id, scope_id, OpId(id), now)
}

/// Ghi tiêu đề và Doc cùng giao dịch. Mốc không còn hiện hành trả `conflict.stale`.
/// Tiêu đề đã đổi trả `conflict.state`, tắt ghi trả `module.off`; ý Lưu trữ trả `notfound.archived`.
/// Nội dung đổi thì neo trên ý được dò và báo cho `hooks`; điểm nối lỗi thì cả lượt sửa quay lui.
pub fn edit_idea(
    vault: &Vault,
    request: EditIdea<'_>,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<Uuid, AppError> {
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
        // N3 lấy op_id làm ID của mốc vừa lưu. Mốc hiện hành chỉ được lệch
        // expected_rev khi N3 có thể xác minh đây là lượt gửi lại của mốc đó.
        if previous.revision_id != request.expected_rev && previous.revision_id != request.op_id.0 {
            return Err(AppError::new("conflict.stale"));
        }
        let current_title: String = tx.query_row(
            "SELECT title FROM ideas WHERE idea_id = ?1",
            [request.id.as_bytes()],
            |row| row.get(0),
        )?;
        if current_title != request.expected_title {
            // Mốc Doc có thể giữ nguyên sau lần chỉ đổi tiêu đề. Sự kiện bền
            // xác nhận lần gửi lại đúng thao tác ngay cả khi N3 không cấp mốc mới.
            let replay = current_title == title
                && decode(&previous.content) == request.body
                && tx.query_row(
                    "SELECT EXISTS (
                         SELECT 1 FROM core_events
                         WHERE event_kind = ?1 AND object_id = ?2
                           AND json_extract(payload, '$.op_id') = ?3)",
                    params![
                        IDEA_CHANGED,
                        request.id.as_bytes(),
                        request.op_id.0.to_string()
                    ],
                    |row| row.get::<_, bool>(0),
                )?;
            if !replay {
                return Err(AppError::new("conflict.state").with_detail("Idea title has changed"));
            }
        }
        let revision = body::save(
            tx,
            doc,
            request.op_id,
            request.expected_rev,
            encode(doc_id, request.op_id, request.body, Some(&previous.content)),
            hooks,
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

pub(super) fn read_record(conn: &Connection, id: Uuid) -> Result<Idea, AppError> {
    let idea = idea_target(conn, id)?;
    let (title, lifecycle_code) = conn.query_row(
        "SELECT title, lifecycle_code FROM ideas WHERE idea_id = ?1",
        [id.as_bytes()],
        |row| Ok((row.get(0)?, row.get(1)?)),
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
        lifecycle_code,
        archived: idea.archived,
    })
}

pub(super) fn collect_page(
    conn: &Connection,
    request: ListIdeas,
    matches: Option<&HashSet<Uuid>>,
) -> Result<Vec<IdeaSummary>, AppError> {
    scope_target(conn, request.scope_id)?;
    let mut statement = conn.prepare(
        "SELECT i.idea_id, i.title, i.body_doc_id, i.updated_utc_ms, o.owner_scope_id
         FROM ideas i JOIN objects o ON o.object_id = i.idea_id
         WHERE (o.owner_scope_id = ?1 OR EXISTS (
                      SELECT 1 FROM scope_shared_refs r WHERE r.using_scope_id = ?1
                      AND r.object_id = i.idea_id AND r.object_kind = 'idea'
                    ))
           AND o.presence = 'present' AND o.lifecycle = ?2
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
        let owner = Uuid::from_bytes(row.get(4)?);
        let display_title = if title.is_empty() {
            match (root_context(conn, owner)?, doc_id) {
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
            source: if owner == request.scope_id {
                IdeaSource::Owned
            } else {
                IdeaSource::Shared
            },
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

fn encode(doc: DocId, op_id: OpId, text: &str, previous: Option<&Value>) -> Value {
    let paragraphs = previous
        .and_then(|doc| doc["content"].as_array())
        .map_or(&[][..], Vec::as_slice);
    let previous_lines: Vec<_> = paragraphs.iter().map(paragraph_text).collect();
    let lines: Vec<_> = text.split('\n').collect();
    let reused = match_paragraphs(&previous_lines, &lines);
    let content = lines
        .into_iter()
        .zip(reused)
        .enumerate()
        .map(|(line, (text, previous_index))| {
            let id = previous_index
                .and_then(|index| paragraphs[index]["attrs"]["id"].as_str())
                .map_or_else(|| format!("{}:{}:{line}", doc.0, op_id.0), str::to_owned);
            let children = if text.is_empty() {
                Vec::new()
            } else {
                vec![json!({ "type": "text", "text": text })]
            };
            json!({ "type": "paragraph", "attrs": { "id": id }, "content": children })
        })
        .collect::<Vec<_>>();
    json!({ "type": "doc", "content": content })
}

// Ưu tiên tối đa các đoạn giống hệt theo thứ tự tài liệu. Chỉ xét dời
// hoặc sửa sau khi đã dành ID cho các đoạn này.
fn match_paragraphs(previous: &[String], lines: &[&str]) -> Vec<Option<usize>> {
    let prefix = previous
        .iter()
        .zip(lines)
        .take_while(|(old, new)| *old == **new)
        .count();
    let suffix = previous[prefix..]
        .iter()
        .rev()
        .zip(lines[prefix..].iter().rev())
        .take_while(|(old, new)| *old == **new)
        .count();

    let mut reuse = vec![None; lines.len()];
    for (index, entry) in reuse[..prefix].iter_mut().enumerate() {
        *entry = Some(index);
    }
    let old_end = previous.len() - suffix;
    let new_end = lines.len() - suffix;
    for (offset, entry) in reuse[new_end..].iter_mut().enumerate() {
        *entry = Some(old_end + offset);
    }

    match_in_order(
        &previous[prefix..old_end],
        &lines[prefix..new_end],
        prefix,
        &mut reuse[prefix..new_end],
    );
    let anchors: Vec<_> = reuse
        .iter()
        .enumerate()
        .filter_map(|(new, old)| old.map(|old| (new, old)))
        .collect();
    let mut used = vec![false; previous.len()];
    for &(_, old) in &anchors {
        used[old] = true;
    }

    let mut occurrences: HashMap<&str, VecDeque<usize>> = HashMap::new();
    for (old, text) in previous.iter().enumerate() {
        if !used[old] {
            occurrences.entry(text).or_default().push_back(old);
        }
    }
    for (&text, entry) in lines.iter().zip(&mut reuse) {
        if entry.is_none()
            && let Some(old) = occurrences.get_mut(text).and_then(VecDeque::pop_front)
        {
            *entry = Some(old);
            used[old] = true;
        }
    }

    // Ghép từng cặp sửa trong khoảng có hai đầu đã xác định theo thứ tự.
    // Nếu khoảng đã có đoạn dời thì không đoán cặp từ vị trí còn trống.
    let (mut new_start, mut old_start) = (0, 0);
    for (new, old) in anchors.into_iter().chain([(lines.len(), previous.len())]) {
        let old_gap = old_start..old;
        let new_gap = new_start..new;
        if old_gap.len() == new_gap.len()
            && old_gap.clone().all(|index| !used[index])
            && reuse[new_gap.clone()].iter().all(Option::is_none)
        {
            for (entry, old_index) in reuse[new_gap].iter_mut().zip(old_gap) {
                *entry = Some(old_index);
            }
        }
        (new_start, old_start) = (new + 1, old + 1);
    }
    reuse
}

fn match_in_order(previous: &[String], lines: &[&str], offset: usize, reuse: &mut [Option<usize>]) {
    if previous.is_empty() || lines.is_empty() {
        return;
    }
    if let [line] = previous {
        if let Some(index) = lines.iter().position(|&text| text == line) {
            reuse[index] = Some(offset);
        }
        return;
    }

    // Chia dãy chung dài nhất thành hai nửa bằng hàng độ dài xuôi và ngược.
    // Chọn điểm chia bên trái nhất khi bằng điểm. Bỏ hai hàng trước khi đệ quy.
    let middle = previous.len() / 2;
    let (left, right) = previous.split_at(middle);
    let split = {
        let forward = common_lengths(left.iter().map(String::as_str), lines.iter().copied());
        let backward = common_lengths(
            right.iter().rev().map(String::as_str),
            lines.iter().rev().copied(),
        );
        forward
            .into_iter()
            .zip(backward.into_iter().rev())
            .enumerate()
            .max_by_key(|(index, (left, right))| (left + right, Reverse(*index)))
            .map_or(0, |(index, _)| index)
    };
    let (new_left, new_right) = lines.split_at(split);
    let (reuse_left, reuse_right) = reuse.split_at_mut(split);
    match_in_order(left, new_left, offset, reuse_left);
    match_in_order(right, new_right, offset + middle, reuse_right);
}

fn common_lengths<'a>(
    previous: impl Iterator<Item = &'a str>,
    lines: impl ExactSizeIterator<Item = &'a str> + Clone,
) -> Vec<usize> {
    let mut lengths = vec![0; lines.len() + 1];
    for old in previous {
        let mut diagonal = 0;
        for (index, new) in lines.clone().enumerate() {
            let above = lengths[index + 1];
            lengths[index + 1] = if old == new {
                diagonal + 1
            } else {
                above.max(lengths[index])
            };
            diagonal = above;
        }
    }
    lengths
}

pub(super) fn paragraph_text(paragraph: &Value) -> String {
    paragraph["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|node| node["text"].as_str())
        .collect()
}

fn decode(doc: &Value) -> String {
    doc["content"]
        .as_array()
        .into_iter()
        .flatten()
        .map(paragraph_text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Tên hiện ở danh sách: tiêu đề, trống thì dòng đầu của nội dung.
pub(super) fn display_title(title: String, body: &str) -> String {
    if !title.is_empty() {
        return title;
    }
    body.lines()
        .next()
        .unwrap_or_default()
        .graphemes(true)
        .take(DISPLAY_TITLE_LENGTH)
        .collect()
}

// Lọc trên siêu dữ liệu trước khi mở Doc. Chỉ trang đầu cần tổng và tên thẻ. `targets` là mọi ID
// tính là đích đang lọc.
pub(super) fn read_page(
    vault: &Vault,
    conn: &Connection,
    req: &super::commands::IdeaListReq,
    targets: Option<&[Uuid]>,
) -> Result<super::commands::IdeaListRes, AppError> {
    use super::{commands as ipc, search, validate_code};
    use crate::common::{id::ContextId, tag_name::normalized_name};
    use rusqlite::OptionalExtension;
    if req.limit == 0 {
        return Err(invalid("limit", "invalid"));
    }
    if req.tag_id.is_some() && req.tag_name.is_some() {
        return Err(invalid("tag_name", "invalid"));
    }
    let story = match req.scope_id {
        Some(scope) => match scope_target(conn, scope)? {
            ScopeTarget::Story(_) => Some(scope),
            _ => None,
        },
        None => None,
    };
    if let Some(code) = &req.lifecycle_code {
        validate_code("lifecycle_code", code, |c| &c.lifecycle_code)?;
    }
    let unused = req.use_code.as_deref() == Some("unused");
    let use_code = req.use_code.as_deref().filter(|_| !unused);
    if let Some(code) = use_code.filter(|c| *c != "none") {
        validate_code("use_code", code, |c| &c.use_code)?;
    }
    let name = req.tag_name.as_deref().map(normalized_name);
    let text = req.text.as_deref().map(str::trim).filter(|t| !t.is_empty());
    let mut tags = super::tags::page_tags(conn)?;
    // Hỏi trước khi tìm: chỉ mục bắt kịp xen giữa thì cùng lắm báo thừa, không báo thiếu. Kho chỉ đọc
    // không bao giờ bắt kịp nên không nói là đang cập nhật.
    let index_updating =
        text.is_some() && !req.archived && !vault.is_read_only() && search_status(vault)?.updating;
    let hits = match text {
        // Lưu trữ dùng lối liệt kê riêng, kể cả khi chỉ mục còn đoạn cũ.
        Some(_) if req.archived => Some(HashSet::new()),
        Some(text) => Some(search::matching_ideas(
            vault,
            conn,
            req.scope_id,
            text,
            &tags,
        )?),
        None => None,
    };
    let first = req.cursor.is_none();
    let library_id = if first {
        conn.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |r| r.get(0).map(Uuid::from_bytes),
        )
        .optional()?
    } else {
        None
    };
    let mut names = std::collections::BTreeMap::new();
    let mut stmt=conn.prepare(
    "WITH counts AS (
       SELECT idea_id,
       count(DISTINCT CASE WHEN use_code='reference' THEN target_id END) AS refs,
       count(DISTINCT CASE WHEN use_code='planned' THEN target_id END) AS planned,
       count(DISTINCT CASE WHEN use_code='used' THEN target_id END) AS used
       FROM idea_uses WHERE detached_utc_ms IS NULL GROUP BY idea_id
     )
     SELECT i.idea_id,i.title,i.body_doc_id,i.updated_utc_ms,o.owner_scope_id,
            i.lifecycle_code,s.title,c.context_id,coalesce(u.refs,0),coalesce(u.planned,0),coalesce(u.used,0)
     FROM ideas i JOIN objects o ON o.object_id=i.idea_id
     LEFT JOIN counts u ON u.idea_id=i.idea_id
     LEFT JOIN stories s ON s.story_id=o.owner_scope_id
     LEFT JOIN objects parent ON parent.object_id=s.story_id
     LEFT JOIN contexts c ON c.scope_id=o.owner_scope_id AND c.context_kind IN ('main','library')
     WHERE ((?1 IS NULL AND (c.context_kind='library' OR (parent.lifecycle='active' AND parent.presence='present')))
       OR o.owner_scope_id=?1 OR EXISTS (SELECT 1 FROM scope_shared_refs r WHERE r.using_scope_id=?1
       AND r.object_id=i.idea_id AND r.object_kind='idea'))
       AND o.presence='present' AND o.lifecycle=?2
       AND (?3 IS NULL OR (i.updated_utc_ms,i.idea_id)<(?3,?4))
       AND (?5 IS NULL OR EXISTS (SELECT 1 FROM idea_uses t WHERE t.idea_id=i.idea_id
         AND t.target_id IN (SELECT unhex(value) FROM json_each(?5)) AND t.detached_utc_ms IS NULL AND (?6 IS NULL OR t.use_code=?6)))
       AND (NOT ?7 OR NOT EXISTS (SELECT 1 FROM idea_uses t WHERE t.idea_id=i.idea_id
         AND t.use_code='used' AND t.detached_utc_ms IS NULL AND (?5 IS NULL OR t.target_id IN (SELECT unhex(value) FROM json_each(?5)))
         AND (?8 IS NULL OR t.context_id IN (SELECT context_id FROM contexts WHERE scope_id=?8))))
     ORDER BY i.updated_utc_ms DESC,i.idea_id DESC")?;
    let mut rows = stmt.query(params![
        req.scope_id.map(|s| *s.as_bytes()),
        if req.archived { "archived" } else { "active" },
        req.cursor.as_ref().map(|c| c.updated_utc_ms),
        req.cursor.as_ref().map(|c| *c.id.as_bytes()),
        targets.map(super::link_target::id_list),
        use_code,
        // «Chưa sử dụng» xét trong nơi đang đứng: đích, rồi Truyện; ở Thư viện thì mọi nơi dùng.
        unused,
        story.map(Uuid::into_bytes)
    ])?;
    let mut items: Vec<ipc::IdeaSummary> = Vec::new();
    let mut total = 0;
    let mut next = None;
    while let Some(row) = rows.next()? {
        let id = Uuid::from_bytes(row.get(0)?);
        let linked = tags.remove(&id).unwrap_or_default();
        if first {
            for tag in &linked {
                names
                    .entry(normalized_name(&tag.name))
                    .or_insert_with(|| tag.name.clone());
            }
        }
        let lifecycle_code: String = row.get(5)?;
        let use_summary = ipc::IdeaUseSummary {
            reference: row.get(8)?,
            planned: row.get(9)?,
            used: row.get(10)?,
        };
        let used = match use_code {
            // Có đích thì câu truy vấn đã xét loại dùng; số đếm ở đây là tổng mọi đích.
            _ if req.target_id.is_some() => true,
            None => true,
            Some("reference") => use_summary.reference > 0,
            Some("planned") => use_summary.planned > 0,
            Some("used") => use_summary.used > 0,
            _ => use_summary.reference + use_summary.planned + use_summary.used == 0,
        };
        if !used
            || req
                .lifecycle_code
                .as_ref()
                .is_some_and(|c| c != &lifecycle_code)
            || req
                .tag_id
                .is_some_and(|t| !linked.iter().any(|l| l.id == t))
            || name
                .as_ref()
                .is_some_and(|n| !linked.iter().any(|t| normalized_name(&t.name) == *n))
        {
            continue;
        }
        let context = row.get::<_, Option<[u8; 16]>>(7)?.map(Uuid::from_bytes);
        let doc = row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes);
        if hits.as_ref().is_some_and(|ids| !ids.contains(&id)) {
            continue;
        }
        total += 1;
        if items.len() == req.limit as usize {
            if let Some(last) = items.last() {
                next = Some(ipc::IdeaCursor {
                    id: last.id,
                    updated_utc_ms: last.updated_utc_ms,
                });
            }
            if !first {
                break;
            }
            continue;
        }
        let scope_id = Uuid::from_bytes(row.get(4)?);
        let body = if let (Some(c), Some(d)) = (context, doc) {
            decode(
                &body::read(
                    conn,
                    DocTarget {
                        context_id: ContextId(c),
                        doc_id: DocId(d),
                    },
                )?
                .content,
            )
        } else {
            String::new()
        };
        let title: String = row.get(1)?;
        items.push(ipc::IdeaSummary {
            id,
            scope_id,
            display_title: display_title(title, &body),
            story_title: row.get(6)?,
            updated_utc_ms: row.get(3)?,
            lifecycle_code,
            tags: linked.into_iter().map(Into::into).collect(),
            use_summary,
            excerpt: body.graphemes(true).take(200).collect(),
            source: if req.scope_id.is_some_and(|s| s != scope_id) {
                ipc::IdeaSource::Shared
            } else {
                ipc::IdeaSource::Owned
            },
            via_scene_title: None,
        });
    }
    Ok(ipc::IdeaListRes {
        items,
        next,
        total: first.then_some(total),
        library_id,
        tag_names: first.then(|| names.into_values().collect()),
        index_updating,
    })
}
