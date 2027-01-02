//! Bộ thử theo Bảng ca của phiếu P-G34. Mẫu `.docx` dựng bằng mã, đúng cấu trúc Word sinh ra.

mod files;
mod layouts;
mod marks;
mod numbers;
mod rejects;
mod scale;
mod texts;
mod word;

use std::io::{Cursor, Write};

use serde_json::Value;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use super::*;

const NAMESPACES: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math""#;

/// Kiểu như Word tiếng Việt ghi: ID theo máy, tên dựng sẵn; «Đầu đề 2» không có cấp dàn ý.
const STYLES: &str = r#"<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:asciiTheme="minorHAnsi"/><w:sz w:val="22"/></w:rPr></w:rPrDefault></w:docDefaults>
<w:style w:type="paragraph" w:default="1" w:styleId="Binhthng"><w:name w:val="Normal"/></w:style>
<w:style w:type="paragraph" w:styleId="u1"><w:name w:val="heading 1"/><w:basedOn w:val="Binhthng"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="u2"><w:name w:val="Đầu đề 2"/><w:basedOn w:val="Binhthng"/><w:rPr><w:b/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="u3"><w:name w:val="heading 3"/><w:basedOn w:val="u2"/></w:style>
<w:style w:type="paragraph" w:styleId="TenChuong"><w:name w:val="Tên chương của tôi"/><w:basedOn w:val="u1"/></w:style>
<w:style w:type="paragraph" w:styleId="Mucluc1"><w:name w:val="toc 1"/><w:basedOn w:val="Binhthng"/></w:style>
<w:style w:type="paragraph" w:styleId="Thu"><w:name w:val="Thư"/><w:basedOn w:val="Binhthng"/><w:rPr><w:i/></w:rPr></w:style>
<w:style w:type="character" w:styleId="Nhan"><w:name w:val="Emphasis"/><w:rPr><w:i/></w:rPr></w:style>
<w:style w:type="table" w:styleId="Luoi"><w:name w:val="Table Grid"/><w:tblStylePr w:type="firstRow"><w:rPr><w:b/></w:rPr></w:tblStylePr></w:style>"#;

struct Docx {
    body: String,
    /// Quan hệ trỏ ra ngoài của thân tệp, như Word ghi cho liên kết.
    links: String,
    styles: String,
    parts: Vec<(&'static str, Vec<u8>)>,
}

impl Docx {
    fn new(body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            links: String::new(),
            styles: STYLES.into(),
            parts: Vec::new(),
        }
    }

    fn part(mut self, name: &'static str, content: impl Into<Vec<u8>>) -> Self {
        self.parts.push((name, content.into()));
        self
    }

    fn link(mut self, id: &str, target: &str) -> Self {
        self.links.push_str(&external(id, target));
        self
    }

    fn notes(self, kind: &'static str, content: &str) -> Self {
        let root = format!("<w:{kind} {NAMESPACES}>{content}</w:{kind}>");
        let name = if kind == "footnotes" {
            "word/footnotes.xml"
        } else {
            "word/endnotes.xml"
        };
        self.part(name, root)
    }

    fn numbering(self, content: &str) -> Self {
        self.part(
            "word/numbering.xml",
            format!("<w:numbering {NAMESPACES}>{content}</w:numbering>"),
        )
    }

    fn bytes(&self) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let relation = |target: &str| {
            let kind = target.trim_end_matches(".xml");
            format!(
                r#"<Relationship Id="r-{kind}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}" Target="{target}"/>"#
            )
        };
        let mut links = relation("styles.xml") + &self.links;
        for (name, _) in &self.parts {
            if let Some(name) = name
                .strip_prefix("word/")
                .filter(|name| !name.contains('/'))
            {
                links.push_str(&relation(name));
            }
        }
        let main = r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>"#;
        let mut add = |name: &str, content: &[u8]| {
            // Ảnh đã nén sẵn nên Word để nguyên; phần chữ thì nén.
            let method = if name.contains("media/") {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            };
            zip.start_file(
                name,
                SimpleFileOptions::default().compression_method(method),
            )
            .unwrap();
            zip.write_all(content).unwrap();
        };
        add("[Content_Types].xml", b"<Types/>");
        add("_rels/.rels", relationships(main).as_bytes());
        add(
            "word/document.xml",
            format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document {NAMESPACES}><w:body>{}<w:sectPr/></w:body></w:document>"#,
                self.body
            )
            .as_bytes(),
        );
        add(
            "word/_rels/document.xml.rels",
            relationships(&links).as_bytes(),
        );
        add(
            "word/styles.xml",
            format!("<w:styles {NAMESPACES}>{}</w:styles>", self.styles).as_bytes(),
        );
        for (name, content) in &self.parts {
            add(name, content);
        }
        zip.finish().unwrap().into_inner()
    }

    fn read(&self) -> Result<Manuscript, AppError> {
        read_bytes(self.bytes(), "Mua gio.docx")
    }
}

fn external(id: &str, target: &str) -> String {
    format!(
        r#"<Relationship Id="{id}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="{target}" TargetMode="External"/>"#
    )
}

fn relationships(links: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{links}</Relationships>"#
    )
}

fn read_bytes(bytes: impl Into<Vec<u8>>, name: &str) -> Result<Manuscript, AppError> {
    read_manuscript(Cursor::new(bytes.into()), name)
}

fn p(text: &str) -> String {
    format!("<w:p>{}</w:p>", run(text))
}

/// Word chia một câu thành nhiều `w:r` vì kiểm chính tả và lượt sửa.
fn run(text: &str) -> String {
    let middle = text.chars().count() / 2;
    let head: String = text.chars().take(middle).collect();
    let tail: String = text.chars().skip(middle).collect();
    format!(
        r#"<w:r w:rsidR="00A1"><w:t xml:space="preserve">{head}</w:t></w:r><w:proofErr w:type="spellStart"/><w:r><w:t xml:space="preserve">{tail}</w:t></w:r>"#
    )
}

fn styled(style: &str, text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr>{}</w:p>"#,
        run(text)
    )
}

fn h1(text: &str) -> String {
    styled("u1", text)
}

/// Nội dung một Chương dưới dạng JSON, đã qua schema của editor và có ID đoạn riêng.
fn content(manuscript: &Manuscript, chapter: &SplitChapter) -> Value {
    static SCHEMA: std::sync::LazyLock<jsonschema::Validator> = std::sync::LazyLock::new(|| {
        let schema = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../app/src/lib/editor/content-schema.json"
        )))
        .unwrap();
        jsonschema::validator_for(&schema).unwrap()
    });
    let value = serde_json::to_value(manuscript.chapter_content(chapter, false)).unwrap();
    if let Err(error) = SCHEMA.validate(&value) {
        panic!("{error}: {value}");
    }
    let mut ids = std::collections::HashSet::new();
    for block in value["content"].as_array().unwrap() {
        if let Some(id) = block["attrs"]["id"].as_str() {
            assert!(ids.insert(id.to_owned()), "duplicate block id");
        }
    }
    value
}

/// Mỗi khối một dòng gọn: `## đề mục`, `***`, `/` là xuống dòng mềm; mỗi nút chữ có cặp dấu riêng
/// như Markdown, theo thứ tự trong JSON.
fn lines(manuscript: &Manuscript, chapter: &SplitChapter) -> Vec<String> {
    let value = content(manuscript, chapter);
    value["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| {
            if block["type"] == "sceneBreak" {
                return "***".into();
            }
            let mut line = match block["attrs"]["level"].as_u64() {
                Some(level) => "#".repeat(level as usize) + " ",
                None => String::new(),
            };
            for inline in block["content"].as_array().into_iter().flatten() {
                let Some(text) = inline["text"].as_str() else {
                    line.push('/');
                    continue;
                };
                let (mut open, mut close) = (String::new(), String::new());
                for mark in inline["marks"].as_array().into_iter().flatten() {
                    let href = mark["attrs"]["href"].as_str().unwrap_or_default();
                    let (start, end) = match mark["type"].as_str().unwrap() {
                        "bold" => ("**", "**".to_owned()),
                        "italic" => ("*", "*".to_owned()),
                        "underline" => ("<u>", "</u>".to_owned()),
                        "strike" => ("~~", "~~".to_owned()),
                        "link" => ("[", format!("]({href})")),
                        other => panic!("{other}"),
                    };
                    open.push_str(start);
                    close.insert_str(0, &end);
                }
                line.push_str(&format!("{open}{text}{close}"));
            }
            line
        })
        .collect()
}

fn whole(manuscript: &Manuscript) -> Vec<String> {
    lines(
        manuscript,
        &split(manuscript, SplitBy::Whole).unwrap().chapters[0],
    )
}

/// Bất biến 1: mỗi khối nằm ở đúng một chỗ (tên hoặc thân), trừ đoạn rỗng và dấu ngăn thừa.
fn assert_covers_every_block(manuscript: &Manuscript, by: SplitBy) {
    let split = split(manuscript, by.clone()).unwrap();
    let mut places = vec![0; manuscript.blocks.len()];
    for chapter in &split.chapters {
        content(manuscript, chapter);
        for index in chapter.blocks.clone() {
            places[index] += 1;
        }
        for title in &chapter.titles {
            places[title.block] += 1;
        }
    }
    let limits = Limits::from_catalog().unwrap();
    let plan = super::plan::Plan::of_one(manuscript, &by, limits).unwrap();
    let volumes: Vec<usize> = plan.files[0]
        .pieces
        .iter()
        .filter(|piece| piece.volume)
        .filter_map(|piece| piece.head)
        .collect();
    for (index, (block, places)) in manuscript.blocks.iter().zip(places).enumerate() {
        let volume = volumes.contains(&index);
        assert!(
            places == 1 || (places == 0 && (block.text().trim().is_empty() || volume)),
            "{by:?}: {places} places for {block:?}"
        );
    }
}

fn suggested(manuscript: &Manuscript) -> Split {
    let suggestion = suggest_split(manuscript).unwrap();
    for option in &suggestion.options {
        assert_covers_every_block(manuscript, option.by.clone());
    }
    let split = split(manuscript, suggestion.recommended.clone()).unwrap();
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

fn titles(split: &Split) -> Vec<Option<&str>> {
    split
        .chapters
        .iter()
        .map(|chapter| chapter.title.as_deref())
        .collect()
}

/// Bất biến 1: chữ trần của mọi Chương, kể cả tên, theo thứ tự; bỏ khoảng trắng.
fn squeezed(text: &str) -> String {
    text.chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}

fn all_text(files: &[Manuscript], split: &Split) -> String {
    let mut text = String::new();
    let mut volume = None;
    for chapter in &split.chapters {
        if chapter.volume != volume {
            let next = chapter.volume.unwrap();
            let first = volume.map_or(0, |last: usize| last + 1);
            for volume in &split.volumes[first..=next] {
                text.push_str(volume.title.as_deref().unwrap_or_default());
            }
            volume = Some(next);
        }
        if !chapter.titles.iter().any(|title| title.keep_text) {
            text.push_str(chapter.title.as_deref().unwrap_or_default());
        }
        let value = content(&files[chapter.file], chapter);
        for block in value["content"].as_array().unwrap() {
            for inline in block["content"].as_array().into_iter().flatten() {
                text.push_str(inline["text"].as_str().unwrap_or_default());
            }
        }
    }
    squeezed(&text)
}

fn failure(result: Result<Manuscript, AppError>) -> (String, String) {
    let error = result.map(|_| ()).unwrap_err();
    let reason = error
        .detail
        .as_deref()
        .and_then(|detail| serde_json::from_str::<Value>(detail).ok())
        .and_then(|detail| Some(detail["reason"].as_str()?.to_owned()))
        .unwrap_or_default();
    (error.code, reason)
}
