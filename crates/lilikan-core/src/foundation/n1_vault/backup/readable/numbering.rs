//! Số Chương của gói, tính bằng chính câu đánh số của N2.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, types::Value as SqlValue};
use serde_json::Value;
use uuid::Uuid;

use super::content::{Records, id};
use crate::{
    common::{
        error::AppError,
        id::{ChapterId, ContextId},
    },
    foundation::n1_vault::export::{ChapterLabel, chapter_labels},
};

impl Records {
    /// Số và nhãn của mọi Chương theo thứ tự kể. Nạp vừa đủ bảng vào SQLite trong bộ nhớ để dùng chính câu
    /// đánh số của N2, nên tên tệp luôn khớp trang Truyện và tệp xuất (P-G29).
    pub(super) fn chapters(
        &self,
        context: Uuid,
    ) -> Result<Vec<(ChapterId, ChapterLabel)>, AppError> {
        let mut conn = Connection::open_in_memory()?;
        conn.execute_batch(NUMBERING_TABLES)?;
        let tx = conn.transaction()?;
        let lifecycles: BTreeMap<_, _> = self
            .of("object")
            .iter()
            .filter_map(|record| {
                let state = (record["lifecycle"].as_str()?, record["presence"].as_str()?);
                Some((id(record, "object_id")?, state))
            })
            .collect();
        {
            let mut insert = tx.prepare("INSERT INTO objects VALUES (?1, ?2, ?3)")?;
            let owned: BTreeSet<_> = [self.of("chapter"), self.of("volume")]
                .into_iter()
                .flatten()
                .filter_map(|record| id(record, "id"))
                .collect();
            for object in owned {
                let (lifecycle, presence) = lifecycles
                    .get(&object)
                    .copied()
                    .unwrap_or(("active", "present"));
                insert.execute((object.as_bytes(), lifecycle, presence))?;
            }
        }
        for (kind, table, fields) in NUMBERING_FIELDS {
            let places = vec!["?"; fields.len()].join(",");
            let mut insert = tx.prepare(&format!("INSERT INTO {table} VALUES ({places})"))?;
            for record in self.of(kind) {
                insert.execute(rusqlite::params_from_iter(
                    fields.iter().map(|field| sql_value(field, &record[*field])),
                ))?;
            }
        }
        chapter_labels(&tx, ContextId(context))
    }
}

const NUMBERING_TABLES: &str = "
    CREATE TABLE objects (object_id PRIMARY KEY, lifecycle, presence);
    CREATE TABLE contexts (context_id PRIMARY KEY, scope_id);
    CREATE TABLE volumes (volume_id PRIMARY KEY, detached);
    CREATE TABLE chapter_kinds (story_id, kind_id, name, counts_in_order, numbering,
                                PRIMARY KEY (story_id, kind_id));
    CREATE TABLE chapters (chapter_id PRIMARY KEY, story_id, title, kind_id, detached);
    CREATE TABLE chapter_placements (context_id, chapter_id, volume_id, sort_key,
                                     PRIMARY KEY (context_id, chapter_id));
    CREATE TABLE chapter_docs (context_id, chapter_id, doc_id, role_code, position,
                               PRIMARY KEY (context_id, chapter_id, doc_id));
    CREATE TABLE scope_settings (target_id, setting_key, value);
    CREATE TABLE story_received_defaults (story_id, setting_key, value);";

/// Loại bản ghi, bảng nhận, và trường của gói theo đúng thứ tự cột ở trên.
const NUMBERING_FIELDS: [(&str, &str, &[&str]); 8] = [
    ("context", "contexts", &["id", "scope_id"]),
    ("volume", "volumes", &["id", "detached"]),
    (
        "chapter_kind",
        "chapter_kinds",
        &[
            "story_id",
            "kind_id",
            "name",
            "counts_in_order",
            "numbering",
        ],
    ),
    (
        "chapter",
        "chapters",
        &["id", "story_id", "title", "kind_id", "detached"],
    ),
    (
        "chapter_placement",
        "chapter_placements",
        &["context_id", "chapter_id", "volume_id", "sort_key"],
    ),
    (
        "chapter_doc",
        "chapter_docs",
        &["context_id", "chapter_id", "doc_id", "role", "sort"],
    ),
    (
        "scope_setting",
        "scope_settings",
        &["target_id", "setting_key", "value"],
    ),
    (
        "story_received_default",
        "story_received_defaults",
        &["story_id", "setting_key", "value"],
    ),
];

fn sql_value(field: &str, value: &Value) -> SqlValue {
    match value {
        Value::Null => SqlValue::Null,
        // Cột JSON giữ nguyên dạng JSON như trong kho.
        value if field == "value" => SqlValue::Text(value.to_string()),
        Value::String(text) if field == "id" || (field.ends_with("_id") && field != "kind_id") => {
            match Uuid::parse_str(text) {
                Ok(id) => SqlValue::Blob(id.as_bytes().to_vec()),
                Err(_) => SqlValue::Text(text.clone()),
            }
        }
        Value::String(text) => SqlValue::Text(text.clone()),
        value => value.as_i64().map_or(SqlValue::Null, SqlValue::Integer),
    }
}
