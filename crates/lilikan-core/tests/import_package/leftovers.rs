//! Nghiệm thu P-G46, phần lõi: kết quả nhập nêu đúng Truyện đích và các mục còn lại kèm tên ở máy.
use super::*;

fn target(f: &Fixture, package: &Path, decisions: &[(Uuid, &str)]) -> Option<Uuid> {
    let result = f
        .import(package, &CodecRegistry::default(), decisions, false)
        .unwrap();
    let stored: Option<[u8; 16]> = f.read(|db| {
        db.query_row(
            "SELECT target_scope_id FROM import_receipts ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
    });
    assert_eq!(result.target_scope_id, stored.map(Uuid::from_bytes));
    result.target_scope_id
}

// Ca 6: vào Truyện mới, vào Truyện có sẵn, Sao chép; gói cả Thư viện thì trống.
#[test]
fn the_result_names_the_story_it_wrote() {
    let m = TwoMachines::new(1);
    let package = m.package();
    let story = m.story.0;
    assert_eq!(target(&Fixture::new(), &package, &[]), Some(story));
    assert_eq!(target(&m.home, &package, &[]), Some(story));
    let copy = target(&m.home, &package, &[(story, "copy")]).unwrap();
    assert_ne!(copy, story);
    assert_eq!(m.home.number("SELECT count(*) FROM stories"), 2);
    let library = m
        .laptop
        .capture_scope(PackageScope::Library, &CodecRegistry::default());
    assert_eq!(target(&m.laptop, &library, &[]), None);
}

// Ca 7: mỗi mục một dòng dù để lại nhiều bản ghi; mục tác giả chọn giữ thì không kể.
#[test]
fn leftovers_are_grouped_named_and_skip_kept_items() {
    let m = TwoMachines::new(3);
    let [first, second, third] = [0, 1, 2].map(|i| m.chapters[i].0);
    m.home
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE stories SET title='Mùa gió chướng'", [])?;
            Ok(())
        })
        .unwrap();
    for (chapter, doc) in &m.chapters {
        m.rename(&m.laptop, *chapter, "Tên trong gói");
        write(&m.laptop, *doc, "Chữ trong gói");
    }
    write(&m.home, m.chapters[0].1, "Chữ ở nhà");
    for (chapter, title) in [(first, "Mở đầu"), (second, "Nước lên"), (third, "Bến cũ")]
    {
        m.rename(&m.home, chapter, title);
    }
    let package = m.package();
    let result = m
        .home
        .import(&package, &CodecRegistry::default(), &[(third, KEEP)], false)
        .unwrap();
    let receipt = result.status.receipt.unwrap();
    assert!(receipt["unresolved_items"].as_array().unwrap().len() > 2);
    let named = |id: Uuid, title: &str, number: i64| {
        json!({
            "kind": "chapter", "id": id, "title": title, "chapter_no": number,
            "story_title": "Mùa gió chướng", "reason": "conflict.state",
        })
    };
    let mut items = receipt["leftover_items"].as_array().unwrap().clone();
    // Tên Truyện cũng khác, và đó là một mục riêng khi chưa chọn.
    items.retain(|item| item["kind"] != "story");
    assert_eq!(
        items,
        [named(first, "Mở đầu", 1), named(second, "Nước lên", 2)]
    );
}
