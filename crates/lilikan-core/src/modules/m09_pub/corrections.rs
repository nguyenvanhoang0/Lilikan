//! Sửa, bỏ và trả lại lần đăng ghi nhầm. Khác với gỡ bài: không sinh sự kiện đăng nào.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use super::{
    PublicationScope, PublishedRevision, check_date,
    language::editable_language_sql,
    marks::{owned_mark, refresh_mark, unstack_marks},
    records::{require_writable, scope_fields, write_revisions},
};
use crate::{
    common::{
        UtcMs,
        error::{AppError, FieldError},
        id::{ChapterId, ContextId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Giá trị mới của một lần đăng. Trường trống giữ nguyên, trừ liên kết: trống là không có liên kết.
#[derive(Clone, Copy)]
pub struct PublicationEdit<'a> {
    /// Giờ UTC và số phút cộng vào UTC của ngày đăng mới.
    pub published: Option<(UtcMs, i32)>,
    pub published_link: Option<&'a str>,
    /// Danh sách rỗng là chưa rõ bản, như khi ghi.
    pub revisions: Option<&'a [PublishedRevision]>,
}

/// Một lần đăng, hoặc mọi lần đăng của một lượt ghi nhiều Chương.
#[derive(Clone, Copy, Debug)]
pub enum PublicationPick {
    Publication(Uuid),
    Batch(Uuid),
}

/// Sửa ngày, liên kết, bản của một lần đăng, giữ ID và thứ tự ghi (P-M80), rồi tính lại mốc Đã đăng.
/// Gửi lại cùng giá trị không đổi gì. ID thiếu hoặc lần gỡ trả `notfound.object`, lần đã bỏ trả
/// `conflict.state`, ngày hay bản sai trả `input.invalid`, tính năng tắt trả `module.off`.
pub fn update_publication(
    vault: &Vault,
    publication_id: Uuid,
    edit: &PublicationEdit<'_>,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let ((context_id, chapter_id, language_tag, target_id), voided) = tx
            .query_row(
                &format!(
                    "SELECT context_id, chapter_id, {}, target_id, voided_utc_ms IS NOT NULL
                     FROM pub_records record
                     WHERE publication_id = ?1 AND record_kind IN ('publish', 'republish') AND edition_id IS NULL",
                    editable_language_sql("record")
                ),
                [publication_id.as_bytes()],
                |row| Ok((scope_fields(row)?, row.get::<_, bool>(4)?)),
            )
            .optional()?
            .ok_or_else(|| AppError::new("notfound.object"))?;
        let scope = PublicationScope {
            context_id,
            chapter_id,
            language_tag: &language_tag,
            target_id,
        };
        require_writable(tx, scope, false)?;
        if voided {
            return Err(AppError::new("conflict.state").with_detail("Publication was voided"));
        }
        let mut owned = owned_mark(tx, scope)?;
        if edit.revisions.is_some() {
            owned = unstack_marks(tx, scope, owned, now)?;
        }
        if let Some((published_utc_ms, tz_offset_min)) = edit.published {
            check_date(published_utc_ms, tz_offset_min, now)?;
            tx.execute(
                "UPDATE pub_records SET published_utc_ms = ?2, tz_offset_min = ?3
                 WHERE publication_id = ?1",
                params![publication_id.as_bytes(), published_utc_ms, tz_offset_min],
            )?;
        }
        tx.execute(
            "UPDATE pub_records SET published_link = ?2 WHERE publication_id = ?1",
            params![publication_id.as_bytes(), edit.published_link],
        )?;
        if let Some(revisions) = edit.revisions {
            tx.execute(
                "DELETE FROM pub_record_revisions WHERE publication_id = ?1",
                [publication_id.as_bytes()],
            )?;
            tx.execute(
                "UPDATE pub_records SET unbound = ?2 WHERE publication_id = ?1",
                params![publication_id.as_bytes(), revisions.is_empty()],
            )?;
            write_revisions(tx, scope, publication_id, revisions)?;
        }
        refresh_mark(tx, scope, owned, now)
    })
}

struct PickedRecord {
    publication_id: Uuid,
    chapter_id: ChapterId,
    language_tag: String,
    target_id: Uuid,
    voided_utc_ms: Option<UtcMs>,
}

impl PublicationPick {
    // Chỉ dùng tên cột cố định.
    fn column(self) -> &'static str {
        match self {
            Self::Publication(_) => "publication_id",
            Self::Batch(_) => "batch_id",
        }
    }

    fn id(self) -> Uuid {
        match self {
            Self::Publication(id) | Self::Batch(id) => id,
        }
    }

    // Lượt lọc theo ngữ cảnh: Sao chép Truyện giữ mã lượt nên hai Truyện có thể chung mã.
    fn read(self, conn: &Connection, context_id: ContextId) -> Result<Vec<PickedRecord>, AppError> {
        let records = conn
            .prepare(&format!(
                "SELECT publication_id, chapter_id, {}, target_id, voided_utc_ms
                 FROM pub_records record WHERE context_id = ?1 AND {} = ?2 ORDER BY publication_id",
                editable_language_sql("record"),
                self.column()
            ))?
            .query_map(
                params![context_id.to_bytes(), self.id().as_bytes()],
                |row| {
                    Ok(PickedRecord {
                        publication_id: Uuid::from_bytes(row.get(0)?),
                        chapter_id: ChapterId::from_bytes(row.get(1)?),
                        language_tag: row.get(2)?,
                        target_id: Uuid::from_bytes(row.get(3)?),
                        voided_utc_ms: row.get(4)?,
                    })
                },
            )?
            .collect::<Result<Vec<_>, _>>()?;
        if records.is_empty() {
            return Err(AppError::new("notfound.object"));
        }
        Ok(records)
    }
}

/// Bỏ lần ghi nhầm: ghi giờ bỏ, giữ hàng và khóa ngoại tới bản. Lần đã bỏ thì bỏ qua, nên gửi lại
/// không đổi gì. Lần đăng lại hay lần gỡ còn hiệu lực đang trỏ tới thì `conflict.state`, `fields` nêu
/// ID từng lần đó, không bỏ gì. ID lạ trả `notfound.object`, tính năng tắt trả `module.off`.
pub fn void_publications(
    vault: &Vault,
    context_id: ContextId,
    pick: PublicationPick,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let mut records = pick.read(tx, context_id)?;
        let last = records.iter().filter_map(|r| r.voided_utc_ms).max();
        records.retain(|record| record.voided_utc_ms.is_none());
        let chosen: HashSet<_> = records.iter().map(|r| r.publication_id).collect();
        let mut dependents = tx.prepare(
            "SELECT publication_id FROM pub_records
             WHERE replaces_publication_id = ?1 AND voided_utc_ms IS NULL ORDER BY publication_id",
        )?;
        let mut blocking = Vec::new();
        for record in &records {
            for id in dependents.query_map([record.publication_id.as_bytes()], |row| {
                row.get(0).map(Uuid::from_bytes)
            })? {
                let id = id?;
                if !chosen.contains(&id) {
                    blocking.push(id);
                }
            }
        }
        refuse(&blocking, "referenced")?;
        // Giờ bỏ tăng nghiêm ngặt trong lượt để `restore_publications` nhận ra đúng nhóm bỏ sau cùng.
        let voided = match last {
            Some(last) if last >= now => last
                .checked_add(1)
                .ok_or_else(|| AppError::new("conflict.state"))?,
            _ => now,
        };
        set_voided(tx, context_id, &records, Some(voided), now)
    })
}

/// Trả lại một lần đã bỏ, hoặc mọi lần được bỏ cùng lúc sau cùng của lượt, với giá trị và thứ tự cũ.
/// Lần ghi (hay lượt) đang còn hiệu lực thì không đổi gì, nên gửi lại an toàn. Lần đăng mà nó thay còn
/// đang bị bỏ thì `conflict.state`, `fields` nêu ID. ID lạ trả `notfound.object`, tính năng tắt trả
/// `module.off`.
pub fn restore_publications(
    vault: &Vault,
    context_id: ContextId,
    pick: PublicationPick,
    now: UtcMs,
) -> Result<(), AppError> {
    vault.write(DbFile::Workspace, |tx| {
        let mut records = pick.read(tx, context_id)?;
        if records.iter().any(|record| record.voided_utc_ms.is_none()) {
            return Ok(());
        }
        let last = records.iter().filter_map(|r| r.voided_utc_ms).max();
        records.retain(|record| record.voided_utc_ms == last);
        let chosen: HashSet<_> = records.iter().map(|r| r.publication_id).collect();
        let mut replaced = tx.prepare(
            "SELECT parent.publication_id FROM pub_records child
             JOIN pub_records parent ON parent.publication_id = child.replaces_publication_id
             WHERE child.publication_id = ?1 AND parent.voided_utc_ms IS NOT NULL",
        )?;
        let mut blocking = Vec::new();
        for record in &records {
            let parent = replaced
                .query_row([record.publication_id.as_bytes()], |row| {
                    row.get(0).map(Uuid::from_bytes)
                })
                .optional()?;
            blocking.extend(parent.filter(|id| !chosen.contains(id)));
        }
        refuse(&blocking, "voided")?;
        set_voided(tx, context_id, &records, None, now)
    })
}

fn refuse(blocking: &[Uuid], reason_key: &str) -> Result<(), AppError> {
    if blocking.is_empty() {
        return Ok(());
    }
    let mut error =
        AppError::new("conflict.state").with_detail("Another publication depends on this state");
    error.fields = Some(
        blocking
            .iter()
            .map(|id| FieldError {
                field: id.to_string(),
                reason_key: reason_key.to_owned(),
            })
            .collect(),
    );
    Err(error)
}

fn set_voided(
    tx: &Transaction<'_>,
    context_id: ContextId,
    records: &[PickedRecord],
    voided_utc_ms: Option<UtcMs>,
    now: UtcMs,
) -> Result<(), AppError> {
    for record in records {
        let scope = PublicationScope {
            context_id,
            chapter_id: record.chapter_id,
            language_tag: &record.language_tag,
            target_id: record.target_id,
        };
        require_writable(tx, scope, false)?;
        let owned = owned_mark(tx, scope)?;
        tx.execute(
            "UPDATE pub_records SET voided_utc_ms = ?2 WHERE publication_id = ?1",
            params![record.publication_id.as_bytes(), voided_utc_ms],
        )?;
        refresh_mark(tx, scope, owned, now)?;
    }
    Ok(())
}
