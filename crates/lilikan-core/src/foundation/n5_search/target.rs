//! Đọc đích mở của một kết quả tìm Doc trong Workspace.

use std::ops::Range;

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use crate::common::{error::AppError, id::DocId};
use crate::foundation::{
    n1_vault::storage::{DbFile, Vault},
    n3_editor::{EdDocOpenRes, read_doc_language},
    n4_versions::{Revision, find_revision, read_content, read_main_tip},
};

use super::{SearchHit, doc::read_segment, index::DOC_PART};

/// Chọn mốc trong kết quả hoặc tip bản chính hiện hành.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchTargetVersion {
    #[default]
    HitRevision,
    MainTip,
}

/// Trạng thái đích mở theo `[n5.search].target_status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchTargetStatus {
    Matched,
    Changed,
    Deleted,
    RevisionPruned,
}

impl SearchTargetStatus {
    /// Mã ổn định trong danh mục của N5.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Matched => "khop",
            Self::Changed => "da_doi",
            Self::Deleted => "bi_xoa",
            Self::RevisionPruned => "ban_cu_da_don",
        }
    }
}

/// Vị trí trong chính revision được trả, theo đơn vị UTF-16 của đoạn gốc.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchTargetPosition {
    Start,
    Segment {
        segment_key: String,
        offset_utf16: usize,
    },
}

/// Đích mở trong ảnh chụp Workspace. Đích đã xóa hoặc đã dọn không có mốc và vị trí.
#[derive(Debug, PartialEq, Eq)]
pub struct ResolvedSearchTarget {
    pub doc_id: DocId,
    pub revision_id: Option<Uuid>,
    pub position: Option<SearchTargetPosition>,
    pub status: SearchTargetStatus,
}

/// Giải đích của hit Doc trong một ảnh chụp Workspace, kể cả khi chỉ mục đã đổi.
/// Hit không hợp lệ trả `input.invalid`, mốc hoặc đích sai ngữ cảnh trả `notfound.object`.
/// Đích hợp lệ đã xóa mềm hoặc đã dọn mốc trả trạng thái thay vì vị trí.
pub fn resolve_search_target(
    vault: &Vault,
    hit: &SearchHit,
    version: SearchTargetVersion,
) -> Result<ResolvedSearchTarget, AppError> {
    resolve_target(vault, hit, version, false).map(|(target, _)| target)
}

/// Giải đích cho Studio. Chỉ trả thêm nội dung khi mở mốc cũ còn tồn tại.
/// Nội dung chỉ đọc lấy trong cùng snapshot với đích, không cấp quyền hay ghi lịch sử.
/// Với nhánh lịch sử đã đứt, chỉ chọn bản chính khi Doc ở đúng ngữ cảnh;
/// trả vị trí đầu Doc. Hit khác Doc hay ngữ cảnh không còn dùng được trả `notfound.object`.
pub fn resolve_search_target_for_open(
    vault: &Vault,
    hit: &SearchHit,
    version: SearchTargetVersion,
) -> Result<(ResolvedSearchTarget, Option<EdDocOpenRes>), AppError> {
    resolve_target(vault, hit, version, true)
}

fn resolve_target(
    vault: &Vault,
    hit: &SearchHit,
    version: SearchTargetVersion,
    for_studio: bool,
) -> Result<(ResolvedSearchTarget, Option<EdDocOpenRes>), AppError> {
    let source_id = hit
        .revision_id
        .filter(|_| hit.source_part == DOC_PART && hit.source_kind == "doc")
        .ok_or_else(|| {
            AppError::new("input.invalid").with_detail("Expected a Doc search hit with a revision")
        })?;
    if !hit.segment_key.is_empty() && hit.match_utf16.as_ref().is_some_and(Range::is_empty) {
        return Err(invalid_span());
    }
    let doc_id = DocId(hit.source_id);
    vault.read(DbFile::Workspace, |conn| {
        let archived = doc_archived(conn, hit, doc_id)?;
        let source = match find_revision(conn, source_id)? {
            Some(source) => match check_revision_context(conn, hit, doc_id, &source) {
                Ok(()) => Some(source),
                // TL 18/12: mốc mất đường nối vẫn bị từ chối khi mở mốc.
                // Khi tác giả chọn bản chính của đúng Doc ở ngữ cảnh đã kiểm,
                // bỏ mốc nguồn chưa xác thực và để P-C15 trả vị trí đầu Doc.
                Err(error)
                    if for_studio
                        && version == SearchTargetVersion::MainTip
                        && source.doc_id == doc_id
                        && error.code == "notfound.object" =>
                {
                    None
                }
                Err(error) => return Err(error),
            },
            None => None,
        };
        if archived {
            return Ok((unavailable(doc_id, SearchTargetStatus::Deleted), None));
        }

        let tip = match version {
            SearchTargetVersion::HitRevision => None,
            SearchTargetVersion::MainTip => Some(read_main_tip(conn, hit.context_id, doc_id)?),
        };
        let Some(target) = tip.as_ref().or(source.as_ref()) else {
            return Ok((
                unavailable(doc_id, SearchTargetStatus::RevisionPruned),
                None,
            ));
        };
        let content = read_content(conn, &target.content_key)?;
        let (status, position) = if target.revision_id == source_id {
            (SearchTargetStatus::Matched, exact_position(hit, &content)?)
        } else {
            (
                SearchTargetStatus::Changed,
                relocated_position(conn, hit, source.as_ref(), &content)?,
            )
        };
        let snapshot = if for_studio
            && version == SearchTargetVersion::HitRevision
            && read_main_tip(conn, hit.context_id, doc_id)?.revision_id != target.revision_id
        {
            Some(EdDocOpenRes {
                revision_id: target.revision_id,
                version_id: target.version_id,
                can_edit: false,
                content,
                resume: None,
                resume_relocated: false,
                fallback: None,
                lost_version_id: None,
                language_tag: read_doc_language(conn, doc_id)?,
            })
        } else {
            None
        };
        Ok((
            ResolvedSearchTarget {
                doc_id,
                revision_id: Some(target.revision_id),
                position: Some(position),
                status,
            },
            snapshot,
        ))
    })
}

fn unavailable(doc_id: DocId, status: SearchTargetStatus) -> ResolvedSearchTarget {
    ResolvedSearchTarget {
        doc_id,
        revision_id: None,
        position: None,
        status,
    }
}

fn doc_archived(conn: &Connection, hit: &SearchHit, doc_id: DocId) -> Result<bool, AppError> {
    conn.query_row(
        "SELECT 'archived' IN (doc.lifecycle, scope.lifecycle)
         FROM doc_heads h
         JOIN objects doc ON doc.object_id = h.doc_id
         JOIN objects context ON context.object_id = h.context_id
         JOIN contexts place ON place.context_id = h.context_id
         JOIN objects scope ON scope.object_id = place.scope_id
         WHERE h.doc_id = ?1 AND h.context_id = ?2
           AND doc.lifecycle IN ('active', 'archived') AND doc.presence = 'present'
           AND context.lifecycle = 'active' AND context.presence = 'present'",
        params![doc_id.to_bytes(), hit.context_id.to_bytes()],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

fn check_revision_context(
    conn: &Connection,
    hit: &SearchHit,
    doc_id: DocId,
    source: &Revision,
) -> Result<(), AppError> {
    if source.doc_id != doc_id {
        return Err(AppError::new("notfound.object"));
    }
    // Sau khi dời Doc, ngữ cảnh nhận có thể giữ mốc cũ trong lịch sử của tip.
    // Chỉ đi theo cha của cùng phiên bản để chứng minh mốc thuộc đích đang mở.
    if source.context_id != hit.context_id
        && !conn.query_row(
            "WITH RECURSIVE lineage(revision_id) AS (
                SELECT revision_id FROM doc_version_tips
                WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3
                UNION
                SELECT r.parent_revision_id FROM lineage l
                JOIN doc_revisions r USING (revision_id)
                WHERE r.doc_id = ?2 AND r.version_id = ?3
                  AND r.parent_revision_id IS NOT NULL AND l.revision_id <> ?4
             )
             SELECT EXISTS (SELECT 1 FROM lineage WHERE revision_id = ?4)",
            params![
                hit.context_id.to_bytes(),
                doc_id.to_bytes(),
                source.version_id.as_bytes(),
                source.revision_id.as_bytes()
            ],
            |row| row.get::<_, bool>(0),
        )?
    {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}

fn exact_position(hit: &SearchHit, content: &Value) -> Result<SearchTargetPosition, AppError> {
    let Some(span) = hit
        .match_utf16
        .as_ref()
        .filter(|_| !hit.segment_key.is_empty())
    else {
        return Ok(SearchTargetPosition::Start);
    };
    let text = original_segment(content, &hit.segment_key).ok_or_else(invalid_span)?;
    matched_text(&text, span)?;
    Ok(SearchTargetPosition::Segment {
        segment_key: hit.segment_key.clone(),
        offset_utf16: span.start,
    })
}

fn relocated_position(
    conn: &Connection,
    hit: &SearchHit,
    source: Option<&Revision>,
    target: &Value,
) -> Result<SearchTargetPosition, AppError> {
    let Some((source, span)) = source
        .zip(hit.match_utf16.as_ref())
        .filter(|_| !hit.segment_key.is_empty())
    else {
        return Ok(SearchTargetPosition::Start);
    };
    let content = read_content(conn, &source.content_key)?;
    let Some(text) = original_segment(&content, &hit.segment_key) else {
        return Ok(SearchTargetPosition::Start);
    };
    let matched = matched_text(&text, span)?;
    let Some(segment_key) = content
        .pointer(&hit.segment_key)
        .and_then(segment_id)
        .and_then(|id| segment_key_by_id(target, id))
    else {
        return Ok(SearchTargetPosition::Start);
    };
    let Some(offset_utf16) = original_segment(target, &segment_key)
        .and_then(|text| nearest_offset(&text, matched, span.start))
    else {
        return Ok(SearchTargetPosition::Start);
    };
    Ok(SearchTargetPosition::Segment {
        segment_key,
        offset_utf16,
    })
}

fn original_segment(content: &Value, segment_key: &str) -> Option<String> {
    let (text, leading_breaks) = read_segment(content, segment_key)?;
    Some(if leading_breaks == 0 {
        text
    } else {
        "\n".repeat(leading_breaks) + &text
    })
}

fn segment_id(node: &Value) -> Option<&str> {
    node.pointer("/attrs/id")?
        .as_str()
        .filter(|id| !id.is_empty())
}

fn segment_key_by_id(node: &Value, id: &str) -> Option<String> {
    if segment_id(node) == Some(id) {
        return Some(String::new());
    }
    node.get("content")?
        .as_array()?
        .iter()
        .enumerate()
        .find_map(|(index, child)| {
            segment_key_by_id(child, id).map(|suffix| format!("/content/{index}{suffix}"))
        })
}

fn invalid_span() -> AppError {
    AppError::new("input.invalid").with_detail("Invalid search match UTF-16 range")
}

fn matched_text<'a>(text: &'a str, span: &Range<usize>) -> Result<&'a str, AppError> {
    let mut utf16 = 0;
    let mut boundaries =
        std::iter::once((0, 0)).chain(text.grapheme_indices(true).map(|(byte, grapheme)| {
            utf16 += grapheme.encode_utf16().count();
            (utf16, byte + grapheme.len())
        }));
    let (_, start) = boundaries
        .find(|(offset, _)| *offset >= span.start)
        .filter(|(offset, _)| *offset == span.start)
        .ok_or_else(invalid_span)?;
    let (_, end) = boundaries
        .find(|(offset, _)| *offset >= span.end)
        .filter(|(offset, _)| *offset == span.end)
        .ok_or_else(invalid_span)?;
    Ok(&text[start..end])
}

fn nearest_offset(text: &str, matched: &str, from: usize) -> Option<usize> {
    let matched: String = matched.nfc().collect();
    let mut normalized = String::new();
    let mut utf16 = 0;
    let mut boundaries = vec![(0, 0)];
    // Chiếu các biên NFC về cụm gốc để vị trí trả về giữ UTF-16 của tip.
    for grapheme in text.graphemes(true) {
        normalized.extend(grapheme.nfc());
        utf16 += grapheme.encode_utf16().count();
        boundaries.push((normalized.len(), utf16));
    }
    boundaries
        .iter()
        .filter_map(|&(start, offset)| {
            (normalized[start..].starts_with(&matched)
                && boundaries
                    .binary_search_by_key(&(start + matched.len()), |&(byte, _)| byte)
                    .is_ok())
            .then_some(offset)
        })
        .min_by_key(|&offset| (offset.abs_diff(from), offset))
}
