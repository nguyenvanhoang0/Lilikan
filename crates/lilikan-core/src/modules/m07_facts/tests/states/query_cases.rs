//! Tìm theo khoảng và đổi lỗi của bên cung cấp `moc.v1`, trên cùng kho với ca tra từng mốc.
use super::*;
use crate::contracts::facts::v1::{
    FactHistoryRequest, FactsProvider, QueryMode, StateAtRequest, StateHit, StatesQueryRequest,
    StatesQueryResult,
};
use Phase::During;
use QueryMode::*;

impl Fixture {
    fn reader(&self) -> FactsReader<'_, Self, Self> {
        FactsReader {
            timeline: self,
            wiki: self,
        }
    }
    fn request(
        &self,
        value: Option<&str>,
        from: Bound,
        to: Bound,
        mode: QueryMode,
    ) -> StatesQueryRequest {
        let parts = |b| match b {
            Chapter(c) => (Some(c), None),
            Scene(s) => (None, Some(s)),
            _ => (None, None),
        };
        let (from_chapter_id, from_scene_id) = parts(from);
        let (to_chapter_id, to_scene_id) = parts(to);
        StatesQueryRequest {
            context_id: self.context,
            attribute_code: "nghe".into(),
            value: value.map(|v| serde_json::from_str(v).unwrap()),
            from_chapter_id,
            from_scene_id,
            to_chapter_id,
            to_scene_id,
            mode,
        }
    }
    fn query(
        &self,
        tx: &Transaction,
        value: Option<&str>,
        from: Bound,
        to: Bound,
        mode: QueryMode,
    ) -> StatesQueryResult {
        self.reader()
            .states_query(tx, self.request(value, from, to, mode))
            .unwrap()
    }
    fn unit(&self, index: u64) -> Bound {
        [
            self.c(1),
            self.s(1),
            self.s(2),
            self.c(3),
            self.c(4),
            self.c(5),
        ][index as usize - 1]
    }
    fn state_request(&self, chapter: Option<ChapterId>, scene: Option<Uuid>) -> StateAtRequest {
        StateAtRequest {
            context_id: self.context,
            profile_id: self.profile,
            attribute_code: "nghe".into(),
            chapter_id: chapter,
            scene_id: scene,
            phase: During,
        }
    }
}

fn new_profile(tx: &Transaction) -> Uuid {
    let story: [u8; 16] = tx
        .query_row("SELECT story_id FROM stories", [], |r| r.get(0))
        .unwrap();
    let id = Uuid::new_v4();
    create_object(tx, id, "wiki_profile", Some(Uuid::from_bytes(story)), 1).unwrap();
    id
}

fn of(tx: &Transaction, f: &Fixture, profile: Uuid, v: &str, start: Bound, end: Bound) -> Uuid {
    let mut x = f.facts(tx);
    x.profile_id = profile;
    x.seed(v, start, end)
}

fn hit(profile_id: Uuid, value: &str, from: u64, to: u64, fact_ids: &[Uuid]) -> StateHit {
    let mut fact_ids = fact_ids.to_vec();
    fact_ids.sort();
    StateHit {
        profile_id,
        value: serde_json::from_str(value).unwrap(),
        from_index: from,
        to_index: to,
        fact_ids,
    }
}

fn result(hits: &[StateHit], unresolved: &[Uuid]) -> StatesQueryResult {
    StatesQueryResult {
        hits: hits.to_vec(),
        unresolved: unresolved.to_vec(),
    }
}

// Nghiệm thu P-M59: bảng của phiếu trên dãy sáu đơn vị, và Chương 1 tới Chương 2.
#[test]
fn finds_who_held_a_trade_between_chapters() {
    check(|tx, f| {
        let (father, mother, grandfather) = (f.profile, new_profile(tx), new_profile(tx));
        let fishing = of(tx, f, father, A, f.c(1), f.s(2));
        let trading = of(tx, f, father, B, f.s(2), Ongoing);
        let hers = of(tx, f, mother, A, f.c(3), Ongoing);
        of(tx, f, grandfather, A, Unknown, f.c(3));

        let father_fishing = hit(father, A, 1, 2, &[fishing]);
        let mother_fishing = hit(mother, A, 4, 6, &[hers]);
        assert_eq!(
            f.query(tx, None, f.c(1), f.c(5), Sometime),
            result(
                &[
                    father_fishing.clone(),
                    hit(father, B, 3, 6, &[trading]),
                    mother_fishing.clone()
                ],
                &[grandfather]
            )
        );
        assert_eq!(
            f.query(tx, Some(A), f.c(1), f.c(5), Sometime),
            result(&[father_fishing, mother_fishing.clone()], &[grandfather])
        );
        assert_eq!(
            f.query(tx, None, f.c(1), f.c(5), Changed),
            result(
                &[
                    hit(father, B, 3, 3, &[trading]),
                    hit(mother, A, 4, 4, &[hers])
                ],
                &[grandfather]
            )
        );
        let mut whole = vec![hit(father, B, 4, 6, &[trading]), mother_fishing];
        whole.sort_by_key(|h| h.profile_id);
        assert_eq!(
            f.query(tx, None, f.c(3), f.c(5), Throughout),
            result(&whole, &[])
        );
        // Chương 2 kết thúc ở cảnh 2.2, không dừng ở cảnh 2.1.
        assert_eq!(
            f.query(tx, Some(B), f.c(1), f.c(2), Sometime),
            result(&[hit(father, B, 3, 3, &[trading])], &[grandfather])
        );
        // Đầu là Chương 2 thì tính từ cảnh 2.1.
        assert_eq!(
            f.query(tx, Some(A), f.c(2), f.c(2), Sometime),
            result(&[hit(father, A, 2, 2, &[fishing])], &[grandfather])
        );
    })
}

// Nghiệm thu P-M59: đơn vị Cần đối chiếu không thành kết quả, hồ sơ nằm ở unresolved.
#[test]
fn conflicting_units_are_unresolved_not_hits() {
    check(|tx, f| {
        let a = f.facts(tx).seed(A, f.c(1), f.c(4));
        f.facts(tx).seed(B, f.c(3), f.c(5));
        let found = f.query(tx, Some(A), f.c(1), f.c(5), Sometime);
        assert_eq!(
            found,
            result(&[hit(f.profile, A, 1, 3, &[a])], &[f.profile])
        );
        assert_eq!(
            f.query(tx, None, f.c(3), f.c(3), Sometime),
            result(&[], &[f.profile])
        );
    })
}

// Nghiệm thu P-M59: so giá trị phân biệt kiểu; hai căn cứ cùng giá trị là một đoạn.
#[test]
fn values_match_by_json_type_and_merge_evidence() {
    check(|tx, f| {
        let one = f.facts(tx).seed("1", f.c(1), f.s(2));
        let same = f.facts(tx).seed("1", f.s(1), f.c(3));
        let float = f.facts(tx).seed("1.0", f.c(3), f.c(4));
        let yes = f.facts(tx).seed("true", f.c(4), Ongoing);
        for (value, expected) in [
            ("1", hit(f.profile, "1", 1, 3, &[one, same])),
            ("1.0", hit(f.profile, "1.0", 4, 4, &[float])),
            ("true", hit(f.profile, "true", 5, 6, &[yes])),
        ] {
            assert_eq!(
                f.query(tx, Some(value), f.c(1), f.c(5), Sometime),
                result(&[expected], &[]),
                "{value}"
            );
        }
        assert_eq!(f.query(tx, None, f.c(1), f.c(5), Changed).hits.len(), 2);
    })
}

// Nghiệm thu P-M59: hồ sơ đã gộp và hồ sơ Lưu trữ không có ở cả hits lẫn unresolved.
#[test]
fn merged_and_archived_profiles_are_left_out() {
    check(|tx, f| {
        let kept = f.facts(tx).seed(A, f.c(1), Ongoing);
        of(tx, f, f.old, A, f.c(1), f.c(3));
        of(tx, f, f.old, A, Unknown, f.c(5));
        let all = |f: &Fixture| f.query(tx, None, f.c(1), f.c(5), Sometime);
        assert_eq!(all(f), result(&[hit(f.profile, A, 1, 6, &[kept])], &[]));
        f.archived = true;
        assert_eq!(all(f), result(&[], &[]));
        let history = f
            .reader()
            .fact_history(
                tx,
                FactHistoryRequest {
                    context_id: f.context,
                    profile_id: f.profile,
                    attribute_code: None,
                },
            )
            .unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(
            (history[0].fact_id, history[0].start_index),
            (kept, Some(1))
        );
    })
}

// Nghiệm thu P-M59: tắt wiki.time hoặc tl.lin thì cả ba hàm trả contract.provider_off.
#[test]
fn disabled_features_turn_every_method_off() {
    check(|tx, f| {
        f.facts(tx).seed(A, f.c(1), Ongoing);
        let errors = |f: &Fixture| {
            let r = f.reader();
            let history = FactHistoryRequest {
                context_id: f.context,
                profile_id: f.profile,
                attribute_code: None,
            };
            [
                r.state_at(tx, f.state_request(Some(f.chapters[0]), None))
                    .err(),
                r.fact_history(tx, history).err(),
                r.states_query(tx, f.request(None, f.c(1), f.c(5), Sometime))
                    .err(),
            ]
        };
        assert_eq!(errors(f), [None, None, None]);
        f.off = true;
        for e in errors(f) {
            assert_eq!(e.unwrap().code, "contract.provider_off");
        }
        f.off = false;
        tx.execute(
            "UPDATE feature_overrides SET enabled=0 WHERE feature_key='wiki.time'",
            [],
        )
        .unwrap();
        for e in errors(f) {
            assert_eq!(e.unwrap().code, "contract.provider_off");
        }
    })
}

// Nghiệm thu P-M59: đơn vị kể có đúng một ID, có vị trí, và đầu không nằm sau cuối.
#[test]
fn rejects_unusable_units() {
    check(|tx, f| {
        let r = f.reader();
        let field = |e: AppError| (e.code, e.fields.map(|x| x[0].field.clone()));
        let invalid = |name: &str| ("input.invalid".to_string(), Some(name.to_string()));
        let chapter = Some(f.chapters[0]);
        let scene = Some(f.scenes[0]);
        for request in [f.state_request(None, None), f.state_request(chapter, scene)] {
            let e = r.state_at(tx, request).unwrap_err();
            assert_eq!(field(e), invalid("chapter_id"));
        }
        for (from, to, expected) in [
            (Unknown, f.c(5), invalid("from_chapter_id")),
            (f.c(1), Unknown, invalid("to_chapter_id")),
            (f.c(3), f.c(2), invalid("to_chapter_id")),
            (f.s(2), f.s(1), invalid("to_scene_id")),
            (
                Scene(Uuid::new_v4()),
                f.c(5),
                ("notfound.object".into(), None),
            ),
            (
                f.c(1),
                Scene(Uuid::new_v4()),
                ("notfound.object".into(), None),
            ),
        ] {
            let e = r
                .states_query(tx, f.request(None, from, to, Sometime))
                .unwrap_err();
            assert_eq!(field(e), expected);
        }
        let mut both = f.request(None, f.c(1), f.c(5), Sometime);
        both.to_scene_id = scene;
        assert_eq!(
            field(r.states_query(tx, both).unwrap_err()),
            invalid("to_chapter_id")
        );
        let e = r
            .state_at(tx, f.state_request(None, Some(Uuid::new_v4())))
            .unwrap_err();
        assert_eq!(e.code, "notfound.object");
    })
}

// Bản đối chiếu chậm: hỏi state_at từng đơn vị rồi ghép theo lời của hợp đồng.
fn slow_query(
    tx: &Transaction,
    f: &Fixture,
    profiles: &[Uuid],
    value: Option<&Value>,
    (a, b): (u64, u64),
    mode: QueryMode,
) -> StatesQueryResult {
    let mut out = result(&[], &[]);
    for &profile in profiles {
        let mut x = f.facts(tx);
        x.profile_id = profile;
        let states: Vec<_> = (a..=b)
            .map(|i| x.state_at(f.unit(i), During).unwrap())
            .collect();
        if states
            .iter()
            .any(|s| matches!(s.status, Status::Conflict | Status::Undetermined(_)))
        {
            out.unresolved.push(profile);
        }
        let mut found: Vec<StateHit> = vec![];
        for (n, s) in states.iter().enumerate() {
            let i = a + n as u64;
            let Status::Value(v) = &s.status else {
                continue;
            };
            if value.is_some_and(|w| w != v) {
                continue;
            }
            if mode == Changed {
                let fresh = n > 0
                    && match &states[n - 1].status {
                        Status::Value(before) => before != v,
                        Status::Empty => true,
                        _ => false,
                    };
                if fresh {
                    found.push(hit(profile, &v.to_string(), i, i, &s.fact_ids));
                }
                continue;
            }
            match found.last_mut() {
                Some(h) if h.to_index + 1 == i && h.value == *v => {
                    h.to_index = i;
                    h.fact_ids.extend(&s.fact_ids);
                    h.fact_ids.sort();
                    h.fact_ids.dedup();
                }
                _ => found.push(hit(profile, &v.to_string(), i, i, &s.fact_ids)),
            }
        }
        if mode == Throughout {
            found.retain(|h| (h.from_index, h.to_index) == (a, b));
        }
        out.hits.extend(found);
    }
    out.hits.sort_by_key(|h| (h.from_index, h.profile_id));
    out.unresolved.sort();
    out
}

// Nghiệm thu P-M59: mọi khoảng khớp với state_at tại từng đơn vị, kể cả khoảng đảo, biên chưa rõ,
// giá trị chưa quyết. Dãy giả ngẫu nhiên cố định để chạy lại ra cùng ca.
#[test]
fn agrees_with_state_at_on_every_unit() {
    check(|tx, f| {
        let mut seed = 59_u64;
        let mut next = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        let profiles = [f.profile, new_profile(tx)];
        let mut nonempty = 0;
        for _ in 0..60 {
            tx.execute("DELETE FROM moc_fact_states", []).unwrap();
            for _ in 0..1 + next(6) {
                let mut bound = |open| match next(8) {
                    0 => Unknown,
                    1 => open,
                    n => [f.c(1), f.c(2), f.s(2), f.c(3), f.c(4), f.c(5)][n as usize - 2],
                };
                let (start, end) = (bound(Unknown), bound(Ongoing));
                let value = [A, B, "null"][[0, 0, 0, 1, 1, 2][next(6) as usize]];
                of(tx, f, profiles[next(2) as usize], value, start, end);
            }
            let a = 1 + next(6);
            let b = a + next(7 - a);
            let wanted: Value = serde_json::from_str(A).unwrap();
            for mode in [Sometime, Throughout, Changed] {
                for value in [None, Some(A)] {
                    let slow = slow_query(tx, f, &profiles, value.map(|_| &wanted), (a, b), mode);
                    nonempty += usize::from(!slow.hits.is_empty());
                    assert_eq!(
                        f.query(tx, value, f.unit(a), f.unit(b), mode),
                        slow,
                        "{mode:?} {value:?} {a}..={b}"
                    );
                }
            }
        }
        assert!(nonempty > 60, "too few cases with hits: {nonempty}");
    })
}

// Nghiệm thu P-M59: cỡ của Miền hỗ trợ, cho hai cách chia 5.000 bản ghi trên cả 3.000 đơn vị.
fn supported_size(profile_count: usize) {
    check(|tx, f| {
        f.extra = 3000 - 6;
        let at = |n: usize| match n {
            1..=6 => f.unit(n as u64),
            _ => Chapter(ChapterId(Uuid::from_u128(n as u128))),
        };
        // Khóa ngoại của biên cần Chương có thật.
        let story: [u8; 16] = tx
            .query_row("SELECT story_id FROM stories", [], |r| r.get(0))
            .unwrap();
        for n in 7..=3000_u128 {
            let id = Uuid::from_u128(n);
            create_object(tx, id, "chapter", Some(Uuid::from_bytes(story)), 1).unwrap();
            tx.execute(
                "INSERT INTO chapters (chapter_id, story_id, title, kind_id, created_utc_ms)
                 VALUES (?, ?, 'Ch', 'main', 1)",
                params![id.as_bytes(), story],
            )
            .unwrap();
        }
        let profiles: Vec<_> = (0..profile_count).map(|_| new_profile(tx)).collect();
        let per_profile = 5000 / profile_count;
        // Biên trải đều trên dãy, nối nhau không hở nên mỗi hồ sơ có giá trị suốt khoảng.
        let bound = |n: usize| at(1 + n * 2999 / per_profile);
        for i in 0..5000 {
            let n = i / profile_count;
            let value = if n.is_multiple_of(2) { A } else { B };
            let end = if n + 1 == per_profile {
                Ongoing
            } else {
                bound(n + 1)
            };
            of(tx, f, profiles[i % profile_count], value, bound(n), end);
        }
        for mode in [Sometime, Throughout, Changed] {
            let started = std::time::Instant::now();
            let found = f.query(tx, None, at(1), at(3000), mode);
            eprintln!(
                "5000 facts, {profile_count} profiles, 3000 units, {mode:?}: {:?}",
                started.elapsed()
            );
            assert!(found.unresolved.is_empty());
            assert_eq!(found.hits.is_empty(), mode == Throughout);
        }
    })
}
#[test]
fn supported_size_across_profiles() {
    supported_size(500)
}
#[test]
fn supported_size_in_one_profile() {
    supported_size(1)
}

// Nghiệm thu P-M63: 13. Đối chứng trước khi gỡ, vì `changed` và `throughout` trống cả khi không tra gì.
#[test]
fn removed_facts_never_reach_the_contract() {
    check(|tx, f| {
        let x = f.facts(tx);
        let river = x.record_from(OpId::new(), A, f.c(1), 1).unwrap().fact_id;
        let market = x.record_from(OpId::new(), B, f.c(4), 1).unwrap().fact_id;
        let ask = |mode| f.query(tx, None, f.c(1), f.c(4), mode);
        let history = || {
            f.reader()
                .fact_history(
                    tx,
                    FactHistoryRequest {
                        context_id: f.context,
                        profile_id: f.profile,
                        attribute_code: None,
                    },
                )
                .unwrap()
                .into_iter()
                .map(|item| item.fact_id)
                .collect::<Vec<_>>()
        };
        let stay = hit(f.profile, A, 1, 4, &[river]);
        let arrival = hit(f.profile, B, 5, 5, &[market]);
        assert_eq!(ask(Sometime), result(&[stay.clone(), arrival.clone()], &[]));
        assert_eq!(ask(Changed), result(&[arrival], &[]));
        assert_eq!(ask(Throughout), result(&[], &[]));
        assert_eq!(history(), [river, market]);

        x.remove_fact(market, 2).unwrap();
        assert_eq!(ask(Sometime), result(&[stay], &[]));
        assert_eq!(ask(Changed), result(&[], &[]));
        assert_eq!(ask(Throughout), result(&[], &[]));
        assert_eq!(history(), [river]);
        let at = f
            .reader()
            .state_at(tx, f.state_request(Some(f.chapters[3]), None))
            .unwrap();
        assert!(at.fact_ids.is_empty());
    })
}
