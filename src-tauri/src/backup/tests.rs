//! Ca P-B24 quan sát C13 trong khi bộ chiếu đang xử lý kho vừa đăng ký.

use std::{
    fs,
    sync::{Mutex, mpsc},
    time::{Duration, Instant},
};

use lilikan_core::{
    common::id::OpId,
    foundation::{
        n1_vault::{
            core_events::CoreEvent,
            opening::{VaultOpenReq, vault_open},
            package::{CaptureRequest, HistoryPolicy, PackageScope, capture_package},
            rebuild::{RestoreIdentity, RestoreRegistration, VerifiedWorkspace},
        },
        n5_search::{SearchProjection, SearchProjector, SearchTarget, search_status},
    },
};
use rusqlite::Connection;

use super::*;

const WAIT: Duration = Duration::from_secs(15);

struct HeldProjection {
    entered: mpsc::Sender<()>,
    release: Mutex<mpsc::Receiver<()>>,
}

impl SearchProjector for HeldProjection {
    fn name(&self) -> &'static str {
        "test_projector"
    }

    fn source_part(&self) -> &'static str {
        "m02_wiki"
    }

    fn source_kind(&self) -> &'static str {
        "wiki_profile"
    }

    fn event_kinds(&self) -> &'static [&'static str] {
        &[]
    }

    fn targets(&self, _: &Connection, _: &CoreEvent) -> Result<Vec<SearchTarget>, AppError> {
        Ok(Vec::new())
    }

    fn snapshot_targets(&self, _: &Connection) -> Result<Vec<SearchTarget>, AppError> {
        self.entered.send(()).unwrap();
        self.release.lock().unwrap().recv_timeout(WAIT).unwrap();
        Ok(Vec::new())
    }

    fn project(
        &self,
        _: &Connection,
        _: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError> {
        Ok(None)
    }
}

struct RejectRegistration;

impl RestoreRegistry for RejectRegistration {
    fn lookup(&self, _: &RestoreIdentity) -> Result<Option<RestoreRegistration>, AppError> {
        Ok(None)
    }

    fn reserve(&self, identity: &RestoreIdentity) -> Result<RestoreRegistration, AppError> {
        Ok(RestoreRegistration::Reserved(
            identity.source_vault_id.unwrap(),
        ))
    }

    fn publish(&self, _: VerifiedWorkspace<'_>) -> Result<(), AppError> {
        Err(AppError::new("conflict.state").with_detail("Registration refused at publish"))
    }
}

#[test]
fn starts_one_index_job_only_after_registration_and_retries_after_start_error() {
    // Nghiệm thu P-B24: từ chối tại biên công bố, thử lại qua sổ thật, rồi giữ bộ chiếu C13.
    let root = tempfile::tempdir().unwrap();
    let source_folder = root.path().join("source");
    let destination = root.path().join("destination");
    let data = root.path().join("data");
    fs::create_dir(&source_folder).unwrap();
    fs::create_dir(&destination).unwrap();
    fs::create_dir(&data).unwrap();
    let (source, _) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: root.path().join("source-data").to_str().unwrap().into(),
        vault_folder: Some(source_folder.to_str().unwrap().into()),
    })
    .unwrap();
    let package = capture_package(
        &source,
        &CaptureRequest {
            job_id: Uuid::new_v4(),
            destination: &source_folder,
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    let registry = RegistryRestore(&data);
    let staging = registry.staging_root();
    let request = RestoreVaultRequest {
        job_id: Uuid::new_v4(),
        package_directory: &package.directory,
        vault_folder: &destination,
        staging_root: &staging,
    };
    let error = restore_then_search(&request, &RejectRegistration, |_| {
        panic!("Search was started before registration");
    })
    .unwrap_err();
    assert_eq!(
        error.detail.as_deref(),
        Some("Registration refused at publish")
    );
    assert!(registry.registered_job(request.job_id).unwrap().is_none());

    let error = restore_then_search(&request, &registry, |vault_id| {
        let job = registry.registered_job(request.job_id).unwrap().unwrap();
        assert_eq!(job.vault_id, vault_id);
        assert!(job.vault_folder.is_some());
        Err(AppError::new("internal.bug").with_detail("Search startup failed"))
    })
    .unwrap_err();
    assert_eq!(error.detail.as_deref(), Some("Search startup failed"));
    let vault_id = registry
        .registered_job(request.job_id)
        .unwrap()
        .unwrap()
        .vault_id;
    let vault = Vault::open(registry.workspace(vault_id)).unwrap();
    let (entered, wait_entered) = mpsc::channel();
    let (release, wait_release) = mpsc::channel();
    let mut projectors = SearchProjectors::default();
    projectors
        .register(HeldProjection {
            entered,
            release: Mutex::new(wait_release),
        })
        .unwrap();
    let index = SearchIndex::bind(&vault, projectors).unwrap();
    let launch = |id| {
        assert_eq!(id, vault_id);
        start_search_after_restore(&index, NonZeroU32::MIN, utc_now_ms()?)
    };
    let (restored, search_job) = restore_then_search(&request, &registry, launch).unwrap();
    assert_eq!(restored.vault_id, vault_id);
    let job = search_job.unwrap();
    wait_entered.recv_timeout(WAIT).unwrap();
    assert_eq!(vault.job_status(job).unwrap().phase, JobPhase::Running);
    assert!(search_status(&vault).unwrap().updating);

    let (repeated, repeated_search) = restore_then_search(&request, &registry, launch).unwrap();
    assert_eq!(repeated.vault_id, vault_id);
    assert_eq!(repeated_search, Some(job));
    let rebuild_count = vault
        .read(
            lilikan_core::foundation::n1_vault::storage::DbFile::Workspace,
            |db| {
                Ok(db.query_row(
                    "SELECT COUNT(*) FROM op_jobs WHERE job_kind = ?1",
                    ["search_index_rebuild"],
                    |row| row.get::<_, i64>(0),
                )?)
            },
        )
        .unwrap();
    assert_eq!(rebuild_count, 1);
    release.send(()).unwrap();
    let deadline = Instant::now() + WAIT;
    while search_status(&vault).unwrap().updating {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    assert_eq!(vault.job_status(job).unwrap().phase, JobPhase::Done);
}
