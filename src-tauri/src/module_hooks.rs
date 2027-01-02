//! Điểm nối của các mô-đun, một danh sách cho mọi lệnh dời, Lưu trữ, khôi phục, xóa Chương, Quyển,
//! cảnh (P-A84). Thêm mô-đun là thêm một dòng ở đây, tệp lệnh không tự lập danh sách.

use lilikan_core::{
    common::{UtcMs, error::AppError, id::ContextId},
    contracts::{
        doc_language::DocLanguageHook, scene_change::SceneChangeHook, text_move::TextMoveHook,
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            DraftChapterHook, DraftMoveHook, DraftReferenceHook, NarrativeChangeHook,
            VolumeLifecycleHook,
        },
        n4_versions::VersionHook,
    },
    modules::{
        m01_idea::{IdeaDraftMoves, IdeaReferences, IdeaTextMove, IdeaVolumeLifecycle},
        m02_wiki::{WikiReferences, WikiTextMove, WikiVolumeLifecycle},
        m03_rel::{RelationReferences, RelationTextMove, RelationsShift},
        m04_tl::{
            TimelineReadProvider, TimelineReferences, TimelineTextMove, TimelineVolumeLifecycle,
        },
        m05_cal::{SceneTimeReviews, refresh_scene_time_reviews},
        m06_prop::{PropositionPlaces, PropositionReferences, PropositionTextMove},
        m07_facts::{FactReferences, FactsShift, FactsTextMove},
        m09_pub::PublicationReferences,
        m10_tr::{TranslationLinks, TranslationPlaces, TranslationTextMove, TranslationVersions},
    },
};

#[cfg(test)]
use crate::tests::module_hooks::Probe;

const PROPOSITIONS: PropositionPlaces<'static, TimelineReadProvider> = PropositionPlaces {
    timeline: &TimelineReadProvider,
    hide: None,
};
const FACTS: FactsShift<'static> = FactsShift(&TimelineReadProvider);
const RELATIONS: RelationsShift<'static> = RelationsShift(&TimelineReadProvider);
const SCENE_TIMES: SceneTimeReviews<'static> = SceneTimeReviews(&TimelineReadProvider);

/// Phần giữ cảnh dự kiến, ý tưởng và hồ sơ Wiki trong Quyển. Lệnh xóa, lưu trữ, hoàn tác và xem trước Quyển dùng chung.
pub(crate) const VOLUME: &[&dyn VolumeLifecycleHook] = &[
    &TimelineVolumeLifecycle,
    &IdeaVolumeLifecycle,
    &WikiVolumeLifecycle,
    #[cfg(test)]
    &Probe,
];

/// Mô-đun tự chuyển dữ liệu theo Bản thảo khi nó đổi chỗ giữa Thư viện và Truyện (P-G75). Mô-đun
/// không có ở đây mà còn dữ liệu gắn với bản đó thì lượt dời bị từ chối.
pub(crate) const DRAFT_MOVE: &[&dyn DraftMoveHook] = &[&IdeaDraftMoves];

/// Mô-đun chuyển dữ liệu theo chữ khi một Chương được chia (P-A99). Chạy cả khi mô-đun tắt, để bật lại không
/// mất neo.
pub(crate) const TEXT_MOVE: &[&dyn TextMoveHook] = &[
    &IdeaTextMove,
    &WikiTextMove,
    &RelationTextMove,
    &TimelineTextMove,
    &PropositionTextMove,
    &FactsTextMove,
    &TranslationTextMove,
];

/// Mô-đun nghe dãy Chương đang được kể đổi.
pub(crate) const NARRATIVE: &[&dyn NarrativeChangeHook] = &[
    &PROPOSITIONS,
    &FACTS,
    &RELATIONS,
    &SCENE_TIMES,
    #[cfg(test)]
    &Probe,
];

/// Mô-đun nghe cảnh đổi chỗ trong mạch kể.
pub(crate) const SCENE: &[&dyn SceneChangeHook] = &[
    &PROPOSITIONS,
    &FACTS,
    &RELATIONS,
    &SCENE_TIMES,
    #[cfg(test)]
    &Probe,
];

/// Mô-đun được hỏi trước khi đổi ngôn ngữ của một Doc.
pub(crate) const DOC_LANGUAGE: &[&dyn DocLanguageHook] = &[&TranslationLinks];

/// Mô-đun đưa bản dịch theo Bản thảo vừa thành Chương.
pub(crate) const DRAFT_CHAPTER: &[&dyn DraftChapterHook] = &[&TranslationPlaces];

/// Mô-đun trả lời «đang trỏ tới tài liệu, tới Chương này bằng gì» khi sao chép Bản thảo và hoàn tác «Tạo Chương» (P-G44).
pub(crate) const DRAFT_REFERENCES: &[&dyn DraftReferenceHook] = &[
    &IdeaReferences,
    &WikiReferences,
    &RelationReferences,
    &TimelineReferences,
    &PropositionReferences,
    &FactReferences,
    &PublicationReferences,
];

/// Mô-đun chép dữ liệu của phiên bản sang phiên bản mới sao từ nó.
pub(crate) const VERSION: &[&dyn VersionHook] = &[&TranslationVersions];

/// Tính lại một ngữ cảnh chính của Truyện khi không có lời báo nào, trong một giao dịch.
/// Lỗi của một mô-đun quay lui cả ngữ cảnh. Chạy lại khi không có gì đổi thì không ghi.
/// Việc tác giả đã đóng mà lý do như cũ thì N2 giữ nguyên ở mọi lượt, nên lượt này
/// không cần luật riêng.
pub(crate) fn recheck(vault: &Vault, context: ContextId, now: UtcMs) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        PROPOSITIONS.recalculate(tx, context, None, now)?;
        FACTS.recalculate(tx, context, now)?;
        RELATIONS.recalculate(tx, context, now)?;
        refresh_scene_time_reviews(tx, &TimelineReadProvider, context, now)
    })
}
