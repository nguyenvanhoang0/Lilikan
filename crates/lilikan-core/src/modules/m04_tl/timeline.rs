use std::{collections::BTreeMap, sync::OnceLock};

use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use serde::Deserialize;

use super::{context_scope, invalid, not_found, write_scope};
use crate::{
    common::{
        core_text::{TextLanguage, by_code, core_text},
        error::AppError,
        id::{ContextId, OpId},
    },
    contracts::templates::{TemplateHook, template_language},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n6_framework::configuration::ScopeTarget,
    },
};
use uuid::Uuid;

/// Khóa một Timeline trong ngữ cảnh Truyện hoặc Thư viện.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimelineKey {
    pub context_id: ContextId,
    pub timeline_id: Uuid,
}

/// Dòng của Truyện hoặc dòng độc lập trong Thư viện.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineKind {
    Story,
    Standalone,
}

impl TimelineKind {
    fn code(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Standalone => "standalone",
        }
    }
}

/// Thông tin nhận diện Timeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timeline {
    pub key: TimelineKey,
    pub kind: TimelineKind,
    pub name: String,
}

/// Loại cảnh hiện hành trong phạm vi, có thể được tác giả đổi tên hoặc màu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneType {
    pub type_code: String,
    pub name: String,
    pub color: Option<String>,
    pub builtin: bool,
}

/// Tạo Timeline và bù loại cảnh thiếu trong cùng giao dịch. Truyện đã có Timeline
/// trả lại dòng đó. Thư viện dùng cùng ID khi gửi lại cùng `op_id`.
/// Trả `module.off` khi `tl.lin` tắt.
pub fn create_timeline(
    vault: &Vault,
    context_id: ContextId,
    op_id: OpId,
    name: &str,
) -> Result<Timeline, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        ensure_timeline(tx, context_id, scope, op_id.0, name)
    })
}

// Cả lệnh tạo Timeline và lệnh tạo cảnh đầu đều kiểm khả dụng trước khi gọi.
pub(super) fn ensure_timeline(
    tx: &Transaction<'_>,
    context_id: ContextId,
    scope: ScopeTarget,
    timeline_id: Uuid,
    name: &str,
) -> Result<Timeline, AppError> {
    let kind = match scope {
        ScopeTarget::Story(_) => TimelineKind::Story,
        _ => TimelineKind::Standalone,
    };
    let existing = tx
        .query_row(
            "SELECT timeline_id, timeline_kind, name FROM tl_timelines
         WHERE context_id = ?1 AND timeline_kind = ?2
           AND (?2 = 'story' OR timeline_id = ?3)
         ORDER BY timeline_id LIMIT 1",
            params![context_id.to_bytes(), kind.code(), timeline_id.as_bytes()],
            |row| timeline_at(row, context_id),
        )
        .optional()?;
    let timeline = if let Some(existing) = existing {
        existing
    } else {
        let key = TimelineKey {
            context_id,
            timeline_id,
        };
        tx.execute(
            "INSERT INTO tl_timelines (context_id, timeline_id, timeline_kind, name)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                context_id.to_bytes(),
                key.timeline_id.as_bytes(),
                kind.code(),
                name
            ],
        )?;
        Timeline {
            key,
            kind,
            name: name.into(),
        }
    };
    seed_scene_types(tx, scope_id(scope))?;
    Ok(timeline)
}

/// Đọc danh sách Timeline trong ngữ cảnh, kể cả khi `tl.lin` tắt.
/// Trả `notfound.*` nếu ngữ cảnh không đọc được.
pub fn list_timelines(vault: &Vault, context_id: ContextId) -> Result<Vec<Timeline>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        context_scope(conn, context_id)?;
        let mut stmt = conn.prepare(
            "SELECT timeline_id, timeline_kind, name FROM tl_timelines
             WHERE context_id = ?1 ORDER BY timeline_id",
        )?;
        Ok(stmt
            .query_map([context_id.to_bytes()], |row| timeline_at(row, context_id))?
            .collect::<Result<_, _>>()?)
    })
}

/// Đổi tên Timeline trong ngữ cảnh. Trả `notfound.object` khi thiếu dòng,
/// `module.off` khi `tl.lin` tắt.
pub fn rename_timeline(vault: &Vault, key: TimelineKey, name: &str) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        write_scope(tx, key.context_id)?;
        let changed = tx.execute(
            "UPDATE tl_timelines SET name = ?3 WHERE context_id = ?1 AND timeline_id = ?2",
            params![key.context_id.to_bytes(), key.timeline_id.as_bytes(), name],
        )?;
        if changed == 0 {
            Err(not_found())
        } else {
            Ok(())
        }
    })
}

/// Đổi tên và màu loại cảnh đang có trong phạm vi. Trả `input.invalid` khi mã
/// không thuộc phạm vi và `module.off` khi `tl.lin` tắt.
pub fn update_scene_type(
    vault: &Vault,
    context_id: ContextId,
    type_code: &str,
    name: &str,
    color: Option<&str>,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let scope = write_scope(tx, context_id)?;
        let changed = tx.execute(
            "UPDATE tl_scene_types SET name = ?3, color = ?4 WHERE scope_id = ?1 AND type_code = ?2",
            params![scope_id(scope).as_bytes(), type_code, name, color],
        )?;
        if changed == 0 { Err(invalid("type_code")) } else { Ok(()) }
    })
}

/// Timeline duy nhất của Truyện, cùng cách chọn với `ensure_timeline`.
pub(super) fn find_story_timeline(
    conn: &Connection,
    context_id: ContextId,
) -> Result<Option<Timeline>, AppError> {
    Ok(conn
        .query_row(
            "SELECT timeline_id, timeline_kind, name FROM tl_timelines
             WHERE context_id = ?1 AND timeline_kind = 'story'
             ORDER BY timeline_id LIMIT 1",
            [context_id.to_bytes()],
            |row| timeline_at(row, context_id),
        )
        .optional()?)
}

pub(super) fn read_timeline_row(conn: &Connection, key: TimelineKey) -> Result<Timeline, AppError> {
    conn.query_row(
        "SELECT timeline_id, timeline_kind, name FROM tl_timelines
         WHERE context_id = ?1 AND timeline_id = ?2",
        params![key.context_id.to_bytes(), key.timeline_id.as_bytes()],
        |row| timeline_at(row, key.context_id),
    )
    .optional()?
    .ok_or_else(not_found)
}

fn timeline_at(row: &Row<'_>, context_id: ContextId) -> rusqlite::Result<Timeline> {
    let kind = if row.get::<_, String>(1)? == "story" {
        TimelineKind::Story
    } else {
        TimelineKind::Standalone
    };
    Ok(Timeline {
        key: TimelineKey {
            context_id,
            timeline_id: Uuid::from_bytes(row.get(0)?),
        },
        kind,
        name: row.get(2)?,
    })
}

pub(super) fn scope_id(scope: ScopeTarget) -> Uuid {
    match scope {
        ScopeTarget::Story(id) => id.0,
        ScopeTarget::Library(id) => id.0,
        ScopeTarget::Volume(id) => id.0,
    }
}

pub(super) fn read_scene_types(
    conn: &Connection,
    scope: ScopeTarget,
) -> Result<Vec<SceneType>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT type_code, name, color, builtin FROM tl_scene_types WHERE scope_id = ?1
         ORDER BY type_code",
    )?;
    Ok(stmt
        .query_map([scope_id(scope).as_bytes()], |row| {
            Ok(SceneType {
                type_code: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                builtin: row.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?)
}

#[derive(Deserialize)]
struct Catalog {
    tl_scene_type: BTreeMap<String, SceneTypeDefault>,
}

#[derive(Deserialize)]
struct SceneTypeDefault {
    #[serde(rename = "mau")]
    color: String,
}

/// Loại cảnh có sẵn.
pub struct TimelineTemplates;

impl TemplateHook for TimelineTemplates {
    fn translate(
        &self,
        tx: &Transaction<'_>,
        scope_id: Uuid,
        language: TextLanguage,
    ) -> Result<(), AppError> {
        let mut stmt = tx.prepare(
            "UPDATE tl_scene_types SET name = ?3
             WHERE scope_id = ?1 AND type_code = ?2 AND builtin = 1 AND name = ?4",
        )?;
        for (code, name) in &core_text()?.scene_type {
            let (new, old) = (name.get(language), name.get(language.other()));
            stmt.execute(params![scope_id.as_bytes(), code, new, old])?;
        }
        Ok(())
    }
}

fn seed_scene_types(conn: &Connection, scope_id: Uuid) -> Result<(), AppError> {
    static CATALOG: OnceLock<Result<Catalog, String>> = OnceLock::new();
    let catalog = CATALOG
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
            )))
            .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(|error| AppError::new("internal.bug").with_detail(error))?;
    let mut stmt = conn.prepare(
        "INSERT INTO tl_scene_types (scope_id, type_code, name, color, builtin)
         VALUES (?1, ?2, ?3, ?4, 1) ON CONFLICT(scope_id, type_code) DO NOTHING",
    )?;
    let names = &core_text()?.scene_type;
    let language = template_language(conn, scope_id)?;
    for (code, kind) in &catalog.tl_scene_type {
        let name = by_code(names, code)?.get(language);
        stmt.execute(params![scope_id.as_bytes(), code, name, kind.color])?;
    }
    Ok(())
}
