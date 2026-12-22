//! Hợp đồng IPC hồ sơ Wiki. Giữ nguyên lỗi và quy tắc gửi lại của M2.
use super::{WikiReadProvider, profile};
use crate::{
    common::{UtcMs, error::AppError, id::OpId},
    contracts::wiki::v1::{self, WikiProvider},
    foundation::n1_vault::{
        archive::ArchiveOperation,
        storage::{DbFile, Vault},
    },
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Bí danh có thể sửa hoặc gỡ theo ID.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAlias {
    /// ID của mục.
    pub id: Uuid,
    /// Chuỗi tên.
    pub text: String,
    /// Thẻ ngôn ngữ.
    pub language_tag: String,
}

/// Hồ sơ tóm tắt theo wiki.v1.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileListItem {
    /// ID của mục.
    pub id: Uuid,
    /// Tên chính.
    pub title: String,
    /// Nhãn hồ sơ.
    pub types: Vec<String>,
}

/// Vai trò tên theo wiki.v1.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WikiNameRole {
    /// Tên chính.
    Primary,
    /// Bí danh.
    Alias,
    /// Danh hiệu.
    Title,
    /// Biệt danh.
    Nickname,
    /// Tên dịch.
    Translated,
}

/// Một kết quả tìm theo tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiNameMatch {
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Tên đã khớp.
    pub matched_text: String,
    /// Vai trò của tên.
    pub role: WikiNameRole,
    /// Khớp cả dấu.
    pub exact: bool,
}

/// Yêu cầu tạo hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileCreateReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// Phạm vi Truyện hoặc Thư viện.
    pub scope_id: Uuid,
    /// Tên chính.
    pub title: String,
    /// Các mã loại hồ sơ.
    pub type_codes: Vec<String>,
}

/// Kết quả tạo hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileCreateRes {
    /// ID hồ sơ.
    pub profile_id: Uuid,
}

/// Tạo hồ sơ. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_profile_create(
    vault: &Vault,
    req: WikiProfileCreateReq,
    now: UtcMs,
) -> Result<WikiProfileCreateRes, AppError> {
    let profile_id = profile::create_profile(
        vault,
        &profile::NewProfile {
            op_id: req.op_id,
            scope_id: req.scope_id,
            title: &req.title,
            type_codes: &req
                .type_codes
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        },
        now,
    )?;
    Ok(WikiProfileCreateRes { profile_id })
}

/// Yêu cầu đọc hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileGetReq {
    /// ID hồ sơ.
    pub profile_id: Uuid,
}

/// Kết quả đọc hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileGetRes {
    /// ID của mục.
    pub id: Uuid,
    /// Phạm vi Truyện hoặc Thư viện.
    pub scope_id: Uuid,
    /// Tên chính.
    pub title: String,
    /// Hồ sơ đang trong Lưu trữ.
    pub archived: bool,
    /// Bí danh hiện có.
    pub aliases: Vec<WikiAlias>,
    /// Các mã loại hồ sơ.
    pub type_codes: Vec<String>,
}

/// Đọc hồ sơ. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_profile_get(
    vault: &Vault,
    req: WikiProfileGetReq,
) -> Result<WikiProfileGetRes, AppError> {
    let p = profile::get_profile(vault, req.profile_id)?;
    Ok(WikiProfileGetRes {
        id: p.id,
        scope_id: p.scope_id,
        title: p.title,
        archived: p.archived,
        type_codes: p.type_codes,
        aliases: p
            .aliases
            .into_iter()
            .map(|a| WikiAlias {
                id: a.id,
                text: a.text,
                language_tag: a.language_tag,
            })
            .collect(),
    })
}

/// Yêu cầu liệt kê hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileListReq {
    /// Phạm vi Truyện hoặc Thư viện.
    pub scope_id: Uuid,
    /// Nhãn hồ sơ.
    #[ts(optional)]
    pub types: Option<Vec<String>>,
    /// Con trỏ trang trước.
    #[ts(optional)]
    pub after: Option<String>,
    /// Giới hạn kết quả.
    #[ts(optional)]
    pub limit: Option<u32>,
}

/// Kết quả liệt kê hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileListRes {
    /// Hồ sơ của trang.
    pub items: Vec<WikiProfileListItem>,
    /// Con trỏ trang sau nếu còn.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub next: Option<String>,
}

/// Liệt kê hồ sơ. Chuyển nguyên lỗi từ wiki.v1.
pub fn wiki_profile_list(
    vault: &Vault,
    req: WikiProfileListReq,
) -> Result<WikiProfileListRes, AppError> {
    let page = vault.read(DbFile::Workspace, |conn| {
        WikiReadProvider.profiles_list(
            conn,
            v1::ProfilesListRequest {
                scope_id: req.scope_id,
                types: req.types,
                after: req.after,
                limit: req.limit,
            },
        )
    })?;
    Ok(WikiProfileListRes {
        next: page.next,
        items: page
            .items
            .into_iter()
            .map(|p| WikiProfileListItem {
                id: p.id,
                title: p.title,
                types: p.types,
            })
            .collect(),
    })
}

/// Yêu cầu tìm theo tên và bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileFindReq {
    /// Phạm vi Truyện hoặc Thư viện.
    pub scope_id: Uuid,
    /// Chuỗi tên.
    pub text: String,
    /// Thẻ ngôn ngữ.
    #[ts(optional)]
    pub language_tag: Option<String>,
    /// Giới hạn kết quả.
    #[ts(optional)]
    pub limit: Option<u32>,
}

/// Kết quả tìm theo tên và bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileFindRes {
    /// Các tên khớp.
    pub matches: Vec<WikiNameMatch>,
}

/// Tìm theo tên và bí danh. Chuyển nguyên lỗi từ wiki.v1.
pub fn wiki_profile_find(
    vault: &Vault,
    req: WikiProfileFindReq,
) -> Result<WikiProfileFindRes, AppError> {
    let matches = vault.read(DbFile::Workspace, |conn| {
        WikiReadProvider.find_by_name(
            conn,
            v1::FindByNameRequest {
                scope_id: req.scope_id,
                text: req.text,
                language_tag: req.language_tag,
                limit: req.limit,
            },
        )
    })?;
    Ok(WikiProfileFindRes {
        matches: matches
            .into_iter()
            .map(|m| WikiNameMatch {
                profile_id: m.profile_id,
                matched_text: m.matched_text,
                exact: m.exact,
                role: match m.role {
                    v1::NameRole::Primary => WikiNameRole::Primary,
                    v1::NameRole::Alias => WikiNameRole::Alias,
                    v1::NameRole::Title => WikiNameRole::Title,
                    v1::NameRole::Nickname => WikiNameRole::Nickname,
                    v1::NameRole::Translated => WikiNameRole::Translated,
                },
            })
            .collect(),
    })
}

/// Yêu cầu đổi tên chính.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenameReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Tên chính.
    pub title: String,
}

/// Kết quả đổi tên chính.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenameRes {}

/// Đổi tên chính. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_profile_rename(
    vault: &Vault,
    req: WikiProfileRenameReq,
    now: UtcMs,
) -> Result<WikiProfileRenameRes, AppError> {
    profile::rename_profile(vault, req.op_id, req.profile_id, &req.title, now)?;
    Ok(WikiProfileRenameRes {})
}

/// Yêu cầu đặt loại hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTypesSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Các mã loại hồ sơ.
    pub type_codes: Vec<String>,
}

/// Kết quả đặt loại hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTypesSetRes {}

/// Đặt loại hồ sơ. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_profile_types_set(
    vault: &Vault,
    req: WikiProfileTypesSetReq,
    now: UtcMs,
) -> Result<WikiProfileTypesSetRes, AppError> {
    profile::set_profile_types(
        vault,
        req.op_id,
        req.profile_id,
        &req.type_codes
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        now,
    )?;
    Ok(WikiProfileTypesSetRes {})
}

/// Yêu cầu thêm bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAliasAddReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Chuỗi tên.
    pub text: String,
}

/// Kết quả thêm bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAliasAddRes {
    /// ID bí danh mới hoặc đã có, trống khi trùng tên chính.
    pub name_id: Option<Uuid>,
}

/// Thêm bí danh. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_alias_add(
    vault: &Vault,
    req: WikiAliasAddReq,
    now: UtcMs,
) -> Result<WikiAliasAddRes, AppError> {
    let name_id = profile::add_alias(vault, req.op_id, req.profile_id, &req.text, now)?;
    Ok(WikiAliasAddRes { name_id })
}

/// Yêu cầu sửa bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAliasEditReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// ID bí danh.
    pub name_id: Uuid,
    /// Chuỗi tên.
    pub text: String,
}

/// Kết quả sửa bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAliasEditRes {}

/// Sửa bí danh. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_alias_edit(
    vault: &Vault,
    req: WikiAliasEditReq,
    now: UtcMs,
) -> Result<WikiAliasEditRes, AppError> {
    profile::edit_alias(
        vault,
        req.op_id,
        req.profile_id,
        req.name_id,
        &req.text,
        now,
    )?;
    Ok(WikiAliasEditRes {})
}

/// Yêu cầu gỡ bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAliasRemoveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// ID bí danh.
    pub name_id: Uuid,
}

/// Kết quả gỡ bí danh.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiAliasRemoveRes {}

/// Gỡ bí danh. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_alias_remove(
    vault: &Vault,
    req: WikiAliasRemoveReq,
    now: UtcMs,
) -> Result<WikiAliasRemoveRes, AppError> {
    profile::remove_alias(vault, req.op_id, req.profile_id, req.name_id, now)?;
    Ok(WikiAliasRemoveRes {})
}

/// Yêu cầu lưu trữ hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileArchiveReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Lý do thao tác.
    #[ts(optional)]
    pub reason: Option<String>,
}

/// Kết quả lưu trữ hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileArchiveRes {}

/// Lưu trữ hồ sơ. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_profile_archive(
    vault: &Vault,
    req: WikiProfileArchiveReq,
    now: UtcMs,
) -> Result<WikiProfileArchiveRes, AppError> {
    profile::archive_profile(
        vault,
        &ArchiveOperation {
            op_id: req.op_id,
            root_object_id: req.profile_id,
            reason: req.reason.as_deref(),
            now,
        },
    )?;
    Ok(WikiProfileArchiveRes {})
}

/// Yêu cầu khôi phục hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRestoreReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Lý do thao tác.
    #[ts(optional)]
    pub reason: Option<String>,
}

/// Kết quả khôi phục hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRestoreRes {}

/// Khôi phục hồ sơ. Chuyển nguyên lỗi từ ca dùng hồ sơ.
pub fn wiki_profile_restore(
    vault: &Vault,
    req: WikiProfileRestoreReq,
    now: UtcMs,
) -> Result<WikiProfileRestoreRes, AppError> {
    profile::restore_profile(
        vault,
        &ArchiveOperation {
            op_id: req.op_id,
            root_object_id: req.profile_id,
            reason: req.reason.as_deref(),
            now,
        },
    )?;
    Ok(WikiProfileRestoreRes {})
}
