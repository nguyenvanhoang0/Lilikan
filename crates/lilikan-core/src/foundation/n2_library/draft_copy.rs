//! Sao chép Bản thảo thành một tài liệu riêng, dấu nguồn của bản sao, và hoàn tác lượt sao (P-G44).

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    chapter_moves::{conflict, undo_recorded, update_field, update_optional},
    draft_order::{Shelf, place, prepare_order},
    draft_placement::{read_placement, require_draft_volume},
    draft_references::{
        DraftReferenceHook, LeftBehind, is_targeted, purge_objects, record_undo, refused,
    },
    storage::story_context,
    structure::{Change, record_changes},
    translation_places::{DraftChapterHook, chapter_of_doc, translation_conflict},
    update::{checked_title, invalid_field},
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId, VolumeId},
    },
    contracts::doc_references::has_module_reference,
    foundation::{
        n1_vault::{
            object_registry::read_object,
            storage::{DbFile, Vault},
        },
        n3_editor::{
            DocTarget, Editor, create_copied_doc, has_marks, has_rescue_buffer, read_copy_source,
        },
        n4_versions::{has_doc_head, untouched_version},
    },
};

const OP_KIND: &str = "doc_copy";

/// Nơi nhận bản sao. Trống cả hai là Thư viện; có Quyển thì phải có Truyện.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DraftDestination {
    #[ts(optional)]
    pub story_id: Option<StoryId>,
    #[ts(optional)]
    pub volume_id: Option<VolumeId>,
}

/// Sao một Bản thảo, hoặc Doc chính của một Chương, tới `to`. ID của bản sao là `op_id`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftCopyReq {
    pub op_id: OpId,
    pub doc_id: DocId,
    /// Tên của bản sao. Trống thì lấy tên bản gốc; màn tự thêm hậu tố khi cần.
    #[ts(optional)]
    pub title: Option<String>,
    pub to: DraftDestination,
}

/// Bản sao và số mục của bản gốc không đi cùng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftCopyRes {
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub left_behind: LeftBehind,
}

/// Hoàn tác lượt `lib_draft_copy` mang mã `target_op_id`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftCopyUndoReq {
    pub op_id: OpId,
    pub target_op_id: OpId,
}

/// Bản sao đã bỏ hẳn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftCopyUndoRes {}

/// Tài liệu cần đọc dấu nguồn.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDocOriginGetReq {
    pub doc_id: DocId,
}

/// Bài gốc của một bản sao, theo tên lúc sao.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocOrigin {
    pub doc_title: String,
    /// Trống khi lúc sao bài gốc ở Thư viện.
    pub story_title: Option<String>,
    pub copied_utc_ms: UtcMs,
    /// Chỗ mở bài gốc, trống khi bài gốc không có trong kho hoặc đang ở Lưu trữ.
    pub target: Option<DocTarget>,
    /// Mốc đã sao, trống khi không còn trong lịch sử của bài gốc.
    pub revision_id: Option<Uuid>,
}

/// Trống khi tài liệu không phải là bản sao.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDocOriginGetRes {
    pub origin: Option<DocOrigin>,
}

/// Chỗ và tình trạng của bản sao lúc vừa tạo, ghi ở lịch sử cấu trúc để lượt hoàn tác so lại.
#[derive(Serialize, Deserialize)]
struct CopyRecord {
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    sort_key: Option<String>,
    title: String,
    language_tag: String,
    revision_id: Uuid,
    left_behind: LeftBehind,
    request: String,
}

/// Tạo tài liệu mới mang chữ của phiên bản đang viết, trong một giao dịch; bản gốc không đổi gì. Ở Truyện
/// và Quyển bản sao đứng đầu «Thứ tự của tôi». Không mang theo liên kết tên, cảnh, ý và ghi chú.
///
/// Bản gốc hay nơi nhận ở Lưu trữ, bản gốc là bản dịch trả `conflict.state` kèm lý do `archived`,
/// `translation`. Sai loại tài liệu, sai Quyển hay tên trả `input.invalid`; không còn trong kho trả
/// `notfound.object`. Gửi lại cùng `op_id` trả kết quả cũ, yêu cầu khác trả `conflict.state`.
pub fn lib_draft_copy(
    vault: &Vault,
    req: LibDraftCopyReq,
    now: UtcMs,
    translations: &[&dyn DraftChapterHook],
    references: &[&dyn DraftReferenceHook],
) -> Result<LibDraftCopyRes, AppError> {
    let request = request_fingerprint(&req);
    vault.write(DbFile::Workspace, |tx| {
        if let Some(copied) = replay(tx, req.op_id, &request)? {
            return Ok(copied);
        }
        let source = read_source(tx, req.doc_id, translations)?;
        let to = read_destination(tx, req.to)?;
        let title = match &req.title {
            Some(title) => checked_title(title)?,
            None => source.title.clone(),
        };
        let text = read_copy_source(tx, source.target)?;
        let mut left_behind = LeftBehind {
            notes: tx.query_row(
                "SELECT count(*) FROM doc_notes WHERE doc_id = ?1",
                [req.doc_id.to_bytes()],
                |row| row.get(0),
            )?,
            ..LeftBehind::default()
        };
        for hook in references {
            hook.count_links(tx, source.target, &mut left_behind)?;
        }

        let copy = DocTarget {
            context_id: to.context,
            doc_id: DocId(req.op_id.0),
        };
        // Đọc dãy trước khi tạo Doc, nếu không chính bản sao cũng được cấp chỗ ở cuối.
        let order = to.shelf.map(|shelf| prepare_order(tx, shelf)).transpose()?;
        let origin_revision = text.revision_id;
        let revision_id = create_copied_doc(tx, text, copy, &title, req.op_id, now)?;
        let sort_key = match (to.shelf, order) {
            (Some(shelf), Some(mut order)) => {
                let key = order.insert_first(copy.doc_id)?;
                place(tx, shelf, copy.doc_id, &key)?;
                Some(key)
            }
            _ => None,
        };
        tx.execute(
            "INSERT INTO doc_origins (doc_id, origin_doc_id, origin_revision_id, doc_title, story_title,
                                      copied_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                copy.doc_id.to_bytes(),
                req.doc_id.to_bytes(),
                origin_revision.as_bytes(),
                source.title,
                source.story_title,
                now
            ],
        )?;
        let record = CopyRecord {
            context_id: to.context,
            volume_id: req.to.volume_id,
            sort_key,
            language_tag: read_language(tx, copy.doc_id)?,
            title,
            revision_id,
            left_behind,
            request: request.clone(),
        };
        let change = Change {
            object_id: copy.doc_id.0,
            kind: "doc",
            before: None,
            after: Some(json!(record)),
            neighbors: None,
        };
        record_changes(tx, req.op_id, to.context, OP_KIND, &[change], now)?;
        breakpoint!("n2.draft_copy.before_commit");
        Ok(LibDraftCopyRes {
            context_id: to.context,
            doc_id: copy.doc_id,
            left_behind,
        })
    })
}

/// Bỏ hẳn bản sao còn y như lúc tạo. Đã có gì khác thì trả `conflict.state`, bản sao còn nguyên và `fields`
/// nêu mọi lý do: `archived`; `moved` đã đổi chỗ hay thành Chương; `renamed`; `edited` đã viết, đổi ngôn ngữ
/// hoặc còn bản cứu; `referenced` có ghi chú, ý, cảnh, liên kết, bản dịch hay việc trỏ tới. Đang mở để viết
/// trả `conflict.edit_rights`. Gửi lại cùng `op_id` không ghi thêm; lượt không phải lượt sao hoặc đã hoàn
/// tác trả `conflict.state`.
pub fn lib_draft_copy_undo(
    editor: &Editor,
    req: LibDraftCopyUndoReq,
    now: UtcMs,
    references: &[&dyn DraftReferenceHook],
) -> Result<LibDraftCopyUndoRes, AppError> {
    editor.with_drafts_move(|tx, editing| {
        if undo_recorded(tx, req.op_id, req.target_op_id)? {
            return Ok(LibDraftCopyUndoRes {});
        }
        let record = read_record(tx, req.target_op_id)?
            .ok_or_else(|| conflict("Expected a draft copy that has not been undone"))?;
        let copy = DocTarget {
            context_id: record.context_id,
            doc_id: DocId(req.target_op_id.0),
        };
        if editing == Some(copy.doc_id) {
            return Err(AppError::new("conflict.edit_rights"));
        }
        let reasons = changes_since_copy(tx, copy, &record, references)?;
        let version = untouched_version(tx, copy.doc_id, record.revision_id)?;
        let (Some(version), true) = (version, reasons.is_empty()) else {
            return Err(refused("doc_id", &reasons));
        };

        let doc = [copy.doc_id.to_bytes()];
        tx.execute("DELETE FROM doc_placements WHERE doc_id = ?1", doc)?;
        tx.execute("DELETE FROM doc_origins WHERE doc_id = ?1", doc)?;
        let scope: Uuid = tx.query_row(
            "SELECT scope_id FROM contexts WHERE context_id = ?1",
            [copy.context_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )?;
        purge_objects(
            tx,
            req.op_id,
            scope,
            (copy.doc_id.0, "doc"),
            &[version],
            now,
        )?;
        let change = Change {
            object_id: copy.doc_id.0,
            kind: "doc",
            before: Some(json!({
                "context_id": record.context_id, "volume_id": record.volume_id,
                "sort_key": record.sort_key, "lifecycle": "active"
            })),
            after: Some(json!({ "lifecycle": "purged_stub" })),
            neighbors: None,
        };
        let ops = (req.op_id, req.target_op_id);
        record_undo(tx, ops, copy.context_id, OP_KIND, &[change], now)?;
        breakpoint!("n2.draft_copy_undo.before_commit");
        Ok(LibDraftCopyUndoRes {})
    })
}

/// Chỗ của bản sao mà lượt hoàn tác sẽ bỏ, để adapter trả quyền sửa trước. Mã không phải lượt sao, hoặc đã
/// hoàn tác, thì trống. Lỗi đọc theo kho.
pub fn copied_draft(vault: &Vault, copy_op_id: OpId) -> Result<Option<DocTarget>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        Ok(read_record(conn, copy_op_id)?.map(|record| DocTarget {
            context_id: record.context_id,
            doc_id: DocId(copy_op_id.0),
        }))
    })
}

/// Đọc dấu nguồn của tài liệu. Bài gốc không còn thì vẫn có tên lúc sao, chỉ thiếu chỗ mở. Lỗi đọc theo kho.
pub fn lib_doc_origin_get(
    vault: &Vault,
    req: LibDocOriginGetReq,
) -> Result<LibDocOriginGetRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let origin = conn
            .query_row(
                "SELECT origin.doc_title, origin.story_title, origin.copied_utc_ms, origin.origin_doc_id,
                        (SELECT h.context_id FROM doc_heads h JOIN contexts c USING (context_id)
                         JOIN objects d ON d.object_id = h.doc_id
                         JOIN objects scope ON scope.object_id = c.scope_id
                         WHERE h.doc_id = origin.origin_doc_id AND c.context_kind IN ('library', 'main')
                           AND (d.lifecycle, d.presence) = ('active', 'present')
                           AND (scope.lifecycle, scope.presence) = ('active', 'present')
                           -- Chương ở Lưu trữ để nguyên trạng thái của tài liệu.
                           AND NOT EXISTS (SELECT 1 FROM chapter_docs cd
                                           JOIN objects ch ON ch.object_id = cd.chapter_id
                                           WHERE cd.context_id = h.context_id AND cd.doc_id = h.doc_id
                                             AND (ch.lifecycle, ch.presence) <> ('active', 'present'))),
                        (SELECT revision_id FROM doc_revisions
                         WHERE doc_id = origin.origin_doc_id AND revision_id = origin.origin_revision_id)
                 FROM doc_origins origin WHERE origin.doc_id = ?1",
                [req.doc_id.to_bytes()],
                |row| {
                    let doc_id = DocId::from_bytes(row.get(3)?);
                    let context = row.get::<_, Option<[u8; 16]>>(4)?;
                    Ok(DocOrigin {
                        doc_title: row.get(0)?,
                        story_title: row.get(1)?,
                        copied_utc_ms: row.get(2)?,
                        target: context.map(|id| DocTarget {
                            context_id: ContextId::from_bytes(id),
                            doc_id,
                        }),
                        revision_id: row.get::<_, Option<[u8; 16]>>(5)?.map(Uuid::from_bytes),
                    })
                },
            )
            .optional()?;
        Ok(LibDocOriginGetRes { origin })
    })
}

struct Source {
    target: DocTarget,
    /// Doc chính của Chương lấy tên Chương.
    title: String,
    story_title: Option<String>,
}

fn read_source(
    tx: &Transaction<'_>,
    doc_id: DocId,
    translations: &[&dyn DraftChapterHook],
) -> Result<Source, AppError> {
    let (source, is_prose, is_archived) = tx
        .query_row(
            "SELECT h.context_id, coalesce(ch.title, d.title), s.title, d.doc_kind = 'prose',
                    'archived' IN (o.lifecycle, scope.lifecycle, coalesce(cho.lifecycle, ''))
             FROM docs d JOIN objects o ON o.object_id = d.doc_id
             JOIN doc_heads h ON h.doc_id = d.doc_id
             JOIN contexts c ON c.context_id = h.context_id AND c.context_kind IN ('library', 'main')
             JOIN objects scope ON scope.object_id = c.scope_id
             LEFT JOIN stories s ON s.story_id = c.scope_id
             LEFT JOIN chapter_docs cd ON cd.context_id = h.context_id AND cd.doc_id = d.doc_id
                                      AND cd.role_code <> 'translation'
             LEFT JOIN chapters ch ON ch.chapter_id = cd.chapter_id
             LEFT JOIN objects cho ON cho.object_id = cd.chapter_id
             WHERE d.doc_id = ?1 AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
            [doc_id.to_bytes()],
            |row| {
                let source = Source {
                    target: DocTarget {
                        context_id: ContextId::from_bytes(row.get(0)?),
                        doc_id,
                    },
                    title: row.get(1)?,
                    story_title: row.get(2)?,
                };
                Ok((source, row.get::<_, bool>(3)?, row.get::<_, bool>(4)?))
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if !is_prose {
        return Err(invalid_field("doc_id"));
    }
    if is_archived {
        return Err(refused("doc_id", &["archived"]));
    }
    let context = source.target.context_id;
    let mut is_translation = matches!(chapter_of_doc(tx, context, doc_id)?, Some((_, true)));
    for hook in translations {
        is_translation |= hook.is_translation(tx, context, doc_id)?;
    }
    if is_translation {
        return Err(translation_conflict("doc_id".into()));
    }
    Ok(source)
}

struct Destination {
    context: ContextId,
    /// Thư viện không có thứ tự tự xếp.
    shelf: Option<Shelf>,
}

fn read_destination(tx: &Transaction<'_>, to: DraftDestination) -> Result<Destination, AppError> {
    let archived_as = |field: &'static str| {
        move |error: AppError| match error.code.as_str() {
            "notfound.archived" => refused(field, &["archived"]),
            _ => error,
        }
    };
    let Some(story) = to.story_id else {
        if to.volume_id.is_some() {
            return Err(invalid_field("story_id"));
        }
        let context = tx.query_row(
            "SELECT context_id FROM contexts WHERE context_kind = 'library'",
            [],
            |row| row.get(0).map(ContextId::from_bytes),
        )?;
        return Ok(Destination {
            context,
            shelf: None,
        });
    };
    let context = story_context(tx, story, None).map_err(archived_as("story_id"))?;
    if let Some(volume) = to.volume_id {
        require_draft_volume(tx, context, volume).map_err(archived_as("volume_id"))?;
    }
    Ok(Destination {
        context,
        shelf: Some(Shelf {
            context,
            story,
            volume: to.volume_id,
        }),
    })
}

/// Mọi điều đã khác ở bản sao so với lúc vừa tạo.
fn changes_since_copy(
    tx: &Transaction<'_>,
    copy: DocTarget,
    record: &CopyRecord,
    references: &[&dyn DraftReferenceHook],
) -> Result<Vec<&'static str>, AppError> {
    let doc = copy.doc_id;
    let mut reasons = Vec::new();
    if read_object(tx, doc.0)?.is_some_and(|object| object.lifecycle == "archived") {
        reasons.push("archived");
    }
    let place = read_placement(tx, copy.context_id, doc)?.unzip();
    if !has_doc_head(tx, copy.context_id, doc)?
        || chapter_of_doc(tx, copy.context_id, doc)?.is_some()
        || (place.0.flatten(), &place.1) != (record.volume_id, &record.sort_key)
    {
        reasons.push("moved");
    }
    let title: String = tx.query_row(
        "SELECT title FROM docs WHERE doc_id = ?1",
        [doc.to_bytes()],
        |row| row.get(0),
    )?;
    if title != record.title {
        reasons.push("renamed");
    }
    if untouched_version(tx, doc, record.revision_id)?.is_none()
        || read_language(tx, doc)? != record.language_tag
        || has_rescue_buffer(tx, copy)?
    {
        reasons.push("edited");
    }
    let mut links = LeftBehind::default();
    for hook in references {
        hook.count_links(tx, copy, &mut links)?;
    }
    // Khóa ngoại còn cho thấy phần không có điểm nối ở đây, như bản dịch lấy bản sao làm nguồn.
    if !links.is_empty()
        || has_marks(tx, doc)?
        || is_targeted(tx, doc.0)?
        || has_module_reference(tx, doc)?
    {
        reasons.push("referenced");
    }
    Ok(reasons)
}

fn read_language(conn: &Connection, doc: DocId) -> Result<String, AppError> {
    Ok(conn.query_row(
        "SELECT language_tag FROM docs WHERE doc_id = ?1",
        [doc.to_bytes()],
        |row| row.get(0),
    )?)
}

/// Lượt sao chưa hoàn tác.
fn read_record(conn: &Connection, op_id: OpId) -> Result<Option<CopyRecord>, AppError> {
    conn.query_row(
        "SELECT i.after FROM structure_ops s JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
         WHERE s.op_id = ?1 AND s.op_kind = ?2 AND s.undo_of_op_id IS NULL
           AND NOT EXISTS (SELECT 1 FROM structure_ops undo WHERE undo.undo_of_op_id = s.op_id)",
        params![op_id.to_bytes(), OP_KIND],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|after| {
        serde_json::from_str(&after)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
    })
    .transpose()
}

fn replay(
    conn: &Connection,
    op_id: OpId,
    request: &str,
) -> Result<Option<LibDraftCopyRes>, AppError> {
    match read_record(conn, op_id)? {
        Some(record) if record.request == request => Ok(Some(LibDraftCopyRes {
            context_id: record.context_id,
            doc_id: DocId(op_id.0),
            left_behind: record.left_behind,
        })),
        None if read_object(conn, op_id.0)?.is_none() && !is_recorded(conn, op_id)? => Ok(None),
        _ => Err(conflict("op_id already used")),
    }
}

fn is_recorded(conn: &Connection, op_id: OpId) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM structure_ops WHERE op_id = ?1 OR operation_id = ?1)",
        [op_id.to_bytes()],
        |row| row.get(0),
    )?)
}

fn request_fingerprint(req: &LibDraftCopyReq) -> String {
    let mut hash = Sha256::new();
    update_field(&mut hash, b"draft_copy");
    update_field(&mut hash, &req.doc_id.to_bytes());
    update_optional(&mut hash, req.to.story_id.map(|id| id.to_bytes()));
    update_optional(&mut hash, req.to.volume_id.map(|id| id.to_bytes()));
    if let Some(title) = &req.title {
        update_field(&mut hash, title.as_bytes());
    }
    format!("{:x}", hash.finalize())
}
