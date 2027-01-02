//! Nghiệm thu P-G88: lần đăng nhớ số Chương lúc ghi. Tên bộ thử theo số ô của Bảng ca.
use super::{
    g22::{DAY, DEC_1, one, record, setup, void},
    *,
};
use crate::foundation::{
    n1_vault::archive::archive,
    n2_library::{
        ChapterMove, ChapterSplitPoint, LibChapterMoveReq, LibChapterSplitReq, LibChaptersMoveReq,
        MoveVolume, lib_chapter_move, lib_chapter_split, lib_chapters_move, narrative_stamp,
    },
    n6_framework::configuration::{CfgScopeSetReq, cfg_scope_set},
};
use serde_json::Value;

/// Dãy, số và tên loại mà màn nhận; khóa vắng mặt là `null`.
pub(super) fn number(row: &Value) -> Value {
    json!([
        row["recorded_series"],
        row["recorded_chapter_no"],
        row["recorded_series_name"]
    ])
}

/// Mọi lần đăng của trang Tiến độ, cũ trước.
pub(super) fn records(vault: &Vault, context_id: ContextId) -> Vec<Value> {
    let req = commands::PubStoryProgressGetReq { context_id };
    let page = json!(commands::pub_story_progress_get(vault, req).unwrap());
    page["records"].as_array().unwrap().clone()
}

/// Số đọc được ở cả hai lệnh, phải như nhau.
fn recorded(f: &Fixture, scope: PublicationScope<'_>, id: Uuid) -> Value {
    let own = |rows: Vec<Value>| {
        let row = rows.iter().find(|row| row["publication_id"] == json!(id));
        number(row.unwrap())
    };
    let req = json!({
        "context_id": scope.context_id, "chapter_id": scope.chapter_id,
        "language_tag": scope.language_tag, "target_id": scope.target_id,
    });
    let list = commands::pub_record_list(&f.vault, serde_json::from_value(req).unwrap()).unwrap();
    let listed = own(json!(list)["publications"].as_array().unwrap().clone());
    assert_eq!(own(records(&f.vault, f.context_id)), listed);
    listed
}

/// Thêm một Chương và đưa lên đầu Truyện, nên mọi Chương cùng dãy phía sau tăng một số.
pub(super) fn add_first(f: &Fixture, first: ChapterId) -> ChapterId {
    let added = f.chapter().0;
    let req = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id: f.story_id,
        context_id: Some(f.context_id),
        chapter_id: added,
        volume_id: None,
        before_chapter_id: Some(first),
    };
    lib_chapter_move(&f.vault, req, 60).unwrap();
    added
}

fn current(f: &Fixture, chapter: ChapterId) -> Option<i64> {
    let chapters = f.vault.read(DbFile::Workspace, |db| {
        crate::foundation::n2_library::read_chapters(db, f.context_id)
    });
    let chapters = chapters.unwrap();
    chapters
        .iter()
        .find(|item| item.chapter_id == chapter)
        .and_then(|item| item.chapter_no)
}

/// Xếp các Chương vào một loại, tạo loại khi chưa có.
pub(super) fn as_kind(f: &Fixture, kind: &str, numbering: &str, ids: &[ChapterId]) {
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT OR IGNORE INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering)
                 VALUES (?1, ?2, 'Ngoại truyện', 0, ?3)",
                params![f.story_id.to_bytes(), kind, numbering],
            )?;
            for id in ids {
                tx.execute(
                    "UPDATE chapters SET kind_id = ?2 WHERE chapter_id = ?1",
                    params![id.to_bytes(), kind],
                )?;
            }
            Ok(())
        })
        .unwrap();
}

fn archive_chapter(f: &Fixture, chapter: ChapterId) {
    let request = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: chapter.0,
        reason: None,
        now: 30,
    };
    f.vault
        .write(DbFile::Workspace, |tx| archive(tx, &request, &[]))
        .unwrap();
}

fn set_first(f: &Fixture, value: i64) {
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(f.story_id),
        key: "lib.first_chapter_no".into(),
        value: json!(value),
    };
    cfg_scope_set(&f.vault, req, 50).unwrap();
}

// Ca 1, Bất biến 1: mười hai Chương, đăng Chương 12, rồi chèn hai Chương.
#[test]
fn case_1_the_record_keeps_the_number_of_that_day() {
    let (f, scope, _) = setup();
    let first = scope.chapter_id;
    let mut scope = scope;
    for _ in 2..=12 {
        scope.chapter_id = f.chapter().0;
    }
    let id = record(&f, scope, None, DEC_1, DEC_1);
    add_first(&f, first);
    add_first(&f, first);
    assert_eq!(current(&f, scope.chapter_id), Some(14));
    assert_eq!(recorded(&f, scope, id), json!(["main", 12, null]));
}

// Bất biến 1: gom vào Quyển, chia, đổi loại, đổi số đầu, cất Quyển đều không chạm số đã ghi.
#[test]
fn case_1_no_change_of_structure_touches_the_recorded_number() {
    let (f, scope, rev) = setup();
    let second = f.chapter().0;
    let scope = f.scope(second, scope.target_id, "vi");
    let id = record(&f, scope, None, DEC_1, DEC_1);
    let kept = json!(["main", 2, null]);

    let split = LibChapterSplitReq {
        op_id: OpId::new(),
        point: ChapterSplitPoint {
            context_id: f.context_id,
            doc_id: rev.doc_id,
            expected_rev: rev.revision_id,
            paragraph_id: "p".into(),
            offset: 3,
        },
    };
    lib_chapter_split(&f.editor, &split, 61, &[], &[]).unwrap();
    assert_eq!(current(&f, second), Some(3));
    assert_eq!(recorded(&f, scope, id), kept);

    let volume = f.volume();
    let stamp = f
        .vault
        .read(DbFile::Workspace, |db| narrative_stamp(db, f.context_id));
    let gather = LibChaptersMoveReq {
        op_id: OpId::new(),
        story_id: f.story_id,
        context_id: f.context_id,
        stamp: stamp.unwrap(),
        volume: MoveVolume::Existing(volume),
        moves: vec![ChapterMove {
            chapter_id: second,
            before_chapter_id: None,
        }],
    };
    lib_chapters_move(&f.vault, gather, 62, &[], &[]).unwrap();
    set_first(&f, 41);
    assert_eq!(current(&f, second), Some(43));
    assert_eq!(recorded(&f, scope, id), kept);

    as_kind(&f, "side", "own_seq", &[second]);
    assert_eq!(current(&f, second), Some(1));
    assert_eq!(recorded(&f, scope, id), kept);

    lib_volume_delete(
        &f.vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: f.story_id,
            volume_id: volume,
            context_id: Some(f.context_id),
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        },
        63,
    )
    .unwrap();
    assert_eq!(current(&f, second), None);
    assert_eq!(recorded(&f, scope, id), kept);
}

// Ca 2: dãy riêng giữ cả dãy, tên đọc theo tên đang dùng; loại đã xóa chỉ còn số; không đánh số thì trống.
#[test]
fn case_2_an_own_sequence_keeps_its_kind_and_no_number_stays_empty() {
    let (f, scope, _) = setup();
    let extras = [f.chapter().0, f.chapter().0];
    as_kind(&f, "side", "own_seq", &extras);
    let side = f.scope(extras[1], scope.target_id, "vi");
    let id = record(&f, side, None, DEC_1, DEC_1);
    assert_eq!(recorded(&f, side, id), json!(["side", 2, "Ngoại truyện"]));

    let note = f.scope(f.chapter().0, scope.target_id, "vi");
    as_kind(&f, "note", "none", &[note.chapter_id]);
    let unnumbered = record(&f, note, None, DEC_1, DEC_1);
    assert_eq!(recorded(&f, note, unnumbered), json!([null, null, null]));

    let change = |sql: &str| {
        let run = |tx: &rusqlite::Transaction<'_>| Ok(tx.execute_batch(sql)?);
        f.vault.write(DbFile::Workspace, run).unwrap();
    };
    change("UPDATE chapter_kinds SET name = 'Phụ truyện' WHERE kind_id = 'side'");
    assert_eq!(recorded(&f, side, id), json!(["side", 2, "Phụ truyện"]));
    change(
        "UPDATE chapters SET kind_id = 'main' WHERE kind_id = 'side';
         DELETE FROM chapter_kinds WHERE kind_id = 'side'",
    );
    assert_eq!(recorded(&f, side, id), json!(["side", 2, null]));
}

// Ca 2, ca kề: loại khác Chương chính nhưng chung dãy chính thì là số của dãy chính.
#[test]
fn case_2_another_kind_in_the_main_sequence_is_numbered_as_a_chapter() {
    let (f, scope, _) = setup();
    let scope = f.scope(f.chapter().0, scope.target_id, "vi");
    as_kind(&f, "special", "main_seq", &[scope.chapter_id]);
    let id = record(&f, scope, None, DEC_1, DEC_1);
    assert_eq!(recorded(&f, scope, id), json!(["main", 2, null]));
}

// Ca 3: mỗi Chương trong lượt có số riêng; lần đăng sau của cùng Chương lấy số lúc đó, lần trước giữ số cũ.
#[test]
fn case_3_each_write_takes_the_number_of_its_moment() {
    let (f, scope, _) = setup();
    let chapters = [scope.chapter_id, f.chapter().0, f.chapter().0];
    let write = |is_update, day| {
        let items = chapters.map(|chapter_id| BatchPublication {
            chapter_id,
            revisions: &[],
            published_utc_ms: day,
            tz_offset_min: 0,
        });
        let batch = PublicationBatch {
            context_id: f.context_id,
            language_tag: "vi",
            target_id: scope.target_id,
            items: &items,
            is_update,
        };
        let outcome = record_publications(&f.vault, OpId::new(), &batch, day).unwrap();
        assert!(matches!(outcome, BatchOutcome::Recorded(_)));
    };
    let numbers = || {
        let rows = records(&f.vault, f.context_id);
        chapters.map(|id| {
            let own = rows.iter().filter(|row| row["chapter_id"] == json!(id));
            own.map(|row| row["recorded_chapter_no"].clone())
                .collect::<Vec<_>>()
        })
    };
    write(false, DEC_1);
    assert_eq!(json!(numbers()), json!([[1], [2], [3]]));
    add_first(&f, chapters[0]);
    write(true, DEC_1 + DAY);
    assert_eq!(json!(numbers()), json!([[1, 2], [2, 3], [3, 4]]));
}

// Ca 3, 3.000 Chương trong miền: thứ tự kể của Truyện chỉ đọc một lần cho cả lượt, không theo số Chương.
#[test]
fn case_3_a_batch_reads_the_story_order_once() {
    use rusqlite::trace::{TraceEvent, TraceEventCodes};
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NUMBERINGS: AtomicUsize = AtomicUsize::new(0);
    fn hook(event: TraceEvent<'_>) {
        // Mọi câu đánh số Chương đều đi qua `chapter_no_sql`, nên nhắc tới dãy riêng.
        if matches!(event, TraceEvent::Stmt(_, sql) if sql.contains("'own_seq'")) {
            NUMBERINGS.fetch_add(1, Ordering::Relaxed);
        }
    }
    let (f, scope, _) = setup();
    let mut chapters = vec![scope.chapter_id];
    chapters.extend((0..9).map(|_| f.chapter().0));
    let reads = |picked: &[ChapterId]| {
        let items: Vec<_> = picked
            .iter()
            .map(|&chapter_id| BatchPublication {
                chapter_id,
                revisions: &[],
                published_utc_ms: DEC_1,
                tz_offset_min: 0,
            })
            .collect();
        let batch = PublicationBatch {
            context_id: f.context_id,
            language_tag: "vi",
            target_id: scope.target_id,
            items: &items,
            is_update: false,
        };
        let trace = |codes, hook: Option<fn(TraceEvent<'_>)>| {
            let set = |tx: &rusqlite::Transaction<'_>| {
                tx.trace_v2(codes, hook);
                Ok(())
            };
            f.vault.write(DbFile::Workspace, set).unwrap();
        };
        NUMBERINGS.store(0, Ordering::Relaxed);
        trace(TraceEventCodes::SQLITE_TRACE_STMT, Some(hook));
        record_publications(&f.vault, OpId::new(), &batch, DEC_1).unwrap();
        trace(TraceEventCodes::empty(), None);
        NUMBERINGS.load(Ordering::Relaxed)
    };
    assert_eq!(reads(&chapters[..1]), 1);
    assert_eq!(reads(&chapters[1..]), 1);
}

// Ca 3b: ghi sau ngày đăng thì số là của lúc ghi, và màn có đủ giờ ghi cùng độ lệch để nói vậy.
#[test]
fn case_3b_a_late_record_says_when_its_number_was_read() {
    let (f, scope, _) = setup();
    add_first(&f, scope.chapter_id);
    add_first(&f, scope.chapter_id);
    let id = record(&f, scope, None, DEC_1, DEC_1 + 4 * DAY);
    assert_eq!(recorded(&f, scope, id), json!(["main", 3, null]));
    let row = &records(&f.vault, f.context_id)[0];
    assert_eq!(row["recorded_utc_ms"], json!(DEC_1 + 4 * DAY));
    assert_eq!(row["tz_offset_min"], json!(0));
    assert_eq!(row["local_day"], json!(DEC_1 / DAY));
}

// Ca 4, Bất biến 2: lần đăng có từ trước không có số, và không mang khóa nào để màn hiểu nhầm.
#[test]
fn case_4_an_older_record_has_no_number() {
    let (f, scope, _) = setup();
    let id = f.append_publication(scope, 1, None, "publish", 7, None);
    assert_eq!(recorded(&f, scope, id), json!([null, null, null]));
    let row = &records(&f.vault, f.context_id)[0];
    for key in [
        "recorded_series",
        "recorded_chapter_no",
        "recorded_series_name",
        "recorded_utc_ms",
        "tz_offset_min",
    ] {
        assert!(row.get(key).is_none(), "{key}");
    }
}

// Ca 4: kho có từ trước nâng cấp thì lần đăng cũ trống số, lần ghi sau có số.
#[test]
fn case_4_an_upgraded_vault_leaves_old_records_empty() {
    let (f, scope, _) = setup();
    let old = record(&f, scope, None, DEC_1, DEC_1);
    let sql = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/workspace/m09_pub/0004_so_chuong_luc_dang.sql"
    ));
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "ALTER TABLE pub_records DROP COLUMN recorded_series;
                 ALTER TABLE pub_records DROP COLUMN recorded_chapter_no;",
            )?;
            Ok(tx.execute_batch(sql)?)
        })
        .unwrap();
    assert_eq!(recorded(&f, scope, old), json!([null, null, null]));
    let new = record(&f, scope, None, DEC_1 + DAY, DEC_1 + DAY);
    assert_eq!(recorded(&f, scope, new), json!(["main", 1, null]));
}

// Ca 5: sửa ngày, liên kết, bản, gắn bản, bỏ rồi lấy lại đều giữ số, dù Chương đã đổi số.
#[test]
fn case_5_corrections_keep_the_number() {
    let (f, scope, rev) = setup();
    let id = record(&f, scope, None, DEC_1, DEC_1);
    add_first(&f, scope.chapter_id);
    let kept = json!(["main", 1, null]);
    bind_publication(&f.vault, id, &[rev], DEC_1 + 1).unwrap();
    assert_eq!(recorded(&f, scope, id), kept);
    let edit = PublicationEdit {
        published: Some((DEC_1 - DAY, 420)),
        published_link: Some("https://example.com/1"),
        revisions: Some(&[]),
    };
    update_publication(&f.vault, id, &edit, DEC_1 + 2).unwrap();
    assert_eq!(recorded(&f, scope, id), kept);
    void(&f, one(id), DEC_1 + 3).unwrap();
    assert!(records(&f.vault, f.context_id).is_empty());
    restore_publications(&f.vault, f.context_id, one(id), DEC_1 + 4).unwrap();
    assert_eq!(recorded(&f, scope, id), kept);
}

// Ca 6: Truyện bắt đầu từ Chương 41 thì lần đăng ghi đúng số đang hiện.
#[test]
fn case_6_the_number_follows_the_first_chapter_setting() {
    let (f, scope, _) = setup();
    let scope = f.scope(f.chapter().0, scope.target_id, "vi");
    set_first(&f, 41);
    let id = record(&f, scope, None, DEC_1, DEC_1);
    assert_eq!(recorded(&f, scope, id), json!(["main", 42, null]));
}

// Ca 8: gửi lại sau khi Chương đổi số trả lần đăng cũ với số cũ, ở cả lượt lẻ và lượt nhiều Chương.
#[test]
fn case_8_a_resend_keeps_the_first_number() {
    let (f, scope, _) = setup();
    let other = f.scope(f.chapter().0, scope.target_id, "vi");
    let (single, many) = (OpId::new(), OpId::new());
    let send = || {
        let publication = NewPublication {
            scope,
            revisions: &[],
            published_utc_ms: DEC_1,
            tz_offset_min: 0,
            published_link: None,
        };
        let id = super::super::record_publication(&f.vault, single, &publication, DEC_1).unwrap();
        let items = [BatchPublication {
            chapter_id: other.chapter_id,
            revisions: &[],
            published_utc_ms: DEC_1,
            tz_offset_min: 0,
        }];
        let batch = PublicationBatch {
            context_id: f.context_id,
            language_tag: "vi",
            target_id: scope.target_id,
            items: &items,
            is_update: false,
        };
        let outcome = record_publications(&f.vault, many, &batch, DEC_1).unwrap();
        (id, outcome)
    };
    let first = send();
    let before = records(&f.vault, f.context_id);
    add_first(&f, scope.chapter_id);
    assert_eq!(send(), first);
    assert_eq!(records(&f.vault, f.context_id), before);
    assert_eq!(recorded(&f, scope, first.0), json!(["main", 1, null]));
}

// Bất biến 2: Chương đang ở Lưu trữ không có số, kể cả khi Chương khác cùng dãy vẫn có.
#[test]
fn an_archived_chapter_is_recorded_without_a_number() {
    let (f, scope, _) = setup();
    f.chapter();
    archive_chapter(&f, scope.chapter_id);
    let id = record(&f, scope, None, DEC_1, DEC_1);
    assert_eq!(recorded(&f, scope, id), json!([null, null, null]));
}

// Cùng tệp mẫu với cầu mẫu (`sample-recorded-number.test.js`), để màn chạy đúng trên cầu mẫu cũng đúng trên kho thật.
#[test]
fn recorded_numbers_answer_like_the_sample_bridge() {
    let file: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/tests/fixtures/p-g88/recorded-numbers.json"
    )))
    .unwrap();
    let keys = file["keys"].as_array().unwrap();
    for case in file["cases"].as_array().unwrap() {
        let name = &case["name"];
        let (f, scope, _) = setup();
        let mut chapters = vec![scope.chapter_id];
        for kind in &case["kinds"].as_array().unwrap()[1..] {
            let id = f.chapter().0;
            match kind.as_str().unwrap() {
                "main" => {}
                "side" => as_kind(&f, "side", "own_seq", &[id]),
                "note" => as_kind(&f, "note", "none", &[id]),
                other => unreachable!("unknown kind {other}"),
            }
            chapters.push(id);
        }
        let index = usize::try_from(case["publish"].as_u64().unwrap()).unwrap();
        let scope = f.scope(chapters[index], scope.target_id, "vi");
        if case["archived"] == true {
            archive_chapter(&f, scope.chapter_id);
        }
        let id = record(&f, scope, None, DEC_1, DEC_1);
        let check = || {
            let rows = records(&f.vault, f.context_id);
            let row = rows.iter().find(|row| row["publication_id"] == json!(id));
            let mut row = row.unwrap().as_object().unwrap().clone();
            assert!(row["recorded_utc_ms"].is_i64(), "{name}");
            row.retain(|key, _| keys.contains(&json!(key)));
            assert_eq!(Value::Object(row), case["record"], "{name}");
        };
        check();
        add_first(&f, chapters[0]);
        check();
    }
}
