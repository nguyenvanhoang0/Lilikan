//! Codec trao đổi của M1. N1 sở hữu giao dịch, tài liệu nền và công bố gói.

mod copies;
mod records;
mod settle;
mod storage;

use std::collections::BTreeSet;

use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        import::{ImportComparison, ImportLoadContext},
        package::{
            ExternalEndpoint, ExternalObject, IncomingSupport, ModuleRecords, PackageCodec,
            PackageSelection, RestoreCodec,
        },
    },
};

use records::{IDEA_KIND, IdeaRecord, UsageRule, unreadable};

const CODEC_NAME: &str = "m01_idea";
// Một dòng cho cả bước nạp nơi dùng của lượt nhập (P-A87).
const USES_RECEIPT: &str = "idea_uses";
const OUTSIDE_SCOPE: &str = "Endpoint is outside the selected scope";
const REFERENCE_TARGETS: &[(&str, &str)] = &[("owner_scope_id", "scope"), ("body_doc_id", "doc")];

/// Chụp và nạp bản ghi Ý tưởng v1 trong giao dịch của N1, kể cả khi tính năng tắt.
pub struct IdeaPackageCodec;

impl PackageCodec for IdeaPackageCodec {
    fn name(&self) -> &str {
        CODEC_NAME
    }

    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        let mut captured = ModuleRecords::default();
        let used_library_ideas = storage::library_ideas_used_in_scope(workspace, selection)?;
        let mut selected = workspace.prepare(
            "SELECT o.object_id, EXISTS (
                 SELECT 1 FROM scopes s
                 WHERE s.scope_id = o.owner_scope_id AND s.scope_kind = 'library'
             )
             FROM objects o WHERE o.kind = ?1 AND o.presence = 'present'
             AND o.lifecycle <> 'purged_stub' ORDER BY o.object_id",
        )?;
        for row in selected.query_map([IDEA_KIND], |row| {
            Ok((row.get(0).map(Uuid::from_bytes)?, row.get::<_, bool>(1)?))
        })? {
            let (id, library_idea) = row?;
            if !selection.contains_object(id) && !used_library_ideas.contains(&id) {
                continue;
            }
            let mut idea = storage::read(workspace, id)?
                .ok_or_else(|| unreadable(format!("Missing Idea row for {id}")))?;
            if let Some(doc_id) = idea.body_doc_id {
                storage::require_doc(workspace, doc_id)?;
                captured.document_ids.insert(doc_id);
            }
            for mut usage in std::mem::take(&mut idea.usages) {
                let (scope, library_context) = storage::context_scope(workspace, usage.context_id)?;
                let selected_context = selection.contains_scope(scope);
                // Gói Truyện chỉ mang lượt dùng của ý Thư viện trong các ngữ cảnh được chọn.
                if library_idea && !selected_context {
                    continue;
                }
                usage.external_context = !selected_context && !library_context;
                let selected_target = storage::includes_target(
                    workspace,
                    selection,
                    usage.target_id,
                    &usage.target_kind,
                )?;
                usage.capture_target(workspace, selected_target)?;
                if usage.external_context {
                    captured
                        .external_endpoints
                        .push(outside(usage.context_id, "context"));
                }
                if usage.external_target.is_some() {
                    captured
                        .external_endpoints
                        .push(outside(usage.target_id, &usage.target_kind));
                }
                idea.usages.push(usage);
            }
            idea.check_fields()?;
            captured.records.push(
                serde_json::to_value(&idea)
                    .map_err(|e| unreadable(format!("Cannot encode Idea record: {e}")))?,
            );
        }
        Ok(captured)
    }

    fn reference_targets(&self, _: &Value) -> &'static [(&'static str, &'static str)] {
        REFERENCE_TARGETS
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        IdeaRecord::parse(record).map(drop)
    }
}

impl RestoreCodec for IdeaPackageCodec {
    fn supports_incoming(
        &self,
        _: &Connection,
        record: &Value,
        _: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::for_kind(record["kind"] == IDEA_KIND))
    }

    fn preview_metadata(
        &self,
        db: &Connection,
        row: &Value,
    ) -> Result<crate::foundation::n1_vault::import::ImportMetadata, AppError> {
        use rusqlite::OptionalExtension;
        if row["kind"] != "idea" {
            return Ok(Default::default());
        }
        let Some(id) = row["id"]
            .as_str()
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        else {
            return Ok(Default::default());
        };
        let local = db
            .prepare_cached("SELECT updated_utc_ms FROM ideas WHERE idea_id=?1")?
            .query_row([id.as_bytes()], |r| r.get(0))
            .optional()?;
        Ok(crate::foundation::n1_vault::import::ImportMetadata {
            title: row["title"].as_str().map(str::to_owned),
            incoming_utc_ms: row["updated_utc_ms"].as_i64(),
            local_utc_ms: local,
            field_codes: None,
        })
    }

    fn name(&self) -> &str {
        CODEC_NAME
    }

    fn reference_targets(&self, record: &Value) -> &'static [(&'static str, &'static str)] {
        PackageCodec::reference_targets(self, record)
    }

    fn owned_documents(&self, _: &Value) -> &'static [&'static str] {
        &["body_doc_id"]
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }

    fn external_objects(&self, record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        Ok(IdeaRecord::parse(record)?
            .usages
            .into_iter()
            .filter_map(|usage| {
                let target = usage.external_target?;
                Some(ExternalObject {
                    id: usage.target_id,
                    kind: usage.target_kind,
                    owner_scope_id: target.owner_scope_id,
                    purged: target.purged,
                })
            })
            .collect())
    }

    fn required_targets(&self, record: &Value) -> Result<Vec<(String, Uuid)>, AppError> {
        Ok(IdeaRecord::parse(record)?
            .usages
            .into_iter()
            .filter(|usage| {
                // Hai loại này thuộc nền và không có bản ghi cùng loại trong gói.
                usage.external_target.is_none()
                    && !matches!(usage.target_kind.as_str(), "context" | "library")
            })
            .map(|usage| (usage.target_kind, usage.target_id))
            .collect())
    }

    fn links_receipt_key(&self) -> Option<&'static str> {
        Some(USES_RECEIPT)
    }

    /// Nơi dùng trỏ được sang cảnh của M4, mà M4 nạp sau M1.
    fn load_links(
        &self,
        workspace: &Transaction<'_>,
        records: &[Value],
        context: Option<&ImportLoadContext>,
    ) -> Result<usize, AppError> {
        load_usages(workspace, records, context)
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        load(workspace, records, None, &BTreeSet::new())
    }

    fn load_import(
        &self,
        workspace: &Transaction<'_>,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load(workspace, records, Some(context), &BTreeSet::new())
    }

    fn load_import_with_replacements(
        &self,
        workspace: &Transaction<'_>,
        records: &[Value],
        replacements: &BTreeSet<Uuid>,
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        load(workspace, records, Some(context), replacements)
    }

    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        let mut idea = IdeaRecord::parse(record)?;
        // Đích của lượt dùng có thể chưa vào kho ở bước so. Khi đó không có lượt nào ở máy
        // khớp, nên mục là khác chứ không phải gói hỏng.
        settle::contexts(db, &mut idea)?;
        idea.keep_known_contexts(db)?;
        settle::tags(db, &mut idea)?;
        settle::usages(db, &mut idea)?;
        // Quyển chưa có ở máy vẫn tính là khác: lượt này có thể sẽ thêm Quyển đó.
        Ok(if settle::is_stored(db, idea)? {
            ImportComparison::Same
        } else {
            ImportComparison::Different
        })
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        for value in records {
            let mut idea = IdeaRecord::parse(value)?;
            idea.resolve_usages(workspace, UsageRule::Restore)?;
            if storage::read(workspace, idea.id)? != Some(idea) {
                return Err(differs());
            }
        }
        Ok(())
    }

    fn verify_import(
        &self,
        workspace: &Connection,
        records: &[Value],
        context: &ImportLoadContext,
    ) -> Result<(), AppError> {
        // Nơi dùng chưa nạp ở lô này, `load_links` tự hậu kiểm.
        for value in records {
            let mut idea = expected(workspace, value, Some(context))?;
            idea.usages.clear();
            if !settle::is_stored(workspace, idea)? {
                return Err(differs());
            }
        }
        storage::require_own_docs(workspace, records, context)
    }
}

fn load(
    workspace: &Transaction<'_>,
    records: &[Value],
    context: Option<&ImportLoadContext>,
    replacements: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    for value in records {
        let idea = expected(workspace, value, context)?;
        let mode = match context {
            None => storage::Mode::Restore,
            Some(_) if replacements.contains(&idea.id) => storage::Mode::Replace,
            Some(_) => storage::Mode::Add,
        };
        storage::load(workspace, &idea, mode)?;
    }
    Ok(())
}

// Trả số nơi dùng đã thêm hoặc đổi. Lấy bản gói đổi được cả nơi dùng đang có, kể cả chỉ gỡ.
fn load_usages(
    workspace: &Transaction<'_>,
    records: &[Value],
    context: Option<&ImportLoadContext>,
) -> Result<usize, AppError> {
    let rule = if context.is_some() {
        UsageRule::Import
    } else {
        UsageRule::Restore
    };
    let mut written = 0;
    for value in records {
        let mut idea = mapped(workspace, value, context)?;
        // Chạy tiếp sau khi ngắt: tác giả có thể đã xóa vĩnh viễn ý nhận ở lượt trước.
        let Some(before) = storage::read(workspace, idea.id)? else {
            continue;
        };
        let moved = if context.is_some() {
            settle::contexts(workspace, &mut idea)?
        } else {
            BTreeSet::new()
        };
        idea.resolve_usages(workspace, rule)?;
        if context.is_some() {
            settle::usages(workspace, &mut idea)?;
        }
        let replaces = context.is_some_and(|context| context.takes_incoming(idea.id));
        let mut expected = Vec::new();
        for usage in &idea.usages {
            match before.usage(usage.use_id) {
                Some(old) if old == usage => continue,
                Some(_) if replaces => {}
                // Ý mới nhận hoặc giống hệt: trạng thái dùng có thể vừa đổi ở máy, chỉ nơi
                // trỏ tới là phải khớp.
                Some(old) if old.points_like(usage) => continue,
                Some(_) => return Err(differs()),
                None => {}
            }
            storage::load_usage(workspace, idea.id, usage)?;
            if moved.contains(&usage.use_id) && usage.detached_utc_ms.is_none() {
                storage::share_with_story(workspace, &idea, usage)?;
            }
            expected.push(usage);
        }
        if !expected.is_empty() {
            let stored = storage::read(workspace, idea.id)?.ok_or_else(differs)?;
            if expected
                .iter()
                .any(|usage| stored.usage(usage.use_id) != Some(*usage))
            {
                return Err(differs());
            }
        }
        written += expected.len();
    }
    Ok(written)
}

fn differs() -> AppError {
    unreadable("Stored Idea differs from the exchange record")
}

fn mapped(
    workspace: &Connection,
    value: &Value,
    context: Option<&ImportLoadContext>,
) -> Result<IdeaRecord, AppError> {
    let mut idea = IdeaRecord::parse(value)?;
    if let Some(context) = context {
        copies::remap(workspace, &mut idea, context)?;
    }
    Ok(idea)
}

// Nạp và hậu kiểm dùng chung một phép đổi, nên hậu kiểm so được cả cột ID.
// Nơi dùng còn nguyên như gói: `load_usages` mới hòa giải phần đó.
fn expected(
    workspace: &Connection,
    value: &Value,
    context: Option<&ImportLoadContext>,
) -> Result<IdeaRecord, AppError> {
    let mut idea = mapped(workspace, value, context)?;
    if context.is_some() {
        settle::tags(workspace, &mut idea)?;
        settle::placements(workspace, &mut idea)?;
    }
    Ok(idea)
}

fn outside(id: Uuid, kind: &str) -> ExternalEndpoint {
    ExternalEndpoint {
        id,
        kind: kind.to_owned(),
        reason: OUTSIDE_SCOPE.to_owned(),
    }
}
