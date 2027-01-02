//! Bộ ghi phiên N6, độc lập với Hành trình viết (17 §6.6).

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::common::error::AppError;
use crate::common::id::{DocId, LibraryId, StoryId, VolumeId};
use crate::foundation::n1_vault::storage::Vault;

mod activity_mark;
mod storage;

pub use activity_mark::{ActivityMark, CfgActivityMarkReq, CfgActivityMarkRes};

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
    /// Mili giây từ cùng một gốc đơn điệu trong tiến trình.
    pub monotonic_ms: i64,
    /// Giá trị `journal.enabled` hiệu lực do bên phát tín hiệu cung cấp.
    pub recording_enabled: bool,
}

impl Observation {
    fn elapsed_since(self, earlier: Self) -> i64 {
        self.monotonic_ms - earlier.monotonic_ms
    }

    fn offset_ms(self) -> i64 {
        i64::from(self.tz_offset_min) * MINUTE_MS
    }

    fn local_day(self) -> i64 {
        local_day(self.utc_ms, self.tz_offset_min)
    }
}

fn local_day(utc_ms: i64, tz_offset_min: i32) -> i64 {
    (utc_ms + i64::from(tz_offset_min) * MINUTE_MS).div_euclid(DAY_MS)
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

/// Phạm vi của thiết lập ghi, kể cả khi chưa mở Doc hay phiên.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub enum RecordingScope {
    /// Thiết lập ở Thư viện.
    Library(LibraryId),
    /// Thiết lập ở Truyện.
    Story(StoryId),
    /// Thiết lập ở Quyển.
    Volume(VolumeId),
}

/// Khoảng chưa đo đã ghi bền (17 §6.6).
#[derive(Clone, Copy)]
pub struct UnmeasuredGap {
    /// Khóa ổn định khi ghi lại lô.
    pub gap_id: Uuid,
    /// Mốc tắt ghi UTC, tính bằng mili giây.
    pub start_utc_ms: i64,
    /// Mốc cuối UTC, rỗng khi khoảng chưa khép.
    pub end_utc_ms: Option<i64>,
    /// Mốc cuối được ước lượng từ dấu vết bền sau khi kho bị ngắt.
    pub end_estimated: bool,
    /// Độ lệch giờ địa phương khi tắt ghi, tính bằng phút.
    pub tz_offset_min: i32,
}

/// Loại giao dịch đã chốt theo DDL của act_counts; mã qua IPC là `[n6.journal] txn_kind` của danh mục.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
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

/// Số từ đã ghi bền cho một nhóm giao dịch của phiên viết.
pub struct CountDetail {
    /// Ngày địa phương lúc thao tác, dạng YYYY-MM-DD.
    pub day: String,
    /// Phạm vi lúc thao tác, gồm cả lựa chọn chỉ thống kê toàn Thư viện.
    pub scope: Scope,
    /// Số từ thêm.
    pub added: i64,
    /// Số từ bỏ.
    pub removed: i64,
}

/// Nơi giao dịch được ghi. Hai phần có bảng riêng để số của bản văn không đổi nghĩa (P-C32).
#[derive(Clone, Copy)]
pub enum EditPlace {
    /// Bản văn, theo phạm vi tại thời điểm thao tác.
    Text(Scope),
    /// Bài viết của hồ sơ Wiki thuộc một Truyện, trống khi hồ sơ là Dùng chung.
    Wiki(Option<StoryId>),
}

/// Một giao dịch văn bản đã chốt, với số từ thêm và bỏ theo quy tắc của bên gọi.
pub struct Edit {
    /// Doc thực tế dùng để nhận diện thao tác liên tiếp.
    pub doc: DocId,
    /// Nơi ghi tại thời điểm thao tác.
    pub place: EditPlace,
    /// ID phiên bản nếu đã có.
    pub version_id: Option<Uuid>,
    /// Loại giao dịch đã được bên gọi phân loại.
    pub kind: TransactionKind,
    /// Số từ thêm.
    pub added: u32,
    /// Số từ bỏ.
    pub removed: u32,
}

// Mã N6 trong [n6.journal] của danh_muc_ma.toml.
const SOURCE_CODE: &str = "auto";
const AREA_CODE: &str = "editor";
const ACTIVITY_CODE: &str = "writing";
const RULE_VERSION: i64 = 1;

/// Các tín hiệu khép phiên do bên phát hiện gửi.
#[derive(Clone, Copy)]
pub enum SessionBoundary {
    /// Tác giả đóng ứng dụng hoặc kho.
    Closed,
    /// Hệ điều hành báo khóa hoặc ngủ.
    Sleep,
    /// Hệ điều hành báo chỉnh đồng hồ hoặc đổi múi giờ.
    ClockChanged,
}

#[derive(Clone, Copy)]
enum EndReason {
    Boundary(SessionBoundary),
    Idle,
    WritingLimit,
    RecordingDisabled,
    InterruptedEstimated,
}

impl EndReason {
    fn code(self) -> &'static str {
        match self {
            Self::Boundary(SessionBoundary::Closed) => "closed",
            Self::Boundary(SessionBoundary::Sleep) => "sleep",
            Self::Boundary(SessionBoundary::ClockChanged) => "clock_changed",
            Self::Idle => "idle",
            Self::WritingLimit => "writing_limit",
            Self::RecordingDisabled => "recording_disabled",
            Self::InterruptedEstimated => "interrupted_estimated",
        }
    }
}

/// Thời hạn chi tiết hiệu lực do bên gọi cung cấp.
#[derive(Clone, Copy, Default)]
pub enum SpanRetention {
    /// Giữ 3 tháng.
    ThreeMonths,
    /// Giữ 12 tháng, mặc định theo danh mục.
    #[default]
    TwelveMonths,
    /// Giữ mọi quãng.
    All,
}

impl SpanRetention {
    fn months(self) -> Option<u8> {
        match self {
            Self::ThreeMonths => Some(3),
            Self::TwelveMonths => Some(12),
            Self::All => None,
        }
    }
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
    end_reason: Option<EndReason>,
    active_by_day: BTreeMap<i64, BTreeMap<Scope, i64>>,
    /// Thời lượng ở hồ sơ Wiki, chỉ phiên sử dụng có. Khóa trống là hồ sơ Dùng chung.
    wiki_by_day: BTreeMap<i64, BTreeMap<Option<StoryId>, i64>>,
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
            active_by_day: BTreeMap::new(),
            wiki_by_day: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Copy)]
struct Span {
    start: Observation,
    end_utc_ms: i64,
    measured_ms: i64,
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

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct WikiCountKey {
    usage_id: Uuid,
    day: i64,
    story: Option<StoryId>,
    doc: DocId,
    version_id: Option<Uuid>,
    kind: TransactionKind,
}

#[derive(Default)]
struct Count {
    added: i64,
    removed: i64,
}

impl Count {
    fn add(&mut self, edit: &Edit) {
        self.added += i64::from(edit.added);
        self.removed += i64::from(edit.removed);
    }
}

struct GapWrite {
    scope: RecordingScope,
    gap: UnmeasuredGap,
    last_seen_utc_ms: Option<i64>,
}

#[derive(Default)]
struct Batch {
    seq: i64,
    sessions: BTreeMap<Uuid, Session>,
    spans: BTreeMap<(Uuid, i64), Span>,
    counts: BTreeMap<CountKey, Count>,
    wiki_counts: BTreeMap<WikiCountKey, Count>,
    gaps: BTreeMap<Uuid, GapWrite>,
}

impl Batch {
    fn close_gap(&mut self, scope: RecordingScope, open_gap: OpenGap, now_ms: i64) {
        let mut gap = open_gap.gap;
        gap.end_utc_ms = Some(open_gap.monotonic_end(now_ms));
        self.gaps.insert(
            gap.gap_id,
            GapWrite {
                scope,
                gap,
                last_seen_utc_ms: None,
            },
        );
    }
}

/// Hai thao tác liên tiếp đủ gần và cùng loại đo được, khi bên gọi đã thấy cùng đích.
fn is_active_pair(
    (start, old_kind): (Observation, TransactionKind),
    (now, kind): (Observation, TransactionKind),
) -> bool {
    (0..=ACTIVE_GAP_MS).contains(&now.elapsed_since(start))
        && now.tz_offset_min == start.tz_offset_min
        && kind.measures_activity()
        && old_kind.measures_activity()
}

/// Phần của một khoảng nằm trọn trong một ngày địa phương.
struct DayPart {
    start: Observation,
    end_utc_ms: i64,
    measured_ms: i64,
}

/// Chia khoảng ở biên lịch. Số đo của các phần luôn cộng lại đúng thời lượng đơn điệu.
fn day_parts(start: Observation, end: Observation) -> Vec<DayPart> {
    let mut parts = Vec::new();
    let mut cursor = start;
    let mut assigned = 0;
    let elapsed = end.elapsed_since(start);
    loop {
        let midnight = (cursor.local_day() + 1) * DAY_MS - cursor.offset_ms();
        let end_utc_ms = end.utc_ms.min(midnight);
        let cumulative = apportioned_ms(start.utc_ms, end.utc_ms, end_utc_ms, elapsed);
        parts.push(DayPart {
            start: cursor,
            end_utc_ms,
            measured_ms: cumulative - assigned,
        });
        if end_utc_ms == end.utc_ms {
            return parts;
        }
        cursor.utc_ms = end_utc_ms;
        assigned = cumulative;
    }
}

struct Usage {
    session: Session,
    /// Thao tác cuối ở hồ sơ Wiki, để đo cặp kế. Đích gồm Doc và Truyện của hồ sơ.
    wiki_previous: Option<(Observation, (DocId, Option<StoryId>), TransactionKind)>,
}

struct Writing {
    session: Session,
    previous: Option<(Observation, Target, TransactionKind)>,
    span: Option<Span>,
    span_no: i64,
}

impl Writing {
    fn cut_span(&mut self) {
        self.previous = None;
        self.span = None;
    }

    fn add_interval(
        &mut self,
        batch: &mut Batch,
        start: Observation,
        end: Observation,
        target: Target,
    ) {
        for DayPart {
            start: cursor,
            end_utc_ms,
            measured_ms,
        } in day_parts(start, end)
        {
            let day = cursor.local_day();
            // Cộng theo phần vừa đo để khép phiên vẫn đủ số sau khi dọn quãng.
            *self
                .session
                .active_by_day
                .entry(day)
                .or_default()
                .entry(target.scope)
                .or_default() += measured_ms;
            let span = match self.span {
                Some(mut span)
                    if span.end_utc_ms == cursor.utc_ms
                        && span.start.local_day() == day
                        && span.target == target =>
                {
                    span.end_utc_ms = end_utc_ms;
                    span.measured_ms += measured_ms;
                    span
                }
                _ => {
                    self.span_no += 1;
                    Span {
                        start: cursor,
                        end_utc_ms,
                        measured_ms,
                        target,
                    }
                }
            };
            self.span = Some(span);
            batch.spans.insert((self.session.id, self.span_no), span);
        }
    }

    fn observe_edit(
        &mut self,
        batch: &mut Batch,
        now: Observation,
        target: Target,
        kind: TransactionKind,
    ) -> Option<Duration> {
        let previous = self.previous.replace((now, target, kind));
        let interval = previous.filter(|&(start, old_target, old_kind)| {
            target == old_target && is_active_pair((start, old_kind), (now, kind))
        });
        if let Some((start, _, old_kind)) = interval {
            let gap = now.elapsed_since(start);
            if gap > 0 {
                self.add_interval(batch, start, now, target);
                // Cặp qua biên 4 giờ cần nằm trọn trong biên của phiên cũ.
                self.session.last = now;
            }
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

// Phần số đo tới một biên lịch. Tích rộng tránh tràn khi đồng hồ nhảy về trước.
fn apportioned_ms(start: i64, end: i64, boundary: i64, measured: i64) -> i64 {
    if boundary >= end {
        return measured;
    }
    (i128::from(boundary - start) * i128::from(measured) / i128::from(end - start)) as i64
}

struct OpenGap {
    gap: UnmeasuredGap,
    started_monotonic_ms: i64,
}

impl OpenGap {
    fn monotonic_end(&self, now_ms: i64) -> i64 {
        self.gap
            .start_utc_ms
            .saturating_add(now_ms.saturating_sub(self.started_monotonic_ms).max(0))
    }
}

/// Bộ ghi của một kho. Nơi nhận tín hiệu hữu ích giữ một bộ ghi và chủ động ghi lô.
pub struct SessionRecorder<'a> {
    vault: &'a Vault,
    last_signal: Option<Observation>,
    last_monotonic_ms: i64,
    usage: Option<Usage>,
    writing: Option<Writing>,
    open_gaps: BTreeMap<RecordingScope, OpenGap>,
    pending: Batch,
    retry: Option<Batch>,
}

/// Giờ của phiên hoặc quãng viết ghi sau cùng, đọc trên một tệp nhật ký bất kỳ. Trống khi chưa có phiên nào.
pub fn last_recorded_utc_ms(journal: &rusqlite::Connection) -> Result<Option<i64>, AppError> {
    storage::last_recorded_utc_ms(journal)
}

/// Dấu của phần N6 trong một tệp nhật ký: đổi khi tệp là nhật ký khác, khi có thêm phiên có chữ hoặc thêm chữ.
/// Mở app mà không viết gì thì dấu giữ nguyên (P-G65).
pub fn writing_stamp(journal: &rusqlite::Connection) -> Result<String, AppError> {
    storage::writing_stamp(journal)
}

/// `newer` có phải chính nhật ký `older` được viết tiếp không: cùng giờ dựng và còn đủ mọi phiên. Nhật ký bị
/// mất rồi dựng lại từ đầu thì không.
pub(in crate::foundation) fn journal_continues(
    older: &rusqlite::Connection,
    newer: &rusqlite::Connection,
) -> Result<bool, AppError> {
    storage::journal_continues(older, newer)
}

/// Kho vừa nhận lại nhật ký: phạm vi nào còn khoảng tắt ghi chưa khép thì tắt ghi ở đúng phạm vi đó,
/// trước khi bộ ghi mở phiên nào (P-G65). Lựa chọn tắt nằm ở thiết lập máy nên không đi theo gói.
pub(in crate::foundation) fn keep_recording_off(
    vault: &Vault,
    now: crate::common::UtcMs,
) -> Result<(), AppError> {
    let scopes = storage::open_recording_off(vault)?;
    super::configuration::turn_recording_off(vault, &scopes, now)
}

/// Như `keep_recording_off`, với nhật ký của kho đã đóng hay đã hỏng: đóng kho khép khoảng tắt ghi, nên khoảng
/// khép mà sau đó chưa ghi gì nữa vẫn là đang tắt (P-C50). Bật lại rồi chưa làm gì thì cũng ra tắt.
pub(in crate::foundation) fn keep_last_recording_choice(
    vault: &Vault,
    now: crate::common::UtcMs,
) -> Result<(), AppError> {
    let scopes = storage::last_recording_off(vault)?;
    super::configuration::turn_recording_off(vault, &scopes, now)
}

impl<'a> SessionRecorder<'a> {
    /// Khép các phiên và khoảng chưa đo còn mở từ lần mở kho trước.
    /// Lỗi ghi dùng mã của Vault.
    pub fn open(vault: &'a Vault) -> Result<Self, AppError> {
        storage::close_interrupted_sessions(vault)?;
        storage::close_interrupted_gaps(vault)?;
        Ok(Self {
            vault,
            last_signal: None,
            last_monotonic_ms: 0,
            usage: None,
            writing: None,
            open_gaps: BTreeMap::new(),
            pending: Batch::default(),
            retry: None,
        })
    }

    /// Nhận thay đổi thiết lập tại phạm vi thực sự được tắt hoặc bật lại.
    /// Bên nối vẫn gửi cờ hiệu lực của phạm vi đang hoạt động qua các tín hiệu đo.
    pub fn observe_recording_setting(&mut self, now: Observation, scope: RecordingScope) {
        self.last_monotonic_ms = now.monotonic_ms;
        if now.recording_enabled {
            if let Some(open_gap) = self.open_gaps.remove(&scope) {
                self.pending.close_gap(scope, open_gap, now.monotonic_ms);
            }
        } else {
            self.open_gaps.entry(scope).or_insert_with(|| OpenGap {
                gap: UnmeasuredGap {
                    gap_id: Uuid::new_v4(),
                    start_utc_ms: now.utc_ms,
                    end_utc_ms: None,
                    end_estimated: false,
                    tz_offset_min: now.tz_offset_min,
                },
                started_monotonic_ms: now.monotonic_ms,
            });
        }
    }

    /// Đọc các khoảng đã ghi bền do tắt ghi, kể cả khi kho chưa có phiên.
    /// Lỗi SQLite dùng mã đã ánh xạ của Vault.
    pub fn unmeasured_gaps(&self, scope: RecordingScope) -> Result<Vec<UnmeasuredGap>, AppError> {
        storage::unmeasured_gaps(self.vault, scope)
    }

    /// Đọc các dòng đếm đã ghi bền của một phiên viết theo thứ tự lô.
    /// Lỗi SQLite dùng mã đã ánh xạ của Vault.
    pub fn count_details(&self, session_id: Uuid) -> Result<Vec<CountDetail>, AppError> {
        storage::count_details(self.vault, session_id)
    }

    /// Nhận mốc hoạt động hữu ích, kể cả khi tác giả đang ở ngoài Soạn thảo.
    pub fn observe_activity(&mut self, now: Observation) {
        self.tick(now);
        if !now.recording_enabled {
            return;
        }
        let usage = self.usage.get_or_insert_with(|| {
            let session = Session::new(now, None, None);
            self.pending.sessions.insert(session.id, session.clone());
            Usage {
                session,
                wiki_previous: None,
            }
        });
        usage.session.last = now;
    }

    /// Cắt quãng khi đổi Doc và giữ phiên sử dụng nếu vẫn có hoạt động.
    pub fn observe_doc_change(&mut self, now: Observation) {
        self.observe_activity(now);
        self.cut_pairs();
    }

    /// Thao tác kế không nối cặp đo với thao tác trước, ở cả bản văn và hồ sơ Wiki.
    fn cut_pairs(&mut self) {
        if let Some(writing) = &mut self.writing {
            writing.cut_span();
        }
        if let Some(usage) = &mut self.usage {
            usage.wiki_previous = None;
        }
    }

    /// Ghi một giao dịch đã chốt. Trả thời lượng cặp gõ đủ điều kiện nếu có, chỉ ở bản văn.
    pub fn record_edit(&mut self, now: Observation, edit: Edit) -> Option<Duration> {
        self.observe_activity(now);
        match edit.place {
            EditPlace::Text(scope) => self.record_text(now, scope, &edit),
            EditPlace::Wiki(story) => {
                self.record_wiki(now, story, &edit);
                None
            }
        }
    }

    /// Hồ sơ Wiki chỉ ghi vào phiên sử dụng. Phiên viết đang mở giữ nguyên mốc cuối của nó, chỉ mất
    /// cặp đang chờ, để phút ở hồ sơ không cộng vào Chương vừa rời.
    fn record_wiki(&mut self, now: Observation, story: Option<StoryId>, edit: &Edit) {
        if let Some(writing) = &mut self.writing {
            writing.cut_span();
        }
        let Some(usage) = &mut self.usage else {
            return;
        };
        let target = (edit.doc, story);
        let mut add_active = |day, measured_ms| {
            *usage
                .session
                .wiki_by_day
                .entry(day)
                .or_default()
                .entry(story)
                .or_default() += measured_ms;
        };
        // Ngày có lượt sửa vẫn có tổng bằng 0 nếu chưa có cặp thao tác.
        add_active(now.local_day(), 0);
        if let Some((start, old_target, old_kind)) =
            usage.wiki_previous.replace((now, target, edit.kind))
            && old_target == target
            && is_active_pair((start, old_kind), (now, edit.kind))
        {
            for part in day_parts(start, now) {
                add_active(part.start.local_day(), part.measured_ms);
            }
        }
        self.pending
            .wiki_counts
            .entry(WikiCountKey {
                usage_id: usage.session.id,
                day: now.local_day(),
                story,
                doc: edit.doc,
                version_id: edit.version_id,
                kind: edit.kind,
            })
            .or_default()
            .add(edit);
    }

    fn record_text(&mut self, now: Observation, scope: Scope, edit: &Edit) -> Option<Duration> {
        let usage = self.usage.as_mut()?;
        usage.wiki_previous = None;
        let usage_id = usage.session.id;
        let target = Target {
            doc: edit.doc,
            scope,
        };
        let mut typing_interval = None;
        if let Some(writing) = &mut self.writing {
            typing_interval = writing.observe_edit(&mut self.pending, now, target, edit.kind);
            if now.elapsed_since(writing.session.start) > WRITING_LIMIT_MS {
                self.end_writing(EndReason::WritingLimit);
            }
        }
        let writing = self.writing.get_or_insert_with(|| {
            let session = Session::new(now, Some(usage_id), Some(target));
            self.pending.sessions.insert(session.id, session.clone());
            Writing {
                session,
                previous: Some((now, target, edit.kind)),
                span: None,
                span_no: 0,
            }
        });
        writing.session.last = now;
        // Ngày có lượt sửa vẫn có tổng bằng 0 nếu thời lượng chưa có cặp thao tác.
        writing
            .session
            .active_by_day
            .entry(now.local_day())
            .or_default();
        let doc = target.stored_doc();
        self.pending
            .counts
            .entry(CountKey {
                session_id: writing.session.id,
                day: now.local_day(),
                scope: target.scope,
                doc,
                version_id: doc.and(edit.version_id),
                kind: edit.kind,
            })
            .or_default()
            .add(edit);
        typing_interval
    }

    /// Khép phiên khi lùi UTC, tắt ghi hoặc rảnh quá ngưỡng. Đổi riêng độ lệch chỉ cắt quãng.
    pub fn tick(&mut self, now: Observation) {
        self.last_monotonic_ms = now.monotonic_ms;
        if let Some(previous) = self.last_signal.replace(now) {
            if now.utc_ms < previous.utc_ms {
                self.end_sessions(EndReason::Boundary(SessionBoundary::ClockChanged));
            } else if now.tz_offset_min != previous.tz_offset_min {
                // Phiên giữ ngày bắt đầu. Cặp gõ và độ lệch của quãng bắt đầu lại sau ranh giới.
                self.cut_pairs();
            }
        }
        if !now.recording_enabled {
            self.end_sessions(EndReason::RecordingDisabled);
        } else if self
            .usage
            .as_ref()
            .is_some_and(|usage| now.elapsed_since(usage.session.last) > USAGE_IDLE_MS)
        {
            self.end_sessions(EndReason::Idle);
        }
    }

    /// Báo tín hiệu đóng, ngủ hoặc chỉnh đồng hồ hệ điều hành.
    /// Khi đóng kho, gọi `tick` tại mốc đóng rồi gọi `close` và `flush`.
    pub fn close(&mut self, boundary: SessionBoundary) {
        self.last_signal = None;
        self.end_sessions(EndReason::Boundary(boundary));
        if matches!(boundary, SessionBoundary::Closed) {
            for (scope, open_gap) in std::mem::take(&mut self.open_gaps) {
                self.pending
                    .close_gap(scope, open_gap, self.last_monotonic_ms);
            }
        }
    }

    fn end_sessions(&mut self, reason: EndReason) {
        self.end_writing(reason);
        if let Some(usage) = self.usage.take() {
            let mut session = usage.session;
            session.end_reason = Some(reason);
            self.pending.sessions.insert(session.id, session);
        }
    }

    fn end_writing(&mut self, reason: EndReason) {
        if let Some(writing) = self.writing.take() {
            let mut session = writing.session;
            session.end_reason = Some(reason);
            self.pending.sessions.insert(session.id, session);
        }
    }

    /// Ghi lô vào journal.sqlite3. Nếu lỗi, giữ nguyên lô và khóa để thử lại.
    /// Lỗi SQLite dùng mã đã ánh xạ của Vault.
    pub fn flush(&mut self) -> Result<(), AppError> {
        if let Some(batch) = &self.retry {
            storage::write_batch(self.vault, batch)?;
            self.retry = None;
        }
        // Chốt mốc của khoảng đang mở ngay cả khi lô không có hoạt động được đo.
        for (&scope, open_gap) in &self.open_gaps {
            let gap = open_gap.gap;
            self.pending.gaps.insert(
                gap.gap_id,
                GapWrite {
                    scope,
                    gap,
                    last_seen_utc_ms: Some(open_gap.monotonic_end(self.last_monotonic_ms)),
                },
            );
        }
        if self.pending.sessions.is_empty()
            && self.pending.spans.is_empty()
            && self.pending.counts.is_empty()
            && self.pending.wiki_counts.is_empty()
            && self.pending.gaps.is_empty()
        {
            return Ok(());
        }
        let next = Batch {
            seq: self.pending.seq + 1,
            ..Batch::default()
        };
        let batch = std::mem::replace(&mut self.pending, next);
        let result = storage::write_batch(self.vault, &batch);
        if result.is_err() {
            self.retry = Some(batch);
        }
        result
    }

    /// Gộp rồi bỏ quãng quá hạn theo `journal.span_retention` của kho.
    /// Trả số quãng đã bỏ hoặc lỗi đã ánh xạ của Vault.
    pub fn prune_spans(
        &mut self,
        now: Observation,
        retention: SpanRetention,
    ) -> Result<usize, AppError> {
        self.tick(now);
        self.flush()?;
        storage::prune_spans(self.vault, now, retention)
    }
}
