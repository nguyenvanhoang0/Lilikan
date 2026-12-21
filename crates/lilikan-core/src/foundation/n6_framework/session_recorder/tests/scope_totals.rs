//! Nghiệm thu P-C20 qua giao dịch thật của N6.
use super::*;

type Part = (String, String, Vec<u8>, Option<i64>);
const FIRST: &str = "2026-01-01";
const SECOND: &str = "2026-01-02";

fn parts(j: &Journal) -> Vec<Part> {
    j.vault
        .as_ref()
        .unwrap()
        .read(DbFile::Journal, |db| {
            let mut query = db.prepare(
                "SELECT day, scope_kind, scope_id, active_ms
             FROM act_session_day_scope_totals ORDER BY day, scope_id",
            )?;
            Ok(query
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap()
}

fn check(j: &Journal, expected: &[Part], daily: &[(&str, Option<i64>)]) {
    assert_eq!(
        j.scalar::<i64>("SELECT count(*) FROM act_sessions WHERE session_kind='writing'"),
        1
    );
    let totals = session_day_totals::totals(j);
    assert_eq!(totals.len(), daily.len());
    for ((_, day, total), (expected_day, expected_total)) in totals.iter().zip(daily) {
        assert_eq!(day, expected_day);
        assert_eq!(total, expected_total);
    }
    assert_eq!(parts(j), expected);
    let matching_days = j.scalar::<i64>(
        "SELECT count(*) FROM (
           SELECT d.session_id, d.day FROM act_session_day_totals d
           JOIN act_sessions USING (session_id)
           JOIN act_session_day_scope_totals s USING (session_id, day)
           WHERE session_kind = 'writing'
           GROUP BY d.session_id, d.day
           HAVING sum(s.active_ms) IS d.active_ms
         )",
    );
    assert_eq!(matching_days, daily.len() as i64);
}

fn story(n: u8) -> Scope {
    Scope::Story(StoryId::from_bytes([n; 16]))
}

fn row(day: &str, n: u8, ms: Option<i64>) -> Part {
    (day.into(), "story".into(), vec![n; 16], ms)
}

fn write(r: &mut SessionRecorder<'_>, start: i64, minutes: i64, scope: Scope) {
    let doc = match scope {
        Scope::Standalone(id) => id,
        _ => DocId::new(),
    };
    r.observe_doc_change(at(start));
    for i in 0..=minutes {
        r.record_edit(at(start + i * MINUTE_MS), typing(doc, scope));
    }
}

fn pair(r: &mut SessionRecorder<'_>) {
    write(r, LOCAL_MIDNIGHT, 20, story(1));
    write(r, LOCAL_MIDNIGHT + 20 * MINUTE_MS, 10, story(2));
}

fn finish(r: &mut SessionRecorder<'_>) {
    r.close(SessionBoundary::Closed);
    r.flush().unwrap();
}

fn assert_pair(j: &Journal) {
    check(
        j,
        &[
            row(SECOND, 1, Some(20 * MINUTE_MS)),
            row(SECOND, 2, Some(10 * MINUTE_MS)),
        ],
        &[(SECOND, Some(30 * MINUTE_MS))],
    );
}

#[test]
fn two_stories_share_one_session() {
    // Nghiệm thu P-C20 ca 1.
    let j = Journal::new();
    let mut r = j.recorder();
    pair(&mut r);
    finish(&mut r);
    assert_pair(&j);
}

#[test]
fn one_story_matches_day() {
    // Nghiệm thu P-C20 ca 2.
    let j = Journal::new();
    let mut r = j.recorder();
    write(&mut r, LOCAL_MIDNIGHT, 1, story(1));
    finish(&mut r);
    check(
        &j,
        &[row(SECOND, 1, Some(MINUTE_MS))],
        &[(SECOND, Some(MINUTE_MS))],
    );
}

#[test]
fn midnight_then_switch() {
    // Nghiệm thu P-C20 ca 3.
    let j = Journal::new();
    let mut r = j.recorder();
    write(&mut r, LOCAL_MIDNIGHT - 10 * MINUTE_MS, 15, story(1));
    write(&mut r, LOCAL_MIDNIGHT + 5 * MINUTE_MS, 15, story(2));
    finish(&mut r);
    check(
        &j,
        &[
            row(FIRST, 1, Some(10 * MINUTE_MS)),
            row(SECOND, 1, Some(5 * MINUTE_MS)),
            row(SECOND, 2, Some(15 * MINUTE_MS)),
        ],
        &[
            (FIRST, Some(10 * MINUTE_MS)),
            (SECOND, Some(20 * MINUTE_MS)),
        ],
    );
}

#[test]
fn midnight_keeps_odd_monotonic_remainder() {
    // Nghiệm thu P-C20 ca 3, đồng hồ lịch chỉ đi 1.000 ms.
    let j = Journal::new();
    let mut r = j.recorder();
    let doc = DocId::new();
    r.record_edit(at(LOCAL_MIDNIGHT - 500), typing(doc, story(1)));
    let mut end = at(LOCAL_MIDNIGHT + 500);
    end.monotonic_ms += 1;
    r.record_edit(end, typing(doc, story(1)));
    finish(&mut r);
    check(
        &j,
        &[row(FIRST, 1, Some(500)), row(SECOND, 1, Some(501))],
        &[(FIRST, Some(500)), (SECOND, Some(501))],
    );
}

#[test]
fn measured_zero_uses_initial_scope() {
    // Nghiệm thu P-C20 ngày không có cặp tích cực.
    let j = Journal::new();
    let mut r = j.recorder();
    write(&mut r, LOCAL_MIDNIGHT, 0, story(1));
    finish(&mut r);
    check(&j, &[row(SECOND, 1, Some(0))], &[(SECOND, Some(0))]);
}

fn assert_interrupted(j: &Journal) {
    assert_eq!(
        j.scalar::<String>("SELECT end_reason FROM act_sessions WHERE session_kind='writing'"),
        "interrupted_estimated"
    );
    check(
        j,
        &[row(SECOND, 1, None), row(SECOND, 2, None)],
        &[(SECOND, None)],
    );
}

#[test]
fn interrupted_scopes_are_unknown() {
    // Nghiệm thu P-C20 ca 4.
    let j = Journal::new();
    {
        let mut r = j.recorder();
        pair(&mut r);
        r.flush().unwrap();
    }
    let _recovered = j.recorder();
    assert_interrupted(&j);
}

#[test]
fn standalone_then_story() {
    // Nghiệm thu P-C20 ca 5.
    let j = Journal::new();
    let mut r = j.recorder();
    write(
        &mut r,
        LOCAL_MIDNIGHT,
        1,
        Scope::Standalone(DocId::from_bytes([3; 16])),
    );
    write(&mut r, LOCAL_MIDNIGHT + MINUTE_MS, 1, story(1));
    finish(&mut r);
    check(
        &j,
        &[
            row(SECOND, 1, Some(MINUTE_MS)),
            (
                SECOND.into(),
                "standalone".into(),
                vec![3; 16],
                Some(MINUTE_MS),
            ),
        ],
        &[(SECOND, Some(2 * MINUTE_MS))],
    );
}

#[test]
fn library_has_empty_id() {
    // Nghiệm thu P-C20 ca 6.
    let j = Journal::new();
    let mut r = j.recorder();
    write(&mut r, LOCAL_MIDNIGHT, 1, Scope::All);
    finish(&mut r);
    check(
        &j,
        &[(SECOND.into(), "all".into(), vec![], Some(MINUTE_MS))],
        &[(SECOND, Some(MINUTE_MS))],
    );
}

#[test]
fn pruning_keeps_parts() {
    // Nghiệm thu P-C20 ca 7.
    let j = Journal::new();
    let mut r = j.recorder();
    pair(&mut r);
    finish(&mut r);
    let before = parts(&j);
    assert_eq!(
        r.prune_spans(at(1_780_185_600_000), SpanRetention::ThreeMonths)
            .unwrap(),
        2
    );
    assert_eq!(j.scalar::<i64>("SELECT count(*) FROM act_spans"), 0);
    assert_eq!(parts(&j), before);
    assert_pair(&j);
}

#[test]
fn stale_close_after_recovery() {
    // Nghiệm thu P-C20 ca 8.
    let j = Journal::new();
    let mut r = j.recorder();
    pair(&mut r);
    r.flush().unwrap();
    write(&mut r, LOCAL_MIDNIGHT + 30 * MINUTE_MS, 1, story(3));
    r.close(SessionBoundary::Closed);
    let _recovered = j.recorder();
    let before = parts(&j);
    let daily = session_day_totals::totals(&j);
    r.flush().unwrap();
    assert_eq!(session_day_totals::totals(&j), daily);
    assert_eq!(parts(&j), before);
    assert_interrupted(&j);
}

#[test]
fn recovery_uses_each_days_spans() {
    // Nghiệm thu P-C20 ca 4, mỗi ngày chạm một Truyện.
    let j = Journal::new();
    {
        let mut r = j.recorder();
        write(&mut r, LOCAL_MIDNIGHT - 2 * MINUTE_MS, 1, story(1));
        write(&mut r, LOCAL_MIDNIGHT, 1, story(2));
        r.flush().unwrap();
    }
    let _recovered = j.recorder();
    check(
        &j,
        &[row(FIRST, 1, None), row(SECOND, 2, None)],
        &[(FIRST, None), (SECOND, None)],
    );
}

#[test]
fn recovery_without_span_uses_session_scope() {
    // Nghiệm thu P-C20 ca 4, ngày sau chỉ có dòng đếm.
    let j = Journal::new();
    {
        let mut r = j.recorder();
        write(&mut r, LOCAL_MIDNIGHT - 2 * MINUTE_MS, 1, story(1));
        write(&mut r, LOCAL_MIDNIGHT, 0, story(2));
        r.flush().unwrap();
    }
    let _recovered = j.recorder();
    check(
        &j,
        &[row(FIRST, 1, None), row(SECOND, 1, None)],
        &[(FIRST, None), (SECOND, None)],
    );
}

#[test]
fn second_insert_failure_rolls_back_close() {
    // Nghiệm thu P-C20 lỗi sau khi đã ghi hàng phạm vi thứ nhất.
    let j = Journal::new();
    let mut r = j.recorder();
    pair(&mut r);
    r.flush().unwrap();
    j.execute(
        "CREATE TRIGGER reject_second BEFORE INSERT ON act_session_day_scope_totals
         WHEN (SELECT count(*) FROM act_session_day_scope_totals)=1
         AND EXISTS(SELECT 1 FROM act_session_day_totals WHERE session_id=NEW.session_id)
         AND EXISTS(SELECT 1 FROM act_sessions WHERE session_id=NEW.session_id AND ended_utc_ms IS NOT NULL)
         BEGIN SELECT RAISE(ABORT,'second scope'); END;",
    );
    r.close(SessionBoundary::Closed);
    assert!(
        r.flush()
            .unwrap_err()
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("second scope"))
    );
    assert_eq!(
        j.scalar::<i64>(
            "SELECT count(*) FROM act_sessions
             WHERE session_kind='writing' AND ended_utc_ms IS NULL AND end_reason IS NULL",
        ),
        1
    );
    assert_eq!(
        j.scalar::<i64>("SELECT count(*) FROM act_session_day_totals"),
        0
    );
    assert!(parts(&j).is_empty());
    j.execute("DROP TRIGGER reject_second");
    r.flush().unwrap();
    assert_pair(&j);
}

#[test]
fn migration_preserves_legacy_session() {
    // Nghiệm thu P-C20 dựng kho ngay trước 0005 và mở lại qua Vault.
    let mut j = Journal::new();
    j.execute("DROP TABLE act_session_day_scope_totals;
         DELETE FROM schema_migrations WHERE owner='nen' AND seq=5;
         INSERT INTO act_sessions(session_id,session_kind,source_code,started_utc_ms,ended_utc_ms,local_day,tz_offset_min,rule_version,scope_id,doc_id)
         VALUES(zeroblob(16),'writing','auto',0,1000,'1970-01-01',0,1,zeroblob(16),randomblob(16));
         INSERT INTO act_session_day_totals VALUES(zeroblob(16),'1970-01-01',1000);");
    drop(j.vault.take());
    j.vault = Some(Vault::open(&j.path).unwrap());
    assert_eq!(
        j.scalar::<i64>("SELECT count(*) FROM schema_migrations WHERE owner='nen' AND seq=5"),
        1
    );
    assert_eq!(
        j.scalar::<i64>(
            "SELECT active_ms FROM act_session_day_totals JOIN act_sessions USING(session_id)
             WHERE scope_id=zeroblob(16) AND ended_utc_ms=1000 AND day='1970-01-01'",
        ),
        1000
    );
    assert!(parts(&j).is_empty());
}
