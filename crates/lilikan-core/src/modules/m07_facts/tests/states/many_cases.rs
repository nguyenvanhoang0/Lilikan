//! Nghiệm thu P-G14: trường nhiều điều cùng lúc và bản ghi «chỉ trong Chương này».
use super::*;
use crate::contracts::{
    facts::v1::{self as moc, FactsProvider, QueryMode, StateStatus, StatesQueryRequest},
    profile_merge::{ProfileMerge, ProfileMergeHook},
};

const HEALTH: &str = "health";
const ARM: &str = r#""gãy tay trái""#;
const FEVER: &str = r#""sốt""#;
const DEAD: &str = r#""đã chết""#;
const ALIVE: &str = r#""còn sống""#;

impl Fixture {
    pub(super) fn health<'a, 'db>(&'a self, tx: &'a Transaction<'db>) -> Facts<'a, 'db> {
        let mut x = self.facts(tx);
        x.attribute_code = HEALTH;
        x
    }
    pub(super) fn set_many(&self, tx: &Transaction, many: bool) {
        tx.execute(
            "INSERT INTO wiki_attribute_defs(scope_id,attribute_code,name,value_kind,created_utc_ms,many)
             SELECT scope_id,?2,'Sức khỏe','text',1,?3 FROM contexts WHERE context_id=?1
             ON CONFLICT DO UPDATE SET many=excluded.many",
            params![self.context.to_bytes(), HEALTH, many],
        )
        .unwrap();
    }
    pub(super) fn set_base(&self, tx: &Transaction, code: &str, value: &str) {
        tx.execute(
            "INSERT INTO wiki_profiles(profile_id,title,created_utc_ms,updated_utc_ms)
             VALUES (?,'Hạnh',1,1)",
            [self.profile.as_bytes()],
        )
        .unwrap();
        tx.execute(
            "INSERT INTO wiki_attributes(attribute_id,profile_id,section_code,attribute_code,value,updated_utc_ms)
             VALUES (?,?,'status',?,?,1)",
            params![Uuid::new_v4().as_bytes(), self.profile.as_bytes(), code, value],
        )
        .unwrap();
    }
    pub(super) fn chapter(&self, n: usize) -> ChapterId {
        self.chapters[n - 1]
    }
    pub(super) fn published(
        &self,
        tx: &Transaction,
        code: &str,
        chapter: ChapterId,
    ) -> moc::StateAt {
        let request = moc::StateAtRequest {
            context_id: self.context,
            profile_id: self.profile,
            attribute_code: code.into(),
            chapter_id: Some(chapter),
            scene_id: None,
            phase: Phase::During,
        };
        moc::FactsProvider::state_at(&self.moc(), tx, request).unwrap()
    }
    pub(super) fn moc(&self) -> FactsReader<'_, Self, Self> {
        FactsReader {
            timeline: self,
            wiki: self,
        }
    }
}

impl Facts<'_, '_> {
    /// Các điều đọc được ở một mốc, kèm lý do chưa rõ.
    fn items(&self, b: Bound) -> Vec<(String, Option<&'static str>)> {
        let reading = self.read_at(b, Phase::During).unwrap();
        let items = reading.items.unwrap();
        items
            .into_iter()
            .map(|i| (i.value.to_string(), i.reason))
            .collect()
    }
    fn here(&self, value: &str, chapter: ChapterId) -> FactChange {
        self.record_here(OpId::new(), value, chapter, 5).unwrap()
    }
    fn mark_from(&self, value: &str, start: Bound) -> FactChange {
        self.record_from(OpId::new(), value, start, 5).unwrap()
    }
}
fn sure(values: &[&str]) -> Vec<(String, Option<&'static str>)> {
    values.iter().map(|v| ((*v).to_owned(), None)).collect()
}
fn conflicting(tx: &Transaction, f: &Fixture, code: &str) -> usize {
    history(tx, f, f, f.context, f.profile, Some(code), false)
        .unwrap()
        .iter()
        .filter(|item| item.conflicting)
        .count()
}

// Nghiệm thu P-G14: 1, 2 (nhiều điều). Ch 1, 3, 4, 5 đóng vai Chương 5, 7, 9, 10.
#[test]
fn several_things_hold_at_once_and_end_apart() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let arm = x.mark_from(ARM, f.c(1));
        let fever = x.mark_from(FEVER, f.c(3));
        assert_eq!(arm.rows.len(), 1);
        assert_eq!(fever.rows.len(), 1, "adding one thing touches no other row");
        assert_eq!(x.items(f.c(1)), sure(&[ARM]));
        assert_eq!(x.items(f.c(4)), sure(&[ARM, FEVER]));

        let seen = fever.rows[0].after.clone();
        let ended = x
            .update_fact(fever.fact_id, &seen, FEVER, f.c(3), f.c(4), 6)
            .unwrap();
        assert_eq!(ended.rows.len(), 1);
        assert_eq!(x.items(f.c(3)), sure(&[ARM, FEVER]));
        assert_eq!(x.items(f.c(4)), sure(&[ARM]));
        assert_eq!(x.items(f.c(5)), sure(&[ARM]));
        assert_eq!(conflicting(tx, f, HEALTH), 0);

        x.undo_record(&ended, 7).unwrap();
        x.undo_record(&fever, 7).unwrap();
        assert_eq!(x.items(f.c(5)), sure(&[ARM]));
    })
}

// Nghiệm thu P-G14: 1, 4 (chỉ trong Chương này). Không tách khoảng cũ, Hoàn tác gỡ một hàng.
#[test]
fn a_flashback_chapter_leaves_every_other_chapter_alone() {
    check(|tx, f| {
        let x = f.facts(tx);
        let long = x.mark_from(DEAD, f.c(1)).fact_id;
        let before = live_rows(tx);
        for n in [3, 5] {
            let change = x.here(ALIVE, f.chapter(n));
            assert_eq!(change.rows.len(), 1);
            assert_eq!(change.rows[0].before, None);
            assert_eq!(live_rows(tx).len(), before.len() + 1);
            for m in 1..=5 {
                let expected = if m == n { ALIVE } else { DEAD };
                assert_eq!(x.at(f.c(m)), val(expected), "chapter {m}, only in {n}");
            }
            let state = x.state_at(f.c(n), Phase::During).unwrap();
            assert_eq!(state.fact_ids, [change.fact_id]);
            assert_eq!(conflicting(tx, f, "nghe"), 0);
            x.undo_record(&change, 6).unwrap();
            assert_eq!(live_rows(tx), before);
        }
        assert_eq!(live_rows(tx)[0][0], long.as_bytes().to_vec().into());
    })
}

// Nghiệm thu P-G14: 4 (Chương chưa có bản ghi nào; Chương nhiều cảnh là trọn Chương).
#[test]
fn only_here_covers_every_scene_of_its_chapter() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.here(ALIVE, f.chapter(2));
        for (unit, expected) in [
            (f.c(1), Status::Empty),
            (f.s(1), val(ALIVE)),
            (f.s(2), val(ALIVE)),
            (f.c(3), Status::Empty),
        ] {
            assert_eq!(x.at(unit), expected);
        }
        // Khoảng bắt đầu giữa Chương cũng bị đè tới hết Chương, rồi mới có hiệu lực.
        x.record_span(OpId::new(), DEAD, f.s(2), Ongoing, 5)
            .unwrap();
        assert_eq!(x.at(f.s(2)), val(ALIVE));
        assert_eq!(x.at(f.c(3)), val(DEAD));
        let item = &history(tx, f, f, f.context, f.profile, None, false).unwrap()[0];
        assert_eq!((item.start_index, item.end_index), (Some(2), Some(4)));
    })
}

// Nghiệm thu P-G14: 4b
#[test]
fn chapters_written_later_keep_the_long_value() {
    check(|tx, f| {
        let x = f.facts(tx);
        x.mark_from(DEAD, f.c(1));
        x.here(ALIVE, f.chapter(5));
        f.extra = 1;
        let added = Chapter(ChapterId(Uuid::from_u128(7)));
        let x = f.facts(tx);
        assert_eq!(x.at(f.c(5)), val(ALIVE));
        assert_eq!(x.at(added), val(DEAD));
        // Chen một Chương ngay sau: đưa Chương 1 xuống giữa Chương 5 và Chương vừa thêm.
        tx.execute(
            "UPDATE chapter_placements SET sort_key=(SELECT max(sort_key) FROM chapter_placements)||'z'
             WHERE chapter_id=?",
            [f.chapter(1).to_bytes()],
        )
        .unwrap();
        assert_eq!(x.at(f.c(5)), val(ALIVE));
        assert_eq!(x.at(f.c(1)), val(DEAD));
        assert_eq!(x.at(added), val(DEAD));
    })
}

// Nghiệm thu P-G14: 4d, 4e. Khoảng ghi sau đi xuyên qua Chương hồi tưởng, không dừng và không sửa nó.
#[test]
fn later_ranges_pass_through_an_only_here_chapter() {
    check(|tx, f| {
        let x = f.facts(tx);
        let here = x.here(ALIVE, f.chapter(4));
        let long = x.mark_from(DEAD, f.c(1));
        assert_eq!(long.rows.len(), 1);
        assert_eq!(long.rows[0].after.end, Ongoing);
        // Trùng đầu với bản ghi đó thì vẫn là hàng mới.
        let same = x.mark_from(B, f.c(4));
        assert_ne!(same.fact_id, here.fact_id);
        assert_eq!(x.at(f.c(3)), val(DEAD));
        assert_eq!(x.at(f.c(4)), val(ALIVE));
        assert_eq!(x.at(f.c(5)), val(B));
        assert_eq!(conflicting(tx, f, "nghe"), 0);
    })
}

// Nghiệm thu P-G14: 4f. Sửa chuyển được sang trọn Chương khác, không thành khoảng rỗng.
#[test]
fn only_here_holds_one_value_per_chapter() {
    check(|tx, f| {
        let x = f.facts(tx);
        let first = x.here(B, f.chapter(3));
        let before = rows(tx);
        let error = x
            .record_here(OpId::new(), ALIVE, f.chapter(3), 5)
            .unwrap_err();
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail, Some(first.fact_id.to_string()));
        let again = x.here(B, f.chapter(3));
        assert_eq!((again.fact_id, again.rows.len()), (first.fact_id, 0));
        assert_eq!(rows(tx), before);
        let seen = first.rows[0].after.clone();
        x.update_fact(first.fact_id, &seen, B, f.c(4), f.c(4), 6)
            .unwrap();
        assert_eq!((x.at(f.c(3)), x.at(f.c(4))), (Status::Empty, val(B)));

        // Sửa sang Chương đã có điều khác thì ghi được như P-K06 ca 8, chỉ Chương đó Cần đối chiếu.
        let other = x.here(ALIVE, f.chapter(3));
        let seen = other.rows[0].after.clone();
        let moved = x
            .update_fact(other.fact_id, &seen, ALIVE, f.c(4), f.c(4), 6)
            .unwrap();
        let read = [3, 4, 5].map(|n| x.at(f.c(n)));
        assert_eq!(read, [Status::Empty, Status::Conflict, Status::Empty]);
        x.undo_record(&moved, 7).unwrap();
        assert_eq!((x.at(f.c(3)), x.at(f.c(4))), (val(ALIVE), val(B)));

        let long = x.mark_from(DEAD, f.c(1));
        let error = x
            .update_fact(long.fact_id, &long.rows[0].after, DEAD, f.c(1), f.c(1), 6)
            .unwrap_err();
        assert_eq!(error.code, "input.invalid");
        let gone = x.record_here(OpId::new(), B, ChapterId(Uuid::new_v4()), 5);
        assert_eq!(gone.unwrap_err().code, "notfound.object");
    })
}

// Nghiệm thu P-G14: 3
#[test]
fn the_same_thing_twice_is_refused() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let first = x
            .record_span(OpId::new(), FEVER, f.c(1), f.c(4), 5)
            .unwrap();
        let before = rows(tx);
        for result in [
            x.record_from(OpId::new(), FEVER, f.c(3), 5),
            x.record_span(OpId::new(), FEVER, f.c(3), Ongoing, 5),
            x.record_here(OpId::new(), FEVER, f.chapter(3), 5),
        ] {
            let error = result.unwrap_err();
            assert_eq!(error.code, "conflict.state");
            assert_eq!(error.detail, Some(first.fact_id.to_string()));
        }
        assert_eq!(rows(tx), before);
        x.mark_from(FEVER, f.c(4));
        assert_eq!(x.items(f.c(4)), sure(&[FEVER]));
    })
}

// Nghiệm thu P-G14: 3, khi sửa. Đổi chữ hay đổi biên thành trùng một điều đang có cũng bị từ chối.
#[test]
fn an_edit_cannot_repeat_another_thing() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let arm = x.record_span(OpId::new(), ARM, f.c(1), f.c(4), 5).unwrap();
        let fever = x.mark_from(FEVER, f.c(3));
        let later = x.mark_from(ARM, f.c(4));
        let before = rows(tx);
        let edit = |change: &FactChange, value: &str, start, end| {
            x.update_fact(change.fact_id, &change.rows[0].after, value, start, end, 6)
        };
        for (result, holder) in [
            (edit(&fever, ARM, f.c(3), f.c(4)), &arm),
            (edit(&fever, ARM, f.c(4), Ongoing), &later),
            (edit(&arm, ARM, f.c(1), f.c(5)), &later),
            (edit(&later, ARM, f.c(3), Ongoing), &arm),
        ] {
            let error = result.unwrap_err();
            assert_eq!(error.code, "conflict.state");
            assert_eq!(error.detail, Some(holder.fact_id.to_string()));
        }
        assert_eq!(rows(tx), before);

        // Kề nhau không phải chồng nhau; sửa chính nó không tính là trùng.
        edit(&arm, ARM, f.c(2), f.c(4)).unwrap();
        edit(&later, ARM, f.c(4), f.c(5)).unwrap();
        assert_eq!(x.items(f.c(5)), sure(&[FEVER]));
    })
}

// Hai bản ghi đã trùng sẵn (sau gộp hồ sơ, hay trước khi bật nhiều điều) vẫn sửa biên, kết thúc được.
#[test]
fn things_already_repeated_can_still_be_ended() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let ids = [f.c(1), f.c(2)].map(|start| x.seed(FEVER, start, Ongoing));
        for (id, start) in ids.into_iter().zip([f.c(1), f.c(2)]) {
            let seen = FactSnapshot {
                value: FEVER.into(),
                start,
                end: Ongoing,
            };
            x.update_fact(id, &seen, FEVER, start, f.c(4), 6).unwrap();
        }
        assert_eq!(x.items(f.c(3)), sure(&[FEVER]));
        assert_eq!(x.items(f.c(4)), []);
    })
}

// Nghiệm thu P-G14: 4c
#[test]
fn unclear_things_follow_the_certain_ones() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        x.seed(FEVER, f.c(1), Unknown);
        x.seed("null", f.c(3), Ongoing);
        x.seed(ARM, f.c(4), Ongoing);
        assert_eq!(
            x.items(f.c(4)),
            [
                (ARM.to_owned(), None),
                (FEVER.to_owned(), Some("uncertain_boundary")),
                ("null".to_owned(), Some("author_undecided")),
            ]
        );
        assert_eq!(x.at(f.c(4)), val(ARM));
        let shown = f.published(tx, HEALTH, f.chapter(4));
        assert_eq!(shown.status, StateStatus::Value);
        assert_eq!(shown.fact_ids.len(), 3);
        let items = shown.items.unwrap();
        assert_eq!(items[1].status, StateStatus::Undetermined);
        assert_eq!(items[1].value, "sốt");
        // Không điều nào chắc thì mới là chưa xác định.
        assert_eq!(x.at(f.c(3)), Status::Undetermined("uncertain_boundary"));
    })
}

// Nghiệm thu P-G14: 5. Bản ghi đi theo Chương, không mở việc nào; Chương mất thì các Chương khác yên.
#[test]
fn only_here_follows_its_chapter() {
    with_story(|vault, story, f| {
        run_write(vault, |tx| {
            f.facts(tx).mark_from(DEAD, f.c(1));
            f.facts(tx).here(ALIVE, f.chapter(3));
            Ok(())
        });
        let request = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: Some(f.context),
            chapter_id: f.chapter(3),
            volume_id: None,
            before_chapter_id: Some(f.chapter(5)),
        };
        lib_chapter_move_with_hooks(vault, request, 6, &[&FactsShift(f, f)]).unwrap();
        run_write(vault, |tx| {
            let x = f.facts(tx);
            let reviews: i64 = tx.query_row(
                "SELECT count(*) FROM review_queue WHERE source_part='m07_moc'",
                [],
                |r| r.get(0),
            )?;
            assert_eq!(reviews, 0);
            for (n, expected) in [(1, DEAD), (4, DEAD), (3, ALIVE), (5, DEAD)] {
                assert_eq!(x.at(f.c(n)), val(expected), "chapter {n}");
            }
            recheck_cases::chapter_state(tx, f, 3, "archived");
            for n in [1, 4, 5] {
                assert_eq!(x.at(f.c(n)), val(DEAD), "chapter {n}");
            }
            Ok(())
        });
    })
}

// Nghiệm thu P-G14: 6
#[test]
fn every_gap_carries_the_value_of_the_profile() {
    check(|tx, f| {
        for (code, many) in [("nghe", false), (HEALTH, true)] {
            if many {
                f.set_many(tx, true);
                tx.execute("UPDATE wiki_attributes SET attribute_code=?", [HEALTH])
                    .unwrap();
            } else {
                f.set_base(tx, code, B);
            }
            let mut x = f.facts(tx);
            x.attribute_code = code;
            x.record_span(OpId::new(), A, f.c(3), f.c(4), 5).unwrap();
            for n in [1, 2, 4, 5] {
                let shown = f.published(tx, code, f.chapter(n));
                assert_eq!(shown.status, StateStatus::Empty);
                assert_eq!(shown.base, Some("buôn ghe".into()), "chapter {n}");
                assert_eq!(shown.items, many.then(Vec::new));
            }
            let covered = f.published(tx, code, f.chapter(3));
            // P-G79 ca 1: trường nhiều điều có giá trị chung cả ở chỗ có bản ghi.
            let base = many.then(|| "buôn ghe".into());
            assert_eq!((covered.status, covered.base), (StateStatus::Value, base));
        }
    })
}

// Nghiệm thu P-G14: 7, 10. Trường một giá trị trả đúng bốn khóa cũ; trường nhiều điều chỉ thêm khóa.
#[test]
fn single_fields_keep_the_old_shape() {
    check(|tx, f| {
        f.set_many(tx, false);
        let x = f.health(tx);
        x.mark_from(ARM, f.c(1));
        x.mark_from(FEVER, f.c(3));
        assert_eq!(x.at(f.c(1)), val(ARM));
        assert_eq!(x.at(f.c(3)), val(FEVER));
        let keys = |state: &moc::StateAt| {
            let json = serde_json::to_value(state).unwrap();
            json.as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<Vec<_>>()
        };
        let mut old = keys(&f.published(tx, HEALTH, f.chapter(3)));
        old.sort();
        assert_eq!(old, ["fact_ids", "reason", "status", "value"]);
        f.set_many(tx, true);
        assert!(keys(&f.published(tx, HEALTH, f.chapter(3))).contains(&"items".to_owned()));
    })
}

// Bất biến 4: đổi từ nhiều về một không mất hàng nào, chỗ chồng nhau ra Cần đối chiếu.
#[test]
fn turning_many_off_shows_the_overlap() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        x.mark_from(ARM, f.c(1));
        x.mark_from(FEVER, f.c(4));
        let before = rows(tx);
        f.set_many(tx, false);
        assert_eq!(rows(tx), before);
        assert_eq!((x.at(f.c(3)), x.at(f.c(4))), (val(ARM), Status::Conflict));
        assert_eq!(conflicting(tx, f, HEALTH), 2);
        // Chương hồi tưởng che chỗ chồng cuối cùng thì không còn đơn vị nào Cần đối chiếu.
        x.here(ALIVE, f.chapter(4));
        assert_eq!(conflicting(tx, f, HEALTH), 2, "chapter 5 still overlaps");
        x.here(ALIVE, f.chapter(5));
        assert_eq!(conflicting(tx, f, HEALTH), 0);
        assert!((1..=5).all(|n| x.at(f.c(n)) != Status::Conflict));
    })
}

// Nghiệm thu P-G14: 8. Trường một giá trị thì vẫn nối chuỗi, bản ghi trọn Chương không cắt ai.
#[test]
fn merging_profiles_keeps_both_sides() {
    for many in [true, false] {
        with_story(|vault, story, f| {
            f.apart = true;
            run_write(vault, |tx| {
                f.set_many(tx, many);
                let x = f.health(tx);
                let mut other = f.health(tx);
                other.profile_id = f.old;
                other.mark_from(ARM, f.c(1));
                x.here(ALIVE, f.chapter(3));
                x.mark_from(FEVER, f.c(4));
                let op = ProfileMerge {
                    op_id: OpId::new(),
                    scope_id: story.0,
                    source: f.old,
                    destination: f.profile,
                    now: 6,
                };
                let before = rows(tx);
                let part = FactsMerge(f, f).merge(tx, &op).unwrap();
                f.apart = false;
                let x = f.health(tx);
                if many {
                    assert_eq!(x.items(f.c(1)), sure(&[ARM]));
                    assert_eq!(x.items(f.c(3)), sure(&[ARM, ALIVE]));
                    assert_eq!(x.items(f.c(5)), sure(&[ARM, FEVER]));
                } else {
                    let read = [1, 2, 3, 4, 5].map(|n| x.at(f.c(n)));
                    assert_eq!(read, [ARM, ARM, ALIVE, FEVER, FEVER].map(val));
                }
                FactsMerge(f, f).undo(tx, &op, &part.log).unwrap();
                assert_eq!(rows(tx), before);
                Ok(())
            })
        })
    }
}

// Nghiệm thu P-G14: 9
#[test]
fn sending_again_writes_once() {
    check(|tx, f| {
        f.set_many(tx, true);
        let x = f.health(tx);
        let (from, here) = (OpId::new(), OpId::new());
        for turn in 0..2 {
            let a = x.record_from(from, ARM, f.c(1), 5).unwrap();
            let b = x.record_here(here, FEVER, f.chapter(3), 5).unwrap();
            assert_eq!((a.fact_id, b.fact_id), (from.0, here.0));
            assert_eq!(a.rows.len() + b.rows.len(), if turn == 0 { 2 } else { 0 });
        }
        assert_eq!(rows(tx).len(), 2);
        let other = x.record_here(here, ALIVE, f.chapter(3), 5);
        assert_eq!(other.unwrap_err().code, "conflict.state");
    })
}

// Tìm theo khoảng khớp với tra tại mốc ở mọi đơn vị, cho cả hai loại trường.
#[test]
fn queries_agree_with_every_unit() {
    check(|tx, f| {
        for many in [false, true] {
            f.set_many(tx, many);
            let x = f.health(tx);
            tx.execute("DELETE FROM moc_fact_states", []).unwrap();
            x.seed(ARM, f.c(1), f.c(5));
            x.seed(FEVER, f.c(4), Unknown);
            x.seed(ALIVE, f.c(2), f.c(2));
            x.seed(ARM, f.c(4), Ongoing);
            let ask = |unit: Bound, mode| {
                let (chapter, scene) = match unit {
                    Chapter(c) => (Some(c), None),
                    Scene(s) => (None, Some(s)),
                    _ => unreachable!(),
                };
                f.moc()
                    .states_query(
                        tx,
                        StatesQueryRequest {
                            context_id: f.context,
                            attribute_code: HEALTH.into(),
                            value: None,
                            from_chapter_id: chapter,
                            from_scene_id: scene,
                            to_chapter_id: chapter,
                            to_scene_id: scene,
                            mode,
                        },
                    )
                    .unwrap()
            };
            for unit in [f.c(1), f.s(1), f.s(2), f.c(3), f.c(4), f.c(5)] {
                let reading = x.read_at(unit, Phase::During).unwrap();
                let mut expected: Vec<String> = match (&reading.items, &reading.state.status) {
                    (Some(items), _) => items
                        .iter()
                        .filter(|i| i.reason.is_none())
                        .map(|i| i.value.to_string())
                        .collect(),
                    (None, Status::Value(value)) => vec![value.to_string()],
                    _ => vec![],
                };
                expected.sort();
                for mode in [QueryMode::Sometime, QueryMode::Throughout] {
                    let found = ask(unit, mode);
                    let mut values: Vec<_> =
                        found.hits.iter().map(|h| h.value.to_string()).collect();
                    values.sort();
                    assert_eq!(values, expected, "many {many}, {unit:?}");
                    let unclear = match &reading.items {
                        Some(items) => items.iter().any(|i| i.reason.is_some()),
                        None => matches!(
                            reading.state.status,
                            Status::Undetermined(_) | Status::Conflict
                        ),
                    };
                    assert_eq!(!found.unresolved.is_empty(), unclear);
                }
            }
        }
    })
}

// Miền hỗ trợ P-G14: 20 điều cùng lúc, 5.000 dữ kiện của một hồ sơ.
#[test]
fn twenty_things_among_five_thousand() {
    check(|tx, f| {
        f.set_many(tx, true);
        f.extra = 250;
        let x = f.health(tx);
        let units = f
            .narrative_units(
                tx,
                NarrativeUnitsRequest {
                    context_id: f.context,
                    from_chapter_id: None,
                    to_chapter_id: None,
                },
            )
            .unwrap();
        tx.pragma_update(None, "defer_foreign_keys", true).unwrap();
        for unit in &units[6..256] {
            for n in 0..20 {
                let chapter = Chapter(unit.chapter_id.unwrap());
                x.seed(&format!("\"{n}\""), chapter, chapter);
            }
        }
        let last = Chapter(units[255].chapter_id.unwrap());
        assert_eq!(x.items(last).len(), 20);
        let items = history(tx, f, f, f.context, f.profile, Some(HEALTH), false).unwrap();
        assert_eq!(items.len(), 5000);
        // Chương giả không có trong kho, dọn trước khi giao dịch khép.
        tx.execute("DELETE FROM moc_fact_states", []).unwrap();
    })
}
