use std::{fs, path::Path};

use serde_json::Value;
use sha2::{Digest, Sha256};

// Sửa riêng gói trong thư mục thử và tạo lại hash lô, để đường đọc
// thật kiểm dữ liệu hỏng hoặc trường mở rộng thay vì dừng ở checksum.
pub(super) fn rewrite_records(root: &Path, mut edit: impl FnMut(&mut Value)) {
    let manifest_path = root.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    for entry in manifest["files"].as_array_mut().unwrap() {
        if entry["kind"] != "records" {
            continue;
        }
        let path = root.join(entry["path"].as_str().unwrap());
        let source = fs::read_to_string(&path).unwrap();
        let mut batch = String::new();
        for line in source.lines() {
            let mut row = serde_json::from_str(line).unwrap();
            edit(&mut row);
            batch.push_str(&serde_json::to_string(&row).unwrap());
            batch.push('\n');
        }
        fs::write(path, batch.as_bytes()).unwrap();
        entry["bytes"] = batch.len().into();
        entry["sha256"] = format!("{:x}", Sha256::digest(batch.as_bytes())).into();
    }
    fs::write(manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
}
