//! Lấy thuật ngữ đã duyệt từ bảng của Truyện khác, và hoàn tác lượt đó (P-G91). Chép một lần: hai bảng về sau
//! riêng nhau.
use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use ts_rs::TS;
use uuid::Uuid;

use super::terms::{
    Term, TermInput, TrTermPair, TrTermPairCount, TrTermStatus, conflict, count_pairs, enabled,
    insert_term, owned_profiles, pair_counts, profile_cards, term_enabled, terms,
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{OpId, StoryId},
        tag_name::normalized_name,
    },
    contracts::wiki::v1::WikiProvider,
    foundation::n1_vault::{
        core_events::{NewCoreEvent, append_core_event},
        storage::{DbFile, Vault},
    },
};

const TERMS_COPIED: &str = "tr.terms_copied";

/// Bảng nguồn: một cặp ngôn ngữ của một Truyện khác.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermCopyFrom {
    pub story_id: StoryId,
    pub pair: TrTermPair,
}

/// Truyện sẽ nhận thuật ngữ. `from` trống thì chỉ liệt kê Truyện chọn được.
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermCopyPreviewReq {
    pub story_id: StoryId,
    pub from: Option<TrTermCopyFrom>,
}

/// Một Truyện khác trong kho, kể cả khi ở Lưu trữ hay đang tắt Thuật ngữ. `pairs` gồm mọi cặp có thuật ngữ.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermCopyStory {
    pub story_id: StoryId,
    pub title: String,
    pub archived: bool,
    pub pairs: Vec<TrTermPairCount>,
}

/// Điều sẽ xảy ra nếu lấy ngay lúc này. Ba danh sách đều là tên gốc của thuật ngữ.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermCopyPreview {
    /// Số mục sẽ vào bảng.
    pub terms: u32,
    /// Mục bỏ qua vì bảng này đã có tên gốc đó ở Đã duyệt hay Đề xuất.
    pub existing: Vec<String>,
    /// Mục gắn được vào đúng một hồ sơ cùng tên của Truyện này.
    pub linkable: Vec<String>,
    /// Mục có nhiều hồ sơ cùng tên nên để chưa gắn.
    pub ambiguous: Vec<String>,
}

/// Truyện đang dùng đứng trước Truyện ở Lưu trữ.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrTermCopyPreviewRes {
    pub stories: Vec<TrTermCopyStory>,
    pub preview: Option<TrTermCopyPreview>,
}

/// Lấy, hoặc hoàn tác lượt lấy mang mã `target_op_id`.
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TrTermCopyChange {
    Copy {
        from: TrTermCopyFrom,
        link_profiles: bool,
    },
    Undo {
        target_op_id: OpId,
    },
}

#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
#[serde(deny_unknown_fields)]
pub struct TrTermCopyReq {
    pub op_id: OpId,
    pub story_id: StoryId,
    pub change: TrTermCopyChange,
}

/// Kết quả lượt lấy hoặc lượt hoàn tác.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct TrTermCopyRes {
    /// Số mục đã vào bảng, hoặc đã gỡ khỏi bảng khi hoàn tác.
    pub terms: u32,
    /// Trong đó số mục đã gắn hồ sơ. Hoàn tác thì là 0.
    pub linked: u32,
    /// Tên gốc của mục không đụng tới: đã có sẵn khi lấy, đã sửa sau đó khi hoàn tác.
    pub untouched: Vec<String>,
}

/// Mục đã ghi của một lượt lấy. `digest` là nội dung lúc lấy, để hoàn tác biết mục nào đã sửa.
#[derive(Deserialize, Serialize)]
struct CopiedItem {
    term_id: Uuid,
    digest: String,
}

/// Điều sẽ ghi, tính trong cùng ảnh chụp với nơi dùng.
struct Plan {
    terms: Vec<PlannedTerm>,
    existing: Vec<String>,
    ambiguous: Vec<String>,
}

struct PlannedTerm {
    input: TermInput,
    /// Hồ sơ cùng tên của Truyện nhận, khi có đúng một.
    profile_id: Option<Uuid>,
}

fn invalid(field: &str) -> AppError {
    let mut error = AppError::new("input.invalid");
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}

fn count(items: usize) -> u32 {
    u32::try_from(items).unwrap_or(u32::MAX)
}

/// Truyện khác trong kho và các cặp có thuật ngữ của nó. Không xét công tắc của Truyện đó.
fn other_stories(db: &Connection, story: StoryId) -> Result<Vec<TrTermCopyStory>, AppError> {
    let mut counts = pair_counts(db)?;
    Ok(db
        .prepare(
            "SELECT s.story_id, s.title, o.lifecycle = 'archived' FROM stories s
             JOIN objects o ON o.object_id = s.story_id
             WHERE o.presence = 'present' AND o.lifecycle <> 'purged_stub' AND s.story_id <> ?1
             ORDER BY o.lifecycle = 'archived', s.sort_key, s.created_utc_ms, s.story_id",
        )?
        .query_map([story.to_bytes()], |r| {
            Ok((StoryId::from_bytes(r.get(0)?), r.get(1)?, r.get(2)?))
        })?
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .map(|(story_id, title, archived)| TrTermCopyStory {
            story_id,
            title,
            archived,
            pairs: count_pairs(counts.remove(&story_id).unwrap_or_default()),
        })
        .collect())
}

fn require_source(db: &Connection, story: StoryId, from: &TrTermCopyFrom) -> Result<(), AppError> {
    if from.story_id == story {
        return Err(invalid("from"));
    }
    let found = db
        .prepare(
            "SELECT 1 FROM stories s JOIN objects o ON o.object_id = s.story_id
             WHERE s.story_id = ?1 AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
        )?
        .exists([from.story_id.to_bytes()])?;
    if found {
        Ok(())
    } else {
        Err(AppError::new("notfound.object"))
    }
}

/// Wiki của Truyện kia tắt hoặc cả Truyện ở Lưu trữ thì không đọc được thẻ hồ sơ.
fn when_readable<T>(result: Result<Option<T>, AppError>) -> Result<Option<T>, AppError> {
    match result {
        Err(error) if error.code == "notfound.archived" => Ok(None),
        other => other,
    }
}

/// Tên hồ sơ mà mỗi thuật ngữ nguồn đang gắn. Không đọc được Wiki của Truyện kia thì lấy tên gốc của thuật ngữ;
/// hồ sơ đã xóa vĩnh viễn thì không có tên.
fn profile_names(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    source: &[Term],
) -> Result<BTreeMap<Uuid, String>, AppError> {
    let ids: BTreeSet<Uuid> = source.iter().filter_map(|t| t.input.profile_id).collect();
    let ids: Vec<_> = ids.into_iter().collect();
    let cards = when_readable(profile_cards(db, wiki, &ids))?;
    Ok(source
        .iter()
        .filter_map(|term| {
            let id = term.input.profile_id?;
            let name = match &cards {
                Some(cards) => &cards.get(&id)?.title,
                None => &term.input.source_text,
            };
            Some((term.id, normalized_name(name)))
        })
        .collect())
}

fn plan(
    db: &Connection,
    wiki: &dyn WikiProvider<Connection>,
    story: StoryId,
    from: &TrTermCopyFrom,
) -> Result<Plan, AppError> {
    require_source(db, story, from)?;
    let pair = from.pair.normalize();
    let in_pair = |term: &Term| {
        TrTermPair::normalized(&term.input.source_lang, &term.input.target_lang) == pair
    };
    let taken: BTreeSet<String> = terms(db, story)?
        .into_iter()
        .filter(|term| in_pair(term) && term.status != TrTermStatus::Rejected.as_str())
        .map(|term| normalized_name(&term.input.source_text))
        .collect();
    let (existing, source): (Vec<_>, Vec<_>) = terms(db, from.story_id)?
        .into_iter()
        .filter(|term| in_pair(term) && term.status == TrTermStatus::Approved.as_str())
        .partition(|term| taken.contains(&normalized_name(&term.input.source_text)));

    let names = profile_names(db, wiki, &source)?;
    let mut owned: BTreeMap<String, Vec<Uuid>> = BTreeMap::new();
    if !names.is_empty() {
        for item in owned_profiles(db, wiki, story)?.unwrap_or_default() {
            owned
                .entry(normalized_name(&item.title))
                .or_default()
                .push(item.id);
        }
    }
    let mut ambiguous = Vec::new();
    let terms = source
        .into_iter()
        .map(|term| {
            let same_name = names.get(&term.id).and_then(|name| owned.get(name));
            let profile_id = match same_name.map(Vec::as_slice) {
                Some([only]) => Some(*only),
                Some(_) => {
                    ambiguous.push(term.input.source_text.clone());
                    None
                }
                None => None,
            };
            PlannedTerm {
                input: TermInput {
                    profile_id: None,
                    source_lang: pair.source_lang.clone(),
                    target_lang: pair.target_lang.clone(),
                    ..term.input
                },
                profile_id,
            }
        })
        .collect();
    Ok(Plan {
        terms,
        existing: existing.into_iter().map(|t| t.input.source_text).collect(),
        ambiguous,
    })
}

/// Ca dùng của `tr_term_copy_preview`. Chỉ đọc, chạy được khi `lang.term` hay Wiki tắt. Truyện nhận ở Lưu trữ trả
/// `notfound.archived`; Truyện nguồn không có trả `notfound.object`, trùng Truyện nhận trả `input.invalid`.
pub fn tr_term_copy_preview(
    vault: &Vault,
    wiki: &dyn WikiProvider<Connection>,
    req: &TrTermCopyPreviewReq,
) -> Result<TrTermCopyPreviewRes, AppError> {
    vault.read(DbFile::Workspace, |db| {
        term_enabled(db, req.story_id)?;
        let preview = req
            .from
            .as_ref()
            .map(|from| plan(db, wiki, req.story_id, from))
            .transpose()?
            .map(|plan| TrTermCopyPreview {
                terms: count(plan.terms.len()),
                linkable: plan
                    .terms
                    .iter()
                    .filter(|term| term.profile_id.is_some())
                    .map(|term| term.input.source_text.clone())
                    .collect(),
                existing: plan.existing,
                ambiguous: plan.ambiguous,
            });
        Ok(TrTermCopyPreviewRes {
            stories: other_stories(db, req.story_id)?,
            preview,
        })
    })
}

/// Ca dùng của `tr_term_copy`, mỗi lượt một giao dịch. Gửi lại cùng `op_id` trả kết quả cũ và không ghi thêm; khác
/// nội dung, lượt đã hoàn tác hoặc không còn dấu thì trả `conflict.state`. Tắt `lang.term` trả `module.off`.
pub fn tr_term_copy(
    vault: &Vault,
    wiki: &dyn WikiProvider<Connection>,
    req: &TrTermCopyReq,
    now: UtcMs,
) -> Result<TrTermCopyRes, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        enabled(tx, req.story_id)?;
        let request = request_key(req);
        if let Some(done) = find_run(tx, "op_id", req.op_id)? {
            let same = done.story == req.story_id && done.payload["request"] == request;
            if !same || find_run(tx, "undo_of", req.op_id)?.is_some() {
                return Err(conflict("term copy op_id was already used or undone"));
            }
            return stored(&done.payload["result"]);
        }
        let (res, items) = match &req.change {
            TrTermCopyChange::Copy {
                from,
                link_profiles,
            } => copy(tx, wiki, req.story_id, from, *link_profiles)?,
            TrTermCopyChange::Undo { target_op_id } => {
                (undo(tx, req.story_id, *target_op_id)?, Vec::new())
            }
        };
        let mut payload = json!({
            "op_id": req.op_id,
            "request": request,
            "result": res,
            "items": items,
        });
        if let TrTermCopyChange::Undo { target_op_id } = req.change {
            payload["undo_of"] = json!(target_op_id);
        }
        append_core_event(
            tx,
            &NewCoreEvent {
                event_kind: TERMS_COPIED,
                scope_id: Some(req.story_id.0),
                context_id: None,
                object_id: None,
                object_kind: None,
                payload: Some(&payload),
            },
            now,
        )?;
        Ok(res)
    })
}

/// Phần của yêu cầu phải giống nhau giữa hai lần gửi cùng `op_id`.
fn request_key(req: &TrTermCopyReq) -> Value {
    match &req.change {
        TrTermCopyChange::Copy {
            from,
            link_profiles,
        } => json!({
            "from": { "story_id": from.story_id, "pair": from.pair.normalize() },
            "link_profiles": link_profiles,
        }),
        TrTermCopyChange::Undo { target_op_id } => json!({ "target_op_id": target_op_id }),
    }
}

fn copy(
    tx: &Transaction<'_>,
    wiki: &dyn WikiProvider<Connection>,
    story: StoryId,
    from: &TrTermCopyFrom,
    link_profiles: bool,
) -> Result<(TrTermCopyRes, Vec<CopiedItem>), AppError> {
    let plan = plan(tx, wiki, story, from)?;
    let mut linked = 0;
    let mut items = Vec::with_capacity(plan.terms.len());
    for planned in plan.terms {
        let mut input = planned.input;
        if link_profiles && planned.profile_id.is_some() {
            input.profile_id = planned.profile_id;
            linked += 1;
        }
        let term_id = insert_term(tx, story, Uuid::new_v4(), &input, TrTermStatus::Approved)?;
        items.push(CopiedItem {
            term_id,
            digest: digest(&input),
        });
    }
    let res = TrTermCopyRes {
        terms: count(items.len()),
        linked,
        untouched: plan.existing,
    };
    Ok((res, items))
}

fn undo(tx: &Transaction<'_>, story: StoryId, target: OpId) -> Result<TrTermCopyRes, AppError> {
    if find_run(tx, "undo_of", target)?.is_some() {
        return Err(conflict("term copy was already undone"));
    }
    let run = find_run(tx, "op_id", target)?
        .filter(|run| run.story == story && run.payload["undo_of"].is_null())
        .ok_or_else(|| conflict("nothing left to undo"))?;
    let items: Vec<CopiedItem> = stored(&run.payload["items"])?;
    let mut current: BTreeMap<Uuid, Term> = terms(tx, story)?
        .into_iter()
        .map(|term| (term.id, term))
        .collect();
    let mut delete = tx.prepare("DELETE FROM tr_terms WHERE term_id = ?1")?;
    let mut removed = 0;
    let mut kept = Vec::new();
    for item in items {
        // Mục đã gỡ hẳn thì không còn gì để hoàn tác.
        let Some(term) = current.remove(&item.term_id) else {
            continue;
        };
        if term.status == TrTermStatus::Approved.as_str() && digest(&term.input) == item.digest {
            delete.execute(params![item.term_id.as_bytes()])?;
            removed += 1;
        } else {
            kept.push(term.input.source_text);
        }
    }
    Ok(TrTermCopyRes {
        terms: removed,
        linked: 0,
        untouched: kept,
    })
}

fn digest(input: &TermInput) -> String {
    let content = json!([
        input.profile_id,
        input.source_lang,
        input.source_text,
        input.target_lang,
        input.target_text,
        input.note,
    ]);
    format!("{:x}", Sha256::digest(content.to_string()))
}

struct Run {
    story: StoryId,
    payload: Value,
}

/// Lượt lấy hoặc hoàn tác có `field` là `id`. `field` là hằng trong mã.
fn find_run(conn: &Connection, field: &str, id: OpId) -> Result<Option<Run>, AppError> {
    let found: Option<([u8; 16], String)> = conn
        .query_row(
            &format!(
                "SELECT scope_id, payload FROM core_events
                 WHERE event_kind = ?1 AND json_extract(payload, '$.{field}') = ?2 LIMIT 1"
            ),
            params![TERMS_COPIED, id.0.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    found
        .map(|(story, payload)| {
            Ok(Run {
                story: StoryId::from_bytes(story),
                payload: serde_json::from_str(&payload).map_err(|e| broken(&e))?,
            })
        })
        .transpose()
}

fn stored<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, AppError> {
    T::deserialize(value).map_err(|error| broken(&error))
}

fn broken(error: &serde_json::Error) -> AppError {
    AppError::new("db.integrity").with_detail(error.to_string())
}
