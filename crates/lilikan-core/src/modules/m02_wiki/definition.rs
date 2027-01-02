//! Từ điển trường của một phạm vi. Định nghĩa và tùy chọn giữ nguyên định danh khi đổi nhãn.

use rusqlite::{
    Connection, OptionalExtension, Row, Transaction, params,
    types::{FromSql, FromSqlError, FromSqlResult, ValueRef},
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{
    PROFILE_KIND, available_wiki_features,
    catalog::{FieldSuggestion, field_suggestions},
    invalid, require_scope, require_wiki_enabled,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Kiểu giá trị trường theo `[m02.attribute]` trong danh mục.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, rename = "WikiValueKind")]
pub enum ValueKind {
    Text,
    Number,
    Date,
    Option,
    Ref,
}

impl ValueKind {
    pub(super) const ALL: [Self; 5] = [
        Self::Text,
        Self::Number,
        Self::Date,
        Self::Option,
        Self::Ref,
    ];

    pub(super) fn code(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Date => "date",
            Self::Option => "option",
            Self::Ref => "ref",
        }
    }

    pub(super) fn parse(code: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
            .ok_or_else(|| {
                AppError::new("db.integrity").with_detail(format!("Unknown value kind {code}"))
            })
    }

    fn ref_kind(self) -> Option<&'static str> {
        (self == Self::Ref).then_some(PROFILE_KIND)
    }
}

impl FromSql for ValueKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Self::parse(value.as_str()?).map_err(|error| FromSqlError::Other(Box::new(error)))
    }
}

/// Dữ liệu của một định nghĩa trường mới. Mã có hiệu lực trong đúng phạm vi được cấp.
#[derive(Clone, Debug)]
pub struct NewDefinition<'a> {
    pub code: &'a str,
    pub name: &'a str,
    pub kind: ValueKind,
    pub unit: Option<&'a str>,
    pub time_varying: bool,
    pub sort: i64,
}

/// Định nghĩa đọc từ kho, gồm cả trường đã ẩn.
#[derive(Debug, Eq, PartialEq)]
pub struct Definition {
    pub code: String,
    pub name: String,
    pub kind: ValueKind,
    pub ref_kind: Option<String>,
    pub unit: Option<String>,
    pub function_key: Option<String>,
    pub time_varying: bool,
    pub hidden: bool,
    pub builtin: bool,
    pub sort: i64,
    pub created_utc_ms: UtcMs,
    /// Giữ được nhiều điều cùng lúc ở Dữ kiện theo mốc.
    pub many: bool,
}

impl Definition {
    /// Mục được gợi ý cho định nghĩa có sẵn khi hiển thị hồ sơ.
    pub fn suggested_section(&self) -> Option<&'static str> {
        if !self.builtin {
            return None;
        }
        super::catalog::builtin_section(&self.code)
    }
}

/// Tùy chọn của một trường. Giá trị giữ ID dù tên hoặc cờ ẩn thay đổi.
#[derive(Debug, Eq, PartialEq)]
pub struct FieldOption {
    pub id: Uuid,
    pub name: String,
    pub sort: i64,
    pub hidden: bool,
    pub builtin: bool,
}

/// Tạo trường và các tùy chọn ban đầu trong một giao dịch. Mã trùng trả `conflict.state`.
/// Mã rỗng hoặc tùy chọn cho kiểu khác `option` trả `input.invalid`.
/// Khi Wiki tắt trả `module.off`.
pub fn create_definition(
    vault: &Vault,
    scope_id: Uuid,
    definition: &NewDefinition<'_>,
    option_names: &[&str],
    now: UtcMs,
) -> Result<Vec<Uuid>, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope_id)?;
        create_in(tx, scope_id, definition, option_names, now, None)
    })
}
use super::edit::{conflict, key};

pub(super) fn create_custom(
    vault: &Vault,
    scope: Uuid,
    op: Uuid,
    definition: &NewDefinition<'_>,
    names: &[&str],
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope)?;
        let d = NewDefinition {
            sort: next_sort(tx, scope)?,
            ..definition.clone()
        };
        create_in(tx, scope, &d, names, now, Some(op))?;
        Ok(())
    })
}

/// Trường của phạm vi ứng với một gợi ý: cùng mã trước, rồi cùng tên sau bỏ dấu. Cùng tên thì
/// trường đang hiện đứng trước trường đang ẩn.
fn matching_definition<'a>(
    definitions: &'a [Definition],
    suggestion: &FieldSuggestion,
) -> Result<Option<&'a Definition>, AppError> {
    if let Some(found) = definitions.iter().find(|d| d.code == suggestion.code) {
        return Ok(Some(found));
    }
    let wanted = key(&suggestion.name)?;
    Ok(definitions
        .iter()
        .filter(|d| key(&d.name).ok().as_ref() == Some(&wanted))
        .min_by_key(|d| d.hidden))
}

/// Tạo trường từ gợi ý của danh mục, hoặc trả mã trường đã có, kể cả khi khác kiểu.
/// Mã gợi ý lạ trả `input.invalid`; trường đã có đang ẩn trả `conflict.state` kèm mã trường.
/// Khi Wiki tắt trả `module.off`.
pub(super) fn create_suggested(
    vault: &Vault,
    scope: Uuid,
    code: &str,
    now: UtcMs,
) -> Result<String, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope)?;
        let suggestion = field_suggestions()?
            .iter()
            .find(|field| field.code == code)
            .ok_or_else(|| invalid("suggestion"))?;
        let definitions = read_all(tx, scope, true)?;
        if let Some(found) = matching_definition(&definitions, suggestion)? {
            return if found.hidden {
                Err(conflict(&found.code))
            } else {
                Ok(found.code.clone())
            };
        }
        let definition = NewDefinition {
            code: &suggestion.code,
            name: &suggestion.name,
            kind: ValueKind::Text,
            unit: None,
            time_varying: false,
            sort: next_sort(tx, scope)?,
        };
        insert_definition(tx, scope, &definition, true, now)?;
        if suggestion.many {
            write_many(tx, scope, &suggestion.code, true)?;
        }
        Ok(suggestion.code.clone())
    })
}

/// Mọi trường của phạm vi, kể cả trường ẩn, và các gợi ý chưa có trường ứng với nó, trong một
/// ảnh chụp. Mục có tính năng đang tắt thì không có gợi ý, Wiki tắt thì không có gợi ý nào.
/// Phạm vi chưa tồn tại trả `notfound.object`.
pub(super) fn list_with_suggestions(
    vault: &Vault,
    scope: Uuid,
) -> Result<(Vec<Definition>, Vec<&'static FieldSuggestion>), AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let definitions = read_all(conn, scope, true)?;
        let features = match available_wiki_features(conn, scope) {
            Err(error) if error.code == "module.off" => return Ok((definitions, Vec::new())),
            result => result?,
        };
        let mut suggestions = Vec::new();
        for field in field_suggestions()? {
            let enabled = field
                .feature
                .as_ref()
                .is_none_or(|feature| features.get(feature).is_some_and(|status| status.value));
            if enabled && matching_definition(&definitions, field)?.is_none() {
                suggestions.push(field);
            }
        }
        Ok((definitions, suggestions))
    })
}

fn next_sort(tx: &Transaction<'_>, scope: Uuid) -> Result<i64, AppError> {
    Ok(tx.query_row(
        "SELECT coalesce(max(sort),-1)+1 FROM wiki_attribute_defs WHERE scope_id=?",
        [scope.as_bytes()],
        |row| row.get(0),
    )?)
}

fn create_in(
    tx: &Transaction<'_>,
    scope: Uuid,
    d: &NewDefinition<'_>,
    names: &[&str],
    now: UtcMs,
    op: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    if d.code.is_empty() {
        return Err(invalid("attribute_code"));
    }
    if !names.is_empty() && d.kind != ValueKind::Option {
        return Err(invalid("options"));
    }
    let wanted = key(d.name)?;
    let mut seen = std::collections::HashMap::new();
    let mut ids = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let id = op.map_or_else(Uuid::new_v4, |ns| {
            Uuid::new_v5(&ns, i.to_string().as_bytes())
        });
        if let Some(first) = seen.insert(key(name)?, id) {
            return Err(conflict(first));
        }
        ids.push(id);
    }
    let mut stmt = tx.prepare(&format!("{DEFINITION_COLUMNS} WHERE scope_id=?"))?;
    for row in stmt.query_map([scope.as_bytes()], definition_row)? {
        let row = row?;
        if row.code == d.code {
            if op.is_some()
                && !row.builtin
                && row.name == d.name
                && row.kind == d.kind
                && row.unit.as_deref() == d.unit
                && row.time_varying == d.time_varying
            {
                let options=tx.prepare("SELECT option_id,name FROM wiki_attribute_options WHERE scope_id=? AND attribute_code=? ORDER BY sort,option_id")?.query_map(params![scope.as_bytes(),d.code],|r|Ok((Uuid::from_bytes(r.get(0)?),r.get::<_,String>(1)?)))?.collect::<Result<Vec<_>,_>>()?;
                if options
                    .iter()
                    .map(|(id, n)| (id, n.as_str()))
                    .eq(ids.iter().zip(names.iter().copied()))
                {
                    return Ok(ids);
                }
            }
            return Err(conflict(d.code));
        }
        if key(&row.name).ok().as_ref() == Some(&wanted) {
            return Err(conflict(row.code));
        }
    }
    if !insert_definition(tx, scope, d, false, now)? {
        return Err(conflict(d.code));
    }
    for (sort, (&id, name)) in (0_i64..).zip(ids.iter().zip(names)) {
        insert_option(tx, scope, d.code, name, sort, id)?;
    }
    Ok(ids)
}
/// Tạo trường tự đặt `code` giống trường `from` về kiểu, đơn vị, cờ và mọi lựa chọn, trong giao dịch
/// của bên gọi. `option_id` cho ID mới của từng lựa chọn.
pub(super) fn create_variant(
    tx: &Transaction<'_>,
    scope: Uuid,
    from: &str,
    (code, name): (&str, &str),
    option_id: impl Fn(Uuid) -> Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    let original = read_definition(tx, scope, from)?;
    let variant = NewDefinition {
        code,
        name,
        kind: original.kind,
        unit: original.unit.as_deref(),
        time_varying: original.time_varying,
        sort: next_sort(tx, scope)?,
    };
    if !insert_definition(tx, scope, &variant, false, now)? {
        return Err(conflict(code));
    }
    tx.execute(
        "UPDATE wiki_attribute_defs SET hidden = ?3, many = ?4
         WHERE scope_id = ?1 AND attribute_code = ?2",
        params![scope.as_bytes(), code, original.hidden, original.many],
    )?;
    for (_, option) in read_options_in(tx, scope, &[from.to_owned()])? {
        let id = option_id(option.id);
        insert_option(tx, scope, code, &option.name, option.sort, id)?;
        tx.execute(
            "UPDATE wiki_attribute_options SET hidden = ?2 WHERE option_id = ?1",
            params![id.as_bytes(), option.hidden],
        )?;
    }
    Ok(())
}

/// Tên chưa trường nào của phạm vi mang, so sau khi bỏ dấu; trùng thì thêm số như tên mục.
pub(super) fn free_name(taken: &mut Vec<String>, name: &str) -> Result<String, AppError> {
    let mut candidate = name.to_owned();
    let mut number = 2;
    loop {
        let wanted = key(&candidate)?;
        if !taken.contains(&wanted) {
            taken.push(wanted);
            return Ok(candidate);
        }
        candidate = format!("{name} ({number})");
        number += 1;
    }
}

/// Gỡ trường không hồ sơ nào trong phạm vi còn giá trị, kể cả giá trị một lượt gộp đang cất để hoàn
/// tác. Đang dùng thì để yên.
pub(super) fn remove_unused(tx: &Transaction<'_>, scope: Uuid, code: &str) -> Result<(), AppError> {
    let used = tx
        .prepare(
            "SELECT 1 FROM wiki_attributes a JOIN objects o ON o.object_id = a.profile_id
             WHERE o.owner_scope_id = ?1 AND a.attribute_code = ?2
             UNION ALL
             SELECT 1 FROM wiki_merges WHERE undone_utc_ms IS NULL AND instr(dropped, ?2) > 0",
        )?
        .exists(params![scope.as_bytes(), code])?;
    if !used {
        // Lựa chọn có khóa ngoại tới trường nên phải đi trước.
        for table in ["wiki_attribute_options", "wiki_attribute_defs"] {
            tx.execute(
                &format!("DELETE FROM {table} WHERE scope_id = ?1 AND attribute_code = ?2"),
                params![scope.as_bytes(), code],
            )?;
        }
    }
    Ok(())
}

pub(super) fn insert_definition(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    definition: &NewDefinition<'_>,
    builtin: bool,
    now: UtcMs,
) -> Result<bool, AppError> {
    Ok(tx.execute(
        "INSERT INTO wiki_attribute_defs
           (scope_id, attribute_code, name, value_kind, ref_kind, unit, time_varying, builtin, sort, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT (scope_id, attribute_code) DO NOTHING",
        params![scope_id.as_bytes(), definition.code, definition.name, definition.kind.code(),
            definition.kind.ref_kind(), definition.unit, definition.time_varying, builtin, definition.sort, now],
    )? != 0)
}

/// Đọc định nghĩa theo mã, kể cả khi ẩn. Trả `notfound.object` nếu mã chưa có trong phạm vi.
pub fn get_definition(vault: &Vault, scope_id: Uuid, code: &str) -> Result<Definition, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_definition(conn, scope_id, code)
    })
}

pub(super) fn read_definition(
    conn: &Connection,
    scope_id: Uuid,
    code: &str,
) -> Result<Definition, AppError> {
    let sql = format!("{DEFINITION_COLUMNS} WHERE scope_id = ?1 AND attribute_code = ?2");
    conn.query_row(&sql, params![scope_id.as_bytes(), code], definition_row)
        .optional()?
        .ok_or_else(|| AppError::new("notfound.object").with_detail("Field definition not found"))
}

const DEFINITION_COLUMNS: &str =
    "SELECT attribute_code, name, value_kind, ref_kind, unit, function_key, time_varying, hidden, builtin, sort, created_utc_ms, many
     FROM wiki_attribute_defs";

fn definition_row(row: &Row<'_>) -> rusqlite::Result<Definition> {
    Ok(Definition {
        code: row.get(0)?,
        name: row.get(1)?,
        kind: row.get(2)?,
        ref_kind: row.get(3)?,
        unit: row.get(4)?,
        function_key: row.get(5)?,
        time_varying: row.get(6)?,
        hidden: row.get(7)?,
        builtin: row.get(8)?,
        sort: row.get(9)?,
        created_utc_ms: row.get(10)?,
        many: row.get(11)?,
    })
}

/// Đọc các định nghĩa có mã trong lô, chỉ ở từ điển của `scope_id`, gồm cả trường ẩn.
/// Một câu SQL cho mọi cỡ lô. Mã không có được bỏ qua.
pub(super) fn read_definitions_in(
    conn: &Connection,
    scope_id: Uuid,
    codes: &[String],
) -> Result<Vec<Definition>, AppError> {
    let sql = format!(
        "{DEFINITION_COLUMNS}
         WHERE scope_id = ?1 AND attribute_code IN (SELECT value FROM json_each(?2))"
    );
    let mut stmt = conn.prepare(&sql)?;
    Ok(stmt
        .query_map(
            params![scope_id.as_bytes(), serde_json::json!(codes).to_string()],
            definition_row,
        )?
        .collect::<Result<_, _>>()?)
}

/// Đọc tùy chọn của các mã trong lô kèm mã trường, gồm cả tùy chọn ẩn, xếp theo `sort` rồi ID.
/// Một câu SQL cho mọi cỡ lô.
pub(super) fn read_options_in(
    conn: &Connection,
    scope_id: Uuid,
    codes: &[String],
) -> Result<Vec<(String, FieldOption)>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT option_id, name, sort, hidden, builtin, attribute_code
         FROM wiki_attribute_options
         WHERE scope_id = ?1 AND attribute_code IN (SELECT value FROM json_each(?2))
         ORDER BY sort, option_id",
    )?;
    Ok(stmt
        .query_map(
            params![scope_id.as_bytes(), serde_json::json!(codes).to_string()],
            |row| Ok((row.get(5)?, option_row(row)?)),
        )?
        .collect::<Result<_, _>>()?)
}

/// Liệt kê định nghĩa theo thứ tự lưu, có thể bao gồm trường ẩn.
/// Phạm vi chưa tồn tại trả `notfound.object`.
pub fn list_definitions(
    vault: &Vault,
    scope_id: Uuid,
    include_hidden: bool,
) -> Result<Vec<Definition>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_all(conn, scope_id, include_hidden)
    })
}

/// Mã, tên và cờ «nhiều điều» của mọi trường trong phạm vi. Trường mang kiểu lạ vẫn có mặt.
pub(super) fn read_names(
    conn: &Connection,
    scope_id: Uuid,
) -> Result<Vec<(String, String, bool)>, AppError> {
    Ok(conn
        .prepare("SELECT attribute_code, name, many FROM wiki_attribute_defs WHERE scope_id = ?1")?
        .query_map([scope_id.as_bytes()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<_, _>>()?)
}

fn read_all(
    conn: &Connection,
    scope_id: Uuid,
    include_hidden: bool,
) -> Result<Vec<Definition>, AppError> {
    require_scope(conn, scope_id)?;
    let sql = format!(
        "{DEFINITION_COLUMNS}
         WHERE scope_id = ?1 AND (?2 OR hidden = 0) ORDER BY sort, attribute_code"
    );
    let mut stmt = conn.prepare(&sql)?;
    Ok(stmt
        .query_map(params![scope_id.as_bytes(), include_hidden], definition_row)?
        .collect::<Result<_, _>>()?)
}

/// Đổi tên hiển thị, giữ nguyên mã và giá trị. Mã thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn rename_definition(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
    name: &str,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope_id)?;
        require_changed(tx.execute(
            "UPDATE wiki_attribute_defs SET name = ?3 WHERE scope_id = ?1 AND attribute_code = ?2",
            params![scope_id.as_bytes(), code, name],
        )?)
    })
}

/// Ẩn hoặc hiện định nghĩa, giữ nguyên giá trị và tùy chọn. Mã thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn set_definition_hidden(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
    hidden: bool,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope_id)?;
        require_changed(tx.execute(
            "UPDATE wiki_attribute_defs SET hidden = ?3 WHERE scope_id = ?1 AND attribute_code = ?2",
            params![scope_id.as_bytes(), code, hidden],
        )?)
    })
}

fn write_many(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    code: &str,
    many: bool,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE wiki_attribute_defs SET many = ?3 WHERE scope_id = ?1 AND attribute_code = ?2",
        params![scope_id.as_bytes(), code, many],
    )?;
    Ok(())
}

/// Đổi trường giữa một giá trị và nhiều điều cùng lúc, không đụng bản ghi nào theo mốc.
/// Đặt lại cùng lựa chọn thì thành công. Mã thiếu trả `notfound.object`, trường khác kiểu Chữ
/// trả `input.invalid`. Khi Wiki tắt trả `module.off`.
pub fn set_definition_many(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
    many: bool,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope_id)?;
        let kind = read_definition(tx, scope_id, code)?.kind;
        if many && kind != ValueKind::Text {
            return Err(invalid("many"));
        }
        write_many(tx, scope_id, code, many)
    })
}

/// Đổi kiểu khi trường chưa có giá trị trong phạm vi. Nếu đã dùng, trả `conflict.state`;
/// thiếu định nghĩa trả `notfound.object`. Giữ nguyên tùy chọn lưu sẵn.
/// Rời kiểu Chữ thì trường về một giá trị.
/// Khi Wiki tắt trả `module.off`.
pub fn change_definition_kind(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
    kind: ValueKind,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope_id)?;
        if read_definition(tx, scope_id, code)?.kind == kind {
            return Ok(());
        }
        let has_values = tx
            .prepare(
                "SELECT 1 FROM wiki_attributes AS a JOIN objects AS o ON o.object_id = a.profile_id
             WHERE o.owner_scope_id = ?1 AND a.attribute_code = ?2",
            )?
            .exists(params![scope_id.as_bytes(), code])?;
        if has_values {
            return Err(AppError::new("conflict.state").with_detail("Field kind is already in use"));
        }
        tx.execute(
            "UPDATE wiki_attribute_defs SET value_kind = ?3, ref_kind = ?4,
                 many = many AND ?3 = 'text'
             WHERE scope_id = ?1 AND attribute_code = ?2",
            params![scope_id.as_bytes(), code, kind.code(), kind.ref_kind()],
        )?;
        Ok(())
    })
}

/// Thêm tùy chọn. Định nghĩa thiếu trả `notfound.object`, kiểu khác `option` hoặc ẩn trả `input.invalid`.
/// Khi Wiki tắt trả `module.off`.
pub fn add_option(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
    name: &str,
    sort: i64,
) -> Result<Uuid, AppError> {
    add_with_id(vault, scope_id, code, name, Some(sort), Uuid::new_v4())
}
pub(super) fn add_with_id(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
    name: &str,
    sort: Option<i64>,
    id: Uuid,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, scope_id)?;
        let wanted = key(name)?;
        let same = tx
            .query_row(
                "SELECT scope_id = ?1 AND attribute_code = ?2 AND name = ?3
             FROM wiki_attribute_options WHERE option_id = ?4",
                params![scope_id.as_bytes(), code, name, id.as_bytes()],
                |row| row.get::<_, bool>(0),
            )
            .optional()?;
        if let Some(matches) = same {
            return if matches { Ok(id) } else { Err(conflict(id)) };
        }

        let definition = read_definition(tx, scope_id, code)?;
        if definition.kind != ValueKind::Option || definition.hidden {
            return Err(invalid("attribute_code"));
        }

        let mut stmt = tx.prepare(
            "SELECT option_id, name, sort, hidden, builtin FROM wiki_attribute_options
             WHERE scope_id = ?1 AND attribute_code = ?2 ORDER BY sort, option_id",
        )?;
        let mut next = 0;
        for row in stmt.query_map(params![scope_id.as_bytes(), code], option_row)? {
            let row = row?;
            if key(&row.name).ok().as_ref() == Some(&wanted) {
                return Err(conflict(row.id));
            }
            next = row.sort.saturating_add(1);
        }
        insert_option(tx, scope_id, code, name, sort.unwrap_or(next), id)
    })
}

fn insert_option(
    tx: &Transaction<'_>,
    scope_id: Uuid,
    code: &str,
    name: &str,
    sort: i64,
    id: Uuid,
) -> Result<Uuid, AppError> {
    tx.execute(
        "INSERT INTO wiki_attribute_options (option_id, scope_id, attribute_code, name, sort)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id.as_bytes(), scope_id.as_bytes(), code, name, sort],
    )?;
    Ok(id)
}

/// Đổi tên tùy chọn theo ID, giữ nguyên mọi giá trị dùng ID. ID thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn rename_option(vault: &Vault, id: Uuid, name: &str) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, option_scope(tx, id)?)?;
        require_changed(tx.execute(
            "UPDATE wiki_attribute_options SET name = ?2 WHERE option_id = ?1",
            params![id.as_bytes(), name],
        )?)
    })
}

/// Ẩn hoặc hiện tùy chọn, giữ nguyên liên kết. ID thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn set_option_hidden(vault: &Vault, id: Uuid, hidden: bool) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, option_scope(tx, id)?)?;
        require_changed(tx.execute(
            "UPDATE wiki_attribute_options SET hidden = ?2 WHERE option_id = ?1",
            params![id.as_bytes(), hidden],
        )?)
    })
}

fn option_scope(conn: &Connection, id: Uuid) -> Result<Uuid, AppError> {
    conn.query_row(
        "SELECT scope_id FROM wiki_attribute_options WHERE option_id = ?1",
        [id.as_bytes()],
        |row| row.get(0).map(Uuid::from_bytes),
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object"))
}

/// Danh sách chọn mới của một trường. Bỏ tùy chọn ẩn và trả rỗng khi trường ẩn hoặc khác kiểu.
/// Thiếu định nghĩa trả `notfound.object`.
pub fn list_selectable_options(
    vault: &Vault,
    scope_id: Uuid,
    code: &str,
) -> Result<Vec<FieldOption>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let definition = read_definition(conn, scope_id, code)?;
        if definition.hidden || definition.kind != ValueKind::Option {
            return Ok(Vec::new());
        }
        let mut stmt = conn.prepare(
            "SELECT option_id, name, sort, hidden, builtin FROM wiki_attribute_options
             WHERE scope_id = ?1 AND attribute_code = ?2 AND hidden = 0 ORDER BY sort, option_id",
        )?;
        Ok(stmt
            .query_map(params![scope_id.as_bytes(), code], option_row)?
            .collect::<Result<_, _>>()?)
    })
}

pub(super) fn find_option(
    conn: &Connection,
    scope_id: Uuid,
    code: &str,
    id: Uuid,
) -> Result<Option<FieldOption>, AppError> {
    Ok(conn
        .query_row(
            "SELECT option_id, name, sort, hidden, builtin FROM wiki_attribute_options
         WHERE scope_id = ?1 AND attribute_code = ?2 AND option_id = ?3",
            params![scope_id.as_bytes(), code, id.as_bytes()],
            option_row,
        )
        .optional()?)
}

fn option_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<FieldOption> {
    Ok(FieldOption {
        id: Uuid::from_bytes(row.get(0)?),
        name: row.get(1)?,
        sort: row.get(2)?,
        hidden: row.get(3)?,
        builtin: row.get(4)?,
    })
}

pub(super) fn require_changed(rows: usize) -> Result<(), AppError> {
    if rows == 0 {
        return Err(AppError::new("notfound.object"));
    }
    Ok(())
}
