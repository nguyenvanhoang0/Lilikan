//! Chuyển yêu cầu IPC của N9 và xuất Markdown sang ca dùng của lõi.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use lilikan_core::{
    common::{
        clock::SystemClock,
        error::AppError,
        id::{ChapterId, ContextId, DocId, OpId, StoryId, VolumeId},
    },
    foundation::{
        n1_vault::{
            backup::package_directory,
            export::{ChapterMarkdown, ExportScope, MarkdownExportRequest, PackageExportRequest},
            import::{self, FoundPackages, ImportDecision, ImportRequest, discover_packages},
            package::{ExternalEndpoint, PackageScope},
            storage::Vault,
        },
        n2_library::{
            self, FileImportDestination, FileImportPreview, FileImportPreviewReq, FileImportSplit,
            LibShelfListReq, VaultFileImportDiscardReq, VaultFileImportDiscardRes,
            VaultFileImportReq, lib_shelf_list,
        },
    },
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::State;
use uuid::Uuid;

use crate::{
    jobs::JobSubmission,
    module_hooks::{NARRATIVE, VOLUME},
    state::{AppState, utc_now_ms},
    vault::{fill_wiki_defaults, package_scope::VaultPackageScope, recheck_stories},
};

mod interrupted;
pub(crate) use interrupted::clean_interrupted_exports;

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultChapterMarkdownGetReq {
    context_id: ContextId,
    doc_id: DocId,
    revision_id: Uuid,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultChapterMarkdownGetRes {
    markdown: String,
    revision_id: Uuid,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    story_id: Option<StoryId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    chapter_id: Option<ChapterId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    include_archived: Option<bool>,
}

impl From<ChapterMarkdown> for VaultChapterMarkdownGetRes {
    fn from(value: ChapterMarkdown) -> Self {
        Self {
            markdown: value.markdown,
            revision_id: value.revision_id,
            title: value.title,
            story_id: value.story_id,
            chapter_id: value.chapter_id,
            include_archived: value.include_archived,
        }
    }
}

/// Dựng chuỗi Markdown của một Doc ở revision đã lưu qua cùng bộ chuyển với `vault_export`.
#[tauri::command(async)]
pub(crate) fn vault_chapter_markdown_get(
    state: State<'_, AppState>,
    req: VaultChapterMarkdownGetReq,
) -> Result<VaultChapterMarkdownGetRes, AppError> {
    let session = state.session()?;
    Ok(session
        .vault
        .chapter_markdown(req.context_id, req.doc_id, req.revision_id)?
        .into())
}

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
    #[serde(default)]
    replace_existing: bool,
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
        req.include_archived,
        req.replace_existing
    ]);
    let request = MarkdownExportRequest {
        job_id,
        story_id: req.story_id,
        context_id: req.context_id,
        scope: req.scope.into(),
        include_archived: req.include_archived,
        replace_existing: req.replace_existing,
        directory,
    };
    let folder = request.directory.clone();
    state.jobs.start_prepared(
        job_id,
        identity,
        Some(vault.clone()),
        true,
        Some(folder),
        || session.vault.prepare_markdown_export(request),
        move |export, cancel| export.run(&vault, cancel),
    )?;
    Ok(VaultExportRes(JobSubmission::Accepted { job_id }))
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultPackageExportReq {
    op_id: OpId,
    story_id: StoryId,
    /// Có đường dẫn thì ghi đúng tệp đó, không mở hộp lưu.
    path: Option<String>,
    #[serde(default)]
    replace_existing: bool,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultPackageExportRes {
    /// `path` để gửi lại đúng tệp đó khi tác giả đồng ý thay tệp vừa xuất hiện.
    /// `replace_existing` là đã được đồng ý thay tệp, kể cả ở hộp lưu của Windows: lượt thử lại cùng tệp đó không
    /// hỏi nữa (P-C50).
    Accepted {
        job_id: Uuid,
        path: String,
        replace_existing: bool,
    },
    Cancelled,
}

/// Xuất một Truyện thành tệp gói. Mốc kho chốt trước khi cấp ID; việc và tiến độ chỉ ở bộ nhớ nên
/// kho chỉ đọc vẫn xuất được.
#[tauri::command(async)]
pub(crate) fn vault_package_export(
    state: State<'_, AppState>,
    req: VaultPackageExportReq,
) -> Result<VaultPackageExportRes, AppError> {
    let session = state.session()?;
    let job_id = req.op_id.0;
    let (destination, replace_existing) = match choose_path(req.path, || None)? {
        Some(path) => (path, req.replace_existing),
        None => {
            let now = chrono::Local::now();
            let local_ms = now.timestamp_millis()
                + i64::from(chrono::Offset::fix(now.offset()).local_minus_utc()) * 1000;
            let suggested = session.vault.package_file_name(req.story_id, local_ms)?;
            match state.pick_save(&session, req.op_id, &suggested)? {
                Some(target) => (target.path, target.existed),
                None => return Ok(VaultPackageExportRes::Cancelled),
            }
        }
    };
    let path = unicode_path(&destination)?;
    let identity = json!([
        "vault_package_export",
        session.vault_id,
        path,
        req.story_id,
        replace_existing
    ]);
    if !state.jobs.is_known(job_id, &identity)? {
        let folder = destination.parent().map(PathBuf::from);
        let request = PackageExportRequest {
            job_id,
            story_id: req.story_id,
            destination,
            replace_existing,
            policy_version: 1,
            config_version: 1,
        };
        let (codecs, _) = crate::backup::package_codecs()?;
        // Chụp mốc ngoài khóa bảng việc: Truyện dài thì các lệnh hỏi tiến độ khác không phải chờ.
        let export = session.vault.prepare_package_export(&request, &codecs)?;
        let data = state.data_directory().clone();
        state.jobs.start_prepared(
            job_id,
            identity,
            None,
            true,
            folder,
            || Ok(export),
            move |export, cancel| {
                let _note = interrupted::note_temporary(&data, job_id, &export.temporary_path());
                export.run(cancel)
            },
        )?;
    }
    Ok(VaultPackageExportRes::Accepted {
        job_id,
        path,
        replace_existing,
    })
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportPreviewReq {
    op_id: OpId,
    /// Có đường dẫn thì kiểm đúng gói đó, không mở hộp chọn.
    package_path: Option<String>,
    /// Hộp chọn cần mở: một hộp của Windows không chọn được cả tệp lẫn thư mục.
    #[serde(default)]
    source: VaultImportSource,
}

/// Dạng gói mà tác giả sắp chọn.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
enum VaultImportSource {
    /// Tệp `.lilikan` hoặc `.zip`.
    #[default]
    Zip,
    /// Thư mục gói do app xuất.
    Folder,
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

/// Bản xem trước của gói đã chọn.
#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportReady {
    /// Đường dẫn đã kiểm; `vault_import` nhận lại đúng đường dẫn này để không hỏi lần hai.
    package_path: String,
    story_title: Option<String>,
    package_utc_ms: i64,
    /// Thư mục vừa chọn còn bản mới hơn của Truyện này nhưng không đọc được (P-C50).
    newer_unreadable: bool,
    new_count: usize,
    same_count: usize,
    kind_counts: Vec<import::ImportKindCount>,
    items: Vec<import::ImportItem>,
    /// Mục giống hệt, chỉ phải chọn khi mục ở `pulled_by` của nó được Sao chép.
    pulled_items: Vec<import::ImportItem>,
    /// Trường khác kiểu giữa máy và gói; còn một trường thì cả lượt nhập bị từ chối.
    conflicts: Vec<import::ImportConflict>,
    story_copy_blocked: Option<import::ImportCopyBlock>,
    /// Gói cả Thư viện của kho khác, không nhập vào kho đang mở được.
    other_library: bool,
    job_id: Uuid,
    scope: VaultPackageScope,
    snapshot_commit_seq: i64,
    missing_endpoints: Vec<VaultImportEndpoint>,
    matches: Vec<VaultImportMatch>,
    unsupported_codecs: Vec<String>,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultImportPreviewRes {
    Ready(Box<VaultImportReady>),
    /// Thư mục vừa chọn không phải gói: các gói nhận ra bên trong để tác giả chọn một, gói công bố sau
    /// đứng trước. Trống cả hai là chưa thấy gói nào.
    Found {
        packages: Vec<VaultImportPackage>,
        /// Có bản sao lưu cả Thư viện của kho khác, chỉ phục hồi được ở kho mới.
        other_library: bool,
    },
    Cancelled,
}

#[derive(Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultImportPackage {
    /// Gửi lại ở `package_path` để xem trước gói này.
    path: String,
    scope: VaultPackageScope,
    story_title: Option<String>,
    published_utc_ms: i64,
    /// Còn bản mới hơn của cùng phạm vi nhưng không đọc được (P-C50).
    newer_unreadable: bool,
}

fn found_packages(found: FoundPackages) -> Result<VaultImportPreviewRes, AppError> {
    let packages = found
        .packages
        .into_iter()
        .map(|package| {
            Ok(VaultImportPackage {
                path: unicode_path(&package.path)?,
                scope: package.scope.into(),
                story_title: package.title,
                published_utc_ms: package.published_utc_ms,
                newer_unreadable: package.newer_unreadable,
            })
        })
        .collect::<Result<_, AppError>>()?;
    Ok(VaultImportPreviewRes::Found {
        packages,
        other_library: found.other_library,
    })
}

// Bản rút gọn của đường dẫn không phải Unicode sẽ trỏ sang chỗ khác khi gửi lại.
fn unicode_path(path: &Path) -> Result<String, AppError> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| AppError::new("input.invalid").with_detail("Path is not Unicode"))
}

/// Kiểm nguồn và đối chiếu mà không dựng vùng tạm hoặc thay đổi kho.
#[tauri::command(async)]
pub(crate) fn vault_import_preview(
    state: State<'_, AppState>,
    req: VaultImportPreviewReq,
) -> Result<VaultImportPreviewRes, AppError> {
    let Some(mut source) = choose_path(req.package_path, || match req.source {
        VaultImportSource::Zip => state.pick_zip(),
        VaultImportSource::Folder => state.pick_folder(),
    })?
    else {
        return Ok(VaultImportPreviewRes::Cancelled);
    };
    let session = state.session()?;
    let mut newer_unreadable = false;
    if matches!(req.source, VaultImportSource::Folder) {
        source = package_directory(source);
        if let Some(found) = discover_packages(&source, session.vault_id, &SystemClock::default())?
        {
            match found.packages.as_slice() {
                // Đúng một Truyện thì xem trước luôn, không hỏi.
                [package] if matches!(package.scope, PackageScope::Story(_)) => {
                    source.clone_from(&package.path);
                    newer_unreadable = package.newer_unreadable;
                }
                _ => return found_packages(found),
            }
        }
    }
    let package_path = unicode_path(&source)?;
    let (codecs, restore) = crate::backup::package_codecs()?;
    let preview = import::vault_import_preview(&session.vault, &source, &codecs, &restore)?;
    Ok(VaultImportPreviewRes::Ready(Box::new(VaultImportReady {
        package_path,
        story_title: preview.story_title,
        package_utc_ms: preview.package_utc_ms,
        newer_unreadable,
        new_count: preview.new_count,
        same_count: preview.same_count,
        kind_counts: preview.kind_counts,
        items: preview.items,
        pulled_items: preview.pulled_items,
        conflicts: preview.conflicts,
        story_copy_blocked: preview.story_copy_blocked,
        other_library: preview.other_library,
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
    })))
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
            let (_, codecs) = crate::backup::package_codecs()?;
            let staged =
                import::stage_import_package_with_cancel(&vault, &source, job_id, &codecs, cancel)?;
            // Neo của gói và của máy đi theo Chương nhận từ gói đúng như khi lưu.
            let hooks = crate::state::anchor_hooks();
            let hooks: Vec<_> = hooks.iter().map(AsRef::as_ref).collect();
            let result = import::vault_import_with_anchors(
                &vault, staged, &codecs, &request, &hooks, cancel,
            )?;
            // Bù trước khi việc báo xong, để Truyện nhập từ bản cũ đủ mặc định ngay.
            fill_wiki_defaults(&vault);
            if let Ok(shelf) = shelf_stories(&vault) {
                recheck_stories(
                    &vault,
                    &imported_stories(shelf, result.scope, result.target_scope_id),
                );
            }
            let mut status = result.status;
            if let Some(diagnostic) = result.diagnostic {
                let receipt = status.receipt.get_or_insert_with(|| json!({}));
                let fields = receipt.as_object_mut().ok_or_else(|| {
                    AppError::new("internal.bug").with_detail("Invalid import receipt")
                })?;
                fields.insert(
                    "diagnostic".into(),
                    json!(crate::backup::diagnostic_key(diagnostic)),
                );
            }
            Ok(status)
        },
    )?;
    Ok(VaultImportRes(JobSubmission::Accepted { job_id }))
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultFileImportPreviewReq {
    #[serde(rename = "op_id")]
    _op_id: OpId,
    /// Có đường dẫn thì đọc đúng các tệp đó, không mở hộp chọn.
    paths: Option<Vec<String>>,
    /// Trống thì dùng cách tách gợi ý.
    split: Option<FileImportSplit>,
    /// Trống thì dùng lựa chọn gợi ý.
    drop_blank_paragraphs: Option<bool>,
    #[serde(default)]
    skip_volumes: bool,
    /// Trống khi tác giả chưa chọn nơi nhận.
    destination: Option<FileImportDestination>,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultFileImportPreviewRes {
    Ready(Box<FileImportPreview>),
    Cancelled,
}

/// Đọc và tách các tệp bản thảo, không ghi gì vào kho.
#[tauri::command(async)]
pub(crate) fn vault_file_import_preview(
    state: State<'_, AppState>,
    req: VaultFileImportPreviewReq,
) -> Result<VaultFileImportPreviewRes, AppError> {
    let paths = match req.paths {
        Some(paths) => paths,
        None => {
            let Some(files) = state.pick_manuscripts() else {
                return Ok(VaultFileImportPreviewRes::Cancelled);
            };
            files
                .iter()
                .map(|file| unicode_path(file))
                .collect::<Result<_, _>>()?
        }
    };
    let request = FileImportPreviewReq {
        paths,
        split: req.split,
        drop_blank_paragraphs: req.drop_blank_paragraphs,
        skip_volumes: req.skip_volumes,
        destination: req.destination,
    };
    let preview = n2_library::vault_file_import_preview(&state.session()?.vault, &request)?;
    Ok(VaultFileImportPreviewRes::Ready(Box::new(preview)))
}

#[derive(Serialize)]
#[serde(transparent)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultFileImportRes(JobSubmission);

/// Nhập các tệp đã xem trước ở luồng nền, dùng cùng ID việc khi gửi lại.
#[tauri::command(async)]
pub(crate) fn vault_file_import(
    state: State<'_, AppState>,
    req: VaultFileImportReq,
) -> Result<VaultFileImportRes, AppError> {
    let job_id = req.op_id.0;
    let session = state.session()?;
    let vault = session.vault.clone();
    let identity = json!(["vault_file_import", session.vault_id, req]);
    state.jobs.start(
        job_id,
        identity,
        Some(vault.clone()),
        true,
        || Ok(()),
        move |cancel| {
            let status = n2_library::vault_file_import(&vault, &req, cancel, utc_now_ms()?)?;
            // Bù trước khi việc báo xong, để Truyện mới đủ mặc định ngay.
            fill_wiki_defaults(&vault);
            let story = status.receipt.as_ref().and_then(|receipt| {
                serde_json::from_value::<StoryId>(receipt["story_id"].clone()).ok()
            });
            recheck_stories(&vault, story.as_slice());
            Ok(status)
        },
    )?;
    Ok(VaultFileImportRes(JobSubmission::Accepted { job_id }))
}

/// Đưa mọi mục của một lượt nhập tệp vào Lưu trữ trong một lượt.
#[tauri::command(async)]
pub(crate) fn vault_file_import_discard(
    state: State<'_, AppState>,
    req: VaultFileImportDiscardReq,
) -> Result<VaultFileImportDiscardRes, AppError> {
    n2_library::vault_file_import_discard(
        &state.session()?.editor,
        req,
        utc_now_ms()?,
        VOLUME,
        NARRATIVE,
    )
}

/// Truyện đang trên Kệ.
fn shelf_stories(vault: &Vault) -> Result<Vec<StoryId>, AppError> {
    let everything = LibShelfListReq {
        offset: None,
        limit: Some(i64::from(u32::MAX)),
        title_filter: None,
        sort: None,
    };
    let shelf = lib_shelf_list(vault, everything)?;
    Ok(shelf
        .stories
        .iter()
        .map(|card| card.story.story_id)
        .collect())
}

/// Truyện mà lượt nhập vừa ghi: đúng Truyện đích lõi trả, kể cả bản sao. Gói cả Thư viện chỉ nhập
/// được vào đúng kho của nó nên lấy mọi Truyện.
pub(crate) fn imported_stories(
    shelf: Vec<StoryId>,
    scope: PackageScope,
    target: Option<Uuid>,
) -> Vec<StoryId> {
    if scope == PackageScope::Library {
        return shelf;
    }
    // Đích của bản thảo rời là Thư viện, không phải Truyện trên Kệ.
    shelf
        .into_iter()
        .filter(|story| Some(story.0) == target)
        .collect()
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
