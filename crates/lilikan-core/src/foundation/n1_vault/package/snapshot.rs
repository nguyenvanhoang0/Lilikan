//! Chụp bản ghi thay đổi và định danh byte trong một giao dịch Workspace.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    CodecRegistry, HistoryPolicy, Observer, PackageScope, Phase,
    codecs::PackageSelection,
    identity::record_uuid,
    manifest::{ExternalEndpoint, asset_path, codec_directory},
};
use crate::common::error::{AppError, FieldError};
use crate::foundation::n1_vault::storage::workspace_commit_seq;

mod document_records;
mod sql;

use document_records::collect_documents;
use sql::{encode, ids, records, uuid_list};

pub(super) const CORE: &str = "records/core";
pub(super) const DOCUMENTS: &str = "records/documents";
pub(super) const REFERENCES: &str = "records/references";
pub(super) const ASSETS: &str = "records/assets";

#[derive(Default)]
pub(super) struct Snapshot {
    pub seq: i64,
    pub vault_id: Option<Uuid>,
    pub groups: BTreeMap<String, Vec<Value>>,
    pub codecs: BTreeMap<String, String>,
    pub endpoints: BTreeSet<ExternalEndpoint>,
    pub content_keys: BTreeSet<String>,
    pub assets: BTreeMap<String, u64>,
}

impl Snapshot {
    /// Gói một Truyện cũng ghi mã kho nguồn, để lượt nhập biết gói của chính kho này.
    pub(super) fn require_vault_id(&mut self, conn: &Connection) -> Result<(), AppError> {
        if self.vault_id.is_none() {
            let source: [u8; 16] = conn.query_row(
                "SELECT vault_id FROM vault_info WHERE singleton=1",
                [],
                |row| row.get(0),
            )?;
            self.vault_id = Some(Uuid::from_bytes(source));
        }
        Ok(())
    }

    fn append(&mut self, group: &str, mut values: Vec<Value>) {
        if !values.is_empty() {
            self.groups
                .entry(group.to_owned())
                .or_default()
                .append(&mut values);
        }
    }

    fn select(
        &mut self,
        conn: &Connection,
        group: &str,
        kind: &str,
        ids: &BTreeSet<Uuid>,
        select: &str,
    ) -> Result<(), AppError> {
        self.append(group, records(conn, kind, select, &uuid_list(ids))?);
        Ok(())
    }
}

// Đọc mốc bền của Workspace trong cùng giao dịch chụp theo P-A22.
// Có lượt lưu sửa nội dung mà không phát core_events.
// Bộ chụp ghi mốc quan sát được vào manifest của chính gói này.
// Khi mở lại, lượt tạo bù so mốc đó với Workspace để xác định
// có thay đổi nào chưa được sao lưu kể từ lần chụp hay không.
fn read_workspace_mark(tx: &Transaction<'_>) -> Result<i64, AppError> {
    workspace_commit_seq(tx)
}

pub(super) fn collect(
    tx: &Transaction<'_>,
    scope: PackageScope,
    history: HistoryPolicy,
    codecs: &CodecRegistry<'_>,
    observe: &mut Observer<'_>,
) -> Result<Snapshot, AppError> {
    let conn: &Connection = tx;
    let mut snapshot = Snapshot {
        seq: read_workspace_mark(tx)?,
        ..Snapshot::default()
    };
    if scope == PackageScope::Library {
        let id = conn
            .query_row(
                "SELECT vault_id FROM vault_info WHERE singleton=1",
                [],
                |row| row.get::<_, [u8; 16]>(0),
            )
            .optional()?
            .ok_or_else(|| {
                AppError::new("io.unreadable").with_detail("Workspace vault ID is missing")
            })?;
        snapshot.vault_id = Some(Uuid::from_bytes(id));
    }
    let library = conn
        .query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind='library'",
            [],
            |row| row.get::<_, [u8; 16]>(0),
        )
        .optional()?
        .map(Uuid::from_bytes);
    let scopes = match scope {
        PackageScope::Story(id) => {
            require_id(conn, "SELECT 1 FROM stories WHERE story_id=?1", id)?;
            BTreeSet::from([id])
        }
        PackageScope::LibraryItem(id) => {
            require_id(
                conn,
                "SELECT 1 FROM docs d JOIN objects o ON o.object_id=d.doc_id
                 JOIN scopes s ON s.scope_id=o.owner_scope_id
                 WHERE d.doc_id=?1 AND s.scope_kind='library' AND o.lifecycle <> 'purged_stub'",
                id,
            )?;
            BTreeSet::new()
        }
        PackageScope::Library => ids(conn, "SELECT scope_id FROM scopes", &BTreeSet::new())?,
    };

    let mut selection = PackageSelection {
        objects: ids(conn,
            "SELECT object_id FROM objects WHERE owner_scope_id IN ids AND lifecycle <> 'purged_stub'
             UNION SELECT id FROM ids
             UNION SELECT r.object_id FROM scope_shared_refs r
                   JOIN objects o ON o.object_id = r.object_id
                   WHERE r.using_scope_id IN ids AND o.lifecycle <> 'purged_stub'",
            &scopes,
        )?,
        scopes,
    };
    let purged_shared = ids(
        conn,
        "SELECT r.object_id FROM scope_shared_refs r
         JOIN objects o ON o.object_id = r.object_id
         WHERE r.using_scope_id IN ids AND o.lifecycle = 'purged_stub'",
        &selection.scopes,
    )?;
    if let PackageScope::LibraryItem(id) = scope {
        selection.objects.insert(id);
    }

    // Chụp phần gốc Thư viện cho mọi dạng, chỉ mở rộng dữ liệu riêng ở phạm vi đã chọn.
    let home_scopes: BTreeSet<_> = selection.scopes.iter().copied().chain(library).collect();
    snapshot.select(
        conn,
        CORE,
        "scope",
        &home_scopes,
        "SELECT * FROM scopes WHERE scope_id IN ids ORDER BY scope_id",
    )?;
    snapshot.select(conn, CORE, "library", &home_scopes,
        "SELECT scope_id AS id, created_utc_ms FROM scopes WHERE scope_id IN ids AND scope_kind='library'")?;
    snapshot.select(
        conn,
        CORE,
        "context",
        &home_scopes,
        "SELECT context_id AS id, scope_id, parent_context_id, context_kind, name, created_utc_ms
         FROM contexts WHERE scope_id IN ids ORDER BY context_id",
    )?;

    let mut documents = BTreeSet::new();
    let mut assets = BTreeSet::new();
    for id in &selection.scopes {
        let one = BTreeSet::from([*id]);
        collect_scope(conn, &one, &mut snapshot)?;
        documents.extend(ids(conn,
            "SELECT d.doc_id FROM docs d JOIN objects o ON o.object_id=d.doc_id
             WHERE o.owner_scope_id IN ids AND o.lifecycle <> 'purged_stub'
             UNION SELECT doc_id FROM doc_placements WHERE scope_id IN ids
             UNION SELECT cd.doc_id FROM chapter_docs cd JOIN contexts c ON c.context_id=cd.context_id
             WHERE c.scope_id IN ids", &one)?);
        assets.extend(ids(conn, "SELECT asset_id FROM asset_items WHERE owner_scope_id IN ids
            UNION SELECT cover_asset_id FROM stories WHERE story_id IN ids AND cover_asset_id IS NOT NULL
            UNION SELECT cover_asset_id FROM volumes WHERE story_id IN ids AND cover_asset_id IS NOT NULL", &one)?);
        observe(Phase::AfterScope(*id))?;
    }
    if let PackageScope::LibraryItem(id) = scope {
        documents.insert(id);
    }
    documents.extend(ids(
        conn,
        "SELECT doc_id FROM docs WHERE doc_id IN ids",
        &selection.objects,
    )?);
    assets.extend(ids(
        conn,
        "SELECT asset_id FROM asset_items WHERE asset_id IN ids",
        &selection.objects,
    )?);
    selection.objects.extend(documents.iter().copied());

    let mut module_ids = BTreeSet::new();
    let mut parents = BTreeSet::new();
    for (name, codec) in codecs.iter() {
        let mut captured = codec.capture(conn, &selection)?;
        assets.extend(captured.asset_ids);
        documents.extend(captured.document_ids);
        snapshot.endpoints.extend(captured.external_endpoints);
        if !captured.records.is_empty() {
            snapshot
                .codecs
                .insert(name.to_owned(), codec_directory(name));
            for record in &mut captured.records {
                if let (Some(kind), Some(id)) = (record["kind"].as_str(), record_uuid(record, "id"))
                {
                    module_ids.insert((kind.to_owned(), id));
                }
                if let Some((field, kind)) = codec.capture_parent(record)
                    && let Some(id) = record_uuid(record, field)
                {
                    parents.insert((kind, id));
                }
                record.sort_all_objects();
            }
            captured.records.sort_by_cached_key(Value::to_string);
            snapshot.append(&codec_directory(name), captured.records);
        }
    }

    verify_module_objects(conn, &selection.objects, &home_scopes, &module_ids, codecs)?;
    collect_documents(conn, &documents, &home_scopes, history, &mut snapshot)?;
    // Phiên bản đã bỏ vẫn đi theo gói để số của nó không bị cấp lại, nên phải mang cả dấu đã bỏ.
    snapshot.select(
        conn,
        CORE,
        "object",
        &documents,
        "SELECT o.object_id, o.kind AS object_kind, o.owner_part, o.owner_scope_id, o.lifecycle,
                o.archive_op_id, o.presence, o.created_utc_ms, o.updated_utc_ms
         FROM doc_versions v JOIN objects o ON o.object_id = v.version_id
         JOIN objects d ON d.object_id = v.doc_id
         WHERE v.doc_id IN ids AND o.lifecycle = 'purged_stub' AND d.lifecycle <> 'purged_stub'
         ORDER BY o.object_id",
    )?;
    let archive_members = if matches!(scope, PackageScope::Library | PackageScope::Story(_)) {
        collect_archive(
            conn,
            &selection.objects,
            &module_ids,
            &parents,
            &mut snapshot,
        )?
    } else {
        BTreeSet::new()
    };
    // Chương đã bỏ (P-G44) cũng vậy: mục của mô-đun có thể còn trỏ tới, và thiếu dấu thì nơi nhận dựng lại Chương trống.
    let removed_chapters = ids(
        conn,
        "SELECT chapter_id FROM chapters JOIN objects ON object_id = chapter_id
         WHERE story_id IN ids AND lifecycle = 'purged_stub'",
        &selection.scopes,
    )?;
    snapshot.select(
        conn,
        CORE,
        "object",
        &removed_chapters.difference(&archive_members).copied().collect(),
        "SELECT object_id, kind AS object_kind, owner_part, owner_scope_id, lifecycle, archive_op_id,
                presence, created_utc_ms, updated_utc_ms FROM objects WHERE object_id IN ids ORDER BY object_id",
    )?;
    let missing_stubs: BTreeSet<_> = purged_shared
        .difference(&archive_members)
        .copied()
        .collect();
    snapshot.select(
        conn,
        CORE,
        "object",
        &missing_stubs,
        "SELECT object_id, kind AS object_kind, owner_part, owner_scope_id, lifecycle,
                NULL AS archive_op_id, 'outside_package' AS presence,
                created_utc_ms, updated_utc_ms
         FROM objects WHERE object_id IN ids ORDER BY object_id",
    )?;
    let mut asset_targets = selection.objects;
    asset_targets.extend(documents);
    assets.extend(ids(
        conn,
        "SELECT asset_id FROM asset_uses WHERE target_id IN ids",
        &asset_targets,
    )?);
    snapshot.select(
        conn,
        ASSETS,
        "asset_use",
        &asset_targets,
        "SELECT use_id AS id, asset_id, pinned_ver, use_kind, target_id, target_kind, caption, sort
         FROM asset_uses WHERE target_id IN ids ORDER BY use_id",
    )?;

    let encoded_keys = encode(&snapshot.content_keys)?;
    let mut query = conn.prepare(
        "SELECT content_key, asset_id FROM content_assets WHERE content_key IN (SELECT value FROM json_each(?1))
         ORDER BY content_key, asset_id",
    )?;
    for row in query.query_map([encoded_keys], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, [u8; 16]>(1)?))
    })? {
        let (key, id) = row?;
        let id = Uuid::from_bytes(id);
        assets.insert(id);
        snapshot.append(
            ASSETS,
            vec![json!({"kind":"content_asset","codec_version":1,"content_key":key,"asset_id":id})],
        );
    }
    collect_assets(conn, &assets, &mut snapshot)?;
    let mut provenance_targets = asset_targets.clone();
    provenance_targets.extend(assets.iter().copied());
    snapshot.select(
        conn,
        REFERENCES,
        "provenance",
        &provenance_targets,
        "SELECT p.provenance_id AS id, p.dest_object_id, p.source_object_id, p.source_kind,
                p.source_vault_id, p.source_revision_id, p.operation_kind, p.operation_id,
                p.recorded_utc_ms
         FROM provenance p
         JOIN objects o ON o.object_id = p.dest_object_id
         WHERE p.dest_object_id IN ids AND o.lifecycle <> 'purged_stub'
         ORDER BY p.recorded_utc_ms, p.provenance_id",
    )?;
    collect_external_endpoints(&mut snapshot, &asset_targets)?;
    Ok(snapshot)
}

fn collect_archive(
    conn: &Connection,
    selected: &BTreeSet<Uuid>,
    captured: &BTreeSet<(String, Uuid)>,
    parents: &BTreeSet<(&str, Uuid)>,
    snapshot: &mut Snapshot,
) -> Result<BTreeSet<Uuid>, AppError> {
    // Chỉ mở rộng đầu vào gom nhóm. Không đổi lựa chọn của codec, ảnh hay Dùng chung.
    let mut archived = selected.clone();
    let mut ledger_ids = BTreeSet::new();
    if !captured.is_empty() {
        let keys = captured.iter().map(|(_, id)| *id).collect();
        let mut query = conn.prepare(
            "SELECT object_id, kind, lifecycle FROM objects
             WHERE object_id IN (SELECT unhex(value) FROM json_each(?1))
             AND presence='present' AND lifecycle IN ('archived','active')",
        )?;
        let mut rows = query.query([uuid_list(&keys)])?;
        while let Some(row) = rows.next()? {
            let id = Uuid::from_bytes(row.get(0)?);
            let kind: String = row.get(1)?;
            let is_parent = parents.contains(&(kind.as_str(), id));
            // Revision và đối tượng khác loại có thể dùng chung UUID.
            if !captured.contains(&(kind, id)) {
                continue;
            }
            if row.get::<_, String>(2)? == "archived" {
                archived.insert(id);
            } else if is_parent {
                ledger_ids.insert(id);
            }
        }
    }
    // Một thao tác đang giữ đối tượng trong Lưu trữ cần đủ gốc và cả nhóm để khôi phục.
    let operations = ids(
        conn,
        "SELECT DISTINCT archive_op_id FROM objects WHERE object_id IN ids AND lifecycle='archived'",
        &archived,
    )?;
    let members = ids(
        conn,
        "SELECT object_id FROM archive_op_items WHERE op_id IN ids",
        &operations,
    )?;
    for (kind, query) in [
        (
            "archive_op",
            "SELECT * FROM archive_ops WHERE op_id IN ids ORDER BY op_id",
        ),
        (
            "archive_op_item",
            "SELECT * FROM archive_op_items WHERE op_id IN ids ORDER BY op_id,object_id",
        ),
    ] {
        snapshot.select(conn, REFERENCES, kind, &operations, query)?;
    }
    ledger_ids.extend(&members);
    snapshot.select(conn, CORE, "object", &ledger_ids,
        "SELECT object_id, kind AS object_kind, owner_part, owner_scope_id, lifecycle, archive_op_id,
                presence, created_utc_ms, updated_utc_ms FROM objects WHERE object_id IN ids ORDER BY object_id")?;
    Ok(members)
}

fn verify_module_objects(
    conn: &Connection,
    selected: &BTreeSet<Uuid>,
    scopes: &BTreeSet<Uuid>,
    captured: &BTreeSet<(String, Uuid)>,
    codecs: &CodecRegistry<'_>,
) -> Result<(), AppError> {
    // Gom theo owner_part và sắp tên ổn định để không phụ thuộc thứ tự ID đối tượng.
    let required = records(
        conn,
        "object",
        "SELECT object_id, kind AS object_kind, owner_part FROM objects
         WHERE object_id IN ids AND presence='present'
           AND lifecycle <> 'purged_stub' AND owner_part GLOB 'm[0-9][0-9]_*'
         ORDER BY owner_part, object_id",
        &uuid_list(selected),
    )?;
    let mut missing = BTreeMap::new();
    let mut first_missing_id = None;
    for row in &required {
        let id = record_uuid(row, "object_id")
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Missing object ID"))?;
        let kind = row["object_kind"]
            .as_str()
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Missing object kind"))?;
        let owner_part = row["owner_part"]
            .as_str()
            .ok_or_else(|| AppError::new("db.integrity").with_detail("Missing owner part"))?;
        if !captured.contains(&(kind.to_owned(), id)) {
            first_missing_id.get_or_insert(id);
            let reason_key = if codecs.get(owner_part).is_some() {
                "missing_record"
            } else {
                "missing_codec"
            };
            missing.entry(owner_part.to_owned()).or_insert(reason_key);
        }
    }
    // tr_sources không có dòng riêng trong objects nên kiểm thẳng theo phạm vi gói.
    if codecs.get("m10_tr").is_none() {
        let missing_binding: Option<[u8; 16]> = conn
            .query_row(
                "SELECT ts.source_binding_id
                 FROM tr_sources ts
                 JOIN contexts c ON c.context_id = ts.context_id
                 WHERE ts.translated_doc_id IN (SELECT unhex(value) FROM json_each(?1))
                   AND c.scope_id IN (SELECT unhex(value) FROM json_each(?2))
                 ORDER BY ts.source_binding_id
                 LIMIT 1",
                rusqlite::params![uuid_list(selected), uuid_list(scopes)],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = missing_binding {
            first_missing_id.get_or_insert(Uuid::from_bytes(id));
            missing
                .entry("m10_tr".to_owned())
                .or_insert("missing_codec");
        }
    }
    if let Some(id) = first_missing_id {
        let mut error = AppError::new("io.unreadable")
            .with_detail(format!("Missing module exchange record for {id}"));
        error.fields = Some(
            missing
                .into_iter()
                .map(|(field, reason_key)| FieldError {
                    field,
                    reason_key: reason_key.to_owned(),
                })
                .collect(),
        );
        return Err(error);
    }
    Ok(())
}

fn collect_external_endpoints(
    snapshot: &mut Snapshot,
    selected: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    let present: BTreeSet<_> = snapshot
        .groups
        .values()
        .flatten()
        .filter_map(|record| Some((record["kind"].as_str()?, record_uuid(record, "id")?)))
        .collect();
    for record in snapshot.groups.values().flatten() {
        let columns = match record["kind"].as_str() {
            Some("scope_shared_ref" | "policy_exception") => ("object_id", "object_kind"),
            Some("relation_evidence") => ("link_object_id", "link_kind"),
            Some("route_node") => ("scene_id", "scene_kind"),
            _ => continue,
        };
        let Some(id) = record[columns.0].as_str() else {
            continue;
        };
        let id = Uuid::parse_str(id)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
        let kind = record[columns.1].as_str().ok_or_else(|| {
            AppError::new("db.integrity").with_detail(format!("Missing kind of endpoint {id}"))
        })?;
        if !present.contains(&(kind, id)) {
            snapshot.endpoints.insert(ExternalEndpoint {
                id,
                kind: kind.to_owned(),
                reason: if selected.contains(&id) {
                    "No exchange record for selected endpoint"
                } else {
                    "Endpoint is outside the selected scope"
                }
                .to_owned(),
            });
        }
    }
    Ok(())
}

fn require_id(conn: &Connection, sql: &str, id: Uuid) -> Result<(), AppError> {
    if conn
        .query_row(sql, [id.as_bytes()], |_| Ok(()))
        .optional()?
        .is_none()
    {
        return Err(AppError::new("notfound.object").with_detail(format!("Package scope {id}")));
    }
    Ok(())
}

fn collect_scope(
    conn: &Connection,
    scope: &BTreeSet<Uuid>,
    snapshot: &mut Snapshot,
) -> Result<(), AppError> {
    for (kind, select) in [
        ("story", "SELECT story_id AS id, title, description, cover_asset_id, sort_key, created_utc_ms, updated_utc_ms
                   FROM stories WHERE story_id IN ids"),
        ("volume", "SELECT volume_id AS id, story_id, title, sort_key, cover_asset_id, detached, created_utc_ms
                    FROM volumes WHERE story_id IN ids ORDER BY volume_id"),
        ("chapter_kind", "SELECT * FROM chapter_kinds WHERE story_id IN ids ORDER BY kind_id"),
        ("chapter", "SELECT chapter_id AS id, story_id, title, kind_id, detached, created_utc_ms
                     FROM chapters WHERE story_id IN ids ORDER BY chapter_id"),
        ("chapter_placement", "SELECT * FROM chapter_placements WHERE story_id IN ids ORDER BY context_id, chapter_id"),
        ("chapter_status_label", "SELECT * FROM chapter_status_labels WHERE scope_id IN ids ORDER BY label_id"),
        ("story_received_default", "SELECT * FROM story_received_defaults WHERE story_id IN ids ORDER BY setting_key"),
        ("scope_setting", "SELECT * FROM scope_settings WHERE target_id IN ids OR target_id IN
                           (SELECT volume_id FROM volumes WHERE story_id IN ids) ORDER BY target_id, setting_key"),
        ("module_preference", "SELECT * FROM module_preferences WHERE target_id IN ids OR target_id IN
                               (SELECT volume_id FROM volumes WHERE story_id IN ids) ORDER BY target_id, module_code"),
        ("feature_override", "SELECT * FROM feature_overrides WHERE target_id IN ids OR target_id IN
                              (SELECT volume_id FROM volumes WHERE story_id IN ids) ORDER BY target_id, feature_key"),
        ("policy_rule", "SELECT * FROM policy_rules WHERE target_id IN ids OR target_id IN
                         (SELECT volume_id FROM volumes WHERE story_id IN ids) ORDER BY target_id, rule_code"),
        ("policy_exception", "SELECT * FROM policy_exceptions WHERE context_id IN
                              (SELECT context_id FROM contexts WHERE scope_id IN ids) ORDER BY exception_id"),
        ("kit_apply", "SELECT * FROM kit_applies WHERE target_id IN ids OR target_id IN
                       (SELECT volume_id FROM volumes WHERE story_id IN ids) ORDER BY apply_id"),
    ] {
        snapshot.select(conn, CORE, kind, scope, select)?;
    }
    for (kind, select) in [
        (
            "scope_shared_ref",
            "SELECT * FROM scope_shared_refs WHERE using_scope_id IN ids ORDER BY object_id",
        ),
        (
            "branch_meta",
            "SELECT b.* FROM branch_meta b JOIN contexts c USING (context_id)
                         WHERE c.scope_id IN ids ORDER BY context_id",
        ),
        (
            "branch_fork_head",
            "SELECT b.* FROM branch_fork_heads b JOIN contexts c USING (context_id)
                              WHERE c.scope_id IN ids ORDER BY context_id,doc_id,revision_id",
        ),
        (
            "route_node",
            "SELECT r.* FROM route_nodes r JOIN contexts c USING(context_id)
                           WHERE c.scope_id IN ids ORDER BY context_id,node_id",
        ),
        (
            "route_flag",
            "SELECT r.* FROM route_flags r JOIN contexts c USING(context_id)
                           WHERE c.scope_id IN ids ORDER BY context_id,flag_key",
        ),
        (
            "route_edge",
            "SELECT r.* FROM route_edges r JOIN contexts c USING(context_id)
                           WHERE c.scope_id IN ids ORDER BY context_id,edge_id",
        ),
        (
            "route_merge",
            "SELECT r.* FROM route_merges r JOIN contexts c USING(context_id)
                            WHERE c.scope_id IN ids ORDER BY context_id,merge_id",
        ),
        (
            "work_progress",
            "SELECT p.* FROM work_progress p JOIN contexts c USING(context_id)
                              WHERE c.scope_id IN ids ORDER BY progress_id",
        ),
        (
            "chapter_note",
            "SELECT n.* FROM chapter_notes n JOIN chapters c USING (chapter_id)
                          WHERE c.story_id IN ids ORDER BY note_id",
        ),
    ] {
        let mut rows = records(conn, kind, select, &uuid_list(scope))?;
        if kind == "work_progress" {
            // Nhãn đặt lẻ giữ nguyên dạng gói cũ, để bản app chưa có cột này còn đọc được.
            for fields in rows.iter_mut().filter_map(Value::as_object_mut) {
                if fields.get("batch_id").is_some_and(Value::is_null) {
                    fields.remove("batch_id");
                }
            }
        }
        snapshot.append(REFERENCES, rows);
    }
    Ok(())
}

fn collect_assets(
    conn: &Connection,
    assets: &BTreeSet<Uuid>,
    snapshot: &mut Snapshot,
) -> Result<(), AppError> {
    let keys = uuid_list(assets);
    snapshot.append(ASSETS, records(conn, "asset",
        "SELECT i.asset_id AS id, i.owner_scope_id, i.folder, i.display_name, i.alt_text, i.pack_id, i.pack_item_key,
                i.created_utc_ms, v.ver, v.sha256, a.mime_type AS mime, v.width, v.height, v.exif_stripped,
                v.created_utc_ms AS version_created_utc_ms, a.first_seen_utc_ms
         FROM asset_items i JOIN asset_versions v ON v.asset_id=i.asset_id AND v.ver=i.current_ver
         JOIN asset_objects a USING(sha256) WHERE i.asset_id IN ids ORDER BY i.asset_id", &keys)?);
    snapshot.append(
        ASSETS,
        records(
            conn,
            "asset_version",
            "SELECT v.*, a.mime_type AS mime, a.first_seen_utc_ms
         FROM asset_versions v JOIN asset_items i USING(asset_id)
         JOIN asset_objects a USING(sha256)
         WHERE v.asset_id IN ids AND v.ver<>i.current_ver ORDER BY v.asset_id,v.ver",
            &keys,
        )?,
    );
    let mut query = conn.prepare(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT DISTINCT a.sha256,a.byte_size FROM asset_objects a JOIN asset_versions v USING(sha256)
         WHERE v.asset_id IN ids ORDER BY a.sha256",
    )?;
    for row in query.query_map([keys], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })? {
        let (hash, size) = row?;
        if asset_path(&hash).is_none() {
            return Err(
                AppError::new("io.unreadable").with_detail(format!("Invalid asset hash: {hash}"))
            );
        }
        let size = u64::try_from(size)
            .map_err(|error| AppError::new("db.integrity").with_detail(error.to_string()))?;
        snapshot.assets.insert(hash, size);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Nghiệm thu P-A43: revision cùng UUID không đại diện cho đối tượng ngoài gói.
    #[test]
    fn p_a43_collects_the_endpoint_even_if_a_revision_uses_its_id() {
        let id = Uuid::new_v4();
        let mut snapshot = Snapshot::default();
        snapshot.append(DOCUMENTS, vec![json!({"kind": "doc_revision", "id": id})]);
        snapshot.append(
            REFERENCES,
            vec![json!({"kind": "scope_shared_ref", "object_kind": "idea", "object_id": id})],
        );
        collect_external_endpoints(&mut snapshot, &BTreeSet::new()).unwrap();
        let endpoint = snapshot.endpoints.first().unwrap();
        assert_eq!(endpoint.id, id);
        assert_eq!(endpoint.kind, "idea");

        snapshot.append(
            "records/modules/m01_idea",
            vec![json!({"kind": "idea", "id": id})],
        );
        snapshot.endpoints.clear();
        collect_external_endpoints(&mut snapshot, &BTreeSet::new()).unwrap();
        assert!(snapshot.endpoints.is_empty());
    }
}
