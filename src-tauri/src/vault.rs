use lilikan_core::chung::loi::AppError;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(crate) struct VaultStatusReq {
    path: Option<String>,
}

#[derive(Debug, Serialize)]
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
    use crate::gan_lenh;
    use serde_json::{Value, json};
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};
    use tauri::webview::InvokeRequest;

    fn goi_trang_thai(req: Value) -> Result<Value, Value> {
        let app = gan_lenh(mock_builder())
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
    fn trang_thai_kho_mau() {
        assert_eq!(
            goi_trang_thai(json!({})).unwrap(),
            json!({ "folder_exists": true, "read_only": false, "last_backup_utc_ms": null })
        );
    }

    #[test]
    fn loi_kho_khong_tim_thay_theo_hop_dong() {
        assert_eq!(
            goi_trang_thai(json!({ "path": "kho-khong-ton-tai" })).unwrap_err(),
            json!({ "code": "vault.not_found", "retry": false, "detail": null, "fields": null })
        );
    }
}
