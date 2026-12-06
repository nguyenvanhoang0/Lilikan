use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;

mod defaults;

fn main() -> io::Result<()> {
    const DEFAULTS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml"
    ));
    const CATALOG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    ));
    let retention_ms = defaults::event_retention_ms(DEFAULTS)?;
    let catalog: toml::Table = toml::from_str(CATALOG).map_err(io::Error::other)?;
    let output_dir = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Missing OUT_DIR"))?;
    let mut generated = File::create(PathBuf::from(output_dir).join("vault_catalog.rs"))?;

    writeln!(
        generated,
        "// Sinh bởi storage/build.rs từ danh_muc_ma.toml — không sửa tay."
    )?;
    writeln!(generated, "pub(super) const EVENT_KINDS: &[&str] = &[")?;
    for kind in catalog_table(&catalog, "event_kind")?.keys() {
        writeln!(generated, "    {kind:?},")?;
    }
    writeln!(generated, "];")?;

    writeln!(
        generated,
        "pub(super) const OBJECT_OWNERS: &[(&str, &str)] = &["
    )?;
    for (kind, entry) in catalog_table(&catalog, "kind")? {
        let owner = entry
            .get("chu")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| io::Error::other(format!("Missing owner for object kind {kind}")))?;
        writeln!(generated, "    ({kind:?}, {owner:?}),")?;
    }
    writeln!(generated, "];")?;

    // Cần biên dịch lại khi có tệp migration mới để nhúng đủ dãy SQL.
    let mut output = io::stdout().lock();
    writeln!(
        output,
        "cargo:rerun-if-changed=../../docs/phat-trien/sqlite"
    )?;
    writeln!(
        output,
        "cargo:rerun-if-changed=src/foundation/n1_vault/storage/defaults.rs"
    )?;
    writeln!(
        output,
        "cargo:rustc-env=LILIKAN_EVENT_RETENTION_MS={retention_ms}"
    )
}

fn catalog_table<'a>(catalog: &'a toml::Table, key: &str) -> io::Result<&'a toml::Table> {
    catalog
        .get(key)
        .and_then(toml::Value::as_table)
        .ok_or_else(|| io::Error::other(format!("Missing catalog table {key}")))
}
