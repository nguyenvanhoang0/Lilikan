//! Sổ codec trao đổi. Việc bật tính năng không tham gia quyết định chụp.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use super::manifest::{ExternalEndpoint, valid_codec_name};
use crate::common::error::AppError;

/// Đích của ảnh chụp đưa cho codec trong giao dịch Workspace.
#[derive(Default)]
pub struct PackageSelection {
    pub(super) scopes: BTreeSet<Uuid>,
    pub(super) objects: BTreeSet<Uuid>,
}

impl PackageSelection {
    /// Phạm vi được mang đầy đủ dữ liệu; với nháp lẻ chỉ dùng `contains_object`.
    pub fn contains_scope(&self, id: Uuid) -> bool {
        self.scopes.contains(&id)
    }

    /// Đối tượng đã chọn hoặc được tham chiếu như một mục Dùng chung.
    pub fn contains_object(&self, id: Uuid) -> bool {
        self.objects.contains(&id)
    }
}

/// Dữ liệu codec và phần nền bắt buộc phải đi kèm.
#[derive(Default)]
pub struct ModuleRecords {
    pub records: Vec<Value>,
    pub document_ids: BTreeSet<Uuid>,
    pub asset_ids: BTreeSet<Uuid>,
    pub external_endpoints: Vec<ExternalEndpoint>,
}

/// Codec do phần sở hữu dữ liệu cung cấp, kể cả khi tính năng đang tắt.
pub trait PackageCodec: Send + Sync {
    /// Tên thư mục trao đổi, dùng chữ thường ASCII, số hoặc dấu gạch dưới.
    fn name(&self) -> &str;

    /// Chụp bản ghi và phụ thuộc trong giao dịch đọc. Trả lỗi nếu thiếu dữ liệu bắt buộc.
    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError>;

    /// Xác thực bản ghi đã biết. Trả `io.unreadable` khi bản ghi sai hợp đồng của codec.
    fn validate(&self, _record: &Value) -> Result<(), AppError> {
        Ok(())
    }
}

/// Các codec có thể ghi và đọc trong một lượt. Tên trùng hoặc sai trả lỗi khi đăng ký.
#[derive(Default)]
pub struct CodecRegistry<'a> {
    codecs: BTreeMap<String, &'a dyn PackageCodec>,
}

impl<'a> CodecRegistry<'a> {
    /// Đăng ký chính xác một codec cho tên này. Sai tên hoặc trùng trả `input.invalid`.
    pub fn register(&mut self, codec: &'a dyn PackageCodec) -> Result<(), AppError> {
        let name = codec.name();
        if !valid_codec_name(name) || self.codecs.contains_key(name) {
            return Err(AppError::new("input.invalid")
                .with_detail(format!("Invalid or duplicate codec: {name}")));
        }
        self.codecs.insert(name.to_owned(), codec);
        Ok(())
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (&str, &dyn PackageCodec)> {
        self.codecs
            .iter()
            .map(|(name, codec)| (name.as_str(), *codec))
    }

    pub(super) fn get(&self, name: &str) -> Option<&dyn PackageCodec> {
        self.codecs.get(name).copied()
    }
}
