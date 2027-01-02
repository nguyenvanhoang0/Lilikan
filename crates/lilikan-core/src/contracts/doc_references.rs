//! Hợp đồng đọc tham chiếu Doc có khóa ngoại của các mô-đun trong kho.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

use rusqlite::Connection;
use serde::Deserialize;

use crate::common::{
    error::AppError,
    id::{ChapterId, ContextId, DocId},
};

#[derive(Deserialize)]
struct Ownership {
    workspace: BTreeMap<String, Owner>,
}

#[derive(Deserialize)]
struct Owner {
    chu: String,
}

fn read_ownership() -> Result<&'static Ownership, AppError> {
    static OWNERS: OnceLock<Result<Ownership, AppError>> = OnceLock::new();
    OWNERS
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/so_chu_so_huu.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Kiểm các liên kết bền của mô-đun tới Doc hoặc sổ đối tượng trong ảnh chụp của bên gọi.
/// Đọc khai báo khóa ngoại hiện hành, kể cả khi mô-đun đã tắt mà dữ liệu vẫn còn.
pub(crate) fn has_module_reference(conn: &Connection, doc: DocId) -> Result<bool, AppError> {
    let ownership = read_ownership()?;

    // Cùng cách N4 tìm căn cứ giữ revision: tên bảng/cột đến từ SQLite và được trích dẫn
    // bằng %w, còn ID là tham số. Chỉ đọc các bảng mô-đun đã đăng ký chủ sở hữu.
    let mut keys = conn.prepare(
        "SELECT DISTINCT s.name,
                printf('SELECT EXISTS (SELECT 1 FROM \"%w\" WHERE \"%w\" = ?1)', s.name, f.\"from\")
         FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
         WHERE s.type = 'table'
           AND ((f.\"table\" IN ('docs', 'doc_versions', 'doc_revisions') AND f.\"to\" = 'doc_id')
                OR (f.\"table\" = 'objects' AND f.\"to\" = 'object_id'))",
    )?;
    let rows = keys.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (table, sql) = row?;
        if ownership
            .workspace
            .get(&table)
            .is_some_and(|owner| owner.chu.starts_with('m'))
            && conn.query_row(&sql, [doc.to_bytes()], |row| row.get::<_, bool>(0))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Mã các mô-đun còn dòng gắn với Doc, hoặc với mốc, neo, căn cứ của Doc, ở ngữ cảnh đã cho.
/// Bảng không có cột ngữ cảnh được tính theo Doc, vì Bản thảo chỉ có đầu ở một ngữ cảnh.
/// `carried` là mã các mô-đun tự chuyển dữ liệu theo Bản thảo, không tính.
pub(crate) fn module_references(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    carried: &[&str],
) -> Result<BTreeSet<String>, AppError> {
    let ownership = read_ownership()?;
    let mut keys = conn.prepare(
        "SELECT DISTINCT s.name, printf(
                'SELECT EXISTS (SELECT 1 FROM \"%w\" WHERE \"%w\" IN (%s) AND %s)', s.name, f.\"from\",
                CASE f.\"to\"
                  WHEN 'version_id' THEN 'SELECT version_id FROM doc_versions WHERE doc_id = ?1'
                  WHEN 'revision_id' THEN 'SELECT revision_id FROM doc_revisions WHERE doc_id = ?1'
                  WHEN 'anchor_id' THEN 'SELECT anchor_id FROM text_anchors WHERE doc_id = ?1'
                  WHEN 'evidence_id' THEN 'SELECT evidence_id FROM relation_evidence
                                           JOIN text_anchors USING (anchor_id) WHERE doc_id = ?1'
                  ELSE '?1' END,
                CASE WHEN EXISTS (SELECT 1 FROM pragma_table_info(s.name) c WHERE c.name = 'context_id')
                  THEN 'context_id = ?2' ELSE '?2 IS NOT NULL' END)
         FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
         WHERE s.type = 'table'
           AND (f.\"table\", f.\"to\") IN (VALUES
                ('docs', 'doc_id'), ('objects', 'object_id'),
                ('doc_versions', 'doc_id'), ('doc_versions', 'version_id'),
                ('doc_revisions', 'doc_id'), ('doc_revisions', 'revision_id'),
                ('text_anchors', 'anchor_id'), ('anchor_revisions', 'anchor_id'),
                ('relation_evidence', 'evidence_id'))",
    )?;
    let rows = keys.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut modules = BTreeSet::new();
    for row in rows {
        let (table, sql) = row?;
        if let Some(owner) = ownership.workspace.get(&table)
            && owner.chu.starts_with('m')
            && !carried.contains(&owner.chu.as_str())
            && !modules.contains(&owner.chu)
            && conn.query_row(&sql, [doc.to_bytes(), context.to_bytes()], |row| {
                row.get::<_, bool>(0)
            })?
        {
            modules.insert(owner.chu.clone());
        }
    }
    Ok(modules)
}

/// Phần `part` còn dòng nào gắn theo chính Chương này không, kể cả khi mô-đun đang tắt. Đọc khai báo khóa
/// ngoại như [`has_module_reference`], nên bảng thêm sau này cũng được tính.
pub(crate) fn holds_chapter(
    conn: &Connection,
    part: &str,
    chapter: ChapterId,
) -> Result<bool, AppError> {
    let ownership = read_ownership()?;
    let mut keys = conn.prepare(
        "SELECT DISTINCT s.name,
                printf('SELECT EXISTS (SELECT 1 FROM \"%w\" WHERE \"%w\" = ?1)', s.name, f.\"from\")
         FROM sqlite_schema s JOIN pragma_foreign_key_list(s.name) f
         WHERE s.type = 'table'
           AND (f.\"table\", f.\"to\") IN (VALUES ('chapters', 'chapter_id'),
                ('chapter_placements', 'chapter_id'), ('objects', 'object_id'))",
    )?;
    let rows = keys.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (table, sql) = row?;
        if ownership
            .workspace
            .get(&table)
            .is_some_and(|owner| owner.chu == part)
            && conn.query_row(&sql, [chapter.to_bytes()], |row| row.get::<_, bool>(0))?
        {
            return Ok(true);
        }
    }
    Ok(false)
}
