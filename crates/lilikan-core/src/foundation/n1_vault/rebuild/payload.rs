//! N1 nạp dữ liệu của kho và gọi từng chủ bảng trong cùng giao dịch dựng.

use std::{collections::BTreeMap, path::Path};

use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    super::{
        object_registry::create_object,
        package::{PackageFileKind, RestoreCodecRegistry, RestorePackage},
        storage::{DbFile, Vault},
    },
    rows::{RestoreRows, unreadable},
};
use crate::{
    common::{breakpoint::breakpoint, error::AppError},
    foundation::{
        n2_library::rebuild_rows as library, n3_editor::rebuild_rows as editor,
        n4_versions::rebuild_rows as versions,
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
        seed_objects(tx, &mut rows, &source.package.records)?;
        apply_assets(&mut rows, source)?;
        for (index, (key, content)) in source.package.content.iter().enumerate() {
            versions::restore_blob(tx, key, content)?;
            if index == 0 {
                breakpoint!("rebuild.after_first_blob");
            }
        }
        apply_records(&mut rows, &source.package.records)?;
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
            apply_records(&mut rows, &source.package.records)?;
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
    for record in records {
        match kind(record)? {
            "object" => rows.apply("objects", record, &[("object_kind", "kind")], &[])?,
            "doc" => {
                docs.insert(id(record, "id")?, id(record, "owner_scope_id")?);
            }
            _ => {}
        }
    }

    for record in records {
        let kind = kind(record)?;
        let (object, owner) = match kind {
            "library" => (id(record, "id")?, None),
            "story" => {
                let story = id(record, "id")?;
                (story, Some(story))
            }
            "context" => (id(record, "id")?, Some(id(record, "scope_id")?)),
            "volume" | "chapter" => (id(record, "id")?, Some(id(record, "story_id")?)),
            "doc" | "asset" => (id(record, "id")?, Some(id(record, "owner_scope_id")?)),
            "doc_version" => {
                let doc = id(record, "doc_id")?;
                let scope = docs
                    .get(&doc)
                    .copied()
                    .ok_or_else(|| unreadable(format!("Missing document for version: {doc}")))?;
                (id(record, "id")?, Some(scope))
            }
            _ => continue,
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
    let current: Option<(String, Option<[u8; 16]>)> = tx
        .query_row(
            "SELECT kind, owner_scope_id FROM objects WHERE object_id = ?1",
            [object.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if let Some((stored_kind, stored_owner)) = current {
        if stored_kind != kind || stored_owner != owner.map(|id| *id.as_bytes()) {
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

fn apply_records(rows: &mut RestoreRows<'_>, records: &[Value]) -> Result<(), AppError> {
    let mut ordered = records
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
            "archive_op" => rows.apply("archive_ops", record, &[], &[])?,
            "archive_op_item" => rows.apply("archive_op_items", record, &[], &[])?,
            "chapter_note" => rows.apply("chapter_notes", record, &[("id", "note_id")], &[])?,
            _ if library::restore_record(rows, kind, record)?
                || editor::restore_record(rows, kind, record)?
                || versions::restore_record(rows, kind, record)? => {}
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

fn apply_assets(rows: &mut RestoreRows<'_>, source: &RestorePackage) -> Result<(), AppError> {
    let mut metadata = BTreeMap::new();
    for record in &source.package.records {
        if record["kind"] == "asset" {
            let hash = text(record, "sha256")?;
            let mime = text(record, "mime")?;
            let time = integer(record, "created_utc_ms")?;
            match metadata.entry(hash) {
                std::collections::btree_map::Entry::Occupied(mut known) => {
                    let (known_mime, first): &mut (&str, i64) = known.get_mut();
                    if *known_mime != mime {
                        return Err(unreadable(format!(
                            "Conflicting media type for asset: {hash}"
                        )));
                    }
                    *first = (*first).min(time);
                }
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert((mime, time));
                }
            }
        }
    }
    for entry in &source.package.manifest.files {
        if entry.kind != PackageFileKind::Asset {
            continue;
        }
        let (mime, first_seen) = metadata
            .get(entry.sha256.as_str())
            .copied()
            .ok_or_else(|| unreadable(format!("Missing asset metadata: {}", entry.sha256)))?;
        let row = json!({
            "sha256": entry.sha256, "byte_size": entry.bytes,
            "mime_type": mime, "first_seen_utc_ms": first_seen
        });
        rows.apply("asset_objects", &row, &[], &[])?;
    }
    Ok(())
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
