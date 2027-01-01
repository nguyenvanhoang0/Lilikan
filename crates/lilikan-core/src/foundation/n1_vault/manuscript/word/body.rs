//! Đọc phần chữ (`document.xml`, `footnotes.xml`, `endnotes.xml`) thành danh sách khối.
//!
//! Bộ đọc đi một lượt theo luồng, không đệ quy. Hộp chữ nằm trong đoạn nên mỗi hộp có một
//! [`Flow`] riêng; chữ của nó đứng ngay sau đoạn neo.

use std::{
    collections::{HashMap, HashSet},
    io::{Read, Seek},
    rc::Rc,
    sync::Arc,
};

use quick_xml::events::BytesStart;

use super::{
    super::{
        label::is_scene_break,
        legacy::FontScan,
        limits::Budget,
        model::{Block, BlockKind, Inline, Loss, Marks, Report, finish, is_blank, push_text},
        rejected,
    },
    container::Container,
    links::{link_field, with_anchor},
    numbering::Numbering,
    styles::{ListRef, RunStyle, Style, Styles, is_centered, level, outline, outline_heading},
    xml::{Event, Xml, attribute, entity, toggle, value},
};
use crate::common::error::AppError;

/// Chú thích đã gặp, theo thứ tự chỗ dẫn đầu tiên trong thân tệp.
#[derive(Default)]
pub(super) struct Notes(HashMap<(&'static str, String), usize>);

impl Notes {
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    pub(super) fn has(&self, kind: &str) -> bool {
        self.0.keys().any(|(known, _)| *known == kind)
    }

    pub(super) fn index(&self, kind: &'static str, id: String) -> Option<usize> {
        self.0.get(&(kind, id)).copied()
    }

    fn insert(&mut self, kind: &'static str, id: String) -> usize {
        let next = self.0.len();
        *self.0.entry((kind, id)).or_insert(next)
    }
}

#[derive(Default)]
pub(super) struct Story {
    pub blocks: Vec<Block>,
    pub report: Report,
    pub fonts: FontScan,
    /// Khối của từng chú thích, theo `w:id`; chỉ có ở phần chú thích.
    pub notes: Vec<(String, Vec<Block>)>,
}

/// Đọc một phần chữ; `None` khi tệp không có phần đó.
pub(super) fn read_story<R: Read + Seek>(
    container: &mut Container<R>,
    part: &str,
    addresses: &HashMap<String, Arc<str>>,
    styles: &Styles,
    numbering: &mut Numbering,
    budget: &mut Budget,
    notes: &mut Notes,
) -> Result<Option<Story>, AppError> {
    // Trường mở mà không đóng thì mọi chữ sau nó bị coi là mã trường hay mục lục. Gặp vậy
    // thì đọc lại và coi trường là chữ thường, để tệp hỏng nhẹ không mất chữ.
    let progress = numbering.progress().clone();
    for follow_fields in [true, false] {
        let Some(reader) = container.part(part)? else {
            return Ok(None);
        };
        notes.0.clear();
        numbering.resume(&progress);
        let mut parser = Parser::new(styles, addresses, numbering, budget, notes, follow_fields);
        let mut xml = Xml::new(reader, part);
        loop {
            match xml.next()? {
                Event::Start(element) => parser.start(&element)?,
                Event::End(element) => parser.end(element.local_name().as_ref())?,
                Event::Text(text) if parser.wants_text() => {
                    parser.text.push_str(&text.xml10_content());
                }
                Event::CData(text) if parser.wants_text() => {
                    parser.text.push_str(&text.xml10_content());
                }
                Event::GeneralRef(reference) if parser.wants_text() => {
                    let character = entity(&reference)?;
                    parser.text.push(character);
                }
                Event::Eof => break,
                _ => {}
            }
        }
        if !parser.is_text_document {
            return Err(rejected(
                "wrong_format",
                format!("{part}: not a word processing document"),
            ));
        }
        if parser.fields.is_empty() {
            return parser.finish().map(Some);
        }
    }
    Err(rejected("wrong_format", "Unbalanced fields"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextMode {
    None,
    Text { preserve: bool },
    FieldCode,
}

/// Khối thuộc tính đang đọc; cùng một tên phần tử có nghĩa khác nhau ở mỗi khối.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Properties {
    None,
    Paragraph,
    /// `w:rPr` của dấu hết đoạn.
    ParagraphMark,
    Run,
    ContentControl,
}

#[derive(Default)]
struct Field {
    code: String,
    in_result: bool,
    contents: bool,
    // Liên kết của trường bên ngoài, trả lại khi trường liên kết này đóng.
    outer_link: Option<Option<Arc<str>>>,
}

struct Paragraph {
    style: Rc<Style>,
    style_id: Option<String>,
    outline: Option<u8>,
    list: ListRef,
    page_break: Option<bool>,
    centered: Option<bool>,
    // Dấu hết đoạn đã bị xóa ở Theo dõi thay đổi: đoạn nhập vào đoạn sau.
    joined: bool,
    section_break: bool,
    rule: bool,
    // Đã ra một phần trước ngắt trang ở giữa đoạn, hoặc có chữ thuộc mục lục đã bỏ.
    partial: bool,
    content: Vec<Inline>,
}

impl Paragraph {
    fn heading(&self) -> Option<u8> {
        match self.outline {
            Some(outline) => outline_heading(outline),
            None => self.style.heading,
        }
    }
}

#[derive(Clone, Default)]
struct Run {
    marks: Marks,
    hidden: bool,
    legacy: bool,
}

#[derive(Default)]
struct Row {
    content: Vec<Inline>,
    cells: usize,
    // Ô hiện tại đã có chữ: đoạn kế trong ô xuống dòng.
    filled: bool,
}

/// Một dòng chảy của chữ: thân tệp, một chú thích hoặc một hộp chữ.
#[derive(Default)]
struct Flow {
    blocks: Vec<Block>,
    paragraph: Option<Paragraph>,
    carried: Vec<Inline>,
    tables: usize,
    row: Option<Row>,
    boxes: Vec<Block>,
}

#[derive(Default)]
struct Shape {
    in_text: bool,
    boxes: usize,
    pictures: u64,
    rule: bool,
    // Dạng chữ của `w:r` chứa hộp, trả lại khi hộp đóng.
    outer: Run,
}

struct Parser<'a> {
    styles: &'a Styles,
    addresses: &'a HashMap<String, Arc<str>>,
    numbering: &'a mut Numbering,
    budget: &'a mut Budget,
    notes: &'a mut Notes,
    follow_fields: bool,
    is_text_document: bool,
    story: Story,
    flows: Vec<Flow>,
    // Số phần tử đang mở trong nhánh bị bỏ qua.
    skipped: usize,
    properties: Properties,
    direct: RunStyle,
    character_style: Option<String>,
    run: Run,
    mode: TextMode,
    text: String,
    fields: Vec<Field>,
    // Số trường đang che chữ: đang ở phần mã, hoặc là mục lục. Đếm sẵn để tệp mở hàng triệu
    // trường không làm chậm từng đoạn chữ.
    hiding_fields: usize,
    // Trường có thể mở trong một phần tử và đóng ở ngoài, nên liên kết của trường và của phần tử
    // giữ riêng. Có cả hai thì lấy của trường.
    field_link: Option<Arc<str>>,
    element_links: Vec<Option<Arc<str>>>,
    shapes: Vec<Shape>,
    // Mỗi `mc:AlternateContent` đang mở: đã lấy một nhánh chưa.
    alternatives: Vec<bool>,
    contents_control: bool,
    in_contents_lines: bool,
    headers: HashSet<String>,
    // Phiên âm của chữ Hán, Kana (`w:ruby`), ghi trong ngoặc sau chữ gốc.
    ruby: Option<(usize, String)>,
    note: Option<String>,
}

impl<'a> Parser<'a> {
    fn new(
        styles: &'a Styles,
        addresses: &'a HashMap<String, Arc<str>>,
        numbering: &'a mut Numbering,
        budget: &'a mut Budget,
        notes: &'a mut Notes,
        follow_fields: bool,
    ) -> Self {
        Self {
            styles,
            addresses,
            numbering,
            budget,
            notes,
            follow_fields,
            is_text_document: false,
            story: Story::default(),
            flows: vec![Flow::default()],
            skipped: 0,
            properties: Properties::None,
            direct: RunStyle::default(),
            character_style: None,
            run: Run::default(),
            mode: TextMode::None,
            text: String::new(),
            fields: Vec::new(),
            hiding_fields: 0,
            field_link: None,
            element_links: Vec::new(),
            shapes: Vec::new(),
            alternatives: Vec::new(),
            contents_control: false,
            in_contents_lines: false,
            headers: HashSet::new(),
            ruby: None,
            note: None,
        }
    }

    fn wants_text(&self) -> bool {
        self.mode != TextMode::None && self.skipped == 0
    }

    // Trong hình vẽ mà chưa vào hộp chữ: chỉ đếm ảnh, không đọc gì khác.
    fn in_drawing(&self) -> bool {
        self.shapes.last().is_some_and(|shape| !shape.in_text)
    }

    fn visible(&self) -> bool {
        self.hiding_fields == 0
    }

    fn flow(&mut self) -> &mut Flow {
        if self.flows.is_empty() {
            self.flows.push(Flow::default());
        }
        let last = self.flows.len() - 1;
        &mut self.flows[last]
    }

    fn add(&mut self, loss: Loss) {
        if self.visible() {
            self.story.report.add(loss, 1);
        }
    }

    fn start(&mut self, element: &BytesStart<'_>) -> Result<(), AppError> {
        if self.skipped > 0 {
            self.skipped += 1;
            return Ok(());
        }
        let name = element.local_name();
        let name = name.as_ref();
        match name {
            "document" | "footnotes" | "endnotes" => self.is_text_document = true,
            "AlternateContent" => self.alternatives.push(false),
            "Choice" | "Fallback" => match self.alternatives.last_mut() {
                Some(taken) if *taken => self.skipped = 1,
                Some(taken) => *taken = true,
                None => {}
            },
            "drawing" | "pict" | "object" => self.shapes.push(Shape::default()),
            _ if self.in_drawing() => self.start_in_drawing(name, element)?,
            _ => match self.properties {
                Properties::None => self.start_content(name, element)?,
                Properties::Paragraph => self.start_paragraph_property(name, element)?,
                Properties::ParagraphMark => match name {
                    "del" | "moveFrom" => {
                        self.add(Loss::TrackedChange);
                        if let Some(paragraph) = &mut self.flow().paragraph {
                            paragraph.joined = true;
                        }
                    }
                    "ins" | "moveTo" => self.add(Loss::TrackedChange),
                    name if name.ends_with("Change") => self.skip_change(),
                    _ => {}
                },
                Properties::Run => match name {
                    "rStyle" => self.character_style = value(element)?.map(Into::into),
                    name if name.ends_with("Change") => self.skip_change(),
                    _ => self.direct.apply(element)?,
                },
                Properties::ContentControl => {
                    if name == "docPartGallery" {
                        self.contents_control |=
                            value(element)?.as_deref() == Some("Table of Contents");
                    }
                }
            },
        }
        Ok(())
    }

    fn skip_change(&mut self) {
        self.add(Loss::TrackedChange);
        self.skipped = 1;
    }

    fn start_in_drawing(&mut self, name: &str, element: &BytesStart<'_>) -> Result<(), AppError> {
        let rule = matches!(name, "rect" | "line") && attribute(element, "hr")?.is_some();
        let outer = self.run.clone();
        let Some(shape) = self.shapes.last_mut() else {
            return Ok(());
        };
        match name {
            "pic" | "imagedata" => shape.pictures += 1,
            "txbxContent" | "txBody" => {
                shape.in_text = true;
                shape.outer = outer;
                shape.boxes += 1;
                // Hình có thể mang liên kết, chữ trong hộp của nó thì không.
                self.element_links.push(None);
                self.add(Loss::TextBox);
                self.flows.push(Flow::default());
            }
            _ => shape.rule |= rule,
        }
        Ok(())
    }

    fn start_content(&mut self, name: &str, element: &BytesStart<'_>) -> Result<(), AppError> {
        match name {
            "p" => self.open_paragraph()?,
            "pPr" => self.properties = Properties::Paragraph,
            "r" => {
                self.direct = RunStyle::default();
                self.character_style = None;
                self.resolve_run();
            }
            "rPr" => self.properties = Properties::Run,
            "t" => {
                let space = attribute(element, "space")?;
                self.mode = TextMode::Text {
                    preserve: space.as_deref() == Some("preserve"),
                };
                self.text.clear();
            }
            "instrText" => {
                self.mode = TextMode::FieldCode;
                self.text.clear();
            }
            "tab" | "ptab" => self.push("\t"),
            "noBreakHyphen" => self.push("\u{2011}"),
            "sym" => {
                let code = attribute(element, "char")?
                    .and_then(|code| u32::from_str_radix(&code, 16).ok())
                    .and_then(char::from_u32);
                if let Some(symbol) = code {
                    self.add(Loss::Symbol);
                    self.push(symbol.encode_utf8(&mut [0; 4]));
                }
            }
            "br" | "cr" => {
                if attribute(element, "type")?.as_deref() == Some("page") {
                    self.break_page()?;
                } else {
                    self.push_inline(Inline::Break);
                }
            }
            "fldChar" => {
                let kind = attribute(element, "fldCharType")?;
                self.field(kind.as_deref().unwrap_or_default());
            }
            "fldSimple" => {
                let code = attribute(element, "instr")?.unwrap_or_default();
                if self.follow_fields && is_contents_field(&code) {
                    self.drop_contents();
                    self.skipped = 1;
                } else {
                    let link = match link_field(&code) {
                        Some(link) => self.noted(link),
                        None => self.element_links.last().cloned().flatten(),
                    };
                    self.element_links.push(link);
                }
            }
            "hyperlink" => {
                let anchor = attribute(element, "anchor")?;
                let address = attribute(element, "id")?
                    .and_then(|id| self.addresses.get(id.as_ref()).cloned());
                let link = match (address, anchor) {
                    (Some(address), Some(anchor)) => with_anchor(&address, Some(&anchor)),
                    (address, _) => address,
                };
                let link = self.noted(link);
                self.element_links.push(link);
            }
            "ins" | "moveTo" => self.add(Loss::TrackedChange),
            "del" | "moveFrom" => self.skip_change(),
            "sdt" => self.contents_control = false,
            "sdtPr" => self.properties = Properties::ContentControl,
            "sdtContent" if std::mem::take(&mut self.contents_control) => {
                self.drop_contents();
                self.skipped = 1;
            }
            "tbl" => {
                self.flow().tables += 1;
                if self.flow().tables == 1 {
                    self.add(Loss::Table);
                }
            }
            "tr" if self.flow().tables == 1 => self.flow().row = Some(Row::default()),
            "tc" if self.flow().tables == 1 => {
                if let Some(row) = &mut self.flow().row {
                    if row.cells > 0 {
                        push_text(&mut row.content, " | ", Marks::default());
                    }
                    row.cells += 1;
                    row.filled = false;
                }
            }
            "headerReference" | "footerReference" => {
                if let Some(id) = attribute(element, "id")? {
                    self.headers.insert(id.into_owned());
                }
            }
            "commentReference" => self.add(Loss::Comment),
            "footnoteReference" => self.note_reference("footnotes", element)?,
            "endnoteReference" => self.note_reference("endnotes", element)?,
            "footnote" | "endnote" => {
                // Đường kẻ ngăn cách cũng là một «chú thích» có `w:type`.
                if attribute(element, "type")?.is_some_and(|kind| kind != "normal") {
                    self.skipped = 1;
                } else {
                    self.note = attribute(element, "id")?.map(Into::into);
                    self.flows.push(Flow::default());
                }
            }
            "ruby" => self.ruby = Some((0, String::new())),
            "rt" => {
                if let Some((depth, _)) = &mut self.ruby {
                    *depth = 1;
                }
            }
            "oMath" => self.add(Loss::Equation),
            name if name.ends_with("Change") => self.skip_change(),
            _ => {}
        }
        Ok(())
    }

    fn start_paragraph_property(
        &mut self,
        name: &str,
        element: &BytesStart<'_>,
    ) -> Result<(), AppError> {
        match name {
            "rPr" => {
                self.properties = Properties::ParagraphMark;
                return Ok(());
            }
            "headerReference" | "footerReference" => {
                if let Some(id) = attribute(element, "id")? {
                    self.headers.insert(id.into_owned());
                }
                return Ok(());
            }
            name if name.ends_with("Change") => {
                self.skip_change();
                return Ok(());
            }
            _ => {}
        }
        let styles = self.styles;
        let Some(paragraph) = &mut self.flow().paragraph else {
            return Ok(());
        };
        match name {
            "pStyle" => {
                let id = value(element)?;
                paragraph.style = styles.paragraph(id.as_deref());
                paragraph.style_id = id.map(Into::into);
            }
            "outlineLvl" => paragraph.outline = outline(element)?,
            "numId" => paragraph.list.list = value(element)?.map(Into::into),
            "ilvl" => paragraph.list.level = level(element)?,
            "jc" => paragraph.centered = Some(is_centered(element)?),
            "pageBreakBefore" => paragraph.page_break = Some(toggle(element)?),
            "sectPr" => paragraph.section_break = true,
            "type" if paragraph.section_break => {
                paragraph.section_break = value(element)?.as_deref() != Some("continuous");
            }
            _ => {}
        }
        Ok(())
    }

    fn end(&mut self, name: &str) -> Result<(), AppError> {
        if self.skipped > 0 {
            self.skipped -= 1;
            return Ok(());
        }
        match name {
            "AlternateContent" => {
                self.alternatives.pop();
            }
            "drawing" | "pict" | "object" => self.close_shape(),
            "txbxContent" | "txBody" => {
                if let Some(shape) = self.shapes.last_mut()
                    && std::mem::take(&mut shape.in_text)
                {
                    let outer = std::mem::take(&mut shape.outer);
                    self.element_links.pop();
                    let blocks = self.close_flow()?;
                    self.flow().boxes.extend(blocks);
                    self.run = outer;
                }
            }
            _ if self.in_drawing() => {}
            "pPr" | "sdtPr" => self.properties = Properties::None,
            "rPr" => match self.properties {
                Properties::ParagraphMark => self.properties = Properties::Paragraph,
                Properties::Run => {
                    self.properties = Properties::None;
                    self.resolve_run();
                    if self.direct.styled {
                        self.add(Loss::TextStyle);
                    }
                }
                _ => {}
            },
            _ if self.properties != Properties::None => {}
            "t" | "instrText" => self.close_text(),
            "p" => self.close_paragraph()?,
            "hyperlink" | "fldSimple" => {
                self.element_links.pop();
            }
            "tbl" => {
                let flow = self.flow();
                flow.tables = flow.tables.saturating_sub(1);
            }
            "tr" if self.flow().tables == 1 => self.close_row()?,
            "footnote" | "endnote" => {
                let blocks = self.close_flow()?;
                if let Some(id) = self.note.take() {
                    self.story.notes.push((id, blocks));
                }
            }
            "rt" => {
                if let Some((depth, _)) = &mut self.ruby {
                    *depth = 0;
                }
            }
            "ruby" => {
                if let Some((_, reading)) = self.ruby.take()
                    && !reading.is_empty()
                {
                    self.push(&format!("({reading})"));
                }
            }
            _ => {}
        }
        Ok(())
    }

    // Đậm, nghiêng, gạch ngang: khai ở chính đoạn chữ thì theo đó; kiểu chữ và kiểu đoạn cùng
    // khai thì triệt nhau, như Word. Gạch chân lấy chỗ khai gần chữ nhất. Kiểu đề mục vốn in đậm
    // nên không tính là tác giả nhấn mạnh.
    fn resolve_run(&mut self) {
        let character = self
            .character_style
            .as_deref()
            .and_then(|id| self.styles.character(id))
            .map(|style| style.run)
            .unwrap_or_default();
        let (paragraph, heading) = match self.flows.last().and_then(|flow| flow.paragraph.as_ref())
        {
            Some(paragraph) => (paragraph.style.run, paragraph.heading().is_some()),
            None => (RunStyle::default(), false),
        };
        let direct = self.direct;
        let mark = |direct: Option<bool>, character: Option<bool>, paragraph: Option<bool>| {
            direct.unwrap_or(character.unwrap_or(false) != (paragraph.unwrap_or(false) && !heading))
        };
        let pick = |direct: Option<bool>, character: Option<bool>, paragraph: Option<bool>| {
            direct.or(character).or(paragraph).unwrap_or(false)
        };
        self.run = Run {
            marks: Marks {
                bold: mark(direct.bold, character.bold, paragraph.bold),
                italic: mark(direct.italic, character.italic, paragraph.italic),
                underline: pick(
                    direct.underline,
                    character.underline,
                    paragraph.underline.map(|underline| underline && !heading),
                ),
                strike: mark(direct.strike, character.strike, paragraph.strike),
                link: None,
            },
            hidden: pick(direct.hidden, character.hidden, paragraph.hidden),
            legacy: pick(
                direct.legacy_font,
                character.legacy_font,
                paragraph.legacy_font,
            ),
        };
    }

    fn close_text(&mut self) {
        let text = std::mem::take(&mut self.text);
        match std::mem::replace(&mut self.mode, TextMode::None) {
            TextMode::Text { preserve } => {
                // Khoảng trắng không ngắt là chữ, không phải khoảng trắng của XML.
                let kept = if preserve {
                    text.as_str()
                } else {
                    text.trim_matches([' ', '\t', '\n', '\r'])
                };
                if kept.contains('\n') {
                    self.push(&kept.replace('\n', " "));
                } else {
                    self.push(kept);
                }
            }
            TextMode::FieldCode => {
                if let Some(field) = self.fields.last_mut() {
                    field.code.push_str(&text);
                }
            }
            TextMode::None => {}
        }
        // Trả lại vùng đệm để không cấp phát cho từng đoạn chữ.
        self.text = text;
        self.text.clear();
    }

    fn push(&mut self, text: &str) {
        if text.is_empty() || !self.visible() {
            return;
        }
        if self.run.hidden {
            self.story.report.add(Loss::HiddenText, 1);
            return;
        }
        if let Some((1.., reading)) = &mut self.ruby {
            reading.push_str(text);
            return;
        }
        if self.run.legacy {
            self.story.fonts.add(text);
        }
        let marks = Marks {
            link: self
                .field_link
                .clone()
                .or_else(|| self.element_links.last().cloned().flatten()),
            ..self.run.marks.clone()
        };
        if let Some(paragraph) = &mut self.flow().paragraph {
            push_text(&mut paragraph.content, text, marks);
        }
    }

    fn push_inline(&mut self, inline: Inline) {
        if self.visible()
            && !self.run.hidden
            && let Some(paragraph) = &mut self.flow().paragraph
        {
            paragraph.content.push(inline);
        }
    }

    fn note_reference(
        &mut self,
        kind: &'static str,
        element: &BytesStart<'_>,
    ) -> Result<(), AppError> {
        if let Some(id) = attribute(element, "id")?
            && self.visible()
            && !self.run.hidden
        {
            let note = self.notes.insert(kind, id.into_owned());
            self.add(Loss::Footnote);
            self.push_inline(Inline::Note(note));
        }
        Ok(())
    }

    fn field(&mut self, kind: &str) {
        if !self.follow_fields {
            return;
        }
        match kind {
            "begin" => {
                self.fields.push(Field::default());
                self.hiding_fields += 1;
            }
            "separate" => {
                let Some(field) = self.fields.last_mut().filter(|field| !field.in_result) else {
                    return;
                };
                let code = std::mem::take(&mut field.code);
                field.in_result = true;
                field.contents = is_contents_field(&code);
                let contents = field.contents;
                self.hiding_fields -= 1;
                if contents {
                    self.drop_contents();
                    self.hiding_fields += 1;
                } else if let Some(link) = link_field(&code) {
                    let link = self.noted(link);
                    let outer = std::mem::replace(&mut self.field_link, link);
                    if let Some(field) = self.fields.last_mut() {
                        field.outer_link = Some(outer);
                    }
                }
            }
            "end" => {
                if let Some(field) = self.fields.pop() {
                    self.hiding_fields -= usize::from(!field.in_result || field.contents);
                    if field.contents {
                        self.mark_partial();
                    }
                    if let Some(outer) = field.outer_link {
                        self.field_link = outer;
                    }
                }
            }
            _ => {}
        }
    }

    // Liên kết không giữ được địa chỉ thì kể ra; chữ của nó vẫn vào đoạn.
    fn noted(&mut self, link: Option<Arc<str>>) -> Option<Arc<str>> {
        if link.is_none() {
            self.add(Loss::Link);
        }
        link
    }

    fn drop_contents(&mut self) {
        self.add(Loss::TableOfContents);
        self.mark_partial();
    }

    fn mark_partial(&mut self) {
        if let Some(paragraph) = &mut self.flow().paragraph {
            paragraph.partial = true;
        }
    }

    fn open_paragraph(&mut self) -> Result<(), AppError> {
        if self.flow().paragraph.is_some() {
            self.close_paragraph()?;
        }
        let paragraph = Paragraph {
            style: self.styles.paragraph(None),
            style_id: None,
            outline: None,
            list: ListRef::default(),
            page_break: None,
            centered: None,
            joined: false,
            section_break: false,
            rule: false,
            partial: !self.visible(),
            content: std::mem::take(&mut self.flow().carried),
        };
        self.flow().paragraph = Some(paragraph);
        self.run = Run::default();
        Ok(())
    }

    fn close_paragraph(&mut self) -> Result<(), AppError> {
        self.story.fonts.end_paragraph();
        let Some(mut paragraph) = self.flow().paragraph.take() else {
            return Ok(());
        };
        if paragraph.joined {
            self.flow().carried = paragraph.content;
            return Ok(());
        }
        let contents_line = paragraph.style.contents;
        if contents_line && !paragraph.content.is_empty() && !self.in_contents_lines {
            self.story.report.add(Loss::TableOfContents, 1);
        }
        self.in_contents_lines = contents_line;
        let dropped = contents_line || (paragraph.partial && is_blank(&paragraph.content));
        if self.flow().tables > 0 {
            if !dropped {
                self.close_cell_paragraph(paragraph);
            }
            return Ok(());
        }
        if paragraph.page_break.or(paragraph.style.page_break) == Some(true) {
            self.emit(Block::bare(BlockKind::PageBreak))?;
        }
        if !dropped {
            let content = std::mem::take(&mut paragraph.content);
            self.emit_paragraph(&mut paragraph, content)?;
        }
        if paragraph.rule {
            self.emit(Block::bare(BlockKind::SceneBreak))?;
        }
        let boxes = std::mem::take(&mut self.flow().boxes);
        self.flow().blocks.extend(boxes);
        if paragraph.section_break {
            self.emit(Block::bare(BlockKind::PageBreak))?;
        }
        Ok(())
    }

    fn emit_paragraph(
        &mut self,
        paragraph: &mut Paragraph,
        content: Vec<Inline>,
    ) -> Result<(), AppError> {
        let label = self.label(paragraph);
        // Đề mục không có chữ là dòng trống tác giả để quên kiểu, không phải một Chương.
        let heading = paragraph
            .heading()
            .filter(|_| label.is_some() || !is_blank(&content));
        if label.is_some() && heading.is_none() {
            self.story.report.add(Loss::ListItem, 1);
        }
        let mut block = Block {
            kind: heading.map_or(BlockKind::Paragraph, BlockKind::Heading),
            label: label.map(String::into_boxed_str),
            mark: None,
            centered: paragraph.centered.or(paragraph.style.centered) == Some(true),
            content,
        };
        if block.kind == BlockKind::Paragraph
            && block.label.is_none()
            && !block
                .content
                .iter()
                .any(|inline| matches!(inline, Inline::Note(_)))
            && is_scene_break(&block.text())
        {
            block = Block::scene_break(block.text().trim());
        }
        self.emit(block)
    }

    // Số thứ tự chỉ tăng một lần cho mỗi đoạn, kể cả đoạn bị ngắt trang cắt đôi.
    fn label(&mut self, paragraph: &mut Paragraph) -> Option<String> {
        let list = std::mem::take(&mut paragraph.list);
        let inherited = std::mem::take(&mut Rc::make_mut(&mut paragraph.style).list);
        let list = ListRef {
            list: list.list.or(inherited.list),
            level: list.level.or(inherited.level),
        };
        self.numbering
            .next_label(&list, paragraph.style_id.as_deref())
    }

    // Ngắt trang giữa đoạn: phần trước ra một khối, phần sau tiếp tục đoạn.
    fn break_page(&mut self) -> Result<(), AppError> {
        if !self.visible() || self.run.hidden || self.flow().tables > 0 {
            return Ok(());
        }
        let Some(mut paragraph) = self.flow().paragraph.take() else {
            return Ok(());
        };
        let content = std::mem::take(&mut paragraph.content);
        if !is_blank(&content) {
            self.emit_paragraph(&mut paragraph, content)?;
        }
        paragraph.partial = true;
        self.flow().paragraph = Some(paragraph);
        self.emit(Block::bare(BlockKind::PageBreak))
    }

    fn close_cell_paragraph(&mut self, mut paragraph: Paragraph) {
        if is_blank(&paragraph.content) {
            return;
        }
        let label = self.label(&mut paragraph);
        let Some(row) = &mut self.flow().row else {
            return;
        };
        if std::mem::replace(&mut row.filled, true) {
            row.content.push(Inline::Break);
        }
        if let Some(label) = label {
            push_text(&mut row.content, &label, Marks::default());
        }
        for inline in paragraph.content {
            match inline {
                Inline::Text { text, marks } => push_text(&mut row.content, &text, marks),
                other => row.content.push(other),
            }
        }
    }

    fn close_row(&mut self) -> Result<(), AppError> {
        let flow = self.flow();
        let row = flow.row.take().unwrap_or_default();
        let boxes = std::mem::take(&mut flow.boxes);
        let filled = row.content.iter().any(|inline| match inline {
            Inline::Text { text, .. } => text.contains(|c: char| c != '|' && !c.is_whitespace()),
            Inline::Note(_) => true,
            Inline::Break => false,
        });
        if filled {
            let mut block = Block::bare(BlockKind::Paragraph);
            block.content = row.content;
            self.emit(block)?;
        }
        self.flow().blocks.extend(boxes);
        Ok(())
    }

    fn close_shape(&mut self) {
        let Some(shape) = self.shapes.pop() else {
            return;
        };
        // Đoạn chỉ có hình thì bỏ cả đoạn, không để lại dòng trống.
        if let Some(paragraph) = &mut self.flow().paragraph {
            paragraph.rule |= shape.rule;
            paragraph.partial = true;
        }
        if shape.rule {
            return;
        }
        if self.visible() {
            // Hình không có chữ, không có ảnh nhúng (biểu đồ, hình khối) vẫn là một hình bị bỏ.
            let pictures = shape.pictures.max(u64::from(shape.boxes == 0));
            self.story.report.add(Loss::Image, pictures);
        }
    }

    fn emit(&mut self, block: Block) -> Result<(), AppError> {
        let block = finish(block, self.budget)?;
        self.flow().blocks.push(block);
        Ok(())
    }

    // Đóng dòng chảy trong cùng: hộp chữ hoặc một chú thích.
    fn close_flow(&mut self) -> Result<Vec<Block>, AppError> {
        self.settle_flow()?;
        Ok(self.flows.pop().unwrap_or_default().blocks)
    }

    // Đoạn cuối có dấu hết đoạn đã xóa thì không còn đoạn nào sau nó để nhập vào.
    fn settle_flow(&mut self) -> Result<(), AppError> {
        if !self.flow().carried.is_empty() {
            self.open_paragraph()?;
        }
        self.close_paragraph()
    }

    fn finish(mut self) -> Result<Story, AppError> {
        while self.flows.len() > 1 {
            let blocks = self.close_flow()?;
            self.flow().blocks.extend(blocks);
        }
        self.settle_flow()?;
        let flow = self.flows.pop().unwrap_or_default();
        self.story.blocks = flow.blocks;
        self.story.blocks.extend(flow.boxes);
        self.story
            .report
            .add(Loss::HeaderFooter, self.headers.len() as u64);
        Ok(self.story)
    }
}

fn is_contents_field(code: &str) -> bool {
    code.split_whitespace()
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("TOC"))
}
