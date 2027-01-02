//! Hợp đồng đọc `wiki.v1` của Wiki (M2).

/// Các kiểu và phương thức theo hợp đồng Wiki v1.
pub mod v1 {
    use serde::{Deserialize, Serialize};
    use serde_json::Value;
    use uuid::Uuid;

    use crate::common::{UtcMs, error::AppError};

    /// ID hồ sơ cần đọc, từ 1 đến 500 ID mỗi lô.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ProfileGetRequest {
        /// Danh sách từ 1 đến 500 ID hồ sơ, có thể gồm ID đã gộp.
        pub ids: Vec<Uuid>,
    }

    /// Tham số tìm tên trong một phạm vi.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct FindByNameRequest {
        /// Phạm vi sở hữu hồ sơ cần tìm.
        pub scope_id: Uuid,
        /// Chuỗi dùng để khớp trọn tên hoặc tiêu đề.
        pub text: String,
        /// Mã ngôn ngữ để lọc tên. Trống thì xét mọi ngôn ngữ.
        pub language_tag: Option<String>,
        /// Bỏ trống dùng mặc định 20 theo `wiki.v1.toml`.
        pub limit: Option<u32>,
    }

    /// Bộ lọc và con trỏ khi liệt kê hồ sơ.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ProfilesListRequest {
        /// Phạm vi sở hữu hồ sơ cần liệt kê.
        pub scope_id: Uuid,
        /// Các mã nhãn cần lọc, nếu có.
        pub types: Option<Vec<String>>,
        /// Con trỏ trang trước trả về. Trống thì bắt đầu từ trang đầu.
        pub after: Option<String>,
        /// Bỏ trống dùng mặc định 50; tối đa 500 theo `wiki.v1.toml`.
        pub limit: Option<u32>,
    }

    /// ID hồ sơ cần tra chuyển hướng.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ResolveRequest {
        /// ID hồ sơ có thể đã được gộp vào hồ sơ khác.
        pub id: Uuid,
    }

    /// Vai trò của tên trong hợp đồng đọc Wiki.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum NameRole {
        /// Tên chính hoặc tiêu đề của hồ sơ.
        Primary,
        /// Bí danh.
        Alias,
        /// Danh hiệu.
        Title,
        /// Biệt danh.
        Nickname,
        /// Tên đã dịch.
        Translated,
    }

    /// Tên đã xác nhận của hồ sơ.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct Name {
        /// Chuỗi tên đã xác nhận.
        pub text: String,
        /// Mã ngôn ngữ của tên.
        pub language_tag: String,
        /// Vai trò của tên trong hồ sơ.
        pub role: NameRole,
    }

    /// Vòng đời hồ sơ mà hợp đồng công bố cho bên đọc.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Lifecycle {
        /// Hồ sơ đang hoạt động.
        Active,
        /// Hồ sơ đã lưu trữ.
        Archived,
    }

    /// Giới tính từ mã lựa chọn có sẵn của Wiki.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "lowercase")]
    pub enum Gender {
        /// Nam.
        Male,
        /// Nữ.
        Female,
        /// Khác.
        Other,
    }

    /// Thẻ hồ sơ sau khi đi theo chuyển hướng gộp, nếu có.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfileCard {
        /// Trống khi chưa xác định duy nhất một mã sau chuyển hướng.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub gender: Option<Gender>,
        /// ID hiện hành sau khi đi theo chuyển hướng.
        pub id: Uuid,
        /// Tiêu đề của hồ sơ hiện hành.
        pub title: String,
        /// Tóm tắt của hồ sơ, nếu có.
        pub summary: Option<String>,
        /// Các mã nhãn của hồ sơ.
        pub types: Vec<String>,
        /// Chỉ gồm tên đã xác nhận.
        pub names: Vec<Name>,
        /// Trạng thái vòng đời của hồ sơ.
        pub lifecycle: Lifecycle,
        /// ID ban đầu nếu đã đi theo chuyển hướng gộp.
        pub redirected_from: Option<Uuid>,
    }

    /// Kết quả tra lô hồ sơ, tách các ID không tìm thấy.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfileGetResult {
        /// Các hồ sơ tìm được sau khi đi theo chuyển hướng.
        pub profiles: Vec<ProfileCard>,
        /// ID yêu cầu mà bên cung cấp không tìm thấy.
        pub missing: Vec<Uuid>,
    }

    /// Kết quả khớp trọn tên, với `exact` cho biết khớp đúng dấu.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct NameMatch {
        /// ID hồ sơ có tên hoặc tiêu đề khớp.
        pub profile_id: Uuid,
        /// Tên hoặc tiêu đề gốc đã khớp với chuỗi tra.
        pub matched_text: String,
        /// Vai trò của tên khớp. Tiêu đề có vai trò chính.
        pub role: NameRole,
        /// Đúng nếu khớp cả dấu, sai nếu chỉ khớp sau khi bỏ dấu.
        pub exact: bool,
    }

    /// Hồ sơ rút gọn dùng cho danh sách phân trang.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfileListItem {
        /// ID hồ sơ trong trang.
        pub id: Uuid,
        /// Tiêu đề hồ sơ trong trang.
        pub title: String,
        /// Các mã nhãn dùng để lọc hồ sơ.
        pub types: Vec<String>,
    }

    /// Trang hồ sơ; `next` là con trỏ trang sau nếu còn dữ liệu.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct ProfilePage {
        /// Các hồ sơ thuộc trang hiện tại.
        pub items: Vec<ProfileListItem>,
        /// Con trỏ để truyền vào `after`. Trống khi đã hết dữ liệu.
        pub next: Option<String>,
    }

    /// Cổng đọc Wiki trong giao dịch do bên gọi giữ (Hợp đồng giao tiếp §6).
    ///
    /// Khi Wiki tắt, trả `contract.provider_off`. Bên đọc giữ ID và dùng tên
    /// đã lưu trong bản ghi của mình nếu có.
    pub trait WikiProvider<Tx: ?Sized> {
        /// Đọc thẻ hồ sơ theo lô, đi theo chuyển hướng gộp và gom ID thiếu vào `missing`.
        /// Bên cung cấp kiểm lô 1 đến 500 ID trước khi tra. Ngoài cận trả `input.invalid`.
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
        /// Bên cung cấp kiểm `limit` tối đa 500 trước khi tra. Vượt cận trả `input.invalid`.
        fn profiles_list(
            &self,
            tx: &Tx,
            request: ProfilesListRequest,
        ) -> Result<ProfilePage, AppError>;

        /// Đọc ID hiện hành của hồ sơ sau khi đi theo chuyển hướng gộp.
        fn resolve(&self, tx: &Tx, request: ResolveRequest) -> Result<Uuid, AppError>;

        /// Đếm neo có quyết định mới nhất là xác nhận, theo lần gắn hiện hành chưa mất.
        /// Gộp theo ID đích, xếp số giảm dần rồi ID tăng dần. Wiki tắt trả `contract.provider_off`.
        /// Doc thiếu hoặc chưa xác định phạm vi trả `notfound.object`.
        fn linked_profiles(
            &self,
            tx: &Tx,
            request: LinkedProfilesRequest,
        ) -> Result<Vec<LinkedProfile>, AppError>;

        /// Đọc mọi lượt đã đưa một lô ý vào Wiki, hồ sơ đi theo chuyển hướng gộp. Xếp theo ý, giờ
        /// đưa vào rồi ID lượt. **Không** xét công tắc Wiki: khi tắt, bên đọc vẫn cần biết ý đã
        /// được đưa vào (09 M2 §2), còn tên hồ sơ thì `profile_get` trả `contract.provider_off`.
        /// Bên cung cấp kiểm lô 1 đến 500 ID, mọi ý cùng một phạm vi. Sai trả `input.invalid`.
        /// ID không phải ý và hồ sơ đã xóa vĩnh viễn được bỏ qua.
        fn idea_adoptions(
            &self,
            tx: &Tx,
            request: IdeaAdoptionsRequest,
        ) -> Result<Vec<IdeaAdoption>, AppError>;

        /// Đọc định nghĩa trường theo lô mã trong từ điển của đúng `scope_id`, không lấy thêm từ
        /// Thư viện. Trả theo thứ tự hỏi, mã lặp trả lặp, mã không có vào `missing`. Trường và
        /// tùy chọn đang ẩn vẫn được trả. Bên ghi tự từ chối giá trị sai kiểu.
        /// Bên cung cấp kiểm lô 1 đến 200 mã trước khi tra. Ngoài cận trả `input.invalid`.
        /// Phạm vi không có trả `notfound.object`.
        fn attribute_definitions(
            &self,
            tx: &Tx,
            request: AttributeDefinitionsRequest,
        ) -> Result<AttributeDefinitionsResult, AppError>;

        /// Các mã trong lô là trường «nhiều điều cùng lúc» ở đúng `scope_id`, mỗi mã một lần, xếp
        /// theo mã. Mã không có trong từ điển thì không trả. **Không** xét công tắc Wiki: gộp hồ sơ
        /// và xét lại mốc của M7 chạy cả khi Wiki tắt mà vẫn phải theo đúng luật của trường.
        /// Bên cung cấp kiểm lô 1 đến 200 mã trước khi tra. Ngoài cận trả `input.invalid`.
        fn many_value_codes(
            &self,
            tx: &Tx,
            request: ManyValueCodesRequest,
        ) -> Result<Vec<String>, AppError>;

        /// Giá trị chung của từng cặp hồ sơ, mã trường trong lô, xếp theo ID hồ sơ rồi mã. Cặp mà
        /// hồ sơ chưa ghi trường thì không trả; trường có nhiều hàng thì lấy hàng đầu theo mục, vị
        /// trí rồi ID. Không đi theo chuyển hướng gộp. **Không** xét công tắc Wiki, như trên.
        /// Bên cung cấp kiểm lô 1 đến 500 ID và 1 đến 200 mã. Ngoài cận trả `input.invalid`.
        fn base_values(
            &self,
            tx: &Tx,
            request: BaseValuesRequest,
        ) -> Result<Vec<BaseValue>, AppError>;
    }

    /// Lô ý cần đọc, cùng một phạm vi.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct IdeaAdoptionsRequest {
        /// Từ 1 đến 500 ID ý tưởng.
        pub idea_ids: Vec<Uuid>,
    }

    /// Một lượt đã đưa ý vào hồ sơ.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct IdeaAdoption {
        /// Ý nguồn.
        pub idea_id: Uuid,
        /// ID bản ghi nguồn. Một ý có thể có nhiều lượt vào cùng hồ sơ.
        pub adoption_id: Uuid,
        /// ID hồ sơ hiện hành sau khi đi theo chuyển hướng gộp.
        pub profile_id: Uuid,
        /// Giờ đưa vào.
        pub adopted_utc_ms: UtcMs,
        /// Phần của ý đã đưa vào. Trống là cả ý.
        pub anchor: Option<AdoptionAnchor>,
    }

    /// Neo trên bản văn nội dung của ý.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AdoptionAnchor {
        /// ID neo do N3 giữ.
        pub anchor_id: Uuid,
        /// Trạng thái của lần gắn hiện hành.
        pub attachment: AnchorAttachment,
        /// Vùng chữ hiện hành. Trống khi neo đã mất chỗ.
        pub span: Option<AnchorSpan>,
    }

    /// Trạng thái gắn của neo theo DDL N3.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum AnchorAttachment {
        /// Đúng chỗ lúc tạo.
        Exact,
        /// Đã dời theo chữ.
        Relinked,
        /// Gắn lại gần đúng.
        Fuzzy,
        /// Mất chỗ.
        Lost,
    }

    /// Vùng chữ gồm biên đầu và loại trừ biên cuối.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AnchorSpan {
        /// Revision có vùng chữ này.
        pub revision_id: Uuid,
        /// Biên đầu.
        pub start: AnchorPoint,
        /// Biên cuối.
        pub end: AnchorPoint,
    }

    /// Một biên trong bản văn.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AnchorPoint {
        /// ID đoạn.
        pub paragraph_id: String,
        /// Số Unicode scalar tính từ đầu đoạn.
        pub offset: i64,
    }

    /// Doc cần đọc trong ảnh chụp dữ liệu của bên gọi.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct LinkedProfilesRequest {
        /// ID của Doc chứa neo.
        pub doc_id: Uuid,
        /// Nếu có, chỉ xét neo đang gắn vào revision này.
        pub revision_id: Option<Uuid>,
    }

    /// Một hồ sơ có ít nhất một neo đã xác nhận trong Doc.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct LinkedProfile {
        /// ID hiện hành sau khi đi theo chuyển hướng gộp.
        pub profile_id: Uuid,
        /// Số neo khác nhau có quyết định xác nhận còn hiệu lực.
        pub link_count: i64,
    }

    /// Lô mã trường cần đọc trong một phạm vi.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct AttributeDefinitionsRequest {
        /// Phạm vi giữ từ điển. Trường Dùng chung hỏi bằng phạm vi Thư viện.
        pub scope_id: Uuid,
        /// Từ 1 đến 200 mã trường.
        pub codes: Vec<String>,
    }

    /// Kiểu giá trị của trường theo `[m02.attribute]` trong danh mục.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum AttributeKind {
        /// Chữ.
        Text,
        /// Số, có thể kèm đơn vị.
        Number,
        /// Ngày.
        Date,
        /// Một trong các tùy chọn của trường.
        Option,
        /// Tham chiếu hồ sơ.
        Ref,
    }

    /// Tùy chọn của trường kiểu `option`.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AttributeOption {
        /// ID mà giá trị của trường giữ.
        pub option_id: Uuid,
        /// Tên hiện hành.
        pub label: String,
        /// Đang ẩn khỏi danh sách chọn mới.
        pub hidden: bool,
    }

    /// Định nghĩa của một trường trong phạm vi được hỏi.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AttributeDefinition {
        /// Mã trường, có hiệu lực trong đúng phạm vi.
        pub code: String,
        /// Tên hiện hành.
        pub label: String,
        /// Kiểu giá trị.
        pub kind: AttributeKind,
        /// Đơn vị, nếu có.
        pub unit: Option<String>,
        /// Xếp theo thứ tự lưu rồi ID. Trống với kiểu khác `option`.
        pub options: Vec<AttributeOption>,
        /// Trường đang ẩn.
        pub hidden: bool,
        /// Trường giữ được nhiều điều cùng lúc theo mốc. Vắng là một giá trị.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        pub many: bool,
    }

    /// Lô mã trường cần hỏi cờ «nhiều điều» trong một phạm vi.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct ManyValueCodesRequest {
        /// Phạm vi giữ từ điển.
        pub scope_id: Uuid,
        /// Từ 1 đến 200 mã trường.
        pub codes: Vec<String>,
    }

    /// Lô hồ sơ và mã trường cần đọc giá trị chung.
    #[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct BaseValuesRequest {
        /// Từ 1 đến 500 ID hồ sơ hiện hành.
        pub profile_ids: Vec<Uuid>,
        /// Từ 1 đến 200 mã trường.
        pub codes: Vec<String>,
    }

    /// Giá trị chung của một trường: ghi ở hồ sơ, không theo mốc nào.
    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
    pub struct BaseValue {
        /// Hồ sơ được hỏi.
        pub profile_id: Uuid,
        /// Mã trường.
        pub attribute_code: String,
        /// Giá trị như đã lưu.
        pub value: Value,
    }

    /// Kết quả tra lô mã trường.
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    pub struct AttributeDefinitionsResult {
        /// Các trường có trong từ điển, theo thứ tự hỏi.
        pub items: Vec<AttributeDefinition>,
        /// Các mã từ điển không có, theo thứ tự hỏi.
        pub missing: Vec<String>,
    }
}
