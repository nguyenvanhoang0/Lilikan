//! Dời nhiều Bản thảo trong một lượt, xếp chỗ trong Truyện và Quyển, hoàn tác cả lượt (P-A97).
//!
//! Lượt dời ghi `group_move`, mục đầu là Bản thảo và mang dấu yêu cầu, nhờ đó không lẫn với lượt xóa
//! Quyển, lượt dời Chương hay `lib_draft_move`.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    chapter_moves::{conflict, undo_recorded, update_field, update_optional},
    draft_companions::{companions, group_moves, leader, recorded_companions},
    draft_move::{
        SharedByMove, carried_modules, change_context, count, enter_story, require_library_draft,
    },
    draft_move_hook::{DraftMoveHook, DraftRelocation},
    draft_order::{Shelf, place, prepare_order},
    draft_placement::{read_placement, require_draft_volume},
    empty_items::is_active,
    storage::{require_active, require_volume, story_context},
    structure::{Change, publish_draft_move, record_changes},
    translation_places::{chapter_of_doc, translation_conflict},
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
        n1_vault::{
            object_registry::read_object,
            storage::{DbFile, Vault},
        },
        n3_editor::{DocTarget, Editor, has_rescue_buffer},
        n4_versions::has_doc_head,
    },
};

// Bản sao [thu_vien].ban_thao_doi_moi_luot trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const DRAFTS_PER_MOVE: usize = 200;

/// Một bước dời: Bản thảo và Bản thảo đứng ngay sau nó ở nơi nhận, rỗng thì về cuối.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DraftMove {
    pub doc_id: DocId,
    pub before_doc_id: Option<DocId>,
}

/// Dời các Bản thảo của Thư viện hoặc của chính Truyện tới một Quyển, hay ra ngoài Quyển. Các bước
/// chạy lần lượt, nên bản đứng sau có thể là bản vừa dời ở bước trước. Bản dịch được chọn cùng bản gốc thì
/// đi cùng bản gốc, không tính vào trần.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftsMoveReq {
    pub op_id: OpId,
    pub from_context_id: ContextId,
    pub story_id: StoryId,
    pub volume_id: Option<VolumeId>,
    pub moves: Vec<DraftMove>,
}

/// Ngữ cảnh chính của Truyện đang giữ các Bản thảo sau khi dời, và số bản dịch đã đi cùng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftsMoveRes {
    pub context_id: ContextId,
    pub translations_moved: u32,
}

/// Hoàn tác cả lượt `lib_drafts_move` mang mã `move_op_id`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftsMoveUndoReq {
    pub op_id: OpId,
    pub move_op_id: OpId,
}

/// Mọi Bản thảo của lượt đã về nơi cũ và chỗ xếp cũ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibDraftsMoveUndoRes {}

/// Dời mọi bản trong một giao dịch, một bản không dời được thì không bản nào dời. Gửi lại cùng
/// `op_id` trả kết quả cũ, yêu cầu khác trả `conflict.state`.
///
/// Danh sách trống, trùng bản, quá trần, sai nguồn hoặc Quyển trả `input.invalid`; mục không còn
/// dùng được trả `notfound.*`; bản đứng sau đã đi chỗ khác trả `conflict.stale`. Rời Thư viện khi có
/// bản đang mở để viết trả `conflict.edit_rights`, còn bản cứu hay dữ liệu mô-đun trả
/// `conflict.state`; cả hai nêu mọi bản vướng ở `fields`. Bài mà mô-đun nói là đi theo thì dời cùng, đứng
/// liền sau bài gốc; bài đi theo mà chọn riêng trả `conflict.state`, lý do `translation`.
pub fn lib_drafts_move(
    editor: &Editor,
    req: LibDraftsMoveReq,
    now: UtcMs,
    hooks: &[&dyn DraftMoveHook],
) -> Result<LibDraftsMoveRes, AppError> {
    let docs: HashSet<_> = req.moves.iter().map(|step| step.doc_id).collect();
    if docs.is_empty()
        || docs.len() != req.moves.len()
        || req
            .moves
            .iter()
            .any(|step| step.before_doc_id == Some(step.doc_id))
    {
        return Err(invalid_field("moves"));
    }
    let fingerprint = request_fingerprint(&req);
    editor.with_drafts_move(|tx, editing| {
        // Lượt đã xong phải nhận lại được cả khi có bản đang mở để viết ở chỗ mới.
        if let Some(context_id) = replay(tx, req.op_id, &fingerprint)? {
            return Ok(LibDraftsMoveRes {
                context_id,
                translations_moved: recorded_companions(tx, req.op_id)?,
            });
        }
        let from = req.from_context_id;
        let to = story_context(tx, req.story_id, None)?;
        if let Some(volume) = req.volume_id {
            require_draft_volume(tx, to, volume)?;
        }
        let (groups, alone) = group_moves(tx, from, &req.moves, hooks)?;
        if groups.len() > DRAFTS_PER_MOVE {
            return Err(invalid_field("moves"));
        }
        for step in &req.moves {
            let source = DocTarget {
                context_id: from,
                doc_id: step.doc_id,
            };
            if from == to {
                require_story_draft(tx, to, step.doc_id)
            } else {
                require_library_draft(tx, source).map(drop)
            }
            .map_err(|error| name_draft(error, step.doc_id))?;
        }
        let mut blocked = Blocked::default();
        for doc in alone {
            blocked.add(doc, "translation");
        }
        let library = if from == to {
            None
        } else {
            for doc_id in groups.iter().flat_map(|group| group.docs()) {
                let source = DocTarget {
                    context_id: from,
                    doc_id,
                };
                check_free(tx, source, editing, hooks, &mut blocked)?;
            }
            Some(context_scope(tx, from)?)
        };
        blocked.finish()?;
        let shelf = Shelf {
            context: to,
            story: req.story_id,
            volume: req.volume_id,
        };
        if library.is_none() {
            // Nơi đi chưa xếp thì cấp khóa trước, để lượt này ghi được chỗ cũ mà trả về.
            for doc in groups.iter().flat_map(|group| group.docs()) {
                if read_placement(tx, to, doc)?.is_none() {
                    prepare_order(
                        tx,
                        Shelf {
                            volume: None,
                            ..shelf
                        },
                    )?;
                    break;
                }
            }
        }
        let mut order = prepare_order(tx, shelf)?;

        let mut changes = Vec::with_capacity(req.moves.len());
        let mut carried = Vec::new();
        for group in &groups {
            let mut previous = None;
            for doc_id in group.docs() {
                let old = read_placement(tx, from, doc_id)?;
                let sort_key = match previous {
                    None => order.insert(doc_id, group.before)?,
                    Some(previous) => {
                        carried.push(doc_id);
                        order.insert_after(doc_id, previous, is_active(tx, doc_id.0, "doc")?)?
                    }
                };
                let mut shared = SharedByMove::new();
                if let Some(library) = library {
                    change_context(tx, doc_id, (from, library), (to, req.story_id.0), now)?;
                    let draft = DraftRelocation {
                        doc_id,
                        from,
                        to,
                        story_id: req.story_id,
                        now,
                    };
                    shared = enter_story(tx, &draft, hooks)?;
                } else {
                    invalidate_volume_undo_placement(tx, to, doc_id.0)?;
                }
                place(tx, shelf, doc_id, &sort_key)?;
                publish_draft_move(
                    tx,
                    req.op_id,
                    req.story_id.0,
                    doc_id,
                    (from, to),
                    req.volume_id,
                    now,
                )?;
                let (volume_id, old_key) = old.unzip();
                changes.push(draft_change(
                    doc_id,
                    &Place {
                        context_id: from,
                        volume_id: volume_id.flatten(),
                        sort_key: old_key,
                        shared: SharedByMove::new(),
                        carried: false,
                    },
                    &Place {
                        context_id: to,
                        volume_id: req.volume_id,
                        sort_key: Some(sort_key),
                        shared,
                        carried: previous.is_some(),
                    },
                ));
                previous = Some(doc_id);
            }
        }
        if let Some(first) = changes.first_mut().and_then(|first| first.after.as_mut()) {
            first["request"] = json!(fingerprint);
        }
        record_changes(tx, req.op_id, to, "group_move", &changes, now)?;
        breakpoint!("n2.drafts_move.before_commit");
        Ok(LibDraftsMoveRes {
            context_id: to,
            translations_moved: count(&carried)?,
        })
    })
}

/// Đưa mọi Bản thảo của lượt `move_op_id` về đúng nơi và chỗ xếp cũ. Kiểm hết rồi mới trả: một bản
/// vướng thì không bản nào về, `fields` nêu từng bản (`field` là `doc_id`) kèm lý do: `moved` đã đi
/// chỗ khác, vào Lưu trữ hay thành Chương; `volume_gone` Quyển cũ không còn; `edited` đã có mốc viết
/// trong Truyện; `in_use` còn dữ liệu của Truyện, hay có bản dịch tạo sau lượt dời; `translation` nay dịch từ
/// bài khác nên đi theo bài đó; `rescue` còn bản cứu; `editing` đang mở để viết. Dời trong cùng Truyện thì bản
/// dịch tạo sau lượt dời cũng về theo bản gốc.
/// Mô-đun có điểm nối nêu thẳng đối tượng phải gỡ, ví dụ `story_idea` với `field` là ID của ý.
///
/// Có bản `editing` thì trả `conflict.edit_rights`, còn lại `conflict.state`. Gửi lại cùng `op_id`
/// không ghi thêm. Lượt không phải lượt dời Bản thảo hoặc đã hoàn tác trả `conflict.state`.
pub fn lib_drafts_move_undo(
    editor: &Editor,
    req: LibDraftsMoveUndoReq,
    now: UtcMs,
    hooks: &[&dyn DraftMoveHook],
) -> Result<LibDraftsMoveUndoRes, AppError> {
    editor.with_drafts_move(|tx, editing| {
        if undo_recorded(tx, req.op_id, req.move_op_id)? {
            return Ok(LibDraftsMoveUndoRes {});
        }
        let origin = read_move(tx, req.move_op_id)?;
        let story = origin.story_id;
        story_context(tx, story, Some(origin.context_id))?;
        let mut blocked = Blocked::default();
        for draft in &origin.drafts {
            check_return(tx, story, draft, editing, hooks, now, &mut blocked)?;
        }
        let added = check_followers(tx, &origin, hooks, &mut blocked)?;
        blocked.finish()?;

        let mut changes = Vec::with_capacity(origin.drafts.len() + added.len());
        for RecordedDraft { doc, before, after } in &origin.drafts {
            let scope = if before.context_id == after.context_id {
                invalidate_volume_undo_placement(tx, after.context_id, doc.0)?;
                story.0
            } else {
                let library = context_scope(tx, before.context_id)?;
                change_context(
                    tx,
                    *doc,
                    (after.context_id, story.0),
                    (before.context_id, library),
                    now,
                )?;
                let draft = returning(*doc, before, after, story, now);
                for hook in hooks {
                    hook.leave_story(tx, &draft)?;
                }
                library
            };
            if let Some(key) = &before.sort_key {
                let shelf = Shelf {
                    context: before.context_id,
                    story: StoryId(scope),
                    volume: before.volume_id,
                };
                place(tx, shelf, *doc, key)?;
            }
            publish_draft_move(
                tx,
                req.op_id,
                scope,
                *doc,
                (after.context_id, before.context_id),
                before.volume_id,
                now,
            )?;
            changes.push(draft_change(*doc, after, before));
        }
        for (source, doc) in added {
            changes.push(follow_back(tx, req.op_id, story, source, doc, now)?);
        }
        // Sau khi mọi bản đã về: hai bản cùng gắn một ý thì bản về trước vẫn còn thấy bản kia dùng nó.
        for hook in hooks {
            let shared: Vec<_> = origin
                .drafts
                .iter()
                .filter_map(|draft| draft.after.shared.get(hook.module()))
                .flatten()
                .copied()
                .collect();
            hook.release_shared(tx, story, &shared, origin.moved_utc_ms)?;
        }
        record_changes(
            tx,
            req.op_id,
            origin.context_id,
            "group_move",
            &changes,
            now,
        )?;
        tx.execute(
            "UPDATE structure_ops SET undo_of_op_id = ?2 WHERE op_id = ?1",
            params![req.op_id.to_bytes(), req.move_op_id.to_bytes()],
        )?;
        breakpoint!("n2.drafts_move_undo.before_commit");
        Ok(LibDraftsMoveUndoRes {})
    })
}

/// Các Doc sẽ đổi ngữ cảnh ở lượt dời này, gồm bài đi cùng, để adapter trả quyền sửa trước. Dời trong cùng
/// Truyện không đụng Doc nên trả rỗng. Lỗi đọc theo kho.
pub fn drafts_leaving_library(
    vault: &Vault,
    req: &LibDraftsMoveReq,
    hooks: &[&dyn DraftMoveHook],
) -> Result<Vec<DocTarget>, AppError> {
    let context_id = req.from_context_id;
    vault.read(DbFile::Workspace, |conn| {
        let from_library = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM contexts WHERE context_id = ?1 AND context_kind = 'library')",
            [context_id.to_bytes()],
            |row| row.get::<_, bool>(0),
        )?;
        if !from_library {
            return Ok(Vec::new());
        }
        let (groups, _) = group_moves(conn, context_id, &req.moves, hooks)?;
        let docs = groups.iter().flat_map(|group| group.docs());
        Ok(docs
            .map(|doc_id| DocTarget { context_id, doc_id })
            .collect())
    })
}

/// Chỗ ở Truyện và chỗ ở Thư viện của từng Doc mà lượt hoàn tác sẽ trả về Thư viện. Mã không phải
/// lượt dời thì trả rỗng, để chính lượt hoàn tác báo lỗi. Lỗi đọc theo kho.
pub fn drafts_returning_to_library(
    vault: &Vault,
    move_op_id: OpId,
) -> Result<Vec<(DocTarget, DocTarget)>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let drafts = recorded_drafts(conn, move_op_id)?;
        Ok(drafts
            .into_iter()
            .filter(|draft| draft.before.context_id != draft.after.context_id)
            .map(|draft| {
                let target = |context_id| DocTarget {
                    context_id,
                    doc_id: draft.doc,
                };
                (
                    target(draft.after.context_id),
                    target(draft.before.context_id),
                )
            })
            .collect())
    })
}

/// Các bản không dời được và lý do. Một bản có thể vướng nhiều lý do.
#[derive(Default)]
struct Blocked(Vec<(Uuid, &'static str)>);

impl Blocked {
    fn add(&mut self, doc: DocId, reason: &'static str) {
        self.0.push((doc.0, reason));
    }

    /// Đối tượng giữ nhiều bản vẫn chỉ nêu một lần.
    fn add_object(&mut self, object: Uuid, reason: &'static str) {
        if !self.0.contains(&(object, reason)) {
            self.0.push((object, reason));
        }
    }

    fn finish(self) -> Result<(), AppError> {
        if self.0.is_empty() {
            return Ok(());
        }
        let is_editing = self.0.iter().any(|(_, reason)| *reason == "editing");
        let code = if is_editing {
            "conflict.edit_rights"
        } else {
            "conflict.state"
        };
        let mut error = AppError::new(code).with_detail("Some drafts cannot be moved");
        error.fields = Some(
            self.0
                .into_iter()
                .map(|(id, reason)| FieldError {
                    field: id.to_string(),
                    reason_key: reason.into(),
                })
                .collect(),
        );
        Err(error)
    }
}

/// Phần kiểm chung của hai chiều đổi ngữ cảnh.
fn check_free(
    conn: &Connection,
    source: DocTarget,
    editing: Option<DocId>,
    hooks: &[&dyn DraftMoveHook],
    blocked: &mut Blocked,
) -> Result<(), AppError> {
    if editing == Some(source.doc_id) {
        blocked.add(source.doc_id, "editing");
    }
    if has_rescue_buffer(conn, source)? {
        blocked.add(source.doc_id, "rescue");
    }
    let carried = carried_modules(hooks);
    if !module_references(conn, source.context_id, source.doc_id, &carried)?.is_empty() {
        blocked.add(source.doc_id, "in_use");
    }
    Ok(())
}

fn check_return(
    tx: &Transaction<'_>,
    story: StoryId,
    draft: &RecordedDraft,
    editing: Option<DocId>,
    hooks: &[&dyn DraftMoveHook],
    now: UtcMs,
    blocked: &mut Blocked,
) -> Result<(), AppError> {
    let RecordedDraft { doc, before, after } = draft;
    let place = read_placement(tx, after.context_id, *doc)?;
    let is_there = place.is_some_and(|(volume, key)| {
        volume == after.volume_id && Some(&key) == after.sort_key.as_ref()
    });
    let is_usable = match require_story_draft(tx, after.context_id, *doc) {
        // Bài đi cùng ở Lưu trữ vẫn về theo và vẫn ở Lưu trữ.
        Err(error) => after.carried && error.code == "notfound.archived",
        Ok(()) => true,
    };
    if !is_there || !is_usable {
        blocked.add(*doc, "moved");
        return Ok(());
    }
    if let Some(volume) = before.volume_id
        && let Err(error) = require_volume(tx, story, volume)
    {
        if !error.code.starts_with("notfound.") {
            return Err(error);
        }
        blocked.add(*doc, "volume_gone");
    }
    if before.context_id == after.context_id {
        return Ok(());
    }
    let source = DocTarget {
        context_id: after.context_id,
        doc_id: *doc,
    };
    check_free(tx, source, editing, hooks, blocked)?;
    let relocation = returning(*doc, before, after, story, now);
    for hook in hooks {
        for held in hook.return_blockers(tx, &relocation)? {
            blocked.add_object(held.object_id, held.reason_key);
        }
    }
    // Thư viện không đọc được mốc của Truyện, nên đưa về là mất mốc và hỏng gói sao lưu.
    if tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM doc_revisions WHERE doc_id = ?1 AND context_id = ?2)",
        params![doc.to_bytes(), after.context_id.to_bytes()],
        |row| row.get::<_, bool>(0),
    )? {
        blocked.add(*doc, "edited");
    }
    // Căn cứ của một liên kết thuộc Truyện: về Thư viện thì liên kết trỏ ra ngoài phạm vi của nó.
    if tx.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM relation_evidence e JOIN text_anchors a USING (anchor_id)
             JOIN objects link ON link.object_id = e.link_object_id
             WHERE a.doc_id = ?1 AND e.context_id = ?2 AND link.owner_scope_id = ?3
               AND link.object_id <> ?1)",
        params![
            doc.to_bytes(),
            after.context_id.to_bytes(),
            story.to_bytes()
        ],
        |row| row.get::<_, bool>(0),
    )? {
        blocked.add(*doc, "in_use");
    }
    Ok(())
}

/// Xét các bài đi theo nhau đã đổi sau lượt dời. Bài nay đi theo một bài ngoài lượt thì không tách ra được.
/// Bài mới đi theo một bài của lượt: dời trong cùng Truyện thì trả về để đi cùng, kèm bài nó theo; còn về Thư
/// viện thì vướng, vì bài tạo trong Truyện không về đó được.
fn check_followers<'a>(
    tx: &Transaction<'_>,
    origin: &'a RecordedMove,
    hooks: &[&dyn DraftMoveHook],
    blocked: &mut Blocked,
) -> Result<Vec<(&'a RecordedDraft, DocId)>, AppError> {
    let mut known: HashSet<_> = origin.drafts.iter().map(|draft| draft.doc).collect();
    for draft in &origin.drafts {
        let found = leader(tx, draft.after.context_id, draft.doc, hooks)?;
        if found.is_some_and(|leader| !known.contains(&leader)) {
            blocked.add(draft.doc, "translation");
        }
    }
    let mut added = Vec::new();
    for draft in &origin.drafts {
        let context = draft.after.context_id;
        for doc in companions(tx, context, draft.doc, hooks)? {
            if !known.insert(doc) {
                continue;
            }
            if draft.before.context_id == context {
                added.push((draft, doc));
            } else {
                blocked.add_object(draft.doc.0, "in_use");
            }
        }
    }
    Ok(added)
}

/// Đưa bài tạo sau lượt dời về liền sau bài nó theo, khi bài đó đã về chỗ cũ trong cùng Truyện.
fn follow_back(
    tx: &Transaction<'_>,
    op_id: OpId,
    story: StoryId,
    source: &RecordedDraft,
    doc: DocId,
    now: UtcMs,
) -> Result<Change, AppError> {
    let context_id = source.before.context_id;
    let shelf = Shelf {
        context: context_id,
        story,
        volume: source.before.volume_id,
    };
    let (volume_id, old_key) = read_placement(tx, context_id, doc)?.unzip();
    invalidate_volume_undo_placement(tx, context_id, doc.0)?;
    let is_active = is_active(tx, doc.0, "doc")?;
    let sort_key = prepare_order(tx, shelf)?.insert_after(doc, source.doc, is_active)?;
    place(tx, shelf, doc, &sort_key)?;
    let places = (context_id, context_id);
    publish_draft_move(tx, op_id, story.0, doc, places, shelf.volume, now)?;
    Ok(draft_change(
        doc,
        &Place {
            context_id,
            volume_id: volume_id.flatten(),
            sort_key: old_key,
            shared: SharedByMove::new(),
            carried: false,
        },
        &Place {
            context_id,
            volume_id: shelf.volume,
            sort_key: Some(sort_key),
            shared: SharedByMove::new(),
            carried: true,
        },
    ))
}

/// Đường về Thư viện của một bản, để mô-đun chuyển dữ liệu theo.
fn returning(
    doc_id: DocId,
    before: &Place,
    after: &Place,
    story_id: StoryId,
    now: UtcMs,
) -> DraftRelocation {
    DraftRelocation {
        doc_id,
        from: after.context_id,
        to: before.context_id,
        story_id,
        now,
    }
}

/// Bản thảo còn hoạt động của ngữ cảnh này, chưa thành Chương.
fn require_story_draft(conn: &Connection, context: ContextId, doc: DocId) -> Result<(), AppError> {
    require_active(conn, doc.0, "doc")?;
    if let Some((_, true)) = chapter_of_doc(conn, context, doc)? {
        return Err(translation_conflict(doc.0.to_string()));
    }
    let is_draft = has_doc_head(conn, context, doc)?
        && conn.query_row(
            "SELECT doc_kind = 'prose' AND NOT EXISTS (
                 SELECT 1 FROM chapter_docs WHERE context_id = ?2 AND doc_id = ?1)
             FROM docs WHERE doc_id = ?1",
            params![doc.to_bytes(), context.to_bytes()],
            |row| row.get::<_, bool>(0),
        )?;
    if !is_draft {
        return Err(invalid_field("doc_id"));
    }
    Ok(())
}

/// Lỗi của riêng một bản thì nêu đúng bản đó; lỗi của cả yêu cầu giữ nguyên.
fn name_draft(mut error: AppError, doc: DocId) -> AppError {
    let is_request = error
        .fields
        .iter()
        .flatten()
        .any(|field| field.field != "doc_id");
    if !is_request {
        error.fields = Some(vec![FieldError {
            field: doc.0.to_string(),
            reason_key: "invalid".into(),
        }]);
    }
    error
}

fn context_scope(conn: &Connection, context: ContextId) -> Result<Uuid, AppError> {
    conn.query_row(
        "SELECT scope_id FROM contexts WHERE context_id = ?1",
        [context.to_bytes()],
        |row| row.get(0).map(Uuid::from_bytes),
    )
    .optional()?
    .ok_or_else(|| invalid_field("from_context_id"))
}

/// Nơi và khóa xếp đã ghi. Bản thảo ở Thư viện không có khóa.
#[derive(Serialize, Deserialize)]
struct Place {
    context_id: ContextId,
    volume_id: Option<VolumeId>,
    sort_key: Option<String>,
    #[serde(default, skip_serializing_if = "SharedByMove::is_empty")]
    shared: SharedByMove,
    /// Bài đi theo một bài khác của lượt, không phải bài tác giả chọn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    carried: bool,
}

fn draft_change(doc: DocId, before: &Place, after: &Place) -> Change {
    Change {
        object_id: doc.0,
        kind: "doc",
        before: Some(json!(before)),
        after: Some(json!(after)),
        neighbors: None,
    }
}

struct RecordedDraft {
    doc: DocId,
    before: Place,
    after: Place,
}

struct RecordedMove {
    story_id: StoryId,
    context_id: ContextId,
    moved_utc_ms: UtcMs,
    drafts: Vec<RecordedDraft>,
}

fn read_move(tx: &Transaction<'_>, op_id: OpId) -> Result<RecordedMove, AppError> {
    let (context_id, story_id, moved_utc_ms) = tx
        .query_row(
            "SELECT op.context_id, c.scope_id, op.recorded_utc_ms
             FROM structure_ops op JOIN contexts c USING (context_id)
             JOIN structure_op_items item ON item.op_id = op.op_id AND item.item_no = 0
             WHERE op.op_id = ?1 AND op.op_kind = 'group_move'
               AND op.undo_of_op_id IS NULL AND item.object_kind = 'doc'
               AND NOT EXISTS (SELECT 1 FROM structure_ops undo WHERE undo.undo_of_op_id = op.op_id)",
            [op_id.to_bytes()],
            |row| {
                Ok((
                    ContextId::from_bytes(row.get(0)?),
                    StoryId::from_bytes(row.get(1)?),
                    row.get(2)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| conflict("Expected a draft move that has not been undone"))?;
    Ok(RecordedMove {
        story_id,
        context_id,
        moved_utc_ms,
        drafts: recorded_drafts(tx, op_id)?,
    })
}

/// Các mục của một lượt dời Bản thảo, theo thứ tự đã dời. Lượt loại khác trả rỗng.
fn recorded_drafts(conn: &Connection, op_id: OpId) -> Result<Vec<RecordedDraft>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT i.object_id, i.before, i.after
         FROM structure_op_items i JOIN structure_ops s USING (op_id)
         JOIN structure_op_items first ON first.op_id = s.op_id AND first.item_no = 0
         WHERE s.op_id = ?1 AND s.op_kind = 'group_move' AND first.object_kind = 'doc'
         ORDER BY i.item_no",
    )?;
    let rows = stmt.query_map([op_id.to_bytes()], |row| {
        Ok((
            DocId::from_bytes(row.get(0)?),
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let parse = |snapshot: &str| {
        serde_json::from_str(snapshot)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))
    };
    let mut drafts = Vec::new();
    for row in rows {
        let (doc, before, after) = row?;
        drafts.push(RecordedDraft {
            doc,
            before: parse(&before)?,
            after: parse(&after)?,
        });
    }
    Ok(drafts)
}

/// Nhận lại lượt đã ghi khi nơi đi, nơi đến và từng bước đều khớp, kể cả thứ tự các bước.
fn replay(
    conn: &Connection,
    op_id: OpId,
    fingerprint: &str,
) -> Result<Option<ContextId>, AppError> {
    let recorded = conn
        .query_row(
            "SELECT s.context_id, coalesce(json_extract(i.after, '$.request') = ?2, 0)
             FROM structure_ops s
             LEFT JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
             WHERE s.operation_id = ?1 OR s.op_id = ?1",
            params![op_id.to_bytes(), fingerprint],
            |row| Ok((ContextId::from_bytes(row.get(0)?), row.get::<_, bool>(1)?)),
        )
        .optional()?;
    match recorded {
        Some((context, true)) => Ok(Some(context)),
        // Các ca tạo dùng op_id làm ID đối tượng mà có thể không ghi lượt cấu trúc.
        None if read_object(conn, op_id.0)?.is_none() => Ok(None),
        _ => Err(conflict("op_id already used")),
    }
}

fn request_fingerprint(req: &LibDraftsMoveReq) -> String {
    let mut hash = Sha256::new();
    update_field(&mut hash, b"drafts");
    update_field(&mut hash, &req.from_context_id.to_bytes());
    update_field(&mut hash, &req.story_id.to_bytes());
    update_optional(&mut hash, req.volume_id.map(|id| id.to_bytes()));
    for step in &req.moves {
        update_field(&mut hash, &step.doc_id.to_bytes());
        update_optional(&mut hash, step.before_doc_id.map(|id| id.to_bytes()));
    }
    format!("{:x}", hash.finalize())
}
