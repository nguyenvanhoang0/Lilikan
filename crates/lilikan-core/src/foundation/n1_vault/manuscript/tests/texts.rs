//! Markdown và văn bản thuần: ca 9 (một tệp), ca 5, 6, 10.

use super::{super::model::Inline, *};
use crate::foundation::n1_vault::export::markdown::to_markdown;

fn markdown(text: &str) -> Manuscript {
    read_bytes(text, "Mùa gió.md").unwrap()
}

fn text(bytes: impl Into<Vec<u8>>) -> Vec<String> {
    whole(&read_bytes(bytes, "Mùa gió.txt").unwrap())
}

// Nghiệm thu P-G34, ca 9: một tệp có nhiều dòng `#` tách như `.docx`; một dòng `#` là một Chương.
#[test]
fn splits_one_markdown_file_on_headings() {
    let many = markdown("# Chương 1: Lũ\n\nMưa.\n\n## Sáng\n\nTạnh.\n\n# Chương 2\n\nNắng.\n");
    let split = suggested(&many);
    assert_eq!(titles(&split), [Some("Lũ"), None]);
    assert_eq!(
        lines(&many, &split.chapters[0]),
        ["Mưa.", "## Sáng", "Tạnh."]
    );

    let one = markdown("# Cầu Bến Gió\n\n## Sáng\n\nMưa.\n\n## Chiều\n\nTạnh.\n");
    let split = suggested(&one);
    assert_eq!(titles(&split), [Some("Cầu Bến Gió")]);

    let nested = markdown("# Mùa gió\n\n## Chương 1\n\nMưa.\n\n## Chương 2\n\nTạnh.\n");
    let split = suggested(&nested);
    assert_eq!((split.volumes.len(), split.chapters.len()), (1, 2));
}

// Nghiệm thu P-G34, ca 5, 6 với Markdown viết tay: dấu nhấn, danh sách, dấu ngăn cảnh.
#[test]
fn reads_handwritten_markdown() {
    let manuscript = markdown(
        "Dòng một\ndòng hai  \ndòng ba\\\ndòng bốn\n\n***\n\n---\n\n#\n\n- gạo\n- muối\n\n3. đường\n4. mắm\n\n\
         **đậm** _nghiêng_ ***cả hai*** 2*3*4 snake_case **hở\n\n> trích [chữ](http://a) `mã` &copy; &amp;\n\nNăm ấy\n1990. lũ lớn\n",
    );
    assert_eq!(
        whole(&manuscript),
        [
            "Dòng một dòng hai/dòng ba/dòng bốn",
            "***",
            "***",
            "***",
            "- gạo",
            "- muối",
            "3. đường",
            "4. mắm",
            "**đậm** *nghiêng* ***cả hai*** 2*3*4 snake_case **hở",
            "> trích [chữ](http://a) `mã` &copy; &",
            "Năm ấy 1990. lũ lớn",
        ]
    );
    assert_eq!(manuscript.report.count(Loss::ListItem), 4);
}

// Dấu nhấn lồng nhau, dính nhau: theo ví dụ ở CommonMark 0.31.2 §6.2.
#[test]
fn pairs_emphasis_like_commonmark() {
    for (source, expected) in [
        ("*foo**bar*", "*foo**bar*"),
        ("foo***bar***baz", "foo***bar***baz"),
        ("***foo** bar*", "***foo**** bar*"),
        ("*foo **bar***", "*foo ****bar***"),
        ("**foo*", "**foo*"),
        ("* a *", "- a *"),
        ("пристаням_стремятся_", "пристаням_стремятся_"),
    ] {
        assert_eq!(whole(&markdown(source)), [expected], "{source}");
    }
    let manuscript = markdown("*foo**bar*");
    let [Inline::Text { text, marks }] = manuscript.blocks[0].content.as_slice() else {
        panic!("{:?}", manuscript.blocks[0]);
    };
    assert_eq!((text.as_str(), marks.italic), ("foo**bar", true));
}

// So từng ký tự kèm dấu nhấn. Khoảng trắng không mang dấu: bản xuất đẩy nó ra ngoài cặp dấu.
fn characters(content: &Value) -> Vec<(String, Vec<(char, String)>)> {
    let mut blocks: Vec<_> = content["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| {
            let kind = format!("{}{}", block["type"], block["attrs"]["level"]);
            let mut characters = Vec::new();
            for inline in block["content"].as_array().into_iter().flatten() {
                match inline["text"].as_str() {
                    Some(text) => characters.extend(text.chars().map(|character| {
                        let marks = if character.is_whitespace() || inline["marks"].is_null() {
                            String::new()
                        } else {
                            inline["marks"].to_string()
                        };
                        (character, marks)
                    })),
                    None => characters.push(('\n', String::new())),
                }
            }
            (kind, characters)
        })
        .collect();
    // Dòng trống ở cuối tệp bị bản xuất cắt.
    while blocks
        .last()
        .is_some_and(|(kind, text)| kind == "\"paragraph\"null" && text.is_empty())
    {
        blocks.pop();
    }
    blocks
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    fn inline(&mut self) -> Vec<Value> {
        const PIECES: [&str; 40] = [
            "đêm", "a", "ế", "*", "**", "_", "#", "-", "+", "1.", "12)", ".", ")", " ", " ", "  ",
            "\t", "<", ">", "&", ";", "&amp;", "&#32;", "`", "~~~", "=", "\\", "[", "]", "«", "”",
            "|", "€", "漢", "😀", "<br>", "<!---->", "!", "***", "---",
        ];
        (0..self.below(5))
            .map(|_| {
                if self.below(6) == 0 {
                    return json!({ "type": "hardBreak" });
                }
                let text: String = (0..1 + self.below(5))
                    .map(|_| PIECES[self.below(PIECES.len())])
                    .collect();
                let marks: Vec<Value> = ["bold", "italic"]
                    .into_iter()
                    .filter(|_| self.below(3) == 0)
                    .map(|mark| json!({ "type": mark }))
                    .collect();
                if marks.is_empty() {
                    json!({ "type": "text", "text": text })
                } else {
                    json!({ "type": "text", "text": text, "marks": marks })
                }
            })
            .collect()
    }

    fn document(&mut self) -> Value {
        let blocks: Vec<Value> = (0..1 + self.below(6))
            .map(|_| match self.below(8) {
                0 => json!({ "type": "sceneBreak" }),
                1 => json!({ "type": "heading", "attrs": { "level": 2 + self.below(2), "id": "h" }, "content": self.inline() }),
                2 => json!({ "type": "paragraph", "attrs": { "id": "e" } }),
                _ => json!({ "type": "paragraph", "attrs": { "id": "p" }, "content": self.inline() }),
            })
            .collect();
        json!({ "type": "doc", "content": blocks })
    }
}

// Nghiệm thu P-G34, ca 9: tệp Lilikan xuất ra (P-A19) nhập lại đúng từng ký tự và dấu nhấn.
#[test]
fn round_trips_exported_markdown() {
    let mut random = Random(0x34_2026);
    for round in 0..5_000 {
        let original = random.document();
        let exported = to_markdown("Đò *đêm* #1", original.clone()).unwrap();
        let manuscript = markdown(&exported);
        let split = split(&manuscript, SplitBy::Heading(1)).unwrap();
        assert_eq!(split.chapters.len(), 1, "{exported}");
        let chapter = &split.chapters[0];
        assert_eq!(chapter.title.as_deref(), Some("Đò *đêm* #1"));
        let mut expected = characters(&original);
        // Đoạn rỗng ở hai đầu Chương được dọn.
        while expected.first().is_some_and(|(kind, text)| {
            kind == "\"paragraph\"null"
                && text.iter().all(|(character, _)| character.is_whitespace())
        }) {
            expected.remove(0);
        }
        while expected.last().is_some_and(|(kind, text)| {
            kind == "\"paragraph\"null"
                && text.iter().all(|(character, _)| character.is_whitespace())
        }) {
            expected.pop();
        }
        let actual =
            characters(&serde_json::to_value(manuscript.chapter_content(chapter)).unwrap());
        assert_eq!(actual, expected, "round {round}: {original}\n{exported}");
    }
}

// Nghiệm thu P-G34, ca 10: bảng mã theo BOM, xuống dòng CRLF, ba cách chia đoạn.
#[test]
fn decodes_text_and_finds_paragraphs() {
    let story = "Chương 1\r\n\r\nĐêm ấy gió về.\r\n\r\n* * *\r\n\r\nMưa.\r\n";
    let expected = ["Đêm ấy gió về.", "***", "Mưa."];
    let wide = |mark: [u8; 2], unit: fn(u16) -> [u8; 2]| -> Vec<u8> {
        mark.into_iter()
            .chain(story.encode_utf16().flat_map(unit))
            .collect()
    };
    for bytes in [
        story.as_bytes().to_vec(),
        [b"\xEF\xBB\xBF", story.as_bytes()].concat(),
        wide([0xFF, 0xFE], u16::to_le_bytes),
        wide([0xFE, 0xFF], u16::to_be_bytes),
        story.replace("\r\n", "\r").into_bytes(),
    ] {
        assert_eq!(text(bytes), expected);
    }
    // Mỗi dòng một đoạn; dòng trống ở giữa là khoảng nghỉ tác giả để.
    assert_eq!(
        text("Đêm ấy gió về.\nMá thắp đèn.\n\n  Sáng ra nước lớn.\nChợ tan."),
        [
            "Đêm ấy gió về.",
            "Má thắp đèn.",
            "",
            "Sáng ra nước lớn.",
            "Chợ tan."
        ]
    );
}

// Bản ngắt dòng cứng ở `width` cột như trình gửi thư cũ.
fn wrap(paragraph: &str, width: usize) -> String {
    let mut lines = vec![String::new()];
    for word in paragraph.split(' ') {
        let last = lines.last_mut().unwrap();
        if last.is_empty() {
            last.push_str(word);
        } else if last.chars().count() + 1 + word.chars().count() <= width {
            last.push(' ');
            last.push_str(word);
        } else {
            lines.push(word.into());
        }
    }
    lines.join("\n")
}

// Nghiệm thu P-G34, ca 10: dòng bị ngắt cứng ở 80 cột thì nối lại, có hay không có dòng trống.
#[test]
fn joins_hard_wrapped_lines() {
    let first = "Đêm ấy gió về trên bến đò cũ, người lái ngồi im nghe nước vỗ mạn thuyền. Má thắp đèn dầu ngó ra sông chờ con trăng lên khỏi rặng dừa. Tiếng chuông chùa vọng lại rất xa, chợ nổi tan từ sớm chỉ còn mùi bùn.";
    let second = "Sáng ra nước lớn, ghe hàng bông từ miệt trên đổ về kín cả khúc sông, người mua kẻ bán gọi nhau ơi ới tới lúc mặt trời lên quá ngọn bần mới vãn.";
    for gap in ["\n\n", "\n"] {
        let source = format!(
            "Chương 1{gap}{}{gap}{}\n\nChương 2\n\n{}",
            wrap(first, 80),
            wrap(second, 80),
            wrap(first, 80)
        );
        let manuscript = read_bytes(source, "a.txt").unwrap();
        let split = suggested(&manuscript);
        assert_eq!(split.chapters.len(), 2);
        assert_eq!(lines(&manuscript, &split.chapters[0]), [first, second]);
        assert_eq!(lines(&manuscript, &split.chapters[1]), [first]);
    }
    // Đoạn ngắn, mỗi dòng một đoạn, dài xấp xỉ nhau: không được nối.
    let short = [
        "Anh đi rồi, bến sông vắng tanh.",
        "Má đứng ngó theo tới khuất ghe.",
        "Em không dám hỏi thêm một câu.",
    ];
    assert_eq!(text(short.join("\n")), short);
    // Chữ Hán không chèn khoảng trắng ở chỗ nối.
    let han = "雨".repeat(95);
    let rows: Vec<String> = han
        .chars()
        .collect::<Vec<_>>()
        .chunks(40)
        .map(|row| row.iter().collect())
        .collect();
    assert_eq!(text(rows.join("\n")), [han]);
}

// Bất biến 5: đoạn đầy dấu nhấn lẻ, tệp toàn dòng trống vẫn xong ngay, đủ chữ.
#[test]
fn hostile_markdown_stays_linear() {
    let started = std::time::Instant::now();
    for piece in ["*a ", "a* ", "_a*b_", "***a", "*a **b* ", "[", "\\", "&"] {
        let source = piece.repeat(200_000 / piece.len());
        markdown(&source);
    }
    markdown(&"*".repeat(500_000));
    markdown(&"\n".repeat(500_000));
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}
