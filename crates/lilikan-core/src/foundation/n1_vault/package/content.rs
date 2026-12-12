//! Khóa, schema và byte của một dòng blob trao đổi theo 17 §5.3 và §7.2.

use serde::Deserialize;
use serde_json::{Value, json};

use super::reader::invalid;
use crate::{common::error::AppError, foundation::n4_versions::ContentBlob};

#[derive(Deserialize)]
struct ContentHeader {
    content_key: String,
    schema_version: u32,
    sha256: String,
}

pub(super) fn record(key: &str, tree: Value) -> Result<Value, AppError> {
    let (schema, hash) = key
        .split_once(':')
        .ok_or_else(|| invalid("content/", key))?;
    let schema_version: u32 = schema.parse().map_err(|error| invalid("content/", error))?;
    Ok(json!({"content_key":key,"schema_version":schema_version,"sha256":hash,"tree":tree}))
}

pub(super) fn read_line(line: &str, file: &str) -> Result<(String, Value), AppError> {
    // Tách vỏ JSON Lines để không cộng thêm một tầng vào giới hạn cây JSON của N4.
    let (header, tree) = line
        .trim()
        .strip_suffix('}')
        .and_then(|line| line.split_once(",\"tree\":"))
        .ok_or_else(|| invalid(file, "Invalid canonical content record"))?;
    let header: ContentHeader =
        serde_json::from_str(&format!("{header}}}")).map_err(|error| invalid(file, error))?;
    let tree: Value = serde_json::from_str(tree).map_err(|error| invalid(file, error))?;
    let blob = ContentBlob::from_content(tree.clone()).map_err(|_| {
        invalid(
            file,
            format!("Invalid content tree: {}", header.content_key),
        )
    })?;
    if blob.key() != header.content_key
        || header.content_key != format!("{}:{}", header.schema_version, header.sha256)
    {
        return Err(invalid(
            file,
            format!("Content key does not match tree: {}", header.content_key),
        ));
    }
    Ok((header.content_key, tree))
}
