//! Lệnh `ed_*` của N3. Adapter nhận quyền sửa cho khung chính khi mở Doc và tự điền mã quyền khi lưu,
//! để mã quyền không đi qua IPC.

use lilikan_core::{
    common::{clock::SystemClock, error::AppError, id::OpId},
    foundation::{
        n1_vault::backup::Backup,
        n3_editor::{
            self, DocTarget, EdCheckDismissalAddReq, EdCheckDismissalAddRes,
            EdCheckDismissalListReq, EdCheckDismissalListRes, EdCheckDismissalRemoveReq,
            EdCheckDismissalRemoveRes, EdDocCreateReq, EdDocCreateRes, EdDocLanguageSetReq,
            EdDocLanguageSetRes, EdDocOpenReq, EdDocOpenRes, EdDocRenameReq, EdDocRenameRes,
            EdNoteAddReq, EdNoteAddRes, EdNoteListReq, EdNoteListRes, EdNoteRelinkReq,
            EdNoteRelinkRes, EdNoteRemoveReq, EdNoteRemoveRes, EdNoteRestoreReq, EdNoteRestoreRes,
            EdNoteUpdateReq, EdNoteUpdateRes, EdResumeGetReq, EdResumeGetRes, EdResumeSetReq,
            EdResumeSetRes, SaveKind,
        },
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;
use uuid::Uuid;

use crate::{
    module_hooks,
    state::{AppState, EditGrant, Session},
};

mod outages;
pub(crate) use outages::SaveOutages;

/// Loại lần lưu giao diện được gửi; các loại khác của N4 (nhập, nhánh, khôi phục) do lõi tự ghi.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub(crate) enum EditorSaveKind {
    Auto,
    SessionEnd,
    Manual,
}

impl From<EditorSaveKind> for SaveKind {
    fn from(kind: EditorSaveKind) -> Self {
        match kind {
            EditorSaveKind::Auto => Self::Auto,
            EditorSaveKind::SessionEnd => Self::SessionEnd,
            EditorSaveKind::Manual => Self::Manual,
        }
    }
}

/// Yêu cầu lưu qua IPC: như ca dùng lõi nhưng không có mã quyền, adapter điền từ quyền đang giữ.
#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct EdDocSaveReq {
    op_id: OpId,
    #[serde(flatten)]
    target: DocTarget,
    pane_id: String,
    expected_rev: Uuid,
    #[cfg_attr(test, ts(inline))]
    save_kind: EditorSaveKind,
    content: Value,
}

/// Mốc bền của lần lưu.
#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub(crate) struct EdDocSaveRes {
    revision_id: Uuid,
}

/// Tạo Bản thảo, hoặc mở lại bản còn trống ở cùng chỗ chứa. Chưa nhận quyền sửa: khung nhận quyền khi mở Doc.
#[tauri::command]
pub(crate) fn ed_doc_create(
    state: State<'_, AppState>,
    req: EdDocCreateReq,
) -> Result<EdDocCreateRes, AppError> {
    state.session()?.editor.ed_doc_create(req)
}

/// Mở Doc. Khung chính nhận quyền sửa trước khi đọc (trả quyền của đích cũ nếu có), nên
/// `can_edit` của kết quả phản ánh quyền vừa nhận. Đọc lỗi sau khi nhận thì quyền về đích cũ
/// (P-B95, bất biến 3). Kho chỉ đọc thì mở không quyền.
#[tauri::command]
pub(crate) fn ed_doc_open(
    state: State<'_, AppState>,
    req: EdDocOpenReq,
) -> Result<EdDocOpenRes, AppError> {
    req.validate_workspace()?;
    let session = state.session()?;
    let taken = if req.is_main_pane && !session.vault.is_read_only() {
        acquire(&session, req.target, &req.pane_id)?
    } else {
        None
    };
    let (target, is_main_pane) = (req.target, req.is_main_pane);
    let opened = session.editor.ed_doc_open(req);
    report_damaged_history(&state, &session);
    let res = match opened {
        Ok(res) => res,
        Err(error) => {
            if let Some(taken) = taken {
                give_back(&session, taken)?;
            }
            return Err(error);
        }
    };
    // Mở hay đổi Doc ở khung chính là tín hiệu đổi Doc của nhật ký (17 §6.6, P-B12); revision mở được ghi
    // nhận để quy dấu thao tác về Doc, nhánh và phiên bản (P-B14, B14-Q2).
    if is_main_pane && let Some(journal) = &session.journal {
        journal.doc_opened(
            &session.editor,
            &session.vault,
            target,
            res.version_id,
            res.revision_id,
        );
    }
    Ok(res)
}

/// Quyền vừa chuyển sang đích mới, kèm nơi giữ trước đó để trả lại.
struct Taken {
    token: Uuid,
    previous: Option<(DocTarget, String)>,
}

/// Nhận quyền sửa cho khung. `None` khi khung đã giữ sẵn đúng đích đó.
fn acquire(session: &Session, target: DocTarget, pane_id: &str) -> Result<Option<Taken>, AppError> {
    let mut grant = session.lock_grant()?;
    if grant
        .as_ref()
        .is_some_and(|held| held.target == target && held.pane_id == pane_id)
    {
        return Ok(None);
    }
    let previous = match grant.take() {
        Some(held) => {
            // Giao diện đã chốt phần đang sửa của đích cũ trước khi đổi đích (`[luu] ghi_khi_doi_dich`).
            if let Err(error) = session.editor.release_edit_rights(held.token) {
                *grant = Some(held);
                return Err(error);
            }
            Some((held.target, held.pane_id))
        }
        None => None,
    };
    match session.editor.acquire_edit_rights(target, pane_id) {
        Ok(token) => {
            *grant = Some(EditGrant {
                target,
                pane_id: pane_id.to_owned(),
                token,
            });
            Ok(Some(Taken { token, previous }))
        }
        Err(error) => {
            // Đích mới không mở được: nhận lại quyền ở đích cũ để khung vẫn lưu tiếp được (17 §5.2).
            restore(session, &mut grant, previous)?;
            Err(error)
        }
    }
}

/// Trả quyền vừa nhận về đích cũ. Lệnh khác đã đổi quyền trong lúc đọc thì giữ quyền của lệnh đó.
fn give_back(session: &Session, taken: Taken) -> Result<(), AppError> {
    let mut grant = session.lock_grant()?;
    if grant.as_ref().is_none_or(|held| held.token != taken.token) {
        return Ok(());
    }
    session.editor.release_edit_rights(taken.token)?;
    *grant = None;
    restore(session, &mut grant, taken.previous)
}

/// Không có đích cũ thì bỏ quyền: `grant` ở lại `None`.
fn restore(
    session: &Session,
    grant: &mut Option<EditGrant>,
    previous: Option<(DocTarget, String)>,
) -> Result<(), AppError> {
    if let Some((target, pane_id)) = previous {
        let token = session.editor.acquire_edit_rights(target, &pane_id)?;
        *grant = Some(EditGrant {
            target,
            pane_id,
            token,
        });
    }
    Ok(())
}

/// Trả quyền sửa của khung chính nếu nó đang giữ một trong các `targets`, rồi chạy `change` làm chúng hết hiệu lực.
pub(crate) fn with_released_rights<T>(
    session: &Session,
    targets: &[DocTarget],
    change: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    release_held(session, |target| targets.contains(&target), change)
}

/// Chạy `change`; lõi từ chối vì khung chính còn giữ quyền thì trả quyền rồi chạy lại một lần (P-G31). Lõi biết Doc nào
/// thuộc đích, nên adapter không tự xét. Lượt lưu cuối của bài bị lỗi hay chưa trả kết quả thì chữ có thể chỉ còn ở
/// khung: giữ quyền, và lỗi của lõi về nguyên vẹn. Giao diện phải gửi hết chữ đang chờ trước khi gọi.
pub(crate) fn retry_with_released_rights<T>(
    session: &Session,
    change: impl Fn() -> Result<T, AppError>,
) -> Result<T, AppError> {
    match change() {
        Err(error) if error.code == "conflict.edit_rights" => release_held(
            session,
            |target| !session.save_outages.is_unsaved(target),
            change,
        ),
        result => result,
    }
}

/// Trả quyền của khung chính khi `wanted` nhận đích đang giữ, rồi chạy `change`. Xong thì xóa bản giữ quyền, để lần mở
/// Doc kế không trả bằng mã đã hết; lỗi thì nhận lại quyền ở chỗ cũ. Khóa được giữ suốt lượt nên không lần mở Doc hay
/// lượt lưu mới nào chen vào giữa.
fn release_held<T>(
    session: &Session,
    wanted: impl FnOnce(DocTarget) -> bool,
    change: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    let mut grant = session.lock_grant()?;
    let Some(held) = grant.take_if(|held| wanted(held.target)) else {
        return change();
    };
    if let Err(error) = session.editor.release_edit_rights(held.token) {
        *grant = Some(held);
        return Err(error);
    }
    let result = change();
    if result.is_err() {
        // Không nhận lại được thì khung mất quyền và lần lưu kế báo `conflict.edit_rights`; vẫn trả lỗi gốc.
        *grant = session
            .editor
            .acquire_edit_rights(held.target, &held.pane_id)
            .ok()
            .map(|token| EditGrant { token, ..held });
    }
    result
}

/// Lưu bản làm việc. Khung chưa nhận quyền qua `ed_doc_open` nhận `conflict.edit_rights`.
#[tauri::command]
pub(crate) fn ed_doc_save(
    state: State<'_, AppState>,
    req: EdDocSaveReq,
) -> Result<EdDocSaveRes, AppError> {
    let session = state.session()?;
    let expected_rev = req.expected_rev;
    let saved = session
        .save_outages
        .observe(req.target, || save(&session, req));
    if saved
        .as_ref()
        .is_ok_and(|res| res.revision_id != expected_rev)
    {
        state.note_written(&session);
    }
    session.automatic.note_save_result(saved.is_ok());
    saved
}

fn save(session: &Session, req: EdDocSaveReq) -> Result<EdDocSaveRes, AppError> {
    let edit_token = session
        .lock_grant()?
        .as_ref()
        .filter(|grant| grant.target == req.target && grant.pane_id == req.pane_id)
        .map(|grant| grant.token)
        .ok_or_else(|| AppError::new("conflict.edit_rights"))?;
    let op_id = req.op_id;
    let session_end = matches!(req.save_kind, EditorSaveKind::SessionEnd);
    let saved = session.editor.ed_doc_save(n3_editor::EdDocSaveReq {
        op_id,
        target: req.target,
        pane_id: req.pane_id,
        edit_token,
        expected_rev: req.expected_rev,
        save_kind: req.save_kind.into(),
        content: req.content,
    });
    let changed = saved
        .as_ref()
        .is_ok_and(|res| res.revision_id != req.expected_rev);
    let clock = SystemClock::default();
    // Vòng tự lưu có thể đã ghi hết trước khi rời trang, khi đó không có lượt `session_end` nào. Vì vậy
    // nhớ mọi lượt đã ghi bền; giao diện chỉ báo rời Studio sau khi lượt chốt thành công (P-B61).
    let res = Backup::new(&session.vault, &clock).after_save(saved, || {
        if changed {
            session.automatic.note_saved(req.target);
        } else if session_end {
            session.automatic.note_session_end(req.target);
        }
    })?;
    // Chỉ lần lưu tạo revision mới là hoạt động có ích; lưu trả lại `expected_rev` (nội dung tương
    // đương) hay gửi lại cùng `op_id` (MHT-06, nhật ký tự lọc) không phải thao tác mới. Quãng và
    // dòng đếm đến từ dấu thao tác (`cfg_activity_mark`, P-B14), không suy từ lần lưu.
    if res.revision_id != req.expected_rev
        && let Some(journal) = &session.journal
    {
        journal.saved(req.expected_rev, res.revision_id);
        journal.activity(&session.editor, &session.vault, req.target, op_id);
    }
    Ok(EdDocSaveRes {
        revision_id: res.revision_id,
    })
}

/// Đổi tên Bản thảo. Không tạo revision và không chạm quyền sửa đang giữ, nên khung đang mở vẫn lưu tiếp được.
#[tauri::command]
pub(crate) fn ed_doc_rename(
    state: State<'_, AppState>,
    req: EdDocRenameReq,
) -> Result<EdDocRenameRes, AppError> {
    state.session()?.editor.ed_doc_rename(req)
}

/// Đổi ngôn ngữ của Chương hoặc Bản thảo. Như đổi tên, không chạm quyền sửa nên chữ chưa lưu vẫn lưu tiếp được.
#[tauri::command]
pub(crate) fn ed_doc_language_set(
    state: State<'_, AppState>,
    req: EdDocLanguageSetReq,
) -> Result<EdDocLanguageSetRes, AppError> {
    let session = state.session()?;
    let target = DocTarget {
        context_id: req.context_id,
        doc_id: req.doc_id,
    };
    let res = session
        .editor
        .ed_doc_language_set(req, module_hooks::DOC_LANGUAGE)?;
    if matches!(res, EdDocLanguageSetRes::Saved { .. }) {
        session.automatic.note_saved(target);
    }
    Ok(res)
}

#[tauri::command]
pub(crate) fn ed_resume_get(
    state: State<'_, AppState>,
    req: EdResumeGetReq,
) -> Result<EdResumeGetRes, AppError> {
    let session = state.session()?;
    let result = session.editor.ed_resume_get(req);
    report_damaged_history(&state, &session);
    result
}

/// Để lại một dòng chẩn đoán cho mỗi mốc cũ hỏng mà lượt mở vừa bỏ qua (P-G40).
fn report_damaged_history(state: &AppState, session: &Session) {
    let codes = session.editor.take_damaged_history();
    if codes.is_empty() {
        return;
    }
    if let Ok(recorder) = state.lock_recorder()
        && let Some(recorder) = recorder.as_ref()
    {
        for code in &codes {
            recorder.damaged_revision(code);
        }
    }
}

#[tauri::command]
pub(crate) fn ed_resume_set(
    state: State<'_, AppState>,
    req: EdResumeSetReq,
) -> Result<EdResumeSetRes, AppError> {
    state.session()?.editor.ed_resume_set(req)
}

/// Đọc ghi chú của Doc đang xem.
#[tauri::command]
pub(crate) fn ed_note_list(
    state: State<'_, AppState>,
    req: EdNoteListReq,
) -> Result<EdNoteListRes, AppError> {
    state.session()?.editor.ed_note_list(req)
}

/// Thêm ghi chú vào đúng mốc vừa lưu.
#[tauri::command]
pub(crate) fn ed_note_add(
    state: State<'_, AppState>,
    req: EdNoteAddReq,
) -> Result<EdNoteAddRes, AppError> {
    state.session()?.editor.ed_note_add(req)
}

/// Sửa chữ hoặc đánh dấu đã xong.
#[tauri::command]
pub(crate) fn ed_note_update(
    state: State<'_, AppState>,
    req: EdNoteUpdateReq,
) -> Result<EdNoteUpdateRes, AppError> {
    state.session()?.editor.ed_note_update(req)
}

/// Xóa ghi chú, trả hàng vừa xóa.
#[tauri::command]
pub(crate) fn ed_note_remove(
    state: State<'_, AppState>,
    req: EdNoteRemoveReq,
) -> Result<EdNoteRemoveRes, AppError> {
    state.session()?.editor.ed_note_remove(req)
}

/// Hoàn tác xóa ghi chú.
#[tauri::command]
pub(crate) fn ed_note_restore(
    state: State<'_, AppState>,
    req: EdNoteRestoreReq,
) -> Result<EdNoteRestoreRes, AppError> {
    state.session()?.editor.ed_note_restore(req)
}

/// Gắn lại ghi chú vào chỗ mới.
#[tauri::command]
pub(crate) fn ed_note_relink(
    state: State<'_, AppState>,
    req: EdNoteRelinkReq,
) -> Result<EdNoteRelinkRes, AppError> {
    state.session()?.editor.ed_note_relink(req)
}

/// Đọc điều đã bỏ qua ở cột Kiểm tra của Doc đang xem và của cả Truyện.
#[tauri::command]
pub(crate) fn ed_check_dismissal_list(
    state: State<'_, AppState>,
    req: EdCheckDismissalListReq,
) -> Result<EdCheckDismissalListRes, AppError> {
    state.session()?.editor.ed_check_dismissal_list(req)
}

/// Bỏ qua một điều ở cột Kiểm tra.
#[tauri::command]
pub(crate) fn ed_check_dismissal_add(
    state: State<'_, AppState>,
    req: EdCheckDismissalAddReq,
) -> Result<EdCheckDismissalAddRes, AppError> {
    state.session()?.editor.ed_check_dismissal_add(req)
}

/// Gỡ một điều đã bỏ qua để Kiểm tra báo lại.
#[tauri::command]
pub(crate) fn ed_check_dismissal_remove(
    state: State<'_, AppState>,
    req: EdCheckDismissalRemoveReq,
) -> Result<EdCheckDismissalRemoveRes, AppError> {
    state.session()?.editor.ed_check_dismissal_remove(req)
}
