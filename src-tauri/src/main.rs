#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod backup;
mod calendar;
mod configuration;
mod diagnostics;
mod editor;
mod idea;
mod image;
mod import_export;
mod jobs;
mod journal;
mod journey;
mod layout;
mod library;
mod module_hooks;
mod proposition;
mod publishing;
mod relation;
mod search;
mod state;
#[cfg(test)]
mod tests;
mod timeline;
mod translation;
mod vault;
mod version;
mod wiki;
mod window_recovery;
mod window_state;

use std::{num::NonZeroUsize, path::PathBuf, time::Instant};

use lilikan_core::{
    common::{
        core_text::{ShellText, Text, TextLanguage, core_text},
        error::AppError,
    },
    foundation::n6_framework::diagnostics::{Recorder, RunKind},
};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::DialogExt;

use crate::state::{AppState, FilesPicker, FolderPicker, HomeFolders, SavePicker};

const DEFAULTS: &str = include_str!("../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml");

/// Giá trị nguyên `gia_tri` của `[section] key` trong `tham_so_mac_dinh.toml`. Tệp tham số được nhúng
/// lúc biên dịch; thiếu hoặc sai khóa trả `internal.bug`.
pub(crate) fn default_parameter(section: &str, key: &str) -> Result<i64, AppError> {
    let defaults: toml::Table = DEFAULTS.parse().map_err(|error: toml::de::Error| {
        AppError::new("internal.bug").with_detail(error.to_string())
    })?;
    defaults
        .get(section)
        .and_then(|section| section.get(key))
        .and_then(|entry| entry.get("gia_tri"))
        .and_then(toml::Value::as_integer)
        .ok_or_else(|| {
            AppError::new("internal.bug")
                .with_detail(format!("tham_so_mac_dinh.toml: invalid [{section}] {key}"))
        })
}

/// Sức chứa hàng đợi của bộ ghi chẩn đoán theo `[chan_doan] hang_doi_chan_doan` (B05-Q2).
fn diagnostics_queue_capacity() -> Result<NonZeroUsize, AppError> {
    let value = default_parameter("chan_doan", "hang_doi_chan_doan")?;
    usize::try_from(value)
        .ok()
        .and_then(NonZeroUsize::new)
        .ok_or_else(|| {
            AppError::new("internal.bug")
                .with_detail("tham_so_mac_dinh.toml: invalid [chan_doan] hang_doi_chan_doan")
        })
}

fn register_commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        vault::vault_open,
        vault::vault_last_get,
        vault::vault_app_info_get,
        vault::known::vault_registry_list,
        vault::known::vault_registry_set_primary,
        vault::desktop::vault_folder_pick,
        vault::desktop::vault_folder_show,
        vault::replaced::vault_workspace_check,
        vault::replaced::vault_replaced_folder_show,
        vault::desktop::vault_job_folder_show,
        vault::vault_status,
        backup::automatic::vault_backup_auto,
        backup::manual::vault_backup_list,
        backup::manual::vault_backup_now,
        backup::vault_backup_restore,
        configuration::cfg_local_get,
        configuration::cfg_local_set,
        configuration::cfg_scope_get,
        configuration::cfg_scope_set,
        configuration::cfg_tools_change,
        configuration::cfg_tools_get,
        backup::vault_folder_relink,
        backup::vault_rebuild_folder,
        jobs::vault_job_status,
        jobs::vault_job_cancel,
        import_export::vault_chapter_markdown_get,
        import_export::vault_export,
        import_export::vault_package_export,
        import_export::vault_import_preview,
        import_export::vault_import,
        import_export::vault_file_import_preview,
        import_export::vault_file_import,
        import_export::vault_file_import_discard,
        image::lib_image_import,
        image::lib_image_list,
        image::lib_image_read,
        library::lib_shelf_list,
        library::lib_story_create,
        idea::idea_create,
        idea::idea_update,
        idea::idea_get,
        idea::idea_list,
        idea::idea_lifecycle_set,
        idea::idea_archive,
        idea::idea_restore,
        idea::idea_tag_list,
        idea::idea_tag_create,
        idea::idea_tag_link,
        idea::idea_tag_rename,
        idea::idea_tag_remove,
        idea::idea_use_list,
        idea::idea_use_attach,
        idea::idea_use_set,
        idea::idea_use_detach,
        idea::idea_use_restore,
        idea::idea_share,
        idea::idea_unshare,
        idea::idea_copy,
        idea::idea_draft_create,
        idea::idea_review_open,
        idea::idea_review_begin,
        idea::idea_review_next,
        idea::idea_review_rate,
        idea::idea_review_undo,
        idea::idea_review_close,
        wiki::wiki_section_add,
        wiki::wiki_section_create,
        wiki::wiki_section_body_create,
        wiki::wiki_section_move,
        wiki::wiki_section_rename,
        wiki::wiki_section_hidden_set,
        wiki::wiki_attribute_set,
        wiki::wiki_definition_create,
        wiki::wiki_definition_list,
        wiki::wiki_merge_list,
        wiki::wiki_merge_preview,
        wiki::wiki_merge_undo,
        wiki::wiki_option_add,
        wiki::wiki_option_list,
        wiki::wiki_profile_create,
        wiki::wiki_profile_get,
        wiki::wiki_profile_list,
        wiki::wiki_profile_merge,
        wiki::wiki_profile_find,
        wiki::wiki_profile_rename,
        wiki::wiki_profile_summary_set,
        wiki::wiki_profile_types_set,
        wiki::wiki_profile_tag_set,
        wiki::wiki_tag_list,
        wiki::wiki_profile_volume_set,
        wiki::wiki_profile_archive,
        wiki::wiki_profile_restore,
        wiki::wiki_profile_share,
        wiki::wiki_profile_unshare,
        wiki::wiki_profile_copy,
        wiki::wiki_profile_take_over_preview,
        wiki::wiki_profile_take_over_undo,
        wiki::wiki_alias_add,
        wiki::wiki_alias_edit,
        wiki::wiki_alias_remove,
        wiki::wiki_text_link_list,
        wiki::wiki_text_link_decide,
        wiki::wiki_text_link_relink,
        wiki::wiki_citation_add,
        wiki::wiki_citation_remove,
        wiki::wiki_citation_list,
        wiki::wiki_candidate_list,
        wiki::wiki_candidate_decide,
        wiki::wiki_review_next,
        wiki::wiki_idea_adopt,
        wiki::wiki_idea_adoption_list,
        timeline::tl_view_get,
        timeline::tl_timeline_all_list,
        timeline::tl_timeline_create,
        timeline::tl_timeline_rename,
        timeline::tl_timeline_list,
        timeline::tl_chapter_scenes_get,
        timeline::tl_narrative_list,
        timeline::tl_scene_create,
        timeline::tl_scene_create_from_text,
        timeline::tl_scene_update,
        timeline::tl_scene_move,
        timeline::tl_scene_archive,
        timeline::tl_scene_restore,
        timeline::tl_arc_create,
        timeline::tl_arc_update,
        timeline::tl_arc_member_add,
        timeline::tl_arc_member_remove,
        timeline::tl_arc_save,
        timeline::tl_arc_archive,
        timeline::tl_arc_restore,
        relation::rel_type_seed,
        relation::rel_type_list,
        relation::rel_type_create,
        relation::rel_type_removal_preview,
        relation::rel_type_remove,
        relation::rel_type_restore,
        relation::rel_list,
        relation::rel_create,
        relation::rel_update,
        relation::rel_spans_set,
        relation::rel_transfer,
        relation::rel_transfer_undo,
        relation::rel_removal_preview,
        relation::rel_remove,
        relation::rel_restore,
        relation::rel_removed_list,
        relation::rel_family_get,
        relation::rel_kinship_get,
        relation::rel_place_tree,
        relation::rel_occupants_list,
        relation::rel_rank_system_list,
        relation::rel_rank_system_create,
        relation::rel_rank_system_rename,
        relation::rel_rank_system_archive,
        relation::rel_rank_system_restore,
        relation::rel_rank_levels_set,
        relation::rel_rank_history_get,
        relation::rel_rank_at_get,
        relation::rel_rank_holders_get,
        relation::rel_rank_holding_add,
        relation::rel_rank_holding_update,
        relation::rel_rank_holding_remove,
        relation::rel_skill_tree_list,
        relation::rel_skill_tree_get,
        relation::rel_skill_at_get,
        relation::rel_skill_tree_create,
        relation::rel_skill_tree_rename,
        relation::rel_skill_tree_archive,
        relation::rel_skill_tree_restore,
        relation::rel_skill_history_get,
        relation::rel_skill_save,
        relation::rel_skill_remove,
        relation::rel_skill_prereqs_set,
        relation::rel_skill_record_add,
        relation::rel_skill_record_remove,
        calendar::cal_list,
        calendar::cal_get,
        calendar::cal_template_list,
        calendar::cal_create,
        calendar::cal_update,
        calendar::cal_rebuild,
        calendar::cal_rebuild_undo,
        calendar::cal_removal_preview,
        calendar::cal_remove,
        calendar::cal_restore,
        calendar::cal_convert,
        calendar::cal_scene_time_list,
        calendar::cal_scene_time_set,
        calendar::cal_scene_time_clear,
        calendar::cal_scene_time_restore,
        calendar::cal_scene_time_preview,
        calendar::cal_event_list,
        calendar::cal_event_create,
        calendar::cal_event_update,
        calendar::cal_event_archive,
        calendar::cal_event_restore,
        calendar::cal_event_time_set,
        calendar::cal_event_order_set,
        calendar::cal_event_scene_link,
        calendar::cal_event_scene_unlink,
        calendar::cal_event_conflict_get,
        calendar::cal_origin_get,
        calendar::cal_origin_set,
        proposition::prop_list,
        proposition::prop_get,
        proposition::prop_create,
        proposition::prop_question_set,
        proposition::prop_note_set,
        proposition::prop_archive,
        proposition::prop_restore,
        proposition::prop_answer_add,
        proposition::prop_answer_revise,
        proposition::prop_answer_final_set,
        proposition::prop_answer_remove,
        proposition::prop_participant_add,
        proposition::prop_participant_remove,
        proposition::prop_turn_list,
        proposition::prop_turn_create,
        proposition::prop_turn_update,
        proposition::prop_turn_remove,
        proposition::prop_turn_restore,
        proposition::prop_turn_hidden_set,
        proposition::prop_orphan_hidden_set,
        proposition::prop_chapter_turns_count,
        proposition::prop_turn_order_set,
        proposition::prop_table_get,
        proposition::prop_closing_get,
        proposition::prop_closing_suggest,
        proposition::prop_close,
        proposition::prop_reopen,
        proposition::prop_closing_keep,
        proposition::prop_closing_restore,
        journey::jour_session_list,
        journey::jour_note_list,
        journey::jour_note_add,
        journey::jour_note_edit,
        journey::jour_note_delete,
        journey::jour_milestone_list,
        journey::jour_milestone_create,
        journey::jour_milestone_rename,
        journey::jour_milestone_reached_set,
        journey::jour_milestone_hidden_set,
        journey::jour_pin_list,
        journey::jour_pin_add,
        journey::jour_pin_remove,
        journey::jour_goal_list,
        journey::jour_goal_progress_get,
        journey::jour_goal_create,
        journey::jour_goal_target_set,
        journey::jour_goal_paused_set,
        journey::jour_goal_archive,
        journey::jour_goal_restore,
        journey::jour_goal_pin_list,
        journey::jour_goal_pin_add,
        journey::jour_goal_pin_remove,
        journey::jour_goal_pin_sort,
        journey::jour_pin_sort,
        journey::jour_output_get,
        publishing::pub_target_create,
        publishing::pub_target_rename,
        publishing::pub_target_default_get,
        publishing::pub_target_default_set,
        publishing::pub_readiness_confirm,
        publishing::pub_readiness_revoke,
        publishing::pub_record_add,
        publishing::pub_record_bind,
        publishing::pub_record_update,
        publishing::pub_record_void,
        publishing::pub_record_restore,
        publishing::pub_record_add_many,
        publishing::pub_record_list,
        publishing::pub_progress_get,
        publishing::pub_story_progress_get,
        translation::tr_source_set,
        translation::tr_source_list,
        translation::tr_translation_list,
        translation::tr_draft_list,
        translation::tr_translation_create,
        translation::tr_source_clear,
        translation::tr_source_clear_undo,
        translation::tr_story_status,
        translation::tr_review_record,
        translation::tr_review_undo,
        translation::tr_term_list,
        translation::tr_term_save,
        translation::tr_term_status_set,
        translation::tr_term_remove,
        translation::tr_term_missing_list,
        translation::tr_term_copy_preview,
        translation::tr_term_copy,
        library::lib_story_get,
        library::lib_volume_create,
        library::lib_volume_move,
        library::lib_volume_chapters_move,
        library::lib_volume_delete,
        library::lib_volume_delete_undo,
        library::lib_chapter_create,
        library::lib_chapter_list,
        library::lib_progress_get,
        library::lib_progress_confirm,
        library::lib_progress_revoke,
        library::lib_progress_undo,
        library::lib_progress_confirm_many_preview,
        library::lib_progress_confirm_many,
        library::lib_progress_confirm_many_undo,
        library::lib_chapter_move,
        library::lib_chapters_move,
        library::lib_chapters_move_undo,
        library::lib_chapter_stages_get,
        library::lib_story_update,
        library::lib_volume_update,
        library::lib_chapter_update,
        library::lib_doc_place_get,
        library::lib_draft_list,
        library::vault_archive_list,
        library::vault_archive_doc_get,
        library::vault_archive_preview,
        library::vault_archive,
        library::vault_restore,
        library::lib_review_list,
        library::lib_review_resolve,
        library::lib_draft_move,
        library::lib_chapter_split_preview,
        library::lib_chapter_split,
        library::lib_chapter_split_undo,
        library::lib_drafts_move,
        library::lib_drafts_move_undo,
        library::lib_draft_to_chapter,
        editor::ed_doc_create,
        editor::ed_doc_open,
        editor::ed_doc_save,
        editor::ed_doc_rename,
        editor::ed_doc_language_set,
        editor::ed_check_dismissal_list,
        editor::ed_check_dismissal_add,
        editor::ed_check_dismissal_remove,
        layout::ed_layout_get,
        layout::ed_layout_set,
        editor::ed_resume_get,
        editor::ed_resume_set,
        version::ver_list,
        version::ver_create,
        version::ver_create_undo,
        version::ver_rename,
        version::ver_set_main,
        version::ver_set_working,
        version::ver_restore,
        version::ver_compare,
        version::ver_revision_get,
        search::search_query,
        search::search_status,
        search::search_target_resolve,
        diagnostics::cfg_diag_mark,
        diagnostics::cfg_incident_get,
        diagnostics::cfg_diag_report_get,
        activity::cfg_activity_mark,
    ])
}

fn desktop_builder<R: tauri::Runtime>(
    builder: tauri::Builder<R>,
) -> Result<tauri::Builder<R>, AppError> {
    // Trạng thái nhận lượt mở phải có trước khi plugin đăng ký cửa sổ nhận.
    let builder = builder.manage(window_recovery::WindowRecovery::from_defaults()?);
    // Plugin phải nhận lần mở thứ hai trước khi dựng cửa sổ và khởi động bộ ghi.
    #[cfg(windows)]
    let builder = builder
        .plugin(
            tauri::plugin::Builder::<R>::new("window-activation")
                .setup(|app, _| {
                    window_recovery::listen_for_activation(app);
                    Ok(())
                })
                .build(),
        )
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window_recovery::activate_existing(app);
        }));
    Ok(register_commands(
        builder.plugin(tauri_plugin_dialog::init()).plugin(
            // Đoạn mã có sẵn của plugin mở mọi liên kết `target="_blank"` khi bấm thường; trong bài chỉ Ctrl+bấm
            // mới mở (phiếu P-F07).
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        ),
    ))
}

/// Các hộp chọn của hệ điều hành mà các lệnh dùng.
struct Pickers {
    folder: FolderPicker,
    zip: FolderPicker,
    image: FolderPicker,
    save: SavePicker,
    manuscripts: FilesPicker,
}

fn setup_desktop<R: tauri::Runtime>(
    app: &tauri::App<R>,
    directory: PathBuf,
    home_folders: HomeFolders,
    pickers: Pickers,
    started: Instant,
) -> Result<(), AppError> {
    // Đọc kết cục lần trước trước khi luồng ghi tạo dòng cho lần chạy mới.
    let state = AppState::new(directory, pickers.folder, None)
        .with_zip_picker(pickers.zip)
        .with_image_picker(pickers.image)
        .with_manuscript_picker(pickers.manuscripts)
        .with_save_picker(pickers.save)
        .with_home_folders(home_folders);
    if let Ok(mut recorder) = state.lock_recorder() {
        // Còn lại: B05-Q3, chưa có khóa bật tắt chẩn đoán; không mở được bộ ghi vẫn viết được.
        *recorder = diagnostics_queue_capacity().ok().and_then(|capacity| {
            Recorder::start(
                state.data_directory(),
                started,
                true,
                RunKind::Cold,
                vault::APP_VERSION,
                capacity,
            )
        });
    }
    app.manage(state);
    window_recovery::listen(app.handle());
    #[cfg(windows)]
    window_recovery::resume_activation(app.handle());
    Ok(())
}

/// Ngôn ngữ chữ của hộp Windows lúc này.
pub(crate) fn shell_language<R: Runtime>(app: &AppHandle<R>) -> TextLanguage {
    #[cfg(windows)]
    let system = lilikan_webview2::display_language();
    #[cfg(not(windows))]
    let system = String::new();
    app.state::<AppState>().shell_language(&system)
}

/// Một câu của hộp Windows. Bảng chữ hỏng thì để trống, hộp vẫn mở.
fn shell_text<R: Runtime>(app: &AppHandle<R>, pick: fn(&ShellText) -> &Text) -> &'static str {
    core_text().map_or("", |text| pick(&text.shell).get(shell_language(app)))
}

fn main() -> Result<(), AppError> {
    // Mốc đơn điệu của HP-01 lấy sớm nhất có thể trong tiến trình.
    let started = Instant::now();
    let app = desktop_builder(tauri::Builder::default())?
        .setup(move |app| {
            // Bản làm việc và tệp theo máy cùng nằm trong vùng dữ liệu cục bộ của ứng dụng (B05-Q1).
            let directory = app.path().app_local_data_dir()?;
            // Chỗ đặt kho ở lần mở đầu (P-E78); không biết chỗ nào thì app vẫn mở, ở màn Chưa mở kho.
            let home_folders = HomeFolders {
                documents: app.path().document_dir().ok(),
                profile: app.path().home_dir().ok(),
            };
            let handle = app.handle().clone();
            let pick_folder = Box::new(move || {
                handle
                    .dialog()
                    .file()
                    .blocking_pick_folder()
                    .and_then(|folder| folder.into_path().ok())
            });
            let handle = app.handle().clone();
            let pick_zip = Box::new(move || {
                handle
                    .dialog()
                    .file()
                    .add_filter(
                        shell_text(&handle, |shell| &shell.package_or_zip_filter),
                        &["lilikan", "zip"],
                    )
                    .blocking_pick_file()
                    .and_then(|file| file.into_path().ok())
            });
            let handle = app.handle().clone();
            let pick_image = Box::new(move || {
                handle
                    .dialog()
                    .file()
                    .add_filter(
                        "PNG, JPG, WebP, GIF",
                        &["png", "jpg", "jpeg", "webp", "gif"],
                    )
                    .blocking_pick_file()
                    .and_then(|file| file.into_path().ok())
            });
            let handle = app.handle().clone();
            let pick_manuscripts = Box::new(move || {
                let files = handle
                    .dialog()
                    .file()
                    .add_filter(
                        shell_text(&handle, |shell| &shell.manuscript_filter),
                        &["docx", "md", "txt"],
                    )
                    .blocking_pick_files()?;
                // Một tệp không có đường dẫn trên máy thì bỏ cả lượt chọn, không âm thầm nhập thiếu.
                files
                    .into_iter()
                    .map(|file| file.into_path().ok())
                    .collect()
            });
            let handle = app.handle().clone();
            let pick_save = Box::new(move |suggested: &str| {
                handle
                    .dialog()
                    .file()
                    .add_filter(
                        shell_text(&handle, |shell| &shell.package_filter),
                        &["lilikan"],
                    )
                    .set_file_name(suggested)
                    .blocking_save_file()
                    .and_then(|file| file.into_path().ok())
            });
            let window_memory = window_state::WindowMemory::load(&directory)?;
            setup_desktop(
                app,
                directory,
                home_folders,
                Pickers {
                    folder: pick_folder,
                    zip: pick_zip,
                    image: pick_image,
                    manuscripts: pick_manuscripts,
                    save: pick_save,
                },
                started,
            )?;
            app.manage(window_memory);
            window_recovery::create_main_window(app.handle())?;
            // Cửa sổ chính được dựng ẩn (`tauri.conf.json`); đặt cỡ và chỗ đứng xong mới hiện.
            if let Some(window) = app.get_webview_window(window_recovery::MAIN_WINDOW) {
                window_state::restore(&window);
                window.show()?;
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    app.run(|app, event| {
        window_state::run_event(app, &event);
        window_recovery::run_event(app, event);
    });
    Ok(())
}
