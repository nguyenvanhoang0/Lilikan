//! Lệnh hồ sơ Wiki trên kho của phiên hiện tại.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::AppError,
    contracts::profile_merge::{ProfileMergeHook, ProfileTakeOverHook},
    foundation::n1_vault::storage::DbFile,
    modules::{
        m01_idea::{read_idea_text, read_seen_idea_text},
        m02_wiki::{
            IdeaPart, SeenDoc, WikiReadProvider,
            commands::{
                self, WikiAliasAddReq, WikiAliasAddRes, WikiAliasEditReq, WikiAliasEditRes,
                WikiAliasRemoveReq, WikiAliasRemoveRes, WikiProfileArchiveReq,
                WikiProfileArchiveRes, WikiProfileCreateReq, WikiProfileCreateRes,
                WikiProfileFindReq, WikiProfileFindRes, WikiProfileGetReq, WikiProfileGetRes,
                WikiProfileListReq, WikiProfileListRes, WikiProfileRenameReq, WikiProfileRenameRes,
                WikiProfileRestoreReq, WikiProfileRestoreRes, WikiProfileTypesSetReq,
                WikiProfileTypesSetRes, WikiProfileVolumeSetReq, WikiProfileVolumeSetRes,
            },
            search::{self, WikiProfileSearchReq, WikiProfileSearchRes},
        },
        m03_rel::{RelationMerge, SkillTakeOver},
        m04_tl::TimelineReadProvider,
        m06_prop::PropositionMerge,
        m07_facts::FactsMerge,
        m10_tr::TermTakeOver,
    },
};
use tauri::{State, async_runtime::spawn_blocking};

/// Phần của các mô-đun trong một lượt gộp hồ sơ. Xem trước, gộp và hoàn tác dùng chung.
const MERGE: &[&dyn ProfileMergeHook] = &[
    &RelationMerge(&WikiReadProvider),
    &PropositionMerge,
    &FactsMerge(&TimelineReadProvider),
];

/// Phần của các mô-đun khi bản riêng thay hồ sơ Dùng chung. Xem trước, sao chép và Hoàn tác dùng chung.
const TAKE_OVER: &[&dyn ProfileTakeOverHook] = &[&SkillTakeOver, &TermTakeOver];

#[tauri::command]
pub(crate) fn wiki_profile_create(
    state: State<'_, AppState>,
    req: WikiProfileCreateReq,
) -> Result<WikiProfileCreateRes, AppError> {
    commands::wiki_profile_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_get(
    state: State<'_, AppState>,
    req: WikiProfileGetReq,
) -> Result<WikiProfileGetRes, AppError> {
    commands::wiki_profile_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_list(
    state: State<'_, AppState>,
    req: WikiProfileListReq,
) -> Result<WikiProfileListRes, AppError> {
    commands::wiki_profile_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_find(
    state: State<'_, AppState>,
    req: WikiProfileFindReq,
) -> Result<WikiProfileFindRes, AppError> {
    commands::wiki_profile_find(&state.session()?.vault, req)
}

/// Chạy ngoài luồng cửa sổ vì màn gọi theo từng phím gõ. Chỉ mục đang kẹt thì lượt tìm này gọi thử lại.
#[tauri::command]
pub(crate) async fn wiki_profile_search(
    state: State<'_, AppState>,
    req: WikiProfileSearchReq,
) -> Result<WikiProfileSearchRes, AppError> {
    let session = state.session()?;
    spawn_blocking(move || {
        let result = search::wiki_profile_search(&session.vault, &req);
        session.retry_stalled_search(&req.text);
        result
    })
    .await
    .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?
}

#[tauri::command]
pub(crate) fn wiki_profile_rename(
    state: State<'_, AppState>,
    req: WikiProfileRenameReq,
) -> Result<WikiProfileRenameRes, AppError> {
    // Chữ trong Chương đổi thì neo của mọi phần phải dời theo, như một lượt tự lưu.
    let session = state.session()?;
    let hooks = session.editor.registered_anchor_hooks();
    commands::wiki_profile_rename(&session.vault, req, &hooks, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_rename_preview(
    state: State<'_, AppState>,
    req: commands::WikiProfileRenamePreviewReq,
) -> Result<commands::WikiProfileRenamePreviewRes, AppError> {
    commands::wiki_profile_rename_preview(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_rename_undo(
    state: State<'_, AppState>,
    req: commands::WikiProfileRenameUndoReq,
) -> Result<commands::WikiProfileRenameUndoRes, AppError> {
    let session = state.session()?;
    let hooks = session.editor.registered_anchor_hooks();
    commands::wiki_profile_rename_undo(&session.vault, req, &hooks, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_summary_set(
    state: State<'_, AppState>,
    req: commands::WikiProfileSummarySetReq,
) -> Result<commands::WikiProfileSummarySetRes, AppError> {
    commands::wiki_profile_summary_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_types_set(
    state: State<'_, AppState>,
    req: WikiProfileTypesSetReq,
) -> Result<WikiProfileTypesSetRes, AppError> {
    commands::wiki_profile_types_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_tag_set(
    state: State<'_, AppState>,
    req: commands::WikiProfileTagSetReq,
) -> Result<commands::WikiProfileTagSetRes, AppError> {
    commands::wiki_profile_tag_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_tag_list(
    state: State<'_, AppState>,
    req: commands::WikiTagListReq,
) -> Result<commands::WikiTagListRes, AppError> {
    commands::wiki_tag_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_volume_set(
    state: State<'_, AppState>,
    req: WikiProfileVolumeSetReq,
) -> Result<WikiProfileVolumeSetRes, AppError> {
    commands::wiki_profile_volume_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_alias_add(
    state: State<'_, AppState>,
    req: WikiAliasAddReq,
) -> Result<WikiAliasAddRes, AppError> {
    commands::wiki_alias_add(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_alias_edit(
    state: State<'_, AppState>,
    req: WikiAliasEditReq,
) -> Result<WikiAliasEditRes, AppError> {
    commands::wiki_alias_edit(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_alias_remove(
    state: State<'_, AppState>,
    req: WikiAliasRemoveReq,
) -> Result<WikiAliasRemoveRes, AppError> {
    commands::wiki_alias_remove(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_archive(
    state: State<'_, AppState>,
    req: WikiProfileArchiveReq,
) -> Result<WikiProfileArchiveRes, AppError> {
    commands::wiki_profile_archive(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_restore(
    state: State<'_, AppState>,
    req: WikiProfileRestoreReq,
) -> Result<WikiProfileRestoreRes, AppError> {
    commands::wiki_profile_restore(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_share(
    state: State<'_, AppState>,
    req: commands::WikiProfileShareReq,
) -> Result<commands::WikiProfileShareRes, AppError> {
    commands::wiki_profile_share(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_profile_unshare(
    state: State<'_, AppState>,
    req: commands::WikiProfileUnshareReq,
) -> Result<commands::WikiProfileUnshareRes, AppError> {
    commands::wiki_profile_unshare(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_copy(
    state: State<'_, AppState>,
    req: commands::WikiProfileCopyReq,
) -> Result<commands::WikiProfileCopyRes, AppError> {
    commands::wiki_profile_copy(&state.session()?.vault, req, utc_now_ms()?, TAKE_OVER)
}

#[tauri::command]
pub(crate) fn wiki_profile_take_over_preview(
    state: State<'_, AppState>,
    req: commands::WikiProfileTakeOverPreviewReq,
) -> Result<commands::WikiProfileTakeOverPreviewRes, AppError> {
    commands::wiki_profile_take_over_preview(&state.session()?.vault, req, TAKE_OVER)
}

#[tauri::command]
pub(crate) fn wiki_profile_take_over_undo(
    state: State<'_, AppState>,
    req: commands::WikiProfileTakeOverUndoReq,
) -> Result<commands::WikiProfileTakeOverUndoRes, AppError> {
    commands::wiki_profile_take_over_undo(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        MERGE,
        TAKE_OVER,
    )
}

#[tauri::command]
pub(crate) fn wiki_section_add(
    state: State<'_, AppState>,
    req: commands::WikiSectionAddReq,
) -> Result<commands::WikiSectionAddRes, AppError> {
    commands::wiki_section_add(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_create(
    state: State<'_, AppState>,
    req: commands::WikiSectionCreateReq,
) -> Result<commands::WikiSectionCreateRes, AppError> {
    commands::wiki_section_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_body_create(
    state: State<'_, AppState>,
    req: commands::WikiSectionBodyCreateReq,
) -> Result<commands::WikiSectionBodyCreateRes, AppError> {
    commands::wiki_section_body_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_move(
    state: State<'_, AppState>,
    req: commands::WikiSectionMoveReq,
) -> Result<commands::WikiSectionMoveRes, AppError> {
    commands::wiki_section_move(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_rename(
    state: State<'_, AppState>,
    req: commands::WikiSectionRenameReq,
) -> Result<commands::WikiSectionRenameRes, AppError> {
    commands::wiki_section_rename(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_section_hidden_set(
    state: State<'_, AppState>,
    req: commands::WikiSectionHiddenSetReq,
) -> Result<commands::WikiSectionHiddenSetRes, AppError> {
    commands::wiki_section_hidden_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_attribute_set(
    state: State<'_, AppState>,
    req: commands::WikiAttributeSetReq,
) -> Result<commands::WikiAttributeSetRes, AppError> {
    commands::wiki_attribute_set(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_definition_create(
    state: State<'_, AppState>,
    req: commands::WikiDefinitionCreateReq,
) -> Result<commands::WikiDefinitionCreateRes, AppError> {
    commands::wiki_definition_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_definition_list(
    state: State<'_, AppState>,
    req: commands::WikiDefinitionListReq,
) -> Result<commands::WikiDefinitionListRes, AppError> {
    commands::wiki_definition_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_option_add(
    state: State<'_, AppState>,
    req: commands::WikiOptionAddReq,
) -> Result<commands::WikiOptionAddRes, AppError> {
    commands::wiki_option_add(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_option_list(
    state: State<'_, AppState>,
    req: commands::WikiOptionListReq,
) -> Result<commands::WikiOptionListRes, AppError> {
    commands::wiki_option_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_text_link_list(
    state: State<'_, AppState>,
    req: commands::WikiTextLinkListReq,
) -> Result<commands::WikiTextLinkListRes, AppError> {
    commands::wiki_text_link_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_text_link_decide(
    state: State<'_, AppState>,
    req: commands::WikiTextLinkDecideReq,
) -> Result<commands::WikiTextLinkDecideRes, AppError> {
    commands::wiki_text_link_decide(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_text_link_relink(
    state: State<'_, AppState>,
    req: commands::WikiTextLinkRelinkReq,
) -> Result<commands::WikiTextLinkRelinkRes, AppError> {
    commands::wiki_text_link_relink(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_citation_add(
    state: State<'_, AppState>,
    req: commands::WikiCitationAddReq,
) -> Result<commands::WikiCitationAddRes, AppError> {
    commands::wiki_citation_add(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn wiki_citation_remove(
    state: State<'_, AppState>,
    req: commands::WikiCitationRemoveReq,
) -> Result<commands::WikiCitationRemoveRes, AppError> {
    commands::wiki_citation_remove(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_citation_list(
    state: State<'_, AppState>,
    req: commands::WikiCitationListReq,
) -> Result<commands::WikiCitationListRes, AppError> {
    commands::wiki_citation_list(&state.session()?.vault, &req)
}

#[tauri::command]
pub(crate) fn wiki_candidate_list(
    state: State<'_, AppState>,
    req: commands::WikiCandidateListReq,
) -> Result<commands::WikiCandidateListRes, AppError> {
    commands::wiki_candidate_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_candidate_decide(
    state: State<'_, AppState>,
    req: commands::WikiCandidateDecideReq,
) -> Result<commands::WikiCandidateDecideRes, AppError> {
    commands::wiki_candidate_decide(&state.session()?.vault, req, utc_now_ms()?, MERGE)
}

#[tauri::command]
pub(crate) fn wiki_review_next(
    state: State<'_, AppState>,
    req: commands::WikiReviewNextReq,
) -> Result<commands::WikiReviewNextRes, AppError> {
    commands::wiki_review_next(&state.session()?.vault, req)
}

/// Doc và chỗ chọn lấy từ M1 theo đúng mốc màn đã xem; M2 so mốc đó với mốc hiện hành khi ghi.
#[tauri::command]
pub(crate) fn wiki_idea_adopt(
    state: State<'_, AppState>,
    req: commands::WikiIdeaAdoptReq,
) -> Result<commands::WikiIdeaAdoptRes, AppError> {
    let session = state.session()?;
    let (doc, part) = session.vault.read(DbFile::Workspace, |conn| {
        let Some(text) = read_seen_idea_text(conn, req.idea_id, req.expected_rev)? else {
            return Ok((None, None));
        };
        let part = req
            .selection
            .map(|selection| text.boundaries(selection.start..selection.end))
            .transpose()?
            .map(|(start, end)| IdeaPart { start, end });
        let doc = SeenDoc {
            doc_id: text.doc_id,
            revision_id: text.revision_id,
        };
        Ok((Some(doc), part))
    })?;
    commands::wiki_idea_adopt(&session.vault, req, doc, part, utc_now_ms()?)
}

/// Đọc ý và các lượt đưa vào trong cùng một ảnh chụp, để vị trí khớp nội dung hiện hành.
#[tauri::command]
pub(crate) fn wiki_idea_adoption_list(
    state: State<'_, AppState>,
    req: commands::WikiIdeaAdoptionListReq,
) -> Result<commands::WikiIdeaAdoptionListRes, AppError> {
    state.session()?.vault.read(DbFile::Workspace, |conn| {
        let text = read_idea_text(conn, req.idea_id)?;
        commands::wiki_idea_adoption_list(conn, &req, |start, end| {
            let (range, excerpt) = text.as_ref()?.locate(start, end)?;
            let selection = commands::WikiIdeaSelection {
                start: range.start,
                end: range.end,
            };
            Some((selection, excerpt))
        })
    })
}

#[tauri::command]
pub(crate) fn wiki_merge_preview(
    state: State<'_, AppState>,
    req: commands::WikiMergePreviewReq,
) -> Result<commands::WikiMergePreviewRes, AppError> {
    commands::wiki_merge_preview(&state.session()?.vault, req, MERGE)
}

#[tauri::command]
pub(crate) fn wiki_merge_list(
    state: State<'_, AppState>,
    req: commands::WikiMergeListReq,
) -> Result<commands::WikiMergeListRes, AppError> {
    commands::wiki_merge_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn wiki_profile_merge(
    state: State<'_, AppState>,
    req: commands::WikiProfileMergeReq,
) -> Result<commands::WikiProfileMergeRes, AppError> {
    commands::wiki_profile_merge(&state.session()?.vault, req, utc_now_ms()?, MERGE)
}

#[tauri::command]
pub(crate) fn wiki_merge_undo(
    state: State<'_, AppState>,
    req: commands::WikiMergeUndoReq,
) -> Result<commands::WikiMergeUndoRes, AppError> {
    commands::wiki_merge_undo(&state.session()?.vault, req, utc_now_ms()?, MERGE)
}
