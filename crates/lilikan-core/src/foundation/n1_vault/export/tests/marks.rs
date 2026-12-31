//! Gạch chân, gạch ngang, liên kết và nội dung lạ trong bản xuất (phiếu P-F07).

use super::*;

const SITE: &str = "https://lilikan.vn";

fn marked(value: &str, marks: &[Value]) -> Value {
    json!({ "type": "text", "text": value, "marks": marks })
}

fn typed(name: &str) -> Value {
    json!({ "type": name })
}

fn link(href: &str) -> Value {
    json!({ "type": "link", "attrs": { "href": href } })
}

fn line_break() -> Value {
    typed("hardBreak")
}

fn lines(blocks: Vec<Vec<Value>>) -> Value {
    doc(blocks
        .into_iter()
        .map(|children| paragraph("p", children))
        .collect())
}

fn exported(content: Value) -> String {
    let markdown = to_markdown("Ra khơi", content).unwrap();
    markdown
        .strip_prefix("# Ra khơi\n\n")
        .unwrap()
        .trim_end()
        .to_owned()
}

// Nghiệm thu P-F07: ca 3 và ca 7, dấu lồng nhau, qua chỗ xuống dòng, sát dấu câu; dấu ngoài
// dùng chung một cặp cho các nút kề. Đáp án byte được Pandoc đọc lại trong `expected.py`.
#[test]
fn exports_nested_and_adjacent_marks() {
    let (bold, italic) = (typed("bold"), typed("italic"));
    let (underline, strike) = (typed("underline"), typed("strike"));
    let site = link(SITE);
    assert_markdown(
        "mark_nesting",
        lines(vec![
            vec![
                marked("gió", std::slice::from_ref(&underline)),
                text(" "),
                marked("chướng", std::slice::from_ref(&strike)),
                text(" "),
                marked("trang", std::slice::from_ref(&site)),
            ],
            vec![marked(
                "đủ",
                &[
                    strike.clone(),
                    italic.clone(),
                    site.clone(),
                    underline.clone(),
                    bold.clone(),
                ],
            )],
            vec![
                marked("xem ", std::slice::from_ref(&site)),
                marked("trang", &[site.clone(), bold.clone()]),
                marked(" này", std::slice::from_ref(&site)),
            ],
            vec![
                marked("A", std::slice::from_ref(&underline)),
                marked("(b)", &[italic, underline.clone()]),
                marked("c", std::slice::from_ref(&underline)),
            ],
            vec![
                text("a"),
                marked("(b)", std::slice::from_ref(&strike)),
                text("c"),
            ],
            vec![
                text("a"),
                marked(" b ", std::slice::from_ref(&strike)),
                text("c"),
            ],
            vec![
                marked("một", &[site.clone(), underline.clone()]),
                line_break(),
                marked("hai", &[site.clone(), underline.clone()]),
            ],
            vec![
                marked("a", &[link("https://a.vn")]),
                marked("b", &[link("https://b.vn")]),
            ],
            vec![text("!"), marked("a", &[site])],
            vec![marked("a", &[bold, strike.clone()]), text("b")],
            vec![text("a~"), marked("b", &[strike])],
            vec![text("Ký: "), marked("   ", &[underline]), text(".")],
        ]),
    );
}

// Nghiệm thu P-F07: ca 7, chữ trông giống dấu vẫn là chữ khi đọc lại.
#[test]
fn escapes_text_that_looks_like_marks() {
    assert_markdown(
        "mark_literals",
        lines(vec![
            vec![text("~~x~~ <u>y</u> [a](https://a.vn) ~5")],
            vec![text("~~~ a")],
        ]),
    );
}

// Nghiệm thu P-F07: ca 7, địa chỉ có ngoặc, khoảng trắng, `\`, `<`, thực thể đọc lại đúng từng ký tự.
#[test]
fn escapes_labels_and_addresses() {
    let one = |label: &str, href: &str| vec![marked(label, &[link(href)])];
    assert_markdown(
        "link_addresses",
        lines(vec![
            one("[a](b)", SITE),
            one("gió", "https://vi.wikipedia.org/wiki/Gió_(thơ)"),
            one("a", "https://a.vn/?a=1&copy;=2&b=3"),
            one("a", "https://a.vn/x\\y"),
            one("a", "https://a.vn/a b<c>"),
            one("a", " mailto:lan@a.vn\n"),
            one("a", "HTTPS://A.vn"),
        ]),
    );
}

// Nghiệm thu P-F07: ca 5, địa chỉ ngoài `http`, `https`, `mailto` thì bỏ liên kết, giữ chữ và dấu khác.
#[test]
fn drops_unsafe_addresses_but_keeps_text() {
    for href in [
        "javascript:alert(1)",
        "java\tscript:alert(1)",
        "https://a.vn/\u{1}",
        "file:///C:/a.txt",
        "ftp://a.vn",
        "tel:113",
        "sms:113",
        "chuong-2.md",
        "#moc",
        "",
        " ",
        "https://",
        "mailto:",
    ] {
        let content = lines(vec![vec![
            text("a"),
            marked("b", &[link(href)]),
            marked("c", &[link(href), typed("bold")]),
        ]]);
        assert_eq!(exported(content), "ab**c**", "{href:?}");
    }
    let bare = marked("b", &[typed("link")]);
    assert_eq!(exported(lines(vec![vec![text("a"), bare]])), "ab");
}

// Nghiệm thu P-F07: ca 9, dấu lạ, khối lạ, nút lạ trong dòng: xuất tệp và sao chép đều ra đủ chữ.
#[test]
fn exports_all_text_of_unknown_content() {
    let item = |children: Vec<Value>| json!({ "type": "listItem", "content": children });
    let content = doc(vec![
        paragraph(
            "mark",
            vec![
                text("Gió "),
                marked("chướng", &[typed("highlight"), typed("bold")]),
                json!({ "type": "mention", "text": " về", "marks": [typed("italic")] }),
                json!({ "type": "footnote", "content": [
                    paragraph("n1", vec![text(" bến")]),
                    paragraph("n2", vec![text("cũ")]),
                ] }),
                text("."),
            ],
        ),
        json!({ "type": "bulletList", "content": [
            item(vec![
                paragraph("a", vec![text("gạo")]),
                json!({ "type": "bulletList", "content": [item(vec![paragraph("b", vec![text("nếp")])])] }),
            ]),
            item(vec![typed("sceneBreak"), paragraph("c", vec![marked("muối", &[typed("strike")])])]),
        ] }),
        json!({ "type": "codeBlock", "attrs": { "id": "code" }, "content": [text("mã "), typed("widget"), text("đây")] }),
        json!({ "type": "caption", "text": "Chú thích ảnh" }),
        json!({ "type": "heading", "attrs": { "id": "h", "level": 4 }, "content": [text("Cấp bốn")] }),
        typed("image"),
        paragraph("end", vec![text("Hết.")]),
    ]);
    let expected = "# Chương 2: Ra khơi?\n\nGió **chướng** *về* bến\\\ncũ.\n\ngạo\n\nnếp\n\n* * *\n\n~~muối~~\n\nmã đây\n\nChú thích ảnh\n\nCấp bốn\n\nHết.\n";

    let fixture = StoryFixture::new();
    let chapter = fixture.second;
    save(&fixture.vault, fixture.context_id, chapter.doc_id, content);
    let mut request = fixture.request();
    request.scope = ExportScope::Chapter(chapter.chapter_id);
    assert_eq!(fixture.run(request).item_count, 1);
    let file = fs::read_to_string(fixture.output.join("002-Chương 2 Ra khơi.md")).unwrap();
    assert_eq!(file, expected);

    let revision = fixture
        .vault
        .read(DbFile::Workspace, |conn| {
            Ok(read_main_tip(conn, fixture.context_id, chapter.doc_id)?.revision_id)
        })
        .unwrap();
    let copied = fixture
        .vault
        .chapter_markdown(fixture.context_id, chapter.doc_id, revision)
        .unwrap();
    assert_eq!(copied.markdown, expected);
}

// Nghiệm thu P-F07: ca 9 (hồi quy, xanh trên mã cũ), cây hỏng thật vẫn báo lỗi thay vì xuất thiếu chữ.
#[test]
fn still_rejects_malformed_trees() {
    for content in [
        json!(null),
        json!({ "type": "paragraph", "content": [] }),
        json!({ "type": "doc" }),
        json!({ "type": "doc", "content": "a" }),
        json!({ "type": "doc", "content": ["a"] }),
        json!({ "type": "doc", "content": [{ "content": [] }] }),
        lines(vec![vec![json!({ "type": "text" })]]),
        doc(vec![json!({ "type": "paragraph", "content": "a" })]),
    ] {
        let error = to_markdown("Ra khơi", content.clone()).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{content}");
    }
}
