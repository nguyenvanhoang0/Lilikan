use std::io::{self, Write};

fn main() -> io::Result<()> {
    const DEFAULTS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    ));
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    let defaults: toml::Value = toml::from_str(DEFAULTS).map_err(io::Error::other)?;
    let retention_ms = defaults
        .get("su_kien")
        .and_then(|section| section.get("giu_su_kien_nen"))
        .and_then(|parameter| parameter.get("gia_tri"))
        .and_then(toml::Value::as_integer)
        .filter(|days| *days > 0)
        .and_then(|days| days.checked_mul(DAY_MS))
        .ok_or_else(|| io::Error::other("Invalid core event retention default"))?;

    // Cần biên dịch lại khi có tệp migration mới để nhúng đủ dãy SQL.
    let mut output = io::stdout().lock();
    writeln!(
        output,
        "cargo:rerun-if-changed=../../docs/phat-trien/sqlite"
    )?;
    writeln!(
        output,
        "cargo:rustc-env=LILIKAN_EVENT_RETENTION_MS={retention_ms}"
    )
}
