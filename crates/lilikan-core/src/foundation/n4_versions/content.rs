//! Mã hóa và lưu blob nội dung N4 theo định danh của 17 §5.3.

use std::{collections::HashMap, io::Read, sync::OnceLock};

use jsonschema::Validator;
use rusqlite::{Connection, Row, Transaction, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::error::{AppError, FieldError};

const SCHEMA_VERSION: i64 = 1;
// Cận số nguyên qua IPC theo MHT-01.
const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
// Bộ đọc serde_json mặc định từ chối khi gặp object hoặc array ở tầng 128.
const JSON_RECURSION_LIMIT: usize = 128;
const CONTENT_SCHEMA: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/json/noi_dung.schema.json"
));

/// Blob UTF-8 ổn định đã được kiểm schema, sẵn sàng ghi theo hash.
pub(in crate::foundation) struct ContentBlob {
    key: String,
    sha256: String,
    raw: Vec<u8>,
}

impl ContentBlob {
    /// Kiểm cây trước khi tạo blob; cây sai schema hoặc vượt cận trả `input.invalid`.
    pub(in crate::foundation) fn from_content(mut content: Value) -> Result<Self, AppError> {
        validate_content_limits(&content)?;
        if let Err(error) = content_validator()?.validate(&content) {
            return Err(invalid_content(format!(
                "Invalid content at JSON pointer {:?}",
                error.instance_path()
            )));
        }
        // Thứ tự khóa ổn định kể cả khi serde_json giữ thứ tự chèn. Chuỗi được giữ nguyên.
        content.sort_all_objects();
        let raw = serde_json::to_vec(&content)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        let sha256 = content_hash(&raw);
        let key = content_key(SCHEMA_VERSION, &sha256);
        Ok(Self { key, sha256, raw })
    }

    /// Định danh gồm phiên bản schema và hash của byte trước nén.
    pub(in crate::foundation) fn key(&self) -> &str {
        &self.key
    }

    /// Nén sẵn ngoài giao dịch, cho lượt ghi nhiều Doc một lúc.
    pub(in crate::foundation) fn pack(&self) -> Result<PackedBlob, AppError> {
        let payload = zstd::bulk::compress(&self.raw, zstd::DEFAULT_COMPRESSION_LEVEL)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        Ok(PackedBlob {
            key: self.key.clone(),
            sha256: self.sha256.clone(),
            raw_bytes: self.raw.len() as i64,
            payload,
        })
    }

    /// Ghi blob trong giao dịch của revision. Blob đã có cùng khóa được dùng lại.
    pub(in crate::foundation) fn store(&self, tx: &Transaction<'_>) -> Result<(), AppError> {
        self.pack()?.store(tx)
    }
}

/// Blob đã kiểm và đã nén, chỉ còn ghi.
pub(in crate::foundation) struct PackedBlob {
    key: String,
    sha256: String,
    raw_bytes: i64,
    payload: Vec<u8>,
}

impl PackedBlob {
    pub(in crate::foundation) fn key(&self) -> &str {
        &self.key
    }

    /// Như [`ContentBlob::store`].
    pub(in crate::foundation) fn store(&self, tx: &Transaction<'_>) -> Result<(), AppError> {
        tx.execute(
            "INSERT INTO content_blobs
             (content_key, schema_version, sha256, codec, raw_bytes, stored_bytes, payload)
             VALUES (?1, ?2, ?3, 'zstd', ?4, ?5, ?6)
             ON CONFLICT(content_key) DO NOTHING",
            params![
                self.key,
                SCHEMA_VERSION,
                self.sha256,
                self.raw_bytes,
                self.payload.len() as i64,
                self.payload,
            ],
        )?;
        Ok(())
    }
}

/// Một dòng `content_blobs` chưa kiểm, theo thứ tự cột của [`BLOB_COLUMNS`].
struct StoredBlob {
    schema_version: i64,
    sha256: String,
    codec: String,
    raw_bytes: i64,
    stored_bytes: i64,
    payload: Vec<u8>,
}

const BLOB_COLUMNS: &str =
    "b.schema_version, b.sha256, b.codec, b.raw_bytes, b.stored_bytes, b.payload";

impl StoredBlob {
    fn read(row: &Row<'_>, start: usize) -> rusqlite::Result<Self> {
        Ok(Self {
            schema_version: row.get(start)?,
            sha256: row.get(start + 1)?,
            codec: row.get(start + 2)?,
            raw_bytes: row.get(start + 3)?,
            stored_bytes: row.get(start + 4)?,
            payload: row.get(start + 5)?,
        })
    }
}

/// Đọc nội dung từ đúng blob của revision. Sai codec, kích thước, hash hoặc schema trả `db.integrity`.
pub(in crate::foundation) fn read_content(conn: &Connection, key: &str) -> Result<Value, AppError> {
    let blob = conn.query_row(
        &format!("SELECT {BLOB_COLUMNS} FROM content_blobs b WHERE b.content_key = ?1"),
        [key],
        |row| StoredBlob::read(row, 0),
    )?;
    decode(key, blob)
}

/// Dòng đầu của nhiều mốc trong một câu SQL, cắt như danh sách Bản thảo. Mốc không có thì vắng trong
/// kết quả; blob hỏng trả `db.integrity`. Bên gọi chỉ đưa mốc đã thấy được trong ngữ cảnh của mình.
pub fn first_lines(
    conn: &Connection,
    revision_ids: &[Uuid],
) -> Result<HashMap<Uuid, String>, AppError> {
    read_first_lines(conn, revision_ids)?
        .into_iter()
        .map(|(id, line)| Ok((id, line?)))
        .collect()
}

/// Như [`first_lines`], nhưng bỏ qua mốc có blob hỏng: danh sách Lưu trữ vẫn hiện dòng đầu của các mục khác.
pub fn readable_first_lines(
    conn: &Connection,
    revision_ids: &[Uuid],
) -> Result<HashMap<Uuid, String>, AppError> {
    Ok(read_first_lines(conn, revision_ids)?
        .into_iter()
        .filter_map(|(id, line)| Some((id, line.ok()?)))
        .collect())
}

fn read_first_lines(
    conn: &Connection,
    revision_ids: &[Uuid],
) -> Result<HashMap<Uuid, Result<String, AppError>>, AppError> {
    // Chuyển UUID sang hex để SQL khôi phục đúng BLOB và dùng được khóa chính.
    let ids: Vec<String> = revision_ids
        .iter()
        .map(|id| id.simple().to_string())
        .collect();
    let mut statement = conn.prepare(&format!(
        "SELECT r.revision_id, r.content_key, {BLOB_COLUMNS}
         FROM json_each(?1) wanted
         JOIN doc_revisions r ON r.revision_id = unhex(wanted.value)
         JOIN content_blobs b ON b.content_key = r.content_key"
    ))?;
    let mut rows = statement.query([Value::from(ids).to_string()])?;
    let mut lines = HashMap::new();
    while let Some(row) = rows.next()? {
        let key: String = row.get(1)?;
        let line = decode(&key, StoredBlob::read(row, 2)?).map(|content| {
            let mut line = String::new();
            first_text(&content, &mut line);
            line
        });
        lines.insert(Uuid::from_bytes(row.get(0)?), line);
    }
    Ok(lines)
}

const FIRST_LINE_CHARS: usize = 80;

// Danh sách Bản thảo và Lưu trữ dùng chung phép cắt này: dừng ở ngắt dòng, hết khối chữ đầu, hoặc đủ độ dài.
fn first_text(node: &Value, line: &mut String) -> bool {
    let kind = node["type"].as_str();
    if kind == Some("hardBreak") {
        return true;
    }
    if let Some(text) = node["text"].as_str() {
        let left = FIRST_LINE_CHARS - line.chars().count();
        for (index, ch) in text.chars().enumerate() {
            if index == left || matches!(ch, '\r' | '\n') {
                return true;
            }
            line.push(ch);
        }
    }
    if let Some(children) = node["content"].as_array()
        && children.iter().any(|child| first_text(child, line))
    {
        return true;
    }
    matches!(kind, Some("paragraph" | "heading" | "codeBlock"))
}

fn decode(key: &str, blob: StoredBlob) -> Result<Value, AppError> {
    let StoredBlob {
        schema_version,
        sha256,
        codec,
        raw_bytes,
        stored_bytes,
        payload,
    } = blob;
    if schema_version != SCHEMA_VERSION
        || key != content_key(schema_version, &sha256)
        || raw_bytes < 0
        || stored_bytes != payload.len() as i64
    {
        return Err(blob_integrity("Invalid content blob metadata"));
    }

    let raw = match codec.as_str() {
        "zstd" => {
            let mut raw = Vec::new();
            // Đọc thêm một byte để nhận ra blob giải nén dài hơn kích thước đã ghi.
            zstd::stream::read::Decoder::new(payload.as_slice())
                .and_then(|decoder| decoder.take(raw_bytes as u64 + 1).read_to_end(&mut raw))
                .map_err(|error| {
                    blob_integrity(format!("Cannot decompress content blob: {error}"))
                })?;
            raw
        }
        "none" => payload,
        _ => return Err(blob_integrity("Unknown content blob codec")),
    };
    if raw_bytes != raw.len() as i64 || sha256 != content_hash(&raw) {
        return Err(blob_integrity("Content blob length or hash mismatch"));
    }

    let content = serde_json::from_slice(&raw)
        .map_err(|error| blob_integrity(format!("Cannot read content blob JSON: {error}")))?;
    if !content_validator()?.is_valid(&content) {
        return Err(blob_integrity("Content blob does not match its schema"));
    }
    Ok(content)
}

fn content_validator() -> Result<&'static Validator, AppError> {
    static VALIDATOR: OnceLock<Result<Validator, AppError>> = OnceLock::new();
    VALIDATOR
        .get_or_init(|| {
            let schema = serde_json::from_str(CONTENT_SCHEMA)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            jsonschema::validator_for(&schema)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn content_hash(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}

fn content_key(schema_version: i64, sha256: &str) -> String {
    format!("{schema_version}:{sha256}")
}

fn validate_content_limits(content: &Value) -> Result<(), AppError> {
    let mut pending = vec![(content, 1)];
    while let Some((value, depth)) = pending.pop() {
        if depth == JSON_RECURSION_LIMIT && (value.is_array() || value.is_object()) {
            return Err(invalid_content("Content exceeds the JSON depth limit"));
        }
        match value {
            Value::Object(fields) => pending.extend(fields.values().map(|item| (item, depth + 1))),
            Value::Array(items) => pending.extend(items.iter().map(|item| (item, depth + 1))),
            Value::Number(number)
                if number
                    .as_u64()
                    .or_else(|| number.as_i64().map(i64::unsigned_abs))
                    .is_some_and(|magnitude| magnitude > MAX_SAFE_INTEGER) =>
            {
                return Err(invalid_content("Content integer is outside the IPC range"));
            }
            _ => {}
        }
    }
    Ok(())
}

fn invalid_content(detail: impl Into<String>) -> AppError {
    let mut invalid = AppError::new("input.invalid").with_detail(detail);
    invalid.fields = Some(vec![FieldError {
        field: "content".into(),
        reason_key: invalid.code.clone(),
    }]);
    invalid
}

fn blob_integrity(detail: impl Into<String>) -> AppError {
    AppError::new("db.integrity").with_detail(detail)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // Nghiệm thu P-A04: khóa ổn định và giữ sự khác nhau giữa NFC và NFD.
    #[test]
    fn hashes_sorted_utf8_bytes_without_unicode_normalization() {
        let nfd = ContentBlob::from_content(json!({
            "type": "doc",
            "attrs": {"z": 1, "a": "e\u{301}"},
        }))
        .unwrap();
        let nfc = ContentBlob::from_content(json!({
            "attrs": {"a": "é", "z": 1},
            "type": "doc",
        }))
        .unwrap();
        let expected = "{\"attrs\":{\"a\":\"e\u{301}\",\"z\":1},\"type\":\"doc\"}";
        assert_eq!(nfd.raw, expected.as_bytes());
        assert_ne!(nfd.key(), nfc.key());
    }

    // Nghiệm thu P-A04: cây sai schema bị từ chối trước khi ghi.
    #[test]
    fn rejects_invalid_descendants() {
        let result = ContentBlob::from_content(json!({"type": "doc", "content": [{"text": "a"}]}));
        let Err(error) = result else {
            panic!("accepted invalid content");
        };
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "content");
    }

    // Nghiệm thu P-A04: giữ số nguyên tới cận MHT-01 trong thuộc tính lồng nhau.
    #[test]
    fn rejects_integer_values_outside_the_ipc_range() {
        assert!(
            ContentBlob::from_content(json!({
                "type": "doc",
                "attrs": {"values": [-9_007_199_254_740_991_i64, MAX_SAFE_INTEGER]}
            }))
            .is_ok()
        );
        for value in [
            json!(-9_007_199_254_740_992_i64),
            json!(MAX_SAFE_INTEGER + 1),
        ] {
            let result = ContentBlob::from_content(json!({
                "type": "doc", "attrs": {"values": [value]}
            }));
            assert_eq!(
                result.err().map(|error| error.code).as_deref(),
                Some("input.invalid")
            );
        }
    }

    // Nghiệm thu P-A04: đầu ghi dùng cùng giới hạn độ sâu với bộ đọc JSON mặc định.
    #[test]
    fn rejects_content_beyond_the_default_json_reader_limit() {
        let nested_content = |arrays| {
            let mut nested = Value::Null;
            for _ in 0..arrays {
                nested = Value::Array(vec![nested]);
            }
            json!({"type": "doc", "attrs": {"nested": nested}})
        };
        // Gốc và attrs góp hai tầng. Bộ đọc chấp nhận 127 tầng, từ chối tầng 128.
        let content = nested_content(125);
        let too_deep = nested_content(126);
        assert!(serde_json::from_slice::<Value>(&serde_json::to_vec(&too_deep).unwrap()).is_err());

        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql"
        )))
        .unwrap();
        let blob = ContentBlob::from_content(content.clone()).unwrap();
        let tx = conn.transaction().unwrap();
        blob.store(&tx).unwrap();
        tx.commit().unwrap();
        assert_eq!(read_content(&conn, blob.key()).unwrap(), content);

        let Err(error) = ContentBlob::from_content(too_deep) else {
            panic!("accepted content beyond the JSON depth limit");
        };
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "content");
    }

    // Nghiệm thu P-A04: bộ đọc chấp nhận codec DDL và kiểm hash của byte chưa nén.
    #[test]
    fn reads_uncompressed_content_and_rejects_a_hash_mismatch() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql"
        )))
        .unwrap();
        let content = json!({"type": "doc"});
        let blob = ContentBlob::from_content(content.clone()).unwrap();
        conn.execute(
            "INSERT INTO content_blobs VALUES (?1, ?2, ?3, 'none', ?4, ?4, ?5)",
            params![
                blob.key(),
                SCHEMA_VERSION,
                blob.sha256,
                blob.raw.len() as i64,
                blob.raw
            ],
        )
        .unwrap();
        assert_eq!(read_content(&conn, blob.key()).unwrap(), content);

        conn.execute(
            "UPDATE content_blobs SET payload = ?1 WHERE content_key = ?2",
            params![br#"{"type":"bad"}"#.as_slice(), blob.key()],
        )
        .unwrap();
        assert_eq!(
            read_content(&conn, blob.key()).unwrap_err().code,
            "db.integrity"
        );
    }
}
