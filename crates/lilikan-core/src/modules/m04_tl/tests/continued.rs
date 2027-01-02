//! Nghiệm thu P-K46 trên kho thật: Chương chỉ có phần tiếp của cảnh ở Chương khác, và tách phần đó ra.
use std::cell::RefCell;

use rusqlite::{Transaction, params};

use super::super::{
    commands::*,
    parts::{self, PartKey, Problem, Role::Prose},
};
use super::reader::save_paragraphs;
use super::*;
use crate::{
    contracts::{
        scene_change::{SceneChange, SceneChangeHook},
        timeline::v1::{NarrativeUnit, NarrativeUnitKind, TimelineProvider, UnitPlacesRequest},
    },
    foundation::{
        n2_library::{
            ChapterSplitPoint, LibChapterSplitReq, LibChapterSplitUndoReq, LibVolumeDeleteReq,
            LifecycleReq, VolumeDeleteMode, archive_chapter, lib_chapter_split,
            lib_chapter_split_undo, lib_volume_delete,
        },
        n3_editor::{
            DocTarget, EdDocOpenReq, Editor,
            anchor::{self, AnchorRange, Boundary},
        },
    },
};

const SIX: [(&str, &str); 6] = [
    ("p1", "Hạnh nhóm bếp."),
    ("p2", "Khói bay lên mái."),
    ("p3", "Ông Sáu ngồi đợi."),
    ("p4", "Nồi cơm sôi."),
    ("p5", "Mưa ngoài hiên."),
    ("p6", "Ghe về tới bến."),
];

/// Cảnh còn tiếp: tên, số Chương có phần đầu (trống là ở Lưu trữ), phần đầu đứng trước, các đoạn.
type Continued = (
    String,
    Option<Option<i64>>,
    bool,
    Vec<Option<(String, String)>>,
);

fn place(first: &str, last: &str) -> Option<(String, String)> {
    Some((first.into(), last.into()))
}

impl Fixture {
    fn hooked(&self) -> Editor {
        Editor::new_with_anchor_hooks(self.vault.clone(), vec![Box::new(TimelineAnchorSave)])
    }

    /// Chương sáu đoạn, mỗi cảnh phủ trọn từ đoạn đầu tới đoạn cuối đã cho.
    fn kitchen(&self, scenes: &[(&str, usize, usize)]) -> (ChapterId, Vec<Uuid>) {
        self.kitchen_in(None, scenes)
    }

    fn kitchen_in(
        &self,
        volume: Option<VolumeId>,
        scenes: &[(&str, usize, usize)],
    ) -> (ChapterId, Vec<Uuid>) {
        let key = self.timeline();
        let chapter = self.chapter(volume);
        let target = self.prose(chapter);
        let rev = save_paragraphs(self, target, &SIX);
        let ids = scenes
            .iter()
            .map(|&(title, first, last)| {
                let scene = self.scene(key, title);
                self.cover(scene, target, rev, first, last);
                scene
            })
            .collect();
        (chapter, ids)
    }

    fn cover(&self, scene: Uuid, target: DocTarget, rev: Uuid, first: usize, last: usize) {
        let at = |n: usize, offset| Boundary {
            paragraph_id: format!("p{n}"),
            offset,
        };
        let length = i64::try_from(SIX[last - 1].1.chars().count()).unwrap();
        let range = AnchorRange {
            revision_id: rev,
            start: at(first, 0),
            end: at(last, length),
        };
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

    /// Chia Chương bằng `lib_chapter_split` thật, trước đoạn đã cho.
    fn cut(&self, chapter: ChapterId, paragraph: usize) -> (ChapterId, OpId) {
        let target = self.prose(chapter);
        let editor = self.hooked();
        let opened = editor
            .ed_doc_open(EdDocOpenReq {
                target,
                pane_id: "xem".into(),
                is_main_pane: false,
                workspace_key: None,
                continue_writing: false,
            })
            .unwrap();
        let req = LibChapterSplitReq {
            op_id: OpId::new(),
            point: ChapterSplitPoint {
                context_id: self.context,
                doc_id: target.doc_id,
                expected_rev: opened.revision_id,
                paragraph_id: format!("p{paragraph}"),
                offset: 0,
            },
        };
        let res = lib_chapter_split(&editor, &req, NOW, &[&TimelineTextMove], &[]).unwrap();
        (res.second_chapter_id, req.op_id)
    }

    fn column_revision(&self, target: DocTarget) -> Uuid {
        self.run(|tx| {
            tx.query_row(
                "SELECT working_revision_id FROM doc_heads WHERE context_id = ?1 AND doc_id = ?2",
                params![target.context_id.to_bytes(), target.doc_id.to_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )
            .unwrap()
        })
    }

    fn rejoin(&self, split_op_id: OpId) -> Result<(), AppError> {
        let req = LibChapterSplitUndoReq {
            op_id: OpId::new(),
            split_op_id,
        };
        lib_chapter_split_undo(&self.hooked(), req, NOW, &[&TimelineTextMove], &[]).map(|_| ())
    }

    fn column(&self, chapter: ChapterId) -> TlChapterScenesGetRes {
        let req = TlChapterScenesGetReq {
            context_id: self.context,
            chapter_id: chapter,
        };
        tl_chapter_scenes_get(&self.vault, req).unwrap()
    }

    fn book(&self) -> TlNarrativeListRes {
        let req = TlNarrativeListReq {
            story_id: self.story,
        };
        tl_narrative_list(&self.vault, req).unwrap()
    }

    /// Cảnh còn tiếp ở một Chương. Cột cạnh bài và trang Timeline phải nói giống nhau.
    fn continued(&self, chapter: ChapterId) -> Vec<Continued> {
        let column = self.column(chapter).continued;
        let listed = self.book().chapters;
        let listed = listed.iter().find(|c| c.chapter_id == chapter).unwrap();
        let wide: Vec<_> = listed
            .continued
            .iter()
            .map(|c| (c.scene_id, serde_json::to_value(&c.origin).unwrap()))
            .collect();
        let near: Vec<_> = column
            .iter()
            .map(|c| (c.scene.scene_id, serde_json::to_value(&c.origin).unwrap()))
            .collect();
        assert_eq!(near, wide);
        column
            .into_iter()
            .map(|c| {
                let places = c.scene.parts.into_iter().map(|part| {
                    part.place
                        .map(|place| (place.first_paragraph, place.last_paragraph))
                });
                (
                    c.scene.title,
                    c.origin.first_chapter.map(|first| first.number),
                    c.origin.follows,
                    places.collect(),
                )
            })
            .collect()
    }

    fn titles(&self, chapter: ChapterId) -> Vec<(String, String)> {
        let listed = self.book().chapters;
        let listed = listed
            .into_iter()
            .find(|c| c.chapter_id == chapter)
            .unwrap();
        listed
            .scenes
            .into_iter()
            .map(|s| (s.number, s.title))
            .collect()
    }

    fn split_at(&self, scene_id: Uuid, chapter_id: ChapterId) -> Result<(OpId, Uuid), AppError> {
        let op_id = OpId::new();
        let request = self.request(scene_id, chapter_id);
        split_scene_parts(&self.vault, op_id, request, NOW, &[]).map(|scene| (op_id, scene))
    }

    fn request(&self, scene_id: Uuid, chapter_id: ChapterId) -> PartSplit {
        PartSplit {
            context_id: self.context,
            scene_id,
            chapter_id,
        }
    }

    fn undo_split(&self, target: OpId) -> Result<Uuid, AppError> {
        undo_split_scene_parts(&self.vault, OpId::new(), target, NOW, &[])
    }

    /// Mọi hàng mà lượt tách chạm tới, để so trước và sau khi hoàn tác.
    fn table_rows(&self, table: &str) -> Vec<String> {
        self.run(|tx| {
            let mut stmt = tx.prepare(&format!("SELECT * FROM {table}")).unwrap();
            let width = stmt.column_count();
            let mut rows: Vec<_> = stmt
                .query_map([], |row| {
                    (0..width)
                        .map(|n| row.get::<_, rusqlite::types::Value>(n))
                        .collect::<Result<Vec<_>, _>>()
                })
                .unwrap()
                .map(|row| format!("{:?}", row.unwrap()))
                .collect();
            rows.sort();
            rows
        })
    }

    fn part_keys(&self, scene: Uuid) -> Vec<PartKey> {
        self.run(|tx| parts::list(tx, self.context, scene).unwrap())
            .into_iter()
            .map(|part| part.key)
            .collect()
    }
}

fn continued_unit(
    units: &[NarrativeUnit],
    chapter: ChapterId,
) -> (NarrativeUnitKind, Option<Uuid>) {
    let mut found = units.iter().filter(|u| u.chapter_id == Some(chapter));
    let unit = found.next().unwrap();
    assert!(found.next().is_none());
    assert_eq!(unit.scene_id, None);
    (unit.kind, unit.continued_scene_id)
}

fn refused<T: std::fmt::Debug>(result: Result<T, AppError>, code: &str) {
    assert_eq!(result.unwrap_err().code, code);
}

// Nghiệm thu P-K46 ca 1, 6, 7: ca ở Mục tiêu, chia bằng lệnh thật rồi hoàn tác.
#[test]
fn a_chapter_cut_inside_a_scene_says_the_scene_goes_on() {
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Bếp", 1, 6)]);
    assert!(f.continued(first).is_empty());

    let (second, split) = f.cut(first, 4);
    assert_eq!(
        f.continued(second),
        [("Bếp".into(), Some(Some(1)), true, vec![place("p4", "p6")])]
    );
    assert!(f.continued(first).is_empty());
    // Vẫn một cảnh, một số, và hai đơn vị kể như trước khi có phiếu này.
    assert_eq!(f.titles(first), [("1.1".into(), "Bếp".into())]);
    assert!(f.titles(second).is_empty());
    assert!(f.column(second).scenes.is_empty());
    let units = f.units();
    assert_eq!(units.len(), 2);
    assert_eq!(units[0].continued_scene_id, None);
    assert_eq!(
        continued_unit(&units, second),
        (NarrativeUnitKind::Chapter, Some(scenes[0]))
    );
    // Bản kể cả mục ở Lưu trữ nói giống hệt.
    let request = UnitPlacesRequest {
        context_id: f.context,
    };
    let places = f.run(|tx| TimelineReadProvider.unit_places(tx, request).unwrap());
    let places: Vec<_> = places.into_iter().map(|place| place.unit).collect();
    assert_eq!(places, units);

    f.rejoin(split).unwrap();
    assert!(f.continued(first).is_empty());
    assert_eq!(f.column(first).scenes[0].parts.len(), 1);
}

// Nghiệm thu P-K46 ca 1: Chương thật sự chưa chia cảnh vẫn là Chương chưa chia cảnh (hồi quy).
#[test]
fn a_chapter_without_any_scene_text_stays_undivided() {
    let f = Fixture::new();
    f.kitchen(&[("Bếp", 1, 6)]);
    let empty = f.chapter(None);
    assert!(f.continued(empty).is_empty());
    assert_eq!(
        continued_unit(&f.units(), empty),
        (NarrativeUnitKind::Chapter, None)
    );
}

// Nghiệm thu P-K46 ca 2: nửa sau của «Bếp» rồi tới «Bến».
#[test]
fn the_rest_of_a_scene_stands_apart_from_the_next_scene() {
    let f = Fixture::new();
    let (first, _) = f.kitchen(&[("Bếp", 1, 4), ("Bến", 5, 6)]);
    let (second, _) = f.cut(first, 3);
    assert_eq!(
        f.continued(second),
        [("Bếp".into(), Some(Some(1)), true, vec![place("p3", "p4")])]
    );
    assert_eq!(f.titles(second), [("2.1".into(), "Bến".into())]);
    assert!(
        f.units()
            .iter()
            .all(|unit| unit.continued_scene_id.is_none())
    );
}

// Nghiệm thu P-K46 ca 3: cảnh qua ba Chương.
#[test]
fn every_later_chapter_names_the_chapter_where_the_scene_starts() {
    let f = Fixture::new();
    let (first, _) = f.kitchen(&[("Bếp", 1, 6)]);
    let (second, _) = f.cut(first, 3);
    let (third, _) = f.cut(second, 5);
    for (chapter, place) in [(second, place("p3", "p4")), (third, place("p5", "p6"))] {
        assert_eq!(
            f.continued(chapter),
            [("Bếp".into(), Some(Some(1)), true, vec![place])]
        );
    }
}

// Nghiệm thu P-K46 ca 4: Chương có phần đầu ở Lưu trữ.
#[test]
fn the_row_stays_when_the_first_chapter_is_archived() {
    let f = Fixture::new();
    let (first, _) = f.kitchen(&[("Bếp", 1, 6)]);
    let (second, _) = f.cut(first, 4);
    let request = LifecycleReq {
        op_id: OpId::new(),
        story_id: f.story,
        context_id: Some(f.context),
        id: first,
    };
    archive_chapter(&f.vault, request, NOW, &[]).unwrap();
    assert_eq!(
        f.continued(second),
        [("Bếp".into(), None, true, vec![place("p4", "p6")])]
    );
}

// Nghiệm thu P-K46 ca 4: Quyển của Chương có phần đầu đã xóa, cả hai cách xóa.
#[test]
fn the_row_stays_when_the_first_volume_is_deleted() {
    for (mode, first_chapter) in [
        (VolumeDeleteMode::Archive, None),
        (VolumeDeleteMode::MoveToStory, Some(Some(1))),
    ] {
        let f = Fixture::new();
        let volume = f.volume();
        let (first, _) = f.kitchen_in(Some(volume), &[("Bếp", 1, 6)]);
        let (second, _) = f.cut(first, 4);
        let request = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: f.story,
            context_id: Some(f.context),
            chapter_id: second,
            volume_id: None,
            before_chapter_id: None,
        };
        lib_chapter_move(&f.vault, request, NOW).unwrap();
        let request = LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: f.story,
            volume_id: volume,
            context_id: None,
            mode: Some(mode),
            hide_turns: None,
        };
        lib_volume_delete(&f.vault, request, NOW).unwrap();
        let found = f.continued(second);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, first_chapter, "{mode:?}");
    }
}

// Nghiệm thu P-K46 ca 5: phần đầu đã sang Chương đứng sau, phần cuối ở lại.
#[test]
fn a_first_part_in_a_later_chapter_is_not_a_continuation() {
    let f = Fixture::new();
    let (first, _) = f.kitchen(&[]);
    let second = f.chapter(None);
    let target = f.prose(second);
    let rev = save_paragraphs(&f, target, &SIX);
    let scene = f.scene(f.timeline(), "Bếp");
    f.cover(scene, target, rev, 1, 2);
    let own = f.prose(first);
    let rev = f.column_revision(own);
    f.cover(scene, own, rev, 5, 6);
    assert_eq!(
        f.continued(first),
        [("Bếp".into(), Some(Some(2)), false, vec![place("p5", "p6")])]
    );
    assert!(f.continued(second).is_empty());
    // Ca 8 chỉ cho phần đã nằm ở Chương sau.
    refused(f.split_at(scene, first), "input.invalid");
}

// Ca kề bên của ca 2 và 5: nhiều cảnh còn tiếp ở một Chương, mất chỗ, hai phần cùng Chương, cảnh ở Lưu trữ.
#[test]
fn several_continued_scenes_follow_the_text() {
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Khói", 1, 6), ("Bếp", 1, 4), ("Mưa", 2, 5)]);
    let (second, _) = f.cut(first, 3);
    let target = f.prose(second);
    let rev = f.column_revision(target);
    f.cover(scenes[1], target, rev, 6, 6);
    let titles = |f: &Fixture| -> Vec<_> {
        let found = f.continued(second).into_iter();
        found
            .map(|(title, .., places)| (title, places.len()))
            .collect()
    };
    let all = titles(&f);
    assert_eq!(all.len(), 3);
    assert!(all.contains(&("Bếp".into(), 2)));

    archive_scene(&f.vault, f.context, scenes[0], OpId::new(), NOW).unwrap();
    f.run(|tx| {
        let part = parts::list(tx, f.context, scenes[2]).unwrap()[1].key;
        parts::report(tx, part, Prose, Problem::Lost, NOW).unwrap()
    });
    assert_eq!(titles(&f), [("Bếp".into(), 2), ("Mưa".into(), 1)]);
    let listed = f.book().chapters;
    let lost: Vec<_> = listed[1]
        .continued
        .iter()
        .map(|c| c.needs_reattach)
        .collect();
    assert_eq!(lost, [false, true]);
    assert_eq!(f.continued(second)[1].3, [None]);
}

// Ca kề bên của ca 2: xếp theo chỗ trong bài, ngược với thứ tự dự kiến lúc tạo cảnh.
#[test]
fn continued_scenes_are_listed_in_text_order() {
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Mưa", 1, 1), ("Bếp", 2, 2)]);
    let (second, _) = f.cut(first, 3);
    let target = f.prose(second);
    let rev = f.column_revision(target);
    f.cover(scenes[0], target, rev, 5, 6);
    f.cover(scenes[1], target, rev, 3, 4);
    let titles: Vec<_> = f.continued(second).into_iter().map(|c| c.0).collect();
    assert_eq!(titles, ["Bếp", "Mưa"]);
}

/// Cảnh được báo, và cảnh của các đơn vị kể sau lượt ghi.
type Told = (Vec<Uuid>, Vec<Option<Uuid>>);

/// Điểm nối ghi lại từng lời báo.
#[derive(Default)]
struct Calls(RefCell<Vec<Told>>);

impl SceneChangeHook for Calls {
    fn apply(&self, _: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError> {
        let after = change.after.iter().map(|unit| unit.scene_id).collect();
        self.0.borrow_mut().push((change.scenes.to_vec(), after));
        Ok(())
    }
}

const TOUCHED: [&str; 4] = [
    "tl_scene_parts",
    "tl_mentions",
    "tl_arc_members",
    "text_anchors",
];

// Nghiệm thu P-K46 ca 8: tách đúng phần ở Chương sau, điều đã ghi ở lại «Bếp», hoàn tác trả đủ.
#[test]
fn the_rest_of_a_scene_becomes_its_own_scene_and_comes_back() {
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Bếp", 1, 6)]);
    let old = scenes[0];
    let details = SceneFields {
        title: "Bếp",
        summary: Some("Ông Sáu về muộn"),
        type_code: Some("rest"),
    };
    update_scene(&f.vault, f.context, old, details).unwrap();
    let arc = create_arc(&f.vault, f.context, OpId::new(), "Về nhà", None, NOW).unwrap();
    add_arc_member(&f.vault, f.context, arc, OpId::new(), ArcTarget::Scene(old)).unwrap();
    // Hồ sơ có mặt ở đoạn 5 sẽ đi theo chữ sang phần ở Chương sau.
    let target = f.prose(first);
    let at = |offset| Boundary {
        paragraph_id: "p5".into(),
        offset,
    };
    let range = AnchorRange {
        revision_id: f.column_revision(target),
        start: at(0),
        end: at(3),
    };
    let part = f.part_keys(old)[0];
    f.run(|tx| {
        let anchor = anchor::create(tx, target, "prose", "m04_tl", &range, NOW).unwrap();
        tx.execute(
            "INSERT INTO tl_mentions (mention_id, context_id, subject_id, subject_kind, mention_code,
                 scene_id, scene_part_id, anchor_id, binding_no)
             VALUES (?1, ?2, ?3, 'tl_scene', 'present', ?3, ?4, ?5, 1)",
            params![
                Uuid::new_v4().as_bytes(),
                f.context.to_bytes(),
                old.as_bytes(),
                part.part_id.as_bytes(),
                anchor.as_bytes()
            ],
        )
        .unwrap()
    });
    let (second, split) = f.cut(first, 4);
    let [_, rest] = f.part_keys(old)[..] else {
        panic!("the split did not add a part");
    };
    let before = TOUCHED.map(|table| f.table_rows(table));

    let (op_id, hook) = (OpId::new(), Calls::default());
    let request = f.request(old, second);
    for _ in 0..2 {
        let made = split_scene_parts(&f.vault, op_id, request, NOW, &[&hook]).unwrap();
        assert_eq!(made, op_id.0);
    }
    let new = op_id.0;
    assert_eq!(
        hook.0.take(),
        [(vec![new, old], vec![Some(old), Some(new)])]
    );
    assert!(f.continued(second).is_empty());
    let scene = &f.column(second).scenes[0];
    assert_eq!(
        (
            scene.scene_id,
            scene.title.as_str(),
            &scene.summary,
            &scene.type_code
        ),
        (new, "", &None, &None)
    );
    assert_eq!(f.part_keys(new), [rest]);
    let old_scene = &f.column(first).scenes[0];
    assert_eq!(old_scene.summary.as_deref(), details.summary);
    assert_eq!(old_scene.parts.len(), 1);
    assert_eq!(f.table_rows("tl_arc_members"), before[2]);
    let stayed: i64 = f.run(|tx| {
        tx.query_row(
            "SELECT count(*) FROM tl_mentions WHERE scene_id = ?1 AND scene_part_id IS NULL",
            [old.as_bytes()],
            |row| row.get(0),
        )
        .unwrap()
    });
    assert_eq!(stayed, 1);

    // Hai Chương đã gắn thêm, nên hoàn tác lượt chia phải chờ hoàn tác lượt tách.
    refused(f.rejoin(split), "conflict.state");

    // Đặt tên cho cảnh mới không chặn Hoàn tác.
    update_scene(&f.vault, f.context, new, fields("Mưa")).unwrap();
    let undo = OpId::new();
    for _ in 0..2 {
        let back = undo_split_scene_parts(&f.vault, undo, op_id, NOW, &[&hook]).unwrap();
        assert_eq!(back, old);
    }
    assert_eq!(hook.0.take(), [(vec![new, old], vec![Some(old), None])]);
    assert_eq!(TOUCHED.map(|table| f.table_rows(table)), before);
    assert_eq!(
        f.continued(second),
        [("Bếp".into(), Some(Some(1)), true, vec![place("p4", "p6")])]
    );
    assert!(f.book().planned.is_empty());
    refused(f.undo_split(op_id), "conflict.state");
    refused(
        split_scene_parts(&f.vault, op_id, request, NOW, &[]),
        "conflict.state",
    );
    f.rejoin(split).unwrap();
    assert_eq!(f.part_keys(old).len(), 1);
}

// Nghiệm thu P-K46 ca 8b: cảnh qua ba Chương, tách ở Chương giữa.
#[test]
fn splitting_in_the_middle_takes_every_later_part() {
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Bếp", 1, 6)]);
    let (second, _) = f.cut(first, 3);
    let (third, _) = f.cut(second, 5);
    let before = f.table_rows("tl_scene_parts");
    let keys = f.part_keys(scenes[0]);
    let (op_id, new) = f.split_at(scenes[0], second).unwrap();
    assert_eq!(f.part_keys(scenes[0]), keys[..1]);
    assert_eq!(f.part_keys(new), keys[1..]);
    assert!(f.continued(second).is_empty());
    assert_eq!(
        f.continued(third),
        [(String::new(), Some(Some(2)), true, vec![place("p5", "p6")])]
    );
    assert_eq!(f.undo_split(op_id).unwrap(), scenes[0]);
    assert_eq!(f.table_rows("tl_scene_parts"), before);
}

// Nghiệm thu P-K46 ca 8: các lượt bị từ chối không ghi gì.
#[test]
fn refused_splits_change_nothing() {
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Bếp", 1, 6)]);
    let (second, _) = f.cut(first, 4);
    let empty = f.chapter(None);
    let before = TOUCHED.map(|table| f.table_rows(table));
    refused(f.split_at(scenes[0], first), "input.invalid");
    refused(f.split_at(scenes[0], empty), "input.invalid");
    refused(f.split_at(Uuid::new_v4(), second), "notfound.object");
    // `op_id` đã là một cảnh khác.
    let taken = OpId(scenes[0]);
    refused(
        split_scene_parts(&f.vault, taken, f.request(scenes[0], second), NOW, &[]),
        "conflict.state",
    );
    refused(f.undo_split(OpId::new()), "conflict.state");
    set_feature(&f.vault, ScopeTarget::Story(f.story), false);
    refused(f.split_at(scenes[0], second), "module.off");
    // Tắt Timeline vẫn đọc được dòng «tiếp từ», như cảnh của Chương.
    assert_eq!(f.continued(second).len(), 1);
    set_feature(&f.vault, ScopeTarget::Story(f.story), true);
    assert_eq!(TOUCHED.map(|table| f.table_rows(table)), before);

    let part = f.part_keys(scenes[0])[1];
    f.run(|tx| parts::report(tx, part, Prose, Problem::Lost, NOW).unwrap());
    refused(f.split_at(scenes[0], second), "conflict.state");
}

// Nghiệm thu P-K46 ca 8: sau lượt tách, cảnh nào thêm phần hay vào Lưu trữ thì không hoàn tác đè.
#[test]
fn undo_refuses_scenes_that_changed_after_the_split() {
    for change in 0..4 {
        let f = Fixture::new();
        let (first, scenes) = f.kitchen(&[("Bếp", 1, 6)]);
        let (second, _) = f.cut(first, 4);
        let (op_id, new) = f.split_at(scenes[0], second).unwrap();
        let target = f.prose(second);
        match change {
            0 | 1 => {
                let scene = [scenes[0], new][change];
                f.cover(scene, target, f.column_revision(target), 5, 5);
            }
            _ => {
                let scene = [scenes[0], new][change - 2];
                archive_scene(&f.vault, f.context, scene, OpId::new(), NOW).unwrap();
            }
        }
        let before = f.table_rows("tl_scene_parts");
        refused(f.undo_split(op_id), "conflict.state");
        assert_eq!(f.table_rows("tl_scene_parts"), before);
    }
}

// Nghiệm thu P-K46 ca 8: lỗi giữa chừng quay lui cả lượt.
#[test]
fn a_failing_hook_rolls_the_split_back() {
    struct Broken;
    impl SceneChangeHook for Broken {
        fn apply(&self, _: &Transaction<'_>, _: &SceneChange<'_>) -> Result<(), AppError> {
            Err(AppError::new("db.busy"))
        }
    }
    let f = Fixture::new();
    let (first, scenes) = f.kitchen(&[("Bếp", 1, 6)]);
    let (second, _) = f.cut(first, 4);
    let tables = ["tl_scenes", "tl_scene_parts", "objects", "core_events"];
    let before = tables.map(|table| f.table_rows(table));
    let request = f.request(scenes[0], second);
    refused(
        split_scene_parts(&f.vault, OpId::new(), request, NOW, &[&Broken]),
        "db.busy",
    );
    assert_eq!(tables.map(|table| f.table_rows(table)), before);
}

/// Nghiệm thu P-K46 ca 9. Đo ở bản phát hành:
/// `cargo test --release -p lilikan-core --lib continued_at_scale -- --ignored --nocapture`.
#[test]
#[ignore = "measurement"]
fn continued_at_scale() {
    const CHAPTERS: usize = 3_000;
    let f = Fixture::new();
    let key = f.timeline();
    let mut last = None;
    // Mỗi cảnh bắt đầu ở một Chương và còn tiếp ở Chương sau.
    for i in 0..CHAPTERS {
        let chapter = f.chapter(None);
        let target = f.prose(chapter);
        let rev = save_paragraphs(&f, target, &SIX);
        if let Some(scene) = last {
            f.cover(scene, target, rev, 1, 2);
        }
        let scene = f.scene(key, &format!("Cảnh {i}"));
        f.cover(scene, target, rev, 3, 6);
        last = Some(scene);
    }
    let mut times: Vec<_> = (0..5)
        .map(|_| {
            let start = std::time::Instant::now();
            f.book();
            start.elapsed()
        })
        .collect();
    times.sort_unstable();
    let rows: usize = f.book().chapters.iter().map(|c| c.continued.len()).sum();
    assert_eq!(rows, CHAPTERS - 1);
    eprintln!("median {:?}, all {times:?}", times[2]);
}
