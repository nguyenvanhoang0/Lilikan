//! M3 · Trao đổi loại quan hệ, quan hệ (phiếu P-M84), thang cấp bậc và cây kỹ năng (P-M96) v1. N1 giữ giao dịch, dữ liệu neo và sổ đối tượng.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    common::error::{AppError, FieldError},
    foundation::n1_vault::{
        import::{ImportChoices, ImportComparison, ImportLoadContext, ImportMetadata},
        package::{
            ExternalObject, IncomingSupport, ModuleRecords, PackageCodec, PackageSelection,
            RestoreCodec,
        },
    },
};

mod capture;
mod load;
mod progress;
mod progress_wire;
mod wire;

const NAME: &str = "m03_rel";
const TYPE_KIND: &str = "rel_type";
const RELATION_KIND: &str = "rel_relation";
const SYSTEM_KIND: &str = "rel_rank_system";
const TREE_KIND: &str = "rel_skill_tree";
// Bản ghi con của hồ sơ, không có dòng trong sổ đối tượng.
const HOLDER_KIND: &str = "rel_holder";
const PROFILE_KIND: &str = "wiki_profile";
const SCENE_KIND: &str = "tl_scene";
// Một dòng cho cả bước nạp khoảng, lần giữ và lần học ở cảnh của lượt nhập.
const SPANS_RECEIPT: &str = "rel_spans";

/// Chụp và nạp loại quan hệ, quan hệ kèm khoảng và nhật ký chuyển loại, hệ cấp bậc, cây kỹ năng
/// và danh sách bậc, kỹ năng của từng người, kể cả khi tính năng tắt.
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

fn holder_parent(record: &Value) -> Option<(&'static str, &'static str)> {
    (record["kind"] == HOLDER_KIND).then_some(("holder_id", PROFILE_KIND))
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

    fn capture_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        holder_parent(record)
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
        let title = if record["kind"] != RELATION_KIND {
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
            [
                TYPE_KIND,
                RELATION_KIND,
                SYSTEM_KIND,
                TREE_KIND,
                HOLDER_KIND,
            ]
            .iter()
            .any(|kind| record["kind"] == *kind),
        ))
    }

    fn missing_choice(
        &self,
        db: &Connection,
        records: &[Value],
        choices: &ImportChoices,
    ) -> Result<Option<(&'static str, Uuid)>, AppError> {
        progress::missing_owner(db, records, choices)
    }

    fn import_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        holder_parent(record)
    }

    fn import_child_present(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<Option<bool>, AppError> {
        progress::has_rows(db, id(record, "holder_id")?).map(Some)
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
        let mut result = Vec::new();
        let mut declare = |row: &Value, end: &wire::End| -> Result<(), AppError> {
            if !row[end.outside].is_null() {
                result.push(ExternalObject {
                    id: id(row, end.outside)?,
                    kind: PROFILE_KIND.to_owned(),
                    owner_scope_id: None,
                    purged: row[end.state] == wire::PURGED,
                });
            }
            Ok(())
        };
        if record["kind"] == RELATION_KIND {
            for end in &wire::ENDS {
                declare(record, end)?;
            }
        } else if record["kind"] == TREE_KIND {
            for node in items(record, "nodes")? {
                declare(node, &wire::NODE_PROFILE)?;
            }
        }
        Ok(result)
    }

    fn required_targets(&self, record: &Value) -> Result<Vec<(String, Uuid)>, AppError> {
        let mut result = Vec::new();
        if record["kind"] == RELATION_KIND {
            for span in items(record, "spans")? {
                for field in wire::SCENE_FIELDS {
                    if !span[field].is_null() {
                        result.push((SCENE_KIND.to_owned(), id(span, field)?));
                    }
                }
            }
        } else if record["kind"] == HOLDER_KIND {
            for list in &progress_wire::LISTS {
                for row in items(record, list.name)? {
                    if progress::at_scene(row) {
                        result.push((SCENE_KIND.to_owned(), id(row, progress_wire::SCENE_FIELD)?));
                    }
                }
            }
        }
        Ok(result)
    }

    fn links_receipt_key(&self) -> Option<&'static str> {
        Some(SPANS_RECEIPT)
    }

    /// Khoảng, lần giữ và lần học trỏ được sang cảnh của M4, mà M4 nạp sau M3.
    fn load_links(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        context: Option<&ImportLoadContext>,
    ) -> Result<usize, AppError> {
        Ok(load::write_scene_spans(tx, records, context)?
            + progress::write_scene_rows(tx, records, context)?)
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

/// ID của lần giữ hay lần học ở bản sao. Suy từ ID mới của hệ hoặc cây; Sao chép riêng một người
/// thì hệ không đổi nên suy từ ID mới của người đó. Gộp nhiều lần đổi người giữ mà không đổi hệ,
/// nên nhật ký gộp và hàng thật vẫn ra cùng một ID.
pub(super) fn copied_row(owner: Option<Uuid>, holder: Uuid, key: &str, row: Uuid) -> Uuid {
    Uuid::new_v5(&owner.unwrap_or(holder), format!("{key}:{row}").as_bytes())
}
