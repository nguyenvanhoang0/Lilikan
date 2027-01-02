use super::*;
use crate::foundation::{
    n1_vault::{
        archive, provenance::list_provenance, storage::open_with_workspace_migrations_through,
    },
    n2_library::{
        LibChapterCreateReq, LibVolumeCreateReq, LibVolumeDeleteReq, VolumeDeleteMode,
        VolumeLifecycleHook, lib_chapter_create, lib_volume_create, lib_volume_delete_with_hooks,
        shared_refs::add_shared_ref, undo_volume_delete,
    },
    n3_editor::{DocKind, EdDocCreateReq, create_doc},
};

pub(super) fn draft(tx: &Transaction<'_>, library: Uuid) -> Result<Uuid, AppError> {
    Ok(create_doc(
        tx,
        EdDocCreateReq {
            op_id: OpId::new(),
            context_id: root_context(tx, library)?.unwrap(),
            volume_id: None,
            title: "Bản thảo".into(),
            doc_kind: DocKind::Prose,
            language_tag: "vi".into(),
        },
    )?
    .doc_id
    .0)
}

#[test]
fn upgrades_with_milestone_foreign_keys_and_accepts_reference() {
    // Nghiệm thu P-M17: thật sự mở lại kho 0001 có lượt và mốc phụ thuộc.
    let dir = TempDir::new();
    let (idea, context, milestone, targets, uses) = {
        let vault = open_with_workspace_migrations_through(&dir.0, "m01_idea", 1).unwrap();
        vault
            .write(DbFile::Workspace, |tx| {
                use crate::foundation::n1_vault::object_registry::create_object;

                let library = Uuid::new_v4();
                let context = ContextId::new();
                let idea = Uuid::new_v4();
                create_object(tx, library, "library", None, NOW)?;
                tx.execute(
                    "INSERT INTO scopes VALUES (?1, 'library', ?2)",
                    params![library.as_bytes(), NOW],
                )?;
                create_object(tx, context.0, "context", Some(library), NOW)?;
                tx.execute(
                    "INSERT INTO contexts (context_id, scope_id, context_kind, created_utc_ms)
                     VALUES (?1, ?2, 'library', ?3)",
                    params![context.to_bytes(), library.as_bytes(), NOW],
                )?;
                create_object(tx, idea, "idea", Some(library), NOW)?;
                tx.execute(
                    "INSERT INTO ideas (idea_id, title, created_utc_ms, updated_utc_ms)
                     VALUES (?1, 'Ý cũ', ?2, ?2)",
                    params![idea.as_bytes(), NOW],
                )?;
                let targets = [draft(tx, library)?, draft(tx, library)?, draft(tx, library)?];
                let uses = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
                for ((id, target), code) in uses.iter().zip(&targets).zip(["planned", "used"]) {
                    insert_legacy_use(tx, id, idea, context, target, code)?;
                }
                let milestone = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO idea_use_milestones (milestone_id, use_id, milestone_kind, recorded_utc_ms)
                     VALUES (?1, ?2, 'seed', ?3)",
                    params![milestone.as_bytes(), uses[1].as_bytes(), NOW],
                )?;
                Ok((idea, context, milestone, targets, uses))
            })
            .unwrap()
    };

    let vault = Vault::open(&dir.0).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            let code = |id: Uuid| {
                tx.query_row(
                    "SELECT use_code FROM idea_uses WHERE use_id = ?1",
                    [id.as_bytes()],
                    |row| row.get::<_, String>(0),
                )
            };
            assert_eq!(code(uses[0])?, "planned");
            assert_eq!(code(uses[1])?, "used");
            let used_before: bool = tx.query_row(
                "SELECT was_used FROM idea_uses WHERE use_id = ?1",
                [uses[1].as_bytes()],
                |row| row.get(0),
            )?;
            assert!(used_before);
            let linked: [u8; 16] = tx.query_row(
                "SELECT use_id FROM idea_use_milestones WHERE milestone_id = ?1",
                [milestone.as_bytes()],
                |row| row.get(0),
            )?;
            assert_eq!(linked, *uses[1].as_bytes());
            insert_legacy_use(tx, &uses[2], idea, context, &targets[2], "reference")?;
            assert_eq!(code(uses[2])?, "reference");
            assert_eq!(
                tx.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |row| {
                    row.get::<_, i64>(0)
                })?,
                0
            );
            Ok(())
        })
        .unwrap();
}

fn insert_legacy_use(
    tx: &Transaction<'_>,
    id: &Uuid,
    idea: Uuid,
    context: ContextId,
    target: &Uuid,
    code: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO idea_uses
         (use_id, idea_id, context_id, target_id, target_kind, use_code, operation_id, created_utc_ms)
         VALUES (?1, ?2, ?3, ?4, 'doc', ?5, ?1, ?6)",
        params![id.as_bytes(), idea.as_bytes(), context.to_bytes(), target.as_bytes(), code, NOW],
    )?;
    Ok(())
}

#[test]
fn story_list_includes_only_its_library_references() {
    // Nghiệm thu P-M17: đường đọc hiện có phải thấy cùng ID qua quan hệ N2.
    let (_dir, vault, library, story) = fixture();
    let shared = create(&vault, library, None, BODY);
    let owned = create(&vault, story.0, Some("Ý riêng"), BODY);
    create(&vault, library, Some("Ý chưa chia sẻ"), BODY);
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, story.0, shared, "idea", NOW)
        })
        .unwrap();

    let listed = list_ideas(&vault, page(story.0)).unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().any(|item| item.id == owned));
    let listed_shared = listed.iter().find(|item| item.id == shared).unwrap();
    assert_eq!(listed_shared.display_title, BODY.lines().next().unwrap());
    assert_eq!(listed_shared.source, IdeaSource::Shared);
    assert_eq!(
        listed.iter().find(|item| item.id == owned).unwrap().source,
        IdeaSource::Owned
    );
    share_idea(&vault, shared, story.0, NOW).unwrap();
    assert_eq!(list_ideas(&vault, page(story.0)).unwrap().len(), 2);
    unshare_idea(&vault, shared, story.0).unwrap();
    assert_eq!(list_ideas(&vault, page(story.0)).unwrap().len(), 1);
    assert_eq!(read_idea(&vault, shared).unwrap().scope_id, library);
}

#[test]
fn counts_uses_independently_and_keeps_detached_history() {
    // Nghiệm thu P-M17: cùng ý giữ hai trạng thái, gửi lại giữ nguyên ID lượt.
    let (_dir, vault, library, _story) = fixture();
    let idea = create(&vault, library, Some("Ý chung"), BODY);
    let targets = vault
        .write(DbFile::Workspace, |tx| {
            Ok([draft(tx, library)?, draft(tx, library)?])
        })
        .unwrap();
    let op = OpId::new();
    let used = attach_idea_use(&vault, op, idea, targets[0], NOW).unwrap();
    let planned = attach_idea_use(&vault, OpId::new(), idea, targets[1], NOW).unwrap();
    assert_eq!(
        attach_idea_use(&vault, op, idea, targets[0], NOW).unwrap(),
        used
    );
    assert_eq!(summarize_idea_uses(&vault, idea).unwrap().reference, 2);
    set_idea_use_code(&vault, OpId::new(), used, "used", NOW).unwrap();
    set_idea_use_code(&vault, OpId::new(), planned, "planned", NOW).unwrap();
    assert_eq!(
        summarize_idea_uses(&vault, idea).unwrap(),
        IdeaUseSummary {
            reference: 0,
            planned: 1,
            used: 1
        }
    );
    assert_eq!(
        set_idea_use_code(&vault, OpId::new(), used, "unknown", NOW)
            .unwrap_err()
            .code,
        "input.invalid"
    );
    set_idea_use_code(&vault, OpId::new(), used, "planned", NOW).unwrap();
    detach_idea_use(&vault, OpId::new(), used, NOW).unwrap();
    let summary = summarize_idea_uses(&vault, idea).unwrap();
    assert_eq!(summary.used, 0);
    assert_eq!(summary.planned, 1);
    let history = list_idea_uses(&vault, idea).unwrap();
    let past = history.iter().find(|item| item.id == used).unwrap();
    assert_eq!(past.use_code, "planned");
    assert!(past.was_used);
    assert_eq!(past.detached_utc_ms, Some(NOW));
}

#[test]
fn changes_lifecycle_and_rejects_unknown_or_archived_ideas() {
    // Nghiệm thu P-M17: đọc lại vòng đời và giữ trạng thái trước yêu cầu lỗi.
    // Ở Truyện: vòng đời của ý ở Thư viện luôn bật (P-F62 hàng 11).
    let (_dir, vault, _library, story) = fixture();
    let idea = create(&vault, story.0, Some("Vòng đời"), BODY);
    assert_eq!(read_idea(&vault, idea).unwrap().lifecycle_code, "new");
    let enable = |enabled: bool| {
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Feature {
                    feature_key: "idea.review".into(),
                    enabled: enabled.into(),
                },
            },
            NOW,
        )
        .unwrap();
    };
    enable(false);
    // Nghiệm thu P-M45: từ chối ghi đúng khóa tính năng.
    let error = set_idea_lifecycle(&vault, OpId::new(), idea, "keep", NOW).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(error.detail.as_deref(), Some("idea.review"));
    enable(true);
    for code in ["later", "keep"] {
        set_idea_lifecycle(&vault, OpId::new(), idea, code, NOW).unwrap();
        assert_eq!(read_idea(&vault, idea).unwrap().lifecycle_code, code);
    }
    assert_eq!(
        set_idea_lifecycle(&vault, OpId::new(), idea, "complete", NOW)
            .unwrap_err()
            .code,
        "input.invalid"
    );
    archive_idea(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: idea,
            reason: None,
            now: NOW,
        },
    )
    .unwrap();
    assert_eq!(
        set_idea_lifecycle(&vault, OpId::new(), idea, "new", NOW)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(read_idea(&vault, idea).unwrap().lifecycle_code, "keep");
}

#[test]
fn places_only_in_the_ideas_story_and_context() {
    // Nghiệm thu P-M17: từ chối Quyển khác Truyện và giữ vị trí cũ.
    let (_dir, vault, _library, story) = fixture();
    let volume_of = |story_id| {
        lib_volume_create(
            &vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id,
            },
            NOW,
        )
        .unwrap()
        .volume_id
    };
    let own = volume_of(story);
    let other = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, NOW)
        .unwrap()
        .story_id;
    assert_ne!(story, other);
    let foreign = volume_of(other);
    let story_context = vault
        .read(DbFile::Workspace, |db| {
            Ok(root_context(db, story.0)?.unwrap())
        })
        .unwrap();
    let idea = create(&vault, story.0, Some("Vị trí"), BODY);
    place_idea_in_volume(&vault, OpId::new(), idea, story_context, own, NOW).unwrap();
    assert_eq!(
        place_idea_in_volume(&vault, OpId::new(), idea, story_context, foreign, NOW)
            .unwrap_err()
            .code,
        "input.invalid"
    );
    assert_eq!(idea_volume(&vault, idea, story_context).unwrap(), Some(own));
}

#[test]
fn copies_content_and_tags_with_provenance_without_moving_uses() {
    // Nghiệm thu P-M17: gửi lại giữ bản sao, sửa bản sao không đổi nguồn.
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, Some("Ý gốc"), BODY);
    let tag = create_tag(&vault, OpId::new(), library, "Manh mối").unwrap();
    link_tag(&vault, OpId::new(), idea, tag.id, true, NOW).unwrap();
    let target = vault
        .write(DbFile::Workspace, |tx| draft(tx, library))
        .unwrap();
    let used = attach_idea_use(&vault, OpId::new(), idea, target, NOW).unwrap();
    let op_id = OpId::new();
    let copied = copy_idea(&vault, op_id, idea, story.0, NOW).unwrap();
    assert_ne!(copied, idea);
    assert_eq!(
        copy_idea(&vault, op_id, idea, story.0, NOW).unwrap(),
        copied
    );
    let original = read_idea(&vault, idea).unwrap();
    let copy = read_idea(&vault, copied).unwrap();
    assert_eq!(copy.scope_id, story.0);
    assert_eq!(copy.title, original.title);
    assert_eq!(copy.body, original.body);
    assert_eq!(copy.tags[0].name, original.tags[0].name);
    assert_ne!(copy.tags[0].id, original.tags[0].id);
    let provenance = vault
        .write(DbFile::Workspace, |tx| list_provenance(tx, copied))
        .unwrap();
    assert_eq!(provenance.len(), 1);
    assert_eq!(provenance[0].source_object_id, Some(idea));
    assert_eq!(provenance[0].source_revision_id, original.revision_id);
    assert_eq!(provenance[0].operation_kind, "copy");
    assert!(list_idea_uses(&vault, copied).unwrap().is_empty());
    assert_eq!(list_idea_uses(&vault, idea).unwrap()[0].id, used);
    edit_idea(
        &vault,
        EditIdea {
            op_id: OpId::new(),
            id: copied,
            expected_rev: copy.revision_id.unwrap(),
            expected_title: &copy.title,
            title: Some("Bản riêng"),
            body: "Nội dung riêng.",
        },
        &[],
        NOW,
    )
    .unwrap();
    assert_eq!(read_idea(&vault, idea).unwrap().body, BODY);
}

#[test]
fn archive_and_restore_of_draft_keep_the_same_link() {
    // Nghiệm thu P-M17: kiểm sau commit Lưu trữ và sau commit Khôi phục của N1.
    let (_dir, vault, library, _story) = fixture();
    let idea = create(&vault, library, Some("Đích lưu trữ"), BODY);
    let target = vault
        .write(DbFile::Workspace, |tx| draft(tx, library))
        .unwrap();
    let id = attach_idea_use(&vault, OpId::new(), idea, target, NOW).unwrap();
    let current = || list_idea_uses(&vault, idea).unwrap().remove(0);
    assert_eq!(current().target_state, IdeaUseTargetState::Available);
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: target,
                    reason: None,
                    now: NOW,
                },
                &[],
            )
        })
        .unwrap();
    assert_eq!(current().id, id);
    assert_eq!(current().target_state, IdeaUseTargetState::Archived);
    vault
        .write(DbFile::Workspace, |tx| {
            archive::restore(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: target,
                    reason: None,
                    now: NOW,
                },
                |_, _| Ok(()),
            )
        })
        .unwrap();
    assert_eq!(current().target_state, IdeaUseTargetState::Available);
    assert_eq!(current().target_id, target);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE objects SET presence = 'missing' WHERE object_id = ?1",
                [target.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(current().target_state, IdeaUseTargetState::Missing);
    assert_eq!(current().id, id);
}

#[test]
fn attaching_library_idea_to_story_creates_one_shared_reference_atomically() {
    // Nghiệm thu P-M17 theo quyết định TL 18/12: tham chiếu và lượt dùng phải cùng chốt.
    let (_dir, vault, library, story) = fixture();
    let idea = create(&vault, library, Some("Ý từ Thư viện"), BODY);
    let target = vault
        .write(DbFile::Workspace, |tx| draft(tx, story.0))
        .unwrap();
    assert!(list_ideas(&vault, page(story.0)).unwrap().is_empty());
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TEMP TRIGGER reject_idea_use BEFORE INSERT ON idea_uses
             BEGIN SELECT RAISE(ABORT, 'forced idea use failure'); END;",
            )?;
            Ok(())
        })
        .unwrap();

    let op = OpId::new();
    assert_eq!(
        attach_idea_use(&vault, op, idea, target, NOW)
            .unwrap_err()
            .code,
        "db.integrity",
    );
    assert!(list_ideas(&vault, page(story.0)).unwrap().is_empty());
    assert!(list_idea_uses(&vault, idea).unwrap().is_empty());
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch("DROP TRIGGER reject_idea_use")?;
            Ok(())
        })
        .unwrap();

    let id = attach_idea_use(&vault, op, idea, target, NOW).unwrap();
    assert_eq!(attach_idea_use(&vault, op, idea, target, NOW).unwrap(), id);
    assert_eq!(
        attach_idea_use(&vault, OpId::new(), idea, target, NOW).unwrap(),
        id
    );
    let shared = list_ideas(&vault, page(story.0)).unwrap();
    assert_eq!(shared.len(), 1);
    assert_eq!((shared[0].id, shared[0].source), (idea, IdeaSource::Shared));
    let uses = list_idea_uses(&vault, idea).unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!(uses[0].target_id, target);
    assert_eq!(uses[0].use_code, "reference");

    let story_idea = create(&vault, story.0, Some("Ý riêng"), BODY);
    let library_draft = vault
        .write(DbFile::Workspace, |tx| draft(tx, library))
        .unwrap();
    assert_eq!(
        attach_idea_use(&vault, OpId::new(), story_idea, library_draft, NOW)
            .unwrap_err()
            .code,
        "input.invalid"
    );
    assert!(list_idea_uses(&vault, story_idea).unwrap().is_empty());
}

const IDEA_VOLUME_HOOKS: &[&dyn VolumeLifecycleHook] = &[&IdeaVolumeLifecycle];

#[test]
fn deleting_volume_releases_ideas_and_undo_restores_only_untouched_placements() {
    // Nghiệm thu P-M17 B1: xóa Quyển chỉ có ý, rồi hoàn tác sau khi một ý đã dời tiếp.
    let (_dir, vault, _, story) = fixture();
    let make_volume = || {
        lib_volume_create(
            &vault,
            LibVolumeCreateReq {
                op_id: OpId::new(),
                story_id: story,
            },
            NOW,
        )
        .unwrap()
        .volume_id
    };
    let volume = make_volume();
    let context = vault
        .read(DbFile::Workspace, |db| {
            Ok(root_context(db, story.0)?.unwrap())
        })
        .unwrap();
    let original = create(&vault, story.0, None, BODY);
    let moved = create(&vault, story.0, None, "Ý thứ hai");
    for id in [original, moved] {
        place_idea_in_volume(&vault, OpId::new(), id, context, volume, NOW).unwrap();
    }
    let req = LibVolumeDeleteReq {
        op_id: OpId::new(),
        story_id: story,
        volume_id: volume,
        context_id: Some(context),
        mode: Some(VolumeDeleteMode::MoveToStory),
        hide_turns: None,
    };
    for _ in 0..2 {
        let res = lib_volume_delete_with_hooks(&vault, req, NOW, IDEA_VOLUME_HOOKS).unwrap();
        assert!(!res.archived);
    }
    assert_eq!(idea_volume(&vault, original, context).unwrap(), None);
    assert_eq!(idea_volume(&vault, moved, context).unwrap(), None);
    assert_eq!(read_idea(&vault, original).unwrap().body, BODY);

    let other = make_volume();
    assert_ne!(other, volume);
    place_idea_in_volume(&vault, OpId::new(), moved, context, other, NOW).unwrap();
    // Dời tiếp rồi dời về Truyện vẫn là một thay đổi mới hơn lượt xóa gốc.
    set_quick(&vault, ScopeTarget::Story(story), false);
    lib_volume_delete_with_hooks(
        &vault,
        LibVolumeDeleteReq {
            op_id: OpId::new(),
            volume_id: other,
            ..req
        },
        NOW,
        IDEA_VOLUME_HOOKS,
    )
    .unwrap();
    let undo = OpId::new();
    for _ in 0..2 {
        assert_eq!(
            undo_volume_delete(&vault, undo, req.op_id, NOW, IDEA_VOLUME_HOOKS).unwrap(),
            volume
        );
    }
    assert_eq!(
        idea_volume(&vault, original, context).unwrap(),
        Some(volume)
    );
    assert_eq!(idea_volume(&vault, moved, context).unwrap(), None);
}

#[test]
fn archiving_volume_releases_ideas_with_or_without_chapters() {
    // Nghiệm thu P-M17 B1: Ý làm Quyển có nội dung và về Truyện khi Lưu trữ.
    for has_chapter in [false, true] {
        let (_dir, vault, _, story) = fixture();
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
        let context = vault
            .read(DbFile::Workspace, |db| {
                Ok(root_context(db, story.0)?.unwrap())
            })
            .unwrap();
        let idea = create(&vault, story.0, None, BODY);
        place_idea_in_volume(&vault, OpId::new(), idea, context, volume, NOW).unwrap();
        if has_chapter {
            lib_chapter_create(
                &vault,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: story,
                    context_id: Some(context),
                    volume_id: Some(volume),
                },
                NOW,
            )
            .unwrap();
        }

        let res = lib_volume_delete_with_hooks(
            &vault,
            LibVolumeDeleteReq {
                op_id: OpId::new(),
                story_id: story,
                volume_id: volume,
                context_id: Some(context),
                mode: Some(VolumeDeleteMode::Archive),
                hide_turns: None,
            },
            NOW,
            IDEA_VOLUME_HOOKS,
        )
        .unwrap();
        assert!(res.archived);
        assert_eq!(idea_volume(&vault, idea, context).unwrap(), None);
        let original = read_idea(&vault, idea).unwrap();
        assert_eq!(
            (original.id, original.body.as_str(), original.archived),
            (idea, BODY, false)
        );
    }
}

fn scene_use(vault: &Vault, library: Uuid, story: StoryId) -> (Uuid, Uuid, Uuid) {
    let idea = create(vault, library, Some("Ngọn đèn dưới chân cầu"), BODY);
    let scene = OpId::new().0;
    vault
        .write(DbFile::Workspace, |tx| {
            crate::foundation::n1_vault::object_registry::create_object(
                tx,
                scene,
                "tl_scene",
                Some(story.0),
                NOW,
            )
        })
        .unwrap();
    let id = attach_idea_use(vault, OpId::new(), idea, scene, NOW).unwrap();
    set_idea_use_code(vault, OpId::new(), id, "used", NOW).unwrap();
    detach_idea_use(vault, OpId::new(), id, NOW).unwrap();
    (idea, scene, id)
}

fn changes(vault: &Vault) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM core_events WHERE event_kind='idea.changed'",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap()
}

fn operation(root_object_id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now: NOW,
    }
}

#[test]
fn m61_restores_original_use_after_reopen() {
    // Nghiệm thu P-M61 ca 1: giữ cả dấu từng dùng và trạng thái của hàng cũ.
    let (dir, vault, library, story) = fixture();
    let (idea, _, id) = scene_use(&vault, library, story);
    let mut expected = list_idea_uses(&vault, idea).unwrap();
    expected[0].detached_utc_ms = None;
    assert_eq!(summarize_idea_uses(&vault, idea).unwrap().used, 0);
    drop(vault);
    let vault = open(&dir);
    restore_idea_use(&vault, OpId::new(), id, NOW + 1).unwrap();
    assert_eq!(list_idea_uses(&vault, idea).unwrap(), expected);
    assert_eq!(summarize_idea_uses(&vault, idea).unwrap().used, 1);
}

// Nghiệm thu P-C33 dòng 12 (P-M61 ca 1): `IdeaUse` không mang ngày tạo và mốc gieo, thu hoạch,
// nên ca trên không thấy khi chúng bị đổi. Đọc thẳng bảng.
#[test]
fn m61_restore_keeps_creation_time_and_milestones() {
    let (_dir, vault, library, story) = fixture();
    let (_, _, id) = scene_use(&vault, library, story);
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO idea_use_milestones (milestone_id, use_id, milestone_kind, recorded_utc_ms)
                 VALUES (?1, ?2, 'seed', ?3)",
                params![Uuid::new_v4().as_bytes(), id.as_bytes(), NOW],
            )?;
            Ok(())
        })
        .unwrap();
    let kept = || {
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT u.created_utc_ms, m.milestone_id, m.milestone_kind, m.recorded_utc_ms
                     FROM idea_uses u LEFT JOIN idea_use_milestones m USING (use_id)
                     WHERE u.use_id = ?1",
                    [id.as_bytes()],
                    |row| {
                        Ok((
                            row.get::<_, UtcMs>(0)?,
                            row.get::<_, Option<[u8; 16]>>(1)?,
                            row.get::<_, Option<String>>(2)?,
                            row.get::<_, Option<UtcMs>>(3)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    };
    let before = kept();
    assert!(before.1.is_some());
    restore_idea_use(&vault, OpId::new(), id, NOW + 1).unwrap();
    assert_eq!(kept(), before);
}

#[test]
fn m61_retry_emits_only_one_change() {
    // Nghiệm thu P-M61 ca 2: gửi lại trước thao tác khác theo MHT-06.
    let (_dir, vault, library, story) = fixture();
    let (idea, _, id) = scene_use(&vault, library, story);
    let before = changes(&vault);
    let op = OpId::new();
    restore_idea_use(&vault, op, id, NOW).unwrap();
    restore_idea_use(&vault, op, id, NOW + 1).unwrap();
    assert_eq!(changes(&vault), before + 1);
    assert_eq!(list_idea_uses(&vault, idea).unwrap().len(), 1);
}

#[test]
fn m61_refuses_replaced_use() {
    // Nghiệm thu P-M61 ca 3: giữ nguyên cả lịch sử và lượt mới.
    let (_dir, vault, library, story) = fixture();
    let (idea, scene, id) = scene_use(&vault, library, story);
    attach_idea_use(&vault, OpId::new(), idea, scene, NOW).unwrap();
    let before = list_idea_uses(&vault, idea).unwrap();
    assert_eq!(
        restore_idea_use(&vault, OpId::new(), id, NOW)
            .unwrap_err()
            .code,
        "conflict.state"
    );
    assert_eq!(list_idea_uses(&vault, idea).unwrap(), before);
}

#[test]
fn m61_keeps_archived_target() {
    // Nghiệm thu P-M61 ca 4: không mở lại đích.
    let (_dir, vault, library, story) = fixture();
    let (idea, scene, id) = scene_use(&vault, library, story);
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(tx, &operation(scene), &[])
        })
        .unwrap();
    restore_idea_use(&vault, OpId::new(), id, NOW).unwrap();
    let uses = list_idea_uses(&vault, idea).unwrap();
    assert_eq!(
        (uses[0].target_state, uses[0].detached_utc_ms),
        (IdeaUseTargetState::Archived, None)
    );
}

#[test]
fn m61_checks_use_and_idea_before_writing() {
    // Nghiệm thu P-M61 ca 5: kiểm quyền theo phạm vi của ý.
    let (_dir, vault, _library, story) = fixture();
    let (idea, _, id) = scene_use(&vault, story.0, story);
    let error = |key| {
        restore_idea_use(&vault, OpId::new(), key, NOW)
            .unwrap_err()
            .code
    };
    let unknown = error(OpId::new().0);
    set_quick(&vault, ScopeTarget::Story(story), false);
    assert_eq!(error(id), "module.off");
    set_quick(&vault, ScopeTarget::Story(story), true);
    archive_idea(&vault, &operation(idea)).unwrap();
    assert_eq!(error(id), "conflict.state");
    assert_eq!(unknown, "notfound.object");
}

#[test]
fn m61_restores_sharing() {
    // Nghiệm thu P-M61 ca 6: Truyện lại đọc được ý gốc.
    let (_dir, vault, library, story) = fixture();
    let (idea, _, id) = scene_use(&vault, library, story);
    unshare_idea(&vault, idea, story.0).unwrap();
    restore_idea_use(&vault, OpId::new(), id, NOW).unwrap();
    assert_eq!(list_ideas(&vault, page(story.0)).unwrap()[0].id, idea);
    let uses = list_idea_uses(&vault, idea).unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!((uses[0].id, uses[0].detached_utc_ms), (id, None));
}

#[test]
fn m61_rolls_back_sharing_on_update_failure() {
    // Nghiệm thu P-M61 ca 7: chỉ ép lỗi sau khi đã thấy tham chiếu trong giao dịch.
    let (_dir, vault, library, story) = fixture();
    let (idea, _, id) = scene_use(&vault, library, story);
    unshare_idea(&vault, idea, story.0).unwrap();
    vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch(
          "CREATE TEMP TRIGGER reject_restore BEFORE UPDATE OF detached_utc_ms ON idea_uses
          WHEN NEW.detached_utc_ms IS NULL AND EXISTS (SELECT 1 FROM scope_shared_refs WHERE object_id=NEW.idea_id)
          BEGIN SELECT RAISE(ABORT,'forced restore failure'); END;
          CREATE TEMP TRIGGER reject_replacement BEFORE INSERT ON idea_uses
          WHEN EXISTS (SELECT 1 FROM scope_shared_refs WHERE object_id=NEW.idea_id)
          BEGIN SELECT RAISE(ABORT,'unexpected replacement'); END;",
        )?;
        Ok(())
    }).unwrap();
    let before = changes(&vault);
    let error = restore_idea_use(&vault, OpId::new(), id, NOW).unwrap_err();
    assert_eq!(error.code, "db.integrity");
    assert_eq!(error.detail.as_deref(), Some("forced restore failure"));
    assert_eq!(changes(&vault), before);
    assert!(list_ideas(&vault, page(story.0)).unwrap().is_empty());
    assert_eq!(
        list_idea_uses(&vault, idea).unwrap()[0].detached_utc_ms,
        Some(NOW)
    );
}

#[test]
fn m61_skips_purged_story() {
    // Nghiệm thu P-M61 ca 8: sổ vẫn giữ ID Truyện đã xóa.
    let (_dir, vault, library, story) = fixture();
    let (idea, scene, id) = scene_use(&vault, library, story);
    unshare_idea(&vault, idea, story.0).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            archive::archive(tx, &operation(story.0), &[scene])?;
            archive::purge(tx, &operation(story.0), &[])
        })
        .unwrap();
    restore_idea_use(&vault, OpId::new(), id, NOW).unwrap();
    let uses = list_idea_uses(&vault, idea).unwrap();
    assert_eq!(
        (uses[0].target_state, uses[0].detached_utc_ms),
        (IdeaUseTargetState::Missing, None)
    );
    assert_eq!(
        vault
            .read(DbFile::Workspace, |db| Ok(db.query_row(
                "SELECT count(*) FROM scope_shared_refs WHERE object_id=?1",
                [idea.as_bytes()],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        0
    );
}

// Nghiệm thu P-A65 ca 19: ý tưởng giữ Quyển mới lại khi hoàn tác dời.
#[test]
fn undoing_a_gather_keeps_a_volume_with_ideas() {
    use crate::foundation::n2_library::{
        MoveChapters, MoveVolume, move_chapters, narrative_stamp, undo_move_chapters,
    };
    let (_dir, vault, _, story) = fixture();
    let context = vault
        .read(DbFile::Workspace, |db| {
            Ok(root_context(db, story.0)?.unwrap())
        })
        .unwrap();
    let chapter = lib_chapter_create(
        &vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            volume_id: None,
            context_id: None,
        },
        NOW,
    )
    .unwrap()
    .chapter_id;
    let req = MoveChapters {
        op_id: OpId::new(),
        story_id: story,
        context_id: context,
        stamp: vault
            .read(DbFile::Workspace, |db| narrative_stamp(db, context))
            .unwrap(),
        volume: MoveVolume::New,
        moves: vec![(chapter, None)],
    };
    let volume = move_chapters(&vault, req.clone(), NOW, &[])
        .unwrap()
        .volume_id
        .unwrap();
    let idea = create(&vault, story.0, None, BODY);
    place_idea_in_volume(&vault, OpId::new(), idea, context, volume, NOW).unwrap();
    undo_move_chapters(&vault, OpId::new(), req.op_id, NOW, &[], IDEA_VOLUME_HOOKS).unwrap();
    assert_eq!(idea_volume(&vault, idea, context).unwrap(), Some(volume));
    let inside: i64 = vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT count(*) FROM chapter_placements WHERE volume_id = ?1",
                [volume.to_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(inside, 0);
}

#[test]
fn an_archived_idea_is_one_row_in_the_archive() {
    // Nghiệm thu P-K07 ca 15: Doc nội dung không thành bản thảo không tên.
    use crate::{
        foundation::n2_library::{VaultArchiveListReq, vault_archive_list},
        modules::m01_idea::IdeaReviewNames,
    };
    let (_dir, vault, library, _story) = fixture();
    let idea = create(&vault, library, None, "Chuyến đò cuối");
    let request = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: idea,
        reason: None,
        now: NOW,
    };
    archive_idea(&vault, &request).unwrap();
    let req: VaultArchiveListReq = serde_json::from_str(r#"{"limit": 20}"#).unwrap();
    let page = vault_archive_list(&vault, req, &[&IdeaReviewNames]).unwrap();
    let rows: Vec<_> = page.items.iter().map(|item| item.object_id).collect();
    assert_eq!(rows, [idea]);
    let counts: Vec<_> = page
        .counts
        .iter()
        .map(|row| (row.item_kind.as_str(), row.count))
        .collect();
    assert_eq!(counts, [("idea", 1)]);
}
