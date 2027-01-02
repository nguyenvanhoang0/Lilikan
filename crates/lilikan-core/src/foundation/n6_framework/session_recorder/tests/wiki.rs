//! Nghiệm thu P-C32: chữ và thời lượng ở hồ sơ Wiki ghi vào bảng riêng, qua giao dịch thật của N6.
use super::*;

const FIRST: &str = "2026-01-01";
const SECOND: &str = "2026-01-02";
const STORY: StoryId = StoryId(Uuid::from_u128(1));

type Total = (String, Vec<u8>, Option<i64>);

fn wiki(doc: DocId, story: Option<StoryId>) -> Edit {
    Edit {
        place: EditPlace::Wiki(story),
        ..typing(doc, Scope::All)
    }
}

fn chapter(doc: DocId) -> Edit {
    typing(doc, Scope::Story(STORY))
}

fn finish(recorder: &mut SessionRecorder<'_>) {
    recorder.close(SessionBoundary::Closed);
    recorder.flush().unwrap();
}

fn rows<T: rusqlite::types::FromSql>(j: &Journal, sql: &str) -> Vec<(String, Vec<u8>, T)> {
    j.vault
        .as_ref()
        .unwrap()
        .read(DbFile::Journal, |db| {
            let mut query = db.prepare(sql)?;
            Ok(query
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap()
}

fn totals(j: &Journal) -> Vec<Total> {
    rows(
        j,
        "SELECT day, story_id, active_ms FROM act_wiki_day_totals ORDER BY day, story_id",
    )
}

fn words(j: &Journal) -> Vec<(String, Vec<u8>, i64)> {
    rows(
        j,
        "SELECT day, story_id, SUM(added) FROM act_wiki_counts GROUP BY day, story_id",
    )
}

fn row<T>(day: &str, story: Option<StoryId>, value: T) -> (String, Vec<u8>, T) {
    let id = story.map_or(Vec::new(), |story| story.to_bytes().to_vec());
    (day.into(), id, value)
}

fn count(j: &Journal, table: &str) -> i64 {
    j.scalar(&format!("SELECT count(*) FROM {table}"))
}

#[test]
fn chapter_time_stops_when_the_profile_takes_over() {
    // Ca 2: Chương giây 0, hồ sơ giây 10 và 20, Chương giây 30, không có tín hiệu đổi Doc.
    let j = Journal::new();
    let mut r = j.recorder();
    let (text, profile) = (DocId::new(), DocId::new());
    r.record_edit(at(LOCAL_MIDNIGHT), chapter(text));
    for second in [10, 20] {
        r.record_edit(
            at(LOCAL_MIDNIGHT + second * 1_000),
            wiki(profile, Some(STORY)),
        );
    }
    r.record_edit(at(LOCAL_MIDNIGHT + 30_000), chapter(text));
    finish(&mut r);
    assert_eq!(totals(&j), [row(SECOND, Some(STORY), Some(10_000))]);
    assert_eq!(count(&j, "act_spans"), 0);
    assert_eq!(
        j.scalar::<i64>("SELECT sum(active_ms) FROM act_session_day_totals"),
        0
    );
}

#[test]
fn profile_time_stops_when_the_chapter_takes_over() {
    // Ca 2, chiều ngược lại: hai lượt ở hồ sơ có một lượt ở Chương xen giữa.
    let j = Journal::new();
    let mut r = j.recorder();
    let (text, profile) = (DocId::new(), DocId::new());
    for (second, edit) in [
        (0, wiki(profile, Some(STORY))),
        (10, chapter(text)),
        (20, chapter(text)),
        (30, wiki(profile, Some(STORY))),
    ] {
        r.record_edit(at(LOCAL_MIDNIGHT + second * 1_000), edit);
    }
    finish(&mut r);
    assert_eq!(totals(&j), [row(SECOND, Some(STORY), Some(0))]);
    assert_eq!(
        j.scalar::<i64>("SELECT sum(active_ms) FROM act_session_day_totals"),
        10_000
    );
}

#[test]
fn only_close_edits_of_the_same_profile_are_measured() {
    // Bất biến 2: hai hồ sơ xen nhau, đổi Doc, đổi múi giờ, nghỉ quá hạn và dán đều không thành cặp.
    let j = Journal::new();
    let mut r = j.recorder();
    let (a, b) = (DocId::new(), DocId::new());
    let second = |n: i64| at(LOCAL_MIDNIGHT + n * 1_000);
    r.record_edit(second(0), wiki(a, Some(STORY)));
    r.record_edit(second(1), wiki(b, Some(STORY)));
    r.record_edit(second(2), wiki(a, Some(STORY)));
    r.observe_doc_change(second(3));
    r.record_edit(second(4), wiki(a, Some(STORY)));
    r.record_edit(second(185), wiki(a, Some(STORY)));
    let paste = Edit {
        kind: TransactionKind::Paste,
        ..wiki(a, Some(STORY))
    };
    r.record_edit(second(186), paste);
    r.record_edit(second(187), wiki(a, Some(STORY)));
    // Múi giờ đổi rồi đổi về giữa hai lượt gõ, độ lệch hai đầu vẫn bằng nhau.
    r.tick(Observation {
        tz_offset_min: OFFSET_MIN - 60,
        ..second(188)
    });
    r.tick(second(189));
    r.record_edit(second(190), wiki(a, Some(STORY)));
    r.record_edit(second(250), wiki(a, Some(STORY)));
    finish(&mut r);
    assert_eq!(totals(&j), [row(SECOND, Some(STORY), Some(60_000))]);
}

#[test]
fn profile_only_writing_leaves_every_text_table_empty() {
    // Ca 3 và Bất biến 1: chỉ viết ở hồ sơ thì không có phiên viết, không thêm hàng vào bảng cũ.
    let j = Journal::new();
    let mut r = j.recorder();
    let profile = DocId::new();
    for minute in 0..=5 {
        let edit = wiki(profile, Some(STORY));
        assert_eq!(
            r.record_edit(at(LOCAL_MIDNIGHT + minute * MINUTE_MS), edit),
            None
        );
    }
    finish(&mut r);
    for table in [
        "act_counts",
        "act_spans",
        "act_daily_totals",
        "act_session_day_totals",
        "act_session_day_scope_totals",
        "act_sessions WHERE session_kind = 'writing'",
    ] {
        assert_eq!(count(&j, table), 0, "{table}");
    }
    assert_eq!(words(&j), [row(SECOND, Some(STORY), 6)]);
    assert_eq!(totals(&j), [row(SECOND, Some(STORY), Some(5 * MINUTE_MS))]);
}

#[test]
fn midnight_splits_profile_words_and_time() {
    // Ca 6: một cặp gõ vắt qua 0 giờ chia đúng hai ngày; hồ sơ Dùng chung có hàng riêng.
    let j = Journal::new();
    let mut r = j.recorder();
    let (own, shared) = (DocId::new(), DocId::new());
    r.record_edit(at(LOCAL_MIDNIGHT - 20_000), wiki(own, Some(STORY)));
    r.record_edit(at(LOCAL_MIDNIGHT + 10_000), wiki(own, Some(STORY)));
    r.record_edit(at(LOCAL_MIDNIGHT + 20_000), wiki(shared, None));
    r.record_edit(at(LOCAL_MIDNIGHT + 25_000), wiki(shared, None));
    finish(&mut r);
    assert_eq!(
        words(&j),
        [
            row(FIRST, Some(STORY), 1),
            row(SECOND, None, 2),
            row(SECOND, Some(STORY), 1),
        ]
    );
    assert_eq!(
        totals(&j),
        [
            row(FIRST, Some(STORY), Some(20_000)),
            row(SECOND, None, Some(5_000)),
            row(SECOND, Some(STORY), Some(10_000)),
        ]
    );
}

#[test]
fn interruption_keeps_words_and_marks_time_unknown() {
    // Ca 8: dừng ngang khi phiên sử dụng còn mở. Lượt mở sau nữa không đổi gì.
    let mut j = Journal::new();
    {
        let mut r = j.recorder();
        for (delta, story) in [(-1_000, Some(STORY)), (1_000, None), (2_000, None)] {
            r.record_edit(at(LOCAL_MIDNIGHT + delta), wiki(DocId::new(), story));
            r.flush().unwrap();
        }
        assert_eq!(totals(&j), []);
    }
    for _ in 0..2 {
        drop(j.vault.take());
        j.vault = Some(Vault::open(&j.path).unwrap());
        drop(j.recorder());
        assert_eq!(
            words(&j),
            [row(FIRST, Some(STORY), 1), row(SECOND, None, 2)]
        );
        assert_eq!(
            totals(&j),
            [row(FIRST, Some(STORY), None), row(SECOND, None, None)]
        );
        // Mốc khép ước lượng xét cả ngày của chữ ở hồ sơ.
        assert_eq!(
            j.scalar::<i64>("SELECT ended_utc_ms FROM act_sessions"),
            LOCAL_MIDNIGHT
        );
    }
}

#[test]
fn a_failed_batch_is_written_once() {
    // Ca 9: lô lỗi rồi thử lại, và lô đã ghi nhưng nơi gọi không nhận được xác nhận.
    let j = Journal::new();
    let mut r = j.recorder();
    let profile = DocId::new();
    r.record_edit(at(LOCAL_MIDNIGHT), wiki(profile, Some(STORY)));
    j.execute(
        "CREATE TRIGGER reject_wiki BEFORE INSERT ON act_wiki_counts
         BEGIN SELECT RAISE(ABORT, 'fixture failure'); END;",
    );
    r.flush().unwrap_err();
    assert_eq!(count(&j, "act_sessions"), 0);
    j.execute("DROP TRIGGER reject_wiki");
    r.record_edit(at(LOCAL_MIDNIGHT + 5_000), wiki(profile, Some(STORY)));
    r.close(SessionBoundary::Closed);
    storage::write_batch(r.vault, r.retry.as_ref().unwrap()).unwrap();
    storage::write_batch(r.vault, &r.pending).unwrap();
    r.flush().unwrap();
    assert_eq!(words(&j), [row(SECOND, Some(STORY), 2)]);
    assert_eq!(totals(&j), [row(SECOND, Some(STORY), Some(5_000))]);
}

#[test]
fn profile_work_does_not_split_the_writing_session() {
    // Ca 12: Chương 40 phút, hồ sơ một giờ, Chương 10 phút. Ngắt ngay sau hồ sơ thì phiên viết vẫn
    // kết thúc ở lượt sửa Chương cuối.
    for back_to_chapter in [true, false] {
        let j = Journal::new();
        let mut r = j.recorder();
        let (text, profile) = (DocId::new(), DocId::new());
        let mut write = |minutes: std::ops::RangeInclusive<i64>, in_profile| {
            for minute in minutes {
                let edit = if in_profile {
                    wiki(profile, Some(STORY))
                } else {
                    chapter(text)
                };
                r.record_edit(at(LOCAL_MIDNIGHT + minute * MINUTE_MS), edit);
            }
        };
        write(0..=40, false);
        write(41..=101, true);
        if back_to_chapter {
            write(102..=112, false);
        }
        finish(&mut r);
        let (active, end) = if back_to_chapter { (50, 112) } else { (40, 40) };
        assert_eq!(
            session_day_totals::totals(&j)
                .into_iter()
                .map(|(_, day, active)| (day, active))
                .collect::<Vec<_>>(),
            [(SECOND.to_owned(), Some(active * MINUTE_MS))]
        );
        assert_eq!(
            j.scalar::<i64>("SELECT ended_utc_ms FROM act_sessions WHERE session_kind = 'writing'"),
            LOCAL_MIDNIGHT + end * MINUTE_MS
        );
        assert_eq!(totals(&j), [row(SECOND, Some(STORY), Some(HOUR_MS))]);
    }
}
