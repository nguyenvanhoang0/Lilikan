//! Định danh cha từ gói và nhóm bản ghi con trong bản xem trước.

use std::collections::BTreeMap;

use serde_json::Value;
use uuid::Uuid;

use super::{
    super::package::{
        RestoreCodec,
        identity::{OBJECTS, object_owner},
    },
    ImportChildGroup,
    records::{require_uuid, text, unreadable, uuid},
};
use crate::common::error::{AppError, FieldError};

/// Loại và ID của một mục có bản ghi con đi theo.
pub type Parent = (&'static str, Uuid);

pub(super) fn source_kinds(records: &[Value]) -> BTreeMap<Uuid, &str> {
    records
        .iter()
        .filter_map(|row| {
            let kind = row["kind"].as_str()?;
            match kind {
                OBJECTS => Some((uuid(row, "object_id")?, row["object_kind"].as_str()?)),
                "scope" => Some((uuid(row, "scope_id")?, row["scope_kind"].as_str()?)),
                kind if object_owner(kind).is_some() => Some((uuid(row, "id")?, kind)),
                _ => None,
            }
        })
        .collect()
}

pub(super) fn declared_parent(
    codec: &dyn RestoreCodec,
    row: &Value,
    source: &BTreeMap<Uuid, &str>,
) -> Result<Option<Parent>, AppError> {
    let Some((field, kind)) = codec.import_parent(row) else {
        if codec.parent_copy_block_reason(row).is_some() {
            return Err(unreadable("Copy restriction without an import parent"));
        }
        return Ok(None);
    };
    let id = require_uuid(row, field)?;
    if source.get(&id).copied() != Some(kind) {
        return Err(unreadable(format!("Missing import parent {kind}: {id}")));
    }
    if source.get(&require_uuid(row, "id")?).copied() == Some(text(row, "kind")?) {
        return Err(unreadable(
            "An object registry record cannot inherit an import decision",
        ));
    }
    Ok(Some((kind, id)))
}

/// Đổi riêng trường phiên bản làm việc được codec khai cho con của Doc.
pub(super) fn map_child_working_version(
    parent: Parent,
    codec: &dyn RestoreCodec,
    record: &Value,
    mapped: &mut Value,
    destination: impl FnOnce(Uuid, Uuid, Uuid) -> Result<Option<Uuid>, AppError>,
) -> Result<(), AppError> {
    if parent.0 == "doc"
        && let Some((version_field, context_field)) = codec.import_working_version(record)
        && let Some(version) = destination(
            parent.1,
            require_uuid(record, context_field)?,
            require_uuid(record, version_field)?,
        )?
    {
        mapped[version_field] = Value::String(version.to_string());
    }
    Ok(())
}

pub(super) fn module_conflict(id: Uuid) -> AppError {
    AppError::new("conflict.state").with_detail(format!("Module record differs for {id}"))
}

pub(super) fn child_conflict((kind, id): (&str, Uuid)) -> AppError {
    let mut error = AppError::new("conflict.state")
        .with_detail(format!("Child records differ for {kind} {id}"));
    error.fields = Some(vec![FieldError {
        field: "child_groups".to_owned(),
        reason_key: "child_records".to_owned(),
    }]);
    error
}

#[derive(Default)]
pub(super) struct PreviewGroups(BTreeMap<Parent, ImportChildGroup>);

impl PreviewGroups {
    pub(super) fn add(
        &mut self,
        parent: Parent,
        module: &str,
        record: &Value,
    ) -> Result<(), AppError> {
        let (kind, id) = parent;
        self.0
            .entry(parent)
            .or_insert_with(|| ImportChildGroup {
                kind: kind.to_owned(),
                id,
                children: Vec::new(),
            })
            .children
            .push(super::ImportChild {
                module: module.to_owned(),
                kind: text(record, "kind")?.to_owned(),
                id: require_uuid(record, "id")?,
            });
        Ok(())
    }

    pub(super) fn finish(self) -> Vec<ImportChildGroup> {
        self.0.into_values().collect()
    }
}
