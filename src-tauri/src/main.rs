#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod vault;

use lilikan_core::common::error::AppError;

fn register_commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![vault::vault_status])
}

fn main() -> Result<(), AppError> {
    register_commands(tauri::Builder::default())
        .run(tauri::generate_context!())
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}
