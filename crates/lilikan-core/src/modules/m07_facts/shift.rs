//! M7 xét biên bị động tới trong cùng giao dịch với N2 hoặc Timeline.
use super::*;
use crate::{
    contracts::scene_change::{SceneChange, SceneChangeHook},
    foundation::n2_library::{
        NarrativeChange, NarrativeChangeHook, NarrativeKind, review::ShiftReview,
    },
};
use std::collections::{HashMap, HashSet};

/// Nhận mạch kể sau khi ghi. Chuyển nguyên lỗi đọc và ghi để bên gọi quay lui.
pub struct FactsShift<'a>(pub &'a dyn for<'db> TimelineProvider<Transaction<'db>>);

impl NarrativeChangeHook for FactsShift<'_> {
    fn apply(&self, tx: &Transaction, c: &NarrativeChange) -> Result<(), AppError> {
        let (NarrativeKind::Moved(ids)
        | NarrativeKind::Archived(ids)
        | NarrativeKind::Restored(ids)) = &c.kind;
        self.update(tx, c.context_id, ids, &[], c.now)
    }
}
impl SceneChangeHook for FactsShift<'_> {
    fn apply(&self, tx: &Transaction, c: &SceneChange) -> Result<(), AppError> {
        self.update(tx, c.context_id, &[], c.scenes, c.now)
    }
}

type Groups = HashMap<(Uuid, String), HashSet<Uuid>>;

// Lọc ngay trên cột biên, không giải mã giá trị của hồ sơ khác.
fn collect(
    tx: &Transaction,
    context: ContextId,
    column: &str,
    ids: &[[u8; 16]],
    groups: &mut Groups,
) -> Result<(), AppError> {
    for batch in ids.chunks(500) {
        let list = (2..=batch.len() + 1)
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(",");
        let mut q = tx.prepare_cached(&format!(
            "SELECT profile_id,attribute_code,fact_id FROM moc_fact_states
             WHERE context_id=?1 AND removed_utc_ms IS NULL AND {}
               AND (start_{column}_id IN ({list}) OR end_{column}_id IN ({list}))",
            storage::READABLE
        ))?;
        let args = std::iter::once(context.to_bytes()).chain(batch.iter().copied());
        let mut rows = q.query(rusqlite::params_from_iter(args))?;
        while let Some(r) = rows.next()? {
            groups
                .entry((Uuid::from_bytes(r.get(0)?), r.get(1)?))
                .or_default()
                .insert(Uuid::from_bytes(r.get(2)?));
        }
    }
    Ok(())
}

impl FactsShift<'_> {
    fn update(
        &self,
        tx: &Transaction,
        context: ContextId,
        chapters: &[ChapterId],
        scenes: &[Uuid],
        now: UtcMs,
    ) -> Result<(), AppError> {
        let scope = match readable_story(tx, context, None) {
            Ok(s) => Uuid::from_bytes(s),
            Err(e) if e.code == "module.off" => return Ok(()),
            Err(e) => return Err(e),
        };
        let mut groups = Groups::new();
        let chapter_ids: Vec<_> = chapters.iter().map(|c| c.to_bytes()).collect();
        let mut enabled = true;
        let related = if chapters.is_empty() {
            vec![]
        } else {
            match self.0.scenes_of_chapters(tx, context, chapters) {
                Ok(s) => s,
                Err(e) if e.code == "contract.provider_off" => {
                    enabled = false;
                    vec![]
                }
                Err(e) => return Err(e),
            }
        };
        let ids: Vec<_> = scenes
            .iter()
            .chain(&related)
            .map(|s| *s.as_bytes())
            .collect();
        collect(tx, context, "chapter", &chapter_ids, &mut groups)?;
        collect(tx, context, "scene", &ids, &mut groups)?;
        if groups.is_empty() {
            return Ok(());
        }
        let units = if enabled {
            match narrative_units(tx, self.0, context) {
                Ok(u) => Some(u),
                Err(e) if e.code == "module.off" => None,
                Err(e) => return Err(e),
            }
        } else {
            None
        };
        let ordered = units.is_some();
        let mut view = View {
            profile: Uuid::nil(),
            units: units.unwrap_or_default(),
        };
        for ((profile, attribute), ids) in groups {
            view.profile = profile;
            let series = Reviews {
                tx,
                scope,
                context,
                view: &view,
                attribute: &attribute,
                now,
            };
            if ordered {
                series.sync(&ids, true)?
            } else {
                series.chapters_only(&ids)?
            }
        }
        Ok(())
    }
}

struct Reviews<'a, 'db> {
    tx: &'a Transaction<'db>,
    scope: Uuid,
    context: ContextId,
    view: &'a View,
    attribute: &'a str,
    now: UtcMs,
}
impl Reviews<'_, '_> {
    fn review(&self, fact: Uuid) -> ShiftReview<'_> {
        ShiftReview {
            scope: self.scope,
            context: self.context,
            profile: self.view.profile,
            attribute: self.attribute,
            fact,
        }
    }
    fn rows(&self, removed: bool) -> Result<Vec<Fact>, AppError> {
        Fact::load(
            self.tx,
            self.context,
            Some(self.view.profile),
            Some(self.attribute),
            removed,
        )
    }
    fn sync(&self, ids: &HashSet<Uuid>, shift: bool) -> Result<(), AppError> {
        for item in history::ordered(self.view, self.rows(!shift)?) {
            if !ids.contains(&item.fact_id) {
                continue;
            }
            let missing = |b, index: Option<u64>| {
                matches!(b, Bound::Chapter(_) | Bound::Scene(_)) && index.is_none()
            };
            let reason = if item.removed_utc_ms.is_some() {
                None
            } else if missing(item.start, item.start_index) || missing(item.end, item.end_index) {
                Some("boundary_missing")
            } else if matches!((item.start_index,item.end_index),(Some(a),Some(b)) if a>=b) {
                Some("empty_range")
            } else if item.conflicting {
                Some("conflict")
            } else {
                None
            };
            self.review(item.fact_id)
                .sync(self.tx, reason, self.now, shift)?;
        }
        Ok(())
    }

    // Khi Timeline tắt chỉ N2 còn xác nhận được Chương hiện diện.
    fn chapters_only(&self, ids: &HashSet<Uuid>) -> Result<(), AppError> {
        let mut q = self.tx.prepare_cached(
            "SELECT 1 FROM chapter_placements p JOIN chapters c ON c.chapter_id=p.chapter_id
             JOIN objects o ON o.object_id=c.chapter_id
             LEFT JOIN volumes v ON v.volume_id=p.volume_id
             LEFT JOIN objects vo ON vo.object_id=v.volume_id
             WHERE p.context_id=? AND p.chapter_id=? AND c.detached=0 AND o.lifecycle='active' AND o.presence='present'
               AND (p.volume_id IS NULL OR (v.detached=0 AND vo.lifecycle='active' AND vo.presence='present'))")?;
        for f in self.rows(false)? {
            if !ids.contains(&f.id) {
                continue;
            }
            let bounds = [f.start, f.end];
            let mut reason = None;
            for b in bounds {
                if let Bound::Chapter(c) = b
                    && !q.exists(params![self.context.to_bytes(), c.to_bytes()])?
                {
                    reason = Some("boundary_missing");
                    break;
                }
            }
            // Mất Chương đã đủ để báo. Chương còn thì phải chờ kiểm được cảnh mới đóng.
            if reason.is_none() && bounds.iter().any(|b| matches!(b, Bound::Scene(_))) {
                continue;
            }
            self.review(f.id).sync(self.tx, reason, self.now, true)?;
        }
        Ok(())
    }
}

impl Facts<'_, '_> {
    pub(super) fn refresh(&self, v: &View, now: UtcMs) -> Result<(), AppError> {
        let mut query = self.tx.prepare_cached(
            "SELECT scope_id,json_extract(payload,'$.fact_id') FROM review_queue
             WHERE source_part='m07_moc' AND context_id=? AND target_id=?
               AND state IN ('open','dismissed') AND json_extract(payload,'$.attribute_code')=?",
        )?;
        let mut rows = query.query(params![
            self.context_id.to_bytes(),
            v.profile.as_bytes(),
            self.attribute_code
        ])?;
        let mut ids = HashSet::new();
        let mut scope = None;
        while let Some(row) = rows.next()? {
            scope = Some(Uuid::from_bytes(row.get(0)?));
            ids.insert(
                Uuid::parse_str(&row.get::<_, String>(1)?)
                    .map_err(|_| AppError::new("internal.bug"))?,
            );
        }
        if let Some(scope) = scope {
            Reviews {
                tx: self.tx,
                scope,
                context: self.context_id,
                view: v,
                attribute: self.attribute_code,
                now,
            }
            .sync(&ids, false)?;
        }
        Ok(())
    }
}
