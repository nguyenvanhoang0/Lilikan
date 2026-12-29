//! Số câu SQL lúc chụp, và số đo ở cỡ của Miền hỗ trợ.
use super::fixture::*;
use rusqlite::trace::{TraceEvent, TraceEventCodes};
use std::{cell::Cell, time::Instant};

thread_local!(static STATEMENTS: Cell<usize> = const { Cell::new(0) });

/// N1 mở kết nối riêng cho lượt chụp. Codec này đứng đầu theo tên nên bật được máy đếm trên
/// đúng kết nối đó trước khi codec của M6 chạy.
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
                    && sql.contains("prop_")
                {
                    STATEMENTS.set(STATEMENTS.get() + 1);
                }
            }),
        );
        Ok(ModuleRecords::default())
    }
}

/// Mỗi mệnh đề ba đáp án, hai người tham gia, mười lượt, mỗi lượt hai người.
fn fill(c: &Case, propositions: usize) {
    let i = c.id;
    c.write(|tx| {
        let ctx = i.ctx.to_bytes();
        let mut answer = tx.prepare(
            "INSERT INTO prop_answers(context_id, proposition_id, answer_id, answer_text,
             created_utc_ms) VALUES(?1, ?2, ?3, 'Thằng Tư', 3)",
        )?;
        let mut role = tx.prepare(
            "INSERT INTO prop_participants VALUES(?1, ?2, ?3, 'wiki_profile', 'knower')",
        )?;
        let mut turn = tx.prepare(
            "INSERT INTO prop_turns(turn_id, context_id, proposition_id, chapter_id, sort,
             leans_answer_id, leans_version, turn_kind) VALUES(?1, ?2, ?3, ?4, ?5, ?6, 1, 'say')",
        )?;
        let mut person = tx.prepare(
            "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, role_code,
             reaction_code) VALUES(?1, ?2, 'wiki_profile', ?3, ?4)",
        )?;
        for n in 0..propositions {
            let id = Uuid::new_v4();
            create_object(tx, id, "prop_proposition", Some(i.story.0), 3)?;
            tx.execute(
                "INSERT INTO prop_propositions(context_id, proposition_id, question,
                 start_chapter_id, created_utc_ms) VALUES(?1, ?2, ?3, ?4, 3)",
                params![ctx, bytes(id), format!("Câu {n}?"), i.ch[0].to_bytes()],
            )?;
            let answers = [(); 3].map(|_| Uuid::new_v4());
            for a in answers {
                answer.execute(params![ctx, bytes(id), bytes(a)])?;
            }
            for who in [i.hanh, i.sau] {
                role.execute(params![ctx, bytes(id), bytes(who)])?;
            }
            for sort in 0..10 {
                let t = Uuid::new_v4();
                let chapter = i.ch[sort % 5].to_bytes();
                turn.execute(params![
                    bytes(t),
                    ctx,
                    bytes(id),
                    chapter,
                    sort as i64,
                    bytes(answers[sort % 3])
                ])?;
                person.execute(params![bytes(t), bytes(i.hanh), "from", None::<&str>])?;
                person.execute(params![bytes(t), bytes(i.sau), "to", "believe"])?;
            }
        }
        Ok(())
    });
}

// Nghiệm thu P-M86: số câu SQL lúc chụp không theo số mệnh đề.
#[test]
fn capture_statement_count_does_not_grow_with_propositions() {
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
    fill(&c, 40);
    assert!(few > 7, "{few}");
    assert_eq!(count(), few);
}

// Nghiệm thu P-M86: số đo của 500 mệnh đề, 5.000 lượt. Chạy tay với `--ignored --nocapture`.
#[test]
#[ignore = "measurement"]
#[expect(clippy::print_stdout, reason = "kết quả đo là đầu ra")]
fn measures_backup_and_restore_at_supported_size() {
    let empty = Case::plain();
    let full = Case::plain();
    fill(&full, 500);
    for (name, c) in [
        ("no propositions", &empty),
        ("500 propositions, 5000 turns", &full),
    ] {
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
                "{name}, round {round}: backup {captured:?}, restore {rebuilt:?}, preview {previewed:?}"
            );
            assert_eq!(restored.state(), c.state());
        }
    }
    let package = full.package();
    let twin = full.restore(&package).unwrap();
    twin.sql(
        "UPDATE prop_propositions SET question=question || ' (máy)'",
        &[],
    );
    let decisions: Vec<_> = twin
        .differing(&package)
        .into_iter()
        .map(|id| (id, TakeIncoming))
        .collect();
    assert_eq!(decisions.len(), 500);
    let start = Instant::now();
    twin.import(&package, &decisions).unwrap();
    println!("import replacing all 500: {:?}", start.elapsed());
    assert_eq!(twin.state(), full.state());
}
