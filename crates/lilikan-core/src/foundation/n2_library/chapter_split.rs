//! Chia một Chương thành hai tại con trỏ, và hoàn tác cả lượt (P-A99).
//!
//! Chương đầu giữ ID, Doc, lịch sử. Nửa sau vào một Chương mới đứng ngay sau. Mỗi phần chủ tự trỏ dữ
//! liệu của mình theo chữ qua `TextMoveHook`; nhật ký của từng phần nằm ở mục đầu của `structure_ops`.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    LibChapterCreateReq,
    chapter::{Chapter, insert_chapter, key_after, link_main_doc, read_chapters, renumbered_after},
    chapter_moves::conflict,
    narrative::Sequence,
    storage::{require_active, story_context},
    structure::{Change, publish_draft_move, record_changes},
    update::invalid_field,
};
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId, DocId, OpId, StoryId},
    },
    contracts::text_move::{
        CutAnchor, MovedAnchor, SplitCounts, SplitPreview, TextMove, TextMoveHook, TextPlace, count,
    },
    foundation::{
        n1_vault::{
            chapter_notes::ChapterNotesTextMove,
            object_registry::{purge_unused_object, read_object},
            storage::{DbFile, Vault},
        },
        n3_editor::{
            DocKind, DocTarget, EdDocCreateReq, Editor, EditorTextMove, SplitText,
            anchor::{Boundary, Fate, PlannedAnchor, plan_transfer, transfer, undo_transfer},
            count_content_words, create_doc, has_rescue_buffer, read_doc_language,
            remove_split_doc, split_text, write_moved_text,
        },
        n4_versions::{
            BranchTextMove, pin_before_split, read_content, read_working_revision,
            unpin_before_split,
        },
    },
};

mod stamp;

const OP_KIND: &str = "chapter_split";
/// Bản dịch ở lại Chương đầu và đọc neo theo mốc cũ, nên neo của nó không chuyển (ca 9).
const KEPT_OWNERS: &[&str] = &["m10_tr"];
const FOUNDATION: [&dyn TextMoveHook; 3] =
    [&ChapterNotesTextMove, &EditorTextMove, &BranchTextMove];

/// Chỗ chia trong bài: trước ký tự `offset` (Unicode scalar) của đoạn, trên đúng mốc đã đọc.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChapterSplitPoint {
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub expected_rev: Uuid,
    pub paragraph_id: String,
    pub offset: i64,
}

/// Đọc trước một lượt chia.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterSplitPreviewReq {
    #[serde(flatten)]
    pub point: ChapterSplitPoint,
}

/// Những gì lượt chia sẽ làm, chưa ghi gì.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterSplitPreviewRes {
    pub chapter_id: ChapterId,
    pub first_words: i64,
    pub second_words: i64,
    /// Số Chương đứng sau sẽ đổi số.
    pub renumbered_count: i64,
    pub counts: SplitCounts,
    /// Phiên bản khác bản đang viết, ở lại Chương đầu.
    pub versions_staying: u32,
    /// Dấu «Đã đăng» của Chương, mỗi ngôn ngữ một dấu, ở lại Chương đầu.
    pub published_staying: u32,
}

/// Chia Chương. `op_id` thành ID của Chương sau.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterSplitReq {
    pub op_id: OpId,
    #[serde(flatten)]
    pub point: ChapterSplitPoint,
}

/// Hai Chương sau khi chia, kèm mốc đang viết của từng Doc ngay sau lượt chia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterSplitRes {
    pub first_chapter_id: ChapterId,
    pub first_doc_id: DocId,
    pub first_revision_id: Uuid,
    pub second_chapter_id: ChapterId,
    pub second_doc_id: DocId,
    pub second_revision_id: Uuid,
}

/// Hoàn tác lượt `lib_chapter_split` mang mã `split_op_id`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterSplitUndoReq {
    pub op_id: OpId,
    pub split_op_id: OpId,
}

/// Chương đã liền lại và mốc đang viết của nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibChapterSplitUndoRes {
    pub chapter_id: ChapterId,
    pub doc_id: DocId,
    pub revision_id: Uuid,
}

/// Phần cần để hoàn tác, ghi ở mục đầu của lượt.
#[derive(Serialize, Deserialize)]
struct Recorded {
    request: ChapterSplitPoint,
    result: LibChapterSplitRes,
    moved: Vec<MovedAnchor>,
    cut: Vec<CutAnchor>,
    previous: BTreeMap<Uuid, i64>,
    parts: Map<String, Value>,
    /// Dấu của mọi hàng gắn với hai Chương ngay sau lượt chia.
    stamp: String,
}

/// Chương sẽ chia cùng nội dung đã cắt, đọc và kiểm trong một ảnh chụp.
struct Ground {
    story: StoryId,
    place: TextPlace,
    chapters: Vec<Chapter>,
    index: usize,
    text: SplitText,
    anchors: Vec<PlannedAnchor>,
}

impl ChapterSplitPoint {
    fn target(&self) -> DocTarget {
        DocTarget {
            context_id: self.context_id,
            doc_id: self.doc_id,
        }
    }
}

fn parts<'a>(hooks: &[&'a dyn TextMoveHook]) -> Vec<&'a dyn TextMoveHook> {
    FOUNDATION.iter().chain(hooks).copied().collect()
}

fn read_ground(
    conn: &Connection,
    point: &ChapterSplitPoint,
    new_paragraph_id: &str,
) -> Result<Ground, AppError> {
    let found = conn
        .query_row(
            "SELECT d.chapter_id, p.story_id FROM chapter_docs d
             JOIN chapter_placements p USING (context_id, chapter_id)
             JOIN contexts c USING (context_id)
             WHERE d.context_id = ?1 AND d.doc_id = ?2 AND d.role_code = 'main'
               AND c.context_kind = 'main'",
            params![point.context_id.to_bytes(), point.doc_id.to_bytes()],
            |row| {
                Ok((
                    ChapterId::from_bytes(row.get(0)?),
                    StoryId::from_bytes(row.get(1)?),
                ))
            },
        )
        .optional()?;
    let Some((chapter_id, story)) = found else {
        return Err(not_a_main_text(conn, point.target())?);
    };
    story_context(conn, story, Some(point.context_id))?;
    require_active(conn, chapter_id.0, "chapter")?;
    require_active(conn, point.doc_id.0, "doc")?;
    let chapters = read_chapters(conn, point.context_id)?;
    // Chương còn đó mà vắng khỏi mạch là đang rời mạch cùng Quyển ở Lưu trữ.
    let index = chapters
        .iter()
        .position(|chapter| chapter.chapter_id == chapter_id)
        .ok_or_else(|| AppError::new("notfound.archived"))?;
    let current = read_working_revision(conn, point.context_id, point.doc_id)?;
    if current.revision_id != point.expected_rev {
        return Err(AppError::new("conflict.stale"));
    }
    let content = read_content(conn, &current.content_key)?;
    let at = Boundary {
        paragraph_id: point.paragraph_id.clone(),
        offset: point.offset,
    };
    let text = split_text(&content, &at, new_paragraph_id)?;
    let anchors = plan_transfer(conn, point.target(), &content, &text.moved, KEPT_OWNERS)?;
    Ok(Ground {
        story,
        place: TextPlace {
            chapter_id,
            doc_id: point.doc_id,
        },
        chapters,
        index,
        text,
        anchors,
    })
}

/// Lỗi cho Doc không chia được: Doc có thật mà không phải bản chính của Chương (bản dịch, phần ghép, bản thảo
/// độc lập) là `input.invalid` ở `doc_id`; còn lại là `notfound.object`.
fn not_a_main_text(conn: &Connection, target: DocTarget) -> Result<AppError, AppError> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM chapter_docs
                        WHERE context_id = ?1 AND doc_id = ?2 AND role_code <> 'main')
             OR EXISTS (SELECT 1 FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2)",
        params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
        |row| row.get(0),
    )?;
    Ok(if exists {
        invalid_field("doc_id")
    } else {
        AppError::new("notfound.object").with_detail("Doc is not a chapter body")
    })
}

/// Đọc trước lượt chia, không ghi, chạy được cả khi kho chỉ đọc. Điểm chia để một nửa trống trả
/// `input.invalid`, Doc không phải bản chính của Chương cũng vậy; bản văn đã đổi trả `conflict.stale`; Chương
/// không dùng được trả `notfound.*`.
pub fn lib_chapter_split_preview(
    vault: &Vault,
    req: &LibChapterSplitPreviewReq,
    hooks: &[&dyn TextMoveHook],
) -> Result<LibChapterSplitPreviewRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let point = &req.point;
        let ground = read_ground(conn, point, &Uuid::new_v4().to_string())?;
        let pick = |wanted: fn(&Fate) -> bool| {
            ground
                .anchors
                .iter()
                .filter(|anchor| wanted(&anchor.fate))
                .map(|anchor| anchor.anchor_id)
                .collect::<Vec<_>>()
        };
        let (moved, cut, lost) = (
            pick(|fate| matches!(fate, Fate::Moves { .. })),
            pick(|fate| matches!(fate, Fate::Cut { .. })),
            pick(|fate| matches!(fate, Fate::Lost)),
        );
        let preview = SplitPreview {
            context_id: point.context_id,
            source: ground.place,
            moved: &moved,
            cut: &cut,
            lost: &lost,
        };
        let mut counts = SplitCounts::default();
        for part in parts(hooks) {
            part.survey(conn, &preview, &mut counts)?;
        }
        let (versions, published): (i64, i64) = conn.query_row(
            "SELECT (SELECT count(*) FROM doc_version_tips t JOIN objects o ON o.object_id = t.version_id
                     WHERE t.context_id = ?1 AND t.doc_id = ?2 AND o.lifecycle = 'active'),
                    (SELECT count(*) FROM work_progress
                     WHERE context_id = ?1 AND chapter_id = ?3 AND stage_code = 'published'
                       AND revoked_utc_ms IS NULL)",
            params![
                point.context_id.to_bytes(),
                point.doc_id.to_bytes(),
                ground.place.chapter_id.to_bytes()
            ],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(LibChapterSplitPreviewRes {
            chapter_id: ground.place.chapter_id,
            first_words: count_content_words(&ground.text.first),
            second_words: count_content_words(&ground.text.second),
            renumbered_count: renumbered_after(conn, ground.story, &ground.chapters, ground.index)?,
            counts,
            versions_staying: count((versions - 1).max(0))?,
            published_staying: count(published)?,
        })
    })
}

/// Chia Chương trong một giao dịch: cả hai Doc, vị trí, neo và dữ liệu của mọi mô-đun, kể cả mô-đun đang
/// tắt. Gửi lại cùng `op_id` trả đúng hai Chương đã có; yêu cầu khác dùng lại mã trả `conflict.state`.
///
/// Lỗi kiểm đầu vào như [`lib_chapter_split_preview`]. Doc đang có khung giữ quyền sửa trả
/// `conflict.edit_rights`, còn bản cứu chưa xử lý trả `conflict.state`.
pub fn lib_chapter_split(
    editor: &Editor,
    req: &LibChapterSplitReq,
    now: UtcMs,
    hooks: &[&dyn TextMoveHook],
    narrative: &[&dyn super::NarrativeChangeHook],
) -> Result<LibChapterSplitRes, AppError> {
    editor.with_drafts_move(|tx, editing| {
        if let Some(result) = replay(tx, req)? {
            return Ok(result);
        }
        let point = &req.point;
        check_free(tx, point.target(), editing)?;
        let new_paragraph_id = Uuid::new_v4().to_string();
        let ground = read_ground(tx, point, &new_paragraph_id)?;
        let sequence = Sequence::capture(
            tx,
            ground.story,
            point.context_id,
            req.op_id,
            now,
            narrative,
        )?;
        let first = ground.place;
        let second = create_second(tx, req.op_id, point, &ground, now)?;
        let second_blank = read_working_revision(tx, point.context_id, second.doc_id)?.revision_id;
        pin_before_split(tx, point.expected_rev, second.chapter_id, now)?;
        let second_target = DocTarget {
            doc_id: second.doc_id,
            ..point.target()
        };
        let SplitText {
            first: first_text,
            second: second_text,
            moved: moved_text,
            split_paragraph,
        } = ground.text;
        let second_revision_id =
            write_moved_text(tx, second_target, second_blank, second_text, now)?;
        breakpoint!("n2.split.after_second_doc");
        let first_revision_id =
            write_moved_text(tx, point.target(), point.expected_rev, first_text, now)?;
        let all = parts(hooks);
        let anchors = transfer(
            tx,
            (point.target(), first_revision_id),
            (second_target, second_revision_id),
            &ground.anchors,
            &|owner, role| {
                all.iter()
                    .any(|part| part.part() == owner && part.continuing_roles().contains(&role))
            },
            now,
        )?;
        breakpoint!("n2.split.after_anchors");
        let paragraphs = moved_text
            .into_iter()
            .map(|text| (text.source_paragraph_id, text.paragraph_id))
            .collect();
        let change = TextMove {
            context_id: point.context_id,
            source: first,
            destination: second,
            moved: &anchors.moved,
            cut: &anchors.cut,
            paragraphs: &paragraphs,
            split_paragraph: split_paragraph.as_deref(),
            now,
        };
        let mut logs = Map::new();
        for part in &all {
            logs.insert(part.part().to_owned(), part.apply(tx, &change)?);
            breakpoint!("n2.split.after_part");
        }
        sequence.finish(tx, true)?;
        let result = LibChapterSplitRes {
            first_chapter_id: first.chapter_id,
            first_doc_id: first.doc_id,
            first_revision_id,
            second_chapter_id: second.chapter_id,
            second_doc_id: second.doc_id,
            second_revision_id,
        };
        let recorded = Recorded {
            request: point.clone(),
            result,
            moved: anchors.moved,
            cut: anchors.cut,
            previous: anchors.previous,
            parts: logs,
            stamp: stamp::read(tx, &[first, second])?,
        };
        let changes = [
            Change {
                object_id: first.chapter_id.0,
                kind: "chapter",
                before: None,
                after: Some(to_json(&recorded)?),
                neighbors: None,
            },
            Change {
                object_id: second.chapter_id.0,
                kind: "chapter",
                before: None,
                after: Some(json!({ "doc_id": second.doc_id })),
                neighbors: None,
            },
        ];
        record_changes(tx, req.op_id, point.context_id, OP_KIND, &changes, now)?;
        breakpoint!("n2.split.before_commit");
        Ok(result)
    })
}

/// Khung đang viết phải chốt lưu và trả quyền trước, nếu không lượt lưu kế của nó ghi lại cả bài cũ.
fn check_free(
    conn: &Connection,
    target: DocTarget,
    editing: Option<DocId>,
) -> Result<(), AppError> {
    if editing == Some(target.doc_id) {
        return Err(blocked("conflict.edit_rights", target.doc_id, "editing"));
    }
    if has_rescue_buffer(conn, target)? {
        return Err(blocked("conflict.state", target.doc_id, "rescue"));
    }
    Ok(())
}

fn blocked(code: &str, doc: DocId, reason: &str) -> AppError {
    let mut error = AppError::new(code);
    error.fields = Some(vec![FieldError {
        field: doc.0.to_string(),
        reason_key: reason.to_owned(),
    }]);
    error
}

/// Chương trắng ngay sau Chương đầu: cùng Quyển, cùng loại, cùng ngôn ngữ, tên trống.
fn create_second(
    tx: &Transaction<'_>,
    op_id: OpId,
    point: &ChapterSplitPoint,
    ground: &Ground,
    now: UtcMs,
) -> Result<TextPlace, AppError> {
    let first = ground
        .chapters
        .get(ground.index)
        .ok_or_else(|| AppError::new("internal.bug").with_detail("Split chapter left the story"))?;
    let sort_key = key_after(tx, point.context_id, Some(&first.sort_key))?;
    let create = LibChapterCreateReq {
        op_id,
        story_id: ground.story,
        volume_id: first.volume_id,
        context_id: Some(point.context_id),
    };
    insert_chapter(tx, create, point.context_id, "", &sort_key, now)?;
    let chapter_id = ChapterId(op_id.0);
    tx.execute(
        "UPDATE chapters SET kind_id = ?2 WHERE chapter_id = ?1",
        params![chapter_id.to_bytes(), first.kind_id],
    )?;
    let doc_id = create_doc(
        tx,
        EdDocCreateReq {
            op_id: OpId::new(),
            context_id: point.context_id,
            volume_id: None,
            title: String::new(),
            doc_kind: DocKind::Prose,
            language_tag: read_doc_language(tx, point.doc_id)?,
        },
    )?
    .doc_id;
    link_main_doc(tx, point.context_id, chapter_id, doc_id)?;
    Ok(TextPlace { chapter_id, doc_id })
}

fn to_json(value: &impl Serialize) -> Result<Value, AppError> {
    serde_json::to_value(value)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

fn replay(
    conn: &Connection,
    req: &LibChapterSplitReq,
) -> Result<Option<LibChapterSplitRes>, AppError> {
    match read_recorded(conn, req.op_id)? {
        Some(recorded) if recorded.request == req.point => Ok(Some(recorded.result)),
        // Các ca tạo dùng op_id làm ID đối tượng mà có thể không ghi lượt cấu trúc.
        None if read_object(conn, req.op_id.0)?.is_none() => Ok(None),
        _ => Err(conflict("op_id already used")),
    }
}

/// Nhật ký của lượt chia. Mã của lượt loại khác, kể cả lượt hoàn tác chia, trả `conflict.state`.
fn read_recorded(conn: &Connection, op_id: OpId) -> Result<Option<Recorded>, AppError> {
    let stored: Option<(bool, Option<String>)> = conn
        .query_row(
            "SELECT s.op_kind = ?2 AND s.undo_of_op_id IS NULL, i.after
             FROM structure_ops s
             LEFT JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
             WHERE s.op_id = ?1 OR s.operation_id = ?1",
            params![op_id.to_bytes(), OP_KIND],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match stored {
        None => Ok(None),
        Some((true, Some(after))) => serde_json::from_str(&after)
            .map(Some)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string())),
        Some(_) => Err(conflict("op_id already used")),
    }
}

/// Ghép lại hai Chương. Chữ, neo và dữ liệu mô-đun về đúng như trước lượt chia; Chương sau mất hẳn cùng tên
/// của nó, không vào Lưu trữ. Chương đầu giữ tên đang có.
///
/// Một trong hai Chương đã được sửa, dời, đưa vào Lưu trữ hay gắn thêm dữ liệu từ lúc chia thì trả
/// `conflict.state` và không ghi; đổi tên Chương không tính. Lượt không phải lượt chia hoặc đã hoàn tác
/// cũng trả `conflict.state`. Gửi lại cùng `op_id` không ghi thêm.
pub fn lib_chapter_split_undo(
    editor: &Editor,
    req: LibChapterSplitUndoReq,
    now: UtcMs,
    hooks: &[&dyn TextMoveHook],
    narrative: &[&dyn super::NarrativeChangeHook],
) -> Result<LibChapterSplitUndoRes, AppError> {
    editor.with_drafts_move(|tx, editing| {
        if let Some(result) = undo_replay(tx, req)? {
            return Ok(result);
        }
        let recorded = read_recorded(tx, req.split_op_id)?
            .ok_or_else(|| conflict("Expected a chapter split"))?;
        let undone: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM structure_ops WHERE undo_of_op_id = ?1)",
            [req.split_op_id.to_bytes()],
            |row| row.get(0),
        )?;
        if undone {
            return Err(conflict("Chapter split was already undone"));
        }
        let LibChapterSplitRes {
            first_chapter_id,
            first_doc_id,
            first_revision_id,
            second_chapter_id,
            second_doc_id,
            ..
        } = recorded.result;
        let context_id = recorded.request.context_id;
        let first = TextPlace {
            chapter_id: first_chapter_id,
            doc_id: first_doc_id,
        };
        let second = TextPlace {
            chapter_id: second_chapter_id,
            doc_id: second_doc_id,
        };
        let target = |place: TextPlace| DocTarget {
            context_id,
            doc_id: place.doc_id,
        };
        check_free(tx, target(first), editing)?;
        check_free(tx, target(second), editing)?;
        if stamp::read(tx, &[first, second])? != recorded.stamp {
            return Err(conflict("A chapter changed after the split"));
        }
        let story = tx.query_row(
            "SELECT story_id FROM chapters WHERE chapter_id = ?1",
            [first_chapter_id.to_bytes()],
            |row| row.get(0).map(StoryId::from_bytes),
        )?;
        let sequence = Sequence::capture(tx, story, context_id, req.op_id, now, narrative)?;
        // Ngược thứ tự lượt chia, để phần sau không thấy phần trước đã về chỗ cũ.
        for part in parts(hooks).iter().rev() {
            let log = recorded.parts.get(part.part()).ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Chapter split misses a part log")
            })?;
            part.undo(tx, log)?;
            breakpoint!("n2.split_undo.after_part");
        }
        undo_transfer(tx, &recorded.moved, &recorded.cut, &recorded.previous)?;
        unpin_before_split(tx, second_chapter_id)?;
        let before = read_before(tx, target(first), recorded.request.expected_rev)?;
        let revision_id = write_moved_text(tx, target(first), first_revision_id, before, now)?;
        remove_second(tx, target(second), second, now)?;
        publish_draft_move(
            tx,
            req.op_id,
            story.0,
            second_doc_id,
            (context_id, context_id),
            None,
            now,
        )?;
        sequence.finish(tx, false)?;
        let result = LibChapterSplitUndoRes {
            chapter_id: first_chapter_id,
            doc_id: first_doc_id,
            revision_id,
        };
        let change = Change {
            object_id: first_chapter_id.0,
            kind: "chapter",
            before: None,
            after: Some(to_json(&result)?),
            neighbors: None,
        };
        record_changes(tx, req.op_id, context_id, OP_KIND, &[change], now)?;
        tx.execute(
            "UPDATE structure_ops SET undo_of_op_id = ?2 WHERE op_id = ?1",
            params![req.op_id.to_bytes(), req.split_op_id.to_bytes()],
        )?;
        breakpoint!("n2.split_undo.before_commit");
        Ok(result)
    })
}

/// Hai Doc của một lượt chia, để adapter trả quyền sửa trước khi hoàn tác. Mã không phải lượt chia thì trả
/// rỗng, để chính lượt hoàn tác báo lỗi. Lỗi đọc theo kho.
pub fn split_docs(vault: &Vault, split_op_id: OpId) -> Result<Vec<DocTarget>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        match read_recorded(conn, split_op_id) {
            Ok(Some(recorded)) => Ok(
                [recorded.result.first_doc_id, recorded.result.second_doc_id]
                    .map(|doc_id| DocTarget {
                        context_id: recorded.request.context_id,
                        doc_id,
                    })
                    .to_vec(),
            ),
            Ok(None) => Ok(Vec::new()),
            Err(error) if error.code == "conflict.state" => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    })
}

fn undo_replay(
    conn: &Connection,
    req: LibChapterSplitUndoReq,
) -> Result<Option<LibChapterSplitUndoRes>, AppError> {
    let stored: Option<(bool, Option<String>)> = conn
        .query_row(
            "SELECT s.op_kind = ?2 AND s.undo_of_op_id IS ?3, i.after
             FROM structure_ops s
             LEFT JOIN structure_op_items i ON i.op_id = s.op_id AND i.item_no = 0
             WHERE s.op_id = ?1 OR s.operation_id = ?1",
            params![req.op_id.to_bytes(), OP_KIND, req.split_op_id.to_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    match stored {
        None => Ok(None),
        Some((true, Some(after))) => serde_json::from_str(&after)
            .map(Some)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string())),
        Some(_) => Err(conflict("op_id already used")),
    }
}

fn read_before(conn: &Connection, target: DocTarget, revision_id: Uuid) -> Result<Value, AppError> {
    crate::foundation::n4_versions::revision_content(
        conn,
        target.context_id,
        target.doc_id,
        revision_id,
    )
}

/// Xóa hẳn Chương sau và Doc của nó. Dấu của lượt đã chứng minh không còn gì khác trỏ tới; khóa ngoại chặn nốt
/// thứ dấu không đọc. Sổ đối tượng giữ ID dưới dạng `purged_stub`.
fn remove_second(
    tx: &Transaction<'_>,
    target: DocTarget,
    place: TextPlace,
    now: UtcMs,
) -> Result<(), AppError> {
    let chapter = place.chapter_id.to_bytes();
    tx.execute(
        "DELETE FROM chapter_docs WHERE context_id = ?1 AND chapter_id = ?2",
        params![target.context_id.to_bytes(), chapter],
    )?;
    remove_split_doc(tx, target, now)?;
    tx.execute(
        "DELETE FROM chapter_placements WHERE context_id = ?1 AND chapter_id = ?2",
        params![target.context_id.to_bytes(), chapter],
    )?;
    tx.execute("DELETE FROM chapters WHERE chapter_id = ?1", [chapter])?;
    purge_unused_object(tx, place.chapter_id.0, now)
}

#[cfg(test)]
mod tests;
