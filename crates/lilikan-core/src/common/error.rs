//! Lỗi chuẩn trả cho mọi lệnh: `Result<Res, AppError>`.
//! Mã lỗi là `<nhóm>.<lỗi>` theo `docs/phat-trien/hop-dong/loi.toml`; không đặt mã mới trong mã nguồn.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Một trường sai của `input.invalid`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FieldError {
    pub field: String,
    /// Khóa lý do để giao diện tra thông báo, ví dụ `required`, `too_long`.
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
    /// Lỗi theo mã có trong loi.toml. `retry` lấy theo danh mục ở bảng `ERROR_CODES` bên dưới.
    pub fn new(code: &str) -> Self {
        let retry = ERROR_CODES
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, r)| *r)
            .unwrap_or(false);
        Self {
            code: code.to_string(),
            retry,
            detail: None,
            fields: None,
        }
    }

    /// Gắn chi tiết cho chẩn đoán.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Bản sao mã và cờ retry của loi.toml cho lõi; bộ thử `matches_loi_toml` giữ hai nơi khớp nhau.
pub const ERROR_CODES: &[(&str, bool)] = &[
    ("vault.not_found", false),
    ("vault.locked", true),
    ("vault.format_newer", false),
    ("vault.read_only", false),
    ("vault.id_mismatch", false),
    ("db.busy", true),
    ("db.integrity", false),
    ("db.disk_full", true),
    ("io.permission", false),
    ("io.unreadable", false),
    ("io.disk_full", true),
    ("io.legacy_encoding", false),
    ("input.invalid", false),
    ("input.too_large", false),
    ("notfound.object", false),
    ("notfound.archived", false),
    ("conflict.stale", false),
    ("conflict.edit_rights", false),
    ("conflict.state", false),
    ("conflict.identity", false),
    ("module.off", false),
    ("contract.version", false),
    ("contract.provider_off", false),
    ("op.cancelled", true),
    ("op.timeout", true),
    ("internal.bug", false),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_loi_toml() {
        let toml_src = include_str!("../../../../docs/phat-trien/hop-dong/loi.toml");
        let mut in_toml = Vec::new();
        for line in toml_src.lines() {
            if let Some(rest) = line.strip_prefix('"') {
                let (code, tail) = rest.split_once('"').unwrap();
                let retry = tail.contains("retry = true");
                in_toml.push((code.to_string(), retry));
            }
        }
        let in_code: Vec<(String, bool)> = ERROR_CODES
            .iter()
            .map(|(c, r)| (c.to_string(), *r))
            .collect();
        assert_eq!(
            in_code, in_toml,
            "common/error.rs ERROR_CODES phải khớp docs/phat-trien/hop-dong/loi.toml"
        );
    }

    #[test]
    fn retry_follows_catalog() {
        assert!(AppError::new("db.busy").retry);
        assert!(!AppError::new("conflict.stale").retry);
    }
}
