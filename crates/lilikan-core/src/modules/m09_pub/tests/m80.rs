use super::*;
use commands::{PubRecord, pub_record_add};
use serde_json::Value;

const H: i64 = 3_600_000;
fn setup() -> (Fixture, PublicationScope<'static>, PublishedRevision) {
    let f = Fixture::new();
    let t = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let (ch, r) = f.chapter();
    let s = f.scope(ch, t, "vi");
    (f, s, r)
}

pub(super) fn add(
    f: &Fixture,
    s: PublicationScope<'_>,
    id: u128,
    time: i64,
    offset: i32,
    now: i64,
    r: Option<PublishedRevision>,
) -> Result<Uuid, AppError> {
    let revisions = r
        .into_iter()
        .map(|r| json!({"doc_id": r.doc_id, "revision_id": r.revision_id}))
        .collect::<Vec<_>>();
    let req = json!({
        "op_id": Uuid::from_u128(id),
        "context_id": s.context_id,
        "chapter_id": s.chapter_id,
        "language_tag": s.language_tag,
        "target_id": s.target_id,
        "published_utc_ms": time,
        "tz_offset_min": offset,
        "revisions": revisions
    });
    pub_record_add(&f.vault, serde_json::from_value(req).unwrap(), now)
        .map(|res| res.publication_id)
}
fn marker(f: &Fixture, s: PublicationScope<'_>) -> (Option<Uuid>, i64) {
    f.vault
        .read(DbFile::Workspace, |db| {
            let m = current_progress(db, s.context_id, s.chapter_id, s.language_tag)?
                .into_iter()
                .find(|m| m.stage_code == "published")
                .unwrap();
            Ok((m.revision_id, m.confirmed_utc_ms))
        })
        .unwrap()
}
fn pair(a: u128, b: u128, t1: i64, t2: i64, now: i64, switch: bool) {
    let (f, s, r) = setup();
    let next = f.save(r.doc_id, "v2");
    confirm_readiness(&f.vault, s, next, 8).unwrap();
    let first = add(&f, s, a, t1, 0, 48 * H, Some(r)).unwrap();
    let mut dest = s;
    if switch {
        dest.target_id = create_target(&f.vault, f.story_id, "B", 10).unwrap();
        set_default_target(&f.vault, dest.target_id).unwrap();
    }
    let second = add(&f, dest, b, t2, 0, now, Some(next)).unwrap();
    if !switch {
        assert_eq!(f.publication_ids(s), [second, first]);
        assert!(f.summary(s.target_id, "vi").pending_updates.is_empty());
    }
    assert_eq!(marker(&f, s), (Some(next.revision_id), now));
    let row = rows(&f.vault, dest).remove(0);
    assert_eq!(row["recorded_utc_ms"], now.max(48 * H + 1));
}
fn rows(v: &Vault, s: PublicationScope<'_>) -> Vec<Value> {
    list_publications(v, s)
        .unwrap()
        .into_iter()
        .map(|p| json!(PubRecord::from(p)))
        .collect()
}
// Nghiệm thu P-M80, ca 1: hai thứ tự ID.
#[test]
fn both_id_orders() {
    for (a, b) in [(2, 1), (1, 2)] {
        pair(a, b, 36 * H, 36 * H, 49 * H, false)
    }
}
// Nghiệm thu P-M80, ca 2.
#[test]
fn earlier_hour() {
    pair(2, 1, 15 * H, 12 * H, 49 * H, false)
}
// Nghiệm thu P-M80, ca 4.
#[test]
fn backward() {
    pair(2, 1, 12 * H, 12 * H, 47 * H, false)
}
#[test]
fn same_tick() {
    pair(2, 1, 12 * H, 12 * H, 48 * H, false)
}
// Nghiệm thu P-M80, ca 14: đọc mốc N2 thật sau đổi đích.
#[test]
fn across_targets() {
    pair(2, 1, 12 * H, 12 * H, 47 * H, true)
}
// Nghiệm thu P-M80, ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn older_day() {
    let (f, s, _) = setup();
    let a = add(&f, s, 1, 36 * H, 0, 48 * H, None).unwrap();
    let b = add(&f, s, 2, 12 * H, 0, 49 * H, None).unwrap();
    assert_eq!(f.publication_ids(s), [a, b]);
}
// Nghiệm thu P-M80, ca 5: mở lại, đọc UTC rồi tính ngày theo độ lệch đã lưu.
#[test]
fn midnight() {
    let (f, s, _) = setup();
    let t = 5 * 24 * H - 7 * H;
    for (id, time) in [(1, t + H / 2), (2, t - H / 2), (3, t + H / 4)] {
        add(&f, s, id, time, 420, 6 * 24 * H, None).unwrap();
    }
    let Fixture {
        _dir,
        editor,
        vault,
        ..
    } = f;
    drop(editor);
    drop(vault);
    let v = Vault::open(&_dir.0).unwrap();
    let list = rows(&v, s);
    for (row, day) in list.iter().zip([6, 6, 5]) {
        assert_eq!(row["tz_offset_min"], 420);
        assert_eq!(
            (row["published_utc_ms"].as_i64().unwrap()
                + row["tz_offset_min"].as_i64().unwrap() * 60_000)
                .div_euclid(24 * H)
                + 1,
            day
        );
    }
    assert_eq!(
        list.iter()
            .map(|r| r["published_utc_ms"].as_i64().unwrap())
            .collect::<Vec<_>>(),
        [t + H / 4, t + H / 2, t - H / 2]
    );
}
// Nghiệm thu P-M80, ca 7.
#[test]
fn legacy() {
    let (f, s, _) = setup();
    let old = f.append_publication(s, 2, None, "publish", 15 * H, None);
    let new = add(&f, s, 1, 12 * H, 0, 48 * H, None).unwrap();
    assert_eq!(
        f.summary(s.target_id, "vi").unbound_publications,
        [new, old]
    );
}
// Nghiệm thu P-M80, ca 11, 12.
#[test]
fn offset_replay() {
    let (f, s, _) = setup();
    let id = add(&f, s, 1, 5, 420, 10, None).unwrap();
    assert_eq!(add(&f, s, 1, 5, 420, 11, None).unwrap(), id);
    for offset in [0, 841] {
        assert_eq!(
            add(&f, s, 1, 5, offset, 12, None).unwrap_err().code,
            "conflict.state"
        );
    }
    assert_eq!(rows(&f.vault, s)[0]["recorded_utc_ms"], 10);
}
#[test]
fn limits() {
    let (f, s, _) = setup();
    for offset in [-841, 841] {
        let err = add(&f, s, 1, 5, offset, 10, None).unwrap_err();
        assert_eq!(err.code, "input.invalid");
        assert_eq!(err.fields.unwrap()[0].field, "tz_offset_min");
    }
    assert!(f.publication_ids(s).is_empty());
    for (id, offset) in [(1, -840), (2, 840)] {
        add(&f, s, id, 5, offset, 10, None).unwrap();
    }
}
// Nghiệm thu P-M80, điều kiện 1: cùng phạm vi đã cạn.
#[test]
fn exhausted() {
    let (f, s, r) = setup();
    let id = add(&f, s, 1, 5, 0, 10, Some(r)).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE pub_records SET recorded_utc_ms=?1", [i64::MAX])?;
            Ok(())
        })
        .unwrap();
    assert_eq!(add(&f, s, 1, 5, 0, 11, Some(r)).unwrap(), id);
    let next = f.save(r.doc_id, "v2");
    assert_eq!(
        add(&f, s, 2, 6, 0, 12, Some(next)).unwrap_err().code,
        "conflict.state"
    );
    assert_eq!(marker(&f, s), (Some(r.revision_id), 10));
    assert_eq!(f.publication_ids(s), [id]);
    assert_eq!(rows(&f.vault, s)[0]["recorded_utc_ms"], i64::MAX);
}
// Nghiệm thu P-M80, ca 13 và 6: nâng lược đồ 0001 trên chuỗi gỡ rồi đăng lại.
#[test]
fn upgrade() {
    let (f, s, r) = setup();
    let old = f.append_publication(s, 3, None, "publish", 9, Some(r));
    let removed = f.append_publication(s, 2, Some(old), "unpublish", 9, None);
    let new = f.append_publication(s, 1, Some(removed), "republish", 9, Some(r));
    let before = list_publications(&f.vault, s).unwrap();
    assert_eq!(f.publication_ids(s), [new, old]);
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace/m09_pub/0002_recorded_time.sql"
    ));
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "ALTER TABLE pub_records DROP COLUMN tz_offset_min;
             ALTER TABLE pub_records DROP COLUMN recorded_utc_ms;",
            )?;
            tx.execute_batch(sql)?;
            let preserved: i64 = tx.query_row(
                "SELECT count(*) FROM pub_records
             WHERE recorded_utc_ms IS NULL AND tz_offset_min IS NULL",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(preserved, 3);
            assert!(
                tx.execute("UPDATE pub_records SET tz_offset_min=841", [])
                    .is_err()
            );
            Ok(())
        })
        .unwrap();
    assert_eq!(list_publications(&f.vault, s).unwrap(), before);
}
// Nghiệm thu P-M80, ca kề 5: -1 ms nằm ở ngày trước, không làm tròn về 0.
#[test]
fn before_epoch() {
    let (f, s, _) = setup();
    let newer = add(&f, s, 1, 0, 0, 10, None).unwrap();
    let older = add(&f, s, 2, -1, 0, 11, None).unwrap();
    assert_eq!(f.publication_ids(s), [newer, older]);
}
// Nghiệm thu P-M80, ca kề 4: tính cả lần gỡ, bỏ qua ngôn ngữ khác.
#[test]
fn unpublication_counts() {
    let (f, s, _) = setup();
    f.append_publication(s, 1, None, "unpublish", 5, None);
    f.append_publication(
        PublicationScope {
            language_tag: "en",
            ..s
        },
        2,
        None,
        "publish",
        5,
        None,
    );
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE pub_records SET recorded_utc_ms =
                CASE language_tag WHEN 'vi' THEN 25 ELSE 99 END",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    add(&f, s, 3, 5, 0, 10, None).unwrap();
    assert_eq!(rows(&f.vault, s)[0]["recorded_utc_ms"], 26);
}
