//! Nghiệm thu P-K39: số ý để dành theo cảnh, khớp với danh sách mở ra khi bấm vào số.
use std::{cell::Cell, collections::BTreeMap};

use rusqlite::trace::TraceEventCodes;
use serde_json::json;

use super::{
    use_list::{chapter, scene},
    *,
};
use crate::foundation::n1_vault::object_registry::create_object;
use crate::modules::m01_idea::{
    commands::{IdeaSceneCountsReq, idea_scene_counts},
    scene_counts::count_by_scene,
};

fn context_of(vault: &Vault, scope: Uuid) -> ContextId {
    vault
        .read(DbFile::Workspace, |db| root_context(db, scope))
        .unwrap()
        .unwrap()
}

fn counts(vault: &Vault, scope: Uuid, scenes: Option<&[Uuid]>) -> BTreeMap<Uuid, u32> {
    let req = IdeaSceneCountsReq {
        context_id: context_of(vault, scope),
        scene_ids: scenes.map(<[Uuid]>::to_vec),
    };
    idea_scene_counts(vault, req)
        .unwrap()
        .scenes
        .into_iter()
        .map(|row| (row.scene_id, row.count))
        .collect()
}

fn attach(vault: &Vault, idea: Uuid, target: Uuid, code: &str) -> Uuid {
    let id = attach_idea_use(vault, OpId::new(), idea, target, NOW).unwrap();
    set_idea_use_code(vault, OpId::new(), id, code, NOW).unwrap();
    id
}

// Chính yêu cầu mà màn gửi khi bấm vào dòng «2 ý để dành».
fn listed(vault: &Vault, scope: Uuid, scene: Uuid) -> u64 {
    idea_page(
        vault,
        json!({"scope_id":scope,"target_id":scene,"use_code":"unused"}),
    )["total"]
        .as_u64()
        .unwrap()
}

// Ca 2b, 3, 4: chỉ đếm ý chưa Đã dùng ở chính cảnh đó; số khớp danh sách ở mọi cảnh.
#[test]
fn counts_only_ideas_still_set_aside_for_each_scene() {
    let (_dir, vault, library, story) = fixture();
    let [both, half, used, empty, mixed] = [(); 5].map(|()| scene(&vault, story));
    let [first, second, shared] = [
        create(&vault, story.0, None, BODY),
        create(&vault, story.0, None, BODY),
        create(&vault, library, None, BODY),
    ];
    attach(&vault, first, both, "reference");
    attach(&vault, shared, both, "planned");
    // Đã dùng ở cảnh này không làm ý biến khỏi cảnh khác.
    attach(&vault, first, half, "used");
    attach(&vault, second, half, "planned");
    attach(&vault, first, used, "used");
    attach(&vault, second, used, "used");
    // Gắn vào Chương thì không phải để dành cho cảnh.
    attach(&vault, second, chapter(&vault, story, None), "reference");

    let gone = attach(&vault, second, mixed, "reference");
    detach_idea_use(&vault, OpId::new(), gone, NOW).unwrap();
    let archived = create(&vault, story.0, None, BODY);
    attach(&vault, archived, mixed, "planned");
    let archive = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: archived,
        reason: None,
        now: NOW,
    };
    archive_idea(&vault, &archive).unwrap();
    let dropped = create(&vault, library, None, BODY);
    attach(&vault, dropped, mixed, "reference");
    unshare_idea(&vault, dropped, story.0).unwrap();

    let found = counts(&vault, story.0, None);
    assert_eq!(found, BTreeMap::from([(both, 2), (half, 1)]));
    for scene in [both, half, used, empty, mixed] {
        let count = found.get(&scene).copied().unwrap_or(0);
        assert_eq!(listed(&vault, story.0, scene), u64::from(count));
    }

    // Chỉ hỏi vài cảnh thì không trả cảnh khác.
    assert_eq!(
        counts(&vault, story.0, Some(&[half, empty])),
        BTreeMap::from([(half, 1)])
    );
    assert_eq!(counts(&vault, story.0, Some(&[])), BTreeMap::new());
}

// Ca 4: ý và cảnh của Truyện khác không lẫn sang; ngữ cảnh lạ là lỗi.
#[test]
fn keeps_other_stories_apart() {
    let (_dir, vault, library, story) = fixture();
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, NOW)
        .unwrap()
        .story_id;
    set_quick(&vault, ScopeTarget::Story(other), true);
    let [here, there] = [scene(&vault, story), scene(&vault, other)];
    let idea = create(&vault, library, None, BODY);
    attach(&vault, idea, here, "planned");
    attach(&vault, idea, there, "used");
    let foreign = create(&vault, other.0, None, BODY);
    attach(&vault, foreign, there, "reference");
    // Lệnh gắn không cho cặp này; gói hỏng có thể mang.
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO idea_uses (use_id, idea_id, context_id, target_id, target_kind,
                                        use_code, operation_id, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, 'tl_scene', 'reference', ?1, ?5)",
                params![
                    Uuid::new_v4().as_bytes(),
                    foreign.as_bytes(),
                    root_context(tx, story.0)?.unwrap().to_bytes(),
                    here.as_bytes(),
                    NOW
                ],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(counts(&vault, story.0, None), BTreeMap::from([(here, 1)]));
    assert_eq!(counts(&vault, other.0, None), BTreeMap::from([(there, 1)]));
    assert_eq!(listed(&vault, story.0, here), 1);

    let unknown = IdeaSceneCountsReq {
        context_id: ContextId(Uuid::new_v4()),
        scene_ids: None,
    };
    assert_eq!(
        idea_scene_counts(&vault, unknown).err().unwrap().code,
        "notfound.object"
    );
}

// Ca 7: Ý tưởng tắt thì trống, bật lại thì số còn nguyên.
#[test]
fn answers_empty_while_ideas_are_off() {
    let (_dir, vault, _, story) = fixture();
    let target = scene(&vault, story);
    attach(
        &vault,
        create(&vault, story.0, None, BODY),
        target,
        "planned",
    );
    set_quick(&vault, ScopeTarget::Story(story), false);
    assert_eq!(counts(&vault, story.0, None), BTreeMap::new());
    set_quick(&vault, ScopeTarget::Story(story), true);
    assert_eq!(counts(&vault, story.0, None), BTreeMap::from([(target, 1)]));
}

thread_local! { static STATEMENTS: Cell<usize> = const { Cell::new(0) }; }

// Ca 8: 3.000 cảnh vẫn là từng ấy câu SQL như một cảnh.
#[test]
fn statement_count_does_not_grow_with_scenes() {
    let (_dir, vault, _, story) = fixture();
    let context = context_of(&vault, story.0);
    let idea = create(&vault, story.0, None, BODY);
    let count = || {
        vault
            .read_transaction(DbFile::Workspace, |tx| {
                STATEMENTS.set(0);
                tx.trace_v2(
                    TraceEventCodes::SQLITE_TRACE_STMT,
                    Some(|_| STATEMENTS.set(STATEMENTS.get() + 1)),
                );
                let seen = count_by_scene(tx, context, None)?.len();
                tx.trace_v2(TraceEventCodes::empty(), None);
                Ok((seen, STATEMENTS.get()))
            })
            .unwrap()
    };
    attach(&vault, idea, scene(&vault, story), "planned");
    let (one, few) = count();
    vault
        .write(DbFile::Workspace, |tx| {
            for _ in 1..3000 {
                let id = Uuid::new_v4();
                create_object(tx, id, "tl_scene", Some(story.0), NOW)?;
                uses::insert_use(
                    tx,
                    &uses::NewUse {
                        op_id: OpId::new(),
                        idea_id: idea,
                        idea_scope: story.0,
                        context_id: context,
                        target_id: id,
                        target_kind: "tl_scene",
                        use_code: "planned",
                    },
                    NOW,
                )?;
            }
            Ok(())
        })
        .unwrap();
    let (many, same) = count();
    assert_eq!((one, many), (1, 3000));
    assert!(few > 0);
    assert_eq!(few, same);
}
