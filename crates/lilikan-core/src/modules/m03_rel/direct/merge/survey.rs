//! Đọc trước một lượt gộp của M3. `merge` dùng chung luật tìm quan hệ tự trỏ và trùng ở đây.
use super::*;
use crate::contracts::profile_merge::MergeSurvey;

/// Ngữ cảnh và ID của quan hệ. Cùng một ID có thể nằm ở nhiều nhánh.
type Key = (Uuid, Uuid);

/// Quan hệ đang dùng của nguồn sẽ vào Lưu trữ.
#[derive(Default)]
pub(super) struct Folded {
    /// Quan hệ nối thẳng hai hồ sơ.
    pub loops: BTreeSet<Key>,
    pub duplicates: Vec<RelationDuplicate>,
}

struct Edge {
    key: Key,
    type_id: Uuid,
    source: Uuid,
    target: Uuid,
    directed: bool,
    spans: Vec<Span>,
}

/// Tính trên ảnh trước khi ghi, theo thứ tự `merge` xử lý. Hàng của đích được giữ trước hàng của
/// nguồn; hàng đã vào Lưu trữ ở bước trước không còn là chỗ để giữ.
pub(super) fn fold(tx: &Transaction, source: Uuid, destination: Uuid) -> Result<Folded, AppError> {
    let edges = active_edges(tx, source, destination)?;
    let touches = |edge: &Edge| edge.source == source || edge.target == source;
    let moved: BTreeSet<Uuid> = edges
        .iter()
        .filter(|e| touches(e))
        .map(|e| e.key.1)
        .collect();
    let after = |edge: &Edge| {
        let end = |id| if id == source { destination } else { id };
        (end(edge.source), end(edge.target))
    };
    let mut groups = BTreeMap::<_, Vec<usize>>::new();
    for (index, edge) in edges.iter().enumerate() {
        let (a, b) = after(edge);
        groups
            .entry((edge.key.0, edge.type_id, a.min(b), a.max(b)))
            .or_default()
            .push(index);
    }
    let mut folded = Folded::default();
    let mut archived = BTreeSet::new();
    for (index, edge) in edges.iter().enumerate().filter(|(_, e)| touches(e)) {
        let (a, b) = after(edge);
        if a == b {
            folded.loops.insert(edge.key);
            archived.insert(edge.key.1);
            continue;
        }
        let mut fallback = None;
        let mut kept = None;
        for &other in &groups[&(edge.key.0, edge.type_id, a.min(b), a.max(b))] {
            let row = &edges[other];
            // Hàng của nguồn đứng sau chưa chuyển đầu nên chưa trùng với ai.
            if other == index
                || (touches(row) && other > index)
                || archived.contains(&row.key.1)
                || (edge.directed && after(row) != (a, b))
                || !same_periods(&edge.spans, &row.spans)
            {
                continue;
            }
            if !moved.contains(&row.key.1) {
                kept = Some(row.key.1);
                break;
            }
            fallback.get_or_insert(row.key.1);
        }
        if let Some(kept) = kept.or(fallback) {
            folded.duplicates.push(RelationDuplicate {
                context: edge.key.0,
                archived: edge.key.1,
                kept,
            });
            archived.insert(edge.key.1);
        }
    }
    Ok(folded)
}

/// Mọi quan hệ đang dùng của hai hồ sơ kèm khoảng, đọc bằng hai câu.
fn active_edges(tx: &Transaction, a: Uuid, b: Uuid) -> Result<Vec<Edge>, AppError> {
    let ends = params![a.as_bytes(), b.as_bytes()];
    let mut spans = BTreeMap::<Key, Vec<Span>>::new();
    let mut query = tx.prepare(
        "SELECT s.relation_id, s.span_id, s.start_mode, s.start_chapter_id, s.start_scene_id,
                s.start_world_min, s.end_mode, s.end_chapter_id, s.end_scene_id, s.end_world_min,
                s.note, s.before_story, s.context_id
         FROM rel_relations r JOIN rel_spans s USING (context_id, relation_id)
         WHERE r.source_id IN (?1, ?2) OR r.target_id IN (?1, ?2)",
    )?;
    for row in query.query_map(ends, |row| {
        Ok(((uuid(row, 12)?, uuid(row, 0)?), data::read_span(row)?))
    })? {
        let (key, span) = row?;
        spans.entry(key).or_default().push(span);
    }
    let mut query = tx.prepare(
        "SELECT r.context_id, r.relation_id, r.type_id, r.source_id, r.target_id, t.directed
         FROM rel_relations r JOIN objects o ON o.object_id = r.relation_id
         JOIN rel_types t ON t.type_id = r.type_id
         WHERE (r.source_id IN (?1, ?2) OR r.target_id IN (?1, ?2))
           AND o.presence = 'present' AND o.lifecycle = 'active'
         ORDER BY r.context_id, r.relation_id",
    )?;
    let edges = query.query_map(ends, |row| {
        let key = (uuid(row, 0)?, uuid(row, 1)?);
        Ok(Edge {
            key,
            type_id: uuid(row, 2)?,
            source: uuid(row, 3)?,
            target: uuid(row, 4)?,
            directed: row.get(5)?,
            spans: spans.remove(&key).unwrap_or_default(),
        })
    })?;
    Ok(edges.collect::<Result<_, _>>()?)
}

/// Hàng của nguồn mà đích chưa có ở cùng mốc, đúng cột của chỉ mục duy nhất trong 0008.
fn free_rows(table: &str, person: &str, kind: &str, scope: &[&str]) -> String {
    let same: String = scope
        .iter()
        .chain(&[
            "from_mode",
            "from_chapter_id",
            "from_scene_id",
            "from_world_min",
            "only_here",
        ])
        .map(|column| format!(" AND d.{column} IS s.{column}"))
        .collect();
    format!(
        "SELECT count(*) FROM {table} s WHERE s.{person} = ?1 AND s.{kind} = 'wiki_profile'
         AND NOT EXISTS (SELECT 1 FROM {table} d WHERE d.{person} = ?2{same})"
    )
}

impl RelationMerge<'_> {
    /// Hồ sơ đích có học được kỹ năng không, tính cả `merged` là loại nó có sau khi gộp. Không đọc được thẻ thì kỹ năng ở lại nguồn.
    fn destination_learns(
        &self,
        tx: &Transaction,
        destination: Uuid,
        merged: &[String],
    ) -> Result<bool, AppError> {
        let request = ProfileGetRequest {
            ids: vec![destination],
        };
        match self.0.profile_get(tx, request) {
            Ok(found) => Ok(found
                .profiles
                .iter()
                .any(|p| p.id == destination && (can_learn(&p.types) || can_learn(merged)))),
            Err(e) if e.code == "contract.provider_off" => Ok(false),
            Err(e) => Err(e),
        }
    }

    pub(super) fn survey_all(
        &self,
        tx: &Transaction,
        source: Uuid,
        destination: Uuid,
        survey: &mut MergeSurvey,
    ) -> Result<(), AppError> {
        let pair = params![source.as_bytes(), destination.as_bytes()];
        let count = |sql: &str| tx.query_row(sql, pair, |row| row.get::<_, u32>(0));
        (
            survey.counts.active_relations,
            survey.counts.archived_relations,
        ) = tx.query_row(
            "SELECT count(*) FILTER (WHERE o.lifecycle = 'active'),
                    count(*) FILTER (WHERE o.lifecycle = 'archived')
             FROM rel_relations r JOIN objects o ON o.object_id = r.relation_id
             WHERE (r.source_id = ?1 OR r.target_id = ?1) AND o.presence = 'present'",
            [source.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let folded = fold(tx, source, destination)?;
        survey.counts.self_relations = folded.loops.len() as u32;
        survey.duplicates.extend(folded.duplicates);
        survey.counts.rank_holdings = count(&free_rows(
            "rel_rank_holdings",
            "holder_id",
            "holder_kind",
            &["context_id", "system_id"],
        ))?;
        // Đích nil là lượt hỏi «hồ sơ đã được dùng chưa»: không có ai để so nhãn nên đếm hết.
        if destination.is_nil()
            || self.destination_learns(tx, destination, &survey.destination_types)?
        {
            survey.counts.learned_skills = count(&free_rows(
                "rel_skill_learned",
                "learner_id",
                "learner_kind",
                &["context_id", "tree_id", "node_id"],
            ))?;
        }
        for sql in [
            "SELECT r.*, o.lifecycle, o.presence FROM rel_relations r
             JOIN objects o ON o.object_id = r.relation_id
             WHERE r.source_id IN (?1, ?2) OR r.target_id IN (?1, ?2)
             ORDER BY r.context_id, r.relation_id",
            "SELECT s.* FROM rel_relations r JOIN rel_spans s USING (context_id, relation_id)
             WHERE r.source_id IN (?1, ?2) OR r.target_id IN (?1, ?2) ORDER BY s.span_id",
            "SELECT * FROM rel_rank_holdings WHERE holder_id IN (?1, ?2) ORDER BY holding_id",
            "SELECT * FROM rel_skill_learned WHERE learner_id IN (?1, ?2) ORDER BY learn_id",
        ] {
            survey.stamp_rows(tx, sql, pair)?;
        }
        Ok(())
    }
}
