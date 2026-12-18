use rusqlite::Transaction;

use super::{DbFile, LibStoryCreateReq, OpId, TestVault, Uuid, Vault, lib_story_create, story};
use crate::common::error::AppError;
use crate::foundation::n1_vault::{
    archive::{ArchiveOperation, archive},
    object_registry::create_object,
    provenance::{
        NewProvenance, Provenance, ProvenanceOperation, list_provenance, record_provenance,
    },
};
use crate::foundation::n2_library::shared_refs::{
    add_shared_ref, list_shared_refs, list_using_scopes, remove_shared_ref,
};

fn library_scope(tx: &Transaction<'_>) -> Uuid {
    tx.query_row(
        "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
        [],
        |row| row.get(0).map(Uuid::from_bytes),
    )
    .unwrap()
}

fn idea(tx: &Transaction<'_>, owner: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    create_object(tx, id, "idea", Some(owner), 1).unwrap();
    id
}

fn library_idea(vault: &Vault) -> Uuid {
    vault
        .write(DbFile::Workspace, |tx| Ok(idea(tx, library_scope(tx))))
        .unwrap()
}

// Nghiệm thu P-A34: hai Truyện dùng chung ID gốc và có thể gỡ độc lập.
#[test]
fn a34_lists_both_story_references_and_removes_one() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let a = story(vault).0;
    let b = story(vault).0;
    let x = library_idea(vault);

    vault
        .write(DbFile::Workspace, |tx| {
            let events = |tx: &Transaction<'_>| -> rusqlite::Result<i64> {
                tx.query_row("SELECT count(*) FROM core_events", [], |row| row.get(0))
            };
            let before = events(tx)?;
            add_shared_ref(tx, a, x, "idea", 2)?;
            add_shared_ref(tx, b, x, "idea", 2)?;
            let mut using_scopes: Vec<_> = list_using_scopes(tx, x)?
                .into_iter()
                .map(|reference| reference.using_scope_id)
                .collect();
            using_scopes.sort_unstable();
            let mut expected = [a, b];
            expected.sort_unstable();
            assert_eq!(using_scopes, expected);

            let refs = list_shared_refs(tx, a)?;
            assert_eq!(refs.len(), 1);
            assert_eq!(refs[0].object_id, x);
            assert_eq!(refs[0].object_kind, "idea");
            assert_eq!(refs[0].presence, "present");

            remove_shared_ref(tx, a, x)?;
            remove_shared_ref(tx, a, x)?;
            assert!(list_shared_refs(tx, a)?.is_empty());
            let remaining = list_using_scopes(tx, x)?;
            assert_eq!(remaining.len(), 1);
            assert_eq!(remaining[0].using_scope_id, b);
            assert_eq!(events(tx)?, before);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A34: gửi lại cùng cặp qua giao dịch khác vẫn giữ hàng đầu.
#[test]
fn a34_repeating_a_reference_preserves_one_row_and_its_timestamp() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let a = story(vault).0;
    let x = library_idea(vault);

    vault
        .write(DbFile::Workspace, |tx| add_shared_ref(tx, a, x, "idea", 2))
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, a, x, "idea", 3)?;
            let stored: (i64, Option<i64>) = tx.query_row(
                "SELECT count(*), min(added_utc_ms) FROM scope_shared_refs WHERE using_scope_id = ?1 AND object_id = ?2",
                (a.as_bytes(), x.as_bytes()),
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            assert_eq!(stored, (1, Some(2)));
            Ok(())
        })
        .unwrap();
}

// Quyết định TL P-A34: hồi quy, xanh trên mã trước sửa. Chỉ tham chiếu vẫn mở lại Truyện trống.
#[test]
fn a34_reuses_empty_story_with_shared_idea_until_it_owns_a_copy() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let request = || LibStoryCreateReq { op_id: OpId::new() };
    let original = lib_story_create(vault, request(), 1).unwrap();
    let consumer = original.story_id.0;
    let source = library_idea(vault);
    vault
        .write(DbFile::Workspace, |tx| {
            add_shared_ref(tx, consumer, source, "idea", 2)
        })
        .unwrap();

    let reused = lib_story_create(vault, request(), 3).unwrap();
    assert!(reused.reused);
    assert_eq!(reused.story_id, original.story_id);

    vault
        .write(DbFile::Workspace, |tx| {
            let references = list_shared_refs(tx, consumer)?;
            assert_eq!(references.len(), 1);
            assert_eq!(references[0].object_id, source);
            let copy = idea(tx, consumer);
            record_provenance(
                tx,
                &NewProvenance {
                    dest_object_id: copy,
                    source_object_id: source,
                    source_kind: "idea",
                    source_vault_id: None,
                    source_revision_id: None,
                    operation_kind: ProvenanceOperation::Copy,
                    operation_id: OpId::new(),
                    recorded_utc_ms: 4,
                },
            )
        })
        .unwrap();

    let created = lib_story_create(vault, request(), 5).unwrap();
    assert!(!created.reused);
    assert_ne!(created.story_id, original.story_id);
}

// Nghiệm thu P-A34: nguồn phải thuộc Thư viện, nơi dùng phải là Truyện và loại phải khớp.
#[test]
fn a34_rejects_wrong_source_scope_using_scope_and_kind() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let a = story(vault).0;
    let b = story(vault).0;

    vault
        .write(DbFile::Workspace, |tx| {
            let library = library_scope(tx);
            let x = idea(tx, library);
            let private = idea(tx, b);
            for (using_scope, object_id, kind) in [
                (a, private, "idea"),
                (library, x, "idea"),
                (a, x, "wiki_profile"),
            ] {
                let error = add_shared_ref(tx, using_scope, object_id, kind, 2).unwrap_err();
                assert_eq!(error.code, "input.invalid");
            }
            assert!(list_shared_refs(tx, a)?.is_empty());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A34: lưu trữ bản gốc giữ quan hệ cũ và chặn việc thêm quan hệ mới.
#[test]
fn a34_archived_source_keeps_existing_ref_and_rejects_new_ref() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let a = story(vault).0;
    let b = story(vault).0;
    let x = library_idea(vault);

    vault
        .write(DbFile::Workspace, |tx| add_shared_ref(tx, a, x, "idea", 2))
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: x,
                    reason: None,
                    now: 3,
                },
                &[],
            )?;
            Ok(())
        })
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            let error = add_shared_ref(tx, b, x, "idea", 4).unwrap_err();
            assert_eq!(error.code, "conflict.state");
            add_shared_ref(tx, a, x, "idea", 4)?;
            let refs = list_shared_refs(tx, a)?;
            assert_eq!(refs.len(), 1);
            assert_eq!(refs[0].object_id, x);
            assert_eq!(refs[0].lifecycle, "archived");
            assert_eq!(refs[0].added_utc_ms, 2);
            assert_eq!(list_using_scopes(tx, x)?, refs);
            assert!(list_shared_refs(tx, b)?.is_empty());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A34: bản sao độc lập có dấu nguồn duy nhất khi gửi lại.
#[test]
fn a34_records_copy_source_once_per_operation_and_destination() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let c = story(vault).0;
    let x = library_idea(vault);
    let (y, z) = vault
        .write(DbFile::Workspace, |tx| Ok((idea(tx, c), idea(tx, c))))
        .unwrap();
    assert_ne!(x, y);
    let mut entry = NewProvenance {
        dest_object_id: y,
        source_object_id: x,
        source_kind: "idea",
        source_vault_id: Some(Uuid::new_v4()),
        source_revision_id: Some(Uuid::new_v4()),
        operation_kind: ProvenanceOperation::Copy,
        operation_id: OpId::new(),
        recorded_utc_ms: 2,
    };

    vault
        .write(DbFile::Workspace, |tx| record_provenance(tx, &entry))
        .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            entry.recorded_utc_ms = 3;
            record_provenance(tx, &entry)?;
            let count = tx.query_row(
                "SELECT count(*) FROM provenance WHERE dest_object_id = ?1",
                [y.as_bytes()],
                |row| row.get::<_, i64>(0),
            )?;
            assert_eq!(count, 1);
            let stamps = list_provenance(tx, y)?;
            assert_eq!(stamps.len(), 1);
            let stamp = &stamps[0];
            assert_eq!(stamp.dest_object_id, y);
            assert_eq!(stamp.source_object_id, Some(x));
            assert_eq!(stamp.source_kind.as_deref(), Some("idea"));
            assert_eq!(stamp.source_vault_id, entry.source_vault_id);
            assert_eq!(stamp.source_revision_id, entry.source_revision_id);
            assert_eq!(stamp.operation_kind, "copy");
            assert_eq!(stamp.operation_id, Some(entry.operation_id));
            assert_eq!(stamp.recorded_utc_ms, 2);

            entry.dest_object_id = z;
            record_provenance(tx, &entry)?;
            assert_eq!(list_provenance(tx, z)?.len(), 1);

            entry.dest_object_id = y;
            for (operation, code) in [
                (ProvenanceOperation::Move, "move"),
                (ProvenanceOperation::Import, "import"),
                (ProvenanceOperation::Branch, "branch"),
                (ProvenanceOperation::Merge, "merge"),
            ] {
                entry.operation_kind = operation;
                entry.operation_id = OpId::new();
                entry.recorded_utc_ms += 1;
                record_provenance(tx, &entry)?;
                assert_eq!(list_provenance(tx, y)?.last().unwrap().operation_kind, code);
            }
            assert!(list_provenance(tx, x)?.is_empty());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-A34: hồi quy, xanh trên mã trước sửa. Đọc được dấu cũ thiếu nguồn và mã thao tác.
#[test]
fn a34_reads_legacy_provenance_with_nullable_source_and_operation_id() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let consumer = story(vault).0;
    let provenance_id = Uuid::new_v4();
    let target = vault
        .write(DbFile::Workspace, |tx| {
            let target = idea(tx, consumer);
            tx.execute(
                "INSERT INTO provenance (provenance_id, dest_object_id, operation_kind, recorded_utc_ms)
                 VALUES (?1, ?2, 'import', 2)",
                (provenance_id.as_bytes(), target.as_bytes()),
            )?;
            Ok(target)
        })
        .unwrap();

    let stamps = vault
        .write(DbFile::Workspace, |tx| list_provenance(tx, target))
        .unwrap();
    assert_eq!(
        stamps,
        [Provenance {
            provenance_id,
            dest_object_id: target,
            source_object_id: None,
            source_kind: None,
            source_vault_id: None,
            source_revision_id: None,
            operation_kind: "import".into(),
            operation_id: None,
            recorded_utc_ms: 2,
        }]
    );
}

// Nghiệm thu P-A34: hủy giao dịch sau khi cả hai bảng đã có hàng chưa commit.
#[test]
fn a34_rolls_back_shared_ref_and_provenance_with_caller() {
    let temp = TestVault::new();
    let vault = temp.vault();
    let a = story(vault).0;
    let x = library_idea(vault);
    let row_counts = |conn: &rusqlite::Connection| -> rusqlite::Result<(i64, i64)> {
        conn.query_row(
            "SELECT (SELECT count(*) FROM scope_shared_refs), (SELECT count(*) FROM provenance)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    };
    let error = vault
        .write::<()>(DbFile::Workspace, |tx| {
            let y = idea(tx, a);
            add_shared_ref(tx, a, x, "idea", 2)?;
            record_provenance(
                tx,
                &NewProvenance {
                    dest_object_id: y,
                    source_object_id: x,
                    source_kind: "idea",
                    source_vault_id: None,
                    source_revision_id: None,
                    operation_kind: ProvenanceOperation::Copy,
                    operation_id: OpId::new(),
                    recorded_utc_ms: 2,
                },
            )?;
            assert_eq!(row_counts(tx)?, (1, 1));
            Err(AppError::new("conflict.state"))
        })
        .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    vault
        .read(DbFile::Workspace, |conn| {
            assert_eq!(row_counts(conn)?, (0, 0));
            Ok(())
        })
        .unwrap();
}
