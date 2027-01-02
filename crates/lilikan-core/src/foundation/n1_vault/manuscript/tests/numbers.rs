//! Phiếu P-G67: số gốc (ca 2), nhiều tệp (ca 1e, 3), cách tách theo chữ đầu dòng (ca 4b, 4c).

use super::{
    layouts::{name, text_file},
    *,
};

const BODY: &str = "Đêm ấy gió về trên bến đò cũ, người lái ngồi im nghe nước vỗ mạn thuyền.";

fn story(heads: &[&str]) -> String {
    let parts = heads.iter().map(|head| format!("{head}\n\n{BODY}\n\n"));
    parts.collect()
}

fn read(heads: &[&str]) -> Split {
    suggested(&text_file("Mùa gió", &story(heads)))
}

// Nghiệm thu P-G67, ca 2: số gốc là chữ, kèm số nguyên khi đọc được; kết quả nêu «41–60».
#[test]
fn remembers_source_numbers() {
    let heads: Vec<String> = (41..=60).map(|number| format!("Chương {number}")).collect();
    let split = read(&heads.iter().map(String::as_str).collect::<Vec<_>>());
    let [numbers] = split.numbers.as_slice() else {
        panic!("{:?}", split.numbers);
    };
    assert_eq!(
        (numbers.volume, numbers.first, numbers.last),
        (None, 41, 60)
    );
    assert!(numbers.repeated.is_empty() && numbers.jumps.is_empty());

    let split = read(&[
        "Chương 0",
        "Chương 12a",
        "Chương 12.5: Lũ",
        "Hồi thứ ba",
        "Chương IV",
    ]);
    let sources: Vec<_> = split
        .chapters
        .iter()
        .map(|chapter| chapter.source_number.clone().unwrap())
        .map(|number| (number.text, number.value))
        .collect();
    let expected = [
        ("0", Some(0)),
        ("12a", None),
        ("12.5", None),
        ("3", Some(3)),
        ("4", Some(4)),
    ];
    assert_eq!(
        sources,
        expected.map(|(text, value)| (text.to_owned(), value))
    );
    // Đề mục không ghi số thì không có số gốc.
    let split = suggested(&read_bytes("# Lũ\n\nMưa.\n\n# Hạn\n\nNắng.", "a.md").unwrap());
    assert!(split.numbers.is_empty());
    assert!(
        split
            .chapters
            .iter()
            .all(|chapter| chapter.source_number.is_none())
    );
}

// Nghiệm thu P-G67, ca 2b: số trùng, số nhảy; thứ tự giữ nguyên, ngoại truyện không kể.
#[test]
fn reports_repeated_and_skipped_numbers() {
    let split = read(&[
        "Chương 1",
        "Chương 2",
        "Ngoại truyện 2: Hội",
        "Chương 2",
        "Chương 4",
    ]);
    let numbers = &split.numbers[0];
    assert_eq!((numbers.first, numbers.last), (1, 4));
    assert_eq!(numbers.repeated, [3]);
    let jump = |chapter, from, to| NumberJump { chapter, from, to };
    assert_eq!(numbers.jumps, [jump(4, 2, 4)]);
    // Số gõ lặp ở xa, rồi đếm tiếp; và số đi lùi.
    let numbers = |heads: &[&str]| read(heads).numbers.remove(0);
    let typo = numbers(&["Chương 1", "Chương 2", "Chương 3", "Chương 1", "Chương 4"]);
    assert_eq!((typo.repeated, typo.jumps), (vec![3], vec![]));
    let joined = numbers(&["Chương 4", "Chương 5 – 6: Lũ", "Chương 5-6", "Chương 7"]);
    assert_eq!((joined.last, joined.jumps), (7, vec![]));
    let back = numbers(&["Chương 3", "Chương 5", "Chương 4"]);
    assert_eq!((back.first, back.last), (3, 5));
    assert_eq!(back.jumps, [jump(1, 3, 5), jump(2, 5, 4)]);
}

// Nghiệm thu P-G35, ca 7c: Chương gộp «1-2» mở đầu, nhảy tới, hay trùng một phần.
#[test]
fn counts_joined_numbers_as_a_range() {
    let jump = |chapter, from, to| NumberJump { chapter, from, to };
    let numbers = |heads: &[&str]| read(heads).numbers.remove(0);
    let opening = numbers(&["Chương 1-2", "Chương 3", "Chương 60"]);
    assert_eq!((opening.first, opening.last), (1, 60));
    assert_eq!(
        (opening.repeated, opening.jumps),
        (vec![], vec![jump(2, 3, 60)])
    );
    let skipped = numbers(&["Chương 2", "Chương 5-6", "Chương 7"]);
    assert_eq!((skipped.first, skipped.last), (2, 7));
    assert_eq!(skipped.jumps, [jump(1, 2, 5)]);
    let repeated = numbers(&["Chương 5-6", "Chương 6", "Chương 7"]);
    assert_eq!((repeated.repeated, repeated.jumps), (vec![1], vec![]));
    let overlapping = numbers(&["Chương 5", "Chương 5-6", "Chương 7", "Chương 6"]);
    assert_eq!(
        (overlapping.repeated, overlapping.jumps),
        (vec![1, 3], vec![])
    );
}

// Nghiệm thu P-G67, ca 2c: Quyển nào cũng đánh từ Chương 1 thì không phải số trùng.
#[test]
fn counts_numbers_in_each_volume() {
    let mut heads = Vec::new();
    for volume in 1..=2 {
        heads.push(format!("Quyển {volume}"));
        heads.extend((1..=30).map(|chapter| format!("Chương {chapter}")));
    }
    let text: String = heads
        .iter()
        .map(|head| match head.starts_with("Quyển") {
            true => format!("{head}\n\n"),
            false => format!("{head}\n\n{BODY}\n\n"),
        })
        .collect();
    let split = suggested(&text_file("a", &text));
    let ranges: Vec<_> = split
        .numbers
        .iter()
        .map(|numbers| (numbers.volume, numbers.first, numbers.last))
        .collect();
    assert_eq!(ranges, [(Some(0), 1, 30), (Some(1), 1, 30)]);
    assert!(
        split
            .numbers
            .iter()
            .all(|numbers| { numbers.repeated.is_empty() && numbers.jumps.is_empty() })
    );
}

fn chapters(range: std::ops::RangeInclusive<usize>) -> String {
    range
        .map(|chapter| format!("Chương {chapter}: {}\n\n{BODY}\n\n", name(chapter)))
        .collect()
}

fn recommended(files: &[Manuscript]) -> Split {
    let suggestion = suggest_split_files(files).unwrap();
    let split = split_files_by(files, suggestion.recommended.clone()).unwrap();
    let count = split
        .chapters
        .iter()
        .filter(|chapter| !chapter.front_matter)
        .count();
    let option = suggestion
        .options
        .iter()
        .find(|option| option.by == suggestion.recommended)
        .unwrap();
    assert_eq!(option.chapters, count, "suggested chapter count");
    split
}

fn places(split: &Split) -> Vec<(usize, Option<usize>)> {
    let chapters = split.chapters.iter();
    chapters
        .map(|chapter| (chapter.file, chapter.volume))
        .collect()
}

// Nghiệm thu P-G67, ca 3: mỗi tệp nhiều Chương là một Quyển, tên lấy từ tên tệp.
#[test]
fn makes_a_volume_of_each_file() {
    let files = [
        text_file("Quyển 2 – Mùa lũ", &chapters(4..=6)),
        text_file("Quyển 1", &chapters(1..=3)),
    ];
    let split = recommended(&files);
    let order = [(1, 0), (1, 0), (1, 0), (0, 1), (0, 1), (0, 1)];
    assert_eq!(
        places(&split),
        order.map(|(file, volume)| (file, Some(volume)))
    );
    let volumes: Vec<_> = split
        .volumes
        .iter()
        .map(|volume| volume.title.as_deref())
        .collect();
    // «Quyển 1» là nhãn số, app tự ghi lại, như dòng «Quyển 1» trong tệp.
    assert_eq!(volumes, [None, Some("Mùa lũ")]);
    assert_eq!(split.chapters[3].title, Some(name(4)));
    assert_eq!(split.numbers.len(), 2);
    // Tệp tự ghi dòng «Quyển» thì theo dòng đó.
    let files = [
        text_file("a1", &format!("Quyển 1: Gió\n\n{}", chapters(1..=2))),
        text_file("a2", &chapters(3..=4)),
    ];
    let split = recommended(&files);
    let volumes: Vec<_> = split
        .volumes
        .iter()
        .map(|volume| volume.title.as_deref())
        .collect();
    assert_eq!(volumes, [Some("Gió"), Some("a2")]);
    // Heading 1 không ghi «Chương N» cũng vậy.
    let headed = |stem: &str| {
        let docx = Docx::new(h1("Lũ") + &p(BODY) + &h1("Hạn") + &p(BODY));
        read_bytes(docx.bytes(), &format!("{stem}.docx")).unwrap()
    };
    let split = recommended(&[headed("Một"), headed("Hai")]);
    assert_eq!((split.volumes.len(), split.chapters.len()), (2, 4));
}

// Nghiệm thu P-G67, ca 3b, 3d: 60 tệp mỗi tệp một Chương, lẫn một tệp nhiều Chương.
#[test]
fn splits_only_files_with_many_chapters() {
    let mut files: Vec<Manuscript> = (1..=60)
        .filter(|chapter| *chapter != 31)
        .map(|chapter| text_file(&format!("c{chapter}"), &chapters(chapter..=chapter)))
        .collect();
    let whole = suggest_split_files(&files).unwrap();
    assert_eq!(whole.recommended, SplitBy::Whole);
    files.push(text_file("c30b", &chapters(30..=31)));
    let split = recommended(&files);
    assert_eq!((split.volumes.len(), split.chapters.len()), (0, 61));
    assert_eq!(split.numbers[0].repeated.len(), 1);
    assert!(split.numbers[0].jumps.is_empty());

    // Lẫn thêm tệp hai Heading 1 không ghi số: vẫn tách bên trong.
    let docx = Docx::new(h1("Lũ") + &p(BODY) + &h1("Hạn") + &p(BODY));
    files.push(read_bytes(docx.bytes(), "c99.docx").unwrap());
    let split = recommended(&files);
    assert_eq!((split.volumes.len(), split.chapters.len()), (0, 63));

    // «Mỗi tệp một Chương» áp cho cả lượt.
    let split = split_files_by(&files, SplitBy::Whole).unwrap();
    assert_eq!(
        (split.volumes.len(), split.chapters.len()),
        (0, files.len())
    );
    assert_eq!(split, split_files(&files).unwrap());
}

// Nghiệm thu P-G67, ca 1d: đếm trên cả lượt nhập, không theo từng tệp.
#[test]
fn counts_titles_across_the_batch() {
    let batch = |total: usize, named: usize| -> Vec<Manuscript> {
        (1..=total)
            .map(|chapter| {
                let line = if chapter <= named {
                    name(chapter)
                } else {
                    BODY.into()
                };
                text_file(
                    &format!("c{chapter}"),
                    &format!("CHƯƠNG {chapter}\n\n{line}\n\n{BODY}"),
                )
            })
            .collect()
    };
    for (total, named, expected) in [(60, 60, 60), (60, 5, 0), (2, 2, 0), (3, 2, 2)] {
        let files = batch(total, named);
        let split = split_files(&files).unwrap();
        let found = titles(&split).into_iter().flatten().count();
        assert_eq!(found, expected, "{named} of {total}");
        assert_eq!(split.chapters[0].source_number.as_ref().unwrap().text, "1");
    }
}

// Nghiệm thu P-G67, ca 1e: tệp Lilikan xuất, Chương chưa tên, câu đầu ngắn hay đề mục nhỏ.
#[test]
fn reads_exported_files_back_unnamed() {
    for opening in ["Sài Gòn, tháng Chạp", "## Sáng"] {
        for prefix in ["", "NT-"] {
            let files: Vec<_> = (1..=60)
                .map(|chapter| {
                    let text = format!("# Chương {chapter}\n\n{opening}\n\n{BODY}\n");
                    let name = format!("{prefix}{chapter:03}-Chương {chapter}.md");
                    read_bytes(text, &name).unwrap()
                })
                .collect();
            let split = recommended(&files);
            assert_eq!(titles(&split), [None; 60]);
            let first = &split.chapters[0];
            assert_eq!(lines(&files[first.file], first), [opening, BODY]);
        }
    }
    for (stem, exported) in [
        ("001-Bến", true),
        ("1234-Bến", true),
        ("NT-001-Hội", true),
        ("KS-Tựa", true),
        ("LT-Cũ", true),
        ("01-Bến", false),
        ("001 Bến", false),
        ("Chương 001-Bến", false),
    ] {
        assert_eq!(
            crate::foundation::n1_vault::export::read_prefix(stem).is_some(),
            exported,
            "{stem}"
        );
    }
}

fn prefixed(manuscript: &Manuscript, prefix: &str) -> Vec<(Option<String>, Option<String>)> {
    let by = SplitBy::LinePrefix(prefix.into());
    let split = split(manuscript, by.clone()).unwrap();
    if !split.chapters.is_empty() {
        assert_covers_every_block(manuscript, by);
    }
    split
        .chapters
        .into_iter()
        .filter(|chapter| !chapter.front_matter)
        .map(|chapter| {
            (
                chapter.source_number.map(|number| number.text),
                chapter.title,
            )
        })
        .collect()
}

// Nghiệm thu P-G67, ca 4b: chữ đầu dòng do tác giả gõ, số đại diện cho mọi số.
#[test]
fn splits_on_a_typed_prefix() {
    let long = format!("1. {}", "a".repeat(200));
    for (prefix, line, expected) in [
        ("Phần", "Phần 2: Lũ", Some((Some("2"), Some("Lũ")))),
        ("Phần", "Phần thứ nhất", Some((Some("1"), None))),
        ("Phần", "Phần", Some((None, None))),
        (
            "Phần",
            "Phần 5 người khách",
            Some((None, Some("5 người khách"))),
        ),
        ("Phần", "PHẦN 1", None),
        ("#", "# Lũ", Some((None, Some("Lũ")))),
        ("#", "#12 Lũ", Some((Some("12"), Some("Lũ")))),
        ("#", "#", Some((None, None))),
        ("#", "## Sáng", None),
        ("***", "***", Some((None, None))),
        ("1.", "60. Lũ", Some((Some("60"), Some("Lũ")))),
        (" 1. ", "007. Lũ", Some((Some("7"), Some("Lũ")))),
        ("1.", "12a. Lũ", Some((Some("12a"), Some("Lũ")))),
        ("1.", "12.5. Lũ", Some((Some("12.5"), Some("Lũ")))),
        ("1.", "2.", Some((Some("2"), None))),
        ("1.", "1.5 triệu đồng", None),
        ("1.", &long, None),
        ("1", "1st", None),
        (
            "Quyển 1 hồi 1",
            "Quyển 2 hồi 14: Lũ",
            Some((Some("14"), Some("Lũ"))),
        ),
    ] {
        let owned = expected.map(|(number, title): (Option<&str>, Option<&str>)| {
            (number.map(str::to_owned), title.map(str::to_owned))
        });
        let typed = text_file("a", &format!("{BODY}\n\n{line}\n\n{BODY}\n"));
        assert_eq!(
            prefixed(&typed, prefix),
            Vec::from_iter(owned),
            "{prefix} {line}"
        );
    }
    // Danh sách Word tự đánh số và đề mục `.md` cũng là dòng bắt đầu bằng chữ đó.
    let markdown = read_bytes("# Lũ\n\n## Sáng\n\nMưa.\n\n# Hạn\n\nNắng.\n", "a.md").unwrap();
    let names = |found: Vec<(Option<String>, Option<String>)>| -> Vec<_> {
        found.into_iter().filter_map(|(_, title)| title).collect()
    };
    assert_eq!(names(prefixed(&markdown, "#")), ["Lũ", "Hạn"]);
    assert_eq!(names(prefixed(&markdown, "##")), ["Sáng"]);
    // Mục lục gõ tay ở đầu tệp không tính.
    let text = format!("1. Lũ\n2. Hạn\n\n1. Lũ\n\n{BODY}\n\n2. Hạn\n\n{BODY}\n");
    let contents = text_file("a", &text);
    assert_eq!(names(prefixed(&contents, "1.")), ["Lũ", "Hạn"]);
}

// Ca kề bên của ca 4b: dòng «Quyển» vẫn là Quyển, trừ khi chính nó bắt đầu bằng chữ đã gõ.
#[test]
fn keeps_volume_lines_with_a_typed_prefix() {
    let text = format!(
        "Quyển 1: Gió\n\n1. Lũ\n\n{BODY}\n\nQuyển 2: Nước\n\n1. Hạn\n\n{BODY}\n\nPhần 3: Chợ\n\n{BODY}\n"
    );
    let manuscript = text_file("a", &text);
    let split = split(&manuscript, SplitBy::LinePrefix("1.".into())).unwrap();
    assert_eq!(split.volumes.len(), 3);
    assert!(
        split
            .numbers
            .iter()
            .all(|numbers| numbers.repeated.is_empty())
    );
    let found = prefixed(&manuscript, "Phần");
    assert_eq!(found, [(Some("3".into()), Some("Chợ".into()))]);
}

// Nghiệm thu P-G67, ca 4b: ô chữ trống báo lỗi; không dòng nào khớp thì không có Chương nào.
#[test]
fn says_when_the_prefix_finds_nothing() {
    let file = || text_file("a", &chapters(1..=2));
    for blank in ["", " \t"] {
        for error in [
            split(&file(), SplitBy::LinePrefix(blank.into())).unwrap_err(),
            split_files_by(&[file(), file()], SplitBy::LinePrefix(blank.into())).unwrap_err(),
        ] {
            assert_eq!(error.code, "input.invalid");
            let field = &error.fields.unwrap()[0];
            assert_eq!(
                (field.field.as_str(), field.reason_key.as_str()),
                ("prefix", "required")
            );
        }
    }
    let none = SplitBy::LinePrefix("Phần".into());
    assert!(split(&file(), none.clone()).unwrap().chapters.is_empty());
    let files = [file(), file()];
    assert!(split_files_by(&files, none).unwrap().chapters.is_empty());
    // Lượt có tệp khớp: tệp không khớp vẫn là một Chương, tệp một dòng khớp lấy tên ở dòng đó.
    // Không có dòng tên thì lấy tên tệp (P-G35).
    let files = [
        text_file("a1", &format!("1. Lũ\n\n{BODY}\n\n2. Hạn\n\n{BODY}\n")),
        text_file("a2", &format!("3. Gió\n\n{BODY}\n")),
        text_file("a3", BODY),
    ];
    let split = split_files_by(&files, SplitBy::LinePrefix("1.".into())).unwrap();
    assert_eq!(
        titles(&split),
        [Some("Lũ"), Some("Hạn"), Some("Gió"), Some("a3")]
    );
    assert_eq!(split.volumes.len(), 0);
}

// Nghiệm thu P-G67, ca 4c: 60 dòng «1. Bến Gió».
#[test]
fn splits_sixty_numbered_lines() {
    let heads: Vec<String> = (1..=60)
        .map(|chapter| format!("{chapter}. {}", name(chapter)))
        .collect();
    let heads: Vec<&str> = heads.iter().map(String::as_str).collect();
    let word: String = heads.iter().map(|head| p(head) + &p(BODY)).collect();
    for manuscript in [
        text_file("a", &story(&heads)),
        read_bytes(story(&heads), "a.md").unwrap(),
        Docx::new(word).read().unwrap(),
    ] {
        let found = prefixed(&manuscript, "1.");
        assert_eq!(found.len(), 60);
        assert_eq!(found[59], (Some("60".into()), Some(name(60))));
        let split = split(&manuscript, SplitBy::LinePrefix("1.".into())).unwrap();
        assert_eq!((split.numbers[0].first, split.numbers[0].last), (1, 60));
        assert_eq!(lines(&manuscript, &split.chapters[59]), [BODY]);
    }
}

// Bất biến 1: tên Quyển còn chữ bị cắt ở cuối một tệp không lẫn sang Chương của tệp sau.
#[test]
fn keeps_each_file_to_itself() {
    let long = format!("Quyển 9: {}", "gió ".repeat(45).trim());
    let files = [
        text_file("a1", &format!("{}{long}\n", chapters(1..=2))),
        text_file("a2", &chapters(3..=4)),
    ];
    let split = recommended(&files);
    assert_eq!(split.volumes.len(), 2);
    let files_of: Vec<_> = split.chapters.iter().map(|chapter| chapter.file).collect();
    assert_eq!(files_of, [0, 0, 1, 1]);
    for chapter in &split.chapters {
        content(&files[chapter.file], chapter);
    }
}
