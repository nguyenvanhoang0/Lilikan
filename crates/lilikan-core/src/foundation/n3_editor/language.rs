//! Đổi ngôn ngữ của một tài liệu, không chạm chữ, phiên bản hay lịch sử.
use super::*;
use crate::{
    common::language::is_well_formed,
    contracts::doc_language::DocLanguageHook,
    foundation::n2_library::update::{doc_place, invalid_field},
};

/// Ngôn ngữ mới của Chương hoặc Bản thảo trong ngữ cảnh đang mở.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EdDocLanguageSetReq {
    pub op_id: OpId,
    pub context_id: ContextId,
    pub doc_id: DocId,
    /// Thẻ BCP 47, ví dụ `en` hoặc `es-419`. Lưu đúng như gửi.
    pub language_tag: String,
}

/// Tài liệu ở đầu kia của một liên kết sẽ trùng ngôn ngữ.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LanguageConflict {
    pub doc_id: DocId,
    /// Tên Chương hoặc tên Bản thảo, trống khi chưa đặt tên.
    pub title: String,
}

/// Ngôn ngữ đang lưu sau lệnh, hoặc các tài liệu vướng và không ghi gì.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum EdDocLanguageSetRes {
    Saved { language_tag: String },
    Blocked { docs: Vec<LanguageConflict> },
}

impl Editor {
    /// Đổi ngôn ngữ của Chương hoặc Bản thảo. Mốc tiến độ, lần đăng đã ghi giữ ngôn ngữ lúc ghi.
    /// Trùng đúng giá trị đang có thì không ghi. Mô-đun trong `hooks` báo vướng thì trả `Blocked`.
    /// Thẻ sai dạng, thân ý tưởng hay bài của hồ sơ trả `input.invalid`; Doc vắng hoặc đã Lưu trữ
    /// trả `notfound.*`.
    pub fn ed_doc_language_set(
        &self,
        req: EdDocLanguageSetReq,
        hooks: &[&dyn DocLanguageHook],
    ) -> Result<EdDocLanguageSetRes, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            doc_place(tx, req.context_id, req.doc_id)?;
            let (old, kind): (String, String) = tx.query_row(
                "SELECT language_tag, doc_kind FROM docs WHERE doc_id = ?1",
                [req.doc_id.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if kind == DocKind::Body.as_str() {
                return Err(invalid_field("doc_id"));
            }
            if !is_well_formed(&req.language_tag) {
                return Err(invalid_field("language_tag"));
            }
            if req.language_tag != old {
                let mut blocking = Vec::new();
                for hook in hooks {
                    blocking.extend(hook.conflicts(tx, req.doc_id, &req.language_tag)?);
                }
                if !blocking.is_empty() {
                    return Ok(EdDocLanguageSetRes::Blocked {
                        docs: conflict_titles(tx, blocking)?,
                    });
                }
                let now = utc_now()?;
                let scope_id = read_context_scope(tx, req.context_id)?;
                tx.execute(
                    "UPDATE docs SET language_tag = ?2, updated_utc_ms = ?3 WHERE doc_id = ?1",
                    params![req.doc_id.to_bytes(), req.language_tag, now],
                )?;
                append_core_event(
                    tx,
                    &NewCoreEvent {
                        event_kind: "doc.language_changed",
                        scope_id: Some(scope_id),
                        context_id: Some(req.context_id.0),
                        object_id: Some(req.doc_id.0),
                        object_kind: Some("doc"),
                        payload: Some(&json!({ "op_id": req.op_id })),
                    },
                    now,
                )?;
            }
            Ok(EdDocLanguageSetRes::Saved {
                language_tag: req.language_tag,
            })
        })
    }
}

// Tên Doc của Chương nằm ở Chương, riêng bản dịch mang tên của chính nó. Không qua `doc_place` vì Doc vướng có thể đang ở Lưu trữ.
fn conflict_titles(
    tx: &Transaction<'_>,
    blocking: Vec<DocId>,
) -> Result<Vec<LanguageConflict>, AppError> {
    let mut title = tx.prepare(
        "SELECT coalesce((SELECT ch.title FROM chapter_docs cd JOIN chapters ch USING (chapter_id)
                          WHERE cd.doc_id = d.doc_id AND cd.role_code <> 'translation' LIMIT 1), d.title)
         FROM docs d WHERE d.doc_id = ?1",
    )?;
    blocking
        .into_iter()
        .map(|doc_id| {
            Ok(LanguageConflict {
                doc_id,
                title: title.query_row([doc_id.to_bytes()], |row| row.get(0))?,
            })
        })
        .collect()
}
