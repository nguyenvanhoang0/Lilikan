//! Hợp đồng IPC xem trước, gộp và hoàn tác gộp hồ sơ. Bên gọi lắp điểm nối của các mô-đun khác.
use super::*;
use crate::{
    contracts::profile_merge::{MergeCounts, ProfileMergeHook, ReviewItem},
    modules::m02_wiki::lifecycle::{
        self, HiddenBodies, MergeAddition, MergeBlock, MergeChoice, MergeConflict, MergeSide,
    },
};

/// Yêu cầu xem trước gộp hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergePreviewReq {
    /// Hồ sơ sẽ gộp đi.
    pub source_id: Uuid,
    /// Hồ sơ giữ lại.
    pub destination_id: Uuid,
}

/// Kết quả xem trước gộp hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergePreviewRes {
    /// Dấu trạng thái, gửi lại nguyên vẹn khi gộp.
    pub stamp: String,
    /// Số chỗ dùng sẽ chuyển.
    pub counts: MergeCounts,
    /// Mã tính năng đang tắt mà vẫn có chỗ dùng sẽ chuyển.
    pub off_features: Vec<String>,
    /// Lý do không gộp được, trống khi gộp được.
    pub block_reason: Option<MergeBlock>,
    /// Tổng trường và liên kết của hồ sơ sẽ gộp đi.
    pub source: MergeSide,
    /// Tổng trường và liên kết của hồ sơ giữ lại.
    pub destination: MergeSide,
    /// Số giá trị của hồ sơ sẽ gộp đi ở các trường khác nhau.
    pub fields_left: u32,
    /// Điều sẽ bổ sung cho hồ sơ giữ lại, không phải hỏi. Trống khi không gộp được.
    pub added: Vec<MergeAddition>,
    /// Trường hai bên ghi khác nhau, mỗi trường cần một lựa chọn khi gộp.
    pub conflicts: Vec<MergeConflict>,
    /// Bài đang hiện sẽ khuất, kèm mọi mục phải hiện lại.
    pub hidden_bodies: Vec<HiddenBodies>,
    /// Hai hồ sơ không có quan hệ với nhau.
    pub unrelated: bool,
    /// Tên và bí danh hai bên không chung từ nào sau khi bỏ dấu.
    pub no_shared_word: bool,
}

/// Xem trước gộp hồ sơ, không ghi gì. Chuyển nguyên lỗi từ ca dùng gộp.
pub fn wiki_merge_preview(
    vault: &Vault,
    req: WikiMergePreviewReq,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<WikiMergePreviewRes, AppError> {
    let preview = lifecycle::preview_merge(vault, req.source_id, req.destination_id, hooks)?;
    Ok(WikiMergePreviewRes {
        stamp: preview.stamp,
        counts: preview.totals.counts,
        off_features: preview.totals.off_features,
        block_reason: preview.block,
        source: preview.source,
        destination: preview.destination,
        fields_left: preview.fields_left,
        added: preview.added,
        conflicts: preview.conflicts,
        hidden_bodies: preview.hidden_bodies,
        unrelated: preview.unrelated,
        no_shared_word: preview.no_shared_word,
    })
}

/// Yêu cầu gộp hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileMergeReq {
    /// ID lượt ghi, cũng là ID lượt gộp.
    pub op_id: OpId,
    /// Hồ sơ sẽ gộp đi.
    pub source_id: Uuid,
    /// Hồ sơ giữ lại.
    pub destination_id: Uuid,
    /// Dấu của lần xem trước tác giả đang thấy.
    pub stamp: String,
    /// Lựa chọn cho từng trường ở `conflicts` của lần xem trước đó. Thiếu trường nào thì trả
    /// `input.invalid`, `fields` nêu trường đó.
    #[serde(default)]
    pub choices: Vec<MergeChoice>,
}

/// Kết quả gộp hồ sơ, giữ nguyên khi gửi lại.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileMergeRes {
    /// ID lượt gộp, để hoàn tác.
    pub merge_id: Uuid,
    /// Số chỗ dùng đã chuyển.
    pub counts: MergeCounts,
    /// Mã tính năng đang tắt lúc gộp mà vẫn có chỗ dùng đã chuyển.
    pub off_features: Vec<String>,
    /// Mục cần tác giả xem lại.
    pub needs_review: Vec<ReviewItem>,
    /// Bài vốn đang hiện nay khuất, kèm mọi mục phải hiện lại.
    pub hidden_bodies: Vec<HiddenBodies>,
}

/// Gộp hồ sơ theo lần xem trước. Chuyển nguyên lỗi từ ca dùng gộp.
pub fn wiki_profile_merge(
    vault: &Vault,
    req: WikiProfileMergeReq,
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<WikiProfileMergeRes, AppError> {
    let outcome = lifecycle::merge_previewed(
        vault,
        req.op_id,
        req.source_id,
        req.destination_id,
        &req.stamp,
        &req.choices,
        now,
        hooks,
    )?;
    Ok(WikiProfileMergeRes {
        merge_id: outcome.merge_id,
        counts: outcome.totals.counts,
        off_features: outcome.totals.off_features,
        needs_review: outcome.needs_review,
        hidden_bodies: outcome.hidden_bodies,
    })
}

/// Yêu cầu hoàn tác một lượt gộp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergeUndoReq {
    /// ID lượt ghi. Gửi lại lượt đã hoàn tác không đổi gì.
    pub op_id: OpId,
    /// Lượt gộp cần hoàn tác.
    pub merge_id: Uuid,
}

/// Kết quả hoàn tác một lượt gộp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergeUndoRes {}

/// Hoàn tác một lượt gộp. Chuyển nguyên lỗi từ ca dùng gộp.
pub fn wiki_merge_undo(
    vault: &Vault,
    req: WikiMergeUndoReq,
    now: UtcMs,
    hooks: &[&dyn ProfileMergeHook],
) -> Result<WikiMergeUndoRes, AppError> {
    lifecycle::undo_merge_with_hooks(vault, req.merge_id, now, hooks)?;
    Ok(WikiMergeUndoRes {})
}

/// Yêu cầu liệt kê lượt gộp của một hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergeListReq {
    /// Hồ sơ giữ lại.
    pub profile_id: Uuid,
}

/// Một lượt gộp chưa hoàn tác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergeEntry {
    /// ID lượt gộp.
    pub merge_id: Uuid,
    /// Hồ sơ đã gộp đi.
    pub source_id: Uuid,
    /// Tên của hồ sơ đã gộp đi, trống khi nó đã xóa vĩnh viễn.
    pub source_title: Option<String>,
    /// Giờ gộp.
    pub merged_utc_ms: UtcMs,
    /// Hoàn tác được ngay.
    pub can_undo: bool,
    /// Lượt phải hoàn tác trước.
    pub blocked_by_merge_id: Option<Uuid>,
}

/// Kết quả liệt kê lượt gộp.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMergeListRes {
    /// Các lượt chưa hoàn tác, mới nhất trước.
    pub items: Vec<WikiMergeEntry>,
}

/// Liệt kê lượt gộp chưa hoàn tác, đọc cả khi Wiki tắt. Chuyển nguyên lỗi từ ca dùng gộp.
pub fn wiki_merge_list(vault: &Vault, req: WikiMergeListReq) -> Result<WikiMergeListRes, AppError> {
    let items = lifecycle::list_merges(vault, req.profile_id)?
        .into_iter()
        .map(|entry| WikiMergeEntry {
            merge_id: entry.merge_id,
            source_id: entry.source,
            source_title: entry.source_title,
            merged_utc_ms: entry.merged_utc_ms,
            can_undo: entry.can_undo,
            blocked_by_merge_id: entry.blocked_by,
        })
        .collect();
    Ok(WikiMergeListRes { items })
}
