//! Nghiệm thu P-E65 trên kho thật: mọi Chương, mọi cảnh của Truyện theo thứ tự kể.
use rusqlite::{Connection, trace::TraceEventCodes};
use std::cell::Cell;

use super::{
    super::{commands::*, parts::Role::Prose},
    reader::save_paragraphs,
    *,
};
use crate::{
    common::breakpoint::with_breakpoints,
    contracts::timeline::v1::NarrativeUnit,
    foundation::{
        n1_vault::archive::{ArchiveOperation, archive},
        n2_library::{LifecycleReq, archive_chapter},
    },
};

const SAMPLE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
));

fn list(vault: &Vault, story_id: StoryId) -> TlNarrativeListRes {
    tl_narrative_list(vault, TlNarrativeListReq { story_id }).unwrap()
}

/// Dãy của lệnh viết lại thành đơn vị kể; cảnh dự kiến không mang chỉ số vì xếp theo Quyển.
fn units_of(list: &TlNarrativeListRes) -> Vec<(ChapterId, Option<Uuid>)> {
    list.chapters
        .iter()
        .flat_map(|chapter| {
            let scenes: Vec<_> = if chapter.scenes.is_empty() {
                vec![None]
            } else {
                chapter.scenes.iter().map(|s| Some(s.scene_id)).collect()
            };
            scenes.into_iter().map(|scene| (chapter.chapter_id, scene))
        })
        .collect()
}

fn planned_ids(list: &TlNarrativeListRes) -> Vec<Uuid> {
    list.planned.iter().map(|scene| scene.scene_id).collect()
}

/// Số, tên và dấu «cần gắn lại» của từng cảnh trong Chương.
fn labels(chapter: &TlNarrativeChapter) -> Vec<(&str, &str, bool)> {
    chapter
        .scenes
        .iter()
        .map(|s| (s.number.as_str(), s.title.as_str(), s.needs_reattach))
        .collect()
}

impl Fixture {
    fn list(&self) -> TlNarrativeListRes {
        list(&self.vault, self.story)
    }

    /// So với `narrative_units` và `tl_chapter_scenes_get`, rồi trả danh sách.
    fn checked(&self) -> TlNarrativeListRes {
        let found = self.list();
        let units: Vec<NarrativeUnit> = self.units();
        let (written, tail): (Vec<_>, Vec<_>) =
            units.iter().partition(|unit| unit.chapter_id.is_some());
        let written: Vec<_> = written
            .iter()
            .map(|unit| (unit.chapter_id.unwrap(), unit.scene_id))
            .collect();
        assert_eq!(units_of(&found), written);
        let mut tail: Vec<_> = tail.iter().map(|unit| unit.scene_id.unwrap()).collect();
        let mut planned = planned_ids(&found);
        tail.sort_unstable();
        planned.sort_unstable();
        assert_eq!(planned, tail);
        for chapter in &found.chapters {
            let one = read_chapter_scenes(&self.vault, self.context, chapter.chapter_id).unwrap();
            let one: Vec<_> = one.scenes.iter().map(|s| s.scene_id).collect();
            let ids: Vec<_> = chapter.scenes.iter().map(|s| s.scene_id).collect();
            assert_eq!(ids, one);
        }
        found
    }

    /// Chương có đoạn `p1`…`p3` và mỗi cảnh gắn vào đoạn đã cho, theo thứ tự tạo.
    fn chapter_scenes(
        &self,
        volume: Option<VolumeId>,
        key: TimelineKey,
        scenes: &[(&str, &str)],
    ) -> (ChapterId, Vec<Uuid>) {
        let chapter = self.chapter(volume);
        let target = self.prose(chapter);
        let rev = self.save_text(target, &["p1", "p2", "p3"]);
        let ids = scenes
            .iter()
            .map(|&(title, paragraph)| {
                let scene = self.scene(key, title);
                self.link(scene, target, rev, paragraph, 0, Prose);
                scene
            })
            .collect();
        (chapter, ids)
    }

    /// Thêm loại Chương vào danh mục của Truyện rồi đổi loại của một Chương.
    fn kind(&self, chapter: ChapterId, kind: &str, numbering: &str) {
        self.run(|tx| {
            tx.execute(
                "INSERT OR IGNORE INTO chapter_kinds (story_id, kind_id, name, counts_in_order, numbering)
                 VALUES (?1, ?2, ?2, 1, ?3)",
                rusqlite::params![self.story.to_bytes(), kind, numbering],
            )
            .unwrap();
            tx.execute(
                "UPDATE chapters SET kind_id = ?2 WHERE chapter_id = ?1",
                rusqlite::params![chapter.to_bytes(), kind],
            )
            .unwrap();
        });
    }
}

// Nghiệm thu P-E65: ngoại truyện 1 cạnh Chương 1, Chương không có số, Chương chưa chia cảnh.
#[test]
fn numbers_follow_the_chapter_and_the_paragraph_order() {
    let f = Fixture::new();
    let volume = f.volume();
    let key = f.timeline();
    // Tạo ngược thứ tự đoạn để thứ tự kể khác thứ tự tạo.
    let two = [("Sau", "p3"), ("Trước", "p1")];
    let (one, scenes) = f.chapter_scenes(Some(volume), key, &two);
    let (side, _) = f.chapter_scenes(None, key, &two);
    let (note, _) = f.chapter_scenes(None, key, &two);
    let empty = f.chapter(None);
    f.kind(side, "side", "own_seq");
    f.kind(note, "note", "none");
    f.run(|tx| {
        tx.execute(
            "UPDATE tl_scenes SET summary='Tóm tắt', type_code='action' WHERE scene_id=?1",
            [scenes[1].as_bytes()],
        )
        .unwrap()
    });
    let arc = create_arc(&f.vault, f.context, OpId::new(), "Báo thù", None, NOW).unwrap();
    let member = ArcTarget::Scene(scenes[1]);
    add_arc_member(&f.vault, f.context, arc, OpId::new(), member).unwrap();

    let found = f.checked();
    assert!(found.enabled);
    let heads: Vec<_> = found
        .chapters
        .iter()
        .map(|c| (c.chapter_id, c.kind_id.as_str(), c.number, c.volume_id))
        .collect();
    assert_eq!(
        heads,
        [
            (one, "main", Some(1), Some(volume)),
            (side, "side", Some(1), None),
            (note, "note", None, None),
            (empty, "main", Some(2), None),
        ]
    );
    assert_eq!(found.chapters[0].title, "Chương có tên");
    for (chapter, numbers) in
        found
            .chapters
            .iter()
            .zip([["1.1", "1.2"], ["1.1", "1.2"], ["1", "2"]])
    {
        assert_eq!(
            labels(chapter),
            [(numbers[0], "Trước", false), (numbers[1], "Sau", false)]
        );
    }
    assert!(found.chapters[3].scenes.is_empty());
    let first = &found.chapters[0].scenes[0];
    assert_eq!(first.summary.as_deref(), Some("Tóm tắt"));
    assert_eq!(first.type_code.as_deref(), Some("action"));
    assert_eq!(first.arc_ids, [arc]);
    assert!(found.planned.is_empty());
}

// Nghiệm thu P-E65: cảnh mất neo đứng cuối Chương của nó, kể cả khi Chương chỉ có một cảnh.
#[test]
fn a_scene_without_its_place_goes_last_in_its_chapter() {
    let f = Fixture::new();
    let key = f.timeline();
    let (many, _) = f.chapter_scenes(None, key, &[("Mất", "p1"), ("Còn", "p2")]);
    let (single, _) = f.chapter_scenes(None, key, &[("Một mình", "p1")]);
    for chapter in [many, single] {
        // Lưu bản không còn `p1` qua điểm nối của M4, như Soạn thảo thật. Đoạn còn lại khác chữ của `p1`:
        // còn đúng một chỗ giống thì cảnh theo sang đó (P-G36).
        save_paragraphs(&f, f.prose(chapter), &[("p2", "efgh"), ("p3", "wxyz")]);
    }
    let found = f.checked();
    assert_eq!(
        labels(&found.chapters[0]),
        [("1.1", "Còn", false), ("1.2", "Mất", true)]
    );
    assert_eq!(labels(&found.chapters[1]), [("2.1", "Một mình", true)]);
}

// Nghiệm thu P-E65: cảnh dự kiến theo Quyển rồi thứ tự dự kiến, Chưa phân bổ ở cuối.
#[test]
fn planned_scenes_are_grouped_by_volume_in_story_order() {
    let f = Fixture::new();
    let (first, second) = (f.volume(), f.volume());
    let key = f.timeline();
    // Khóa thứ tự chỉ so được trong một Quyển: xếp chung thì cảnh của ba nhóm xen lẫn.
    let loose = f.planned_in(key, "Ngoài Quyển", None);
    let expected = [
        (second, "Hai A"),
        (first, "Một A"),
        (second, "Hai B"),
        (first, "Một B"),
    ]
    .map(|(volume, title)| (volume, f.planned_in(key, title, Some(volume))));
    let arc = create_arc(&f.vault, f.context, OpId::new(), "Báo thù", None, NOW).unwrap();
    let member = ArcTarget::Scene(loose);
    add_arc_member(&f.vault, f.context, arc, OpId::new(), member).unwrap();
    let ids = expected.map(|(_, id)| id);
    let found = f.checked();
    assert_eq!(planned_ids(&found), [ids[1], ids[3], ids[0], ids[2], loose]);
    let volumes: Vec<_> = found.planned.iter().map(|s| s.volume_id).collect();
    assert_eq!(
        volumes,
        [Some(first), Some(first), Some(second), Some(second), None]
    );
    assert_eq!(found.planned[4].title, "Ngoài Quyển");
    assert_eq!(found.planned[4].arc_ids, [arc]);
}

// Nghiệm thu P-E65: cảnh có phần ở Doc không thuộc mạch kể vẫn hiện, ở nhóm dự kiến. Cảnh đã cắt thì không.
#[test]
fn a_scene_outside_the_chapter_text_is_planned_not_lost() {
    let f = Fixture::new();
    let key = f.timeline();
    let (chapter, scenes) = f.chapter_scenes(None, key, &[("Ở bản dịch", "p1")]);
    let cut = f.scene(key, "Đã cắt");
    f.run(|tx| {
        tx.execute(
            "UPDATE chapter_docs SET role_code='translation' WHERE chapter_id=?1",
            [chapter.to_bytes()],
        )
        .unwrap();
        tx.execute(
            "UPDATE tl_scenes SET planning_code='cut' WHERE scene_id=?1",
            [cut.as_bytes()],
        )
        .unwrap()
    });
    let found = f.checked();
    assert!(found.chapters[0].scenes.is_empty());
    assert_eq!(planned_ids(&found), scenes);
}

// Nghiệm thu P-E65: sau khi dời Chương, Lưu trữ cảnh, Lưu trữ Chương.
#[test]
fn order_follows_moves_and_archives() {
    let f = Fixture::new();
    let key = f.timeline();
    let pair = [("Sau", "p3"), ("Trước", "p1")];
    let (one, first) = f.chapter_scenes(None, key, &pair);
    let (two, second) = f.chapter_scenes(None, key, &pair);
    let (three, third) = f.chapter_scenes(None, key, &pair);
    let request = LibChapterMoveReq {
        op_id: OpId::new(),
        story_id: f.story,
        context_id: Some(f.context),
        chapter_id: three,
        volume_id: None,
        before_chapter_id: Some(one),
    };
    lib_chapter_move(&f.vault, request, NOW).unwrap();
    archive_scene(&f.vault, f.context, first[1], OpId::new(), NOW).unwrap();
    let found = f.checked();
    assert_eq!(
        units_of(&found),
        [
            (three, Some(third[1])),
            (three, Some(third[0])),
            (one, Some(first[0])),
            (two, Some(second[1])),
            (two, Some(second[0])),
        ]
    );
    assert_eq!(labels(&found.chapters[1]), [("2.1", "Sau", false)]);

    let request = LifecycleReq {
        op_id: OpId::new(),
        story_id: f.story,
        context_id: Some(f.context),
        id: two,
    };
    archive_chapter(&f.vault, request, NOW, &[]).unwrap();
    let found = f.checked();
    let chapters: Vec<_> = found.chapters.iter().map(|c| c.chapter_id).collect();
    assert_eq!(chapters, [three, one]);
    assert!(found.planned.is_empty());
}

// Nghiệm thu P-E65: Timeline tắt vẫn trả đủ; công tắc tính ở Truyện, không ở Quyển.
#[test]
fn a_story_with_timeline_off_still_lists_everything() {
    let f = Fixture::new();
    let volume = f.volume();
    let key = f.timeline();
    let (chapter, scenes) = f.chapter_scenes(Some(volume), key, &[("Có chữ", "p1")]);
    let empty = f.chapter(None);
    let planned = f.planned_in(key, "Dự kiến", Some(volume));
    set_feature(&f.vault, ScopeTarget::Volume(volume), false);
    assert!(f.checked().enabled);

    set_feature(&f.vault, ScopeTarget::Volume(volume), true);
    set_feature(&f.vault, ScopeTarget::Story(f.story), false);
    let found = f.list();
    assert!(!found.enabled);
    assert_eq!(
        units_of(&found),
        [(chapter, Some(scenes[0])), (empty, None)]
    );
    assert_eq!(planned_ids(&found), [planned]);
}

// Nghiệm thu P-E65: Truyện chưa có Timeline thì đọc được và không tự tạo.
#[test]
fn reading_does_not_create_a_timeline() {
    let f = Fixture::new();
    let chapter = f.chapter(None);
    let found = f.checked();
    assert!(found.enabled);
    assert_eq!(units_of(&found), [(chapter, None)]);
    assert!(found.planned.is_empty());
    assert!(list_timelines(&f.vault, f.context).unwrap().is_empty());
}

// Nghiệm thu P-E65: Truyện không có, và Truyện ở Lưu trữ.
#[test]
fn missing_and_archived_stories_are_refused() {
    let f = Fixture::new();
    let code = |story_id| {
        tl_narrative_list(&f.vault, TlNarrativeListReq { story_id })
            .err()
            .unwrap()
            .code
    };
    assert_eq!(code(StoryId::new()), "notfound.object");
    f.run(|tx| {
        let operation = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: f.story.0,
            reason: None,
            now: NOW,
        };
        archive(tx, &operation, &[]).unwrap()
    });
    assert_eq!(code(f.story), "notfound.archived");
}

// Nghiệm thu P-E65: kho mẫu, mở chỉ đọc vì có khả năng mà bản app này không biết.
#[test]
fn sample_vault_is_listed_read_only() {
    let directory = TempDir::new();
    drop(Vault::open(&directory.0).unwrap());
    let sample = Connection::open(directory.0.join("workspace.sqlite3")).unwrap();
    sample.pragma_update(None, "foreign_keys", true).unwrap();
    sample.execute_batch(SAMPLE).unwrap();
    drop(sample);
    let vault = Vault::open(&directory.0).unwrap();
    assert!(vault.is_read_only());

    let found = list(&vault, StoryId(Uuid::from_u128(0x10)));
    assert_eq!(found.chapters.len(), 1);
    let chapter = &found.chapters[0];
    assert_eq!(chapter.chapter_id.0, Uuid::from_u128(0x13));
    assert_eq!(chapter.volume_id, Some(VolumeId(Uuid::from_u128(0x12))));
    assert_eq!(
        (chapter.title.as_str(), chapter.number),
        ("Cầu Bến Gió", Some(1))
    );
    assert_eq!(chapter.scenes[0].scene_id, Uuid::from_u128(0x26));
    assert_eq!(labels(chapter), [("1.1", "Đêm trước khi đi", false)]);
    assert!(found.planned.is_empty());
}

/// Số câu SQL và số lượt giải nén bản văn của một lần đọc.
fn cost(f: &Fixture) -> (usize, usize) {
    thread_local! {static COUNT:Cell<usize>=const { Cell::new(0) };}
    let (_, hits) = with_breakpoints(&[], || {
        f.vault
            .read(DbFile::Workspace, |conn| {
                COUNT.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let found = read_narrative(conn, f.story);
                conn.trace_v2(TraceEventCodes::empty(), None);
                found.map(|_| ())
            })
            .unwrap();
    })
    .unwrap();
    let reads = hits.get("m4.narrative.doc").copied().unwrap_or_default();
    (COUNT.get(), reads)
}

// Nghiệm thu P-E65: chỉ đọc bản văn ở Chương có từ hai cảnh, mỗi Chương một lần; ngoài ra số câu cố định.
#[test]
fn text_is_read_only_where_scenes_need_ordering() {
    let f = Fixture::new();
    let key = f.timeline();
    let single = [("Một", "p1")];
    f.chapter_scenes(None, key, &single);
    f.scene(key, "Dự kiến");
    let (few, reads) = cost(&f);
    assert!(few > 0);
    assert_eq!(reads, 0);
    for _ in 0..20 {
        f.chapter_scenes(None, key, &single);
        f.chapter(None);
        f.scene(key, "Dự kiến");
    }
    assert_eq!(cost(&f), (few, 0));
    for _ in 0..3 {
        f.chapter_scenes(None, key, &[("Sau", "p3"), ("Giữa", "p2"), ("Trước", "p1")]);
    }
    assert_eq!(cost(&f).1, 3);
}

/// Đo ở bản phát hành: `cargo test --release -p lilikan-core --lib narrative_list_at_scale -- --ignored --nocapture`.
#[test]
#[ignore = "measurement"]
fn narrative_list_at_scale() {
    const CHAPTERS: usize = 3_000;
    const SCENES: usize = 10_000;
    let f = Fixture::new();
    let key = f.timeline();
    let ids: Vec<_> = (0..40).map(|i| format!("p{i}")).collect();
    // Mỗi Chương khoảng 2.000 tiếng, chữ khác nhau giữa các đoạn và các Chương.
    let text = |chapter: usize, paragraph: usize| {
        (0..50)
            .map(|word| {
                format!(
                    "t{} ",
                    (chapter * 7919 + paragraph * 104_729 + word * 31) % 6_000
                )
            })
            .collect::<String>()
    };
    for i in 0..CHAPTERS {
        let chapter = f.chapter(None);
        let target = f.prose(chapter);
        let items: Vec<_> = (0..ids.len()).map(|p| text(i, p)).collect();
        let items: Vec<_> = ids
            .iter()
            .zip(&items)
            .map(|(id, text)| (id.as_str(), text.as_str()))
            .collect();
        let rev = save_paragraphs(&f, target, &items);
        let count = SCENES / CHAPTERS + usize::from(i < SCENES % CHAPTERS);
        for scene in 0..count {
            let id = f.scene(key, &format!("Cảnh {scene} ở bến sông của Chương {i}"));
            f.link(id, target, rev, &ids[(count - scene) * 7], 0, Prose);
        }
    }
    let mut times: Vec<_> = (0..5)
        .map(|_| {
            let start = std::time::Instant::now();
            f.list();
            start.elapsed()
        })
        .collect();
    times.sort_unstable();
    let found = f.list();
    let scenes: usize = found.chapters.iter().map(|c| c.scenes.len()).sum();
    assert_eq!((found.chapters.len(), scenes), (CHAPTERS, SCENES));
    let json = serde_json::to_vec(&found).unwrap().len();
    eprintln!(
        "median {:?}, all {times:?}, json {json} bytes, cost {:?}",
        times[2],
        cost(&f)
    );
}
