//! Đối chiếu bản dịch trên phiên kho hiện hành. M10 kiểm tra và ghi liên kết.
use crate::state::{AppState, utc_now_ms};
use lilikan_core::{
    common::error::{AppError, FieldError},
    foundation::n3_editor::DocTarget,
    modules::{
        m02_wiki::WikiReadProvider,
        m10_tr::{
            self, CreateTranslationReq, RecordReviewReq, SetSourceReq, TrDraftListReq,
            TrDraftListRes, TrReviewRecordReq, TrReviewRecordRes, TrReviewUndoReq, TrReviewUndoRes,
            TrSourceClearReq, TrSourceClearRes, TrSourceClearUndoReq, TrSourceClearUndoRes,
            TrSourceListReq, TrSourceListRes, TrSourceSetReq, TrSourceSetRes, TrStoryStatusReq,
            TrStoryStatusRes, TrTermCopyPreviewReq, TrTermCopyPreviewRes, TrTermCopyReq,
            TrTermCopyRes, TrTermListReq, TrTermListRes, TrTermMissingListReq,
            TrTermMissingListRes, TrTermRemoveReq, TrTermRemoveRes, TrTermSaveReq, TrTermSaveRes,
            TrTermStatusSetReq, TrTermStatusSetRes, TrTranslationCreateRes, TrTranslationListReq,
            TrTranslationListRes, clear_source, create_translation, list_sources,
            list_translations, list_unlinked_drafts, record_review, set_source, story_status,
            undo_clear_source, undo_review,
        },
    },
};
use serde_json::Value;
use tauri::State;

#[tauri::command]
pub(crate) fn tr_source_set(
    state: State<'_, AppState>,
    req: Value,
) -> Result<TrSourceSetRes, AppError> {
    // Giải mã trong lệnh để lỗi url: null không bị IPC biến thành lỗi chuỗi.
    let field = if req
        .pointer("/source/external/url")
        .is_some_and(|url| !url.is_string())
    {
        "url"
    } else if !req["confirmed"].is_boolean() {
        "confirmed"
    } else {
        "source"
    };
    let req: TrSourceSetReq = serde_json::from_value(req).map_err(|_| {
        let mut error = AppError::new("input.invalid");
        error.fields = Some(vec![FieldError {
            field: field.into(),
            reason_key: "invalid".into(),
        }]);
        error
    })?;
    let session = state.session()?;
    let source_binding_id = set_source(
        &session.vault,
        &SetSourceReq {
            op_id: req.op_id,
            context_id: req.context_id,
            translated_doc_id: req.translated_doc_id,
            translated_version_id: req.translated_version_id,
            source: req.source,
            confirmed: req.confirmed,
        },
        utc_now_ms()?,
    )?;
    session.automatic.note_saved(DocTarget {
        context_id: req.context_id,
        doc_id: req.translated_doc_id,
    });
    Ok(TrSourceSetRes { source_binding_id })
}

#[tauri::command]
pub(crate) fn tr_source_list(
    state: State<'_, AppState>,
    req: TrSourceListReq,
) -> Result<TrSourceListRes, AppError> {
    let session = state.session()?;
    let versions = list_sources(&session.vault, req.context_id, req.doc_id)?;
    Ok(TrSourceListRes { versions })
}

/// Bỏ đánh dấu bản dịch cho cả tài liệu. Gửi lại cùng `op_id` trả cùng kết quả.
#[tauri::command]
pub(crate) fn tr_source_clear(
    state: State<'_, AppState>,
    req: TrSourceClearReq,
) -> Result<TrSourceClearRes, AppError> {
    let session = state.session()?;
    let res = clear_source(&session.vault, &req, utc_now_ms()?)?;
    session.automatic.note_saved(DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    });
    Ok(res)
}

/// Hoàn tác lượt bỏ đánh dấu.
#[tauri::command]
pub(crate) fn tr_source_clear_undo(
    state: State<'_, AppState>,
    req: TrSourceClearUndoReq,
) -> Result<TrSourceClearUndoRes, AppError> {
    let session = state.session()?;
    let (context_id, res) = undo_clear_source(&session.vault, &req, utc_now_ms()?)?;
    session.automatic.note_saved(DocTarget {
        context_id,
        doc_id: res.doc_id,
    });
    Ok(res)
}

/// Trạng thái dịch của mọi Chương. Chạy ngoài luồng cửa sổ vì đọc cả Truyện.
#[tauri::command(async)]
pub(crate) fn tr_story_status(
    state: State<'_, AppState>,
    req: TrStoryStatusReq,
) -> Result<TrStoryStatusRes, AppError> {
    story_status(&state.session()?.vault, &req)
}

/// Bản dịch của một Doc gốc. Đọc được khi tính năng tắt và khi kho chỉ đọc.
#[tauri::command]
pub(crate) fn tr_translation_list(
    state: State<'_, AppState>,
    req: TrTranslationListReq,
) -> Result<TrTranslationListRes, AppError> {
    let session = state.session()?;
    list_translations(&session.vault, req.context_id, req.source_doc_id)
}

/// Bản thảo chưa gắn nguồn của ngữ cảnh.
#[tauri::command]
pub(crate) fn tr_draft_list(
    state: State<'_, AppState>,
    req: TrDraftListReq,
) -> Result<TrDraftListRes, AppError> {
    let session = state.session()?;
    let drafts = list_unlinked_drafts(&session.vault, req.context_id)?;
    Ok(TrDraftListRes { drafts })
}

/// Tạo bản dịch trống đã gắn nguồn. Gửi lại cùng `op_id` trả cùng kết quả.
#[tauri::command]
pub(crate) fn tr_translation_create(
    state: State<'_, AppState>,
    req: CreateTranslationReq,
) -> Result<TrTranslationCreateRes, AppError> {
    let session = state.session()?;
    let res = create_translation(&session.vault, &req, utc_now_ms()?)?;
    session.automatic.note_saved(DocTarget {
        context_id: req.context_id,
        doc_id: res.doc_id,
    });
    Ok(res)
}

/// Ghi một lượt rà đúng hai mốc tác giả đang xem.
#[tauri::command]
pub(crate) fn tr_review_record(
    state: State<'_, AppState>,
    req: TrReviewRecordReq,
) -> Result<TrReviewRecordRes, AppError> {
    let session = state.session()?;
    let review_id = record_review(
        &session.vault,
        &RecordReviewReq {
            op_id: req.op_id,
            context_id: req.context_id,
            translated_version_id: req.translated_version_id,
            source_revision_id: req.source_revision_id,
            translated_revision_id: req.translated_revision_id,
        },
        utc_now_ms()?,
    )?;
    session.automatic.note_saved(DocTarget {
        context_id: req.context_id,
        doc_id: req.translated_doc_id,
    });
    Ok(TrReviewRecordRes { review_id })
}

/// Hoàn tác lượt rà mới nhất. Không có `op_id`: `review_id` đã chỉ đúng một lượt.
#[tauri::command]
pub(crate) fn tr_review_undo(
    state: State<'_, AppState>,
    req: TrReviewUndoReq,
) -> Result<TrReviewUndoRes, AppError> {
    let session = state.session()?;
    undo_review(&session.vault, req.review_id)?;
    Ok(TrReviewUndoRes {
        review_id: req.review_id,
    })
}

#[tauri::command]
pub(crate) fn tr_term_list(
    state: State<'_, AppState>,
    req: TrTermListReq,
) -> Result<TrTermListRes, AppError> {
    m10_tr::tr_term_list(&state.session()?.vault, &WikiReadProvider, &req)
}

#[tauri::command]
pub(crate) fn tr_term_save(
    state: State<'_, AppState>,
    req: TrTermSaveReq,
) -> Result<TrTermSaveRes, AppError> {
    m10_tr::tr_term_save(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn tr_term_status_set(
    state: State<'_, AppState>,
    req: TrTermStatusSetReq,
) -> Result<TrTermStatusSetRes, AppError> {
    m10_tr::tr_term_status_set(&state.session()?.vault, &req)
}

#[tauri::command]
pub(crate) fn tr_term_remove(
    state: State<'_, AppState>,
    req: TrTermRemoveReq,
) -> Result<TrTermRemoveRes, AppError> {
    m10_tr::tr_term_remove(&state.session()?.vault, &req)
}

#[tauri::command]
pub(crate) fn tr_term_missing_list(
    state: State<'_, AppState>,
    req: TrTermMissingListReq,
) -> Result<TrTermMissingListRes, AppError> {
    m10_tr::tr_term_missing_list(&state.session()?.vault, &WikiReadProvider, &req)
}

/// Truyện lấy được thuật ngữ và điều sẽ xảy ra. Chạy ngoài luồng cửa sổ vì đọc bảng của cả kho.
#[tauri::command(async)]
pub(crate) fn tr_term_copy_preview(
    state: State<'_, AppState>,
    req: TrTermCopyPreviewReq,
) -> Result<TrTermCopyPreviewRes, AppError> {
    m10_tr::tr_term_copy_preview(&state.session()?.vault, &WikiReadProvider, &req)
}

/// Lấy thuật ngữ từ Truyện khác hoặc hoàn tác lượt đó. Gửi lại cùng `op_id` trả cùng kết quả.
#[tauri::command(async)]
pub(crate) fn tr_term_copy(
    state: State<'_, AppState>,
    req: TrTermCopyReq,
) -> Result<TrTermCopyRes, AppError> {
    m10_tr::tr_term_copy(
        &state.session()?.vault,
        &WikiReadProvider,
        &req,
        utc_now_ms()?,
    )
}
