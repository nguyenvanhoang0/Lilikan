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
            "doc.saved",
            "doc.main_changed",
            "object.restored",
        ]
    }

    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError> {
        if event.event_kind != "object.restored" {
            let (context, source_id) = event.context_id.zip(event.object_id).ok_or_else(|| {
                AppError::new("internal.bug")
                    .with_detail(format!("{} has no search target", event.event_kind))
            })?;
            return Ok(vec![SearchTarget {
                context_id: ContextId(context),
                source_id,
            }]);
        }

        let items = event
            .payload
            .as_ref()
            .and_then(|payload| payload.get("items"))
            .and_then(Value::as_array)
            .ok_or_else(|| {
                AppError::new("internal.bug").with_detail("object.restored has no items")
            })?;
        // Đích gốc của lượt khôi phục có thể khác Doc. Một Doc có đầu ở nhiều nhánh.
        let mut heads = source.prepare("SELECT context_id FROM doc_heads WHERE doc_id = ?1")?;
        let mut targets = Vec::new();
        for item in items {
            let source_id = item
                .as_str()
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or_else(|| {
                    AppError::new("internal.bug")
                        .with_detail("object.restored has an invalid item ID")
                })?;
            let contexts = heads.query_map([source_id.as_bytes()], |row| {
                row.get(0).map(ContextId::from_bytes)
            })?;
            for context in contexts {
                targets.push(SearchTarget {
                    context_id: context?,
                    source_id,
                });
            }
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
        let head = source.query_row(
            "SELECT d.title, r.revision_id, r.content_key, h.last_content_write_utc_ms IS NOT NULL
             FROM doc_heads h JOIN docs d USING (doc_id)
             JOIN objects o ON o.object_id = d.doc_id
             JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                                       (h.context_id, h.doc_id, h.main_version_id)
             JOIN doc_revisions r ON (r.doc_id, r.revision_id) = (t.doc_id, t.revision_id)
             WHERE h.context_id = ?1 AND h.doc_id = ?2
               AND o.presence = 'present' AND o.lifecycle = 'active'",
            params![target.context_id.to_bytes(), target.source_id.as_bytes()],
            |row| Ok((
                row.get::<_, String>(0)?,
                Uuid::from_bytes(row.get(1)?),
                row.get::<_, String>(2)?,
                row.get::<_, bool>(3)?,
            )),
        ).optional()?;
        let Some((title, revision, content_key, written)) = head else {
            return Ok(None);
        };

        // Con trỏ JSON rỗng mở cả Doc khi khớp tiêu đề, còn đoạn dùng đường dẫn trong revision.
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

fn visit_segments(node: &Value, path: &str, segments: &mut Vec<SearchSegment>) {
    if let Some(text) = node.get("text").and_then(Value::as_str) {
        segments.push(SearchSegment {
            key: path.into(),
            text: text.into(),
        });
        return;
    }
    let Some(children) = node.get("content").and_then(Value::as_array) else {
        return;
    };
    let mut text = String::new();
    for (i, child) in children.iter().enumerate() {
        if let Some(inline) = child.get("text").and_then(Value::as_str) {
            text.push_str(inline);
        } else {
            if !text.is_empty() {
                text.push('\n');
            }
            visit_segments(child, &format!("{path}/content/{i}"), segments);
        }
    }
    if !text.is_empty() {
        segments.push(SearchSegment {
            key: path.into(),
            text,
        });
    }
}
