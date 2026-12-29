//! M4 · Trao đổi Timeline v1. N1 giữ giao dịch và sở hữu dữ liệu neo.
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        import::{ImportCompareContext, ImportComparison, ImportLoadContext},
        package::{
            ExternalEndpoint, ExternalObject, IncomingSupport, ModuleRecords, PackageCodec,
            PackageSelection, RestoreCodec,
        },
    },
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;
mod capture;
mod incoming;
mod load;
mod matching;
mod verify;
mod wire;
use super::{SCENE_KIND, arc::ARC_KIND};
use wire::*;
type Result<T> = std::result::Result<T, AppError>;
const NAME: &str = "m04_tl";
/// Chụp và nạp Timeline kể cả khi tính năng tắt. Gói sai trả io.unreadable.
pub struct TimelineCodec;

fn bad(field: &str) -> AppError {
    AppError::new("io.unreadable").with_detail(format!("Invalid Timeline field: {field}"))
}
fn id(v: &Value, k: &str) -> Result<Uuid> {
    v[k].as_str()
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| bad(k))
}
fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().ok_or_else(|| bad(k))
}
fn number(v: &Value, k: &str) -> Result<i64> {
    v[k].as_i64().ok_or_else(|| bad(k))
}
fn items<'a>(v: &'a Value, k: &str) -> Result<&'a [Value]> {
    v[k].as_array().map(Vec::as_slice).ok_or_else(|| bad(k))
}
fn subjects(v: &Value) -> impl Iterator<Item = &Value> {
    std::iter::once(v)
        .chain(v["mentions"].as_array().into_iter().flatten())
        .filter(|m| !m["subject_id"].is_null())
}

impl PackageCodec for TimelineCodec {
    fn anchor_bindings(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        wire::bindings(record)
    }
    fn name(&self) -> &str {
        NAME
    }
    fn capture(&self, db: &Connection, s: &PackageSelection) -> Result<ModuleRecords> {
        capture::collect(db, s)
    }
    fn validate(&self, v: &Value) -> Result<()> {
        validate(v)
    }
    fn reference_targets(&self, v: &Value) -> &'static [(&'static str, &'static str)] {
        targets(v)
    }
}
impl RestoreCodec for TimelineCodec {
    fn preview_metadata(
        &self,
        _: &Connection,
        row: &Value,
    ) -> Result<crate::foundation::n1_vault::import::ImportMetadata> {
        Ok(crate::foundation::n1_vault::import::ImportMetadata {
            title: row["title"].as_str().map(str::to_owned),
            ..Default::default()
        })
    }
    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport> {
        Ok(IncomingSupport::for_kind(
            wire::RECORDS
                .iter()
                .any(|shape| record["kind"] == shape.kind),
        ))
    }

    fn anchor_bindings(
        &self,
        record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        wire::bindings(record)
    }
    fn name(&self) -> &str {
        NAME
    }
    fn validate(&self, v: &Value) -> Result<()> {
        validate(v)
    }
    fn reference_targets(&self, v: &Value) -> &'static [(&'static str, &'static str)] {
        targets(v)
    }
    fn matches_existing(&self, db: &Connection, record: &Value) -> Result<ImportComparison> {
        matching::compare(db, record)
    }
    fn matches_existing_import(
        &self,
        db: &Connection,
        record: &Value,
        context: &ImportCompareContext,
    ) -> Result<ImportComparison> {
        matching::compare_import(db, record, context)
    }
    fn import_child_present(&self, db: &Connection, record: &Value) -> Result<Option<bool>> {
        matching::present(db, record).map(Some)
    }
    fn import_parent(&self, v: &Value) -> Option<(&'static str, &'static str)> {
        // N1 không cho đối tượng trong sổ nhận quyết định của cha. Arc có chủ tự đứng
        // như cảnh, Arc của gói trước P-M49 vẫn đi theo phạm vi.
        (v["kind"] != "tl_scene" && !owned_arc(v)).then_some((
            "scope_id",
            if v["scope_kind"] == "library" {
                "library"
            } else {
                "story"
            },
        ))
    }
    fn external_objects(&self, v: &Value) -> Result<Vec<ExternalObject>> {
        subjects(v)
            .filter(|s| !s["external"].is_null())
            .map(|s| {
                Ok(ExternalObject {
                    id: id(s, "subject_id")?,
                    kind: text(s, "subject_kind")?.to_owned(),
                    owner_scope_id: None,
                    purged: s["external"] == "purged_stub",
                })
            })
            .collect()
    }
    fn load(&self, tx: &Transaction, rows: &[Value]) -> Result<()> {
        load::apply(tx, rows, None)
    }
    fn load_import(
        &self,
        tx: &Transaction,
        rows: &[Value],
        context: &ImportLoadContext,
    ) -> Result<()> {
        load::apply(tx, rows, Some(context))
    }
    fn load_import_with_replacements(
        &self,
        tx: &Transaction,
        rows: &[Value],
        replace: &std::collections::BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<()> {
        load::batch(tx, rows, Some(context), replace)
    }
    fn verify(&self, db: &Connection, rows: &[Value]) -> Result<()> {
        verify::verify(db, rows, None)
    }
    fn verify_import(
        &self,
        db: &Connection,
        rows: &[Value],
        context: &ImportLoadContext,
    ) -> Result<()> {
        verify::verify(db, rows, Some(context))
    }
}
