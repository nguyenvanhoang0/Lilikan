//! Tệp không nhận: ca 11, 13; trần đọc: ca 13, 17.

use super::*;

fn unreadable(reason: &str) -> (String, String) {
    ("io.unreadable".into(), reason.into())
}

fn legacy() -> (String, String) {
    ("io.legacy_encoding".into(), String::new())
}

fn small_limits() -> Limits {
    Limits {
        bytes: 1 << 20,
        ratio: 100,
        entries: 50,
        chapters: 3,
        title: 200,
    }
}

// Nghiệm thu P-G34, ca 11: chữ ở bảng mã cũ thì báo, không nhập chữ hỏng.
#[test]
fn reports_old_encodings() {
    // «những người việt nam» ở TCVN3, «ngày xưa có một người» ở VNI-Windows.
    let tcvn3 = b"nh\xF7ng ng\xAD\xEAi vi\xD6t nam".as_slice();
    let vni = b"nga\xF8y x\xF6a co\xF9 mo\xE4t ng\xF6\xF4\xF8i".as_slice();
    for bytes in [tcvn3, vni] {
        assert_eq!(failure(read_bytes(bytes, "a.txt")), legacy());
        assert_eq!(failure(read_bytes(bytes, "a.md")), legacy());
    }
    // Chép từ Word phông cũ sang Notepad rồi lưu UTF-8.
    assert_eq!(
        failure(read_bytes("lµ mïa xu©n, lóc c¸ch xa", "a.txt")),
        legacy()
    );

    let font = |name: &str, text: &str| {
        format!(
            r#"<w:p><w:r><w:rPr><w:rFonts w:ascii="{name}" w:hAnsi="{name}"/></w:rPr><w:t>{text}</w:t></w:r></w:p>"#
        )
    };
    for (name, text) in [
        (".VnTime", "Ch\u{ad}¬ng nµy"),
        ("VNI-Times", "Chöông naøy"),
        (".VnTimeH", "®ªm"),
    ] {
        let body = p("Đoạn này gõ Unicode.") + &font(name, text);
        assert_eq!(failure(Docx::new(body).read()), legacy(), "{name}");
    }
    // Phông cũ khai ở kiểu mặc định của tệp.
    let mut docx = Docx::new(p("Ch\u{ad}¬ng nµy"));
    docx.styles = r#"<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=".VnTime"/></w:rPr></w:rPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="N"><w:name w:val="Normal"/></w:style>"#.into();
    assert_eq!(failure(docx.read()), legacy());
    // Chữ đã là Unicode mà còn tên phông cũ, hay chỉ có chữ không dấu: nhập được.
    let body = font(".VnTime", "Chương này") + &font("VNI-Times", "Chuong 1");
    assert_eq!(
        whole(&Docx::new(body).read().unwrap()),
        ["Chương này", "Chuong 1"]
    );
}

// Nghiệm thu P-G34, ca 13: mỗi loại tệp không nhận có một `reason`.
#[test]
fn names_the_reason_for_each_rejected_file() {
    let compound = |stream: &str| {
        let mut bytes = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1".to_vec();
        // Tên luồng nằm vắt qua hai lượt đọc 64 KiB.
        bytes.resize(64 * 1024 - 7, 0);
        bytes.extend(stream.encode_utf16().flat_map(u16::to_le_bytes));
        bytes.resize(200 * 1024, 0);
        bytes
    };
    let docx = Docx::new(p("Mưa.")).bytes();
    let truncated = docx[..docx.len() / 2].to_vec();
    let sheet = {
        let docx = Docx::new("").part("word/none", "");
        let bytes = docx.bytes();
        // Cùng vỏ OOXML nhưng phần chính là bảng tính.
        replace_part(
            &bytes,
            "word/document.xml",
            b"<workbook><sheets/></workbook>",
        )
    };
    for (bytes, name, reason) in [
        (compound("WordDocument"), "a.doc", "legacy_doc"),
        (compound("WordDocument"), "a.docx", "legacy_doc"),
        (compound("EncryptedPackage"), "a.docx", "encrypted"),
        (compound("WordDocument"), "a.txt", "wrong_format"),
        (docx.clone(), "a.txt", "wrong_format"),
        (docx.clone(), "a.md", "wrong_format"),
        (docx.clone(), "a.doc", "wrong_format"),
        (docx.clone(), "a", "wrong_format"),
        (b"Chi la chu".to_vec(), "a.docx", "wrong_format"),
        (b"{\\rtf1 a}".to_vec(), "a.txt", "wrong_format"),
        (b"%PDF-1.7".to_vec(), "a.md", "wrong_format"),
        (b"a\0b".to_vec(), "a.txt", "wrong_format"),
        (b"\xFF\xFEa".to_vec(), "a.txt", "wrong_format"),
        (b"\xC3\x28 abc".to_vec(), "a.txt", "wrong_format"),
        (truncated, "a.docx", "wrong_format"),
        (sheet, "a.docx", "wrong_format"),
    ] {
        assert_eq!(
            failure(read_bytes(bytes, name)),
            unreadable(reason),
            "{name} {reason}"
        );
    }
    // Đuôi viết hoa vẫn là đuôi đó.
    assert!(read_bytes(docx, "A.DOCX").is_ok());
}

fn replace_part(bytes: &[u8], name: &str, content: &[u8]) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut target = ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut file = source.by_index(index).unwrap();
        let current = file.name().unwrap().into_owned();
        target
            .start_file(&current, SimpleFileOptions::default())
            .unwrap();
        if current == name {
            target.write_all(content).unwrap();
        } else {
            io::copy(&mut file, &mut target).unwrap();
        }
    }
    target.finish().unwrap().into_inner()
}

// Nghiệm thu P-G34, ca 13 và bất biến 2: XML lồng sâu, thực thể khai trong DTD, XML dở dang.
#[test]
fn refuses_hostile_xml() {
    let nested = |depth: usize| "<w:tbl>".repeat(depth) + &"</w:tbl>".repeat(depth);
    assert_eq!(
        failure(Docx::new(nested(100_000)).read()),
        unreadable("xml_depth")
    );
    assert!(Docx::new(nested(200)).read().is_ok());

    let docx = Docx::new("").bytes();
    for xml in [
        r#"<!DOCTYPE d [<!ENTITY a SYSTEM "file:///etc/passwd">]><w:document><w:body><w:p><w:r><w:t>&a;</w:t></w:r></w:p></w:body></w:document>"#,
        "<w:document><w:body><w:p><w:r><w:t>&a;</w:t></w:r></w:p></w:body></w:document>",
        "<w:document><w:body><w:p><w:r><w:t>Mưa",
        "<w:document><w:body></w:document>",
    ] {
        let bytes = replace_part(&docx, "word/document.xml", xml.as_bytes());
        assert_eq!(
            failure(read_bytes(bytes, "a.docx")),
            unreadable("wrong_format"),
            "{xml}"
        );
    }
}

// Nghiệm thu P-G34, ca 13: trần tỷ lệ nén tính trên phần thật sự đọc, trần byte, trần bộ nhớ.
#[test]
fn stops_at_the_reading_limits() {
    let read = |docx: &Docx, limits| read_with_limits(Cursor::new(docx.bytes()), "a.docx", limits);
    let bomb = Docx::new(p(&"a".repeat(900_000)));
    assert_eq!(failure(read(&bomb, small_limits())), unreadable("limit"));
    // Ảnh lớn không nén không che được phần chữ phình to.
    let hidden = Docx::new(p(&"a".repeat(900_000))).part("word/media/image1.png", vec![7; 3 << 20]);
    assert_eq!(failure(read(&hidden, small_limits())), unreadable("limit"));
    let loose = Limits {
        ratio: 1_000_000,
        ..small_limits()
    };
    assert!(read(&bomb, loose).is_ok());
    let large = Docx::new(p(&"a".repeat(1_100_000)));
    assert_eq!(failure(read(&large, loose)), unreadable("limit"));
    // Đoạn rỗng tốn bộ nhớ gấp nhiều lần chữ của nó.
    let empty = Docx::new("<w:p/>".repeat(100_000));
    assert_eq!(failure(read(&empty, loose)), unreadable("limit"));
    let many = (0..60).fold(Docx::new(p("Mưa.")), |docx, index| {
        docx.part(
            Box::leak(format!("word/media/{index}.png").into_boxed_str()),
            "x",
        )
    });
    assert_eq!(failure(read(&many, small_limits())), unreadable("limit"));
    let text = vec![b'a'; (1 << 20) + 1];
    assert_eq!(
        failure(read_with_limits(Cursor::new(text), "a.txt", small_limits())),
        unreadable("limit")
    );
}

// Trần số Chương: đúng trần thì qua, trần cộng một thì dừng.
#[test]
fn stops_at_the_chapter_limit() {
    for (count, accepted) in [(3, true), (4, false)] {
        let manuscript = Docx::new(h1("Mưa").repeat(count)).read().unwrap();
        let result = super::super::split::split_with_limits(
            &manuscript,
            SplitBy::Heading(1),
            small_limits(),
        );
        assert_eq!(result.is_ok(), accepted);
        if let Err(error) = result {
            assert_eq!(error.code, "io.unreadable");
        }
    }
}

// Nghiệm thu P-G34, ca 17: ảnh nặng không đọc, không đếm vào trần.
#[test]
fn pictures_do_not_count_towards_limits() {
    let picture = "<w:p><w:r><w:drawing><pic:pic/></w:drawing></w:r></w:p>";
    let mut docx = Docx::new(p("Mưa.") + &picture.repeat(40));
    for index in 0..40 {
        let name = Box::leak(format!("word/media/image{index}.png").into_boxed_str());
        docx = docx.part(name, vec![index as u8; 100_000]);
    }
    let limits = small_limits();
    let bytes = docx.bytes();
    assert!(bytes.len() as u64 > 3 * limits.bytes);
    let manuscript = read_with_limits(Cursor::new(bytes), "a.docx", limits).unwrap();
    assert_eq!(whole(&manuscript), ["Mưa."]);
    assert_eq!(manuscript.report.count(Loss::Image), 40);
}

// Bất biến 5: tệp cố ý phá ở kiểu và trường vẫn xong ngay.
#[test]
fn hostile_styles_and_fields_stay_linear() {
    let started = std::time::Instant::now();
    let mut styles = String::from(STYLES);
    for index in 0..20_000 {
        styles.push_str(&format!(
            r#"<w:style w:type="paragraph" w:styleId="s{index}"><w:name w:val="s{index}"/><w:basedOn w:val="s{}"/></w:style>"#,
            index + 1
        ));
    }
    styles.push_str(r#"<w:style w:type="paragraph" w:styleId="s20000"><w:name w:val="heading 2"/></w:style><w:style w:type="paragraph" w:styleId="x"><w:name w:val="heading 1"/><w:basedOn w:val="y"/></w:style><w:style w:type="paragraph" w:styleId="y"><w:name w:val="y"/><w:basedOn w:val="x"/></w:style>"#);
    let mut docx = Docx::new(styled("s0", "Chương 1") + &styled("x", "Lũ") + &styled("y", "Hạn"));
    docx.styles = styles;
    // Hai kiểu làm cha của nhau: cắt ở một chỗ cố định, lần nào đọc cũng ra như nhau.
    let kinds: Vec<_> = docx
        .read()
        .unwrap()
        .blocks
        .iter()
        .map(|block| block.kind)
        .collect();
    use super::super::model::BlockKind as Kind;
    let heading = Kind::Heading;
    assert_eq!(kinds, [heading(2), heading(1), Kind::Paragraph]);
    let again = docx.read().unwrap();
    assert!(again.blocks.iter().map(|block| block.kind).eq(kinds));

    let open = r#"<w:fldChar w:fldCharType="begin"/><w:t>a</w:t>"#.repeat(50_000);
    let docx = Docx::new(format!("<w:p><w:r>{open}</w:r></w:p>"));
    let limits = Limits {
        ratio: 100_000,
        ..Limits::from_catalog().unwrap()
    };
    let manuscript = read_with_limits(Cursor::new(docx.bytes()), "a.docx", limits).unwrap();
    assert_eq!(whole(&manuscript)[0].len(), 50_000);
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}

// Bất biến 5: kiểu và danh sách cũng tính vào trần bộ nhớ, không chỉ các đoạn chữ.
#[test]
fn styles_and_lists_count_towards_the_memory_limit() {
    let loose = Limits {
        ratio: 1_000_000,
        ..small_limits()
    };
    let read = |docx: &Docx| read_with_limits(Cursor::new(docx.bytes()), "a.docx", loose);
    let repeat = |count: u32, item: fn(u32) -> String| (0..count).map(item).collect::<String>();

    let patterns = |count| {
        Docx::new(p("Mưa.")).numbering(&repeat(count, |id| {
            format!(r#"<w:abstractNum w:abstractNumId="{id}"/>"#)
        }))
    };
    let lists = |count| {
        Docx::new(p("Mưa.")).numbering(&repeat(count, |id| format!(r#"<w:num w:numId="{id}"/>"#)))
    };
    let styles = |count| {
        let mut docx = Docx::new(p("Mưa."));
        docx.styles = repeat(count, |id| format!(r#"<w:style w:styleId="{id}"/>"#));
        docx
    };
    for (name, few, many) in [
        ("patterns", patterns(100), patterns(5_000)),
        ("lists", lists(100), lists(12_000)),
        ("styles", styles(100), styles(12_000)),
    ] {
        assert!(read(&few).is_ok(), "{name}");
        assert_eq!(failure(read(&many)), unreadable("limit"), "{name}");
    }
    // Mọi kiểu con chép số danh sách rất dài của kiểu cha.
    let mut docx = Docx::new(p("Mưa."));
    docx.styles = format!(
        r#"<w:style w:styleId="a"><w:numId w:val="{}"/></w:style>"#,
        "7".repeat(20_000)
    ) + &repeat(200, |id| {
        format!(r#"<w:style w:styleId="b{id}"><w:basedOn w:val="a"/></w:style>"#)
    });
    assert_eq!(failure(read(&docx)), unreadable("limit"));
}
