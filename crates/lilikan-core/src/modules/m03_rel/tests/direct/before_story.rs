//! P-G06 · Khoảng «Trước truyện» lúc ghi, và loại chỉ nhắc khi quá số.
use super::ranks::{Line, flag};
use super::*;
use crate::contracts::profile_merge::{MergePart, ProfileMerge, ProfileMergeHook};

const SPOUSE: &str = "vợ chồng";

impl Fixture {
    fn before(&self) -> Span {
        Span {
            period: Period::BeforeStory,
            ..self.span(1, 1)
        }
    }
    fn open(&self, start: Bound, end: Bound) -> Span {
        Span {
            period: Period::Between { start, end },
            ..self.span(1, 1)
        }
    }
    fn since_chapter(&self, n: usize) -> Span {
        self.open(Bound::Chapter(self.chapters[n]), Bound::Ongoing)
    }
    fn put_edge(&self, name: &str, a: usize, b: usize, spans: Vec<Span>) -> Uuid {
        let r = self.edge(name, a, b, spans);
        assert_eq!(self.add(&r).unwrap(), r.id);
        r.id
    }
    fn overlaps_on(&self, line: &Line, id: Uuid) -> Vec<Uuid> {
        overlapping_relations(&self.vault, &self.wiki, line, self.context, id).unwrap()
    }
    fn overlaps(&self, id: Uuid) -> Vec<Uuid> {
        self.overlaps_on(&Line(Uuid::nil(), [Uuid::nil(); 2]), id)
    }
    fn cycle(&self, r: &Relation) {
        assert_issue(self.invalid(r), "target_id", "cycle");
    }
    fn join_profiles(&self, source: usize, destination: usize) -> MergePart {
        let op = ProfileMerge {
            op_id: OpId::new(),
            scope_id: self.scope,
            source: self.wiki.0[source],
            destination: self.wiki.0[destination],
            now: 7,
        };
        self.vault
            .write(DbFile::Workspace, |tx| {
                RelationMerge(&self.wiki).merge(tx, &op)
            })
            .unwrap()
    }
}

// Nghiệm thu P-G06: 1, kể cả khi Truyện chưa có Chương nào.
#[test]
fn a_marriage_before_the_story_leaves_room_without_a_reminder() {
    for chapters in [true, false] {
        let f = ready();
        if !chapters {
            f.vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute("DELETE FROM chapter_placements", [])?;
                    Ok(())
                })
                .unwrap();
        }
        let first = f.edge(SPOUSE, 0, 1, vec![f.before()]);
        f.add(&first).unwrap();
        let second = f.put_edge(SPOUSE, 0, 2, vec![]);
        assert_eq!(get_relation(&f.vault, f.context, first.id).unwrap(), first);
        assert!(f.overlaps(second).is_empty());
        assert!(f.overlaps(first.id).is_empty());
    }
    // Loại vẫn chặn thì quan hệ trước truyện cũng không chiếm chỗ, ghi trước hay ghi sau.
    let f = ready();
    f.put_edge(BOSS, 0, 1, vec![f.before()]);
    f.put_edge(BOSS, 2, 1, vec![]);
    f.put_edge(BOSS, 3, 1, vec![f.before()]);
}

// Nghiệm thu P-G06: 4
#[test]
fn before_the_story_excludes_bounds_in_the_same_span() {
    let f = ready();
    let chapter = Bound::Chapter(f.chapters[1]);
    let scene = Bound::Scene(Uuid::new_v4());
    for (start, end) in [
        (chapter.clone(), Bound::Unknown),
        (Bound::Unknown, scene),
        (Bound::Unknown, Bound::Ongoing),
        (Bound::World(1.0), Bound::Unknown),
    ] {
        let e = Span::from_parts(Uuid::new_v4(), true, start, end, None, None).unwrap_err();
        assert_eq!(e.code, "input.invalid");
        assert_issue(e, "spans", "invalid");
    }
    // Kho cũng từ chối hàng trái luật.
    let id = f.put_edge(BOSS, 0, 1, vec![f.span(1, 2)]);
    let broken = f.vault.write(DbFile::Workspace, |tx| {
        Ok(tx.execute(
            "UPDATE rel_spans SET before_story=1 WHERE relation_id=?",
            [id.as_bytes()],
        )?)
    });
    assert!(broken.is_err());

    // Hai khoảng của một quan hệ: chỉ chiếm chỗ từ Chương 40.
    let f = ready();
    f.put_edge(BOSS, 0, 1, vec![f.before(), f.since_chapter(40)]);
    f.put_edge(BOSS, 2, 1, vec![f.span(1, 39)]);
    assert_issue(
        f.invalid(&f.edge(BOSS, 3, 1, vec![f.span(40, 40)])),
        "type_id",
        "max_count_exceeded",
    );
}

// Nghiệm thu P-G06: 5
#[test]
fn unknown_and_before_the_story_change_both_ways() {
    let f = ready();
    let mut r = f.edge(BOSS, 0, 1, vec![f.open(Bound::Unknown, Bound::Unknown)]);
    f.add(&r).unwrap();
    for period in [
        Period::BeforeStory,
        Period::Between {
            start: Bound::Unknown,
            end: Bound::Unknown,
        },
    ] {
        r.spans[0].period = period;
        replace_spans(&f.vault, f.context, r.id, &r.spans).unwrap();
        assert_eq!(get_relation(&f.vault, f.context, r.id).unwrap(), r);
    }
}

// Nghiệm thu P-G06: 6b, đường ghi thường. Cả hai thứ tự ghi.
#[test]
fn only_parenthood_before_the_story_can_close_a_cycle() {
    let f = ready();
    f.put_edge(BOSS, 0, 1, vec![f.before()]);
    f.put_edge(BOSS, 1, 0, vec![]);
    type Make = fn(&Fixture) -> Vec<Span>;
    let before: Make = |f| vec![f.before()];
    let unknown: Make = |f| vec![f.open(Bound::Unknown, Bound::Unknown)];
    for past in [before, unknown] {
        let always: Make = |_| vec![];
        let chapters: Make = |f| vec![f.span(3, 5)];
        for later in [always, chapters, past] {
            let f = ready();
            f.put_edge(PARENT, 0, 1, past(&f));
            f.cycle(&f.edge(PARENT, 1, 0, later(&f)));
            // Vòng dài hơn, qua một người ở giữa.
            f.put_edge(PARENT, 1, 2, chapters(&f));
            f.cycle(&f.edge(PARENT, 2, 0, later(&f)));

            let f = ready();
            f.put_edge(PARENT, 1, 0, later(&f));
            f.cycle(&f.edge(PARENT, 0, 1, past(&f)));
        }
    }
    // Hai khoảng đã biết và rời nhau vẫn như trước phiếu này.
    let f = ready();
    f.put_edge(PARENT, 0, 1, vec![f.span(1, 2)]);
    f.put_edge(PARENT, 1, 0, vec![f.span(3, 4)]);
}

// Nghiệm thu P-G06: 6b, cạnh kề: cha mẹ trước truyện không chiếm chỗ của cha mẹ ruột.
#[test]
fn parents_before_the_story_do_not_take_a_place() {
    let f = ready();
    for (parent, spans) in [(0, vec![f.before()]), (2, vec![]), (3, vec![f.span(1, 2)])] {
        f.put_edge(PARENT, parent, 1, spans);
    }
    let mut late = f.edge(PARENT, 0, 1, vec![f.before()]);
    late.source = f.person();
    f.add(&late).unwrap();
}

// Nghiệm thu P-G06: 6d
#[test]
fn merging_keeps_before_the_story_beside_unknown() {
    for (other, duplicates) in [(false, 0), (true, 1)] {
        let f = ready();
        let a = f.put_edge(BOSS, 0, 1, vec![f.before()]);
        let period = if other {
            f.before()
        } else {
            f.open(Bound::Unknown, Bound::Unknown)
        };
        let b = f.put_edge(BOSS, 0, 2, vec![period]);
        let part = f.join_profiles(2, 1);
        assert_eq!(part.duplicates.len(), duplicates);
        let active = list_relations(&f.vault, f.context, f.wiki.0[0]).unwrap();
        let kept: Vec<_> = active.iter().map(|(_, r)| r.id).collect();
        assert!(kept.contains(&a));
        assert_eq!(kept.contains(&b), duplicates == 0);
    }
}

// Nghiệm thu P-G06: 6. Nhật ký gộp của kho cũ không có trường mới, và khoảng thường ghi như cũ.
#[test]
fn merge_logs_keep_their_old_shape() {
    let f = ready();
    let old = serde_json::to_value(f.span(1, 2)).unwrap();
    assert!(old.get("before_story").is_none());
    assert!(serde_json::from_value::<Span>(old).is_ok());
    let before = f.before();
    let mut stored = serde_json::to_value(&before).unwrap();
    assert_eq!(
        serde_json::from_value::<Span>(stored.clone()).unwrap(),
        before
    );
    stored["end"] = "Ongoing".into();
    assert!(serde_json::from_value::<Span>(stored).is_err());
}

// Nghiệm thu P-G06: 8
#[test]
fn a_second_spouse_or_master_is_written_and_reminded() {
    let f = ready();
    let lan = f.put_edge(SPOUSE, 0, 1, vec![f.span(1, 10)]);
    let second = f.put_edge(SPOUSE, 2, 0, vec![f.span(10, 41)]);
    assert_eq!(f.overlaps(second), [lan]);
    assert_eq!(f.overlaps(lan), [second]);
    // Loại có hướng chỉ đếm ở đầu đệ tử.
    let master = f.put_edge(MASTER, 0, 1, vec![]);
    let other = f.put_edge(MASTER, 2, 1, vec![f.span(3, 4)]);
    let elsewhere = f.put_edge(MASTER, 0, 3, vec![]);
    assert_eq!(f.overlaps(other), [master]);
    assert!(f.overlaps(elsewhere).is_empty());
    // Chưa rõ thì có thể trùng, Lưu trữ thì không còn nhắc.
    let unknown = f.put_edge(MASTER, 3, 1, vec![f.open(Bound::Unknown, Bound::Unknown)]);
    // Tạo cùng giờ thì xếp theo ID.
    let mut both = [master, unknown];
    both.sort();
    assert_eq!(f.overlaps(other), both);
    set_archived(&f.vault, f.context, unknown, OpId::new(), true, 5).unwrap();
    assert_eq!(f.overlaps(other), [master]);
    assert!(f.overlaps(unknown).is_empty());
    // Loại vẫn chặn không trả gì ở đây.
    let boss = f.put_edge(BOSS, 0, 1, vec![]);
    assert!(f.overlaps(boss).is_empty());
    let missing = overlapping_relations(
        &f.vault,
        &f.wiki,
        &Line(Uuid::nil(), [Uuid::nil(); 2]),
        f.context,
        Uuid::new_v4(),
    );
    assert_eq!(missing.unwrap_err().code, "notfound.object");
}

// Nghiệm thu P-G06: 8b, và biên là cảnh khi Timeline bật, tắt.
#[test]
fn separate_marriages_are_not_reminded() {
    let f = ready();
    let first = f.put_edge(
        SPOUSE,
        0,
        1,
        vec![f.open(Bound::Unknown, Bound::Chapter(f.chapters[30]))],
    );
    let second = f.put_edge(SPOUSE, 0, 2, vec![f.since_chapter(40)]);
    assert!(f.overlaps(second).is_empty());
    assert!(f.overlaps(first).is_empty());

    let f = ready();
    let scenes = [Uuid::new_v4(), Uuid::new_v4()];
    f.vault
        .write(DbFile::Workspace, |tx| {
            for id in scenes {
                create_object(tx, id, "tl_scene", Some(f.scope), 1)?;
            }
            Ok(())
        })
        .unwrap();
    let line = Line(f.chapters[5], scenes);
    let first = f.put_edge(
        SPOUSE,
        0,
        1,
        vec![f.open(Bound::Unknown, Bound::Scene(scenes[0]))],
    );
    let second = f.put_edge(
        SPOUSE,
        0,
        2,
        vec![f.open(Bound::Scene(scenes[1]), Bound::Ongoing)],
    );
    for (timeline, found) in [(true, vec![]), (false, vec![first])] {
        f.vault
            .write(DbFile::Workspace, |tx| {
                flag(tx, &f, "tl.lin", timeline);
                Ok(())
            })
            .unwrap();
        assert_eq!(f.overlaps_on(&line, second), found, "{timeline}");
    }
}

// Nghiệm thu P-G06: 8c. Hồi quy, xanh trên mã cũ.
#[test]
fn other_limits_still_refuse() {
    let f = ready();
    for parent in [0, 2] {
        f.put_edge(PARENT, parent, 1, vec![]);
    }
    f.put_edge(BOSS, 0, 1, vec![]);
    for name in [PARENT, BOSS] {
        assert_issue(
            f.invalid(&f.edge(name, 3, 1, vec![])),
            "type_id",
            "max_count_exceeded",
        );
    }
    use crate::contracts::rel::v1::{LimitPolicy, limit_policy};
    let reminded: Vec<_> = rows(
        &f._dir.snapshot(),
        "SELECT builtin_code FROM rel_types WHERE max_count IS NOT NULL ORDER BY builtin_code",
    )
    .into_iter()
    .filter_map(|row| match &row[0] {
        Value::Text(code) => Some(code.clone()),
        _ => None,
    })
    .filter(|code| limit_policy(Some(code)) == LimitPolicy::Remind)
    .collect();
    assert_eq!(reminded, ["mentor", "spouse"]);
    assert_eq!(limit_policy(None), LimitPolicy::Block);
}

// Nghiệm thu P-G06: 8d
#[test]
fn every_way_to_a_second_spouse_or_master_is_accepted() {
    let f = ready();
    let first = f.put_edge(SPOUSE, 0, 1, vec![]);
    let archive = |on| set_archived(&f.vault, f.context, first, OpId::new(), on, 5);
    archive(true).unwrap();
    let mut second = f.edge(SPOUSE, 0, 2, vec![]);
    f.add(&second).unwrap();
    archive(false).unwrap();
    second.variant = Some("lẽ".into());
    edit_relation(&f.vault, &second).unwrap();
    assert_eq!(f.overlaps(second.id), [first]);
    // Gộp hồ sơ thành hai vợ không sinh việc xem lại.
    let mut third = f.edge(SPOUSE, 3, 0, vec![]);
    third.target = f.person();
    f.add(&third).unwrap();
    assert!(f.join_profiles(3, 0).needs_review.is_empty());
    // Chuyển loại thành sư phụ thứ hai.
    let master = f.put_edge(MASTER, 0, 1, vec![]);
    let guard = f.edge("bảo hộ", 2, 1, vec![]);
    f.add(&guard).unwrap();
    f.convert(&guard, MASTER).unwrap();
    assert_eq!(f.overlaps(guard.id), [master]);
}

// Nghiệm thu P-G06: 6b, đường chuyển loại qua `removal/batch.rs`.
#[test]
fn converting_applies_the_same_rules_before_the_story() {
    let unknown = |f: &Fixture| f.open(Bound::Unknown, Bound::Unknown);
    for (name, cyclic) in [(BOSS, false), (PARENT, true)] {
        let f = ready();
        f.put_edge(name, 0, 1, vec![f.before()]);
        let back = f.edge("bảo hộ", 1, 0, vec![]);
        f.add(&back).unwrap();
        if cyclic {
            assert_issue(
                f.reject("input.invalid", || f.convert(&back, name)),
                "target_id",
                "cycle",
            );
        } else {
            f.convert(&back, name).unwrap();
        }
    }
    // Cạnh đang chuyển là cạnh trước truyện hoặc chưa rõ.
    for past in [Fixture::before, unknown] {
        let f = ready();
        f.put_edge(PARENT, 0, 1, vec![f.span(3, 5)]);
        let back = f.edge("bảo hộ", 1, 0, vec![past(&f)]);
        f.add(&back).unwrap();
        assert_issue(
            f.reject("input.invalid", || f.convert(&back, PARENT)),
            "target_id",
            "cycle",
        );
    }
    // Trước truyện không chiếm chỗ của người chỉ huy hiện tại.
    let f = ready();
    f.put_edge(BOSS, 0, 1, vec![]);
    let old = f.edge("bảo hộ", 2, 1, vec![f.before()]);
    f.add(&old).unwrap();
    f.convert(&old, BOSS).unwrap();
}

// Nghiệm thu P-G06: 6b, duyệt vòng 1 #1499. Kho cũ có sẵn vòng cha mẹ «Chưa rõ» thì vòng đó
// không chặn lượt chuyển không liên quan; chỉ vòng do cặp đang chuyển khép lại mới bị báo.
#[test]
fn an_old_cycle_does_not_block_an_unrelated_conversion() {
    let unknown = |f: &Fixture| vec![f.open(Bound::Unknown, Bound::Unknown)];
    let old_cycle = || {
        let f = ready();
        // Luật cũ cho ghi cặp này. Nay phải ghi khoảng thẳng vào kho.
        let first = f.put_edge(PARENT, 0, 1, vec![f.span(1, 2)]);
        f.put_edge(PARENT, 1, 0, vec![f.span(3, 5)]);
        f.vault
            .write(DbFile::Workspace, |tx| {
                let changed = tx.execute(
                    "UPDATE rel_spans SET start_mode='unknown', start_chapter_id=NULL,
                     end_mode='unknown', end_chapter_id=NULL WHERE relation_id=?1",
                    [first.as_bytes()],
                )?;
                assert_eq!(changed, 1);
                Ok(())
            })
            .unwrap();
        f
    };
    type Make = fn(&Fixture) -> Vec<Span>;
    let shapes: [Make; 4] = [
        |_| vec![],
        |f| vec![f.span(4, 6)],
        |f| vec![f.before()],
        |f| vec![f.open(Bound::Unknown, Bound::Unknown)],
    ];
    for spans in shapes {
        // Rời hẳn vòng cũ, rồi nối vào vòng cũ mà không khép vòng nào.
        for (a, b) in [(2, 3), (1, 2), (2, 1)] {
            let f = old_cycle();
            let r = f.edge("bảo hộ", a, b, spans(&f));
            f.add(&r).unwrap();
            f.convert(&r, PARENT).unwrap();
            assert_eq!(f.read_edge(&r).type_id, f.ty(PARENT));
        }
        // Cặp đang chuyển khép vòng mới, dù cạnh khép cuối là cạnh đã có: vẫn báo, và nêu đúng cặp.
        for later in [vec![], unknown(&ready())] {
            let f = old_cycle();
            f.put_edge(PARENT, 2, 3, later);
            let r = f.edge("bảo hộ", 3, 2, spans(&f));
            f.add(&r).unwrap();
            let e = f.reject("input.invalid", || f.convert(&r, PARENT));
            assert!(e.detail.as_ref().unwrap().contains(&r.id.to_string()));
            assert_issue(e, "target_id", "cycle");
        }
        // Nối người thứ ba vào giữa vòng cũ, vòng mới đi qua cặp đang chuyển.
        let f = old_cycle();
        f.put_edge(PARENT, 1, 2, vec![]);
        let r = f.edge("bảo hộ", 2, 0, spans(&f));
        f.add(&r).unwrap();
        let e = f.reject("input.invalid", || f.convert(&r, PARENT));
        assert!(e.detail.as_ref().unwrap().contains(&r.id.to_string()));
        assert_issue(e, "target_id", "cycle");
    }
}
