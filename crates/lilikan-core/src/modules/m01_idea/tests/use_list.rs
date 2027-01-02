//! Nghiệm thu P-E06: tên, số Chương và chỗ mở của các nơi dùng đang gắn.
use std::cell::{Cell, RefCell};

use rusqlite::trace::TraceEventCodes;

use super::*;
use crate::{
    common::id::VolumeId,
    contracts::timeline::v1::*,
    foundation::{
        n1_vault::object_registry::create_object,
        n2_library::{
            LibChapterCreateReq, LibChapterUpdateReq, LibVolumeCreateReq, LibVolumeDeleteReq,
            VolumeDeleteMode, lib_chapter_create, lib_chapter_update, lib_volume_create,
            lib_volume_delete_with_hooks,
        },
    },
    modules::m01_idea::{
        commands::{IdeaUseItem, IdeaUseListReq, idea_use_list},
        use_targets::read_linked,
    },
};

/// Timeline giả: trả tên theo ID, hoặc tắt.
#[derive(Default)]
pub(super) struct Scenes {
    off: Cell<bool>,
    missing: Cell<Option<Uuid>>,
    batches: RefCell<Vec<usize>>,
}

impl TimelineProvider<Transaction<'_>> for Scenes {
    fn narrative_units(
        &self,
        _tx: &Transaction,
        _request: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        Err(AppError::new("contract.provider_off"))
    }

    fn scene_get(
        &self,
        _tx: &Transaction,
        request: SceneGetRequest,
    ) -> Result<SceneGetResult, AppError> {
        self.batches.borrow_mut().push(request.ids.len());
        if self.off.get() {
            return Err(AppError::new("contract.provider_off"));
        }
        let (missing, found): (Vec<_>, Vec<_>) = request
            .ids
            .into_iter()
            .partition(|id| Some(*id) == self.missing.get());
        Ok(SceneGetResult {
            scenes: found
                .into_iter()
                .map(|id| Scene {
                    id,
                    title: format!("Cảnh {id}"),
                    summary: None,
                    planning: ScenePlanning::Planned,
                    type_code: None,
                    lane_id: None,
                })
                .collect(),
            missing,
        })
    }

    fn presence(
        &self,
        _tx: &Transaction,
        _request: PresenceRequest,
    ) -> Result<Vec<Presence>, AppError> {
        Err(AppError::new("contract.provider_off"))
    }
}

fn uses(vault: &Vault, idea: Uuid) -> Vec<IdeaUseItem> {
    idea_use_list(vault, &Scenes::default(), IdeaUseListReq { idea_id: idea })
        .unwrap()
        .uses
}

// Chương trống được dùng lại ở lượt thêm kế tiếp, nên đặt tên để có các Chương khác nhau.
pub(super) fn chapter(vault: &Vault, story: StoryId, volume_id: Option<VolumeId>) -> Uuid {
    let chapter_id = lib_chapter_create(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id,
        },
        NOW,
    )
    .unwrap()
    .chapter_id;
    lib_chapter_update(
        vault,
        LibChapterUpdateReq {
            op_id: OpId::new(),
            story_id: story,
            chapter_id,
            title: Some("Bến đợi".into()),
        },
        NOW,
    )
    .unwrap();
    chapter_id.0
}

pub(super) fn scene(vault: &Vault, story: StoryId) -> Uuid {
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "tl_scene", Some(story.0), NOW)
        })
        .unwrap();
    id
}

// Bảng không chặn hai Doc chính: chọn theo vị trí như N2, không có thì trống.
#[test]
fn picks_the_first_main_doc_and_leaves_none_blank() {
    let (_dir, vault, _, story) = fixture();
    let idea = create(&vault, story.0, None, BODY);
    let target = chapter(&vault, story, None);
    attach_idea_use(&vault, OpId::new(), idea, target, NOW).unwrap();
    let original = uses(&vault, idea).remove(0).open_doc_id.unwrap();
    let earlier = vault
        .write(DbFile::Workspace, |tx| {
            let context = root_context(tx, story.0)?.unwrap();
            let doc = crate::foundation::n3_editor::create_doc(
                tx,
                crate::foundation::n3_editor::EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id: context,
                    volume_id: None,
                    title: "Doc chính khác".into(),
                    doc_kind: crate::foundation::n3_editor::DocKind::Prose,
                    language_tag: "vi".into(),
                },
            )?
            .doc_id;
            tx.execute(
                "DELETE FROM doc_placements WHERE doc_id = ?1",
                [doc.to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO chapter_docs VALUES (?1, ?2, ?3, 'main', -1)",
                params![context.to_bytes(), target.as_bytes(), doc.to_bytes()],
            )?;
            Ok(doc)
        })
        .unwrap();
    assert_ne!(original, earlier);
    assert_eq!(uses(&vault, idea)[0].open_doc_id, Some(earlier));
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("DELETE FROM chapter_docs", [])?;
            Ok(())
        })
        .unwrap();
    let left = uses(&vault, idea).remove(0);
    assert_eq!(left.open_doc_id, None);
    assert_eq!(left.target_state, IdeaUseTargetState::Available);
}

// Đích ở Lưu trữ theo Quyển và đích đã xóa vĩnh viễn vẫn hiện, không có chỗ mở.
#[test]
fn keeps_archived_and_purged_targets_without_a_way_in() {
    let (_dir, vault, _, story) = fixture();
    let idea = create(&vault, story.0, None, BODY);
    let volume = lib_volume_create(
        &vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        NOW,
    )
    .unwrap()
    .volume_id;
    let inside = chapter(&vault, story, Some(volume));
    let purged = chapter(&vault, story, None);
    let kept = chapter(&vault, story, None);
    for target in [inside, purged, kept] {
        attach_idea_use(&vault, OpId::new(), idea, target, NOW).unwrap();
    }
    lib_volume_delete_with_hooks(
        &vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            story_id: story,
            volume_id: volume,
            context_id: None,
            mode: Some(VolumeDeleteMode::Archive),
            hide_turns: None,
        },
        NOW,
        &[&IdeaVolumeLifecycle],
    )
    .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
                [purged.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let seen = uses(&vault, idea);
    let find = |id| seen.iter().find(|item| item.target_id == id).unwrap();
    assert_eq!(seen.len(), 3);
    assert_eq!(find(inside).target_state, IdeaUseTargetState::Archived);
    assert_eq!(find(inside).open_doc_id, None);
    assert_eq!(find(purged).target_state, IdeaUseTargetState::Missing);
    assert_eq!(find(purged).open_doc_id, None);
    assert_eq!(find(kept).chapter_no, Some(1));
    assert!(find(kept).open_doc_id.is_some());
}

// Lượt đã gỡ không trả; các lượt xếp theo lúc gắn, không theo ID.
#[test]
fn lists_only_linked_uses_in_attach_order() {
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    let targets: Vec<_> = (0..4).map(|_| chapter(&vault, story, None)).collect();
    let mut made = Vec::new();
    for (step, target) in targets.iter().rev().enumerate() {
        let now = NOW + UtcMs::try_from(step).unwrap();
        made.push(attach_idea_use(&vault, OpId::new(), idea, *target, now).unwrap());
    }
    detach_idea_use(&vault, OpId::new(), made.remove(1), NOW + 9).unwrap();
    let seen = uses(&vault, idea);
    assert_eq!(
        seen.iter().map(|item| item.use_id).collect::<Vec<_>>(),
        made
    );
    assert_eq!(
        seen.iter()
            .map(|item| item.chapter_no.unwrap())
            .collect::<Vec<_>>(),
        [4, 2, 1]
    );
}

// Cảnh đọc một lô cho mỗi ngữ cảnh; cảnh thiếu hay Timeline tắt chỉ làm trống tên.
#[test]
fn names_scenes_in_one_batch() {
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    let scenes = [scene(&vault, story), scene(&vault, story)];
    for id in scenes {
        attach_idea_use(&vault, OpId::new(), idea, id, NOW).unwrap();
    }
    let provider = Scenes::default();
    provider.missing.set(Some(scenes[1]));
    let titles = || {
        let seen = idea_use_list(&vault, &provider, IdeaUseListReq { idea_id: idea })
            .unwrap()
            .uses;
        scenes.map(|id| {
            seen.iter()
                .find(|item| item.target_id == id)
                .unwrap()
                .target_title
                .clone()
        })
    };
    assert_eq!(titles(), [Some(format!("Cảnh {}", scenes[0])), None]);
    assert_eq!(*provider.batches.borrow(), [2]);
    provider.off.set(true);
    assert_eq!(titles(), [None, None]);
}

thread_local! { static STATEMENTS: Cell<usize> = const { Cell::new(0) }; }

// Số câu SQL như nhau với 1 và 200 nơi dùng.
#[test]
fn statement_count_does_not_grow_with_uses() {
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, None, BODY);
    let count = || {
        vault
            .read_transaction(DbFile::Workspace, |tx| {
                STATEMENTS.set(0);
                tx.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)),
                );
                let seen = read_linked(tx, &Scenes::default(), idea)?.len();
                tx.trace_v2(TraceEventCodes::empty(), None);
                Ok((seen, STATEMENTS.get()))
            })
            .unwrap()
    };
    attach_idea_use(&vault, OpId::new(), idea, scene(&vault, story), NOW).unwrap();
    let (one, few) = count();
    for _ in 1..200 {
        attach_idea_use(&vault, OpId::new(), idea, scene(&vault, story), NOW).unwrap();
    }
    let (many, same) = count();
    assert_eq!((one, many), (1, 200));
    assert!(few > 0);
    assert_eq!(few, same);
}
