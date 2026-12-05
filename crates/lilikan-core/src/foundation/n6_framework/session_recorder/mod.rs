//! Bộ ghi phiên N6, độc lập với Hành trình viết (17 §6.6).

use std::collections::BTreeMap;
use std::time::Duration;

use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::id::{DocId, StoryId};
use crate::foundation::n1_vault::storage::Vault;

mod storage;

#[cfg(test)]
mod tests;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;

// Bản sao [phien] trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
const USAGE_IDLE_MS: i64 = 15 * MINUTE_MS;
const WRITING_LIMIT_MS: i64 = 4 * HOUR_MS;
const ACTIVE_GAP_MS: i64 = 60_000;
const TYPING_GAP_MS: i64 = 5_000;

/// Mốc quan sát với độ lệch múi giờ gốc tại thao tác.
#[derive(Clone, Copy)]
pub struct Observation {
    /// Mốc UTC, tính bằng mili giây từ Unix epoch.
    pub utc_ms: i64,
    /// Độ lệch của giờ địa phương so với UTC, tính bằng phút.
    pub tz_offset_min: i32,
}

impl Observation {
    fn offset_ms(self) -> i64 {
        i64::from(self.tz_offset_min) * MINUTE_MS
    }

    fn local_ms(self) -> i64 {
        self.utc_ms + self.offset_ms()
    }

    fn local_day(self) -> i64 {
        self.local_ms().div_euclid(DAY_MS)
    }
}

/// Phạm vi tác giả chọn lưu cùng hoạt động.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum Scope {
    /// Chỉ ghi cho toàn Thư viện, không lưu ID Truyện hay Doc.
    All,
    /// Ghi cho Truyện tại thời điểm thao tác.
    Story(StoryId),
    /// Ghi cho bản thảo độc lập theo ID Doc.
    Standalone(DocId),
}

/// Loại giao dịch đã chốt theo DDL của act_counts.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum TransactionKind {
    /// Gõ chữ đã chốt.
    Typing,
    /// Dán.
    Paste,
    /// Xóa.
    Delete,
    /// Nhập từ nguồn khác.
    Import,
    /// Hoàn tác.
    Undo,
}

impl TransactionKind {
    fn measures_activity(self) -> bool {
        matches!(self, Self::Typing | Self::Delete)
    }
}

/// Một giao dịch văn bản đã chốt, với số từ thêm và bỏ theo quy tắc của bên gọi.
pub struct Edit {
    /// Doc thực tế dùng để nhận diện thao tác liên tiếp.
    pub doc: DocId,
    /// Phạm vi tại thời điểm thao tác.
    pub scope: Scope,
    /// ID phiên bản nếu đã có.
    pub version_id: Option<Uuid>,
    /// Loại giao dịch đã được bên gọi phân loại.
    pub kind: TransactionKind,
    /// Số từ thêm.
    pub added: u32,
    /// Số từ bỏ.
    pub removed: u32,
}

/// Các mã đo tự động do nơi nối tín hiệu cung cấp cho trường TEXT của DDL.
pub struct RecorderCodes<'a> {
    /// Nguồn của phiên tự đo.
    pub source: &'a str,
    /// Khu vực của quãng viết.
    pub area: &'a str,
    /// Loại hoạt động của quãng viết.
    pub activity: &'a str,
    /// Lý do chốt khi rảnh.
    pub idle: &'a str,
    /// Lý do tách phiên viết khi đạt giới hạn.
    pub writing_limit: &'a str,
    /// Lý do chốt khi tắt ghi.
    pub recording_disabled: &'a str,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Target {
    doc: DocId,
    scope: Scope,
}

impl Target {
    fn stored_doc(self) -> Option<DocId> {
        (self.scope != Scope::All).then_some(self.doc)
    }
}

#[derive(Clone)]
struct Session {
    id: Uuid,
    usage_id: Option<Uuid>,
    start: Observation,
    last: Observation,
    target: Option<Target>,
    end_reason: Option<String>,
}

impl Session {
    fn new(start: Observation, usage_id: Option<Uuid>, target: Option<Target>) -> Self {
        Self {
            id: Uuid::new_v4(),
            usage_id,
            start,
            last: start,
            target,
            end_reason: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Span {
    start: Observation,
    end_utc_ms: i64,
    target: Target,
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct CountKey {
    session_id: Uuid,
    day: i64,
    scope: Scope,
    doc: Option<DocId>,
    version_id: Option<Uuid>,
    kind: TransactionKind,
}

#[derive(Default)]
struct Count {
    added: i64,
    removed: i64,
}

#[derive(Default)]
struct Batch {
    seq: i64,
    sessions: BTreeMap<Uuid, Session>,
    spans: BTreeMap<(Uuid, i64), Span>,
    counts: BTreeMap<CountKey, Count>,
    recording: Option<(bool, Observation)>,
}

struct Writing {
    session: Session,
    previous: Option<(Observation, Target, TransactionKind)>,
    span: Option<Span>,
    span_no: i64,
}

impl Writing {
    fn add_interval(
        &mut self,
        batch: &mut Batch,
        mut start: Observation,
        end: i64,
        target: Target,
    ) {
        // Một quãng giữ nguyên ngày địa phương để gộp trọn ngày khi hết hạn.
        while start.utc_ms < end {
            let midnight = (start.local_day() + 1) * DAY_MS - start.offset_ms();
            let end_utc_ms = end.min(midnight);
            let span = match self.span {
                Some(mut span)
                    if span.end_utc_ms == start.utc_ms
                        && span.start.local_day() == start.local_day()
                        && span.target == target
                        && span.start.tz_offset_min == start.tz_offset_min =>
                {
                    span.end_utc_ms = end_utc_ms;
                    span
                }
                _ => {
                    self.span_no += 1;
                    Span {
                        start,
                        end_utc_ms,
                        target,
                    }
                }
            };
            self.span = Some(span);
            batch.spans.insert((self.session.id, self.span_no), span);
            start.utc_ms = end_utc_ms;
        }
    }

    fn observe_edit(
        &mut self,
        batch: &mut Batch,
        now: Observation,
        target: Target,
        kind: TransactionKind,
    ) -> Option<Duration> {
        self.session.last = now;
        let previous = self.previous.replace((now, target, kind));
        let interval = previous.filter(|&(start, old_target, old_kind)| {
            let gap = now.utc_ms - start.utc_ms;
            (0..=ACTIVE_GAP_MS).contains(&gap)
                && target == old_target
                && now.tz_offset_min == start.tz_offset_min
                && kind.measures_activity()
                && old_kind.measures_activity()
        });
        if let Some((start, _, old_kind)) = interval {
            self.add_interval(batch, start, now.utc_ms, target);
            let gap = now.utc_ms - start.utc_ms;
            if old_kind == TransactionKind::Typing
                && kind == TransactionKind::Typing
                && (1..=TYPING_GAP_MS).contains(&gap)
            {
                return Some(Duration::from_millis(gap as u64));
            }
        } else {
            self.span = None;
        }
        None
    }
}

/// Bộ ghi của một kho. Nơi nhận tín hiệu hữu ích giữ một bộ ghi và chủ động ghi lô.
pub struct SessionRecorder<'a> {
    vault: &'a Vault,
    codes: RecorderCodes<'a>,
    rule_version: i64,
    recording_enabled: bool,
    usage: Option<Session>,
    writing: Option<Writing>,
    pending: Batch,
    retry: Option<Batch>,
}

impl<'a> SessionRecorder<'a> {
    /// Đọc tùy chọn ghi của kho. Lỗi đọc trả mã SQLite đã ánh xạ của Vault.
    pub fn open(
        vault: &'a Vault,
        codes: RecorderCodes<'a>,
        rule_version: i64,
    ) -> Result<Self, AppError> {
        let recording_enabled = storage::recording_enabled(vault)?;
        Ok(Self {
            vault,
            codes,
            rule_version,
            recording_enabled,
            usage: None,
            writing: None,
            pending: Batch::default(),
            retry: None,
        })
    }

    /// Nhận mốc hoạt động hữu ích, kể cả khi tác giả đang ở ngoài Soạn thảo.
    pub fn observe_activity(&mut self, now: Observation) {
        if !self.recording_enabled {
            return;
        }
        self.tick(now);
        let usage = self.usage.get_or_insert_with(|| {
            let session = Session::new(now, None, None);
            self.pending.sessions.insert(session.id, session.clone());
            session
        });
        usage.last = now;
    }

    /// Ghi một giao dịch đã chốt. Trả thời lượng cặp gõ đủ điều kiện nếu có.
    pub fn record_edit(&mut self, now: Observation, edit: Edit) -> Option<Duration> {
        self.observe_activity(now);
        let usage_id = self.usage.as_ref()?.id;
        if self
            .writing
            .as_ref()
            .is_some_and(|writing| now.utc_ms - writing.session.start.utc_ms >= WRITING_LIMIT_MS)
        {
            self.end_writing(self.codes.writing_limit);
        }
        let target = Target {
            doc: edit.doc,
            scope: edit.scope,
        };
        let writing = self.writing.get_or_insert_with(|| {
            let session = Session::new(now, Some(usage_id), Some(target));
            self.pending.sessions.insert(session.id, session.clone());
            Writing {
                session,
                previous: None,
                span: None,
                span_no: 0,
            }
        });
        let doc = target.stored_doc();
        let count = self
            .pending
            .counts
            .entry(CountKey {
                session_id: writing.session.id,
                day: now.local_day(),
                scope: target.scope,
                doc,
                version_id: doc.and(edit.version_id),
                kind: edit.kind,
            })
            .or_default();
        count.added += i64::from(edit.added);
        count.removed += i64::from(edit.removed);
        writing.observe_edit(&mut self.pending, now, target, edit.kind)
    }

    /// Chốt phiên quá ngưỡng rảnh theo mốc hữu ích cuối đã biết.
    pub fn tick(&mut self, now: Observation) {
        if self
            .usage
            .as_ref()
            .is_some_and(|usage| now.utc_ms - usage.last.utc_ms > USAGE_IDLE_MS)
        {
            self.close(self.codes.idle);
        }
    }

    /// Chốt phiên khi có tín hiệu đóng hoặc ngủ. Gọi ghi lô để lưu kết quả.
    pub fn close(&mut self, reason: &str) {
        self.end_writing(reason);
        if let Some(mut usage) = self.usage.take() {
            usage.end_reason = Some(reason.to_owned());
            self.pending.sessions.insert(usage.id, usage);
        }
    }

    fn end_writing(&mut self, reason: &str) {
        if let Some(writing) = self.writing.take() {
            let mut session = writing.session;
            session.end_reason = Some(reason.to_owned());
            self.pending.sessions.insert(session.id, session);
        }
    }

    /// Đổi `journal.enabled` và ghi lô. Khi tắt, ngừng đo ngay cả khi ghi lỗi.
    /// Lỗi ghi trả mã đã ánh xạ của Vault, tùy chọn chờ ghi lại cùng lô.
    pub fn set_recording_enabled(
        &mut self,
        enabled: bool,
        now: Observation,
    ) -> Result<(), AppError> {
        if !enabled {
            self.close(self.codes.recording_disabled);
        }
        self.recording_enabled = enabled;
        self.pending.recording = Some((enabled, now));
        self.flush()
    }

    /// Ghi lô vào journal.sqlite3. Nếu lỗi, giữ nguyên lô và khóa để thử lại.
    /// Lỗi SQLite dùng mã đã ánh xạ của Vault.
    pub fn flush(&mut self) -> Result<(), AppError> {
        if let Some(batch) = &self.retry {
            storage::write_batch(self.vault, batch, &self.codes, self.rule_version)?;
            self.retry = None;
        }
        if self.pending.sessions.is_empty()
            && self.pending.spans.is_empty()
            && self.pending.counts.is_empty()
            && self.pending.recording.is_none()
        {
            return Ok(());
        }
        let next = Batch {
            seq: self.pending.seq + 1,
            ..Batch::default()
        };
        let batch = std::mem::replace(&mut self.pending, next);
        let result = storage::write_batch(self.vault, &batch, &self.codes, self.rule_version);
        if result.is_err() {
            self.retry = Some(batch);
        }
        result
    }

    /// Gộp rồi bỏ quãng quá hạn theo `journal.span_retention` của kho.
    /// Trả số quãng đã bỏ hoặc lỗi đã ánh xạ của Vault.
    pub fn prune_spans(&mut self, now: Observation) -> Result<usize, AppError> {
        self.tick(now);
        self.flush()?;
        storage::prune_spans(self.vault, now)
    }
}
