//! N1 nạp dữ liệu của kho và gọi từng chủ bảng trong cùng giao dịch dựng.

use std::{collections::BTreeMap, path::Path};

use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    super::{
        object_registry::{
            ImportLocalState, Object, create_object, owner_for_kind, read_object, reconnect_object,
        },
        package::{
            RestoreCodecRegistry, RestorePackage,
            identity::{ObjectOwner, object_owner},
            objects::{
                ensure_external_objects, live_ledger_record, local_ledger_object,
                local_module_object, reconnect_ledger_object, reconnect_module_object,
            },
        },
        storage::{DbFile, Vault},
    },
    asset_records::apply_assets,
    rows::{RestoreRows, unreadable},
};
use crate::{
    common::{breakpoint::breakpoint, error::AppError},
    foundation::{
        n2_library::rebuild_rows as library, n3_editor::rebuild_rows as editor,
        n4_versions::rebuild_rows as versions,
        n6_framework::configuration::rebuild_rows as configuration,
    },
};

pub(super) fn populate(
    vault: &Vault,
    source: &RestorePackage,
    codecs: &RestoreCodecRegistry<'_>,
    id: Uuid,
    folder: &Path,
) -> Result<(), AppError> {
    let manifest = &source.package.manifest;
    let folder = folder.to_str().ok_or_else(|| {
        AppError::new("input.invalid").with_detail("Vault folder is not valid UTF-8")
    })?;
    vault.initialize_restored_workspace(manifest.snapshot_commit_seq, |tx| {
        let format: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        tx.execute(
            "INSERT INTO vault_info
             (singleton, vault_id, format_version, vault_folder, created_utc_ms, created_app_version)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)",
            params![id.as_bytes(), format, folder, manifest.created_utc_ms, env!("CARGO_PKG_VERSION")],
        )?;
        let mut rows = RestoreRows::loading(tx);
        // Phạm vi phải có để ghi đúng chủ cho đầu mút trước khi nối dòng sổ.
        for record in &source.package.records {
            if record["kind"] == "scope" {
                library::restore_record(&mut rows, "scope", record)?;
            }
        }
        for (name, records) in &source.module_records {
            let codec = codecs.get(name).ok_or_else(|| unreadable(format!("Missing codec: {name}")))?;
            ensure_external_objects(tx, codec, records, manifest.created_utc_ms)?;
        }
        seed_objects(tx, &mut rows, &source.package.records)?;
        apply_assets(&mut rows, source)?;
        for (index, (key, content)) in source.package.content.iter().enumerate() {
            versions::restore_blob(tx, key, content)?;
            if index == 0 {
                breakpoint!("rebuild.after_first_blob");
            }
        }
        apply_records(&mut rows, source)?;
        // Nối theo cả gói trước khi codec đầu tiên ghi tham chiếu phụ thuộc.
        for record in source.module_records.values().flatten() {
            if let Some(local) = local_module_object(tx, record)? {
                match local.import_state() {
                    Some(ImportLocalState::Placeholder) => reconnect_module_object(tx, &local, record)?,
                    Some(ImportLocalState::Purged) => return Err(unreadable("Module payload for a purged object")),
                    _ => {}
                }
            }
        }
        for (name, records) in &source.module_records {
            let codec = codecs.get(name).ok_or_else(|| unreadable(format!("Missing codec: {name}")))?;
            codec.load(tx, records)?;
        }
        Ok(())
    }).map_err(package_integrity)
}

pub(super) fn verify(
    vault: &Vault,
    source: &RestorePackage,
    codecs: &RestoreCodecRegistry<'_>,
    id: Uuid,
    folder: &Path,
) -> Result<(), AppError> {
    vault
        .read(DbFile::Workspace, |db| {
            let (stored, path, seq): ([u8; 16], String, i64) = db.query_row(
                "SELECT vault_id, vault_folder, commit_seq
             FROM vault_info JOIN workspace_marks USING (singleton)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?;
            if stored != *id.as_bytes()
                || Path::new(&path) != folder
                || seq != source.package.manifest.snapshot_commit_seq
            {
                return Err(unreadable(
                    "Restored vault identity, path or checkpoint differs",
                ));
            }
            let check: String = db.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
            if check != "ok" {
                return Err(unreadable(check));
            }
            let mut rows = RestoreRows::verifying(db);
            apply_assets(&mut rows, source)?;
            apply_records(&mut rows, source)?;
            for (key, content) in &source.package.content {
                versions::verify_blob(db, key, content)?;
            }
            for (name, records) in &source.module_records {
                let codec = codecs
                    .get(name)
                    .ok_or_else(|| unreadable(format!("Missing codec: {name}")))?;
                codec.verify(db, records)?;
            }
            Ok(())
        })
        .map_err(package_integrity)
}

fn package_integrity(error: AppError) -> AppError {
    if error.code == "db.integrity" {
        return unreadable(error.detail.as_deref().unwrap_or("Invalid workspace data"));
    }
    error
}

fn seed_objects(
    tx: &Transaction<'_>,
    rows: &mut RestoreRows<'_>,
    records: &[Value],
) -> Result<(), AppError> {
    let mut docs = BTreeMap::new();
    // Đặt dòng sổ kê khai trước để có thể đối chiếu chủ và loại khi bổ sung gói D03.
    for record in records {
        match kind(record)? {
            "object" => {
                if let Some(local) = local_ledger_object(tx, record)?
                    && local.import_state() == Some(ImportLocalState::Placeholder)
                    && live_ledger_record(record)
                {
                    reconnect_ledger_object(tx, &local, record)?;
                } else {
                    rows.apply("objects", record, &[("object_kind", "kind")], &[])?;
                }
            }
            "doc" => {
                docs.insert(id(record, "id")?, id(record, "owner_scope_id")?);
            }
            _ => {}
        }
    }

    for record in records {
        let kind = kind(record)?;
        let Some(owner) = object_owner(kind) else {
            continue;
        };
        let object = id(record, "id")?;
        let owner =
            match owner {
                ObjectOwner::Library => None,
                ObjectOwner::Field(field) => Some(id(record, field)?),
                ObjectOwner::Document => {
                    let doc = id(record, "doc_id")?;
                    Some(docs.get(&doc).copied().ok_or_else(|| {
                        unreadable(format!("Missing document for version: {doc}"))
                    })?)
                }
            };
        ensure_object(tx, record, kind, object, owner)?;
    }
    Ok(())
}

fn ensure_object(
    tx: &Transaction<'_>,
    record: &Value,
    kind: &str,
    object: Uuid,
    owner: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(local) = read_object(tx, object)? {
        let part = owner_for_kind(kind).ok_or_else(|| unreadable("Unknown object kind"))?;
        local.check_identity(kind, part)?;
        if local.import_state() == Some(ImportLocalState::Placeholder) {
            let created = integer(record, "created_utc_ms")?;
            let incoming = Object {
                owner_scope_id: owner,
                created_utc_ms: created,
                updated_utc_ms: record["updated_utc_ms"].as_i64().unwrap_or(created),
                ..local.clone()
            };
            reconnect_object(tx, &local, &incoming)?;
        } else if local.owner_scope_id != owner {
            return Err(unreadable(format!(
                "Conflicting object description: {object}"
            )));
        }
        return Ok(());
    }
    let created = integer(record, "created_utc_ms")?;
    create_object(tx, object, kind, owner, created)?;
    if let Some(updated) = record["updated_utc_ms"].as_i64() {
        tx.execute(
            "UPDATE objects SET updated_utc_ms = ?2 WHERE object_id = ?1",
            params![object.as_bytes(), updated],
        )?;
    }
    Ok(())
}

fn apply_records(rows: &mut RestoreRows<'_>, source: &RestorePackage) -> Result<(), AppError> {
    let mut ordered = source
        .package
        .records
        .iter()
        .map(|record| Ok((kind(record)?, record)))
        .collect::<Result<Vec<_>, AppError>>()?;
    ordered.sort_by_key(|(kind, _)| match *kind {
        "scope" => 0,
        "library" | "story" | "context" | "chapter_kind" | "asset" | "format_role_set" => 1,
        "volume" | "chapter" | "doc" => 2,
        "doc_version" => 3,
        "doc_revision" | "archive_op" => 4,
        _ => 5,
    });

    for (kind, record) in ordered {
        if record["codec_version"] != 1 {
            return Err(unreadable(format!("Unsupported version of record: {kind}")));
        }
        let mut legacy_revision;
        let record = if kind == "doc_revision" && record.get("write_seq").is_none() {
            legacy_revision = record.clone();
            legacy_revision["write_seq"] = json!(source.revision_order.sequence(record));
            &legacy_revision
        } else {
            record
        };
        match kind {
            // library được biểu diễn trong scopes. object đã nạp trước các bảng chủ.
            "library" => {
                let scope = json!({
                    "scope_id": record["id"], "created_utc_ms": record["created_utc_ms"],
                    "scope_kind": "library"
                });
                use_library_descriptor(rows, &scope)?;
            }
            "object" => rows.verify("objects", record, &[("object_kind", "kind")], &[])?,
            "scope" => rows.verify("scopes", record, &[], &[])?,
            "archive_op" => rows.apply("archive_ops", record, &[], &[])?,
            "archive_op_item" => rows.apply("archive_op_items", record, &[], &[])?,
            "chapter_note" => rows.apply("chapter_notes", record, &[("id", "note_id")], &[])?,
            _ if library::restore_record(rows, kind, record)?
                || editor::restore_record(rows, kind, record)?
                || versions::restore_record(rows, kind, record)?
                || configuration::restore_record(rows, kind, record)? => {}
            _ => {
                return Err(unreadable(format!(
                    "Unsupported required workspace record: {kind}"
                )));
            }
        }
    }
    Ok(())
}

fn use_library_descriptor(rows: &mut RestoreRows<'_>, scope: &Value) -> Result<(), AppError> {
    library::verify_library(rows, scope)
}

fn kind(record: &Value) -> Result<&str, AppError> {
    text(record, "kind")
}

fn text<'a>(record: &'a Value, field: &str) -> Result<&'a str, AppError> {
    record[field]
        .as_str()
        .ok_or_else(|| unreadable(format!("Missing text field: {field}")))
}

fn id(record: &Value, field: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(text(record, field)?).map_err(|_| unreadable(format!("Invalid ID: {field}")))
}

fn integer(record: &Value, field: &str) -> Result<i64, AppError> {
    record[field]
        .as_i64()
        .ok_or_else(|| unreadable(format!("Missing integer field: {field}")))
}
