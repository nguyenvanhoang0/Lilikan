//! Nghiệm thu P-M72 trên kho thật.
use rusqlite::params;

use super::super::parts::{self, Role::Prose};
use super::reader::{bad, branch, save_paragraphs};
use super::*;
use crate::{
    common::id::DocId,
    contracts::timeline::v1::NarrativeUnit,
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{LifecycleReq, archive_chapter},
        n3_editor::{
            DocTarget,
            anchor::{self, AnchorRange, Boundary},
        },
    },
};

const FIVE: [(&str, &str); 5] = [
    ("p1", "Hạnh gặp ông lái đò."),
    ("p2", "Hạnh lên cầu."),
    ("p3", "Gió thổi mạnh."),
    ("p4", "Trời tối dần."),
    ("p5", "Nước dâng dưới cầu."),
];
const ON_BRIDGE: &str = "Hạnh lên cầu";

fn range(revision_id: Uuid, start: (&str, i64), end: (&str, i64)) -> AnchorRange {
    let boundary = |(id, offset): (&str, i64)| Boundary {
        paragraph_id: id.into(),
        offset,
    };
    AnchorRange {
        revision_id,
        start: boundary(start),
        end: boundary(end),
    }
}

impl Fixture {
    fn reopen(self) -> Self {
        let Self {
            vault,
            _directory,
            story,
            context,
        } = self;
        drop(vault);
        Self {
            vault: Vault::open(&_directory.0).unwrap(),
            _directory,
            story,
            context,
        }
    }

    fn read(&self, chapter: ChapterId) -> ChapterScenes {
        read_chapter_scenes(&self.vault, self.context, chapter).unwrap()
    }

    fn create(
        &self,
        op: OpId,
        title: &str,
        target: DocTarget,
        range: AnchorRange,
    ) -> Result<Uuid, AppError> {
        self.create_typed(op, fields(title), target, range)
    }

    fn create_typed(
        &self,
        op: OpId,
        fields: SceneFields<'_>,
        target: DocTarget,
        range: AnchorRange,
    ) -> Result<Uuid, AppError> {
        create_scene_from_text(
            &self.vault,
            self.context,
            op,
            "Tuyến kể",
            fields,
            target,
            range,
            NOW,
        )
    }

    /// Cảnh dự kiến có một phần bản văn, dựng qua ca dùng cũ.
    fn written(&self, title: &str, target: DocTarget, range: AnchorRange) -> Uuid {
        let scene = self.scene(self.timeline(), title);
        self.add_part(scene, target, range);
        scene
    }

    fn add_part(&self, scene: Uuid, target: DocTarget, range: AnchorRange) {
        self.run(|tx| {
            parts::append(
                tx,
                self.context,
                scene,
                None,
                Some((Prose, target, range)),
                NOW,
            )
            .unwrap()
        });
    }

    /// Số hàng của mọi bảng mà lượt tạo có thể ghi.
    fn rows(&self) -> [i64; 6] {
        self.run(|tx| {
            [
                "tl_timelines",
                "tl_scenes",
                "tl_scene_parts",
                "tl_scene_types",
                "text_anchors",
                "anchor_revisions",
            ]
            .map(|table| {
                tx.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                    .unwrap()
            })
        })
    }

    fn chapter_with(&self, volume: Option<VolumeId>) -> (ChapterId, DocTarget, Uuid) {
        let chapter = self.chapter(volume);
        let target = self.prose(chapter);
        let rev = save_paragraphs(self, target, &FIVE);
        (chapter, target, rev)
    }
}

/// Đoạn đầu và đoạn cuối của một phần.
type Place<'a> = Option<(&'a str, &'a str)>;

/// Tên cảnh kèm đoạn đầu và cuối của từng phần. Trống là vị trí mất.
fn places(view: &ChapterScenes) -> Vec<(&str, Vec<Place<'_>>)> {
    view.scenes
        .iter()
        .map(|scene| {
            let parts = scene
                .parts
                .iter()
                .map(|part| {
                    part.place
                        .as_ref()
                        .map(|p| (p.first_paragraph.as_str(), p.last_paragraph.as_str()))
                })
                .collect();
            (scene.title.as_str(), parts)
        })
        .collect()
}

fn in_chapter(units: &[NarrativeUnit], chapter: ChapterId) -> Vec<Uuid> {
    units
        .iter()
        .filter(|unit| unit.chapter_id == Some(chapter))
        .filter_map(|unit| unit.scene_id)
        .collect()
}

/// Thứ tự của phiếu phải trùng `timeline.v1`.
fn same_order(f: &Fixture, chapter: ChapterId) {
    let ids: Vec<_> = f.read(chapter).scenes.iter().map(|s| s.scene_id).collect();
    assert_eq!(ids, in_chapter(&f.units(), chapter));
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>, expected: &str) {
    assert_eq!(result.unwrap_err().code, expected);
}

// Nghiệm thu P-M72 ca 1: ví dụ ở Mục tiêu, mở lại kho giữa các bước.
#[test]
fn chapter_scenes_follow_paragraphs_across_reopen() {
    let f = Fixture::new();
    let volume = f.volume();
    let (chapter, target, rev) = f.chapter_with(Some(volume));
    let key = f.timeline();
    // Tạo ngược thứ tự đoạn để thứ tự không trùng thứ tự tạo.
    f.written(
        "Nước dâng dưới cầu",
        target,
        range(rev, ("p5", 0), ("p5", 4)),
    );
    f.written("Gặp ông lái đò", target, range(rev, ("p1", 0), ("p1", 4)));
    let planned = create_scene(
        &f.vault,
        key,
        OpId::new(),
        fields("Lời hẹn ở bến"),
        at_end(Some(volume)),
        NOW,
    )
    .unwrap();
    let unallocated = f.scene(key, "Ngoài Quyển");
    // Lõi không gắn cảnh dự kiến với Chương: cùng Quyển thì thấy cùng nhóm.
    for (chapter, group) in [
        (f.chapter(Some(volume)), planned),
        (f.chapter(None), unallocated),
    ] {
        assert_eq!(scene_ids(&f.read(chapter).planned), [group]);
    }

    let f = f.reopen();
    let view = f.read(chapter);
    assert!(view.enabled);
    assert_eq!(view.timeline.as_ref().unwrap().key, key);
    assert_eq!(view.scene_types, f.view(key).scene_types);
    assert_eq!(
        places(&view),
        [
            ("Gặp ông lái đò", vec![Some(("p1", "p1"))]),
            ("Nước dâng dưới cầu", vec![Some(("p5", "p5"))]),
        ]
    );
    assert!(
        view.scenes
            .iter()
            .all(|s| s.parts.iter().all(|p| p.doc_id == target.doc_id))
    );
    assert_eq!(scene_ids(&view.planned), [planned]);

    let new = f
        .create(
            OpId::new(),
            ON_BRIDGE,
            target,
            range(rev, ("p2", 0), ("p3", 5)),
        )
        .unwrap();
    let f = f.reopen();
    let expected = [
        ("Gặp ông lái đò", vec![Some(("p1", "p1"))]),
        (ON_BRIDGE, vec![Some(("p2", "p3"))]),
        ("Nước dâng dưới cầu", vec![Some(("p5", "p5"))]),
    ];
    let view = f.read(chapter);
    assert_eq!(places(&view), expected);
    assert_eq!(view.scenes[1].scene_id, new);
    // Cảnh mới vào cuối nhóm Quyển của Chương, nhưng đã có bản văn nên không còn là dự kiến.
    assert_eq!(scene_ids(&view.planned), [planned]);
    assert_eq!(scene_ids(&f.view(key).volumes[0].planned_scenes), [planned]);

    let mut paragraphs = vec![("new", "Mưa bắt đầu rơi.")];
    paragraphs.extend(FIVE);
    save_paragraphs(&f, target, &paragraphs);
    let f = f.reopen();
    assert_eq!(places(&f.read(chapter)), expected);
    same_order(&f, chapter);
}

// Nghiệm thu P-M72 ca 2: cảnh thuộc Chương của phần đầu, chỉ kèm phần trong Chương đó.
#[test]
fn scene_belongs_to_the_chapter_of_its_first_part() {
    let f = Fixture::new();
    let (twelve, a, rev_a) = f.chapter_with(None);
    let (thirteen, b, rev_b) = f.chapter_with(None);
    let scene = f.written("Ba phần", a, range(rev_a, ("p4", 0), ("p4", 3)));
    f.add_part(scene, a, range(rev_a, ("p1", 0), ("p2", 3)));
    f.add_part(scene, b, range(rev_b, ("p3", 0), ("p3", 3)));
    assert_eq!(
        places(&f.read(twelve)),
        [("Ba phần", vec![Some(("p4", "p4")), Some(("p1", "p2"))])]
    );
    assert!(f.read(thirteen).scenes.is_empty());
}

// Nghiệm thu P-M72 ca 3: hai cảnh cùng đoạn, offset đếm theo Unicode scalar.
#[test]
fn offsets_in_one_paragraph_count_unicode_scalars() {
    let f = Fixture::new();
    let chapter = f.chapter(None);
    let target = f.prose(chapter);
    let text = "🌳👩‍👩‍👧 Hạnh đứng đợi";
    let rev = save_paragraphs(&f, target, &[("p1", text)]);
    let from = text.split("Hạnh").next().unwrap().chars().count() as i64;
    let late = f
        .create(
            OpId::new(),
            "Sau",
            target,
            range(rev, ("p1", from + 5), ("p1", from + 9)),
        )
        .unwrap();
    let early = f
        .create(
            OpId::new(),
            "Trước",
            target,
            range(rev, ("p1", from), ("p1", from + 4)),
        )
        .unwrap();
    let view = f.read(chapter);
    let ids: Vec<_> = view.scenes.iter().map(|s| s.scene_id).collect();
    assert_eq!(ids, [early, late]);
    same_order(&f, chapter);
    f.run(|tx| {
        let mut excerpts = [early, late].map(|scene| {
            let (id, no) = parts::list(tx, f.context, scene).unwrap()[0].prose.unwrap();
            let binding = anchor::read_binding(tx, id, no).unwrap().unwrap();
            assert_eq!(binding.range.revision_id, rev);
            binding.boundary_excerpt.unwrap()
        });
        excerpts.sort();
        assert_eq!(excerpts, ["Hạnh", "đứng"]);
    });
}

// Nghiệm thu P-M72 ca 4: xóa cả vùng thì vị trí mất, xóa chỉ đoạn cuối hoặc chỉ đoạn đầu thì co về đoạn
// còn lại (P-G36 ca 6). Thứ tự vẫn theo `timeline.v1`.
#[test]
fn deleting_every_paragraph_loses_the_place_but_keeps_the_scene() {
    let keep = |ids: &[&str]| -> Vec<(&str, &str)> {
        FIVE.into_iter()
            .filter(|(id, _)| ids.contains(id))
            .collect()
    };
    for (kept, place) in [
        (keep(&["p1", "p4", "p5"]), None),
        (keep(&["p1", "p2", "p4", "p5"]), Some(("p2", "p2"))),
        (keep(&["p1", "p3", "p4", "p5"]), Some(("p3", "p3"))),
    ] {
        let f = Fixture::new();
        let (chapter, target, rev) = f.chapter_with(None);
        f.create(
            OpId::new(),
            ON_BRIDGE,
            target,
            range(rev, ("p2", 0), ("p3", 5)),
        )
        .unwrap();
        f.create(
            OpId::new(),
            "Kế tiếp",
            target,
            range(rev, ("p5", 0), ("p5", 4)),
        )
        .unwrap();
        save_paragraphs(&f, target, &kept);
        let view = f.read(chapter);
        let mut found = places(&view);
        found.sort();
        assert_eq!(
            found,
            [
                (ON_BRIDGE, vec![place]),
                ("Kế tiếp", vec![Some(("p5", "p5"))])
            ],
            "kept: {kept:?}"
        );
        same_order(&f, chapter);
    }
}

// Nghiệm thu P-M72 bất biến 2: dời đoạn làm hai biên đổi chỗ thì không còn là vùng từ biên này tới biên
// kia. Cảnh còn đoạn nên giữ một đoạn thay vì mất chỗ (P-G36, Bất biến 2).
#[test]
fn swapped_boundaries_keep_one_paragraph() {
    let f = Fixture::new();
    let (chapter, target, rev) = f.chapter_with(None);
    f.create(
        OpId::new(),
        ON_BRIDGE,
        target,
        range(rev, ("p2", 0), ("p3", 5)),
    )
    .unwrap();
    let [p1, p2, p3, p4, p5] = FIVE;
    save_paragraphs(&f, target, &[p1, p3, p2, p4, p5]);
    assert_eq!(
        places(&f.read(chapter)),
        [(ON_BRIDGE, vec![Some(("p3", "p3"))])]
    );
    same_order(&f, chapter);
}

// Nghiệm thu P-M72 ca 5: Chương trống ở Truyện chưa có Timeline, đọc không ghi gì.
#[test]
fn empty_chapter_reads_without_creating_a_timeline() {
    let f = Fixture::new();
    let chapter = f.chapter(None);
    let before = f.rows();
    assert_eq!(
        f.read(chapter),
        ChapterScenes {
            enabled: true,
            timeline: None,
            scene_types: Vec::new(),
            scenes: Vec::new(),
            continued: Vec::new(),
            planned: Vec::new(),
        }
    );
    assert_eq!(f.rows(), before);
}

// Nghiệm thu P-M72 ca 6: lượt đầu tạo luôn Timeline chính.
#[test]
fn first_selection_creates_timeline_scene_and_part() {
    let f = Fixture::new();
    let (chapter, target, rev) = f.chapter_with(None);
    let [timelines, scenes, parts, _, anchors, bindings] = f.rows();
    f.create(
        OpId::new(),
        ON_BRIDGE,
        target,
        range(rev, ("p2", 0), ("p2", 4)),
    )
    .unwrap();
    let after = f.rows();
    assert_eq!((timelines, after[0]), (0, 1));
    assert_eq!(
        [after[1], after[2], after[4], after[5]],
        [scenes + 1, parts + 1, anchors + 1, bindings + 1]
    );
    let timeline = f.read(chapter).timeline.unwrap();
    assert_eq!(
        (timeline.kind, timeline.name.as_str()),
        (TimelineKind::Story, "Tuyến kể")
    );
}

// Nghiệm thu P-M72 ca 7: gửi lại sau khi Doc đã có bản mới vẫn trả cảnh cũ.
#[test]
fn resend_returns_the_scene_and_foreign_op_id_conflicts() {
    let f = Fixture::new();
    let (chapter, target, rev) = f.chapter_with(None);
    let op = OpId::new();
    let selection = || range(rev, ("p2", 0), ("p3", 5));
    let scene = f.create(op, ON_BRIDGE, target, selection()).unwrap();
    let rows = f.rows();
    assert_eq!(f.create(op, ON_BRIDGE, target, selection()).unwrap(), scene);
    let mut paragraphs = FIVE.to_vec();
    paragraphs.push(("p6", "Đoạn mới."));
    save_paragraphs(&f, target, &paragraphs);
    assert_eq!(f.create(op, ON_BRIDGE, target, selection()).unwrap(), scene);
    assert_eq!(f.rows(), rows);

    let planned = f.scene(f.timeline(), "Dự kiến");
    let (_, other, other_rev) = f.chapter_with(None);
    let rows = f.rows();
    code(
        f.create(OpId(planned), ON_BRIDGE, target, selection()),
        "conflict.state",
    );
    // Cùng op_id nhưng vùng ở Doc khác không phải lượt gửi lại.
    code(
        f.create(op, ON_BRIDGE, other, range(other_rev, ("p1", 0), ("p1", 2))),
        "conflict.state",
    );
    assert_eq!(f.rows(), rows);
    assert_eq!(f.read(chapter).scenes.len(), 1);
}

// Nghiệm thu P-M72 ca 8, 9: vùng, bản hoặc loại sai thì không để lại gì, kể cả Timeline.
#[test]
fn rejected_selection_leaves_nothing_behind() {
    let f = Fixture::new();
    let chapter = f.chapter(None);
    let target = f.prose(chapter);
    let old = save_paragraphs(&f, target, &FIVE);
    let mut paragraphs = FIVE.to_vec();
    paragraphs.push(("blank", " \u{a0}\t "));
    let rev = save_paragraphs(&f, target, &paragraphs);
    let (_, _, foreign) = f.chapter_with(None);
    let rows = f.rows();
    let attempt = |range| f.create(OpId::new(), ON_BRIDGE, target, range).unwrap_err();

    assert_eq!(
        attempt(range(old, ("p2", 0), ("p2", 4))).code,
        "conflict.stale"
    );
    for (selection, field) in [
        (range(rev, ("p2", 2), ("p2", 2)), "range"),
        (range(rev, ("blank", 0), ("blank", 4)), "range"),
        // Chỉ chứa ranh giới giữa hai đoạn.
        (range(rev, ("p2", 13), ("p3", 0)), "range"),
        (range(rev, ("gone", 0), ("p2", 1)), "start"),
        (range(rev, ("p2", 0), ("gone", 1)), "end"),
        (range(rev, ("p3", 0), ("p2", 1)), "end"),
        (range(foreign, ("p2", 0), ("p2", 1)), "revision_id"),
        (range(Uuid::new_v4(), ("p2", 0), ("p2", 1)), "revision_id"),
    ] {
        bad(attempt(selection), field);
    }
    let strange = SceneFields {
        title: ON_BRIDGE,
        summary: None,
        type_code: Some("no_such_type"),
    };
    bad(
        f.create_typed(
            OpId::new(),
            strange,
            target,
            range(rev, ("p2", 0), ("p2", 4)),
        )
        .unwrap_err(),
        "type_code",
    );
    assert_eq!(f.rows(), rows);
}

// Nghiệm thu P-M72 ca 10: chỉ nhận bản văn của Chương trong nhánh. Vai part cũng được nhận.
#[test]
fn only_chapter_prose_accepts_a_selection() {
    let f = Fixture::new();
    let (chapter, target, _) = f.chapter_with(None);
    let (draft, _, draft_rev) = super::parts::doc(&f, f.context);
    let selection = |rev| range(rev, ("p", 0), ("p", 3));
    bad(
        f.create(OpId::new(), ON_BRIDGE, draft, selection(draft_rev))
            .unwrap_err(),
        "doc_id",
    );

    let set_role = |role: &str| {
        f.run(|tx| {
            for table in ["doc_placements", "chapter_docs"] {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE doc_id=?1"),
                    [draft.doc_id.to_bytes()],
                )
                .unwrap();
            }
            tx.execute(
                "INSERT INTO chapter_docs(context_id,chapter_id,doc_id,role_code,position)
                 VALUES(?1,?2,?3,?4,1)",
                params![
                    f.context.to_bytes(),
                    chapter.to_bytes(),
                    draft.doc_id.to_bytes(),
                    role
                ],
            )
            .unwrap();
        });
    };
    set_role("translation");
    bad(
        f.create(OpId::new(), ON_BRIDGE, draft, selection(draft_rev))
            .unwrap_err(),
        "doc_id",
    );
    set_role("part");
    f.create(OpId::new(), ON_BRIDGE, draft, selection(draft_rev))
        .unwrap();
    assert_eq!(
        places(&f.read(chapter)),
        [(ON_BRIDGE, vec![Some(("p", "p"))])]
    );

    let (_, other_context) = create_story(&f.vault);
    let (foreign, _, foreign_rev) = super::parts::doc(&f, other_context);
    let here = DocTarget {
        doc_id: foreign.doc_id,
        context_id: f.context,
    };
    for missing in [
        here,
        DocTarget {
            doc_id: DocId::new(),
            context_id: f.context,
        },
    ] {
        code(
            f.create(OpId::new(), ON_BRIDGE, missing, selection(foreign_rev)),
            "notfound.object",
        );
    }
    bad(
        f.create(OpId::new(), ON_BRIDGE, foreign, selection(foreign_rev))
            .unwrap_err(),
        "context_id",
    );

    let scene = f.scene(f.timeline(), "Nhánh");
    let side = f.run(|tx| branch(tx, f.context, scene));
    bad(
        read_chapter_scenes(&f.vault, side, chapter).unwrap_err(),
        "context_id",
    );
    let on_side = DocTarget {
        doc_id: target.doc_id,
        context_id: side,
    };
    bad(
        create_scene_from_text(
            &f.vault,
            side,
            OpId::new(),
            "Tuyến kể",
            fields(ON_BRIDGE),
            on_side,
            selection(draft_rev),
            NOW,
        )
        .unwrap_err(),
        "context_id",
    );
}

// Nghiệm thu P-M72 ca 11: Chương Lưu trữ. Chương không có trong nhánh thì không tìm thấy.
#[test]
fn archived_chapter_is_closed_for_reading_and_writing() {
    let f = Fixture::new();
    let (chapter, target, rev) = f.chapter_with(None);
    let request = LifecycleReq {
        op_id: OpId::new(),
        story_id: f.story,
        context_id: Some(f.context),
        id: chapter,
    };
    archive_chapter(&f.vault, request, NOW, &[]).unwrap();
    let rows = f.rows();
    code(
        read_chapter_scenes(&f.vault, f.context, chapter),
        "notfound.archived",
    );
    code(
        f.create(
            OpId::new(),
            ON_BRIDGE,
            target,
            range(rev, ("p2", 0), ("p2", 4)),
        ),
        "notfound.archived",
    );
    assert_eq!(f.rows(), rows);
    code(
        read_chapter_scenes(&f.vault, f.context, ChapterId::new()),
        "notfound.object",
    );
}

/// Chương còn đang dùng, chỉ Quyển chứa nó ở Lưu trữ.
fn chapter_in_archived_volume() -> (Fixture, ChapterId, DocTarget, Uuid) {
    let f = Fixture::new();
    let volume = f.volume();
    let (chapter, target, rev) = f.chapter_with(Some(volume));
    // Ca dùng xóa Quyển lưu trữ luôn Chương. Lưu trữ riêng Quyển để chỉ hàng của Quyển chặn.
    f.run(|tx| {
        archive(
            tx,
            &ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: volume.0,
                reason: None,
                now: NOW,
            },
            &[],
        )
        .unwrap()
    });
    (f, chapter, target, rev)
}

// Nghiệm thu P-C33 dòng 17 (P-M72 ca 11): mạch kể bỏ Chương này nên đọc cảnh cũng phải từ chối.
#[test]
fn chapter_in_an_archived_volume_is_closed_for_reading() {
    let (f, chapter, ..) = chapter_in_archived_volume();
    code(
        read_chapter_scenes(&f.vault, f.context, chapter),
        "notfound.archived",
    );
}

// Nghiệm thu P-C33 dòng 17 (P-M72 ca 11): cảnh tạo ở đây sẽ không hiện ở đâu, nên không ghi hàng nào.
#[test]
fn chapter_in_an_archived_volume_is_closed_for_writing() {
    let (f, _, target, rev) = chapter_in_archived_volume();
    let rows = f.rows();
    code(
        f.create(
            OpId::new(),
            ON_BRIDGE,
            target,
            range(rev, ("p2", 0), ("p2", 4)),
        ),
        "notfound.archived",
    );
    assert_eq!(f.rows(), rows);
}

// Nghiệm thu P-M72 ca 12, bất biến 8: công tắc xét ở Quyển của Chương, ngoài Quyển xét ở Truyện.
#[test]
fn linear_switch_is_read_at_the_chapter_volume() {
    let f = Fixture::new();
    let volume = f.volume();
    let inside = f.chapter_with(Some(volume));
    let outside = f.chapter_with(None);
    let selection = |rev| range(rev, ("p2", 0), ("p2", 4));
    f.create(OpId::new(), "Trong", inside.1, selection(inside.2))
        .unwrap();
    f.create(OpId::new(), "Ngoài", outside.1, selection(outside.2))
        .unwrap();
    for (switch, (off, on)) in [
        (ScopeTarget::Volume(volume), (inside, outside)),
        (ScopeTarget::Story(f.story), (outside, inside)),
    ] {
        set_feature(&f.vault, ScopeTarget::Story(f.story), true);
        set_feature(&f.vault, ScopeTarget::Volume(volume), true);
        set_feature(&f.vault, switch, false);
        let view = f.read(off.0);
        assert!(!view.enabled);
        assert!(!view.scenes.is_empty() && view.timeline.is_some());
        let rows = f.rows();
        code(
            f.create(OpId::new(), ON_BRIDGE, off.1, selection(off.2)),
            "module.off",
        );
        assert_eq!(f.rows(), rows);
        assert!(f.read(on.0).enabled);
        f.create(OpId::new(), ON_BRIDGE, on.1, selection(on.2))
            .unwrap();
    }
}

// Nghiệm thu P-M72 ca 13.
#[test]
fn archived_scene_returns_to_the_same_paragraphs() {
    let f = Fixture::new();
    let (chapter, target, rev) = f.chapter_with(None);
    let scene = f
        .create(
            OpId::new(),
            ON_BRIDGE,
            target,
            range(rev, ("p2", 0), ("p3", 5)),
        )
        .unwrap();
    let before = f.read(chapter);
    archive_scene(&f.vault, f.context, scene, OpId::new(), NOW).unwrap();
    assert!(f.read(chapter).scenes.is_empty());
    restore_scene(&f.vault, f.context, scene, OpId::new(), NOW).unwrap();
    assert_eq!(f.read(chapter), before);
    assert_eq!(places(&before), [(ON_BRIDGE, vec![Some(("p2", "p3"))])]);
}

// Nghiệm thu P-M72 ca 14: biên cuối ở đầu đoạn kế không tính đoạn kế.
#[test]
fn end_at_the_next_paragraph_start_belongs_to_the_previous_one() {
    let f = Fixture::new();
    let (chapter, target, rev) = f.chapter_with(None);
    f.create(
        OpId::new(),
        ON_BRIDGE,
        target,
        range(rev, ("p2", 0), ("p4", 0)),
    )
    .unwrap();
    f.create(
        OpId::new(),
        "Một đoạn",
        target,
        range(rev, ("p4", 0), ("p5", 0)),
    )
    .unwrap();
    assert_eq!(
        places(&f.read(chapter)),
        [
            (ON_BRIDGE, vec![Some(("p2", "p3"))]),
            ("Một đoạn", vec![Some(("p4", "p4"))]),
        ]
    );
}
