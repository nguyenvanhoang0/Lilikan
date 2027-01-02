//! Đọc Sản lượng: số tiếng gõ, số phút và số phiên theo từng ngày địa phương.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{StoryId, VolumeId},
    },
    foundation::n1_vault::storage::DbFile,
};

use super::{
    Journey,
    goal_progress::{
        DAY_MS, GapReach, MINUTE_MS, TrackingGap, goal_gap_reach, manual_minutes, story_volumes,
        tracking_gaps,
    },
    goals::{DayRange, GoalScope, invalid, validate_day},
    uuid_column,
};

/// Số ngày nhiều nhất của một lượt đọc, theo Hợp đồng của P-M95.
const MAX_DAYS: i64 = 366;

/// Phạm vi đọc Sản lượng và danh sách phiên viết.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputScope {
    /// Toàn Thư viện, gồm bản thảo độc lập.
    All,
    /// Một Truyện: phần N6 ghi ở Truyện lúc viết, và phần ghi ở bản thảo độc lập của bài nay thuộc Truyện.
    Story(StoryId),
    /// Một Quyển, theo Doc đang thuộc Quyển lúc đọc.
    Volume(VolumeId),
    /// Mọi bản thảo độc lập, trừ bài nay đã thuộc một Truyện.
    Standalone,
}

/// Một lượt đọc Sản lượng.
#[derive(Clone, Copy, Debug)]
pub struct OutputQuery<'a> {
    /// Phạm vi đọc.
    pub scope: OutputScope,
    /// Cộng thêm chữ và phút ở hồ sơ Wiki. Chỉ dùng được với cả Thư viện và Truyện.
    pub include_wiki: bool,
    /// Ngày đầu, dạng YYYY-MM-DD.
    pub from: &'a str,
    /// Ngày cuối, tính cả ngày này.
    pub to: &'a str,
    /// Độ lệch múi giờ để xác định hôm nay, tính bằng phút.
    pub tz_offset_min: i32,
}

/// Độ phủ của phép đo trong một ngày, chỉ xét các khoảng tắt ghi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputDayStatus {
    /// Không có khoảng tắt ghi, số 0 là đã đo và không viết.
    Measured,
    /// Có khoảng tắt ghi mà ngày vẫn có số, hoặc chỉ một phạm vi con tắt ghi. Các số là phần đã đo.
    PartiallyMeasured,
    /// Có khoảng tắt ghi ở phạm vi này hoặc phạm vi cha và ngày không có số nào, các số đều rỗng.
    Unmeasured,
    /// Ngày sau hôm nay, các số đều rỗng.
    Upcoming,
}

/// Các số đo. Mỗi số rỗng riêng khi thiếu căn cứ. Đọc gồm Wiki thì `words`, `minutes` là tổng của
/// Truyện và Wiki, còn `sessions` vẫn chỉ là phiên viết Truyện.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OutputAmounts {
    /// Tiếng thêm từ lượt gõ, không gồm dán, nhập và hoàn tác.
    pub words: Option<i64>,
    /// Phút viết của phiên, kể cả phiên đang mở, và phút ghi tay. Quyển luôn rỗng vì N6 không ghi phút theo Quyển.
    pub minutes: Option<f64>,
    /// Phiên có lượt gõ trong phạm vi, kể cả phiên đang mở, tính vào ngày bắt đầu phiên.
    pub sessions: Option<i64>,
    /// Phần của `words` viết ở hồ sơ Wiki, rỗng khi lượt đọc không gồm Wiki.
    pub wiki_words: Option<i64>,
    /// Phần của `minutes` viết ở hồ sơ Wiki, rỗng khi lượt đọc không gồm Wiki hoặc thiếu căn cứ.
    pub wiki_minutes: Option<f64>,
    /// `minutes` chưa gồm phút viết lúc còn là bản thảo độc lập của bài nay thuộc Truyện, vì chi tiết từng
    /// quãng đã hết hạn giữ. Chỉ có ở Truyện; `words` và `sessions` vẫn đủ.
    pub drafts_untimed: bool,
}

/// Sản lượng của một ngày địa phương.
#[derive(Debug, PartialEq)]
pub struct OutputDay {
    /// Ngày dạng YYYY-MM-DD.
    pub day: String,
    /// Số đo của ngày.
    pub amounts: OutputAmounts,
    /// Độ phủ của phép đo.
    pub status: OutputDayStatus,
}

/// Sản lượng của một khoảng ngày.
#[derive(Debug, PartialEq)]
pub struct OutputReport {
    /// Mỗi ngày trong khoảng đúng một hàng, theo thứ tự lịch.
    pub days: Vec<OutputDay>,
    /// Tổng các ngày có đo. Một ngày có đo mà thiếu một số thì tổng của số đó cũng rỗng, trừ ngày chỉ thiếu
    /// phút lúc còn là bản thảo: tổng vẫn cộng phần đã có và mang cùng dấu.
    pub total: OutputAmounts,
}

impl Journey<'_> {
    /// Đọc Sản lượng từng ngày của khoảng, kể cả lúc M8 tắt. `now` và `tz_offset_min` chỉ xác định
    /// hôm nay; ngày của số đo giữ như N6 đã ghi.
    ///
    /// Số phiên khác [`Journey::read_goal_progress`]: ở đây phiên tính cho mọi phạm vi có lượt gõ,
    /// còn Mục tiêu viết tính theo nơi phiên bắt đầu. Phiên đang mở có số ngay ở đây, theo lô cuối bộ ghi
    /// đã ghi bền; ở Mục tiêu viết chỉ mục tiêu theo phiên đợi phiên khép.
    ///
    /// Trả `input.invalid` cho ngày sai, `to` trước `from`, quá 366 ngày, hoặc đọc gồm Wiki ở Quyển
    /// và bản thảo độc lập; `notfound.object` khi không còn Quyển.
    pub fn output_by_day(
        &self,
        query: OutputQuery<'_>,
        now: UtcMs,
    ) -> Result<OutputReport, AppError> {
        self.vault.read(DbFile::Journal, |journal| {
            self.read_output(journal, query, now)
        })
    }

    // Tách khỏi lượt mở giao dịch đọc để bộ thử đếm được câu SQL trên cùng kết nối.
    pub(super) fn read_output(
        &self,
        journal: &Connection,
        query: OutputQuery<'_>,
        now: UtcMs,
    ) -> Result<OutputReport, AppError> {
        let OutputQuery {
            scope,
            include_wiki,
            from,
            to,
            tz_offset_min,
        } = query;
        // Hồ sơ chỉ thuộc Truyện hoặc Thư viện: báo lỗi thay vì trả số trông như đã gồm Wiki.
        if include_wiki && matches!(scope, OutputScope::Volume(_) | OutputScope::Standalone) {
            return Err(invalid("include_wiki"));
        }
        let days = calendar_days(journal, from, to)?;
        let range = DayRange {
            start: from.to_owned(),
            end: to.to_owned(),
        };
        let place = self.output_place(scope)?;
        let local_now = now + i64::from(tz_offset_min) * MINUTE_MS;
        let open = self.reads_open_sessions();
        let typed = typed_amounts(journal, &range, scope, &place.docs, open)?;
        let minutes = if matches!(scope, OutputScope::Volume(_)) {
            None
        } else {
            Some(self.output_minutes(journal, &range, scope, &place)?)
        };
        let wiki = include_wiki
            .then(|| wiki_amounts(journal, &range, scope))
            .transpose()?;
        let gaps = match (days.first(), days.last()) {
            (Some(first), Some(last)) => tracking_gaps(
                journal,
                first.start_ms,
                last.start_ms + DAY_MS,
                Some(local_now),
                |kind, id| self.output_gap_reach(scope, &place, kind, id),
            )?,
            _ => Vec::new(),
        };
        let coverage = Coverage { gaps: &gaps };

        let mut total_minutes = Minutes::default();
        let days: Vec<_> = days
            .into_iter()
            .map(|day| {
                let words = typed.words.get(&day.date).copied().unwrap_or(0);
                let mut minutes = minutes
                    .as_ref()
                    .map(|by_day| by_day.get(&day.date).copied().unwrap_or_default());
                let wiki = wiki
                    .as_ref()
                    .map(|by_day| by_day.get(&day.date).copied().unwrap_or_default());
                if let (Some(minutes), Some(wiki)) = (&mut minutes, wiki) {
                    minutes.add(wiki.minutes.into());
                }
                let amounts = OutputAmounts {
                    words: Some(words + wiki.map_or(0, |wiki| wiki.words)),
                    minutes: minutes.and_then(Minutes::value),
                    wiki_words: wiki.map(|wiki| wiki.words),
                    wiki_minutes: wiki.and_then(|wiki| wiki.minutes),
                    drafts_untimed: minutes.is_some_and(|minutes| minutes.drafts_untimed),
                    sessions: Some(
                        typed
                            .sessions
                            .get(&day.date)
                            .map_or(0, |ids| ids.len() as i64),
                    ),
                };
                let status = match coverage.status(day.start_ms, local_now) {
                    OutputDayStatus::Unmeasured if has_amount(&amounts, scope) => {
                        OutputDayStatus::PartiallyMeasured
                    }
                    status => status,
                };
                let amounts = match status {
                    OutputDayStatus::Unmeasured | OutputDayStatus::Upcoming => {
                        OutputAmounts::default()
                    }
                    OutputDayStatus::Measured | OutputDayStatus::PartiallyMeasured => {
                        total_minutes.add(minutes.unwrap_or(Minutes::UNKNOWN));
                        amounts
                    }
                };
                OutputDay {
                    day: day.date,
                    amounts,
                    status,
                }
            })
            .collect();
        let total = total_amounts(&days, total_minutes);
        Ok(OutputReport { days, total })
    }

    /// Đọc từ Workspace những gì cần để lọc theo cấu trúc hiện tại.
    pub(super) fn output_place(&self, scope: OutputScope) -> Result<OutputPlace, AppError> {
        self.vault.read(DbFile::Workspace, |workspace| {
            Ok(match scope {
                OutputScope::All => OutputPlace::default(),
                OutputScope::Standalone => OutputPlace {
                    docs: read_docs(
                        workspace,
                        "SELECT doc_id FROM chapter_docs
                         UNION SELECT doc_id FROM doc_placements
                         WHERE scope_id IN (SELECT story_id FROM stories)",
                        [],
                    )?,
                    ..OutputPlace::default()
                },
                OutputScope::Story(story) => OutputPlace {
                    volumes: story_volumes(workspace, story)?,
                    docs: read_docs(
                        workspace,
                        "SELECT doc_id FROM chapter_docs
                         JOIN chapter_placements USING (context_id, chapter_id)
                         WHERE story_id = ?1
                         UNION SELECT doc_id FROM doc_placements WHERE scope_id = ?1",
                        [story.to_bytes()],
                    )?,
                    ..OutputPlace::default()
                },
                OutputScope::Volume(volume) => {
                    let story = workspace
                        .query_row(
                            "SELECT story_id FROM volumes WHERE volume_id = ?1",
                            [volume.to_bytes()],
                            |row| uuid_column(row, 0),
                        )
                        .optional()?
                        .ok_or_else(|| {
                            AppError::new("notfound.object").with_detail("Volume not found")
                        })?;
                    // Mỗi Doc chỉ lấy một lần dù có mặt ở nhiều nhánh của cùng Quyển.
                    let docs = read_docs(
                        workspace,
                        "SELECT doc_id FROM chapter_docs
                         JOIN chapter_placements USING (context_id, chapter_id)
                         WHERE volume_id = ?1
                         UNION SELECT doc_id FROM doc_placements WHERE volume_id = ?1",
                        [volume.to_bytes()],
                    )?;
                    OutputPlace {
                        parent_story: Some(story),
                        docs,
                        ..OutputPlace::default()
                    }
                }
            })
        })
    }

    /// Phút của ngày có dữ liệu.
    pub(super) fn output_minutes(
        &self,
        journal: &Connection,
        range: &DayRange,
        scope: OutputScope,
        OutputPlace { volumes, docs, .. }: &OutputPlace,
    ) -> Result<BTreeMap<String, Minutes>, AppError> {
        let open = self.reads_open_sessions();
        let mut minutes = match scope {
            OutputScope::Standalone => kept_draft_minutes(journal, range, docs, open)?,
            _ => measured_minutes(journal, range, scope, open)?,
        };
        if matches!(scope, OutputScope::Story(_)) {
            for (day, moved) in moved_draft_minutes(journal, range, docs, open)? {
                minutes.entry(day).or_default().add(moved);
            }
        }
        // Bản ghi tay chỉ có phạm vi Thư viện, Truyện hoặc Quyển nên không vào bản thảo độc lập.
        let manual = match scope {
            OutputScope::All => manual_minutes(journal, range, GoalScope::All, volumes)?,
            OutputScope::Story(story) => {
                manual_minutes(journal, range, GoalScope::Story(story), volumes)?
            }
            OutputScope::Volume(_) | OutputScope::Standalone => BTreeMap::new(),
        };
        for (day, added) in manual {
            minutes.entry(day).or_default().add(Some(added).into());
        }
        Ok(minutes)
    }

    fn output_gap_reach(
        &self,
        scope: OutputScope,
        place: &OutputPlace,
        kind: &str,
        id: Uuid,
    ) -> Option<GapReach> {
        let goal_scope = match scope {
            OutputScope::All => GoalScope::All,
            OutputScope::Story(story) => GoalScope::Story(story),
            OutputScope::Volume(volume) => {
                let covers = match kind {
                    "library" => id == self.library.0,
                    "story" => place.parent_story == Some(id),
                    "volume" => id == volume.0,
                    _ => false,
                };
                return covers.then_some(GapReach::Whole);
            }
            OutputScope::Standalone => {
                return (kind == "library" && id == self.library.0).then_some(GapReach::Whole);
            }
        };
        goal_gap_reach(self.library, goal_scope, &place.volumes, kind, id)
    }
}

impl From<GoalScope> for OutputScope {
    fn from(scope: GoalScope) -> Self {
        match scope {
            GoalScope::All => Self::All,
            GoalScope::Story(id) => Self::Story(id),
            GoalScope::Volume(id) => Self::Volume(id),
        }
    }
}

impl OutputScope {
    /// Loại và ID phạm vi như N6 ghi; `volume` không có trong bảng của N6.
    pub(super) fn parts(self) -> (&'static str, Option<[u8; 16]>) {
        match self {
            Self::All => ("all", None),
            Self::Story(id) => ("story", Some(id.to_bytes())),
            Self::Volume(id) => ("volume", Some(id.to_bytes())),
            Self::Standalone => ("standalone", None),
        }
    }
}

#[derive(Default)]
pub(super) struct OutputPlace {
    /// Các Quyển của Truyện đang đọc.
    volumes: BTreeSet<Uuid>,
    /// Truyện chứa Quyển đang đọc.
    parent_story: Option<Uuid>,
    /// Doc đang thuộc Truyện hay Quyển đang đọc. Ở «Bản thảo độc lập» là Doc đang thuộc một Truyện bất kỳ.
    pub(super) docs: Vec<Uuid>,
}

fn read_docs(
    workspace: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<Uuid>, AppError> {
    let mut stmt = workspace.prepare(sql)?;
    let docs = stmt
        .query_map(params, |row| uuid_column(row, 0))?
        .collect::<Result<_, _>>()?;
    Ok(docs)
}

/// Phút cộng dồn của một ngày hay cả khoảng.
#[derive(Clone, Copy, Default)]
pub(super) struct Minutes {
    known: f64,
    /// Có phiên thiếu căn cứ thời lượng, nên cả tổng cũng thiếu.
    incomplete: bool,
    /// Có phút viết ở bài lúc còn là bản thảo độc lập mà chi tiết từng quãng không còn.
    drafts_untimed: bool,
}

impl Minutes {
    const UNKNOWN: Self = Self {
        known: 0.0,
        incomplete: true,
        drafts_untimed: false,
    };

    fn add(&mut self, other: Self) {
        self.known += other.known;
        self.incomplete |= other.incomplete;
        self.drafts_untimed |= other.drafts_untimed;
    }

    /// Chỉ có phần không rõ phút thì trống, không phải 0.
    pub(super) fn value(self) -> Option<f64> {
        let only_untimed = self.drafts_untimed && self.known == 0.0;
        (!self.incomplete && !only_untimed).then_some(self.known)
    }
}

impl From<Option<f64>> for Minutes {
    fn from(minutes: Option<f64>) -> Self {
        minutes.map_or(Self::UNKNOWN, |known| Self {
            known,
            ..Self::default()
        })
    }
}

struct CalendarDay {
    date: String,
    start_ms: i64,
}

fn calendar_days(conn: &Connection, from: &str, to: &str) -> Result<Vec<CalendarDay>, AppError> {
    validate_day(conn, from, "from")?;
    validate_day(conn, to, "to")?;
    let count: i64 = conn.query_row(
        "SELECT (unixepoch(?2) - unixepoch(?1)) * 1000 / ?3 + 1",
        params![from, to, DAY_MS],
        |row| row.get(0),
    )?;
    if !(1..=MAX_DAYS).contains(&count) {
        return Err(invalid("to"));
    }
    let mut stmt = conn.prepare(
        "WITH RECURSIVE days(day) AS (
             SELECT ?1 UNION ALL SELECT date(day, '+1 day') FROM days WHERE day < ?2
         ) SELECT day, unixepoch(day) * 1000 FROM days",
    )?;
    let rows = stmt.query_map([from, to], |row| {
        Ok(CalendarDay {
            date: row.get(0)?,
            start_ms: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

// Bảng đếm và bảng phút không có chỉ mục theo ngày, nên đi từ phiên qua ix_act_sessions_day.
// Phiên dài tối đa 4 giờ và đổi múi giờ dời thêm một ngày: lấy dư hai ngày ở mỗi đầu.
const NEARBY_SESSIONS: &str = "SELECT session_id, local_day, ended_utc_ms, scope_id, doc_id
     FROM act_sessions
     WHERE session_kind = 'writing'
       AND local_day BETWEEN date(?1, '-2 days') AND date(?2, '+2 days')";

/// Danh sách Doc của tham số `?5`, để so bằng `IN`.
pub(super) const PLACE_DOCS: &str = "(SELECT unhex(value) FROM json_each(?5))";

/// Dòng đếm `c` của phiên `s` viết lúc bài còn là bản thảo độc lập. Dòng cũ để trống `scope_kind` lấy phạm vi
/// của phiên, như ghi chú của migration nen/0002.
pub(super) const WRITTEN_AS_DRAFT: &str = "CASE WHEN c.scope_kind IS NULL
          THEN s.scope_id IS NULL AND s.doc_id IS NOT NULL
          ELSE c.scope_kind = 'standalone' END";

#[derive(Default)]
struct TypedAmounts {
    words: BTreeMap<String, i64>,
    sessions: BTreeMap<String, BTreeSet<Uuid>>,
}

/// Danh sách Doc để so trong SQL bằng `unhex(value)` của `json_each`.
pub(super) fn docs_json(docs: &[Uuid]) -> Result<String, AppError> {
    let ids: Vec<_> = docs.iter().map(|doc| doc.simple().to_string()).collect();
    serde_json::to_string(&ids)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
}

fn typed_amounts(
    journal: &Connection,
    range: &DayRange,
    scope: OutputScope,
    docs: &[Uuid],
    open: bool,
) -> Result<TypedAmounts, AppError> {
    // Dòng viết ở bản thảo độc lập theo bài: bài nay thuộc Truyện thì tính cho Truyện đó, không tính hai lần.
    let mut stmt = journal.prepare(&format!(
        "SELECT s.session_id, s.local_day, s.ended_utc_ms IS NOT NULL OR ?6, c.day, SUM(c.added)
         FROM ({NEARBY_SESSIONS}) AS s CROSS JOIN act_counts AS c USING (session_id)
         WHERE c.txn_kind = 'typing' AND (
             ?3 = 'all'
             OR (?3 = 'volume' AND c.doc_id IN {PLACE_DOCS})
             OR (?3 = 'story' AND (CASE WHEN c.scope_kind IS NULL THEN s.scope_id = ?4
                                        ELSE c.scope_kind = 'story' AND c.scope_id = ?4 END
                                   OR ({WRITTEN_AS_DRAFT} AND c.doc_id IN {PLACE_DOCS})))
             OR (?3 = 'standalone' AND {WRITTEN_AS_DRAFT}
                 AND (c.doc_id IN {PLACE_DOCS}) IS NOT TRUE))
         GROUP BY s.session_id, c.day"
    ))?;
    let (kind, id) = scope.parts();
    let docs = docs_json(docs)?;
    let mut rows = stmt.query(params![range.start, range.end, kind, id, docs, open])?;
    let mut typed = TypedAmounts::default();
    while let Some(row) = rows.next()? {
        if row.get(2)? {
            typed
                .sessions
                .entry(row.get(1)?)
                .or_default()
                .insert(uuid_column(row, 0)?);
        }
        *typed.words.entry(row.get(3)?).or_default() += row.get::<_, i64>(4)?;
    }
    Ok(typed)
}

/// Phút N6 ghi ở cả Thư viện hoặc ở chính Truyện.
fn measured_minutes(
    journal: &Connection,
    range: &DayRange,
    scope: OutputScope,
    open: bool,
) -> Result<BTreeMap<String, Minutes>, AppError> {
    // Cùng quy tắc với Mục tiêu viết: phiên cũ chưa tách phạm vi tính theo phạm vi của phiên,
    // ngày không có phiên nào thì đọc số đã gộp, một phiên thiếu căn cứ làm cả ngày rỗng.
    // Phiên đang mở chưa có hàng tổng nên cộng từ quãng: lúc khép, N6 ghi tổng đúng bằng số này.
    let mut stmt = journal.prepare(&format!(
        "WITH measured AS (
             SELECT t.day, CASE WHEN p.session_id IS NULL THEN t.active_ms
                                ELSE p.active_ms END AS active_ms
             FROM ({NEARBY_SESSIONS}) AS s
             CROSS JOIN act_session_day_totals AS t USING (session_id)
             LEFT JOIN act_session_day_scope_totals AS p
               ON ?3 <> 'all' AND p.session_id = t.session_id AND p.day = t.day
             WHERE s.ended_utc_ms IS NOT NULL AND t.day BETWEEN ?1 AND ?2
               AND CASE WHEN ?3 = 'all' THEN 1
                        WHEN p.session_id IS NOT NULL
                        THEN p.scope_kind = ?3 AND p.scope_id = ?4
                        ELSE s.scope_id = ?4 END
             UNION ALL
             SELECT date(p.start_utc_ms / 1000 + p.tz_offset_min * 60, 'unixepoch') AS span_day,
                    p.measured_ms
             FROM ({NEARBY_SESSIONS}) AS s CROSS JOIN act_spans AS p USING (session_id)
             WHERE ?5 AND s.ended_utc_ms IS NULL AND span_day BETWEEN ?1 AND ?2
               AND (?3 = 'all' OR p.scope_id = ?4)
         )
         SELECT day, CASE WHEN COUNT(active_ms) = COUNT(*) THEN SUM(active_ms) / 60000.0 END
         FROM measured GROUP BY day
         UNION ALL
         SELECT day, SUM(active_min) FROM act_daily_totals
         WHERE day BETWEEN ?1 AND ?2 AND scope_kind = ?3 AND scope_id = ifnull(?4, x'')
           AND day NOT IN (SELECT day FROM measured)
         GROUP BY day"
    ))?;
    let (kind, id) = scope.parts();
    let rows = stmt.query_map(params![range.start, range.end, kind, id, open], |row| {
        Ok((row.get(0)?, row.get::<_, Option<f64>>(1)?.into()))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Thời lượng của một bài trong một ngày của một phiên, ghi lúc bài còn là bản thảo độc lập.
struct DraftTime {
    day: String,
    /// Bài có trong danh sách Doc đã đưa vào.
    listed: bool,
    /// Tổng N6 giữ lại, rỗng khi thiếu căn cứ.
    active_ms: Option<i64>,
    /// Cộng từ các quãng còn giữ, rỗng khi không còn quãng nào hoặc bài không có trong danh sách.
    spans_ms: Option<i64>,
}

impl DraftTime {
    /// P-C44 chốt phút đi theo quãng chi tiết: còn đủ quãng mới tính được cho nơi đang giữ bài. Thiếu căn cứ,
    /// hay không có phút nào, thì không có gì để tách nên vẫn theo bài.
    fn follows_doc(&self) -> bool {
        self.active_ms.is_none_or(|ms| ms == 0) || self.active_ms == self.spans_ms
    }

    fn minutes(&self) -> Minutes {
        self.active_ms.map(|ms| ms as f64 / MINUTE_MS as f64).into()
    }
}

fn draft_times(
    journal: &Connection,
    range: &DayRange,
    docs: &[Uuid],
    open: bool,
) -> Result<Vec<DraftTime>, AppError> {
    // Ở hàng của bản thảo độc lập, `scope_id` là ID bài. Phiên cũ chưa tách phạm vi tính trọn cho bài lúc bắt
    // đầu. Phiên đang mở chưa có hàng tổng nên đọc thẳng quãng.
    let mut stmt = journal.prepare(&format!(
        "WITH docs AS MATERIALIZED (SELECT unhex(value) AS doc_id FROM json_each(?3)),
         times AS (
             SELECT t.session_id, t.day, ifnull(p.scope_id, s.doc_id) AS doc_id,
                    CASE WHEN p.session_id IS NULL THEN t.active_ms ELSE p.active_ms END AS active_ms
             FROM ({NEARBY_SESSIONS}) AS s
             CROSS JOIN act_session_day_totals AS t USING (session_id)
             LEFT JOIN act_session_day_scope_totals AS p
               ON p.session_id = t.session_id AND p.day = t.day
             WHERE s.ended_utc_ms IS NOT NULL AND t.day BETWEEN ?1 AND ?2
               AND CASE WHEN p.session_id IS NULL THEN s.scope_id IS NULL AND s.doc_id IS NOT NULL
                        ELSE p.scope_kind = 'standalone' END
         )
         SELECT day, doc_id IN docs, active_ms, CASE WHEN doc_id IN docs THEN (
                    SELECT SUM(measured_ms) FROM act_spans AS p
                    WHERE p.session_id = times.session_id AND p.doc_id = times.doc_id
                      AND p.scope_id IS NULL
                      AND date(p.start_utc_ms / 1000 + p.tz_offset_min * 60, 'unixepoch') = times.day
                ) END
         FROM times
         UNION ALL
         SELECT date(p.start_utc_ms / 1000 + p.tz_offset_min * 60, 'unixepoch') AS span_day,
                p.doc_id IN docs, p.measured_ms, p.measured_ms
         FROM ({NEARBY_SESSIONS}) AS s CROSS JOIN act_spans AS p USING (session_id)
         WHERE ?4 AND s.ended_utc_ms IS NULL AND p.scope_id IS NULL AND p.doc_id IS NOT NULL
           AND span_day BETWEEN ?1 AND ?2"
    ))?;
    let docs = docs_json(docs)?;
    let rows = stmt.query_map(params![range.start, range.end, docs, open], |row| {
        Ok(DraftTime {
            day: row.get(0)?,
            listed: row.get(1)?,
            active_ms: row.get(2)?,
            spans_ms: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Phút của các bài `docs` ghi lúc còn là bản thảo độc lập, cho Truyện đang giữ các bài đó.
fn moved_draft_minutes(
    journal: &Connection,
    range: &DayRange,
    docs: &[Uuid],
    open: bool,
) -> Result<BTreeMap<String, Minutes>, AppError> {
    let mut days = BTreeMap::<String, Minutes>::new();
    for time in draft_times(journal, range, docs, open)? {
        if time.listed {
            let minutes = if time.follows_doc() {
                time.minutes()
            } else {
                Minutes {
                    drafts_untimed: true,
                    ..Minutes::default()
                }
            };
            days.entry(time.day).or_default().add(minutes);
        }
    }
    Ok(days)
}

/// Phút còn lại của «Bản thảo độc lập» sau khi trừ đúng phần [`moved_draft_minutes`] đã tính cho các Truyện;
/// `moved` là bài nay thuộc một Truyện.
fn kept_draft_minutes(
    journal: &Connection,
    range: &DayRange,
    moved: &[Uuid],
    open: bool,
) -> Result<BTreeMap<String, Minutes>, AppError> {
    let mut days = BTreeMap::<String, Minutes>::new();
    for time in draft_times(journal, range, moved, open)? {
        let minutes = if time.listed && time.follows_doc() {
            Minutes::default()
        } else {
            time.minutes()
        };
        days.entry(time.day).or_default().add(minutes);
    }
    // Ngày không có phiên nào thì đọc số đã gộp, như các phạm vi khác.
    let mut stmt = journal.prepare(
        "SELECT day, SUM(active_min) FROM act_daily_totals
         WHERE day BETWEEN ?1 AND ?2 AND scope_kind = 'standalone' GROUP BY day",
    )?;
    let mut rows = stmt.query(params![range.start, range.end])?;
    while let Some(row) = rows.next()? {
        let added = row.get::<_, Option<f64>>(1)?;
        days.entry(row.get(0)?).or_insert_with(|| added.into());
    }
    Ok(days)
}

/// Phần viết ở hồ sơ Wiki trong một ngày.
#[derive(Clone, Copy)]
struct WikiAmounts {
    words: i64,
    /// Rỗng khi có phiên sử dụng dừng ngang. Phiên đang mở chưa có phút, không phải thiếu căn cứ.
    minutes: Option<f64>,
}

impl Default for WikiAmounts {
    fn default() -> Self {
        Self {
            words: 0,
            minutes: Some(0.0),
        }
    }
}

fn wiki_amounts(
    journal: &Connection,
    range: &DayRange,
    scope: OutputScope,
) -> Result<BTreeMap<String, WikiAmounts>, AppError> {
    // Phạm vi trống là cả Thư viện, gồm hồ sơ Dùng chung.
    let (_, story) = scope.parts();
    let filter = params![range.start, range.end, story];
    let mut amounts = BTreeMap::<String, WikiAmounts>::new();
    let mut words = journal.prepare(
        "SELECT day, SUM(added) FROM act_wiki_counts
         WHERE day BETWEEN ?1 AND ?2 AND txn_kind = 'typing' AND (?3 IS NULL OR story_id = ?3)
         GROUP BY day",
    )?;
    let mut rows = words.query(filter)?;
    while let Some(row) = rows.next()? {
        amounts.entry(row.get(0)?).or_default().words = row.get(1)?;
    }
    let mut minutes = journal.prepare(
        "SELECT day, CASE WHEN COUNT(active_ms) = COUNT(*) THEN SUM(active_ms) / 60000.0 END
         FROM act_wiki_day_totals
         WHERE day BETWEEN ?1 AND ?2 AND (?3 IS NULL OR story_id = ?3)
         GROUP BY day",
    )?;
    let mut rows = minutes.query(filter)?;
    while let Some(row) = rows.next()? {
        amounts.entry(row.get(0)?).or_default().minutes = row.get(1)?;
    }
    Ok(amounts)
}

/// Ngày có số nào không, để phân biệt chưa đo với đo một phần. Số 0 không phải là có số, vì phiên chỉ
/// dán chữ cũng để lại dòng phút bằng 0. Phút thiếu căn cứ nghĩa là đã có phiên viết, trừ ở Quyển: phút
/// ở đó luôn trống.
fn has_amount(amounts: &OutputAmounts, scope: OutputScope) -> bool {
    amounts.words.is_some_and(|words| words > 0)
        || amounts.sessions.is_some_and(|sessions| sessions > 0)
        || match amounts.minutes {
            Some(minutes) => minutes > 0.0,
            None => !matches!(scope, OutputScope::Volume(_)),
        }
}

/// Khoảng tắt ghi theo giờ địa phương lúc tắt.
struct Coverage<'a> {
    gaps: &'a [TrackingGap],
}

impl Coverage<'_> {
    /// Độ phủ khi ngày không có số nào. Khoảng ở phạm vi con chỉ làm ngày thiếu một phần.
    fn status(&self, start_ms: i64, local_now: i64) -> OutputDayStatus {
        if start_ms > local_now {
            return OutputDayStatus::Upcoming;
        }
        // Hôm nay chỉ xét phần đã qua.
        let end_ms = (start_ms + DAY_MS).min(local_now);
        let touches = |reach| {
            self.gaps.iter().any(|gap| {
                gap.reach == reach && gap.local_start_ms < end_ms && gap.local_end_ms > start_ms
            })
        };
        if touches(GapReach::Whole) {
            OutputDayStatus::Unmeasured
        } else if touches(GapReach::Part) {
            OutputDayStatus::PartiallyMeasured
        } else {
            OutputDayStatus::Measured
        }
    }
}

/// `minutes` cộng riêng, vì ngày chỉ thiếu phút lúc còn là bản thảo không làm trống tổng.
fn total_amounts(days: &[OutputDay], minutes: Minutes) -> OutputAmounts {
    let measured = || {
        days.iter()
            .filter(|day| {
                matches!(
                    day.status,
                    OutputDayStatus::Measured | OutputDayStatus::PartiallyMeasured
                )
            })
            .map(|day| day.amounts)
    };
    // Tổng của danh sách rỗng là 0, trong khi không ngày nào có đo thì chưa có tổng.
    if measured().next().is_none() {
        return OutputAmounts::default();
    }
    OutputAmounts {
        words: measured().map(|day| day.words).sum(),
        minutes: minutes.value(),
        sessions: measured().map(|day| day.sessions).sum(),
        wiki_words: measured().map(|day| day.wiki_words).sum(),
        wiki_minutes: measured().map(|day| day.wiki_minutes).sum(),
        drafts_untimed: minutes.drafts_untimed,
    }
}
