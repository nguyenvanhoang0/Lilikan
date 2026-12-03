//! Lỗi chuẩn trả cho mọi lệnh: `Result<Res, AppError>`.
//! Mã lỗi là `<nhóm>.<lỗi>` theo `docs/phat-trien/hop-dong/loi.toml`; không đặt mã mới trong mã nguồn.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Một trường sai của `input.invalid`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldError {
    pub field: String,
    /// Khóa lý do để giao diện tra thông báo, ví dụ `bat_buoc`, `qua_dai`.
    pub reason_key: String,
}

/// Lỗi chuẩn của lệnh.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS, thiserror::Error)]
#[ts(export)]
#[error("{code}")]
pub struct AppError {
    /// `<nhóm>.<lỗi>` theo loi.toml.
    pub code: String,
    /// Gửi lại cùng op_id được.
    pub retry: bool,
    /// Cho chẩn đoán; giao diện không hiện nguyên cho tác giả.
    pub detail: Option<String>,
    pub fields: Option<Vec<FieldError>>,
}

impl AppError {
    /// Lỗi theo mã có trong loi.toml. `retry` lấy theo danh mục ở bảng MA bên dưới.
    pub fn new(code: &str) -> Self {
        let retry = MA
            .iter()
            .find(|(m, _)| *m == code)
            .map(|(_, r)| *r)
            .unwrap_or(false);
        Self {
            code: code.to_string(),
            retry,
            detail: None,
            fields: None,
        }
    }

    pub fn voi_chi_tiet(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Bản sao mã và cờ retry của loi.toml cho lõi; bộ thử `khop_loi_toml` giữ hai nơi khớp nhau.
pub const MA: &[(&str, bool)] = &[
    ("vault.not_found", false),
    ("vault.locked", true),
    ("vault.format_newer", false),
    ("vault.read_only", false),
    ("db.busy", true),
    ("db.integrity", false),
    ("db.disk_full", true),
    ("io.permission", false),
    ("io.unreadable", false),
    ("input.invalid", false),
    ("input.too_large", false),
    ("notfound.object", false),
    ("notfound.archived", false),
    ("conflict.stale", false),
    ("conflict.edit_rights", false),
    ("conflict.state", false),
    ("module.off", false),
    ("contract.version", false),
    ("contract.provider_off", false),
    ("op.cancelled", true),
    ("op.timeout", true),
    ("internal.bug", false),
];

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn khop_loi_toml() {
        let toml_src = include_str!("../../../../docs/phat-trien/hop-dong/loi.toml");
        let mut trong_toml = Vec::new();
        for dong in toml_src.lines() {
            if let Some(rest) = dong.strip_prefix('"') {
                let (ma, sau) = rest.split_once('"').unwrap();
                let retry = sau.contains("retry = true");
                trong_toml.push((ma.to_string(), retry));
            }
        }
        let trong_ma: Vec<(String, bool)> = MA.iter().map(|(m, r)| (m.to_string(), *r)).collect();
        assert_eq!(
            trong_ma, trong_toml,
            "chung/loi.rs MA phải khớp docs/phat-trien/hop-dong/loi.toml"
        );
    }

    #[test]
    fn retry_theo_danh_muc() {
        assert!(AppError::new("db.busy").retry);
        assert!(!AppError::new("conflict.stale").retry);
    }
}
