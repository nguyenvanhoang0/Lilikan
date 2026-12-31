//! Bộ chiếu các đoạn Doc của bản chính theo ngữ cảnh.

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{error::AppError, id::ContextId};
use crate::foundation::{n1_vault::core_events::CoreEvent, n4_versions::read_content};

use super::{
    index::DOC_PART,
    projectors::{SearchProjection, SearchProjector, SearchSegment, SearchTarget},
};

/// Tên mà tác giả thấy của một Doc: Chương giữ tên ở chính nó và để trống tên của Doc chính (phiếu
/// P-A49), còn bản phần và bản thảo mang tên riêng. Câu dùng nó đặt bí danh `d` cho `docs`, `cd` cho
/// `chapter_docs`, `ch` cho `chapters`. Bộ chiếu và phép đối chiếu lúc tìm phải cùng luật này.
pub(super) const DOC_HEADING: &str =
    "CASE WHEN cd.role_code = 'main' THEN ch.title ELSE d.title END";

pub(super) struct DocProjector;

impl SearchProjector for DocProjector {
    fn name(&self) -> &'static str {
        "doc"
    }

    fn source_part(&self) -> &'static str {
        DOC_PART
    }

    fn source_kind(&self) -> &'static str {
        "doc"
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &[
            "doc.created",
            "doc.renamed",
            "doc.saved",
            "doc.main_changed",
            "object.restored",
            "structure.created",
            "structure.moved",
            "structure.updated",
        ]
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        match event.event_kind.as_str() {
            "structure.moved" => return moved_targets(event),
            "structure.created" | "structure.updated" => return chapter_targets(source, event),
            _ => {}
        }
        if !matches!(event.event_kind.as_str(), "object.restored" | "doc.renamed") {
            let (context, source_id) = event.context_id.zip(event.object_id).ok_or_else(|| {
                AppError::new("internal.bug")
                    .with_detail(format!("{} has no search target", event.event_kind))
            })?;
            return Ok(vec![SearchTarget {
                context_id: ContextId(context),
                source_id,
            }]);
        }

        // Tên dùng chung cho mọi đầu của Doc. Khôi phục cũng cần chiếu lại từng đầu.
        let mut heads = source.prepare("SELECT context_id FROM doc_heads WHERE doc_id = ?1")?;
        let mut targets = Vec::new();
        let mut add_heads = |source_id: Uuid| -> Result<(), AppError> {
            let contexts = heads.query_map([source_id.as_bytes()], |row| {
                row.get(0).map(ContextId::from_bytes)
            })?;
            for context in contexts {
                targets.push(SearchTarget {
                    context_id: context?,
                    source_id,
                });
            }
            Ok(())
        };

        if event.event_kind == "doc.renamed" {
            let doc_id = event.object_id.ok_or_else(|| {
                AppError::new("internal.bug").with_detail("doc.renamed has no Doc ID")
            })?;
            add_heads(doc_id)?;
            return Ok(targets);
        }

        // Đích gốc của lượt khôi phục có thể khác Doc.
        let items = event
            .payload
            .as_ref()
            .and_then(|payload| payload.get("items"))
            .and_then(Value::as_array)
            .ok_or_else(|| {
                AppError::new("internal.bug").with_detail("object.restored has no items")
            })?;
        for item in items {
            let source_id = item
                .as_str()
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or_else(|| {
                    AppError::new("internal.bug")
                        .with_detail("object.restored has an invalid item ID")
                })?;
            add_heads(source_id)?;
        }
        Ok(targets)
    }

    fn snapshot_targets(&self, source: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        let mut query = source
            .prepare("SELECT context_id, doc_id FROM doc_heads ORDER BY context_id, doc_id")?;
        let targets = query.query_map([], |row| {
            Ok(SearchTarget {
                context_id: ContextId::from_bytes(row.get(0)?),
                source_id: Uuid::from_bytes(row.get(1)?),
            })
        })?;
        Ok(targets.collect::<rusqlite::Result<_>>()?)
    }

    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        let sql = format!(
            "SELECT {DOC_HEADING}, r.revision_id, r.content_key,
                    h.last_content_write_utc_ms IS NOT NULL
             FROM doc_heads h JOIN docs d USING (doc_id)
             LEFT JOIN chapter_docs cd ON (cd.context_id, cd.doc_id) = (h.context_id, h.doc_id)
             LEFT JOIN chapters ch ON ch.chapter_id = cd.chapter_id
             JOIN objects o ON o.object_id = d.doc_id
             JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                                       (h.context_id, h.doc_id, h.main_version_id)
             JOIN doc_revisions r ON (r.doc_id, r.revision_id) = (t.doc_id, t.revision_id)
             WHERE h.context_id = ?1 AND h.doc_id = ?2
               AND o.presence = 'present' AND o.lifecycle = 'active'"
        );
        let key = params![target.context_id.to_bytes(), target.source_id.as_bytes()];
        let head = source
            .query_row(&sql, key, |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    Uuid::from_bytes(row.get(1)?),
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            })
            .optional()?;
        let Some((title, revision, content_key, written)) = head else {
            return Ok(None);
        };

        // Con trỏ JSON rỗng mở cả Doc khi khớp tên, còn đoạn dùng đường dẫn trong revision.
        let mut segments = vec![SearchSegment {
            key: String::new(),
            text: title,
        }];
        if written {
            visit_segments(&read_content(source, &content_key)?, "", &mut segments);
        }
        Ok(Some(SearchProjection {
            revision_id: Some(revision),
            stamp: revision.to_string(),
            segments,
        }))
    }
}

// Đổi tên Chương, hay bản thảo thành Chương, đổi dòng khớp tên mà không lưu bản văn nào. Chiếu lại mọi
// đầu của Doc chính, vì lượt thành Chương còn xóa tên Doc vốn dùng chung cho mọi ngữ cảnh.
fn chapter_targets(source: &Connection, event: &CoreEvent) -> Result<Vec<SearchTarget>, AppError> {
    if event.object_kind.as_deref() != Some("chapter") {
        return Ok(Vec::new());
    }
    let chapter = event.object_id.ok_or_else(|| {
        AppError::new("internal.bug").with_detail(format!("{} has no chapter ID", event.event_kind))
    })?;
    let mut heads = source.prepare(
        "SELECT DISTINCT h.context_id, h.doc_id FROM chapter_docs cd JOIN doc_heads h USING (doc_id)
         WHERE cd.chapter_id = ?1 AND cd.role_code = 'main'",
    )?;
    let targets = heads.query_map([chapter.as_bytes()], |row| {
        Ok(SearchTarget {
            context_id: ContextId::from_bytes(row.get(0)?),
            source_id: Uuid::from_bytes(row.get(1)?),
        })
    })?;
    Ok(targets.collect::<rusqlite::Result<_>>()?)
}

// Quyển và Chương dời thì Doc giữ nguyên ngữ cảnh. Bản thảo dời thì chiếu lại cả nơi cũ, vì
// nơi đó không còn đầu Doc và bản chiếu rỗng sẽ xóa dòng chỉ mục.
fn moved_targets(event: &CoreEvent) -> Result<Vec<SearchTarget>, AppError> {
    if event.object_kind.as_deref() != Some("doc") {
        return Ok(Vec::new());
    }
    let source_id = event.object_id.ok_or_else(|| {
        AppError::new("internal.bug").with_detail("structure.moved has no Doc ID")
    })?;
    ["from_context_id", "to_context_id"]
        .into_iter()
        .map(|field| {
            let context = event
                .payload
                .as_ref()
                .and_then(|payload| payload[field].as_str())
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or_else(|| {
                    AppError::new("internal.bug")
                        .with_detail(format!("structure.moved has no {field}"))
                })?;
            Ok(SearchTarget {
                context_id: ContextId(context),
                source_id,
            })
        })
        .collect()
}

fn visit_segments(node: &Value, path: &str, segments: &mut Vec<SearchSegment>) {
    if node.get("text").and_then(Value::as_str).is_none()
        && let Some(children) = node.get("content").and_then(Value::as_array)
    {
        for (index, child) in children.iter().enumerate() {
            if child.get("text").and_then(Value::as_str).is_none() {
                visit_segments(child, &format!("{path}/content/{index}"), segments);
            }
        }
    }
    if let Some((text, _)) = segment_text(node) {
        segments.push(SearchSegment {
            key: path.into(),
            text,
        });
    }
}

/// Lấy đoạn dùng cho khóa v1 và số nút xuống dòng đầu đoạn từ blob đã đọc.
pub(super) fn read_segment(content: &Value, segment_key: &str) -> Option<(String, usize)> {
    content.pointer(segment_key).and_then(segment_text)
}

// V1 bỏ ngắt dòng đầu. Giữ số nút đó để chiếu vị trí v1 về đoạn gốc lúc đọc.
fn segment_text(node: &Value) -> Option<(String, usize)> {
    if let Some(text) = node.get("text").and_then(Value::as_str) {
        return Some((text.into(), 0));
    }
    let children = node.get("content").and_then(Value::as_array)?;
    let mut text = String::new();
    let mut leading_breaks = 0;
    for child in children {
        if let Some(inline) = child.get("text").and_then(Value::as_str) {
            text.push_str(inline);
        } else if !text.is_empty() {
            text.push('\n');
        } else if child["type"] == "hardBreak" {
            leading_breaks += 1;
        }
    }
    (!text.is_empty()).then_some((text, leading_breaks))
}
