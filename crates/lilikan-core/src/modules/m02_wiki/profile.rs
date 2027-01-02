//! Ca dùng hồ sơ của M2. Sổ đối tượng, Lưu trữ và sự kiện do N1 ghi.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use uuid::Uuid;

use super::{
    PROFILE_KIND,
    candidates::sync_reviews,
    catalog::is_builtin_type,
    invalid,
    lifecycle::{displaced_bodies, resolve_profile_in},
    placement::{live_volume, place_created},
    require_wiki_enabled, scope_target,
    section::section_bodies,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, VolumeId},
    },
    foundation::{
        n1_vault::{
            archive::{self, ArchiveOperation},
            core_events::{NewCoreEvent, append_core_event},
            object_registry::create_object,
            storage::{DbFile, Vault},
        },
        n6_framework::configuration::{CfgScopeGetReq, cfg_scope_get},
    },
};

mod names;
pub(super) use names::{
    NameChange, add_alias_in, point_link, primary_name, rename_with_log, undo_rename,
};
pub use names::{ProfileAlias, add_alias, edit_alias, remove_alias, rename_profile};

pub(super) const PROFILE_CHANGED: &str = "wiki.profile_changed";

/// Dữ liệu tạo hồ sơ trong một phạm vi đã có.
pub struct NewProfile<'a> {
    /// ID lượt tạo, cũng là ID hồ sơ được cấp nếu tạo thành công.
    pub op_id: OpId,
    /// Phạm vi Truyện hoặc Thư viện.
    pub scope_id: Uuid,
    /// Tên chính giữ nguyên chữ của tác giả.
    pub title: &'a str,
    /// Nhãn có sẵn hoặc nhãn đã đăng ký tại phạm vi.
    pub type_codes: &'a [&'a str],
}

/// Hồ sơ cơ bản đọc theo ID, gồm cả hồ sơ trong Lưu trữ.
#[derive(Debug, PartialEq, Eq)]
pub struct Profile {
    /// ID đích sau khi đi theo chuyển hướng.
    pub id: Uuid,
    /// Phạm vi sở hữu hồ sơ.
    pub scope_id: Uuid,
    /// Tên chính hiện hành.
    pub title: String,
    /// Trạng thái Lưu trữ.
    pub archived: bool,
    /// Bí danh và ID để sửa hoặc gỡ.
    pub aliases: Vec<ProfileAlias>,
    /// Nhãn hiện có, theo thứ tự mã.
    pub type_codes: Vec<String>,
}

pub(super) struct ProfileHead {
    pub(super) id: Uuid,
    pub(super) scope: Uuid,
    pub(super) title: String,
    pub(super) archived: bool,
}

/// Tạo hồ sơ không có Doc thân. Gửi lại cùng lượt tạo trả cùng ID.
/// Nhãn lạ trả `input.invalid`, phạm vi thiếu trả `notfound.object`, tính năng tắt trả `module.off`.
pub fn create_profile(vault: &Vault, req: &NewProfile<'_>, now: UtcMs) -> Result<Uuid, AppError> {
    create_profile_in(vault, req, None, now)
}

/// Như [`create_profile`], xếp hồ sơ vào Quyển trong cùng giao dịch. Quyển không hợp lệ trả
/// `input.invalid` ở `volume_id`, Quyển tắt Wiki trả `module.off`, đều không tạo hồ sơ.
/// Gửi lại với Quyển khác chỗ hồ sơ đang ở trả `conflict.state`, không tự dời.
pub fn create_profile_in(
    vault: &Vault,
    req: &NewProfile<'_>,
    volume_id: Option<VolumeId>,
    now: UtcMs,
) -> Result<Uuid, AppError> {
    vault.write(DbFile::Workspace, |tx| {
        require_wiki_enabled(tx, req.scope_id)?;
        let id = req.op_id.0;
        if let Some(matches) = tx
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM wiki_profiles WHERE profile_id = ?1)
                    AND kind = ?2 AND owner_scope_id IS ?3
             FROM objects WHERE object_id = ?1",
                params![id.as_bytes(), PROFILE_KIND, req.scope_id.as_bytes()],
                |row| row.get::<_, bool>(0),
            )
            .optional()?
        {
            return if matches && live_volume(tx, id)? == volume_id {
                Ok(id)
            } else {
                Err(AppError::new("conflict.state")
                    .with_detail("Profile creation operation already used"))
            };
        }
        insert_profile(vault, tx, req, None, now)?;
        if let Some(volume) = volume_id {
            place_created(tx, req.scope_id, id, volume)?;
        }
        emit_profile_changed(tx, req.op_id, req.scope_id, id, now)?;
        Ok(id)
    })
}

/// Ghi hồ sơ mới trong giao dịch của bên gọi, sau khi bên gọi đã kiểm công tắc Wiki và lượt gửi lại.
/// Bên gọi phát sự kiện. Nhãn lạ trả `input.invalid`, phạm vi thiếu trả `notfound.object`.
pub(super) fn insert_profile(
    vault: &Vault,
    tx: &Transaction<'_>,
    req: &NewProfile<'_>,
    summary: Option<&str>,
    now: UtcMs,
) -> Result<(), AppError> {
    let id = req.op_id.0;
    let types = validated_types(tx, req.scope_id, req.type_codes)?;
    let language = scope_language(vault, tx, req.scope_id)?;
    create_object(tx, id, PROFILE_KIND, Some(req.scope_id), now)?;
    tx.execute(
        "INSERT INTO wiki_profiles (profile_id, title, summary, created_utc_ms, updated_utc_ms)
         VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id.as_bytes(), req.title, summary, now],
    )?;
    names::insert_name(tx, id, Uuid::new_v4(), req.title, &language, "primary")?;
    insert_types(tx, id, &types)
}

/// Đọc hồ sơ hiện hành, kể cả khi Wiki tắt hoặc hồ sơ đã Lưu trữ.
/// Hồ sơ thiếu hoặc đã xóa vĩnh viễn trả `notfound.object`.
pub fn get_profile(vault: &Vault, id: Uuid) -> Result<Profile, AppError> {
    vault.read(DbFile::Workspace, |conn| read_profile(conn, id))
}

/// Như `get_profile`, trên ảnh chụp do bên gọi giữ.
pub(super) fn read_profile(conn: &Connection, id: Uuid) -> Result<Profile, AppError> {
    let head = read_head(conn, id)?;
    Ok(Profile {
        id: head.id,
        scope_id: head.scope,
        title: head.title,
        archived: head.archived,
        aliases: names::read_aliases(conn, head.id)?,
        type_codes: read_types(conn, head.id)?,
    })
}

/// Đặt toàn bộ tập nhãn của hồ sơ đích. Áp lại cùng tập giữ nguyên dữ liệu và sự kiện.
/// Nhãn lạ trả `input.invalid`, tính năng tắt trả `module.off`.
pub fn set_profile_types(
    vault: &Vault,
    op_id: OpId,
    id: Uuid,
    type_codes: &[&str],
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let head = editable_head(tx, id)?;
        let types = validated_types(tx, head.scope, type_codes)?;
        if read_types(tx, head.id)?
            .iter()
            .map(String::as_str)
            .eq(types.iter().copied())
        {
            return Ok(());
        }
        tx.execute(
            "DELETE FROM wiki_profile_types WHERE profile_id = ?1",
            [head.id.as_bytes()],
        )?;
        insert_types(tx, head.id, &types)?;
        finish_edit(tx, op_id, &head, now)
    })
}

/// Lưu trữ hồ sơ đích và mọi bài của nó cùng lượt qua N1, giữ nội dung.
/// Tính năng tắt trả `module.off`.
pub fn archive_profile(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| archive_profile_in(tx, request))
}

/// Như [`archive_profile`], trong giao dịch của bên gọi.
pub(super) fn archive_profile_in(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
) -> Result<(), AppError> {
    change_lifecycle(tx, request, |tx, req| {
        archive::archive(tx, req, &body_ids(tx, req.root_object_id)?)
    })
}

/// Khôi phục lượt Lưu trữ của hồ sơ đích qua N1. Lượt phải gồm đúng hồ sơ và mọi bài của nó,
/// lệch thì trả `conflict.state`. Tính năng tắt trả `module.off`.
pub fn restore_profile(vault: &Vault, request: &ArchiveOperation<'_>) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        change_lifecycle(tx, request, |tx, req| {
            archive::restore(tx, req, |tx, items| {
                let mut expected = BTreeSet::from([req.root_object_id]);
                expected.extend(body_ids(tx, req.root_object_id)?);
                if items
                    .iter()
                    .map(|item| item.object_id)
                    .collect::<BTreeSet<_>>()
                    == expected
                {
                    Ok(())
                } else {
                    Err(AppError::new("conflict.state")
                        .with_detail("Archive operation contains other objects"))
                }
            })
        })
    })
}

/// Bài của mọi mục, kể cả bài rỗng đang nhường chỗ cho một lượt gộp.
fn body_ids(conn: &Connection, profile: Uuid) -> Result<Vec<Uuid>, AppError> {
    let mut bodies = displaced_bodies(conn, profile)?;
    bodies.extend(
        section_bodies(conn, profile)?
            .into_iter()
            .map(|(_, doc)| doc),
    );
    Ok(bodies)
}

fn change_lifecycle(
    tx: &Transaction<'_>,
    request: &ArchiveOperation<'_>,
    change: impl FnOnce(&Transaction<'_>, &ArchiveOperation<'_>) -> Result<(), AppError>,
) -> Result<(), AppError> {
    let head = read_head(tx, request.root_object_id)?;
    require_wiki_enabled(tx, head.scope)?;
    let recorded = tx
        .prepare("SELECT 1 FROM archive_ops WHERE op_id = ?1")?
        .exists([request.op_id.to_bytes()])?;
    let resolved = ArchiveOperation {
        root_object_id: head.id,
        ..*request
    };
    change(tx, &resolved)?;
    // N1 kiểm lượt ghi lại cùng đích. Wiki chỉ phát sự kiện khi N1 ghi lượt mới.
    if !recorded {
        emit_profile_changed(tx, request.op_id, head.scope, head.id, request.now)?;
        sync_reviews(tx, &BTreeSet::new(), request.now)?;
    }
    Ok(())
}

pub(super) fn read_head(conn: &Connection, id: Uuid) -> Result<ProfileHead, AppError> {
    let id = resolve_profile_in(conn, id)?;
    conn.query_row(
        "SELECT o.owner_scope_id, p.title, o.lifecycle = 'archived'
         FROM wiki_profiles p JOIN objects o ON o.object_id = p.profile_id
         WHERE p.profile_id = ?1 AND o.kind = ?2 AND o.presence = 'present'
           AND o.lifecycle <> 'purged_stub'",
        params![id.as_bytes(), PROFILE_KIND],
        |row| {
            Ok(ProfileHead {
                id,
                scope: Uuid::from_bytes(row.get(0)?),
                title: row.get(1)?,
                archived: row.get(2)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| AppError::new("notfound.object").with_detail("Wiki profile not found"))
}

pub(super) fn editable_head(tx: &Transaction<'_>, id: Uuid) -> Result<ProfileHead, AppError> {
    let head = read_head(tx, id)?;
    require_wiki_enabled(tx, head.scope)?;
    if head.archived {
        return Err(AppError::new("notfound.archived"));
    }
    Ok(head)
}

pub(super) fn scope_language(
    vault: &Vault,
    conn: &Connection,
    scope: Uuid,
) -> Result<String, AppError> {
    // Hàng ghi Workspace giữ cấu hình N6 đã commit ổn định trong lúc đọc.
    cfg_scope_get(
        vault,
        CfgScopeGetReq {
            target: scope_target(conn, scope)?,
        },
    )?
    .settings
    .get("lang.default")
    .and_then(|setting| setting.value.as_str())
    .map(str::to_owned)
    .ok_or_else(|| AppError::new("db.integrity").with_detail("Invalid lang.default"))
}

fn validated_types<'a>(
    conn: &Connection,
    scope: Uuid,
    codes: &[&'a str],
) -> Result<BTreeSet<&'a str>, AppError> {
    let codes: BTreeSet<_> = codes.iter().copied().collect();
    let mut catalog =
        conn.prepare("SELECT 1 FROM wiki_type_catalog WHERE scope_id = ?1 AND type_code = ?2")?;
    for &code in &codes {
        if !is_builtin_type(code)? && !catalog.exists(params![scope.as_bytes(), code])? {
            return Err(invalid("type_codes"));
        }
    }
    Ok(codes)
}

/// Đọc mã nhãn của hồ sơ theo thứ tự mã.
pub(super) fn read_types(conn: &Connection, id: Uuid) -> Result<Vec<String>, AppError> {
    let mut types = conn.prepare(
        "SELECT type_code FROM wiki_profile_types WHERE profile_id = ?1 ORDER BY type_code",
    )?;
    Ok(types
        .query_map([id.as_bytes()], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}

fn insert_types(tx: &Transaction<'_>, id: Uuid, codes: &BTreeSet<&str>) -> Result<(), AppError> {
    let mut insert =
        tx.prepare("INSERT INTO wiki_profile_types (profile_id, type_code) VALUES (?1, ?2)")?;
    for code in codes {
        insert.execute(params![id.as_bytes(), code])?;
    }
    Ok(())
}

pub(super) fn finish_edit(
    tx: &Transaction<'_>,
    op_id: OpId,
    head: &ProfileHead,
    now: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "UPDATE wiki_profiles SET updated_utc_ms = ?2 WHERE profile_id = ?1",
        params![head.id.as_bytes(), now],
    )?;
    emit_profile_changed(tx, op_id, head.scope, head.id, now)
}

pub(super) fn emit_profile_changed(
    tx: &Transaction<'_>,
    op_id: OpId,
    scope: Uuid,
    id: Uuid,
    now: UtcMs,
) -> Result<(), AppError> {
    append_core_event(
        tx,
        &NewCoreEvent {
            event_kind: PROFILE_CHANGED,
            scope_id: Some(scope),
            context_id: None,
            object_id: Some(id),
            object_kind: Some(PROFILE_KIND),
            payload: Some(&json!({"op_id": op_id})),
        },
        now,
    )?;
    Ok(())
}
