//! Bên nhận sự kiện search và các giao dịch dựng chỉ mục N5.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::sync::{Arc, Mutex, Weak};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError};
use crate::foundation::{
    n1_vault::{
        core_events::{CoreEvent, advance_event_consumer, complete_event_consumer_rebuild},
        storage::{DbFile, Vault},
    },
    n4_versions::read_content,
};

use super::analyzer::{ANALYZER_VERSION, fold_accents, keep_accents};

const CONSUMER: &str = "search";
pub(super) const DOC_PART: &str = "n3";

type UpdateLock = Mutex<()>;
static UPDATE_LOCKS: Mutex<BTreeMap<[u8; 16], Weak<UpdateLock>>> = Mutex::new(BTreeMap::new());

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
        Some((batch.events, seq, meta.generation))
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
        if let Some((events, seq, generation)) = &incremental {
            apply_events(vault, source, events, *generation)?;
            Ok((*seq, *generation))
        } else {
            let seq = event_head(source)?;
            let generation = rebuild(vault, source, id, meta.as_ref(), now)?;
            Ok((seq, generation))
        }
    })?;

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

fn apply_events(
    vault: &Vault,
    source: &Connection,
    events: &[CoreEvent],
    generation: i64,
) -> Result<(), AppError> {
    let mut targets = BTreeSet::new();
    for event in events {
        match event.event_kind.as_str() {
            "doc.created" | "doc.saved" | "doc.main_changed" => {
                targets.insert(event.context_id.zip(event.object_id).ok_or_else(|| {
                    AppError::new("internal.bug")
                        .with_detail(format!("{} has no search target", event.event_kind))
                })?);
            }
            "object.restored" => {
                let items = event
                    .payload
                    .as_ref()
                    .and_then(|payload| payload.get("items"))
                    .and_then(Value::as_array)
                    .ok_or_else(|| {
                        AppError::new("internal.bug").with_detail("object.restored has no items")
                    })?;
                // Đích gốc của lượt khôi phục có thể khác Doc. Một Doc có đầu ở nhiều nhánh.
                let mut heads =
                    source.prepare("SELECT context_id FROM doc_heads WHERE doc_id = ?1")?;
                for item in items {
                    let doc = item
                        .as_str()
                        .and_then(|id| Uuid::parse_str(id).ok())
                        .ok_or_else(|| {
                            AppError::new("internal.bug")
                                .with_detail("object.restored has an invalid item ID")
                        })?;
                    let contexts = heads
                        .query_map([doc.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?;
                    for context in contexts {
                        targets.insert((context?, doc));
                    }
                }
            }
            _ => {}
        }
    }
    if targets.is_empty() {
        return Ok(());
    }
    vault.write(DbFile::Index, |index| {
        for (context, doc) in targets {
            remove_doc(index, context, doc)?;
            index_doc(source, index, context, doc, generation)?;
        }
        Ok(())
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
            index_doc(
                source,
                index,
                Uuid::from_bytes(row.get(0)?),
                Uuid::from_bytes(row.get(1)?),
                generation,
            )?;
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

fn remove_doc(index: &Transaction<'_>, context: Uuid, doc: Uuid) -> Result<(), AppError> {
    let key = params![DOC_PART, doc.as_bytes(), context.as_bytes()];
    index.execute(
        "DELETE FROM search_postings WHERE rowid IN (
           SELECT fts_rowid FROM search_sources
           WHERE source_part = ?1 AND source_id = ?2 AND context_id = ?3
         )",
        key,
    )?;
    index.execute(
        "DELETE FROM search_sources WHERE source_part = ?1 AND source_id = ?2 AND context_id = ?3",
        key,
    )?;
    Ok(())
}

fn index_doc(
    source: &Connection,
    index: &Transaction<'_>,
    context: Uuid,
    doc: Uuid,
    generation: i64,
) -> Result<(), AppError> {
    let head = source
        .query_row(
            "SELECT d.title, r.revision_id, r.content_key, h.last_content_write_utc_ms IS NOT NULL
             FROM doc_heads h JOIN docs d USING (doc_id)
             JOIN objects o ON o.object_id = d.doc_id
             JOIN doc_version_tips t ON (t.context_id, t.doc_id, t.version_id) =
                                       (h.context_id, h.doc_id, h.main_version_id)
             JOIN doc_revisions r ON (r.doc_id, r.revision_id) = (t.doc_id, t.revision_id)
             WHERE h.context_id = ?1 AND h.doc_id = ?2
               AND o.presence = 'present' AND o.lifecycle = 'active'",
            params![context.as_bytes(), doc.as_bytes()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, [u8; 16]>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((title, revision, content_key, written)) = head else {
        return Ok(());
    };
    let stamp = Uuid::from_bytes(revision).to_string();
    let write_segment = |segment: &str, text: &str| -> Result<(), AppError> {
        if text.trim().is_empty() {
            return Ok(());
        }
        let rowid = index.query_row(
            "INSERT INTO search_sources
               (source_part, source_kind, source_id, context_id, source_revision_id, segment_key,
                source_stamp, generation, rule_version)
             VALUES (?1, 'doc', ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             RETURNING fts_rowid",
            params![
                DOC_PART,
                doc.as_bytes(),
                context.as_bytes(),
                revision,
                segment,
                stamp,
                generation,
                ANALYZER_VERSION
            ],
            |row| row.get::<_, i64>(0),
        )?;
        index.execute(
            "INSERT INTO search_postings (rowid, body, body_folded) VALUES (?1, ?2, ?3)",
            params![rowid, keep_accents(text), fold_accents(text)],
        )?;
        Ok(())
    };
    // Con trỏ JSON rỗng mở cả Doc khi khớp tiêu đề, còn đoạn dùng đường dẫn trong revision.
    write_segment("", &title)?;
    if !written {
        return Ok(());
    }
    let content = read_content(source, &content_key)?;
    visit_segments(&content, "", &write_segment)
}

fn visit_segments(
    node: &Value,
    path: &str,
    write: &impl Fn(&str, &str) -> Result<(), AppError>,
) -> Result<(), AppError> {
    if let Some(text) = node.get("text").and_then(Value::as_str) {
        return write(path, text);
    }
    let Some(children) = node.get("content").and_then(Value::as_array) else {
        return Ok(());
    };
    let mut text = String::new();
    for (i, child) in children.iter().enumerate() {
        if let Some(inline) = child.get("text").and_then(Value::as_str) {
            text.push_str(inline);
        } else {
            if !text.is_empty() {
                text.push('\n');
            }
            visit_segments(child, &format!("{path}/content/{i}"), write)?;
        }
    }
    write(path, &text)
}
