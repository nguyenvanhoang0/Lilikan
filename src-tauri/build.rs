/// Commit của bản dựng, do workflow bộ cài đặt. Dựng trên máy người làm thì để trống.
const COMMIT_VARIABLE: &str = "LILIKAN_BUILD_COMMIT";

fn main() {
    println!("cargo:rerun-if-env-changed={COMMIT_VARIABLE}");
    let commit = std::env::var(COMMIT_VARIABLE).unwrap_or_default();
    println!("cargo:rustc-env={COMMIT_VARIABLE}={}", commit.trim());
    tauri_build::build();
}
