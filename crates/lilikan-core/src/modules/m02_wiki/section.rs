//! Mục theo hồ sơ và gợi ý theo danh mục. Mục con giữ mã khi đổi cha hoặc cờ ẩn.

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{available_wiki_features, invalid, profile::ProfileHead, profile_scope};
use crate::{
    common::{error::AppError, id::DocId},
    foundation::n1_vault::storage::{DbFile, Vault},
};

mod body;
pub use body::create_section_body;
pub(super) use body::{copy_bodies, owner_context, section_bodies};

/// Mục lưu trong danh mục, phù hợp với nhãn của hồ sơ và tính năng bật.
#[derive(Debug, Eq, PartialEq)]
pub struct SectionSuggestion {
    pub code: String,
    pub name: String,
}

/// Mục đã thêm vào hồ sơ. Cờ ẩn và thu gọn giữ độc lập.
#[derive(Debug, Eq, PartialEq)]
pub struct ProfileSection {
    pub code: String,
    pub name: Option<String>,
    pub parent_code: Option<String>,
    pub position: i64,
    pub collapsed: bool,
    pub hidden: bool,
    /// Bài viết của mục, trống khi chưa viết.
    pub body_doc_id: Option<DocId>,
}

/// Gợi ý mỗi mục đúng một lần nếu khớp ít nhất một nhãn hay dùng chung.
/// Wiki tắt trả `module.off`; hồ sơ hoặc phạm vi thiếu trả `notfound.object`.
pub fn suggest_sections(
    vault: &Vault,
    profile_id: Uuid,
) -> Result<Vec<SectionSuggestion>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_suggestions(conn, profile_scope(conn, profile_id)?, profile_id)
    })
}

/// Như `suggest_sections`, trên ảnh chụp do bên gọi giữ.
pub(super) fn read_suggestions(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
) -> Result<Vec<SectionSuggestion>, AppError> {
    let features = available_wiki_features(conn, scope_id)?;
    let enabled = |feature: &str| features.get(feature).is_some_and(|status| status.value);
    let mut stmt = conn.prepare(
        "SELECT section_code, name, feature_key FROM wiki_section_catalog AS s
         WHERE scope_id = ?1 AND EXISTS (
            SELECT 1 FROM json_each(s.applies_to) AS t WHERE t.value = '*' OR EXISTS (
                SELECT 1 FROM wiki_profile_types AS p WHERE p.profile_id = ?2 AND p.type_code = t.value
            )
         ) ORDER BY sort, section_code",
    )?;
    let rows = stmt.query_map(params![scope_id.as_bytes(), profile_id.as_bytes()], |row| {
        Ok((
            SectionSuggestion {
                code: row.get(0)?,
                name: row.get(1)?,
            },
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut suggestions = Vec::new();
    for row in rows {
        let (section, feature) = row?;
        if feature.as_deref().is_none_or(enabled) {
            suggestions.push(section);
        }
    }
    Ok(suggestions)
}

use super::edit::{self, conflict, key};
use crate::common::{
    UtcMs,
    clock::{Clock, SystemClock},
    id::OpId,
};

pub(super) enum Change<'a> {
    Add,
    Create(&'a str, &'a str, bool),
    Move(Option<&'a str>),
    Rename(&'a str),
    Hidden(bool),
}

/// Đặt mục vào chỗ mới giữa các mục cùng cha, hoặc dồn lại chỗ của nó trước khi gỡ.
pub(super) fn place(
    tx: &Connection,
    id: Uuid,
    parent: Option<&str>,
    code: &str,
    position: Option<i64>,
    remove: bool,
) -> Result<bool, AppError> {
    let rows=tx.prepare("SELECT section_code,position FROM wiki_sections WHERE profile_id=? AND parent_section_code IS ? ORDER BY position,section_code")?
.query_map(params![id.as_bytes(),parent],|r|Ok((r.get::<_,String>(0)?,r.get(1)?)))?.collect::<Result<Vec<_>,_>>()?;
    edit::reorder(rows, &code.to_owned(), position, remove, |c, i| {
        tx.execute(
            "UPDATE wiki_sections SET position=? WHERE profile_id=? AND section_code=?",
            params![i, id.as_bytes(), c],
        )?;
        Ok(())
    })
}

fn in_catalog(tx: &Connection, scope: Uuid, code: &str) -> Result<bool, AppError> {
    Ok(tx
        .prepare("SELECT 1 FROM wiki_section_catalog WHERE scope_id=? AND section_code=?")?
        .exists(params![scope.as_bytes(), code])?)
}

fn insert_root(
    tx: &Connection,
    profile: Uuid,
    code: &str,
    position: Option<i64>,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO wiki_sections(profile_id,section_code,position) VALUES(?,?,0)",
        params![profile.as_bytes(), code],
    )?;
    place(tx, profile, None, code, position, false)?;
    Ok(())
}

/// Bảo đảm hồ sơ có mục trong giao dịch của bên gọi: mục chưa có thì thêm từ danh mục vào cuối.
/// Mục không có ở hồ sơ lẫn danh mục trả `input.invalid`. Bên gọi phát sự kiện.
pub(super) fn ensure_section(
    tx: &Connection,
    profile: &ProfileHead,
    code: &str,
) -> Result<(), AppError> {
    let present = tx
        .prepare("SELECT 1 FROM wiki_sections WHERE profile_id=? AND section_code=?")?
        .exists(params![profile.id.as_bytes(), code])?;
    if present {
        return Ok(());
    }
    if !in_catalog(tx, profile.scope, code)? {
        return Err(invalid("section_code"));
    }
    insert_root(tx, profile.id, code, None)
}

// MHT-05/06: một kết nối ghi cho mỗi kho. Chỉ cần nhớ lượt thêm gần nhất
// của từng hồ sơ trong phiên, kể cả khi mục đã có. DDL tạm cùng giao dịch
// nên lỗi hoặc ngắt trước commit sẽ trả lại lượt cũ. CREATE AS không tăng
// total_changes nên giữ nguyên commit_seq khi hồ sơ không đổi.
// Trả `true` khi đây là lượt gửi lại của lượt thêm gần nhất.
fn bind_add(
    tx: &Connection,
    profile: Uuid,
    op: OpId,
    code: &str,
    position: Option<i64>,
) -> Result<bool, AppError> {
    // Phần động của tên bảng chỉ gồm chữ số hex của UUID do lõi xác định.
    let table = format!("wiki_section_add_{}", profile.simple());
    if tx
        .prepare("SELECT 1 FROM sqlite_temp_master WHERE type='table' AND name=?")?
        .exists([&table])?
    {
        let (same_op, same_request): (bool, bool) = tx.query_row(
            &format!("SELECT op_id=?1, section_code=?2 AND position IS ?3 FROM temp.{table}"),
            params![op.0.as_bytes(), code, position],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if same_op {
            return if same_request {
                Ok(true)
            } else {
                Err(conflict(code))
            };
        }
        tx.execute(&format!("DROP TABLE temp.{table}"), [])?;
    }
    tx.execute(
        &format!(
            "CREATE TEMP TABLE {table} AS SELECT ?1 AS op_id, ?2 AS section_code, ?3 AS position"
        ),
        params![op.0.as_bytes(), code, position],
    )?;
    Ok(false)
}

pub(super) fn change(
    vault: &Vault,
    op: OpId,
    profile: Uuid,
    now: UtcMs,
    code: &str,
    position: Option<i64>,
    action: Change<'_>,
) -> Result<(), AppError> {
    edit::edit(vault, op, profile, now, |tx, h| {
        let id = h.id;
        let rows = read_sections(tx, h.scope, id, true)?;
        let old = rows.iter().find(|s| s.code == code);
        let unique = |parent: &str, name: &str| -> Result<(), AppError> {
            let wanted = key(name)?;
            for s in &rows {
                if s.code != code
                    && s.parent_code.as_deref() == Some(parent)
                    && key(s.name.as_deref().unwrap_or_default()).ok().as_ref() == Some(&wanted)
                {
                    return Err(conflict(&s.code));
                }
            }
            Ok(())
        };
        let missing = || AppError::new("notfound.object");
        let catalog = || in_catalog(tx, h.scope, code);
        match action {
            Change::Add => {
                let replayed = bind_add(tx, id, op, code, position)?;
                if !catalog()? {
                    return Err(invalid("section_code"));
                }
                if let Some(s) = old {
                    // Thêm lại mục đã bỏ thì hiện lại ở chỗ cũ. Lượt gửi lại đến sau khi
                    // tác giả bỏ mục không được hiện mục trở lại.
                    return if s.hidden && !replayed {
                        set_hidden(tx, id, code, false)
                    } else {
                        Ok(false)
                    };
                }
                insert_root(tx, id, code, position)?;
            }
            Change::Create(parent, name, exact) => {
                key(name)?;
                if let Some(s) = old {
                    return if s.parent_code.as_deref() == Some(parent)
                        && s.name.as_deref() == Some(name)
                    {
                        Ok(false)
                    } else {
                        Err(conflict(code))
                    };
                }
                require_parent(tx, id, parent)?;
                if catalog()? {
                    return Err(conflict(code));
                }
                unique(parent, name)?;
                tx.execute("INSERT INTO wiki_sections(profile_id,section_code,name,parent_section_code,position) VALUES(?,?,?,?,0)",params![id.as_bytes(),code,name,parent])?;
                if exact {
                    tx.execute(
                        "UPDATE wiki_sections SET position=? WHERE profile_id=? AND section_code=?",
                        params![position, id.as_bytes(), code],
                    )?;
                } else {
                    place(tx, id, Some(parent), code, position, false)?;
                }
            }
            Change::Move(target) => {
                let s = old.ok_or_else(missing)?;
                let Some(parent) = s.parent_code.as_deref() else {
                    // Mục lớn chỉ đổi thứ tự giữa các mục lớn, không thành mục nhỏ.
                    if target.is_some() {
                        return Err(invalid("parent_section_code"));
                    }
                    return place(tx, id, None, code, position, false);
                };
                let target = target.unwrap_or(parent);
                require_parent(tx, id, target)?;
                let moved = target != parent;
                if moved {
                    unique(target, s.name.as_deref().unwrap_or_default())?;
                    place(tx, id, Some(parent), code, None, true)?;
                    tx.execute("UPDATE wiki_sections SET parent_section_code=? WHERE profile_id=? AND section_code=?",params![target,id.as_bytes(),code])?;
                }
                return Ok(place(tx, id, Some(target), code, position, false)? || moved);
            }
            Change::Rename(name) => {
                let s = old.ok_or_else(missing)?;
                unique(s.parent_code.as_deref().ok_or_else(missing)?, name)?;
                if s.name.as_deref() == Some(name) {
                    return Ok(false);
                }
                tx.execute(
                    "UPDATE wiki_sections SET name=? WHERE profile_id=? AND section_code=?",
                    params![name, id.as_bytes(), code],
                )?;
            }
            Change::Hidden(hidden) => {
                if old.ok_or_else(missing)?.hidden == hidden {
                    return Ok(false);
                }
                return set_hidden(tx, id, code, hidden);
            }
        }
        Ok(true)
    })
}

fn set_hidden(tx: &Connection, id: Uuid, code: &str, hidden: bool) -> Result<bool, AppError> {
    tx.execute(
        "UPDATE wiki_sections SET hidden=? WHERE profile_id=? AND section_code=?",
        params![hidden, id.as_bytes(), code],
    )?;
    Ok(true)
}

/// Thêm mục gốc có trong danh mục của phạm vi. Mã không có trả `input.invalid`;
/// hồ sơ thiếu trả `notfound.object`. Lặp lại giữ mục hiện có, mục đang ẩn thì hiện lại ở chỗ cũ.
/// Khi Wiki tắt trả `module.off`.
pub fn add_catalog_section(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    position: i64,
) -> Result<(), AppError> {
    let op = OpId::new();
    change(
        vault,
        op,
        profile_id,
        SystemClock::default().utc_now_ms()?,
        code,
        Some(position),
        Change::Add,
    )
}

/// Tạo mục con riêng dưới mục gốc của cùng hồ sơ. Cha sai trả `input.invalid`;
/// trùng mã trả `conflict.state` và giữ mục có trước.
/// Khi Wiki tắt trả `module.off`.
pub fn create_subsection(
    vault: &Vault,
    profile_id: Uuid,
    parent_code: &str,
    name: &str,
    position: i64,
) -> Result<String, AppError> {
    let op = OpId::new();
    let generated = edit::code(op.0);
    let code = generated.as_str();
    change(
        vault,
        op,
        profile_id,
        SystemClock::default().utc_now_ms()?,
        code,
        Some(position),
        Change::Create(parent_code, name, true),
    )?;
    Ok(generated)
}

fn require_parent(conn: &Connection, profile_id: Uuid, code: &str) -> Result<(), AppError> {
    let valid = conn.prepare(
        "SELECT 1 FROM wiki_sections WHERE profile_id = ?1 AND section_code = ?2 AND parent_section_code IS NULL",
    )?.exists(params![profile_id.as_bytes(), code])?;
    if !valid {
        return Err(invalid("parent_section_code"));
    }
    Ok(())
}

/// Dời mục con, giữ nguyên mã, giá trị và trạng thái thu gọn/ẩn.
/// Trả `input.invalid` nếu cha sai hoặc `code` là mục gốc, `notfound.object` nếu không có mục.
/// Khi Wiki tắt trả `module.off`.
pub fn move_subsection(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    parent_code: &str,
) -> Result<(), AppError> {
    let op = OpId::new();
    change(
        vault,
        op,
        profile_id,
        SystemClock::default().utc_now_ms()?,
        code,
        None,
        Change::Move(Some(parent_code)),
    )
}

/// Đổi tên mục con trong đúng hồ sơ. Giữ nguyên mã; mục con thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn rename_subsection(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    name: &str,
) -> Result<(), AppError> {
    let op = OpId::new();
    change(
        vault,
        op,
        profile_id,
        SystemClock::default().utc_now_ms()?,
        code,
        None,
        Change::Rename(name),
    )
}

/// Ẩn hoặc hiện mục gốc hay mục con, giữ nguyên bài, giá trị và cờ thu gọn.
/// Ẩn mục gốc không đổi cờ của mục con bên trong. Mục thiếu trả `notfound.object`.
/// Khi Wiki tắt trả `module.off`.
pub fn set_subsection_hidden(
    vault: &Vault,
    profile_id: Uuid,
    code: &str,
    hidden: bool,
) -> Result<(), AppError> {
    let op = OpId::new();
    change(
        vault,
        op,
        profile_id,
        SystemClock::default().utc_now_ms()?,
        code,
        None,
        Change::Hidden(hidden),
    )
}

/// Đọc các mục theo thứ tự lưu, có thể lấy cả mục ẩn. Khi không lấy mục ẩn thì mục con có
/// mục gốc đang ẩn cũng bị bỏ. Hồ sơ thiếu trả `notfound.object`.
pub fn list_sections(
    vault: &Vault,
    profile_id: Uuid,
    include_hidden: bool,
) -> Result<Vec<ProfileSection>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_sections(
            conn,
            profile_scope(conn, profile_id)?,
            profile_id,
            include_hidden,
        )
    })
}

/// Như `list_sections`, trên ảnh chụp do bên gọi giữ.
pub(super) fn read_sections(
    conn: &Connection,
    scope_id: Uuid,
    profile_id: Uuid,
    include_hidden: bool,
) -> Result<Vec<ProfileSection>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT s.section_code, coalesce(s.name, c.name), s.parent_section_code, s.position, s.collapsed, s.hidden,
                s.body_doc_id
         FROM wiki_sections AS s LEFT JOIN wiki_section_catalog AS c ON c.scope_id = ?3 AND c.section_code = s.section_code
         LEFT JOIN wiki_sections AS parent
             ON parent.profile_id = s.profile_id AND parent.section_code = s.parent_section_code
         WHERE s.profile_id = ?1 AND (?2 OR (s.hidden = 0 AND parent.hidden IS NOT 1))
         ORDER BY s.position, s.section_code",
    )?;
    let rows = stmt.query_map(
        params![profile_id.as_bytes(), include_hidden, scope_id.as_bytes()],
        |row| {
            Ok(ProfileSection {
                code: row.get(0)?,
                name: row.get(1)?,
                parent_code: row.get(2)?,
                position: row.get(3)?,
                collapsed: row.get(4)?,
                hidden: row.get(5)?,
                body_doc_id: row.get::<_, Option<_>>(6)?.map(DocId::from_bytes),
            })
        },
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}
