//! Ghi lần đăng của nhiều Chương trong một lượt: cả lượt hoặc không gì.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params};
use uuid::Uuid;

use super::{
    NewPublication, PublicationScope, PublishedRevision, invalid,
    language::recorded_in_sql,
    records::{insert_publication, matches_recorded},
    replayed,
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId, OpId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Lần đăng của một Chương trong lượt. Bên gọi tính ngày theo nhịp đăng, để ngày và bản tác giả
/// xem trước đúng là ngày và bản được ghi.
#[derive(Clone, Copy)]
pub struct BatchPublication<'a> {
    pub chapter_id: ChapterId,
    pub revisions: &'a [PublishedRevision],
    pub published_utc_ms: UtcMs,
    pub tz_offset_min: i32,
}

/// Lượt ghi vào một đích mặc định, một ngôn ngữ.
#[derive(Clone, Copy)]
pub struct PublicationBatch<'a> {
    pub context_id: ContextId,
    pub language_tag: &'a str,
    pub target_id: Uuid,
    pub items: &'a [BatchPublication<'a>],
}

/// Chương đã có lần đăng ở đích, kèm tên.
#[derive(Debug, PartialEq, Eq)]
pub struct PublishedChapter {
    pub chapter_id: ChapterId,
    pub title: String,
}

/// Kết quả lượt ghi: mã lượt, hoặc các Chương vướng theo thứ tự gửi khi không ghi gì.
#[derive(Debug, PartialEq, Eq)]
pub enum BatchOutcome {
    Recorded(Uuid),
    Blocked(Vec<PublishedChapter>),
}

/// Ghi cả lượt trong một giao dịch; mã lượt là `op_id`. Gửi lại cùng nội dung trả mã cũ, khác nội dung
/// trả `conflict.state` (MHT-06). Có Chương đã có lần đăng còn hiệu lực ở đích thì trả danh sách và
/// không ghi gì. Danh sách rỗng hoặc trùng Chương trả `input.invalid`; lỗi khác như `record_publication`.
pub fn record_publications(
    vault: &Vault,
    op_id: OpId,
    batch: &PublicationBatch<'_>,
    now: UtcMs,
) -> Result<BatchOutcome, AppError> {
    let batch_id = op_id.0;
    let mut chapters = HashSet::new();
    if batch.items.is_empty()
        || !batch
            .items
            .iter()
            .all(|item| chapters.insert(item.chapter_id))
    {
        return Err(invalid(
            "items",
            "invalid",
            "Expected at least one item and one item per chapter",
        ));
    }
    vault.write(DbFile::Workspace, |tx| {
        let recorded = recorded_items(tx, batch.context_id, batch_id)?;
        if !recorded.is_empty() {
            let mut same = recorded.len() == batch.items.len();
            for item in batch.items {
                same = same
                    && match recorded.get(&item.chapter_id) {
                        Some(id) => matches_recorded(tx, *id, &batch.publication(item))?,
                        None => None,
                    } == Some(true);
            }
            return replayed(batch_id, same).map(BatchOutcome::Recorded);
        }
        let blocked = published_chapters(tx, batch)?;
        if !blocked.is_empty() {
            return Ok(BatchOutcome::Blocked(blocked));
        }
        for item in batch.items {
            insert_publication(
                tx,
                Uuid::new_v4(),
                Some(batch_id),
                &batch.publication(item),
                now,
            )?;
        }
        Ok(BatchOutcome::Recorded(batch_id))
    })
}

impl PublicationBatch<'_> {
    fn publication<'b>(&'b self, item: &'b BatchPublication<'b>) -> NewPublication<'b> {
        NewPublication {
            scope: PublicationScope {
                context_id: self.context_id,
                chapter_id: item.chapter_id,
                language_tag: self.language_tag,
                target_id: self.target_id,
            },
            revisions: item.revisions,
            published_utc_ms: item.published_utc_ms,
            tz_offset_min: item.tz_offset_min,
            published_link: None,
        }
    }
}

fn recorded_items(
    conn: &Connection,
    context_id: ContextId,
    batch_id: Uuid,
) -> Result<HashMap<ChapterId, Uuid>, AppError> {
    Ok(conn
        .prepare(
            "SELECT chapter_id, publication_id FROM pub_records
             WHERE context_id = ?1 AND batch_id = ?2",
        )?
        .query_map(params![context_id.to_bytes(), batch_id.as_bytes()], |row| {
            Ok((
                ChapterId::from_bytes(row.get(0)?),
                Uuid::from_bytes(row.get(1)?),
            ))
        })?
        .collect::<Result<_, _>>()?)
}

fn published_chapters(
    conn: &Connection,
    batch: &PublicationBatch<'_>,
) -> Result<Vec<PublishedChapter>, AppError> {
    let mut titles = conn
        .prepare(
            &format!(
                "SELECT DISTINCT p.chapter_id, c.title FROM pub_records p JOIN chapters c USING (chapter_id)
                 WHERE p.context_id = ?1 AND {} AND p.target_id = ?3
                   AND p.edition_id IS NULL AND p.voided_utc_ms IS NULL",
                recorded_in_sql("p")
            ),
        )?
        .query_map(
            params![
                batch.context_id.to_bytes(),
                batch.language_tag,
                batch.target_id.as_bytes()
            ],
            |row| Ok((ChapterId::from_bytes(row.get(0)?), row.get(1)?)),
        )?
        .collect::<Result<HashMap<ChapterId, String>, _>>()?;
    Ok(batch
        .items
        .iter()
        .filter_map(|item| {
            titles
                .remove(&item.chapter_id)
                .map(|title| PublishedChapter {
                    chapter_id: item.chapter_id,
                    title,
                })
        })
        .collect())
}
