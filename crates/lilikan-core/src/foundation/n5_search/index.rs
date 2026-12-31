//! Bên nhận sự kiện search và các giao dịch dựng chỉ mục N5.

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use rusqlite::{Connection, OptionalExtension};

use crate::common::{UtcMs, error::AppError};
use crate::foundation::n1_vault::{
    core_events::{advance_event_consumer, rewind_event_consumer},
    storage::{DbFile, Vault},
};

use super::{
    analyzer::{ANALYZER_VERSION, Analyzer},
    projectors::SearchProjectors,
    rebuild::ActiveRebuild,
};

pub(super) const CONSUMER: &str = "search";
pub(super) const DOC_PART: &str = "n3";

pub(super) struct SearchState {
    pub(super) projectors: SearchProjectors,
    pub(super) update: Mutex<()>,
    pub(super) rebuild: ActiveRebuild,
}

/// Handle lập chỉ mục dùng trạng thái N5 đã chốt của kho.
pub struct SearchIndex {
    vault: Vault,
}

impl SearchIndex {
    /// Chốt sổ trước khi chạy. Sổ và khóa sống theo lượt mở Vault.
    /// Bộ chiếu đọc snapshot được cấp. Trả `conflict.state` nếu kho đã chốt sổ.
    pub fn bind(vault: &Vault, projectors: SearchProjectors) -> Result<Self, AppError> {
        // Trạng thái trong VaultStorage không giữ ngược Vault để tránh vòng tham chiếu.
        vault
            .search_state()
            .set(Box::new(SearchState {
                projectors,
                update: Mutex::new(()),
                rebuild: ActiveRebuild::default(),
            }))
            .map_err(|_| {
                AppError::new("conflict.state")
                    .with_detail("Search projectors already bound to this vault")
            })?;
        Ok(Self {
            vault: vault.clone(),
        })
    }

    /// Lấy handle cho sổ đã chốt, kể cả khi các handle N5 trước đó đã được thả.
    /// Trả `conflict.state` nếu chưa chốt sổ, `internal.bug` nếu trạng thái gắn sai kiểu.
    pub fn for_vault(vault: &Vault) -> Result<Self, AppError> {
        let index = Self {
            vault: vault.clone(),
        };
        index.state()?;
        Ok(index)
    }

    pub(super) fn state(&self) -> Result<&SearchState, AppError> {
        let state = self.vault.search_state().get().ok_or_else(|| {
            AppError::new("conflict.state").with_detail("Search projectors not bound to this vault")
        })?;
        state.downcast_ref().ok_or_else(|| {
            AppError::new("internal.bug").with_detail("Invalid search state attached to vault")
        })
    }

    pub(super) fn vault(&self) -> &Vault {
        &self.vault
    }
}

/// Chỉ mục được dựng từ tập nguồn khác sổ đã chốt nên phải dựng lại một lần.
/// Tách khỏi `IndexMeta::matches` để truy vấn vẫn trả từ thế hệ cũ trong lúc dựng.
/// Kho chỉ đọc không dựng lại được, kho chưa chốt sổ thì chưa biết phải có nguồn nào: đều trả false.
pub(super) fn sources_changed(vault: &Vault, meta: &IndexMeta) -> Result<bool, AppError> {
    if vault.is_read_only() || vault.search_state().get().is_none() {
        return Ok(false);
    }
    let index = SearchIndex::for_vault(vault)?;
    let registered = index.state()?.projectors.source_set();
    Ok(meta.projected_sources.as_deref() != Some(registered.as_str()))
}

#[derive(PartialEq, Eq)]
pub(super) struct IndexMeta {
    pub(super) vault_id: [u8; 16],
    pub(super) generation: i64,
    pub(super) analyzer_version: i64,
    /// Tập nguồn của lần dựng, theo `SearchProjectors::source_set`. None khi chưa biết.
    pub(super) projected_sources: Option<String>,
    /// Sự kiện cuối cùng chỉ mục đã chứa, ghi cùng giao dịch với lô. None khi chỉ mục có trước P-G16.
    pub(super) indexed_seq: Option<i64>,
}

impl IndexMeta {
    /// Chỉ mục đúng kho và đúng luật đang ghi, nên được cập nhật tiếp chứ không phải dựng lại.
    pub(super) fn matches(&self, vault_id: [u8; 16]) -> bool {
        self.vault_id == vault_id && self.analyzer_version == ANALYZER_VERSION
    }

    /// Luật để đọc chỉ mục này. Rộng hơn `matches`: chỉ mục của phiên bản trước vẫn trả kết quả cho
    /// tới khi chỉ mục mới được công bố, và mãi mãi ở kho chỉ đọc (phiếu P-G16).
    pub(super) fn reader(&self, vault_id: [u8; 16]) -> Option<Analyzer> {
        Analyzer::for_version(self.analyzer_version).filter(|_| self.vault_id == vault_id)
    }
}

pub(super) fn read_index_meta(conn: &Connection) -> Result<Option<IndexMeta>, AppError> {
    let has_schema: bool = conn.query_row(
        "SELECT count(*) = 3 FROM sqlite_schema
         WHERE type = 'table' AND name IN ('search_meta', 'search_sources', 'search_postings')",
        [],
        |row| row.get(0),
    )?;
    if !has_schema {
        return Ok(None);
    }
    // Kho chỉ đọc bỏ qua migration nên có thể chưa có cột của index/0002 và index/0003.
    let (has_sources, has_mark): (bool, bool) = conn.query_row(
        "SELECT count(*) FILTER (WHERE name = 'projected_sources'),
                count(*) FILTER (WHERE name = 'indexed_seq')
         FROM pragma_table_info('search_meta')",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let sources = if has_sources {
        "projected_sources"
    } else {
        "NULL"
    };
    let mark = if has_mark { "indexed_seq" } else { "NULL" };
    Ok(conn
        .query_row(
            &format!(
                "SELECT vault_id, generation, analyzer_version, {sources}, {mark}
                 FROM search_meta WHERE singleton = 1"
            ),
            [],
            |row| {
                Ok(IndexMeta {
                    vault_id: row.get(0)?,
                    generation: row.get(1)?,
                    analyzer_version: row.get(2)?,
                    projected_sources: row.get(3)?,
                    indexed_seq: row.get(4)?,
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

/// Chỗ con trỏ phải đứng để lô kế tiếp nối đúng vào phần chỉ mục đang có, hoặc `None` khi phải dựng lại.
/// Hai tệp không ghi bền cùng lúc, nên con trỏ không chứng minh được chỉ mục đã chứa tới đâu; mốc trong
/// chính chỉ mục mới nói được điều đó (P-G16 Phần 2).
fn align_cursor(
    vault: &Vault,
    meta: &IndexMeta,
    cursor: i64,
    now: UtcMs,
) -> Result<Option<i64>, AppError> {
    let Some(mark) = meta.indexed_seq else {
        return Ok(None);
    };
    if mark < cursor {
        // Mất các lô cuối: làm lại từ mốc nếu nhật ký còn đủ sự kiện.
        let rewound = vault.write(DbFile::Workspace, |tx| {
            rewind_event_consumer(tx, CONSUMER, cursor, mark, now)
        })?;
        return Ok(rewound.then_some(mark));
    }
    // Đi trước con trỏ là lô đã vào chỉ mục mà chưa kịp xác nhận: làm lại từ con trỏ, ghi đè cùng nguồn.
    // Mốc mà kho chưa từng cấp thì không thuộc lịch sử của kho này.
    if mark > cursor && mark > vault.read(DbFile::Workspace, event_head)? {
        return Ok(None);
    }
    Ok(Some(cursor))
}

/// Kiểm đủ tệp chỉ mục nếu lượt mở này chưa kiểm, rồi xử lý tối đa một lô sự kiện, hoặc dựng từ snapshot khi chỉ mục cần đối chiếu.
/// Chỉ mục lùi sau con trỏ thì lùi con trỏ về mốc của chỉ mục trước khi đọc lô.
/// Dùng sổ đã chốt của kho và ghi Index ngoài hàng ghi Workspace.
/// Trả `conflict.state` nếu mốc đã đổi. Chỉ tiến con trỏ sau khi Index commit.
pub fn update_search_index(
    index: &SearchIndex,
    limit: NonZeroU32,
    now: UtcMs,
) -> Result<(), AppError> {
    update_batch(index, limit, now, &Arc::new(AtomicBool::new(false)))
}

pub(super) fn update_batch(
    index: &SearchIndex,
    limit: NonZeroU32,
    now: UtcMs,
    cancel: &Arc<AtomicBool>,
) -> Result<(), AppError> {
    let search = index.state()?;
    // Khóa chỉ điều phối N5. Workspace vẫn có thể commit dù Index đang chờ.
    #[cfg(test)]
    super::tests::observe_batch_wait(&search.update);
    let _update = search
        .update
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // Cờ có thể đổi khi lượt đang chờ khóa của kho.
    if cancel.load(Ordering::Relaxed) {
        return Err(AppError::new("op.cancelled"));
    }
    if let Some(task) = search.rebuild.current() {
        return super::rebuild::drive(index, &task, limit, now, cancel);
    }
    let vault = index.vault();
    let Some(id) = vault.read(DbFile::Workspace, vault_id)? else {
        return Ok(());
    };

    let consumer = vault.read(DbFile::Workspace, consumer_state)?;
    if matches!(&consumer, Some((state, _)) if state == "paused") {
        return Ok(());
    }
    // Kiểm trước mọi lượt đọc hay thay tệp: thay tệp phải mở tệp cũ để xả WAL nếu cờ dùng được còn bật.
    vault.check_index(cancel)?;
    let meta = vault.read_index(read_index_meta)?.flatten();
    let usable = match (meta, consumer) {
        (Some(meta), Some((state, cursor)))
            if meta.matches(id) && state == "running" && !sources_changed(vault, &meta)? =>
        {
            align_cursor(vault, &meta, cursor, now)?.map(|cursor| (meta, (state, cursor)))
        }
        _ => None,
    };
    let Some((meta, consumer)) = usable else {
        let (task, _) = search.rebuild.queue(vault)?;
        return super::rebuild::drive(index, &task, limit, now, cancel);
    };
    // Lấy lô trước snapshot đọc Doc để không xác nhận sự kiện mới hơn dữ liệu đã đọc.
    let batch = vault.read_core_events(CONSUMER, limit)?;
    if consumer != (batch.state, batch.last_seq) {
        return Err(AppError::new("conflict.state").with_detail("Search cursor changed"));
    }
    let Some(seq) = batch.events.last().map(|event| event.seq) else {
        return Ok(());
    };

    let confirm_workspace = |workspace: &Connection| {
        if vault_id(workspace)? != Some(id)
            || consumer_state(workspace)?.as_ref() != Some(&consumer)
        {
            return Err(AppError::new("conflict.state").with_detail("Search snapshot changed"));
        }
        Ok(())
    };
    vault.read_event_snapshot(|source| {
        confirm_workspace(source)?;
        search
            .projectors
            .apply_events(vault, source, &batch.events, seq, &meta, cancel)
    })?;

    let committed = IndexMeta {
        indexed_seq: Some(seq),
        ..meta
    };
    crate::common::breakpoint::breakpoint!("search.after_index_commit");
    vault.write(DbFile::Workspace, |workspace| {
        confirm_workspace(workspace)?;
        let current = vault.read_index(read_index_meta)?.flatten();
        if current.as_ref() != Some(&committed) {
            return Err(AppError::new("conflict.state").with_detail("Search generation changed"));
        }
        advance_event_consumer(workspace, CONSUMER, batch.last_seq, seq, now)
    })
}
