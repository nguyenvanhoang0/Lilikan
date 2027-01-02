//! Bản riêng nhận chỗ nối của Truyện thay hồ sơ Dùng chung, và Hoàn tác lượt đó (phiếu P-G82).
use super::super::{
    PROFILE_KIND,
    candidates::{move_marks, sync_reviews},
    invalid,
    lifecycle::active_scope,
    profile::{ProfileHead, archive_profile_in, read_head},
    scope::{TARGETS, ensure_reference, require_story, stored_references},
    scope_target,
};
use super::Copy;
use crate::{
    common::{
        UtcMs,
        breakpoint::breakpoint,
        error::{AppError, FieldError},
        id::OpId,
    },
    contracts::profile_merge::{ProfileMergeHook, ProfileTakeOverHook, TakeOverCounts},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            core_events::{NewCoreEvent, append_core_event},
            provenance::list_provenance,
            storage::{DbFile, Vault},
        },
        n2_library::shared_refs::remove_shared_ref,
        n6_framework::configuration::ScopeTarget,
    },
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

const PROFILE_TAKEN_OVER: &str = "wiki.profile_taken_over";

#[cfg(test)]
pub(in crate::modules::m02_wiki) const AFTER_COPY: &str = "m02_wiki.after_copy";

/// Số hàng đổi đích khi một hồ sơ nhận chỗ nối của hồ sơ khác trong một Truyện.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MovedUses {
    /// Chỗ nối trong bài, gồm cả chỗ cần gắn lại và lần gắn cũ.
    pub text_links: u32,
    /// Chỗ trong trường của các hồ sơ thuộc Truyện.
    pub attribute_refs: u32,
    /// Kỹ năng gắn hồ sơ ở các cây của Truyện, gồm cả cây ở Lưu trữ.
    pub skill_nodes: u32,
}

// Chỗ nối đếm ở mọi nhánh và mọi lần gắn, khác `USAGE` chỉ đếm chỗ đang dùng.
// ?1 là Truyện, ?2 là hồ sơ đang giữ chỗ.
const LINKS: &str = "profile_id IN targets
     AND context_id IN (SELECT context_id FROM contexts WHERE scope_id = ?1)";
// Trường của chính hồ sơ đang giữ chỗ ở lại với nó, để Hoàn tác không đưa bản riêng trỏ ra ngoài.
const REFS: &str = "target_kind = 'wiki_profile' AND target_id IN targets AND attribute_id IN (
     SELECT a.attribute_id FROM wiki_attributes a JOIN objects o ON o.object_id = a.profile_id
     WHERE o.owner_scope_id = ?1 AND o.lifecycle <> 'purged_stub' AND a.profile_id <> ?2)";

/// Đọc trước số chỗ mà lượt sao chép kèm nhận chỗ nối sẽ đổi, không ghi gì. Số lúc bấm có thể khác.
/// Hồ sơ không thuộc Thư viện trả `input.invalid`, ở Lưu trữ trả `conflict.state`, Wiki tắt ở Truyện
/// trả `module.off`.
pub fn preview_take_over(
    vault: &Vault,
    source: Uuid,
    story: Uuid,
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<MovedUses, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        require_story(conn, story)?;
        let head = read_head(conn, source)?;
        require_shared(conn, head.scope)?;
        if head.archived {
            return Err(conflict("Wiki profile is archived"));
        }
        count(conn, story, head.id, hooks)
    })
}

/// Đưa mọi chỗ của Truyện đang trỏ bản riêng về bản Dùng chung, rồi cất bản riêng. `copy` là lượt sao
/// chép. Gửi lại cùng `op_id` không ghi gì.
///
/// Trả `conflict.state`, không ghi, khi: lượt đó không nhận chỗ nối hay đã quá hạn nhớ; bản Dùng chung
/// ở Lưu trữ hoặc đã mất; bản riêng ở Lưu trữ, đã vào một lượt gộp, hoặc đang giữ hàng của mô-đun khác
/// (`holders` và `hooks` nêu từng loại ở `fields`); trước lượt đó Truyện chưa dùng bản chung mà nay đã
/// có chỗ trỏ bản riêng.
pub fn undo_take_over(
    vault: &Vault,
    op_id: OpId,
    copy: OpId,
    now: UtcMs,
    holders: &[&dyn ProfileMergeHook],
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let own = copy.0;
        // Lượt cất của bản riêng cũng là dấu của lượt này, nên kiểm trước mọi điều kiện đã đổi vì nó.
        if let Some(same) = tx
            .query_row(
                "SELECT op_kind = 'archive' AND root_object_id IS ?2 FROM archive_ops WHERE op_id = ?1",
                params![op_id.to_bytes(), own.as_bytes()],
                |row| row.get::<_, bool>(0),
            )
            .optional()?
        {
            return if same {
                Ok(())
            } else {
                Err(conflict("Undo operation already used"))
            };
        }
        let (story, was_used) = recorded(tx, own)?
            .ok_or_else(|| conflict("Copy did not take over any place, or is too old"))?;
        require_story(tx, story)?;
        active_scope(tx, own)?;
        if tx
            .prepare("SELECT 1 FROM wiki_redirects WHERE ?1 IN (from_profile_id, to_profile_id)")?
            .exists([own.as_bytes()])?
        {
            return Err(conflict("Wiki copy took part in a merge"));
        }
        let shared = shared_origin(tx, copy)?;
        refuse_holdings(tx, own, holders, hooks)?;
        if was_used {
            move_uses(tx, story, own, shared.id, hooks, |tx, name| {
                same_name(tx, name, shared.id)
            })?;
            ensure_reference(tx, story, shared.id, now)?;
        } else if count(tx, story, own, hooks)? != MovedUses::default() {
            return Err(conflict("Story did not use the shared profile before"));
        }
        archive_profile_in(
            tx,
            &ArchiveOperation {
                op_id,
                root_object_id: own,
                reason: None,
                now,
            },
        )
    })
}

impl Copy<'_> {
    /// Chạy sau khi bản riêng đã chép đủ, trong cùng giao dịch. `names` ghép tên nguồn với tên vừa chép.
    pub(super) fn take_over(
        &self,
        op_id: OpId,
        names: &BTreeMap<Uuid, Uuid>,
        hooks: &[&dyn ProfileTakeOverHook],
    ) -> Result<MovedUses, AppError> {
        breakpoint!(AFTER_COPY);
        let (story, source, own) = (self.story, self.source, self.id);
        let moved = move_uses(self.tx, story, source, own, hooks, |tx, name| {
            // Tên của hồ sơ từng gộp vào bản chung không nằm trong cặp nào.
            match names.get(&name) {
                Some(new) => Ok(Some(*new)),
                None => same_name(tx, name, own),
            }
        })?;
        let references = stored_references(self.tx, self.story, self.source)?;
        for original in &references {
            remove_shared_ref(self.tx, self.story, *original)?;
        }
        sync_reviews(self.tx, &BTreeSet::new(), self.now)?;
        // Dấu nguồn không nói lượt này có nhận chỗ nối hay Truyện từng dùng bản chung.
        let was_used = !references.is_empty() || moved != MovedUses::default();
        append_core_event(
            self.tx,
            &NewCoreEvent {
                event_kind: PROFILE_TAKEN_OVER,
                scope_id: Some(self.story),
                context_id: None,
                object_id: Some(self.id),
                object_kind: Some(PROFILE_KIND),
                payload: Some(
                    &json!({"op_id": op_id, "items": [self.source], "was_used": was_used}),
                ),
            },
            self.now,
        )?;
        Ok(moved)
    }
}

/// Chỉ hồ sơ của Thư viện mới nhường chỗ nối được.
pub(super) fn require_shared(conn: &Connection, scope: Uuid) -> Result<(), AppError> {
    match scope_target(conn, scope)? {
        ScopeTarget::Library(_) => Ok(()),
        _ => Err(invalid("profile_id")),
    }
}

/// Truyện của lượt nhận chỗ nối đã ghi cho bản riêng, và trước đó Truyện có dùng bản chung không.
pub(super) fn recorded(conn: &Connection, own: Uuid) -> Result<Option<(Uuid, bool)>, AppError> {
    Ok(conn
        .query_row(
            "SELECT scope_id, json_extract(payload, '$.was_used') FROM core_events
             WHERE event_kind = ?1 AND object_id = ?2 ORDER BY seq DESC LIMIT 1",
            params![PROFILE_TAKEN_OVER, own.as_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?)),
        )
        .optional()?)
}

/// Bản Dùng chung mà bản riêng được chép từ đó, theo các lượt gộp sau này.
fn shared_origin(tx: &Transaction<'_>, copy: OpId) -> Result<ProfileHead, AppError> {
    let gone = || conflict("Shared Wiki profile is unavailable");
    let source = list_provenance(tx, copy.0)?
        .into_iter()
        .find(|entry| entry.operation_kind == "copy" && entry.operation_id == Some(copy))
        .and_then(|entry| entry.source_object_id)
        .ok_or_else(gone)?;
    let head = match read_head(tx, source) {
        Err(error) if error.code == "notfound.object" => return Err(gone()),
        other => other?,
    };
    let in_library = matches!(scope_target(tx, head.scope)?, ScopeTarget::Library(_));
    if head.archived || !in_library {
        return Err(gone());
    }
    Ok(head)
}

/// M2 không đọc bảng của mô-đun khác, nên hỏi từng chủ bản riêng đang giữ gì.
fn refuse_holdings(
    tx: &Transaction<'_>,
    own: Uuid,
    holders: &[&dyn ProfileMergeHook],
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<(), AppError> {
    let mut held = Vec::new();
    for holder in holders {
        held.extend(holder.holdings(tx, own)?);
    }
    for hook in hooks {
        held.extend(hook.holdings(tx, own)?);
    }
    if held.is_empty() {
        return Ok(());
    }
    let mut error = conflict(&held.join(", "));
    error.fields = Some(
        held.into_iter()
            .map(|kind| FieldError {
                field: kind.into(),
                reason_key: "in_use".into(),
            })
            .collect(),
    );
    Err(error)
}

/// Hồ sơ và mọi ID đã gộp vào nó, vì mô-đun khác không đọc sổ chuyển hướng của M2.
fn all_targets(conn: &Connection, profile: Uuid) -> Result<Vec<Uuid>, AppError> {
    Ok(conn
        .prepare(&format!("{TARGETS} SELECT id FROM targets"))?
        .query_map(params![None::<i64>, profile.as_bytes()], |row| {
            row.get(0).map(Uuid::from_bytes)
        })?
        .collect::<rusqlite::Result<_>>()?)
}

fn count(
    conn: &Connection,
    story: Uuid,
    from: Uuid,
    hooks: &[&dyn ProfileTakeOverHook],
) -> Result<MovedUses, AppError> {
    let (targets, mut counts) = (all_targets(conn, from)?, TakeOverCounts::default());
    for hook in hooks {
        hook.count(conn, story, &targets, &mut counts)?;
    }
    Ok(conn.query_row(
        &format!(
            "{TARGETS} SELECT (SELECT count(*) FROM wiki_text_links WHERE {LINKS}),
                              (SELECT count(*) FROM wiki_attribute_refs WHERE {REFS})"
        ),
        params![story.as_bytes(), from.as_bytes()],
        |row| {
            Ok(MovedUses {
                text_links: row.get(0)?,
                attribute_refs: row.get(1)?,
                skill_nodes: counts.skill_nodes,
            })
        },
    )?)
}

/// Đổi đích tại chỗ, không tạo lần gắn mới, nên chỗ đã xác nhận hay cần gắn lại giữ nguyên trạng thái.
/// Chỗ đã từ chối không gắn hồ sơ nào nên không bị chạm.
fn move_uses<'a>(
    tx: &Transaction<'a>,
    story: Uuid,
    from: Uuid,
    to: Uuid,
    hooks: &[&dyn ProfileTakeOverHook],
    name_at: impl Fn(&Transaction<'a>, Uuid) -> Result<Option<Uuid>, AppError>,
) -> Result<MovedUses, AppError> {
    let mut moved = MovedUses::default();
    let names = tx
        .prepare(&format!(
            "{TARGETS} SELECT DISTINCT name_id FROM wiki_text_links WHERE {LINKS}"
        ))?
        .query_map(params![story.as_bytes(), from.as_bytes()], |row| {
            Ok(row.get::<_, Option<[u8; 16]>>(0)?.map(Uuid::from_bytes))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut relink = tx.prepare(&format!(
        "{TARGETS} UPDATE wiki_text_links SET profile_id = ?3, name_id = ?4
         WHERE {LINKS} AND name_id IS ?5"
    ))?;
    for name in names {
        let new = match name {
            Some(name) => name_at(tx, name)?,
            None => None,
        };
        moved.text_links += relink.execute(params![
            story.as_bytes(),
            from.as_bytes(),
            to.as_bytes(),
            new.as_ref().map(Uuid::as_bytes),
            name.as_ref().map(Uuid::as_bytes),
        ])? as u32;
    }
    moved.attribute_refs = tx.execute(
        &format!("{TARGETS} UPDATE wiki_attribute_refs SET target_id = ?3 WHERE {REFS}"),
        params![story.as_bytes(), from.as_bytes(), to.as_bytes()],
    )? as u32;
    move_marks(tx, story, from, to)?;
    let (targets, mut counts) = (all_targets(tx, from)?, TakeOverCounts::default());
    for hook in hooks {
        hook.move_uses(tx, story, &targets, to, &mut counts)?;
    }
    moved.skill_nodes = counts.skill_nodes;
    Ok(moved)
}

/// Tên của `profile` cùng chữ và cùng ngôn ngữ với `name`, ưu tiên tên chính.
fn same_name(conn: &Connection, name: Uuid, profile: Uuid) -> Result<Option<Uuid>, AppError> {
    Ok(conn
        .query_row(
            "SELECT n.name_id FROM wiki_names n JOIN wiki_names old ON old.name_id = ?1
             WHERE n.profile_id = ?2 AND n.name_text = old.name_text
               AND n.language_tag = old.language_tag
             ORDER BY n.name_role <> 'primary', n.name_id LIMIT 1",
            params![name.as_bytes(), profile.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
        .optional()?)
}

fn conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
