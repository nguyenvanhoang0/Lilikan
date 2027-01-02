//! Điều phối phục hồi A17 rồi lập lại chỉ mục C13 cho kho vừa đăng ký.

pub(crate) mod automatic;
pub(crate) mod manual;
pub(crate) use manual::VaultBackupGeneration;

use std::{num::NonZeroU32, path::Path, time::Instant};

use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::{
        n1_vault::{
            backup::{newer_packages, package_directory},
            jobs::{JobBatch, JobPhase, JobRequest, JobStatus},
            package::{
                CodecRegistry, PackageCodec, PackageDiagnostic, RestoreCodec, RestoreCodecRegistry,
            },
            rebuild::{
                self, NewerPackages, RebuildFolderRequest, RestoreRegistry, RestoreVaultRequest,
                RestoredVault,
            },
            storage::Vault,
        },
        n5_search::{SearchIndex, SearchProjectors, start_search_after_restore},
        n6_framework::{
            configuration::{MachineSettings, cfg_machine_settings, cfg_machine_settings_apply},
            diagnostics::{SampleKind, SampleReporter},
        },
    },
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::State;
use uuid::Uuid;

use crate::{
    import_export::choose_path,
    jobs::{JobSubmission, Jobs},
    state::{AppState, utc_now_ms},
    vault::{relink, restore::RegistryRestore},
};

/// Mỗi codec phải có mặt ở cả đường chụp và đường nạp gói.
pub(crate) fn package_codecs()
-> Result<(CodecRegistry<'static>, RestoreCodecRegistry<'static>), AppError> {
    use lilikan_core::modules::m01_idea::IdeaPackageCodec;
    use lilikan_core::modules::m02_wiki::{LegacyWikiCodec, WikiPackageCodec};
    use lilikan_core::modules::m03_rel::RelationPackageCodec;
    use lilikan_core::modules::m04_tl::TimelineCodec;
    use lilikan_core::modules::m05_cal::CalendarPackageCodec;
    use lilikan_core::modules::m06_prop::PropositionPackageCodec;
    use lilikan_core::modules::m07_facts::FactPackageCodec;
    use lilikan_core::modules::m09_pub::PubPackageCodec;
    use lilikan_core::modules::m10_tr::TrPackageCodec;
    let mut capture = CodecRegistry::default();
    let mut restore = RestoreCodecRegistry::default();
    fn register<T: PackageCodec + RestoreCodec>(
        capture: &mut CodecRegistry<'static>,
        restore: &mut RestoreCodecRegistry<'static>,
        codec: &'static T,
    ) -> Result<(), AppError> {
        capture.register(codec)?;
        restore.register(codec)
    }
    register(&mut capture, &mut restore, &IdeaPackageCodec)?;
    register(&mut capture, &mut restore, &WikiPackageCodec)?;
    register(&mut capture, &mut restore, &LegacyWikiCodec)?;
    register(&mut capture, &mut restore, &RelationPackageCodec)?;
    register(&mut capture, &mut restore, &TimelineCodec)?;
    register(&mut capture, &mut restore, &CalendarPackageCodec)?;
    register(&mut capture, &mut restore, &PropositionPackageCodec)?;
    register(&mut capture, &mut restore, &FactPackageCodec)?;
    register(&mut capture, &mut restore, &PubPackageCodec)?;
    register(&mut capture, &mut restore, &TrPackageCodec)?;
    Ok((capture, restore))
}

/// Mọi nguồn tìm của app, gồm bản văn của N5. Mô-đun có nguồn tìm mới thêm một dòng ở đây.
/// Mọi chỗ chốt sổ dùng hàm này: chỉ mục dựng thiếu nguồn thì tìm không ra mà không báo lỗi.
pub(crate) fn search_projectors() -> Result<SearchProjectors, AppError> {
    use lilikan_core::modules::{
        m01_idea::IdeaSearchProjector, m02_wiki::search::WikiSearchProjector,
    };
    let mut projectors = SearchProjectors::default();
    projectors.register(IdeaSearchProjector)?;
    projectors.register(WikiSearchProjector)?;
    Ok(projectors)
}

pub(crate) fn diagnostic_key(diagnostic: PackageDiagnostic) -> &'static str {
    match diagnostic {
        PackageDiagnostic::LegacyRevisionOrder => "legacy_revision_order",
    }
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultBackupRestoreReq {
    op_id: OpId,
    package_directory: Option<String>,
    vault_folder: Option<String>,
    /// Lấy cả gói Truyện, bản thảo rời sao lưu sau bản này ở cùng thư mục (P-G72).
    #[serde(default)]
    #[cfg_attr(test, ts(optional, as = "Option<bool>"))]
    include_later: bool,
}

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) enum VaultBackupRestoreRes {
    Accepted {
        job_id: Uuid,
        diagnostic: Option<String>,
    },
    Cancelled,
}

/// Nhận việc dựng kho mới. C13 chỉ khởi động sau khi A17 đã công bố mục kho.
#[tauri::command(async)]
pub(crate) fn vault_backup_restore(
    state: State<'_, AppState>,
    req: VaultBackupRestoreReq,
) -> Result<VaultBackupRestoreRes, AppError> {
    let Some(source) = choose_path(req.package_directory, || state.pick_folder())? else {
        return Ok(VaultBackupRestoreRes::Cancelled);
    };
    let Some(destination) = choose_path(req.vault_folder, || state.pick_folder())? else {
        return Ok(VaultBackupRestoreRes::Cancelled);
    };
    let source = package_directory(source);
    let job_id = req.op_id.0;
    let data = state.data_directory().clone();
    let identity = json!([
        "vault_backup_restore",
        source,
        destination,
        req.include_later
    ]);
    // Lượt đầu trả ID ngay. Khi gửi lại, có thể đã có chẩn đoán từ lần hoàn tất trước.
    let diagnostic = state.jobs.restore_diagnostic(job_id)?;
    let jobs = state.jobs.clone();
    let reporter = state.sample_reporter();
    let mut current = None;
    if let Ok(session) = state.session() {
        // Kho mới mang theo chủ đề, cỡ chữ đang dùng trên máy này (P-G11, ca 10).
        current = cfg_machine_settings(&session.vault).ok();
        if let Some(vault_id) = session.vault_id
            && RegistryRestore(&data).replaces_open_vault(vault_id, &destination)?
        {
            drop(session);
            state.close_vault();
        }
    }
    state.jobs.start(
        job_id,
        identity,
        None,
        false,
        || Ok(()),
        move |_| {
            let places = Places {
                data: &data,
                source: &source,
                include_later: req.include_later,
                destination: &destination,
            };
            restore(&places, current, &jobs, job_id, &reporter)
        },
    )?;
    Ok(VaultBackupRestoreRes::Accepted { job_id, diagnostic })
}

/// Vùng dữ liệu của app, gói nguồn và thư mục kho của một lượt phục hồi.
struct Places<'a> {
    data: &'a Path,
    source: &'a Path,
    /// Lấy cả phần viết sau bản đã chọn (P-G72).
    include_later: bool,
    destination: &'a Path,
}

/// Một lượt phục hồi. Lỗi để lại một dòng chẩn đoán (P-G41), trừ khi kho đã về đủ mà chỉ chỉ mục tìm
/// chưa dựng được.
fn restore(
    places: &Places<'_>,
    current: Option<MachineSettings>,
    jobs: &Jobs,
    job_id: Uuid,
    reporter: &SampleReporter,
) -> Result<JobStatus, AppError> {
    let started = Instant::now();
    let mut published = false;
    let registry = RegistryRestore(places.data);
    // Việc này đã được đánh dấu đang chạy trước khi tới đây.
    let result = registry.release(|id| jobs.is_running(id)).and_then(|()| {
        let result = run_restore(places, current, jobs, job_id, &mut published);
        if result.is_err() {
            // Lỗi dọn không che lỗi phục hồi: lượt sau dọn lại ở bước trên.
            let _ = registry.release(|id| id != job_id && jobs.is_running(id));
        }
        result
    });
    if let Err(error) = &result
        && !published
    {
        reporter.failed(
            SampleKind::RestoreFailed,
            &error.code,
            started,
            Instant::now(),
        );
    }
    result
}

/// Bật `published` khi kho mới đã đăng ký, trước khi dựng chỉ mục tìm.
fn run_restore(
    places: &Places<'_>,
    current: Option<MachineSettings>,
    jobs: &Jobs,
    job_id: Uuid,
    published: &mut bool,
) -> Result<JobStatus, AppError> {
    let registry = RegistryRestore(places.data);
    let receipt = || {
        registry.registered_job(job_id)?.ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Restored vault has no registry receipt")
        })
    };
    let newer = if places.include_later {
        newer_packages(places.source, &SystemClock::default())?
    } else {
        Vec::new()
    };
    // Nơi sao lưu cũ của máy: kho dựng lại đã giữ nguyên, kho mới thì tác giả chọn có dùng tiếp không.
    let mut backup_destination = None;
    let mut settings_lost = false;
    let (restored, search_job_id) = restore_then_search(
        &RestoreVaultRequest {
            job_id,
            package_directory: places.source,
            vault_folder: places.destination,
            staging_root: &registry.staging_root(),
        },
        &newer,
        &registry,
        |vault_id| {
            *published = true;
            let workspace = registry.workspace(vault_id);
            let vault = Vault::open(&workspace)?;
            let job = receipt()?;
            if let Some(replacement) = job.replacement {
                backup_destination = replacement.backup_destination;
                settings_lost = replacement.settings_lost;
            } else if let Some(settings) = current {
                if !job.is_copy {
                    backup_destination = settings.text(manual::DESTINATION).map(str::to_owned);
                }
                cfg_machine_settings_apply(&vault, &settings.display_only(), utc_now_ms()?)?;
            }
            let index = match SearchIndex::for_vault(&vault) {
                Err(error) if error.code == "conflict.state" => {
                    SearchIndex::bind(&vault, search_projectors()?)?
                }
                result => result?,
            };
            let search_job_id = start_search_after_restore(&index, NonZeroU32::MIN, utc_now_ms()?)?;
            if let Some(id) = search_job_id {
                jobs.track_search(id, workspace)?;
            }
            Ok(search_job_id)
        },
    )?;
    let job = receipt()?;
    let folder = job.vault_folder.ok_or_else(|| {
        AppError::new("internal.bug").with_detail("Restored vault is not registered")
    })?;
    Ok(JobStatus {
        phase: JobPhase::Done,
        item_count: 0,
        receipt: Some(json!({
            "vault_id": restored.vault_id,
            "vault_folder": folder,
            "unsupported_codecs": restored.unsupported_codecs,
            "diagnostic": restored.diagnostic.map(diagnostic_key),
            "search_job_id": search_job_id,
            "backup_destination": backup_destination,
            "settings_lost": settings_lost,
            "replaced": job.replacement.is_some(),
            "old_copy_kept": job.old_copy_kept,
            "later": job.later.receipt(&registry.workspace(restored.vault_id)),
            // Trống: lượt do bản app cũ làm, chưa biết nhật ký có về không.
            "journal": job.journal,
        })),
    })
}

fn restore_then_search(
    request: &RestoreVaultRequest<'_>,
    newer: &[NewerPackages],
    registry: &dyn RestoreRegistry,
    start_search: impl FnOnce(Uuid) -> Result<Option<Uuid>, AppError>,
) -> Result<(RestoredVault, Option<Uuid>), AppError> {
    let restored =
        rebuild::vault_backup_restore_latest(request, newer, &package_codecs()?.1, registry)?;
    let search_job_id = start_search(restored.vault_id)?;
    Ok((restored, search_job_id))
}

#[cfg(test)]
mod tests;

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultFolderRelinkReq {
    op_id: OpId,
    vault_folder: Option<String>,
}

#[derive(Serialize)]
#[serde(transparent)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultFolderRelinkRes(JobSubmission);

/// Chỉ chỗ mới cho kho đang mở. Lõi kiểm ID gói trước khi đổi đích.
#[tauri::command(async)]
pub(crate) fn vault_folder_relink(
    state: State<'_, AppState>,
    req: VaultFolderRelinkReq,
) -> Result<VaultFolderRelinkRes, AppError> {
    let Some(destination) = choose_path(req.vault_folder, || state.pick_folder())? else {
        return Ok(VaultFolderRelinkRes(JobSubmission::Cancelled));
    };
    let session = state.session()?;
    let vault_id = session
        .vault_id
        .ok_or_else(|| AppError::new("vault.not_found"))?;
    let vault = session.vault.clone();
    let automatic = session.automatic.clone();
    let data = state.data_directory().clone();
    let job_id = req.op_id.0;
    let identity = json!(["vault_folder_relink", vault_id, destination]);
    start_folder_job(
        &state.jobs,
        vault,
        job_id,
        "vault_folder_relink",
        identity,
        move |vault| {
            let folder = relink::relink(&data, vault, vault_id, req.op_id, &destination)?;
            automatic.folder_connected();
            Ok(json!({ "vault_id": vault_id, "vault_folder": folder }))
        },
    )
    .map(VaultFolderRelinkRes)
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultRebuildFolderReq {
    op_id: OpId,
    destination: Option<String>,
    policy_version: u32,
    config_version: u32,
}

#[derive(Serialize)]
#[serde(transparent)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultRebuildFolderRes(JobSubmission);

/// Dựng bộ tệp kho vào thư mục rỗng theo chính sách và cấu hình của bên gọi. Thư mục kho đang mất thì nối
/// luôn sang đó; biên nhận chỉ có `vault_folder` khi đã nối.
#[tauri::command(async)]
pub(crate) fn vault_rebuild_folder(
    state: State<'_, AppState>,
    req: VaultRebuildFolderReq,
) -> Result<VaultRebuildFolderRes, AppError> {
    let Some(destination) = choose_path(req.destination, || state.pick_folder())? else {
        return Ok(VaultRebuildFolderRes(JobSubmission::Cancelled));
    };
    let session = state.session()?;
    let vault_id = session
        .vault_id
        .ok_or_else(|| AppError::new("vault.not_found"))?;
    let automatic = session.automatic.clone();
    let data = state.data_directory().clone();
    let job_id = req.op_id.0;
    let identity = json!([
        "vault_rebuild_folder",
        vault_id,
        destination,
        req.policy_version,
        req.config_version
    ]);
    start_folder_job(
        &state.jobs,
        session.vault.clone(),
        job_id,
        "vault_rebuild_folder",
        identity,
        move |vault| {
            let folder = relink::rebuild(
                &data,
                vault,
                vault_id,
                req.op_id,
                &RebuildFolderRequest {
                    destination: &destination,
                    job_id,
                    policy_version: req.policy_version,
                    config_version: req.config_version,
                },
            )?;
            let mut receipt = json!({ "vault_id": vault_id });
            if let Some(folder) = folder {
                automatic.folder_connected();
                receipt["vault_folder"] = folder.into();
            }
            Ok(receipt)
        },
    )
    .map(VaultRebuildFolderRes)
}

fn start_folder_job(
    jobs: &Jobs,
    vault: Vault,
    job_id: Uuid,
    job_kind: &'static str,
    identity: serde_json::Value,
    run: impl FnOnce(&Vault) -> Result<serde_json::Value, AppError> + Send + 'static,
) -> Result<JobSubmission, AppError> {
    jobs.start(
        job_id,
        identity,
        Some(vault.clone()),
        false,
        {
            let vault = vault.clone();
            move || {
                vault
                    .enqueue_job(JobRequest {
                        job_id,
                        job_kind,
                        scope_id: None,
                        format_code: None,
                    })
                    .map(|_| ())
            }
        },
        move |cancel| {
            let previous = vault.job_status(job_id)?;
            if previous.phase == JobPhase::Done {
                return Ok(previous);
            }
            // A17 tự giữ giao dịch. Biên nhận được chốt sau khi ca dùng trả kết quả.
            let result = run(&vault);
            vault.run_job(job_id, cancel, |_, _| {
                Ok(JobBatch::Done {
                    item_count: 0,
                    receipt: Some(result.clone()?),
                })
            })
        },
    )?;
    Ok(JobSubmission::Accepted { job_id })
}
