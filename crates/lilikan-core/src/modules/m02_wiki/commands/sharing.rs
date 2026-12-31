//! Hợp đồng IPC dùng chung và sao chép hồ sơ (phiếu P-F16), cùng hai trường nơi dùng và nguồn của
//! `wiki_profile_get`.
use super::*;
use crate::{
    foundation::n1_vault::provenance::list_provenance,
    modules::m02_wiki::{
        copy::{self, CopyOutcome},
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
    /// Lượt gửi lại: hai danh sách trên trống vì không còn biết, không phải vì chép đủ.
    pub replayed: bool,
}

/// Sao chép hồ sơ sang một Truyện, có dấu nguồn. Hồ sơ ở Lưu trữ trả `conflict.state`; giữ nguyên
/// lỗi từ `copy_profile`.
pub fn wiki_profile_copy(
    vault: &Vault,
    req: WikiProfileCopyReq,
    now: UtcMs,
) -> Result<WikiProfileCopyRes, AppError> {
    let report = copy::copy_profile(vault, req.op_id, req.profile_id, req.story_id, now)?;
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
        replayed,
    })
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
