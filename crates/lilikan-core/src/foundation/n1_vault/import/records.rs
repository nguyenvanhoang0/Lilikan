//! Đối chiếu hàng của gói trước khi chuyển hàng mới cho bộ nạp của chủ bảng.

use std::collections::BTreeMap;

use rusqlite::{Connection, Transaction, params_from_iter, types::Value as SqlValue};
use serde_json::Value;
use uuid::Uuid;

use super::super::{
    object_registry::{
        ImportLocalState, Object, create_object, owner_for_kind, read_object, reconnect_object,
    },
    rebuild::rows::RestoreRows,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::{
        n2_library::rebuild_rows as library,
        n3_editor::{rebuild_rows as editor, same_dismissal},
        n4_versions::rebuild_rows as versions,
        n6_framework::configuration::rebuild_rows as configuration,
    },
};

pub(super) use super::super::package::identity::record_uuid as uuid;
use super::super::package::identity::{ObjectOwner, object_owner};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Match {
    New,
    Same,
    Different,
}

pub(super) struct Comparison {
    pub key: String,
    pub state: Match,
}

struct Table {
    name: &'static str,
    aliases: &'static [(&'static str, &'static str)],
    metadata: &'static [&'static str],
}

impl Table {
    const fn new(name: &'static str) -> Self {
        Self {
            name,
            aliases: &[],
            metadata: &[],
        }
    }

    const fn id(name: &'static str, column: &'static [(&'static str, &'static str)]) -> Self {
        Self {
            name,
            aliases: column,
            metadata: &[],
        }
    }
}

// Cùng một khai báo sinh phép tra và danh sách cho bộ thử đối chiếu lược đồ.
macro_rules! tables {
    ($($kind:literal => $table:expr,)*) => {
        fn table(kind: &str) -> Option<Table> {
            match kind {
                $($kind => Some($table),)*
                _ => None,
            }
        }
        #[cfg(test)]
        pub(super) fn table_names() -> impl Iterator<Item = (&'static str, &'static str)> {
            [$($kind,)*].into_iter().map(|kind| (kind, table(kind).unwrap().name))
        }
    };
}

tables! {
        "object" => Table::id("objects", &[("object_kind", "kind")]),
        "scope" => Table::new("scopes"),
        "library" => Table::id("scopes", &[("id", "scope_id")]),
        "story" => Table::id("stories", &[("id", "story_id")]),
        "context" => Table::id("contexts", &[("id", "context_id")]),
        "volume" => Table::id("volumes", &[("id", "volume_id")]),
        "chapter" => Table::id("chapters", &[("id", "chapter_id")]),
        "chapter_kind" => Table::new("chapter_kinds"),
        "chapter_placement" => Table::new("chapter_placements"),
        "chapter_status_label" => Table::new("chapter_status_labels"),
        "chapter_doc" => Table::id(
            "chapter_docs",
            &[("role", "role_code"), ("sort", "position")],
        ),
        "scope_shared_ref" => Table::new("scope_shared_refs"),
        "provenance" => Table::id("provenance", &[("id", "provenance_id")]),
        "doc_placement" => Table::new("doc_placements"),
        "doc_origin" => Table::new("doc_origins"),
        "work_progress" => Table::new("work_progress"),
        "asset" => Table {
            name: "asset_items",
            aliases: &[("id", "asset_id"), ("ver", "current_ver")],
            metadata: &[
                "sha256",
                "mime",
                "width",
                "height",
                "exif_stripped",
                "version_created_utc_ms",
                "first_seen_utc_ms",
            ],
        },
        "asset_version" => Table {
            name: "asset_versions",
            aliases: &[],
            metadata: &["mime", "first_seen_utc_ms"],
        },
        "asset_use" => Table::id("asset_uses", &[("id", "use_id")]),
        "doc" => Table {
            name: "docs",
            aliases: &[("id", "doc_id")],
            metadata: &["owner_scope_id", "updated_utc_ms"],
        },
        "format_role_set" => Table::new("format_role_sets"),
        "format_role_rule" => Table::new("format_role_rules"),
        "text_anchor" => Table::new("text_anchors"),
        "anchor_revision" => Table::new("anchor_revisions"),
        "doc_note" => Table::new("doc_notes"),
        "check_dismissal" => Table::new("check_dismissals"),
        "relation_evidence" => Table::new("relation_evidence"),
        // Tên đổi được nên không thuộc định danh. Tên khác nhau đi theo quyết định của Doc.
        "doc_version" => Table {
            name: "doc_versions",
            aliases: &[("id", "version_id")],
            metadata: &["label"],
        },
        "doc_revision" => Table::id("doc_revisions", &[("id", "revision_id")]),
        "doc_head" => Table::new("doc_heads"),
        "doc_version_tip" => Table::new("doc_version_tips"),
        "doc_checkpoint" => Table::id("doc_checkpoints", &[("id", "checkpoint_id")]),
        "doc_pin" => Table::new("doc_pins"),
        "content_asset" => Table::new("content_assets"),
        "branch_meta" => Table::new("branch_meta"),
        "branch_fork_head" => Table::new("branch_fork_heads"),
        "route_node" => Table::new("route_nodes"),
        "route_flag" => Table::new("route_flags"),
        "route_edge" => Table::new("route_edges"),
        "route_merge" => Table::new("route_merges"),
        "story_received_default" => Table {
            name: "story_received_defaults",
            aliases: &[],
            metadata: &["received_utc_ms"],
        },
        "scope_setting" => Table {
            name: "scope_settings",
            aliases: &[],
            metadata: &["updated_utc_ms"],
        },
        "module_preference" => Table {
            name: "module_preferences",
            aliases: &[],
            metadata: &["updated_utc_ms"],
        },
        "feature_override" => Table {
            name: "feature_overrides",
            aliases: &[],
            metadata: &["updated_utc_ms"],
        },
        "policy_rule" => Table {
            name: "policy_rules",
            aliases: &[],
            metadata: &["updated_utc_ms"],
        },
        "policy_exception" => Table::new("policy_exceptions"),
        "kit_apply" => Table::new("kit_applies"),
        "archive_op" => Table::new("archive_ops"),
        "archive_op_item" => Table::new("archive_op_items"),
        "chapter_note" => Table::id("chapter_notes", &[("id", "note_id")]),
}

pub(super) fn is_config_kind(kind: &str) -> bool {
    matches!(
        kind,
        "story_received_default"
            | "scope_setting"
            | "module_preference"
            | "feature_override"
            | "policy_rule"
            | "policy_exception"
            | "kit_apply"
    )
}

#[derive(Default)]
pub(super) struct CompareRows(BTreeMap<&'static str, BTreeMap<String, Column>>);

struct Column {
    sql_type: String,
    primary: bool,
}

impl CompareRows {
    pub(super) fn compare(
        &mut self,
        db: &Connection,
        record: &Value,
    ) -> Result<Comparison, AppError> {
        let kind = text(record, "kind")?;
        let table = table(kind)
            .ok_or_else(|| unreadable(format!("Unsupported workspace record: {kind}")))?;
        let columns = match self.0.entry(table.name) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let mut query = db.prepare_cached(
                    "SELECT name, type, pk != 0 FROM pragma_table_xinfo(?1) WHERE hidden = 0",
                )?;
                let rows = query.query_map([table.name], |row| {
                    Ok((
                        row.get(0)?,
                        Column {
                            sql_type: row.get(1)?,
                            primary: row.get(2)?,
                        },
                    ))
                })?;
                entry.insert(rows.collect::<Result<_, _>>()?)
            }
        };
        let fields = record
            .as_object()
            .ok_or_else(|| unreadable("Expected object record"))?;
        let mut keys = BTreeMap::new();
        let mut primary_values = Vec::new();
        let mut full_values = Vec::new();
        let mut where_primary = Vec::new();
        let mut where_full = Vec::new();
        let mut json_selects = Vec::new();
        let mut json_expected = Vec::new();
        for (name, value) in fields {
            if matches!(name.as_str(), "kind" | "codec_version")
                || table.metadata.contains(&name.as_str())
                || (kind == "doc_revision" && name == "write_seq")
            {
                continue;
            }
            let name = table
                .aliases
                .iter()
                .find_map(|(from, to)| (name == from).then_some(*to))
                .unwrap_or(name);
            let column = columns
                .get(name)
                .ok_or_else(|| unreadable(format!("Unsupported field {}.{name}", table.name)))?;
            if !column.primary && column.sql_type == "TEXT" && matches!(name, "value" | "kit") {
                json_selects.push(quote(name));
                json_expected.push(value);
                continue;
            }
            let sql_value = sqlite_value(table.name, name, &column.sql_type, value)?;
            let predicate = format!("{} IS ?", quote(name));
            if column.primary {
                where_primary.push(predicate.clone());
                keys.insert(name, value);
                primary_values.push(sql_value.clone());
            } else {
                where_full.push(predicate);
                full_values.push(sql_value);
            }
        }
        if where_primary.is_empty()
            || where_primary.len() != columns.values().filter(|column| column.primary).count()
        {
            return Err(unreadable(format!("Incomplete key for {kind}")));
        }
        let exact = if where_full.is_empty() {
            "1".into()
        } else {
            where_full.join(" AND ")
        };
        let extra = if json_selects.is_empty() {
            String::new()
        } else {
            format!(", {}", json_selects.join(", "))
        };
        let stmt = format!(
            "SELECT {exact}{extra} FROM {} WHERE {}",
            quote(table.name),
            where_primary.join(" AND ")
        );
        full_values.append(&mut primary_values);
        let mut query = db.prepare_cached(&stmt)?;
        let mut rows = query.query(params_from_iter(full_values))?;
        let state = match rows.next()? {
            None => Match::New,
            Some(row) if row.get::<_, bool>(0)? => {
                let json_same = json_expected.iter().enumerate().all(|(idx, expected)| {
                    row.get::<_, Option<String>>(idx + 1)
                        .ok()
                        .flatten()
                        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
                        .is_some_and(|parsed| parsed == **expected)
                });
                if json_same {
                    Match::Same
                } else {
                    Match::Different
                }
            }
            Some(_) => Match::Different,
        };
        let state = if kind == "asset" && state == Match::Same {
            let same_hash: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM asset_versions WHERE asset_id = ?1 AND ver = ?2 AND sha256 = ?3)",
                rusqlite::params![require_uuid(record, "id")?.as_bytes(), record["ver"].as_i64(), text(record, "sha256")?],
                |row| row.get(0),
            )?;
            if same_hash {
                Match::Same
            } else {
                Match::Different
            }
        } else if kind == "doc" && state == Match::Same {
            let owner = require_uuid(record, "owner_scope_id")?;
            let same_scope: bool = db.query_row(
                "SELECT owner_scope_id IS ?2 FROM objects WHERE object_id = ?1",
                rusqlite::params![require_uuid(record, "id")?.as_bytes(), owner.as_bytes()],
                |row| row.get(0),
            )?;
            if same_scope {
                Match::Same
            } else {
                Match::Different
            }
        } else {
            state
        };
        Ok(Comparison {
            key: format!(
                "{kind}:{}",
                serde_json::to_string(&keys).map_err(|error| unreadable(error.to_string()))?
            ),
            state,
        })
    }
}

fn quote(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

fn sqlite_value(table: &str, name: &str, ty: &str, value: &Value) -> Result<SqlValue, AppError> {
    let invalid = || unreadable(format!("Invalid value for {table}.{name}"));
    if ty == "TEXT"
        && matches!(
            name,
            "value" | "kit" | "style" | "allowed_values" | "condition" | "effects" | "last_check"
        )
        && (!value.is_null() || matches!(name, "value" | "kit"))
    {
        return Ok(SqlValue::Text(value.to_string()));
    }
    match (ty, value) {
        (_, Value::Null) if table == "doc_pins" && name == "reason_ref" => {
            Ok(SqlValue::Blob(vec![]))
        }
        (_, Value::Null) => Ok(SqlValue::Null),
        ("INTEGER", value) => value.as_i64().map(SqlValue::Integer).ok_or_else(invalid),
        ("REAL", value) => value.as_f64().map(SqlValue::Real).ok_or_else(invalid),
        ("TEXT", Value::String(value)) => Ok(SqlValue::Text(value.clone())),
        ("BLOB", Value::String(value)) => Uuid::parse_str(value)
            .map(|id| SqlValue::Blob(id.into_bytes().to_vec()))
            .map_err(|_| invalid()),
        _ => Err(invalid()),
    }
}

pub(super) fn load(
    tx: &Transaction<'_>,
    rows: &mut RestoreRows<'_>,
    record: &Value,
    now: UtcMs,
) -> Result<(), AppError> {
    let kind = text(record, "kind")?;
    match kind {
        "object" => rows.apply("objects", record, &[("object_kind", "kind")], &[])?,
        "scope" => {
            library::restore_record(rows, kind, record)?;
            let id = require_uuid(record, "scope_id")?;
            let scope_kind = text(record, "scope_kind")?;
            let local = if object_exists(tx, id)? {
                read_object(tx, id)?
            } else {
                None
            };
            finish_object(
                tx,
                local,
                record,
                id,
                scope_kind,
                (scope_kind == "story").then_some(id),
                now,
            )?;
        }
        // Library là mô tả phụ của scope được bộ nạp N2 ghi.
        "library" => library::verify_library(
            rows,
            &serde_json::json!({
                "scope_id": record["id"], "scope_kind": "library", "created_utc_ms": record["created_utc_ms"],
            }),
        )?,
        "chapter_note" => rows.apply("chapter_notes", record, &[("id", "note_id")], &[])?,
        "archive_op" => rows.apply("archive_ops", record, &[], &[])?,
        "archive_op_item" => rows.apply("archive_op_items", record, &[], &[])?,
        "provenance" => rows.apply("provenance", record, &[("id", "provenance_id")], &[])?,
        _ => {
            if !library::restore_record(rows, kind, record)?
                && !editor::restore_record(rows, kind, record)?
                && !versions::restore_record(rows, kind, record)?
                && !configuration::restore_record(rows, kind, record)?
            {
                return Err(unreadable(format!("Unsupported workspace record: {kind}")));
            }
        }
    }
    // Một số gói v2 có mô tả kiểu nhưng thiếu dòng sổ tương ứng.
    if let Some(owner) = object_owner(kind)
        && let Some(id) = uuid(record, "id")
    {
        let local = read_object(tx, id)?;
        if local
            .as_ref()
            .is_none_or(|local| local.import_state() == Some(ImportLocalState::Placeholder))
        {
            let owner = match owner {
                ObjectOwner::Library => None,
                ObjectOwner::Field(field) => uuid(record, field),
                ObjectOwner::Document => tx.query_row(
                    "SELECT owner_scope_id FROM objects WHERE object_id = ?1",
                    [require_uuid(record, "doc_id")?.as_bytes()],
                    |row| Ok(row.get::<_, Option<[u8; 16]>>(0)?.map(Uuid::from_bytes)),
                )?,
            };
            finish_object(tx, local, record, id, kind, owner, now)?;
        }
    }
    Ok(())
}

/// Dòng trong kho nói cùng một điều với bản ghi mới của gói, dù hai bên khác ID.
pub(super) fn same_content_row(
    tx: &Transaction<'_>,
    record: &Value,
) -> Result<Option<Uuid>, AppError> {
    if record["kind"] == "check_dismissal" {
        same_dismissal(tx, record)
    } else {
        Ok(None)
    }
}

pub(super) fn replace(rows: &mut RestoreRows<'_>, record: &Value) -> Result<(), AppError> {
    let kind = text(record, "kind")?;
    if !configuration::replace_record(rows, kind, record)? {
        return Err(unreadable(format!("Unsupported config record: {kind}")));
    }
    Ok(())
}

pub(super) fn undo_kit_applies(
    tx: &Transaction<'_>,
    target_id: Uuid,
    target_kind: &str,
    keep_apply_ids: &std::collections::BTreeSet<Uuid>,
    undone_utc_ms: UtcMs,
) -> Result<usize, AppError> {
    configuration::undo_kit_applies(tx, target_id, target_kind, keep_apply_ids, undone_utc_ms)
}

fn finish_object(
    tx: &Transaction<'_>,
    local: Option<Object>,
    record: &Value,
    id: Uuid,
    kind: &str,
    scope: Option<Uuid>,
    now: UtcMs,
) -> Result<(), AppError> {
    if local
        .as_ref()
        .is_some_and(|local| local.import_state() != Some(ImportLocalState::Placeholder))
    {
        return Ok(());
    }
    let created = record["created_utc_ms"]
        .as_i64()
        .ok_or_else(|| unreadable("Missing creation time"))?;
    if let Some(local) = local {
        let part = owner_for_kind(kind).ok_or_else(|| unreadable("Unknown object kind"))?;
        local.check_identity(kind, part)?;
        let incoming = Object {
            owner_scope_id: scope,
            created_utc_ms: created,
            updated_utc_ms: record["updated_utc_ms"].as_i64().unwrap_or(created),
            ..local.clone()
        };
        reconnect_object(tx, &local, &incoming, now)
    } else {
        create_object(tx, id, kind, scope, created)
    }
}

pub(super) fn object_exists(db: &Connection, id: Uuid) -> Result<bool, AppError> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id = ?1)",
        [id.as_bytes()],
        |row| row.get(0),
    )?)
}

pub(super) fn require_uuid(record: &Value, key: &str) -> Result<Uuid, AppError> {
    uuid(record, key).ok_or_else(|| unreadable(format!("Invalid ID: {key}")))
}

pub(super) fn text<'a>(record: &'a Value, key: &str) -> Result<&'a str, AppError> {
    record[key]
        .as_str()
        .ok_or_else(|| unreadable(format!("Missing text field: {key}")))
}

pub(super) fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail.into())
}
