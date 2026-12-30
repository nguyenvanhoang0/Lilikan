//! Ca sao lưu P-B24 qua IPC và qua giao dịch chụp thực của A16.

use std::{
    fs,
    sync::{Arc, Mutex, mpsc},
};

use lilikan_core::{
    common::error::AppError,
    foundation::n1_vault::{
        package::{ModuleRecords, PackageCodec, PackageSelection},
        storage::DbFile,
    },
    modules::m02_wiki::{WikiProfileRecord, load_wiki_profile},
};
use rusqlite::{Connection, params};

use super::*;

struct WikiFixture {
    profile: Uuid,
    capture: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

impl PackageCodec for WikiFixture {
    fn name(&self) -> &str {
        "pause"
    }

    fn capture(
        &self,
        _workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        assert!(selection.contains_object(self.profile));
        let capture = self.capture.lock().unwrap().take();
        if let Some((entered, release)) = capture {
            entered.send(()).unwrap();
            release.recv_timeout(Duration::from_secs(15)).unwrap();
        }
        Ok(ModuleRecords::default())
    }
}

#[test]
fn backup_list_keeps_verified_coverage_while_shared_wiki_is_being_captured() {
    // Nghiệm thu P-B24: dấu đổi ở cùng mốc, đọc thế hệ cũ khi lượt mới qua biên chụp.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let destination = root.path().join("backup");
    fs::create_dir(&folder).unwrap();
    fs::create_dir(&destination).unwrap();
    let data = root.path().join("data");
    let profile = Uuid::new_v4();
    let codec = Arc::new(WikiFixture {
        profile,
        capture: Mutex::default(),
    });
    let mut state = AppState::new(data.clone(), Box::new(move || Some(folder.clone())), None);
    state.backup_codec = Some(codec.clone());
    let app = Harness::start(state);
    let opened = app.open_vault();
    let story: Uuid = serde_json::from_value(
        app.call("lib_story_create", json!({"op_id": Uuid::new_v4()}))["story_id"].clone(),
    )
    .unwrap();
    let vault = app
        ._app
        .state::<AppState>()
        .session()
        .unwrap()
        .vault
        .clone();
    vault
        .write(DbFile::Workspace, |tx| {
            let owner: [u8;16] = tx.query_row("SELECT scope_id FROM scopes WHERE scope_kind='library'",[],|row|row.get(0))?;
            let record = WikiProfileRecord::from_package_record(&json!({
                "kind":"wiki_profile","codec_version":1,"id":profile,"owner_scope_id":Uuid::from_bytes(owner),
                "title":"Hồ sơ trước","profile_type":"character","created_utc_ms":1,"updated_utc_ms":1
            }))?;
            load_wiki_profile(tx,&record)?;
            tx.execute(
                "INSERT INTO scope_shared_refs VALUES (?1, ?2, 'wiki_profile', 1)",
                params![story.as_bytes(), profile.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let first = Uuid::new_v4();
    let request = json!({"destination": destination, "scope": {"kind": "story", "id": story},
        "policy_version": 1, "config_version": 1});
    let mut backup = request.clone();
    backup["op_id"] = json!(first);
    assert_eq!(
        app.call("vault_backup_now", backup.clone())["job_id"],
        first.to_string()
    );
    let done = finish(&app, first);
    assert_eq!(done["phase"], "done", "{done}");
    let covered = app.call("vault_backup_list", request.clone());
    assert_eq!(covered["state"], "up_to_date", "{covered}");
    assert!(
        covered["coverage"]["shared_deps_stamp"].is_string(),
        "{covered}"
    );

    // Đổi trực tiếp hàng của mẫu thử như P-M15 để giữ nguyên workspace_marks.commit_seq.
    let database = data
        .join("vaults")
        .join(opened["vault_id"].as_str().unwrap())
        .join("workspace.sqlite3");
    assert_eq!(
        Connection::open(database)
            .unwrap()
            .execute(
                "UPDATE wiki_profiles SET title = 'Hồ sơ sau' WHERE profile_id = ?1",
                [profile.as_bytes()],
            )
            .unwrap(),
        1
    );
    let pending = app.call("vault_backup_list", request.clone());
    assert_eq!(pending["state"], "pending", "{pending}");
    assert_eq!(covered["coverage"], pending["coverage"]);

    let (entered, wait_entered) = mpsc::channel();
    let (release, wait_release) = mpsc::channel();
    let second = Uuid::new_v4();
    *codec.capture.lock().unwrap() = Some((entered, wait_release));
    backup["op_id"] = json!(second);
    assert_eq!(
        app.call("vault_backup_now", backup.clone())["job_id"],
        second.to_string()
    );
    wait_entered.recv_timeout(Duration::from_secs(15)).unwrap();
    let running = app.call("vault_backup_list", request.clone());
    assert_eq!(running["state"], "running");
    assert_eq!(running["generations"], covered["generations"]);
    assert_eq!(running["coverage"], covered["coverage"]);
    release.send(()).unwrap();
    assert_eq!(finish(&app, second)["phase"], "done");

    let current = app.call("vault_backup_list", request.clone());
    assert_eq!(current["state"], "up_to_date");
    assert_eq!(current["coverage"]["generation_id"], second.to_string());
    assert_eq!(
        current["coverage"]["commit_seq"],
        covered["coverage"]["commit_seq"]
    );
    assert_ne!(
        current["coverage"]["shared_deps_stamp"],
        covered["coverage"]["shared_deps_stamp"]
    );

    let (entered, wait_entered) = mpsc::channel();
    let (release, wait_release) = mpsc::channel();
    let cancelled = Uuid::new_v4();
    *codec.capture.lock().unwrap() = Some((entered, wait_release));
    backup["op_id"] = json!(cancelled);
    assert_eq!(
        app.call("vault_backup_now", backup)["job_id"],
        cancelled.to_string()
    );
    wait_entered.recv_timeout(Duration::from_secs(15)).unwrap();
    let cancel = app.call(
        "vault_job_cancel",
        json!({"job_id": cancelled, "op_id": Uuid::new_v4()}),
    );
    assert_eq!(cancel, json!({"cancelled": true}));
    release.send(()).unwrap();
    let outcome = finish(&app, cancelled);
    assert_eq!(outcome["phase"], "cancelled", "{outcome}");
    assert_eq!(outcome["error"]["code"], "op.cancelled");
    let after_cancel = app.call("vault_backup_list", request);
    assert_eq!(after_cancel["coverage"], current["coverage"]);
    assert_eq!(after_cancel["generations"], current["generations"]);
}

#[test]
fn backup_synced_destination_preserves_the_core_error() {
    // Nghiệm thu P-B24: danh sách trả lỗi thẳng; lượt đã nhận việc trả cùng lỗi qua trạng thái.
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("vault");
    let destination = root.path().join("OneDrive");
    fs::create_dir(&folder).unwrap();
    fs::create_dir(&destination).unwrap();
    let app = Harness::with_picker(&root.path().join("data"), Some(folder));
    app.open_vault();
    let mut request = json!({"destination": destination, "scope": {"kind": "library"},
        "policy_version": 1, "config_version": 1});
    let rejected = app
        .invoke("vault_backup_list", request.clone())
        .unwrap_err();
    assert_eq!(rejected["code"], "io.unreadable");
    assert_eq!(
        rejected["fields"],
        json!([{"field": "destination", "reason_key": "synced_destination"}])
    );
    let job = Uuid::new_v4();
    request["op_id"] = json!(job);
    assert_eq!(
        app.call("vault_backup_now", request)["job_id"],
        job.to_string()
    );
    let outcome = finish(&app, job);
    assert_eq!(outcome["phase"], "failed");
    assert_eq!(outcome["error"], rejected);
    assert_eq!(fs::read_dir(destination).unwrap().count(), 0);
}

#[test]
fn story_backup_restores_wiki_profile_with_original_id() {
    // Nghiệm thu P-B24: hai registry thật phải giữ cùng hồ sơ qua A16 và A17.

    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("source");
    let destination = root.path().join("backup");
    let restored = root.path().join("restored");
    for path in [&folder, &destination, &restored] {
        fs::create_dir(path).unwrap();
    }
    let source = Harness::with_picker(&root.path().join("data"), Some(folder));
    source.open_vault();
    let story =
        source.call("lib_story_create", json!({"op_id":Uuid::new_v4()}))["story_id"].clone();
    let profile = Uuid::new_v4();
    let session = source._app.state::<AppState>().session().unwrap();
    session
        .vault
        .write(DbFile::Workspace, |tx| {
            let record = WikiProfileRecord::from_package_record(&json!({
                "kind":"wiki_profile","codec_version":1,"id":profile,"owner_scope_id":story,
                "title":"An","profile_type":"character","created_utc_ms":1,"updated_utc_ms":7
            }))?;
            load_wiki_profile(tx, &record)?;
            Ok(())
        })
        .unwrap();
    let id = Uuid::new_v4();
    source.call(
        "vault_backup_now",
        json!({"op_id":id,"destination":destination,
        "scope":{"kind":"story","id":story},"policy_version":1,"config_version":1}),
    );
    let done = finish(&source, id);
    assert_eq!(done["phase"], "done", "{done}");
    let package =
        std::path::Path::new(done["receipt"]["directory"].as_str().unwrap()).join("package");
    let data = root.path().join("target");
    let target = Harness::with_picker(&data, None);
    let job = Uuid::new_v4();
    target.call(
        "vault_backup_restore",
        json!({"op_id":job,"package_directory":package,"vault_folder":restored}),
    );
    let result = finish(&target, job);
    assert_eq!(result["phase"], "done", "{result}");
    let db = data
        .join("vaults")
        .join(result["receipt"]["vault_id"].as_str().unwrap())
        .join("workspace.sqlite3");
    let title: String = Connection::open_with_flags(db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row(
            "SELECT title FROM wiki_profiles WHERE profile_id=?1",
            [profile.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(title, "An");
}

#[test]
fn remembers_only_a_valid_picked_destination() {
    // Nghiệm thu P-B24: đích đồng bộ bị từ chối, đích hợp lệ chỉ hỏi một lần. Kho ở nơi đồng bộ nên phải hỏi (P-E75).
    use lilikan_core::foundation::n6_framework::configuration::{CfgLocalGetReq, cfg_local_get};
    let root = tempfile::tempdir().unwrap();
    let folder = root.path().join("OneDrive");
    let destination = root.path().join("backup");
    let synced = root.path().join("Dropbox");
    for path in [&folder, &destination, &synced] {
        fs::create_dir(path).unwrap();
    }
    let picks = Mutex::new(vec![destination.clone(), synced]);
    let app = Harness::start(AppState::new(
        root.path().join("data"),
        Box::new(move || Some(picks.lock().unwrap().pop().unwrap())),
        None,
    ));
    app.call(
        "vault_open",
        json!({"op_id":Uuid::new_v4(),"vault_folder":folder,"create_new":true}),
    );
    let session = app._app.state::<AppState>().session().unwrap();
    let saved = || {
        cfg_local_get(
            &session.vault,
            CfgLocalGetReq {
                key: "backup.destination".into(),
                target: None,
            },
        )
        .unwrap()
        .value
    };
    for i in 0..3 {
        let id = Uuid::new_v4();
        app.call(
            "vault_backup_now",
            json!({"op_id":id,"destination":null,"scope":{"kind":"library"}}),
        );
        let status = finish(&app, id);
        if i == 0 {
            assert_eq!(
                status["error"]["fields"][0]["reason_key"], "synced_destination",
                "{status}"
            );
            assert_eq!(saved(), "");
        } else {
            assert_eq!(status["phase"], "done", "{status}");
            assert_eq!(saved(), json!(destination));
        }
    }
}
