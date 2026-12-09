use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use super::TempDir;

// Nghiệm thu P-A14, ca 7: bản thường bỏ cả việc phân giải tên và chạy bước dành cho bộ thử.
#[test]
fn normal_build_discards_breakpoint_arguments() {
    let directory = TempDir::new();
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/common/breakpoint.rs");
    let source = format!(
        r#"
        #[path = {module:?}]
        mod breakpoint;
        use breakpoint::breakpoint;

        #[cfg(test)]
        const POINT: &str = "vault.after_tmp_write";

        fn main() {{
            breakpoint!(POINT, {{ preserve_temporary_file(); }});
        }}
        "#
    );
    let ir_path = directory.0.join("probe.ll");
    let mut build = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--edition=2024", "--emit=llvm-ir", "-o"])
        .arg(&ir_path)
        .arg("-")
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    build
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let result = build.wait_with_output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let ir = std::fs::read_to_string(ir_path).unwrap();
    assert!(!ir.contains("BREAKPOINT_REGISTRY"));
}
