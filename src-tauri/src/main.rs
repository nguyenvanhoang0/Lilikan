#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod vault;

fn gan_lenh<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![vault::vault_status])
}

fn main() {
    gan_lenh(tauri::Builder::default())
        .run(tauri::generate_context!())
        .expect("Không thể chạy Lilikan");
}
