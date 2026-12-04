//! Hợp đồng đọc `wiki.v1` của Wiki (M2).

/// Các kiểu và phương thức theo hợp đồng Wiki v1.
pub mod v1 {
    use serde::{Deserialize, Serialize};
    use uuid::Uuid;

    use crate::common::error::AppError;

    /// ID hồ sơ cần đọc, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ProfileGetRequest {
        pub ids: Vec<Uuid>,
    }

    /// Tham số tìm tên trong một phạm vi.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FindByNameRequest {
        pub scope_id: Uuid,
        pub text: String,
        pub language_tag: Option<String>,
        /// Bỏ trống dùng mặc định 20 theo `wiki.v1.toml`.
        pub limit: Option<u32>,
    }

    /// Bộ lọc và con trỏ khi liệt kê hồ sơ.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ProfilesListRequest {
        pub scope_id: Uuid,
        pub types: Option<Vec<String>>,
        pub after: Option<String>,
        /// Bỏ trống dùng mặc định 50; tối đa 500 theo `wiki.v1.toml`.
        pub limit: Option<u32>,
    }

    /// ID hồ sơ cần tra chuyển hướng.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ResolveRequest {
        pub id: Uuid,
    }

    /// Vai trò của tên trong hợp đồng đọc Wiki.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum NameRole {
        Primary,
        Alias,
        Title,
        Nickname,
        Translated,
    }

    /// Tên đã xác nhận của hồ sơ.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Name {
        pub text: String,
        pub language_tag: String,
        pub role: NameRole,
    }

    /// Vòng đời hồ sơ mà hợp đồng công bố cho bên đọc.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Lifecycle {
        Active,
        Archived,
    }

    /// Thẻ hồ sơ sau khi đi theo chuyển hướng gộp, nếu có.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfileCard {
        pub id: Uuid,
        pub title: String,
        pub summary: Option<String>,
        pub types: Vec<String>,
        pub names: Vec<Name>,
        pub lifecycle: Lifecycle,
        pub redirected_from: Option<Uuid>,
    }

    /// Kết quả tra lô hồ sơ, tách các ID không tìm thấy.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfileGetResult {
        pub profiles: Vec<ProfileCard>,
        pub missing: Vec<Uuid>,
    }

    /// Kết quả khớp trọn tên, với `exact` cho biết khớp đúng dấu.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct NameMatch {
        pub profile_id: Uuid,
        pub matched_text: String,
        pub role: NameRole,
        pub exact: bool,
    }

    /// Hồ sơ rút gọn dùng cho danh sách phân trang.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfileListItem {
        pub id: Uuid,
        pub title: String,
        pub types: Vec<String>,
    }

    /// Trang hồ sơ; `next` là con trỏ trang sau nếu còn dữ liệu.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfilePage {
        pub items: Vec<ProfileListItem>,
        pub next: Option<String>,
    }

    /// Cổng đọc Wiki trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi Wiki tắt, trả `contract.provider_off`. Bên đọc giữ ID và dùng tên
    /// đã lưu trong bản ghi của mình nếu có.
    pub trait WikiProvider<Tx: ?Sized> {
        /// Đọc thẻ hồ sơ theo lô, đi theo chuyển hướng gộp và gom ID thiếu vào `missing`.
        fn profile_get(
            &self,
            tx: &Tx,
            request: ProfileGetRequest,
        ) -> Result<ProfileGetResult, AppError>;

        /// Khớp trọn chuỗi bằng bộ bỏ dấu v1, chỉ xét tên đã xác nhận và tiêu đề hồ sơ.
        fn find_by_name(
            &self,
            tx: &Tx,
            request: FindByNameRequest,
        ) -> Result<Vec<NameMatch>, AppError>;

        /// Liệt kê hồ sơ theo phạm vi và nhãn, phân trang bằng con trỏ.
        fn profiles_list(
            &self,
            tx: &Tx,
            request: ProfilesListRequest,
        ) -> Result<ProfilePage, AppError>;

        /// Đọc ID hiện hành của hồ sơ sau khi đi theo chuyển hướng gộp.
        fn resolve(&self, tx: &Tx, request: ResolveRequest) -> Result<Uuid, AppError>;
    }
}
