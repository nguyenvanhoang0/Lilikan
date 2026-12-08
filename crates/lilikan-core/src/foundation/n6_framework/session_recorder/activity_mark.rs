//! Kiểu của lệnh `cfg_activity_mark` (Hợp đồng giao tiếp §2, quyết định 08/12; phiếu P-B14): giao diện gửi
//! dấu thao tác soạn thảo đã chốt của một Doc sau khi lượt lưu chứa chúng thành công. Adapter quy mốc dấu về
//! đồng hồ của mình và gọi `SessionRecorder::record_edit` cho từng dấu; quy tắc ghi vẫn của bộ ghi phiên.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::TransactionKind;
use crate::common::id::{DocId, OpId};

/// Một giao dịch đã chốt của editor (sau IME): loại, tuổi và số tiếng thêm/bỏ theo quy tắc đếm bản 1
/// (17 §6.6, bất biến 1–4). Dấu không mang giờ.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct ActivityMark {
    pub kind: TransactionKind,
    /// Tuổi của dấu lúc gửi theo đồng hồ đơn điệu của trang (`performance.now`), mili giây, không âm.
    pub age_ms: u32,
    pub added: u32,
    pub removed: u32,
}

/// Yêu cầu `cfg_activity_mark`: các dấu của một lượt lưu thành công, kèm `revision_id` của lượt đó và theo
/// thứ tự xảy ra. Gửi lại giữ nguyên `op_id` (MHT-06).
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgActivityMarkReq {
    pub op_id: OpId,
    pub doc_id: DocId,
    pub revision_id: Uuid,
    pub marks: Vec<ActivityMark>,
}

/// `accepted` cho biết adapter đã nhận các dấu, chưa bảo đảm ghi xuống đĩa.
#[derive(Debug, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct CfgActivityMarkRes {
    pub accepted: bool,
}
