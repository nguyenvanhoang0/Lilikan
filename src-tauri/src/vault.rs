use lilikan_core::common::error::AppError;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultStatusReq {
    path: Option<String>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct VaultStatusRes {
    folder_exists: bool,
    read_only: bool,
    last_backup_utc_ms: Option<i64>,
}

/// Kho giả của P-B01. Truy vấn mặc định trả trạng thái mẫu; đường dẫn
/// được chỉ định mô phỏng kho không tìm thấy, không truy cập hệ tệp.
#[tauri::command]
pub(crate) fn vault_status(req: VaultStatusReq) -> Result<VaultStatusRes, AppError> {
    if req.path.is_some() {
        return Err(AppError::new("vault.not_found"));
    }

    Ok(VaultStatusRes {
        folder_exists: true,
        read_only: false,
        last_backup_utc_ms: None,
    })
}

#[cfg(test)]
mod tests {
    use crate::register_commands;
    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
    use tauri::webview::InvokeRequest;

    fn invoke_vault_status(req: Value) -> Result<Value, Value> {
        let app = register_commands(mock_builder())
            .build(mock_context(noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        get_ipc_response(
            &webview,
            InvokeRequest {
                cmd: "vault_status".into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(windows) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: InvokeBody::Json(json!({ "req": req })),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .map(|response| response.deserialize().unwrap())
    }

    #[test]
    // Nghiệm thu P-B01: nhận trạng thái mẫu qua lệnh đã đăng ký.
    fn returns_mock_status_over_ipc() {
        assert_eq!(
            invoke_vault_status(json!({})).unwrap(),
            json!({ "folder_exists": true, "read_only": false, "last_backup_utc_ms": null })
        );
    }

    #[test]
    // Nghiệm thu P-B01: lỗi qua IPC có đầy đủ các trường AppError.
    fn returns_app_error_for_missing_vault() {
        assert_eq!(
            invoke_vault_status(json!({ "path": "missing-vault" })).unwrap_err(),
            json!({ "code": "vault.not_found", "retry": false, "detail": null, "fields": null })
        );
    }
}
