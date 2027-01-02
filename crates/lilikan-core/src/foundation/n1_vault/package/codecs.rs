//! Sổ codec trao đổi. Việc bật tính năng không tham gia quyết định chụp.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use super::super::import::{
    ImportChoices, ImportCompareContext, ImportComparison, ImportConflict, ImportParent,
};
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
    /// Đường chứa (rỗng cho gốc), tên trường neo, lần gắn và Doc trong cùng phần tử.
    /// Bộ thiếu hoặc trái nguồn làm gói bị từ chối với `io.unreadable`.
    fn anchor_bindings(
        &self,
        _record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        &[]
    }

    /// Tên thư mục trao đổi, dùng chữ thường ASCII, số hoặc dấu gạch dưới.
    fn name(&self) -> &str;

    /// Chụp bản ghi và phụ thuộc trong giao dịch đọc. Trả lỗi nếu thiếu dữ liệu bắt buộc.
    fn capture(
        &self,
        workspace: &Connection,
        selection: &PackageSelection,
    ) -> Result<ModuleRecords, AppError>;

    /// Trả tên trường UUID và loại cha như `RestoreCodec::import_parent`.
    /// Chỉ khai cho con của đối tượng mô-đun cần dòng sổ trong gói.
    fn capture_parent(&self, _record: &Value) -> Option<(&'static str, &'static str)> {
        None
    }

    /// Các đường dẫn tham chiếu và kiểu đích. Dùng dấu chấm cho đối tượng lồng,
    /// `[]` cho từng phần tử mảng, ví dụ `revisions[].doc_id`.
    /// Lá có giá trị phải trỏ đến bản ghi đúng loại trong gói, sai trả `io.unreadable`.
    fn reference_targets(&self, _record: &Value) -> &'static [(&'static str, &'static str)] {
        &[]
    }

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

/// Đầu mút ngoài gói khai tường minh trong bản ghi mô-đun đã kiểm.
pub struct ExternalObject {
    pub id: Uuid,
    pub kind: String,
    pub owner_scope_id: Option<Uuid>,
    pub purged: bool,
}

/// Codec trả lời một bản ghi có lấy được bản gói không.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IncomingSupport {
    Allowed,
    /// Codec chưa cài đường thay cho loại này.
    Unsupported,
    /// Riêng bản ghi này không lấy được: khóa lý do cho màn nhập, chi tiết để chẩn đoán.
    Blocked {
        reason_key: &'static str,
        detail: String,
    },
}

impl IncomingSupport {
    /// Lấy được khi loại bản ghi thuộc phần codec đã cài.
    pub fn for_kind(supported: bool) -> Self {
        if supported {
            Self::Allowed
        } else {
            Self::Unsupported
        }
    }
}

/// Codec nạp lại do phần sở hữu cung cấp. Dùng chung giao dịch dựng kho.
pub trait RestoreCodec: Send + Sync {
    /// Tên và hai mốc sửa của mục. Chỉ đọc kho, truyền lỗi SQLite cho bên gọi.
    fn preview_metadata(
        &self,
        _db: &Connection,
        _record: &Value,
    ) -> Result<crate::foundation::n1_vault::import::ImportMetadata, AppError> {
        Ok(Default::default())
    }
    /// Bản dịch và bản gốc mà bản ghi đang nối, theo ID nguồn. Trống khi bản ghi không nối hai Doc
    /// hoặc liên kết đã hết hiệu lực. Xem trước dùng để báo hai bên đang cùng ngôn ngữ.
    fn language_pair(&self, _record: &Value) -> Option<(Uuid, Uuid)> {
        None
    }

    /// Bản ghi này lấy được bản gói không. `group` là mọi bản ghi cùng codec trong gói;
    /// cả hai theo ID nguồn. Chỉ đọc. Xem trước dùng để mờ lựa chọn, đường nhập gọi lại
    /// trước lô đầu nên kết quả chỉ phụ thuộc kho và gói. Lỗi đọc kho truyền nguyên.
    fn supports_incoming(
        &self,
        _db: &Connection,
        _record: &Value,
        _group: &[Value],
    ) -> Result<IncomingSupport, AppError> {
        Ok(IncomingSupport::Unsupported)
    }

    /// Mục (loại, ID) mà một bản ghi sắp nạp cần ở bản gói, trong khi lựa chọn không đem mục đó
    /// vào và ở máy cũng thiếu phần cần. `records` là các bản ghi của codec này sẽ được nạp,
    /// đã ánh xạ sang ID đích; `choices` biết quyết định của mọi mục, kể cả của codec khác.
    /// Chỉ đọc. N1 gọi trước lô đầu, gọi lại khi chạy tiếp, và trả `conflict.state`.
    fn missing_choice(
        &self,
        _db: &Connection,
        _records: &[Value],
        _choices: &ImportChoices,
    ) -> Result<Option<(&'static str, Uuid)>, AppError> {
        Ok(None)
    }

    /// Bật để N1 hỏi `refused_target` cho các đích của bản ghi chọn Lấy, theo
    /// `reference_targets`.
    fn asks_target_owners(&self) -> bool {
        false
    }

    /// Đích đầu tiên thuộc loại này mà kho không còn nhận tham chiếu mới, ví dụ hồ sơ đã gộp.
    /// Chỉ codec chủ của loại đó trả lời, kể cả khi tính năng của nó đang tắt.
    fn refused_target(
        &self,
        _db: &Connection,
        _kind: &str,
        _ids: &BTreeSet<Uuid>,
    ) -> Result<Option<Uuid>, AppError> {
        Ok(None)
    }

    /// Đường chứa (rỗng cho gốc), tên trường neo, lần gắn và Doc trong cùng phần tử.
    /// Bộ thiếu hoặc trái nguồn làm gói bị từ chối với `io.unreadable`.
    fn anchor_bindings(
        &self,
        _record: &Value,
    ) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
        &[]
    }

    fn name(&self) -> &str;

    /// Các đường dẫn tham chiếu và kiểu đích. Dùng dấu chấm cho đối tượng lồng,
    /// `[]` cho từng phần tử mảng, ví dụ `revisions[].doc_id`.
    /// Lá có giá trị phải trỏ đến bản ghi đúng loại trong gói, sai trả `io.unreadable`.
    fn reference_targets(&self, _record: &Value) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// Khóa lý do chặn Sao chép cha. Có khóa mà thiếu cha hợp lệ thì trả io.unreadable.
    fn parent_copy_block_reason(&self, _record: &Value) -> Option<&'static str> {
        None
    }

    /// Đường dẫn và loại đích chỉ đổi khi có bản sao cùng loại, không buộc có trong gói.
    fn optional_reference_targets(
        &self,
        _record: &Value,
    ) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// Đường dẫn tới ID các Doc mà bản ghi sở hữu, cùng cú pháp với `reference_targets`.
    /// Bản ghi được Sao chép thì N1 chép các Doc này trong cùng lượt, kể cả khi Doc đang
    /// chọn Giữ, để hai bản ghi không trỏ chung một Doc. Đường dẫn vẫn phải khai ở
    /// `reference_targets` với loại `doc` để ID trong bản sao đổi theo.
    fn owned_documents(&self, _record: &Value) -> &'static [&'static str] {
        &[]
    }

    /// Tên trường chứa UUID cha và loại của cha trong sổ đối tượng.
    /// Chỉ khai cho bản ghi con không có dòng sổ riêng.
    fn import_parent(&self, _record: &Value) -> Option<(&'static str, &'static str)> {
        None
    }

    /// Kiểm sự hiện diện của con theo khóa đích, độc lập với nội dung.
    /// Chỉ Some(false) xác nhận vắng. None giữ đường so bình thường khi
    /// codec không xác định được. Lỗi đọc kho truyền nguyên cho bên gọi.
    fn import_child_present(
        &self,
        _db: &Connection,
        _record: &Value,
    ) -> Result<Option<bool>, AppError> {
        Ok(None)
    }

    /// Bản ghi độc lập không có dòng ở sổ `objects` (ví dụ nhật ký gộp) đã có sẵn ở máy chưa, theo
    /// ID đích. `Some(true)` thì N1 ghi «dùng lại» và không nạp; `None` là không biết, N1 nạp và
    /// codec tự bỏ phần trùng bằng `skip_record`. Chỉ đọc. Lỗi đọc kho truyền nguyên.
    fn already_stored(&self, _db: &Connection, _record: &Value) -> Result<Option<bool>, AppError> {
        Ok(None)
    }

    /// Các cha trong `parents` (ID và loại) mà máy có bản ghi con của codec này còn gói thì không.
    /// `records` là mọi bản ghi của codec trong gói, rỗng khi gói không mang mô-đun. N1 chỉ hỏi cho
    /// cha giữ nguyên ID. Chỉ đọc; dùng lúc xem trước và trước lô đầu. Phần không bao giờ bỏ theo
    /// cha thì không kể.
    fn extra_children(
        &self,
        _db: &Connection,
        _parents: &BTreeMap<Uuid, &str>,
        _records: &[Value],
    ) -> Result<BTreeSet<ImportParent>, AppError> {
        Ok(BTreeSet::new())
    }

    /// Bỏ đúng các con mà `extra_children` nói tới, cho những cha được Lấy. Gọi sau mọi lô mô-đun,
    /// kể cả khi gói không có bản ghi nào của codec. Trả các cha thật sự đã đổi.
    fn drop_extra_children(
        &self,
        _workspace: &rusqlite::Transaction<'_>,
        _parents: &BTreeMap<Uuid, &str>,
        _records: &[Value],
    ) -> Result<BTreeSet<ImportParent>, AppError> {
        Ok(BTreeSet::new())
    }

    /// Tên ở máy của một mục thuộc mô-đun, để kể lại mục chưa xử lý. `None` khi loại không thuộc
    /// codec này hoặc kho không có mục đó. Chỉ đọc.
    fn item_title(
        &self,
        _db: &Connection,
        _kind: &str,
        _id: Uuid,
    ) -> Result<Option<String>, AppError> {
        Ok(None)
    }

    /// Cho `skip_record` một bản ghi con loại này cả khi cha là mới hay bản sao. Chỉ khai khi
    /// thiếu nó vẫn là một kết quả đúng, vì cha mới thường mang đủ mọi thứ con cần.
    fn may_skip_child(&self, _kind: &str) -> bool {
        false
    }

    /// Các cặp (trường Doc, trường mốc) trỏ tới lịch sử của một Doc khác, ví dụ mốc nguồn của bản dịch. Bản
    /// ghi được nạp mà kho thiếu mốc, vì Doc kia đang giữ bản máy hay chỉ nhận chữ, thì N1 nạp riêng mốc đó
    /// vào lịch sử của Doc kia, không đổi bản đang viết (P-G90). Kho đã có mốc cùng chữ thì trường trỏ mốc ấy.
    fn reference_revisions(&self, _record: &Value) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// Cặp tên trường phiên bản làm việc và ngữ cảnh của Doc cha.
    /// Chỉ khai tham chiếu phải đi theo đầu Doc đã nhận ở kho đích. Các tham chiếu
    /// lịch sử hay nguồn độc lập tiếp tục dùng ánh xạ theo loại đã khai.
    fn import_working_version(&self, _record: &Value) -> Option<(&'static str, &'static str)> {
        None
    }

    /// Kiểm bản ghi trước khi tạo vùng tạm. Dữ liệu thiếu hoặc sai trả `io.unreadable`.
    fn validate(&self, record: &Value) -> Result<(), AppError>;

    /// Liệt kê đầu mút ngoài gói cần dòng giữ chỗ. Dữ liệu sai trả `io.unreadable`.
    fn external_objects(&self, _record: &Value) -> Result<Vec<ExternalObject>, AppError> {
        Ok(Vec::new())
    }

    /// Đích (loại, ID) phải có bản ghi cùng loại trong gói mà `reference_targets` không
    /// khai được, vì loại đích nằm trong từng dòng. Đích đã khai ở `external_objects` thì
    /// không trả. N1 kiểm trước khi ghi bất kỳ dòng nào, thiếu thì trả `io.unreadable`.
    fn required_targets(&self, _record: &Value) -> Result<Vec<(String, Uuid)>, AppError> {
        Ok(Vec::new())
    }

    /// Khóa biên nhận của bước `load_links` khi nhập. Không khai thì N1 không gọi bước đó
    /// ở đường nhập.
    fn links_receipt_key(&self) -> Option<&'static str> {
        None
    }

    /// Nạp liên kết sang mô-đun khác, sau khi mọi mô-đun của gói đã nạp. Dùng cho khóa ngoại
    /// tới đối tượng của mô-đun có thể nạp sau. `load` và `load_import` không ghi phần này.
    /// Khi nhập chỉ nhận bản ghi đã được nhận trong việc này, kể cả ở lượt bị ngắt trước đó;
    /// phục hồi nhận mọi bản ghi và không có ngữ cảnh. Liên kết đã có thì bỏ qua, trừ bản ghi
    /// chọn Lấy bản gói (`takes_incoming` theo ID đích): liên kết của nó được sửa theo gói.
    /// Tự hậu kiểm rồi trả số liên kết đã đổi: thêm, sửa, gỡ đều tính. Số 0 nghĩa là kho
    /// không đổi, N1 không ghi biên nhận.
    fn load_links(
        &self,
        _workspace: &rusqlite::Transaction<'_>,
        _records: &[Value],
        _context: Option<&crate::foundation::n1_vault::import::ImportLoadContext>,
    ) -> Result<usize, AppError> {
        Ok(0)
    }

    /// Kiểm chỉ đọc nhóm gốc trước ánh xạ khi xem trước và trước lô ghi đầu.
    /// Trả đủ các trường lệch kiểu. Lỗi đọc kho truyền nguyên cho bên gọi.
    fn check_conflicts(
        &self,
        _workspace: &Connection,
        _records: &[Value],
    ) -> Result<Vec<ImportConflict>, AppError> {
        Ok(Vec::new())
    }

    /// Đối tượng và mã trường của nó mà bản ghi này đang dùng, khi định nghĩa trường thuộc codec khác.
    fn used_field(&self, _record: &Value) -> Option<(Uuid, String)> {
        None
    }

    /// Như `check_conflicts`, biết thêm các trường mà bản ghi của codec khác trong gói đang dùng.
    /// Trường lệch kiểu không ai dùng thì không phải xung đột.
    fn check_import_conflicts(
        &self,
        workspace: &Connection,
        records: &[Value],
        _used: &BTreeSet<(Uuid, String)>,
    ) -> Result<Vec<crate::foundation::n1_vault::import::ImportConflict>, AppError> {
        self.check_conflicts(workspace, records)
    }

    /// Nạp dữ liệu đã kiểm, giữ nguyên ID và thời điểm trong gói.
    fn load(
        &self,
        workspace: &rusqlite::Transaction<'_>,
        records: &[Value],
    ) -> Result<(), AppError>;

    /// Nạp một nhóm khi nhập, kèm các cha có nhóm cũ cần thay trong cùng giao dịch.
    /// Codec không cần hòa giải theo cha tiếp tục dùng cách nạp thông thường.
    fn load_import(
        &self,
        workspace: &rusqlite::Transaction<'_>,
        records: &[Value],
        _context: &crate::foundation::n1_vault::import::ImportLoadContext,
    ) -> Result<(), AppError> {
        self.load(workspace, records)
    }

    /// Nạp cả lô đã ánh xạ trong cùng giao dịch, thay tại chỗ đúng các ID độc lập
    /// trong `replacements`. Ngữ cảnh con vẫn chỉ quyết định nhóm con cần thay.
    /// Codec chưa hỗ trợ trả `conflict.state` trước khi ghi bất kỳ dòng nào.
    fn load_import_with_replacements(
        &self,
        _workspace: &rusqlite::Transaction<'_>,
        _records: &[Value],
        _replacements: &BTreeSet<Uuid>,
        _context: &crate::foundation::n1_vault::import::ImportLoadContext,
    ) -> Result<(), AppError> {
        Err(AppError::new("conflict.state").with_detail("Codec cannot replace existing records"))
    }

    /// So bản ghi đã ánh xạ với kho trước khi ghi. Truyền nguyên lỗi đọc kho.
    /// Mặc định giữ quy ước cũ, chỉ io.unreadable của verify biểu thị khác.
    fn matches_existing(
        &self,
        db: &Connection,
        record: &Value,
    ) -> Result<ImportComparison, AppError> {
        match self.verify(db, std::slice::from_ref(record)) {
            Ok(()) => Ok(ImportComparison::Same),
            Err(error) if error.code == "io.unreadable" => Ok(ImportComparison::LegacyDifference),
            Err(error) => Err(error),
        }
    }

    /// So bản ghi đã ánh xạ với kho trước khi ghi cùng ngữ cảnh các Doc giữ bản máy.
    /// Mặc định gọi `matches_existing` để codec không khai gì thêm giữ nguyên hành vi.
    fn matches_existing_import(
        &self,
        db: &Connection,
        record: &Value,
        _context: &ImportCompareContext,
    ) -> Result<ImportComparison, AppError> {
        self.matches_existing(db, record)
    }

    /// Đọc lại dữ liệu đã nạp. Sai dấu vết hoặc thiếu trường bắt buộc trả `io.unreadable`.
    fn verify(&self, workspace: &Connection, records: &[Value]) -> Result<(), AppError>;

    /// Hậu kiểm trong cùng giao dịch nhập, với ánh xạ đã dùng lúc nạp.
    /// Mặc định giữ cách kiểm và mã lỗi của phục hồi.
    fn verify_import(
        &self,
        workspace: &Connection,
        records: &[Value],
        _context: &crate::foundation::n1_vault::import::ImportLoadContext,
    ) -> Result<(), AppError> {
        self.verify(workspace, records)
    }

    /// Các ID không có dòng sổ mà bản ghi của codec khác dùng làm giá trị, nay ứng với ID khác ở
    /// kho, ví dụ lựa chọn cùng tên. `records` và khóa kết quả theo ID trong gói, `target` đổi ID
    /// có dòng sổ sang kho đích. Chỉ đọc; dùng để so trước khi ghi, còn lúc nạp codec báo qua
    /// `ImportLoadContext::map_value_id`.
    fn local_value_ids(
        &self,
        _db: &Connection,
        _records: &[Value],
        _target: &dyn Fn(Uuid) -> Uuid,
    ) -> Result<BTreeMap<Uuid, Uuid>, AppError> {
        Ok(BTreeMap::new())
    }

    /// Đổi các ID như trên nằm trong giá trị của `data`: một bản ghi, hoặc phần nhật ký gộp do
    /// codec này ghi. `ids` trả ID mới, chỉ cho ID đã đổi.
    fn remap_values(
        &self,
        _data: &mut Value,
        _ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<(), AppError> {
        Ok(())
    }

    /// Đổi ID trong phần nhật ký gộp hồ sơ mà chính codec này ghi. `ids` trả ID mới,
    /// chỉ cho ID đã đổi trong lượt nhập. `None` nghĩa là phần này không đi theo bản sao.
    /// Gọi lại ở lượt hậu kiểm nên cùng đầu vào phải cho cùng kết quả.
    fn remap_merge_part(
        &self,
        _log: &Value,
        _ids: &dyn Fn(Uuid) -> Option<Uuid>,
    ) -> Result<Option<Value>, AppError> {
        Ok(None)
    }
}

/// Các trình đọc và nạp đã được bên hợp thành ghép vào ca dựng kho.
#[derive(Default)]
pub struct RestoreCodecRegistry<'a> {
    codecs: BTreeMap<String, &'a dyn RestoreCodec>,
}

impl<'a> RestoreCodecRegistry<'a> {
    /// Đăng ký một codec. Tên sai hoặc trùng trả `input.invalid`.
    pub fn register(&mut self, codec: &'a dyn RestoreCodec) -> Result<(), AppError> {
        let name = codec.name();
        if !valid_codec_name(name) || self.codecs.contains_key(name) {
            return Err(AppError::new("input.invalid")
                .with_detail(format!("Invalid or duplicate codec: {name}")));
        }
        self.codecs.insert(name.to_owned(), codec);
        Ok(())
    }

    pub(in crate::foundation::n1_vault) fn get(&self, name: &str) -> Option<&dyn RestoreCodec> {
        self.codecs.get(name).copied()
    }

    pub(in crate::foundation::n1_vault) fn iter(&self) -> impl Iterator<Item = &dyn RestoreCodec> {
        self.codecs.values().copied()
    }

    /// Kiểm mọi đích ở `required_targets` có bản ghi trong gói. Gọi trước khi ghi: đường nhập
    /// chốt riêng từng lô nên phát hiện muộn sẽ để lại một phần dữ liệu trong kho.
    pub(in crate::foundation::n1_vault) fn check_required_targets(
        &self,
        core: &[Value],
        modules: &BTreeMap<String, Vec<Value>>,
    ) -> Result<(), AppError> {
        let mut required = Vec::new();
        for (name, records) in modules {
            let Some(codec) = self.get(name) else {
                continue;
            };
            for record in records {
                required.extend(codec.required_targets(record)?);
            }
        }
        if required.is_empty() {
            return Ok(());
        }
        let present: BTreeSet<(&str, Uuid)> = core
            .iter()
            .chain(modules.values().flatten())
            .filter_map(|record| {
                let id = Uuid::parse_str(record["id"].as_str()?).ok()?;
                Some((record["kind"].as_str()?, id))
            })
            .collect();
        for (kind, id) in &required {
            if !present.contains(&(kind.as_str(), *id)) {
                return Err(AppError::new("io.unreadable").with_detail(format!(
                    "Missing required target in the package: {kind} {id}"
                )));
            }
        }
        Ok(())
    }
}
