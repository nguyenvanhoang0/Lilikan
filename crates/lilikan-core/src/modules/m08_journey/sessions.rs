//! Đọc phiên viết N6: phiên đã khép và phiên đang mở, từng bài trong phiên, phiên gần nhất ngoài kỳ.

use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;

use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{DocId, StoryId},
    },
    foundation::n1_vault::storage::DbFile,
};

use super::{
    Journey, OutputScope, optional_uuid_column,
    output::{PLACE_DOCS, WRITTEN_AS_DRAFT, docs_json},
    uuid_column,
};

/// Đích tác giả đã làm trong phiên, đọc từ dấu N6 đã ghi.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionTarget {
    /// ID Doc của đích.
    pub doc_id: DocId,
    /// ID phiên bản nếu có dấu phiên bản đã ghi.
    pub version_id: Option<Uuid>,
    /// Cả Doc và phiên bản đã ghi đều đang có mặt và hoạt động trong kho.
    pub available: bool,
}

/// Phần của một Doc trong phiên. Doc đổi nơi giữa phiên có một mục cho mỗi nơi lúc viết.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionDoc {
    /// ID Doc đã sửa.
    pub doc_id: DocId,
    /// Truyện lúc viết, rỗng khi là bản thảo độc lập.
    pub story_id: Option<StoryId>,
    /// Tiếng thêm từ lượt gõ, cùng cách đếm với Sản lượng.
    pub words: i64,
    /// Mili giây viết, rỗng khi quãng chi tiết không còn đủ hoặc phiên thiếu căn cứ thời lượng.
    pub active_ms: Option<i64>,
}

/// Phiên viết, giữ nguyên ngày, phạm vi và Doc lúc bắt đầu.
#[derive(Debug, PartialEq, Eq)]
pub struct WritingSession {
    /// ID phiên trong bộ ghi N6.
    pub session_id: Uuid,
    /// Ngày địa phương lúc bắt đầu, dạng YYYY-MM-DD.
    pub local_day: String,
    /// Mốc UTC lúc bắt đầu.
    pub started_utc_ms: UtcMs,
    /// Mốc UTC mà bộ ghi dùng khi khép phiên, rỗng khi phiên đang mở.
    pub ended_utc_ms: Option<UtcMs>,
    /// Phiên đang mở: số đọc tới lô cuối bộ ghi đã ghi bền và còn tăng.
    pub open: bool,
    /// N6 ước lượng mốc cuối khi khép lại phiên bị ngắt.
    pub end_estimated: bool,
    /// Mili giây trong phạm vi đang lọc, rỗng khi thiếu căn cứ.
    pub active_ms: Option<i64>,
    /// Mili giây của cả phiên, rỗng khi thiếu căn cứ.
    pub total_active_ms: Option<i64>,
    /// Phạm vi N6 lưu lúc bắt đầu, nếu có.
    pub scope_id: Option<Uuid>,
    /// Doc N6 lưu lúc bắt đầu, nếu có.
    pub doc_id: Option<DocId>,
    /// Các đích Doc/phiên bản đã ghi, gồm cả đích thiếu phiên bản hoặc đã vào Lưu trữ.
    pub targets: Vec<SessionTarget>,
    /// Mọi Doc đã sửa, viết lâu nhất trước; không có thời lượng thì nhiều tiếng nhất trước.
    pub docs: Vec<SessionDoc>,
    /// Số ghi chú còn lưu trong M8.
    pub note_count: i64,
}

/// Phiên viết của một kỳ; kỳ trống thì có phiên gần nhất ở hai phía.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct SessionReport {
    /// Phiên bắt đầu trong kỳ, mới nhất trước.
    pub sessions: Vec<WritingSession>,
    /// Ngày bắt đầu của phiên gần nhất trước kỳ, cùng phạm vi. Chỉ tìm khi kỳ không có phiên.
    pub nearest_before_day: Option<String>,
    /// Ngày bắt đầu của phiên gần nhất sau kỳ, cùng phạm vi. Chỉ tìm khi kỳ không có phiên.
    pub nearest_after_day: Option<String>,
}

/// Điều kiện phiên `s` có sửa bài trong phạm vi; ?4 là ID phạm vi, ?5 là Doc của nơi đọc (xem `OutputPlace`).
/// Phiên nào cũng có một lượt sửa ở nơi bắt đầu, nên nơi đó xét trước, đủ cho cả dòng đếm cũ chưa ghi phạm vi;
/// các nơi khác xét ở dòng đếm.
fn edited_in(scope: OutputScope) -> String {
    // N6 cộng tổng ngày cùng giao dịch với dòng đếm, nên quanh ngày không có tổng của phạm vi thì khỏi dò
    // dòng đếm. Lấy dư hai ngày như Sản lượng; CASE giữ đúng thứ tự xét. Tổng của bản thảo độc lập giữ ID bài ở
    // `scope_id`, nên phiên chỉ viết ở bản thảo nay thuộc Truyện không bị sót.
    let edited = |started: &str, totalled: &str, counted: &str| {
        format!(
            "({started} OR CASE WHEN EXISTS (
                     SELECT 1 FROM act_daily_totals
                     WHERE day BETWEEN date(s.local_day, '-2 days') AND date(s.local_day, '+2 days')
                       AND {totalled})
                 THEN EXISTS (
                     SELECT 1 FROM act_counts AS c WHERE c.session_id = s.session_id AND {counted}) END)"
        )
    };
    match scope {
        OutputScope::All => "1".into(),
        OutputScope::Volume(_) => {
            // Chỉ dòng đếm biết Doc. Quyển không có phiên quanh kỳ, vì đã xong từ lâu hay chưa viết bao giờ,
            // phải dò xa trong nhật ký; Quyết định TL 31/12 nhận tới 400 ms để khỏi thêm chỉ mục.
            format!(
                "(s.doc_id IN {PLACE_DOCS} OR EXISTS (
                     SELECT 1 FROM act_counts
                     WHERE session_id = s.session_id AND doc_id IN {PLACE_DOCS}))"
            )
        }
        OutputScope::Story(_) => {
            let own = "scope_kind = 'story' AND scope_id = ?4";
            format!(
                "({} OR {})",
                edited("s.scope_id = ?4", own, own),
                edited(
                    &format!("(s.scope_id IS NULL AND s.doc_id IN {PLACE_DOCS})"),
                    &format!("scope_kind = 'standalone' AND scope_id IN {PLACE_DOCS}"),
                    &format!("{WRITTEN_AS_DRAFT} AND c.doc_id IN {PLACE_DOCS}"),
                )
            )
        }
        OutputScope::Standalone => edited(
            &format!("(s.scope_id IS NULL AND s.doc_id NOT IN {PLACE_DOCS})"),
            &format!("scope_kind = 'standalone' AND scope_id NOT IN {PLACE_DOCS}"),
            &format!("{WRITTEN_AS_DRAFT} AND c.doc_id NOT IN {PLACE_DOCS}"),
        ),
    }
}

// Phiên của kỳ cho hai câu đọc chi tiết, chưa lọc phạm vi.
const PERIOD_SESSIONS: &str = "SELECT session_id, scope_id FROM act_sessions
     WHERE session_kind = 'writing' AND local_day BETWEEN ?1 AND ?2";

/// Thời lượng đã ghi ở một nơi trong phiên. Doc rỗng khi tác giả chỉ thống kê toàn Thư viện.
struct SpentTime {
    doc: Option<DocId>,
    story: Option<StoryId>,
    active_ms: i64,
}

impl Journey<'_> {
    /// Đọc phiên bắt đầu trong khoảng ngày YYYY-MM-DD gồm cả hai đầu và có sửa bài trong phạm vi, kể cả
    /// phiên đang mở. Không khép phiên, không ghi gì. Quyển lấy theo nơi Doc đang thuộc lúc đọc; bài viết lúc
    /// còn là bản thảo độc lập cũng vậy, tính cho Truyện đang giữ nó.
    ///
    /// Trả `input.invalid` cho ngày sai, `notfound.object` khi không còn Quyển.
    pub fn list_sessions(
        &self,
        from_day: &str,
        through_day: &str,
        scope: OutputScope,
    ) -> Result<SessionReport, AppError> {
        let place_docs = self.output_place(scope)?.docs;
        let mut report = self.vault.read(DbFile::Journal, |conn| {
            super::goals::validate_day(conn, from_day, "from_day")?;
            super::goals::validate_day(conn, through_day, "through_day")?;
            self.read_sessions(conn, (from_day, through_day), scope, &place_docs)
        })?;
        self.read_target_availability(&mut report.sessions)?;
        Ok(report)
    }

    /// Kho chỉ đọc không có bộ ghi: phiên chưa khép ở đó là phiên bị ngắt, đợi lần mở để ghi khép lại.
    pub(super) fn reads_open_sessions(&self) -> bool {
        !self.vault.is_read_only()
    }

    // Tách khỏi lượt mở giao dịch đọc để bộ thử đếm được câu SQL trên cùng kết nối.
    pub(super) fn read_sessions(
        &self,
        conn: &Connection,
        (from_day, through_day): (&str, &str),
        scope: OutputScope,
        place_docs: &[Uuid],
    ) -> Result<SessionReport, AppError> {
        let (kind, id) = scope.parts();
        if matches!(scope, OutputScope::Volume(_)) && place_docs.is_empty() {
            return Ok(SessionReport::default());
        }
        let docs = docs_json(place_docs)?;
        let open = self.reads_open_sessions();
        // ?1, ?2 hai đầu kỳ; ?3, ?4 loại và ID phạm vi; ?5 Doc của nơi đọc; ?6 có đọc phiên chưa khép không.
        let params = params![from_day, through_day, kind, id, docs, open];
        let listed = format!(
            "s.session_kind = 'writing' AND (s.ended_utc_ms IS NOT NULL OR ?6) AND {}",
            edited_in(scope)
        );
        // Tổng của N6 giữ nguyên sau khi dọn quãng. Phiên cũ thiếu hàng và ngày thiếu độ phủ đều trả rỗng.
        // Phần trong phạm vi theo cùng quy tắc với Sản lượng: ngày chưa tách phạm vi tính theo nơi bắt đầu.
        let mut sessions = conn
            .prepare(&format!(
                "SELECT s.session_id, s.local_day, s.started_utc_ms, s.ended_utc_ms,
                        COALESCE(s.end_reason = 'interrupted_estimated', 0), s.scope_id, s.doc_id,
                        (SELECT CASE WHEN COUNT(*) = COUNT(active_ms) THEN SUM(active_ms) END
                         FROM act_session_day_totals WHERE session_id = s.session_id),
                        (SELECT SUM(CASE
                             WHEN p.session_id IS NOT NULL
                             THEN iif(p.scope_kind = ?3 AND (?3 = 'standalone' OR p.scope_id = ?4),
                                      p.active_ms, 0)
                             WHEN ?3 = 'story' THEN iif(s.scope_id = ?4, t.active_ms, 0)
                             ELSE iif(s.scope_id IS NULL AND s.doc_id IS NOT NULL, t.active_ms, 0) END)
                         FROM act_session_day_totals AS t
                         LEFT JOIN act_session_day_scope_totals AS p USING (session_id, day)
                         WHERE t.session_id = s.session_id),
                        (SELECT COUNT(*) FROM journey_session_notes WHERE session_id = s.session_id)
                 FROM act_sessions AS s
                 WHERE s.local_day BETWEEN ?1 AND ?2 AND {listed}
                 ORDER BY s.started_utc_ms DESC, s.session_id"
            ))?
            .query_map(params, decode_session)?
            .collect::<Result<Vec<_>, _>>()?;
        if !sessions.is_empty() {
            let rows: HashMap<_, _> = (0..)
                .zip(&sessions)
                .map(|(i, s)| (s.session_id, i))
                .collect();
            read_docs(conn, (from_day, through_day), &rows, &mut sessions)?;
            let spent = read_spent_time(conn, (from_day, through_day), &rows)?;
            let place_docs = place_docs.iter().copied().collect();
            for (session, spent) in sessions.iter_mut().zip(spent) {
                session.apply_spent_time(&spent, scope, &place_docs);
            }
            // Xem lại lúc đang viết một Quyển đã xong không phải dò cả phần nhật ký về sau.
            return Ok(SessionReport {
                sessions,
                ..SessionReport::default()
            });
        }
        let nearest = |side: &str| -> Result<Option<String>, AppError> {
            Ok(conn
                .prepare(&format!(
                    "SELECT s.local_day FROM act_sessions AS s
                     WHERE {listed} AND s.local_day {side} LIMIT 1"
                ))?
                .query_row(params, |row| row.get(0))
                .optional()?)
        };
        Ok(SessionReport {
            sessions,
            nearest_before_day: nearest("< ?1 ORDER BY s.local_day DESC")?,
            nearest_after_day: nearest("> ?2 ORDER BY s.local_day")?,
        })
    }

    fn read_target_availability(&self, sessions: &mut [WritingSession]) -> Result<(), AppError> {
        if !sessions
            .iter()
            .flat_map(|session| &session.targets)
            .any(|target| target.version_id.is_some())
        {
            return Ok(());
        }
        self.vault.read(DbFile::Workspace, |conn| {
            // Dấu N6 vẫn nhận diện được đích khi bản văn hoặc phiên bản không còn hiện.
            let mut available = conn.prepare(
                "SELECT 1 FROM doc_versions AS v
                 JOIN objects AS version ON version.object_id = v.version_id
                 JOIN objects AS doc ON doc.object_id = v.doc_id
                 WHERE v.version_id = ?1 AND v.doc_id = ?2
                   AND version.lifecycle = 'active' AND version.presence = 'present'
                   AND doc.lifecycle = 'active' AND doc.presence = 'present'",
            )?;
            for target in sessions.iter_mut().flat_map(|session| &mut session.targets) {
                if let Some(version_id) = target.version_id {
                    target.available = available
                        .exists(params![version_id.as_bytes(), target.doc_id.to_bytes()])?;
                }
            }
            Ok(())
        })
    }
}

impl WritingSession {
    /// Điền thời lượng từ quãng chi tiết và xếp lại các bài. Quãng chỉ dùng được khi cộng lại đúng tổng
    /// của phiên: hết hạn giữ, kể cả mới dọn một ngày, thì thiếu; phiên bị ngắt không có tổng để so.
    fn apply_spent_time(
        &mut self,
        spent: &[SpentTime],
        scope: OutputScope,
        place_docs: &HashSet<Uuid>,
    ) {
        let sum = |keep: &dyn Fn(&SpentTime) -> bool| -> i64 {
            spent
                .iter()
                .filter(|part| keep(part))
                .map(|part| part.active_ms)
                .sum()
        };
        let all = sum(&|_| true);
        if self.open {
            self.total_active_ms = Some(all);
        }
        let complete = self.total_active_ms == Some(all);
        for doc in &mut self.docs {
            doc.active_ms = complete
                .then(|| sum(&|part| part.doc == Some(doc.doc_id) && part.story == doc.story_id));
        }
        self.docs
            .sort_unstable_by_key(|doc| (Reverse((doc.active_ms, doc.words)), doc.doc_id));
        let in_place = |doc: DocId| place_docs.contains(&doc.0);
        // Phần viết lúc còn là bản thảo độc lập ở bài nay thuộc Truyện, chỉ biết khi còn đủ quãng.
        let moved =
            complete.then(|| sum(&|part| part.story.is_none() && part.doc.is_some_and(in_place)));
        self.active_ms = match scope {
            OutputScope::All => self.total_active_ms,
            OutputScope::Volume(_) => complete.then(|| sum(&|part| part.doc.is_some_and(in_place))),
            OutputScope::Story(story) if self.open => {
                Some(sum(&|part| part.story == Some(story)) + moved.unwrap_or_default())
            }
            OutputScope::Standalone if self.open => Some(sum(&|part| {
                part.story.is_none() && part.doc.is_some_and(|doc| !in_place(doc))
            })),
            OutputScope::Story(_) => self.total_active_ms.and(self.active_ms).and_then(|own| {
                let has_moved = self
                    .docs
                    .iter()
                    .any(|doc| doc.story_id.is_none() && in_place(doc.doc_id));
                match moved {
                    Some(moved) => Some(own + moved),
                    // Giữ số của Truyện khi có; chỉ viết ở bản thảo mà hết quãng thì trống, không ghi 0.
                    None => (own > 0 || !has_moved).then_some(own),
                }
            }),
            OutputScope::Standalone => self
                .total_active_ms
                .and(self.active_ms)
                .map(|all| all - moved.unwrap_or_default()),
        };
    }
}

fn decode_session(row: &Row<'_>) -> rusqlite::Result<WritingSession> {
    let ended_utc_ms: Option<UtcMs> = row.get(3)?;
    Ok(WritingSession {
        session_id: uuid_column(row, 0)?,
        local_day: row.get(1)?,
        started_utc_ms: row.get(2)?,
        ended_utc_ms,
        open: ended_utc_ms.is_none(),
        end_estimated: row.get(4)?,
        scope_id: optional_uuid_column(row, 5)?,
        doc_id: optional_uuid_column(row, 6)?.map(DocId),
        total_active_ms: row.get(7)?,
        active_ms: row.get(8)?,
        targets: Vec::new(),
        docs: Vec::new(),
        note_count: row.get(9)?,
    })
}

/// Đọc đích và số tiếng từng Doc của mọi phiên trong kỳ bằng một câu; `rows` là vị trí của phiên cần lấy.
fn read_docs(
    conn: &Connection,
    (from_day, through_day): (&str, &str),
    rows: &HashMap<Uuid, usize>,
    sessions: &mut [WritingSession],
) -> Result<(), AppError> {
    // Dòng cũ để trống scope_kind lấy phạm vi của phiên, như ghi chú của migration nen/0002.
    let mut stmt = conn.prepare(&format!(
        "SELECT c.session_id, c.doc_id, c.version_id,
                CASE WHEN c.scope_kind IS NULL THEN s.scope_id
                     WHEN c.scope_kind = 'story' THEN c.scope_id END AS story_id,
                SUM(iif(c.txn_kind = 'typing', c.added, 0))
         FROM ({PERIOD_SESSIONS}) AS s CROSS JOIN act_counts AS c USING (session_id)
         WHERE c.doc_id IS NOT NULL
         GROUP BY c.session_id, c.doc_id, c.version_id, story_id
         ORDER BY c.session_id, c.doc_id, c.version_id, story_id"
    ))?;
    let mut found = stmt.query(params![from_day, through_day])?;
    while let Some(row) = found.next()? {
        let Some(session) = rows
            .get(&uuid_column(row, 0)?)
            .and_then(|&index| sessions.get_mut(index))
        else {
            continue;
        };
        let doc_id = DocId(uuid_column(row, 1)?);
        let version_id = optional_uuid_column(row, 2)?;
        let story_id = optional_uuid_column(row, 3)?.map(StoryId);
        session.add_edits(doc_id, version_id, story_id, row.get(4)?);
    }
    for session in sessions {
        // Phiên cũ không có dòng đếm vẫn còn nơi bắt đầu.
        if session.targets.is_empty()
            && let Some(doc_id) = session.doc_id
        {
            session.add_edits(doc_id, None, session.scope_id.map(StoryId), 0);
        }
    }
    Ok(())
}

impl WritingSession {
    fn add_edits(
        &mut self,
        doc_id: DocId,
        version_id: Option<Uuid>,
        story_id: Option<StoryId>,
        words: i64,
    ) {
        if !self
            .targets
            .iter()
            .any(|target| target.doc_id == doc_id && target.version_id == version_id)
        {
            self.targets.push(SessionTarget {
                doc_id,
                version_id,
                available: false,
            });
        }
        match self
            .docs
            .iter_mut()
            .find(|doc| doc.doc_id == doc_id && doc.story_id == story_id)
        {
            Some(doc) => doc.words += words,
            None => self.docs.push(SessionDoc {
                doc_id,
                story_id,
                words,
                active_ms: None,
            }),
        }
    }
}

/// Đọc quãng còn giữ của mọi phiên trong kỳ bằng một câu, mỗi phiên của `rows` một danh sách.
fn read_spent_time(
    conn: &Connection,
    (from_day, through_day): (&str, &str),
    rows: &HashMap<Uuid, usize>,
) -> Result<Vec<Vec<SpentTime>>, AppError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT p.session_id, p.doc_id, p.scope_id, SUM(p.measured_ms)
         FROM ({PERIOD_SESSIONS}) AS s CROSS JOIN act_spans AS p USING (session_id)
         GROUP BY p.session_id, p.doc_id, p.scope_id"
    ))?;
    let mut spent: Vec<_> = rows.iter().map(|_| Vec::new()).collect();
    let mut found = stmt.query(params![from_day, through_day])?;
    while let Some(row) = found.next()? {
        if let Some(parts) = rows
            .get(&uuid_column(row, 0)?)
            .and_then(|&index| spent.get_mut(index))
        {
            parts.push(SpentTime {
                doc: optional_uuid_column(row, 1)?.map(DocId),
                story: optional_uuid_column(row, 2)?.map(StoryId),
                active_ms: row.get(3)?,
            });
        }
    }
    Ok(spent)
}
