//! Hoàn tác «Tạo Chương từ bản thảo» (P-G44): Chương mất, tài liệu cùng mọi chữ đã viết về đúng chỗ cũ.

use std::collections::{HashMap, HashSet, hash_map::Entry};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    chapter_moves::{conflict, undo_recorded},
    draft_order::{Shelf, place, prepare_order},
    draft_references::{DraftReferenceHook, is_targeted, purge_objects, record_undo, refused},
    narrative::{NarrativeChangeHook, Sequence},
    storage::{require_volume, story_context},
    structure::{Change, publish_draft_move},
    volume_lifecycle::invalidate_volume_undo_placement,
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            object_registry::{has_chapter_notes, read_object},
            storage::{DbFile, Vault},
        },
        n3_editor::return_draft_title,
    },
};

const OP_KIND: &str = "chapter_from_doc";

/// Hoàn tác lượt `lib_draft_to_chapter` mang mã `target_op_id`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftToChapterUndoReq {
    pub op_id: OpId,
    pub target_op_id: OpId,
}

/// Bản thảo đã về chỗ cũ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftToChapterUndoRes {
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub volume_id: Option<VolumeId>,
}

/// Chỗ cũ của tài liệu ở danh sách Bản thảo. Bản dịch giữ tên riêng nên không ghi tên.
#[derive(Deserialize)]
struct DraftPlace {
    volume_id: Option<VolumeId>,
    sort_key: Option<String>,
    title: Option<String>,
    main_version_id: Option<Uuid>,
}

/// Chương lúc vừa tạo.
#[derive(Deserialize)]
struct ChapterPlace {
    volume_id: Option<VolumeId>,
    sort_key: String,
    #[serde(default)]
    kind_id: Option<String>,
}

struct Origin {
    context: ContextId,
    story: StoryId,
    chapter: ChapterId,
    doc: DocId,
    place: ChapterPlace,
}

impl Origin {
    fn shelf(&self, volume: Option<VolumeId>) -> Shelf {
        Shelf {
            context: self.context,
            story: self.story,
            volume,
        }
    }
}

/// Bỏ Chương của lượt `target_op_id`, đưa tài liệu và các bản dịch đi cùng về đúng Quyển, khóa thứ tự và tên
/// cũ. Khóa cũ đã có bản khác giữ thì đứng ngay trước bản đó. Chữ viết sau khi tạo Chương đi theo tài liệu.
///
/// Không về được thì trả `conflict.state`, không đổi gì, `fields` nêu mọi lý do ở `chapter_id`: `archived`,
/// `moved`, `renamed`, `kind_set`, `split`, `stage_set`, `has_notes`, `other_main` tác giả đã chọn bản chính
/// khác, `extra_docs` có tài liệu thêm sau, `published`, `referenced` còn mục gắn theo Chương, `volume_gone`
/// Quyển cũ không còn. Gửi lại cùng `op_id` không ghi thêm. Lượt không phải lượt tạo Chương từ bản thảo,
/// hoặc đã hoàn tác, trả `conflict.state`.
pub fn lib_draft_to_chapter_undo(
    vault: &Vault,
    req: LibDraftToChapterUndoReq,
    now: UtcMs,
    narrative: &[&dyn NarrativeChangeHook],
    references: &[&dyn DraftReferenceHook],
) -> Result<LibDraftToChapterUndoRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let origin = read_origin(tx, req.target_op_id)?;
        let drafts = read_drafts(tx, req.target_op_id)?;
        let volume_id = drafts.first().and_then(|(_, place)| place.volume_id);
        let result = LibDraftToChapterUndoRes {
            context_id: origin.context,
            doc_id: origin.doc,
            volume_id,
        };
        if undo_recorded(tx, req.op_id, req.target_op_id)? {
            return Ok(result);
        }
        if is_undone(tx, req.target_op_id)? {
            return Err(conflict("The chapter creation has already been undone"));
        }
        story_context(tx, origin.story, Some(origin.context))?;
        let reasons = blockers(tx, &origin, &drafts, req.target_op_id, references)?;
        if !reasons.is_empty() {
            return Err(refused("chapter_id", &reasons));
        }

        let sequence =
            Sequence::capture(tx, origin.story, origin.context, req.op_id, now, narrative)?;
        let returning = plan_return(tx, req.target_op_id, &origin)?;
        remove_chapter(tx, req.op_id, &origin, references, now)?;
        let mut changes = vec![Change {
            object_id: origin.chapter.0,
            kind: "chapter",
            before: Some(json!({
                "context_id": origin.context, "volume_id": origin.place.volume_id,
                "sort_key": origin.place.sort_key, "lifecycle": "active"
            })),
            after: Some(json!({ "lifecycle": "purged_stub" })),
            neighbors: None,
        }];
        changes.extend(return_drafts(tx, req.op_id, &origin, returning, now)?);
        let ops = (req.op_id, req.target_op_id);
        record_undo(tx, ops, origin.context, OP_KIND, &changes, now)?;
        sequence.finish(tx, false)?;
        breakpoint!("n2.draft_to_chapter_undo.before_commit");
        Ok(result)
    })
}

fn read_origin(conn: &Connection, op_id: OpId) -> Result<Origin, AppError> {
    let row = conn
        .query_row(
            "SELECT s.context_id, c.scope_id, i.object_id, i.after
             FROM structure_ops s JOIN contexts c USING (context_id)
             JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
             WHERE s.op_id = ?1 AND s.op_kind = ?2 AND s.undo_of_op_id IS NULL",
            params![op_id.to_bytes(), OP_KIND],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    StoryId::from_bytes(row.get(1)?),
                    DocId::from_bytes(row.get(2)?),
                    row.get::<_, String>(3)?,
                ))
            },
        )
        .optional()?;
    let (context, story, doc, after) =
        row.ok_or_else(|| conflict("Expected a chapter created from a draft"))?;
    Ok(Origin {
        context,
        story,
        // Lượt tạo dùng mã lượt làm ID Chương.
        chapter: ChapterId(op_id.0),
        doc,
        place: parse(&after)?,
    })
}

/// Tài liệu chính rồi các bản dịch của lượt tạo, kèm chỗ cũ. Khóa có thể đã được cấp lại từ lúc đó.
fn read_drafts(conn: &Connection, op_id: OpId) -> Result<Vec<(DocId, DraftPlace)>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT object_id, before FROM structure_op_items WHERE op_id = ?1 ORDER BY item_no",
    )?;
    stmt.query_map([op_id.to_bytes()], |row| {
        Ok((DocId::from_bytes(row.get(0)?), row.get::<_, String>(1)?))
    })?
    .map(|row| {
        let (doc, before) = row?;
        Ok((doc, parse(&before)?))
    })
    .collect()
}

fn parse<T: for<'a> Deserialize<'a>>(snapshot: &str) -> Result<T, AppError> {
    serde_json::from_str(snapshot)
        .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
}

fn is_undone(conn: &Connection, op_id: OpId) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM structure_ops WHERE undo_of_op_id = ?1)",
        [op_id.to_bytes()],
        |row| row.get(0),
    )?)
}

/// Mọi điều giữ Chương lại. Chương không còn dùng thì chỉ nêu điều đó.
fn blockers(
    tx: &Transaction<'_>,
    origin: &Origin,
    drafts: &[(DocId, DraftPlace)],
    created_by: OpId,
    hooks: &[&dyn DraftReferenceHook],
) -> Result<Vec<&'static str>, AppError> {
    let chapter = origin.chapter;
    if read_object(tx, chapter.0)?.is_none_or(|object| object.lifecycle != "active") {
        return Ok(vec!["archived"]);
    }
    let main = drafts.first().map(|(_, place)| place);
    let kind = origin.place.kind_id.as_deref().unwrap_or("main");
    let (moved, renamed, kind_set, stage_set, other_main, split, in_branch) = tx.query_row(
        "SELECT (p.volume_id, p.sort_key) IS NOT (?3, ?4), c.title IS NOT ?5, c.kind_id <> ?6,
                EXISTS (SELECT 1 FROM work_progress w WHERE w.chapter_id = ?2
                        AND w.revoked_utc_ms IS NULL AND w.stage_code <> 'planned'),
                -- Bản chính tự theo chữ mới viết thì không phải là tác giả chọn.
                EXISTS (SELECT 1 FROM doc_heads h WHERE h.context_id = ?1 AND h.doc_id = ?7
                        AND h.main_auto = 0 AND h.main_version_id IS NOT ?8),
                -- P-A99. Chữ của nửa sau đã ở một Chương khác.
                EXISTS (SELECT 1 FROM structure_ops s JOIN structure_op_items i USING (op_id)
                        WHERE s.op_kind = 'chapter_split' AND i.object_id = ?2 AND s.undo_of_op_id IS NULL
                          AND NOT EXISTS (SELECT 1 FROM structure_ops u WHERE u.undo_of_op_id = s.op_id)),
                EXISTS (SELECT 1 FROM branch_meta WHERE fork_after_chapter_id = ?2)
                    OR EXISTS (SELECT 1 FROM route_nodes WHERE chapter_id = ?2)
                    OR EXISTS (SELECT 1 FROM chapter_placements WHERE chapter_id = ?2 AND context_id <> ?1)
         FROM chapters c JOIN chapter_placements p USING (chapter_id)
         WHERE p.context_id = ?1 AND c.chapter_id = ?2",
        params![
            origin.context.to_bytes(),
            chapter.to_bytes(),
            origin.place.volume_id.map(|id| id.to_bytes()),
            origin.place.sort_key,
            main.and_then(|place| place.title.as_deref()),
            kind,
            origin.doc.to_bytes(),
            main.and_then(|place| place.main_version_id).as_ref().map(Uuid::as_bytes),
        ],
        |row| {
            Ok((
                row.get::<_, bool>(0)?,
                row.get::<_, bool>(1)?,
                row.get::<_, bool>(2)?,
                row.get::<_, bool>(3)?,
                row.get::<_, bool>(4)?,
                row.get::<_, bool>(5)?,
                row.get::<_, bool>(6)?,
            ))
        },
    )?;
    let mut reasons: Vec<&'static str> = [
        (moved, "moved"),
        (renamed, "renamed"),
        (kind_set, "kind_set"),
        (split, "split"),
        (stage_set, "stage_set"),
        (has_chapter_notes(tx, chapter.0)?, "has_notes"),
        (other_main, "other_main"),
        (has_extra_docs(tx, origin, created_by)?, "extra_docs"),
    ]
    .into_iter()
    .filter_map(|(blocked, reason)| blocked.then_some(reason))
    .collect();
    let mut referenced = in_branch || is_targeted(tx, chapter.0)?;
    for hook in hooks {
        match hook.chapter_blocker(tx, chapter)? {
            Some("referenced") => referenced = true,
            Some(reason) => reasons.push(reason),
            None => {}
        }
    }
    if referenced {
        reasons.push("referenced");
    }
    for (_, place) in drafts {
        if let Some(volume) = place.volume_id
            && !reasons.contains(&"volume_gone")
            && let Err(error) = require_volume(tx, origin.story, volume)
        {
            if !error.code.starts_with("notfound.") {
                return Err(error);
            }
            reasons.push("volume_gone");
        }
    }
    Ok(reasons)
}

/// Chương có tài liệu không đến từ lượt tạo, hoặc Doc chính đã bị thay.
fn has_extra_docs(conn: &Connection, origin: &Origin, created_by: OpId) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT NOT EXISTS (SELECT 1 FROM chapter_docs
                            WHERE chapter_id = ?1 AND doc_id = ?2 AND role_code = 'main')
             OR EXISTS (SELECT 1 FROM chapter_docs WHERE chapter_id = ?1 AND doc_id NOT IN
                            (SELECT object_id FROM structure_op_items WHERE op_id = ?3))",
        params![
            origin.chapter.to_bytes(),
            origin.doc.to_bytes(),
            created_by.to_bytes()
        ],
        |row| row.get(0),
    )?)
}

/// Xóa các hàng của Chương, giữ dòng sổ đối tượng làm dấu. Còn hàng thì gói sao lưu dựng lại Chương trống.
fn remove_chapter(
    tx: &Transaction<'_>,
    op_id: OpId,
    origin: &Origin,
    hooks: &[&dyn DraftReferenceHook],
    now: UtcMs,
) -> Result<(), AppError> {
    for hook in hooks {
        hook.forget_chapter(tx, origin.chapter)?;
    }
    for table in [
        "work_progress",
        "chapter_docs",
        "chapter_placements",
        "chapters",
    ] {
        tx.execute(
            &format!("DELETE FROM {table} WHERE chapter_id = ?1"),
            [origin.chapter.to_bytes()],
        )?;
    }
    let chapter = (origin.chapter.0, "chapter");
    purge_objects(tx, op_id, origin.story.0, chapter, &[], now)
}

/// Một tài liệu sắp rời Chương và chỗ nó về.
struct Returning {
    doc: DocId,
    to: Shelf,
    key: String,
    title: Option<String>,
}

/// Chọn chỗ về cho các tài liệu còn ở Chương. Chạy trước khi bỏ Chương: lúc đó chúng chưa phải là Bản thảo
/// nên chuẩn bị chỗ chứa không tự xếp chúng xuống cuối. Bản dịch tác giả đã gỡ khỏi Chương thì để nguyên.
fn plan_return(
    tx: &Transaction<'_>,
    created_by: OpId,
    origin: &Origin,
) -> Result<Vec<Returning>, AppError> {
    let mut orders = HashMap::new();
    for (_, place) in read_drafts(tx, created_by)? {
        if let Entry::Vacant(entry) = orders.entry(place.volume_id) {
            entry.insert(prepare_order(tx, origin.shelf(place.volume_id))?);
        }
    }
    let here = tx
        .prepare("SELECT doc_id FROM chapter_docs WHERE chapter_id = ?1")?
        .query_map([origin.chapter.to_bytes()], |row| {
            row.get(0).map(DocId::from_bytes)
        })?
        .collect::<Result<HashSet<_>, _>>()?;
    // Đọc lại, vì chuẩn bị chỗ chứa có thể đã cấp lại khóa. Khóa còn trống về trước, để bản phải chọn khóa
    // mới không lấy mất khóa cũ của bản khác.
    let mut drafts = read_drafts(tx, created_by)?;
    drafts.retain(|(doc, _)| here.contains(doc));
    drafts.sort_by_cached_key(|(_, place)| {
        let held = place.sort_key.as_deref().zip(orders.get(&place.volume_id));
        held.is_some_and(|(key, order)| order.holds(key))
    });
    drafts
        .into_iter()
        .map(|(doc, place)| {
            let order = orders
                .get_mut(&place.volume_id)
                .ok_or_else(|| AppError::new("internal.bug").with_detail("Shelf was not read"))?;
            let key = match &place.sort_key {
                Some(key) => order.put_back(doc, key)?,
                None => order.insert(doc, None)?,
            };
            Ok(Returning {
                doc,
                to: origin.shelf(place.volume_id),
                key,
                title: place.title,
            })
        })
        .collect()
}

/// Đặt các tài liệu về danh sách Bản thảo, sau khi Chương đã bỏ.
fn return_drafts(
    tx: &Transaction<'_>,
    op_id: OpId,
    origin: &Origin,
    returning: Vec<Returning>,
    now: UtcMs,
) -> Result<Vec<Change>, AppError> {
    let context = origin.context;
    let mut changes = Vec::with_capacity(returning.len());
    for Returning {
        doc,
        to,
        key,
        title,
    } in returning
    {
        place(tx, to, doc, &key)?;
        invalidate_volume_undo_placement(tx, context, doc.0)?;
        if let Some(title) = title {
            return_draft_title(tx, doc, &title)?;
        }
        let contexts = (context, context);
        publish_draft_move(tx, op_id, origin.story.0, doc, contexts, to.volume, now)?;
        changes.push(Change {
            object_id: doc.0,
            kind: "doc",
            before: Some(json!({ "context_id": context, "chapter_id": origin.chapter })),
            after: Some(json!({ "context_id": context, "volume_id": to.volume, "sort_key": key })),
            neighbors: None,
        });
    }
    Ok(changes)
}
