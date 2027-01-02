//! Nhiều tệp một lượt (ca 9) và ba tệp Word do LibreOffice xuất.

use super::*;

fn named(name: &str, text: &str) -> Manuscript {
    read_bytes(text, &format!("{name}.md")).unwrap()
}

// Nghiệm thu P-G34, ca 9: mỗi tệp một Chương, xếp theo số ở tên tệp; `NT-`, `KS-`, `LT-` của P-G29.
#[test]
fn orders_files_by_number() {
    let files = [
        named("LT-Bỏ rồi", "# Bỏ rồi\n\nCũ."),
        named("NT-001-Đêm hội đèn", "# Đêm hội đèn\n\nHội."),
        named("KS-Lời tựa", "# Lời tựa\n\nTựa."),
        named("10-Chợ", "# Chợ\n\nChợ."),
        named("2-Bến", "# Bến\n\nBến."),
        named("NT-002-Ngoại truyện 2", "# Ngoại truyện 2\n\nHai."),
        named("Ghi chú", "Không có tên."),
        named("026-Chương 26", "# Chương 26\n\nChưa tên."),
        named("001-Trống", "# \n\nTrống."),
    ];
    let split = split_files(&files).unwrap();
    let order: Vec<_> = split
        .chapters
        .iter()
        .map(|chapter| {
            (
                files[chapter.file].stem.as_str(),
                chapter.title.as_deref(),
                chapter.kind,
                chapter.unselected,
            )
        })
        .collect();
    use ChapterKind::{Main, Side};
    assert_eq!(
        order,
        [
            ("001-Trống", None, Main, false),
            ("2-Bến", Some("Bến"), Main, false),
            ("10-Chợ", Some("Chợ"), Main, false),
            ("026-Chương 26", None, Main, false),
            ("Ghi chú", Some("Ghi chú"), Main, false),
            ("KS-Lời tựa", Some("Lời tựa"), Main, false),
            ("NT-001-Đêm hội đèn", Some("Đêm hội đèn"), Side, false),
            ("NT-002-Ngoại truyện 2", None, Side, false),
            ("LT-Bỏ rồi", Some("Bỏ rồi"), Main, true),
        ]
    );
    assert_eq!(split.report.count(Loss::Unselected), 1);
    assert_eq!(
        all_text(&files, &split),
        squeezed(
            "Trống. Bến Bến. Chợ Chợ. Chưa tên. Ghi chú Không có tên. Lời tựa Tựa. Đêm hội đèn Hội. Hai. Bỏ rồi Cũ."
        )
    );
}

// Nghiệm thu P-G35, ca 5b: tệp không có dòng tên thì tên đề sẵn từ tên tệp.
#[test]
fn names_untitled_files_after_the_file() {
    use ChapterKind::{Main, Side};
    for (stem, title, kind) in [
        ("12 - Bến sớm", Some("Bến sớm"), Main),
        ("03. Bến sớm", Some("Bến sớm"), Main),
        ("03_Bến_sớm", Some("Bến_sớm"), Main),
        ("3 ngày mưa", Some("3 ngày mưa"), Main),
        ("12 - 3 ngày mưa", Some("3 ngày mưa"), Main),
        ("1.5 triệu", Some("1.5 triệu"), Main),
        ("Chương 7 - Bến sớm", Some("Bến sớm"), Main),
        ("Chương 7_ Bến_sớm", Some("Bến_sớm"), Main),
        ("Chương 7", None, Main),
        ("012", None, Main),
        ("12 -", None, Main),
        ("001-3 ngày mưa", Some("3 ngày mưa"), Main),
        ("NT-002-Hội đèn", Some("Hội đèn"), Side),
        ("Ngoại truyện 2 - Hội đèn", Some("Hội đèn"), Side),
        ("Be\u{302}\u{301}n", Some("Bến"), Main),
    ] {
        let files = [named(stem, "Mưa."), named("zz", "# Đề mục\n\nNắng.")];
        let split = split_files(&files).unwrap();
        let chapter = split.chapters.iter().find(|chapter| chapter.file == 0);
        let chapter = chapter.unwrap();
        assert_eq!(
            (chapter.title.as_deref(), chapter.kind),
            (title, kind),
            "{stem}"
        );
        let other = split.chapters.iter().find(|chapter| chapter.file == 1);
        assert_eq!(other.unwrap().title.as_deref(), Some("Đề mục"));
    }
    // Một tệp thì tên tệp là tên Truyện, không phải tên Chương.
    let split = split_files(&[named("12 - Bến sớm", "Mưa.")]).unwrap();
    assert_eq!(split.chapters[0].title, None);
}

// Báo cáo vòng 1 của #1797: tên tệp «Mở đầu», «Vĩ thanh» là Chương không số như đề mục cùng tên
// trong tệp. Tệp Lilikan xuất có số thì giữ loại của dấu, nhập lại không đổi số Chương.
#[test]
fn files_named_as_unnumbered_chapters_take_no_number() {
    use ChapterKind::{Main, Side};
    for (stem, kind, unnumbered) in [
        ("Mở đầu", Main, true),
        ("00 - Mở đầu", Main, true),
        ("99. VĨ THANH", Main, true),
        ("KS-Kết", Main, true),
        ("001-Mở đầu", Main, false),
        ("NT-001-Mở đầu", Side, false),
        ("Chương 1 - Mở đầu", Main, false),
        ("Mở đầu câu chuyện", Main, false),
    ] {
        let files = [named(stem, "Mưa."), named("Chương 1 - Một", "Nắng.")];
        let split = split_files(&files).unwrap();
        let chapter = split.chapters.iter().find(|chapter| chapter.file == 0);
        let chapter = chapter.unwrap();
        assert_eq!(
            (chapter.kind, chapter.unnumbered),
            (kind, unnumbered),
            "{stem}"
        );
    }
}

// Nghiệm thu P-F66, ca 3b: trong mười hai tệp, «Mở đầu» đứng đầu, «Vĩ thanh» đứng cuối, cả hai không
// số, nên Chương 1 vẫn là Chương 1. Tên chỉ khớp một phần thì đứng sau tệp có số như tệp thường.
#[test]
fn opening_and_closing_files_frame_the_numbered_ones() {
    let mut files: Vec<_> = ["Vĩ thanh", "Kết bạn", "Mở đầu"]
        .map(|stem| named(stem, "Mưa."))
        .into();
    files.extend(
        (1..=9)
            .rev()
            .map(|number| named(&format!("Chương {number}"), "Nắng.")),
    );
    let split = split_files(&files).unwrap();
    let shown: Vec<_> = split
        .chapters
        .iter()
        .map(|chapter| {
            let stem = files[chapter.file].stem.as_str();
            (stem, chapter.title.as_deref(), chapter.unnumbered)
        })
        .collect();
    assert_eq!(shown[0], ("Mở đầu", Some("Mở đầu"), true));
    assert_eq!(shown[1], ("Chương 1", None, false));
    assert_eq!(shown[9], ("Chương 9", None, false));
    assert_eq!(shown[10], ("Kết bạn", Some("Kết bạn"), false));
    assert_eq!(shown[11], ("Vĩ thanh", Some("Vĩ thanh"), true));
}

// Nghiệm thu P-F66, ca 3d: nhập lại thư mục do Lilikan xuất. `KS-` chọn sẵn, không số, đứng theo tên;
// chỉ `LT-` bỏ chọn sẵn. Một tệp `KS-` đứng riêng cũng không số.
#[test]
fn exported_unnumbered_chapters_return_to_their_place() {
    let files = [
        named("LT-Bỏ rồi", "# Bỏ rồi\n\nCũ."),
        named("KS-Vĩ thanh", "# Vĩ thanh\n\nHết."),
        named("KS-Thư số 3", "# Thư số 3\n\nThư."),
        named("KS-Mở đầu", "# Mở đầu\n\nTối."),
        named("002-Hai", "# Chương 2: Hai\n\nHai."),
        named("001-Một", "# Chương 1: Một\n\nMột."),
    ];
    let split = split_files(&files).unwrap();
    let shown: Vec<_> = split
        .chapters
        .iter()
        .map(|chapter| {
            let title = chapter.title.as_deref().unwrap_or_default();
            (title, chapter.unnumbered, chapter.unselected)
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Mở đầu", true, false),
            ("Một", false, false),
            ("Hai", false, false),
            ("Thư số 3", true, false),
            ("Vĩ thanh", true, false),
            ("Bỏ rồi", false, true),
        ]
    );
    let alone = split_files(&files[2..3]).unwrap();
    assert!(alone.chapters[0].unnumbered);
}

// Nghiệm thu P-F66, ca 3e: tên tệp `KS-` không nói vị trí thì Chương đứng sau các tệp có số và được đánh
// dấu, để màn nói vì sao. Tên có chỗ trong danh sách, hay lượt không có tệp nào mang số, thì không.
#[test]
fn marks_exported_chapters_whose_place_is_unknown() {
    let middle = || named("KS-Khúc giữa", "# Khúc giữa\n\nGiữa.");
    let unplaced = |files: &[Manuscript]| -> Vec<String> {
        let split = split_files(files).unwrap();
        let marked = split.chapters.iter().filter(|chapter| chapter.unplaced);
        marked
            .map(|chapter| files[chapter.file].stem.clone())
            .collect()
    };
    let exported = [
        named("KS-Mở đầu", "# Mở đầu\n\nTối."),
        middle(),
        named("KS-Vĩ thanh", "# Vĩ thanh\n\nHết."),
        named("001-Một", "# Chương 1: Một\n\nMột."),
        named("Ghi chú", "Chữ."),
        named("LT-Cũ", "# Cũ\n\nCũ."),
    ];
    assert_eq!(unplaced(&exported), ["KS-Khúc giữa"]);
    assert_eq!(unplaced(&[middle(), named("Ghi chú", "Chữ.")]), [""; 0]);
    assert_eq!(unplaced(&[middle()]), [""; 0]);
    // Số viết trong tệp đã nói Chương ở đâu.
    let numbered = named("KS-Khúc giữa", "# Chương 2: Khúc giữa\n\nGiữa.");
    assert_eq!(
        unplaced(&[numbered, named("001-Một", "# Một\n\nMột.")]),
        [""; 0]
    );
}

// Ca 3b: mọi tên của danh sách, kể cả tên tệp gõ hoa hay ghi dấu tách rời như macOS.
#[test]
fn every_unnumbered_name_has_its_place() {
    for (stem, first) in [
        ("Mở đầu", true),
        ("LỜI MỞ ĐẦU", true),
        ("Lời mơ\u{309} đâ\u{300}u", true),
        ("Tiền truyện", true),
        ("Kết", false),
        ("vĩ thanh", false),
    ] {
        let files = [
            named("Ghi chú", "Ba."),
            named(stem, "Mưa."),
            named("2 - Hai", "Hai."),
            named("1 - Một", "Một."),
        ];
        let split = split_files(&files).unwrap();
        let order: Vec<_> = split.chapters.iter().map(|chapter| chapter.file).collect();
        let expected = if first { [1, 3, 2, 0] } else { [3, 2, 0, 1] };
        assert_eq!(order, expected, "{stem}");
        let marked: Vec<_> = split.chapters.iter().filter(|c| c.unnumbered).collect();
        assert_eq!(marked.len(), 1, "{stem}");
        assert_eq!(marked[0].file, 1, "{stem}");
    }
}

// Ca 3b: tên viết trong tệp được giữ, tệp vẫn không số; không tệp nào có số thì không đặt dấu.
#[test]
fn unnumbered_files_keep_the_title_written_inside() {
    let opening = || named("Mở đầu", "# Đêm trước\n\nMưa.");
    let split = split_files(&[named("Chương 1", "Một."), opening()]).unwrap();
    let first = &split.chapters[0];
    assert_eq!(
        (first.file, first.title.as_deref(), first.unnumbered),
        (1, Some("Đêm trước"), true)
    );
    let numbered = named("Mở đầu", "# Chương 5: Đêm trước\n\nMưa.");
    let split = split_files(&[named("Chương 1", "Một."), numbered]).unwrap();
    assert!(!split.chapters[0].unnumbered);
    let split = split_files(&[named("Bến sớm", "Một."), named("Mở đầu", "Mưa.")]).unwrap();
    assert_eq!(split.chapters[0].title.as_deref(), Some("Mở đầu"));
    assert!(split.chapters.iter().all(|chapter| !chapter.unnumbered));
}

// Chữ trần của `w:t` trong thân tệp, lấy thẳng từ XML mà không qua bộ đọc.
fn raw_text(docx: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(docx)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("word/document.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let parts = xml.split("<w:t").skip(1).filter_map(|part| {
        let (tag, rest) = part.split_once('>')?;
        (tag.is_empty() || tag.starts_with(' ')).then(|| rest.split("</w:t>").next())?
    });
    squeezed(&parts.collect::<String>())
}

fn read_text_only(manuscript: &Manuscript) -> String {
    let text: String = manuscript
        .blocks
        .iter()
        .map(|block| {
            let label = block.label.as_deref().map_or(0, str::len);
            block.text()[label..].replace('|', "")
        })
        .collect();
    squeezed(&text)
}

// Tệp thật do LibreOffice xuất: đường dẫn, kiểu và số danh sách khác mẫu dựng tay.
#[test]
fn reads_libreoffice_files() {
    let manuscript = read_bytes(include_bytes!("samples/headings.docx"), "headings.docx").unwrap();
    // Dòng «* * *» thành dấu ngăn cảnh, không còn là chữ.
    let raw = raw_text(include_bytes!("samples/headings.docx"));
    assert_eq!(read_text_only(&manuscript), raw.replace("***", ""));
    let split = suggested(&manuscript);
    assert_eq!((split.volumes.len(), split.chapters.len()), (2, 6));
    assert_eq!(split.chapters[5].title.as_deref(), Some("Bến đò 6"));
    let second = lines(&manuscript, &split.chapters[1]);
    assert!(second[0].contains("**Má gọi**") && second[0].contains("*khẽ*"));
    assert_eq!(
        second[4..],
        [
            "- gạo nếp",
            "- muối hột",
            "1. đi chợ",
            "2. về nhà",
            "Lan | mười tám",
            "Tư | hai mươi",
            "***",
            "Sáng ra/nước lớn.",
        ]
    );

    let manuscript = read_bytes(include_bytes!("samples/typed.docx"), "typed.docx").unwrap();
    let raw = raw_text(include_bytes!("samples/typed.docx"));
    assert_eq!(read_text_only(&manuscript), raw);
    let split = suggested(&manuscript);
    assert_eq!(split.chapters.len(), 8);
    assert_eq!(split.chapters[0].title.as_deref(), Some("CẦU BẾN GIÓ"));
    assert_eq!(split.chapters[1].title, None);
    assert!(
        split
            .chapters
            .iter()
            .all(|chapter| lines(&manuscript, chapter).len() == 5)
    );

    let manuscript = read_bytes(include_bytes!("samples/notes.docx"), "notes.docx").unwrap();
    let split = suggested(&manuscript);
    assert_eq!(titles(&split), [None, Some("Lũ"), Some("Hạn")]);
    let flood = lines(&manuscript, &split.chapters[1]);
    assert_eq!(flood[0], "Nước lên[1] tới hiên, ba kê thêm ván.");
    assert_eq!(flood[2], "[1] Mùa nước nổi.");
    let drought = lines(&manuscript, &split.chapters[2]);
    assert_eq!(drought[0], "Đất **nứt** như mai rùa[1].");
    for (loss, count) in [
        (Loss::TableOfContents, 1),
        (Loss::HeaderFooter, 1),
        (Loss::TrackedChange, 2),
        (Loss::Footnote, 2),
    ] {
        assert_eq!(manuscript.report.count(loss), count, "{loss:?}");
    }
}

// Bất biến 2: đọc từ đường dẫn không đổi tệp nguồn; tệp không có thì báo lỗi, không tạo gì.
#[test]
fn leaves_the_source_file_alone() {
    let folder = std::env::temp_dir().join(format!("lilikan-manuscript-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("Mùa gió.docx");
    let bytes = Docx::new(p("Mưa.")).bytes();
    std::fs::write(&path, &bytes).unwrap();
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    let manuscript = read_manuscript_file(&path).unwrap();
    assert_eq!(manuscript.stem, "Mùa gió");
    assert_eq!(whole(&manuscript), ["Mưa."]);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(
        std::fs::metadata(&path).unwrap().modified().unwrap(),
        modified
    );
    let missing = read_manuscript_file(&folder.join("không có.docx")).unwrap_err();
    assert_eq!(missing.code, "io.unreadable");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    std::fs::remove_dir_all(&folder).unwrap();
}

// Nghiệm thu P-G34, ca 9: Chương tên «Phần hai», «Tập 3» xuất rồi nhập lại vẫn giữ tên, vì
// app chỉ tự ghi «Chương N».
#[test]
fn keeps_volume_words_in_chapter_titles() {
    let names = ["Phần hai", "Tập 3", "Phần 1: Gió", "Quyển 2 – Lũ"];
    let files: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(index, name)| named(&format!("{index:03}-x"), &format!("# {name}\n\nMưa.")))
        .collect();
    let split = split_files(&files).unwrap();
    assert_eq!(titles(&split), names.map(Some));
    assert_eq!(split.report.count(Loss::NumberLabel), 0);
    // Chọn «cả tệp là một Chương», hay đề mục «Phần N» làm Chương, cũng vậy.
    let whole = super::split(&files[0], SplitBy::Whole).unwrap();
    assert_eq!(titles(&whole), [Some("Phần hai")]);
    let parts = named("a", "# Phần một\n\nMưa.\n\n# Phần hai\n\nNắng.");
    assert_eq!(
        titles(&suggested(&parts)),
        [Some("Phần một"), Some("Phần hai")]
    );
}
