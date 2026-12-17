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
    modules::m02_wiki::WikiProfileRecord,
};
use rusqlite::{Connection, params};
use serde_json::Value;

use super::*;

struct WikiFixture {
    profile: Uuid,
    capture: Mutex<Option<(mpsc::Sender<()>, mpsc::Receiver<()>)>>,
}

impl PackageCodec for WikiFixture {
    fn name(&self) -> &str {
        "wiki"
    }

    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError> {
        assert!(selection.contains_object(self.profile));
        let (scope, title): ([u8; 16], String) = workspace.query_row(
            "SELECT owner_scope_id, title
             FROM wiki_profiles JOIN objects ON object_id = profile_id WHERE profile_id = ?1",
            [self.profile.as_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let capture = self.capture.lock().unwrap().take();
        if let Some((entered, release)) = capture {
            entered.send(()).unwrap();
            release.recv_timeout(Duration::from_secs(15)).unwrap();
        }
        Ok(ModuleRecords {
            records: vec![json!({
                "kind": "wiki_profile",
                "codec_version": 1,
                "id": self.profile,
                "owner_scope_id": Uuid::from_bytes(scope),
                "profile_type": "character",
                "title": title,
                "created_utc_ms": 1,
                "updated_utc_ms": 1,
            })],
            ..ModuleRecords::default()
        })
    }

    fn validate(&self, record: &Value) -> Result<(), AppError> {
        WikiProfileRecord::from_package_record(record).map(|_| ())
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
            tx.execute(
                "INSERT INTO objects
                (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
             SELECT ?1, 'wiki_profile', 'm02_wiki', scope_id, 1, 1
             FROM scopes WHERE scope_kind = 'library'",
                [profile.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO wiki_profiles (profile_id, title, created_utc_ms, updated_utc_ms)
             VALUES (?1, 'Hồ sơ trước', 1, 1)",
                [profile.as_bytes()],
            )?;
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
    assert_eq!(finish(&app, first)["phase"], "done");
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
