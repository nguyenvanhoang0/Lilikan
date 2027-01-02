//! Lệnh đổi tên hồ sơ có thay chữ trong bản văn (phiếu P-F21).
use super::{AppError, Deserialize, OpId, Serialize, TS, UtcMs, Uuid, Vault};
use crate::{
    common::id::{ChapterId, StoryId},
    foundation::n3_editor::{DocTarget, anchor::AnchorSaveHook},
    modules::m02_wiki::rename::{
        self, Casing, ChangedDoc, RenameChoice, RenameDoc, RenameProfile, SkipReason,
    },
};

/// Yêu cầu xem trước các chỗ sẽ thay chữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenamePreviewReq {
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Tên cần thay trong bản văn; vắng là tên chính hiện hành.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub replaced_name: Option<String>,
}

/// Cách viết hoa của tên ở một chỗ; chữ mới viết theo.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WikiRenameCasing {
    /// Tiếng đầu viết thường.
    Lower,
    /// Tiếng đầu viết hoa.
    Upper,
    /// Cả cụm viết hoa.
    AllUpper,
}

/// Một chỗ sẽ thay.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRenamePlace {
    /// ID neo, dùng để chọn.
    pub anchor_id: Uuid,
    /// Chữ đang có.
    pub text: String,
    /// Chữ đứng ngay trước, cùng đoạn.
    pub before: String,
    /// Chữ đứng ngay sau, cùng đoạn.
    pub after: String,
    /// Cách viết hoa ở chỗ này.
    pub casing: WikiRenameCasing,
}

/// Bản văn chứa một hay nhiều chỗ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRenameDoc {
    /// Bản văn.
    #[serde(flatten)]
    pub target: DocTarget,
    /// Truyện.
    pub story_id: StoryId,
    /// Tên Truyện.
    pub story_title: String,
    /// Tên Quyển, trống khi không thuộc Quyển nào.
    pub volume_title: Option<String>,
    /// Chương, trống khi là bản thảo.
    pub chapter_id: Option<ChapterId>,
    /// Số Chương, trống khi loại Chương không đánh số hoặc Chương ở Lưu trữ.
    #[ts(type = "number | null")]
    pub chapter_no: Option<i64>,
    /// Tên Chương hoặc tên bản thảo.
    pub title: String,
}

/// Các chỗ sẽ thay trong một bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRenameDocPlaces {
    /// Bản văn.
    pub doc: WikiRenameDoc,
    /// Mốc đang xem, gửi lại khi thay.
    pub revision_id: Uuid,
    /// Bản chính là phiên bản khác và còn ghi tên cũ; lượt thay chỉ sửa bản đang viết.
    pub main_behind: bool,
    /// Theo vị trí trong bài.
    pub places: Vec<WikiRenamePlace>,
}

/// Vì sao một chỗ đã xác nhận không thay.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum WikiRenameSkipReason {
    /// Ghi bằng tên khác của hồ sơ.
    OtherName,
    /// Mất chỗ, cần gắn lại.
    Lost,
    /// Truyện, Chương hoặc bản thảo ở Lưu trữ.
    Archived,
    /// Truyện đang tắt Wiki.
    WikiOff,
}

/// Một chỗ không thay.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRenameSkipped {
    /// ID neo.
    pub anchor_id: Uuid,
    /// Bản văn.
    pub doc: WikiRenameDoc,
    /// Chữ ở chỗ đó.
    pub text: String,
    /// Lý do.
    pub reason: WikiRenameSkipReason,
}

/// Xem trước lượt thay chữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenamePreviewRes {
    /// Tên mà chữ trong bài được so với.
    pub replaced_name: String,
    /// Chỗ sẽ thay, theo Truyện rồi thứ tự Chương, bản thảo sau cùng.
    pub docs: Vec<WikiRenameDocPlaces>,
    /// Chỗ không thay.
    pub skipped: Vec<WikiRenameSkipped>,
}

impl From<RenameDoc> for WikiRenameDoc {
    fn from(doc: RenameDoc) -> Self {
        Self {
            target: doc.target,
            story_id: doc.story_id,
            story_title: doc.story_title,
            volume_title: doc.volume_title,
            chapter_id: doc.chapter_id,
            chapter_no: doc.chapter_no,
            title: doc.title,
        }
    }
}

/// Xem trước các chỗ sẽ thay, không ghi gì. Giữ nguyên lỗi của [`rename::preview_rename`].
pub fn wiki_profile_rename_preview(
    vault: &Vault,
    req: WikiProfileRenamePreviewReq,
) -> Result<WikiProfileRenamePreviewRes, AppError> {
    let preview = rename::preview_rename(vault, req.profile_id, req.replaced_name.as_deref())?;
    let docs = preview
        .docs
        .into_iter()
        .map(|found| WikiRenameDocPlaces {
            revision_id: found.revision_id,
            main_behind: found.main_behind,
            places: found
                .places
                .into_iter()
                .map(|place| WikiRenamePlace {
                    anchor_id: place.anchor_id,
                    text: place.text,
                    before: place.before,
                    after: place.after,
                    casing: match place.casing {
                        Casing::Lower => WikiRenameCasing::Lower,
                        Casing::Upper => WikiRenameCasing::Upper,
                        Casing::AllUpper => WikiRenameCasing::AllUpper,
                    },
                })
                .collect(),
            doc: found.doc.into(),
        })
        .collect();
    let skipped = preview
        .skipped
        .into_iter()
        .map(|place| WikiRenameSkipped {
            anchor_id: place.anchor_id,
            doc: place.doc.into(),
            text: place.text,
            reason: match place.reason {
                SkipReason::OtherName => WikiRenameSkipReason::OtherName,
                SkipReason::Lost => WikiRenameSkipReason::Lost,
                SkipReason::Archived => WikiRenameSkipReason::Archived,
                SkipReason::WikiOff => WikiRenameSkipReason::WikiOff,
            },
        })
        .collect();
    Ok(WikiProfileRenamePreviewRes {
        replaced_name: preview.replaced_name,
        docs,
        skipped,
    })
}

/// Các chỗ đã chọn trong một bản văn.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiRenameChoice {
    /// Bản văn.
    #[serde(flatten)]
    pub target: DocTarget,
    /// Mốc của lần xem trước.
    pub expected_rev: Uuid,
    /// Neo của các chỗ cần thay.
    pub anchor_ids: Vec<Uuid>,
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
    /// Tên cần thay trong bản văn; vắng là tên chính trước lượt này. Gửi kèm tên chính hiện hành thì
    /// chỉ thay chữ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub replaced_name: Option<String>,
    /// Giữ tên cũ làm tên khác; vắng là giữ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub keep_old_name: Option<bool>,
    /// Chỗ cần thay chữ trong bản văn; vắng là không thay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub places: Option<Vec<WikiRenameChoice>>,
}

/// Một chỗ vừa đổi chữ, theo vị trí trên bản trước lượt ghi.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiChangedText {
    /// ID đoạn.
    pub paragraph_id: String,
    /// Biên đầu, số Unicode scalar tính từ đầu đoạn.
    #[ts(type = "number")]
    pub start: i64,
    /// Biên cuối.
    #[ts(type = "number")]
    pub end: i64,
    /// Số Unicode scalar của chữ mới.
    #[ts(type = "number")]
    pub length: i64,
}

/// Một bản văn vừa đổi chữ.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiChangedDoc {
    /// Bản văn.
    #[serde(flatten)]
    pub target: DocTarget,
    /// Mốc trước lượt ghi.
    pub previous_revision_id: Uuid,
    /// Mốc mới.
    pub revision_id: Uuid,
    /// Các chỗ vừa đổi, để khung đang mở giữ con trỏ đúng chữ.
    pub edits: Vec<WikiChangedText>,
}

impl From<ChangedDoc> for WikiChangedDoc {
    fn from(doc: ChangedDoc) -> Self {
        Self {
            target: doc.target,
            previous_revision_id: doc.previous_revision_id,
            revision_id: doc.revision_id,
            edits: doc
                .edits
                .into_iter()
                .map(|edit| WikiChangedText {
                    paragraph_id: edit.paragraph_id,
                    start: edit.start,
                    end: edit.end,
                    length: edit.length,
                })
                .collect(),
        }
    }
}

/// Kết quả đổi tên chính.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenameRes {
    /// Số chỗ đã thay chữ.
    #[ts(type = "number")]
    pub replaced: usize,
    /// Các bản văn đã đổi chữ.
    pub docs: Vec<WikiChangedDoc>,
    /// Bản văn vừa thay mà bản chính là phiên bản khác và còn ghi tên cũ.
    pub main_behind: Vec<WikiRenameDoc>,
}

/// Đổi tên chính và thay chữ ở các chỗ đã chọn, một giao dịch. Giữ nguyên lỗi của
/// [`rename::rename_with_text`].
pub fn wiki_profile_rename(
    vault: &Vault,
    req: WikiProfileRenameReq,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<WikiProfileRenameRes, AppError> {
    let places: Vec<_> = req
        .places
        .unwrap_or_default()
        .into_iter()
        .map(|choice| RenameChoice {
            target: choice.target,
            expected_rev: choice.expected_rev,
            anchor_ids: choice.anchor_ids,
        })
        .collect();
    let renamed = rename::rename_with_text(
        vault,
        &RenameProfile {
            op_id: req.op_id,
            profile_id: req.profile_id,
            title: &req.title,
            replaced_name: req.replaced_name.as_deref(),
            keep_old_name: req.keep_old_name.unwrap_or(true),
            places: &places,
        },
        hooks,
        now,
    )?;
    Ok(WikiProfileRenameRes {
        replaced: renamed.replaced,
        docs: renamed.docs.into_iter().map(Into::into).collect(),
        main_behind: renamed.main_behind.into_iter().map(Into::into).collect(),
    })
}

/// Yêu cầu hoàn tác một lượt đổi tên.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenameUndoReq {
    /// ID lượt ghi.
    pub op_id: OpId,
    /// ID của lượt đổi tên.
    pub target_op_id: OpId,
}

/// Kết quả hoàn tác.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WikiProfileRenameUndoRes {
    /// Số chỗ đã trả lại chữ cũ.
    #[ts(type = "number")]
    pub restored: usize,
    /// Số chỗ giữ nguyên vì đã sửa sau lượt đó.
    #[ts(type = "number")]
    pub kept: usize,
    /// Các bản văn đã đổi chữ.
    pub docs: Vec<WikiChangedDoc>,
}

/// Hoàn tác tên, tên khác và chữ của một lượt. Giữ nguyên lỗi của [`rename::undo_rename`].
pub fn wiki_profile_rename_undo(
    vault: &Vault,
    req: WikiProfileRenameUndoReq,
    hooks: &[&dyn AnchorSaveHook],
    now: UtcMs,
) -> Result<WikiProfileRenameUndoRes, AppError> {
    let undone = rename::undo_rename(vault, req.op_id, req.target_op_id, hooks, now)?;
    Ok(WikiProfileRenameUndoRes {
        restored: undone.restored,
        kept: undone.kept,
        docs: undone.docs.into_iter().map(Into::into).collect(),
    })
}
