//! Lệnh `lib_*` của N2. Mỗi lệnh gọi đúng một ca dùng lõi trên kho đang mở; mutation nhận mốc UTC từ adapter.

use lilikan_core::{
    common::error::AppError,
    foundation::{
        n2_library::{
            self, LibChapterCreateReq, LibChapterCreateRes, LibChapterListReq, LibChapterListRes,
            LibChapterMoveReq, LibChapterMoveRes, LibChapterStagesGetReq, LibChapterStagesGetRes,
            LibChapterUpdateReq, LibChapterUpdateRes, LibChaptersMoveReq, LibChaptersMoveRes,
            LibChaptersMoveUndoReq, LibChaptersMoveUndoRes, LibDocPlaceGetReq, LibDocPlaceGetRes,
            LibDraftListReq, LibDraftListRes, LibDraftMoveReq, LibDraftMoveRes,
            LibDraftToChapterReq, LibDraftToChapterRes, LibShelfListReq, LibShelfListRes,
            LibStoryCreateReq, LibStoryCreateRes, LibStoryGetReq, LibStoryGetRes,
            LibStoryUpdateReq, LibStoryUpdateRes, LibVolumeCreateReq, LibVolumeCreateRes,
            LibVolumeDeleteReq, LibVolumeDeleteRes, LibVolumeDeleteUndoReq, LibVolumeDeleteUndoRes,
            LibVolumeUpdateReq, LibVolumeUpdateRes, NarrativeChangeHook, VaultArchiveListReq,
            VaultArchiveListRes, VaultArchivePreviewReq, VaultArchivePreviewRes, VaultArchiveReq,
            VaultArchiveRes, VaultRestoreReq, VaultRestoreRes, VolumeLifecycleHook,
        },
        n3_editor::DocTarget,
    },
    modules::{m01_idea::IdeaVolumeLifecycle, m04_tl::TimelineVolumeLifecycle},
};
use tauri::State;

use crate::{
    editor::with_released_rights,
    state::{AppState, utc_now_ms},
    vault::fill_wiki_defaults,
};

/// Phần giữ cảnh dự kiến và ý tưởng trong Quyển. Mọi lệnh xóa, lưu trữ, hoàn tác và xem trước Quyển dùng chung.
const VOLUME_HOOKS: &[&dyn VolumeLifecycleHook] = &[&TimelineVolumeLifecycle, &IdeaVolumeLifecycle];

#[tauri::command]
pub(crate) fn lib_shelf_list(
    state: State<'_, AppState>,
    req: LibShelfListReq,
) -> Result<LibShelfListRes, AppError> {
    n2_library::lib_shelf_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_story_create(
    state: State<'_, AppState>,
    req: LibStoryCreateReq,
) -> Result<LibStoryCreateRes, AppError> {
    let session = state.session()?;
    let res = n2_library::lib_story_create(&session.vault, req, utc_now_ms()?)?;
    // Bù cả kho, vì phạm vi Thư viện cũng có thể còn thiếu.
    fill_wiki_defaults(&session.vault);
    Ok(res)
}

#[tauri::command]
pub(crate) fn lib_story_get(
    state: State<'_, AppState>,
    req: LibStoryGetReq,
) -> Result<LibStoryGetRes, AppError> {
    n2_library::lib_story_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_volume_create(
    state: State<'_, AppState>,
    req: LibVolumeCreateReq,
) -> Result<LibVolumeCreateRes, AppError> {
    n2_library::lib_volume_create(&state.session()?.vault, req, utc_now_ms()?)
}

/// Mô-đun có mục đặt trong Quyển, hỏi trước khi bỏ một Quyển.
const VOLUME_HOOKS: &[&dyn VolumeLifecycleHook] = &[&TimelineVolumeLifecycle, &IdeaVolumeLifecycle];

/// Mô-đun nghe thứ tự kể đổi. Như `lib_chapter_move`, chưa có mô-đun nào nối.
const NARRATIVE_HOOKS: &[&dyn NarrativeChangeHook] = &[];

#[tauri::command]
pub(crate) fn lib_volume_delete(
    state: State<'_, AppState>,
    req: LibVolumeDeleteReq,
) -> Result<LibVolumeDeleteRes, AppError> {
    n2_library::lib_volume_delete_with_hooks(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        VOLUME_HOOKS,
    )
}

#[tauri::command]
pub(crate) fn lib_volume_delete_undo(
    state: State<'_, AppState>,
    req: LibVolumeDeleteUndoReq,
) -> Result<LibVolumeDeleteUndoRes, AppError> {
    n2_library::lib_volume_delete_undo(&state.session()?.vault, req, utc_now_ms()?, VOLUME_HOOKS)
}

#[tauri::command]
pub(crate) fn lib_chapter_create(
    state: State<'_, AppState>,
    req: LibChapterCreateReq,
) -> Result<LibChapterCreateRes, AppError> {
    n2_library::lib_chapter_create(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_chapter_list(
    state: State<'_, AppState>,
    req: LibChapterListReq,
) -> Result<LibChapterListRes, AppError> {
    n2_library::lib_chapter_list(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_chapter_move(
    state: State<'_, AppState>,
    req: LibChapterMoveReq,
) -> Result<LibChapterMoveRes, AppError> {
    n2_library::lib_chapter_move(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_chapters_move(
    state: State<'_, AppState>,
    req: LibChaptersMoveReq,
) -> Result<LibChaptersMoveRes, AppError> {
    n2_library::lib_chapters_move(&state.session()?.vault, req, utc_now_ms()?, NARRATIVE_HOOKS)
}

#[tauri::command]
pub(crate) fn lib_chapters_move_undo(
    state: State<'_, AppState>,
    req: LibChaptersMoveUndoReq,
) -> Result<LibChaptersMoveUndoRes, AppError> {
    n2_library::lib_chapters_move_undo(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        NARRATIVE_HOOKS,
        VOLUME_HOOKS,
    )
}

#[tauri::command]
pub(crate) fn lib_chapter_stages_get(
    state: State<'_, AppState>,
    req: LibChapterStagesGetReq,
) -> Result<LibChapterStagesGetRes, AppError> {
    n2_library::story_chapter_stages(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_story_update(
    state: State<'_, AppState>,
    req: LibStoryUpdateReq,
) -> Result<LibStoryUpdateRes, AppError> {
    n2_library::lib_story_update(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_volume_update(
    state: State<'_, AppState>,
    req: LibVolumeUpdateReq,
) -> Result<LibVolumeUpdateRes, AppError> {
    n2_library::lib_volume_update(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_chapter_update(
    state: State<'_, AppState>,
    req: LibChapterUpdateReq,
) -> Result<LibChapterUpdateRes, AppError> {
    n2_library::lib_chapter_update(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_doc_place_get(
    state: State<'_, AppState>,
    req: LibDocPlaceGetReq,
) -> Result<LibDocPlaceGetRes, AppError> {
    n2_library::lib_doc_place_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_draft_list(
    state: State<'_, AppState>,
    req: LibDraftListReq,
) -> Result<LibDraftListRes, AppError> {
    n2_library::lib_draft_list(&state.session()?.vault, req)
}

/// Dời Bản thảo độc lập vào Truyện. Viết xong rồi dời ngay thì khung chính còn giữ quyền của chính Doc đó, nên
/// trả quyền trước khi dời; chữ đã lưu ở chỗ cũ được sao lưu cùng Truyện nhận (P-B60).
#[tauri::command]
pub(crate) fn lib_draft_move(
    state: State<'_, AppState>,
    req: LibDraftMoveReq,
) -> Result<LibDraftMoveRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    let source = DocTarget {
        context_id: req.from_context_id,
        doc_id: req.doc_id,
    };
    let res = with_released_rights(&session, source, || {
        n2_library::lib_draft_move(&session.editor, req, now)
    })?;
    let context_id = res.context_id;
    session.automatic.note_moved(
        source,
        DocTarget {
            context_id,
            ..source
        },
    );
    Ok(res)
}

/// Tạo Chương từ bản thảo. Doc giữ nguyên ngữ cảnh nên quyền sửa đang giữ vẫn dùng được.
#[tauri::command]
pub(crate) fn lib_draft_to_chapter(
    state: State<'_, AppState>,
    req: LibDraftToChapterReq,
) -> Result<LibDraftToChapterRes, AppError> {
    n2_library::lib_draft_to_chapter(&state.session()?.vault, req, utc_now_ms()?)
}

use lilikan_core::{
    foundation::n2_library::{
        LibReviewListReq, LibReviewListRes, LibReviewResolveReq, LibReviewResolveRes,
        ReviewTargetNames,
    },
    modules::{m01_idea::IdeaReviewNames, m02_wiki::WikiReviewNames, m04_tl::TimelineReviewNames},
};

const REVIEW_NAMES: &[&dyn ReviewTargetNames] =
    &[&IdeaReviewNames, &WikiReviewNames, &TimelineReviewNames];

#[tauri::command]
pub(crate) fn lib_review_list(
    state: State<'_, AppState>,
    req: LibReviewListReq,
) -> Result<LibReviewListRes, AppError> {
    n2_library::lib_review_list(&state.session()?.vault, req, REVIEW_NAMES)
}

#[tauri::command]
pub(crate) fn lib_review_resolve(
    state: State<'_, AppState>,
    req: LibReviewResolveReq,
) -> Result<LibReviewResolveRes, AppError> {
    n2_library::lib_review_resolve(&state.session()?.vault, req, utc_now_ms()?, REVIEW_NAMES)
}

#[cfg(test)]
mod tests {
    use lilikan_core::{
        common::id::OpId,
        foundation::{
            n1_vault::storage::Vault,
            n2_library::VolumeDeleteMode,
            n6_framework::configuration::{
                CfgModuleSetReq, ModuleChange, ModuleLevel, ScopeTarget, cfg_module_set,
            },
        },
        modules::{
            m01_idea::{CreateIdea, create_idea, idea_volume, place_idea_in_volume, read_idea},
            m04_tl::{
                ArcTarget, SceneFields, ScenePosition, add_arc_member, create_arc, create_scene,
                create_timeline, read_timeline,
            },
        },
    };
    use serde_json::json;
    use tauri::{
        Manager, WebviewWindowBuilder,
        ipc::{CallbackFn, InvokeBody},
        test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets},
        webview::InvokeRequest,
    };

    use super::*;

    #[test]
    fn deleting_volume_moves_timeline_scenes_through_ipc() {
        // Nghiệm thu P-A32 ca 1 và B2: Quyển chỉ có cảnh đi qua lệnh Tauri thật.
        assert_volume_lifecycle_through_ipc(false);
    }

    #[test]
    fn archiving_volume_moves_timeline_scenes_through_ipc() {
        // Nghiệm thu P-A32 ca 2 và B2: cảnh về Truyện, Chương vẫn Lưu trữ cùng Quyển.
        assert_volume_lifecycle_through_ipc(true);
    }

    fn assert_volume_lifecycle_through_ipc(archive: bool) {
        let root = tempfile::tempdir().unwrap();
        let workspace = root.path().join("vault");
        std::fs::create_dir(&workspace).unwrap();
        let vault = Vault::open(&workspace).unwrap();
        let state = AppState::new(root.path().join("app"), Box::new(|| None), None);
        state.keep_session(None, vault.clone()).unwrap();
        let app = crate::register_commands(mock_builder())
            .build(mock_context(noop_assets()))
            .unwrap();
        app.manage(state);
        let webview = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();

        let story_id = lib_story_create(app.state(), LibStoryCreateReq { op_id: OpId::new() })
            .unwrap()
            .story_id;
        let context_id = lib_story_get(app.state(), LibStoryGetReq { story_id })
            .unwrap()
            .context_id;
        let volume_id = lib_volume_create(
            app.state(),
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id,
            },
        )
        .unwrap()
        .volume_id;
        let chapter = archive.then(|| {
            lib_chapter_create(
                app.state(),
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id,
                    context_id: Some(context_id),
                    volume_id: Some(volume_id),
                },
            )
            .unwrap()
            .chapter_id
        });
        let now = utc_now_ms().unwrap();
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story_id),
                change: ModuleChange::Module {
                    module_code: "m04_tl".into(),
                    level: ModuleLevel::Basic.into(),
                },
            },
            now,
        )
        .unwrap();
        let timeline = create_timeline(&vault, context_id, OpId::new(), "Tuyến kể")
            .unwrap()
            .key;
        let arc = create_arc(&vault, context_id, OpId::new(), "Arc", None, now).unwrap();
        for title in ["Mở đầu", "Đổi hướng"] {
            let scene = create_scene(
                &vault,
                timeline,
                OpId::new(),
                SceneFields {
                    title,
                    summary: None,
                    type_code: None,
                },
                ScenePosition {
                    volume_id: Some(volume_id),
                    before_scene_id: None,
                },
                now,
            )
            .unwrap();
            add_arc_member(
                &vault,
                context_id,
                arc,
                OpId::new(),
                ArcTarget::Scene(scene),
            )
            .unwrap();
        }
        // Nghiệm thu P-M17 B1: cả Ý tưởng và cảnh đi qua lệnh Quyển hiện có.
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story_id),
                change: ModuleChange::Feature {
                    feature_key: "idea.quick".into(),
                    enabled: true.into(),
                },
            },
            now,
        )
        .unwrap();
        let idea = create_idea(
            &vault,
            CreateIdea {
                op_id: OpId::new(),
                scope_id: story_id.0,
                title: None,
                body: "Ý đặt theo Quyển.",
            },
            now,
        )
        .unwrap();
        place_idea_in_volume(&vault, OpId::new(), idea, context_id, volume_id, now).unwrap();
        let before = read_timeline(&vault, timeline).unwrap();
        assert_eq!(before.volumes[0].volume_id, volume_id);
        assert_eq!(before.volumes[0].planned_scenes.len(), 2);
        assert!(before.unallocated.is_empty());
        let request = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id,
            volume_id,
            context_id: Some(context_id),
            mode: archive.then_some(VolumeDeleteMode::Archive),
        };
        let response: LibVolumeDeleteRes = get_ipc_response(
            &webview,
            InvokeRequest {
                cmd: "lib_volume_delete".into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(windows) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: InvokeBody::Json(json!({ "req": request })),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .expect("volume lifecycle command failed")
        .deserialize()
        .unwrap();

        assert_eq!(response.volume_id, volume_id);
        assert_eq!(response.archived, archive);
        assert_eq!(idea_volume(&vault, idea, context_id).unwrap(), None);
        assert_eq!(read_idea(&vault, idea).unwrap().body, "Ý đặt theo Quyển.");
        let after = read_timeline(&vault, timeline).unwrap();
        assert!(after.volumes.is_empty());
        assert_eq!(after.unallocated, before.volumes[0].planned_scenes);
        if let Some(chapter) = chapter {
            let object = vault.read_object(chapter.0).unwrap().unwrap();
            assert_eq!(object.archive_op_id, Some(request.op_id.0));
        }
        app.state::<AppState>().close_vault();
    }
}

use lilikan_core::{
    foundation::n2_library::{
        LibProgressConfirmReq, LibProgressConfirmRes, LibProgressGetReq, LibProgressGetRes,
        LibProgressRevokeReq, LibProgressRevokeRes, LibProgressUndoReq, LibProgressUndoRes,
    },
    modules::m09_pub,
};

#[tauri::command]
pub(crate) fn lib_progress_get(
    state: State<'_, AppState>,
    req: LibProgressGetReq,
) -> Result<LibProgressGetRes, AppError> {
    n2_library::lib_progress_get(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_progress_confirm(
    state: State<'_, AppState>,
    req: LibProgressConfirmReq,
) -> Result<LibProgressConfirmRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    match req.stage_code.as_str() {
        "ready" | "published" => m09_pub::confirm_untargeted(&session.vault, req, now),
        _ => n2_library::lib_progress_confirm(&session.vault, req, now),
    }
}

#[tauri::command]
pub(crate) fn lib_progress_revoke(
    state: State<'_, AppState>,
    req: LibProgressRevokeReq,
) -> Result<LibProgressRevokeRes, AppError> {
    m09_pub::lib_progress_revoke(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_progress_undo(
    state: State<'_, AppState>,
    req: LibProgressUndoReq,
) -> Result<LibProgressUndoRes, AppError> {
    m09_pub::lib_progress_undo(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn vault_archive_list(
    state: State<'_, AppState>,
    req: VaultArchiveListReq,
) -> Result<VaultArchiveListRes, AppError> {
    n2_library::vault_archive_list(&state.session()?.vault, req, REVIEW_NAMES)
}
#[tauri::command]
pub(crate) fn vault_archive_preview(
    state: State<'_, AppState>,
    req: VaultArchivePreviewReq,
) -> Result<VaultArchivePreviewRes, AppError> {
    n2_library::vault_archive_preview(&state.session()?.vault, req, VOLUME_HOOKS)
}
#[tauri::command]
pub(crate) fn vault_archive(
    state: State<'_, AppState>,
    req: VaultArchiveReq,
) -> Result<VaultArchiveRes, AppError> {
    let session = state.session()?;
    // Chỉ khung Chính đăng ký quyền ở Session. Quyền của khung khác vẫn do Editor kiểm.
    let held = session
        .lock_grant()?
        .as_ref()
        .map(|grant| grant.target)
        .filter(|target| target.doc_id.0 == req.object_id);
    let archive = || {
        n2_library::vault_archive(
            &session.vault,
            &session.editor,
            req,
            utc_now_ms()?,
            VOLUME_HOOKS,
        )
    };
    match held {
        Some(target) => with_released_rights(&session, target, archive),
        None => archive(),
    }
}
#[tauri::command]
pub(crate) fn vault_restore(
    state: State<'_, AppState>,
    req: VaultRestoreReq,
) -> Result<VaultRestoreRes, AppError> {
    n2_library::vault_restore(&state.session()?.vault, req, utc_now_ms()?)
}
