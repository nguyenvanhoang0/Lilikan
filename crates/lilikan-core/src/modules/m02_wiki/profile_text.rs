//! Phần chữ của hồ sơ nằm ngoài các bài. Bộ chiếu ghi đúng các đoạn này vào chỉ mục, và lúc tìm đọc lại
//! chúng từ kho để bỏ hàng chỉ mục đã cũ.

use std::collections::BTreeMap;

use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::{
    read_model::{id_list, read_other_names},
    summary::written,
};
use crate::{common::error::AppError, foundation::n5_search::SearchSegment};

// U+3164 là ký tự đệm Hangul. unicode61 coi nó là một từ, ngăn khớp cụm qua ranh giới
// tên trong cả hai cột. Nó nằm ngoài bộ chữ tìm kiếm Việt/Latin của MHT-12.
const NAME_SEPARATOR: &str = "\n\u{3164}\n";

/// Giá trị của một trường kiểu Chữ.
pub(super) struct FieldText {
    attribute_id: Uuid,
    /// Nhãn của trường.
    pub name: Option<String>,
    pub section_code: String,
    pub text: String,
}

impl FieldText {
    pub(super) fn key(&self) -> String {
        format!("field:{}", self.attribute_id)
    }
}

pub(super) struct ProfileText {
    pub title: String,
    /// Tên khác đã xác nhận, gồm tên của hồ sơ đã gộp vào.
    pub other_names: Vec<String>,
    pub summary: Option<String>,
    pub fields: Vec<FieldText>,
}

impl ProfileText {
    /// Khóa của đoạn chứa mọi tên.
    pub(super) const NAMES: &str = "";
    pub(super) const SUMMARY: &str = "summary";

    pub(super) fn segments(&self) -> Vec<SearchSegment> {
        let names: Vec<_> = std::iter::once(&self.title)
            .chain(&self.other_names)
            .map(String::as_str)
            .collect();
        let mut segments = vec![SearchSegment {
            key: Self::NAMES.into(),
            text: names.join(NAME_SEPARATOR),
        }];
        segments.extend(self.summary.iter().map(|text| SearchSegment {
            key: Self::SUMMARY.into(),
            text: text.clone(),
        }));
        segments.extend(self.fields.iter().map(|field| SearchSegment {
            key: field.key(),
            text: field.text.clone(),
        }));
        segments
    }
}

/// Dấu nguồn dựa trên chính các đoạn: hai lượt sửa khác nhau có thể trùng mốc giờ.
pub(super) fn stamp(segments: &[SearchSegment]) -> String {
    let mut stamp = Sha256::new();
    for segment in segments {
        for value in [&segment.key, &segment.text] {
            stamp.update((value.len() as u64).to_le_bytes());
            stamp.update(value.as_bytes());
        }
    }
    format!("{:x}", stamp.finalize())
}

/// Đọc phần chữ của cả lô hồ sơ. `hidden_fields` lấy cả trường đã ẩn khỏi từ điển: bộ chiếu cần chúng vì
/// hiện lại trường không phát sự kiện nào cho hồ sơ.
pub(super) fn read_profile_texts(
    conn: &Connection,
    ids: &[Uuid],
    hidden_fields: bool,
) -> Result<BTreeMap<Uuid, ProfileText>, AppError> {
    let list = id_list(ids);
    let mut query = conn.prepare_cached(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT p.profile_id, p.title, p.summary FROM ids JOIN wiki_profiles p ON p.profile_id = ids.id",
    )?;
    let rows = query.query_map([&list], |row| {
        let summary: Option<String> = row.get(2)?;
        Ok((
            Uuid::from_bytes(row.get(0)?),
            ProfileText {
                title: row.get(1)?,
                other_names: Vec::new(),
                summary: written(summary.as_deref()).map(str::to_owned),
                fields: Vec::new(),
            },
        ))
    })?;
    let mut texts: BTreeMap<_, _> = rows.collect::<Result<_, _>>()?;
    for (id, names) in read_other_names(conn, ids)? {
        if let Some(text) = texts.get_mut(&id) {
            text.other_names = names.into_iter().map(|name| name.text).collect();
        }
    }

    let mut query = conn.prepare_cached(
        "WITH ids AS (SELECT unhex(value) AS id FROM json_each(?1))
         SELECT a.profile_id, a.attribute_id, d.name, a.section_code, a.value
         FROM ids JOIN wiki_attributes a ON a.profile_id = ids.id
         JOIN objects o ON o.object_id = a.profile_id
         JOIN wiki_attribute_defs d
           ON d.scope_id = o.owner_scope_id AND d.attribute_code = a.attribute_code
         WHERE d.value_kind = 'text' AND (?2 OR d.hidden = 0)
         ORDER BY a.profile_id, a.position, a.attribute_code, a.attribute_id",
    )?;
    let mut rows = query.query(params![list, hidden_fields])?;
    while let Some(row) = rows.next()? {
        // Giá trị hỏng chỉ mất phần tìm của trường đó, như trang hồ sơ vẫn mở được.
        let Ok(text) = serde_json::from_str::<String>(&row.get::<_, String>(4)?) else {
            continue;
        };
        let field = FieldText {
            attribute_id: Uuid::from_bytes(row.get(1)?),
            name: row.get(2)?,
            section_code: row.get(3)?,
            text,
        };
        if let Some(profile) = texts.get_mut(&Uuid::from_bytes(row.get(0)?)) {
            profile.fields.push(field);
        }
    }
    Ok(texts)
}
