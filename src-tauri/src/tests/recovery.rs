//! Bộ thử phục hồi tạo kho khi tiến trình bị ngắt (phiếu P-B11): bảng ca ngắt ở mọi bước dựng kho,
//! một lần và hai lần liên tiếp, và thứ tự "mở gần nhất" sau phục hồi.

use std::{collections::BTreeSet, path::Path};

use lilikan_core::{common::error::AppError, foundation::n1_vault::opening};
use serde_json::{Value, json};

use super::{counting_picker, op, open_request, opened_id, register_vaults, workspace_directories};
use crate::{
    state::AppState,
    vault::{CRASH_AFTER, CreateStep, VaultOpenRes},
};

const STEPS: [CreateStep; 5] = [
    CreateStep::Pending,
    CreateStep::Built,
    CreateStep::VaultIdSaved,
    CreateStep::Renamed,
    CreateStep::Committed,
];

// Một lượt mở trong một "tiến trình" riêng; `crash` ngắt lượt ngay sau bước đó nếu lượt đi qua nó.
fn attempt(data: &Path, req: Value, crash: Option<CreateStep>) -> Result<VaultOpenRes, AppError> {
    let state = AppState::new(data.to_path_buf(), Box::new(|| None), None);
    CRASH_AFTER.with(|step| step.set(crash));
    let result = crate::vault::open_vault(&state, serde_json::from_value(req).unwrap());
    CRASH_AFTER.with(|step| step.set(None));
    result
}

fn registry(data: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(data.join("vaults.json")).unwrap()).unwrap()
}

// Mọi `vault_id` của kho đang dựng còn thấy trên đĩa: mục sổ, mục `pending`, thư mục bản làm việc và
// bản làm việc tạm đã dựng đủ.
fn visible_vault_ids(data: &Path, op_id: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    if data.join("vaults.json").exists() {
        let file = registry(data);
        for entry in file["vaults"].as_array().unwrap() {
            ids.insert(entry["vault_id"].as_str().unwrap().to_owned());
        }
        for pending in file["pending"].as_array().unwrap() {
            if let Some(id) = pending["vault_id"].as_str() {
                ids.insert(id.to_owned());
            }
        }
    }
    if data.join("vaults").exists() {
        ids.extend(workspace_directories(data));
    }
    let staging = data.join("vaults.staging").join(op_id);
    if staging.is_dir()
        && let Ok((_, res)) = opening::vault_open(opening::VaultOpenReq {
            op_id: serde_json::from_value(json!(op_id)).unwrap(),
            workspace_directory: staging.to_str().unwrap().to_owned(),
            vault_folder: None,
        })
        && res.status.vault_folder.is_some()
        && let Some(id) = res.vault_id
    {
        ids.insert(id.to_string());
    }
    ids
}

fn staging_is_empty(data: &Path) -> bool {
    let staging = data.join("vaults.staging");
    !staging.exists() || std::fs::read_dir(&staging).unwrap().next().is_none()
}

// Một ca của bảng: ngắt sau `first`, gửi lại và ngắt sau `second` nếu có, rồi gửi lại lần cuối.
fn run_interrupted_case(first: CreateStep, second: Option<CreateStep>) {
    let case = format!("{first:?} then {second:?}");
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let folder = root.path().join("Kho A");
    std::fs::create_dir(&folder).unwrap();
    let op_id = op();
    let req = json!({ "op_id": op_id, "vault_folder": folder.to_str().unwrap() });

    assert!(attempt(&data, req.clone(), Some(first)).is_err(), "{case}");
    let mut seen = visible_vault_ids(&data, &op_id);
    if let Some(second) = second {
        if let Ok(res) = attempt(&data, req.clone(), Some(second)) {
            seen.insert(opened_id(res));
        }
        seen.extend(visible_vault_ids(&data, &op_id));
    }
    let vault_id = opened_id(attempt(&data, req, None).unwrap());
    seen.insert(vault_id.clone());

    assert_eq!(seen, BTreeSet::from([vault_id.clone()]), "{case}");
    assert_eq!(
        workspace_directories(&data),
        std::slice::from_ref(&vault_id),
        "{case}"
    );
    assert!(staging_is_empty(&data), "{case}");
    assert!(
        registry(&data)["pending"].as_array().unwrap().is_empty(),
        "{case}"
    );
    let reopened = attempt(&data, json!({ "op_id": op(), "vault_folder": null }), None);
    assert_eq!(opened_id(reopened.unwrap()), vault_id, "{case}");
}

#[test]
// Nghiệm thu P-B11 (C8, bất biến 1, 2, 4): ngắt sau từng bước dựng kho, một lần hoặc thêm lần hai ở
// lượt gửi lại (đang phục hồi), rồi gửi lại cùng op_id: đúng một bản làm việc, cùng vault_id, không
// còn thư mục tạm; khởi động sau đó mở đúng kho đó. Chạy hết bảng rồi mới báo các ca sai.
fn resending_after_interrupted_creation_and_recovery_keeps_one_workspace() {
    let mut failures = Vec::new();
    for first in STEPS {
        for second in std::iter::once(None).chain(STEPS.map(Some)) {
            let run = std::panic::AssertUnwindSafe(|| run_interrupted_case(first, second));
            if std::panic::catch_unwind(run).is_err() {
                failures.push(format!("{first:?} then {second:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
// Nghiệm thu P-B11 (C11, bất biến 3): mở A, ngắt khi đang tạo B sau đổi tên, dời thư mục B khi ứng dụng
// đã dừng; khởi động không chỉ định kho tự mở A, không gọi hộp chọn, `open_seq` của A vẫn lớn nhất.
fn recovered_vault_does_not_become_the_recent_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A"]);
    let folder_b = root.path().join("Kho B");
    std::fs::create_dir(&folder_b).unwrap();
    let req = json!({ "op_id": op(), "vault_folder": folder_b.to_str().unwrap() });
    assert!(attempt(&data, req, Some(CreateStep::Renamed)).is_err());
    std::fs::rename(&folder_b, root.path().join("Kho B đã dời")).unwrap();

    let (state, picks) = counting_picker(&data, None);
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(opened_id(opened), registered[0].0);
    let file = registry(&data);
    let vaults = file["vaults"].as_array().unwrap();
    assert_eq!(vaults.len(), 2);
    let open_seq = |id: &str| {
        vaults
            .iter()
            .find(|entry| entry["vault_id"] == json!(id))
            .map(|entry| entry["open_seq"].as_u64().unwrap())
    };
    let recovered = vaults
        .iter()
        .find(|entry| entry["vault_id"] != json!(registered[0].0))
        .unwrap();
    assert!(open_seq(&registered[0].0).unwrap() > recovered["open_seq"].as_u64().unwrap());
}

#[test]
// Bất biến 3: kho chỉ mới được chốt lúc phục hồi, chưa từng mở thành công, không được tự mở lúc khởi
// động; adapter hiện hộp chọn.
fn startup_shows_the_picker_when_the_only_vault_was_never_opened() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let folder = root.path().join("Kho A");
    std::fs::create_dir(&folder).unwrap();
    let req = json!({ "op_id": op(), "vault_folder": folder.to_str().unwrap() });
    assert!(attempt(&data, req, Some(CreateStep::Renamed)).is_err());

    let (state, picks) = counting_picker(&data, None);
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(matches!(opened, VaultOpenRes::Cancelled));
}
