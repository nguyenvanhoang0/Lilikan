//! Sổ bộ chiếu và giao dịch công bố kết quả N5.

use std::{
    collections::BTreeSet,
    num::NonZeroU32,
    sync::atomic::{AtomicBool, Ordering},
};

use rusqlite::{Connection, Transaction, params};
use uuid::Uuid;

use crate::common::{error::AppError, id::ContextId};
use crate::foundation::n1_vault::{
    core_events::CoreEvent,
    storage::{DbFile, Vault},
};

use super::{
    analyzer::{ANALYZER_VERSION, Analyzer, fold_accents, keep_accents},
    doc::DocProjector,
    index::{DOC_PART, IndexMeta, read_index_meta},
};

/// Đích lập chỉ mục trong một ngữ cảnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SearchTarget {
    /// Ngữ cảnh cần lập chỉ mục.
    pub context_id: ContextId,
    /// ID do phần sở hữu nguồn cấp.
    pub source_id: Uuid,
}

/// Văn bản và khóa ổn định của một đoạn thuộc đích.
pub struct SearchSegment {
    /// Khóa duy nhất trong đích, dùng để mở đúng đoạn.
    pub key: String,
    /// Văn bản gốc của đoạn.
    pub text: String,
}

/// Các đoạn và dấu nguồn lấy từ cùng snapshot Workspace.
pub struct SearchProjection {
    /// Revision của nguồn nếu có lịch sử revision.
    pub revision_id: Option<Uuid>,
    /// Dấu thay đổi từ phần sở hữu nguồn.
    pub stamp: String,
    /// Các đoạn hiện hành thay thế toàn bộ đoạn cũ của đích.
    pub segments: Vec<SearchSegment>,
}

/// Bộ chiếu đọc nguồn từ snapshot Workspace. N5 sở hữu mọi lần ghi Index.
pub trait SearchProjector: Send + Sync {
    /// Tên bộ chiếu dùng trong chẩn đoán.
    fn name(&self) -> &'static str;
    /// Mã phần sở hữu nguồn, dùng để kiểm mức mô-đun khi tìm.
    fn source_part(&self) -> &'static str;
    /// Loại nguồn duy nhất của bộ chiếu trong Index.
    fn source_kind(&self) -> &'static str;
    /// Phiên bản phần chữ bộ chiếu đưa vào Index. Tăng khi chiếu thêm hay bớt chữ mà giữ tên nguồn,
    /// để chỉ mục dựng bằng bản trước tự dựng lại đúng một lần.
    fn content_version(&self) -> u32 {
        1
    }
    /// Các mã sự kiện của nguồn mà bộ chiếu nhận.
    fn event_kinds(&self) -> &'static [&'static str];
    /// Đọc các đích bị ảnh hưởng từ sự kiện và snapshot. N5 gộp đích trùng trong lô.
    fn targets(
        &self,
        source: &Connection,
        event: &CoreEvent,
    ) -> Result<Vec<SearchTarget>, AppError>;
    /// Liệt kê các đích duy nhất từ dữ liệu nghiệp vụ trong snapshot.
    /// Dùng cả nguồn của mô-đun đang tắt và truyền lỗi đọc nguồn cho N5.
    fn snapshot_targets(&self, source: &Connection) -> Result<Vec<SearchTarget>, AppError>;
    /// Đọc trạng thái mới nhất của đích. Trả None nếu phải bỏ mọi mục của đích.
    fn project(
        &self,
        source: &Connection,
        target: SearchTarget,
    ) -> Result<Option<SearchProjection>, AppError>;
}

/// Sổ dùng để chiếu sự kiện và dựng lại từ nguồn. Mặc định có bộ chiếu Doc của N5.
pub struct SearchProjectors {
    registered: Vec<Box<dyn SearchProjector>>,
}

pub(super) struct ProjectionUpdate<'a> {
    projector: &'a dyn SearchProjector,
    target: SearchTarget,
    projection: Option<SearchProjection>,
}

impl Default for SearchProjectors {
    fn default() -> Self {
        Self {
            registered: vec![Box::new(DocProjector)],
        }
    }
}

impl SearchProjectors {
    /// Thêm một bộ chiếu. Trả internal.bug khi trùng tên, loại nguồn hoặc dùng mã phần của Doc.
    pub fn register(&mut self, projector: impl SearchProjector + 'static) -> Result<(), AppError> {
        if projector.source_part() == DOC_PART
            || self.registered.iter().any(|current| {
                current.name() == projector.name()
                    || current.source_kind() == projector.source_kind()
            })
        {
            return Err(AppError::new("internal.bug")
                .with_detail(format!("Duplicate search projector: {}", projector.name())));
        }
        self.registered.push(Box::new(projector));
        Ok(())
    }

    /// Tập nguồn đã đăng ký, mỗi dòng "<source_part>/<source_kind>", xếp theo chữ. Nguồn có phiên bản
    /// nội dung lớn hơn 1 thì thêm "@<phiên bản>", nên nguồn chưa đổi vẫn khớp chỉ mục đã có.
    /// Đổi thứ tự đăng ký không đổi kết quả.
    pub(super) fn source_set(&self) -> String {
        let sources: BTreeSet<_> = self
            .registered
            .iter()
            .map(|projector| {
                let source = format!("{}/{}", projector.source_part(), projector.source_kind());
                match projector.content_version() {
                    ..=1 => source,
                    version => format!("{source}@{version}"),
                }
            })
            .collect();
        sources.into_iter().collect::<Vec<_>>().join("\n")
    }

    /// Chiếu một lô và ghi mốc `through`, sự kiện cuối của lô, trong cùng giao dịch Index.
    /// Lô không đổi nguồn nào vẫn ghi mốc: thiếu nó thì lần mở sau tưởng chỉ mục còn thiếu.
    pub(super) fn apply_events(
        &self,
        vault: &Vault,
        source: &Connection,
        events: &[CoreEvent],
        through: i64,
        meta: &IndexMeta,
        cancel: &AtomicBool,
    ) -> Result<(), AppError> {
        let updates = project_events(
            source,
            self.registered.iter().map(Box::as_ref),
            events,
            cancel,
        )?;
        vault.write(DbFile::Index, |index| {
            // Đọc lại trong giao dịch ghi, sau khi đã lấy khóa SQLite.
            // Lượt cũ mất quyền công bố nếu căn cước, thế hệ hay mốc đã đổi lúc tính.
            if read_index_meta(index)?.as_ref() != Some(meta) {
                return Err(
                    AppError::new("conflict.state").with_detail("Search generation changed")
                );
            }
            write_updates(index, meta.generation, updates, cancel)?;
            index.execute(
                "UPDATE search_meta SET indexed_seq = ?1 WHERE singleton = 1",
                [through],
            )?;
            #[cfg(test)]
            super::tests::before_commit();
            // Trả lỗi khi giao dịch còn mở để N1 bỏ cả dòng nguồn và FTS.
            stop_if_cancelled(cancel)
        })
    }

    pub(super) fn write_snapshot(
        &self,
        source: &Connection,
        index: &mut Connection,
        generation: i64,
        limit: NonZeroU32,
        mut report: impl FnMut(i64) -> Result<(), AppError>,
        check_cancel: impl Fn() -> Result<(), AppError>,
    ) -> Result<(), AppError> {
        let mut completed = 0;
        for projector in self.registered.iter().map(Box::as_ref) {
            check_cancel()?;
            let targets = projector
                .snapshot_targets(source)
                .map_err(|error| projector_error(projector, error))?;
            for batch in targets.chunks(limit.get() as usize) {
                check_cancel()?;
                let tx = index.transaction()?;
                for &target in batch {
                    check_cancel()?;
                    let projection = projector
                        .project(source, target)
                        .map_err(|error| projector_error(projector, error))?;
                    if let Some(projection) = projection {
                        insert_projection(&tx, projector, target, generation, projection)?;
                    }
                    #[cfg(test)]
                    super::tests::after_target("snapshot");
                }
                tx.commit()?;
                completed += batch.len() as i64;
                report(completed)?;
                #[cfg(test)]
                super::tests::observe_rebuild_progress(completed);
            }
        }
        Ok(())
    }
}

fn project_events<'a>(
    source: &Connection,
    projectors: impl Iterator<Item = &'a dyn SearchProjector>,
    events: &[CoreEvent],
    cancel: &AtomicBool,
) -> Result<Vec<ProjectionUpdate<'a>>, AppError> {
    let mut updates = Vec::new();
    for projector in projectors {
        let mut targets = BTreeSet::new();
        for event in events {
            stop_if_cancelled(cancel)?;
            if !projector.event_kinds().contains(&event.event_kind.as_str()) {
                continue;
            }
            let affected = projector
                .targets(source, event)
                .map_err(|error| projector_error(projector, error))?;
            targets.extend(affected);
            #[cfg(test)]
            super::tests::after_event();
        }
        for target in targets {
            stop_if_cancelled(cancel)?;
            let projection = projector
                .project(source, target)
                .map_err(|error| projector_error(projector, error))?;
            updates.push(ProjectionUpdate {
                projector,
                target,
                projection,
            });
            #[cfg(test)]
            super::tests::after_target("project");
        }
    }
    Ok(updates)
}

pub(super) fn write_updates(
    index: &Transaction<'_>,
    generation: i64,
    updates: Vec<ProjectionUpdate<'_>>,
    cancel: &AtomicBool,
) -> Result<(), AppError> {
    for ProjectionUpdate {
        projector,
        target,
        projection,
    } in updates
    {
        stop_if_cancelled(cancel)?;
        remove_projection(index, projector, target)?;
        if let Some(projection) = projection {
            insert_projection(index, projector, target, generation, projection)?;
        }
        #[cfg(test)]
        super::tests::after_target("write");
    }
    Ok(())
}

fn stop_if_cancelled(cancel: &AtomicBool) -> Result<(), AppError> {
    if cancel.load(Ordering::Acquire) {
        return Err(AppError::new("op.cancelled"));
    }
    Ok(())
}

fn projector_error(projector: &dyn SearchProjector, error: AppError) -> AppError {
    AppError::new("internal.bug").with_detail(format!(
        "Search projector {} failed ({}): {}",
        projector.name(),
        error.code,
        error.detail.as_deref().unwrap_or_default()
    ))
}

fn remove_projection(
    index: &Transaction<'_>,
    projector: &dyn SearchProjector,
    target: SearchTarget,
) -> Result<(), AppError> {
    let source_id = target.source_id.as_bytes();
    let context_id = target.context_id.to_bytes();
    let key = params![projector.source_kind(), source_id, context_id];
    index.execute(
        "DELETE FROM search_postings WHERE rowid IN (
           SELECT fts_rowid FROM search_sources
           WHERE source_kind = ?1 AND source_id = ?2 AND context_id = ?3
         )",
        key,
    )?;
    index.execute(
        "DELETE FROM search_sources WHERE source_kind = ?1 AND source_id = ?2 AND context_id = ?3",
        key,
    )?;
    Ok(())
}

pub(super) fn insert_projection(
    index: &Transaction<'_>,
    projector: &dyn SearchProjector,
    target: SearchTarget,
    generation: i64,
    result: SearchProjection,
) -> Result<(), AppError> {
    for segment in result.segments {
        if segment.text.trim().is_empty() {
            continue;
        }
        let original = keep_accents(&segment.text);
        let body = Analyzer::CURRENT.accented(&segment.text);
        // Nguồn của mô-đun hiện thẳng chữ trong chỉ mục, nên phải giữ cách đặt dấu tác giả đã gõ.
        // Doc hiện chữ đọc từ kho, không cần chép thêm.
        let original =
            (projector.source_part() != DOC_PART && original != body).then_some(original);
        let rowid = index.query_row(
            "INSERT INTO search_sources
               (source_part, source_kind, source_id, context_id, source_revision_id, segment_key,
                source_stamp, generation, rule_version, original_text)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             RETURNING fts_rowid",
            params![
                projector.source_part(),
                projector.source_kind(),
                target.source_id.as_bytes(),
                target.context_id.to_bytes(),
                result.revision_id.as_ref().map(Uuid::as_bytes),
                segment.key,
                result.stamp,
                generation,
                ANALYZER_VERSION,
                original
            ],
            |row| row.get::<_, i64>(0),
        )?;
        index.execute(
            "INSERT INTO search_postings (rowid, body, body_folded) VALUES (?1, ?2, ?3)",
            params![rowid, body, fold_accents(&segment.text)],
        )?;
    }
    Ok(())
}
