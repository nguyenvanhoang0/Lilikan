//! Nghiệm thu P-K11. Sao chép riêng một ý phải mang theo Doc nội dung của chính nó.

use std::{collections::BTreeSet, num::NonZeroUsize, path::Path};

use rusqlite::params;
use uuid::Uuid;

use super::super::super::{EditIdea, archive_idea, edit_idea, read_idea, restore_idea};
use super::super::{create, fixture};
use super::{backup, restore_codecs};
use crate::{
    common::{
        breakpoint::{is_breakpoint, with_breakpoints},
        error::AppError,
        file_ops::TempDir,
        id::OpId,
    },
    foundation::n1_vault::{
        archive::ArchiveOperation,
        import::{ImportDecision, ImportRequest, stage_import_package, vault_import},
        package::PackageScope,
        storage::{DbFile, Vault},
    },
};

const COPY: ImportDecision = ImportDecision::Copy;
const KEEP: ImportDecision = ImportDecision::KeepLocal;

type Decisions = [(Uuid, ImportDecision)];

fn import(vault: &Vault, path: &Path, job: Uuid, decisions: &Decisions) -> Result<(), AppError> {
    let codecs = restore_codecs();
    let staged = stage_import_package(vault, path, job, &codecs)?;
    let request = ImportRequest {
        decisions: decisions.iter().copied().collect(),
        ..ImportRequest::default()
    };
    vault_import(vault, staged, &codecs, &request).map(|_| ())
}

fn import_new(vault: &Vault, path: &Path, decisions: &Decisions) {
    import(vault, path, Uuid::new_v4(), decisions).unwrap();
}

/// Mọi ý kèm Doc nội dung, và số Doc của cả kho để thấy Doc thừa.
fn stored(vault: &Vault) -> (Vec<(Uuid, Option<Uuid>)>, i64) {
    vault
        .read(DbFile::Workspace, |db| {
            let mut ideas = db.prepare("SELECT idea_id, body_doc_id FROM ideas")?;
            let rows = ideas
                .query_map([], |row| {
                    Ok((
                        Uuid::from_bytes(row.get(0)?),
                        row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let docs: i64 = db.query_row("SELECT count(*) FROM docs", [], |row| row.get(0))?;
            Ok((rows, docs))
        })
        .unwrap()
}

fn doc_of(vault: &Vault, idea: Uuid) -> Uuid {
    let (rows, _) = stored(vault);
    rows.iter().find(|(id, _)| *id == idea).unwrap().1.unwrap()
}

/// Các ý chưa có trong `known`, tức bản sao vừa nhập.
fn copies(vault: &Vault, known: &[Uuid]) -> Vec<Uuid> {
    let ids = stored(vault).0.into_iter().map(|(id, _)| id);
    ids.filter(|id| !known.contains(id)).collect()
}

fn only_copy(vault: &Vault, known: &[Uuid]) -> Uuid {
    let found = copies(vault, known);
    assert_eq!(found.len(), 1);
    found[0]
}

fn assert_own_docs(vault: &Vault, count: usize) {
    let (rows, _) = stored(vault);
    let docs: BTreeSet<_> = rows.iter().map(|(_, doc)| doc.unwrap()).collect();
    assert_eq!((rows.len(), docs.len()), (count, count));
}

fn body(vault: &Vault, idea: Uuid) -> String {
    read_idea(vault, idea).unwrap().body
}

fn append(vault: &Vault, idea: Uuid, text: &str) {
    let before = read_idea(vault, idea).unwrap();
    edit_idea(
        vault,
        EditIdea {
            op_id: OpId::new(),
            id: idea,
            expected_rev: before.revision_id.unwrap(),
            expected_title: &before.title,
            title: Some(&before.title),
            body: &format!("{}{text}", before.body),
        },
        &[],
        200,
    )
    .unwrap();
}

fn letter() -> String {
    "chữ ".repeat(200).trim_end().to_owned()
}

/// Kho có sẵn một ý 200 chữ và gói chụp từ chính kho đó.
fn case() -> (TempDir, Vault, Uuid, std::path::PathBuf) {
    let (root, vault, _, story) = fixture();
    let idea = create(&vault, story.0, Some("Lá thư gấp tư"), &letter());
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    (root, vault, idea, path)
}

// Nghiệm thu P-K11 ca 1.
#[test]
fn k11_editing_the_copy_leaves_the_original() {
    let (_root, vault, idea, path) = case();
    let before = read_idea(&vault, idea).unwrap();
    let docs = stored(&vault).1;
    import_new(&vault, &path, &[(idea, COPY)]);
    let copy = only_copy(&vault, &[idea]);
    assert_own_docs(&vault, 2);
    assert_eq!(stored(&vault).1, docs + 1);
    let copied = read_idea(&vault, copy).unwrap();
    assert_eq!(copied.body, before.body);
    assert_ne!(copied.revision_id, before.revision_id);

    append(&vault, copy, &" thêm".repeat(50));
    assert_eq!(body(&vault, copy).split_whitespace().count(), 250);
    let after = read_idea(&vault, idea).unwrap();
    assert_eq!(
        (after.revision_id, after.body),
        (before.revision_id, before.body)
    );
}

// Nghiệm thu P-K11 ca 2.
#[test]
fn k11_copy_into_an_empty_vault_then_take_the_original() {
    let (_root, _source, idea, path) = case();
    let (_dest, vault, _, _) = fixture();
    let docs = stored(&vault).1;
    import_new(&vault, &path, &[(idea, COPY)]);
    let copy = only_copy(&vault, &[idea]);
    assert_own_docs(&vault, 1);
    assert_eq!(stored(&vault).1, docs + 1);

    import_new(&vault, &path, &[]);
    assert_eq!(copies(&vault, &[idea]), [copy]);
    assert_own_docs(&vault, 2);
    assert_eq!(stored(&vault).1, docs + 2);
    append(&vault, copy, " thêm");
    assert_eq!(body(&vault, idea), letter());
}

// Nghiệm thu P-K11 ca 3, hồi quy xanh trên mã cũ.
#[test]
fn k11_idea_without_a_body() {
    let (root, vault, _, story) = fixture();
    let idea = create(&vault, story.0, Some("Chỉ có tên"), "Sẽ gỡ");
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE ideas SET body_doc_id = NULL", [])?;
            Ok(())
        })
        .unwrap();
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let docs = stored(&vault).1;
    import_new(&vault, &path, &[(idea, COPY)]);
    let (rows, after) = stored(&vault);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|(_, doc)| doc.is_none()));
    assert_eq!(after, docs);
}

// Nghiệm thu P-K11 ca 4: Doc của bản sao vào kho ở lô lõi, ý vào ở lô sau.
#[test]
fn k11_resume_after_the_core_batch() {
    let (_root, vault, idea, path) = case();
    let docs = stored(&vault).1;
    let job = Uuid::new_v4();
    let run = || import(&vault, &path, job, &[(idea, COPY)]);
    let doc_ids = || -> BTreeSet<Uuid> {
        vault
            .read(DbFile::Workspace, |db| {
                let mut query = db.prepare("SELECT doc_id FROM docs")?;
                let rows = query.query_map([], |row| row.get(0).map(Uuid::from_bytes))?;
                Ok(rows.collect::<Result<_, _>>()?)
            })
            .unwrap()
    };
    let point = "import.after_batch_commit";
    let (stopped, _) = with_breakpoints(&[(point, NonZeroUsize::MIN)], run).unwrap();
    assert!(is_breakpoint(&stopped.unwrap_err(), point));
    assert!(copies(&vault, &[idea]).is_empty());
    let committed = doc_ids();
    assert_eq!(committed.len() as i64, docs + 1);

    run().unwrap();
    assert_eq!(doc_ids(), committed);
    let copy = only_copy(&vault, &[idea]);
    assert_own_docs(&vault, 2);
    assert_eq!(body(&vault, copy), letter());
}

// Nghiệm thu P-K11 ca 5.
#[test]
fn k11_copy_uses_the_package_text() {
    for keep in [false, true] {
        let (_root, vault, idea, path) = case();
        append(&vault, idea, " ở máy");
        let local = body(&vault, idea);
        let mut decisions = vec![(idea, COPY)];
        if keep {
            decisions.push((doc_of(&vault, idea), KEEP));
        }
        import_new(&vault, &path, &decisions);
        let copy = only_copy(&vault, &[idea]);
        assert_own_docs(&vault, 2);
        assert_eq!(body(&vault, copy), letter());
        assert_eq!(body(&vault, idea), local);
    }
}

// Nghiệm thu P-K11 ca 6.
#[test]
fn k11_each_import_makes_its_own_copy() {
    let (_root, vault, idea, path) = case();
    import_new(&vault, &path, &[(idea, COPY)]);
    let first = only_copy(&vault, &[idea]);
    append(&vault, first, " lần một");
    let first_body = body(&vault, first);
    import_new(&vault, &path, &[(idea, COPY)]);
    let second = only_copy(&vault, &[idea, first]);
    assert_own_docs(&vault, 3);
    assert_eq!(body(&vault, second), letter());
    assert_eq!(body(&vault, first), first_body);
    assert_eq!(body(&vault, idea), letter());
}

// Nghiệm thu P-K11 ca 7, hồi quy xanh trên mã cũ.
#[test]
fn k11_story_copy_is_unchanged() {
    let (root, vault, _, story) = fixture();
    let idea = create(&vault, story.0, Some("Lá thư gấp tư"), &letter());
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    let docs = stored(&vault).1;
    import_new(&vault, &path, &[(story.0, COPY)]);
    let copy = only_copy(&vault, &[idea]);
    assert_own_docs(&vault, 2);
    assert_eq!(stored(&vault).1, docs * 2);
    assert_ne!(read_idea(&vault, copy).unwrap().scope_id, story.0);
}

// Nghiệm thu P-K11 ca 8, hồi quy xanh trên mã cũ.
#[test]
fn k11_archived_idea_copy_restores_alone() {
    let operation = |root_object_id| ArchiveOperation {
        op_id: OpId::new(),
        root_object_id,
        reason: None,
        now: 300,
    };
    let (root, vault, _, story) = fixture();
    let idea = create(&vault, story.0, Some("Ý cất đi"), &letter());
    archive_idea(&vault, &operation(idea)).unwrap();
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    import_new(&vault, &path, &[(idea, COPY)]);
    let copy = only_copy(&vault, &[idea]);
    restore_idea(&vault, &operation(copy)).unwrap();
    let state = |id| vault.read_object(id).unwrap().unwrap().lifecycle;
    assert_eq!(state(doc_of(&vault, copy)), "active");
    assert_eq!(state(doc_of(&vault, idea)), "archived");
    assert_eq!(state(idea), "archived");
}

// Hậu kiểm P-K11: gói từ kho đã lỡ có hai ý chung Doc không sinh thêm cặp như vậy.
#[test]
fn k11_rejects_copies_that_would_share_a_document() {
    let (root, vault, _, story) = fixture();
    let [first, second] = ["Một", "Hai"].map(|name| create(&vault, story.0, Some(name), name));
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE ideas SET body_doc_id =
                 (SELECT body_doc_id FROM ideas WHERE idea_id = ?1) WHERE idea_id = ?2",
                params![first.as_bytes(), second.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let path = backup(&vault, &root.0, PackageScope::Story(story.0)).unwrap();
    // P-A89, Phần 2 hàng 3: từ chối trước lô đầu, nên chữ của ý cũng chưa được chép.
    let docs = || {
        let count = "SELECT (SELECT count(*) FROM docs) + (SELECT count(*) FROM objects)";
        vault
            .read(DbFile::Workspace, |db| {
                Ok(db.query_row(count, [], |row| row.get::<_, i64>(0))?)
            })
            .unwrap()
    };
    let before = docs();
    let error = import(
        &vault,
        &path,
        Uuid::new_v4(),
        &[(first, COPY), (second, COPY)],
    )
    .unwrap_err();
    assert_eq!(error.code, "io.unreadable");
    assert!(copies(&vault, &[first, second]).is_empty());
    assert_eq!(docs(), before);

    // Ý kia trỏ cùng Doc nên cũng bị coi là khác và phải chọn (P-M88).
    import_new(&vault, &path, &[(first, COPY), (second, KEEP)]);
    let copy = only_copy(&vault, &[first, second]);
    assert_ne!(doc_of(&vault, copy), doc_of(&vault, first));
}
