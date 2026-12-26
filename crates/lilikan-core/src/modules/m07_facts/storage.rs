//! Đọc và ghi riêng dòng chính của M7 trong giao dịch của bên gọi.
use super::*;

fn decode(row: &rusqlite::Row<'_>, col: usize) -> rusqlite::Result<Bound> {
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
            false,
        )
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
        include_removed: bool,
    ) -> Result<Vec<Self>, AppError> {
        // Tách hai dạng lọc để lượt đọc một hồ sơ vẫn dùng chỉ mục theo hồ sơ.
        let by_profile = if profile.is_some() {
            "profile_id=?2"
        } else {
            "?2 IS NULL"
        };
        Self::read(
            tx,
            &format!(
                "SELECT fact_id, value, {BOUNDS}, attribute_code, profile_id, removed_utc_ms
                 FROM moc_fact_states
                 WHERE context_id=?1 AND {by_profile} AND (?3 IS NULL OR attribute_code=?3)
                   AND (?4 OR removed_utc_ms IS NULL)
                   AND {READABLE}
                 ORDER BY fact_id"
            ),
            params![
                context_id.to_bytes(),
                profile.as_ref().map(Uuid::as_bytes),
                attribute_code,
                include_removed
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
            } => Fact::load(tx, context_id, Some(profile), Some(attribute_code), false),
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

fn validate(value: &str) -> Result<(), AppError> {
    static SCHEMA: std::sync::LazyLock<Option<jsonschema::Validator>> =
        std::sync::LazyLock::new(value_schema);
    let value: Value = serde_json::from_str(value).map_err(|_| invalid("value", "invalid"))?;
    let validator = SCHEMA
        .as_ref()
        .ok_or_else(|| AppError::new("internal.bug"))?;
    if value.is_null() || validator.is_valid(&value) {
        Ok(())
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
    fn insert(&self, value: &str, start: Bound, end: Bound, now: UtcMs) -> Result<Uuid, AppError> {
        let id = Uuid::new_v4();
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
        Ok(id)
    }

    pub(super) fn record_span(
        &self,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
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
        self.insert(value, start, end, now)
    }

    pub(super) fn record_from(
        &self,
        value: &str,
        start: Bound,
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
        let v = self.view;
        validate(value)?;
        let i = v.required(start, "start")?;
        let mut same = None;
        let mut next = None;
        let mut cut = vec![];
        for fact in self.series.load(self.tx, self.context_id)? {
            let Some(j) = v.index(fact.start) else {
                continue;
            };
            if j == i {
                if same.replace(fact.id).is_some() {
                    return Err(invalid("start", "invalid"));
                }
            } else if j > i {
                if next.is_none_or(|(k, _)| j < k) {
                    next = Some((j, fact.start))
                }
            } else if matches!(fact.coverage(v, i), Coverage::Certain) {
                cut.push(fact.id)
            }
        }
        let (table, key) = self.series.table();
        let e = start.columns()?;
        for id in cut {
            self.tx.execute(
                &format!(
                    "UPDATE {table} SET end_mode=?, end_chapter_id=?, end_scene_id=? WHERE {key}=?"
                ),
                params![e.mode, e.chapter, e.scene, id.as_bytes()],
            )?;
        }
        if let Some(id) = same {
            self.tx.execute(
                &format!("UPDATE {table} SET value=? WHERE {key}=?"),
                params![value, id.as_bytes()],
            )?;
            return Ok(id);
        }
        let end = next.map_or(Bound::Ongoing, |(_, b)| b);
        self.insert(value, start, end, now)
    }
}

impl Facts<'_, '_> {
    fn chain<'a>(&'a self, view: &'a View) -> Chain<'a, 'a> {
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

    /// Ghi khoảng độc lập. Biên sai thứ tự hoặc ngoài miền trả input.invalid.
    pub fn record_span(
        &self,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
        let v = self.view(true)?;
        let id = self.chain(&v).record_span(value, start, end, now)?;
        self.refresh(&v, now)?;
        Ok(id)
    }

    /// Cắt các khoảng chắc chắn phủ mốc. Nhiều đầu trùng trả input.invalid để giữ căn cứ.
    /// Bên gọi phải hủy giao dịch khi có lỗi.
    pub fn record_from(&self, value: &str, start: Bound, now: UtcMs) -> Result<Uuid, AppError> {
        let v = self.view(true)?;
        let id = self.chain(&v).record_from(value, start, now)?;
        self.refresh(&v, now)?;
        Ok(id)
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
        let fact = Fact::load(
            self.tx,
            self.context_id,
            Some(v.profile),
            Some(self.attribute_code),
            true,
        )?
        .into_iter()
        .find(|f| f.id == id)
        .ok_or_else(missing)?;
        if fact.removed_utc_ms.is_some() != removed.is_some() {
            self.tx.execute(
                "UPDATE moc_fact_states SET removed_utc_ms=? WHERE fact_id=?",
                params![removed, id.as_bytes()],
            )?;
            self.refresh(&v, now)?;
        }
        Ok(())
    }
}
