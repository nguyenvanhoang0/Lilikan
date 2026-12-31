//! Phiếu P-G67: các kiểu trình bày tên Chương trong một tệp (ca 1, 3c, 4, 5).

use super::*;

const BODY: &str = "Đêm ấy gió về trên bến đò cũ, người lái ngồi im nghe nước vỗ mạn thuyền.";

fn centered(text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>{text}</w:t></w:r></w:p>"#
    )
}

/// Tên khác nhau cho từng Chương, không có số để không lẫn với nhãn.
pub(super) fn name(chapter: usize) -> String {
    const NAMES: [&str; 6] = ["Bến Gió", "Lũ", "Đò đêm", "Chợ nổi", "Mùa nước", "Khói bếp"];
    format!("{} thứ {chapter}", NAMES[chapter % NAMES.len()])
}

pub(super) fn text_file(name: &str, text: &str) -> Manuscript {
    read_bytes(text, &format!("{name}.txt")).unwrap()
}

fn docx(chapters: usize, chapter: impl Fn(usize) -> String) -> Manuscript {
    let body: String = (1..=chapters).map(chapter).collect();
    Docx::new(body).read().unwrap()
}

// Mọi Chương có tên riêng, thân chỉ còn đúng một đoạn, không mất chữ nào ngoài nhãn số.
fn assert_named(manuscript: &Manuscript, chapters: usize) {
    let split = suggested(manuscript);
    assert_eq!(split.chapters.len(), chapters);
    for (index, chapter) in split.chapters.iter().enumerate() {
        assert_eq!(chapter.title, Some(name(index + 1)));
        assert_eq!(lines(manuscript, chapter), [BODY]);
        assert_eq!(chapter.first_line, BODY);
    }
    assert_eq!(split.report.count(Loss::NumberLabel), chapters as u64);
}

// Nghiệm thu P-G67, ca 1: tên ở dòng dưới, gõ tay căn giữa in đậm, Heading 1 rồi Heading 2, `.txt`.
#[test]
fn takes_the_title_from_the_line_below() {
    assert_named(
        &docx(60, |chapter| {
            centered(&format!("CHƯƠNG {chapter}")) + &p("") + &centered(&name(chapter)) + &p(BODY)
        }),
        60,
    );
    assert_named(
        &docx(60, |chapter| {
            h1(&format!("CHƯƠNG {chapter}")) + &styled("u2", &name(chapter)) + &p(BODY)
        }),
        60,
    );
    // Heading 1 là nhãn, tên là đoạn thường; và nhãn gõ tay, tên là Heading 1.
    assert_named(
        &docx(60, |chapter| {
            h1(&format!("Chương {chapter}")) + &centered(&name(chapter)) + &p(BODY)
        }),
        60,
    );
    assert_named(
        &docx(60, |chapter| {
            p(&format!("Chương {chapter}")) + &h1(&name(chapter)) + &p(BODY)
        }),
        60,
    );
    for gap in ["\n", "\n\n"] {
        let text: String = (1..=60)
            .map(|chapter| format!("CHƯƠNG {chapter}{gap}{}\n\n{BODY}\n\n", name(chapter)))
            .collect();
        assert_named(&text_file("Mùa gió", &text), 60);
    }
    let text: String = (1..=60)
        .map(|chapter| format!("# Chương {chapter}\n\n## {}\n\n{BODY}\n\n", name(chapter)))
        .collect();
    assert_named(&read_bytes(text, "Mùa gió.md").unwrap(), 60);
}

// Nghiệm thu P-G67, ca 1b: nhãn và tên cùng là Heading 1 vẫn là một Chương.
#[test]
fn joins_two_headings_of_the_same_level() {
    let two = |chapter| h1(&format!("Chương {chapter}")) + &h1(&name(chapter)) + &p(BODY);
    assert_named(&docx(60, two), 60);
    // Đề mục thì áp ngay, không cần nhiều Chương cùng dạng.
    assert_named(&docx(1, two), 1);
    // Chương chưa viết gì không nuốt Chương sau.
    let manuscript = docx(3, |chapter| h1(&format!("Chương {chapter}")));
    assert_eq!(titles(&suggested(&manuscript)), [None, None, None]);
}

// Bất biến 2, 3: Heading 2 là các đoạn trong Chương thì ở lại trong bài.
#[test]
fn keeps_section_headings_in_the_text() {
    let manuscript = docx(3, |chapter| {
        h1(&format!("Chương {chapter}"))
            + &styled("u2", "Sáng")
            + &p("Mưa.")
            + &styled("u2", "Chiều")
            + &p("Tạnh.")
    });
    let split = suggested(&manuscript);
    assert_eq!(titles(&split), [None, None, None]);
    assert_eq!(
        lines(&manuscript, &split.chapters[0]),
        ["## Sáng", "Mưa.", "## Chiều", "Tạnh."]
    );
}

fn typed(chapters: usize, line: impl Fn(usize) -> Option<String>) -> Manuscript {
    let text: String = (1..=chapters)
        .map(|chapter| match line(chapter) {
            Some(line) => format!("Chương {chapter}\n\n{line}\n\n{BODY}\n\n"),
            None => format!("Chương {chapter}\n\n{BODY}\n\n"),
        })
        .collect();
    text_file("Mùa gió", &text)
}

// Nghiệm thu P-G67, ca 1c: câu mở đầu của bài không thành tên, dù Chương nào cũng có.
#[test]
fn keeps_opening_sentences_in_the_text() {
    let long = "Đêm ấy gió về ".repeat(20);
    for line in [
        "Hạnh dừng lại.",
        "Mưa!",
        "Ai đó?",
        "Rồi…",
        "Má dặn:",
        "Trời mưa (rất to)",
        "Má gọi «Hạnh»",
        "– Ai đó",
        "- Ai đó",
        "«Ai đó",
        "“Ai đó",
        "(Bến Gió",
        long.trim(),
    ] {
        let manuscript = typed(4, |_| Some(line.into()));
        let split = suggested(&manuscript);
        assert_eq!(titles(&split), [None; 4], "{line}");
        assert_eq!(lines(&manuscript, &split.chapters[0]), [line, BODY]);
    }
}

// Nghiệm thu P-G67, ca 1d: dòng ngắn chỉ là tên khi quá nửa của ít nhất ba Chương có nó.
#[test]
fn needs_most_chapters_to_agree() {
    for (chapters, named, accepted) in [
        (60, 5, false),
        (60, 30, false),
        (60, 31, true),
        (3, 2, true),
        (3, 1, false),
        (2, 2, false),
    ] {
        let manuscript = typed(chapters, |chapter| {
            (chapter <= named).then(|| name(chapter))
        });
        let split = suggested(&manuscript);
        assert_eq!(split.chapters.len(), chapters);
        let found = titles(&split).into_iter().flatten().count();
        let expected = if accepted { named } else { 0 };
        assert_eq!(found, expected, "{named} of {chapters}");
        let kept = lines(&manuscript, &split.chapters[0]);
        assert_eq!(kept.len(), if accepted { 1 } else { 2 });
    }
    // Khác cách trình bày với số đông thì là câu của bài.
    let manuscript = docx(5, |chapter| {
        let line = if chapter == 5 {
            p("Sài Gòn, tháng Chạp")
        } else {
            centered(&name(chapter))
        };
        centered(&format!("Chương {chapter}")) + &line + &p(BODY)
    });
    let split = suggested(&manuscript);
    assert_eq!(split.chapters[3].title, Some(name(4)));
    assert_eq!(split.chapters[4].title, None);
    assert_eq!(
        lines(&manuscript, &split.chapters[4]),
        ["Sài Gòn, tháng Chạp", BODY]
    );
}

// Nghiệm thu P-G67, ca 3c: Heading 2 trong một Chương không thành Chương.
#[test]
fn one_heading_is_one_chapter() {
    let manuscript = Docx::new(
        h1("Bến Gió") + &p(BODY) + &styled("u2", "Sáng") + &p("Mưa.") + &styled("u2", "Chiều"),
    )
    .read()
    .unwrap();
    let split = suggested(&manuscript);
    assert_eq!(titles(&split), [Some("Bến Gió")]);
    assert_eq!(
        lines(&manuscript, &split.chapters[0]),
        [BODY, "## Sáng", "Mưa.", "## Chiều"]
    );
}

// Nghiệm thu P-G67, ca 4: «Chap 1», «Chap.1», «[Chương 1]» như «Chương 1».
#[test]
fn reads_other_chapter_labels() {
    for (label, title) in [
        ("Chap 1: Lũ", Some("Lũ")),
        ("Chap.1 Lũ", Some("Lũ")),
        ("Chap. 1 – Lũ", Some("Lũ")),
        ("CHAP 1", None),
        ("[Chương 1] Lũ", Some("Lũ")),
        ("[Chương 1]: Lũ", Some("Lũ")),
        ("[Chương 1: Lũ]", Some("Lũ")),
        ("[Chap 1]", None),
    ] {
        let next = label.replace('1', "2");
        let typed = Docx::new(p(label) + &p(BODY) + &p(&next) + &p(BODY));
        let headed = Docx::new(h1(label) + &p(BODY) + &h1(&next) + &p(BODY));
        for docx in [typed, headed] {
            let manuscript = docx.read().unwrap();
            let split = suggested(&manuscript);
            assert_eq!(titles(&split), [title, title], "{label}");
            assert_eq!(lines(&manuscript, &split.chapters[1]), [BODY], "{label}");
        }
        let markdown = read_bytes(format!("{label}\n\n{BODY}\n"), "a.md").unwrap();
        let split = split(&markdown, SplitBy::ChapterLine).unwrap();
        assert_eq!(titles(&split), [title], "{label}");
    }
    for text in [
        "[Chương 5] của đời anh bắt đầu từ bến đò.",
        "[Chương 5] Anh gấp sách lại. Trời đã tối.",
        "[Chương trình] tối nay",
        "[[Chương 1]]",
        "Chap chờn 5",
    ] {
        let manuscript = Docx::new(p(text) + &p(BODY)).read().unwrap();
        assert_eq!(
            suggest_split(&manuscript).unwrap().recommended,
            SplitBy::Whole,
            "{text}"
        );
    }
}

// Nghiệm thu P-G67, ca 5: «Mở đầu», «Vĩ thanh» là Chương không số khi tệp có «Chương N».
#[test]
fn splits_unnumbered_chapters() {
    let story = |parts: &[&str]| -> String {
        let parts = parts.iter().map(|part| format!("{part}\n\n{BODY}\n\n"));
        parts.collect()
    };
    let parts = [
        "MỞ ĐẦU",
        "Tiền truyện",
        "Chương 1",
        "Chương 2: Lũ",
        "Kết",
        "Vĩ thanh",
    ];
    let expected = [
        (Some("MỞ ĐẦU"), true),
        (Some("Tiền truyện"), true),
        (None, false),
        (Some("Lũ"), false),
        (Some("Kết"), true),
        (Some("Vĩ thanh"), true),
    ];
    let flags = |split: &Split| -> Vec<_> {
        let chapters = split.chapters.iter();
        chapters
            .map(|chapter| (chapter.title.clone(), chapter.unnumbered))
            .collect()
    };
    let owned = expected.map(|(title, flag)| (title.map(str::to_owned), flag));
    let manuscript = text_file("a", &story(&parts));
    let split = suggested(&manuscript);
    assert_eq!(flags(&split), owned);
    assert_eq!(lines(&manuscript, &split.chapters[4]), [BODY]);
    assert_eq!(
        split.chapters[2].source_number.as_ref().unwrap().value,
        Some(1)
    );
    // Chương là Heading 1; «Mở đầu», «Vĩ thanh» cũng là Heading 1, hoặc gõ bằng đoạn thường.
    for special in [h1 as fn(&str) -> String, p] {
        let body: String = parts
            .iter()
            .zip(expected)
            .map(|(part, (_, unnumbered))| {
                (if unnumbered { special(part) } else { h1(part) }) + &p(BODY)
            })
            .collect();
        let manuscript = Docx::new(body).read().unwrap();
        assert_eq!(flags(&suggested(&manuscript)), owned);
    }
    // Không có «Chương N» nào thì không tách.
    let manuscript = text_file("a", &story(&["Mở đầu", "Kết"]));
    assert_eq!(
        suggest_split(&manuscript).unwrap().recommended,
        SplitBy::Whole
    );
    assert_eq!(whole(&manuscript), ["Mở đầu", BODY, "Kết", BODY]);
}

// P-G67, bất biến 2 và 3 (duyệt vòng 1): Chương là Heading 1, dòng «Phần 1» trong bài không cắt
// đôi Chương, kể cả khi tệp còn có «Vĩ thanh» gõ bằng đoạn thường.
#[test]
fn keeps_part_lines_inside_heading_chapters() {
    let story = |inside: &[String], ending: &str| -> Manuscript {
        let inside: String = inside.iter().map(|line| line.clone() + &p(BODY)).collect();
        let body = h1("Chương 1: Lũ")
            + &p(BODY)
            + &h1("Chương 2: Hạn")
            + &inside
            + &h1("Chương 3: Gió")
            + &p(BODY)
            + ending;
        Docx::new(body).read().unwrap()
    };
    let typed = |lines: &[&str]| -> Vec<String> { lines.iter().map(|line| p(line)).collect() };
    let ending = p("Vĩ thanh") + &p(BODY);
    let cases = [
        (vec!["Phần 1", "Phần 2"], typed(&["Phần 1", "Phần 2"]), ""),
        (vec!["Phần hai"], typed(&["Phần hai"]), ""),
        (vec!["Tập 5"], typed(&["Tập 5"]), ""),
        (vec!["Quyển 2"], typed(&["Quyển 2"]), ""),
        (vec!["## Phần 1"], vec![styled("u2", "Phần 1")], ""),
        (vec!["Phần 1"], typed(&["Phần 1"]), ending.as_str()),
    ];
    // Nhiều tệp: mỗi tệp chọn như khi đứng một mình.
    let files = [0, 1].map(|_| story(&typed(&["Phần 1"]), ""));
    let mut wrong: Vec<_> = cases
        .iter()
        .map(|(parts, inside, ending)| (parts.clone(), suggest_split(&story(inside, ending))))
        .chain([(vec!["two files"], suggest_split_files(&files))])
        .map(|(case, suggestion)| (case, suggestion.unwrap().recommended))
        .collect();
    wrong.retain(|(_, by)| *by != SplitBy::Heading(1));
    assert!(wrong.is_empty(), "{wrong:?}");
    for (parts, inside, ending) in cases {
        let manuscript = story(&inside, ending);
        let split = suggested(&manuscript);
        assert!(split.volumes.is_empty(), "{parts:?}");
        assert_eq!(titles(&split), [Some("Lũ"), Some("Hạn"), Some("Gió")]);
        let expected: Vec<_> = parts.iter().flat_map(|part| [*part, BODY]).collect();
        assert_eq!(lines(&manuscript, &split.chapters[1]), expected);
        let last = lines(&manuscript, &split.chapters[2]);
        let kept: &[&str] = if ending.is_empty() {
            &[BODY]
        } else {
            &[BODY, "Vĩ thanh", BODY]
        };
        assert_eq!(last, kept);
    }
}

// Nghiệm thu P-G67, ca 5b: câu kể bắt đầu bằng «Kết» và mục lục gõ tay ở đầu tệp.
#[test]
fn ignores_prose_and_typed_contents() {
    let text = format!(
        "Mở đầu\nChương 1\nChương 2\nVĩ thanh\n\nMở đầu\n\n{BODY}\n\nChương 1\n\nKết thúc.\n\n{BODY}\n\nChương 2\n\n{BODY}\n\nVĩ thanh\n\n{BODY}\n"
    );
    let manuscript = text_file("a", &text);
    let split = split(&manuscript, SplitBy::ChapterLine).unwrap();
    let chapters: Vec<_> = split
        .chapters
        .iter()
        .filter(|chapter| !chapter.front_matter)
        .collect();
    assert_eq!(chapters.len(), 4);
    assert_eq!(lines(&manuscript, chapters[1]), ["Kết thúc.", BODY]);
    assert_eq!(chapters[3].title.as_deref(), Some("Vĩ thanh"));
}

// Tên ở dòng dưới là «Mở đầu»: là tên khi các Chương khác cũng có tên ở đó, không thì là Chương riêng.
#[test]
fn reads_mo_dau_as_a_title_only_by_majority() {
    let manuscript = typed(4, |chapter| {
        Some(if chapter == 1 {
            "Mở đầu".into()
        } else {
            name(chapter)
        })
    });
    let split = suggested(&manuscript);
    assert_eq!(split.chapters.len(), 4);
    assert_eq!(split.chapters[0].title.as_deref(), Some("Mở đầu"));
    assert!(!split.chapters[0].unnumbered);

    let body = h1("Chương 1") + &p(BODY) + &h1("Chương 2") + &h1("Vĩ thanh") + &p(BODY);
    let split = suggested(&Docx::new(body).read().unwrap());
    assert_eq!(titles(&split), [None, None, Some("Vĩ thanh")]);
}
