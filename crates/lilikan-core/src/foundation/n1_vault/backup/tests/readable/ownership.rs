//! Tệp của ai thì người đó giữ: ca 5, 7e và Bất biến 4.

use super::*;
use crate::foundation::n1_vault::rebuild::vault_folder_relink;

// Ca 5: tệp tác giả đã sửa được giữ qua mọi lượt sau; bản của Lilikan có đúng một tệp ở tên khác.
#[test]
fn a94_05_an_edited_file_is_kept_and_ours_takes_another_name() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "cũ");
    book.back_up();
    let edited = shelf(&book.f).join("Truyện/001-Một.md");
    fs::write(&edited, "tác giả sửa").unwrap();

    for text in ["mới", "mới hơn"] {
        book.write(chapter.doc, text);
        book.back_up();
        let files = book.tree();
        assert_eq!(files.len(), 2, "{files:?}");
        assert_eq!(files["Truyện/001-Một.md"], "tác giả sửa");
        assert_eq!(files["Truyện/001-Một (2).md"], format!("# Một\n\n{text}\n"));
    }

    // Chương đổi tên: tệp đã sửa vẫn ở lại, bản của Lilikan theo tên mới.
    book.retitle(chapter, "Khác");
    book.back_up();
    assert_eq!(book.names(), ["Truyện/001-Khác.md", "Truyện/001-Một.md"]);

    // Truyện bị xóa: lượt Toàn Thư viện dọn tệp của Lilikan, không dọn tệp đã sửa.
    book.sql(
        "UPDATE objects SET lifecycle = ?2 WHERE object_id = ?1",
        book.story.0,
        "purged_stub",
    );
    publish(&book.f, &manual(&book.f.destination, PackageScope::Library));
    assert_eq!(book.names(), ["Truyện/001-Một.md"]);
}

// Bất biến 4: tệp, thư mục tác giả đặt sẵn đúng tên Lilikan định dùng.
#[test]
fn a94_05_files_placed_by_the_author_are_never_touched() {
    let book = Book::new("Truyện");
    let volume = book.volume("Một");
    book.chapter("A", Some(volume), "a");
    let chapter = book.chapter("B", None, "b");
    let folder = shelf(&book.f).join("Truyện");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("01-Một"), "tệp trùng tên thư mục").unwrap();
    fs::write(folder.join("002-B.md"), "của tác giả").unwrap();
    fs::write(folder.join("ghi chú.txt"), "riêng").unwrap();
    book.back_up();
    book.archive(chapter.id.0, &[chapter.doc.0]);
    book.back_up();
    let files = book.tree();
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        [
            "Truyện/002-B.md",
            "Truyện/01-Một",
            "Truyện/01-Một (2)/001-A.md",
            "Truyện/LT-B.md",
            "Truyện/ghi chú.txt",
        ]
    );
    assert_eq!(files["Truyện/002-B.md"], "của tác giả");
}

// Bất biến 2, 4: mất hay hỏng tệp kê không nhân đôi bộ, không đè tệp nào, và phục hồi không cần tới nó.
#[test]
fn a94_05_a_lost_ledger_adopts_identical_files() {
    for damage in [None, Some("{"), Some("{\"vault_id\":1}")] {
        let book = Book::new("Truyện");
        book.chapter("Một", None, "a");
        book.chapter("Hai", None, "b");
        book.back_up();
        let ledger = shelf(&book.f).join(LEDGER);
        match damage {
            None => fs::remove_file(&ledger).unwrap(),
            Some(text) => fs::write(&ledger, text).unwrap(),
        }
        let generation = book.back_up();
        assert_eq!(book.names(), ["Truyện/001-Một.md", "Truyện/002-Hai.md"]);
        let shelves = fs::read_dir(backups(&book.f))
            .unwrap()
            .filter(|entry| entry.as_ref().unwrap().path().is_dir())
            .count();
        // Thư mục gói của kho và đúng một bộ Markdown.
        assert_eq!(shelves, 2);
        open_package(&generation.package_directory(), &CodecRegistry::default()).unwrap();
    }
}

// Tệp kê bị sửa tay trỏ ra ngoài: không xóa gì ngoài thư mục của bộ.
#[test]
fn a94_05_a_forged_ledger_path_cannot_delete_outside_the_folder() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "a");
    book.back_up();
    let outside = book.f.destination.join("bên ngoài.md");
    fs::copy(shelf(&book.f).join("Truyện/001-Một.md"), &outside).unwrap();
    let ledger = shelf(&book.f).join(LEDGER);
    let forged = fs::read_to_string(&ledger)
        .unwrap()
        .replace("Truyện/001-Một.md", "../../bên ngoài.md");
    fs::write(&ledger, forged).unwrap();
    book.write(chapter.doc, "b");
    book.back_up();
    assert!(outside.is_file());
}

// Ca 5 kề bên: đổi riêng chữ hoa, chữ thường không để lại tên cũ.
#[test]
fn a94_03_a_change_of_case_leaves_one_file() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("bến gió", None, "a");
    book.back_up();
    book.retitle(chapter, "Bến Gió");
    book.back_up();
    assert_eq!(book.names(), ["Truyện/001-Bến Gió.md"]);
}

// Một tệp đang bị chương trình khác giữ: các tệp khác vẫn mới, lượt sau làm nốt dù không có gói mới.
#[test]
fn a94_05_a_held_file_is_finished_later() {
    let book = Book::new("Truyện");
    let one = book.chapter("Một", None, "cũ");
    let two = book.chapter("Hai", None, "cũ");
    book.back_up();
    book.write(one.doc, "mới");
    book.write(two.doc, "mới");
    // Lần đổi tên thứ hai là tệp đầu tiên, sau tệp kê ghi ý định; giữ nó qua hết ngân sách thử lại.
    let faults: Vec<_> = (2..=7)
        .map(|visit| {
            (
                "readable.rename",
                NonZeroUsize::new(visit).unwrap(),
                Fault::SharingViolation,
            )
        })
        .collect();
    let (_, _) = with_faults(&faults, || book.back_up()).unwrap();
    let files = book.tree();
    assert_eq!(files["Truyện/001-Một.md"], "# Một\n\ncũ\n");
    assert_eq!(files["Truyện/002-Hai.md"], "# Hai\n\nmới\n");

    publish(&book.f, &automatic(&book.f, book.scope()));
    let files = book.tree();
    assert_eq!(files.len(), 2);
    assert_eq!(files["Truyện/001-Một.md"], "# Một\n\nmới\n");
}

// Ca 7e: thư mục kho đổi tên thì bộ cũ đổi theo, không có bộ thứ hai, tệp đã sửa được giữ.
#[test]
fn a94_07e_the_set_follows_a_renamed_vault_folder() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "a");
    book.chapter("Hai", None, "b");
    book.back_up();
    publish(&book.f, &manual(&book.f.destination, PackageScope::Library));
    let edited = shelf(&book.f).join("Truyện/002-Hai.md");
    fs::write(&edited, "đã sửa").unwrap();

    let moved = book.f._directory.0.join("Chỗ mới");
    fs::rename(&book.f.destination, &moved).unwrap();
    vault_folder_relink(&book.f.vault, &moved, &CodecRegistry::default()).unwrap();
    book.write(chapter.doc, "sau khi chuyển");
    publish(&book.f, &manual(&moved, book.scope()));

    let mut names: Vec<_> = fs::read_dir(moved.join("backup"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| Uuid::parse_str(name).is_err())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["Đọc bằng Markdown - Chỗ mới", "Đọc trước - Chỗ mới.txt"]
    );
    let files = tree(&moved.join("backup/Đọc bằng Markdown - Chỗ mới"));
    assert_eq!(files.len(), 3);
    assert_eq!(files["Truyện/001-Một.md"], "# Một\n\nsau khi chuyển\n");
    assert_eq!(files["Truyện/002-Hai.md"], "đã sửa");
}

// Ca 7e kề bên: tác giả chép cả bộ sang tên riêng thì bản chép không bị đụng, bộ của Lilikan vẫn đúng chỗ.
#[test]
fn a94_07e_a_copy_made_by_the_author_is_left_alone() {
    let book = Book::new("Truyện");
    let chapter = book.chapter("Một", None, "a");
    book.back_up();
    // Tên đứng trước tên của Lilikan khi xếp theo chữ.
    let copy = backups(&book.f).join("A bản chép");
    fs::create_dir_all(copy.join("Truyện")).unwrap();
    for name in [LEDGER, "Truyện/001-Một.md"] {
        fs::copy(shelf(&book.f).join(name), copy.join(name)).unwrap();
    }
    book.write(chapter.doc, "b");
    book.back_up();
    assert_eq!(book.tree()["Truyện/001-Một.md"], "# Một\n\nb\n");
    assert_eq!(tree(&copy)["Truyện/001-Một.md"], "# Một\n\na\n");
    assert_eq!(fs::read_dir(backups(&book.f)).unwrap().count(), 4);

    // Kho đổi tên: bộ đổi theo là bộ của Lilikan, không phải bản chép.
    name_vault(&book.f, "Tên mới");
    book.back_up();
    assert_eq!(
        listed(&backups(&book.f)),
        [
            "A bản chép",
            "Đọc bằng Markdown - Tên mới",
            "Đọc trước - Tên mới.txt"
        ]
    );
    assert_eq!(tree(&copy)["Truyện/001-Một.md"], "# Một\n\na\n");
}
