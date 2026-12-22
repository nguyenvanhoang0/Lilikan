//! Thuật ngữ theo Truyện. Mọi lần sửa đều cần được duyệt lại.
use crate::{
    common::{error::AppError, id::StoryId},
    foundation::n6_framework::configuration::{ScopeTarget, read_scope_features},
};
use rusqlite::{Connection, Transaction, params};
use uuid::Uuid;

/// Dữ liệu tác giả nhập, không cho phép đặt trạng thái.
#[derive(Debug, Clone)]
pub struct TermInput {
    /// Hồ sơ cùng Truyện, nếu có.
    pub profile_id: Option<Uuid>,
    /// Ngôn ngữ nguồn.
    pub source_lang: String,
    /// Từ gốc.
    pub source_text: String,
    /// Ngôn ngữ đích.
    pub target_lang: String,
    /// Cách dịch đề xuất.
    pub target_text: String,
    /// Cách đọc, nghĩa và ví dụ.
    pub note: Option<String>,
}
/// Một dòng bảng thuật ngữ.
#[derive(Debug)]
pub struct Term {
    /// ID bền của thuật ngữ.
    pub id: Uuid,
    /// Nội dung hiện hành.
    pub input: TermInput,
    /// Trạng thái theo DDL.
    pub status: String,
}

fn enabled(db: &Connection, story: StoryId) -> Result<(), AppError> {
    if !read_scope_features(db, ScopeTarget::Story(story))?
        .get("lang.term")
        .is_some_and(|f| f.value)
    {
        return Err(AppError::new("module.off").with_detail("lang.term"));
    }
    Ok(())
}

/// Thêm hoặc sửa ở pending. Sai hồ sơ hoặc ID trả notfound.object, tắt trả module.off.
pub fn save_term(
    tx: &Transaction<'_>,
    story: StoryId,
    id: Option<Uuid>,
    t: &TermInput,
) -> Result<Uuid, AppError> {
    enabled(tx, story)?;
    if [
        &t.source_text,
        &t.source_lang,
        &t.target_lang,
        &t.target_text,
    ]
    .iter()
    .any(|v| v.trim().is_empty())
    {
        return Err(AppError::new("input.invalid"));
    }
    if let Some(p)=t.profile_id && !tx.prepare("SELECT 1 FROM objects WHERE object_id=?1 AND kind='wiki_profile' AND owner_scope_id=?2
            AND presence='present'")?.exists(params![p.as_bytes(),story.to_bytes()])?{return Err(AppError::new("notfound.object"))}
    let key = id.unwrap_or_else(Uuid::new_v4);
    let sql = if id.is_some() {
        "UPDATE tr_terms SET profile_id=?3, profile_kind=?4, source_lang=?5, source_text=?6,
            target_lang=?7, target_text=?8, note=?9, status='pending' WHERE term_id=?1 AND
            scope_id=?2"
    } else {
        "INSERT INTO tr_terms(term_id, scope_id, profile_id, profile_kind, source_lang,
            source_text, target_lang, target_text, note, status) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?9, 'pending')"
    };
    if tx.execute(
        sql,
        params![
            key.as_bytes(),
            story.to_bytes(),
            t.profile_id.as_ref().map(Uuid::as_bytes),
            t.profile_id.map(|_| "wiki_profile"),
            t.source_lang,
            t.source_text,
            t.target_lang,
            t.target_text,
            t.note
        ],
    )? == 0
    {
        return Err(AppError::new("notfound.object"));
    }
    Ok(key)
}
/// Duyệt hoặc từ chối. Sai Truyện trả notfound.object, tắt trả module.off.
pub fn review_term(
    tx: &Transaction<'_>,
    story: StoryId,
    id: Uuid,
    approve: bool,
) -> Result<(), AppError> {
    enabled(tx, story)?;
    if tx.execute(
        "UPDATE tr_terms SET status=?3 WHERE scope_id=?1 AND term_id=?2",
        params![
            story.to_bytes(),
            id.as_bytes(),
            if approve { "approved" } else { "rejected" }
        ],
    )? == 0
    {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}
/// Đọc cả ba trạng thái kể cả khi tắt. Lỗi lưu trữ theo kho.
pub fn terms(db: &Connection, story: StoryId) -> Result<Vec<Term>, AppError> {
    Ok(db
        .prepare(
            "SELECT term_id, profile_id, source_lang, source_text, target_lang, target_text, note,
            status FROM tr_terms WHERE scope_id=?1 ORDER BY source_text, term_id",
        )?
        .query_map([story.to_bytes()], |r| {
            Ok(Term {
                id: Uuid::from_bytes(r.get(0)?),
                input: TermInput {
                    profile_id: r.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                    source_lang: r.get(2)?,
                    source_text: r.get(3)?,
                    target_lang: r.get(4)?,
                    target_text: r.get(5)?,
                    note: r.get(6)?,
                },
                status: r.get(7)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}
