//! Bên nhận sự kiện search và các giao dịch dựng chỉ mục N5.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, Weak};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError, id::ContextId};
use crate::foundation::n1_vault::{
    core_events::{advance_event_consumer, complete_event_consumer_rebuild},
    storage::{DbFile, Vault},
};

use super::{
    analyzer::{ANALYZER_VERSION, fold_accents, keep_accents},
    doc::DocProjector,
    projectors::{SearchProjector, SearchProjectors, SearchTarget, insert_projection},
};

const CONSUMER: &str = "search";
pub(super) const DOC_PART: &str = "n3";

type UpdateLock = Mutex<()>;
static UPDATE_LOCKS: Mutex<BTreeMap<[u8; 16], Weak<UpdateLock>>> = Mutex::new(BTreeMap::new());

#[derive(PartialEq, Eq)]
pub(super) struct IndexMeta {
    vault_id: [u8; 16],
    pub(super) generation: i64,
    pub(super) analyzer_version: i64,
}

impl IndexMeta {
    pub(super) fn matches(&self, vault_id: [u8; 16]) -> bool {
        self.vault_id == vault_id && self.analyzer_version == ANALYZER_VERSION
    }
}

pub(super) fn read_index_meta(conn: &Connection) -> Result<Option<IndexMeta>, AppError> {
    Ok(conn
        .query_row(
            "SELECT vault_id, generation, analyzer_version FROM search_meta WHERE singleton = 1",
            [],
            |row| {
                Ok(IndexMeta {
                    vault_id: row.get(0)?,
                    generation: row.get(1)?,
                    analyzer_version: row.get(2)?,
                })
            },
        )
        .optional()?)
}

pub(super) fn vault_id(conn: &Connection) -> Result<Option<[u8; 16]>, AppError> {
    Ok(conn
        .query_row(
            "SELECT vault_id FROM vault_info WHERE singleton = 1",
            [],
            |row| row.get(0),
        )
        .optional()?)
}

pub(super) fn consumer_state(conn: &Connection) -> Result<Option<(String, i64)>, AppError> {
    Ok(conn
        .query_row(
            "SELECT state, last_seq FROM event_consumers WHERE consumer_key = ?1",
            [CONSUMER],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

pub(super) fn event_head(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT coalesce((SELECT seq FROM sqlite_sequence WHERE name = 'core_events'), 0)",
        [],
        |row| row.get(0),
    )?)
}

fn update_lock(id: [u8; 16]) -> Result<Arc<UpdateLock>, AppError> {
    let mut locks = UPDATE_LOCKS.lock().map_err(|_| {
        AppError::new("internal.bug").with_detail("Search update registry lock failed")
    })?;
    if let Some(lock) = locks.get(&id).and_then(Weak::upgrade) {
        return Ok(lock);
    }
    locks.retain(|_, lock| lock.strong_count() != 0);
    let lock = Arc::new(Mutex::new(()));
    locks.insert(id, Arc::downgrade(&lock));
    Ok(lock)
}

/// Xử lý tối đa một lô sự kiện, hoặc dựng từ snapshot khi chỉ mục cần đối chiếu.
/// Chờ lượt N5 cùng kho, rồi đọc Workspace và ghi Index ngoài hàng ghi Workspace.
/// Trả `conflict.state` nếu mốc đã đổi. Chỉ tiến con trỏ sau khi Index commit.
pub fn update_search_index(vault: &Vault, limit: NonZeroU32, now: UtcMs) -> Result<(), AppError> {
    update_batch(vault, &SearchProjectors::default(), limit, now)
}

pub(super) fn update_batch(
    vault: &Vault,
    projectors: &SearchProjectors,
    limit: NonZeroU32,
    now: UtcMs,
) -> Result<(), AppError> {
    let Some(id) = vault.read(DbFile::Workspace, vault_id)? else {
        return Ok(());
    };
    let lock = update_lock(id)?;
    // Khóa chỉ điều phối N5. Workspace vẫn có thể commit dù Index đang chờ.
    let _update = lock
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);

    let consumer = vault.read(DbFile::Workspace, consumer_state)?;
    let state = consumer.as_ref().map(|(state, _)| state.as_str());
    if state == Some("paused") {
        return Ok(());
    }
    let meta = vault.read(DbFile::Index, read_index_meta)?;
    let incremental = if let Some(meta) = meta
        .as_ref()
        .filter(|meta| meta.matches(id) && state == Some("running"))
    {
        // Lấy lô trước snapshot đọc Doc để không xác nhận sự kiện mới hơn dữ liệu đã đọc.
        let batch = vault.read_core_events(CONSUMER, limit)?;
        if consumer.as_ref() != Some(&(batch.state, batch.last_seq)) {
            return Err(AppError::new("conflict.state").with_detail("Search cursor changed"));
        }
        let Some(seq) = batch.events.last().map(|event| event.seq) else {
            return Ok(());
        };
        Some((batch.events, seq, meta))
    } else {
        None
    };

    let confirm_workspace = |workspace: &Connection| {
        if vault_id(workspace)? != Some(id) || consumer_state(workspace)? != consumer {
            return Err(AppError::new("conflict.state").with_detail("Search snapshot changed"));
        }
        Ok(())
    };
    let ((seq, generation), snapshot) = vault.read_event_snapshot(|source| {
        confirm_workspace(source)?;
        if let Some((events, seq, meta)) = &incremental {
            projectors.apply_events(vault, source, events, meta)?;
            Ok((*seq, meta.generation))
        } else {
            let seq = event_head(source)?;
            let generation = rebuild(vault, source, id, meta.as_ref(), now)?;
            Ok((seq, generation))
        }
    })?;

    crate::common::breakpoint::breakpoint!("search.after_index_commit");
    vault.write(DbFile::Workspace, |workspace| {
        confirm_workspace(workspace)?;
        let current = vault.read(DbFile::Index, read_index_meta)?;
        if !current.is_some_and(|meta| meta.matches(id) && meta.generation == generation) {
            return Err(AppError::new("conflict.state").with_detail("Search generation changed"));
        }
        match &consumer {
            Some((state, last_seq)) if state == "running" => {
                advance_event_consumer(workspace, CONSUMER, *last_seq, seq, now)
            }
            _ => complete_event_consumer_rebuild(workspace, CONSUMER, snapshot, now),
        }
    })
}

fn rebuild(
    vault: &Vault,
    source: &Connection,
    id: [u8; 16],
    meta: Option<&IndexMeta>,
    now: UtcMs,
) -> Result<i64, AppError> {
    let generation = meta.map_or(1, |meta| meta.generation + 1);
    vault.write(DbFile::Index, |index| {
        if meta.is_some_and(|meta| meta.vault_id == id) {
            index.execute(
                "DELETE FROM search_postings WHERE rowid IN (
                   SELECT fts_rowid FROM search_sources WHERE source_part = ?1
                 )",
                [DOC_PART],
            )?;
            index.execute("DELETE FROM search_sources WHERE source_part = ?1", [DOC_PART])?;
            if meta.is_some_and(|meta| meta.analyzer_version != ANALYZER_VERSION) {
                refold_other_sources(index)?;
            }
            index.execute("UPDATE search_sources SET generation = ?1", [generation])?;
        } else {
            index.execute("DELETE FROM search_postings", [])?;
            index.execute("DELETE FROM search_sources", [])?;
        }
        let mut heads = source.prepare("SELECT context_id, doc_id FROM doc_heads")?;
        let mut rows = heads.query([])?;
        while let Some(row) = rows.next()? {
            let target = SearchTarget {
                context_id: ContextId::from_bytes(row.get(0)?),
                source_id: Uuid::from_bytes(row.get(1)?),
            };
            if let Some(result) = DocProjector.project(source, target)? {
                insert_projection(index, &DocProjector, target, generation, result)?;
            }
        }
        index.execute(
            "INSERT INTO search_meta (singleton, vault_id, generation, analyzer_version, built_utc_ms)
             VALUES (1, ?1, ?2, ?3, ?4)
             ON CONFLICT (singleton) DO UPDATE SET vault_id = excluded.vault_id,
               generation = excluded.generation, analyzer_version = excluded.analyzer_version,
               built_utc_ms = excluded.built_utc_ms",
            params![id, generation, ANALYZER_VERSION, now],
        )?;
        Ok(generation)
    })
}

fn refold_other_sources(index: &Transaction<'_>) -> Result<(), AppError> {
    // Các nguồn mô-đun giữ phần văn bản đã lập chỉ mục khi N5 dựng lại nguồn Doc.
    let mut query = index.prepare("SELECT rowid, body FROM search_postings")?;
    let postings = query
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (rowid, body) in postings {
        index.execute(
            "UPDATE search_postings SET body = ?1, body_folded = ?2 WHERE rowid = ?3",
            params![keep_accents(&body), fold_accents(&body), rowid],
        )?;
    }
    Ok(())
}
