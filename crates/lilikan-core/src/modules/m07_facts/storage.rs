//! Đọc và ghi riêng dòng chính của M7 trong giao dịch của bên gọi.
use super::*;

pub(super) fn decode(row: &rusqlite::Row<'_>, col: usize) -> rusqlite::Result<Bound> {
    match row.get::<_, String>(col)?.as_str() {
        "chapter" => Ok(Bound::Chapter(ChapterId::from_bytes(row.get(col + 1)?))),
        "scene" => Ok(Bound::Scene(Uuid::from_bytes(row.get(col + 2)?))),
        "ongoing" => Ok(Bound::Ongoing),
        "unknown" => Ok(Bound::Unknown),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

impl Facts<'_, '_> {
    pub(super) fn load(&self, profile: Uuid) -> Result<Vec<Fact>, AppError> {
        Fact::load(
            self.tx,
            self.context_id,
            Some(profile),
            Some(self.attribute_code),
            Rows::InUse,
        )
    }
}

/// Bản ghi nào được đọc.
#[derive(Clone, Copy)]
pub(super) enum Rows {
    InUse,
    /// Gồm cả bản ghi đã gỡ.
    All,
}

/// Vì sao một bản ghi bị gỡ. Hàng gỡ trước P-G71 để trống: không rõ.
#[derive(Clone, Copy)]
pub(super) enum Removal {
    /// Tác giả bấm Gỡ.
    Author,
    /// Hoàn tác lượt ghi đã thêm hàng này.
    Undo,
    /// Chuyển mốc, hay đổi bản ghi khác thế chỗ nó, làm khoảng không còn phủ đâu.
    Move,
}

impl Removal {
    const fn code(self) -> &'static str {
        match self {
            Self::Author => "author",
            Self::Undo => "undo",
            Self::Move => "move",
        }
    }
}

impl Fact {
    /// Bản ghi dòng chính của một hồ sơ, hoặc của mọi hồ sơ khi `profile` trống, theo ID.
    /// Nơi duy nhất lọc bản ghi đã gỡ, để mọi phép tính của M7 cùng không thấy chúng.
    pub(super) fn load(
        tx: &Transaction,
        context_id: ContextId,
        profile: Option<Uuid>,
        attribute_code: Option<&str>,
        rows: Rows,
    ) -> Result<Vec<Self>, AppError> {
        let wanted = match rows {
            Rows::InUse => "removed_utc_ms IS NULL",
            Rows::All => "1",
        };
        // Tách hai dạng lọc để lượt đọc một hồ sơ vẫn dùng chỉ mục theo hồ sơ.
        let by_profile = if profile.is_some() {
            "profile_id=?2"
        } else {
            "?2 IS NULL"
        };
        Self::read(
            tx,
            &format!(
                "{FACTS}
                 WHERE context_id=?1 AND {by_profile} AND (?3 IS NULL OR attribute_code=?3)
                   AND {wanted}
                   AND {READABLE}
                 ORDER BY fact_id"
            ),
            params![
                context_id.to_bytes(),
                profile.as_ref().map(Uuid::as_bytes),
                attribute_code
            ],
        )
    }

    /// Mọi bản ghi cần để tra một trường của các hồ sơ: bản ghi đang dùng, và bản ghi tác giả đã gỡ để
    /// nhận ra chỗ trống do gỡ. Theo ID, một câu SQL cho mọi số hồ sơ.
    pub(super) fn load_readable(
        tx: &Transaction,
        context_id: ContextId,
        profiles: &[Uuid],
        attribute_code: &str,
    ) -> Result<Vec<Self>, AppError> {
        let ids = profiles.iter().map(|id| id.simple().to_string());
        Self::read(
            tx,
            &format!(
                "{FACTS}
                 WHERE context_id=?1 AND attribute_code=?3
                   AND profile_id IN (SELECT unhex(value) FROM json_each(?2))
                   AND (removed_utc_ms IS NULL OR removed_reason_code='author')
                   AND {READABLE}
                 ORDER BY fact_id"
            ),
            params![
                context_id.to_bytes(),
                Value::from_iter(ids).to_string(),
                attribute_code
            ],
        )
    }

    fn read(
        tx: &Transaction,
        sql: &str,
        params: impl rusqlite::Params,
    ) -> Result<Vec<Self>, AppError> {
        let mut q = tx.prepare_cached(sql)?;
        let mut rows = q.query(params)?;
        let mut facts = vec![];
        while let Some(r) = rows.next()? {
            facts.push(Fact {
                subject: Uuid::from_bytes(r.get(9)?),
                attribute_code: r.get(8)?,
                id: Uuid::from_bytes(r.get(0)?),
                value: serde_json::from_str(&r.get::<_, String>(1)?)
                    .map_err(|_| AppError::new("internal.bug"))?,
                start: decode(r, 2)?,
                end: decode(r, 5)?,
                removed_utc_ms: r.get(10)?,
            })
        }
        Ok(facts)
    }
}

const FACTS: &str = "SELECT fact_id, value, start_mode, start_chapter_id, start_scene_id,
    end_mode, end_chapter_id, end_scene_id, attribute_code, profile_id, removed_utc_ms
    FROM moc_fact_states";
const BOUNDS: &str = "start_mode, start_chapter_id, start_scene_id,
    end_mode, end_chapter_id, end_scene_id";
// Dòng chính với các chế độ biên mà M7 xếp được.
pub(super) const READABLE: &str = "line_id IS NULL AND start_mode IN ('chapter','scene','unknown')
    AND end_mode IN ('chapter','scene','unknown','ongoing')";

/// Chuỗi giá trị theo mốc. Dữ kiện và giá trị của quan hệ cùng luật ghi, khác bảng.
#[derive(Clone, Copy)]
pub(super) enum Series<'a> {
    Fact {
        profile: Uuid,
        attribute_code: &'a str,
    },
    Relation(Uuid),
}

impl Series<'_> {
    pub(super) fn load(
        self,
        tx: &Transaction,
        context_id: ContextId,
    ) -> Result<Vec<Fact>, AppError> {
        match self {
            Self::Fact {
                profile,
                attribute_code,
            } => Fact::load(
                tx,
                context_id,
                Some(profile),
                Some(attribute_code),
                Rows::InUse,
            ),
            Self::Relation(id) => Fact::read(
                tx,
                &format!(
                    "SELECT state_id, value, {BOUNDS}, '', relation_id, NULL
                     FROM moc_relation_states
                     WHERE context_id=?1 AND relation_id=?2 AND {READABLE}
                     ORDER BY state_id"
                ),
                params![context_id.to_bytes(), id.as_bytes()],
            ),
        }
    }

    // Bảng và cột khóa, cho các câu sửa chung.
    fn table(self) -> (&'static str, &'static str) {
        match self {
            Self::Fact { .. } => ("moc_fact_states", "fact_id"),
            Self::Relation(_) => ("moc_relation_states", "state_id"),
        }
    }
}

struct Columns {
    mode: &'static str,
    chapter: Option<[u8; 16]>,
    scene: Option<[u8; 16]>,
}

impl Bound {
    fn columns(self) -> Result<Columns, AppError> {
        let (mode, chapter, scene) = match self {
            Self::Chapter(c) => ("chapter", Some(c.to_bytes()), None),
            Self::Scene(s) => ("scene", None, Some(*s.as_bytes())),
            Self::Unknown => ("unknown", None, None),
            Self::Ongoing => ("ongoing", None, None),
            _ => return Err(AppError::new("internal.bug")),
        };
        Ok(Columns {
            mode,
            chapter,
            scene,
        })
    }
}

// Chỉ M7 cho phép null ở cấp gốc. Dùng nguyên schema chung cho mọi giá trị khác.
fn value_schema() -> Option<jsonschema::Validator> {
    let common: Value = serde_json::from_str(include_str!(
        "../../../../../docs/phat-trien/sqlite/json/chung.schema.json"
    ))
    .ok()?;
    let point: Value = serde_json::from_str(include_str!(
        "../../../../../docs/phat-trien/sqlite/json/moc.schema.json"
    ))
    .ok()?;
    let schema: Value = serde_json::from_str(include_str!(
        "../../../../../docs/phat-trien/sqlite/json/gia_tri.schema.json"
    ))
    .ok()?;
    let registry = jsonschema::Registry::new()
        .add("https://lilikan.app/schema/chung.schema.json", common)
        .ok()?
        .add("https://lilikan.app/schema/moc.schema.json", point)
        .ok()?
        .prepare()
        .ok()?;
    jsonschema::draft202012::options()
        .with_registry(&registry)
        .offline()
        .build(&schema)
        .ok()
}

pub(super) fn validate(value: &str) -> Result<Value, AppError> {
    static SCHEMA: std::sync::LazyLock<Option<jsonschema::Validator>> =
        std::sync::LazyLock::new(value_schema);
    let value: Value = serde_json::from_str(value).map_err(|_| invalid("value", "invalid"))?;
    let validator = SCHEMA
        .as_ref()
        .ok_or_else(|| AppError::new("internal.bug"))?;
    if value.is_null() || validator.is_valid(&value) {
        Ok(value)
    } else {
        Err(invalid("value", "invalid"))
    }
}

/// Một chuỗi đang ghi trong giao dịch, sau khi bên gọi đã kiểm phạm vi.
pub(super) struct Chain<'a, 'db> {
    pub(super) tx: &'a Transaction<'db>,
    pub(super) context_id: ContextId,
    pub(super) view: &'a View,
    pub(super) series: Series<'a>,
}

impl Chain<'_, '_> {
    fn insert(
        &self,
        id: Uuid,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<RowChange, AppError> {
        let s = start.columns()?;
        let e = end.columns()?;
        match self.series {
            Series::Fact {
                profile,
                attribute_code,
            } => self.tx.execute(
                "INSERT INTO moc_fact_states
                    (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                     start_mode, start_chapter_id, start_scene_id,
                     end_mode, end_chapter_id, end_scene_id, basis_code, created_utc_ms)
                 VALUES (?, ?, ?, 'wiki_profile', ?, ?, ?, ?, ?, ?, ?, ?, 'author', ?)",
                params![
                    id.as_bytes(),
                    self.context_id.to_bytes(),
                    profile.as_bytes(),
                    attribute_code,
                    value,
                    s.mode,
                    s.chapter,
                    s.scene,
                    e.mode,
                    e.chapter,
                    e.scene,
                    now
                ],
            )?,
            // Bảng này chưa có cột giờ tạo nên `now` chưa dùng.
            Series::Relation(relation) => self.tx.execute(
                "INSERT INTO moc_relation_states
                    (state_id, context_id, relation_id, value,
                     start_mode, start_chapter_id, start_scene_id,
                     end_mode, end_chapter_id, end_scene_id)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    id.as_bytes(),
                    self.context_id.to_bytes(),
                    relation.as_bytes(),
                    value,
                    s.mode,
                    s.chapter,
                    s.scene,
                    e.mode,
                    e.chapter,
                    e.scene
                ],
            )?,
        };
        Ok(RowChange {
            fact_id: id,
            before: None,
            after: FactSnapshot {
                value: value.into(),
                start,
                end,
            },
        })
    }

    /// Đặt giá trị và hai biên của một hàng, không kiểm biên.
    pub(super) fn write(&self, id: Uuid, to: &FactSnapshot) -> Result<(), AppError> {
        let (table, key) = self.series.table();
        let s = to.start.columns()?;
        let e = to.end.columns()?;
        self.tx.execute(
            &format!(
                "UPDATE {table} SET value=?, start_mode=?, start_chapter_id=?, start_scene_id=?,
                    end_mode=?, end_chapter_id=?, end_scene_id=? WHERE {key}=?"
            ),
            params![
                to.value,
                s.mode,
                s.chapter,
                s.scene,
                e.mode,
                e.chapter,
                e.scene,
                id.as_bytes()
            ],
        )?;
        Ok(())
    }

    /// Đổi một hàng và trả ảnh trước, sau. `value` trống là giữ nguyên chữ đã lưu.
    pub(super) fn rewrite(
        &self,
        fact: &Fact,
        value: Option<&str>,
        start: Bound,
        end: Bound,
    ) -> Result<RowChange, AppError> {
        let before = self.snapshot(fact)?;
        let after = FactSnapshot {
            value: value.map_or_else(|| before.value.clone(), Into::into),
            start,
            end,
        };
        self.write(fact.id, &after)?;
        Ok(RowChange {
            fact_id: fact.id,
            before: Some(before),
            after,
        })
    }

    /// Hàng như đang lưu, giá trị giữ nguyên từng ký tự.
    pub(super) fn snapshot(&self, fact: &Fact) -> Result<FactSnapshot, AppError> {
        let (table, key) = self.series.table();
        let value = self.tx.query_row(
            &format!("SELECT value FROM {table} WHERE {key}=?"),
            [fact.id.as_bytes()],
            |r| r.get(0),
        )?;
        Ok(FactSnapshot {
            value,
            start: fact.start,
            end: fact.end,
        })
    }

    /// Ghi khoảng độc lập thành hàng mới mang `id`.
    pub(super) fn record_span(
        &self,
        id: Uuid,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<RowChange, AppError> {
        let v = self.view;
        validate(value)?;
        let a = match start {
            Bound::Unknown => None,
            _ => Some(v.required(start, "start")?),
        };
        let b = match end {
            Bound::Unknown | Bound::Ongoing => None,
            _ => Some(v.required(end, "end")?),
        };
        if matches!((a,b),(Some(i),Some(j)) if i>=j) {
            return Err(invalid("end", "end_not_after_start"));
        }
        self.insert(id, value, start, end, now)
    }

    /// Các khoảng đang dùng của chuỗi, trừ `except`. Bản ghi «chỉ trong Chương này» đứng ngoài chuỗi:
    /// không bị cắt, không chặn khoảng khác.
    pub(super) fn line(&self, except: Option<Uuid>) -> Result<Vec<Fact>, AppError> {
        let mut facts = self.series.load(self.tx, self.context_id)?;
        facts.retain(|fact| !fact.only_here() && Some(fact.id) != except);
        Ok(facts)
    }

    /// Đầu chắc chắn kế tiếp sau một chỗ. `after` trống là từ đầu mạch kể.
    pub(super) fn next_start(&self, facts: &[Fact], after: Option<Spot>) -> Option<Bound> {
        facts
            .iter()
            .filter_map(|fact| Some((self.view.spot(fact.start)?, fact.start)))
            .filter(|(spot, _)| Some(*spot) > after)
            .min_by_key(|(spot, _)| *spot)
            .map(|(_, start)| start)
    }

    /// Bản ghi trước phải hết ở đâu khi một điều mới bắt đầu ở `start`. Khoảng chắc chắn phủ `start`
    /// thì hết ở đó. Khoảng có đầu hay cuối chưa rõ thì hết ở đầu chắc chắn kế tiếp sau nó, muộn nhất
    /// là `start`: qua chỗ ấy tác giả đã ghi điều khác. Khoảng có đầu chưa rõ mà hết ở đó sẽ
    /// không còn phủ đâu thì hết ở `start`, để điều tác giả đã ghi không biến mất im lặng.
    pub(super) fn ends_before<'f>(
        &self,
        facts: &'f [Fact],
        start: Bound,
    ) -> Result<Vec<(&'f Fact, Bound)>, AppError> {
        let v = self.view;
        // `start` có thể ở Lưu trữ khi đổi bản ghi «chỉ trong Chương này» của Chương đã cất.
        let i = v.index(start).or_else(|| v.kept.index(start));
        let i = i.ok_or_else(missing)?;
        let at = v.spot(start);
        let first_unit = v.units.first().map(|unit| unit.index.get());
        let mut ends = vec![];
        for fact in facts {
            let own = v.spot(fact.start);
            if own >= at {
                continue;
            }
            match fact.coverage(v, i) {
                Coverage::Certain if fact.end != Bound::Unknown => ends.push((fact, start)),
                Coverage::Certain | Coverage::Possible("uncertain_boundary") => {
                    // Đầu chưa rõ mà hết ở ngay đầu mạch kể thì không còn phủ đơn vị nào.
                    let covers = |end| own.is_some() || v.span(fact.start, end).end > first_unit;
                    let next = self.next_start(facts, own);
                    let end = next.filter(|b| v.spot(*b) < at && covers(*b));
                    let end = end.unwrap_or(start);
                    ends.push((fact, end));
                }
                _ => {}
            }
        }
        Ok(ends)
    }

    fn end_before(&self, facts: &[Fact], start: Bound) -> Result<Vec<RowChange>, AppError> {
        self.ends_before(facts, start)?
            .into_iter()
            .map(|(fact, end)| self.rewrite(fact, None, fact.start, end))
            .collect()
    }

    /// Ghi từ mốc trở đi. `id` chỉ dùng khi thêm hàng mới; trùng đầu thì trả ID hàng đang có.
    pub(super) fn record_from(
        &self,
        id: Uuid,
        value: &str,
        start: Bound,
        now: UtcMs,
    ) -> Result<(Uuid, Vec<RowChange>), AppError> {
        let parsed = validate(value)?;
        self.view.required(start, "start")?;
        let at = self.view.spot(start);
        let facts = self.line(None)?;
        let mut same = facts.iter().filter(|fact| self.view.spot(fact.start) == at);
        let found = same.next();
        if same.next().is_some() {
            return Err(invalid("start", "invalid"));
        }
        let mut rows = self.end_before(&facts, start)?;
        if let Some(fact) = found {
            if fact.value != parsed {
                rows.push(self.rewrite(fact, Some(value), fact.start, fact.end)?);
            }
            return Ok((fact.id, rows));
        }
        let end = self.next_start(&facts, at).unwrap_or(Bound::Ongoing);
        rows.push(self.insert(id, value, start, end, now)?);
        Ok((id, rows))
    }

    /// Ghi trọn một Chương, không cắt khoảng nào. Trường một giá trị đã có điều khác chỉ trong
    /// Chương đó thì trả `conflict.state` kèm ID bản ghi; đã có đúng điều đó thì không ghi gì.
    fn record_here(
        &self,
        id: Uuid,
        value: &str,
        chapter: Bound,
        now: UtcMs,
        many: bool,
    ) -> Result<(Uuid, Vec<RowChange>), AppError> {
        let parsed = validate(value)?;
        self.view.required(chapter, "start")?;
        if !many {
            let mut here = self.series.load(self.tx, self.context_id)?;
            here.retain(|fact| fact.only_here() && fact.start == chapter);
            if let Some(other) = here.iter().find(|fact| fact.value != parsed) {
                return Err(AppError::new("conflict.state").with_detail(other.id.to_string()));
            }
            if let Some(same) = here.first() {
                return Ok((same.id, vec![]));
            }
        }
        let row = self.insert(id, value, chapter, chapter, now)?;
        Ok((id, vec![row]))
    }
}

/// Phần chắc chắn phủ trong mạch kể đang có, nửa mở. Biên ở Lưu trữ tính từ đơn vị kế tiếp.
pub(super) struct CertainUnits {
    first: u64,
    after: u64,
    /// Biên đầu ở Lưu trữ, nên chỗ bắt đầu chỉ là tạm tính.
    moved_start: bool,
}

impl CertainUnits {
    pub(super) fn of(v: &View, start: Bound, end: Bound) -> Option<Self> {
        let extent = v.span(start, end);
        let first = extent.start?;
        let past = v.last_unit()? + 1;
        let after = match end {
            Bound::Ongoing => past,
            Bound::Unknown => extent.sure? + 1,
            _ => extent.end?,
        };
        Some(Self {
            first,
            after: after.min(past),
            moved_start: v.kept.spot(start).is_some(),
        })
    }
    pub(super) fn meets(&self, other: &Self) -> bool {
        self.first.max(other.first) < self.after.min(other.after)
    }
}

/// Đánh dấu gỡ kèm lý do, hoặc lấy lại khi `removed` trống.
pub(super) fn mark_removed(
    tx: &Transaction,
    id: Uuid,
    removed: Option<(UtcMs, Removal)>,
) -> Result<(), AppError> {
    tx.prepare_cached(
        "UPDATE moc_fact_states SET removed_utc_ms=?, removed_reason_code=? WHERE fact_id=?",
    )?
    .execute(params![
        removed.map(|(at, _)| at),
        removed.map(|(_, reason)| reason.code()),
        id.as_bytes()
    ])?;
    Ok(())
}

impl Facts<'_, '_> {
    pub(super) fn chain<'a>(&'a self, view: &'a View) -> Chain<'a, 'a> {
        Chain {
            tx: self.tx,
            context_id: self.context_id,
            view,
            series: Series::Fact {
                profile: view.profile,
                attribute_code: self.attribute_code,
            },
        }
    }

    pub(super) fn is_many(&self, v: &View) -> bool {
        v.many.contains(self.attribute_code)
    }

    // Ở trường nhiều điều, cùng một điều không ghi hai lần cho cùng một chỗ. Lỗi kèm ID bản ghi đã có.
    // `edited` là bản ghi đang sửa: bỏ qua chính nó và những bản nó đã trùng sẵn, để vẫn kết thúc được.
    // Bản có biên đầu ở Lưu trữ không tính là trùng: tác giả ghi lại điều đó từ Chương còn dùng được.
    pub(super) fn require_new_item(
        &self,
        v: &View,
        value: &str,
        start: Bound,
        end: Bound,
        edited: Option<&Fact>,
    ) -> Result<(), AppError> {
        let value = validate(value)?;
        let sure = |start, end| CertainUnits::of(v, start, end).filter(|units| !units.moved_start);
        let repeats = |fact: &Fact, value: &Value, start, end| {
            fact.value == *value
                && sure(start, end)
                    .zip(sure(fact.start, fact.end))
                    .is_some_and(|(units, known)| units.meets(&known))
        };
        for fact in self.load(v.profile)? {
            let known = edited.is_some_and(|old| {
                old.id == fact.id || repeats(&fact, &old.value, old.start, old.end)
            });
            if !known && repeats(&fact, &value, start, end) {
                return Err(AppError::new("conflict.state").with_detail(fact.id.to_string()));
            }
        }
        Ok(())
    }

    /// Ghi giá trị chỉ trong một Chương, không đổi giá trị ở Chương nào khác và không cắt khoảng nào.
    /// Hoàn tác là gỡ một hàng. Chương không có trong mạch kể trả notfound.object.
    /// Gửi lại cùng `op_id` như [`Self::record_span`]. Trả conflict.state kèm ID bản ghi đang có khi
    /// trường một giá trị đã có điều khác chỉ trong Chương đó, hay trường nhiều điều đã có điều này.
    pub fn record_here(
        &self,
        op_id: OpId,
        value: &str,
        chapter: ChapterId,
        now: UtcMs,
    ) -> Result<FactChange, AppError> {
        let v = self.view(true)?;
        let bound = Bound::Chapter(chapter);
        if let Some(id) = self.replayed(&v, op_id, value, bound, Some(bound))? {
            return self.finish(&v, id, vec![], now);
        }
        let many = self.is_many(&v);
        if many {
            self.require_new_item(&v, value, bound, bound, None)?;
        }
        let (id, rows) = self
            .chain(&v)
            .record_here(op_id.0, value, bound, now, many)?;
        self.finish(&v, id, rows, now)
    }

    /// Ghi khoảng độc lập, `op_id` làm ID bản ghi. Biên sai thứ tự hoặc ngoài miền trả input.invalid.
    /// Trường nhiều điều đã có đúng điều đó ở một chỗ của khoảng thì trả conflict.state kèm ID bản ghi.
    /// Gửi lại cùng nội dung trả ID cũ kèm thay đổi trống; khác nội dung trả conflict.state.
    pub fn record_span(
        &self,
        op_id: OpId,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<FactChange, AppError> {
        let v = self.view(true)?;
        if let Some(id) = self.replayed(&v, op_id, value, start, Some(end))? {
            return self.finish(&v, id, vec![], now);
        }
        if self.is_many(&v) {
            self.require_new_item(&v, value, start, end, None)?;
        }
        let row = self
            .chain(&v)
            .record_span(op_id.0, value, start, end, now)?;
        self.finish(&v, row.fact_id, vec![row], now)
    }

    /// Cắt các khoảng chắc chắn phủ mốc. Nhiều đầu trùng trả input.invalid để giữ căn cứ.
    /// Gửi lại cùng `op_id` như [`Self::record_span`]. Trùng đầu thì sửa hàng đang có, không dùng `op_id`.
    /// Trường nhiều điều thì thêm một điều còn tiếp diễn, không cắt điều nào, lỗi như ghi khoảng.
    /// Bên gọi phải hủy giao dịch khi có lỗi.
    pub fn record_from(
        &self,
        op_id: OpId,
        value: &str,
        start: Bound,
        now: UtcMs,
    ) -> Result<FactChange, AppError> {
        let v = self.view(true)?;
        if let Some(id) = self.replayed(&v, op_id, value, start, None)? {
            return self.finish(&v, id, vec![], now);
        }
        if self.is_many(&v) {
            v.required(start, "start")?;
            self.require_new_item(&v, value, start, Bound::Ongoing, None)?;
            let row = self
                .chain(&v)
                .record_span(op_id.0, value, start, Bound::Ongoing, now)?;
            return self.finish(&v, row.fact_id, vec![row], now);
        }
        let (id, rows) = self.chain(&v).record_from(op_id.0, value, start, now)?;
        self.finish(&v, id, rows, now)
    }

    /// Đánh dấu gỡ, không xóa hàng và không kéo dài hàng trước. Gỡ lại giữ giờ của lần đầu.
    /// Sai đích trả notfound.object.
    pub fn remove_fact(&self, id: Uuid, now: UtcMs) -> Result<(), AppError> {
        self.set_removed(id, Some(now), now)
    }

    /// Trả đúng hàng đã gỡ, không sửa hàng khác kể cả khi hai giá trị phủ cùng chỗ.
    /// Lấy lại hàng đang dùng không ghi gì. Sai đích trả notfound.object.
    pub fn restore_fact(&self, id: Uuid, now: UtcMs) -> Result<(), AppError> {
        self.set_removed(id, None, now)
    }

    fn set_removed(&self, id: Uuid, removed: Option<UtcMs>, now: UtcMs) -> Result<(), AppError> {
        let v = self.view(true)?;
        let fact = self.find(&v, id)?.ok_or_else(missing)?;
        if fact.removed_utc_ms.is_some() != removed.is_some() {
            mark_removed(self.tx, id, removed.map(|at| (at, Removal::Author)))?;
            self.refresh(&v, now)?;
        }
        Ok(())
    }

    /// Mọi bản ghi của phạm vi đang mở, gồm cả bản ghi đã gỡ.
    pub(super) fn load_all(&self, v: &View) -> Result<Vec<Fact>, AppError> {
        Fact::load(
            self.tx,
            self.context_id,
            Some(v.profile),
            Some(self.attribute_code),
            Rows::All,
        )
    }

    pub(super) fn find(&self, v: &View, id: Uuid) -> Result<Option<Fact>, AppError> {
        Ok(self.load_all(v)?.into_iter().find(|f| f.id == id))
    }
}
