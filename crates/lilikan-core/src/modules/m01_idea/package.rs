//! Codec trao đổi của M1. N1 sở hữu giao dịch, tài liệu nền và công bố gói.

mod records;
mod storage;

use rusqlite::{Connection, Transaction};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    common::error::AppError,
    foundation::n1_vault::package::{
        ExternalEndpoint, ModuleRecords, PackageCodec, PackageSelection, RestoreCodec,
    },
};

use records::{IDEA_KIND, IdeaRecord, unreadable};

const CODEC_NAME: &str = "m01_idea";
const OUTSIDE_SCOPE: &str = "Endpoint is outside the selected scope";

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
        let mut selected = workspace.prepare(
            "SELECT object_id FROM objects WHERE kind = ?1 AND presence = 'present'
             AND lifecycle <> 'purged_stub' ORDER BY object_id",
        )?;
        for row in selected.query_map([IDEA_KIND], |row| row.get(0).map(Uuid::from_bytes))? {
            let id = row?;
            if !selection.contains_object(id) {
                continue;
            }
            let mut idea = storage::read(workspace, id)?
                .ok_or_else(|| unreadable(format!("Missing Idea row for {id}")))?;
            if let Some(doc_id) = idea.body_doc_id {
                storage::require_doc(workspace, doc_id)?;
                captured.document_ids.insert(doc_id);
            }
            for usage in &mut idea.usages {
                usage.check_source(workspace)?;
                usage.external_context =
                    !storage::includes_context(workspace, selection, usage.context_id)?;
                usage.external_target = !storage::includes_target(
                    workspace,
                    selection,
                    usage.target_id,
                    &usage.target_kind,
                )?;
                if usage.external_context {
                    captured
                        .external_endpoints
                        .push(outside(usage.context_id, "context"));
                }
                if usage.external_target {
                    captured
                        .external_endpoints
                        .push(outside(usage.target_id, &usage.target_kind));
                }
            }
            idea.check_fields()?;
            captured.records.push(
                serde_json::to_value(&idea)
                    .map_err(|e| unreadable(format!("Cannot encode Idea record: {e}")))?,
            );
        }
        Ok(captured)
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        IdeaRecord::parse(record).map(drop)
    }
}

impl RestoreCodec for IdeaPackageCodec {
    fn name(&self) -> &str {
        CODEC_NAME
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        PackageCodec::validate(self, record)
    }

    fn load(&self, workspace: &Transaction<'_>, records: &[Value]) -> Result<(), AppError> {
        for value in records {
            let mut idea = IdeaRecord::parse(value)?;
            idea.resolve_usages(workspace)?;
            storage::load(workspace, &idea)?;
        }
        Ok(())
    }

    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError> {
        for value in records {
            let mut expected = IdeaRecord::parse(value)?;
            expected.resolve_usages(workspace)?;
            if storage::read(workspace, expected.id)? != Some(expected) {
                return Err(unreadable("Stored Idea differs from the exchange record"));
            }
        }
        Ok(())
    }
}

fn outside(id: Uuid, kind: &str) -> ExternalEndpoint {
    ExternalEndpoint {
        id,
        kind: kind.to_owned(),
        reason: OUTSIDE_SCOPE.to_owned(),
    }
}
