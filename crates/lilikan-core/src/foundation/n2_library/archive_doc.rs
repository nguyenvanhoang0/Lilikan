//! N2 · Đọc bản văn của Chương, bản thảo đang ở Lưu trữ mà không khôi phục (phiếu P-G30). Mọi phần của câu
//! trả lời đọc trong cùng ảnh chụp, không ghi gì và không cấp quyền sửa.
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;

use super::update::invalid_field;
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::count_content_words,
        n4_versions::{DocVersionInfo, VerListReq, archived_versions, revision_content},
    },
};

/// Mục ở Lưu trữ. Bỏ trống Doc để đọc bản thảo chính, bỏ trống mốc để đọc mốc cuối của phiên bản chính.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveDocGetReq {
    pub object_id: Uuid,
    #[ts(optional)]
    pub doc_id: Option<DocId>,
    #[ts(optional)]
    pub revision_id: Option<Uuid>,
}
/// Một Doc của mục: bản thảo chính, bản dịch hoặc phần.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchiveDoc {
    pub doc_id: DocId,
    /// Vai trò trong Chương; trống khi mục chính là bản thảo.
    pub role_code: Option<String>,
    pub title: String,
    pub language_tag: String,
}
/// Bản văn chỉ đọc. `content` cùng dạng với `ver_revision_get`.
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VaultArchiveDocGetRes {
    pub item_kind: String,
    /// Tên của mục, có thể trống.
    pub title: String,
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub revision_id: Uuid,
    /// Tổng số tiếng của `content`, theo quy tắc đếm bản 1.
    pub word_count: i64,
    pub content: Value,
    pub main_version_id: Uuid,
    /// Theo số phiên bản tăng dần, mỗi bản kèm mốc cuối để đọc tiếp bằng `revision_id`.
    pub versions: Vec<DocVersionInfo>,
    pub docs: Vec<ArchiveDoc>,
}

struct Item {
    kind: String,
    title: String,
    context_id: ContextId,
}

/// Đọc một mục ở Lưu trữ, kể cả mục không cất riêng của một Truyện đang ở Lưu trữ. Mục đang dùng, đã xóa hẳn hoặc không có, Doc hay mốc không thuộc mục trả
/// `notfound.object`. Loại không phải Chương, bản thảo trả `input.invalid` ở `object_id`.
pub fn vault_archive_doc_get(
    v: &Vault,
    req: VaultArchiveDocGetReq,
) -> Result<VaultArchiveDocGetRes, AppError> {
    v.read(DbFile::Workspace, |db| {
        let item = read_item(db, req.object_id)?;
        let docs = read_docs(db, &item, req.object_id)?;
        let doc_id = match req.doc_id {
            Some(id) => docs.iter().find(|doc| doc.doc_id == id),
            None => docs.first(),
        }
        .ok_or_else(|| AppError::new("notfound.object"))?
        .doc_id;
        let context_id = item.context_id;
        let (main_version_id, versions) = archived_versions(db, VerListReq { context_id, doc_id })?;
        let revision_id = match req.revision_id {
            Some(id) => id,
            None => {
                versions
                    .iter()
                    .find(|version| version.version_id == main_version_id)
                    .ok_or_else(|| {
                        AppError::new("db.integrity").with_detail("Main version is not available")
                    })?
                    .tip_revision_id
            }
        };
        let content = revision_content(db, context_id, doc_id, revision_id)?;
        Ok(VaultArchiveDocGetRes {
            item_kind: item.kind,
            title: item.title,
            context_id,
            doc_id,
            revision_id,
            word_count: count_content_words(&content),
            content,
            main_version_id,
            versions,
            docs,
        })
    })
}

// Cùng điều kiện với hàng của `vault_archive_list`, có hay không có `story_id`: có hàng trong danh sách thì mở đọc
// được. Doc của Chương chỉ đọc qua Chương.
fn read_item(db: &Connection, object_id: Uuid) -> Result<Item, AppError> {
    let (kind, title, context_id) = db
        .query_row(
            "SELECT CASE WHEN d.doc_kind='body' THEN 'body' ELSE o.kind END,
                    coalesce(c.title,d.title,''),ctx.context_id
             FROM objects o JOIN objects scope ON scope.object_id=o.owner_scope_id
              AND scope.lifecycle<>'purged_stub' AND scope.presence='present'
             JOIN archive_ops a ON a.op_id=coalesce(o.archive_op_id,scope.archive_op_id)
             JOIN contexts ctx ON ctx.scope_id=scope.object_id
              AND ctx.context_kind IN ('main','library')
             LEFT JOIN chapters c ON c.chapter_id=o.object_id
             LEFT JOIN docs d ON d.doc_id=o.object_id
             WHERE o.object_id=?1 AND o.lifecycle<>'purged_stub' AND o.presence='present'
              AND a.op_kind='archive' AND a.done_utc_ms IS NOT NULL
              AND NOT EXISTS(SELECT 1 FROM chapter_docs held
                WHERE held.context_id=ctx.context_id AND held.doc_id=o.object_id AND o.lifecycle='active')",
            [object_id.as_bytes()],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get(1)?,
                    ContextId::from_bytes(r.get(2)?),
                ))
            },
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if !matches!(kind.as_str(), "chapter" | "doc") {
        return Err(invalid_field("object_id"));
    }
    Ok(Item {
        kind,
        title,
        context_id,
    })
}

// Bản thảo chính đứng đầu, rồi bản dịch và phần theo thứ tự trong Chương.
fn read_docs(db: &Connection, item: &Item, id: Uuid) -> Result<Vec<ArchiveDoc>, AppError> {
    let mut stmt = db.prepare(if item.kind == "chapter" {
        "SELECT d.doc_id,cd.role_code,d.title,d.language_tag
         FROM chapter_docs cd JOIN docs d USING(doc_id) JOIN objects o ON o.object_id=d.doc_id
         WHERE cd.context_id=?1 AND cd.chapter_id=?2
          AND o.lifecycle='active' AND o.presence='present'
         ORDER BY CASE cd.role_code WHEN 'main' THEN 0 WHEN 'translation' THEN 1 ELSE 2 END,
          cd.position,d.doc_id"
    } else {
        "SELECT d.doc_id,NULL,d.title,d.language_tag
         FROM doc_heads h JOIN docs d USING(doc_id) WHERE h.context_id=?1 AND d.doc_id=?2"
    })?;
    Ok(stmt
        .query_map(params![item.context_id.to_bytes(), id.as_bytes()], |r| {
            Ok(ArchiveDoc {
                doc_id: DocId::from_bytes(r.get(0)?),
                role_code: r.get(1)?,
                title: r.get(2)?,
                language_tag: r.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}
