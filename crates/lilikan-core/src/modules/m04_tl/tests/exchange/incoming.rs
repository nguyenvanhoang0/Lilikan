//! Nghiệm thu P-M76 qua gói thật, kể cả biên nhận N1.
use super::*;
use crate::foundation::n1_vault::import::vault_import_preview;
use ImportDecision::{Copy, KeepLocal as Keep, TakeIncoming as Take};

fn edit(v: &Vault, sql: &str) {
    v.write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
        .unwrap()
}
fn run(v: &Vault, p: &Path, d: &[(Uuid, ImportDecision)]) {
    let r = readers();
    let s = stage_import_package(v, p, Uuid::new_v4(), &r).unwrap();
    let result = vault_import(
        v,
        s,
        &r,
        &ImportRequest {
            decisions: d.iter().copied().collect(),
            allow_partial: false,
        },
    )
    .unwrap();
    assert_eq!(
        result.status.receipt.unwrap()["unresolved_items"],
        json!([])
    );
}
fn n(v: &Vault, clause: &str) -> i64 {
    count(v, &format!("SELECT count(*) FROM {clause}"))
}
const CHANGE: &str = "UPDATE tl_scenes SET title='local'; UPDATE tl_arcs SET title='local'; UPDATE tl_timelines SET name='local'";
#[test]
fn case_01_reopen() {
    let c = Case::new();
    let p = c.package();
    for choice in [Keep, Take] {
        let root = c.dir.0.join(Uuid::new_v4().to_string());
        let v = c.restore_at(&p, &root).unwrap();
        edit(&v, CHANGE);
        run(
            &v,
            &p,
            &[(c.scene, choice), (c.arc, choice), (c.f.story.0, choice)],
        );
        drop(v);
        let v = Vault::open(root.join("workspace")).unwrap();
        for clause in [
            "tl_scenes WHERE title='local'",
            "tl_arcs WHERE title='local'",
            "tl_timelines WHERE name='local'",
        ] {
            assert_eq!(n(&v, clause), i64::from(choice == Keep));
        }
    }
}
#[test]
fn case_02_identical() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    run(&v, &p, &[(c.f.story.0, Take)]);
    assert_eq!(n(&v, "tl_timelines"), 1);
    assert_eq!(n(&v, "tl_arc_members"), 1);
}
#[test]
fn case_03_independent() {
    let c = Case::new();
    let p = c.package();
    for (scene, story) in [(Take, Keep), (Keep, Take)] {
        let v = c.restore(&p).unwrap();
        edit(&v, CHANGE);
        run(
            &v,
            &p,
            &[(c.scene, scene), (c.arc, Keep), (c.f.story.0, story)],
        );
        assert_eq!(
            n(&v, "tl_scenes WHERE title='local'"),
            i64::from(scene == Keep)
        );
        assert_eq!(
            n(&v, "tl_timelines WHERE name='local'"),
            i64::from(story == Keep)
        );
    }
}
#[test]
fn a64_independent_timeline_choices() {
    let c = Case::new();
    let p = c.package();
    let story = c.f.story.0;
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    for omitted in [None, Some(c.arc), Some(c.scene), Some(story)] {
        let v = c.restore(&p).unwrap();
        edit(&v, CHANGE);
        let preview = vault_import_preview(&v, &p, &codecs, &readers()).unwrap();
        assert_eq!(preview.items.len(), 3);
        for id in [c.arc, c.scene, story] {
            assert!(preview.items.iter().any(|item| item.id == id));
        }
        let choices: Vec<_> = preview
            .items
            .iter()
            .filter(|item| Some(item.id) != omitted)
            .map(|item| (item.id, Keep))
            .collect();
        if let Some(id) = omitted {
            let error = super::round_one::apply(&v, &p, Uuid::new_v4(), &choices).unwrap_err();
            assert_eq!(error.code, "conflict.state");
            let detail = if id == story {
                format!("Child records differ for story {id}")
            } else {
                format!("Module record differs for {id}")
            };
            assert_eq!(error.detail, Some(detail));
        } else {
            run(&v, &p, &choices);
        }
    }
}
#[test]
fn case_04_children() {
    let c = Case::new();
    let (part, ..) = c.anchors();
    c.mention(None, None);
    let p = c.package();
    for choice in [Some(Keep), None, Some(Take)] {
        let v = c.restore(&p).unwrap();
        edit(
            &v,
            "DELETE FROM tl_mentions; UPDATE tl_scene_parts SET scene_part_id=randomblob(16); INSERT INTO tl_scene_parts(context_id,scene_id,scene_part_id,part_order) SELECT context_id,scene_id,randomblob(16),2 FROM tl_scenes",
        );
        // Nghiệm thu P-A64 ca 6.
        let mut codecs = CodecRegistry::default();
        codecs.register(&TimelineCodec).unwrap();
        let preview = vault_import_preview(&v, &p, &codecs, &readers()).unwrap();
        assert_eq!(preview.items.len(), 1);
        assert_eq!(preview.items[0].id, c.scene);
        assert!(preview.items[0].take_incoming_allowed);
        match choice {
            None => {
                let error = super::round_one::apply(&v, &p, Uuid::new_v4(), &[]).unwrap_err();
                assert_eq!(error.code, "conflict.state");
                assert_eq!(
                    error.detail,
                    Some(format!("Module record differs for {}", c.scene))
                );
                continue;
            }
            Some(Keep) => {
                run(&v, &p, &[(c.scene, Keep)]);
                continue;
            }
            _ => {}
        }
        run(&v, &p, &[(c.scene, Take)]);
        assert_eq!(n(&v, "tl_scene_parts"), 1);
        assert_eq!(n(&v, "tl_mentions"), 1);
        assert_eq!(
            n(
                &v,
                &format!("tl_scene_parts WHERE scene_part_id=x'{}'", part.simple())
            ),
            1
        );
    }
}
fn link(c: &Case, scene: Uuid) {
    add_arc_member(
        &c.f.vault,
        c.f.context,
        c.arc,
        OpId::new(),
        ArcTarget::Scene(scene),
    )
    .unwrap();
}
const LANE: &str = "INSERT INTO tl_lanes(context_id,lane_id,lane_kind,name) SELECT context_id,randomblob(16),'pov','new' FROM tl_timelines";
fn members(empty: bool, local: bool) {
    let c = Case::new();
    let other = c.f.scene(c.key, "other");
    let ch = c.f.chapter(None);
    let v = &c.f.vault;
    if empty {
        edit(v, "DELETE FROM tl_arc_members");
    }
    let p = c.package();
    edit(v, "DELETE FROM tl_arc_members");
    link(&c, other);
    c.mention(Some(ch.0), None);
    let local_chapter = if local {
        let extra = c.f.scene(c.key, "extra");
        link(&c, extra);
        edit(v, LANE);
        create_arc(v, c.f.context, OpId::new(), "extra", None, NOW).unwrap();
        let more = c.f.chapter(None);
        c.mention(Some(more.0), None);
        Some(more.0)
    } else {
        None
    };
    run(v, &p, &[(c.f.story.0, Take)]);
    assert_eq!(n(v, "tl_mentions"), i64::from(local));
    if let Some(expected) = local_chapter {
        let actual = v
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row("SELECT chapter_id FROM tl_mentions", [], |r| {
                    r.get(0).map(Uuid::from_bytes)
                })?)
            })
            .unwrap();
        assert_eq!(actual, expected);
    }
    assert_eq!(n(v, "tl_arc_members"), i64::from(local) + i64::from(!empty));
    assert_eq!(
        n(
            v,
            "tl_arc_members JOIN tl_scenes USING(scene_id) WHERE title='other'"
        ),
        0
    );
    if local {
        assert_eq!(n(v, "tl_scenes"), 3);
        assert_eq!(n(v, "tl_arcs"), 2);
        assert_eq!(n(v, "tl_lanes"), 1);
        assert_eq!(
            n(
                v,
                "tl_arc_members JOIN tl_scenes USING(scene_id) WHERE title='extra'"
            ),
            1
        );
    }
}
#[test]
fn case_06_local() {
    members(false, true)
}
#[test]
fn case_07_diff() {
    members(false, false)
}
#[test]
fn case_18_empty() {
    members(true, true)
}

fn placement(mode: u8, choice: ImportDecision, repeat: bool) {
    let mut base = PathBuf::new();
    let c = Case::before_timeline(|f, dir| {
        if mode != 9 {
            f.timeline();
        }
        base = Case::capture_from(f, dir, &TimelineCodec);
        if mode == 8 {
            edit(&f.vault, "DELETE FROM tl_timelines");
        }
    });
    let v = c.restore(&base).unwrap();
    if mode == 8 && !repeat {
        edit(&v, "UPDATE tl_timelines SET name='local'");
    }

    c.f.scene(c.key, "new");
    if mode == 10 {
        edit(&c.f.vault, LANE);
        edit(
            &c.f.vault,
            "INSERT INTO tl_scene_types(scope_id,type_code,name) SELECT DISTINCT scope_id,'special','special' FROM tl_scene_types;UPDATE tl_scenes SET lane_id=(SELECT lane_id FROM tl_lanes),type_code='special' WHERE title='new'",
        );
    }
    let p = c.package();
    let story = c.f.story.0;
    if mode == 9 {
        assert_eq!(
            round_one::apply(&v, &p, Uuid::new_v4(), &[])
                .unwrap_err()
                .code,
            "conflict.state"
        );
    }
    run(&v, &p, &[(story, choice)]);
    assert_eq!(n(&v, "tl_timelines"), 1);
    assert_eq!(n(&v, "tl_scenes JOIN tl_timelines USING(timeline_id)"), 2);
    if mode == 8 {
        assert_eq!(
            n(
                &v,
                &format!(
                    "tl_timelines WHERE timeline_id=x'{}'",
                    c.key.timeline_id.simple()
                )
            ),
            0
        );
        assert_eq!(
            n(&v, "tl_timelines WHERE name='local'"),
            i64::from(!repeat && choice == Keep)
        );
    }
    if mode == 10 {
        for field in ["lane_id", "type_code"] {
            assert_eq!(
                n(
                    &v,
                    &format!("tl_scenes WHERE title='new' AND {field} IS NOT NULL")
                ),
                i64::from(choice == Take)
            );
        }
    }
    if repeat {
        let mut codecs = CodecRegistry::default();
        codecs.register(&TimelineCodec).unwrap();
        let preview = vault_import_preview(&v, &p, &codecs, &readers()).unwrap();
        let conflicts: Vec<_> = preview
            .matches
            .iter()
            .filter(|m| m.conflict.is_some())
            .map(|m| m.id)
            .collect();
        if mode == 8 {
            assert!(conflicts.is_empty());
            run(&v, &p, &[]);
        } else {
            assert_eq!(conflicts, vec![story]);
            run(&v, &p, &[(story, Keep)]);
        }
    }
}
#[test]
fn case_08_ids() {
    for d in [Keep, Take] {
        placement(8, d, false)
    }
}
#[test]
fn case_09_missing() {
    for d in [Keep, Take] {
        placement(9, d, false)
    }
}
#[test]
fn case_10_lane() {
    for d in [Keep, Take] {
        placement(10, d, false)
    }
}
#[test]
fn case_11_repeat() {
    for mode in [8, 10] {
        placement(mode, Keep, true)
    }
}
#[test]
fn case_12_archive() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    archive_arc(&v, c.f.context, c.arc, OpId::new(), NOW).unwrap();
    edit(&v, "UPDATE tl_arcs SET title='old'");
    run(&v, &p, &[(c.arc, Take)]);
    assert_eq!(
        n(
            &v,
            "tl_arcs JOIN objects ON arc_id=object_id WHERE title='arc' AND lifecycle='archived'"
        ),
        1
    );
}
#[test]
fn case_13_purged() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    edit(
        &v,
        "DELETE FROM tl_arc_members;DELETE FROM tl_scenes;UPDATE objects SET lifecycle='purged_stub' WHERE kind='tl_scene'",
    );
    run(&v, &p, &[(c.f.story.0, Take)]);
    assert_eq!(n(&v, "tl_scenes"), 0);
    assert_eq!(n(&v, "tl_arc_members"), 0);
}
// Hồi quy, xanh trên mã cũ.
#[test]
fn case_14_no_choice() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    edit(&v, CHANGE);
    assert_eq!(
        round_one::apply(&v, &p, Uuid::new_v4(), &[])
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(n(&v, "tl_scenes WHERE title='local'"), 1);
}
#[test]
fn case_15_invalid() {
    let c = Case::new();
    let mut rows = records(&c);
    rows.iter_mut().find(|r| r["kind"] == "tl_scene").unwrap()["lane_id"] = json!(Uuid::new_v4());
    let p = c.capture(&Wire(rows));
    assert_eq!(read(&p).err().unwrap().code, "io.unreadable");
    assert_eq!(n(&c.f.vault, "tl_scenes"), 1);
}
#[test]
fn case_16_resume() {
    use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    edit(&v, "UPDATE tl_scenes SET title='local'");
    let job = Uuid::new_v4();
    let d = [(c.scene, Take)];
    let point = "import.after_batch_commit";
    let (res, _) = with_breakpoints(&[(point, std::num::NonZeroUsize::new(2).unwrap())], || {
        round_one::apply(&v, &p, job, &d)
    })
    .unwrap();
    assert!(is_breakpoint(&res.unwrap_err(), point));
    assert_eq!(n(&v, "tl_scenes WHERE title='first'"), 1);
    round_one::apply(&v, &p, job, &d).unwrap();
    assert_eq!(n(&v, "tl_scenes WHERE title='first'"), 1);
}
#[test]
fn case_17_copy() {
    let c = Case::new();
    let p = c.package();
    for id in [c.f.story.0, c.scene] {
        let v = c.restore(&p).unwrap();
        edit(&v, "UPDATE tl_scenes SET title='local'");
        if id == c.scene {
            import(&v, &p, &[(id, Copy), (c.f.story.0, Keep)]);
        } else {
            import(&v, &p, &[(id, Copy)]);
        }
        assert_eq!(n(&v, "tl_scenes"), 2);
    }
}
#[test]
fn case_19_new_arc() {
    let c = Case::new();
    let other = c.f.scene(c.key, "other");
    let v = c.roundtrip();
    let arc = create_arc(&c.f.vault, c.f.context, OpId::new(), "new", None, NOW).unwrap();
    for scene in [c.scene, other] {
        add_arc_member(
            &c.f.vault,
            c.f.context,
            arc,
            OpId::new(),
            ArcTarget::Scene(scene),
        )
        .unwrap();
    }
    run(&v, &c.package(), &[(c.f.story.0, Keep)]);
    assert_eq!(member_count(&v, arc), 2);
}

// Nghiệm thu P-A64 ca 6: Arc có chủ tự nhận quyết định.
#[test]
fn preview_renamed_arc() {
    let c = Case::new();
    let p = c.package();
    let v = c.restore(&p).unwrap();
    edit(&v, "UPDATE tl_arcs SET title='local'");
    let mut codecs = CodecRegistry::default();
    codecs.register(&TimelineCodec).unwrap();
    let report = vault_import_preview(&v, &p, &codecs, &readers()).unwrap();
    assert_eq!(report.items.len(), 1);
    let item = &report.items[0];
    assert_eq!(item.id, c.arc);
    assert_eq!(item.kind, "tl_arc");
    assert!(item.take_incoming_allowed);
    run(&v, &p, &[(item.id, Keep)]);
    assert_eq!(n(&v, "tl_arcs WHERE title='local'"), 1);
}
