//! Ca sao lưu P-B24 qua IPC và qua giao dịch chụp thực của A16.

use std::{
    fs,
    path::Path,
    sync::{Mutex, mpsc},
};

use lilikan_core::{
    common::{clock::SystemClock, error::AppError},
    foundation::n1_vault::{
        backup::Backup,
        package::{CodecRegistry, ModuleRecords, PackageCodec, PackageScope, PackageSelection},
        storage::{DbFile, Vault},
    },
    modules::m02_wiki::WikiProfileRecord,
};
use rusqlite::{Connection, params};
use serde_json::Value;

use super::*;
use crate::backup::manual::with_backup_request;

struct WikiFixture {
    profile: Uuid,
    capture: Option<(mpsc::Sender<()>, Mutex<mpsc::Receiver<()>>)>,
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
        if let Some((entered, release)) = &self.capture {
            entered.send(()).unwrap();
            release
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(15))
                .unwrap();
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

fn backup_story(
    vault: &Vault,
    destination: &Path,
    story: Uuid,
    job: Uuid,
    codec: &WikiFixture,
) -> Result<(), AppError> {
    let clock = SystemClock::default();
    let backup = Backup::new(vault, &clock);
    let mut codecs = CodecRegistry::default();
    codecs.register(codec)?;
    with_backup_request(destination, PackageScope::Story(story), 1, 1, |request| {
        backup.run(job, request, &codecs, &AtomicBool::new(false))?;
        Ok(())
    })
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
    let app = Harness::with_picker(&data, Some(folder));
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
    let profile = Uuid::new_v4();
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
    backup_story(
        &vault,
        &destination,
        story,
        first,
        &WikiFixture {
            profile,
            capture: None,
        },
    )
    .unwrap();
    let request = json!({"destination": destination, "scope": {"kind": "story", "id": story},
        "policy_version": 1, "config_version": 1});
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
    let worker = std::thread::spawn(move || {
        let codec = WikiFixture {
            profile,
            capture: Some((entered, Mutex::new(wait_release))),
        };
        backup_story(&vault, &destination, story, second, &codec)
    });
    wait_entered.recv_timeout(Duration::from_secs(15)).unwrap();
    let running = app.call("vault_backup_list", request.clone());
    assert_eq!(running["state"], "running");
    assert_eq!(running["generations"], covered["generations"]);
    assert_eq!(running["coverage"], covered["coverage"]);
    release.send(()).unwrap();
    worker.join().unwrap().unwrap();

    let current = app.call("vault_backup_list", request);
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
