use super::super::fixture;
use super::{backup, exchange_idea, idea_mark, read_shared_count, restore_codecs};
use crate::{
    common::id::OpId,
    foundation::{
        n1_vault::{
            import::{
                ImportDecision, ImportRequest, stage_import_package, vault_import,
                vault_import_preview,
            },
            package::PackageScope,
            storage::DbFile,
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

fn import_shared_idea(decision: Option<ImportDecision>) -> Outcome {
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

    let preview = vault_import_preview(&vault, &path, &super::capture_codecs()).unwrap();
    assert!(preview.matches.iter().any(|item| {
        item.id == shared && !item.can_reuse && item.using_stories == [other_story.0]
    }));
    assert!(
        preview
            .matches
            .iter()
            .any(|item| { item.id == other && !item.can_reuse && item.using_stories.is_empty() })
    );
    let codecs = restore_codecs();
    let job = Uuid::new_v4();
    let staged = stage_import_package(&vault, &path, job, &codecs).unwrap();
    let request = ImportRequest {
        decisions: decision.into_iter().map(|value| (shared, value)).collect(),
        ..ImportRequest::default()
    };
    vault_import(&vault, staged, &codecs, &request).unwrap();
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
    assert_eq!(
        import_shared_idea(Some(ImportDecision::KeepLocal)),
        kept_shared_idea()
    );
}

// Nghiệm thu P-M32 ca 7: hồi quy, xanh trên mã N1 cũ. Chưa chọn thì giữ xung đột.
#[test]
fn leaves_the_shared_idea_unresolved_without_a_choice() {
    assert_eq!(
        import_shared_idea(None),
        Outcome {
            shared_receipt: "conflict.state".into(),
            ..kept_shared_idea()
        }
    );
}
