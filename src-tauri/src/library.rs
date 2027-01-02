//! Lệnh `lib_*` của N2. Mỗi lệnh gọi đúng một ca dùng lõi trên kho đang mở; mutation nhận mốc UTC từ adapter.

use lilikan_core::{
    common::error::AppError,
    foundation::{
        n2_library::{
            self, LibChapterCreateReq, LibChapterCreateRes, LibChapterListReq, LibChapterListRes,
            LibChapterMoveReq, LibChapterMoveRes, LibChapterSplitPreviewReq,
            LibChapterSplitPreviewRes, LibChapterSplitReq, LibChapterSplitRes,
            LibChapterSplitUndoReq, LibChapterSplitUndoRes, LibChapterStagesGetReq,
            LibChapterStagesGetRes, LibChapterUpdateReq, LibChapterUpdateRes, LibChaptersMoveReq,
            LibChaptersMoveRes, LibChaptersMoveUndoReq, LibChaptersMoveUndoRes, LibDocOriginGetReq,
            LibDocOriginGetRes, LibDocPlaceGetReq, LibDocPlaceGetRes, LibDraftCopyReq,
            LibDraftCopyRes, LibDraftCopyUndoReq, LibDraftCopyUndoRes, LibDraftListReq,
            LibDraftListRes, LibDraftMoveReq, LibDraftMoveRes, LibDraftToChapterReq,
            LibDraftToChapterRes, LibDraftToChapterUndoReq, LibDraftToChapterUndoRes,
            LibDraftsMoveReq, LibDraftsMoveRes, LibDraftsMoveUndoReq, LibDraftsMoveUndoRes,
            LibShelfListReq, LibShelfListRes, LibStoryCreateReq, LibStoryCreateRes, LibStoryGetReq,
            LibStoryGetRes, LibStoryUpdateReq, LibStoryUpdateRes, LibVolumeChaptersMoveReq,
            LibVolumeChaptersMoveRes, LibVolumeCreateReq, LibVolumeCreateRes, LibVolumeDeleteReq,
            LibVolumeDeleteRes, LibVolumeDeleteUndoReq, LibVolumeDeleteUndoRes, LibVolumeMoveReq,
            LibVolumeMoveRes, LibVolumeUpdateReq, LibVolumeUpdateRes, VaultArchiveDocGetReq,
            VaultArchiveDocGetRes, VaultArchiveListReq, VaultArchiveListRes,
            VaultArchivePreviewReq, VaultArchivePreviewRes, VaultArchiveReq, VaultArchiveRes,
            VaultRestoreReq, VaultRestoreRes,
        },
        n3_editor::DocTarget,
    },
};
use tauri::State;

use crate::{
    editor::{retry_with_released_rights, with_released_rights},
    module_hooks::{
        DRAFT_CHAPTER, DRAFT_MOVE, DRAFT_REFERENCES, NARRATIVE, TEXT_MOVE, VOLUME, narrative,
    },
    state::{AppState, utc_now_ms},
    vault::fill_wiki_defaults,
};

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
    n2_library::lib_volume_create_with_hooks(&state.session()?.vault, req, utc_now_ms()?, VOLUME)
}

#[tauri::command]
pub(crate) fn lib_volume_move(
    state: State<'_, AppState>,
    req: LibVolumeMoveReq,
) -> Result<LibVolumeMoveRes, AppError> {
    n2_library::lib_volume_move(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_volume_chapters_move(
    state: State<'_, AppState>,
    req: LibVolumeChaptersMoveReq,
) -> Result<LibVolumeChaptersMoveRes, AppError> {
    n2_library::lib_volume_chapters_move(&state.session()?.vault, req, utc_now_ms()?, NARRATIVE)
}

#[tauri::command]
pub(crate) fn lib_volume_delete(
    state: State<'_, AppState>,
    req: LibVolumeDeleteReq,
) -> Result<LibVolumeDeleteRes, AppError> {
    let hooks = narrative(req.hide_turns);
    n2_library::lib_volume_delete_with_narrative_hooks(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        VOLUME,
        hooks,
    )
}

#[tauri::command]
pub(crate) fn lib_volume_delete_undo(
    state: State<'_, AppState>,
    req: LibVolumeDeleteUndoReq,
) -> Result<LibVolumeDeleteUndoRes, AppError> {
    n2_library::lib_volume_delete_undo(&state.session()?.vault, req, utc_now_ms()?, VOLUME)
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
    n2_library::lib_chapter_move_with_hooks(&state.session()?.vault, req, utc_now_ms()?, NARRATIVE)
}

#[tauri::command]
pub(crate) fn lib_chapters_move(
    state: State<'_, AppState>,
    req: LibChaptersMoveReq,
) -> Result<LibChaptersMoveRes, AppError> {
    n2_library::lib_chapters_move(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        NARRATIVE,
        VOLUME,
    )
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
        NARRATIVE,
        VOLUME,
    )
}

#[tauri::command]
pub(crate) fn lib_chapter_split_preview(
    state: State<'_, AppState>,
    req: LibChapterSplitPreviewReq,
) -> Result<LibChapterSplitPreviewRes, AppError> {
    n2_library::lib_chapter_split_preview(&state.session()?.vault, &req, TEXT_MOVE)
}

/// Chia Chương (P-A99). Giao diện đã lưu xong mới gọi; khung chính trả quyền trước, như lúc dời bản thảo, để
/// lượt lưu sau không ghi lại cả bài cũ. Chia không thành thì khung nhận lại quyền.
#[tauri::command]
pub(crate) fn lib_chapter_split(
    state: State<'_, AppState>,
    req: LibChapterSplitReq,
) -> Result<LibChapterSplitRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    let source = DocTarget {
        context_id: req.point.context_id,
        doc_id: req.point.doc_id,
    };
    with_released_rights(&session, &[source], || {
        n2_library::lib_chapter_split(&session.editor, &req, now, TEXT_MOVE, NARRATIVE)
    })
}

/// Hoàn tác lượt chia (P-A99). Khung đang mở một trong hai Chương trả quyền trước, như lúc chia.
#[tauri::command]
pub(crate) fn lib_chapter_split_undo(
    state: State<'_, AppState>,
    req: LibChapterSplitUndoReq,
) -> Result<LibChapterSplitUndoRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    let halves = n2_library::split_docs(&session.vault, req.split_op_id)?;
    with_released_rights(&session, &halves, || {
        n2_library::lib_chapter_split_undo(&session.editor, req, now, TEXT_MOVE, NARRATIVE)
    })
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
    // Bản dịch đi cùng cũng đổi chỗ, nên trả quyền và báo sao lưu cho cả nhóm.
    let sources = n2_library::draft_with_companions(&session.vault, source, DRAFT_MOVE)?;
    let res = with_released_rights(&session, &sources, || {
        n2_library::lib_draft_move(&session.editor, req, now, DRAFT_MOVE)
    })?;
    let context_id = res.context_id;
    for source in sources {
        session.automatic.note_moved(
            source,
            DocTarget {
                context_id,
                ..source
            },
        );
    }
    Ok(res)
}

/// Dời nhiều Bản thảo trong một lượt (P-A97). Rời Thư viện thì trả quyền của khung chính trước như dời một bản;
/// dời trong cùng Truyện không đổi ngữ cảnh nên quyền sửa đang giữ vẫn dùng được.
#[tauri::command]
pub(crate) fn lib_drafts_move(
    state: State<'_, AppState>,
    req: LibDraftsMoveReq,
) -> Result<LibDraftsMoveRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    let sources = n2_library::drafts_leaving_library(&session.vault, &req, DRAFT_MOVE)?;
    let res = with_released_rights(&session, &sources, || {
        n2_library::lib_drafts_move(&session.editor, req, now, DRAFT_MOVE)
    })?;
    let context_id = res.context_id;
    for source in sources {
        session.automatic.note_moved(
            source,
            DocTarget {
                context_id,
                ..source
            },
        );
    }
    Ok(res)
}

/// Hoàn tác cả lượt dời nhiều Bản thảo (P-A97). Bản về lại Thư viện thì khung chính trả quyền trước, như lúc dời đi.
#[tauri::command]
pub(crate) fn lib_drafts_move_undo(
    state: State<'_, AppState>,
    req: LibDraftsMoveUndoReq,
) -> Result<LibDraftsMoveUndoRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    let returning = n2_library::drafts_returning_to_library(&session.vault, req.move_op_id)?;
    let sources: Vec<_> = returning.iter().map(|(source, _)| *source).collect();
    let res = with_released_rights(&session, &sources, || {
        n2_library::lib_drafts_move_undo(&session.editor, req, now, DRAFT_MOVE)
    })?;
    for (source, target) in returning {
        session.automatic.note_moved(source, target);
    }
    Ok(res)
}

/// Tạo Chương từ bản thảo. Doc giữ nguyên ngữ cảnh nên quyền sửa đang giữ vẫn dùng được.
#[tauri::command]
pub(crate) fn lib_draft_to_chapter(
    state: State<'_, AppState>,
    req: LibDraftToChapterReq,
) -> Result<LibDraftToChapterRes, AppError> {
    n2_library::lib_draft_to_chapter_with_hooks(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        DRAFT_CHAPTER,
    )
}

/// Hoàn tác «Tạo Chương từ bản thảo» (P-G44). Doc giữ nguyên ngữ cảnh nên quyền sửa đang giữ vẫn dùng được.
#[tauri::command]
pub(crate) fn lib_draft_to_chapter_undo(
    state: State<'_, AppState>,
    req: LibDraftToChapterUndoReq,
) -> Result<LibDraftToChapterUndoRes, AppError> {
    n2_library::lib_draft_to_chapter_undo(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        NARRATIVE,
        DRAFT_REFERENCES,
    )
}

/// Sao chép Bản thảo (P-G44). Bản sao có chữ mà không qua lượt lưu nào, nên báo sao lưu tự động như vừa lưu.
#[tauri::command]
pub(crate) fn lib_draft_copy(
    state: State<'_, AppState>,
    req: LibDraftCopyReq,
) -> Result<LibDraftCopyRes, AppError> {
    let session = state.session()?;
    let res = n2_library::lib_draft_copy(
        &session.vault,
        req,
        utc_now_ms()?,
        DRAFT_CHAPTER,
        DRAFT_REFERENCES,
    )?;
    session.automatic.note_saved(DocTarget {
        context_id: res.context_id,
        doc_id: res.doc_id,
    });
    Ok(res)
}

/// Hoàn tác lượt sao (P-G44). Bản sao đang mở ở khung chính thì trả quyền trước; lõi vẫn từ chối khi nó đã có chữ mới.
#[tauri::command]
pub(crate) fn lib_draft_copy_undo(
    state: State<'_, AppState>,
    req: LibDraftCopyUndoReq,
) -> Result<LibDraftCopyUndoRes, AppError> {
    let session = state.session()?;
    let now = utc_now_ms()?;
    let copy: Vec<_> = n2_library::copied_draft(&session.vault, req.target_op_id)?
        .into_iter()
        .collect();
    with_released_rights(&session, &copy, || {
        n2_library::lib_draft_copy_undo(&session.editor, req, now, DRAFT_REFERENCES)
    })
}

#[tauri::command]
pub(crate) fn lib_doc_origin_get(
    state: State<'_, AppState>,
    req: LibDocOriginGetReq,
) -> Result<LibDocOriginGetRes, AppError> {
    n2_library::lib_doc_origin_get(&state.session()?.vault, req)
}

use lilikan_core::{
    foundation::n2_library::{
        LibReviewListReq, LibReviewListRes, LibReviewResolveReq, LibReviewResolveRes,
        ReviewItemPlaces, ReviewTargetNames,
    },
    modules::{
        m01_idea::IdeaReviewNames,
        m02_wiki::{WikiReadProvider, WikiReviewNames},
        m04_tl::{TimelineArcReviewNames, TimelineReviewNames},
        m06_prop::{PropositionReviewNames, PropositionReviewPlaces},
        m07_facts::FactReviewPlaces,
    },
};

/// Loại có tên ở đây cũng là loại Lưu trữ biết hiện. Arc chỉ có ở Lưu trữ: Cần xử lý không có việc
/// nào nhắm Arc.
const ARCHIVE_NAMES: &[&dyn ReviewTargetNames] = &[
    &IdeaReviewNames,
    &WikiReviewNames,
    &TimelineReviewNames,
    &TimelineArcReviewNames,
    &PropositionReviewNames,
];
pub(crate) const REVIEW_NAMES: &[&dyn ReviewTargetNames] = &[
    &IdeaReviewNames,
    &WikiReviewNames,
    &TimelineReviewNames,
    &PropositionReviewNames,
];
/// Mô-đun tính Chương, Quyển của việc. Việc thiếu giờ của M5 có đích là cảnh nên Timeline trả lời.
pub(crate) const REVIEW_PLACES: &[&dyn ReviewItemPlaces] = &[
    &IdeaReviewNames,
    &WikiReviewNames,
    &TimelineReviewNames,
    &PropositionReviewPlaces(&TimelineReviewNames),
    &FactReviewPlaces {
        scenes: &TimelineReviewNames,
        wiki: &WikiReadProvider,
    },
];

#[tauri::command]
pub(crate) fn lib_review_list(
    state: State<'_, AppState>,
    req: LibReviewListReq,
) -> Result<LibReviewListRes, AppError> {
    n2_library::lib_review_list(&state.session()?.vault, req, REVIEW_NAMES, REVIEW_PLACES)
}

#[tauri::command]
pub(crate) fn lib_review_resolve(
    state: State<'_, AppState>,
    req: LibReviewResolveReq,
) -> Result<LibReviewResolveRes, AppError> {
    n2_library::lib_review_resolve(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        REVIEW_NAMES,
        REVIEW_PLACES,
    )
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
    // Tên riêng để ca quét điểm nối (P-A84) không nhầm lệnh Tauri này với `lib_volume_create` của lõi.
    use super::lib_volume_create as create_volume_command;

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
        let volume_id = create_volume_command(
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
            hide_turns: None,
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
        LibProgressConfirmManyPreviewReq, LibProgressConfirmManyPreviewRes,
        LibProgressConfirmManyReq, LibProgressConfirmManyRes, LibProgressConfirmManyUndoReq,
        LibProgressConfirmManyUndoRes, LibProgressConfirmReq, LibProgressConfirmRes,
        LibProgressGetReq, LibProgressGetRes, LibProgressRevokeReq, LibProgressRevokeRes,
        LibProgressUndoReq, LibProgressUndoRes,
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
pub(crate) fn lib_progress_confirm_many_preview(
    state: State<'_, AppState>,
    req: LibProgressConfirmManyPreviewReq,
) -> Result<LibProgressConfirmManyPreviewRes, AppError> {
    n2_library::lib_progress_confirm_many_preview(&state.session()?.vault, req)
}

#[tauri::command]
pub(crate) fn lib_progress_confirm_many(
    state: State<'_, AppState>,
    req: LibProgressConfirmManyReq,
) -> Result<LibProgressConfirmManyRes, AppError> {
    n2_library::lib_progress_confirm_many(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn lib_progress_confirm_many_undo(
    state: State<'_, AppState>,
    req: LibProgressConfirmManyUndoReq,
) -> Result<LibProgressConfirmManyUndoRes, AppError> {
    n2_library::lib_progress_confirm_many_undo(&state.session()?.vault, req, utc_now_ms()?)
}

#[tauri::command]
pub(crate) fn vault_archive_list(
    state: State<'_, AppState>,
    req: VaultArchiveListReq,
) -> Result<VaultArchiveListRes, AppError> {
    n2_library::vault_archive_list(&state.session()?.vault, req, ARCHIVE_NAMES)
}
#[tauri::command]
pub(crate) fn vault_archive_doc_get(
    state: State<'_, AppState>,
    req: VaultArchiveDocGetReq,
) -> Result<VaultArchiveDocGetRes, AppError> {
    n2_library::vault_archive_doc_get(&state.session()?.vault, req)
}
#[tauri::command]
pub(crate) fn vault_archive_preview(
    state: State<'_, AppState>,
    req: VaultArchivePreviewReq,
) -> Result<VaultArchivePreviewRes, AppError> {
    n2_library::vault_archive_preview(&state.session()?.vault, req, VOLUME)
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
    let hooks = narrative(req.hide_turns);
    let archive = || {
        n2_library::vault_archive_with_hooks(
            &session.vault,
            &session.editor,
            req,
            utc_now_ms()?,
            VOLUME,
            hooks,
            DRAFT_MOVE,
        )
    };
    match held {
        Some(target) => with_released_rights(&session, &[target], archive),
        // Cất Truyện, hay cất nháp kèm bản dịch: khung chính có thể còn giữ một Doc bên trong.
        None => retry_with_released_rights(&session, archive),
    }
}
#[tauri::command]
pub(crate) fn vault_restore(
    state: State<'_, AppState>,
    req: VaultRestoreReq,
) -> Result<VaultRestoreRes, AppError> {
    n2_library::vault_restore_with_hooks(
        &state.session()?.vault,
        req,
        utc_now_ms()?,
        VOLUME,
        NARRATIVE,
        DRAFT_MOVE,
    )
}
