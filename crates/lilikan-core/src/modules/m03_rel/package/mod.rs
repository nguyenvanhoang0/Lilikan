//! M3 · Trao đổi loại quan hệ và quan hệ v1 (phiếu P-M84). N1 giữ giao dịch, dữ liệu neo và sổ đối tượng.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    common::error::{AppError, FieldError},
    foundation::n1_vault::{
        import::{ImportComparison, ImportLoadContext, ImportMetadata},
        package::{
            ExternalObject, IncomingSupport, ModuleRecords, PackageCodec, PackageSelection,
            RestoreCodec,
        },
    },
};

mod capture;
mod load;
mod wire;

const NAME: &str = "m03_rel";
const TYPE_KIND: &str = "rel_type";
const RELATION_KIND: &str = "rel_relation";
const PROFILE_KIND: &str = "wiki_profile";
const SCENE_KIND: &str = "tl_scene";
// Một dòng cho cả bước nạp khoảng ở cảnh của lượt nhập.
const SPANS_RECEIPT: &str = "rel_spans";

/// Chụp và nạp loại quan hệ, quan hệ kèm khoảng và nhật ký chuyển loại, kể cả khi tính năng tắt.
/// Bản ghi sai hoặc kho có bảng M3 mà codec chưa mang thì trả `io.unreadable`.
pub struct RelationPackageCodec;

fn bad(field: &str) -> AppError {
    AppError::new("io.unreadable").with_detail(format!("Invalid relation field: {field}"))
}

fn unsupported(field: String) -> AppError {
    let mut error = bad(&field);
    error.fields = Some(vec![FieldError {
        field,
        reason_key: "unsupported_table".into(),
    }]);
    error
}

fn id(record: &Value, field: &str) -> Result<Uuid, AppError> {
    record[field]
        .as_str()
        .and_then(|text| Uuid::parse_str(text).ok())
        .ok_or_else(|| bad(field))
}

fn items<'a>(record: &'a Value, field: &str) -> Result<&'a [Value], AppError> {
    record[field]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| bad(field))
}

impl PackageCodec for RelationPackageCodec {
    fn name(&self) -> &str {
        NAME
    }

    fn capture(
        &self,
        db: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        capture::collect(db, selection)
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        wire::targets(record)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        wire::validate(record)
    }
}

impl RestoreCodec for RelationPackageCodec {
    fn preview_metadata(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportMetadata, AppError> {
        // Tên hai đầu thuộc Wiki, codec không có cổng đọc Wiki nên chỉ gọi tên loại.
        let title = if record["kind"] == TYPE_KIND {
            record["name"].as_str().map(str::to_owned)
        } else {
            db.prepare_cached("SELECT name FROM rel_types WHERE type_id=?1")?
                .query_row([id(record, "type_id")?.as_bytes()], |row| row.get(0))
                .optional()?
        };
        Ok(ImportMetadata {
            title,
            ..Default::default()
        })
    }

    fn supports_incoming(
        &self,
        _db: &Connection,
        record: &Value,
        _group: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::for_kind(
            record["kind"] == TYPE_KIND || record["kind"] == RELATION_KIND,
        ))
    }

    fn name(&self) -> &str {
        NAME
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        wire::targets(record)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        wire::validate(record)
    }

    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        if record["kind"] != RELATION_KIND {
            return Ok(Vec::new());
        }
        let mut result = Vec::new();
        for end in wire::ENDS {
            if !record[end.outside].is_null() {
                result.push(ExternalObject {
                    id: id(record, end.outside)?,
                    kind: PROFILE_KIND.to_owned(),
                    owner_scope_id: None,
                    purged: record[end.state] == wire::PURGED,
                });
            }
        }
        Ok(result)
    }

    fn required_targets(&self, record: &Value) -> Result<Vec<(String, Uuid)>, AppError> {
        if record["kind"] != RELATION_KIND {
            return Ok(Vec::new());
        }
        let mut result = Vec::new();
        for span in items(record, "spans")? {
            for field in wire::SCENE_FIELDS {
                if !span[field].is_null() {
                    result.push((SCENE_KIND.to_owned(), id(span, field)?));
                }
            }
        }
        Ok(result)
    }

    fn links_receipt_key(&self) -> Option<&'static str> {
        Some(SPANS_RECEIPT)
    }

    /// Khoảng trỏ được sang cảnh của M4, mà M4 nạp sau M3.
    fn load_links(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        context: Option<&ImportLoadContext>,
    ) -> Result<usize, AppError> {
        load::write_scene_spans(tx, records, context)
    }

    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        load::write(tx, records, &BTreeSet::new(), None)
    }

    fn load_import(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::write(tx, records, &BTreeSet::new(), Some(context))
    }

    fn load_import_with_replacements(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        replacements: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::write(tx, records, replacements, Some(context))
    }

    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        Ok(if load::matches(db, record)? {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        load::verify(db, records, None)
    }

    fn verify_import(
        &self,
        db: &Connection,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load::verify(db, records, Some(context))
    }

    fn remap_merge_part(
        &self,
        log: &Value,
        ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<Option<Value>, AppError> {
        super::merge::remap_log(log, ids).map_err(|_| bad("merge_log"))
    }
}

/// ID khoảng của bản sao. Suy từ ID mới của quan hệ để lượt chạy tiếp và nhật ký gộp ra cùng một ID.
pub(super) fn copied_span(relation: Uuid, span: Uuid) -> Uuid {
    Uuid::new_v5(&relation, format!("span_id:{span}").as_bytes())
}
