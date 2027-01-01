//! Bộ thử phục hồi tạo kho khi tiến trình bị ngắt (phiếu P-B11): bảng ca ngắt ở mọi bước dựng kho,
//! một lần và hai lần liên tiếp, và thứ tự "mở gần nhất" sau phục hồi.

use std::{collections::BTreeSet, path::Path};

use lilikan_core::{common::error::AppError, foundation::n1_vault::opening};
use serde_json::{Value, json};

use super::{
    counting_picker, op, open_request, opened_id, register_vaults, use_template,
    workspace_directories,
};
use crate::{
    state::AppState,
    vault::{CRASH_AFTER, CreateStep, VaultOpenRes},
};

use CreateStep::{Built, Committed, Pending, Renamed, VaultIdSaved};

const STEPS: [CreateStep; 5] = [Pending, Built, VaultIdSaved, Renamed, Committed];

/// Bảng ca: điểm ngắt lần đầu khi tạo, và điểm ngắt lần hai ở lượt gửi lại nếu có.
///
/// Chuỗi ngắt hai lần đi được (11 ca):
/// - Ngắt sau ghi `pending`: bản tạm chưa dựng, phục hồi bỏ mục rồi lượt gửi lại dựng lại từ đầu, nên
///   lần ngắt thứ hai rơi vào đường tạo, ở bất kỳ bước nào trong năm bước.
/// - Ngắt sau dựng xong, sau ghi `vault_id`, sau đổi tên: phục hồi đi tiếp từ bước kế, nên lần ngắt
///   thứ hai rơi vào một bước sau đó của đường phục hồi.
///
/// Các tổ hợp còn lại không đi được: phục hồi không lặp lại bước đã ghi bền, và sau khi chốt mục thì
/// lượt gửi lại mở mục đã có, không dựng (`unlisted_second_interruptions_are_unreachable`).
const CASES: [(CreateStep, Option<CreateStep>); 16] = [
    (Pending, None),
    (Built, None),
    (VaultIdSaved, None),
    (Renamed, None),
    (Committed, None),
    (Pending, Some(Pending)),
    (Pending, Some(Built)),
    (Pending, Some(VaultIdSaved)),
    (Pending, Some(Renamed)),
    (Pending, Some(Committed)),
    (Built, Some(VaultIdSaved)),
    (Built, Some(Renamed)),
    (Built, Some(Committed)),
    (VaultIdSaved, Some(Renamed)),
    (VaultIdSaved, Some(Committed)),
    (Renamed, Some(Committed)),
];

// Một lượt mở trong một "tiến trình" riêng; `crash` ngắt lượt ngay sau bước đó nếu lượt đi qua nó.
// Trả kèm cờ điểm ngắt đã nổ (điểm ngắt tự xóa khi nổ).
fn attempt(
    data: &Path,
    req: &Value,
    crash: Option<CreateStep>,
) -> (Result<VaultOpenRes, AppError>, bool) {
    let state = AppState::new(data.to_path_buf(), Box::new(|| None), None);
    use_template(serde_json::from_value(req["op_id"].clone()).unwrap());
    CRASH_AFTER.with(|step| step.set(crash));
    let result = crate::vault::open_vault(&state, serde_json::from_value(req.clone()).unwrap());
    let hit = crash.is_some() && CRASH_AFTER.with(std::cell::Cell::take).is_none();
    (result, hit)
}

// Ngắt lượt ở đúng `step`: lượt phải tới bước đó và trả lỗi.
fn interrupt(data: &Path, req: &Value, step: CreateStep, case: &str) {
    let (result, hit) = attempt(data, req, Some(step));
    assert!(hit, "{case}: did not reach {step:?}");
    assert!(result.is_err(), "{case}");
}

fn registry(data: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(data.join("vaults.json")).unwrap()).unwrap()
}

fn workspaces(data: &Path) -> Vec<String> {
    if data.join("vaults").exists() {
        workspace_directories(data)
    } else {
        Vec::new()
    }
}

// `vault_id` của bản làm việc tạm nếu nó đã dựng đủ (mở được và đã gắn thư mục kho).
fn staged_vault_id(staging: &Path, op_id: &str) -> Option<String> {
    let (_, res) = opening::vault_open(opening::VaultOpenReq {
        op_id: serde_json::from_value(json!(op_id)).unwrap(),
        workspace_directory: staging.to_str().unwrap().to_owned(),
        vault_folder: None,
    })
    .ok()?;
    res.status.vault_folder.as_ref()?;
    res.vault_id.map(|id| id.to_string())
}

// Kiểm trạng thái đĩa ngay sau khi ngắt ở `step`; trả `vault_id` thấy được (chưa có ở bước `Pending`).
fn assert_disk_after(data: &Path, op_id: &str, step: CreateStep, case: &str) -> Option<String> {
    let file = registry(data);
    let pending = file["pending"].as_array().unwrap();
    let staging = data.join("vaults.staging").join(op_id);
    let case = format!("{case}: after {step:?}");
    match step {
        Pending | Built | VaultIdSaved | Renamed => {
            assert_eq!(pending.len(), 1, "{case}");
            assert!(file["vaults"].as_array().unwrap().is_empty(), "{case}");
        }
        Committed | CreateStep::WorkspaceOpened => assert!(pending.is_empty(), "{case}"),
    }
    let id = match step {
        Pending => {
            assert!(pending[0]["vault_id"].is_null(), "{case}");
            assert!(workspaces(data).is_empty(), "{case}");
            return None;
        }
        Built => {
            assert!(pending[0]["vault_id"].is_null(), "{case}");
            staged_vault_id(&staging, op_id)
                .unwrap_or_else(|| panic!("{case}: staging is not built"))
        }
        VaultIdSaved => {
            let id = pending[0]["vault_id"].as_str().unwrap().to_owned();
            assert_eq!(staged_vault_id(&staging, op_id), Some(id.clone()), "{case}");
            id
        }
        Renamed => pending[0]["vault_id"].as_str().unwrap().to_owned(),
        Committed | CreateStep::WorkspaceOpened => {
            let vaults = file["vaults"].as_array().unwrap();
            assert_eq!(vaults.len(), 1, "{case}");
            assert_eq!(vaults[0]["open_seq"], json!(0), "{case}");
            assert!(vaults[0]["last_opened_utc_ms"].is_null(), "{case}");
            vaults[0]["vault_id"].as_str().unwrap().to_owned()
        }
    };
    let expected: &[String] = match step {
        Built | VaultIdSaved => &[],
        _ => std::slice::from_ref(&id),
    };
    assert_eq!(workspaces(data), expected, "{case}");
    assert_eq!(staging.is_dir(), expected.is_empty(), "{case}");
    Some(id)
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
    let req =
        json!({ "op_id": op_id, "vault_folder": folder.to_str().unwrap(), "create_new": true });

    interrupt(&data, &req, first, &case);
    let mut seen: BTreeSet<String> = assert_disk_after(&data, &op_id, first, &case)
        .into_iter()
        .collect();
    if let Some(second) = second {
        interrupt(&data, &req, second, &case);
        seen.extend(assert_disk_after(&data, &op_id, second, &case));
    }
    let vault_id = opened_id(attempt(&data, &req, None).0.unwrap());
    seen.insert(vault_id.clone());

    assert_eq!(seen, BTreeSet::from([vault_id.clone()]), "{case}");
    assert_eq!(workspaces(&data), std::slice::from_ref(&vault_id), "{case}");
    assert!(staging_is_empty(&data), "{case}");
    assert!(
        registry(&data)["pending"].as_array().unwrap().is_empty(),
        "{case}"
    );
    let startup = json!({ "op_id": op(), "vault_folder": null });
    assert_eq!(
        opened_id(attempt(&data, &startup, None).0.unwrap()),
        vault_id,
        "{case}"
    );
}

#[test]
// Nghiệm thu P-B11 (C8, bất biến 1, 2, 4): bảng ca `CASES`. Mỗi lần ngắt phải tới đúng điểm ngắt và
// để lại đúng trạng thái đĩa của bước đó; gửi lại cùng op_id cho đúng một bản làm việc, cùng
// vault_id, không còn thư mục tạm; khởi động sau đó mở đúng kho đó. Chạy hết bảng rồi mới báo.
fn resending_after_interrupted_creation_and_recovery_keeps_one_workspace() {
    let mut failures = Vec::new();
    for (first, second) in CASES {
        let run = std::panic::AssertUnwindSafe(|| run_interrupted_case(first, second));
        if std::panic::catch_unwind(run).is_err() {
            failures.push(format!("{first:?} then {second:?}"));
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
// Bảng ca đủ: mọi tổ hợp ngắt hai lần không có trong `CASES` thì lượt gửi lại không tới điểm ngắt lần
// hai và mở được kho.
fn unlisted_second_interruptions_are_unreachable() {
    for first in STEPS {
        for second in STEPS {
            if CASES.contains(&(first, Some(second))) {
                continue;
            }
            let case = format!("{first:?} then {second:?}");
            let root = tempfile::tempdir().unwrap();
            let data = root.path().join("data");
            let folder = root.path().join("Kho A");
            std::fs::create_dir(&folder).unwrap();
            let req = json!({ "op_id": op(), "vault_folder": folder.to_str().unwrap(), "create_new": true });
            interrupt(&data, &req, first, &case);
            let (result, hit) = attempt(&data, &req, Some(second));
            assert!(!hit, "{case}");
            assert!(result.is_ok(), "{case}");
        }
    }
}

// Mục sổ của một kho theo `vault_id`.
fn entry(file: &Value, vault_id: &str) -> Value {
    file["vaults"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["vault_id"] == json!(vault_id))
        .cloned()
        .unwrap()
}

// Kho không phải `kept` trong sổ có đúng hai kho.
fn other_entry(file: &Value, kept: &str) -> Value {
    let vaults = file["vaults"].as_array().unwrap();
    assert_eq!(vaults.len(), 2);
    vaults
        .iter()
        .find(|entry| entry["vault_id"] != json!(kept))
        .cloned()
        .unwrap()
}

// Dời thư mục kho B khi ứng dụng đã dừng, khởi động không chỉ định kho: phải tự mở A, không gọi hộp
// chọn; B chưa từng mở nên `open_seq` = 0 và chưa có giờ mở.
fn assert_startup_reopens_a(root: &Path, data: &Path, vault_a: &str) {
    std::fs::rename(root.join("Kho B"), root.join("Kho B đã dời")).unwrap();
    let (state, picks) = counting_picker(data, None);
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(opened_id(opened), vault_a);
    let file = registry(data);
    let b = other_entry(&file, vault_a);
    assert!(entry(&file, vault_a)["open_seq"].as_u64().unwrap() > 0);
    assert_eq!(b["open_seq"], json!(0));
    assert!(b["last_opened_utc_ms"].is_null());
}

#[test]
// Nghiệm thu P-B11 (C11, bất biến 3): mở A, ngắt khi đang tạo B sau đổi tên, dời thư mục B khi ứng dụng
// đã dừng; khởi động không chỉ định kho tự mở A, không gọi hộp chọn, `open_seq` của A vẫn lớn nhất.
fn recovered_vault_does_not_become_the_recent_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A"]);
    std::fs::create_dir(root.path().join("Kho B")).unwrap();
    let req = json!({ "op_id": op(), "vault_folder": root.path().join("Kho B").to_str().unwrap(), "create_new": true });
    interrupt(&data, &req, Renamed, "C11");
    assert_startup_reopens_a(root.path(), &data, &registered[0].0);
}

#[test]
// Duyệt vòng 1 #80, C1 (bất biến 3): mở A, tạo B và mở được bản làm việc B nhưng bị ngắt trước khi giữ
// phiên; B chưa phải kho mở gần nhất, khởi động tự mở A.
fn interrupted_first_open_does_not_become_the_recent_vault() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let registered = register_vaults(root.path(), &data, &["Kho A"]);
    std::fs::create_dir(root.path().join("Kho B")).unwrap();
    let req = json!({ "op_id": op(), "vault_folder": root.path().join("Kho B").to_str().unwrap(), "create_new": true });
    interrupt(&data, &req, CreateStep::WorkspaceOpened, "C1");
    assert_startup_reopens_a(root.path(), &data, &registered[0].0);
}

#[test]
// Kho duy nhất trong sổ mới được chốt lúc phục hồi, chưa mở thành công lần nào: khởi động không hiện hộp
// chọn (P-E71 ca 6) và mở nốt đúng kho đó (P-E78 ca 7b).
fn startup_finishes_the_only_vault_that_was_never_opened() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path().join("data");
    let folder = root.path().join("Kho A");
    std::fs::create_dir(&folder).unwrap();
    let req =
        json!({ "op_id": op(), "vault_folder": folder.to_str().unwrap(), "create_new": true });
    interrupt(&data, &req, Renamed, "never opened");

    let (state, picks) = counting_picker(&data, None);
    let opened = crate::vault::open_vault(&state, open_request(None)).unwrap();
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(vec![opened_id(opened)], workspaces(&data));
}
