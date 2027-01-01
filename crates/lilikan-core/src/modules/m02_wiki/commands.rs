//! Hợp đồng IPC hồ sơ Wiki. Giữ nguyên lỗi và quy tắc gửi lại của M2.
use super::{
    WikiReadProvider, placement, profile,
    profile_search::search_profiles,
    read_model::{
        WikiOtherName, WikiProfileSection, WikiRedirectedFrom, WikiSectionSuggestion,
        WikiTypeEntry, read_other_names, read_overviews, read_page, read_redirect,
        read_type_catalog, suggest,
    },
    summary,
    tags::{self, WikiProfileTag, read_tags},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, VolumeId},
    },
    contracts::wiki::v1::{self, WikiProvider},
    foundation::n1_vault::{
        archive::ArchiveOperation,
        storage::{DbFile, Vault},
    },
};
use rusqlite::Connection;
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

/// Một dòng của danh sách hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileListItem {
    /// Phạm vi sở hữu.
    pub scope_id: Uuid,
    /// Tên Truyện, trống khi Dùng chung.
    pub story_title: Option<String>,
    /// ID của mục.
    pub id: Uuid,
    /// Tên chính.
    pub title: String,
    /// Nhãn hồ sơ.
    pub types: Vec<String>,
    /// Tóm tắt tác giả ghi, trống khi chưa có.
    pub summary: Option<String>,
    /// Dòng đầu của bài ở mục Tổng quan, để hiện thay tóm tắt. Chỉ có khi tóm tắt trống và bài có chữ.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub body_line: Option<String>,
    /// Lần sửa mới nhất của hồ sơ và các trường của nó.
    pub updated_utc_ms: UtcMs,
    /// Hồ sơ do Thư viện sở hữu.
    pub shared: bool,
    /// Tên khác đã xác nhận và tên của các hồ sơ đã gộp vào, xếp theo chuỗi.
    pub other_names: Vec<WikiOtherName>,
    /// Tên các tag, gồm tag của hồ sơ đã gộp vào, xếp theo tên bỏ dấu.
    pub tags: Vec<String>,
    /// Quyển đang dùng mà hồ sơ được xếp vào, vắng khi chưa xếp Quyển.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub volume_id: Option<VolumeId>,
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
    /// Quyển của Truyện để xếp hồ sơ vào ngay khi tạo.
    #[ts(optional)]
    pub volume_id: Option<VolumeId>,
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
    let profile_id = profile::create_profile_in(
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
        req.volume_id,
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
    /// Bí danh và tên nhận từ hồ sơ đã gộp.
    pub other_names: Vec<WikiOtherName>,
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
    /// Tóm tắt tác giả ghi, trống khi chưa có.
    pub summary: Option<String>,
    /// Dòng đầu của bài ở mục Tổng quan, để hiện thay tóm tắt. Chỉ có khi tóm tắt trống và bài có chữ.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub body_line: Option<String>,
    /// Lần sửa mới nhất của hồ sơ và các trường của nó.
    pub updated_utc_ms: UtcMs,
    /// Hồ sơ do Thư viện sở hữu.
    pub shared: bool,
    /// Hồ sơ được hỏi khi nó đã gộp vào hồ sơ này.
    pub redirected_from: Option<WikiRedirectedFrom>,
    /// Danh mục loại của phạm vi sở hữu hồ sơ.
    pub types: Vec<WikiTypeEntry>,
    /// Mọi mục trên trang, rồi các mục chỉ còn giá trị.
    pub sections: Vec<WikiProfileSection>,
    /// Mục gợi ý theo loại, gồm cả mục đã có trên trang. Trống khi Wiki tắt.
    pub suggestions: Vec<WikiSectionSuggestion>,
    /// Tag của hồ sơ và của các hồ sơ đã gộp vào, xếp theo tên bỏ dấu.
    pub tags: Vec<WikiProfileTag>,
    /// Các Truyện đang dùng hồ sơ Dùng chung, xếp theo lúc thêm. Trống với hồ sơ của một Truyện.
    pub used_in: Vec<WikiUsingStory>,
    /// Hồ sơ nguồn khi hồ sơ này là bản sao.
    pub copied_from: Option<WikiOrigin>,
}

/// Đọc hồ sơ trong một ảnh chụp, kể cả khi Wiki tắt. Chuyển nguyên lỗi từ ca dùng hồ sơ;
/// một giá trị hỏng chỉ đánh dấu trường của nó.
pub fn wiki_profile_get(
    vault: &Vault,
    req: WikiProfileGetReq,
) -> Result<WikiProfileGetRes, AppError> {
    vault.read_transaction(DbFile::Workspace, |conn| {
        let p = profile::read_profile(conn, req.profile_id)?;
        let overview = read_overviews(conn, &[p.id])?
            .remove(&p.id)
            .unwrap_or_default();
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
            summary: overview.summary,
            body_line: overview.body_line,
            updated_utc_ms: overview.updated_utc_ms,
            shared: overview.shared,
            redirected_from: read_redirect(conn, req.profile_id, p.id)?,
            types: read_type_catalog(conn, Some(p.scope_id))?,
            other_names: read_other_names(conn, &[p.id])?
                .remove(&p.id)
                .unwrap_or_default(),
            sections: read_page(conn, p.scope_id, p.id)?,
            suggestions: suggest(conn, p.scope_id, p.id)?,
            tags: read_tags(conn, &[p.id])?.remove(&p.id).unwrap_or_default(),
            used_in: sharing::used_in(conn, p.id)?,
            copied_from: sharing::copied_from(conn, p.id)?,
        })
    })
}

/// Yêu cầu liệt kê hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileListReq {
    /// Trống để đọc Thư viện và mọi Truyện đang dùng.
    #[ts(optional)]
    pub scope_id: Option<Uuid>,
    /// Danh sách tại một Quyển của Truyện `scope_id`: bỏ hồ sơ xếp ở Quyển khác.
    #[ts(optional)]
    pub volume_id: Option<VolumeId>,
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
    /// Danh mục loại của phạm vi, chỉ có ở trang đầu.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub types: Option<Vec<WikiTypeEntry>>,
    /// Số hồ sơ khớp bộ lọc trên mọi trang, chỉ có ở trang đầu.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub total: Option<usize>,
}

/// Liệt kê hồ sơ trong một ảnh chụp. Đọc cả khi Wiki tắt. Sai giới hạn hoặc con trỏ, Quyển thiếu
/// `scope_id`, khác Truyện hay không còn dùng trả `input.invalid`.
pub fn wiki_profile_list(
    vault: &Vault,
    req: WikiProfileListReq,
) -> Result<WikiProfileListRes, AppError> {
    vault.read(DbFile::Workspace, |conn| read_profile_list(conn, req))
}

pub(super) fn read_profile_list(
    conn: &Connection,
    req: WikiProfileListReq,
) -> Result<WikiProfileListRes, AppError> {
    let types = match req.after {
        None => Some(read_type_catalog(conn, req.scope_id)?),
        Some(_) => None,
    };
    let first = req.after.is_none();
    let (page, total) = super::wiki_reader::list_in_scopes(
        conn,
        req.scope_id,
        req.volume_id,
        req.types,
        req.after,
        req.limit,
    )?;
    Ok(WikiProfileListRes {
        next: page.next,
        types,
        total: first.then_some(total),
        items: list_items(conn, page.items)?,
    })
}

/// Ghép phần tóm tắt, tên khác và tag vào các hồ sơ đã chọn, giữ nguyên thứ tự.
pub(super) fn list_items(
    conn: &Connection,
    profiles: Vec<v1::ProfileListItem>,
) -> Result<Vec<WikiProfileListItem>, AppError> {
    let ids: Vec<_> = profiles.iter().map(|p| p.id).collect();
    let mut overviews = read_overviews(conn, &ids)?;
    let mut other_names = read_other_names(conn, &ids)?;
    let mut tags = read_tags(conn, &ids)?;
    Ok(profiles
        .into_iter()
        .map(|p| {
            let overview = overviews.remove(&p.id).unwrap_or_default();
            WikiProfileListItem {
                scope_id: overview.scope_id,
                story_title: overview.story_title,
                other_names: other_names.remove(&p.id).unwrap_or_default(),
                tags: tags
                    .remove(&p.id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|tag| tag.name)
                    .collect(),
                id: p.id,
                title: p.title,
                types: p.types,
                summary: overview.summary,
                body_line: overview.body_line,
                updated_utc_ms: overview.updated_utc_ms,
                shared: overview.shared,
                volume_id: overview.volume_id,
            }
        })
        .collect())
}

/// Yêu cầu tìm hồ sơ theo tên và nội dung.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSearchReq {
    /// Chữ tìm: các từ rời nhau, hoặc cụm trong `"…"`.
    pub text: String,
    /// Phạm vi Truyện hoặc Thư viện, trống thì mọi Truyện đang dùng và Thư viện.
    #[ts(optional)]
    pub scope_id: Option<Uuid>,
    /// Chỉ giữ hồ sơ có một trong các loại này, trống thì mọi loại.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub types: Vec<String>,
    /// Số hồ sơ trả nhiều nhất, trống thì trả hết.
    #[ts(optional)]
    pub limit: Option<u32>,
    /// Kèm hàng danh sách của từng hồ sơ, cho màn chưa đọc danh sách hồ sơ.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub with_profiles: bool,
}

/// Nơi khớp cho tác giả thấy vì sao hồ sơ ra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WikiMatchPlace {
    /// Tên chính.
    Title,
    /// Tên khác, gồm tên của hồ sơ đã gộp vào.
    Alias,
    /// Dòng tóm tắt.
    Summary,
    /// Trường kiểu Chữ.
    Field,
    /// Bài viết của mục.
    Section,
}

/// Một hồ sơ có đủ mọi từ của chữ tìm.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileMatch {
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Nơi khớp.
    pub place: WikiMatchPlace,
    /// Tên của trường hoặc của mục.
    pub label: Option<String>,
    /// Chỗ khớp nằm trong mục đang ẩn.
    pub section_hidden: bool,
    /// Mẩu chữ quanh chỗ khớp; có «…» ở đầu nào bị cắt.
    pub excerpt: String,
    /// Các vùng khớp trong `excerpt`, theo UTF-16 [đầu, cuối), không chồng nhau.
    pub matches_utf16: Vec<[usize; 2]>,
    /// Chỉ có khi yêu cầu `with_profiles`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub profile: Option<WikiProfileListItem>,
}

/// Kết quả tìm hồ sơ: khớp tên trước, khớp nội dung sau, mỗi nhóm theo tên.
#[derive(Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSearchRes {
    /// Hồ sơ khớp, mỗi hồ sơ một lần.
    pub matches: Vec<WikiProfileMatch>,
    /// Số hồ sơ khớp trước khi cắt theo `limit`.
    pub total: usize,
    /// Chỉ mục đang cập nhật nên có thể thiếu thay đổi vừa lưu.
    pub index_updating: bool,
}

/// Tìm hồ sơ bằng điều đã ghi trong hồ sơ. Đọc cả khi Wiki tắt, như danh sách hồ sơ. Lỗi đọc dùng mã của Vault.
pub fn wiki_profile_search(
    vault: &Vault,
    req: WikiProfileSearchReq,
) -> Result<WikiProfileSearchRes, AppError> {
    search_profiles(vault, &req)
}

/// Yêu cầu đặt hồ sơ vào Quyển hoặc gỡ khỏi Quyển.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileVolumeSetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Quyển đích, `null` để trả hồ sơ về Truyện.
    pub volume_id: Option<VolumeId>,
}

/// Kết quả đặt hồ sơ vào Quyển.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileVolumeSetRes {
    /// Quyển trước lượt này, để Hoàn tác bằng cách đặt lại.
    pub previous_volume_id: Option<VolumeId>,
}

/// Đặt chỗ hồ sơ theo Quyển. Chuyển nguyên lỗi từ ca dùng đặt chỗ.
pub fn wiki_profile_volume_set(
    vault: &Vault,
    req: WikiProfileVolumeSetReq,
    now: UtcMs,
) -> Result<WikiProfileVolumeSetRes, AppError> {
    let previous_volume_id =
        placement::place_profile(vault, req.op_id, req.profile_id, req.volume_id, now)?;
    Ok(WikiProfileVolumeSetRes { previous_volume_id })
}

/// Yêu cầu gắn hoặc gỡ một tag của hồ sơ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTagSetReq {
    /// ID lượt ghi, cũng là ID của tag khi lượt này tạo tag.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Tên tag; so không phân biệt hoa thường và khoảng trắng thừa, có phân biệt dấu.
    pub name: String,
    /// Gắn khi đúng, gỡ khi sai.
    pub linked: bool,
}

/// Kết quả gắn hoặc gỡ tag.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileTagSetRes {}

/// Gắn hoặc gỡ một tag. Chuyển nguyên lỗi từ ca dùng tag.
pub fn wiki_profile_tag_set(
    vault: &Vault,
    req: WikiProfileTagSetReq,
    now: UtcMs,
) -> Result<WikiProfileTagSetRes, AppError> {
    tags::set_profile_tag(vault, req.op_id, req.profile_id, &req.name, req.linked, now)?;
    Ok(WikiProfileTagSetRes {})
}

/// Yêu cầu liệt kê tag đang dùng của một phạm vi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTagListReq {
    /// Phạm vi Truyện hoặc Thư viện.
    pub scope_id: Uuid,
}

/// Kết quả liệt kê tag.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiTagListRes {
    /// Tên các tag đang có hồ sơ dùng, xếp theo tên bỏ dấu.
    pub tags: Vec<String>,
}

/// Liệt kê tag để chọn khi gắn. Đọc cả khi Wiki tắt. Phạm vi thiếu trả `notfound.object`.
pub fn wiki_tag_list(vault: &Vault, req: WikiTagListReq) -> Result<WikiTagListRes, AppError> {
    let tags = vault.read(DbFile::Workspace, |conn| {
        tags::list_tags(conn, req.scope_id)
    })?;
    Ok(WikiTagListRes { tags })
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

/// Yêu cầu ghi hoặc xóa tóm tắt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSummarySetReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Tóm tắt mới, một dòng; `null` hoặc chỉ có khoảng trắng là xóa.
    pub summary: Option<String>,
    /// Tóm tắt tác giả đang thấy, `null` khi trống.
    pub expected_summary: Option<String>,
}

/// Kết quả ghi hoặc xóa tóm tắt.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileSummarySetRes {}

/// Ghi hoặc xóa tóm tắt. Chuyển nguyên lỗi từ ca dùng tóm tắt.
pub fn wiki_profile_summary_set(
    vault: &Vault,
    req: WikiProfileSummarySetReq,
    now: UtcMs,
) -> Result<WikiProfileSummarySetRes, AppError> {
    summary::set_summary(
        vault,
        req.op_id,
        req.profile_id,
        req.summary.as_deref(),
        req.expected_summary.as_deref(),
        now,
    )?;
    Ok(WikiProfileSummarySetRes {})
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

mod adoption;
mod candidates;
mod citations;
mod fields;
mod text_links;
pub use adoption::*;
pub use citations::*;
pub use fields::*;
mod merge;
pub use merge::*;
mod sharing;
pub use candidates::*;
pub use sharing::*;
pub use text_links::*;
