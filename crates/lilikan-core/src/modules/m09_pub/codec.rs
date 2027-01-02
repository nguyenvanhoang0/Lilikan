//! Trao đổi M9 trong giao dịch của N1, độc lập với cờ bật mô-đun.
mod load;
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        import::{ImportComparison, ImportLoadContext},
        package::{IncomingSupport, ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
    },
};
use rusqlite::{Connection, Transaction, types::ValueRef};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use uuid::Uuid;

/// Codec gói tiến độ và đăng kỳ phiên bản 1.
pub struct PubPackageCodec;

fn invalid() -> AppError {
    AppError::new("io.unreadable").with_detail("Invalid publishing record")
}
fn uuid(v: &Value) -> Result<Uuid, AppError> {
    v.as_str()
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(invalid)
}

// Cột đầu là khóa, đổi tên thành id khi trao đổi. Chỉ dùng tên cột cố định.
#[derive(Clone, Copy)]
struct Table {
    kind: &'static str,
    name: &'static str,
    columns: &'static str,
}
const TARGET: Table = Table {
    kind: "pub_target",
    name: "pub_targets",
    columns: "target_id,story_id,name,platform_code,is_default,created_utc_ms",
};
const TABLES: [Table; 5] = [
    TARGET,
    Table {
        kind: "pub_edition",
        name: "pub_editions",
        columns: "edition_id,target_id,name,language_tag",
    },
    Table {
        kind: "pub_readiness",
        name: "pub_readiness",
        columns: "progress_id,target_id",
    },
    Table {
        kind: "pub_schedule",
        name: "pub_schedule",
        columns: "schedule_id,target_id,chapter_id,due_day,rule,state",
    },
    Table {
        kind: "pub_record",
        name: "pub_records",
        columns: "publication_id,context_id,chapter_id,target_id,edition_id,language_tag,record_kind,replaces_publication_id,published_utc_ms,published_link,unbound,recorded_utc_ms,tz_offset_min,voided_utc_ms,batch_id,recorded_series,recorded_chapter_no",
    },
];
// Giữ nguyên dạng gói v1 cũ khi các trường thêm sau chưa có giá trị.
const OPTIONAL_FIELDS: [&str; 6] = [
    "recorded_utc_ms",
    "tz_offset_min",
    "voided_utc_ms",
    "batch_id",
    "recorded_series",
    "recorded_chapter_no",
];

fn normalize_optional(row: &mut Value) {
    if row["kind"] == "pub_record"
        && let Some(fields) = row.as_object_mut()
    {
        for key in OPTIONAL_FIELDS {
            if fields.get(key).is_some_and(Value::is_null) {
                fields.remove(key);
            }
        }
    }
}

impl Table {
    fn key(self) -> &'static str {
        self.columns.split(',').next().unwrap_or_default()
    }
    fn fields(self) -> impl Iterator<Item = &'static str> {
        std::iter::once("id").chain(self.columns.split(',').skip(1))
    }
    fn read(self, c: &Connection, column: &str, id: Uuid) -> Result<Vec<Value>, AppError> {
        let sql = format!(
            "SELECT {} FROM {} WHERE {}=?1 ORDER BY {}",
            self.columns,
            self.name,
            column,
            self.key()
        );
        let mut stmt = c.prepare_cached(&sql)?;
        let mut rows = stmt.query([id.as_bytes()])?;
        let mut out = vec![];
        while let Some(row) = rows.next()? {
            let mut v = json!({"kind":self.kind,"codec_version":1});
            for (i, key) in self.fields().enumerate() {
                v[key] = match row.get_ref(i)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Blob(_) => json!(Uuid::from_bytes(row.get(i)?)),
                    ValueRef::Text(_) => json!(row.get::<_, String>(i)?),
                    ValueRef::Integer(x) => json!(x),
                    _ => return Err(invalid()),
                };
            }
            if self.kind == "pub_record" {
                let revisions = c
                    .prepare_cached(
                        "SELECT position,doc_id,revision_id FROM pub_record_revisions
     WHERE publication_id=?1 ORDER BY position",
                    )?
                    .query_map([row.get::<_, [u8; 16]>(0)?], |r| {
                        Ok(json!({
                            "position":r.get::<_,i64>(0)?,
                            "doc_id":Uuid::from_bytes(r.get(1)?),
                            "revision_id":Uuid::from_bytes(r.get(2)?)
                        }))
                    })?
                    .collect::<Result<Vec<_>, _>>()?;
                v["revisions"] = Value::Array(revisions);
                normalize_optional(&mut v);
            }
            out.push(v);
        }
        Ok(out)
    }
}
fn table(v: &Value) -> Result<Table, AppError> {
    TABLES
        .into_iter()
        .find(|t| v["kind"] == t.kind)
        .ok_or_else(invalid)
}
fn references(v: &Value) -> &'static [(&'static str, &'static str)] {
    match v["kind"].as_str() {
        Some("pub_target") => &[("story_id", "story"), ("owner_scope_id", "scope")],
        Some("pub_record") => &[
            ("target_id", "pub_target"),
            ("chapter_id", "chapter"),
            ("context_id", "context"),
            ("edition_id", "pub_edition"),
            ("revisions[].doc_id", "doc"),
            ("revisions[].revision_id", "doc_revision"),
        ],
        Some("pub_schedule") => &[("target_id", "pub_target"), ("chapter_id", "chapter")],
        _ => &[("target_id", "pub_target")],
    }
}
impl PackageCodec for PubPackageCodec {
    fn capture_parent(&self, row: &Value) -> Option<(&'static str, &'static str)> {
        self.import_parent(row)
    }
    fn name(&self) -> &str {
        "m09_pub"
    }
    fn reference_targets(&self, v: &Value) -> &'static [(&'static str, &'static str)] {
        references(v)
    }
    fn validate(&self, v: &Value) -> Result<(), AppError> {
        validate(v)
    }
    fn capture(
        &self,
        c: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut out = ModuleRecords::default();
        check_tables(c)?;
        let mut stmt =
            c.prepare("SELECT target_id,story_id FROM pub_targets ORDER BY target_id")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let target = Uuid::from_bytes(row.get(0)?);
            if !selection.contains_scope(Uuid::from_bytes(row.get(1)?))
                && !selection.contains_object(target)
            {
                continue;
            }
            for t in TABLES {
                out.records.extend(t.read(c, "target_id", target)?);
            }
        }
        for v in &mut out.records {
            // N1 dùng phạm vi chủ để sao chép cả đích chưa có bản ghi con.
            if v["kind"] == TARGET.kind {
                v["owner_scope_id"] = v["story_id"].clone();
            }
            check_revisions(c, selection, v)?;
        }
        Ok(out)
    }
}
fn validate(v: &Value) -> Result<(), AppError> {
    let t = table(v)?;
    if v["codec_version"] != 1 {
        return Err(invalid());
    }
    // Bản ghi v1 cũ chỉ có story_id. Nếu có cả hai thì phải cùng chủ.
    if t.kind == TARGET.kind
        && v.get("owner_scope_id")
            .is_some_and(|owner| owner != &v["story_id"])
    {
        return Err(invalid());
    }
    for key in t.fields() {
        if OPTIONAL_FIELDS.contains(&key) && v[key].is_null() {
            continue;
        }
        let x = v.get(key).ok_or_else(invalid)?;
        if x.is_null()
            && (matches!(
                key,
                "platform_code"
                    | "edition_id"
                    | "replaces_publication_id"
                    | "published_link"
                    | "due_day"
                    | "rule"
            ) || (t.kind == "pub_schedule" && key == "chapter_id"))
        {
            continue;
        }
        let valid = match key {
            "id" => uuid(x).is_ok(),
            _ if key.ends_with("_id") => uuid(x).is_ok(),
            "is_default" | "unbound" => x == 0 || x == 1,
            "published_utc_ms" | "created_utc_ms" | "recorded_utc_ms" | "voided_utc_ms" => {
                x.is_i64()
            }
            "recorded_chapter_no" => x.as_i64().is_some_and(|n| n >= 0),
            "tz_offset_min" => x
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .is_some_and(|n| super::OFFSET_MINUTES.contains(&n)),
            "record_kind" => matches!(x.as_str(), Some("publish" | "unpublish" | "republish")),
            "state" => matches!(x.as_str(), Some("planned" | "done" | "skipped")),
            "rule" => x
                .as_str()
                .is_some_and(|s| serde_json::from_str::<Value>(s).is_ok()),
            _ => x.is_string(),
        };
        if !valid {
            return Err(invalid());
        }
    }
    if t.kind == "pub_schedule" && v["rule"].is_null() && v["due_day"].is_null() {
        return Err(invalid());
    }
    if t.kind == "pub_record" {
        // Số không biết thuộc dãy nào, hay dãy không có số, đều không hiện đúng được.
        if v["recorded_series"].is_null() != v["recorded_chapter_no"].is_null() {
            return Err(invalid());
        }
        let revs = v["revisions"].as_array().ok_or_else(invalid)?;
        if (v["unbound"] == 1 || v["record_kind"] == "unpublish") && !revs.is_empty() {
            return Err(invalid());
        }
        let mut seen = BTreeSet::new();
        for rev in revs {
            uuid(&rev["doc_id"])?;
            uuid(&rev["revision_id"])?;
            if !seen.insert(rev["position"].as_i64().ok_or_else(invalid)?) {
                return Err(invalid());
            }
        }
    }
    Ok(())
}
impl RestoreCodec for PubPackageCodec {
    fn preview_metadata(
        &self,
        _: &Connection,
        row: &Value,
    ) -> Result<crate::foundation::n1_vault::import::ImportMetadata, AppError> {
        Ok(crate::foundation::n1_vault::import::ImportMetadata {
            title: row["name"].as_str().map(str::to_owned),
            ..Default::default()
        })
    }

    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::for_kind(
            TABLES.iter().any(|t| record["kind"] == t.kind),
        ))
    }

    fn parent_copy_block_reason(&self, record: &Value) -> Option<&'static str> {
        // ID con là mốc của N2. M9 không tạo mốc khi sao chép đích.
        (record["kind"] == "pub_readiness").then_some("pub_readiness")
    }

    fn optional_reference_targets(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str)] {
        // Tiền nhiệm chỉ có ở kho được kiểm cùng đích khi xếp chuỗi.
        if record["kind"] == "pub_record" {
            &[("replaces_publication_id", "pub_record")]
        } else {
            &[]
        }
    }

    fn name(&self) -> &str {
        "m09_pub"
    }
    fn reference_targets(&self, v: &Value) -> &'static [(&'static str, &'static str)] {
        references(v)
    }
    fn import_child_present(&self, db: &Connection, row: &Value) -> Result<Option<bool>, AppError> {
        let t = table(row)?;
        let sql = format!(
            "SELECT EXISTS(SELECT 1 FROM {} WHERE {}=?1)",
            t.name,
            t.key()
        );
        let id = uuid(&row["id"])?;
        Ok(Some(
            db.prepare_cached(&sql)?
                .query_row([id.as_bytes()], |r| r.get(0))?,
        ))
    }
    fn import_parent(&self, r: &Value) -> Option<(&'static str, &'static str)> {
        (r["kind"] != "pub_target").then_some(("target_id", "pub_target"))
    }
    fn validate(&self, v: &Value) -> Result<(), AppError> {
        validate(v)
    }
    fn load(&self, c: &Transaction<'_>, r: &[Value]) -> Result<(), AppError> {
        load::write(c, r, &BTreeSet::new(), &ImportLoadContext::default(), false)?;
        // Dựng kho phải giữ nguyên từng cờ, kể cả khi gói không có mặc định.
        for row in r {
            if self.matches_existing(c, row)? != ImportComparison::Same {
                return Err(invalid());
            }
        }
        Ok(())
    }
    fn load_import(
        &self,
        c: &Transaction<'_>,
        r: &[Value],
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::write(c, r, &BTreeSet::new(), ctx, true)
    }
    fn load_import_with_replacements(
        &self,
        c: &Transaction<'_>,
        r: &[Value],
        ids: &BTreeSet<Uuid>,
        ctx: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::write(c, r, ids, ctx, true)
    }
    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        Ok(if matches_row(db, record, false)? {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }

    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<(), AppError> {
        // Khi nhập, write đã kiểm chính xác ID được chọn trong cùng giao dịch.
        // Có thể giữ cờ máy nếu gói không đưa vào đích mặc định cho Truyện.
        for row in rows {
            let keep_local = row["kind"] == "pub_target"
                && row["is_default"] == 0
                && !rows.iter().any(|r| {
                    r["kind"] == "pub_target"
                        && r["story_id"] == row["story_id"]
                        && r["is_default"] == 1
                });
            if !matches_row(db, row, keep_local)? {
                return Err(
                    invalid().with_detail(format!("Publishing record differs: {}", row["kind"]))
                );
            }
        }
        Ok(())
    }
}

fn matches_row(db: &Connection, row: &Value, keep_local: bool) -> Result<bool, AppError> {
    let t = table(row)?;
    let Some(mut actual) = t.read(db, t.key(), uuid(&row["id"])?)?.pop() else {
        return Ok(false);
    };
    if t.kind == TARGET.kind && row.get("owner_scope_id").is_some() {
        actual["owner_scope_id"] = actual["story_id"].clone();
    }
    let mut expected = row.clone();
    normalize_optional(&mut expected);
    if keep_local {
        expected["is_default"] = actual["is_default"].clone();
    }
    if let Some(revs) = expected.get_mut("revisions").and_then(Value::as_array_mut) {
        revs.sort_by_key(|r| r["position"].as_i64());
    }
    Ok(actual == expected)
}

// Bảng mới chưa có hợp đồng phạm vi. Kiểm toàn kho, kể cả khi chọn một Truyện.
fn check_tables(c: &Connection) -> Result<(), AppError> {
    let mut stmt = c.prepare(
        "SELECT name FROM sqlite_schema WHERE type='table' AND name GLOB 'pub_*' ORDER BY name",
    )?;
    for name in stmt.query_map([], |r| r.get::<_, String>(0))? {
        let name = name?;
        if name == "pub_record_revisions" || TABLES.iter().any(|t| t.name == name) {
            continue;
        }
        let quoted = name.replace('"', "\"\"");
        if c.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM \"{quoted}\" LIMIT 1)"),
            [],
            |r| r.get::<_, bool>(0),
        )? {
            let mut error = invalid();
            error.fields = Some(vec![crate::common::error::FieldError {
                field: name,
                reason_key: "unsupported_table".into(),
            }]);
            return Err(error);
        }
    }
    Ok(())
}

fn check_revisions(
    c: &Connection,
    selection: &PackageSelection,
    v: &Value,
) -> Result<(), AppError> {
    let Some(revs) = v["revisions"].as_array() else {
        return Ok(());
    };
    for r in revs {
        let doc = uuid(&r["doc_id"])?;
        let revision = uuid(&r["revision_id"])?;
        if !selection.contains_object(doc)
            || !c
                .prepare_cached(
                    "SELECT EXISTS(SELECT 1 FROM doc_revisions WHERE doc_id=?1 AND revision_id=?2)",
                )?
                .query_row([doc.as_bytes(), revision.as_bytes()], |r| {
                    r.get::<_, bool>(0)
                })?
        {
            return Err(invalid().with_detail(format!(
                "Publication revision outside package: {doc}/{revision}"
            )));
        }
    }
    Ok(())
}
