//! Thuật ngữ theo Truyện. Mọi lần sửa đều cần được duyệt lại.
use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{
    common::{
        error::{AppError, FieldError},
        id::{OpId, StoryId},
    },
    contracts::wiki::v1::{
        Lifecycle, NameRole, ProfileCard, ProfileGetRequest, ProfileListItem, ProfilePage,
        ProfilesListRequest, ResolveRequest, WikiProvider,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::{ScopeTarget, read_scope_features},
    },
};

/// Lô tối đa của `wiki.v1` cho cả tra hồ sơ và một trang danh sách.
const WIKI_BATCH: usize = 500;
/// Số hồ sơ chưa có tên trả về một lượt (phiếu P-E12, Hợp đồng).
const MISSING_LIMIT: usize = 200;

/// Dữ liệu tác giả nhập, không cho phép đặt trạng thái.
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// Trạng thái của một thuật ngữ, đúng ba mã của DDL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum TrTermStatus {
    Pending,
    Approved,
    Rejected,
}

impl TrTermStatus {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }

    fn parse(code: &str) -> Result<Self, AppError> {
        match code {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "rejected" => Ok(Self::Rejected),
            _ => Err(AppError::new("internal.bug").with_detail("unknown term status")),
        }
    }
}

/// Một cặp ngôn ngữ, so và lưu theo mã gốc viết thường.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermPair {
    pub source_lang: String,
    pub target_lang: String,
}

impl TrTermPair {
    pub(super) fn normalized(source: &str, target: &str) -> Self {
        Self {
            source_lang: base_language(source),
            target_lang: base_language(target),
        }
    }

    pub(super) fn normalize(&self) -> Self {
        Self::normalized(&self.source_lang, &self.target_lang)
    }
}

/// Bảng thuật ngữ của một cặp. `pair` trống thì lấy cặp đầu của Truyện.
#[derive(Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermListReq {
    pub story_id: StoryId,
    pub pair: Option<TrTermPair>,
}

/// Cặp có thuật ngữ hoặc có bản dịch đang liên kết, kèm số mục theo trạng thái.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermPairCount {
    pub source_lang: String,
    pub target_lang: String,
    pub pending: u32,
    pub approved: u32,
    pub rejected: u32,
}

/// Hồ sơ hiện hành của một thuật ngữ, sau khi đi theo lượt gộp.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermProfile {
    pub profile_id: Uuid,
    pub title: String,
    pub archived: bool,
    /// Tên vai bản dịch ở ngôn ngữ đích, theo thứ tự của Wiki.
    pub wiki_names: Vec<String>,
}

/// Một dòng của bảng.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermRow {
    pub term_id: Uuid,
    pub source_text: String,
    pub target_text: String,
    pub note: Option<String>,
    pub status: TrTermStatus,
    /// ID đang lưu, còn cả khi `profile` trống vì Wiki tắt hay hồ sơ đã xóa vĩnh viễn.
    /// Bên sửa gửi lại đúng ID này để không làm mất liên kết.
    pub profile_id: Option<Uuid>,
    pub profile: Option<TrTermProfile>,
}

#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermListRes {
    pub enabled: bool,
    pub wiki_off: bool,
    pub pairs: Vec<TrTermPairCount>,
    pub pair: Option<TrTermPair>,
    pub terms: Vec<TrTermRow>,
}

/// Thêm (`term_id` trống, `op_id` thành ID) hoặc sửa một thuật ngữ.
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermSaveReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub term_id: Option<Uuid>,
    pub source_lang: String,
    pub target_lang: String,
    pub source_text: String,
    pub target_text: String,
    pub note: Option<String>,
    pub profile_id: Option<Uuid>,
}

#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermSaveRes {
    pub term_id: Uuid,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermStatusSetReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub term_id: Uuid,
    pub status: TrTermStatus,
}

#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermStatusSetRes {
    pub term_id: Uuid,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermRemoveReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub term_id: Uuid,
}

#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermRemoveRes {
    pub term_id: Uuid,
}

#[derive(Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermMissingListReq {
    pub story_id: StoryId,
    pub source_lang: String,
    pub target_lang: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermMissingProfile {
    pub profile_id: Uuid,
    pub title: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermMissingListRes {
    pub wiki_off: bool,
    pub profiles: Vec<TrTermMissingProfile>,
    /// Số hồ sơ thiếu tên, kể cả phần vượt giới hạn một lượt.
    pub total: u32,
}

/// «vi-VN» và «vi» là một ngôn ngữ trong bảng thuật ngữ, như lúc gắn nguồn bản dịch.
fn base_language(tag: &str) -> String {
    let tag = tag.trim();
    tag.split('-').next().unwrap_or(tag).to_lowercase()
}

pub(super) fn term_enabled(db: &Connection, story: StoryId) -> Result<bool, AppError> {
    Ok(read_scope_features(db, ScopeTarget::Story(story))?
        .get("lang.term")
        .is_some_and(|f| f.value))
}

pub(super) fn enabled(db: &Connection, story: StoryId) -> Result<(), AppError> {
    if !term_enabled(db, story)? {
        return Err(AppError::new("module.off").with_detail("lang.term"));
    }
    Ok(())
}

pub(super) fn conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}

/// Chuẩn hóa mã ngôn ngữ và nêu đủ các trường trống để hộp báo lỗi tại ô.
fn checked(input: &TermInput) -> Result<TermInput, AppError> {
    let pair = TrTermPair::normalized(&input.source_lang, &input.target_lang);
    let empty: Vec<_> = [
        ("source_lang", pair.source_lang.as_str()),
        ("target_lang", pair.target_lang.as_str()),
        ("source_text", input.source_text.as_str()),
        ("target_text", input.target_text.as_str()),
    ]
    .into_iter()
    .filter(|(_, value)| value.trim().is_empty())
    .map(|(field, _)| FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    })
    .collect();
    if !empty.is_empty() {
        let mut error = AppError::new("input.invalid");
        error.fields = Some(empty);
        return Err(error);
    }
    Ok(TermInput {
        source_lang: pair.source_lang,
        target_lang: pair.target_lang,
        ..input.clone()
    })
}

fn check_profile(
    tx: &Transaction<'_>,
    story: StoryId,
    profile_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(id) = profile_id
        && !tx
            .prepare_cached(
                "SELECT 1 FROM objects WHERE object_id=?1 AND kind='wiki_profile'
                    AND owner_scope_id=?2 AND presence='present' AND lifecycle<>'purged_stub'",
            )?
            .exists(params![id.as_bytes(), story.to_bytes()])?
    {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}

/// Thêm hoặc sửa ở pending. Sai hồ sơ hoặc ID trả notfound.object, tắt trả module.off,
/// thiếu chữ hoặc ngôn ngữ trả input.invalid kèm tên trường.
/// Sửa mà không đổi hồ sơ thì giữ liên kết, kể cả khi hồ sơ đã xóa vĩnh viễn.
pub fn save_term(
    tx: &Transaction<'_>,
    story: StoryId,
    id: Option<Uuid>,
    t: &TermInput,
) -> Result<Uuid, AppError> {
    enabled(tx, story)?;
    let t = checked(t)?;
    let Some(id) = id else {
        return insert_term(tx, story, Uuid::new_v4(), &t, TrTermStatus::Pending);
    };
    let kept: Option<[u8; 16]> = tx
        .query_row(
            "SELECT profile_id FROM tr_terms WHERE term_id=?1 AND scope_id=?2",
            params![id.as_bytes(), story.to_bytes()],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object"))?;
    if kept.map(Uuid::from_bytes) != t.profile_id {
        check_profile(tx, story, t.profile_id)?;
    }
    tx.execute(
        "UPDATE tr_terms SET profile_id=?3, profile_kind=?4, source_lang=?5, source_text=?6,
            target_lang=?7, target_text=?8, note=?9, status='pending' WHERE term_id=?1 AND
            scope_id=?2",
        params![
            id.as_bytes(),
            story.to_bytes(),
            t.profile_id.as_ref().map(Uuid::as_bytes),
            t.profile_id.map(|_| "wiki_profile"),
            t.source_lang,
            t.source_text,
            t.target_lang,
            t.target_text,
            t.note
        ],
    )?;
    Ok(id)
}

pub(super) fn insert_term(
    tx: &Transaction<'_>,
    story: StoryId,
    id: Uuid,
    t: &TermInput,
    status: TrTermStatus,
) -> Result<Uuid, AppError> {
    check_profile(tx, story, t.profile_id)?;
    tx.prepare_cached(
        "INSERT INTO tr_terms(term_id, scope_id, profile_id, profile_kind, source_lang,
            source_text, target_lang, target_text, note, status) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7,
            ?8, ?9, ?10)",
    )?
    .execute(params![
        id.as_bytes(),
        story.to_bytes(),
        t.profile_id.as_ref().map(Uuid::as_bytes),
        t.profile_id.map(|_| "wiki_profile"),
        t.source_lang,
        t.source_text,
        t.target_lang,
        t.target_text,
        t.note,
        status.as_str(),
    ])?;
    Ok(id)
}

/// Ca dùng của `tr_term_save`. Gửi lại lượt thêm cùng nội dung trả ID cũ và giữ trạng thái;
/// khác nội dung, hoặc ID đã thuộc Truyện khác, trả conflict.state.
pub fn tr_term_save(vault: &Vault, req: TrTermSaveReq) -> Result<TrTermSaveRes, AppError> {
    let term_id = vault.write(DbFile::Workspace, |tx| save_request(tx, req))?;
    Ok(TrTermSaveRes { term_id })
}

fn save_request(tx: &Transaction<'_>, req: TrTermSaveReq) -> Result<Uuid, AppError> {
    let input = TermInput {
        profile_id: req.profile_id,
        source_lang: req.source_lang,
        source_text: req.source_text,
        target_lang: req.target_lang,
        target_text: req.target_text,
        note: req.note.filter(|note| !note.trim().is_empty()),
    };
    if req.term_id.is_some() {
        return save_term(tx, req.story_id, req.term_id, &input);
    }
    enabled(tx, req.story_id)?;
    let input = checked(&input)?;
    let id = Uuid::from_bytes(req.op_id.to_bytes());
    let saved = tx
        .query_row(
            "SELECT term_id, profile_id, source_lang, source_text, target_lang, target_text, note,
                status, scope_id FROM tr_terms WHERE term_id=?1",
            [id.as_bytes()],
            |r| Ok((read_term(r)?, r.get::<_, [u8; 16]>(8)?)),
        )
        .optional()?;
    match saved {
        None => insert_term(tx, req.story_id, id, &input, TrTermStatus::Pending),
        Some((term, scope)) if scope == req.story_id.to_bytes() && term.input == input => Ok(id),
        Some(_) => Err(conflict("term op_id was used with different content")),
    }
}

/// Đặt trạng thái. Đặt lại đúng trạng thái đang có là thành công.
/// Sai Truyện trả notfound.object, tắt trả module.off.
pub fn set_term_status(
    tx: &Transaction<'_>,
    story: StoryId,
    id: Uuid,
    status: TrTermStatus,
) -> Result<(), AppError> {
    enabled(tx, story)?;
    if tx.execute(
        "UPDATE tr_terms SET status=?3 WHERE scope_id=?1 AND term_id=?2",
        params![story.to_bytes(), id.as_bytes(), status.as_str()],
    )? == 0
    {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}

/// Duyệt hoặc từ chối. Sai Truyện trả notfound.object, tắt trả module.off.
pub fn review_term(
    tx: &Transaction<'_>,
    story: StoryId,
    id: Uuid,
    approve: bool,
) -> Result<(), AppError> {
    let status = if approve {
        TrTermStatus::Approved
    } else {
        TrTermStatus::Rejected
    };
    set_term_status(tx, story, id, status)
}

/// Gỡ hẳn một mục, chỉ dành cho Hoàn tác ngay sau khi thêm.
/// Mục đã duyệt hoặc từ chối trả conflict.state, không còn thì notfound.object.
pub fn remove_term(tx: &Transaction<'_>, story: StoryId, id: Uuid) -> Result<(), AppError> {
    enabled(tx, story)?;
    let key = params![story.to_bytes(), id.as_bytes()];
    if tx.execute(
        "DELETE FROM tr_terms WHERE scope_id=?1 AND term_id=?2 AND status='pending'",
        key,
    )? == 1
    {
        return Ok(());
    }
    if tx
        .prepare("SELECT 1 FROM tr_terms WHERE scope_id=?1 AND term_id=?2")?
        .exists(key)?
    {
        return Err(conflict("only a pending term can be removed"));
    }
    Err(AppError::new("notfound.object"))
}

/// Ca dùng của `tr_term_status_set`; mọi trạng thái đều đặt được, gồm đưa về đề xuất.
pub fn tr_term_status_set(
    vault: &Vault,
    req: &TrTermStatusSetReq,
) -> Result<TrTermStatusSetRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        set_term_status(tx, req.story_id, req.term_id, req.status)
    })?;
    Ok(TrTermStatusSetRes {
        term_id: req.term_id,
    })
}

/// Ca dùng của `tr_term_remove`.
pub fn tr_term_remove(vault: &Vault, req: &TrTermRemoveReq) -> Result<TrTermRemoveRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        remove_term(tx, req.story_id, req.term_id)
    })?;
    Ok(TrTermRemoveRes {
        term_id: req.term_id,
    })
}

fn read_term(r: &rusqlite::Row<'_>) -> rusqlite::Result<Term> {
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
}

/// Đọc cả ba trạng thái kể cả khi tắt. Lỗi lưu trữ theo kho.
pub fn terms(db: &Connection, story: StoryId) -> Result<Vec<Term>, AppError> {
    Ok(db
        .prepare(
            "SELECT term_id, profile_id, source_lang, source_text, target_lang, target_text, note,
            status FROM tr_terms WHERE scope_id=?1 ORDER BY source_text, term_id",
        )?
        .query_map([story.to_bytes()], read_term)?
        .collect::<Result<_, _>>()?)
}

/// Cặp của bản dịch đang liên kết. Nguồn ngoài không có Doc nên không cho biết ngôn ngữ gốc.
fn linked_pairs(db: &Connection, story: StoryId) -> Result<BTreeSet<TrTermPair>, AppError> {
    Ok(db
        .prepare(
            "SELECT DISTINCT source.language_tag, translated.language_tag
             FROM tr_sources s
             JOIN contexts c ON c.context_id = s.context_id
             JOIN docs source ON source.doc_id = s.source_doc_id
             JOIN docs translated ON translated.doc_id = s.translated_doc_id
             JOIN objects o ON o.object_id = s.translated_doc_id
             WHERE c.scope_id = ?1 AND s.active = 1
               AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
        )?
        .query_map([story.to_bytes()], |r| {
            Ok(TrTermPair::normalized(
                &r.get::<_, String>(0)?,
                &r.get::<_, String>(1)?,
            ))
        })?
        .collect::<Result<_, _>>()?)
}

/// Số mục theo thứ tự của `TrTermStatus`.
pub(super) type PairCounts = BTreeMap<TrTermPair, [u32; 3]>;

pub(super) fn count_pairs(counts: PairCounts) -> Vec<TrTermPairCount> {
    counts
        .into_iter()
        .map(|(pair, [pending, approved, rejected])| TrTermPairCount {
            source_lang: pair.source_lang,
            target_lang: pair.target_lang,
            pending,
            approved,
            rejected,
        })
        .collect()
}

/// Số mục của mọi bảng trong kho, chỉ gồm cặp có thuật ngữ.
pub(super) fn pair_counts(db: &Connection) -> Result<BTreeMap<StoryId, PairCounts>, AppError> {
    let mut stmt = db.prepare(
        "SELECT scope_id, source_lang, target_lang, status, COUNT(*) FROM tr_terms
         GROUP BY scope_id, source_lang, target_lang, status",
    )?;
    let mut rows = stmt.query([])?;
    let mut counts: BTreeMap<StoryId, PairCounts> = BTreeMap::new();
    while let Some(row) = rows.next()? {
        let pair = TrTermPair::normalized(&row.get::<_, String>(1)?, &row.get::<_, String>(2)?);
        let status = TrTermStatus::parse(&row.get::<_, String>(3)?)?;
        let story = counts.entry(StoryId::from_bytes(row.get(0)?)).or_default();
        story.entry(pair).or_default()[status as usize] += row.get::<_, u32>(4)?;
    }
    Ok(counts)
}

/// Lỗi Wiki tắt thành `None`; mọi lỗi khác đi nguyên.
fn when_wiki_on<T>(result: Result<T, AppError>) -> Result<Option<T>, AppError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.code == "contract.provider_off" => Ok(None),
        Err(error) => Err(error),
    }
}

/// Thẻ hồ sơ theo **ID được hỏi**: `redirected_from` cho biết ID cũ đã gộp vào đâu.
/// `None` khi Wiki tắt.
pub(super) fn profile_cards(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    ids: &[Uuid],
) -> Result<Option<BTreeMap<Uuid, ProfileCard>>, AppError> {
    let mut found = BTreeMap::new();
    for batch in ids.chunks(WIKI_BATCH) {
        let request = ProfileGetRequest {
            ids: batch.to_vec(),
        };
        let Some(result) = when_wiki_on(wiki.profile_get(db, request))? else {
            return Ok(None);
        };
        for card in result.profiles {
            found.insert(card.redirected_from.unwrap_or(card.id), card);
        }
    }
    Ok(Some(found))
}

fn translated_names(card: &ProfileCard, language: &str) -> Vec<String> {
    card.names
        .iter()
        .filter(|n| n.role == NameRole::Translated && base_language(&n.language_tag) == language)
        .map(|n| n.text.clone())
        .collect()
}

fn story_pages(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    story: StoryId,
    after: Option<String>,
    limit: usize,
) -> Result<Option<ProfilePage>, AppError> {
    when_wiki_on(wiki.profiles_list(
        db,
        ProfilesListRequest {
            scope_id: Uuid::from_bytes(story.to_bytes()),
            types: None,
            after,
            limit: Some(u32::try_from(limit).unwrap_or(u32::MAX)),
        },
    ))
}

/// Ca dùng của `tr_term_list`: một lượt đọc cho cả bảng, chạy được khi `lang.term` hay Wiki tắt.
pub fn tr_term_list(
    vault: &Vault,
    wiki: &dyn WikiProvider<Connection>,
    req: &TrTermListReq,
) -> Result<TrTermListRes, AppError> {
    vault.read(DbFile::Workspace, |db| read_list(db, wiki, req))
}

pub(super) fn read_list(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    req: &TrTermListReq,
) -> Result<TrTermListRes, AppError> {
    let enabled = term_enabled(db, req.story_id)?;
    let mut counts: PairCounts = linked_pairs(db, req.story_id)?
        .into_iter()
        .map(|pair| (pair, [0; 3]))
        .collect();
    let mut rows = Vec::new();
    for term in terms(db, req.story_id)? {
        let pair = TrTermPair::normalized(&term.input.source_lang, &term.input.target_lang);
        let status = TrTermStatus::parse(&term.status)?;
        counts.entry(pair.clone()).or_default()[status as usize] += 1;
        rows.push((pair, status, term));
    }
    let pair = match &req.pair {
        Some(pair) => Some(TrTermPair::normalized(&pair.source_lang, &pair.target_lang)),
        None => counts.keys().next().cloned(),
    };
    rows.retain(|(row_pair, _, _)| Some(row_pair) == pair.as_ref());

    // Truyện chưa gắn hồ sơ nào vẫn phải biết Wiki tắt hay bật để ẩn cột và khối.
    let wiki_on = story_pages(db, wiki, req.story_id, None, 1)?.is_some();
    let ids: BTreeSet<Uuid> = rows
        .iter()
        .filter_map(|(_, _, term)| term.input.profile_id)
        .collect();
    let ids: Vec<_> = ids.into_iter().collect();
    let found = if wiki_on {
        profile_cards(db, wiki, &ids)?
    } else {
        None
    };
    let target = pair.as_ref().map_or("", |pair| pair.target_lang.as_str());
    let terms = rows
        .into_iter()
        .map(|(_, status, term)| TrTermRow {
            term_id: term.id,
            profile: term
                .input
                .profile_id
                .and_then(|id| found.as_ref()?.get(&id))
                .map(|card| TrTermProfile {
                    profile_id: card.id,
                    title: card.title.clone(),
                    archived: card.lifecycle == Lifecycle::Archived,
                    wiki_names: translated_names(card, target),
                }),
            profile_id: term.input.profile_id,
            source_text: term.input.source_text,
            target_text: term.input.target_text,
            note: term.input.note,
            status,
        })
        .collect();
    Ok(TrTermListRes {
        enabled,
        wiki_off: found.is_none(),
        pairs: count_pairs(counts),
        pair,
        terms,
    })
}

/// Hồ sơ đang dùng do chính Truyện giữ, theo thứ tự tên của Wiki. `None` khi Wiki tắt.
pub(super) fn owned_profiles(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    story: StoryId,
) -> Result<Option<Vec<ProfileListItem>>, AppError> {
    // Danh sách của Wiki gồm cả hồ sơ Dùng chung, thứ `save_term` không nhận.
    let owned: BTreeSet<Uuid> = db
        .prepare("SELECT object_id FROM objects WHERE kind='wiki_profile' AND owner_scope_id=?1")?
        .query_map([story.to_bytes()], |r| Ok(Uuid::from_bytes(r.get(0)?)))?
        .collect::<Result<_, _>>()?;
    let mut found = Vec::new();
    let mut after = None;
    loop {
        let Some(page) = story_pages(db, wiki, story, after, WIKI_BATCH)? else {
            return Ok(None);
        };
        found.extend(
            page.items
                .into_iter()
                .filter(|item| owned.contains(&item.id)),
        );
        after = page.next;
        if after.is_none() {
            return Ok(Some(found));
        }
    }
}

/// Ca dùng của `tr_term_missing_list`: hồ sơ đang dùng của Truyện chưa có thuật ngữ ở cặp này
/// (kể cả Từ chối) và chưa có tên bản dịch ở ngôn ngữ đích. Theo thứ tự tên của Wiki.
pub fn tr_term_missing_list(
    vault: &Vault,
    wiki: &dyn WikiProvider<Connection>,
    req: &TrTermMissingListReq,
) -> Result<TrTermMissingListRes, AppError> {
    vault.read(DbFile::Workspace, |db| read_missing(db, wiki, req))
}

fn read_missing(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    req: &TrTermMissingListReq,
) -> Result<TrTermMissingListRes, AppError> {
    let off = || TrTermMissingListRes {
        wiki_off: true,
        profiles: vec![],
        total: 0,
    };
    let pair = TrTermPair::normalized(&req.source_lang, &req.target_lang);
    let Some(mut candidates) = owned_profiles(db, wiki, req.story_id)? else {
        return Ok(off());
    };
    let listed: BTreeSet<Uuid> = candidates.iter().map(|item| item.id).collect();
    let mut named = BTreeSet::new();
    for term in terms(db, req.story_id)? {
        let input = term.input;
        let Some(id) = input.profile_id else {
            continue;
        };
        if TrTermPair::normalized(&input.source_lang, &input.target_lang) != pair {
            continue;
        }
        // Hồ sơ Wiki còn liệt kê thì chưa gộp; chỉ ID còn lại mới phải tra lượt gộp.
        if listed.contains(&id) {
            named.insert(id);
            continue;
        }
        let Some(current) = when_wiki_on(wiki.resolve(db, ResolveRequest { id }))? else {
            return Ok(off());
        };
        named.insert(current);
    }
    candidates.retain(|item| !named.contains(&item.id));
    let ids: Vec<_> = candidates.iter().map(|item| item.id).collect();
    let Some(found) = profile_cards(db, wiki, &ids)? else {
        return Ok(off());
    };
    candidates.retain(|item| {
        found
            .get(&item.id)
            .is_some_and(|card| translated_names(card, &pair.target_lang).is_empty())
    });
    let total = u32::try_from(candidates.len()).unwrap_or(u32::MAX);
    candidates.truncate(MISSING_LIMIT);
    Ok(TrTermMissingListRes {
        wiki_off: false,
        profiles: candidates
            .into_iter()
            .map(|item| TrTermMissingProfile {
                profile_id: item.id,
                title: item.title,
            })
            .collect(),
        total,
    })
}
