//! Lựa chọn của mọi mục trong lượt nhập, để codec xét chéo trước lô đầu (P-A89).

use std::collections::BTreeSet;

use uuid::Uuid;

/// Theo loại và ID nguồn: bản ghi mô-đun nào sẽ có trong kho đúng như gói.
#[derive(Default)]
pub struct ImportChoices<'a> {
    pub(super) from_package: BTreeSet<(&'a str, Uuid)>,
}

impl ImportChoices<'_> {
    /// Mục này vào kho theo bản gói: mới, Lấy hoặc Sao chép. Không thì kho giữ bản đang có,
    /// kể cả khi kho chưa có hay đã xóa hẳn mục đó.
    pub fn takes_package(&self, kind: &str, id: Uuid) -> bool {
        self.from_package.contains(&(kind, id))
    }
}
