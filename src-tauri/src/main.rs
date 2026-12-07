#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod diagnostics;
mod editor;
mod library;
mod state;
#[cfg(test)]
mod tests;
mod vault;

use std::{num::NonZeroUsize, time::Instant};

use lilikan_core::{
    common::error::AppError,
    foundation::n6_framework::diagnostics::{Recorder, RunKind},
};
use tauri::{Manager, RunEvent};
use tauri_plugin_dialog::DialogExt;

use crate::state::AppState;

// Còn lại: B05-Q2, sức chứa hàng đợi chẩn đoán chưa có trong tham_so_mac_dinh.toml; tạm theo bộ thử P-C05.
const DIAGNOSTICS_QUEUE_CAPACITY: NonZeroUsize = match NonZeroUsize::new(8) {
    Some(capacity) => capacity,
    None => NonZeroUsize::MIN,
};

fn register_commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        vault::vault_open,
        vault::vault_status,
        library::lib_shelf_list,
        library::lib_story_create,
        library::lib_story_get,
        library::lib_volume_create,
        library::lib_volume_delete,
        library::lib_chapter_create,
        library::lib_chapter_list,
        library::lib_chapter_move,
        editor::ed_doc_open,
        editor::ed_doc_save,
        editor::ed_resume_get,
        editor::ed_resume_set,
        diagnostics::cfg_diag_mark,
    ])
}

fn main() -> Result<(), AppError> {
    // Mốc đơn điệu của HP-01 lấy sớm nhất có thể trong tiến trình.
    let started = Instant::now();
    let app = register_commands(tauri::Builder::default().plugin(tauri_plugin_dialog::init()))
        .setup(move |app| {
            // Bản làm việc và tệp theo máy cùng nằm trong vùng dữ liệu cục bộ của ứng dụng (B05-Q1).
            let directory = app.path().app_local_data_dir()?;
            // Còn lại: B05-Q3, chưa có khóa thiết lập bật tắt chẩn đoán; bản v0 luôn ghi trên máy.
            let recorder = Recorder::start(
                &directory,
                started,
                true,
                RunKind::Cold,
                env!("CARGO_PKG_VERSION"),
                DIAGNOSTICS_QUEUE_CAPACITY,
            );
            let handle = app.handle().clone();
            let pick_folder = Box::new(move || {
                handle
                    .dialog()
                    .file()
                    .blocking_pick_folder()
                    .and_then(|folder| folder.into_path().ok())
            });
            app.manage(AppState::new(directory, pick_folder, recorder));
            Ok(())
        })
        .build(tauri::generate_context!())
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    app.run(|handle, event| {
        if let RunEvent::Exit = event
            && let Some(state) = handle.try_state::<AppState>()
        {
            state.finish_recorder();
        }
    });
    Ok(())
}
