//! P-G13 · Dời, Lưu trữ Chương và cảnh mở hoặc đóng việc ở Cần xử lý. Số Chương tính từ 1.
use super::ranks::{Line, flag, merge_request};
use super::transfer::*;
use super::*;
use crate::{
    common::id::{ChapterId, ContextId, StoryId},
    contracts::{
        profile_merge::ProfileMergeHook,
        scene_change::{SceneChange, SceneChangeHook},
    },
    foundation::n2_library::{
        LifecycleReq, NarrativeChangeHook, archive_chapter, lib_chapter_move_with_hooks,
        restore_chapter,
    },
};

#[derive(Debug, PartialEq)]
struct Job {
    relation: Uuid,
    target: Uuid,
    state: String,
    reason: String,
}

impl Fixture {
    fn shift_with(&self, line: &Line, chapter: usize, before: Option<usize>) {
        let id = |n: usize| ChapterId(self.chapters[n - 1]);
        let req = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: StoryId(self.scope),
            context_id: None,
            chapter_id: id(chapter),
            volume_id: None,
            before_chapter_id: before.map(id),
        };
        lib_chapter_move_with_hooks(&self.vault, req, 6, &[&RelationsShift(line)]).unwrap();
    }
    /// Dời Chương tới ngay trước Chương `before`.
    fn shift(&self, chapter: usize, before: usize) {
        self.shift_with(&self.line(), chapter, Some(before));
    }
    fn lifecycle(&self, chapter: usize, archived: bool) {
        let req = LifecycleReq {
            op_id: OpId::new(),
            story_id: StoryId(self.scope),
            context_id: None,
            id: ChapterId(self.chapters[chapter - 1]),
        };
        let line = self.line();
        let hooks: [&dyn NarrativeChangeHook; 1] = [&RelationsShift(&line)];
        if archived {
            archive_chapter(&self.vault, req, 7, &hooks).unwrap();
        } else {
            restore_chapter(&self.vault, req, false, 8, &hooks).unwrap();
        }
    }
    fn jobs(&self) -> Vec<Job> {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.prepare(
                    "SELECT json_extract(payload,'$.relation_id'),target_id,state,
                       json_extract(payload,'$.reason') FROM review_queue
                     WHERE source_part='m03_rel' AND item_kind='rel_shift_impact'
                       AND dedupe_key='rel_shift:'||json_extract(payload,'$.relation_id')
                     ORDER BY rowid",
                )?
                .query_map([], |r| {
                    Ok(Job {
                        relation: Uuid::parse_str(&r.get::<_, String>(0)?).unwrap(),
                        target: Uuid::from_bytes(r.get(1)?),
                        state: r.get(2)?,
                        reason: r.get(3)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?)
            })
            .unwrap()
    }
    fn job(&self, relation: Uuid, state: &str, reason: &str) -> Job {
        Job {
            relation,
            target: self.wiki.0[LETTER],
            state: state.into(),
            reason: reason.into(),
        }
    }
    /// Tác giả bỏ qua mọi việc đang mở.
    fn dismiss(&self) {
        self.write(
            "UPDATE review_queue SET state='dismissed',closed_by='author' WHERE state='open'",
        );
    }
    /// Tác giả đánh dấu xong mọi việc đang mở, như `lib_review_resolve` ghi.
    fn finish(&self) {
        self.write(
            "UPDATE review_queue SET state='done',closed_by='author',resolved_utc_ms=9
             WHERE state='open'",
        );
    }
    /// Số việc do app đóng vì lý do đã hết.
    fn settled_by_app(&self) -> i64 {
        self.vault
            .read(DbFile::Workspace, |c| {
                let sql = "SELECT count(*) FROM review_queue WHERE closed_by='app'";
                Ok(c.query_row(sql, [], |r| r.get(0))?)
            })
            .unwrap()
    }
    /// Trạng thái và lý do của việc đầu tiên.
    fn first_job(&self) -> (String, String) {
        let job = self.jobs().swap_remove(0);
        (job.state, job.reason)
    }
    fn write(&self, sql: &str) {
        self.vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute(sql, [])?))
            .unwrap();
    }
}

/// Cha Hạnh giữ tới Chương 8, Ông Sáu giữ từ Chương 9 tới hết `last`.
fn letter(last: Option<usize>) -> (Fixture, Uuid, Uuid) {
    let f = ready();
    let hanh = f.holds(HANH, vec![f.range(1, 8)]);
    let sau = f.holds(SAU, vec![last.map_or(f.since(9), |last| f.range(9, last))]);
    (f, hanh, sau)
}

// Nghiệm thu P-G13 ca 1, 8: dời Chương 9 ra sau Chương 13, bỏ qua, dời tiếp, rồi dời về.
#[test]
fn a_reversed_holding_opens_one_job_until_it_is_fixed() {
    let (f, hanh, sau) = letter(Some(13));
    let rows = || [hanh, sau].map(|id| get_relation(&f.vault, f.context, id).unwrap());
    let before = rows();
    f.shift(9, 14);
    assert_eq!(f.jobs(), [f.job(sau, "open", "empty_range")]);
    f.dismiss();
    f.shift(9, 16);
    assert_eq!(f.jobs(), [f.job(sau, "dismissed", "empty_range")]);
    f.shift(9, 10);
    assert_eq!(f.jobs()[0].state, "done");
    f.shift(9, 14);
    assert_eq!(f.jobs(), [f.job(sau, "open", "empty_range")]);
    // Quan hệ giữ nguyên như tác giả ghi.
    assert_eq!(rows(), before);
}

// Nghiệm thu P-G13 ca 7: Lưu trữ rồi khôi phục Chương là biên của cả hai lần giữ.
#[test]
fn a_missing_boundary_opens_one_job_per_relation() {
    let f = ready();
    let hanh = f.holds(HANH, vec![f.range(1, 8)]);
    let other = f
        .add(&f.edge(
            "kính trọng",
            HANH,
            SAU,
            vec![f.range(8, 12), f.range(20, 22)],
        ))
        .unwrap();
    f.lifecycle(8, true);
    let mut expected = vec![
        f.job(hanh, "open", "boundary_missing"),
        Job {
            // Loại không giới hạn thì trỏ đầu nguồn.
            target: f.wiki.0[HANH],
            ..f.job(other, "open", "boundary_missing")
        },
    ];
    expected.sort_by_key(|j| j.relation);
    assert_eq!(f.jobs(), expected);
    f.lifecycle(8, false);
    assert!(f.jobs().iter().all(|j| j.state == "done"));
}

// Nghiệm thu P-G13 ca 7b: dời Chương 8 ra sau Chương 10 thì hai người cùng giữ Chương 9, 10.
#[test]
fn two_holders_at_once_is_a_conflict() {
    let (f, hanh, _) = letter(Some(13));
    f.shift(8, 11);
    assert_eq!(f.jobs(), [f.job(hanh, "open", "conflict")]);
    f.shift(8, 9);
    assert_eq!(f.jobs()[0].state, "done");
}

// Nghiệm thu P-G13 ca 7b, kề bên: loại chỉ nhắc và loại không giới hạn không mở việc.
#[test]
fn types_that_only_remind_open_no_conflict() {
    let f = ready();
    for name in [MASTER, "kính trọng"] {
        f.add(&f.edge(name, 0, 2, vec![f.range(1, 8)])).unwrap();
        f.add(&f.edge(name, 1, 2, vec![f.range(9, 13)])).unwrap();
    }
    f.shift(8, 11);
    f.shift(8, 9);
    f.shift(8, 3);
    assert_eq!(f.jobs(), []);
}

// Nghiệm thu P-G13 ca 7c, 8: Ông Sáu còn giữ tiếp, Chương 10 đến 13 thành không ai giữ.
#[test]
fn a_new_open_place_between_two_holdings_is_a_gap() {
    let (f, _, sau) = letter(None);
    f.shift(9, 14);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    f.shift(9, 16);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    f.dismiss();
    f.shift(9, 18);
    assert_eq!(f.jobs(), [f.job(sau, "dismissed", "gap")]);
    f.shift(9, 10);
    assert_eq!(f.jobs()[0].state, "done");
}

// Nghiệm thu P-G13 ca 7c, kề bên: Chương 8 là biên cuối dời lên trước; không có lần giữ sau thì thôi.
#[test]
fn a_gap_needs_a_holding_on_both_sides() {
    let (f, hanh, _) = letter(None);
    f.shift(8, 5);
    assert_eq!(f.jobs(), [f.job(hanh, "open", "gap")]);

    let f = ready();
    f.holds(HANH, vec![f.range(1, 8)]);
    f.shift(8, 5);
    assert_eq!(f.jobs(), []);
}

// Nghiệm thu P-G13 ca 7g, bất biến 4: dời biên của bên kia tới sát thì việc của bên này tự đóng.
#[test]
fn closing_the_gap_from_the_other_side_settles_the_job() {
    for close in [
        None,
        Some(Fixture::dismiss as fn(&Fixture)),
        Some(Fixture::finish),
    ] {
        let (f, _, sau) = letter(None);
        f.shift(9, 14);
        if let Some(close) = close {
            close(&f);
        }
        f.shift(8, 9);
        assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
        assert_eq!(f.settled_by_app(), 1);
        // Hở lại do chính Ông Sáu thì báo lại, kể cả khi lần trước tác giả đã bỏ qua.
        f.shift(9, 16);
        assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    }

    // Dời lại gần nhưng còn hở Chương 13 thì việc giữ nguyên.
    let (f, _, sau) = letter(None);
    f.shift(9, 14);
    f.shift(8, 13);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
}

// Nghiệm thu P-G13 ca 7g, kề bên: Chương trống được dời đi hoặc cất, không quan hệ nào có biên ở đó.
#[test]
fn a_gap_without_chapters_left_settles_the_job() {
    let (f, _, sau) = letter(None);
    f.shift(9, 12);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    f.lifecycle(10, true);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    f.shift(11, 20);
    assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
    // Lấy Chương 10 lại thì hở, nhưng không biên nào bị động tới nên không mở việc.
    f.lifecycle(10, false);
    assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
}

// Nghiệm thu P-G13 ca 7g, kề bên: cất biên của bên kia thì chưa biết chắc nên việc giữ nguyên.
#[test]
fn archiving_the_other_boundary_keeps_the_job_until_it_is_known() {
    let (f, hanh, sau) = letter(None);
    f.shift(9, 14);
    f.lifecycle(8, true);
    let both = |hanh_state| {
        [
            f.job(sau, "open", "gap"),
            f.job(hanh, hanh_state, "boundary_missing"),
        ]
    };
    assert_eq!(f.jobs(), both("open"));
    f.lifecycle(8, false);
    assert_eq!(f.jobs(), both("done"));
    // Các Chương trống đi hết trong lúc Chương 8 đang cất: lấy lại thì mới đóng.
    f.lifecycle(8, true);
    for chapter in 10..14 {
        f.shift(chapter, 20);
    }
    assert_eq!(f.jobs(), both("open"));
    f.lifecycle(8, false);
    assert_eq!(f.first_job(), ("done".into(), "gap".into()));
}

// Nghiệm thu P-G13 ca 7g: quan hệ không bị động tới thì không có việc mới, việc đã bỏ qua không mở lại.
#[test]
fn an_untouched_relation_never_gets_or_reopens_a_job() {
    let (f, hanh, sau) = letter(None);
    f.shift(9, 14);
    f.dismiss();
    // Chương 8 ra sau Chương 9: hai người cùng giữ, chỉ Cha Hạnh có biên bị dời.
    f.shift(8, 16);
    assert_eq!(
        f.jobs(),
        [
            f.job(sau, "dismissed", "gap"),
            f.job(hanh, "open", "conflict")
        ]
    );
    // Việc của Cha Hạnh vì trùng người; hết trùng mà hở thì chỉ Ông Sáu, bên bị dời, có việc.
    let (f, hanh, sau) = letter(None);
    f.shift(8, 11);
    f.shift(9, 14);
    assert_eq!(
        f.jobs(),
        [f.job(hanh, "done", "conflict"), f.job(sau, "open", "gap")]
    );
}

// Nghiệm thu P-G13 ca 7d: hở sẵn từ Chương 10 đến 13.
#[test]
fn an_open_place_that_was_already_there_is_silent() {
    let f = ready();
    f.holds(HANH, vec![f.range(1, 9)]);
    f.holds(SAU, vec![f.since(14)]);
    f.shift(9, 6);
    f.shift(9, 12);
    assert_eq!(f.jobs(), []);
}

// Nghiệm thu P-G13 Hợp đồng: lần giữ chưa rõ biên có thể lấp chỗ hở nên không báo.
#[test]
fn an_uncertain_holding_may_fill_the_gap() {
    let (f, _, _) = letter(None);
    let unknown = Span {
        period: Period::Between {
            start: Bound::Unknown,
            end: Bound::Unknown,
        },
        ..f.range(1, 1)
    };
    f.holds(BA, vec![unknown]);
    f.shift(9, 14);
    assert_eq!(f.jobs(), []);
}

// Nghiệm thu P-G13 bất biến 3 (P-M69 luật 6): tác giả sửa, gỡ, chuyển thì việc theo kịp.
#[test]
fn editing_settles_the_open_job_without_opening_new_ones() {
    let (f, _, sau) = letter(Some(13));
    f.shift(9, 14);
    replace_spans(&f.vault, f.context, sau, &[f.range(10, 13)]).unwrap();
    assert_eq!(f.jobs()[0].state, "done");

    let (f, _, sau) = letter(Some(13));
    f.shift(9, 14);
    remove_relation(&f.vault, f.context, OpId::new(), sau, &[], 9).unwrap();
    assert_eq!(f.jobs()[0].state, "done");

    // Hai người cùng giữ: gỡ bên kia thì việc của bên này cũng hết.
    let (f, hanh, sau) = letter(Some(13));
    f.shift(8, 11);
    assert_eq!(f.jobs(), [f.job(hanh, "open", "conflict")]);
    remove_relation(&f.vault, f.context, OpId::new(), sau, &[], 9).unwrap();
    assert_eq!(f.jobs()[0].state, "done");

    // Gỡ cả loại.
    let (f, _, _) = letter(Some(13));
    f.shift(9, 14);
    let ty = f.ty(HOLD);
    remove_type(
        &f.vault,
        &f.wiki,
        OpId::new(),
        ty,
        RemovalMode::RemoveAll,
        9,
    )
    .unwrap();
    assert_eq!(f.jobs()[0].state, "done");
}

// Nghiệm thu P-G13 bất biến 3 (P-M69 luật 6): thêm hoặc lấy lại quan hệ lấp chỗ hở thì việc đóng.
#[test]
fn adding_or_restoring_a_holding_settles_the_open_job() {
    for dismissed in [false, true] {
        let (f, _, sau) = letter(None);
        f.shift(9, 14);
        if dismissed {
            f.dismiss();
        }
        // Lấp một phần thì Chương 12, 13 vẫn hở.
        let part = f.holds(BA, vec![f.range(10, 11)]);
        let state = if dismissed { "dismissed" } else { "open" };
        assert_eq!(f.jobs(), [f.job(sau, state, "gap")]);
        remove_relation(&f.vault, f.context, OpId::new(), part, &[], 9).unwrap();
        f.holds(BA, vec![f.range(10, 13)]);
        assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
    }

    let (f, _, sau) = letter(None);
    f.shift(9, 14);
    let filler = f.holds(BA, vec![f.range(10, 13)]);
    remove_relation(&f.vault, f.context, OpId::new(), filler, &[], 9).unwrap();
    f.shift(9, 10);
    f.shift(9, 14);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    restore_removed(&f.vault, f.context, OpId::new(), filler, 9).unwrap();
    assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
    // Gỡ lại thì hở như cũ, nhưng tác giả tự gỡ nên chờ lượt dời sau.
    remove_relation(&f.vault, f.context, OpId::new(), filler, &[], 9).unwrap();
    assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
}

// Nghiệm thu P-G13 bất biến 3, kề bên: khôi phục một loại kéo quan hệ của nó ra khỏi «đang giữ».
#[test]
fn restoring_a_type_settles_the_open_job() {
    let (f, _, _) = letter(None);
    let custom = CreateRelationType {
        scope_id: f.scope,
        family_no: Some(9),
        name: "giữ hộ".into(),
        inverse_name: None,
        from_types: vec![],
        to_types: vec![],
        directed: true,
        half_edge: false,
        max_count: None,
        max_side: None,
        important: false,
        must_coexist: false,
        acyclic: false,
        transitive: false,
        min_age_gap: None,
        variants: None,
    };
    let ty = create_relation_type(&f.vault, custom, 3).unwrap();
    f.shift(9, 14);
    f.add(&Relation {
        type_id: ty,
        ..f.edge(HOLD, BA, LETTER, vec![f.range(10, 13)])
    })
    .unwrap();
    assert_eq!(f.first_job(), ("open".into(), "gap".into()));
    let mode = RemovalMode::Convert {
        to: f.ty(HOLD),
        reversed: vec![],
        kept: vec![],
    };
    remove_type(&f.vault, &f.wiki, OpId::new(), ty, mode, 9).unwrap();
    assert_eq!(f.first_job(), ("done".into(), "gap".into()));
    // Chương 9 lên trước Chương 12: Ông Sáu và Chú Ba cùng giữ tới Chương 13.
    f.shift(9, 12);
    assert_eq!(f.first_job(), ("open".into(), "conflict".into()));
    restore_type(&f.vault, OpId::new(), ty, 9).unwrap();
    assert_eq!(f.first_job().0, "done");
}

// Nghiệm thu P-G13 bất biến 3 (P-M69 luật 4): tác giả đánh dấu xong, sửa, rồi lỗi trở lại.
#[test]
fn a_finished_job_reopens_when_the_reason_returns() {
    let (f, _, sau) = letter(Some(13));
    f.shift(9, 14);
    f.finish();
    replace_spans(&f.vault, f.context, sau, &[f.range(10, 13)]).unwrap();
    f.shift(10, 14);
    assert_eq!(f.jobs(), [f.job(sau, "open", "empty_range")]);

    // Chưa sửa gì mà dời tiếp, lý do như cũ: vẫn là việc đã xong.
    f.finish();
    f.shift(10, 16);
    assert_eq!(f.jobs(), [f.job(sau, "done", "empty_range")]);

    // Gỡ rồi lấy lại cũng là đã hết lý do.
    remove_relation(&f.vault, f.context, OpId::new(), sau, &[], 9).unwrap();
    restore_removed(&f.vault, f.context, OpId::new(), sau, 9).unwrap();
    assert_eq!(f.jobs(), [f.job(sau, "done", "empty_range")]);
    f.shift(10, 18);
    assert_eq!(f.jobs(), [f.job(sau, "open", "empty_range")]);
}

// Nghiệm thu P-G13 bất biến 3 (P-M69 luật 4), kề bên: cùng luật cho chỗ hở.
#[test]
fn a_finished_gap_stays_finished_until_it_is_filled() {
    let (f, _, sau) = letter(None);
    f.shift(9, 14);
    f.finish();
    f.shift(9, 16);
    assert_eq!(f.jobs(), [f.job(sau, "done", "gap")]);
    assert_eq!(f.settled_by_app(), 0);
    let filler = f.holds(BA, vec![f.range(10, 15)]);
    remove_relation(&f.vault, f.context, OpId::new(), filler, &[], 9).unwrap();
    f.shift(9, 10);
    f.shift(9, 14);
    assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
}

// Nghiệm thu P-G13 ca 7, 7c: cất rồi khôi phục Chương là biên của lần giữ đang hở.
#[test]
fn a_gap_survives_archiving_its_boundary() {
    let (f, _, sau) = letter(None);
    f.shift(9, 14);
    for _ in 0..2 {
        f.lifecycle(9, true);
        assert_eq!(f.jobs(), [f.job(sau, "open", "boundary_missing")]);
        f.lifecycle(9, false);
        assert_eq!(f.jobs(), [f.job(sau, "open", "gap")]);
    }
    // Hết hở trong lúc Chương đang cất thì khôi phục xong là hết việc.
    f.lifecycle(9, true);
    f.holds(BA, vec![f.range(10, 13)]);
    f.lifecycle(9, false);
    assert_eq!(f.first_job().0, "done");

    // Ca 7d: hở sẵn do tác giả ghi thì cất và khôi phục không sinh việc chỗ hở.
    let f = ready();
    f.holds(HANH, vec![f.range(1, 9)]);
    f.holds(SAU, vec![f.since(14)]);
    f.lifecycle(14, true);
    f.lifecycle(14, false);
    assert_eq!(f.first_job(), ("done".into(), "boundary_missing".into()));
}

// Nghiệm thu P-G13 ca 9: gộp cất quan hệ trùng thì việc của nó đóng, hoàn tác thì trở lại.
#[test]
fn merging_settles_the_job_of_a_folded_relation() {
    for (state, close) in [
        ("open", None),
        ("dismissed", Some(Fixture::dismiss as fn(&Fixture))),
        ("done", Some(Fixture::finish as fn(&Fixture))),
    ] {
        let f = ready();
        let same = |who| {
            f.add(&f.edge("đối đầu", who, BA, vec![f.range(9, 13)]))
                .unwrap()
        };
        let pair = [same(HANH), same(SAU)];
        f.shift(9, 14);
        if let Some(close) = close {
            close(&f);
        }
        let before = f.jobs();
        assert_eq!(before.len(), 2);
        assert!(before.iter().all(|j| j.state == state));
        let op = merge_request(&f);
        let log = f
            .vault
            .write(DbFile::Workspace, |tx| {
                Ok(RelationMerge(&f.wiki).merge(tx, &op)?.log)
            })
            .unwrap();
        let folded = pair.into_iter().find(|id| !f.is_active(*id)).unwrap();
        for job in f.jobs() {
            let expected = if job.relation == folded {
                "done"
            } else {
                state
            };
            assert_eq!(job.state, expected);
        }
        assert_eq!(f.settled_by_app(), 1);
        f.vault
            .write(DbFile::Workspace, |tx| {
                RelationMerge(&f.wiki).undo(tx, &op, &log)
            })
            .unwrap();
        assert_eq!(f.jobs(), before);
        assert_eq!(f.settled_by_app(), 0);
    }
}

// Nghiệm thu P-G13 ca 9, kề bên: Chương về chỗ cũ giữa lúc gộp và hoàn tác thì việc không trở lại.
#[test]
fn undoing_a_merge_does_not_revive_a_settled_job() {
    let f = ready();
    for who in [HANH, SAU] {
        f.add(&f.edge("đối đầu", who, BA, vec![f.range(9, 13)]))
            .unwrap();
    }
    f.shift(9, 14);
    let op = merge_request(&f);
    let log = f
        .vault
        .write(DbFile::Workspace, |tx| {
            Ok(RelationMerge(&f.wiki).merge(tx, &op)?.log)
        })
        .unwrap();
    f.shift(9, 10);
    f.vault
        .write(DbFile::Workspace, |tx| {
            RelationMerge(&f.wiki).undo(tx, &op, &log)
        })
        .unwrap();
    assert!(f.jobs().iter().all(|j| j.state == "done"));
}

// Nghiệm thu P-G13 ca 9, kèm nhật ký gộp ghi trước phiếu.
#[test]
fn merging_profiles_moves_the_job_and_undo_returns_it() {
    let f = ready();
    let r = f
        .add(&f.edge("đang ở", HANH, BA, vec![f.range(9, 13)]))
        .unwrap();
    f.shift(9, 14);
    let at = |who: usize| Job {
        target: f.wiki.0[who],
        ..f.job(r, "open", "empty_range")
    };
    assert_eq!(f.jobs(), [at(HANH)]);
    let op = merge_request(&f);
    f.vault
        .write(DbFile::Workspace, |tx| {
            let part = RelationMerge(&f.wiki).merge(tx, &op)?;
            assert!(part.log.get("reviews").is_some());
            Ok(part.log)
        })
        .map(|log| {
            assert_eq!(f.jobs(), [at(SAU)]);
            f.vault
                .write(DbFile::Workspace, |tx| {
                    RelationMerge(&f.wiki).undo(tx, &op, &log)
                })
                .unwrap();
        })
        .unwrap();
    assert_eq!(f.jobs(), [at(HANH)]);
}

// Nghiệm thu P-G13 ca 10: tắt Quan hệ thì dời Chương vẫn chạy, không đổi việc nào.
#[test]
fn moves_chapters_silently_when_the_feature_is_off() {
    let (f, _, _) = letter(Some(13));
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.rel", false);
            Ok(())
        })
        .unwrap();
    f.shift(9, 14);
    assert_eq!(f.jobs(), []);
    // Bật lại rồi xét cả ngữ cảnh: mở việc vì khoảng đảo, chạy lại không ghi gì.
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.rel", true);
            let line = f.line();
            RelationsShift(&line).recalculate(tx, ContextId(f.context), 9)?;
            let changes = tx.total_changes();
            RelationsShift(&line).recalculate(tx, ContextId(f.context), 10)?;
            assert_eq!(tx.total_changes(), changes);
            Ok(())
        })
        .unwrap();
    assert_eq!(f.jobs().len(), 1);
}

// Nghiệm thu P-G13 Hợp đồng: xét lại cả ngữ cảnh không mở việc vì chỗ hở hay trùng người.
#[test]
fn rechecking_opens_no_gap_or_conflict() {
    for (chapter, before) in [(9, 14), (8, 11)] {
        let (f, _, _) = letter(None);
        f.shift(chapter, before);
        assert_eq!(f.jobs().len(), 1);
        f.write("DELETE FROM review_queue");
        f.vault
            .write(DbFile::Workspace, |tx| {
                RelationsShift(&f.line()).recalculate(tx, ContextId(f.context), 9)
            })
            .unwrap();
        assert_eq!(f.jobs(), []);
    }
}

// Nghiệm thu P-G13 Hợp đồng: biên cảnh. Timeline tắt thì giữ nguyên việc, dời cảnh chỉ xét biên.
#[test]
fn scene_boundaries_follow_the_timeline() {
    let f = ready();
    let line = Line(f.chapters[8], [Uuid::new_v4(), Uuid::new_v4()]);
    let span = |scene: Uuid| Span {
        period: Period::Between {
            start: Bound::Scene(scene),
            end: Bound::Chapter(f.chapters[12]),
        },
        ..f.range(1, 1)
    };
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "tl.lin", true);
            for id in line.1 {
                create_object(tx, id, "tl_scene", Some(f.scope), 1)?;
            }
            Ok(())
        })
        .unwrap();
    let held = f.holds(HANH, vec![span(line.1[1])]);
    let scene = |line: &Line, scenes: &[Uuid]| {
        f.vault
            .write(DbFile::Workspace, |tx| {
                let change = SceneChange {
                    context_id: ContextId(f.context),
                    scenes,
                    before: &[],
                    after: &[],
                    now: 9,
                };
                SceneChangeHook::apply(&RelationsShift(line), tx, &change)
            })
            .unwrap();
    };
    // Cảnh sang Chương 20, sau biên cuối.
    let late = Line(f.chapters[19], line.1);
    scene(&late, &line.1);
    assert_eq!(f.jobs(), [f.job(held, "open", "empty_range")]);
    // Cảnh không còn trong mạch.
    let gone = Line(f.chapters[8], [line.1[0], Uuid::new_v4()]);
    scene(&gone, &line.1);
    assert_eq!(f.jobs(), [f.job(held, "open", "boundary_missing")]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "tl.lin", false);
            Ok(())
        })
        .unwrap();
    scene(&line, &line.1);
    assert_eq!(f.jobs(), [f.job(held, "open", "boundary_missing")]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "tl.lin", true);
            Ok(())
        })
        .unwrap();
    scene(&line, &line.1);
    assert_eq!(f.jobs()[0].state, "done");
}

// Nghiệm thu P-G13 Miền hỗ trợ: 5.000 quan hệ cùng trỏ một Chương bị dời. In số đo, không khóa giờ.
#[test]
fn many_touched_relations_settle_in_one_move() {
    let f = ready();
    let ty = f.ty("kính trọng");
    f.vault
        .write(DbFile::Workspace, |tx| {
            for _ in 0..5_000 {
                let id = Uuid::new_v4();
                let who = Uuid::new_v4();
                create_object(tx, who, "wiki_profile", Some(f.scope), 1)?;
                create_object(tx, id, "rel_relation", Some(f.scope), 1)?;
                tx.execute(
                    "INSERT INTO rel_relations(context_id,relation_id,type_id,source_id,source_kind,
                       target_id,target_kind,created_utc_ms)
                     VALUES(?,?,?,?,'wiki_profile',?,'wiki_profile',1)",
                    params![
                        f.context.as_bytes(),
                        id.as_bytes(),
                        ty.as_bytes(),
                        who.as_bytes(),
                        f.wiki.0[0].as_bytes()
                    ],
                )?;
                tx.execute(
                    "INSERT INTO rel_spans(span_id,context_id,relation_id,start_mode,start_chapter_id,
                       end_mode,end_chapter_id,before_story) VALUES(?,?,?,'chapter',?,'chapter',?,0)",
                    params![
                        Uuid::new_v4().as_bytes(),
                        f.context.as_bytes(),
                        id.as_bytes(),
                        f.chapters[8].as_bytes(),
                        f.chapters[12].as_bytes()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let start = std::time::Instant::now();
    f.shift(9, 14);
    eprintln!("5000 touched relations: {:?}", start.elapsed());
    assert_eq!(f.jobs().len(), 5_000);
}
