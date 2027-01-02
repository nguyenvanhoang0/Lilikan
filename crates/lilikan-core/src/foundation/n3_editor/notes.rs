//! Ghi chú gắn đoạn cạnh bản văn (P-G01). Ghi chú trỏ tới neo của N3, không nằm trong nội dung Doc, nên thêm hay
//! xóa ghi chú không tạo mốc mới. Xóa chỉ bỏ hàng ghi chú và để lại neo, để Hoàn tác trả đúng hàng với đúng neo đó.

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::check_dismissals::require_doc_in_context;
use super::{
    anchor::{
        AnchorBinding, AnchorRange, AnchorSaveChange, AnchorSaveHook, AnchorSaveNotice, Attachment,
        Boundary, ReturningAnchor, Standing, WorkingText, create, mark_lost, read_binding,
        read_current, relink,
    },
    *,
};
use crate::foundation::n2_library::update::invalid_field;

// Bản sao [ghi_chu] trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const BODY_LIMIT: usize = 4000;

const OWNER: &str = "n3";
/// Neo ôm vùng đã bôi.
const RANGE_ROLE: &str = "note_range";
/// Neo rỗng ở đầu đoạn, chỉ cả đoạn.
const PARAGRAPH_ROLE: &str = "note_paragraph";
const ROLES: [&str; 2] = [RANGE_ROLE, PARAGRAPH_ROLE];

/// Một biên của chỗ gắn: ID đoạn và số Unicode scalar tính từ đầu đoạn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocNoteBoundary {
    pub paragraph_id: String,
    pub offset: i64,
}

/// Chỗ sẽ gắn ghi chú.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum DocNotePlace {
    /// Cả Doc, không gắn đoạn nào.
    Doc,
    Paragraph {
        paragraph_id: String,
    },
    Range {
        start: DocNoteBoundary,
        end: DocNoteBoundary,
    },
}

/// Chỗ gắn so với bản đang viết.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DocNoteState {
    Attached,
    /// Đoạn còn mà chữ đã đổi.
    Changed,
    /// Mất đoạn, cần gắn lại.
    Lost,
}

/// Chỗ gắn của một ghi chú. `excerpt` vắng khi ghi chú gắn cả đoạn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocNoteAnchor {
    pub anchor_id: Uuid,
    pub state: DocNoteState,
    pub start: DocNoteBoundary,
    pub end: DocNoteBoundary,
    pub excerpt: Option<String>,
}

/// Một ghi chú của Doc. `anchor` vắng khi ghi chú dành cho cả Doc.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocNote {
    pub note_id: Uuid,
    pub body: String,
    pub done: bool,
    pub anchor: Option<DocNoteAnchor>,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
}

/// Doc đang xem.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteListReq {
    #[serde(flatten)]
    pub target: DocTarget,
}

/// Mọi ghi chú của Doc, cũ trước mới sau. Nơi hiện xếp theo đoạn vì chữ đang gõ có thể mới hơn bản đã lưu.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteListRes {
    pub notes: Vec<DocNote>,
}

/// Thêm ghi chú vào đúng mốc vừa lưu. `op_id` thành ID của ghi chú.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteAddReq {
    pub op_id: OpId,
    #[serde(flatten)]
    pub target: DocTarget,
    pub revision_id: Uuid,
    pub place: DocNotePlace,
    pub body: String,
}

/// Sửa chữ hoặc dấu đã xong; trường vắng thì giữ nguyên.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteUpdateReq {
    pub op_id: OpId,
    pub note_id: Uuid,
    #[ts(optional)]
    pub body: Option<String>,
    #[ts(optional)]
    pub done: Option<bool>,
}

/// Gắn ghi chú vào chỗ mới ở đúng mốc vừa lưu.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteRelinkReq {
    pub op_id: OpId,
    pub note_id: Uuid,
    pub revision_id: Uuid,
    pub place: DocNotePlace,
}

/// Ghi chú vừa thêm, hoặc ghi chú đang có của cùng `op_id`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteAddRes {
    pub note: DocNote,
}

/// Ghi chú sau khi sửa.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteUpdateRes {
    pub note: DocNote,
}

/// Ghi chú ở chỗ mới.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteRelinkRes {
    pub note: DocNote,
}

/// Ghi chú vừa trả lại.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteRestoreRes {
    pub note: DocNote,
}

/// Xóa một ghi chú.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteRemoveReq {
    pub op_id: OpId,
    pub note_id: Uuid,
}

/// Hàng vừa xóa, để Hoàn tác trả lại; vắng khi ghi chú đã xóa từ trước.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteRemoveRes {
    pub note: Option<DocNote>,
}

/// Trả lại đúng hàng đã xóa cùng neo của nó.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdNoteRestoreReq {
    pub op_id: OpId,
    #[serde(flatten)]
    pub target: DocTarget,
    pub note_id: Uuid,
    pub anchor_id: Option<Uuid>,
    pub body: String,
    pub done: bool,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
}

/// Hàng của `doc_notes`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    note_id: Uuid,
    target: DocTarget,
    anchor_id: Option<Uuid>,
    body: String,
    done: bool,
    created: UtcMs,
    updated: UtcMs,
}

impl Editor {
    /// Đọc ghi chú của Doc, kể cả khi kho chỉ đọc. Chỗ gắn so với bản đang viết.
    /// Đích vắng hoặc đã Lưu trữ trả `notfound.*`; ghi chú vẫn được giữ.
    pub fn ed_note_list(&self, req: EdNoteListReq) -> Result<EdNoteListRes, AppError> {
        self.vault.read(DbFile::Workspace, |conn| {
            require_doc_in_context(conn, req.target)?;
            let rows = conn
                .prepare(&format!(
                    "SELECT {COLUMNS} FROM doc_notes WHERE doc_id = ?1 AND context_id = ?2
                     ORDER BY created_utc_ms, note_id"
                ))?
                .query_map(
                    params![
                        req.target.doc_id.to_bytes(),
                        req.target.context_id.to_bytes()
                    ],
                    read_row,
                )?
                .collect::<Result<Vec<_>, _>>()?;
            if rows.is_empty() {
                return Ok(EdNoteListRes { notes: Vec::new() });
            }
            let text = WorkingText::read(conn, req.target)?;
            let notes = rows
                .into_iter()
                .map(|row| describe(conn, &text, row))
                .collect::<Result<_, _>>()?;
            Ok(EdNoteListRes { notes })
        })
    }

    /// Thêm một ghi chú và neo của nó trong một giao dịch. Gửi lại cùng `op_id` trả ghi chú đang có;
    /// `op_id` đã dùng cho nội dung khác trả `conflict.state`. Chữ trống, quá dài, hoặc chỗ gắn không có ở
    /// `revision_id` trả `input.invalid`.
    pub fn ed_note_add(&self, req: EdNoteAddReq) -> Result<EdNoteAddRes, AppError> {
        check_body(&req.body)?;
        self.vault.write(DbFile::Workspace, |tx| {
            require_doc_in_context(tx, req.target)?;
            if let Some(row) = find(tx, req.op_id.0)? {
                let first = match row.anchor_id {
                    Some(anchor_id) => read_binding(tx, anchor_id, 1)?,
                    None => None,
                };
                let wanted = anchor_at(&req.place, req.revision_id)?;
                let is_same_place = match (&first, &wanted) {
                    (Some(first), Some((role, range))) => {
                        first.anchor_role == *role && first.range == *range
                    }
                    (None, None) => row.anchor_id.is_none(),
                    _ => false,
                };
                if row.target != req.target || row.body != req.body || !is_same_place {
                    return Err(op_conflict());
                }
                return Ok(EdNoteAddRes {
                    note: respond(tx, row)?,
                });
            }
            let now = utc_now()?;
            let anchor_id = match anchor_at(&req.place, req.revision_id)? {
                Some((role, range)) => Some(create(tx, req.target, role, OWNER, &range, now)?),
                None => None,
            };
            let row = Row {
                note_id: req.op_id.0,
                target: req.target,
                anchor_id,
                body: req.body,
                done: false,
                created: now,
                updated: now,
            };
            insert(tx, &row)?;
            Ok(EdNoteAddRes {
                note: respond(tx, row)?,
            })
        })
    }

    /// Sửa chữ hoặc đánh dấu đã xong. Không đổi gì thì không ghi. Ghi chú đã xóa trả `notfound.object`.
    pub fn ed_note_update(&self, req: EdNoteUpdateReq) -> Result<EdNoteUpdateRes, AppError> {
        if let Some(body) = &req.body {
            check_body(body)?;
        }
        self.vault.write(DbFile::Workspace, |tx| {
            let old = require_note(tx, req.note_id)?;
            let mut row = Row {
                body: req.body.unwrap_or_else(|| old.body.clone()),
                done: req.done.unwrap_or(old.done),
                ..old.clone()
            };
            if row != old {
                row.updated = utc_now()?;
                tx.execute(
                    "UPDATE doc_notes SET body = ?2, done = ?3, updated_utc_ms = ?4 WHERE note_id = ?1",
                    params![row.note_id.as_bytes(), row.body, row.done, row.updated],
                )?;
            }
            Ok(EdNoteUpdateRes { note: respond(tx, row)? })
        })
    }

    /// Xóa ghi chú, để lại neo. Ghi chú đã xóa thì thành công mà không ghi.
    pub fn ed_note_remove(&self, req: EdNoteRemoveReq) -> Result<EdNoteRemoveRes, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            let Some(row) = find(tx, req.note_id)? else {
                return Ok(EdNoteRemoveRes { note: None });
            };
            require_doc_in_context(tx, row.target)?;
            let note = respond(tx, row)?;
            tx.execute(
                "DELETE FROM doc_notes WHERE note_id = ?1",
                [req.note_id.as_bytes()],
            )?;
            Ok(EdNoteRemoveRes { note: Some(note) })
        })
    }

    /// Trả lại ghi chú vừa xóa, đúng hàng và đúng neo cũ. Hàng đã có đủ như yêu cầu thì trả luôn; khác thì
    /// `conflict.state`. Neo không phải của ghi chú ở Doc này trả `input.invalid`.
    pub fn ed_note_restore(&self, req: EdNoteRestoreReq) -> Result<EdNoteRestoreRes, AppError> {
        check_body(&req.body)?;
        self.vault.write(DbFile::Workspace, |tx| {
            require_doc_in_context(tx, req.target)?;
            let row = Row {
                note_id: req.note_id,
                target: req.target,
                anchor_id: req.anchor_id,
                body: req.body,
                done: req.done,
                created: req.created_utc_ms,
                updated: req.updated_utc_ms,
            };
            if let Some(stored) = find(tx, row.note_id)? {
                if stored != row {
                    return Err(op_conflict());
                }
                return Ok(EdNoteRestoreRes {
                    note: respond(tx, row)?,
                });
            }
            if let Some(anchor_id) = row.anchor_id {
                read_current(tx, anchor_id)?
                    .filter(|binding| is_note_anchor(binding) && binding.target == row.target)
                    .ok_or_else(|| invalid_field("anchor_id"))?;
                let is_taken: bool = tx.query_row(
                    "SELECT EXISTS (SELECT 1 FROM doc_notes WHERE anchor_id = ?1)",
                    [anchor_id.as_bytes()],
                    |found| found.get(0),
                )?;
                if is_taken {
                    return Err(invalid_field("anchor_id"));
                }
            }
            insert(tx, &row)?;
            Ok(EdNoteRestoreRes {
                note: respond(tx, row)?,
            })
        })
    }

    /// Gắn ghi chú vào chỗ mới. Cùng loại chỗ thì neo cũ thêm một lần gắn; khác loại thì ghi chú nhận neo mới,
    /// vì vai của neo không đổi được. Đã ở đúng chỗ đó thì không ghi. Chỗ cả Doc trả `input.invalid`.
    pub fn ed_note_relink(&self, req: EdNoteRelinkReq) -> Result<EdNoteRelinkRes, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            let mut row = require_note(tx, req.note_id)?;
            let (role, range) =
                anchor_at(&req.place, req.revision_id)?.ok_or_else(|| invalid_field("place"))?;
            let current = match row.anchor_id {
                Some(anchor_id) => read_current(tx, anchor_id)?.map(|binding| (anchor_id, binding)),
                None => None,
            };
            let now = utc_now()?;
            match current {
                Some((_, binding))
                    if binding.anchor_role == role
                        && binding.range == range
                        && binding.attachment != Attachment::Lost =>
                {
                    return Ok(EdNoteRelinkRes {
                        note: respond(tx, row)?,
                    });
                }
                Some((anchor_id, binding)) if binding.anchor_role == role => {
                    relink(tx, anchor_id, OWNER, &range, Attachment::Relinked, now)?;
                }
                _ => row.anchor_id = Some(create(tx, row.target, role, OWNER, &range, now)?),
            }
            row.updated = now;
            tx.execute(
                "UPDATE doc_notes SET anchor_id = ?2, updated_utc_ms = ?3 WHERE note_id = ?1",
                params![
                    row.note_id.as_bytes(),
                    row.anchor_id.map(Uuid::into_bytes),
                    row.updated
                ],
            )?;
            Ok(EdNoteRelinkRes {
                note: respond(tx, row)?,
            })
        })
    }
}

/// Điểm nối của N3 cho neo ghi chú trong giao dịch lưu Doc. Ghi chú trỏ tới neo chứ không giữ số lần gắn,
/// nên neo dời thì không phải ghi gì thêm.
pub struct NoteAnchorSave;

impl AnchorSaveHook for NoteAnchorSave {
    fn owner_part(&self) -> &'static str {
        OWNER
    }

    fn accepts(&self, _tx: &Transaction<'_>, _target: DocTarget) -> Result<bool, AppError> {
        Ok(true)
    }

    fn returning_roles(&self) -> &'static [&'static str] {
        &ROLES
    }

    fn paragraph_roles(&self) -> &'static [&'static str] {
        &ROLES
    }

    /// Nhiều ghi chú được đứng chung một chỗ nên neo nào về đúng chỗ cũ cũng được gắn, kể cả neo của ghi chú
    /// vừa xóa: Hoàn tác còn cần nó.
    fn choose_returning(
        &self,
        _tx: &Transaction<'_>,
        _target: DocTarget,
        returning: Vec<ReturningAnchor>,
    ) -> Result<Vec<ReturningAnchor>, AppError> {
        Ok(returning)
    }

    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError> {
        match notice.change {
            AnchorSaveChange::NeedsRelink(_) if is_note_anchor(notice.original) => {
                mark_lost(tx, notice.anchor_id, OWNER, notice.now).map(drop)
            }
            _ => Ok(()),
        }
    }
}

/// Neo ôm vùng đã bôi của một ghi chú.
pub(super) fn is_range_note(binding: &AnchorBinding) -> bool {
    binding.owner_part == OWNER && binding.anchor_role == RANGE_ROLE
}

fn is_note_anchor(binding: &AnchorBinding) -> bool {
    binding.owner_part == OWNER && ROLES.contains(&binding.anchor_role.as_str())
}

const COLUMNS: &str =
    "note_id, doc_id, context_id, anchor_id, body, done, created_utc_ms, updated_utc_ms";

fn read_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Row> {
    Ok(Row {
        note_id: Uuid::from_bytes(row.get(0)?),
        target: DocTarget {
            doc_id: DocId::from_bytes(row.get(1)?),
            context_id: ContextId::from_bytes(row.get(2)?),
        },
        anchor_id: row.get::<_, Option<_>>(3)?.map(Uuid::from_bytes),
        body: row.get(4)?,
        done: row.get(5)?,
        created: row.get(6)?,
        updated: row.get(7)?,
    })
}

fn find(conn: &Connection, note_id: Uuid) -> Result<Option<Row>, AppError> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM doc_notes WHERE note_id = ?1"),
            [note_id.as_bytes()],
            read_row,
        )
        .optional()?)
}

/// Ghi chú ở Doc còn mở để viết.
fn require_note(conn: &Connection, note_id: Uuid) -> Result<Row, AppError> {
    let row = find(conn, note_id)?.ok_or_else(|| AppError::new("notfound.object"))?;
    require_doc_in_context(conn, row.target)?;
    Ok(row)
}

fn insert(tx: &Transaction<'_>, row: &Row) -> Result<(), AppError> {
    tx.execute(
        &format!("INSERT INTO doc_notes ({COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"),
        params![
            row.note_id.as_bytes(),
            row.target.doc_id.to_bytes(),
            row.target.context_id.to_bytes(),
            row.anchor_id.map(Uuid::into_bytes),
            row.body,
            row.done,
            row.created,
            row.updated,
        ],
    )?;
    Ok(())
}

fn respond(conn: &Connection, row: Row) -> Result<DocNote, AppError> {
    let text = WorkingText::read(conn, row.target)?;
    describe(conn, &text, row)
}

fn describe(conn: &Connection, text: &WorkingText, row: Row) -> Result<DocNote, AppError> {
    let anchor = match row.anchor_id {
        Some(anchor_id) => {
            let binding = match read_current(conn, anchor_id)? {
                Some(binding) => Some(binding),
                // Neo cũ của chữ đã sang Doc khác không còn lần gắn hiện hành nhưng vẫn giữ lần gắn đầu.
                None => read_binding(conn, anchor_id, 1)?.map(|binding| AnchorBinding {
                    attachment: Attachment::Lost,
                    ..binding
                }),
            };
            let binding = binding.ok_or_else(|| {
                AppError::new("db.integrity").with_detail("Document note anchor has no binding")
            })?;
            Some(DocNoteAnchor {
                anchor_id,
                state: match text.standing(&binding) {
                    Standing::Exact => DocNoteState::Attached,
                    Standing::Changed => DocNoteState::Changed,
                    Standing::Gone => DocNoteState::Lost,
                },
                excerpt: binding.boundary_excerpt.filter(|text| !text.is_empty()),
                start: exposed(binding.range.start),
                end: exposed(binding.range.end),
            })
        }
        None => None,
    };
    Ok(DocNote {
        note_id: row.note_id,
        body: row.body,
        done: row.done,
        anchor,
        created_utc_ms: row.created,
        updated_utc_ms: row.updated,
    })
}

fn exposed(boundary: Boundary) -> DocNoteBoundary {
    DocNoteBoundary {
        paragraph_id: boundary.paragraph_id,
        offset: boundary.offset,
    }
}

/// Vai và vùng neo của một chỗ gắn; `None` là cả Doc.
fn anchor_at(
    place: &DocNotePlace,
    revision_id: Uuid,
) -> Result<Option<(&'static str, AnchorRange)>, AppError> {
    let boundary = |at: &DocNoteBoundary| Boundary {
        paragraph_id: at.paragraph_id.clone(),
        offset: at.offset,
    };
    let (role, start, end) = match place {
        DocNotePlace::Doc => return Ok(None),
        DocNotePlace::Paragraph { paragraph_id } => {
            let start = Boundary {
                paragraph_id: paragraph_id.clone(),
                offset: 0,
            };
            (PARAGRAPH_ROLE, start.clone(), start)
        }
        // Vùng rỗng không giữ được chữ nào, và luật của nó thuộc vai cả đoạn.
        DocNotePlace::Range { start, end } if start == end => return Err(invalid_field("place")),
        DocNotePlace::Range { start, end } => (RANGE_ROLE, boundary(start), boundary(end)),
    };
    Ok(Some((
        role,
        AnchorRange {
            revision_id,
            start,
            end,
        },
    )))
}

fn check_body(body: &str) -> Result<(), AppError> {
    let has_control = body
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'));
    if body.trim().is_empty() || has_control || body.chars().nth(BODY_LIMIT).is_some() {
        return Err(invalid_field("body"));
    }
    Ok(())
}
