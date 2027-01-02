//! Xem trước gộp hồ sơ và danh sách lượt gộp. Chỉ đọc.
use super::*;
use crate::{
    contracts::profile_merge::{MergeCounts, MergeSurvey},
    foundation::n5_search::fold_accents,
    modules::m02_wiki::{available_wiki_features, read_model::read_other_names},
};
use std::collections::BTreeSet;
use ts_rs::TS;

/// Lý do hai hồ sơ không gộp được, cũng là `reason` trong `detail` của `conflict.state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeBlock")]
#[serde(rename_all = "snake_case")]
pub enum MergeBlock {
    /// Khác phạm vi sở hữu.
    OtherScope,
    /// Một hồ sơ đang ở Lưu trữ.
    Archived,
    /// Cả hai đều có loại mà không có loại nào chung.
    OtherType,
}

impl MergeBlock {
    pub(super) fn error(self) -> AppError {
        state_conflict(&json!({ "reason": self }).to_string())
    }
}

/// Phần của kết quả gộp đọc được trước khi gộp. Nằm trong nhật ký để gửi lại trả y như cũ.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeTotals {
    pub counts: MergeCounts,
    /// Tính năng đang tắt ở phạm vi của hồ sơ mà vẫn có chỗ dùng trong `counts`, theo mã.
    pub off_features: Vec<String>,
}

/// Tổng của một bên, để chọn hồ sơ giữ lại.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WikiMergeSide")]
pub struct MergeSide {
    /// Số giá trị trường của hồ sơ.
    pub fields: u32,
    /// Số chỗ dùng sẽ chuyển nếu hồ sơ này là bên bị gộp, không tính bài viết và hàng ở Lưu trữ.
    pub links: u32,
}

/// Kết quả xem trước.
#[derive(Debug, PartialEq)]
pub struct MergePreview {
    /// Gửi lại nguyên vẹn khi gộp.
    pub stamp: String,
    pub totals: MergeTotals,
    pub block: Option<MergeBlock>,
    pub source: MergeSide,
    pub destination: MergeSide,
    /// Số giá trị của hồ sơ nguồn ở các trường hai bên ghi khác nhau, chờ tác giả chọn.
    pub fields_left: u32,
    /// Trống khi không gộp được.
    pub added: Vec<MergeAddition>,
    /// Trống khi không gộp được.
    pub conflicts: Vec<MergeConflict>,
    pub hidden_bodies: Vec<HiddenBodies>,
    /// Không quan hệ đang dùng nào nối hai hồ sơ.
    pub unrelated: bool,
    /// Tên và bí danh hai bên không chung từ nào sau khi bỏ dấu.
    pub no_shared_word: bool,
}

/// Một lượt gộp chưa hoàn tác.
#[derive(Debug, PartialEq, Eq)]
pub struct MergeEntry {
    pub merge_id: Uuid,
    pub source: Uuid,
    /// Trống khi hồ sơ nguồn đã xóa vĩnh viễn.
    pub source_title: Option<String>,
    pub merged_utc_ms: UtcMs,
    /// Không có lượt nào chặn, hai hồ sơ đang dùng và chưa trường đã chuyển nào bị thay.
    /// Dữ liệu mô-đun khác đã đổi thì chỉ biết khi hoàn tác.
    pub can_undo: bool,
    /// Lượt phải hoàn tác trước.
    pub blocked_by: Option<Uuid>,
}

/// Lượt phải gỡ trước lượt `m`: lượt đã đưa hồ sơ đích đi tiếp, rồi tới lượt mới nhất vào cùng đích.
/// `merge_id` phân thứ tự cho nhật ký cũ có mốc trùng nhau.
const BLOCKER: &str = "coalesce(
    (SELECT r.merge_id FROM wiki_redirects r WHERE r.from_profile_id = m.kept_profile_id),
    (SELECT nullif(l.merge_id, m.merge_id) FROM wiki_merges l
     WHERE l.kept_profile_id = m.kept_profile_id AND l.undone_utc_ms IS NULL
     ORDER BY l.merged_utc_ms DESC, l.merge_id DESC LIMIT 1))";

/// Liên kết đã xác nhận còn chỗ đứng của hồ sơ và mọi hồ sơ đã gộp vào nó.
/// Chọn quyết định mới nhất trước khi lọc, như `linked_profiles` của wiki.v1.
const TEXT_PLACES: &str = "WITH RECURSIVE merged(id) AS (
      SELECT ?1 UNION
      SELECT r.from_profile_id FROM merged JOIN wiki_redirects r ON r.to_profile_id = merged.id
    )
    SELECT anchor.anchor_id
    FROM merged JOIN wiki_text_links link ON link.profile_id = merged.id
    JOIN text_anchors anchor ON anchor.anchor_id = link.anchor_id
    JOIN anchor_revisions current ON current.anchor_id = anchor.anchor_id
      AND current.binding_no = anchor.current_binding_no
    WHERE link.confirm_code = 'confirmed' AND current.attachment_code <> 'lost'
      AND link.binding_no = (
        SELECT decision.binding_no FROM wiki_text_links decision
        WHERE decision.anchor_id = anchor.anchor_id AND decision.context_id = anchor.context_id
          AND decision.binding_no <= anchor.current_binding_no
        ORDER BY decision.binding_no DESC LIMIT 1
      )
    ORDER BY anchor.anchor_id";

pub(super) fn blocker(conn: &Connection, merge_id: Uuid) -> Result<Option<Uuid>, AppError> {
    let id: Option<[u8; 16]> = conn.query_row(
        &format!("SELECT {BLOCKER} FROM wiki_merges m WHERE m.merge_id = ?1"),
        [merge_id.as_bytes()],
        |row| row.get(0),
    )?;
    Ok(id.map(Uuid::from_bytes))
}

/// Đếm chỗ dùng của `source` và lập dấu của cả hai hồ sơ.
fn survey(
    tx: &Transaction<'_>,
    source: Uuid,
    destination: Uuid,
    destination_types: Vec<String>,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<(MergeCounts, String, Vec<HiddenBodies>), AppError> {
    let mut survey = MergeSurvey::default();
    survey.destination_types = destination_types;
    let pair = params![source.as_bytes(), destination.as_bytes()];
    for sql in [
        // Không lấy `updated_utc_ms`: sửa chữ trong bài cũng đổi nó.
        "SELECT p.profile_id, p.title, p.summary, p.cover_asset_id, o.owner_scope_id, o.lifecycle,
                o.presence
         FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
         WHERE p.profile_id IN (?1, ?2) ORDER BY 1",
        "SELECT * FROM wiki_profile_types WHERE profile_id IN (?1, ?2) ORDER BY profile_id, type_code",
        "SELECT * FROM wiki_names WHERE profile_id IN (?1, ?2) ORDER BY name_id",
        "SELECT attribute_id, profile_id, section_code, attribute_code, value, position
         FROM wiki_attributes WHERE profile_id IN (?1, ?2) ORDER BY 1",
        // Tên và cờ «nhiều điều» của trường quyết định trường nào phải hỏi.
        "SELECT d.scope_id, d.attribute_code, d.name, d.value_kind, d.many
         FROM wiki_attribute_defs d WHERE EXISTS (
           SELECT 1 FROM wiki_attributes a JOIN objects o ON o.object_id = a.profile_id
           WHERE a.profile_id IN (?1, ?2) AND a.attribute_code = d.attribute_code
             AND o.owner_scope_id = d.scope_id)
         ORDER BY 1, 2",
        "SELECT * FROM wiki_tag_links WHERE profile_id IN (?1, ?2) ORDER BY profile_id, tag_id",
        "SELECT * FROM wiki_placements WHERE profile_id IN (?1, ?2) ORDER BY profile_id, context_id",
        "SELECT profile_id, section_code, name, parent_section_code, hidden, body_doc_id
         FROM wiki_sections
         WHERE profile_id IN (?1, ?2) ORDER BY 1, 2",
        "SELECT * FROM wiki_redirects
         WHERE from_profile_id IN (?1, ?2) OR to_profile_id IN (?1, ?2) ORDER BY from_profile_id",
        "SELECT target_id, attribute_id, position FROM wiki_attribute_refs
         WHERE target_id IN (?1, ?2) ORDER BY 1, 2, 3",
    ] {
        survey.stamp_rows(tx, sql, pair)?;
    }
    survey.counts.text_places = survey.stamp_rows(tx, TEXT_PLACES, [source.as_bytes()])?;
    survey.stamp_rows(tx, TEXT_PLACES, [destination.as_bytes()])?;
    survey.counts.referring_fields = tx.query_row(
        &format!(
            "SELECT count(DISTINCT r.attribute_id)
             FROM wiki_attribute_refs r JOIN wiki_attributes a ON a.attribute_id = r.attribute_id
             WHERE r.target_id = ?1 AND r.target_kind = ?2 AND a.profile_id <> ?1 AND {NOT_COPIED}"
        ),
        params![source.as_bytes(), PROFILE_KIND],
        |row| row.get(0),
    )?;
    let (scope, _) = profile_state(tx, source)?;
    let (bodies, hidden) = covered_bodies(tx, scope, source, destination)?;
    survey.counts.bodies = bodies;
    survey.counts.bodies_into_hidden = hidden.iter().map(|item| item.count).sum();
    for hook in hooks {
        hook.survey(tx, source, destination, &mut survey)?;
    }
    let duplicates = std::mem::take(&mut survey.duplicates);
    if !duplicates.is_empty() {
        for hook in hooks {
            hook.survey_relations(tx, &duplicates, &mut survey)?;
        }
    }
    let (counts, stamp) = survey.finish()?;
    Ok((counts, stamp, hidden))
}

/// Hồ sơ đã có dữ liệu khác trỏ tới: bản văn, trường, ý đã đưa vào, hồ sơ gộp vào, quan hệ, cấp
/// bậc, kỹ năng, dữ kiện hay mệnh đề. Đếm như xem trước gộp, với một đích không tồn tại nên không hàng nào bị coi là trùng.
pub(in crate::modules::m02_wiki) fn has_incoming_uses(
    tx: &Transaction<'_>,
    profile: Uuid,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<bool, AppError> {
    let kept_here: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM wiki_redirects WHERE to_profile_id = ?1)
             OR EXISTS (SELECT 1 FROM wiki_adoptions WHERE profile_id = ?1)",
        [profile.as_bytes()],
        |row| row.get(0),
    )?;
    let (counts, ..) = survey(tx, profile, Uuid::nil(), Vec::new(), hooks)?;
    Ok(kept_here
        || [
            counts.active_relations,
            counts.archived_relations,
            counts.rank_holdings,
            counts.learned_skills,
            counts.propositions,
            counts.facts,
            counts.text_places,
            counts.referring_fields,
        ]
        .iter()
        .any(|count| *count > 0))
}

fn totals(conn: &Connection, scope: Uuid, counts: MergeCounts) -> Result<MergeTotals, AppError> {
    let features = available_wiki_features(conn, scope)?;
    let relations = counts.active_relations + counts.archived_relations;
    let off_features = [
        ("wiki.rel", relations),
        ("wiki.stat", counts.rank_holdings + counts.learned_skills),
        ("wiki.prop", counts.propositions),
        ("wiki.time", counts.facts),
    ]
    .into_iter()
    .filter(|(key, count)| *count > 0 && !features.get(*key).is_some_and(|f| f.value))
    .map(|(key, _)| key.to_owned())
    .collect();
    Ok(MergeTotals {
        counts,
        off_features,
    })
}

/// Lý do đầu tiên không cho gộp. Hồ sơ không có trả `notfound.object`; hồ sơ đã gộp đi hoặc đã
/// xóa vĩnh viễn trả `conflict.state`.
fn block(
    conn: &Connection,
    source: Uuid,
    destination: Uuid,
) -> Result<Option<MergeBlock>, AppError> {
    let mut scopes = [Uuid::nil(); 2];
    let mut archived = false;
    for (slot, id) in scopes.iter_mut().zip([source, destination]) {
        let (scope, lifecycle) = profile_state(conn, id)?;
        *slot = scope;
        match lifecycle.as_str() {
            "active" => {}
            "archived" => archived = true,
            _ => return Err(state_conflict("Wiki profile is not active")),
        }
        if conn
            .prepare("SELECT 1 FROM wiki_redirects WHERE from_profile_id = ?1")?
            .exists([id.as_bytes()])?
        {
            return Err(state_conflict("Wiki profile already redirects"));
        }
    }
    if scopes[0] != scopes[1] {
        return Ok(Some(MergeBlock::OtherScope));
    }
    if archived {
        return Ok(Some(MergeBlock::Archived));
    }
    let other_type: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM wiki_profile_types WHERE profile_id = ?1)
            AND EXISTS (SELECT 1 FROM wiki_profile_types WHERE profile_id = ?2)
            AND NOT EXISTS (SELECT 1 FROM wiki_profile_types a JOIN wiki_profile_types b
                            USING (type_code) WHERE a.profile_id = ?1 AND b.profile_id = ?2)",
        params![source.as_bytes(), destination.as_bytes()],
        |row| row.get(0),
    )?;
    if other_type {
        return Ok(Some(MergeBlock::OtherType));
    }
    Ok(None)
}

/// Kiểm trong giao dịch gộp, trước khi ghi hàng nào. Dấu đi trước lý do chặn: hồ sơ vừa đổi sau
/// lúc xem trước thì tác giả phải xem lại, không chỉ nhận lý do mới.
pub(super) fn check(
    tx: &Transaction<'_>,
    source: Uuid,
    destination: Uuid,
    stamp: Option<&str>,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<(Uuid, MergeTotals, Plan), AppError> {
    let (scope, _) = profile_state(tx, source)?;
    profile_state(tx, destination)?;
    let plan = Plan::read(tx, scope, source, destination)?;
    let types = plan.merged_types(tx, destination)?;
    let (counts, current, _) = survey(tx, source, destination, types, hooks)?;
    if stamp.is_some_and(|seen| seen != current) {
        return Err(AppError::new("conflict.stale").with_detail("Wiki profiles changed"));
    }
    if let Some(block) = block(tx, source, destination)? {
        return Err(block.error());
    }
    Ok((scope, totals(tx, scope, counts)?, plan))
}

/// Đọc trong một ảnh chụp, không ghi gì. Hai hồ sơ là một trả `input.invalid`; hồ sơ không có trả
/// `notfound.object`; hồ sơ đã gộp đi trả `conflict.state`; Wiki tắt trả `module.off`.
/// Không gộp được vì lý do khác thì vẫn trả số, kèm lý do.
pub fn preview_merge(
    vault: &Vault,
    source: Uuid,
    destination: Uuid,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<MergePreview, AppError> {
    if source == destination {
        return Err(invalid("destination"));
    }
    vault.read_transaction(DbFile::Workspace, |tx| {
        let (scope, _) = profile_state(tx, source)?;
        let block = block(tx, source, destination)?;
        require_wiki_enabled(tx, scope)?;
        let plan = Plan::read(tx, scope, source, destination)?;
        // Hai bên có chung một tập loại sau khi gộp, dù giữ bên nào.
        let types = plan.merged_types(tx, destination)?;
        let (counts, stamp, hidden_bodies) = survey(tx, source, destination, types.clone(), hooks)?;
        // Bên giữ lại đếm bằng đúng luật đó, như khi tác giả đổi bên.
        let (reverse, ..) = survey(tx, destination, source, types, hooks)?;
        let (added, conflicts) = match block {
            Some(_) => Default::default(),
            None => plan.describe((source, destination)),
        };
        let side = |id: Uuid, counts: &MergeCounts| -> Result<_, AppError> {
            let fields = tx.query_row(
                "SELECT count(*) FROM wiki_attributes WHERE profile_id = ?1",
                [id.as_bytes()],
                |row| row.get(0),
            )?;
            let links = counts.active_relations
                + counts.rank_holdings
                + counts.learned_skills
                + counts.propositions
                + counts.facts
                + counts.text_places
                + counts.referring_fields;
            Ok(MergeSide { fields, links })
        };
        Ok(MergePreview {
            stamp,
            block,
            fields_left: conflicts.iter().map(MergeConflict::source_values).sum(),
            added,
            conflicts,
            hidden_bodies,
            source: side(source, &counts)?,
            destination: side(destination, &reverse)?,
            unrelated: counts.self_relations == 0,
            no_shared_word: name_words(tx, source)?.is_disjoint(&name_words(tx, destination)?),
            totals: totals(tx, scope, counts)?,
        })
    })
}

/// Các từ trong tên và mọi tên khác của hồ sơ, bỏ dấu như Tìm kiếm.
fn name_words(conn: &Connection, id: Uuid) -> Result<BTreeSet<String>, AppError> {
    let mut names: Vec<String> = conn
        .prepare("SELECT title FROM wiki_profiles WHERE profile_id = ?1")?
        .query_map([id.as_bytes()], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let others = read_other_names(conn, &[id])?.remove(&id);
    names.extend(others.into_iter().flatten().map(|name| name.text));
    Ok(names
        .iter()
        .flat_map(|name| {
            fold_accents(name)
                .split(|c: char| !c.is_alphanumeric())
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect())
}

/// Các lượt chưa hoàn tác đã đưa hồ sơ khác vào hồ sơ này, mới nhất trước, gồm cả lượt vào những
/// hồ sơ đã gộp tiếp vào nó. Hỏi bằng ID đã gộp đi thì trả theo hồ sơ hiện hành.
pub fn list_merges(vault: &Vault, profile_id: Uuid) -> Result<Vec<MergeEntry>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let kept = resolve_profile_in(conn, profile_id)?;
        profile_state(conn, kept)?;
        let mut query = conn.prepare(&format!(
            "WITH RECURSIVE kept(id) AS (
               SELECT ?1 UNION
               SELECT r.from_profile_id FROM kept JOIN wiki_redirects r ON r.to_profile_id = kept.id
             ), entries AS (
               SELECT m.merge_id, m.merged_profile_id, m.kept_profile_id, m.merged_utc_ms,
                 m.moved_links, json_extract(m.moved_links, '$.replaced_attribute') IS NULL AS untouched,
                 {BLOCKER} AS blocker
               FROM kept JOIN wiki_merges m ON m.kept_profile_id = kept.id
               WHERE m.undone_utc_ms IS NULL
             )
             SELECT e.merge_id, e.merged_profile_id, p.title, e.merged_utc_ms, e.blocker,
               e.untouched AND p.title IS NOT NULL
                 AND s.lifecycle = 'active' AND s.presence = 'present'
                 AND d.lifecycle = 'active' AND d.presence = 'present',
               e.kept_profile_id, d.owner_scope_id, e.moved_links
             FROM entries e
             JOIN objects s ON s.object_id = e.merged_profile_id
             JOIN objects d ON d.object_id = e.kept_profile_id
             LEFT JOIN wiki_profiles p ON p.profile_id = e.merged_profile_id
               AND s.lifecycle <> 'purged_stub'
             ORDER BY e.merged_utc_ms DESC, e.merge_id DESC"
        ))?;
        let mut rows = query.query([kept.as_bytes()])?;
        let mut entries = Vec::new();
        while let Some(row) = rows.next()? {
            let blocked_by = row.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes);
            let pair = Pair {
                merge_id: Uuid::from_bytes(row.get(0)?),
                source: Uuid::from_bytes(row.get(1)?),
                destination: Uuid::from_bytes(row.get(6)?),
                scope: Uuid::from_bytes(row.get(7)?),
            };
            let can_undo = blocked_by.is_none()
                && row.get(5)?
                && pair.unchanged(conn, &decode(&row.get::<_, String>(8)?)?.profile)?;
            entries.push(MergeEntry {
                merge_id: pair.merge_id,
                source: pair.source,
                source_title: row.get(2)?,
                merged_utc_ms: row.get(3)?,
                can_undo,
                blocked_by,
            });
        }
        Ok(entries)
    })
}
