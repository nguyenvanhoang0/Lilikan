//! M3 · Ghi lần giữ sau khi kiểm phạm vi, loại hồ sơ và mốc.
use super::*;

pub(in super::super) fn constraint(error: rusqlite::Error) -> AppError {
    if matches!(&error,rusqlite::Error::SqliteFailure(e,_) if e.extended_code==rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE)
    {
        conflict()
    } else {
        error.into()
    }
}
pub(in super::super) struct Start {
    pub(in super::super) mode: &'static str,
    pub(in super::super) chapter: Option<[u8; 16]>,
    pub(in super::super) scene: Option<[u8; 16]>,
}
/// Phần sửa được của một lần giữ. Trống bậc là rời hệ.
#[derive(Debug, Clone, PartialEq)]
pub struct HoldingValue {
    pub rank_id: Option<String>,
    pub from: Bound,
    pub only_here: bool,
}
impl Ranks<'_, '_> {
    fn active(&self, scope: Uuid, object: Uuid, kind: &str, field: &str) -> Result<(), AppError> {
        let sql =
            "SELECT lifecycle FROM objects WHERE owner_scope_id=? AND object_id=? AND kind=? AND
            presence='present'";
        let state = self
            .tx
            .query_row(
                sql,
                params![scope.as_bytes(), object.as_bytes(), kind],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        match state.as_deref() {
            Some("active") => Ok(()),
            Some("archived") => Err(AppError::new("notfound.archived").with_detail(field)),
            _ => Err(missing().with_detail(field)),
        }
    }
    fn start(&self, scope: Uuid, context: Uuid, from: Bound) -> Result<Start, AppError> {
        let mut start = Start {
            mode: "unknown",
            chapter: None,
            scene: None,
        };
        match from {
            Bound::Chapter(c) => {
                self.active(scope, c, "chapter", "from")?;
                if !self
                    .tx
                    .prepare(
                        "SELECT 1 FROM chapter_placements WHERE context_id=? AND chapter_id=?",
                    )?
                    .exists(params![context.as_bytes(), c.as_bytes()])?
                {
                    return Err(missing().with_detail("from"));
                }
                start.mode = "chapter";
                start.chapter = Some(*c.as_bytes());
            }
            Bound::Scene(s) => {
                self.active(scope, s, "tl_scene", "from")?;
                start.mode = "scene";
                start.scene = Some(*s.as_bytes());
            }
            Bound::Unknown => {}
            _ => return Err(invalid_fields([("from", "mode_not_supported")])),
        }
        Ok(start)
    }
    /// «Chỉ trong Chương này» chỉ nhận mốc là một Chương.
    pub(in super::super) fn start_of(
        &self,
        scope: Uuid,
        context: Uuid,
        from: Bound,
        only_here: bool,
    ) -> Result<Start, AppError> {
        if only_here && !matches!(from, Bound::Chapter(_)) {
            return Err(invalid_fields([("from", "mode_not_supported")]));
        }
        self.start(scope, context, from)
    }
    /// Trả ID hiện hành của hồ sơ đang dùng, mang ít nhất một trong các nhãn `kinds`.
    pub(in super::super) fn holder(
        &self,
        scope: Uuid,
        holder: Uuid,
        kinds: &[&str],
        field: &str,
    ) -> Result<Uuid, AppError> {
        self.active(scope, holder, "wiki_profile", field)?;
        let current = self.wiki.resolve(self.tx, ResolveRequest { id: holder })?;
        self.active(scope, current, "wiki_profile", field)?;
        let card = self
            .wiki
            .profile_get(self.tx, ProfileGetRequest { ids: vec![current] })?
            .profiles
            .into_iter()
            .find(|p| p.id == current && p.lifecycle == Lifecycle::Active)
            .ok_or_else(missing)?;
        if !card.types.iter().any(|t| kinds.contains(&t.as_str())) {
            return Err(invalid_fields([(field, "profile_type_mismatch")]));
        }
        Ok(current)
    }
    /// MHT-06: lượt gửi lại có thể nêu ID trước khi gộp. Hồ sơ khác trả conflict.state.
    pub(in super::super) fn same_profile(
        &self,
        scope: Uuid,
        given: Uuid,
        stored: Uuid,
        field: &str,
    ) -> Result<(), AppError> {
        if given == stored {
            return Ok(());
        }
        self.active(scope, given, "wiki_profile", field)
            .map_err(|e| match e.code.as_str() {
                "notfound.object" | "notfound.archived" => conflict(),
                _ => e,
            })?;
        if self.wiki.resolve(self.tx, ResolveRequest { id: given })? != stored {
            return Err(conflict());
        }
        Ok(())
    }
    fn target(&self, h: Uuid) -> Result<Option<(Uuid, Uuid, Uuid)>, AppError> {
        Ok(self
            .tx
            .query_row(
                "SELECT context_id,system_id,holder_id FROM rel_rank_holdings WHERE holding_id=?",
                [h.as_bytes()],
                |r| Ok((id(r, 0)?, id(r, 1)?, id(r, 2)?)),
            )
            .optional()?)
    }
    fn value(&self, h: Uuid) -> Result<HoldingValue, AppError> {
        Ok(self.tx.query_row(
            "SELECT rank_id,from_mode,from_chapter_id,from_scene_id,from_world_min,only_here FROM
            rel_rank_holdings WHERE holding_id=?",
            [h.as_bytes()],
            |r| {
                Ok(HoldingValue {
                    rank_id: r.get(0)?,
                    from: read::bound(r, 1)?,
                    only_here: r.get(5)?,
                })
            },
        )?)
    }
    /// Ghi bậc hoặc rời hệ. Gửi lại cùng ý định trả ID cũ, trùng mốc trả conflict.state.
    /// `only_here` là «Chỉ trong Chương này»: mốc phải là Chương, và là một hàng riêng cạnh hàng
    /// thường của Chương đó.
    #[allow(clippy::too_many_arguments)]
    pub fn hold_rank(
        &self,
        op_id: OpId,
        context: Uuid,
        s: Uuid,
        holder: Uuid,
        rank: Option<&str>,
        from: Bound,
        only_here: bool,
    ) -> Result<Uuid, AppError> {
        let h = op_id.0;
        let old = self.target(h)?;
        if let Some((old_context, old_system, _)) = old
            && (old_context, old_system) != (context, s)
        {
            return Err(conflict());
        }
        let (scope, kind) = self.system(s, true)?;
        if self.scope(context)? != scope {
            return Err(missing());
        }
        // MHT-06: so ý định đã lưu trước khi kiểm loại của một lượt ghi mới.
        if let Some((_, _, stored_holder)) = old {
            self.same_profile(scope, holder, stored_holder, "holder_id")?;
            let stored = self.value(h)?;
            return if (stored.rank_id.as_deref(), stored.from, stored.only_here)
                == (rank, from, only_here)
            {
                Ok(h)
            } else {
                Err(conflict())
            };
        }
        let holder = self.holder(scope, holder, &[&kind], "holder_id")?;
        if let Some(rank) = rank {
            self.sort(s, rank)?;
        }
        let start = self.start_of(scope, context, from, only_here)?;
        let sql = "INSERT INTO
            rel_rank_holdings(holding_id,context_id,system_id,rank_id,holder_id,holder_kind,from_mode,from_chapter_id,from_scene_id,only_here)
            VALUES(?,?,?,?,?,'wiki_profile',?,?,?,?)";
        self.tx
            .execute(
                sql,
                params![
                    h.as_bytes(),
                    context.as_bytes(),
                    s.as_bytes(),
                    rank,
                    holder.as_bytes(),
                    start.mode,
                    start.chapter,
                    start.scene,
                    only_here
                ],
            )
            .map_err(constraint)?;
        Ok(h)
    }
    /// Chỉ thay bậc, mốc và cờ. Trùng với lần giữ khác trả conflict.state.
    pub fn edit_holding(
        &self,
        h: Uuid,
        rank: Option<&str>,
        from: Bound,
        only_here: bool,
    ) -> Result<(), AppError> {
        let next = HoldingValue {
            rank_id: rank.map(Into::into),
            from,
            only_here,
        };
        self.edit_holding_seen(h, next, None)
    }
    /// Như `edit_holding`. Kho đã bằng `next` là thành công; khác `seen` trả conflict.stale.
    pub fn edit_holding_seen(
        &self,
        h: Uuid,
        next: HoldingValue,
        seen: Option<&HoldingValue>,
    ) -> Result<(), AppError> {
        let (context, s, holder) = self.target(h)?.ok_or_else(missing)?;
        let (scope, kind) = self.system(s, true)?;
        let stored = self.value(h)?;
        if stored == next {
            return Ok(());
        }
        if seen.is_some_and(|seen| *seen != stored) {
            return Err(AppError::new("conflict.stale"));
        }
        let HoldingValue {
            rank_id,
            from,
            only_here,
        } = next;
        let rank = rank_id.as_deref();
        self.holder(scope, holder, &[&kind], "holder_id")?;
        if let Some(rank) = rank {
            self.sort(s, rank)?;
        }
        let start = self.start_of(scope, context, from, only_here)?;
        self.tx
            .execute(
                "UPDATE rel_rank_holdings SET
            rank_id=?,from_mode=?,from_chapter_id=?,from_scene_id=?,from_world_min=NULL,only_here=? WHERE
            holding_id=?",
                params![
                    rank,
                    start.mode,
                    start.chapter,
                    start.scene,
                    only_here,
                    h.as_bytes()
                ],
            )
            .map_err(constraint)?;
        Ok(())
    }
    /// Xóa một lần giữ. Hệ lưu trữ trả notfound.archived.
    pub fn delete_holding(&self, h: Uuid) -> Result<(), AppError> {
        let (_, s, _) = self.target(h)?.ok_or_else(missing)?;
        self.system(s, true)?;
        self.tx.execute(
            "DELETE FROM rel_rank_holdings WHERE holding_id=?",
            [h.as_bytes()],
        )?;
        Ok(())
    }
}
