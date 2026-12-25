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
        let mut q = tx.prepare(&format!(
            "SELECT fact_id, value, start_mode, start_chapter_id, start_scene_id,
                    end_mode, end_chapter_id, end_scene_id, attribute_code, profile_id,
                    removed_utc_ms
             FROM moc_fact_states
             WHERE context_id=?1 AND {by_profile} AND (?3 IS NULL OR attribute_code=?3) AND line_id IS NULL
               AND (?4 OR removed_utc_ms IS NULL)
               AND start_mode IN ('chapter','scene','unknown')
               AND end_mode IN ('chapter','scene','unknown','ongoing')
             ORDER BY fact_id"
        ))?;
        let mut rows = q.query(params![
            context_id.to_bytes(),
            profile.as_ref().map(Uuid::as_bytes),
            attribute_code,
            include_removed
        ])?;
        let mut facts = vec![];
        while let Some(r) = rows.next()? {
            facts.push(Fact {
                profile: Uuid::from_bytes(r.get(9)?),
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

impl Facts<'_, '_> {
    fn insert(
        &self,
        profile: Uuid,
        value: &str,
        start: Bound,
        end: Bound,
        now: UtcMs,
    ) -> Result<Uuid, AppError> {
        let id = Uuid::new_v4();
        let s = start.columns()?;
        let e = end.columns()?;
        self.tx.execute(
            "INSERT INTO moc_fact_states
                (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                 start_mode, start_chapter_id, start_scene_id,
                 end_mode, end_chapter_id, end_scene_id, basis_code, created_utc_ms)
             VALUES (?, ?, ?, 'wiki_profile', ?, ?, ?, ?, ?, ?, ?, ?, 'author', ?)",
            params![
                id.as_bytes(),
                self.context_id.to_bytes(),
                profile.as_bytes(),
                self.attribute_code,
                value,
                s.mode,
                s.chapter,
                s.scene,
                e.mode,
                e.chapter,
                e.scene,
                now
            ],
        )?;
        Ok(id)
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
        self.insert(v.profile, value, start, end, now)
    }

    /// Cắt các khoảng chắc chắn phủ mốc. Nhiều đầu trùng trả input.invalid để giữ căn cứ.
    /// Bên gọi phải hủy giao dịch khi có lỗi.
    pub fn record_from(&self, value: &str, start: Bound, now: UtcMs) -> Result<Uuid, AppError> {
        let v = self.view(true)?;
        validate(value)?;
        let i = v.required(start, "start")?;
        let mut same = None;
        let mut next = None;
        let mut cut = vec![];
        for fact in self.load(v.profile)? {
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
            } else if matches!(fact.coverage(&v, i), Coverage::Certain) {
                cut.push(fact.id)
            }
        }
        let e = start.columns()?;
        for id in cut {
            self.tx.execute(
                "UPDATE moc_fact_states SET end_mode=?, end_chapter_id=?, end_scene_id=?
                 WHERE fact_id=?",
                params![e.mode, e.chapter, e.scene, id.as_bytes()],
            )?;
        }
        if let Some(id) = same {
            self.tx.execute(
                "UPDATE moc_fact_states SET value=? WHERE fact_id=?",
                params![value, id.as_bytes()],
            )?;
            return Ok(id);
        }
        self.insert(
            v.profile,
            value,
            start,
            next.map_or(Bound::Ongoing, |(_, b)| b),
            now,
        )
    }

    /// Đánh dấu gỡ, không xóa hàng và không kéo dài hàng trước. Gỡ lại giữ giờ của lần đầu.
    /// Sai đích trả notfound.object.
    pub fn remove_fact(&self, id: Uuid, now: UtcMs) -> Result<(), AppError> {
        self.set_removed(id, Some(now))
    }

    /// Trả đúng hàng đã gỡ, không sửa hàng khác kể cả khi hai giá trị phủ cùng chỗ.
    /// Lấy lại hàng đang dùng không ghi gì. Sai đích trả notfound.object.
    // Giờ lấy lại chưa lưu ở đâu. Còn lại: P-M69 dùng để đóng việc cần xử lý.
    pub fn restore_fact(&self, id: Uuid, _now: UtcMs) -> Result<(), AppError> {
        self.set_removed(id, None)
    }

    fn set_removed(&self, id: Uuid, removed: Option<UtcMs>) -> Result<(), AppError> {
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
        }
        Ok(())
    }
}
