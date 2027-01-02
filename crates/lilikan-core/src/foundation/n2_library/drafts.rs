//! N2 quản lý Bản thảo theo ngữ cảnh và vị trí, không sao chép nội dung Doc.
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Phân trang trong đúng một cấp chứa Bản thảo.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftListReq {
    pub context_id: ContextId,
    pub volume_id: Option<VolumeId>,
    pub offset: Option<i64>,
    pub limit: Option<i64>,
    /// Trống là «Sửa gần nhất».
    #[ts(optional)]
    pub sort: Option<DraftSort>,
}

/// Cách xếp danh sách Bản thảo. `Manual` là «Thứ tự của tôi», chỉ có ở Truyện và Quyển.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DraftSort {
    #[default]
    Updated,
    Manual,
}

/// Dòng xem trước từ revision đang làm việc.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Draft {
    pub doc_id: DocId,
    pub title: String,
    pub first_line: String,
    pub updated_utc_ms: UtcMs,
}

/// Tổng số tính trước khi phân trang.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftListRes {
    pub drafts: Vec<Draft>,
    pub total: i64,
}

/// Đích Chương trong ngữ cảnh chính của Truyện đang giữ Doc.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftToChapterReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub volume_id: Option<VolumeId>,
    pub after_chapter_id: Option<ChapterId>,
}

/// Chương dùng lại Doc gốc và nhận ID của lượt tạo.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftToChapterRes {
    pub chapter_id: ChapterId,
}

use super::{
    ReviewTarget, ReviewTitles,
    draft_order::{MANUAL_ORDER, Shelf, prepare_order},
    draft_placement::require_draft_volume,
    review_titles,
    storage::{require_active, require_scope_in_use},
    story::default_shelf_page_size,
    update::invalid_field,
    volume_lifecycle::invalidate_volume_undo_placement,
};
use crate::foundation::n4_versions;

/// Liệt kê Doc văn xuôi đang hoạt động. Trả `input.invalid` nếu sai phân trang,
/// sai Quyển hoặc xếp `Manual` ở Thư viện, `notfound.*` nếu ngữ cảnh không còn dùng được.
pub fn lib_draft_list(vault: &Vault, req: LibDraftListReq) -> Result<LibDraftListRes, AppError> {
    let offset = req.offset.unwrap_or_default();
    let limit = match req.limit {
        Some(n) => n,
        None => default_shelf_page_size()?,
    };
    for (name, n) in [("offset", offset), ("limit", limit)] {
        if !(0..(1_i64 << f64::MANTISSA_DIGITS)).contains(&n) {
            return Err(invalid_field(name));
        }
    }
    vault.read(DbFile::Workspace, |db| {
        require_active(db, req.context_id.0, "context")?;
        let scope: uuid::Uuid = db.query_row(
            "SELECT scope_id FROM contexts WHERE context_id=?1",
            [req.context_id.to_bytes()],
            |row| row.get(0).map(uuid::Uuid::from_bytes),
        )?;
        require_scope_in_use(db, scope)?;
        if let Some(volume) = req.volume_id {
            require_draft_volume(db, req.context_id, volume)?;
        }
        let order = match req.sort.unwrap_or_default() {
            DraftSort::Updated => "d.updated_utc_ms DESC,d.doc_id",
            DraftSort::Manual => {
                if db.query_row(
                    "SELECT context_kind='library' FROM contexts WHERE context_id=?1",
                    [req.context_id.to_bytes()],
                    |row| row.get::<_, bool>(0),
                )? {
                    return Err(invalid_field("sort"));
                }
                MANUAL_ORDER
            }
        };
        // Cả hai truy vấn ở cùng ảnh chụp. Trang rỗng vẫn trả đúng tổng.
        const SOURCE: &str = "FROM doc_heads h JOIN docs d USING(doc_id)
 JOIN objects o ON o.object_id=d.doc_id
 LEFT JOIN doc_placements p USING(context_id,doc_id)
 WHERE h.context_id=?1 AND p.volume_id IS ?2 AND d.doc_kind='prose'
 AND o.lifecycle='active' AND o.presence='present'
 AND NOT EXISTS(SELECT 1 FROM chapter_docs c
 WHERE c.context_id=h.context_id AND c.doc_id=h.doc_id)";
        let ctx = req.context_id.to_bytes();
        let vol = req.volume_id.map(|v| v.to_bytes());
        let total = db.query_row(
            &format!("SELECT count(*) {SOURCE}"),
            params![ctx, vol],
            |row| row.get(0),
        )?;
        let mut stmt = db.prepare(&format!(
            "SELECT d.doc_id,d.title,d.updated_utc_ms,h.working_revision_id {SOURCE}
 ORDER BY {order} LIMIT ?3 OFFSET ?4"
        ))?;
        let rows = stmt
            .query_map(params![ctx, vol, limit, offset], |row| {
                Ok((
                    DocId::from_bytes(row.get(0)?),
                    row.get(1)?,
                    row.get(2)?,
                    uuid::Uuid::from_bytes(row.get(3)?),
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let revisions: Vec<_> = rows.iter().map(|row| row.3).collect();
        let mut lines = n4_versions::first_lines(db, &revisions)?;
        let drafts = rows
            .into_iter()
            .map(|(doc_id, title, updated_utc_ms, revision_id)| {
                Ok(Draft {
                    doc_id,
                    title,
                    updated_utc_ms,
                    first_line: lines
                        .remove(&revision_id)
                        .ok_or_else(|| AppError::new("notfound.object"))?,
                })
            })
            .collect::<Result<_, AppError>>()?;
        Ok(LibDraftListRes { drafts, total })
    })
}

/// Dòng đầu của Chương (bản thảo chính) và bản thảo, đọc bản đang làm như danh sách Bản thảo.
pub(super) fn prose_first_lines(
    db: &Connection,
    targets: &[ReviewTarget],
) -> Result<ReviewTitles, AppError> {
    target_first_lines(
        db,
        targets,
        "SELECT ctx,id,hex(h.working_revision_id) FROM targets
         LEFT JOIN chapter_docs cd ON cd.context_id=ctx AND cd.chapter_id=id AND cd.role_code='main'
         JOIN doc_heads h ON h.context_id=ctx AND h.doc_id=coalesce(cd.doc_id,id)",
    )
}
/// Dòng đầu theo lô của các đích. `query` như ở [`review_titles`], cột thứ ba là hex của mốc cần đọc.
/// Mốc không có chữ hoặc blob hỏng thì vắng trong kết quả.
pub(crate) fn target_first_lines(
    db: &Connection,
    targets: &[ReviewTarget],
    query: &str,
) -> Result<ReviewTitles, AppError> {
    let revisions = review_titles(db, targets, query)?
        .into_iter()
        .filter_map(|(target, id)| Some((target, uuid::Uuid::try_parse(&id).ok()?)))
        .collect::<Vec<_>>();
    let ids: Vec<_> = revisions.iter().map(|(_, id)| *id).collect();
    let lines = n4_versions::readable_first_lines(db, &ids)?;
    Ok(revisions
        .into_iter()
        .filter_map(|(target, id)| Some((target, lines.get(&id)?.clone())))
        .filter(|(_, line)| !line.trim().is_empty())
        .collect())
}

use super::{
    chapter::{
        LibChapterCreateReq, insert_chapter, key_after, key_at_volume_end, link_main_doc,
        read_chapters,
    },
    storage::creation_recorded,
    structure::{Change, record_changes},
    translation_places::{
        DraftBecameChapter, DraftChapterHook, chapter_of_doc, translation_conflict,
    },
};
use serde_json::json;

/// Chuyển vị trí trong Truyện, giữ nguyên ID và revision. Sai đích trả
/// `input.invalid`, trùng lượt khác hoặc Doc đã thuộc Chương trả `conflict.state`.
pub fn lib_draft_to_chapter(
    vault: &Vault,
    req: LibDraftToChapterReq,
    now: UtcMs,
) -> Result<LibDraftToChapterRes, AppError> {
    lib_draft_to_chapter_with_hooks(vault, req, now, &[])
}

/// [`lib_draft_to_chapter`] kèm các mô-đun giữ bản dịch: bản dịch của Bản thảo vào Chương cùng giao dịch.
/// Bản thảo đang là bản dịch trả `conflict.state` với lý do `translation` ở `doc_id`.
pub fn lib_draft_to_chapter_with_hooks(
    vault: &Vault,
    req: LibDraftToChapterReq,
    now: UtcMs,
    hooks: &[&dyn DraftChapterHook],
) -> Result<LibDraftToChapterRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let context = req.context_id;
        let ctx = context.to_bytes();
        let doc = req.doc_id.to_bytes();
        let chapter_id = ChapterId(req.op_id.0);
        let story = tx
            .query_row(
                "SELECT c.scope_id FROM contexts c JOIN scopes s USING(scope_id)
             WHERE context_id=? AND context_kind='main' AND s.scope_kind='story'",
                [ctx],
                |row| row.get(0).map(StoryId::from_bytes),
            )
            .optional()?
            .ok_or_else(|| invalid_field("context_id"))?;
        require_active(tx, story.0, "story")?;
        require_active(tx, context.0, "context")?;

        let recorded = creation_recorded(tx, req.op_id, "chapter", story)?;
        if let Some(matches) = replay(tx, req)? {
            if recorded && matches {
                return Ok(LibDraftToChapterRes { chapter_id });
            }
            return Err(AppError::new("conflict.state"));
        }
        let place = chapter_of_doc(tx, context, req.doc_id)?;
        if recorded || matches!(place, Some((_, false))) {
            return Err(AppError::new("conflict.state"));
        }
        let mut is_translation = place.is_some();
        for hook in hooks {
            is_translation |= hook.is_translation(tx, context, req.doc_id)?;
        }
        if is_translation {
            return Err(translation_conflict("doc_id".into()));
        }
        if let Some(volume) = req.volume_id {
            require_draft_volume(tx, context, volume)?;
        }
        require_active(tx, req.doc_id.0, "doc")?;
        // Bản chưa xếp được cấp khóa trước, để lượt này ghi được chỗ cũ mà trả về. Chỉ bản ngoài Quyển mới có thể chưa xếp.
        prepare_order(
            tx,
            Shelf {
                context,
                story,
                volume: None,
            },
        )?;
        let (title, volume, key, main_version) = tx
            .query_row(
                "SELECT d.title,p.volume_id,p.sort_key,h.main_version_id FROM doc_heads h JOIN docs d USING(doc_id)
             LEFT JOIN doc_placements p USING(context_id,doc_id)
             WHERE h.context_id=? AND h.doc_id=? AND d.doc_kind='prose'",
                params![ctx, doc],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<[u8; 16]>>(1)?.map(VolumeId::from_bytes),
                        row.get::<_, Option<String>>(2)?,
                        row.get(3).map(uuid::Uuid::from_bytes)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| invalid_field("doc_id"))?;
        let sort_key = placement_key(tx, req, story)?;
        let create = LibChapterCreateReq {
            op_id: req.op_id,
            story_id: story,
            volume_id: req.volume_id,
            context_id: Some(context),
        };
        insert_chapter(tx, create, context, &title, &sort_key, now)?;
        // Hai loại vị trí loại trừ nhau ngay khi INSERT, không chỉ lúc commit.
        leave_draft_place(tx, context, req.doc_id, true)?;
        link_main_doc(tx, context, chapter_id, req.doc_id)?;
        let joined = DraftBecameChapter {
            op_id: req.op_id,
            context_id: context,
            chapter_id,
            doc_id: req.doc_id,
            now,
        };
        let mut translations = Vec::new();
        for hook in hooks {
            translations.extend(hook.apply(tx, &joined)?);
        }
        // Loại Chương do app chọn lúc tạo, để lượt hoàn tác biết tác giả có đổi sau đó không.
        let kind_id: String = tx.query_row(
            "SELECT kind_id FROM chapters WHERE chapter_id=?",
            [chapter_id.to_bytes()],
            |row| row.get(0),
        )?;
        let mut changes = vec![Change {
            object_id: req.doc_id.0,
            kind: "doc",
            before: Some(json!({
                "context_id": context, "volume_id": volume, "sort_key": key, "title": title,
                "main_version_id": main_version
            })),
            after: Some(json!({
                "context_id": context, "chapter_id": chapter_id, "volume_id": req.volume_id,
                "sort_key": sort_key, "role_code": "main", "after_chapter_id": req.after_chapter_id,
                "kind_id": kind_id
            })),
            neighbors: None,
        }];
        // Mỗi bản dịch một mục, để khóa cũ của nó cũng được đổi theo khi chỗ chứa cấp lại khóa.
        changes.extend(translations.into_iter().map(|joined| Change {
            object_id: joined.doc_id.0,
            kind: "doc",
            before: Some(json!({
                "context_id": context, "volume_id": joined.volume_id, "sort_key": joined.sort_key
            })),
            after: Some(json!({
                "context_id": context, "chapter_id": chapter_id, "role_code": "translation"
            })),
            neighbors: None,
        }));
        record_changes(tx, req.op_id, context, "chapter_from_doc", &changes, now)?;
        Ok(LibDraftToChapterRes { chapter_id })
    })
}

/// Bỏ chỗ đứng trực tiếp của Bản thảo ngay trước khi Doc thành nội dung Chương, trong giao dịch của bên gọi.
/// Doc chính (`is_main`) để lại tên trống vì tên từ đó nằm ở Chương. Doc vắng trả `notfound.object`.
pub(in crate::foundation) fn leave_draft_place(
    tx: &Transaction<'_>,
    context: ContextId,
    doc: DocId,
    is_main: bool,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM doc_placements WHERE context_id=? AND doc_id=?",
        params![context.to_bytes(), doc.to_bytes()],
    )?;
    invalidate_volume_undo_placement(tx, context, doc.0)?;
    if is_main {
        crate::foundation::n3_editor::clear_chapter_doc_title(tx, doc)?;
    }
    Ok(())
}

// Một Chương tạo trắng cũng dùng op_id làm ID. Phải đối chiếu cả loại lượt và đích. Lượt đã hoàn tác không còn Chương để trả.
fn replay(db: &Connection, req: LibDraftToChapterReq) -> Result<Option<bool>, AppError> {
    Ok(db
        .query_row(
            "SELECT s.op_kind='chapter_from_doc' AND s.context_id=?2 AND i.object_id=?3
 AND json_extract(i.after,'$.volume_id') IS ?4 AND json_extract(i.after,'$.after_chapter_id') IS ?5
 AND NOT EXISTS (SELECT 1 FROM structure_ops undo WHERE undo.undo_of_op_id=s.op_id)
 FROM structure_ops s LEFT JOIN structure_op_items i ON i.op_id=s.op_id AND i.item_no=0
 WHERE s.operation_id=?1 OR s.op_id=?1",
            params![
                req.op_id.to_bytes(),
                req.context_id.to_bytes(),
                req.doc_id.to_bytes(),
                req.volume_id.map(|id| id.0.to_string()),
                req.after_chapter_id.map(|id| id.0.to_string())
            ],
            |row| row.get(0),
        )
        .optional()?)
}

fn placement_key(
    db: &Connection,
    req: LibDraftToChapterReq,
    story_id: StoryId,
) -> Result<String, AppError> {
    let chapters = read_chapters(db, req.context_id)?;
    if let (Some(volume_id), None) = (req.volume_id, req.after_chapter_id) {
        return key_at_volume_end(db, (story_id, req.context_id), volume_id, &chapters);
    }
    let mut same = chapters.iter().filter(|ch| ch.volume_id == req.volume_id);
    let previous = match req.after_chapter_id {
        Some(id) => Some(
            same.find(|ch| ch.chapter_id == id)
                .ok_or_else(|| invalid_field("after_chapter_id"))?,
        ),
        None => same.next_back().or_else(|| chapters.last()),
    };
    let previous = previous.map(|ch| ch.sort_key.as_str());
    key_after(db, req.context_id, previous)
}
