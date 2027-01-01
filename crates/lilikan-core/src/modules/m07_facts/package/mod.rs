//! Codec trao đổi của M7 (P-M85): dữ kiện của hồ sơ và giá trị của quan hệ, kể cả khi công tắc
//! tắt. Cả hai là bản ghi con không có dòng trong sổ đối tượng nên theo quyết định của cha.
mod rows;

use super::*;
use crate::foundation::n1_vault::{
    import::{ImportComparison, ImportLoadContext},
    package::{
        ExternalEndpoint, ExternalObject, IncomingSupport, ModuleRecords, PackageCodec,
        PackageSelection, RestoreCodec,
    },
};
use rows::{BOUNDS, External, SCENE_KIND, TABLES};
use rusqlite::Connection;
use std::collections::BTreeSet;

const NAME: &str = "m07_moc";

/// Chụp và nạp dữ kiện theo mốc cùng giá trị theo mốc của quan hệ, gồm cả bản ghi đã gỡ.
/// Bản ghi sai, hoặc kho có hàng mà codec chưa mang được, trả `io.unreadable` trước khi ghi.
pub struct FactPackageCodec;

fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}

fn refused(fields: &[impl AsRef<str>], reason_key: &str) -> AppError {
    let names: Vec<_> = fields.iter().map(AsRef::as_ref).collect();
    let mut error = unreadable(format!("Unsupported fact data: {}", names.join(", ")));
    error.fields = Some(
        names
            .into_iter()
            .map(|field| FieldError {
                field: field.into(),
                reason_key: reason_key.into(),
            })
            .collect(),
    );
    error
}

fn parent(record: &Value) -> Option<(&'static str, &'static str)> {
    rows::table(record)
        .ok()
        .map(|table| (table.parent, table.parent_kind))
}

macro_rules! targets {
    ($parent:expr $(, $scene:literal)*) => {
        &[
            $parent,
            ("context_id", "context"),
            ("start_chapter_id", "chapter"),
            ("end_chapter_id", "chapter"),
            ("evidence_id", "relation_evidence"),
            $(($scene, SCENE_KIND),)*
        ]
    };
}

// Cảnh ngoài gói không được khai ở đây: N1 đòi mọi lá được khai phải có bản ghi trong gói.
fn references(record: &Value) -> &'static [(&'static str, &'static str)] {
    const PROFILE: (&str, &str) = ("profile_id", "wiki_profile");
    const RELATION: (&str, &str) = ("relation_id", "rel_relation");
    let [start, end] = BOUNDS.map(|bound| record[bound.external].is_null());
    match (record["kind"] == rows::FACT.kind, start, end) {
        (true, true, true) => targets!(PROFILE, "start_scene_id", "end_scene_id"),
        (true, true, false) => targets!(PROFILE, "start_scene_id"),
        (true, false, true) => targets!(PROFILE, "end_scene_id"),
        (true, false, false) => targets!(PROFILE),
        (false, true, true) => targets!(RELATION, "start_scene_id", "end_scene_id"),
        (false, true, false) => targets!(RELATION, "start_scene_id"),
        (false, false, true) => targets!(RELATION, "end_scene_id"),
        (false, false, false) => targets!(RELATION),
    }
}

impl PackageCodec for FactPackageCodec {
    fn name(&self) -> &str {
        NAME
    }

    fn capture(
        &self,
        db: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        rows::check_tables(db)?;
        let mut records = Vec::new();
        let mut outside = BTreeSet::new();
        for table in &TABLES {
            for mut row in rows::read(db, table, None, |scope, parent| {
                selection.contains_scope(scope) && selection.contains_object(parent)
            })? {
                if let Some(error) = row.refusal() {
                    return Err(error);
                }
                for (bound, purged) in BOUNDS.iter().zip(row.purged_scenes) {
                    let Some(scene) = rows::optional_id(&row.record, bound.scene)? else {
                        continue;
                    };
                    if selection.contains_object(scene) {
                        continue;
                    }
                    let external = if purged {
                        External::PurgedStub
                    } else {
                        External::OutsidePackage
                    };
                    row.record[bound.external] = external.code().into();
                    outside.insert(ExternalEndpoint {
                        id: scene,
                        kind: SCENE_KIND.to_owned(),
                        reason: external.reason().to_owned(),
                    });
                }
                rows::validate(&row.record)?;
                records.push(row.record);
            }
        }
        Ok(ModuleRecords {
            records,
            external_endpoints: outside.into_iter().collect(),
            ..Default::default()
        })
    }

    fn capture_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        parent(record)
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        references(record)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        rows::validate(record)
    }
}

impl RestoreCodec for FactPackageCodec {
    fn name(&self) -> &str {
        NAME
    }

    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::for_kind(rows::table(record).is_ok()))
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        references(record)
    }

    fn import_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        parent(record)
    }

    fn import_child_present(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<Option<bool>, AppError> {
        rows::present(db, record).map(Some)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        rows::validate(record)
    }

    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        let mut found = Vec::new();
        for bound in &BOUNDS {
            if let Some(external) = External::of(record, bound)? {
                found.push(ExternalObject {
                    id: rows::id(record, bound.scene)?,
                    kind: SCENE_KIND.to_owned(),
                    owner_scope_id: None,
                    purged: external == External::PurgedStub,
                });
            }
        }
        Ok(found)
    }

    fn load(&self, tx: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        rows::write(tx, records, |_| false)
    }

    fn load_import(
        &self,
        tx: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        rows::write(tx, records, |parent| context.takes_incoming(parent))
    }

    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        Ok(if rows::matches(db, record)? {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }

    fn verify(&self, db: &Connection, records: &[Value]) -> Result<(), AppError> {
        for record in records {
            if !rows::matches(db, record)? {
                return Err(unreadable(format!(
                    "Stored fact differs from the exchange record: {}",
                    record["id"]
                )));
            }
        }
        Ok(())
    }

    // Bản đã gỡ không tính: gỡ giá trị ở máy kia rồi xuất lại là cách tác giả thoát lệch kiểu.
    fn used_field(&self, record: &Value) -> Option<(Uuid, String)> {
        if record["kind"] != rows::FACT.kind || !record["removed_utc_ms"].is_null() {
            return None;
        }
        let code = record["attribute_code"].as_str()?;
        Some((rows::id(record, "profile_id").ok()?, code.to_owned()))
    }

    fn remap_values(
        &self,
        data: &mut Value,
        ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<(), AppError> {
        rows::remap_values(data, ids)
    }

    fn remap_merge_part(
        &self,
        log: &Value,
        ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<Option<Value>, AppError> {
        merge::remap_log(log, ids).map_err(|_| unreadable("Invalid fact merge log"))
    }
}
