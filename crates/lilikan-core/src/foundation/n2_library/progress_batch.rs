//! Đặt một nhãn cho nhiều Chương trong một lượt và hoàn tác cả lượt (P-G61).
//!
//! Bất biến: cả lượt là một giao dịch. Một Chương không đổi được thì không Chương nào đổi.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    chapter::read_chapters,
    mark_language_sql,
    progress::{ConfirmProgress, confirm_in_batch, invalid, undo_progress},
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, DocId, OpId},
        language::primary_sql,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::default_doc_language,
        n4_versions::revision_write_order,
    },
};

// Bản sao [thu_vien].nhan_chuong_moi_luot trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const CHAPTERS_PER_BATCH: usize = 300;

/// Xem trước lượt đặt nhãn. `stage_code` là một trong `planned`, `writing`, `draft_done`, `edited`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmManyPreviewReq {
    pub context_id: ContextId,
    pub chapter_ids: Vec<ChapterId>,
    pub stage_code: String,
}

/// Chương không nhận được nhãn. `reason` là `empty` (chưa viết chữ nào), `archived` (Chương hoặc Quyển
/// của nó ở Lưu trữ) hoặc `missing` (không có trong Truyện, khi đó không có tên).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProgressBlockedChapter {
    pub chapter_id: ChapterId,
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub reason: String,
}

/// Các Chương không đổi được theo thứ tự gửi, trống là cả lượt ghi được.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmManyPreviewRes {
    pub blocked: Vec<ProgressBlockedChapter>,
}

/// Đặt một nhãn cho nhiều Chương; `op_id` là mã lượt.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmManyReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub chapter_ids: Vec<ChapterId>,
    pub stage_code: String,
}

/// Mã lượt, bằng `op_id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmManyRes {
    pub batch_id: Uuid,
}

/// Hoàn tác cả lượt mang mã `target_op_id`. Không có `op_id` như `lib_progress_undo`: mã lượt đã chỉ
/// đúng một lượt, và hoàn tác lần hai không ghi thêm.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmManyUndoReq {
    pub target_op_id: OpId,
}

/// Mọi Chương của lượt đã về nhãn trước đó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibProgressConfirmManyUndoRes {}

/// Chỉ đọc: Chương nào trong danh sách không nhận được nhãn và vì sao. Danh sách trống, trùng, quá trần
/// hoặc nhãn ngoài bốn mức viết trả `input.invalid`; ngữ cảnh lạ trả `notfound.object`.
pub fn lib_progress_confirm_many_preview(
    vault: &Vault,
    req: LibProgressConfirmManyPreviewReq,
) -> Result<LibProgressConfirmManyPreviewRes, AppError> {
    check_request(&req.chapter_ids, &req.stage_code)?;
    vault.read(DbFile::Workspace, |conn| {
        let plan = plan(conn, req.context_id, &req.chapter_ids, &req.stage_code)?;
        Ok(LibProgressConfirmManyPreviewRes {
            blocked: plan.blocked,
        })
    })
}

/// Đặt nhãn cho mọi Chương trong một giao dịch, gắn vào bản lưu mới nhất của bản đang viết. Còn Chương
/// không đổi được thì không ghi gì và trả `conflict.state`, `fields` nêu từng Chương kèm lý do như lệnh
/// xem trước. Gửi lại cùng `op_id`, cùng danh sách trả kết quả cũ kể cả khi lượt đã hoàn tác; danh sách
/// khác trả `conflict.state` (MHT-06). Lỗi khác như lệnh xem trước.
pub fn lib_progress_confirm_many(
    vault: &Vault,
    req: LibProgressConfirmManyReq,
    now: UtcMs,
) -> Result<LibProgressConfirmManyRes, AppError> {
    check_request(&req.chapter_ids, &req.stage_code)?;
    let batch_id = req.op_id.0;
    vault.write(DbFile::Workspace, |tx| {
        if let Some(same) = matches_recorded(tx, &req)? {
            return if same {
                Ok(LibProgressConfirmManyRes { batch_id })
            } else {
                Err(AppError::new("conflict.state").with_detail("Operation ID already used"))
            };
        }
        let plan = plan(tx, req.context_id, &req.chapter_ids, &req.stage_code)?;
        refuse(
            plan.blocked
                .into_iter()
                .map(|chapter| (chapter.chapter_id, chapter.reason)),
            "Some chapters cannot take this stage",
        )?;
        for (index, item) in plan.items.iter().enumerate() {
            let (doc_id, revision_id) = item.latest.unzip();
            let request = ConfirmProgress {
                // Hàng đầu mang mã lượt: bản sao khi nhập gói đổi mã lượt theo ID mới của hàng này.
                progress_id: (index == 0).then_some(batch_id),
                context_id: req.context_id,
                chapter_id: item.chapter_id,
                language_tag: &item.language_tag,
                stage_code: &req.stage_code,
                doc_id,
                revision_id,
                now,
            };
            confirm_in_batch(tx, &request, Some(batch_id))?;
        }
        Ok(LibProgressConfirmManyRes { batch_id })
    })
}

/// Trả mọi Chương của lượt về nhãn trước đó trong một giao dịch. Chương có nhãn còn hiệu lực đặt sau lượt
/// này, dù là mức khác, thì cả lượt giữ nguyên và trả `conflict.state`, `fields` nêu Chương. Chương đã hoàn
/// tác riêng thì bỏ qua; đã hoàn tác cả lượt thì không ghi gì. Mã lạ trả `notfound.object`.
pub fn lib_progress_confirm_many_undo(
    vault: &Vault,
    req: LibProgressConfirmManyUndoReq,
    now: UtcMs,
) -> Result<LibProgressConfirmManyUndoRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let marks = batch_marks(tx, req.target_op_id.0)?;
        if marks.is_empty() {
            return Err(AppError::new("notfound.object"));
        }
        refuse(
            marks
                .iter()
                .filter(|mark| mark.is_superseded)
                .map(|mark| (mark.chapter_id, "newer_stage".to_owned())),
            "Some chapters have a newer stage",
        )?;
        for mark in marks.iter().filter(|mark| mark.in_effect) {
            undo_progress(tx, mark.progress_id, now)?;
        }
        Ok(LibProgressConfirmManyUndoRes {})
    })
}

fn check_request(chapter_ids: &[ChapterId], stage_code: &str) -> Result<(), AppError> {
    // Hai nhãn đăng có bản và nơi đăng riêng cho từng Chương nên không đặt theo lượt.
    if !matches!(stage_code, "planned" | "writing" | "draft_done" | "edited") {
        return Err(invalid("stage_code", "Expected a writing stage"));
    }
    let unique: HashSet<_> = chapter_ids.iter().collect();
    if unique.is_empty() || unique.len() != chapter_ids.len() || unique.len() > CHAPTERS_PER_BATCH {
        return Err(invalid(
            "chapter_ids",
            "Expected distinct chapters within the batch limit",
        ));
    }
    Ok(())
}

fn refuse(
    blocked: impl Iterator<Item = (ChapterId, String)>,
    detail: &str,
) -> Result<(), AppError> {
    let fields: Vec<_> = blocked
        .map(|(chapter_id, reason_key)| FieldError {
            field: chapter_id.0.to_string(),
            reason_key,
        })
        .collect();
    if fields.is_empty() {
        return Ok(());
    }
    let mut error = AppError::new("conflict.state").with_detail(detail);
    error.fields = Some(fields);
    Err(error)
}

/// `None` khi mã lượt chưa dùng. Mã đã dùng cho một nhãn lẻ là nội dung khác.
fn matches_recorded(
    conn: &Connection,
    req: &LibProgressConfirmManyReq,
) -> Result<Option<bool>, AppError> {
    let id = req.op_id.0;
    let rows = conn
        .prepare(
            "SELECT chapter_id, batch_id IS ?1 AND context_id = ?2 AND stage_code = ?3
             FROM work_progress WHERE batch_id = ?1 OR progress_id = ?1",
        )?
        .query_map(
            params![id.as_bytes(), req.context_id.to_bytes(), req.stage_code],
            |row| Ok((ChapterId::from_bytes(row.get(0)?), row.get::<_, bool>(1)?)),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    if rows.is_empty() {
        return Ok(None);
    }
    let asked: HashSet<_> = req.chapter_ids.iter().collect();
    Ok(Some(
        rows.len() == asked.len()
            && rows
                .iter()
                .all(|(chapter_id, same)| *same && asked.contains(chapter_id)),
    ))
}

struct Plan {
    items: Vec<PlannedStage>,
    blocked: Vec<ProgressBlockedChapter>,
}

struct PlannedStage {
    chapter_id: ChapterId,
    language_tag: String,
    /// Bản lưu mà nhãn gắn vào, trống khi Chương chưa viết chữ nào.
    latest: Option<(DocId, Uuid)>,
}

/// Chia danh sách thành Chương nhận được nhãn và Chương vướng. Số câu SQL không theo số Chương nhận được.
fn plan(
    conn: &Connection,
    context_id: ContextId,
    chapter_ids: &[ChapterId],
    stage_code: &str,
) -> Result<Plan, AppError> {
    let known: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM contexts WHERE context_id = ?1)",
        [context_id.to_bytes()],
        |row| row.get(0),
    )?;
    if !known {
        return Err(AppError::new("notfound.object"));
    }
    let story_language = default_doc_language(conn, context_id, None)?;
    let mut docs = working_docs(conn, context_id)?;
    let mut chapters: HashMap<_, _> = read_chapters(conn, context_id)?
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter))
        .collect();
    let needs_text = matches!(stage_code, "draft_done" | "edited");
    let mut plan = Plan {
        items: vec![],
        blocked: vec![],
    };
    for &chapter_id in chapter_ids {
        let Some(chapter) = chapters.remove(&chapter_id) else {
            let title = archived_title(conn, context_id, chapter_id)?;
            plan.blocked.push(ProgressBlockedChapter {
                chapter_id,
                reason: if title.is_some() {
                    "archived"
                } else {
                    "missing"
                }
                .to_owned(),
                title,
            });
            continue;
        };
        let doc = chapter.doc_id.and_then(|id| Some((id, docs.remove(&id)?)));
        let latest = doc
            .as_ref()
            .and_then(|(id, doc)| Some((*id, doc.latest_revision_id?)));
        if needs_text && latest.is_none() {
            plan.blocked.push(ProgressBlockedChapter {
                chapter_id,
                title: Some(chapter.title),
                reason: "empty".to_owned(),
            });
            continue;
        }
        plan.items.push(PlannedStage {
            chapter_id,
            language_tag: doc.map_or_else(|| story_language.clone(), |(_, doc)| doc.language_tag),
            latest,
        });
    }
    Ok(plan)
}

/// Tên của Chương có chỗ trong ngữ cảnh nhưng đã rời mạch.
fn archived_title(
    conn: &Connection,
    context_id: ContextId,
    chapter_id: ChapterId,
) -> Result<Option<String>, AppError> {
    Ok(conn
        .query_row(
            "SELECT c.title FROM chapter_placements p JOIN chapters c USING (chapter_id)
             WHERE p.context_id = ?1 AND p.chapter_id = ?2",
            params![context_id.to_bytes(), chapter_id.to_bytes()],
            |row| row.get(0),
        )
        .optional()?)
}

struct WorkingDoc {
    language_tag: String,
    latest_revision_id: Option<Uuid>,
}

/// Bản lưu mới nhất của bản **đang viết** ở mọi Doc trong ngữ cảnh. Cùng luật với `latest_main_writes`
/// nhưng theo đầu đang viết, không theo bản chính: đầu không ghi nội dung thì lấy lần ghi cùng chữ trong
/// phiên bản đó. Phiên bản vừa tạo từ bản có chữ tính là đã viết.
fn working_docs(
    conn: &Connection,
    context_id: ContextId,
) -> Result<HashMap<DocId, WorkingDoc>, AppError> {
    let mut statement = conn.prepare(&format!(
        "SELECT h.doc_id, d.language_tag,
                CASE WHEN tip.is_content_write = 1 THEN tip.revision_id ELSE coalesce(
                    (SELECT w.revision_id FROM doc_revisions w
                     WHERE w.doc_id = tip.doc_id AND w.version_id = tip.version_id
                       AND w.content_key = tip.content_key AND w.is_content_write = 1
                       AND w.{order} < tip.{order} ORDER BY w.{order} DESC LIMIT 1),
                    CASE WHEN tip.save_kind = 'restore' OR EXISTS (
                        SELECT 1 FROM doc_revisions w WHERE w.doc_id = tip.doc_id AND w.is_content_write = 1
                          AND (w.version_id = tip.version_id OR w.content_key = tip.content_key))
                    THEN tip.revision_id END) END
         FROM doc_heads h JOIN docs d USING (doc_id)
         JOIN doc_revisions tip ON tip.revision_id = h.working_revision_id
         WHERE h.context_id = ?1",
        order = revision_write_order(conn)?
    ))?;
    Ok(statement
        .query_map([context_id.to_bytes()], |row| {
            Ok((
                DocId::from_bytes(row.get(0)?),
                WorkingDoc {
                    language_tag: row.get(1)?,
                    latest_revision_id: row.get::<_, Option<[u8; 16]>>(2)?.map(Uuid::from_bytes),
                },
            ))
        })?
        .collect::<Result<_, _>>()?)
}

struct BatchMark {
    progress_id: Uuid,
    chapter_id: ChapterId,
    in_effect: bool,
    /// Có nhãn đặt sau đứng trên hàng này, nên không trả lại nhãn cũ được.
    is_superseded: bool,
}

/// Hàng của lượt kèm trạng thái. Nhãn đặt sau xét theo giờ trước, trùng giờ mới xét `rowid`, vì sau phục hồi
/// `rowid` không còn là thứ tự ghi. Nhãn đã hoàn tác hay thu hồi không còn hiệu lực nên không cản, kể cả khi
/// chính nó đã thay hàng này (P-C50). Hàng hết hiệu lực vì bị thay thì hàng thay nó mang đúng giờ thu hồi;
/// không có hàng đó là đã hoàn tác riêng.
fn batch_marks(conn: &Connection, batch_id: Uuid) -> Result<Vec<BatchMark>, AppError> {
    let language = primary_sql(&mark_language_sql("mark"));
    let other = primary_sql(&mark_language_sql("later"));
    Ok(conn
        .prepare(&format!(
            "SELECT mark.progress_id, mark.chapter_id, mark.revoked_utc_ms IS NULL,
                    EXISTS (
                        SELECT 1 FROM work_progress later
                        WHERE later.context_id = mark.context_id AND later.chapter_id = mark.chapter_id
                          AND later.stage_code IN ('planned', 'writing', 'draft_done', 'edited')
                          AND later.revoked_utc_ms IS NULL
                          AND (later.confirmed_utc_ms, later.rowid) > (mark.confirmed_utc_ms, mark.rowid)
                          AND {other} = {language})
                    AND (mark.revoked_utc_ms IS NULL OR EXISTS (
                        SELECT 1 FROM work_progress later
                        WHERE later.context_id = mark.context_id AND later.chapter_id = mark.chapter_id
                          AND later.progress_id <> mark.progress_id
                          AND later.stage_code = mark.stage_code
                          AND later.confirmed_utc_ms = mark.revoked_utc_ms
                          AND {other} = {language}))
             FROM work_progress mark WHERE mark.batch_id = ?1 ORDER BY mark.rowid"
        ))?
        .query_map([batch_id.as_bytes()], |row| {
            Ok(BatchMark {
                progress_id: Uuid::from_bytes(row.get(0)?),
                chapter_id: ChapterId::from_bytes(row.get(1)?),
                in_effect: row.get(2)?,
                is_superseded: row.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}
