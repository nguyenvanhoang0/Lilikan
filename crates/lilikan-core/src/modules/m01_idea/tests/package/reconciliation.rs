use super::super::super::{create_tag, link_tag, read_idea};
use super::super::fixture;
use super::{
    backup, capture_codecs, exchange_idea, idea_mark, open_package, read_shared_count, read_usages,
    restore_codecs,
};
use crate::{
    common::id::OpId,
    foundation::{
        n1_vault::{
            import::{
                ImportDecision, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
            },
            package::PackageScope,
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibStoryCreateReq, lib_story_create,
            shared_refs::{add_shared_ref, remove_shared_ref},
        },
    },
};
use rusqlite::params;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    shared_mark: Option<i64>,
    shared_receipt: String,
    other_mark: Option<i64>,
    other_receipt: String,
    imported_reference: i64,
    original_reference: i64,
}

fn import_shared_idea(keep_shared: bool, keep_other: bool) -> Outcome {
    let (root, vault, library, story) = fixture();
    let other = exchange_idea(&vault, story.0, Some("Mốc 3"), "Ý tưởng riêng");
    let other_story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 3)
        .unwrap()
        .story_id;
    assert_ne!(story, other_story);
    let shared = exchange_idea(&vault, library, Some("Mốc 3"), "Ý tưởng chung");
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, story.0, shared, "idea", 3)?;
            add_shared_ref(tx, other_story.0, shared, "idea", 3)?;
            for id in [shared, other] {
                tx.execute(
                    "UPDATE ideas SET updated_utc_ms = 3 WHERE idea_id = ?1",
                    [id.as_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            remove_shared_ref(tx, story.0, shared)?;
            for id in [shared, other] {
                tx.execute(
                    "UPDATE ideas SET updated_utc_ms = 7, title = 'Mốc 7' WHERE idea_id = ?1",
                    [id.as_bytes()],
                )?;
            }
            Ok(())
        })
        .unwrap();

    let codecs = restore_codecs();
    let preview = vault_import_preview(&vault, &path, &capture_codecs(), &codecs).unwrap();
    assert!(preview.matches.iter().any(|item| {
        item.id == shared && !item.can_reuse && item.using_stories == [other_story.0]
    }));
    assert!(
        preview
            .matches
            .iter()
            .any(|item| { item.id == other && !item.can_reuse && item.using_stories.is_empty() })
    );
    let job = Uuid::new_v4();
    let staged = stage_import_package(&vault, &path, job, &codecs).unwrap();
    let request = ImportRequest {
        decisions: [(shared, keep_shared), (other, keep_other)]
            .into_iter()
            .filter(|(_, keep)| *keep)
            .map(|(id, _)| (id, ImportDecision::KeepLocal))
            .collect(),
        // Từ P-M88 mục khác chưa chọn chặn cả lượt, trừ khi tác giả nhận nhập một phần.
        allow_partial: true,
    };
    assert_eq!(preview.items.len(), 2);
    for id in [shared, other] {
        assert!(
            preview
                .items
                .iter()
                .any(|item| item.id == id && item.take_incoming_allowed)
        );
    }
    let report = vault_import(&vault, staged, &codecs, &request)
        .unwrap()
        .status
        .receipt
        .unwrap();
    let pending = report["unresolved_items"].as_array().unwrap();
    assert_eq!(
        pending.len(),
        usize::from(!keep_shared) + usize::from(!keep_other)
    );
    for (id, keep) in [(shared, keep_shared), (other, keep_other)] {
        assert_eq!(
            pending
                .iter()
                .any(|row| row["item_key"] == format!("m01_idea:{id}")),
            !keep
        );
    }
    let receipt = |id| {
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT result FROM op_item_results WHERE job_id = ?1 AND item_key = ?2",
                    params![job.as_bytes(), format!("m01_idea:{id}")],
                    |row| row.get(0),
                )?)
            })
            .unwrap()
    };

    Outcome {
        shared_mark: idea_mark(&vault, shared),
        shared_receipt: receipt(shared),
        other_mark: idea_mark(&vault, other),
        other_receipt: receipt(other),
        imported_reference: read_shared_count(&vault, story.0, shared),
        original_reference: read_shared_count(&vault, other_story.0, shared),
    }
}

fn kept_shared_idea() -> Outcome {
    Outcome {
        shared_mark: Some(7),
        shared_receipt: "keep_local".into(),
        other_mark: Some(7),
        other_receipt: "conflict.state".into(),
        imported_reference: 1,
        original_reference: 1,
    }
}

// Nghiệm thu P-M32 ca 7: codec M1 kiểm khác dữ liệu, N1 giữ đúng lựa chọn đã đưa vào.
#[test]
fn preserves_shared_idea_when_keep_local_is_explicit() {
    assert_eq!(import_shared_idea(true, false), kept_shared_idea());
}

// Nghiệm thu P-M32 ca 7: hồi quy, xanh trên mã N1 cũ. Chưa chọn thì giữ xung đột.
#[test]
fn leaves_the_shared_idea_unresolved_without_a_choice() {
    assert_eq!(
        import_shared_idea(false, false),
        Outcome {
            shared_receipt: "conflict.state".into(),
            ..kept_shared_idea()
        }
    );
}

#[test]
fn a64_independent_ideas() {
    for shared in [true, false] {
        assert_eq!(
            import_shared_idea(shared, true),
            Outcome {
                shared_receipt: if shared {
                    "keep_local"
                } else {
                    "conflict.state"
                }
                .into(),
                other_receipt: "keep_local".into(),
                ..kept_shared_idea()
            }
        );
    }
}

fn body_doc(vault: &Vault, idea: Uuid) -> Uuid {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT body_doc_id FROM ideas WHERE idea_id = ?1",
                [idea.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-M32 ca 12: hồi quy xanh trên mã cũ, bản ghi dùng Doc đứng trước.
#[test]
fn imports_idea_using_the_later_ideas_document() {
    let (root, source, source_library, story) = fixture();
    let ideas = [
        exchange_idea(&source, story.0, Some("Một"), "Nội dung một"),
        exchange_idea(&source, story.0, Some("Hai"), "Nội dung hai"),
    ];
    let tag = create_tag(&source, OpId::new(), story.0, "Thẻ dùng chung").unwrap();
    for id in ideas {
        link_tag(&source, OpId::new(), id, tag.id, true, 7).unwrap();
    }
    // body_doc_id đứng đầu thứ tự khóa JSON, nên chọn bản ghi con theo thứ tự này.
    let mut ordered = ideas.map(|id| (body_doc(&source, id), id));
    ordered.sort_unstable();
    let [(_, child), (parent_doc, parent)] = ordered;
    let usage = Uuid::new_v4();
    source
        .write(DbFile::Workspace, |tx| {
            let count = tx.execute(
                "INSERT INTO idea_uses
                 (use_id, idea_id, context_id, target_id, target_kind, use_code,
                  operation_id, created_utc_ms)
                 SELECT ?1, ?2, context_id, ?3, 'doc', 'planned', ?4, 7
                 FROM contexts WHERE scope_id = ?5 AND parent_context_id IS NULL",
                params![
                    usage.as_bytes(),
                    child.as_bytes(),
                    parent_doc.as_bytes(),
                    Uuid::new_v4().as_bytes(),
                    story.0.as_bytes()
                ],
            )?;
            assert_eq!(count, 1);
            Ok(())
        })
        .unwrap();

    let path = backup(&source, &root.0, PackageScope::Story(story.0)).unwrap();
    let package = open_package(&path, &capture_codecs()).unwrap();
    let module_ids: Vec<_> = package
        .records
        .iter()
        .filter(|row| row["kind"] == "idea")
        .map(|row| row["id"].as_str().unwrap().parse::<Uuid>().unwrap())
        .collect();
    assert_eq!(module_ids, [child, parent]);

    let (_destination, destination, destination_library, _) = fixture();
    assert_ne!(source_library, destination_library);
    let codecs = restore_codecs();
    let job = Uuid::new_v4();
    let staged = stage_import_package(&destination, &path, job, &codecs).unwrap();
    vault_import(&destination, staged, &codecs, &ImportRequest::default()).unwrap();
    assert_eq!(read_usages(&destination, child), [(usage, parent_doc)]);
    for id in ideas {
        let before = read_idea(&source, id).unwrap();
        let after = read_idea(&destination, id).unwrap();
        assert_eq!(after.id, id);
        assert_eq!(after.body, before.body);
        assert_eq!(after.revision_id, before.revision_id);
        assert_eq!(after.tags.as_slice(), std::slice::from_ref(&tag));
    }
}

// Nghiệm thu P-M32 ca 15: nối Idea thật vào dòng giữ chỗ chưa biết phạm vi.
#[test]
fn imports_an_idea_into_its_existing_placeholder() {
    use crate::foundation::n1_vault::object_registry::create_object;

    let (root, source, _, story) = fixture();
    let idea = super::super::create(&source, story.0, Some("Ý sẽ nối"), "Nội dung nguồn");
    let before = read_idea(&source, idea).unwrap();
    let path = backup(&source, &root.0, PackageScope::Story(story.0)).unwrap();

    let (_dest, destination, _, _) = fixture();
    destination
        .write(DbFile::Workspace, |tx| {
            create_object(tx, idea, "idea", None, 1)?;
            tx.execute(
                "UPDATE objects SET presence = 'outside_package' WHERE object_id = ?1",
                [idea.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let codecs = restore_codecs();
    let job = Uuid::new_v4();
    let staged = stage_import_package(&destination, &path, job, &codecs).unwrap();
    vault_import(&destination, staged, &codecs, &ImportRequest::default()).unwrap();

    let linked = destination.read_object(idea).unwrap().unwrap();
    assert_eq!(linked.object_id, idea);
    assert_eq!(linked.presence, "present");
    assert_eq!(linked.owner_scope_id, Some(story.0));
    let after = read_idea(&destination, idea).unwrap();
    assert_eq!(
        (after.id, after.revision_id, after.body),
        (before.id, before.revision_id, before.body)
    );
    let receipt: String = destination
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT result FROM op_item_results WHERE job_id = ?1 AND item_key = ?2",
                params![job.as_bytes(), format!("m01_idea:idea:{idea}")],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(receipt, "take_incoming");
}

fn import_with(
    vault: &Vault,
    path: &std::path::Path,
    decisions: &[(Uuid, ImportDecision)],
) -> Result<(), crate::common::error::AppError> {
    let codecs = restore_codecs();
    let staged = stage_import_package(vault, path, Uuid::new_v4(), &codecs)?;
    let request = ImportRequest {
        decisions: decisions.iter().copied().collect(),
        ..ImportRequest::default()
    };
    vault_import(vault, staged, &codecs, &request).map(|_| ())
}

fn archive_state(vault: &Vault, id: Uuid) -> (String, Option<Uuid>) {
    let object = vault.read_object(id).unwrap().unwrap();
    (object.lifecycle, object.archive_op_id)
}

fn archive_counts(vault: &Vault) -> (i64, i64) {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT (SELECT count(*) FROM archive_ops), (SELECT count(*) FROM archive_op_items)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A68 ca 2, 3, phần ý tưởng: gốc là mô-đun, con là Doc của phần nền.
#[test]
fn archived_idea_imports_and_copies_with_its_document() {
    use super::super::super::{archive_idea, restore_idea};
    use crate::foundation::n1_vault::archive::ArchiveOperation;

    let operation = |root_object_id| ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now: 31,
    };
    let active = ("active".to_owned(), None);
    let (root, source, _, story) = fixture();
    let idea = super::super::create(&source, story.0, Some("Ý cất đi"), "Nội dung nguồn");
    let doc = body_doc(&source, idea);
    let before = read_idea(&source, idea).unwrap();
    let shelved = operation(idea);
    archive_idea(&source, &shelved).unwrap();
    let archived = ("archived".to_owned(), Some(shelved.op_id.0));
    let path = backup(&source, &root.0, PackageScope::Story(story.0)).unwrap();

    let (_dest, target, _, _) = fixture();
    import_with(&target, &path, &[]).unwrap();
    assert_eq!(archive_counts(&target), (1, 2));
    assert_eq!(archive_state(&target, idea), archived);
    assert_eq!(archive_state(&target, doc), archived);
    restore_idea(&target, &operation(idea)).unwrap();
    assert_eq!(archive_state(&target, doc), active);
    assert_eq!(read_idea(&target, idea).unwrap().body, before.body);

    import_with(&source, &path, &[(story.0, ImportDecision::Copy)]).unwrap();
    assert_eq!(archive_counts(&source), (2, 4));
    let copy = source
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT idea_id FROM ideas WHERE idea_id<>?1",
                [idea.as_bytes()],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })
        .unwrap();
    let copied_doc = body_doc(&source, copy);
    let (lifecycle, copied_op) = archive_state(&source, copy);
    assert_eq!(lifecycle, "archived");
    assert_ne!(copied_op, archived.1);
    assert_eq!(archive_state(&source, copied_doc).1, copied_op);
    restore_idea(&source, &operation(copy)).unwrap();
    assert_eq!(archive_state(&source, copied_doc), active);
    assert_eq!(read_idea(&source, copy).unwrap().body, before.body);
    assert_eq!(archive_state(&source, idea), archived);
    assert_eq!(archive_state(&source, doc), archived);
}

// Nghiệm thu P-A71 ca 2, ngắt giữa dòng sổ và thân ý tưởng.
#[test]
fn a71_archived_idea() {
    use super::super::super::archive_idea;
    use crate::{
        common::breakpoint::{is_breakpoint, with_breakpoints},
        foundation::n1_vault::archive::ArchiveOperation,
    };
    let (root, source, _, story) = fixture();
    let idea = super::super::create(&source, story.0, Some("Ý cất đi"), "Nội dung nguồn");
    let doc = body_doc(&source, idea);
    let op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: idea,
        reason: None,
        now: 31,
    };
    archive_idea(&source, &op).unwrap();
    let path = backup(&source, &root.0, PackageScope::Story(story.0)).unwrap();
    let (_dest, target, _, _) = fixture();
    let point = "import.after_batch_commit";
    let (result, hits) = with_breakpoints(&[(point, std::num::NonZeroUsize::MIN)], || {
        import_with(&target, &path, &[])
    })
    .unwrap();
    assert!(is_breakpoint(&result.unwrap_err(), point));
    assert_eq!(hits[point], 1);
    import_with(&target, &path, &[]).unwrap();
    assert_eq!(
        archive_state(&target, idea),
        ("archived".into(), Some(op.op_id.0))
    );
    assert_eq!(archive_state(&target, doc), archive_state(&target, idea));
    assert_eq!(body_doc(&target, idea), doc);
}

fn child_ids(vault: &Vault, idea: Uuid) -> [Uuid; 3] {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT tag_id, use_id, operation_id FROM idea_tag_links
                 JOIN idea_uses USING(idea_id) WHERE idea_id=?1",
                [idea.as_bytes()],
                |row| {
                    Ok([
                        Uuid::from_bytes(row.get(0)?),
                        Uuid::from_bytes(row.get(1)?),
                        Uuid::from_bytes(row.get(2)?),
                    ])
                },
            )?)
        })
        .unwrap()
}

// Nghiệm thu P-A75 ca 9, phần ý tưởng: ngắt sau lô mô-đun, chạy tiếp cùng mã việc.
#[test]
fn a75_resume_keeps_tag_and_use_ids() {
    use crate::common::breakpoint::{is_breakpoint, with_breakpoints};
    use std::num::NonZeroUsize;

    let (root, vault, _, story) = fixture();
    let idea = exchange_idea(&vault, story.0, Some("Lá thư"), "Trong mái chèo");
    let tag = create_tag(&vault, OpId::new(), story.0, "Lá thư").unwrap();
    link_tag(&vault, OpId::new(), idea, tag.id, true, 7).unwrap();
    super::create_use(&vault, idea, story.0);
    let source = child_ids(&vault, idea);
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let job = Uuid::new_v4();
    let copy = || {
        let codecs = restore_codecs();
        let staged = stage_import_package(&vault, &path, job, &codecs)?;
        let request = ImportRequest {
            decisions: [(story.0, ImportDecision::Copy)].into(),
            ..ImportRequest::default()
        };
        vault_import(&vault, staged, &codecs, &request).map(|_| ())
    };
    let copied = || {
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT idea_id FROM ideas WHERE idea_id<>?1",
                    [idea.as_bytes()],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap()
    };
    let point = "import.after_batch_commit";
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::new(2).unwrap())], copy).unwrap();
    let error = stopped.unwrap_err();
    assert!(is_breakpoint(&error, point), "{error:?}");
    // Nơi dùng nạp sau mọi lô mô-đun (P-A87), nên ở chỗ ngắt mới có thẻ.
    let target = copied();
    let tag_id = || {
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(
                    "SELECT tag_id FROM idea_tag_links WHERE idea_id=?1",
                    [target.as_bytes()],
                    |row| row.get(0).map(Uuid::from_bytes),
                )?)
            })
            .unwrap()
    };
    let committed = tag_id();
    assert!(super::read_usages(&vault, target).is_empty());
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], copy).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), point));
    let linked = child_ids(&vault, target);
    assert_eq!(linked[0], committed);
    assert!(linked.iter().all(|id| !source.contains(id)));
    copy().unwrap();
    assert_eq!((copied(), child_ids(&vault, target)), (target, linked));
    assert_eq!(child_ids(&vault, idea), source);
}
