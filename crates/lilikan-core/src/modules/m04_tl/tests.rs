mod exchange;
use uuid::Uuid;

mod anchor_save;
mod arc_archive;
mod arc_save;
mod chapter_scenes;
mod narrative_list;
mod parts;
mod planned_order;
mod reader;
mod scene_change;
mod scene_moves;
mod volume_lifecycle;

use super::*;
use crate::{
    common::{
        UtcMs,
        file_ops::TempDir,
        id::{ChapterId, OpId, VolumeId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibChapterMoveReq, LibStoryCreateReq, LibStoryGetReq,
            LibVolumeCreateReq, lib_chapter_create, lib_chapter_move, lib_story_create,
            lib_story_get, lib_volume_create,
        },
        n6_framework::configuration::{
            CfgModuleSetReq, CfgScopeGetReq, ModuleChange, ModuleLevel, cfg_module_set,
            cfg_scope_get,
        },
    },
};

const NOW: UtcMs = 7;

struct Fixture {
    vault: Vault,
    _directory: TempDir,
    story: StoryId,
    context: ContextId,
}

impl Fixture {
    fn new() -> Self {
        let directory = TempDir::new();
        let vault = Vault::open(&directory.0).unwrap();
        let (story, context) = create_story(&vault);
        Self {
            vault,
            _directory: directory,
            story,
            context,
        }
    }

    fn timeline(&self) -> TimelineKey {
        create_timeline(&self.vault, self.context, OpId::new(), "Tuyến kể")
            .unwrap()
            .key
    }

    fn volume(&self) -> VolumeId {
        create_volume(&self.vault, self.story)
    }

    fn chapter(&self, volume_id: Option<VolumeId>) -> ChapterId {
        let chapter_id = lib_chapter_create(
            &self.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: Some(self.context),
                volume_id,
            },
            NOW,
        )
        .unwrap()
        .chapter_id;
        // N2 mở lại Chương trống cuối nhóm. Đặt tên để ca dùng tạo từng Chương riêng.
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title = 'Chương có tên' WHERE chapter_id = ?1",
                    [chapter_id.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        chapter_id
    }

    fn view(&self, key: TimelineKey) -> TimelineView {
        read_timeline(&self.vault, key).unwrap()
    }

    fn scene(&self, key: TimelineKey, title: &str) -> Uuid {
        self.scene_at(key, title, None)
    }

    fn scene_in(&self, key: TimelineKey, title: &str, volume: VolumeId) -> Uuid {
        self.scene_at(key, title, Some(volume))
    }

    fn scene_at(&self, key: TimelineKey, title: &str, volume_id: Option<VolumeId>) -> Uuid {
        create_scene(
            &self.vault,
            key,
            OpId::new(),
            fields(title),
            ScenePosition {
                volume_id,
                before_scene_id: None,
            },
            NOW,
        )
        .unwrap()
    }
}

fn create_story(vault: &Vault) -> (StoryId, ContextId) {
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, NOW)
        .unwrap()
        .story_id;
    // Tạo Truyện kế phải trả một phạm vi khác thay vì mở lại Truyện trống.
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE stories SET title = 'Truyện có tên' WHERE story_id = ?1",
                [story.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let context = lib_story_get(vault, LibStoryGetReq { story_id: story })
        .unwrap()
        .context_id;
    enable(vault, ScopeTarget::Story(story));
    (story, context)
}

fn enable(vault: &Vault, target: ScopeTarget) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Module {
                module_code: "m04_tl".into(),
                level: ModuleLevel::Basic.into(),
            },
        },
        NOW,
    )
    .unwrap();
}

fn set_feature(vault: &Vault, target: ScopeTarget, enabled: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Feature {
                feature_key: "tl.lin".into(),
                enabled: enabled.into(),
            },
        },
        NOW,
    )
    .unwrap();
}

fn create_volume(vault: &Vault, story_id: StoryId) -> VolumeId {
    let volume_id = lib_volume_create(
        vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id,
        },
        NOW,
    )
    .unwrap()
    .volume_id;
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE volumes SET title = 'Quyển có tên' WHERE volume_id = ?1",
                [volume_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    volume_id
}

fn fields(title: &str) -> SceneFields<'_> {
    SceneFields {
        title,
        summary: None,
        type_code: None,
    }
}

fn scene_ids(scenes: &[PlannedScene]) -> Vec<Uuid> {
    scenes.iter().map(|scene| scene.scene_id).collect()
}

fn member_count(vault: &Vault, arc_id: Uuid) -> i64 {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT COUNT(*) FROM tl_arc_members WHERE arc_id = ?1",
                [arc_id.as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

#[test]
fn creates_three_unallocated_scenes_without_chapters() {
    // Nghiệm thu P-M20: Truyện chưa có Chương đọc ba cảnh theo thứ tự tạo.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let first = fixture.scene(key, "Ba");
    let second = fixture.scene(key, "Hai");
    let third = fixture.scene(key, "Một");

    let view = fixture.view(key);
    assert!(view.chapters.is_empty());
    assert_eq!(scene_ids(&view.unallocated), [first, second, third]);
    assert!(
        view.unallocated
            .windows(2)
            .all(|pair| pair[0].plan_sort_key < pair[1].plan_sort_key)
    );
    let object = fixture.vault.read_object(first).unwrap().unwrap();
    assert_eq!(object.kind, "tl_scene");
    assert_eq!(object.owner_scope_id, Some(fixture.story.0));
}

#[test]
fn inserts_and_reorders_scenes_without_changing_neighbor_keys() {
    // Nghiệm thu P-M20: chèn giữa cảnh 1 và 2 giữ khóa cảnh 1 và 3.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let first = fixture.scene(key, "Một");
    let second = fixture.scene(key, "Hai");
    let third = fixture.scene(key, "Ba");
    let before = fixture.view(key);
    let op = OpId::new();
    let position = ScenePosition {
        volume_id: None,
        before_scene_id: Some(second),
    };
    let inserted = create_scene(&fixture.vault, key, op, fields("Chèn"), position, NOW).unwrap();
    assert_eq!(
        create_scene(&fixture.vault, key, op, fields("Chèn"), position, NOW).unwrap(),
        inserted
    );
    let after = fixture.view(key);

    assert_eq!(
        scene_ids(&after.unallocated),
        [first, inserted, second, third]
    );
    assert_eq!(
        after.unallocated[0].plan_sort_key,
        before.unallocated[0].plan_sort_key
    );
    assert_eq!(
        after.unallocated[2].plan_sort_key,
        before.unallocated[1].plan_sort_key
    );
    assert_eq!(
        after.unallocated[3].plan_sort_key,
        before.unallocated[2].plan_sort_key
    );
    let position = ScenePosition {
        volume_id: None,
        before_scene_id: Some(first),
    };
    move_scene(&fixture.vault, fixture.context, third, position).unwrap();
    let moved = fixture.view(key);
    assert_eq!(
        scene_ids(&moved.unallocated),
        [third, first, inserted, second]
    );
    move_scene(&fixture.vault, fixture.context, third, position).unwrap();
    assert_eq!(fixture.view(key), moved);
}

#[test]
fn legacy_scene_keys_keep_read_order_and_make_room_for_an_insertion() {
    // P-M20 vòng 1: giữ khóa cũ, kể cả khóa rỗng; thời điểm tạo rồi ID phá hòa.
    // P-G89 ca 2: chèn vào giữa hai khóa bằng nhau thì cấp lại khóa, trước đó trả conflict.state.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let first = fixture.scene(key, "Cảnh cũ thứ nhất");
    let second = fixture.scene(key, "Cảnh cũ thứ hai");
    let third = fixture.scene(key, "Cảnh cũ thứ ba");
    let mut tied = [first, second];
    tied.sort_unstable();

    for old_key in ["", "O"] {
        fixture
            .vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE tl_scenes SET plan_sort_key = ?2, created_utc_ms = ?3
                     WHERE context_id = ?1",
                    rusqlite::params![fixture.context.to_bytes(), old_key, NOW],
                )?;
                tx.execute(
                    "UPDATE tl_scenes SET created_utc_ms = ?2 WHERE scene_id = ?1",
                    rusqlite::params![third.as_bytes(), NOW - 1],
                )?;
                Ok(())
            })
            .unwrap();
        let before = fixture.view(key);
        assert_eq!(scene_ids(&before.unallocated), [third, tied[0], tied[1]]);
        assert!(
            before
                .unallocated
                .iter()
                .all(|scene| scene.plan_sort_key == old_key)
        );

        let position = ScenePosition {
            volume_id: None,
            before_scene_id: Some(tied[1]),
        };
        let added = create_scene(
            &fixture.vault,
            key,
            OpId::new(),
            fields("Chèn giữa hai khóa bằng nhau"),
            position,
            NOW,
        )
        .unwrap();
        let after = fixture.view(key);
        assert_eq!(
            scene_ids(&after.unallocated),
            [third, tied[0], added, tied[1]]
        );
        archive_scene(&fixture.vault, fixture.context, added, OpId::new(), NOW).unwrap();
    }
}

#[test]
fn moves_scenes_only_into_volumes_in_the_same_story() {
    // Nghiệm thu P-M20: Quyển cùng Truyện được nhận, Quyển khác Truyện trả input.invalid.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let local = fixture.volume();
    let (other, _) = create_story(&fixture.vault);
    let foreign = create_volume(&fixture.vault, other);
    let scene = fixture.scene(key, "Dời cảnh");

    let position = ScenePosition {
        volume_id: Some(local),
        before_scene_id: None,
    };
    move_scene(&fixture.vault, fixture.context, scene, position).unwrap();
    let view = fixture.view(key);
    assert!(view.unallocated.is_empty());
    assert_eq!(view.volumes[0].volume_id, local);
    assert_eq!(scene_ids(&view.volumes[0].planned_scenes), [scene]);

    let position = ScenePosition {
        volume_id: Some(foreign),
        before_scene_id: None,
    };
    assert_eq!(
        move_scene(&fixture.vault, fixture.context, scene, position)
            .unwrap_err()
            .code,
        "input.invalid"
    );
    let rejected = OpId::new();
    assert_eq!(
        create_scene(&fixture.vault, key, rejected, fields("Sai"), position, NOW)
            .unwrap_err()
            .code,
        "input.invalid"
    );
    assert!(fixture.vault.read_object(rejected.0).unwrap().is_none());
    assert_eq!(fixture.view(key), view);
    let unallocated = ScenePosition {
        volume_id: None,
        before_scene_id: None,
    };
    move_scene(&fixture.vault, fixture.context, scene, unallocated).unwrap();
    assert_eq!(scene_ids(&fixture.view(key).unallocated), [scene]);
}

#[test]
fn overlays_arcs_without_reordering_chapters() {
    // Nghiệm thu P-M20: Arc chồng ở Chương 3, Chương 6 ngoài Quyển giữ vị trí kể của N2.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let first_volume = fixture.volume();
    let second_volume = fixture.volume();
    assert_ne!(first_volume, second_volume);
    let chapters = [
        fixture.chapter(Some(first_volume)),
        fixture.chapter(Some(first_volume)),
        fixture.chapter(Some(first_volume)),
        fixture.chapter(Some(second_volume)),
        fixture.chapter(Some(second_volume)),
        fixture.chapter(None),
    ];
    let arc_a = create_arc(&fixture.vault, fixture.context, OpId::new(), "A", None, NOW).unwrap();
    let arc_b = create_arc(&fixture.vault, fixture.context, OpId::new(), "B", None, NOW).unwrap();
    for (arc, members) in [(arc_a, &chapters[..3]), (arc_b, &chapters[2..5])] {
        for &chapter in members {
            add_arc_member(
                &fixture.vault,
                fixture.context,
                arc,
                OpId::new(),
                ArcTarget::Chapter(chapter),
            )
            .unwrap();
        }
    }
    let read_order = |view: &TimelineView| {
        view.chapters
            .iter()
            .map(|c| c.chapter_id)
            .collect::<Vec<_>>()
    };
    let view = fixture.view(key);
    assert_eq!(read_order(&view), chapters);
    assert_eq!(view.chapters[5].volume_id, None);
    assert_eq!(view.chapters[4].volume_id, Some(second_volume));
    assert_eq!(view.chapters[2].arc_ids.len(), 2);
    assert!(view.chapters[2].arc_ids.contains(&arc_a));
    assert!(view.chapters[2].arc_ids.contains(&arc_b));
    assert!(view.chapters[5].arc_ids.is_empty());

    lib_chapter_move(
        &fixture.vault,
        LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: fixture.story,
            context_id: Some(fixture.context),
            chapter_id: chapters[5],
            volume_id: None,
            before_chapter_id: Some(chapters[3]),
        },
        NOW,
    )
    .unwrap();
    assert_eq!(
        read_order(&fixture.view(key)),
        [
            chapters[0],
            chapters[1],
            chapters[2],
            chapters[5],
            chapters[3],
            chapters[4]
        ]
    );
}

#[test]
fn duplicate_arc_membership_creates_only_one_row() {
    // Nghiệm thu P-M20: thêm Chương vào cùng Arc hai lần chỉ có một hàng.
    let fixture = Fixture::new();
    let arc = create_arc(&fixture.vault, fixture.context, OpId::new(), "A", None, NOW).unwrap();
    let target = ArcTarget::Chapter(fixture.chapter(None));
    let op = OpId::new();
    for id in [op, op, OpId::new()] {
        add_arc_member(&fixture.vault, fixture.context, arc, id, target).unwrap();
    }
    assert_eq!(member_count(&fixture.vault, arc), 1);
    remove_arc_member(&fixture.vault, fixture.context, arc, target).unwrap();
    remove_arc_member(&fixture.vault, fixture.context, arc, target).unwrap();
    assert_eq!(member_count(&fixture.vault, arc), 0);
}

#[test]
fn creating_another_story_timeline_reuses_existing_row() {
    // Nghiệm thu P-M20: lần tạo story thứ hai trả lại Timeline hiện có kể cả op_id khác.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    rename_timeline(&fixture.vault, key, "Tên mới").unwrap();
    let reused = create_timeline(&fixture.vault, fixture.context, OpId::new(), "Khác").unwrap();
    assert_eq!(reused.key, key);
    assert_eq!(reused.name, "Tên mới");
    let count = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
        "SELECT COUNT(*) FROM tl_timelines WHERE context_id = ?1 AND timeline_kind = 'story'",
        [fixture.context.to_bytes()], |row| row.get::<_, i64>(0),
    )?)
        })
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn seeds_each_scope_and_only_repairs_missing_builtin_types() {
    // Nghiệm thu P-M20: Timeline ở Truyện khác giữ tên và màu loại của Truyện cũ.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let action = fixture
        .view(key)
        .scene_types
        .into_iter()
        .find(|item| item.type_code == "action")
        .unwrap();
    assert_eq!(action.name, "Hành động");
    update_scene_type(
        &fixture.vault,
        fixture.context,
        "action",
        "Đã đổi",
        Some("#123456"),
    )
    .unwrap();
    let (_, other_context) = create_story(&fixture.vault);
    let other = create_timeline(&fixture.vault, other_context, OpId::new(), "Khác")
        .unwrap()
        .key;
    assert_eq!(
        fixture
            .view(other)
            .scene_types
            .into_iter()
            .find(|item| item.type_code == "action")
            .unwrap(),
        action
    );

    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM tl_scene_types WHERE scope_id = ?1 AND type_code = 'dialogue'",
                [fixture.story.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    create_timeline(&fixture.vault, fixture.context, OpId::new(), "Tuyến kể").unwrap();
    let types = fixture.view(key).scene_types;
    assert_eq!(types.len(), 6);
    let renamed = types
        .iter()
        .find(|item| item.type_code == "action")
        .unwrap();
    assert_eq!(renamed.name, "Đã đổi");
    assert_eq!(renamed.color.as_deref(), Some("#123456"));
    assert!(types.iter().any(|kind| kind.type_code == "dialogue"));
}

#[test]
fn disabling_feature_blocks_writes_but_keeps_data_readable() {
    // Nghiệm thu P-M45 và P-M20: tắt tl.lin chặn ghi, đọc và bật lại giữ dữ liệu.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let scene = fixture.scene(key, "Giữ lại");
    let arc = create_arc(&fixture.vault, fixture.context, OpId::new(), "A", None, NOW).unwrap();
    let before = fixture.view(key);
    let scope = ScopeTarget::Story(fixture.story);
    set_feature(&fixture.vault, scope, false);

    let errors = [
        create_timeline(&fixture.vault, fixture.context, OpId::new(), "Khác").unwrap_err(),
        rename_timeline(&fixture.vault, key, "Khác").unwrap_err(),
        update_scene(&fixture.vault, fixture.context, scene, fields("Khác")).unwrap_err(),
        archive_scene(&fixture.vault, fixture.context, scene, OpId::new(), NOW).unwrap_err(),
        update_scene_type(&fixture.vault, fixture.context, "action", "Khác", None).unwrap_err(),
        update_arc(&fixture.vault, fixture.context, arc, "Khác", None).unwrap_err(),
        add_arc_member(
            &fixture.vault,
            fixture.context,
            arc,
            OpId::new(),
            ArcTarget::Scene(scene),
        )
        .unwrap_err(),
    ];
    for error in errors {
        assert_eq!(error.code, "module.off");
        assert_eq!(error.detail.as_deref(), Some("tl.lin"));
    }
    assert_eq!(fixture.view(key), before);
    assert_eq!(
        list_timelines(&fixture.vault, fixture.context)
            .unwrap()
            .as_slice(),
        std::slice::from_ref(&before.timeline)
    );

    set_feature(&fixture.vault, scope, true);
    assert_eq!(fixture.view(key), before);
    update_scene(&fixture.vault, fixture.context, scene, fields("Đã bật")).unwrap();
    assert_eq!(fixture.view(key).unallocated[0].title, "Đã bật");
}

#[test]
fn archive_and_restore_keep_scene_placement_and_direct_arc_links() {
    // Nghiệm thu P-M20: sửa cảnh, lưu trữ, khôi phục; một cảnh có thể thuộc hai Arc.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let volume = fixture.volume();
    let scene = create_scene(
        &fixture.vault,
        key,
        OpId::new(),
        fields("Cảnh"),
        ScenePosition {
            volume_id: Some(volume),
            before_scene_id: None,
        },
        NOW,
    )
    .unwrap();
    let fields = SceneFields {
        title: "Giữ dấu",
        summary: Some("Tóm tắt"),
        type_code: Some("action"),
    };
    update_scene(&fixture.vault, fixture.context, scene, fields).unwrap();
    let a = create_arc(&fixture.vault, fixture.context, OpId::new(), "A", None, NOW).unwrap();
    let b = create_arc(&fixture.vault, fixture.context, OpId::new(), "B", None, NOW).unwrap();
    update_arc(
        &fixture.vault,
        fixture.context,
        a,
        "Đổi Arc",
        Some("#654321"),
    )
    .unwrap();
    for arc in [a, b] {
        add_arc_member(
            &fixture.vault,
            fixture.context,
            arc,
            OpId::new(),
            ArcTarget::Scene(scene),
        )
        .unwrap();
    }
    let before = fixture.view(key);
    let planned = &before.volumes[0].planned_scenes[0];
    assert_eq!(
        (
            planned.title.as_str(),
            planned.summary.as_deref(),
            planned.type_code.as_deref()
        ),
        ("Giữ dấu", Some("Tóm tắt"), Some("action"))
    );
    assert_eq!(planned.arc_ids.len(), 2);
    assert!(before.arcs.iter().any(|arc| arc.arc_id == a
        && arc.title == "Đổi Arc"
        && arc.color.as_deref() == Some("#654321")));

    let archive_op = OpId::new();
    archive_scene(&fixture.vault, fixture.context, scene, archive_op, NOW).unwrap();
    archive_scene(&fixture.vault, fixture.context, scene, archive_op, NOW).unwrap();
    assert!(fixture.view(key).volumes[0].planned_scenes.is_empty());
    assert_eq!(
        fixture.vault.read_object(scene).unwrap().unwrap().lifecycle,
        "archived"
    );
    assert_eq!(
        update_scene(&fixture.vault, fixture.context, scene, fields)
            .unwrap_err()
            .code,
        "notfound.archived"
    );

    let restore_op = OpId::new();
    restore_scene(&fixture.vault, fixture.context, scene, restore_op, NOW).unwrap();
    restore_scene(&fixture.vault, fixture.context, scene, restore_op, NOW).unwrap();
    assert_eq!(fixture.view(key), before);
}

#[test]
fn standalone_timelines_share_library_arcs_and_overlay_only_their_scenes() {
    // P-M20 vòng 1: mọi Arc trong ngữ cảnh Thư viện hiện trên cả hai Timeline.
    let fixture = Fixture::new();
    let (library_id, context) = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT scope_id, context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| {
                    Ok((
                        LibraryId::from_bytes(row.get(0)?),
                        ContextId::from_bytes(row.get(1)?),
                    ))
                },
            )?)
        })
        .unwrap();
    enable(&fixture.vault, ScopeTarget::Library(library_id));
    let op = OpId::new();
    let first = create_timeline(&fixture.vault, context, op, "Một").unwrap();
    let second = create_timeline(&fixture.vault, context, OpId::new(), "Hai").unwrap();
    assert_eq!(first.kind, TimelineKind::Standalone);
    assert_eq!(
        create_timeline(&fixture.vault, context, op, "Một").unwrap(),
        first
    );
    assert_ne!(first.key, second.key);
    let first_scene = fixture.scene(first.key, "Cảnh A");
    let other_scene = fixture.scene(first.key, "Cảnh A ngoài Arc");
    let second_scene = fixture.scene(second.key, "Cảnh B");
    let shared = create_arc(
        &fixture.vault,
        context,
        OpId::new(),
        "Arc dùng chung",
        None,
        NOW,
    )
    .unwrap();
    let empty = create_arc(&fixture.vault, context, OpId::new(), "Arc rỗng", None, NOW).unwrap();
    for scene in [first_scene, second_scene] {
        add_arc_member(
            &fixture.vault,
            context,
            shared,
            OpId::new(),
            ArcTarget::Scene(scene),
        )
        .unwrap();
    }

    let first_view = fixture.view(first.key);
    let second_view = fixture.view(second.key);
    assert_eq!(first_view.arcs, second_view.arcs);
    assert_eq!(first_view.arcs.len(), 2);
    assert!(first_view.arcs.iter().any(|arc| arc.arc_id == empty));
    assert_eq!(
        scene_ids(&first_view.unallocated),
        [first_scene, other_scene]
    );
    assert_eq!(first_view.unallocated[0].arc_ids, [shared]);
    assert!(first_view.unallocated[1].arc_ids.is_empty());
    assert_eq!(scene_ids(&second_view.unallocated), [second_scene]);
    assert_eq!(second_view.unallocated[0].arc_ids, [shared]);
}

#[test]
fn arc_rejects_chapters_and_scenes_from_another_context() {
    // Nghiệm thu P-M20: cả hai loại thành viên phải thuộc cùng ngữ cảnh Arc.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let arc = create_arc(&fixture.vault, fixture.context, OpId::new(), "A", None, NOW).unwrap();
    let scene = fixture.scene(key, "Cảnh");
    let chapter = fixture.chapter(None);
    let (_, other) = create_story(&fixture.vault);
    let foreign = create_arc(&fixture.vault, other, OpId::new(), "B", None, NOW).unwrap();
    for target in [ArcTarget::Scene(scene), ArcTarget::Chapter(chapter)] {
        assert_eq!(
            add_arc_member(&fixture.vault, other, foreign, OpId::new(), target)
                .unwrap_err()
                .code,
            "input.invalid"
        );
    }
    assert_eq!(member_count(&fixture.vault, arc), 0);
    assert_eq!(member_count(&fixture.vault, foreign), 0);
}

fn effective_linear_feature(vault: &Vault, target: ScopeTarget) -> bool {
    cfg_scope_get(vault, CfgScopeGetReq { target })
        .unwrap()
        .features[LINEAR_FEATURE]
        .value
}

#[test]
fn review_b1_volume_can_disable_scene_creation_in_an_enabled_story() {
    // P-M20 vòng 1: chỉ nhóm đích quyết định khả dụng, lượt bị chặn không để lại đối tượng.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let volume_id = fixture.volume();
    let story = ScopeTarget::Story(fixture.story);
    let volume = ScopeTarget::Volume(volume_id);
    let position = ScenePosition {
        volume_id: Some(volume_id),
        before_scene_id: None,
    };

    assert!(effective_linear_feature(&fixture.vault, volume));
    set_feature(&fixture.vault, volume, false);
    assert!(effective_linear_feature(&fixture.vault, story));
    assert!(!effective_linear_feature(&fixture.vault, volume));

    let op = OpId::new();
    let error =
        create_scene(&fixture.vault, key, op, fields("Bị chặn"), position, NOW).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(error.detail.as_deref(), Some(LINEAR_FEATURE));
    assert!(fixture.vault.read_object(op.0).unwrap().is_none());
    assert!(fixture.view(key).volumes[0].planned_scenes.is_empty());

    let unallocated = fixture.scene(key, "Truyện vẫn bật");
    assert_eq!(scene_ids(&fixture.view(key).unallocated), [unallocated]);
}

#[test]
fn review_b1_volume_can_enable_scene_creation_in_a_disabled_story() {
    // P-M20 vòng 1: Quyển bật ghi được, nhóm Chưa phân bổ vẫn chịu cấu hình Truyện.
    let fixture = Fixture::new();
    let key = fixture.timeline();
    let volume_id = fixture.volume();
    let story = ScopeTarget::Story(fixture.story);
    let volume = ScopeTarget::Volume(volume_id);
    let position = ScenePosition {
        volume_id: Some(volume_id),
        before_scene_id: None,
    };

    set_feature(&fixture.vault, story, false);
    assert!(!effective_linear_feature(&fixture.vault, volume));
    set_feature(&fixture.vault, volume, true);
    assert!(!effective_linear_feature(&fixture.vault, story));
    assert!(effective_linear_feature(&fixture.vault, volume));

    let op = OpId::new();
    let scene = create_scene(
        &fixture.vault,
        key,
        op,
        fields("Trong Quyển"),
        position,
        NOW,
    )
    .unwrap();
    assert_eq!(
        create_scene(
            &fixture.vault,
            key,
            op,
            fields("Trong Quyển"),
            position,
            NOW
        )
        .unwrap(),
        scene
    );
    assert_eq!(
        scene_ids(&fixture.view(key).volumes[0].planned_scenes),
        [scene]
    );
    assert_eq!(
        fixture
            .vault
            .read_object(scene)
            .unwrap()
            .unwrap()
            .owner_scope_id,
        Some(fixture.story.0)
    );

    let rejected = OpId::new();
    let unallocated = ScenePosition {
        volume_id: None,
        before_scene_id: None,
    };
    let error = create_scene(
        &fixture.vault,
        key,
        rejected,
        fields("Ngoài Quyển"),
        unallocated,
        NOW,
    )
    .unwrap_err();
    assert_eq!(error.code, "module.off");
    assert!(fixture.vault.read_object(rejected.0).unwrap().is_none());
    assert!(fixture.view(key).unallocated.is_empty());
}

impl Fixture {
    fn first_scene(&self, op_id: OpId, title: &str, volume_id: VolumeId) -> Result<Uuid, AppError> {
        create_story_scene(
            &self.vault,
            self.context,
            "Tuyến kể",
            op_id,
            SceneFields {
                type_code: Some("action"),
                ..fields(title)
            },
            at_end(Some(volume_id)),
            NOW,
        )
    }

    fn volume_scene(&self) -> (TimelineKey, VolumeId, Uuid) {
        let key = self.timeline();
        let volume = self.volume();
        let scene = create_scene(
            &self.vault,
            key,
            OpId::new(),
            fields("Cảnh cũ"),
            at_end(Some(volume)),
            NOW,
        )
        .unwrap();
        (key, volume, scene)
    }
}

fn at_end(volume_id: Option<VolumeId>) -> ScenePosition {
    ScenePosition {
        volume_id,
        before_scene_id: None,
    }
}

#[test]
fn review_r2_first_scene_creates_one_timeline_in_an_enabled_volume() {
    // P-M20 vòng 2: Quyển bật ghi được cảnh đầu và dùng lại Timeline qua các lượt ghi.
    let fixture = Fixture::new();
    let volume_id = fixture.volume();
    set_feature(&fixture.vault, ScopeTarget::Story(fixture.story), false);
    set_feature(&fixture.vault, ScopeTarget::Volume(volume_id), true);
    assert!(
        list_timelines(&fixture.vault, fixture.context)
            .unwrap()
            .is_empty()
    );

    let op = OpId::new();
    let first = fixture.first_scene(op, "Cảnh thứ nhất", volume_id).unwrap();
    assert_eq!(
        fixture.first_scene(op, "Cảnh thứ nhất", volume_id).unwrap(),
        first
    );
    let second = fixture
        .first_scene(OpId::new(), "Cảnh thứ hai", volume_id)
        .unwrap();

    let timelines = list_timelines(&fixture.vault, fixture.context).unwrap();
    assert_eq!(timelines.len(), 1);
    let view = fixture.view(timelines[0].key);
    assert_eq!(view.timeline.kind, TimelineKind::Story);
    assert_eq!(view.scene_types.len(), 6);
    assert_eq!(scene_ids(&view.volumes[0].planned_scenes), [first, second]);
    assert!(view.unallocated.is_empty());
}

#[test]
fn review_r2_disabled_destination_does_not_initialize_timeline() {
    // P-M20 vòng 2: kiểm tính năng trước cả khi khởi tạo Timeline.
    let fixture = Fixture::new();
    let volume_id = fixture.volume();
    set_feature(&fixture.vault, ScopeTarget::Volume(volume_id), false);
    let op = OpId::new();
    let error = fixture
        .first_scene(op, "Bị từ chối", volume_id)
        .unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(error.detail.as_deref(), Some(LINEAR_FEATURE));
    assert!(
        list_timelines(&fixture.vault, fixture.context)
            .unwrap()
            .is_empty()
    );
    assert!(fixture.vault.read_object(op.0).unwrap().is_none());
}

#[test]
fn review_r2_first_scene_failure_rolls_back_timeline_types_and_object() {
    // P-M20 vòng 2: ngắt ở lệnh chèn cảnh sau khi Timeline và đối tượng đã được ghi.
    let fixture = Fixture::new();
    let volume_id = fixture.volume();
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER m20_abort_scene_insert BEFORE INSERT ON tl_scenes
             WHEN EXISTS (SELECT 1 FROM tl_timelines WHERE timeline_id = NEW.timeline_id)
              AND EXISTS (SELECT 1 FROM objects WHERE object_id = NEW.scene_id)
             BEGIN
               SELECT RAISE(ABORT, 'P-M20 forced scene insert failure');
             END;",
            )?;
            Ok(())
        })
        .unwrap();

    let op = OpId::new();
    let error = fixture
        .first_scene(op, "Ghi lại được", volume_id)
        .unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(
        error.detail.as_deref(),
        Some("P-M20 forced scene insert failure")
    );
    assert!(
        list_timelines(&fixture.vault, fixture.context)
            .unwrap()
            .is_empty()
    );
    assert!(fixture.vault.read_object(op.0).unwrap().is_none());
    let type_count: i64 = fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            let count = tx.query_row(
                "SELECT count(*) FROM tl_scene_types WHERE scope_id = ?1",
                [fixture.story.to_bytes()],
                |row| row.get(0),
            )?;
            tx.execute_batch("DROP TRIGGER m20_abort_scene_insert")?;
            Ok(count)
        })
        .unwrap();
    assert_eq!(type_count, 0);
    assert_eq!(
        fixture.first_scene(op, "Ghi lại được", volume_id).unwrap(),
        op.0
    );
    let timelines = list_timelines(&fixture.vault, fixture.context).unwrap();
    assert_eq!(timelines.len(), 1);
    assert_eq!(
        scene_ids(&fixture.view(timelines[0].key).volumes[0].planned_scenes),
        [op.0]
    );
}

#[test]
fn review_r2_edit_checks_current_volume_in_both_directions() {
    let fixture = Fixture::new();
    let (key, volume, scene) = fixture.volume_scene();
    let story = ScopeTarget::Story(fixture.story);
    let volume = ScopeTarget::Volume(volume);
    set_feature(&fixture.vault, story, false);
    set_feature(&fixture.vault, volume, true);

    let allowed = update_scene(&fixture.vault, fixture.context, scene, fields("Đã sửa"));
    let after_allowed = fixture.view(key);
    set_feature(&fixture.vault, story, true);
    set_feature(&fixture.vault, volume, false);

    let denied = update_scene(&fixture.vault, fixture.context, scene, fields("Bị chặn"));
    assert_eq!(
        (
            allowed.is_ok(),
            denied.as_ref().err().map(|error| error.code.as_str())
        ),
        (true, Some("module.off"))
    );
    assert_eq!(after_allowed.volumes[0].planned_scenes[0].title, "Đã sửa");
    assert_eq!(fixture.view(key), after_allowed);
}

#[test]
fn review_r2_move_checks_source_and_destination_scopes() {
    let fixture = Fixture::new();
    let (key, source_id, scene) = fixture.volume_scene();
    let destination_id = fixture.volume();
    let story = ScopeTarget::Story(fixture.story);
    let source = ScopeTarget::Volume(source_id);
    let destination = ScopeTarget::Volume(destination_id);
    let before = fixture.view(key);

    for (source_on, destination_on) in [(false, true), (true, false), (false, false)] {
        set_feature(&fixture.vault, source, source_on);
        set_feature(&fixture.vault, destination, destination_on);
        let error = move_scene(
            &fixture.vault,
            fixture.context,
            scene,
            at_end(Some(destination_id)),
        )
        .unwrap_err();
        assert_eq!(error.code, "module.off");
        assert_eq!(fixture.view(key), before);
    }

    set_feature(&fixture.vault, story, false);
    set_feature(&fixture.vault, source, true);
    set_feature(&fixture.vault, destination, true);
    move_scene(
        &fixture.vault,
        fixture.context,
        scene,
        at_end(Some(destination_id)),
    )
    .unwrap();
    let moved = fixture.view(key);
    assert!(moved.volumes[0].planned_scenes.is_empty());
    assert_eq!(scene_ids(&moved.volumes[1].planned_scenes), [scene]);

    let error = move_scene(&fixture.vault, fixture.context, scene, at_end(None)).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(fixture.view(key), moved);
    set_feature(&fixture.vault, story, true);
    move_scene(&fixture.vault, fixture.context, scene, at_end(None)).unwrap();
    set_feature(&fixture.vault, story, false);
    let error = move_scene(
        &fixture.vault,
        fixture.context,
        scene,
        at_end(Some(destination_id)),
    )
    .unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(scene_ids(&fixture.view(key).unallocated), [scene]);
}

#[test]
fn review_r2_archive_checks_current_placement() {
    let fixture = Fixture::new();
    let (key, volume, scene) = fixture.volume_scene();
    let story = ScopeTarget::Story(fixture.story);
    let volume = ScopeTarget::Volume(volume);
    let op = OpId::new();
    let before = fixture.view(key);

    set_feature(&fixture.vault, volume, false);
    let error = archive_scene(&fixture.vault, fixture.context, scene, op, NOW).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(fixture.view(key), before);

    set_feature(&fixture.vault, story, false);
    set_feature(&fixture.vault, volume, true);
    archive_scene(&fixture.vault, fixture.context, scene, op, NOW).unwrap();
    archive_scene(&fixture.vault, fixture.context, scene, op, NOW).unwrap();
    assert!(fixture.view(key).volumes[0].planned_scenes.is_empty());
    assert_eq!(
        fixture.vault.read_object(scene).unwrap().unwrap().lifecycle,
        "archived"
    );
}

#[test]
fn review_r2_restore_checks_saved_placement() {
    let fixture = Fixture::new();
    let (key, volume, scene) = fixture.volume_scene();
    let story = ScopeTarget::Story(fixture.story);
    let volume = ScopeTarget::Volume(volume);
    let before = fixture.view(key);
    archive_scene(&fixture.vault, fixture.context, scene, OpId::new(), NOW).unwrap();
    let op = OpId::new();

    set_feature(&fixture.vault, volume, false);
    let error = restore_scene(&fixture.vault, fixture.context, scene, op, NOW).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(
        fixture.vault.read_object(scene).unwrap().unwrap().lifecycle,
        "archived"
    );

    set_feature(&fixture.vault, story, false);
    set_feature(&fixture.vault, volume, true);
    restore_scene(&fixture.vault, fixture.context, scene, op, NOW).unwrap();
    restore_scene(&fixture.vault, fixture.context, scene, op, NOW).unwrap();
    assert_eq!(fixture.view(key), before);
}

// Nghiệm thu P-E01: đo câu SQL thực chạy trong cùng giao dịch.
#[test]
fn timeline_shelf_query_count() {
    use rusqlite::trace::TraceEventCodes;
    use std::cell::Cell;
    thread_local! {static COUNT:Cell<usize>=const { Cell::new(0) };}
    let f = Fixture::new();
    let measure = |size| {
        f.vault
            .read(DbFile::Workspace, |conn| {
                COUNT.set(0);
                conn.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| COUNT.set(COUNT.get() + 1)),
                );
                let shelf = commands::read_shelf(conn)?;
                conn.trace_v2(TraceEventCodes::empty(), None);
                assert_eq!(shelf.stories.len(), size);
                Ok(COUNT.get())
            })
            .unwrap()
    };
    for _ in 1..5 {
        create_story(&f.vault);
    }
    let small = measure(5);
    assert!(small > 0);
    for _ in 5..500 {
        create_story(&f.vault);
    }
    assert_eq!(small, measure(500));
}

// Nghiệm thu P-E01: cảnh không gắn ID, đã viết, cắt, Truyện lưu trữ.
#[test]
fn timeline_shelf_filters() {
    let f = Fixture::new();
    let key = f.timeline();
    let a = f.scene(key, "Một");
    let b = f.scene(key, "Hai");
    let list =
        || commands::tl_timeline_all_list(&f.vault, commands::TlTimelineAllListReq {}).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE tl_scenes SET timeline_id=NULL,planning_code='written' WHERE scene_id=?1",
                [a.as_bytes()],
            )?;
            tx.execute(
                "UPDATE tl_scenes SET planning_code='cut' WHERE scene_id=?1",
                [b.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(list().timelines[0].scene_count, 1);

    f.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO archive_ops(op_id,op_kind,root_object_id,requested_utc_ms)
                 VALUES(?1,'archive',?1,1)",
                [f.story.to_bytes()],
            )?;
            tx.execute(
                "UPDATE objects SET lifecycle='archived', archive_op_id=?1 WHERE object_id=?1",
                [f.story.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let shelf = list();
    assert!(shelf.timelines.is_empty() && shelf.stories.is_empty());
}

// Nghiệm thu P-E01: đóng mở kho, cùng ý định độc lập chỉ tạo một dòng.
#[test]
fn timeline_shelf_reopens() {
    let Fixture {
        vault, _directory, ..
    } = Fixture::new();
    let (library, context) = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT scope_id, context_id FROM contexts WHERE context_kind='library'",
                [],
                |r| {
                    Ok((
                        LibraryId::from_bytes(r.get(0)?),
                        ContextId::from_bytes(r.get(1)?),
                    ))
                },
            )?)
        })
        .unwrap();
    enable(&vault, ScopeTarget::Library(library));
    let op = OpId::new();
    for _ in 0..2 {
        create_timeline(&vault, context, op, "Sông").unwrap();
    }
    drop(vault);
    let vault = Vault::open(&_directory.0).unwrap();
    let data = commands::tl_timeline_all_list(&vault, commands::TlTimelineAllListReq {}).unwrap();
    assert!(data.enabled);
    assert_eq!(data.timelines.len(), 1);
    assert_eq!(data.timelines[0].name, "Sông");
    assert_eq!(data.timelines[0].scene_count, 0);
}
