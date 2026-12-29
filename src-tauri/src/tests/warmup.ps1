# Làm ấm Tauri một lần trước bộ thử Windows, rồi đóng tiến trình làm ấm.
$PSNativeCommandUseErrorActionPreference = $false
$env:LILIKAN_TAURI_WARMUP = '1'
cargo test -p lilikan --bin lilikan -- --exact tests::incident::warmup::b52_windows_warmup --nocapture | Tee-Object -Variable warmupLog
if ($LASTEXITCODE -ne 0 -or -not ($warmupLog -match 'B52_WARMUP outcome=ready\b')) {
    throw 'Windows Tauri warm-up failed'
}
