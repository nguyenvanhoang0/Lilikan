//! Ca P-B24 quan sát C13 trong khi bộ chiếu đang xử lý kho vừa đăng ký.

use std::{
    fs,
    path::PathBuf,
    sync::{Mutex, mpsc},
    time::Duration,
};

use lilikan_core::{
    common::id::{OpId, StoryId},
    foundation::{
        n1_vault::{
            backup::{UnreadableGeneration, UnreadableReason},
            core_events::CoreEvent,
            opening::{VaultOpenReq, vault_open},
            package::{CaptureRequest, HistoryPolicy, PackageScope, capture_package},
            rebuild::{RestoreIdentity, RestoreRegistration, VerifiedWorkspace},
            storage::DbFile,
        },
        n2_library::{LibStoryCreateReq, LibStoryGetReq, lib_story_create, lib_story_get},
        n5_search::{SearchProjection, SearchProjector, SearchTarget, search_status},
    },
};
use rusqlite::Connection;

use super::{manual::VaultBackupUnreadable, *};
use crate::tests::{Harness, failure_codes, finish, with_recorder};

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
        "test_part"
    }

    fn source_kind(&self) -> &'static str {
        "test_kind"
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

/// Gói Toàn Thư viện của một kho có một Truyện.
fn packaged_story(root: &Path, source_folder: &Path) -> (PathBuf, StoryId) {
    let (source, _) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: root.join("source-data").to_str().unwrap().into(),
        vault_folder: Some(source_folder.to_str().unwrap().into()),
    })
    .unwrap();
    let story_id = lib_story_create(&source, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let package = capture_package(
        &source,
        &CaptureRequest {
            job_id: Uuid::new_v4(),
            destination: source_folder,
            scope: PackageScope::Library,
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &CodecRegistry::default(),
        || false,
    )
    .unwrap();
    (package.directory, story_id)
}

#[test]
fn cancels_the_index_job_from_restore_receipt_and_keeps_registered_data() {
    // Nghiệm thu P-B24: từ chối tại biên công bố, thử lại qua IPC, rồi hủy C13 tại biên lô.
    let root = tempfile::tempdir().unwrap();
    let source_folder = root.path().join("source");
    let destination = root.path().join("destination");
    let data = root.path().join("data");
    fs::create_dir(&source_folder).unwrap();
    fs::create_dir(&destination).unwrap();
    fs::create_dir(&data).unwrap();
    let (package, story_id) = packaged_story(root.path(), &source_folder);
    let registry = RegistryRestore(&data);
    let staging = registry.staging_root();
    let request = RestoreVaultRequest {
        job_id: Uuid::new_v4(),
        package_directory: &package,
        vault_folder: &destination,
        staging_root: &staging,
    };
    let error = restore_then_search(&request, &[], &RejectRegistration, |_| {
        panic!("Search was started before registration");
    })
    .unwrap_err();
    assert_eq!(
        error.detail.as_deref(),
        Some("Registration refused at publish")
    );
    assert!(registry.registered_job(request.job_id).unwrap().is_none());

    let error = restore_then_search(&request, &[], &registry, |vault_id| {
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
    let registered = fs::read(data.join("vaults.json")).unwrap();
    let committed_story = lib_story_get(&vault, LibStoryGetReq { story_id }).unwrap();
    let (entered, wait_entered) = mpsc::channel();
    let (release, wait_release) = mpsc::channel();
    let mut projectors = search_projectors().unwrap();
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
    let app = Harness::with_picker(&data, None);
    let restore = app.call(
        "vault_backup_restore",
        json!({"op_id": request.job_id,
        "package_directory": package, "vault_folder": destination}),
    );
    assert_eq!(restore["job_id"], request.job_id.to_string());
    let restored = finish(&app, request.job_id);
    assert_eq!(restored["phase"], "done", "{restored}");
    assert_eq!(restored["receipt"]["vault_id"], vault_id.to_string());
    let job: Uuid = serde_json::from_value(restored["receipt"]["search_job_id"].clone()).unwrap();
    wait_entered.recv_timeout(WAIT).unwrap();
    let status_req = json!({"job_id": job});
    assert_eq!(
        app.call("vault_job_status", status_req.clone())["phase"],
        "running"
    );
    assert!(search_status(&vault).unwrap().updating);

    let (repeated, repeated_search) =
        restore_then_search(&request, &[], &registry, launch).unwrap();
    assert_eq!(repeated.vault_id, vault_id);
    assert_eq!(repeated_search, Some(job));
    let rebuild_count = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT COUNT(*) FROM op_jobs WHERE job_kind = ?1",
                ["search_index_rebuild"],
                |row| row.get::<_, i64>(0),
            )?)
        })
        .unwrap();
    assert_eq!(rebuild_count, 1);
    let cancel_req = json!({"op_id": Uuid::new_v4(), "job_id": job});
    let cancelled = app.call("vault_job_cancel", cancel_req.clone());
    let held = app.call("vault_job_status", status_req);
    release.send(()).unwrap();
    assert_eq!(cancelled, json!({"cancelled": true}));
    assert_eq!(held["phase"], "running", "{held}");
    let outcome = finish(&app, job);
    assert_eq!(outcome["phase"], "cancelled", "{outcome}");
    assert_eq!(outcome["error"]["code"], "op.cancelled");
    assert_eq!(
        app.call("vault_job_cancel", cancel_req),
        json!({"cancelled": false})
    );
    assert!(search_status(&vault).unwrap().generation.is_none());
    assert_eq!(fs::read(data.join("vaults.json")).unwrap(), registered);
    assert_eq!(
        lib_story_get(&vault, LibStoryGetReq { story_id }).unwrap(),
        committed_story
    );
}

// Nghiệm thu P-M84: chỉ cần có loại quan hệ là sao lưu Truyện từng dừng vì thiếu codec m03_rel.
// Nghiệm thu P-M96: có thêm hệ cấp bậc và cây kỹ năng thì vẫn sao lưu được.
#[test]
fn backs_up_a_story_that_has_relation_types_and_ranks() {
    use lilikan_core::{
        foundation::{
            n1_vault::package::open_package,
            n6_framework::configuration::{
                CfgModuleSetReq, ModuleChange, ScopeTarget, cfg_module_set,
            },
        },
        modules::{
            m02_wiki::WikiReadProvider,
            m03_rel::{Ranks, Skills, seed_types},
            m04_tl::TimelineReadProvider,
        },
    };

    let directory = tempfile::tempdir().unwrap();
    let folder = directory.path().join("vault");
    fs::create_dir(&folder).unwrap();
    let (vault, _) = vault_open(VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: directory.path().join("data").to_str().unwrap().into(),
        vault_folder: Some(folder.to_str().unwrap().into()),
    })
    .unwrap();
    let story_id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    for key in ["wiki.prof", "wiki.rel", "wiki.stat"] {
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story_id),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: true.into(),
                },
            },
            2,
        )
        .unwrap();
    }
    seed_types(&vault, story_id.0, 2).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            let (wiki, timeline) = (&WikiReadProvider, &TimelineReadProvider);
            Ranks::new(tx, wiki, timeline).create_rank_system(
                OpId::new(),
                story_id.0,
                "Cảnh giới tu luyện",
                "character",
                3,
            )?;
            Skills::new(tx, wiki, timeline).create_skill_tree(
                OpId::new(),
                story_id.0,
                "Kiếm thuật",
                3,
            )
        })
        .unwrap();
    let (codecs, _) = super::package_codecs().unwrap();
    let package = capture_package(
        &vault,
        &CaptureRequest {
            destination: &folder,
            job_id: Uuid::new_v4(),
            scope: PackageScope::Story(story_id.0),
            history: HistoryPolicy::Full,
            policy_version: 1,
            config_version: 1,
        },
        &codecs,
        || false,
    )
    .unwrap();
    let records = open_package(&package.directory, &codecs).unwrap().records;
    for kind in ["rel_type", "rel_rank_system", "rel_skill_tree"] {
        assert!(records.iter().any(|record| record["kind"] == kind));
    }
}

// Nghiệm thu P-M86: thiếu ở một chiều thì một mệnh đề cũng làm hỏng sao lưu hoặc phục hồi.
// Đăng ký lại bị từ chối nghĩa là codec đã có mặt.
#[test]
fn proposition_codec_is_registered_for_backup_and_restore() {
    use lilikan_core::modules::m06_prop::PropositionPackageCodec;
    let (mut capture, mut restore) = package_codecs().unwrap();
    for result in [
        capture.register(&PropositionPackageCodec),
        restore.register(&PropositionPackageCodec),
    ] {
        assert_eq!(result.unwrap_err().code, "input.invalid");
    }
}

// Hợp đồng P-G41: kho đã về đủ mà chỉ mục tìm không khởi động được thì không tính là phục hồi lỗi.
#[test]
fn a_restored_vault_without_its_index_is_not_a_failed_restore() {
    with_recorder(
        "backup::tests::a_restored_vault_without_its_index_is_not_a_failed_restore",
        |root, recorder| {
            let (source, destination) = (root.join("source"), root.join("destination"));
            let data = root.join("data");
            for folder in [&source, &destination, &data] {
                fs::create_dir(folder).unwrap();
            }
            let (package, _) = packaged_story(root, &source);
            // Bảng việc hỏng khóa nên việc dựng chỉ mục không được ghi nhận.
            let jobs = Jobs::default();
            let poison = std::panic::AssertUnwindSafe(|| {
                jobs.start(
                    Uuid::new_v4(),
                    json!(null),
                    None,
                    false,
                    || panic!("poison the job table"),
                    |_| Err(AppError::new("internal.bug")),
                )
            });
            assert!(std::panic::catch_unwind(poison).is_err());
            let job = Uuid::new_v4();
            let reporter = recorder.sample_reporter();
            let places = Places {
                data: &data,
                source: &package,
                include_later: false,
                destination: &destination,
            };
            let error = restore(&places, None, &jobs, job, &reporter).unwrap_err();
            assert_eq!(error.detail.as_deref(), Some("Job table mutex poisoned"));
            let registered = RegistryRestore(&data).registered_job(job).unwrap();
            assert!(registered.unwrap().vault_folder.is_some());
            recorder.shutdown();
            assert!(failure_codes(root).is_empty());
        },
    );
}

// Nghiệm thu P-M85: M7 không có dòng trong sổ đối tượng, nên thiếu codec thì sao lưu vẫn báo
// xong mà bỏ mọi dữ kiện. Đăng ký lại bị từ chối nghĩa là codec đã có mặt ở cả hai chiều.
#[test]
fn fact_codec_is_registered_for_backup_and_restore() {
    use lilikan_core::modules::m07_facts::FactPackageCodec;
    let (mut capture, mut restore) = package_codecs().unwrap();
    for result in [
        capture.register(&FactPackageCodec),
        restore.register(&FactPackageCodec),
    ] {
        assert_eq!(result.unwrap_err().code, "input.invalid");
    }
}

// Nghiệm thu P-G59 ca 1, 3, 7: bản không dùng được đi ra giao diện đúng hình dạng mà `backup-b28.spec.js` đọc.
#[test]
fn unusable_packages_match_the_shared_sample() {
    let sample: serde_json::Value = serde_json::from_str(include_str!(
        "../../../app/tests/fixtures/backup-unreadable.json"
    ))
    .unwrap();
    let listed = [
        (7, Some(1_766_574_000_000), UnreadableReason::ReadFailed),
        (12, None, UnreadableReason::ReadFailed),
        (13, Some(1_766_660_400_000), UnreadableReason::Invalid),
    ]
    .map(|(number, published_utc_ms, reason)| {
        VaultBackupUnreadable::from(UnreadableGeneration {
            number,
            published_utc_ms,
            reason,
        })
    });
    assert_eq!(serde_json::to_value(listed).unwrap(), sample);
}
