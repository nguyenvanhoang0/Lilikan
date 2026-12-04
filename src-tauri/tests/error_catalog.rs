use std::{collections::BTreeMap, env, fs, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct ErrorCatalog {
    #[serde(rename = "ma")]
    codes: BTreeMap<String, ErrorEntry>,
}

#[derive(Deserialize, Serialize)]
struct ErrorEntry {
    retry: bool,
    #[serde(rename(deserialize = "hien"))]
    presentation: String,
}

#[test]
fn exports_error_catalog() {
    let catalog: ErrorCatalog =
        toml::from_str(include_str!("../../docs/phat-trien/hop-dong/loi.toml")).unwrap();
    let data = serde_json::to_string_pretty(&catalog.codes).unwrap();
    let source = format!(
        "// Sinh từ docs/phat-trien/hop-dong/loi.toml. Không sửa tay.\nexport const ERROR_CATALOG = {data} as const;\n"
    );
    let export_dir = env::var("TS_RS_EXPORT_DIR").unwrap();
    fs::write(Path::new(&export_dir).join("error-catalog.ts"), source).unwrap();
}
