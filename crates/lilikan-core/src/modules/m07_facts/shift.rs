//! M7 xét biên bị động tới trong cùng giao dịch với N2 hoặc Timeline.
use super::storage::Rows;
use super::*;
use crate::{
    contracts::scene_change::{SceneChange, SceneChangeHook},
    foundation::n2_library::{
        NarrativeChange, NarrativeChangeHook, NarrativeKind,
        review::{MissingBound, ShiftReview, ShiftSubject},
    },
};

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

const BOUNDARY_MISSING: &str = "boundary_missing";

/// Các mốc trong mạch kể của hai biên, mỗi mốc một lần. Biên khác không mất được.
fn places(start: Option<Bound>, end: Option<Bound>) -> Vec<MissingBound> {
    let mut found: Vec<_> = [start, end]
        .into_iter()
        .flatten()
        .filter_map(|bound| match bound {
            Bound::Chapter(id) => Some(MissingBound::Chapter(id.0)),
            Bound::Scene(id) => Some(MissingBound::Scene(id)),
            _ => None,
        })
        .collect();
    found.dedup();
    found
}
fn is_scene(bound: &MissingBound) -> bool {
    matches!(bound, MissingBound::Scene(_))
}

pub(super) type Groups = HashMap<(Uuid, String), HashSet<Uuid>>;

/// Vì sao xét lại. Quyết định việc nào được mở, việc sẵn có thì luôn theo hiện trạng.
#[derive(Clone, Copy)]
enum Cause {
    /// Tác giả sửa dữ kiện: không mở việc.
    Edited,
    /// Mạch kể đổi: mở mọi lý do.
    Shifted,
    /// Xét lại cả ngữ cảnh.
    Rechecked,
}
impl Cause {
    // Xét lại không biết mâu thuẫn do dời hay do tác giả tự ghi, nên không mở việc vì nó
    // (P-M69 Bất biến 6). Việc tác giả đã đóng thì N2 giữ.
    fn may_open(self, reason: &str) -> bool {
        match self {
            Self::Edited => false,
            Self::Shifted => true,
            Self::Rechecked => reason != "conflict",
        }
    }
}

// Lọc ngay trên cột biên, không giải mã giá trị của hồ sơ khác.
pub(super) fn collect(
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
        group(q.query(rusqlite::params_from_iter(args))?, groups)?;
    }
    Ok(())
}

// Hàng gồm hồ sơ, thuộc tính, dữ kiện.
fn group(mut rows: rusqlite::Rows<'_>, groups: &mut Groups) -> Result<(), AppError> {
    while let Some(r) = rows.next()? {
        groups
            .entry((Uuid::from_bytes(r.get(0)?), r.get(1)?))
            .or_default()
            .insert(Uuid::from_bytes(r.get(2)?));
    }
    Ok(())
}

fn fact_id(text: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(text).map_err(|_| AppError::new("internal.bug"))
}

impl FactsShift<'_> {
    /// Xét lại mọi dữ kiện còn dùng của một ngữ cảnh khi không có lời báo, như sau khi nhập gói
    /// hoặc bật lại công cụ. Chạy lại khi không có gì đổi thì không ghi.
    /// Tắt `wiki.time` thì không làm gì. Lỗi đọc, ghi trả nguyên để bên gọi quay lui.
    pub fn recalculate(
        &self,
        tx: &Transaction,
        context: ContextId,
        now: UtcMs,
    ) -> Result<(), AppError> {
        let scope = match readable_story(tx, context, None) {
            Ok(s) => Uuid::from_bytes(s),
            Err(e) if e.code == "module.off" => return Ok(()),
            Err(e) => return Err(e),
        };
        let mut groups = Groups::new();
        let mut q = tx.prepare_cached(&format!(
            "SELECT profile_id,attribute_code,fact_id FROM moc_fact_states
             WHERE context_id=?1 AND removed_utc_ms IS NULL AND {}",
            storage::READABLE
        ))?;
        group(q.query([context.to_bytes()])?, &mut groups)?;
        self.sync_groups(tx, (scope, context), groups, true, Cause::Rechecked, now)
    }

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
        self.sync_groups(tx, (scope, context), groups, enabled, Cause::Shifted, now)
    }

    // Đọc mạch kể đúng một lần cho mọi nhóm. Không có dữ kiện nào thì không đọc.
    fn sync_groups(
        &self,
        tx: &Transaction,
        (scope, context): (Uuid, ContextId),
        groups: Groups,
        enabled: bool,
        cause: Cause,
        now: UtcMs,
    ) -> Result<(), AppError> {
        if groups.is_empty() {
            return Ok(());
        }
        let line = if enabled {
            match narrative_line(tx, self.0, context) {
                Ok(line) => Some(line),
                Err(e) if e.code == "module.off" => None,
                Err(e) => return Err(e),
            }
        } else {
            None
        };
        let ordered = line.is_some();
        let (units, kept) = line.unwrap_or_default();
        let mut view = View {
            profile: Uuid::nil(),
            units,
            kept,
            many: many_value_codes(tx, scope)?,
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
                series.sync(&ids, cause)?
            } else {
                series.chapters_only(&ids, cause)?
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
    fn review<'s>(&'s self, fact: Uuid, missing: Option<&'s [MissingBound]>) -> ShiftReview<'s> {
        ShiftReview {
            scope: self.scope,
            context: self.context,
            profile: self.view.profile,
            subject: ShiftSubject::Fact {
                id: fact,
                attribute: self.attribute,
                missing,
            },
        }
    }
    fn rows(&self, removed: bool) -> Result<Vec<Fact>, AppError> {
        Fact::load(
            self.tx,
            self.context,
            Some(self.view.profile),
            Some(self.attribute),
            if removed { Rows::All } else { Rows::InUse },
        )
    }
    fn sync(&self, ids: &HashSet<Uuid>, cause: Cause) -> Result<(), AppError> {
        let removed = matches!(cause, Cause::Edited);
        for item in history::ordered(self.view, self.rows(removed)?) {
            if !ids.contains(&item.fact_id) {
                continue;
            }
            let missing = places(
                item.start_index.is_none().then_some(item.start),
                item.end_index.is_none().then_some(item.end),
            );
            let reason = if item.removed_utc_ms.is_some() {
                None
            } else if !missing.is_empty() {
                Some(BOUNDARY_MISSING)
            } else if matches!((item.start_index,item.end_index),(Some(a),Some(b)) if a>=b) {
                Some("empty_range")
            } else if item.conflicting {
                Some("conflict")
            } else {
                None
            };
            self.settle(item.fact_id, reason, Some(&missing), cause)?;
        }
        Ok(())
    }

    fn settle(
        &self,
        fact: Uuid,
        reason: Option<&str>,
        missing: Option<&[MissingBound]>,
        cause: Cause,
    ) -> Result<(), AppError> {
        let open = reason.is_some_and(|reason| cause.may_open(reason));
        let missing = missing.filter(|_| reason == Some(BOUNDARY_MISSING));
        self.review(fact, missing)
            .sync(self.tx, reason, self.now, open)
    }

    // Khi Timeline tắt chỉ N2 còn xác nhận được Chương hiện diện.
    fn chapters_only(&self, ids: &HashSet<Uuid>, cause: Cause) -> Result<(), AppError> {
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
            let bounds = places(Some(f.start), Some(f.end));
            // Timeline tắt thì không xét được cảnh: cảnh đã báo mất vẫn coi là mất. Việc ghi trước khi có
            // danh sách mốc thì chưa biết cảnh còn hay không.
            let recorded = self
                .review(f.id, None)
                .recorded(self.tx)?
                .filter(|(reason, _)| reason == BOUNDARY_MISSING)
                .map(|(_, missing)| missing);
            let scene_bound = bounds.iter().any(is_scene);
            let unknown = scene_bound && matches!(recorded, Some(None));
            let before = recorded.as_ref().and_then(Option::as_deref);
            let mut missing = vec![];
            for bound in bounds {
                let lost = match bound {
                    MissingBound::Chapter(c) => {
                        !q.exists(params![self.context.to_bytes(), c.as_bytes()])?
                    }
                    MissingBound::Scene(_) => before.is_some_and(|known| known.contains(&bound)),
                };
                if lost {
                    missing.push(bound);
                }
            }
            let lost_chapter = missing.iter().any(|bound| !is_scene(bound));
            // Mất Chương đã đủ để báo. Chương còn thì chỉ đóng việc đã biết là không do cảnh.
            let waits = unknown || !missing.is_empty() || recorded.is_none();
            if !lost_chapter && scene_bound && waits {
                continue;
            }
            let reason = lost_chapter.then_some(BOUNDARY_MISSING);
            let missing = (!unknown).then_some(missing.as_slice());
            self.settle(f.id, reason, missing, cause)?;
        }
        Ok(())
    }
}

impl Facts<'_, '_> {
    pub(super) fn refresh(&self, v: &View, now: UtcMs) -> Result<(), AppError> {
        // Việc tác giả đã đánh dấu xong cũng phải biết nguyên nhân đã hết. Lượt gộp hồ sơ không
        // đổi đích của việc đã xong, nên tìm nó theo dữ kiện.
        let mut query = self.tx.prepare_cached(
            "SELECT scope_id,json_extract(payload,'$.fact_id') FROM review_queue
             WHERE source_part='m07_moc' AND context_id=? AND (target_id=? OR state='done')
               AND closed_by IS NOT 'app' AND json_extract(payload,'$.attribute_code')=?",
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
            ids.insert(fact_id(&row.get::<_, String>(1)?)?);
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
            .sync(&ids, Cause::Edited)?;
        }
        Ok(())
    }
}
