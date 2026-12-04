use std::{collections::BTreeMap, env, fs, path::Path};

use serde::Deserialize;

#[derive(Deserialize)]
struct ErrorCatalog {
    #[serde(rename = "ma")]
    codes: BTreeMap<String, ErrorEntry>,
}

#[derive(Deserialize)]
struct ErrorEntry {
    retry: bool,
}

#[test]
fn exports_error_retry_catalog() {
    let catalog: ErrorCatalog =
        toml::from_str(include_str!("../../docs/phat-trien/hop-dong/loi.toml")).unwrap();
    let retry: BTreeMap<_, _> = catalog
        .codes
        .into_iter()
        .map(|(code, entry)| (code, entry.retry))
        .collect();
    let data = serde_json::to_string_pretty(&retry).unwrap();
    let source = format!(
        "// Sinh từ docs/phat-trien/hop-dong/loi.toml. Không sửa tay.\nexport const ERROR_RETRY = {data} as const;\n"
    );
    let export_dir = env::var("TS_RS_EXPORT_DIR").unwrap();
    fs::write(Path::new(&export_dir).join("error-retry.ts"), source).unwrap();
}
