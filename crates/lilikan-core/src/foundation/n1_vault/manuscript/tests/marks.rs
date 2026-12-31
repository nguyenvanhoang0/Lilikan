//! Gạch chân, gạch ngang, liên kết khi nhập Word và Markdown (phiếu P-F07, Phần 2).

use super::{
    texts::{Random, assert_round_trip},
    *,
};

const SITE: &str = "https://lilikan.vn";

fn markdown(text: &str) -> Manuscript {
    read_bytes(text, "Mùa gió.md").unwrap()
}

fn piece(properties: &str, text: &str) -> String {
    format!(r#"<w:r><w:rPr>{properties}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>"#)
}

fn hyperlink(attributes: &str, content: &str) -> String {
    format!("<w:hyperlink {attributes}>{content}</w:hyperlink>")
}

/// Trường nhiều phần như Word ghi; mã trường bị cắt đôi giữa hai `w:r`.
fn field(code: &str, result: &str) -> String {
    let mark = |kind: &str| format!(r#"<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>"#);
    let (head, tail) = code.split_at(code.len() / 2);
    let code = |part: &str| {
        format!(r#"<w:r><w:instrText xml:space="preserve">{part}</w:instrText></w:r>"#)
    };
    mark("begin") + &code(head) + &code(tail) + &mark("separate") + result + &mark("end")
}

const LINK_STYLES: &str = r#"<w:style w:type="character" w:styleId="Siuktni"><w:name w:val="Hyperlink"/><w:rPr><w:color w:val="0563C1"/><w:u w:val="single"/></w:rPr></w:style>
<w:style w:type="character" w:styleId="Gach"><w:name w:val="Gạch"/><w:rPr><w:u w:val="dotted"/><w:strike/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="ThuGach"><w:name w:val="Thư gạch"/><w:rPr><w:u w:val="single"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="DeMucGach"><w:name w:val="heading 2"/><w:rPr><w:u w:val="single"/><w:strike/></w:rPr></w:style>"#;

fn linked(body: String) -> Docx {
    let mut docx = Docx::new(body)
        .link("web", SITE)
        .link("file", "file:///C:/ban%20thao.docx")
        .link("ftp", "ftp://a.vn/x");
    docx.styles.push_str(LINK_STYLES);
    docx
}

fn assert_nothing_lost(manuscript: &Manuscript) {
    for loss in [Loss::Underline, Loss::Strikethrough, Loss::Link] {
        assert_eq!(manuscript.report.count(loss), 0, "{loss:?}");
    }
}

// Nghiệm thu P-F07: N1, Word có gạch chân, gạch ngang, liên kết `https` thì giữ đủ, không kể là mất.
#[test]
fn keeps_underline_strike_and_links_from_word() {
    let body = format!(
        "<w:p>{}{}{}{}</w:p><w:p>{}</w:p>",
        piece(r#"<w:u w:val="double"/>"#, "chân"),
        piece("<w:strike/>", "ngang"),
        piece("<w:dstrike/>", " đôi"),
        piece(r#"<w:u w:val="none"/><w:strike w:val="0"/>"#, " thường"),
        hyperlink(
            r#"r:id="web""#,
            &(piece(r#"<w:rStyle w:val="Siuktni"/>"#, "trang ")
                + &piece(
                    r#"<w:rStyle w:val="Siuktni"/><w:b/><w:i/><w:u w:val="single"/><w:strike/>"#,
                    "nhà"
                )),
        ) + &piece("", " này"),
    );
    let manuscript = linked(body).read().unwrap();
    assert_eq!(
        whole(&manuscript),
        [
            "<u>chân</u>~~ngang đôi~~ thường".to_owned(),
            format!("[trang ]({SITE})[***<u>~~nhà~~</u>***]({SITE}) này"),
        ]
    );
    assert_nothing_lost(&manuscript);
}

// Nghiệm thu P-F07: N1, dấu khai ở kiểu chữ, kiểu đoạn được giữ như đậm nghiêng; kiểu đề mục
// vốn có gạch thì không tính.
#[test]
fn keeps_marks_inherited_from_word_styles() {
    let body = format!(
        "<w:p>{}</w:p>",
        piece(r#"<w:rStyle w:val="Gach"/>"#, "kiểu chữ")
    ) + &styled("ThuGach", "kiểu đoạn")
        + &format!(
            r#"<w:p><w:pPr><w:pStyle w:val="ThuGach"/></w:pPr>{}{}</w:p>"#,
            piece(r#"<w:rStyle w:val="Gach"/>"#, "cả hai"),
            piece(r#"<w:u w:val="none"/>"#, " tắt"),
        )
        + &styled("DeMucGach", "Đề mục");
    assert_eq!(
        whole(&linked(body).read().unwrap()),
        [
            "<u>~~kiểu chữ~~</u>",
            "<u>kiểu đoạn</u>",
            "<u>~~cả hai~~</u> tắt",
            "## Đề mục",
        ]
    );
}

// Nghiệm thu P-F07: N1, liên kết ghi bằng mã trường, tách neo, trong chú thích có quan hệ riêng.
#[test]
fn keeps_links_from_fields_and_notes() {
    let long = format!("https://a.vn/{}", "x".repeat(400));
    let body = format!(
        "<w:p>{}{}</w:p><w:p>{}</w:p><w:p>{}</w:p><w:p>{}</w:p><w:p>{}</w:p>",
        field(
            r#" HYPERLINK "https://a.vn/?x=1&amp;y=2" \o "ghi chú" "#,
            &run("trường")
        ),
        run(" sau"),
        field(
            r#"hyperlink \t "_blank" "https://a.vn" \l "muc 2""#,
            &run("neo")
        ),
        hyperlink(r#"r:id="web" w:anchor="dau""#, &run("neo")),
        r#"<w:fldSimple w:instr=" HYPERLINK mailto:lan@a.vn ">"#.to_owned()
            + &run("thư")
            + "</w:fldSimple>"
            + &run(" sau"),
        field(&format!(r#"HYPERLINK "{long}""#), &run("dài")),
    ) + r#"<w:p><w:r><w:t>Chợ</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r></w:p>"#;
    let note = format!(
        r#"<w:footnote w:id="1"><w:p>{}</w:p></w:footnote>"#,
        hyperlink(r#"r:id="web""#, &run("nguồn"))
    );
    let manuscript = linked(body)
        .notes("footnotes", &note)
        .part(
            "word/_rels/footnotes.xml.rels",
            relationships(&external("web", "http://nguon.vn")),
        )
        .read()
        .unwrap();
    assert_eq!(
        whole(&manuscript),
        [
            "[trường](https://a.vn/?x=1&y=2) sau",
            "[neo](https://a.vn#muc 2)",
            "[neo](https://lilikan.vn#dau)",
            "[thư](mailto:lan@a.vn) sau",
            &format!("[dài]({long})"),
            "Chợ[1]",
            "[1] [nguồn](http://nguon.vn)",
        ]
    );
    assert_nothing_lost(&manuscript);
}

// Nghiệm thu P-F07: N2, liên kết trỏ `file:`, `ftp:`, dấu trang thì giữ chữ, bỏ liên kết, kể ra;
// gạch chân của kiểu «Hyperlink» đi theo liên kết. Ca này đòi giữ liên kết `https` đứng cạnh.
#[test]
fn drops_and_reports_other_links_from_word() {
    let styled_run = |text: &str| piece(r#"<w:rStyle w:val="Siuktni"/>"#, text);
    let body = format!(
        "<w:p>{}{}{}{}{}{}{}</w:p>",
        hyperlink(r#"r:id="file""#, &styled_run("tệp ")),
        hyperlink(r#"r:id="ftp""#, &styled_run("kho ")),
        hyperlink(r#"w:anchor="_Moc1""#, &styled_run("mốc ")),
        hyperlink(r#"r:id="khong-co""#, &styled_run("mất ")),
        field(r#"HYPERLINK \l "_Moc1""#, &styled_run("trường ")),
        field(r#"HYPERLINK "javascript:alert(1)""#, &styled_run("mã ")),
        hyperlink(r#"r:id="web""#, &styled_run("web")),
    );
    let manuscript = linked(body).read().unwrap();
    assert_eq!(
        whole(&manuscript),
        [format!("tệp kho mốc mất trường mã [web]({SITE})")]
    );
    assert_eq!(manuscript.report.count(Loss::Link), 6);
    assert_eq!(manuscript.report.count(Loss::Underline), 0);
}

// Nghiệm thu P-F07: N1 (ca kề bên), dấu nằm ở tên Chương không vào được tên thì vẫn kể ra.
#[test]
fn reports_marks_dropped_from_titles() {
    let title = format!(
        r#"<w:p><w:pPr><w:pStyle w:val="u1"/></w:pPr>{}{}</w:p>"#,
        piece(r#"<w:u w:val="single"/>"#, "Bến "),
        hyperlink(r#"r:id="web""#, &(run("đò") + &piece("<w:b/>", " cũ"))),
    );
    let manuscript = linked(title + &p("Mưa.")).read().unwrap();
    let split = suggested(&manuscript);
    assert_eq!(titles(&split), [Some("Bến đò cũ")]);
    assert_nothing_lost(&manuscript);
    assert_eq!(split.report.count(Loss::Underline), 1);
    assert_eq!(split.report.count(Loss::Link), 1);
}

// Nghiệm thu P-F07: N1, địa chỉ rất dài dùng cho nhiều đoạn chữ vẫn tính vào trần bộ nhớ.
#[test]
fn long_addresses_count_towards_the_memory_limit() {
    let limits = Limits {
        bytes: 1 << 20,
        ratio: 1_000_000,
        ..Limits::from_catalog().unwrap()
    };
    let read = |runs: usize| {
        let body: String = (0..runs)
            .map(|index| piece(if index % 2 == 0 { "<w:b/>" } else { "" }, "a"))
            .collect();
        let docx = Docx::new(format!("<w:p>{}</w:p>", hyperlink(r#"r:id="x""#, &body)))
            .link("x", &format!("https://a.vn/{}", "x".repeat(10_000)));
        read_with_limits(Cursor::new(docx.bytes()), "a.docx", limits)
    };
    assert!(read(10).is_ok());
    assert_eq!(failure(read(1_000)).0, "io.unreadable");
}

// Nghiệm thu P-F07: N3, Markdown viết tay có ba dấu, lồng nhau, qua chỗ xuống dòng.
#[test]
fn reads_marks_from_markdown() {
    for (source, expected) in [
        ("<u>gió</u> ~~chướng~~", "<u>gió</u> ~~chướng~~"),
        ("[trang](https://a.vn)", "[trang](https://a.vn)"),
        (
            "[trang]( <https://a.vn/a b\\>> 'tên' )",
            "[trang](https://a.vn/a b>)",
        ),
        (
            "[a](https://a.vn/b_(c)\\)?x&amp;y) *b*",
            "[a](https://a.vn/b_(c))?x&y) *b*",
        ),
        (
            "[x **đậm** <u>y</u>](mailto:a@b.vn)",
            "[x ](mailto:a@b.vn)[**đậm**](mailto:a@b.vn)[ ](mailto:a@b.vn)[<u>y</u>](mailto:a@b.vn)",
        ),
        ("<u>một\\\nhai</u>", "<u>một</u>/<u>hai</u>"),
        ("~~một  \nhai~~", "~~một~~/~~hai~~"),
        // Dấu ngoài nhãn không ghép với dấu trong nhãn.
        ("*a [b*](https://a.vn) c*", "*a *[*b**](https://a.vn)* c*"),
        (
            "[a [b](https://b.vn) c](https://a.vn)",
            "[a [b](https://b.vn) c](https://a.vn)",
        ),
    ] {
        let manuscript = markdown(source);
        assert_eq!(whole(&manuscript), [expected], "{source}");
        assert_nothing_lost(&manuscript);
    }
}

// Nghiệm thu P-F07: N3, địa chỉ không được phép thì giữ nhãn, bỏ liên kết, kể ra như khi đọc Word.
#[test]
fn drops_and_reports_other_links_from_markdown() {
    let manuscript = markdown(
        "[tệp](file:///a) [**mã**](javascript:alert\\(1\\)) [bên](chuong-2.md) [mốc](#a) [rỗng]()\n",
    );
    assert_eq!(whole(&manuscript), ["tệp **mã** bên mốc rỗng"]);
    assert_eq!(manuscript.report.count(Loss::Link), 5);
}

// Nghiệm thu P-F07: N3 (hồi quy, xanh trên mã cũ), dấu lẻ và dấu đã thoát vẫn là chữ.
#[test]
fn keeps_unpaired_marks_as_text() {
    for source in [
        "<u>hở",
        "đóng</u>",
        "~~hở",
        "~một~ 1~2 ngày",
        "~~~a~~~",
        "a ~~ b ~~ c",
        "[a] (https://a.vn)",
        "[a](https://a.vn",
        "[a](https://a.vn b)",
        "[a](<https://a.vn)",
        "[a](https://a.vn/(b)",
        "![ảnh](https://a.vn/a.png)",
        "a](https://a.vn)",
        "[a][b]",
    ] {
        let manuscript = markdown(&format!("x{source}"));
        assert_eq!(whole(&manuscript), [format!("x{source}")]);
        assert_eq!(manuscript.report.iter().count(), 0, "{source}");
    }
    let escaped = r"\~~a~~ \<u>b\</u> \[c](https://a.vn) !\[d](https://a.vn)";
    let plain = "~~a~~ <u>b</u> [c](https://a.vn) ![d](https://a.vn)";
    assert_eq!(whole(&markdown(escaped)), [plain]);
}

// Nghiệm thu P-F07: N3 (hồi quy, xanh trên mã cũ), đoạn đầy dấu mở mà không đóng vẫn xong ngay.
#[test]
fn hostile_brackets_stay_linear() {
    let started = std::time::Instant::now();
    for unit in [
        "[",
        "[a](",
        "[a](<b",
        "[a](b 'c",
        "[a](b \"c",
        "[a](b",
        "~~a",
        "<u>",
        "[<u>~~*",
        "]",
        "[]",
    ] {
        let source = unit.repeat(100_000);
        assert_eq!(markdown(&source).blocks.len(), 1);
    }
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}

fn typed(name: &str) -> Value {
    serde_json::json!({ "type": name })
}

fn link(href: &str) -> Value {
    serde_json::json!({ "type": "link", "attrs": { "href": href } })
}

const ADDRESSES: [&str; 6] = [
    SITE,
    "https://vi.wikipedia.org/wiki/Gió_(thơ)",
    "http://a.vn/a b\\c<d>)(?x=1&amp;y=[2]*_~~",
    "mailto:lan@a.vn",
    "https://a.vn/((",
    "https://a.vn/\\",
];

fn marks(names: usize, address: usize) -> Vec<Value> {
    let mut marks = Vec::new();
    if names & 1 != 0 {
        marks.push(link(ADDRESSES[address % ADDRESSES.len()]));
    }
    for (index, name) in ["bold", "italic", "underline", "strike"].iter().enumerate() {
        if names & (2 << index) != 0 {
            marks.push(typed(name));
        }
    }
    marks
}

fn text(value: &str, marks: Vec<Value>) -> Value {
    if marks.is_empty() {
        serde_json::json!({ "type": "text", "text": value })
    } else {
        serde_json::json!({ "type": "text", "text": value, "marks": marks })
    }
}

// Nghiệm thu P-F07: N3 và ca 3, mọi cặp tổ hợp dấu đứng cạnh nhau, có và không có chỗ xuống dòng,
// sát dấu câu, sát khoảng trắng: xuất rồi nhập lại còn nguyên.
#[test]
fn round_trips_every_pair_of_mark_sets() {
    let texts = [
        ("gió", "chướng", "về"),
        ("(a)", "«b»", "c"),
        ("a", "!", "[b]"),
        (" a ", " b", "c "),
        ("a~", "~b~~", "~"),
        ("*", "<u>", "</u>"),
        ("a", " ", "b"),
        ("😀", "€", "."),
    ];
    for (case, (first, second, last)) in texts.into_iter().enumerate() {
        for split in [false, true] {
            let blocks: Vec<Value> = (0..32 * 32)
                .map(|pair| {
                    let (one, two) = (pair % 32, pair / 32);
                    let mut content = vec![text(first, marks(one, pair))];
                    content.extend(split.then(|| typed("hardBreak")));
                    // Hai liên kết cạnh nhau khi cùng khi khác địa chỉ.
                    content.push(text(second, marks(two, pair + pair / 64 % 2)));
                    content.push(text(last, marks(one & two, pair)));
                    serde_json::json!({ "type": "paragraph", "attrs": { "id": "p" }, "content": content })
                })
                .collect();
            let document = serde_json::json!({ "type": "doc", "content": blocks });
            assert_round_trip(&document, &format!("texts {case}, split {split}"));
        }
    }
}

// Nghiệm thu P-F07: N3, tài liệu ngẫu nhiên có hạt cố định với đủ năm dấu.
#[test]
fn round_trips_random_documents_with_all_marks() {
    let mut random = Random(0xF07_2026);
    for round in 0..5_000 {
        let document = random.document(|random| {
            let names = random.below(32) & random.below(32);
            let address = random.below(ADDRESSES.len());
            marks(names, address)
        });
        assert_round_trip(&document, &format!("round {round}"));
    }
}

// Nghiệm thu P-F07: N3, khoảng trắng gạch chân (chỗ điền chữ) không mất dấu.
#[test]
fn round_trips_underlined_spaces() {
    let document = serde_json::json!({ "type": "doc", "content": [{
        "type": "paragraph", "attrs": { "id": "p" },
        "content": [text("  ", marks(8, 0)), text("Ký:", Vec::new()), text(" \t ", marks(8, 0))],
    }] });
    let exported = crate::foundation::n1_vault::export::markdown::to_markdown("A", document);
    let manuscript = markdown(&exported.unwrap());
    let split = split(&manuscript, SplitBy::Heading(1)).unwrap();
    assert_eq!(
        lines(&manuscript, &split.chapters[0]),
        ["<u>  </u>Ký:<u> \t </u>"]
    );
}
