//! Nghiệm thu P-G79: 8. Đọc cả lưới khớp từng lượt tra, và số câu SQL không theo số ô.
use super::neighbour_cases::fails;
use super::*;
use rusqlite::trace::{TraceEvent, TraceEventCodes};
use std::cell::Cell;

const WELL: &str = r#""khỏe""#;
const ARM: &str = r#""gãy tay""#;

fn grid(tx: &Transaction, f: &Fixture, profiles: &[Uuid], code: &str) -> Grid {
    let request = GridRequest {
        context_id: f.context,
        profile_ids: profiles,
        attribute_code: code,
        from: f.chapter(1),
        to: f.chapter(5),
    };
    read_grid(tx, f, f, request).unwrap()
}

/// So lưới với từng lượt tra tại mọi đơn vị kể. Trả lưới để ca thử xem thêm.
fn same_as_reading(tx: &Transaction, f: &Fixture, profiles: &[Uuid], code: &str) -> Grid {
    let found = grid(tx, f, profiles, code);
    assert_eq!(found.rows.len(), profiles.len());
    for (row, &profile_id) in found.rows.iter().zip(profiles) {
        assert_eq!(row.profile_id, profile_id);
        let x = Facts {
            profile_id,
            attribute_code: code,
            ..f.facts(tx)
        };
        let mut next = found.units[0].index.get();
        for band in &row.bands {
            assert_eq!(band.from, next, "bands leave no hole");
            next = band.to + 1;
        }
        assert_eq!(next, found.units.last().unwrap().index.get() + 1);
        for unit in &found.units {
            let i = unit.index.get();
            let bound = unit
                .scene_id
                .map_or_else(|| Chapter(unit.chapter_id.unwrap()), Scene);
            let band = row.bands.iter().find(|b| (b.from..=b.to).contains(&i));
            let read = x.read_at(bound, Phase::During).unwrap();
            assert_eq!(band.unwrap().reading, read, "unit {i}");
        }
    }
    found
}

// Giá trị đổi giữa Chương 2, chỗ trống do gỡ, Chương đã cất, cuối chưa rõ, mâu thuẫn, «chỉ trong Chương».
#[test]
fn every_cell_of_the_grid_is_what_reading_there_returns() {
    check(|tx, f| {
        f.apart = true;
        f.set_many(tx, true);
        f.set_base(tx, "nghe", WELL);
        tx.execute(
            "INSERT INTO wiki_attributes(attribute_id,profile_id,section_code,attribute_code,value,updated_utc_ms)
             VALUES (?,?,'status','health',?,1)",
            params![Uuid::new_v4().as_bytes(), f.profile.as_bytes(), WELL],
        )
        .unwrap();
        for code in ["nghe", "health"] {
            let x = Facts {
                attribute_code: code,
                ..f.facts(tx)
            };
            let other = Facts {
                profile_id: f.old,
                attribute_code: code,
                ..f.facts(tx)
            };
            x.seed(A, f.c(1), f.s(2));
            x.seed(B, f.s(2), f.c(3));
            x.seed(ARM, f.c(4), f.c(4));
            let gone = x.seed(WELL, f.c(3), Ongoing);
            x.remove_fact(gone, 5).unwrap();
            other.seed(A, f.c(2), Unknown);
            other.seed(B, f.c(3), Ongoing);
            other.seed(ARM, f.c(4), Ongoing);
            other.seed("null", Unknown, f.c(2));
            let found = same_as_reading(tx, f, &[f.old, f.profile], code);
            assert_eq!(found.units.len(), 6);
            // Băng theo cảnh: giá trị ở cảnh đầu Chương 2 vẫn thấy được.
            let first = &found.rows[1].bands[0];
            assert_eq!((first.from, first.to), (1, 2));
            recheck_cases::chapter_state(tx, f, 3, "archived");
            let found = same_as_reading(tx, f, &[f.profile, f.old], code);
            assert!(
                found.rows[1]
                    .bands
                    .iter()
                    .any(|band| !band.reading.uncertain_fact_ids.is_empty())
            );
            recheck_cases::chapter_state(tx, f, 3, "active");
        }
    })
}

// Ca kề: một phần của mạch kể, bản ghi bắt đầu trước Chương đầu của phần hỏi.
#[test]
fn a_window_keeps_what_began_before_it() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.seed(A, f.c(1), f.c(4));
        x.seed(B, f.c(4), Ongoing);
        let ask = |from, to| {
            let request = GridRequest {
                context_id: f.context,
                profile_ids: &[f.profile],
                attribute_code: "nghe",
                from: f.chapter(from),
                to: f.chapter(to),
            };
            read_grid(tx, f, f, request)
        };
        let found = ask(2, 4).unwrap();
        let bands = found.rows[0].bands.iter();
        let bands: Vec<_> = bands
            .map(|b| (b.from, b.to, b.reading.state.status == val(A)))
            .collect();
        assert_eq!(bands, [(2, 4, true), (5, 5, false)]);
        assert_eq!(found.units.len(), 4);
        fails(ask(4, 2), "input.invalid");
        f.off = true;
        let request = GridRequest {
            context_id: f.context,
            profile_ids: &[],
            attribute_code: "nghe",
            from: f.chapter(1),
            to: f.chapter(1),
        };
        fails(read_grid(tx, f, f, request), "module.off");
    })
}

thread_local! {
    static STATEMENTS: Cell<usize> = const { Cell::new(0) };
}

/// Số câu SQL của một lượt, và kết quả.
fn counted<T>(tx: &Transaction, run: impl FnOnce() -> T) -> (usize, T) {
    STATEMENTS.set(0);
    tx.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        Some(|event| {
            if let TraceEvent::Stmt(..) = event {
                STATEMENTS.set(STATEMENTS.get() + 1);
            }
        }),
    );
    let result = run();
    tx.trace_v2(TraceEventCodes::empty(), None);
    (STATEMENTS.get(), result)
}

// 100 hồ sơ × 300 Chương, 5.000 dữ kiện. Wiki của bộ thử hỏi từng hồ sơ nên trừ phần đó ra: cổng thật
// đọc mỗi lô một câu, đo ở `facts_contract.rs`.
#[test]
fn the_grid_reads_a_fixed_number_of_statements() {
    check(|tx, f| {
        f.extra = 295;
        let chapter = |n: u128| ChapterId(Uuid::from_u128(n));
        for n in 7..=301 {
            let id = chapter(n);
            create_object(tx, id.0, "chapter", None, 1).unwrap();
            tx.execute(
                "INSERT INTO chapters(chapter_id,story_id,title,created_utc_ms)
                 SELECT ?,story_id,'Ch',1 FROM chapters WHERE chapter_id=?",
                params![id.to_bytes(), f.chapter(1).to_bytes()],
            )
            .unwrap();
        }
        let mut profiles = vec![];
        for p in 0..100_u128 {
            let id = Uuid::from_u128(0x9000 + p);
            create_object(tx, id, "wiki_profile", None, 1).unwrap();
            profiles.push(id);
            let x = Facts {
                profile_id: id,
                ..f.facts(tx)
            };
            for n in 0..50 {
                let start = Chapter(chapter(7 + 5 * n));
                x.seed(
                    if n % 2 == 0 { A } else { B },
                    start,
                    Chapter(chapter(12 + 5 * n)),
                );
            }
        }
        let ask = |profiles: &[Uuid], to| {
            let request = GridRequest {
                context_id: f.context,
                profile_ids: profiles,
                attribute_code: "nghe",
                from: f.chapter(1),
                to,
            };
            let (statements, found) = counted(tx, || read_grid(tx, f, f, request).unwrap());
            (statements - profiles.len(), found)
        };
        let (few, _) = ask(&profiles[..1], f.chapter(1));
        let started = std::time::Instant::now();
        let (all, found) = ask(&profiles, chapter(301));
        eprintln!("100 x 300: {all} statements, {:?}", started.elapsed());
        assert_eq!(few, all);
        assert_eq!(found.units.len(), 301);
        assert!(found.rows.iter().all(|row| row.bands.len() == 52));
    })
}
