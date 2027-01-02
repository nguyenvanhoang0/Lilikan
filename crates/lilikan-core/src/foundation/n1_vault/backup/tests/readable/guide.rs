//! Bảng ca Phần 2: tệp «Đọc trước».

use super::*;

fn with_offset<'a>(f: &'a Fixture, scope: PackageScope) -> BackupRequest<'a> {
    BackupRequest {
        tz_offset_min: 420,
        ..manual(&f.destination, scope)
    }
}

// Phần 2 ca 1, 2: mỗi mục một dòng với giờ theo lịch máy và đường dẫn tới bản mới nhất; đổi tên thì theo.
#[test]
fn a94_p2_01_one_line_for_each_backed_up_item() {
    let book = Book::new("Mùa gió chướng");
    book.chapter("Một", None, "chữ bí mật");
    let draft = standalone(&book.f, "", "nháp bí mật");
    // 14:04 UTC ngày 29/12/2026 là 21:04 ở Việt Nam.
    book.f.clock.set_utc_ms(1_798_553_040_000);
    let story = publish(&book.f, &with_offset(&book.f, book.scope()));
    let text = guide(&book.f);
    assert!(text.contains("tạo kho mới, rồi dùng «Nhập gói»"), "{text}");
    let draft_scope = PackageScope::LibraryItem(draft.doc_id.0);
    publish(&book.f, &with_offset(&book.f, draft_scope));
    publish(&book.f, &with_offset(&book.f, PackageScope::Library));

    let text = guide(&book.f);
    let line = |name: &str| {
        text.lines()
            .find(|line| line.starts_with(name))
            .unwrap_or_else(|| panic!("{name}: {text}"))
            .to_owned()
    };
    for name in ["Cả Thư viện", "Mùa gió chướng", "Bản thảo: Chưa đặt tên"] {
        assert!(
            line(&format!(
                "{name} · bản lúc 21:04 ngày 29/12/2026 · thư mục "
            ))
            .len()
                > 40
        );
    }
    let relative = line("Mùa gió chướng ·");
    let relative = relative.split_once("thư mục ").unwrap().1;
    let path = relative
        .split('\\')
        .fold(backups(&book.f), |path, part| path.join(part));
    // Windows viết cùng một chỗ theo nhiều cách, nên so sau khi phân giải cả hai.
    assert_eq!(
        path.canonicalize().unwrap(),
        story.directory.canonicalize().unwrap()
    );
    assert!(text.contains("«Phục hồi từ bản sao lưu…»"));
    // Bất biến 4: không có chữ của bản thảo.
    assert!(!text.contains("bí mật"));

    rename(&book.f, book.scope(), "Tên mới");
    publish(&book.f, &with_offset(&book.f, book.scope()));
    let text = guide(&book.f);
    assert!(text.contains("Tên mới · bản lúc") && !text.contains("Mùa gió chướng ·"));
}

// Phần 2 ca 3: Notepad trên Windows đọc được; tên có ký tự xuống dòng vẫn là một dòng.
#[test]
fn a94_p2_03_notepad_can_read_it() {
    let title = format!("Bến\r\nGió \u{1F30A} {}", "dài ".repeat(200));
    let book = Book::new(&title);
    book.chapter("Một", None, "a");
    book.back_up();
    let text = guide(&book.f);
    assert!(text.starts_with('\u{feff}'));
    assert_eq!(text.matches('\n').count(), text.matches("\r\n").count());
    let line = text
        .lines()
        .find(|line| line.starts_with("Bến Gió \u{1F30A} dài"))
        .unwrap();
    assert!(line.contains(" · bản lúc "));
}

// Phần 2 ca 4 và 7e: hai kho cùng tên dùng chung nơi lưu, mỗi kho một tệp và một bộ riêng.
#[test]
fn a94_p2_04_two_vaults_with_one_name_stay_apart() {
    let one = Book::new("Của kho một");
    one.chapter("Một", None, "1");
    let two = Book::new("Của kho hai");
    two.chapter("Hai", None, "2");
    let shared = one.f._directory.0.join("Nơi lưu");
    fs::create_dir(&shared).unwrap();
    for _ in 0..2 {
        for book in [&one, &two] {
            publish(&book.f, &manual(&shared, book.scope()));
        }
    }
    let id = support::source(&two.f.vault, PackageScope::Library)
        .unwrap()
        .vault_id
        .to_string();
    let backup = shared.join("backup");
    let mine = fs::read_to_string(backup.join(GUIDE)).unwrap();
    let other = backup.join(format!("Đọc trước - Bộ tệp ({}).txt", &id[..4]));
    let other = fs::read_to_string(other).unwrap();
    assert!(mine.contains("Của kho một ·") && !mine.contains("Của kho hai ·"));
    assert!(other.contains("Của kho hai ·") && !other.contains("Của kho một ·"));
    assert!(other.contains(&format!("{SHELF} ({})", &id[..4])));
    assert_eq!(
        tree(&backup.join(SHELF)).into_keys().collect::<Vec<_>>(),
        ["Của kho một/001-Một.md"]
    );
    assert_eq!(
        tree(&backup.join(format!("{SHELF} ({})", &id[..4])))
            .into_keys()
            .collect::<Vec<_>>(),
        ["Của kho hai/001-Hai.md"]
    );
    // Hai bộ, hai tệp, hai thư mục gói.
    assert_eq!(fs::read_dir(&backup).unwrap().count(), 6);
}

// Phần 2 ca 4, MHT-07: Windows coi hai tên chỉ khác chữ hoa, chữ thường là một, nên đó cũng là trùng tên.
#[test]
fn a94_p2_04_vault_names_that_differ_only_by_case_stay_apart() {
    // Kho hai mang tên đó từ đầu, hoặc đổi sang sau khi đã có bộ riêng.
    for before in [None, Some("Kho hai")] {
        let one = Book::new("Của kho một");
        one.chapter("Một", None, "1");
        let two = Book::new("Của kho hai");
        two.chapter("Hai", None, "2");
        let shared = one.f._directory.0.join("Nơi lưu");
        fs::create_dir(&shared).unwrap();
        if let Some(name) = before {
            name_vault(&two.f, name);
            publish(&two.f, &manual(&shared, two.scope()));
        }
        name_vault(&two.f, "Bộ Tệp");

        let id = support::source(&two.f.vault, PackageScope::Library)
            .unwrap()
            .vault_id
            .to_string();
        let backup = shared.join("backup");
        let others = format!("Đọc bằng Markdown - Bộ Tệp ({})", &id[..4]);
        for _ in 0..3 {
            for book in [&one, &two] {
                publish(&book.f, &manual(&shared, book.scope()));
            }
            let names = listed(&backup);
            let (shelves, guides): (Vec<_>, Vec<_>) = names
                .iter()
                .partition(|name| name.starts_with("Đọc bằng Markdown - "));
            assert_eq!(shelves, [others.as_str(), SHELF], "{before:?}");
            assert_eq!(guides.len(), 2, "{guides:?}");
            assert_eq!(
                tree(&backup.join(SHELF)).into_keys().collect::<Vec<_>>(),
                ["Của kho một/001-Một.md"]
            );
            assert_eq!(
                tree(&backup.join(&others)).into_keys().collect::<Vec<_>>(),
                ["Của kho hai/001-Hai.md"]
            );
            let mine = fs::read_to_string(backup.join(GUIDE)).unwrap();
            assert!(mine.contains("Của kho một ·") && !mine.contains("Của kho hai ·"));
        }
    }
}

// Ca 7e kề bên: tên kho chỉ đổi chữ hoa, chữ thường thì «Đọc trước» cũ vẫn là của Lilikan.
#[test]
fn a94_07e_a_respelled_vault_name_keeps_one_guide() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "a");
    book.back_up();
    name_vault(&book.f, "Bộ Tệp");
    let respelled = backups(&book.f).join("Đọc trước - Bộ Tệp.txt");
    // Trên Windows tên mới đã trỏ tới tệp cũ; hệ tệp phân biệt hoa thường thì chép sang để giống vậy.
    if !respelled.exists() {
        fs::copy(backups(&book.f).join(GUIDE), &respelled).unwrap();
    }
    book.back_up();
    assert_eq!(
        listed(&backups(&book.f)),
        ["Đọc bằng Markdown - Bộ Tệp", "Đọc trước - Bộ Tệp.txt"]
    );
}

// Phần 2 ca 5: tệp trùng tên của tác giả được giữ, kể cả khi đó là tệp của Lilikan đã bị sửa.
#[test]
fn a94_p2_05_a_file_of_the_author_is_kept() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "a");
    fs::create_dir(backups(&book.f)).unwrap();
    let path = backups(&book.f).join(GUIDE);
    fs::write(&path, "của tác giả").unwrap();
    for _ in 0..2 {
        book.back_up();
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "của tác giả");
    let ours: Vec<_> = fs::read_dir(backups(&book.f))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("Đọc trước - Bộ tệp ("))
        .collect();
    assert_eq!(ours.len(), 1);
}

// Phần 2 ca 6: hai lượt của hai Truyện chạy sát nhau, tệp luôn đọc được trọn vẹn.
#[test]
fn a94_p2_06_close_backups_never_leave_half_a_file() {
    let book = Book::new("Truyện A");
    book.chapter("Một", None, "a");
    let other = lib_story_create(&book.f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let other = PackageScope::Story(other.0);
    rename(&book.f, other, "Truyện B");
    book.back_up();
    let path = backups(&book.f).join(GUIDE);
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let reader = scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                let text = fs::read_to_string(&path).unwrap();
                assert!(
                    text.starts_with('\u{feff}') && text.ends_with("\r\n"),
                    "{text}"
                );
            }
        });
        let writers = [book.scope(), other].map(|target| {
            let f = &book.f;
            scope.spawn(move || {
                for _ in 0..3 {
                    publish(f, &manual(&f.destination, target));
                }
            })
        });
        for writer in writers {
            writer.join().unwrap();
        }
        done.store(true, Ordering::Relaxed);
        reader.join().unwrap();
    });
    let text = guide(&book.f);
    assert!(text.contains("Truyện A ·") && text.contains("Truyện B ·"));
}

// Phần 2 Bất biến 2: «Đọc trước» không ghi được thì sao lưu vẫn thành công, và bộ Markdown vẫn có.
#[test]
fn a94_p2_a_guide_that_cannot_be_written_never_fails_the_backup() {
    let book = Book::new("Truyện");
    book.chapter("Một", None, "a");
    let id = support::source(&book.f.vault, PackageScope::Library)
        .unwrap()
        .vault_id
        .to_string();
    // Tên của mọi lần thử đều là thư mục thì không có chỗ nào để ghi.
    let marks = [
        String::new(),
        format!(" ({})", &id[..4]),
        format!(" ({id})"),
    ];
    let numbered = (2..100).map(|copy| format!(" ({id} {copy})"));
    for mark in marks.into_iter().chain(numbered) {
        let taken = backups(&book.f).join(format!("Đọc trước - Bộ tệp{mark}.txt"));
        fs::create_dir_all(taken).unwrap();
    }
    let generation = book.back_up();
    assert!(generation.directory.is_dir());
    assert_eq!(book.names(), ["Truyện/001-Một.md"]);
    for name in listed(&backups(&book.f)) {
        assert!(backups(&book.f).join(&name).is_dir(), "{name}");
    }
}
