//! Số câu SQL lúc chụp, và số đo ở cỡ của Miền hỗ trợ.
use super::fixture::*;
use rusqlite::trace::{TraceEvent, TraceEventCodes};
use std::{cell::Cell, time::Instant};

thread_local!(static STATEMENTS: Cell<usize> = const { Cell::new(0) });

/// N1 mở kết nối riêng cho lượt chụp. Codec này đứng đầu theo tên nên bật được máy đếm trên
/// đúng kết nối đó trước khi codec của M7 chạy.
struct Probe;
impl PackageCodec for Probe {
    fn name(&self) -> &str {
        "a_probe"
    }
    fn capture(&self, db: &Connection, _: &PackageSelection) -> Result<ModuleRecords, AppError> {
        db.trace_v2(
            TraceEventCodes::SQLITE_TRACE_STMT,
            Some(|event| {
                if let TraceEvent::Stmt(_, sql) = event
                    && sql.contains("moc_")
                {
                    STATEMENTS.set(STATEMENTS.get() + 1);
                }
            }),
        );
        Ok(ModuleRecords::default())
    }
}

/// Mỗi hồ sơ một trăm dữ kiện, mười thuộc tính, mỗi thuộc tính một chuỗi mười khoảng.
fn fill(c: &Case, profiles: usize) {
    let who: Vec<_> = (0..profiles)
        .map(|n| c.profile(&format!("Người {n} {}", Uuid::new_v4())))
        .collect();
    c.write(|tx| {
        let mut insert = tx.prepare(
            "INSERT INTO moc_fact_states(fact_id, context_id, profile_id, profile_kind,
             attribute_code, value, start_mode, start_chapter_id, end_mode, end_chapter_id,
             basis_code, created_utc_ms)
             VALUES(?1, ?2, ?3, 'wiki_profile', ?4, ?5, 'chapter', ?6, ?7, ?8, 'author', 4)",
        )?;
        for profile in who {
            for attribute in 0..10 {
                for n in 0..10 {
                    let end = c.id.ch.get(n + 1).map(|chapter| chapter.to_bytes());
                    insert.execute(params![
                        bytes(Uuid::new_v4()),
                        c.id.ctx.to_bytes(),
                        bytes(profile),
                        format!("thuoc_tinh_{attribute}"),
                        format!("\"giá trị {n}\""),
                        c.id.ch[n].to_bytes(),
                        if end.is_some() { "chapter" } else { "ongoing" },
                        end
                    ])?;
                }
            }
        }
        Ok(())
    });
}

// Nghiệm thu P-M85: số câu SQL lúc chụp không theo số hồ sơ.
#[test]
fn capture_statement_count_does_not_grow_with_profiles() {
    let c = Case::plain();
    let count = || {
        let mut codecs = writers();
        codecs.register(&Probe).unwrap();
        STATEMENTS.set(0);
        c.capture(PackageScope::Story(c.id.story.0), &codecs)
            .unwrap();
        STATEMENTS.get()
    };
    fill(&c, 1);
    let few = count();
    fill(&c, 15);
    assert!(few >= 2, "{few}");
    assert_eq!(count(), few);
}

// Nghiệm thu P-M85: số đo của 20.000 dữ kiện. Chạy tay với `--ignored --nocapture`.
#[test]
#[ignore = "measurement"]
#[expect(clippy::print_stdout, reason = "kết quả đo là đầu ra")]
fn measures_backup_and_restore_at_supported_size() {
    let c = Case::plain();
    for facts in [0, 20_000] {
        if facts > 0 {
            fill(&c, facts / 100);
        }
        for round in 1..=3 {
            let start = Instant::now();
            let package = c.package();
            let captured = start.elapsed();
            let start = Instant::now();
            let restored = c.restore(&package).unwrap();
            let rebuilt = start.elapsed();
            let start = Instant::now();
            assert!(restored.differing(&package).is_empty());
            let previewed = start.elapsed();
            println!(
                "{facts} facts, round {round}: backup {captured:?}, restore {rebuilt:?}, preview {previewed:?}"
            );
            assert_eq!(restored.all(), c.all());
        }
    }
    let package = c.package();
    let twin = c.restore(&package).unwrap();
    twin.sql("UPDATE moc_fact_states SET value='\"máy\"'", &[]);
    let decisions: Vec<_> = twin
        .differing(&package)
        .into_iter()
        .map(|(id, _)| (id, TakeIncoming))
        .collect();
    assert_eq!(decisions.len(), 200);
    let start = Instant::now();
    twin.import(&package, &decisions).unwrap();
    println!("import replacing all 200 chains: {:?}", start.elapsed());
    assert_eq!(twin.all(), c.all());
}

// Nghiệm thu P-G71: số đo chuyển mốc của một Chương ở 5.000 dữ kiện. Chạy tay như trên.
#[test]
#[ignore = "measurement"]
#[expect(clippy::print_stdout, reason = "kết quả đo là đầu ra")]
fn measures_moving_a_chapter_at_supported_size() {
    let c = Case::plain();
    fill(&c, 50);
    let (timeline, wiki) = (&TimelineReadProvider, &WikiReadProvider);
    let [from, to] = [c.id.ch[4], c.id.ch[5]];
    let start = Instant::now();
    let change =
        c.write(|tx| move_chapter_facts(tx, timeline, wiki, OpId::new(), c.id.ctx, from, to, 9));
    println!("move {} facts: {:?}", change.count(), start.elapsed());
    let start = Instant::now();
    c.write(|tx| undo_facts(tx, timeline, wiki, &change, 10));
    println!("undo: {:?}", start.elapsed());
    let start = Instant::now();
    c.archive_chapter(5);
    assert!(c.recheck() > 0);
    println!("archive and recheck: {:?}", start.elapsed());
}
