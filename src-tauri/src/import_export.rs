//! Chuyển yêu cầu IPC của N9 và xuất Markdown sang ca dùng của lõi.

use std::{collections::BTreeMap, path::PathBuf};

use lilikan_core::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId, OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::{
        export::{ExportScope, MarkdownExportRequest},
        import::{self, ImportDecision, ImportRequest},
        package::{CodecRegistry, ExternalEndpoint, PackageScope, RestoreCodecRegistry},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::State;
use uuid::Uuid;

use crate::{jobs::JobSubmission, state::AppState};

#[derive(Clone, Copy, Deserialize, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum VaultExportScope {
    Chapter(ChapterId),
    Volume(VolumeId),
    Story,
}

impl From<VaultExportScope> for ExportScope {
    fn from(scope: VaultExportScope) -> Self {
        match scope {
            VaultExportScope::Chapter(id) => Self::Chapter(id),
            VaultExportScope::Volume(id) => Self::Volume(id),
            VaultExportScope::Story => Self::Story,
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultExportReq {
    op_id: OpId,
    story_id: StoryId,
    context_id: Option<ContextId>,
    scope: VaultExportScope,
    include_archived: bool,
    directory: Option<String>,
}

#[derive(Serialize)]
#[serde(transparent)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultExportRes(JobSubmission);

/// Chốt mốc xuất ở lõi trước khi cấp ID. Sau đó ghi Markdown ở luồng nền.
#[tauri::command(async)]
pub(crate) fn vault_export(
    state: State<'_, AppState>,
    req: VaultExportReq,
) -> Result<VaultExportRes, AppError> {
    let Some(directory) = choose_path(req.directory, || state.pick_folder())? else {
        return Ok(VaultExportRes(JobSubmission::Cancelled));
    };
    let job_id = req.op_id.0;
    let session = state.session()?;
    let vault = session.vault.clone();
    let identity = json!([
        "vault_export",
        session.vault_id,
        directory,
        req.story_id,
        req.context_id,
        req.scope,
        req.include_archived
    ]);
    let request = MarkdownExportRequest {
        job_id,
        story_id: req.story_id,
        context_id: req.context_id,
        scope: req.scope.into(),
        include_archived: req.include_archived,
        directory,
    };
    state.jobs.start(
        job_id,
        identity,
        Some(vault.clone()),
        true,
        || session.vault.enqueue_markdown_export(request).map(|_| ()),
        move |cancel| vault.run_markdown_export(job_id, cancel),
    )?;
    Ok(VaultExportRes(JobSubmission::Accepted { job_id }))
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportPreviewReq {
    op_id: OpId,
    package_path: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultImportScope {
    Story(Uuid),
    LibraryItem(Uuid),
    Library,
}

impl From<PackageScope> for VaultImportScope {
    fn from(scope: PackageScope) -> Self {
        match scope {
            PackageScope::Story(id) => Self::Story(id),
            PackageScope::LibraryItem(id) => Self::LibraryItem(id),
            PackageScope::Library => Self::Library,
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportEndpoint {
    id: Uuid,
    kind: String,
    reason: String,
}

impl From<ExternalEndpoint> for VaultImportEndpoint {
    fn from(endpoint: ExternalEndpoint) -> Self {
        Self {
            id: endpoint.id,
            kind: endpoint.kind,
            reason: endpoint.reason,
        }
    }
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportMatch {
    id: Uuid,
    kind: String,
    can_reuse: bool,
    conflict: Option<AppError>,
    using_stories: Vec<Uuid>,
}

impl From<import::ImportMatch> for VaultImportMatch {
    fn from(entry: import::ImportMatch) -> Self {
        Self {
            id: entry.id,
            kind: entry.kind,
            can_reuse: entry.can_reuse,
            conflict: entry.conflict,
            using_stories: entry.using_stories,
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultImportPreviewRes {
    Ready {
        job_id: Uuid,
        scope: VaultImportScope,
        snapshot_commit_seq: i64,
        missing_endpoints: Vec<VaultImportEndpoint>,
        matches: Vec<VaultImportMatch>,
        unsupported_codecs: Vec<String>,
    },
    Cancelled,
}

/// Kiểm nguồn và đối chiếu mà không dựng vùng tạm hoặc thay đổi kho.
#[tauri::command(async)]
pub(crate) fn vault_import_preview(
    state: State<'_, AppState>,
    req: VaultImportPreviewReq,
) -> Result<VaultImportPreviewRes, AppError> {
    let Some(source) = choose_path(req.package_path, || state.pick_zip())? else {
        return Ok(VaultImportPreviewRes::Cancelled);
    };
    let preview =
        import::vault_import_preview(&state.session()?.vault, &source, &CodecRegistry::default())?;
    Ok(VaultImportPreviewRes::Ready {
        job_id: req.op_id.0,
        scope: preview.scope.into(),
        snapshot_commit_seq: preview.snapshot_commit_seq,
        missing_endpoints: preview
            .missing_endpoints
            .into_iter()
            .map(Into::into)
            .collect(),
        matches: preview.matches.into_iter().map(Into::into).collect(),
        unsupported_codecs: preview.unsupported_codecs,
    })
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum VaultImportDecision {
    KeepLocal,
    TakeIncoming,
    Copy,
}

impl From<VaultImportDecision> for ImportDecision {
    fn from(decision: VaultImportDecision) -> Self {
        match decision {
            VaultImportDecision::KeepLocal => Self::KeepLocal,
            VaultImportDecision::TakeIncoming => Self::TakeIncoming,
            VaultImportDecision::Copy => Self::Copy,
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportReq {
    op_id: OpId,
    package_path: Option<String>,
    decisions: BTreeMap<Uuid, VaultImportDecision>,
    allow_partial: bool,
}

#[derive(Serialize)]
#[serde(transparent)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportRes(JobSubmission);

/// Dựng vùng tạm và nhập qua lõi, dùng cùng ID việc khi gửi lại.
#[tauri::command(async)]
pub(crate) fn vault_import(
    state: State<'_, AppState>,
    req: VaultImportReq,
) -> Result<VaultImportRes, AppError> {
    let Some(source) = choose_path(req.package_path, || state.pick_zip())? else {
        return Ok(VaultImportRes(JobSubmission::Cancelled));
    };
    let job_id = req.op_id.0;
    let session = state.session()?;
    let vault = session.vault.clone();
    let identity = json!([
        "vault_import",
        session.vault_id,
        source,
        req.decisions,
        req.allow_partial
    ]);
    let request = ImportRequest {
        decisions: req
            .decisions
            .into_iter()
            .map(|(id, decision)| (id, decision.into()))
            .collect(),
        allow_partial: req.allow_partial,
    };
    state.jobs.start(
        job_id,
        identity,
        Some(vault.clone()),
        true,
        || Ok(()),
        move |cancel| {
            let codecs = RestoreCodecRegistry::default();
            let staged = import::stage_import_package(&vault, &source, job_id, &codecs)?;
            Ok(import::vault_import_with_cancel(&vault, staged, &codecs, &request, cancel)?.status)
        },
    )?;
    Ok(VaultImportRes(JobSubmission::Accepted { job_id }))
}

/// Thiếu đường dẫn thì dùng hộp chọn. Hủy hộp chọn kết thúc trước khi nhận việc.
pub(crate) fn choose_path(
    requested: Option<String>,
    pick: impl FnOnce() -> Option<PathBuf>,
) -> Result<Option<PathBuf>, AppError> {
    match requested {
        None => Ok(pick()),
        Some(path) if !path.is_empty() => Ok(Some(PathBuf::from(path))),
        Some(_) => Err(AppError::new("input.invalid").with_detail("Empty package path")),
    }
}
