//! Điều tác giả đã bỏ qua ở cột Kiểm tra (P-A78). Lõi giữ nguyên khóa so của giao diện, không tính lại luật.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Row, named_params, params};

use super::*;
use crate::foundation::{n2_library::update::invalid_field, n4_versions::has_doc_head};

// Bản sao [kiem_tra] trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const KEY_LIMIT: usize = 500;
pub(super) const PARAGRAPH_LIMIT: usize = 200;
pub(super) const TEXT_LIMIT: usize = 500;

/// Phạm vi của một điều bỏ qua: chỗ này, Doc này hoặc cả Truyện.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CheckDismissalScope {
    Here,
    Doc,
    Story,
}

impl CheckDismissalScope {
    fn as_str(self) -> &'static str {
        match self {
            Self::Here => "here",
            Self::Doc => "doc",
            Self::Story => "story",
        }
    }

    fn parse(code: &str) -> Result<Self, AppError> {
        match code {
            "here" => Ok(Self::Here),
            "doc" => Ok(Self::Doc),
            "story" => Ok(Self::Story),
            _ => Err(AppError::new("db.integrity")
                .with_detail(format!("Unknown check dismissal scope: {code}"))),
        }
    }
}

/// Một điều đã bỏ qua. `doc_id` vắng khi phạm vi là cả Truyện; `paragraph_ids` xếp tăng dần, không trùng.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckDismissal {
    pub dismissal_id: Uuid,
    pub scope: CheckDismissalScope,
    pub doc_id: Option<DocId>,
    pub key: String,
    pub paragraph_ids: Vec<String>,
    pub title: String,
    pub detail: String,
    pub created_utc_ms: UtcMs,
}

/// Doc đang xem ở cột Kiểm tra.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdCheckDismissalListReq {
    #[serde(flatten)]
    pub target: DocTarget,
}

/// Điều bỏ qua của Doc và của cả Truyện chứa Doc, cũ trước mới sau.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdCheckDismissalListRes {
    pub dismissals: Vec<CheckDismissal>,
}

/// Bỏ qua một điều khi đang xem Doc ở `target`. `op_id` thành ID của dòng mới.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdCheckDismissalAddReq {
    pub op_id: OpId,
    #[serde(flatten)]
    pub target: DocTarget,
    pub scope: CheckDismissalScope,
    pub key: String,
    pub paragraph_ids: Vec<String>,
    pub title: String,
    pub detail: String,
}

/// Dòng vừa ghi, hoặc dòng đang có của cùng một điều.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdCheckDismissalAddRes {
    pub dismissal: CheckDismissal,
}

/// Báo lại một điều đã bỏ qua.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdCheckDismissalRemoveReq {
    pub op_id: OpId,
    pub dismissal_id: Uuid,
}

/// Điều đã gỡ không còn trong danh sách.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdCheckDismissalRemoveRes {
    pub dismissal_id: Uuid,
}

impl Editor {
    /// Đọc điều bỏ qua của Doc và của cả Truyện, kể cả khi kho chỉ đọc.
    /// Đích vắng hoặc đã Lưu trữ trả `notfound.*`; dòng vẫn được giữ.
    pub fn ed_check_dismissal_list(
        &self,
        req: EdCheckDismissalListReq,
    ) -> Result<EdCheckDismissalListRes, AppError> {
        self.vault.read(DbFile::Workspace, |conn| {
            require_doc_in_context(conn, req.target)?;
            let mut query = conn.prepare(&format!(
                "SELECT {COLUMNS} FROM check_dismissals WHERE context_id = :context AND doc_id = :doc
                 UNION ALL
                 SELECT {COLUMNS} FROM check_dismissals WHERE context_id = :context AND doc_id IS NULL
                 ORDER BY created_utc_ms, dismissal_id"
            ))?;
            let mut rows = query.query(named_params! {
                ":context": req.target.context_id.to_bytes(),
                ":doc": req.target.doc_id.to_bytes(),
            })?;
            let mut dismissals = Vec::new();
            while let Some(row) = rows.next()? {
                dismissals.push(read_row(row)?.1);
            }
            Ok(EdCheckDismissalListRes { dismissals })
        })
    }

    /// Bỏ qua một điều. Điều đã bỏ qua thì trả dòng đang có; `op_id` đã dùng cho nội dung khác trả `conflict.state`.
    /// Quá giới hạn, khóa trống, hoặc phạm vi cả Truyện với bản thảo của Thư viện trả `input.invalid`.
    pub fn ed_check_dismissal_add(
        &self,
        req: EdCheckDismissalAddReq,
    ) -> Result<EdCheckDismissalAddRes, AppError> {
        let paragraph_ids = BTreeSet::from_iter(req.paragraph_ids);
        let too_long = |text: &str, limit| text.chars().nth(limit).is_some();
        for (field, bad) in [
            ("key", req.key.is_empty() || too_long(&req.key, KEY_LIMIT)),
            ("paragraph_ids", paragraph_ids.len() > PARAGRAPH_LIMIT),
            ("title", too_long(&req.title, TEXT_LIMIT)),
            ("detail", too_long(&req.detail, TEXT_LIMIT)),
        ] {
            if bad {
                return Err(invalid_field(field));
            }
        }
        let context = req.target.context_id;
        self.vault.write(DbFile::Workspace, |tx| {
            require_doc_in_context(tx, req.target)?;
            let whole_story = req.scope == CheckDismissalScope::Story;
            if whole_story && is_library_context(tx, context)? {
                return Err(invalid_field("scope"));
            }
            let mut wanted = CheckDismissal {
                dismissal_id: req.op_id.0,
                scope: req.scope,
                doc_id: (!whole_story).then_some(req.target.doc_id),
                key: req.key,
                paragraph_ids: paragraph_ids.into_iter().collect(),
                title: req.title,
                detail: req.detail,
                created_utc_ms: 0,
            };
            if let Some((stored_context, stored)) = read_by_id(tx, wanted.dismissal_id)? {
                wanted.created_utc_ms = stored.created_utc_ms;
                if stored_context != context || stored != wanted {
                    return Err(op_conflict());
                }
                return Ok(EdCheckDismissalAddRes { dismissal: stored });
            }
            let ids = Value::from(wanted.paragraph_ids.clone()).to_string();
            let same = find_same(
                tx,
                context.to_bytes(),
                wanted.doc_id.map(|doc| doc.to_bytes()),
                wanted.scope.as_str(),
                &wanted.key,
                &ids,
            )?;
            if let Some(id) = same {
                let (_, dismissal) =
                    read_by_id(tx, id)?.ok_or_else(|| AppError::new("db.integrity"))?;
                return Ok(EdCheckDismissalAddRes { dismissal });
            }
            wanted.created_utc_ms = utc_now()?;
            tx.execute(
                "INSERT INTO check_dismissals (dismissal_id, context_id, scope_code, doc_id, check_key,
                                               paragraph_ids, title, detail, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    wanted.dismissal_id.as_bytes(),
                    context.to_bytes(),
                    wanted.scope.as_str(),
                    wanted.doc_id.map(|doc| doc.to_bytes()),
                    wanted.key,
                    ids,
                    wanted.title,
                    wanted.detail,
                    wanted.created_utc_ms,
                ],
            )?;
            Ok(EdCheckDismissalAddRes { dismissal: wanted })
        })
    }

    /// Gỡ một điều để Kiểm tra báo lại. Điều đã gỡ thì thành công mà không ghi.
    pub fn ed_check_dismissal_remove(
        &self,
        req: EdCheckDismissalRemoveReq,
    ) -> Result<EdCheckDismissalRemoveRes, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM check_dismissals WHERE dismissal_id = ?1",
                [req.dismissal_id.as_bytes()],
            )?;
            Ok(EdCheckDismissalRemoveRes {
                dismissal_id: req.dismissal_id,
            })
        })
    }
}

/// ID của dòng trong kho cùng một điều với bản ghi của gói, dù khác ID.
pub(in crate::foundation) fn same_dismissal(
    conn: &Connection,
    record: &Value,
) -> Result<Option<Uuid>, AppError> {
    let text = |field: &str| record[field].as_str();
    let id = |field: &str| {
        text(field)
            .and_then(|id| Uuid::parse_str(id).ok())
            .map(Uuid::into_bytes)
    };
    let (Some(context), Some(scope), Some(key), Some(paragraph_ids)) = (
        id("context_id"),
        text("scope_code"),
        text("check_key"),
        text("paragraph_ids"),
    ) else {
        return Err(AppError::new("io.unreadable").with_detail("Incomplete check dismissal"));
    };
    find_same(conn, context, id("doc_id"), scope, key, paragraph_ids)
}

const COLUMNS: &str = "context_id, dismissal_id, scope_code, doc_id, check_key, paragraph_ids, title, detail, created_utc_ms";

fn find_same(
    conn: &Connection,
    context: [u8; 16],
    doc: Option<[u8; 16]>,
    scope: &str,
    key: &str,
    paragraph_ids: &str,
) -> Result<Option<Uuid>, AppError> {
    let read = |row: &Row<'_>| row.get(0).map(Uuid::from_bytes);
    // Hai câu riêng để mỗi câu đi đúng chỉ mục duy nhất của nó.
    let found = match doc {
        Some(doc) => conn
            .prepare_cached(
                "SELECT dismissal_id FROM check_dismissals
                 WHERE context_id = ?1 AND doc_id = ?2 AND scope_code = ?3
                   AND check_key = ?4 AND paragraph_ids = ?5",
            )?
            .query_row(params![context, doc, scope, key, paragraph_ids], read),
        None => conn
            .prepare_cached(
                "SELECT dismissal_id FROM check_dismissals
                 WHERE context_id = ?1 AND doc_id IS NULL AND scope_code = ?2
                   AND check_key = ?3 AND paragraph_ids = ?4",
            )?
            .query_row(params![context, scope, key, paragraph_ids], read),
    };
    Ok(found.optional()?)
}

fn read_by_id(
    conn: &Connection,
    id: Uuid,
) -> Result<Option<(ContextId, CheckDismissal)>, AppError> {
    let mut query = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM check_dismissals WHERE dismissal_id = ?1"
    ))?;
    let mut rows = query.query([id.as_bytes()])?;
    rows.next()?.map(read_row).transpose()
}

fn read_row(row: &Row<'_>) -> Result<(ContextId, CheckDismissal), AppError> {
    Ok((
        ContextId::from_bytes(row.get(0)?),
        CheckDismissal {
            dismissal_id: Uuid::from_bytes(row.get(1)?),
            scope: CheckDismissalScope::parse(&row.get::<_, String>(2)?)?,
            doc_id: row.get::<_, Option<_>>(3)?.map(DocId::from_bytes),
            key: row.get(4)?,
            paragraph_ids: serde_json::from_str(&row.get::<_, String>(5)?)
                .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?,
            title: row.get(6)?,
            detail: row.get(7)?,
            created_utc_ms: row.get(8)?,
        },
    ))
}

/// Doc còn mở để viết và có mặt ở ngữ cảnh đó.
pub(super) fn require_doc_in_context(conn: &Connection, target: DocTarget) -> Result<(), AppError> {
    read_context_scope(conn, target.context_id)?;
    read_doc_scope(conn, target.doc_id)?;
    if !has_doc_head(conn, target.context_id, target.doc_id)? {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}

fn is_library_context(conn: &Connection, context: ContextId) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT s.scope_kind = 'library' FROM contexts c JOIN scopes s USING (scope_id)
         WHERE c.context_id = ?1",
        [context.to_bytes()],
        |row| row.get(0),
    )?)
}
