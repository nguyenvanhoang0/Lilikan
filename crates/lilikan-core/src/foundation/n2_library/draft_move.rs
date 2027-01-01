//! Dời Bản thảo độc lập từ Thư viện vào Truyện, giữ ID, lịch sử và chỗ viết (P-A52).

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use ts_rs::TS;
use uuid::Uuid;

use super::{
    draft_companions::{companions, leader, recorded_companions},
    draft_move_hook::{DraftMoveHook, DraftRelocation},
    draft_placement::{place_draft, read_placement, require_draft_volume},
    storage::{require_active, story_context},
    structure::{Change, publish_draft_move, record_changes},
    translation_places::translation_conflict,
    update::invalid_field,
    volume_lifecycle::invalidate_volume_undo_placement,
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::{AppError, FieldError},
        id::{ContextId, DocId, OpId, StoryId, VolumeId},
    },
    contracts::doc_references::module_references,
    foundation::{
        n1_vault::object_registry::{read_object, reassign_owner_scope},
        n3_editor::{DocTarget, Editor, has_rescue_buffer, move_doc_rows},
        n4_versions::{has_doc_head, move_head},
    },
};

/// Đích dời của một Bản thảo độc lập. Bỏ trống Quyển thì đặt trực tiếp ở Truyện.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftMoveReq {
    pub op_id: OpId,
    pub doc_id: DocId,
    pub from_context_id: ContextId,
    pub story_id: StoryId,
    pub volume_id: Option<VolumeId>,
}

/// Ngữ cảnh chính của Truyện đang giữ Bản thảo sau khi dời, và số bản dịch đã đi cùng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftMoveRes {
    pub context_id: ContextId,
    pub translations_moved: u32,
}

/// Dời Bản thảo vào cuối chỗ chứa đích trong một giao dịch. Nguồn hoặc đích sai trả
/// `input.invalid`, không còn dùng được trả `notfound.*`. Khung đang giữ quyền sửa Doc trả
/// `conflict.edit_rights`. Còn bản cứu, còn dữ liệu của mô-đun không có trong `hooks` hoặc dùng lại
/// mã lượt cho yêu cầu khác trả `conflict.state`. Các bài mà mô-đun nói là đi theo thì dời cùng lượt, bài nào
/// vướng thì từ chối cả lượt với lý do của nó; bài đi theo bài khác trả `conflict.state`, lý do `translation`.
/// `fields` nêu ID bài vướng. Dùng cùng `Editor` với các khung để thấy quyền đang cấp.
pub fn lib_draft_move(
    editor: &Editor,
    req: LibDraftMoveReq,
    now: UtcMs,
    hooks: &[&dyn DraftMoveHook],
) -> Result<LibDraftMoveRes, AppError> {
    editor.with_drafts_move(|tx, editing| {
        // Lượt đã xong phải nhận lại được cả khi Doc đang mở để viết ở chỗ mới.
        if let Some(context_id) = replay(tx, req)? {
            return Ok(LibDraftMoveRes {
                context_id,
                translations_moved: recorded_companions(tx, req.op_id)?,
            });
        }
        let source = DocTarget {
            context_id: req.from_context_id,
            doc_id: req.doc_id,
        };
        let library = require_library_draft(tx, source)?;
        let to = story_context(tx, req.story_id, None)?;
        if let Some(volume) = req.volume_id {
            require_draft_volume(tx, to, volume)?;
        }
        let carried = companions(tx, source.context_id, source.doc_id, hooks)?;
        if leader(tx, source.context_id, source.doc_id, hooks)?
            .is_some_and(|leader| !carried.contains(&leader))
        {
            return Err(translation_conflict(source.doc_id.0.to_string()));
        }
        for doc_id in std::iter::once(source.doc_id).chain(carried.iter().copied()) {
            require_free(tx, DocTarget { doc_id, ..source }, editing, hooks)?;
        }
        move_draft(tx, req, &carried, library, to, now, hooks)?;
        Ok(LibDraftMoveRes {
            context_id: to,
            translations_moved: count(&carried)?,
        })
    })
}

/// Số bài đi cùng, để trả ra ngoài.
pub(super) fn count(carried: &[DocId]) -> Result<u32, AppError> {
    u32::try_from(carried.len())
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

fn require_free(
    tx: &Transaction<'_>,
    source: DocTarget,
    editing: Option<DocId>,
    hooks: &[&dyn DraftMoveHook],
) -> Result<(), AppError> {
    let blocked = |mut error: AppError, reason: &str| {
        error.fields = Some(vec![FieldError {
            field: source.doc_id.0.to_string(),
            reason_key: reason.into(),
        }]);
        error
    };
    if editing == Some(source.doc_id) {
        return Err(blocked(AppError::new("conflict.edit_rights"), "editing"));
    }
    if has_rescue_buffer(tx, source)? {
        let error = AppError::new("conflict.state")
            .with_detail("Draft has an unresolved rescue buffer");
        return Err(blocked(error, "rescue"));
    }
    require_no_module_data(tx, source, hooks)
}

fn move_draft(
    tx: &Transaction<'_>,
    req: LibDraftMoveReq,
    carried: &[DocId],
    library: Uuid,
    to: ContextId,
    now: UtcMs,
    hooks: &[&dyn DraftMoveHook],
) -> Result<(), AppError> {
    let from = req.from_context_id;
    let mut changes = Vec::with_capacity(carried.len() + 1);
    // Bài đi cùng đứng liền sau bài gốc ở cuối chỗ chứa.
    for doc_id in std::iter::once(req.doc_id).chain(carried.iter().copied()) {
        let (old_volume, old_key) = read_placement(tx, from, doc_id)?.unzip();
        change_context(tx, doc_id, (from, library), (to, req.story_id.0), now)?;
        let draft = DraftRelocation {
            doc_id,
            from,
            to,
            story_id: req.story_id,
            now,
        };
        let shared = enter_story(tx, &draft, hooks)?;
        let sort_key = place_draft(tx, to, doc_id, req.story_id, req.volume_id)?;
        let mut after = json!({
            "context_id": to, "volume_id": req.volume_id, "sort_key": sort_key
        });
        if !shared.is_empty() {
            after["shared"] = json!(shared);
        }
        if doc_id != req.doc_id {
            after["carried"] = json!(true);
        }
        changes.push(Change {
            object_id: doc_id.0,
            kind: "doc",
            before: Some(json!({
                "context_id": from, "volume_id": old_volume.flatten(), "sort_key": old_key
            })),
            after: Some(after),
            neighbors: None,
        });
        publish_draft_move(
            tx,
            req.op_id,
            req.story_id.0,
            doc_id,
            (from, to),
            req.volume_id,
            now,
        )?;
    }
    record_changes(tx, req.op_id, to, "move", &changes, now)?;
    breakpoint!("n2.draft_move.before_commit");
    Ok(())
}

/// Đối tượng Thư viện mà Truyện nhận dùng chung vì một lượt dời, theo mã mô-đun. Nằm trong lịch sử cấu
/// trúc của lượt đó; lượt ghi trước P-G75 không có thì coi là trống.
pub(super) type SharedByMove = BTreeMap<String, Vec<Uuid>>;

/// Cho mọi mô-đun đã đăng ký chuyển dữ liệu theo Bản thảo vừa vào Truyện.
pub(super) fn enter_story(
    tx: &Transaction<'_>,
    draft: &DraftRelocation,
    hooks: &[&dyn DraftMoveHook],
) -> Result<SharedByMove, AppError> {
    let mut shared = SharedByMove::new();
    for hook in hooks {
        let added = hook.enter_story(tx, draft)?;
        if !added.is_empty() {
            shared.insert(hook.module().into(), added);
        }
    }
    Ok(shared)
}

/// Mã các mô-đun đã đăng ký điểm nối.
pub(super) fn carried_modules(hooks: &[&dyn DraftMoveHook]) -> Vec<&'static str> {
    hooks.iter().map(|hook| hook.module()).collect()
}

/// Chuyển Doc cùng đầu, chủ sở hữu và dữ liệu nền theo ngữ cảnh sang nơi khác, bỏ chỗ xếp cũ. Mỗi nơi
/// là ngữ cảnh và phạm vi của nó. Bên gọi đã kiểm quyền sửa, bản cứu và dữ liệu mô-đun, rồi ghi chỗ mới.
pub(super) fn change_context(
    tx: &Transaction<'_>,
    doc_id: DocId,
    (from, from_scope): (ContextId, Uuid),
    (to, to_scope): (ContextId, Uuid),
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2",
        params![from.to_bytes(), doc_id.to_bytes()],
    )?;
    invalidate_volume_undo_placement(tx, from, doc_id.0)?;
    let versions = move_head(tx, from, to, doc_id)?;
    for object in versions.into_iter().chain([doc_id.0]) {
        reassign_owner_scope(tx, object, from_scope, to_scope, now)?;
    }
    move_doc_rows(
        tx,
        DocTarget {
            context_id: from,
            doc_id,
        },
        to,
    )?;
    // Việc Cần xử lý của Doc đi theo Doc, để bấm vào mở đúng chỗ mới.
    tx.execute(
        "UPDATE review_queue SET scope_id = ?3, context_id = ?4
         WHERE context_id = ?1 AND target_id = ?2 AND target_kind = 'doc'",
        params![
            from.to_bytes(),
            doc_id.to_bytes(),
            to_scope.as_bytes(),
            to.to_bytes()
        ],
    )?;
    Ok(())
}

/// Trả phạm vi Thư viện sau khi kiểm nguồn là Bản thảo độc lập còn hoạt động.
pub(super) fn require_library_draft(
    conn: &Connection,
    source: DocTarget,
) -> Result<Uuid, AppError> {
    let library = conn
        .query_row(
            "SELECT scope_id FROM contexts WHERE context_id = ?1 AND context_kind = 'library'",
            [source.context_id.to_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?
        .ok_or_else(|| invalid_field("from_context_id"))?;
    require_active(conn, source.context_id.0, "context")?;
    require_active(conn, source.doc_id.0, "doc")?;
    if !has_doc_head(conn, source.context_id, source.doc_id)? {
        return Err(invalid_field("from_context_id"));
    }
    if !conn.query_row(
        "SELECT doc_kind = 'prose' FROM docs WHERE doc_id = ?1",
        [source.doc_id.to_bytes()],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(invalid_field("doc_id"));
    }
    Ok(library)
}

/// Mô-đun không có điểm nối thì chưa chuyển được dữ liệu, nên từ chối và nêu mã từng mô-đun còn giữ.
fn require_no_module_data(
    conn: &Connection,
    source: DocTarget,
    hooks: &[&dyn DraftMoveHook],
) -> Result<(), AppError> {
    let modules = module_references(
        conn,
        source.context_id,
        source.doc_id,
        &carried_modules(hooks),
    )?;
    if modules.is_empty() {
        return Ok(());
    }
    let mut error = AppError::new("conflict.state").with_detail(format!(
        "Draft still has module data: {}",
        modules.iter().cloned().collect::<Vec<_>>().join(", ")
    ));
    error.fields = Some(
        modules
            .into_iter()
            .map(|module| FieldError {
                field: module,
                reason_key: "in_use".into(),
            })
            .collect(),
    );
    Err(error)
}

/// Nhận lại lượt đã ghi khi cả Doc, nguồn và đích đều khớp.
fn replay(conn: &Connection, req: LibDraftMoveReq) -> Result<Option<ContextId>, AppError> {
    let recorded = conn
        .query_row(
            "SELECT s.context_id,
                    s.op_kind = 'move' AND i.object_kind = 'doc' AND i.object_id = ?2
                      AND c.scope_id = ?3
                      AND json_extract(i.before, '$.context_id') IS ?4
                      AND json_extract(i.after, '$.volume_id') IS ?5
             FROM structure_ops s JOIN contexts c ON c.context_id = s.context_id
             LEFT JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
             WHERE s.operation_id = ?1 OR s.op_id = ?1",
            params![
                req.op_id.to_bytes(),
                req.doc_id.to_bytes(),
                req.story_id.to_bytes(),
                req.from_context_id.0.to_string(),
                req.volume_id.map(|id| id.0.to_string()),
            ],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    row.get::<_, Option<bool>>(1)?,
                ))
            },
        )
        .optional()?;
    match recorded {
        Some((context, Some(true))) => Ok(Some(context)),
        // Các ca tạo dùng op_id làm ID đối tượng mà có thể không ghi lượt cấu trúc.
        None if read_object(conn, req.op_id.0)?.is_none() => Ok(None),
        _ => Err(AppError::new("conflict.state").with_detail("op_id already used")),
    }
}
