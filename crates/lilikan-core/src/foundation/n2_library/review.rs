//! N2 sở hữu việc Cần xử lý và giữ khóa chống trùng cho phần gửi.
//!
//! `closed_by` ghi ai đóng việc: `author` là tác giả đánh dấu xong hay bỏ qua, `app` là app thấy
//! nguyên nhân đã hết. Việc `app` đóng mở lại khi nguyên nhân trở lại, việc khác (kể cả hàng cũ
//! để trống) chỉ mở lại khi lý do đổi. Mở lại thì ngày là ngày mở lại.

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError, id::ContextId};
use std::collections::HashMap;

/// Ghi hoặc mở lại việc gắn neo cảnh của M4, giữ một ID việc cho mỗi neo.
/// M4 chỉ gọi khi một lần gắn đang lành vừa mất, nên việc đã đóng luôn mở lại như việc mới.
/// Trả lỗi ghi cho giao dịch bên gọi quay lui.
pub(crate) fn enqueue_anchor_relink(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    context_id: ContextId,
    anchor_id: Uuid,
    scene_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO review_queue
            (item_id, scope_id, context_id, source_part, item_kind, dedupe_key,
             target_id, target_kind, created_utc_ms)
         VALUES (?1, ?2, ?3, 'm04_tl', 'anchor_relink', ?4, ?5, 'tl_scene', ?6)
         ON CONFLICT (source_part, dedupe_key) DO UPDATE
         SET target_id = excluded.target_id, state = 'open', resolved_utc_ms = NULL,
             closed_by = NULL,
             payload = iif(state = 'open', payload, NULL),
             created_utc_ms = iif(state = 'open', created_utc_ms, excluded.created_utc_ms)",
        params![
            Uuid::new_v4().as_bytes(),
            scope_id.as_bytes(),
            context_id.to_bytes(),
            format!("anchor:{anchor_id}"),
            scene_id.as_bytes(),
            now,
        ],
    )?;
    Ok(())
}

/// Việc Cần xử lý của giá trị `ref`, kèm các đích mà M2 xác nhận còn được trỏ tới.
pub(crate) struct WikiRefReview<'a> {
    pub scope_id: Uuid,
    pub owner_id: Uuid,
    pub attribute_id: Uuid,
    pub purged_profile_id: Uuid,
    pub referenced_profiles: &'a [Uuid],
}

/// Ghi một việc cho mỗi giá trị trong giao dịch của M2.
/// Giữ ID việc và chỉ mở lại khi stub được ghi trước đó đã hết được tham chiếu.
pub(crate) fn enqueue_wiki_ref_review(
    tx: &Transaction<'_>,
    item: &WikiRefReview<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    let payload =
        json!({"attribute_id": item.attribute_id, "purged_profile_id": item.purged_profile_id});
    tx.execute(
        "INSERT INTO review_queue
             (item_id, scope_id, source_part, item_kind, dedupe_key, target_id, target_kind,
              payload, created_utc_ms)
         VALUES (?1, ?2, 'm02_wiki', 'wiki_ref_purged', ?3, ?4, 'wiki_profile', ?5, ?6)
         ON CONFLICT (source_part, dedupe_key) DO UPDATE
         SET payload = excluded.payload, state = 'open', resolved_utc_ms = NULL,
             closed_by = NULL,
             created_utc_ms = iif(state = 'open', created_utc_ms, excluded.created_utc_ms)
         WHERE review_queue.item_kind = excluded.item_kind
           AND json_extract(review_queue.payload, '$.purged_profile_id')
               IS NOT json_extract(excluded.payload, '$.purged_profile_id')
           AND NOT EXISTS (
             SELECT 1 FROM json_each(?7) AS ref
             WHERE ref.value = json_extract(review_queue.payload, '$.purged_profile_id')
           )",
        params![
            Uuid::new_v4().as_bytes(),
            item.scope_id.as_bytes(),
            format!("ref:{}", item.attribute_id),
            item.owner_id.as_bytes(),
            payload.to_string(),
            now,
            json!(item.referenced_profiles).to_string(),
        ],
    )?;
    Ok(())
}

/// Việc Cần xử lý của một giá trị Wiki trỏ đến hồ sơ ngoài gói.
pub(crate) struct OutsideWikiRefReview {
    pub scope_id: Uuid,
    pub owner_id: Uuid,
    pub attribute_id: Uuid,
    pub outside_profile_id: Uuid,
}

/// Ghi một việc cho mỗi cặp giá trị và đích ngoài gói, trong giao dịch của codec.
pub(crate) fn enqueue_outside_wiki_ref_review(
    tx: &Transaction<'_>,
    item: &OutsideWikiRefReview,
    now: UtcMs,
) -> Result<(), AppError> {
    let payload = json!({
        "attribute_id": item.attribute_id,
        "outside_profile_id": item.outside_profile_id,
    });
    tx.execute(
        "INSERT INTO review_queue
            (item_id, scope_id, source_part, item_kind, dedupe_key, target_id, target_kind,
             payload, created_utc_ms)
         VALUES (?1, ?2, 'm02_wiki', 'wiki_ref_outside_package', ?3, ?4, 'wiki_profile', ?5, ?6)
         ON CONFLICT(source_part, dedupe_key) DO NOTHING",
        params![
            Uuid::new_v4().as_bytes(),
            item.scope_id.as_bytes(),
            format!(
                "wiki_ref_outside_package:{}:{}",
                item.attribute_id, item.outside_profile_id
            ),
            item.owner_id.as_bytes(),
            payload.to_string(),
            now,
        ],
    )?;
    Ok(())
}

/// Đóng việc của các tham chiếu (trường, hồ sơ đích) đã rời trường, hoặc mở lại khi chúng
/// quay về mà đích vẫn hỏng (`returned`), trong giao dịch của codec. Việc của tham chiếu
/// khác giữ nguyên trạng thái.
pub(crate) fn settle_wiki_ref_reviews(
    tx: &Transaction<'_>,
    links: &[(Uuid, Uuid)],
    returned: bool,
    now: UtcMs,
) -> Result<(), AppError> {
    if links.is_empty() {
        return Ok(());
    }
    tx.execute(
        "UPDATE review_queue SET state=CASE WHEN ?3 THEN 'open' WHEN state='open' THEN 'done'
                                       ELSE state END,
             resolved_utc_ms=CASE WHEN ?3 THEN NULL WHEN state='open' THEN ?2
                                  ELSE resolved_utc_ms END,
             closed_by=iif(?3,NULL,'app'), created_utc_ms=iif(?3,?2,created_utc_ms)
         WHERE source_part='m02_wiki' AND iif(?3,state<>'open',closed_by IS NOT 'app')
           AND item_kind IN ('wiki_ref_outside_package', 'wiki_ref_purged')
           AND (json_extract(payload, '$.attribute_id'), CASE item_kind
                   WHEN 'wiki_ref_purged' THEN json_extract(payload, '$.purged_profile_id')
                   ELSE json_extract(payload, '$.outside_profile_id') END)
             IN (SELECT json_extract(value, '$[0]'), json_extract(value, '$[1]')
                 FROM json_each(?1))",
        params![json!(links).to_string(), now, returned],
    )?;
    Ok(())
}

/// Đóng các việc còn mở khi codec đã nạp hồ sơ thật cùng ID trong giao dịch.
pub(crate) fn close_outside_wiki_ref_reviews(
    tx: &Transaction<'_>,
    profile_ids: &[Uuid],
    now: UtcMs,
) -> Result<(), AppError> {
    if profile_ids.is_empty() {
        return Ok(());
    }
    tx.execute(
        "UPDATE review_queue SET state='done', closed_by='app',
             resolved_utc_ms=iif(state='open',?2,resolved_utc_ms)
         WHERE source_part='m02_wiki' AND item_kind='wiki_ref_outside_package'
           AND closed_by IS NOT 'app'
           AND json_extract(payload,'$.outside_profile_id') IN (SELECT value FROM json_each(?1))",
        params![json!(profile_ids).to_string(), now],
    )?;
    Ok(())
}

/// Vì sao mục Dùng chung mà Truyện đang dùng không mở được.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::foundation) enum SharedRefLoss {
    /// Mục không có trong gói lẫn trong kho.
    Missing,
    /// Mục đã dọn: còn dấu `purged_stub`.
    Purged,
}
impl SharedRefLoss {
    fn code(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Purged => "purged",
        }
    }
}

/// Ghi việc `shared_ref_missing` cho cặp Truyện B → đối tượng X trong giao dịch của N1.
///
/// Việc tác giả đã đóng chỉ mở lại khi lý do đổi; mở lại thì giữ `item_id` và xóa mốc đóng cũ. Việc đang
/// mở chỉ đổi lý do. Hàng ghi trước khi có lý do thì lấy `before`, lý do theo trạng thái của đích trong kho
/// trước lượt này. Phạm vi dùng không phải Truyện trả `io.unreadable` và không ghi việc.
pub(in crate::foundation) fn enqueue_shared_ref_missing(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    (object_id, object_kind): (Uuid, &str),
    loss: SharedRefLoss,
    before: SharedRefLoss,
    now: UtcMs,
) -> Result<(), AppError> {
    let is_story: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM scopes WHERE scope_id = ?1 AND scope_kind = 'story')",
        [using_scope_id.as_bytes()],
        |row| row.get(0),
    )?;
    if !is_story {
        return Err(AppError::new("io.unreadable")
            .with_detail("Shared reference using_scope_id must be a story"));
    }
    let payload =
        json!({ "object_id": object_id, "object_kind": object_kind, "reason": loss.code() });
    tx.execute(
        "INSERT INTO review_queue
             (item_id, scope_id, source_part, item_kind, dedupe_key, target_id, target_kind,
              payload, created_utc_ms)
         VALUES (?1, ?2, 'n2', 'shared_ref_missing', ?3, ?2, 'story', ?4, ?5)
         ON CONFLICT (source_part, dedupe_key) DO UPDATE
         SET payload = excluded.payload, state = 'open', resolved_utc_ms = NULL, closed_by = NULL,
             created_utc_ms = iif(state = 'open', created_utc_ms, excluded.created_utc_ms)
         WHERE review_queue.item_kind = excluded.item_kind
           AND (closed_by IS 'app'
                OR coalesce(json_extract(payload, '$.reason'), ?6) <> ?7)",
        params![
            Uuid::new_v4().as_bytes(),
            using_scope_id.as_bytes(),
            format!("shared:{using_scope_id}:{object_id}"),
            payload.to_string(),
            now,
            before.code(),
            loss.code(),
        ],
    )?;
    Ok(())
}

/// Đóng các việc `shared_ref_missing` trỏ tới đối tượng vừa được nối lại thành `present`.
/// Hàng đã đóng giữ nguyên mốc đóng của lần đầu, chỉ ghi thêm là nguyên nhân đã hết.
pub(in crate::foundation) fn resolve_shared_ref_missing(
    tx: &Transaction<'_>,
    object_id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE review_queue
         SET state = 'done', closed_by = 'app',
             resolved_utc_ms = iif(state = 'open', ?2, resolved_utc_ms)
         WHERE source_part = 'n2'
           AND item_kind = 'shared_ref_missing'
           AND closed_by IS NOT 'app'
           AND json_extract(payload, '$.object_id') = ?1",
        params![object_id.to_string(), now],
    )?;
    Ok(())
}

/// Một mốc của dữ kiện không còn trong mạch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub(crate) enum MissingBound {
    Chapter(Uuid),
    Scene(Uuid),
}

/// Điều một việc dời mốc của dữ kiện đã ghi. `missing` trống là việc ghi trước khi có trường này.
pub(crate) struct RecordedShift {
    pub reason: String,
    pub missing: Option<Vec<MissingBound>>,
}

/// Bản ghi của một việc dời mốc. Mỗi loại thuộc một mô-đun, có khóa và payload riêng.
#[derive(Clone, Copy)]
pub(crate) enum ShiftSubject<'a> {
    /// Dữ kiện của M7. `missing` là các mốc đang mất, trống khi chưa biết hết.
    Fact {
        id: Uuid,
        attribute: &'a str,
        missing: Option<&'a [MissingBound]>,
    },
    /// Quan hệ của M3, mỗi quan hệ một việc. `was_gap` nhớ chỗ hở đã báo mà lý do khác đang che,
    /// như khi biên của nó ở Lưu trữ.
    Relation { id: Uuid, was_gap: bool },
}
impl ShiftSubject<'_> {
    fn part(self) -> &'static str {
        match self {
            Self::Fact { .. } => "m07_moc",
            Self::Relation { .. } => "m03_rel",
        }
    }
    fn kind(self) -> &'static str {
        match self {
            Self::Fact { .. } => "moc_shift_impact",
            Self::Relation { .. } => "rel_shift_impact",
        }
    }
    fn key(self) -> String {
        match self {
            Self::Fact { id, .. } => format!("shift:{id}"),
            Self::Relation { id, .. } => format!("rel_shift:{id}"),
        }
    }
    fn payload(self, reason: &str) -> String {
        match self {
            Self::Fact {
                id,
                attribute,
                missing: Some(missing),
            } => {
                json!({"fact_id":id,"attribute_code":attribute,"reason":reason,"missing":missing})
            }
            Self::Fact { id, attribute, .. } => {
                json!({"fact_id":id,"attribute_code":attribute,"reason":reason})
            }
            Self::Relation { id, was_gap: true } => {
                json!({"relation_id":id,"reason":reason,"was_gap":true})
            }
            Self::Relation { id, .. } => json!({"relation_id":id,"reason":reason}),
        }
        .to_string()
    }
}

/// Một việc dời mốc giữ ID suốt các lần mở lại. Mô-đun chủ quyết định lượt nào được mở việc.
pub(crate) struct ShiftReview<'a> {
    pub scope: Uuid,
    pub context: ContextId,
    pub profile: Uuid,
    pub subject: ShiftSubject<'a>,
}

impl ShiftReview<'_> {
    /// Điều việc này đã ghi, khi app chưa thấy nguyên nhân hết.
    pub(crate) fn recorded(&self, tx: &Transaction) -> Result<Option<RecordedShift>, AppError> {
        let row: Option<(String, Option<String>)> = tx
            .prepare_cached(
                "SELECT json_extract(payload,'$.reason'),json_extract(payload,'$.missing')
                 FROM review_queue WHERE source_part=? AND dedupe_key=? AND closed_by IS NOT 'app'",
            )?
            .query_row(params![self.subject.part(), self.subject.key()], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        row.map(|(reason, missing)| {
            let missing = missing
                .map(|text| serde_json::from_str(&text))
                .transpose()
                .map_err(|_| AppError::new("db.integrity").with_detail("Bad missing bounds"))?;
            Ok(RecordedShift { reason, missing })
        })
        .transpose()
    }

    /// Đồng bộ trong giao dịch của bên gọi. Việc tác giả đã đóng giữ nguyên nếu lý do chưa đổi,
    /// việc đang mở mà không có gì đổi thì không ghi. `open` cho phép tạo việc hoặc mở lại việc
    /// đã xong.
    pub(crate) fn sync(
        &self,
        tx: &Transaction,
        reason: Option<&str>,
        now: UtcMs,
        open: bool,
    ) -> Result<(), AppError> {
        let (part, key) = (self.subject.part(), self.subject.key());
        let Some(reason) = reason else {
            tx.execute(
                "UPDATE review_queue SET state='done',closed_by='app',
                     resolved_utc_ms=iif(state='done',resolved_utc_ms,?)
                 WHERE source_part=? AND dedupe_key=? AND closed_by IS NOT 'app'",
                params![now, part, key],
            )?;
            return Ok(());
        };
        let payload = self.subject.payload(reason);
        let changed = tx.execute(
            "UPDATE review_queue SET state='open',resolved_utc_ms=NULL,payload=?1,target_id=?2,
                closed_by=NULL,created_utc_ms=iif(state='open',created_utc_ms,?6)
            WHERE source_part=?7 AND dedupe_key=?3 AND (state IN ('open','dismissed') OR ?4)
            AND NOT (state<>'open' AND closed_by IS NOT 'app'
                     AND json_extract(payload,'$.reason') IS ?5)
            AND NOT (state='open' AND payload IS ?1 AND target_id IS ?2)",
            params![
                payload,
                self.profile.as_bytes(),
                key,
                open,
                reason,
                now,
                part
            ],
        )?;
        // Việc tác giả đã đóng vẫn nhớ đúng mốc đang mất, để biết khi nào nguyên nhân hết.
        if changed == 0 {
            tx.execute(
                "UPDATE review_queue SET payload=?1
                 WHERE source_part=?2 AND dedupe_key=?3 AND state<>'open' AND closed_by IS NOT 'app'
                   AND json_extract(payload,'$.reason') IS ?4
                   AND json_extract(payload,'$.missing') IS NOT json_extract(?1,'$.missing')",
                params![payload, part, key, reason],
            )?;
        }
        if open && changed == 0 {
            tx.execute(
                "INSERT INTO review_queue(item_id,scope_id,context_id,source_part,
                    item_kind,dedupe_key,target_id,target_kind,payload,created_utc_ms)
                SELECT ?1,?2,?3,?4,?5,?6,?7,'wiki_profile',?8,?9
                WHERE NOT EXISTS(SELECT 1 FROM review_queue WHERE source_part=?4 AND dedupe_key=?6)",
                params![
                    Uuid::new_v4().as_bytes(),
                    self.scope.as_bytes(),
                    self.context.to_bytes(),
                    part,
                    self.subject.kind(),
                    key,
                    self.profile.as_bytes(),
                    payload,
                    now
                ],
            )?;
        }
        Ok(())
    }
}

/// Việc dời mốc của một quan hệ mà lý do còn đó, kể cả khi tác giả đã bỏ qua hay đánh dấu xong.
pub(crate) struct RelationReview {
    pub relation: Uuid,
    pub reason: String,
    pub was_gap: bool,
    pub saved: SavedReview,
}
/// Trạng thái của một việc trước khi app đóng nó, để hoàn tác trả lại.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct SavedReview {
    item: Uuid,
    state: String,
    resolved_utc_ms: Option<UtcMs>,
}
impl SavedReview {
    pub(crate) fn is_open(&self) -> bool {
        self.state == "open"
    }
}

/// Các việc mà app chưa thấy lý do hết ở một ngữ cảnh. Việc tác giả đã đánh dấu xong cũng ở đây, để
/// biết khi nào lý do hết rồi trở lại.
pub(crate) fn relation_shift_reviews(
    tx: &Transaction,
    context: ContextId,
) -> Result<Vec<RelationReview>, AppError> {
    let rows = tx
        .prepare_cached(
            "SELECT json_extract(payload,'$.relation_id'),json_extract(payload,'$.reason'),
                    json_extract(payload,'$.was_gap') IS 1,item_id,state,resolved_utc_ms
             FROM review_queue WHERE source_part='m03_rel' AND item_kind='rel_shift_impact'
               AND context_id=? AND closed_by IS NOT 'app'",
        )?
        .query_map([context.to_bytes()], |r| {
            let saved = SavedReview {
                item: Uuid::from_bytes(r.get(3)?),
                state: r.get(4)?,
                resolved_utc_ms: r.get(5)?,
            };
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
                saved,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(id, reason, was_gap, saved)| {
            Ok(RelationReview {
                relation: Uuid::parse_str(&id).map_err(|_| AppError::new("internal.bug"))?,
                reason,
                was_gap,
                saved,
            })
        })
        .collect()
}

/// Giữ lại các việc mà app đã đóng kể từ lúc đọc `reviews`.
pub(crate) fn closed_since(
    tx: &Transaction,
    reviews: Vec<SavedReview>,
) -> Result<Vec<SavedReview>, AppError> {
    let mut q =
        tx.prepare_cached("SELECT 1 FROM review_queue WHERE item_id=? AND closed_by='app'")?;
    let mut closed = vec![];
    for review in reviews {
        if q.exists([review.item.as_bytes()])? {
            closed.push(review);
        }
    }
    Ok(closed)
}

/// Trả việc app đã đóng về trạng thái cũ. Việc đã được mở lại từ đó thì giữ nguyên.
pub(crate) fn reopen_closed(tx: &Transaction, review: &SavedReview) -> Result<(), AppError> {
    tx.execute(
        "UPDATE review_queue SET state=?1,resolved_utc_ms=?2,
             closed_by=iif(?1='open',NULL,'author') WHERE item_id=?3 AND closed_by='app'",
        params![review.state, review.resolved_utc_ms, review.item.as_bytes()],
    )?;
    Ok(())
}

/// Trả ID để hoàn tác đúng việc đã chuyển, kể cả khi tác giả đã đóng.
pub(crate) fn move_shift_review(
    tx: &Transaction,
    subject: ShiftSubject,
    from: Uuid,
    to: Uuid,
) -> Result<Option<Uuid>, AppError> {
    use rusqlite::OptionalExtension;
    Ok(tx
        .query_row(
            "UPDATE review_queue SET target_id=?
         WHERE source_part=? AND dedupe_key=? AND target_id=?
           AND state IN ('open','dismissed') RETURNING item_id",
            params![
                to.as_bytes(),
                subject.part(),
                subject.key(),
                from.as_bytes()
            ],
            |r| r.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}
/// Trả việc mà lượt gộp đã chuyển về hồ sơ cũ.
pub(crate) fn restore_shift_review(
    tx: &Transaction,
    item: Uuid,
    profile: Uuid,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE review_queue SET target_id=? WHERE item_id=?
           AND item_kind IN ('moc_shift_impact','rel_shift_impact')",
        params![profile.as_bytes(), item.as_bytes()],
    )?;
    Ok(())
}

/// Đóng việc gắn lại sau khi M4 đã kiểm hết các Phần chung neo trong lô.
/// Giữ ID và lịch sử. Lỗi ghi trả về giao dịch nhập để quay lui.
pub(crate) fn close_anchor_relink(
    tx: &Transaction<'_>,
    anchor: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE review_queue SET state='done',resolved_utc_ms=?2,closed_by='app'
         WHERE source_part='m04_tl' AND item_kind='anchor_relink' AND dedupe_key=?1 AND state='open'",
        params![format!("anchor:{anchor}"), now],
    )?;
    Ok(())
}

/// Giữ một việc mở cho neo, chỉ đổi đích và căn cứ sau khi M4 hòa giải
/// toàn bộ Phần. Trả lỗi ghi để giao dịch nhập quay lui.
pub(crate) fn retain_anchor_relink(
    tx: &Transaction<'_>,
    anchor: Uuid,
    scene: Uuid,
    parts: &serde_json::Value,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE review_queue SET target_id=?2,payload=?3
         WHERE source_part='m04_tl' AND item_kind='anchor_relink' AND dedupe_key=?1 AND state='open'",
        params![
            format!("anchor:{anchor}"),
            scene.as_bytes(),
            parts.to_string()
        ],
    )?;
    Ok(())
}

/// Đồng bộ một việc của M6 trong giao dịch đã đổi lượt. Chỉ N2 ghi hàng đợi.
pub(crate) struct TurnReview<'a> {
    pub scope: Uuid,
    pub context: ContextId,
    pub proposition: Uuid,
    pub turn: Uuid,
    pub code: &'a str,
    pub visible: bool,
    pub enabled: bool,
}

/// Giữ ID qua các lần mở. Tác giả đóng thì có hiệu lực đến khi mã đổi, kể cả qua none.
/// Ẩn lượt hay Lưu trữ mệnh đề chưa làm hết nguyên nhân nên chỉ đóng việc đang mở.
pub(crate) fn sync_turn_review(
    tx: &Transaction<'_>,
    item: TurnReview<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    let key = format!("turn:{}", item.turn);
    let close = !item.visible || item.code == "none";
    // Khi M6 tắt, việc mở vẫn phải mang đúng lý do để lần bỏ qua sau đó
    // chỉ có hiệu lực với mã hiện tại. Không tạo hay mở lại việc.
    if !item.enabled && !close {
        tx.prepare_cached(
            "UPDATE review_queue SET payload=json_set(payload,'$.orphan_code',?2)
             WHERE source_part='m06_prop' AND item_kind='turn_orphaned' AND dedupe_key=?1
               AND state='open' AND json_extract(payload,'$.orphan_code') IS NOT ?2",
        )?
        .execute(params![&key, item.code])?;
    }
    if close || !item.enabled {
        tx.prepare_cached(
            "UPDATE review_queue SET state='done', closed_by='app',
                 resolved_utc_ms=iif(state='done',resolved_utc_ms,?2)
             WHERE source_part='m06_prop' AND item_kind='turn_orphaned' AND dedupe_key=?1
             AND ((state='open' AND ?3)
                  OR (state<>'open' AND closed_by IS NOT 'app'
                      AND json_extract(payload,'$.orphan_code') IS NOT ?4))",
        )?
        .execute(params![key, now, close, item.code])?;
        return Ok(());
    }
    let payload = json!({"turn_id": item.turn, "orphan_code": item.code});
    tx.prepare_cached(
        "INSERT INTO review_queue(item_id, scope_id, context_id, source_part, item_kind,
                                  dedupe_key, target_id, target_kind, payload, created_utc_ms)
         VALUES(?1, ?2, ?3, 'm06_prop', 'turn_orphaned', ?4, ?5, 'prop_proposition', ?6, ?7)
         ON CONFLICT(source_part,dedupe_key) DO UPDATE
         SET state='open', resolved_utc_ms=NULL, payload=excluded.payload, closed_by=NULL,
             created_utc_ms=iif(state='open',created_utc_ms,excluded.created_utc_ms)
         WHERE review_queue.closed_by='app'
            OR json_extract(review_queue.payload,'$.orphan_code') IS NOT ?8",
    )?
    .execute(params![
        Uuid::new_v4().as_bytes(),
        item.scope.as_bytes(),
        item.context.to_bytes(),
        key,
        item.proposition.as_bytes(),
        payload.to_string(),
        now,
        item.code
    ])?;
    Ok(())
}

/// Phần giờ còn thiếu của một cảnh có vị trí trong mạch kể. `missing` là `start` hoặc `end`,
/// trống khi cảnh đủ giờ hoặc chưa cần giờ.
pub(crate) struct SceneTimeReview {
    pub scene: Uuid,
    pub missing: Option<&'static str>,
}

/// Đồng bộ mọi việc thiếu giờ của một ngữ cảnh theo khuôn `sync_turn_review`, chỉ ghi hàng thật
/// sự đổi. Cảnh vắng trong `reviews` (Lưu trữ, mất vị trí) thì việc mở tự đóng, việc tác giả
/// đã đóng giữ nguyên để lần khôi phục không nhắc lại.
pub(crate) fn sync_scene_time_reviews(
    tx: &Transaction<'_>,
    scope: Uuid,
    context: ContextId,
    reviews: &[SceneTimeReview],
    now: UtcMs,
) -> Result<(), AppError> {
    struct Saved {
        open: bool,
        by_app: bool,
        missing: Option<String>,
    }
    let mut saved = tx
        .prepare_cached(
            "SELECT target_id, state='open', closed_by IS 'app', json_extract(payload,'$.missing')
             FROM review_queue
             WHERE source_part='m05_cal' AND item_kind='scene_missing_time' AND context_id=?1
               AND target_id IS NOT NULL",
        )?
        .query_map([context.to_bytes()], |r| {
            Ok((
                Uuid::from_bytes(r.get(0)?),
                Saved {
                    open: r.get(1)?,
                    by_app: r.get(2)?,
                    missing: r.get(3)?,
                },
            ))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;
    let close = |scene: Uuid| {
        tx.prepare_cached(
            "UPDATE review_queue SET state='done', closed_by='app',
                 resolved_utc_ms=iif(state='done',resolved_utc_ms,?2)
             WHERE source_part='m05_cal' AND dedupe_key=?1",
        )?
        .execute(params![format!("scene:{scene}"), now])
    };
    for item in reviews {
        let old = saved.remove(&item.scene);
        let Some(missing) = item.missing else {
            // Đủ giờ thì dấu của tác giả cũng hết hiệu lực, thiếu lại sau này là việc mới.
            if old.is_some_and(|old| !old.by_app) {
                close(item.scene)?;
            }
            continue;
        };
        if old.is_some_and(|old| !old.by_app && old.missing.as_deref() == Some(missing)) {
            continue;
        }
        tx.prepare_cached(
            "INSERT INTO review_queue(item_id, scope_id, context_id, source_part, item_kind,
                                      dedupe_key, target_id, target_kind, payload, created_utc_ms)
             VALUES(?1, ?2, ?3, 'm05_cal', 'scene_missing_time', ?4, ?5, 'tl_scene', ?6, ?7)
             ON CONFLICT(source_part,dedupe_key) DO UPDATE
             SET state='open', resolved_utc_ms=NULL, payload=excluded.payload, closed_by=NULL,
                 created_utc_ms=iif(state='open',created_utc_ms,excluded.created_utc_ms)",
        )?
        .execute(params![
            Uuid::new_v4().as_bytes(),
            scope.as_bytes(),
            context.to_bytes(),
            format!("scene:{}", item.scene),
            item.scene.as_bytes(),
            json!({"missing": missing}).to_string(),
            now,
        ])?;
    }
    for (scene, old) in saved {
        if old.open {
            close(scene)?;
        }
    }
    Ok(())
}

/// Đóng các việc đang mở khi Lưu trữ mệnh đề, giữ các việc tác giả đã đóng.
pub(crate) fn close_turn_reviews(
    tx: &Transaction<'_>,
    ctx: ContextId,
    id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE review_queue SET state='done', closed_by='app', resolved_utc_ms=?3
 WHERE source_part='m06_prop'
 AND item_kind='turn_orphaned' AND context_id=?1 AND target_id=?2 AND state='open'",
        params![ctx.to_bytes(), id.as_bytes(), now],
    )?;
    Ok(())
}

/// Một hồ sơ tác giả để sau trong một Chương.
pub(crate) struct WikiCandidateReview {
    pub scope_id: Uuid,
    pub context_id: ContextId,
    pub chapter_id: Uuid,
    /// Hồ sơ hiện hành sau gộp.
    pub profile_id: Uuid,
    /// Hồ sơ lúc tác giả bấm, khác `profile_id` khi nó đã gộp đi.
    pub marked: Vec<Uuid>,
    /// Tác giả vừa bấm «Để sau» trong lượt này.
    pub asked: bool,
}

/// Đưa việc `wiki_candidate` của hồ sơ về đúng tập M2 đang giữ dấu, trong giao dịch của M2.
/// Việc tác giả đã đóng giữ nguyên, kể cả khi hồ sơ gộp sang hồ sơ khác, đến khi họ bấm lại.
/// Việc không gắn hồ sơ (P-E48) không thuộc hàm này.
pub(crate) fn sync_wiki_candidates<'a>(
    tx: &Transaction<'_>,
    wanted: impl IntoIterator<Item = &'a WikiCandidateReview>,
    now: UtcMs,
) -> Result<(), AppError> {
    // true: đang mở. false: tác giả đã đóng. Việc app đã đóng thì mở lại như việc mới.
    let saved: HashMap<String, Option<bool>> = tx
        .prepare_cached(
            "SELECT dedupe_key, CASE WHEN state = 'open' THEN 1 WHEN closed_by IS NOT 'app' THEN 0 END
             FROM review_queue
             WHERE source_part = 'm02_wiki' AND item_kind = 'wiki_candidate'
               AND json_extract(payload, '$.profile_id') IS NOT NULL",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let mut open: std::collections::HashSet<_> = saved
        .iter()
        .filter(|(_, state)| **state == Some(true))
        .map(|(key, _)| key.clone())
        .collect();
    for item in wanted {
        let key_of = |profile| format!("cand:{profile}:{}", item.chapter_id);
        let key = key_of(item.profile_id);
        if open.remove(&key) {
            continue;
        }
        let state = |key: &str| saved.get(key).copied().flatten();
        let closed_by_author = match saved.get(&key) {
            Some(state) => *state == Some(false),
            None => item
                .marked
                .iter()
                .all(|profile| state(&key_of(*profile)) == Some(false)),
        };
        if closed_by_author && !item.asked {
            continue;
        }
        tx.prepare_cached(
            "INSERT INTO review_queue(item_id, scope_id, context_id, source_part, item_kind,
                                      dedupe_key, target_id, target_kind, payload, created_utc_ms)
             VALUES(?1, ?2, ?3, 'm02_wiki', 'wiki_candidate', ?4, ?5, 'chapter', ?6, ?7)
             ON CONFLICT(source_part, dedupe_key) DO UPDATE
             SET state = 'open', resolved_utc_ms = NULL, closed_by = NULL,
                 payload = excluded.payload, created_utc_ms = excluded.created_utc_ms",
        )?
        .execute(params![
            Uuid::new_v4().as_bytes(),
            item.scope_id.as_bytes(),
            item.context_id.to_bytes(),
            key,
            item.chapter_id.as_bytes(),
            json!({"profile_id": item.profile_id}).to_string(),
            now,
        ])?;
    }
    for key in open {
        tx.prepare_cached(
            "UPDATE review_queue SET state = 'done', closed_by = 'app', resolved_utc_ms = ?2
             WHERE source_part = 'm02_wiki' AND dedupe_key = ?1",
        )?
        .execute(params![key, now])?;
    }
    Ok(())
}
