//! Codec gói trao đổi cho liên kết nguồn và lượt rà bản dịch M10 (`m10_tr`, phiên bản 1).

mod context;
mod review;
use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::ExternalSource;
use crate::{
    common::{
        error::{AppError, FieldError},
        id::{ContextId, DocId},
    },
    foundation::n1_vault::{
        import::{ImportCompareContext, ImportComparison, ImportLoadContext},
        package::{IncomingSupport, ModuleRecords, PackageCodec, PackageSelection, RestoreCodec},
    },
    foundation::n4_versions::find_visible_revision,
};

/// Tên codec gói của M10.
pub const TR_CODEC_NAME: &str = "m10_tr";

const TR_CODEC_VERSION: u32 = 1;
const TR_SOURCE_KIND: &str = "tr_source";
const REFERENCE_TARGETS: &[(&str, &str)] = &[
    ("context_id", "context"),
    ("translated_doc_id", "doc"),
    ("translated_version_id", "doc_version"),
    ("source_doc_id", "doc"),
    ("source_revision_id", "doc_revision"),
];

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TrSourceRecord {
    id: Uuid,
    kind: String,
    codec_version: u32,
    context_id: Uuid,
    translated_doc_id: Uuid,
    translated_version_id: Uuid,
    #[serde(default)]
    source_doc_id: Option<Uuid>,
    #[serde(default)]
    source_revision_id: Option<Uuid>,
    #[serde(default)]
    external_source_ref: Option<ExternalSource>,
    active: u8,
    confirmed_utc_ms: i64,
    // Lượt bỏ đánh dấu đã gỡ liên kết. Chỉ ghi khi có, để gói không đổi với kho chưa bỏ đánh dấu bản nào.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cleared_op_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cleared_utc_ms: Option<i64>,
}

/// Codec gói cho `tr_sources`, `tr_reviews` và gói ngữ cảnh (phiên bản 1). Không phụ thuộc cờ `lang.pair`.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrPackageCodec;

impl PackageCodec for TrPackageCodec {
    fn name(&self) -> &str {
        TR_CODEC_NAME
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        if record["kind"] == TR_SOURCE_KIND {
            REFERENCE_TARGETS
        } else if record["kind"] == review::KIND {
            review::REFERENCE_TARGETS
        } else if record["kind"] == "tr_term" {
            &[("scope_id", "story"), ("profile_id", "wiki_profile")]
        } else if record["kind"] == "tr_context_package" {
            &[
                ("context_id", "context"),
                ("doc_id", "doc"),
                ("revision_id", "doc_revision"),
                ("profile_items[].source_id", "wiki_profile"),
                ("doc_items[].source_id", "doc"),
                ("scene_items[].source_id", "tl_scene"),
            ]
        } else {
            &[]
        }
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        validate(record)
    }

    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut records = Vec::new();
        let mut document_ids = BTreeSet::new();
        let mut selected_bindings = BTreeSet::new();

        let mut statement = workspace.prepare(
            "SELECT ts.source_binding_id, ts.context_id, c.scope_id, s.scope_kind,
                    ts.translated_doc_id, ts.translated_version_id,
                    ts.source_doc_id, ts.source_revision_id, ts.external_source_ref,
                    ts.active, ts.confirmed_utc_ms, ts.cleared_op_id, ts.cleared_utc_ms,
                    EXISTS (SELECT 1 FROM doc_heads h WHERE h.context_id = ts.context_id
                            AND h.doc_id = ts.source_doc_id)
             FROM tr_sources ts
             JOIN contexts c ON c.context_id = ts.context_id
             JOIN scopes s ON s.scope_id = c.scope_id
             ORDER BY ts.source_binding_id",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let translated_doc_id = Uuid::from_bytes(row.get(4)?);
            let scope_id = Uuid::from_bytes(row.get(2)?);
            let scope_kind: String = row.get(3)?;
            // Ngữ cảnh Thư viện luôn đi kèm mọi gói; với LibraryItem vẫn lọc bỏ ngữ cảnh Truyện ngoài gói.
            let context_in_package = scope_kind == "library" || selection.contains_scope(scope_id);
            if !selection.contains_object(translated_doc_id) || !context_in_package {
                continue;
            }
            let id = Uuid::from_bytes(row.get(0)?);
            let context_id = Uuid::from_bytes(row.get(1)?);
            let translated_version_id = Uuid::from_bytes(row.get(5)?);
            let source_doc_id = row.get::<_, Option<[u8; 16]>>(6)?.map(Uuid::from_bytes);
            let source_revision_id = row.get::<_, Option<[u8; 16]>>(7)?.map(Uuid::from_bytes);
            let external_raw: Option<String> = row.get(8)?;
            let external_source_ref = match external_raw {
                Some(raw) => Some(serde_json::from_str::<ExternalSource>(&raw).map_err(
                    |error| AppError::new("db.integrity").with_detail(error.to_string()),
                )?),
                None => None,
            };
            let active_raw: i64 = row.get(9)?;
            let active = match active_raw {
                0 => 0,
                1 => 1,
                _ => {
                    return Err(AppError::new("db.integrity")
                        .with_detail(format!("Invalid tr_sources.active value: {active_raw}")));
                }
            };
            let confirmed_utc_ms: i64 = row.get(10)?;
            let record = TrSourceRecord {
                id,
                kind: TR_SOURCE_KIND.to_owned(),
                codec_version: TR_CODEC_VERSION,
                context_id,
                translated_doc_id,
                translated_version_id,
                source_doc_id,
                source_revision_id,
                external_source_ref,
                active,
                confirmed_utc_ms,
                cleared_op_id: row.get::<_, Option<[u8; 16]>>(11)?.map(Uuid::from_bytes),
                cleared_utc_ms: row.get(12)?,
            };
            validate_source_shape(&record, "db.integrity")?;
            if let Some(doc_id) = source_doc_id
                && !selection.contains_object(doc_id)
            {
                // Lần gắn đã thôi mà bản gốc ở nơi khác (hai bài đã dời riêng) chỉ là lịch sử: không kéo một
                // bài ngoài Truyện vào gói vì nó.
                if active == 0 && !row.get::<_, bool>(13)? {
                    continue;
                }
                document_ids.insert(doc_id);
            }
            selected_bindings.insert(id);
            let value = serde_json::to_value(record)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            records.push(value);
        }

        check_unsupported_tables(workspace, &selected_bindings)?;

        review::capture(workspace, &selected_bindings, &mut records)?;
        context::capture(workspace, selection, &mut records)?;
        Ok(ModuleRecords {
            records,
            document_ids,
            ..ModuleRecords::default()
        })
    }
}

impl RestoreCodec for TrPackageCodec {
    fn name(&self) -> &str {
        TR_CODEC_NAME
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        PackageCodec::reference_targets(self, record)
    }

    fn import_parent(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        match record["kind"].as_str()? {
            TR_SOURCE_KIND | review::KIND => Some(("translated_doc_id", "doc")),
            "tr_term" => Some(("scope_id", "story")),
            "tr_context_package" => Some(("doc_id", "doc")),
            _ => None,
        }
    }

    fn language_pair(&self, record: &Value) -> Option<(Uuid, Uuid)> {
        if record["kind"] != TR_SOURCE_KIND || record["active"] != 1 {
            return None;
        }
        let doc = |field: &str| Uuid::deserialize(&record[field]).ok();
        doc("translated_doc_id").zip(doc("source_doc_id"))
    }

    fn reference_revisions(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        match record["kind"].as_str() {
            Some(TR_SOURCE_KIND | review::KIND) => &[("source_doc_id", "source_revision_id")],
            _ => &[],
        }
    }

    // Con của Doc được thay trọn nhóm khi Doc lấy bản gói. Thuật ngữ thuộc Truyện, chưa mở đường thay.
    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::for_kind(record["kind"] != "tr_term"))
    }

    // Bản gốc không có trong kho thì bản dịch vẫn vào, thành bản thảo chưa có nguồn.
    fn may_skip_child(&self, kind: &str) -> bool {
        matches!(kind, TR_SOURCE_KIND | review::KIND)
    }

    fn import_child_present(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<Option<bool>, AppError> {
        let sql = match record["kind"].as_str() {
            Some(TR_SOURCE_KIND) => {
                let source = parse_record(record)?;
                // Ngoài khóa chính, ux_tr_sources_active chỉ dành một nguồn
                // hiệu lực cho mỗi phiên bản dịch trong cùng ngữ cảnh.
                let present = db
                    .prepare_cached(
                        "SELECT EXISTS(SELECT 1 FROM tr_sources WHERE source_binding_id=?1)
                         OR (?2=1 AND EXISTS(SELECT 1 FROM tr_sources
                             WHERE context_id=?3 AND translated_version_id=?4 AND active=1))",
                    )?
                    .query_row(
                        params![
                            source.id.as_bytes(),
                            source.active,
                            source.context_id.as_bytes(),
                            source.translated_version_id.as_bytes()
                        ],
                        |row| row.get(0),
                    )?;
                return Ok(Some(present));
            }
            Some(review::KIND) => "SELECT EXISTS(SELECT 1 FROM tr_reviews WHERE review_id=?1)",
            Some("tr_term") => "SELECT EXISTS(SELECT 1 FROM tr_terms WHERE term_id=?1)",
            Some("tr_context_package") => {
                "SELECT EXISTS(SELECT 1 FROM tr_context_packages WHERE package_id=?1)"
            }
            _ => return Ok(None),
        };
        let id = Uuid::deserialize(&record["id"])
            .map_err(|_| unreadable("Invalid translation record ID"))?;
        Ok(Some(
            db.prepare_cached(sql)?
                .query_row([id.as_bytes()], |r| r.get(0))?,
        ))
    }

    fn matches_existing_import(
        &self,
        db: &Connection,
        record: &Value,
        _: &ImportCompareContext,
    ) -> Result<ImportComparison, AppError> {
        // Nhóm có cả con đã sửa và con vắng vẫn cần một quyết định cho cha.
        // Đọc nội dung thuật ngữ và gói ngữ cảnh chỉ khi có hàng tại đích.
        if matches!(
            record["kind"].as_str(),
            Some("tr_term" | "tr_context_package")
        ) && self.import_child_present(db, record)? == Some(false)
        {
            return Ok(ImportComparison::Different);
        }
        if matches!(record["kind"].as_str(), Some(TR_SOURCE_KIND | review::KIND))
            && self.import_child_present(db, record)? == Some(false)
            && is_source_gone(db, record)?
        {
            // Liên kết không nạp được thì không có gì để hỏi.
            return Ok(ImportComparison::Same);
        }
        self.matches_existing(db, record)
    }

    fn import_working_version(&self, record: &Value) -> Option<(&'static str, &'static str)> {
        (record["kind"] == TR_SOURCE_KIND).then_some(("translated_version_id", "context_id"))
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        validate(record)
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        load_records(workspace, records, None)
    }

    fn load_import(
        &self,
        workspace: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load_records(workspace, records, Some(context))
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        let mut statement = workspace.prepare_cached(
            "SELECT context_id, translated_doc_id, translated_version_id,
                    source_doc_id, source_revision_id, external_source_ref,
                    active, confirmed_utc_ms, cleared_op_id, cleared_utc_ms
             FROM tr_sources
             WHERE source_binding_id = ?1",
        )?;
        for value in records {
            if value["kind"] == review::KIND {
                review::verify(workspace, value)?;
                continue;
            }
            if value["kind"] != TR_SOURCE_KIND {
                context::verify(workspace, value)?;
                continue;
            }
            let expected = parse_record(value)?;
            let found = statement
                .query_row([expected.id.as_bytes()], |row| {
                    let context_id = Uuid::from_bytes(row.get(0)?);
                    let translated_doc_id = Uuid::from_bytes(row.get(1)?);
                    let translated_version_id = Uuid::from_bytes(row.get(2)?);
                    let source_doc_id = row.get::<_, Option<[u8; 16]>>(3)?.map(Uuid::from_bytes);
                    let source_revision_id =
                        row.get::<_, Option<[u8; 16]>>(4)?.map(Uuid::from_bytes);
                    let external_raw: Option<String> = row.get(5)?;
                    let active_raw: i64 = row.get(6)?;
                    let confirmed_utc_ms: i64 = row.get(7)?;
                    Ok((
                        context_id,
                        translated_doc_id,
                        translated_version_id,
                        source_doc_id,
                        source_revision_id,
                        external_raw,
                        active_raw,
                        confirmed_utc_ms,
                        row.get::<_, Option<[u8; 16]>>(8)?.map(Uuid::from_bytes),
                        row.get::<_, Option<i64>>(9)?,
                    ))
                })
                .optional()?
                .ok_or_else(|| {
                    unreadable(format!(
                        "Missing restored translation binding: {}",
                        expected.id
                    ))
                })?;
            let external = match found.5 {
                Some(raw) => Some(serde_json::from_str::<ExternalSource>(&raw).map_err(
                    |error| unreadable(format!("Invalid stored external_source_ref: {error}")),
                )?),
                None => None,
            };
            let matches = found.0 == expected.context_id
                && found.1 == expected.translated_doc_id
                && found.2 == expected.translated_version_id
                && found.3 == expected.source_doc_id
                && is_same_text(workspace, found.4, expected.source_revision_id)?
                && external == expected.external_source_ref
                && found.6 == i64::from(expected.active)
                && found.7 == expected.confirmed_utc_ms
                && found.8 == expected.cleared_op_id
                && found.9 == expected.cleared_utc_ms;
            if !matches {
                return Err(unreadable(format!(
                    "Restored translation binding differs: {}",
                    expected.id
                )));
            }
        }
        Ok(())
    }
}

fn validate(record: &Value) -> Result<(), AppError> {
    if record["kind"] == review::KIND {
        review::validate(record)
    } else {
        context::validate(record)
    }
}

fn parse_record(value: &Value) -> Result<TrSourceRecord, AppError> {
    let object = value
        .as_object()
        .ok_or_else(|| unreadable("Translation record must be a JSON object"))?;
    match object.get("kind").and_then(Value::as_str) {
        Some(TR_SOURCE_KIND) => {}
        Some(other) => {
            let mut error = unreadable(format!("Unsupported translation record kind: {other}"));
            error.fields = Some(vec![FieldError {
                field: other.to_owned(),
                reason_key: "unsupported_table".to_owned(),
            }]);
            return Err(error);
        }
        None => return Err(unreadable("Missing or invalid translation record kind")),
    }
    let record: TrSourceRecord = serde_json::from_value(value.clone())
        .map_err(|error| unreadable(format!("Invalid translation record: {error}")))?;
    if record.codec_version != TR_CODEC_VERSION {
        return Err(unreadable(format!(
            "Unsupported translation codec version: {}",
            record.codec_version
        )));
    }
    if record.active > 1 {
        return Err(unreadable(format!(
            "Invalid translation active flag: {}",
            record.active
        )));
    }
    if record.cleared_op_id.is_some() != record.cleared_utc_ms.is_some()
        || (record.cleared_op_id.is_some() && record.active == 1)
    {
        return Err(unreadable("Invalid cleared translation binding"));
    }
    validate_source_shape(&record, "io.unreadable")?;
    Ok(record)
}

fn validate_source_shape(record: &TrSourceRecord, code: &str) -> Result<(), AppError> {
    match (
        record.source_doc_id,
        record.source_revision_id,
        &record.external_source_ref,
    ) {
        (Some(source_doc_id), Some(_), None) => {
            if source_doc_id == record.translated_doc_id {
                return Err(AppError::new(code)
                    .with_detail("Translation source document matches translated document"));
            }
            Ok(())
        }
        (None, None, Some(_)) => Ok(()),
        _ => Err(AppError::new(code).with_detail(
            "Translation binding must have exactly one valid internal or external source",
        )),
    }
}

fn check_unsupported_tables(
    conn: &Connection,
    selected_bindings: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    let mut unsupported = BTreeSet::new();

    if !selected_bindings.is_empty() {
        if has_matching_uuid(
            conn,
            "SELECT DISTINCT source_binding_id FROM tr_alignment_groups",
            |id| selected_bindings.contains(&id),
        )? {
            unsupported.insert("tr_alignment_groups");
        }
        if has_matching_uuid(
            conn,
            "SELECT DISTINCT g.source_binding_id FROM tr_alignment_members m
             JOIN tr_alignment_groups g ON g.group_id = m.group_id",
            |id| selected_bindings.contains(&id),
        )? {
            unsupported.insert("tr_alignment_members");
        }
    }

    if !unsupported.is_empty() {
        let mut error = unreadable("Translation package contains unsupported tables");
        error.fields = Some(
            unsupported
                .into_iter()
                .map(|table| FieldError {
                    field: table.to_owned(),
                    reason_key: "unsupported_table".to_owned(),
                })
                .collect(),
        );
        return Err(error);
    }
    Ok(())
}

fn has_matching_uuid(
    conn: &Connection,
    sql: &str,
    predicate: impl Fn(Uuid) -> bool,
) -> Result<bool, AppError> {
    let mut statement = conn.prepare(sql)?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let id = Uuid::from_bytes(row.get(0)?);
        if predicate(id) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn load_records(
    tx: &Transaction<'_>,
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<(), AppError> {
    context::load(tx, records, context)?;
    let mut parsed = Vec::with_capacity(records.len());
    let mut seen_ids = BTreeSet::new();
    let mut active_versions = BTreeSet::new();
    let mut unsourced = BTreeSet::new();

    for value in records {
        if value["kind"] != TR_SOURCE_KIND {
            continue;
        }
        let record = parse_record(value)?;
        if !seen_ids.insert(record.id) {
            return Err(unreadable(format!(
                "Duplicate translation binding ID in batch: {}",
                record.id
            )));
        }
        if record.active == 1
            && !active_versions.insert((record.context_id, record.translated_version_id))
        {
            return Err(unreadable(format!(
                "Multiple active translation bindings for version {}",
                record.translated_version_id
            )));
        }
        if let Some(import) = context
            && !has_usable_source(tx, &record)?
        {
            import.skip_record(TR_SOURCE_KIND, record.id);
            unsourced.insert(record.id);
            continue;
        }
        verify_references(tx, &record)?;
        parsed.push(record);
    }

    // Hạ cờ active của cả Doc dịch trong ngữ cảnh đang nhập trước khi chèn/cập nhật
    // để không sót liên kết chỉ có ở máy của phiên bản khác và không vỡ ux_tr_sources_active.
    if let Some(import_context) = context {
        let replaced_parents: BTreeSet<(Uuid, Uuid)> = parsed
            .iter()
            .filter(|record| import_context.takes_incoming(record.translated_doc_id))
            .map(|record| (record.context_id, record.translated_doc_id))
            .collect();
        for (context_id, doc_id) in replaced_parents {
            tx.execute(
                "UPDATE tr_sources SET active = 0
                 WHERE context_id = ?1 AND translated_doc_id = ?2 AND active = 1",
                params![context_id.as_bytes(), doc_id.as_bytes()],
            )?;
        }
        review::clear_replaced(
            tx,
            parsed
                .iter()
                .filter(|record| import_context.takes_incoming(record.translated_doc_id))
                .map(|record| record.id),
        )?;
    }

    // Nạp bản ghi inactive trước active để giữ thứ tự lịch sử an toàn dù gói bị đảo.
    parsed.sort_by_key(|record| (record.active, record.confirmed_utc_ms, record.id));
    for record in parsed {
        let external =
            match &record.external_source_ref {
                Some(reference) => Some(serde_json::to_string(reference).map_err(|error| {
                    AppError::new("internal.bug").with_detail(error.to_string())
                })?),
                None => None,
            };
        let replaces_parent =
            context.is_some_and(|ctx| ctx.takes_incoming(record.translated_doc_id));
        if replaces_parent {
            let existing: Option<([u8; 16], [u8; 16], [u8; 16])> = tx
                .query_row(
                    "SELECT context_id, translated_doc_id, translated_version_id
                     FROM tr_sources WHERE source_binding_id = ?1",
                    [record.id.as_bytes()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            if let Some((ctx_id, doc_id, ver_id)) = existing {
                if ctx_id != *record.context_id.as_bytes()
                    || doc_id != *record.translated_doc_id.as_bytes()
                    || ver_id != *record.translated_version_id.as_bytes()
                {
                    return Err(unreadable(format!(
                        "Translation binding ID {} belongs to another version",
                        record.id
                    )));
                }
                tx.execute(
                    "UPDATE tr_sources
                     SET source_doc_id = ?2, source_revision_id = ?3,
                         external_source_ref = ?4, active = ?5, confirmed_utc_ms = ?6,
                         cleared_op_id = ?7, cleared_utc_ms = ?8
                     WHERE source_binding_id = ?1",
                    params![
                        record.id.as_bytes(),
                        record.source_doc_id.as_ref().map(Uuid::as_bytes),
                        record.source_revision_id.as_ref().map(Uuid::as_bytes),
                        external,
                        i64::from(record.active),
                        record.confirmed_utc_ms,
                        record.cleared_op_id.as_ref().map(Uuid::as_bytes),
                        record.cleared_utc_ms,
                    ],
                )
                .map_err(|error| {
                    unreadable(format!("Cannot update translation binding: {error}"))
                })?;
                continue;
            }
        }
        tx.execute(
            "INSERT INTO tr_sources (source_binding_id, context_id, translated_doc_id,
                 translated_version_id, source_doc_id, source_revision_id,
                 external_source_ref, active, confirmed_utc_ms, cleared_op_id, cleared_utc_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                record.id.as_bytes(),
                record.context_id.as_bytes(),
                record.translated_doc_id.as_bytes(),
                record.translated_version_id.as_bytes(),
                record.source_doc_id.as_ref().map(Uuid::as_bytes),
                record.source_revision_id.as_ref().map(Uuid::as_bytes),
                external,
                i64::from(record.active),
                record.confirmed_utc_ms,
                record.cleared_op_id.as_ref().map(Uuid::as_bytes),
                record.cleared_utc_ms,
            ],
        )
        .map_err(|error| unreadable(format!("Cannot insert translation binding: {error}")))?;
    }
    review::load(tx, records, context, &unsourced)
}

fn verify_references(tx: &Transaction<'_>, record: &TrSourceRecord) -> Result<(), AppError> {
    let context_exists: bool = tx
        .prepare_cached("SELECT EXISTS(SELECT 1 FROM contexts WHERE context_id = ?1)")?
        .query_row([record.context_id.as_bytes()], |row| row.get(0))?;
    if !context_exists {
        return Err(unreadable(format!(
            "Missing context for translation binding: {}",
            record.context_id
        )));
    }
    let version_exists: bool = tx
        .prepare_cached(
            "SELECT EXISTS(SELECT 1 FROM doc_versions WHERE doc_id = ?1 AND version_id = ?2)",
        )?
        .query_row(
            params![
                record.translated_doc_id.as_bytes(),
                record.translated_version_id.as_bytes(),
            ],
            |row| row.get(0),
        )?;
    if !version_exists {
        return Err(unreadable(format!(
            "Missing translated version for translation binding: {}",
            record.translated_version_id
        )));
    }
    let tip_exists: bool = tx.prepare_cached(
        "SELECT EXISTS(SELECT 1 FROM doc_version_tips WHERE context_id = ?1 AND doc_id = ?2 AND version_id = ?3)",
    )?
    .query_row(
        params![
            record.context_id.as_bytes(),
            record.translated_doc_id.as_bytes(),
            record.translated_version_id.as_bytes(),
        ],
        |row| row.get(0),
    )?;
    if !tip_exists {
        return Err(unreadable(format!(
            "Translated version is absent from context {}: {}",
            record.context_id, record.translated_version_id
        )));
    }
    if let (Some(source_doc_id), Some(source_revision_id)) =
        (record.source_doc_id, record.source_revision_id)
        && !has_source(tx, record, source_doc_id, source_revision_id)?
    {
        return Err(unreadable(format!(
            "Missing source revision for translation binding: {source_revision_id}"
        )));
    }
    Ok(())
}

/// Nguồn của liên kết có ở đúng nơi của bản dịch, sau khi phần nền của gói đã vào kho. Lần gắn đã thôi chỉ cần
/// mốc của nó còn trong kho.
fn has_usable_source(tx: &Transaction<'_>, record: &TrSourceRecord) -> Result<bool, AppError> {
    let (Some(doc), Some(revision)) = (record.source_doc_id, record.source_revision_id) else {
        return Ok(true);
    };
    if record.active == 0 {
        return has_source(tx, record, doc, revision);
    }
    Ok(tx
        .prepare_cached(
            "SELECT 1 FROM doc_heads h JOIN objects o ON o.object_id = h.doc_id
             WHERE h.context_id = ?1 AND h.doc_id = ?2
               AND o.presence = 'present' AND o.lifecycle <> 'purged_stub'",
        )?
        .exists(params![record.context_id.as_bytes(), doc.as_bytes()])?)
}

/// Bản gốc đã xóa hẳn ở kho này nên lượt nhập không đem nó về.
fn is_source_gone(db: &Connection, record: &Value) -> Result<bool, AppError> {
    let Ok(Some(doc)) = Option::<Uuid>::deserialize(&record["source_doc_id"]) else {
        return Ok(false);
    };
    Ok(db
        .prepare_cached("SELECT 1 FROM objects WHERE object_id = ?1 AND lifecycle = 'purged_stub'")?
        .exists([doc.as_bytes()])?)
}

/// Hai mốc là một, hoặc cùng Doc và cùng chữ: nhận chữ của gói thì mốc ở kho mang ID mới.
fn is_same_text(
    db: &Connection,
    left: Option<Uuid>,
    right: Option<Uuid>,
) -> Result<bool, AppError> {
    let (Some(left), Some(right)) = (left, right) else {
        return Ok(left == right);
    };
    Ok(left == right
        || db
            .prepare_cached(
                "SELECT 1 FROM doc_revisions a JOIN doc_revisions b
                   ON b.doc_id = a.doc_id AND b.content_key = a.content_key
                 WHERE a.revision_id = ?1 AND b.revision_id = ?2",
            )?
            .exists(params![left.as_bytes(), right.as_bytes()])?)
}

/// Liên kết đang dùng phải đọc được mốc nguồn từ nơi của nó. Lần gắn đã thôi chỉ cần mốc còn trong kho, vì bản
/// gốc và bản dịch đã bỏ đánh dấu dời riêng được.
fn has_source(
    tx: &Transaction<'_>,
    record: &TrSourceRecord,
    doc: Uuid,
    revision: Uuid,
) -> Result<bool, AppError> {
    if record.active == 0 {
        return Ok(tx
            .prepare_cached("SELECT 1 FROM doc_revisions WHERE doc_id = ?1 AND revision_id = ?2")?
            .exists(params![doc.as_bytes(), revision.as_bytes()])?);
    }
    let context = ContextId(record.context_id);
    Ok(find_visible_revision(tx, context, DocId(doc), revision)?.is_some())
}

fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail.into())
}
