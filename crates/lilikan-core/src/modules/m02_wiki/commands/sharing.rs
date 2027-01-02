//! Hợp đồng IPC dùng chung và sao chép hồ sơ (phiếu P-F16), cùng hai trường nơi dùng và nguồn của
//! `wiki_profile_get`.
use super::*;
use crate::{
    contracts::profile_merge::{ProfileMergeHook, ProfileTakeOverHook},
    foundation::n1_vault::provenance::list_provenance,
    modules::m02_wiki::{
        copy::{self, CopyOutcome, MovedUses},
        scope,
    },
};
use rusqlite::Transaction;

/// Một Truyện đang dùng hồ sơ Dùng chung, không tính Truyện ở Lưu trữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiUsingStory {
    /// ID Truyện.
    pub id: Uuid,
    /// Tên Truyện.
    pub title: String,
    /// Số chỗ trong Truyện còn trỏ tới hồ sơ. Khác 0 thì chưa thôi dùng được.
    #[ts(type = "number")]
    pub use_count: i64,
}

/// Hồ sơ nguồn của một bản sao.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOrigin {
    /// ID hồ sơ nguồn hiện hành, sau mọi lần gộp. Trống khi nguồn đã mất.
    pub id: Option<Uuid>,
    /// Tên hiện hành của nguồn. Trống khi nguồn đã mất.
    pub title: String,
}

/// Yêu cầu dùng hồ sơ Dùng chung trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileShareReq {
    /// ID lượt ghi. Không lưu, vì gửi lại cho cùng kết quả.
    pub op_id: OpId,
    /// ID hồ sơ ở Thư viện.
    pub profile_id: Uuid,
    /// Truyện sẽ dùng hồ sơ.
    pub story_id: Uuid,
}

/// Kết quả dùng hồ sơ trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileShareRes {}

/// Dùng hồ sơ Dùng chung trong một Truyện, vẫn một hồ sơ. Giữ nguyên lỗi từ `reference_profile`.
pub fn wiki_profile_share(
    vault: &Vault,
    req: WikiProfileShareReq,
    now: UtcMs,
) -> Result<WikiProfileShareRes, AppError> {
    scope::reference_profile(vault, req.story_id, req.profile_id, now)?;
    Ok(WikiProfileShareRes {})
}

/// Yêu cầu thôi dùng hồ sơ trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileUnshareReq {
    /// ID lượt ghi. Không lưu, vì gửi lại cho cùng kết quả.
    pub op_id: OpId,
    /// ID hồ sơ ở Thư viện.
    pub profile_id: Uuid,
    /// Truyện thôi dùng hồ sơ.
    pub story_id: Uuid,
}

/// Kết quả thôi dùng hồ sơ trong một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileUnshareRes {}

/// Thôi dùng hồ sơ trong một Truyện. Truyện còn chỗ trỏ tới hồ sơ thì trả `conflict.state`; giữ
/// nguyên lỗi từ `unreference_profile`.
pub fn wiki_profile_unshare(
    vault: &Vault,
    req: WikiProfileUnshareReq,
) -> Result<WikiProfileUnshareRes, AppError> {
    scope::unreference_profile(vault, req.story_id, req.profile_id)?;
    Ok(WikiProfileUnshareRes {})
}

/// Yêu cầu sao chép hồ sơ sang một Truyện.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileCopyReq {
    /// ID lượt ghi, cũng là ID hồ sơ mới.
    pub op_id: OpId,
    /// ID hồ sơ nguồn.
    pub profile_id: Uuid,
    /// Truyện nhận bản sao.
    pub story_id: Uuid,
    /// Chuyển mọi chỗ của Truyện đang trỏ hồ sơ sang bản sao rồi thôi dùng hồ sơ. Vắng là không. Chỉ
    /// nhận khi hồ sơ ở Thư viện.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub take_over: Option<bool>,
}

/// Số chỗ của Truyện chuyển từ hồ sơ Dùng chung sang bản riêng.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiMovedUses {
    /// Chỗ nối trong bài, gồm cả chỗ cần gắn lại.
    pub text_links: u32,
    /// Chỗ trong trường của các hồ sơ thuộc Truyện.
    pub attribute_refs: u32,
    /// Kỹ năng gắn hồ sơ ở các cây của Truyện, gồm cả cây ở Lưu trữ.
    pub skill_nodes: u32,
}

impl From<MovedUses> for WikiMovedUses {
    fn from(moved: MovedUses) -> Self {
        Self {
            text_links: moved.text_links,
            attribute_refs: moved.attribute_refs,
            skill_nodes: moved.skill_nodes,
        }
    }
}

/// Một hồ sơ mà bản sao không tham chiếu tới được.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOmittedRef {
    /// ID hồ sơ.
    pub id: Uuid,
    /// Tên hồ sơ, trống khi hồ sơ đã xóa vĩnh viễn.
    pub title: String,
}

/// Một trường mà Truyện đích đã định nghĩa khác kiểu.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiOmittedField {
    /// Mã trường.
    pub code: String,
    /// Tên trường ở nguồn.
    pub name: String,
}

/// Kết quả sao chép hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileCopyRes {
    /// ID hồ sơ mới.
    pub profile_id: Uuid,
    /// Hồ sơ không tham chiếu tới được, mỗi hồ sơ một dòng.
    pub omitted_refs: Vec<WikiOmittedRef>,
    /// Trường không chép được, mỗi trường một dòng.
    pub omitted_fields: Vec<WikiOmittedField>,
    /// Số chỗ đã chuyển. Trống khi không gửi `take_over`, và khi gửi lại.
    pub moved: Option<WikiMovedUses>,
    /// Lượt gửi lại: phần bị bỏ và số chỗ đã chuyển trống vì không còn biết, không phải vì chép đủ.
    pub replayed: bool,
}

/// Sao chép hồ sơ sang một Truyện, có dấu nguồn. Hồ sơ ở Lưu trữ trả `conflict.state`; giữ nguyên
/// lỗi từ `copy_profile`, hoặc từ `copy_and_take_over` khi có `take_over`.
pub fn wiki_profile_copy(
    vault: &Vault,
    req: WikiProfileCopyReq,
    now: UtcMs,
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<WikiProfileCopyRes, AppError> {
    let (op_id, source, story) = (req.op_id, req.profile_id, req.story_id);
    let report = if req.take_over.unwrap_or_default() {
        copy::copy_and_take_over(vault, op_id, source, story, now, hooks)?
    } else {
        copy::copy_profile(vault, op_id, source, story, now)?
    };
    let (omissions, replayed) = match report.outcome {
        CopyOutcome::Created(omissions) => (omissions, false),
        CopyOutcome::Replayed => (copy::Omissions::default(), true),
    };
    Ok(WikiProfileCopyRes {
        profile_id: report.id,
        omitted_refs: omissions
            .omitted_refs
            .into_iter()
            .map(|target| WikiOmittedRef {
                id: target.id,
                title: target.title,
            })
            .collect(),
        omitted_fields: omissions
            .omitted_fields
            .into_iter()
            .map(|field| WikiOmittedField {
                code: field.code,
                name: field.name,
            })
            .collect(),
        moved: report.moved.map(Into::into),
        replayed,
    })
}

/// Yêu cầu xem trước lượt sao chép kèm nhận chỗ nối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTakeOverPreviewReq {
    /// ID hồ sơ ở Thư viện.
    pub profile_id: Uuid,
    /// Truyện sẽ có bản riêng.
    pub story_id: Uuid,
}

/// Số chỗ sẽ chuyển sang bản riêng, cùng cách đếm với `moved` của lượt sao chép.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTakeOverPreviewRes {
    /// Chỗ nối trong bài, gồm cả chỗ cần gắn lại.
    pub text_links: u32,
    /// Chỗ trong trường của các hồ sơ thuộc Truyện.
    pub attribute_refs: u32,
    /// Kỹ năng gắn hồ sơ ở các cây của Truyện, gồm cả cây ở Lưu trữ.
    pub skill_nodes: u32,
}

/// Đọc số chỗ sẽ chuyển nếu sao chép ngay lúc này, không ghi gì. Giữ nguyên lỗi từ
/// `preview_take_over`.
pub fn wiki_profile_take_over_preview(
    vault: &Vault,
    req: WikiProfileTakeOverPreviewReq,
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<WikiProfileTakeOverPreviewRes, AppError> {
    let uses = copy::preview_take_over(vault, req.profile_id, req.story_id, hooks)?;
    Ok(WikiProfileTakeOverPreviewRes {
        text_links: uses.text_links,
        attribute_refs: uses.attribute_refs,
        skill_nodes: uses.skill_nodes,
    })
}

/// Yêu cầu hoàn tác một lượt sao chép có nhận chỗ nối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTakeOverUndoReq {
    /// ID lượt ghi, cũng là lượt cất bản riêng.
    pub op_id: OpId,
    /// Lượt sao chép cần hoàn tác, cũng là ID bản riêng.
    pub copy_op_id: OpId,
}

/// Kết quả hoàn tác một lượt sao chép có nhận chỗ nối.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTakeOverUndoRes {}

/// Trả mọi chỗ về hồ sơ Dùng chung và cất bản riêng. Bản riêng đang giữ quan hệ, cấp bậc, kỹ năng đã
/// học, mệnh đề, dữ kiện hay thuật ngữ thì `conflict.state`, mỗi loại một dòng ở `fields`; giữ nguyên
/// các lỗi khác từ `undo_take_over`.
pub fn wiki_profile_take_over_undo(
    vault: &Vault,
    req: WikiProfileTakeOverUndoReq,
    now: UtcMs,
    holders: &[&dyn ProfileMergeHook],
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<WikiProfileTakeOverUndoRes, AppError> {
    copy::undo_take_over(vault, req.op_id, req.copy_op_id, now, holders, hooks)?;
    Ok(WikiProfileTakeOverUndoRes {})
}

pub(super) fn used_in(conn: &Connection, id: Uuid) -> Result<Vec<WikiUsingStory>, AppError> {
    Ok(scope::list_using_stories(conn, id)?
        .into_iter()
        .map(|story| WikiUsingStory {
            id: story.id,
            title: story.title,
            use_count: story.use_count,
        })
        .collect())
}

// Dấu của lượt nhập gói hay tạo từ nguồn khác không phải là «Sao chép từ…».
pub(super) fn copied_from(tx: &Transaction<'_>, id: Uuid) -> Result<Option<WikiOrigin>, AppError> {
    let Some(entry) = list_provenance(tx, id)?
        .into_iter()
        .find(|entry| entry.operation_kind == "copy")
    else {
        return Ok(None);
    };
    let head = match entry.source_object_id.map(|id| profile::read_head(tx, id)) {
        Some(Ok(head)) => Some(head),
        Some(Err(error)) if error.code != "notfound.object" => return Err(error),
        _ => None,
    };
    Ok(Some(match head {
        Some(head) => WikiOrigin {
            id: Some(head.id),
            title: head.title,
        },
        None => WikiOrigin {
            id: None,
            title: String::new(),
        },
    }))
}
