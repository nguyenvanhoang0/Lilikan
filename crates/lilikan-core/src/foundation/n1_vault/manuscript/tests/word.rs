//! Tệp Word: ca 1–8, 12, 15, 16.

use super::*;

// Nghiệm thu P-G34, ca 1 và Mục tiêu: 60 Chương theo thứ tự, tên bỏ nhãn số, đậm nghiêng còn nguyên.
#[test]
fn reads_sixty_chapters_in_order() {
    let mut body = String::new();
    let mut expected = String::new();
    for index in 1..=60 {
        body.push_str(&h1(&format!("Chương {index}: Cầu Bến Gió {index}")));
        body.push_str(&format!(
            r#"<w:p><w:r><w:t xml:space="preserve">Đêm {index} ấy </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>gió</w:t></w:r><w:r><w:rPr><w:rStyle w:val="Nhan"/></w:rPr><w:t xml:space="preserve"> về</w:t></w:r><w:r><w:rPr><w:b/><w:i/></w:rPr><w:t>.</w:t></w:r></w:p>"#
        ));
        expected.push_str(&format!("Cầu Bến Gió {index} Đêm {index} ấy gió về."));
    }
    let manuscript = Docx::new(body).read().unwrap();
    assert_eq!(
        suggest_split(&manuscript).unwrap().recommended,
        SplitBy::Heading(1)
    );
    let split = suggested(&manuscript);
    assert_eq!(split.chapters.len(), 60);
    assert!(split.volumes.is_empty());
    assert_eq!(split.report.count(Loss::NumberLabel), 60);
    for (index, chapter) in split.chapters.iter().enumerate() {
        let index = index + 1;
        assert_eq!(chapter.title, Some(format!("Cầu Bến Gió {index}")));
        assert_eq!(chapter.words, 4);
        assert_eq!(chapter.first_line, format!("Đêm {index} ấy gió về."));
        assert!(!chapter.front_matter);
        assert_eq!(
            lines(&manuscript, chapter),
            [format!("Đêm {index} ấy **gió*** về****.***")]
        );
    }
    assert_eq!(all_text(&[manuscript], &split), squeezed(&expected));
}

// Nghiệm thu P-G34, bất biến 4: cùng tệp, cùng cách tách thì cùng kết quả, trừ ID đoạn.
#[test]
fn repeats_exactly() {
    let docx = Docx::new(h1("Chương 1") + &p("Một") + &h1("Chương 2") + &p("Hai"));
    let (first, second) = (docx.read().unwrap(), docx.read().unwrap());
    let (one, two) = (suggested(&first), suggested(&second));
    assert_eq!(one, two);
    assert_eq!(first.report, second.report);
    assert_eq!(first.blocks, second.blocks);
}

// Nghiệm thu P-G34, ca 2: không dùng kiểu đề mục, tách theo dòng gõ tay.
#[test]
fn splits_on_typed_chapter_lines() {
    let story = "Chương 5 của đời anh bắt đầu từ bến đò.";
    let body = [
        "Chương 1",
        "Mưa.",
        story,
        "CHƯƠNG 12: Cầu Bến Gió",
        "Nắng.",
        "Hồi thứ ba",
        "Gió.",
        "Chapter 4",
        "Rain.",
    ];
    let manuscript = Docx::new(body.map(p).concat()).read().unwrap();
    let suggestion = suggest_split(&manuscript).unwrap();
    assert_eq!(suggestion.recommended, SplitBy::ChapterLine);
    let split = suggested(&manuscript);
    assert_eq!(titles(&split), [None, Some("Cầu Bến Gió"), None, None]);
    assert_eq!(lines(&manuscript, &split.chapters[0]), ["Mưa.", story]);
    assert_eq!(
        all_text(&[manuscript], &split),
        squeezed(&format!("Mưa.{story}CầuBếnGióNắng.Gió.Rain."))
    );
}

// Nghiệm thu P-G34, ca 3: đề mục cấp 1 là Quyển, cấp 2 là Chương.
#[test]
fn suggests_volumes_above_chapters() {
    for (first, second) in [("Quyển 1", "Phần hai"), ("Phần một: Lũ", "Phần hai: Hạn")]
    {
        let body = h1(first)
            + &styled("u2", "Bến đò")
            + &p("Một")
            + &styled("u2", "Chợ nổi")
            + &p("Hai")
            + &h1(second)
            + &p("Lời dẫn của phần sau")
            + &styled("u2", "Lụt")
            + &p("Ba");
        let manuscript = Docx::new(body).read().unwrap();
        assert_eq!(
            suggest_split(&manuscript).unwrap().recommended,
            SplitBy::Heading(2)
        );
        let split = suggested(&manuscript);
        assert_eq!(split.volumes.len(), 2);
        assert_eq!(
            titles(&split),
            [Some("Bến đò"), Some("Chợ nổi"), None, Some("Lụt")]
        );
        let volumes: Vec<_> = split
            .chapters
            .iter()
            .map(|chapter| chapter.volume)
            .collect();
        assert_eq!(volumes, [Some(0), Some(0), Some(1), Some(1)]);
        assert!(split.chapters[2].front_matter);
    }
    // Quyển và Chương cùng một cấp đề mục.
    let body = ["Quyển 1", "Chương 1", "Chương 2", "Quyển 2", "Chương 3"].map(h1);
    let split = suggested(&Docx::new(body.concat()).read().unwrap());
    assert_eq!((split.volumes.len(), split.chapters.len()), (2, 3));
}

// Nghiệm thu P-G34, ca 4: chữ trước Chương đầu là «Phần đầu»; không có dấu hiệu thì cả tệp một Chương.
#[test]
fn keeps_front_matter_and_unmarked_files() {
    let body = p("Tặng má.") + &p("") + &h1("Chương 1") + &p("Mưa.");
    let manuscript = Docx::new(body).read().unwrap();
    let split = suggested(&manuscript);
    let front: Vec<_> = split
        .chapters
        .iter()
        .map(|chapter| chapter.front_matter)
        .collect();
    assert_eq!(front, [true, false]);
    assert_eq!(lines(&manuscript, &split.chapters[0]), ["Tặng má."]);

    let manuscript = Docx::new(p("Mưa.") + &p("Nắng.")).read().unwrap();
    let suggestion = suggest_split(&manuscript).unwrap();
    assert_eq!(suggestion.recommended, SplitBy::Whole);
    assert_eq!(suggestion.options.len(), 1);
    let split = suggested(&manuscript);
    assert_eq!(split.chapters.len(), 1);
    assert!(!split.chapters[0].front_matter);
    assert_eq!(lines(&manuscript, &split.chapters[0]), ["Mưa.", "Nắng."]);
    // Chọn một cách không có dấu hiệu nào trong tệp cũng không làm mất chữ.
    for by in [
        SplitBy::Heading(1),
        SplitBy::ChapterLine,
        SplitBy::PageBreak,
    ] {
        assert_eq!(
            super::split(&manuscript, by).unwrap().chapters,
            split.chapters
        );
    }
}

// Nghiệm thu P-G34, ca 5: dạng giữ được trong Chương.
#[test]
fn keeps_marks_breaks_and_inner_headings() {
    let body = h1("Chương 1")
        + r#"<w:p><w:r><w:t>Dòng một</w:t><w:br/><w:t>dòng hai</w:t></w:r></w:p>"#
        + &styled("u2", "Sáng")
        + &p("***")
        + &p("* * *")
        + &p("---")
        + &p("#")
        + r#"<w:p><w:r><w:pict><v:rect o:hr="t"/></w:pict></w:r></w:p>"#
        + &styled("u3", "Trưa")
        + r#"<w:p><w:pPr><w:outlineLvl w:val="4"/></w:pPr><w:r><w:t>Chiều</w:t></w:r></w:p>"#
        + &styled("Thu", "Má kính yêu")
        + r#"<w:p><w:pPr><w:pStyle w:val="Thu"/></w:pPr><w:r><w:rPr><w:i w:val="0"/></w:rPr><w:t>đứng</w:t></w:r><w:r><w:rPr><w:rStyle w:val="Nhan"/></w:rPr><w:t>lại</w:t></w:r></w:p>"#
        + &styled("TenChuong", "Chương 2");
    let manuscript = Docx::new(body).read().unwrap();
    let split = suggested(&manuscript);
    assert_eq!(split.chapters.len(), 2);
    assert_eq!(
        lines(&manuscript, &split.chapters[0]),
        [
            "Dòng một/dòng hai",
            "## Sáng",
            "***",
            "***",
            "***",
            "***",
            "***",
            "### Trưa",
            "### Chiều",
            "*Má kính yêu*",
            "đứnglại",
        ]
    );
    assert_eq!(manuscript.report.count(Loss::Image), 0);
    // Chương rỗng vẫn là một cây hợp lệ.
    assert_eq!(lines(&manuscript, &split.chapters[1]), [""]);
}

const NUMBERING: &str = r#"<w:abstractNum w:abstractNumId="7"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl><w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%1.%2)"/></w:lvl></w:abstractNum>
<w:abstractNum w:abstractNumId="8"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/><w:lvlText w:val=""/></w:lvl></w:abstractNum>
<w:abstractNum w:abstractNumId="9"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="upperRoman"/><w:lvlText w:val="Chương %1:"/></w:lvl></w:abstractNum>
<w:num w:numId="1"><w:abstractNumId w:val="7"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="8"/></w:num>
<w:num w:numId="3"><w:abstractNumId w:val="7"/><w:lvlOverride w:ilvl="0"><w:startOverride w:val="5"/></w:lvlOverride></w:num>
<w:num w:numId="4"><w:abstractNumId w:val="9"/></w:num>"#;

fn item(list: u32, level: u32, text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{list}"/></w:numPr></w:pPr>{}</w:p>"#,
        run(text)
    )
}

// Nghiệm thu P-G34, ca 6: danh sách, bảng, chú thích.
#[test]
fn flattens_lists_tables_and_notes() {
    let cell = |content: String| format!("<w:tc><w:tcPr/>{content}</w:tc>");
    let nested = format!("<w:tbl><w:tr>{}</w:tr></w:tbl><w:p/>", cell(p("trong")));
    let table = format!(
        "<w:tbl><w:tblPr/><w:tr>{}{}</w:tr><w:tr>{}{}</w:tr><w:tr>{}</w:tr></w:tbl>",
        cell(p("Tên")),
        cell(p("Tuổi") + &p("(năm Tý)")),
        cell(p("Lan")),
        cell(nested),
        cell("<w:p/>".into()),
    );
    let note = |kind: &str, id: u32| {
        format!(
            r#"<w:p><w:r><w:t>Chợ</w:t></w:r><w:r><w:{kind}Reference w:id="{id}"/></w:r><w:r><w:t xml:space="preserve"> nổi</w:t></w:r></w:p>"#
        )
    };
    let body = h1("Chương 1")
        + &item(1, 0, "gạo")
        + &item(1, 1, "nếp")
        + &item(1, 1, "tẻ")
        + &item(1, 0, "muối")
        + &item(2, 0, "mắm")
        + &item(3, 0, "đường")
        + &note("footnote", 2)
        + &note("endnote", 2)
        + &h1("Chương 2")
        + &table
        + &note("footnote", 3);
    let body_of = |kind: &str, id: u32, text: &str| {
        format!(
            r#"<w:{kind} w:id="{id}"><w:p><w:r><w:{kind}Ref/></w:r><w:r><w:t xml:space="preserve"> {text}</w:t></w:r></w:p></w:{kind}>"#
        )
    };
    let separator = r#"<w:footnote w:type="separator" w:id="0"><w:p><w:r><w:separator/></w:r></w:p></w:footnote>"#;
    let manuscript = Docx::new(body)
        .numbering(NUMBERING)
        .notes(
            "footnotes",
            &(separator.to_owned()
                + &body_of("footnote", 2, "Ở Cái Bè.")
                + &body_of("footnote", 3, "Ở Cái Răng.")),
        )
        .notes("endnotes", &body_of("endnote", 2, "Nay đã dời."))
        .read()
        .unwrap();
    let split = suggested(&manuscript);
    assert_eq!(
        lines(&manuscript, &split.chapters[0]),
        [
            "1. gạo",
            "1.a) nếp",
            "1.b) tẻ",
            "2. muối",
            "- mắm",
            "5. đường",
            "Chợ[1] nổi",
            "Chợ[2] nổi",
            "[1] Ở Cái Bè.",
            "[2] Nay đã dời.",
        ]
    );
    assert_eq!(
        lines(&manuscript, &split.chapters[1]),
        [
            "Tên | Tuổi/(năm Tý)",
            "Lan | trong",
            "Chợ[1] nổi",
            "[1] Ở Cái Răng.",
        ]
    );
    for (loss, count) in [(Loss::ListItem, 6), (Loss::Table, 1), (Loss::Footnote, 3)] {
        assert_eq!(manuscript.report.count(loss), count, "{loss:?}");
    }
}

// Ca kề bên của ca 1: đề mục đánh số «1.» mà chữ đã có «Chương 1:», hoặc chỉ có tên.
#[test]
fn drops_outline_numbers_from_titles() {
    let heading =
        |text: &str| item(1, 0, text).replace("<w:pPr>", r#"<w:pPr><w:pStyle w:val="u1"/>"#);
    let body = heading("Chương 1: Lũ") + &p("Mưa.") + &heading("Hạn") + &p("Nắng.");
    let split = suggested(&Docx::new(body).numbering(NUMBERING).read().unwrap());
    assert_eq!(titles(&split), [Some("Lũ"), Some("Hạn")]);
    assert_eq!(split.report.count(Loss::NumberLabel), 2);
}

// Ca kề bên của ca 1, 6: số Chương do Word tự đánh là nhãn số, chú thích ở tên không mất chữ.
#[test]
fn drops_automatic_chapter_numbers_but_keeps_title_notes() {
    let heading = |text: &str, extra: &str| {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="u1"/><w:numPr><w:ilvl w:val="0"/><w:numId w:val="4"/></w:numPr></w:pPr>{}{extra}</w:p>"#,
            run(text)
        )
    };
    let body = heading("Bến đò", r#"<w:r><w:footnoteReference w:id="1"/></w:r>"#)
        + &p("Mưa.")
        + &heading("", "")
        + &p("Nắng.");
    let manuscript = Docx::new(body)
        .numbering(NUMBERING)
        .notes(
            "footnotes",
            &format!(r#"<w:footnote w:id="1">{}</w:footnote>"#, p("Tên cũ.")),
        )
        .read()
        .unwrap();
    let split = suggested(&manuscript);
    assert_eq!(titles(&split), [Some("Bến đò"), None]);
    assert_eq!(split.report.count(Loss::NumberLabel), 2);
    assert_eq!(
        lines(&manuscript, &split.chapters[0]),
        ["Mưa.", "[1] Tên cũ."]
    );
}

// Nghiệm thu P-G34, ca 7: thứ bị bỏ thì kể ra; chữ trong hộp thì giữ, không lặp hai lần.
#[test]
fn reports_what_is_dropped() {
    let picture = "<w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic/></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>";
    let box_text = |text: &str| format!("<w:txbxContent>{}</w:txbxContent>", p(text));
    let text_box = format!(
        r#"<w:p>{}<w:r><mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wps:wsp><wps:txbx>{}</wps:txbx></wps:wsp></w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape><v:textbox>{}</v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent></w:r>{}</w:p>"#,
        run("Trước hộp"),
        box_text("Trong hộp"),
        box_text("Trong hộp"),
        run(" sau hộp"),
    );
    let format = |property: &str, text: &str| {
        format!("<w:r><w:rPr>{property}</w:rPr><w:t>{text}</w:t></w:r>")
    };
    let body = format!(
        r#"<w:p>{}{picture}{picture}<w:commentRangeStart w:id="1"/><w:r><w:commentReference w:id="1"/></w:r></w:p><w:p>{picture}</w:p>"#,
        run("Chữ")
    ) + &text_box
        + "<w:p>"
        + &format(r#"<w:rFonts w:ascii="Arial"/><w:sz w:val="40"/>"#, "to")
        + &format(r#"<w:color w:val="FF0000"/>"#, "đỏ")
        + &format(r#"<w:u w:val="single"/>"#, "gạch")
        + &format("<w:strike/>", "ngang")
        + &format("<w:vanish/>", "ẩn")
        + r#"<w:hyperlink r:id="x"><w:r><w:t>link</w:t></w:r></w:hyperlink><m:oMath><m:r><m:t>x+1</m:t></m:r></m:oMath></w:p>"#
        + r#"<w:p><w:r><w:ruby><w:rt><w:r><w:t>かんじ</w:t></w:r></w:rt><w:rubyBase><w:r><w:t>漢字</w:t></w:r></w:rubyBase></w:ruby></w:r></w:p>"#
        + r#"<w:p><w:pPr><w:sectPr><w:headerReference r:id="h1"/><w:footerReference r:id="f1"/><w:type w:val="continuous"/></w:sectPr></w:pPr></w:p>"#;
    let manuscript = Docx::new(body)
        .part("word/header1.xml", "không đọc tới")
        .part("word/comments.xml", "không đọc tới")
        .read()
        .unwrap();
    assert_eq!(
        whole(&manuscript),
        [
            "Chữ",
            "Trước hộp sau hộp",
            "Trong hộp",
            "tođỏgạchnganglinkx+1",
            "漢字(かんじ)",
        ]
    );
    let expected = [
        (Loss::Image, 3),
        (Loss::Comment, 1),
        (Loss::HeaderFooter, 2),
        (Loss::HiddenText, 1),
        (Loss::TextStyle, 2),
        (Loss::Underline, 1),
        (Loss::Strikethrough, 1),
        (Loss::Link, 1),
        (Loss::TextBox, 1),
        (Loss::Equation, 1),
    ];
    assert_eq!(manuscript.report.iter().collect::<Vec<_>>(), expected);
}

// Nghiệm thu P-G34, ca 8: bản sau khi nhận hết mọi thay đổi.
#[test]
fn accepts_tracked_changes() {
    let body = format!(
        r#"<w:p><w:pPr><w:rPr><w:del w:id="1"/></w:rPr></w:pPr>{}<w:ins w:id="2">{}</w:ins><w:del w:id="3"><w:r><w:delText>cũ</w:delText></w:r></w:del></w:p>"#,
        run("Đêm "),
        run("nay "),
    ) + &format!(
        r#"<w:p><w:moveFrom w:id="4">{}</w:moveFrom><w:moveTo w:id="5">{}</w:moveTo><w:r><w:rPr><w:rPrChange w:id="6"><w:rPr><w:b/></w:rPr></w:rPrChange></w:rPr><w:t>.</w:t></w:r></w:p>"#,
        run("chỗ cũ"),
        run("gió về"),
    );
    let manuscript = Docx::new(body).read().unwrap();
    assert_eq!(whole(&manuscript), ["Đêm nay gió về."]);
    assert_eq!(manuscript.report.count(Loss::TrackedChange), 6);
}

// Nghiệm thu P-G34, ca 12: dấu rời về NFC, kể cả khi Word cắt giữa chữ và dấu.
#[test]
fn normalizes_combining_marks() {
    let body = p("Vie\u{323}\u{302}t")
        + "<w:p><w:r><w:t>ho</w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>\u{300}a</w:t></w:r></w:p>"
        + &styled("u1", "Chu\u{31b}o\u{31b}ng 1: Gio\u{301}");
    let manuscript = Docx::new(body).read().unwrap();
    let split = suggested(&manuscript);
    assert_eq!(lines(&manuscript, &split.chapters[0]), ["Việt", "hò**a**"]);
    assert_eq!(split.chapters[1].title.as_deref(), Some("Gió"));
}

fn chapters_after(contents: &str) -> String {
    contents.to_owned()
        + &p("Chương 1: Mưa")
        + &p("Trời mưa.")
        + &p("Chương 2: Nắng")
        + &p("Trời nắng.")
}

// Nghiệm thu P-G34, ca 15: mục lục do Word tạo bị bỏ và kể ra.
#[test]
fn drops_generated_contents() {
    let field = |kind: &str| format!(r#"<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>"#);
    let entry = |text: &str| {
        format!(
            r#"<w:hyperlink w:anchor="_Toc1">{}</w:hyperlink>"#,
            run(text)
        )
    };
    let begin = field("begin")
        + r#"<w:r><w:instrText xml:space="preserve"> TOC \o "1-3" \h </w:instrText></w:r>"#
        + &field("separate");
    let page = field("begin")
        + "<w:r><w:instrText>PAGEREF _Toc1</w:instrText></w:r>"
        + &field("separate")
        + &run("5")
        + &field("end");
    let bare = format!(
        "<w:p>{begin}{}{page}</w:p><w:p>{}</w:p><w:p>{}</w:p>",
        entry("Chương 1: Mưa"),
        entry("Chương 2: Nắng"),
        field("end")
    );
    let control = format!(
        r#"<w:sdt><w:sdtPr><w:rPr><w:b/></w:rPr><w:docPartObj><w:docPartGallery w:val="Table of Contents"/></w:docPartObj></w:sdtPr><w:sdtContent>{}{bare}</w:sdtContent></w:sdt>"#,
        p("Mục lục")
    );
    let unlinked = styled("Mucluc1", "Chương 1: Mưa 5") + &styled("Mucluc1", "Chương 2: Nắng 9");
    for contents in [bare, control, unlinked] {
        let manuscript = Docx::new(chapters_after(&contents)).read().unwrap();
        assert_eq!(manuscript.report.count(Loss::TableOfContents), 1);
        assert_eq!(manuscript.report.count(Loss::Link), 0);
        let split = suggested(&manuscript);
        assert_eq!(titles(&split), [Some("Mưa"), Some("Nắng")]);
        assert_eq!(all_text(&[manuscript], &split), "MưaTrờimưa.NắngTrờinắng.");
    }
}

// Nghiệm thu P-G34, ca 15: mục lục gõ tay không tách, giữ làm chữ của «Phần đầu».
#[test]
fn keeps_typed_contents_as_text() {
    let contents = p("Mục lục") + &p("Chương 1: Mưa") + "<w:p/>" + &p("Chương 2: Nắng");
    for preface in ["", "Lời nói đầu của tác giả."] {
        let extra = if preface.is_empty() {
            String::new()
        } else {
            p(preface)
        };
        let manuscript = Docx::new(chapters_after(&(contents.clone() + &extra)))
            .read()
            .unwrap();
        let split = suggested(&manuscript);
        assert_eq!(titles(&split), [None, Some("Mưa"), Some("Nắng")]);
        assert!(split.chapters[0].front_matter);
        let mut expected = vec!["Mục lục", "Chương 1: Mưa", "", "Chương 2: Nắng"];
        expected.extend((!preface.is_empty()).then_some(preface));
        assert_eq!(lines(&manuscript, &split.chapters[0]), expected);
    }
    // Các Chương chưa viết gì ở cuối tệp không phải mục lục.
    let split = suggested(
        &Docx::new(["Chương 1", "Chương 2", "Chương 3"].map(p).concat())
            .read()
            .unwrap(),
    );
    assert_eq!(split.chapters.len(), 3);
}

// Nghiệm thu P-G34, ca 16: tên dài thì cắt, chữ đủ thành đoạn đầu.
#[test]
fn cuts_long_titles_without_losing_text() {
    let exact = "ế".repeat(200);
    let long = "ế".repeat(150) + " " + &"ộ".repeat(150);
    let body = h1(&exact) + &p("Mưa.") + &h1(&long) + &p("Nắng.");
    let manuscript = Docx::new(body).read().unwrap();
    let split = suggested(&manuscript);
    assert_eq!(split.chapters[0].title.as_ref(), Some(&exact));
    assert_eq!(lines(&manuscript, &split.chapters[0]), ["Mưa."]);
    let title = split.chapters[1].title.as_ref().unwrap();
    assert_eq!(title.chars().count(), 200);
    assert!(long.starts_with(title.as_str()));
    assert_eq!(
        lines(&manuscript, &split.chapters[1]),
        [long.as_str(), "Nắng."]
    );
    assert_eq!(split.report.count(Loss::LongTitle), 1);
}

// Tách theo ngắt trang (đặc tả 02/12 §6): ngắt trang rời, ngắt giữa đoạn, ngắt trước đoạn.
#[test]
fn splits_on_page_breaks() {
    let page = r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#;
    let body = p("Một")
        + page
        + &p("Chương 2: Hai")
        + &p("Chữ")
        + r#"<w:p><w:r><w:t>Hết hai</w:t><w:br w:type="page"/><w:t>Ba</w:t></w:r></w:p>"#
        + r#"<w:p><w:pPr><w:pageBreakBefore/></w:pPr><w:r><w:t>Bốn</w:t></w:r></w:p>"#
        + page;
    let manuscript = Docx::new(body).read().unwrap();
    let split = split(&manuscript, SplitBy::PageBreak).unwrap();
    assert_eq!(titles(&split), [None, Some("Hai"), None, None]);
    let text: Vec<_> = split
        .chapters
        .iter()
        .map(|chapter| lines(&manuscript, chapter).join("+"))
        .collect();
    assert_eq!(text, ["Một", "Chữ+Hết hai", "Ba", "Bốn"]);
}

// Ca kề bên của bất biến 1: trường mở mà không đóng không nuốt phần còn lại của tệp.
#[test]
fn unbalanced_fields_do_not_swallow_text() {
    let body = p("Trước")
        + r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText>TOC \o</w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r></w:p>"#
        + &p("Sau");
    let manuscript = Docx::new(body).read().unwrap();
    assert_eq!(whole(&manuscript).concat().replace(' ', ""), "TrướcSau");
}

// Ca kề bên của ca 6: một chú thích dẫn hai lần thì chỗ nào cũng có chữ của nó.
#[test]
fn repeats_a_note_cited_twice() {
    let cite = r#"<w:p><w:r><w:t>Chợ</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#;
    let manuscript = Docx::new(cite.to_owned() + &h1("Chương 2") + cite)
        .notes(
            "footnotes",
            &format!(r#"<w:footnote w:id="1">{}</w:footnote>"#, p("Cái Bè.")),
        )
        .read()
        .unwrap();
    for chapter in suggested(&manuscript).chapters {
        assert_eq!(lines(&manuscript, &chapter), ["Chợ[1]", "[1] Cái Bè."]);
    }
}

// Bất biến 3: khoảng trắng đầu chú thích mang dạng gì cũng được cắt, không để lại nút chữ rỗng.
#[test]
fn trims_the_space_before_a_note_in_any_format() {
    let piece = |format: &str, inner: &str| format!("<w:r><w:rPr>{format}</w:rPr>{inner}</w:r>");
    let space = r#"<w:t xml:space="preserve"> </w:t>"#;
    let text = "<w:t>Cái Bè.</w:t>";
    let cite = r#"<w:p><w:r><w:t>Chợ</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#;
    for (note, expected) in [
        (piece("", space) + &piece("", text), "[1] Cái Bè."),
        (piece("<w:i/>", space) + &piece("", text), "[1] Cái Bè."),
        // LibreOffice đặt một tab rồi mới tới khoảng trắng.
        (
            piece("<w:i/>", &format!("<w:tab/>{space}")) + &piece("", text),
            "[1] Cái Bè.",
        ),
        (
            piece("<w:i/>", space) + &piece("<w:b/>", space) + &piece("", text),
            "[1] Cái Bè.",
        ),
        (
            piece("<w:i/>", space) + &piece("<w:b/>", text),
            "[1] **Cái Bè.**",
        ),
        (
            piece("<w:i/>", r#"<w:t xml:space="preserve"> Cái Bè.</w:t>"#),
            "[1] *Cái Bè.*",
        ),
        (piece("", text) + &piece("<w:i/>", space), "[1] Cái Bè.* *"),
    ] {
        let note = format!(
            r#"<w:footnote w:id="1"><w:p><w:r><w:footnoteRef/></w:r>{note}</w:p></w:footnote>"#
        );
        let manuscript = Docx::new(cite).notes("footnotes", &note).read().unwrap();
        assert_eq!(whole(&manuscript), ["Chợ[1]", expected], "{note}");
    }
}

// Ca kề bên của ca 6: đọc lại vì trường không đóng thì số danh sách đếm lại từ đầu.
#[test]
fn restarts_list_numbers_when_reading_again() {
    let open =
        r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:t>Sau</w:t></w:r></w:p>"#;
    let body = item(1, 0, "gạo") + &item(1, 0, "muối") + &item(3, 0, "đường") + open;
    let manuscript = Docx::new(body).numbering(NUMBERING).read().unwrap();
    assert_eq!(whole(&manuscript), ["1. gạo", "2. muối", "5. đường", "Sau"]);
}

// Bất biến 1: thiếu `xml:space` thì chỉ bỏ khoảng trắng của XML, không bỏ khoảng trắng không ngắt.
#[test]
fn keeps_no_break_spaces_at_the_edges() {
    let body = "<w:p><w:r><w:t>10</w:t></w:r><w:r><w:t>\u{a0}</w:t></w:r><w:r><w:t>\n kg \t</w:t></w:r></w:p>";
    assert_eq!(whole(&Docx::new(body).read().unwrap()), ["10\u{a0}kg"]);
}

// Ca kề bên của ca 7: chữ sau hộp chữ trong cùng một `w:r` giữ dạng của chính nó.
#[test]
fn text_after_a_box_keeps_its_own_marks() {
    let body = r#"<w:p><w:r><w:rPr><w:b/></w:rPr><w:t>Trước</w:t><w:pict><v:shape><v:textbox><w:txbxContent><w:p><w:r><w:rPr><w:i/></w:rPr><w:t>hộp</w:t></w:r></w:p></w:txbxContent></v:textbox></v:shape></w:pict><w:t>sau</w:t></w:r></w:p>"#;
    assert_eq!(
        whole(&Docx::new(body).read().unwrap()),
        ["**Trướcsau**", "*hộp*"]
    );
}

// Nghiệm thu P-G34, ca 15: mục lục gõ tay có dòng «Quyển 1» mà thân tệp không có dòng đó.
#[test]
fn recognizes_typed_contents_that_start_with_a_volume() {
    let story = ["Chương 1", "Mưa.", "Chương 2", "Nắng.", "Chương 3", "Gió."];
    let contents = ["Quyển 1", "Chương 1", "Chương 2", "Chương 3"];
    let two_volumes = ["Quyển 1", "Chương 1", "Chương 2", "Quyển 2", "Chương 3"];
    for contents in [contents.as_slice(), &two_volumes] {
        for preface in [None, Some("Lời nói đầu của tác giả.")] {
            let front: Vec<_> = contents.iter().copied().chain(preface).collect();
            let body: String = front.iter().chain(&story).map(|text| p(text)).collect();
            let manuscript = Docx::new(body).read().unwrap();
            let split = suggested(&manuscript);
            assert!(split.volumes.is_empty());
            assert_eq!(split.chapters.len(), 4);
            assert!(split.chapters[0].front_matter);
            assert_eq!(lines(&manuscript, &split.chapters[0]), front);
        }
    }
    // Không phải mục lục: số Chương đếm lại ở mỗi Quyển, hoặc gõ lặp một số.
    for (body, volumes, chapters) in [
        (
            [
                "Quyển 1",
                "Chương 1",
                "Mưa.",
                "Chương 2",
                "Nắng.",
                "Quyển 2",
                "Chương 1",
                "Gió.",
            ]
            .as_slice(),
            2,
            3,
        ),
        (
            &[
                "Quyển 1",
                "Chương 1",
                "Chương 2",
                "Nắng.",
                "Quyển 2",
                "Chương 1",
                "Gió.",
                "Chương 2",
            ],
            2,
            4,
        ),
        (
            &[
                "Quyển 1",
                "Chương 1",
                "Chương 2",
                "Quyển 2",
                "Chương 1",
                "Chương 2",
            ],
            2,
            4,
        ),
        (
            &[
                "Quyển 1",
                "Chương 1",
                "Chương 2",
                "Nắng.",
                "Quyển 2",
                "Ngoại truyện",
                "Mưa.",
                "Chương 1",
                "Gió.",
            ],
            2,
            4,
        ),
        (&["Quyển 1", "Chương 1", "Mưa.", "Chương 1", "Nắng."], 1, 2),
    ] {
        let split = suggested(
            &Docx::new(body.iter().map(|text| p(text)).collect::<String>())
                .read()
                .unwrap(),
        );
        assert_eq!(
            (split.volumes.len(), split.chapters.len()),
            (volumes, chapters),
            "{body:?}"
        );
    }
}
