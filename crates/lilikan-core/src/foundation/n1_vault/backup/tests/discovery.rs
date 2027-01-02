//! P-E71: dò thư mục khi chưa mở kho nào.

use std::collections::BTreeMap;

use super::{workflow::add_story, *};
use crate::foundation::n1_vault::backup::{FoundBackup, FoundLibrary, discover_backup};

fn library(fixture: &Fixture) -> BackupGeneration {
    fixture.clock.advance_ms(1);
    publish(
        fixture,
        &manual(&fixture.destination, PackageScope::Library),
    )
}

fn found(folder: &Path) -> FoundLibrary {
    match discover_backup(folder, &TestClock::new(1)).unwrap() {
        FoundBackup::Library(found) => found,
        other => panic!("expected a library backup, got {other:?}"),
    }
}

fn unreadable_code(folder: &Path) -> String {
    match discover_backup(folder, &TestClock::new(1)).unwrap() {
        FoundBackup::Unreadable(error) => error.code,
        other => panic!("expected an unreadable backup, got {other:?}"),
    }
}

fn tree(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(path) = pending.pop() {
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                pending.push(entry.path());
                files.insert(entry.path(), Vec::new());
            } else {
                files.insert(entry.path(), fs::read(entry.path()).unwrap());
            }
        }
    }
    files
}

pub(super) fn copy_tree(from: &Path, to: &Path) {
    for (path, bytes) in tree(from) {
        let target = to.join(path.strip_prefix(from).unwrap());
        if path.is_dir() {
            fs::create_dir_all(target).unwrap();
        } else {
            fs::create_dir_all(target.parent().unwrap()).unwrap();
            fs::write(target, bytes).unwrap();
        }
    }
}

// Ca 1: số Truyện đang hoạt động đi cùng gói; dò không đổi thư mục.
#[test]
fn finds_generations_newest_first_with_active_story_counts() {
    let fixture = Fixture::new();
    add_story(&fixture, "Một");
    let first = library(&fixture);
    let PackageScope::Story(archived) = add_story(&fixture, "Hai") else {
        unreachable!()
    };
    add_story(&fixture, "Ba");
    let second = library(&fixture);
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            let operation = Uuid::new_v4();
            tx.execute(
                "INSERT INTO archive_ops (op_id,op_kind,root_object_id,requested_utc_ms)
                    VALUES (?1,'archive',?2,1)",
                params![operation.as_bytes(), archived.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO archive_op_items (op_id,object_id,item_role,prev_lifecycle)
                    VALUES (?1,?2,'root','active')",
                params![operation.as_bytes(), archived.as_bytes()],
            )?;
            tx.execute(
                "UPDATE objects SET lifecycle='archived', archive_op_id=?2 WHERE object_id=?1",
                params![archived.as_bytes(), operation.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let third = library(&fixture);
    let before = tree(&fixture.destination);

    let found = found(&fixture.destination);

    let generations: Vec<_> = found
        .generations
        .iter()
        .map(|found| (found.generation.id, found.story_count))
        .collect();
    assert_eq!(
        generations,
        [
            (third.id, Some(2)),
            (second.id, Some(3)),
            (first.id, Some(1))
        ]
    );
    // Biên nhận sao lưu nêu đường dẫn đã chuẩn hóa, còn lượt dò giữ đường dẫn tác giả chọn.
    let mut newest = found.generations[0].generation.clone();
    newest.directory = newest.directory.canonicalize().unwrap();
    // Lượt dò chỉ đọc kê khai nên không nói gói đã kiểm (P-G59, bất biến 4).
    assert!(!std::mem::replace(&mut newest.checked, true));
    assert_eq!(newest, third);
    assert!(!found.newer_unreadable && !found.other_vaults);
    assert_eq!(tree(&fixture.destination), before);
}

// Gói cũ không có trường số Truyện vẫn đọc được, chỉ nêu ngày.
#[test]
fn reads_a_publication_without_a_story_count() {
    let fixture = Fixture::new();
    let backup = library(&fixture);
    let path = backup.directory.join("publication.json");
    let mut info: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(
        info.as_object_mut()
            .unwrap()
            .remove("story_count")
            .is_some()
    );
    fs::write(&path, info.to_string()).unwrap();
    assert_eq!(found(&fixture.destination).generations[0].story_count, None);
}

// Ca 2: thư mục trống, có tệp lạ, hoặc có `backup` không phải của Lilikan.
#[test]
fn reports_nothing_for_foreign_folders() {
    let directory = TempDir::new();
    let clock = TestClock::new(1);
    let nothing =
        |folder: &Path| matches!(discover_backup(folder, &clock).unwrap(), FoundBackup::None);
    assert!(nothing(&directory.0));
    fs::write(directory.0.join("Chương 1.docx"), b"docx").unwrap();
    fs::create_dir_all(directory.0.join("backup/2026/library")).unwrap();
    assert!(nothing(&directory.0));
}

// Miền hỗ trợ: tệp lạ nhiều tới đâu cũng dò xong dưới 2 giây, vì chỉ nhìn đúng nơi bộ tệp nằm.
#[test]
fn foreign_files_do_not_slow_discovery() {
    let fixture = Fixture::new();
    let backup = library(&fixture);
    let photos = fixture.destination.join("Ảnh");
    let inside = fixture.destination.join("backup").join("Ảnh");
    for folder in [&photos, &inside] {
        fs::create_dir_all(folder).unwrap();
        for index in 0..5_000 {
            fs::write(folder.join(format!("{index}.jpg")), b"").unwrap();
        }
    }
    let started = std::time::Instant::now();
    let library = found(&fixture.destination);
    assert!(started.elapsed() < std::time::Duration::from_secs(2));
    assert_eq!(library.generations[0].generation.id, backup.id);
}

// Ca 5: hỏng, dở dang, bản app mới hơn. Mỗi loại một lý do, không coi là thư mục trống.
#[test]
fn reports_why_no_generation_can_be_read() {
    let fixture = Fixture::new();
    let backup = library(&fixture);
    let manifest = backup.directory.join(BACKUP_PACKAGE).join("manifest.json");
    let original = fs::read(&manifest).unwrap();

    fs::write(&manifest, b"{}").unwrap();
    assert_eq!(unreadable_code(&fixture.destination), "io.unreadable");

    // Bản app mới hơn: kê khai khớp mã băm nhưng đòi bộ đọc mới hơn, và có hình dạng lạ.
    let newer = br#"{"format_version":99,"min_reader_format_version":99}"#;
    fs::write(&manifest, newer).unwrap();
    let path = backup.directory.join("publication.json");
    let mut info: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    info["manifest_hash"] = publications::hash_file(&manifest).unwrap().into();
    fs::write(&path, info.to_string()).unwrap();
    assert_eq!(unreadable_code(&fixture.destination), "vault.format_newer");

    fs::write(&manifest, original).unwrap();
    let unfinished = backup
        .directory
        .with_file_name(format!(".tmp-{}", Uuid::new_v4()));
    fs::rename(&backup.directory, unfinished).unwrap();
    assert_eq!(unreadable_code(&fixture.destination), "io.unreadable");
}

// Ca 10: kho khác có số thế hệ lớn hơn nhưng ngày cũ hơn không được chọn.
#[test]
fn picks_the_vault_with_the_newest_date() {
    let older = Fixture::new();
    library(&older);
    library(&older);
    let newer = Fixture::new();
    newer.clock.advance_ms(1_000);
    let newest = library(&newer);
    for (from, to) in [(&older, &newer), (&newer, &older)] {
        let mixed = TempDir::new();
        copy_tree(&from.destination, &mixed.0);
        copy_tree(&to.destination, &mixed.0);
        let found = found(&mixed.0);
        assert_eq!(found.generations[0].generation.id, newest.id);
        assert_eq!(found.generations.len(), 1);
        assert!(found.other_vaults);
    }
}

// Ca 10 gặp ca 12: mọi gói của kho kia đều hỏng thì vẫn nói còn gói của kho khác.
#[test]
fn mentions_another_vault_even_when_none_of_its_generations_can_be_read() {
    let readable = Fixture::new();
    let good = library(&readable);
    let damaged = Fixture::new();
    damaged.clock.advance_ms(1_000);
    let broken = library(&damaged);
    fs::remove_file(broken.directory.join("publication.json")).unwrap();
    let mixed = TempDir::new();
    copy_tree(&readable.destination, &mixed.0);
    copy_tree(&damaged.destination, &mixed.0);
    let result = found(&mixed.0);
    assert_eq!(result.generations[0].generation.id, good.id);
    assert!(result.other_vaults);
    // Hai kho không so được số thế hệ, nên không nói bản của kho này có bản mới hơn.
    assert!(!result.newer_unreadable);
}

// Ca 11: chỉ có gói Truyện, kể cả khi thư mục `library` có mặt nhưng trống.
#[test]
fn reports_story_packages_alone() {
    let fixture = Fixture::new();
    let scope = add_story(&fixture, "Truyện");
    let backup = publish(&fixture, &manual(&fixture.destination, scope));
    let vault_folder = backup.directory.ancestors().nth(3).unwrap();
    fs::create_dir_all(vault_folder.join("library")).unwrap();
    assert!(matches!(
        discover_backup(&fixture.destination, &TestClock::new(1)).unwrap(),
        FoundBackup::StoriesOnly
    ));
}

// Ca 12: gói mới nhất hỏng thì dùng gói cũ hơn và nói rõ; gói cũ hỏng thì không có gì để nói.
#[test]
fn falls_back_to_an_older_generation_and_says_so() {
    let fixture = Fixture::new();
    let good = library(&fixture);
    let broken = library(&fixture);
    fs::remove_file(broken.directory.join("publication.json")).unwrap();
    let result = found(&fixture.destination);
    assert_eq!(result.generations[0].generation.id, good.id);
    assert!(result.newer_unreadable);

    let fixture = Fixture::new();
    let broken = library(&fixture);
    let good = library(&fixture);
    fs::remove_file(broken.directory.join("publication.json")).unwrap();
    let result = found(&fixture.destination);
    assert_eq!(result.generations[0].generation.id, good.id);
    assert!(!result.newer_unreadable);
}
