//! N1 · Kiểm và xem trước gói nhập vào kho hiện có.

mod apply;
pub(super) mod archive;
pub(super) mod directory;
mod discovery;
mod foreign;
mod items;
pub(super) mod legacy;
pub use items::{
    ImportCopyBlock, ImportItem, ImportKindCount, ImportLeftover, ImportMetadata, ImportStory,
};
pub use parents::Parent as ImportParent;
pub(super) mod limits;
mod parents;
mod preview;
mod reconcile;
mod records;
pub(super) mod reference_path;
mod reference_revision;
mod resume;
mod staging;

pub use super::object_registry::ImportLocalState;
pub use apply::{
    ImportDecision, ImportRequest, ImportResult, UnsourcedTranslation, vault_import,
    vault_import_with_anchors, vault_import_with_cancel,
};
pub use discovery::{FoundPackage, FoundPackages, discover_packages};
pub(crate) use reference_revision::REFERENCE_ONLY;
pub use staging::{StagedImport, stage_import_package, stage_import_package_with_cancel};

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::atomic::AtomicBool,
};

use uuid::Uuid;

use self::limits::Limits;
use super::{
    package::{CodecRegistry, ExternalEndpoint, PackageScope, RestoreCodecRegistry},
    storage::Vault,
};
use crate::common::error::AppError;

/// Xung đột cấp trường không có UUID để ghép vào `ImportMatch`.
#[derive(Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct ImportConflict {
    /// Mô-đun sở hữu trường.
    pub module: String,
    /// Mã trường trong gói nguồn.
    pub field_code: String,
    /// Tên trường ở máy, để tác giả nhận ra trường cần sửa.
    pub field_label: String,
    /// Kiểu giá trị ở máy.
    pub local_kind: String,
    /// Kiểu giá trị ở gói.
    pub incoming_kind: String,
    /// Khóa nguyên nhân để bên gọi chọn lời báo.
    pub reason_key: String,
}

/// Một lựa chọn Sao chép bị giới hạn bởi codec hoặc thiếu gốc Lưu trữ.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ImportCopyRestriction {
    /// ID nguồn được chọn.
    pub source_id: Uuid,
    /// Loại cha trong sổ.
    pub parent_kind: String,
    /// ID cha nguồn do codec khai hoặc ID gốc của lượt Lưu trữ.
    pub parent_id: Uuid,
    /// Khóa lý do của codec hoặc `conflict.state` khi thiếu gốc Lưu trữ.
    pub reason_key: String,
}

/// Báo cáo gói đã kiểm, đối chiếu theo một giao dịch đọc của kho hiện có.
#[derive(Debug)]
pub struct ImportPreview {
    /// Tên Truyện nếu xuất riêng một Truyện.
    pub story_title: Option<String>,
    /// Giờ tạo gói.
    pub package_utc_ms: i64,
    /// Mục chưa có ở kho.
    pub new_count: usize,
    /// Mục dùng lại được.
    pub same_count: usize,
    /// Số mục theo loại; cộng lại bằng `new_count`, `same_count` và `items`.
    pub kind_counts: Vec<ImportKindCount>,
    /// Mục khác nhau hoặc xung đột định danh.
    pub items: Vec<ImportItem>,
    /// Mục giống hệt nhưng phải chọn nếu một mục trong `items`, hay một mục khác ở đây, được
    /// Sao chép (`ImportItem::pulled_by`). Đã đếm trong `same_count`.
    pub pulled_items: Vec<ImportItem>,
    /// Vì sao không chép được cả Truyện của gói; trống khi chép được hoặc gói không phải một Truyện.
    pub story_copy_blocked: Option<ImportCopyBlock>,
    /// Gói cả Thư viện của kho khác: xem được nhưng `vault_import` luôn từ chối.
    pub other_library: bool,
    /// Giới hạn theo lựa chọn, kể cả đối tượng chưa có tại kho.
    pub copy_restrictions: Vec<ImportCopyRestriction>,
    /// Mọi trường xung đột, theo nhóm mô-đun.
    pub conflicts: Vec<ImportConflict>,
    pub scope: PackageScope,
    pub snapshot_commit_seq: i64,
    pub missing_endpoints: Vec<ExternalEndpoint>,
    pub matches: Vec<ImportMatch>,
    /// Bản ghi đi theo cha trong gói, kể cả khi cha chưa có ở đích.
    pub child_groups: Vec<ImportChildGroup>,
    pub unsupported_codecs: Vec<String>,
}

/// Nhóm bản ghi dùng chung quyết định của một đối tượng cha.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportChildGroup {
    /// Loại của cha trong sổ đối tượng.
    pub kind: String,
    /// ID nguồn của cha.
    pub id: Uuid,
    /// Bản ghi con theo thứ tự lô nguồn.
    pub children: Vec<ImportChild>,
}

/// Định danh nguồn của bản ghi con trong lô codec.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportChild {
    /// Codec sở hữu lô.
    pub module: String,
    /// Loại bản ghi nguồn.
    pub kind: String,
    /// ID nguồn của bản ghi.
    pub id: Uuid,
}

/// Kết quả đối chiếu bản ghi với kho trước khi nhập.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImportComparison {
    /// Được dùng lại.
    Same,
    /// Cần quyết định trước lô ghi đầu.
    Different,
    /// Codec cũ báo lệch qua hậu kiểm, giữ cách báo trong biên nhận cho bản độc lập.
    LegacyDifference,
}

/// Các bản ghi mô-đun sắp được nạp từ gói, sau khi xét quyết định của mọi mục.
#[derive(Default)]
pub struct ImportChoices {
    loads: BTreeSet<(String, Uuid)>,
}

impl ImportChoices {
    /// Bản ghi loại này, theo ID đích, sẽ vào kho theo bản gói. Trả sai khi mục giữ bản máy,
    /// giống hệt nên dùng lại, chưa quyết định, hoặc đã xong ở lô trước.
    pub fn loads(&self, kind: &str, id: Uuid) -> bool {
        self.loads.contains(&(kind.to_owned(), id))
    }
}

/// Cha hiện có đã được chọn lấy bản trong gói cho lô codec này.
#[derive(Default)]
pub struct ImportLoadContext<'a> {
    module_records: Vec<serde_json::Value>,
    package_chapters: BTreeSet<Uuid>,
    kept_docs: std::sync::Arc<BTreeSet<Uuid>>,
    take_incoming: BTreeSet<Uuid>,
    copy_sources: BTreeMap<Uuid, Uuid>,
    copy_origins: BTreeMap<Uuid, Uuid>,
    // Trống ở bộ thử dựng ngữ cảnh rời: khi đó không có gì đổi ID.
    remapped: Option<Remapped<'a>>,
    skipped: RefCell<BTreeSet<(String, Uuid)>>,
    value_ids: RefCell<BTreeMap<Uuid, Uuid>>,
}

/// Ánh xạ ID của cả lượt cùng các codec có thể nhận phần nhật ký của mình.
struct Remapped<'a> {
    plan: &'a reconcile::Reconciliation<'a>,
    codecs: &'a RestoreCodecRegistry<'a>,
}

impl ImportLoadContext<'_> {
    /// Toàn bộ bản ghi của codec hiện tại sau ánh xạ, kể cả hàng được giữ ở máy.
    pub fn module_records(&self) -> &[serde_json::Value] {
        &self.module_records
    }
    /// Kiểm Chương có trong gói theo ID đích, độc lập với lựa chọn nhập.
    pub fn contains_chapter(&self, id: Uuid) -> bool {
        self.package_chapters.contains(&id)
    }
    /// Đúng khi N1 giữ đầu khác gói theo lựa chọn Giữ của Doc hoặc Chương.
    /// Tra theo ID đích codec nhận được. Dùng lại đầu giống hệt trả sai.
    pub fn keeps_local_doc(&self, doc: Uuid) -> bool {
        self.kept_docs.contains(&doc)
    }
    /// Đúng khi lượt này đã gắn neo của gói vào bản vừa nhận; số lần gắn trong bản ghi đã đổi theo.
    pub fn places_anchor(&self, anchor: Uuid) -> bool {
        self.remapped
            .as_ref()
            .is_some_and(|map| map.plan.bindings.is_placed(anchor))
    }

    /// ID nguồn của bản ghi được chọn Sao chép trực tiếp trong lô này.
    pub fn copy_source_id(&self, target: Uuid) -> Option<Uuid> {
        self.copy_sources.get(&target).copied()
    }

    /// ID nguồn của bản ghi không có cha được chép riêng hoặc theo Truyện,
    /// kể cả phạm vi sở hữu được chép. Tra theo ID đích của lô nhập.
    pub fn copy_origin(&self, target: Uuid) -> Option<Uuid> {
        self.copy_origins.get(&target).copied()
    }

    /// ID ở kho đích của một đối tượng trong gói, chỉ khi ID đã đổi trong lượt này.
    /// Dùng cho tham chiếu lồng mà codec chỉ được đổi ở chính bản sao: khai qua
    /// `optional_reference_targets` thì bản ghi không được chép cũng đổi theo.
    pub fn remapped_id(&self, kind: &str, source: Uuid) -> Option<Uuid> {
        self.remapped.as_ref()?.plan.remapped_id(kind, source)
    }

    /// Đổi ID trong phần nhật ký gộp do codec tên `part` sở hữu. `None` nghĩa là phần
    /// đó không đi theo bản sao, kể cả khi lượt này không có codec mang tên ấy.
    /// Gọi được ở cả `load_import` lẫn `verify_import`. Truyền nguyên lỗi của codec.
    pub fn remap_merge_part(
        &self,
        part: &str,
        log: &serde_json::Value,
    ) -> Result<Option<serde_json::Value>, AppError> {
        let Some(Remapped { plan, codecs }) = &self.remapped else {
            return Ok(None);
        };
        match codecs.get(part) {
            Some(codec) => codec.remap_merge_part(log, &|id| plan.remapped_any(id)),
            None => Ok(None),
        }
    }

    /// Đánh dấu bản ghi được đưa vào `load_import` mà codec quyết định không nạp, theo loại và ID
    /// đích. N1 ghi `keep_local` vào biên nhận từng mục và không đưa nó vào hậu kiểm. Bản ghi con
    /// chỉ được đánh dấu khi cha đang được Lấy (`takes_incoming`) hoặc codec cho loại đó
    /// (`RestoreCodec::may_skip_child`), còn lại cả lô bị từ chối.
    pub fn skip_record(&self, kind: &str, id: Uuid) {
        self.skipped.borrow_mut().insert((kind.to_owned(), id));
    }

    /// Báo một ID dùng làm giá trị ở codec khác đã vào kho bằng ID nào. N1 giữ bảng này cùng biên
    /// nhận của lô, nên các codec nạp sau vẫn đổi đúng khi lượt nhập bị ngắt rồi chạy tiếp.
    pub fn map_value_id(&self, source: Uuid, target: Uuid) {
        self.value_ids.borrow_mut().insert(source, target);
    }

    /// ID ở kho của một ID đã báo ở `map_value_id`, hoặc chính nó khi không đổi.
    pub fn value_id(&self, source: Uuid) -> Uuid {
        self.value_ids
            .borrow()
            .get(&source)
            .copied()
            .unwrap_or(source)
    }

    /// Đổi các ID đã báo ở `map_value_id` trong phần nhật ký gộp do codec tên `part` sở hữu.
    pub fn remap_merge_values(
        &self,
        part: &str,
        log: &mut serde_json::Value,
    ) -> Result<(), AppError> {
        let Some(codec) = self.remapped.as_ref().and_then(|map| map.codecs.get(part)) else {
            return Ok(());
        };
        codec.remap_values(log, &|id| Some(self.value_id(id)).filter(|new| *new != id))
    }

    /// Cha này có thay nhóm bản ghi đang có ở kho đích trong lượt nạp không.
    pub fn takes_incoming(&self, parent: Uuid) -> bool {
        self.take_incoming.contains(&parent)
    }
}

/// Ngữ cảnh các Doc giữ đầu bản máy khi so trước khi ghi.
/// Không dùng lại `ImportLoadContext` vì lúc so chưa biết nhóm nào lấy bản gói.
#[derive(Default)]
pub struct ImportCompareContext {
    kept_docs: BTreeSet<Uuid>,
}

impl ImportCompareContext {
    pub(super) fn new(kept_docs: BTreeSet<Uuid>) -> Self {
        Self { kept_docs }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.kept_docs.is_empty()
    }

    /// Đúng khi Doc có đầu khác gói và đang giữ bản máy (thật hoặc giả định khi xem trước).
    /// Tra theo ID đích codec nhận được.
    pub fn keeps_local_doc(&self, doc: Uuid) -> bool {
        self.kept_docs.contains(&doc)
    }
}

/// ID đã có ở đích. Revision chỉ tái sử dụng được khi toàn bộ payload trùng.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportMatch {
    pub id: Uuid,
    pub kind: String,
    pub can_reuse: bool,
    pub conflict: Option<AppError>,
    pub using_stories: Vec<Uuid>,
    pub local_state: Option<ImportLocalState>,
    /// Các Doc mà nếu giữ bản máy ở tất cả thì mục này hết xung đột (chỉ dùng gợi ý xem trước).
    pub settled_by_keeping: Vec<Uuid>,
}

/// Kiểm và xem trước gói v2 dạng thư mục hoặc tệp ZIP; giữ nguyên byte của nguồn
/// và Workspace, không giải nén ra đĩa. Gói ZIP còn qua trần tỷ lệ nén và chỉ nhận
/// tên mục UTF-8, mục lưu thẳng hoặc deflate, không mã hóa.
/// Gói hỏng hoặc vượt trần trả `io.unreadable`; gói yêu cầu bản mới hơn trả
/// `vault.format_newer`; bảng mã cũ có căn cứ trả `io.legacy_encoding`.
pub fn vault_import_preview(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    restore: &RestoreCodecRegistry<'_>,
) -> Result<ImportPreview, AppError> {
    preview_with_limits(vault, source, codecs, restore, Limits::from_catalog()?)
}

fn preview_with_limits(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    restore: &RestoreCodecRegistry<'_>,
    limits: Limits,
) -> Result<ImportPreview, AppError> {
    preview_source(
        vault,
        source,
        codecs,
        restore,
        limits,
        &mut ZipProbe::default(),
    )
}

/// Số đo trên đường đọc ZIP thật: mục đã duyệt, lượt mở nội dung, byte giải nén đã đọc.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct ZipProbe {
    // Số mục crate đã lập chỉ mục; 0 khi dừng trước khi dựng chỉ mục.
    indexed: usize,
    listed: usize,
    opens: usize,
    bytes_read: u64,
}

fn preview_source(
    vault: &Vault,
    source: &Path,
    codecs: &CodecRegistry<'_>,
    restore: &RestoreCodecRegistry<'_>,
    limits: Limits,
    probe: &mut ZipProbe,
) -> Result<ImportPreview, AppError> {
    let display = source.display().to_string();
    let root = source
        .canonicalize()
        .map_err(|error| directory::unreadable(&display, error))?;
    directory::validate_location(&root)?;
    // Điểm nối với P-A18: thư mục đi đường cũ, tệp thường đi bộ đọc ZIP.
    let (package, manifest_digest) = if root.is_dir() {
        directory::check_directory(&root, codecs, limits)?
    } else if root.is_file() {
        archive::check_zip(&root, codecs, limits, probe)?
    } else {
        return Err(directory::unreadable(
            &display,
            "Expected a v2 package directory or ZIP file",
        ));
    };
    preview::compare(vault, package, &manifest_digest, restore)
}

/// Đọc lại tệp nén vừa ghi trước khi công bố (P-A90): mở được như lượt nhập, đủ tệp theo kê khai,
/// đúng cỡ và mã băm. Đọc theo luồng nên bộ nhớ không theo cỡ gói; không kiểm lại tham chiếu chéo.
/// Trả `op.cancelled` khi hủy; tệp sai trả `io.unreadable`.
pub(super) fn verify_archive(
    path: &Path,
    limits: Limits,
    cancel: &AtomicBool,
) -> Result<(), AppError> {
    let mut source = archive::open_zip(path, limits, &mut ZipProbe::default(), cancel, None)?;
    let manifest = source.read_manifest(limits)?;
    source.verify_files(&manifest)
}

#[cfg(test)]
mod tests;
