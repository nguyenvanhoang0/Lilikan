//! `styles.xml`: cấp đề mục, đậm nghiêng, phông cũ và danh sách mà một kiểu mang theo.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{Read, Seek},
    rc::Rc,
};

use quick_xml::events::BytesStart;
use unicode_normalization::UnicodeNormalization;

use super::{
    super::{legacy::is_legacy_font, limits::Budget},
    container::Container,
    xml::{Event, Xml, attribute, toggle, value},
};
use crate::common::error::AppError;

/// Dạng chữ khai ở một chỗ (kiểu hay chính đoạn chữ); `None` là không khai.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct RunStyle {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub hidden: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    pub legacy_font: Option<bool>,
    /// Phông, cỡ, màu, chỉ số: những dạng bỏ đi.
    pub styled: bool,
}

impl RunStyle {
    /// Đọc một phần tử con của `w:rPr`.
    pub(super) fn apply(&mut self, element: &BytesStart<'_>) -> Result<(), AppError> {
        match element.local_name().as_ref() {
            "b" => self.bold = Some(toggle(element)?),
            "i" => self.italic = Some(toggle(element)?),
            "vanish" => self.hidden = Some(toggle(element)?),
            "strike" | "dstrike" => {
                self.strike = Some(toggle(element)? || self.strike == Some(true));
            }
            "u" => self.underline = Some(value(element)?.as_deref() != Some("none")),
            "rFonts" => {
                let mut named = false;
                let mut legacy = false;
                for name in ["ascii", "hAnsi", "cs"] {
                    if let Some(font) = attribute(element, name)? {
                        named = true;
                        legacy |= is_legacy_font(&font);
                    }
                }
                if named || attribute(element, "asciiTheme")?.is_some() {
                    self.legacy_font = Some(legacy);
                    self.styled = true;
                }
            }
            "sz" | "color" | "highlight" | "shd" | "vertAlign" | "caps" | "smallCaps" => {
                self.styled = true;
            }
            _ => {}
        }
        Ok(())
    }

    /// Lấp chỗ chưa khai bằng kiểu cha.
    pub(super) fn inherit(&mut self, parent: &Self) {
        self.bold = self.bold.or(parent.bold);
        self.italic = self.italic.or(parent.italic);
        self.hidden = self.hidden.or(parent.hidden);
        self.underline = self.underline.or(parent.underline);
        self.strike = self.strike.or(parent.strike);
        self.legacy_font = self.legacy_font.or(parent.legacy_font);
    }
}

/// Danh sách gắn với đoạn: `w:numId` và cấp.
#[derive(Clone, Debug, Default)]
pub(super) struct ListRef {
    pub list: Option<String>,
    pub level: Option<usize>,
}

/// Kiểu đã gộp cả dây `basedOn`.
#[derive(Clone, Debug, Default)]
pub(super) struct Style {
    pub heading: Option<u8>,
    pub contents: bool,
    pub run: RunStyle,
    pub list: ListRef,
    pub page_break: Option<bool>,
    pub centered: Option<bool>,
}

#[derive(Default)]
struct Definition {
    name: String,
    parent: Option<String>,
    outline: Option<u8>,
    style: Style,
}

#[derive(Default)]
pub(super) struct Styles {
    resolved: HashMap<String, Rc<Style>>,
    default_paragraph: Rc<Style>,
}

impl Styles {
    pub(super) fn read<R: Read + Seek>(
        container: &mut Container<R>,
        part: &str,
        budget: &mut Budget,
    ) -> Result<Self, AppError> {
        let Some(reader) = container.part(part)? else {
            return Ok(Self::default());
        };
        let mut xml = Xml::new(reader, part);
        // Theo thứ tự ID để dây nối vòng luôn bị cắt ở cùng một chỗ (bất biến 4).
        let mut definitions: BTreeMap<String, Definition> = BTreeMap::new();
        let mut defaults = RunStyle::default();
        let mut default_id = None;
        let mut current: Option<(String, Definition)> = None;
        // Kiểu bảng có nhiều `w:rPr` theo vùng (hàng đầu, cột cuối); bỏ qua cả nhánh đó.
        let (mut run_depth, mut skipped) = (0_usize, 0_usize);
        loop {
            match xml.next()? {
                Event::Start(element) => {
                    let name = element.local_name();
                    if skipped > 0 || name.as_ref() == "tblStylePr" {
                        skipped += 1;
                        continue;
                    }
                    match name.as_ref() {
                        "style" => {
                            let id = attribute(&element, "styleId")?.unwrap_or_default();
                            let kind = attribute(&element, "type")?;
                            let is_default = matches!(
                                attribute(&element, "default")?.as_deref(),
                                Some("1" | "true")
                            );
                            if is_default && kind.as_deref() == Some("paragraph") {
                                default_id = Some(id.clone().into_owned());
                            }
                            current = Some((id.into_owned(), Definition::default()));
                        }
                        "rPr" => run_depth = 1,
                        _ if run_depth > 0 => {
                            let target = match &mut current {
                                Some((_, definition)) => &mut definition.style.run,
                                None => &mut defaults,
                            };
                            target.apply(&element)?;
                        }
                        _ => {
                            if let Some((_, definition)) = &mut current {
                                definition.read(&element)?;
                            }
                        }
                    }
                }
                Event::End(element) => {
                    if skipped > 0 {
                        skipped -= 1;
                        continue;
                    }
                    match element.local_name().as_ref() {
                        "rPr" => run_depth = 0,
                        "style" => {
                            if let Some((id, definition)) = current.take() {
                                budget.spend(definition.cost() + id.len())?;
                                definitions.insert(id, definition);
                            }
                        }
                        _ => {}
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        let resolved = resolve_all(&definitions, defaults, budget)?;
        let default_paragraph = default_id
            .and_then(|id| resolved.get(&id).cloned())
            .unwrap_or_else(|| {
                Rc::new(Style {
                    run: defaults,
                    ..Style::default()
                })
            });
        Ok(Self {
            resolved,
            default_paragraph,
        })
    }

    pub(super) fn paragraph(&self, id: Option<&str>) -> Rc<Style> {
        let Some(id) = id else {
            return self.default_paragraph.clone();
        };
        self.resolved.get(id).cloned().unwrap_or_else(|| {
            // Tệp thiếu phần kiểu vẫn hay dùng ID dựng sẵn «Heading1».
            Rc::new(Style {
                heading: heading_level(id),
                ..Style::clone(&self.default_paragraph)
            })
        })
    }

    pub(super) fn character(&self, id: &str) -> Option<&Style> {
        self.resolved.get(id).map(Rc::as_ref)
    }
}

impl Definition {
    fn read(&mut self, element: &BytesStart<'_>) -> Result<(), AppError> {
        match element.local_name().as_ref() {
            "name" => self.name = value(element)?.unwrap_or_default().nfc().collect(),
            "basedOn" => self.parent = value(element)?.map(Into::into),
            "outlineLvl" => self.outline = outline(element)?,
            "pageBreakBefore" => self.style.page_break = Some(toggle(element)?),
            "jc" => self.style.centered = Some(is_centered(element)?),
            "numId" => self.style.list.list = value(element)?.map(Into::into),
            "ilvl" => self.style.list.level = level(element)?,
            _ => {}
        }
        Ok(())
    }
}

impl Definition {
    fn cost(&self) -> usize {
        size_of::<Self>()
            + self.name.len()
            + self.parent.as_deref().map_or(0, str::len)
            + self.style.list.list.as_deref().map_or(0, str::len)
    }

    fn resolve(&self, parent: &Style) -> Style {
        let own = &self.style;
        let mut run = own.run;
        if is_link_style(&self.name) {
            // Gạch chân của kiểu này đi theo liên kết, không phải dấu tác giả đặt.
            run.underline = None;
        }
        run.inherit(&parent.run);
        Style {
            // Cấp dàn ý khai rõ thắng tên kiểu; `9` là chữ thường, không lấy cấp của kiểu cha.
            heading: match self.outline {
                Some(outline) => outline_heading(outline),
                None => heading_level(&self.name).or(parent.heading),
            },
            contents: is_contents(&self.name) || parent.contents,
            run,
            list: ListRef {
                list: own.list.list.clone().or_else(|| parent.list.list.clone()),
                level: own.list.level.or(parent.list.level),
            },
            page_break: own.page_break.or(parent.page_break),
            centered: own.centered.or(parent.centered),
        }
    }
}

/// `w:outlineLvl` đếm từ 0; trả nguyên giá trị, 9 là chữ thường.
pub(super) fn outline(element: &BytesStart<'_>) -> Result<Option<u8>, AppError> {
    Ok(value(element)?.and_then(|level| level.trim().parse().ok()))
}

pub(super) fn level(element: &BytesStart<'_>) -> Result<Option<usize>, AppError> {
    Ok(value(element)?.and_then(|level| level.trim().parse().ok()))
}

pub(super) fn is_centered(element: &BytesStart<'_>) -> Result<bool, AppError> {
    Ok(value(element)?.as_deref() == Some("center"))
}

/// Cấp đề mục 1–9 từ `w:outlineLvl`.
pub(super) fn outline_heading(outline: u8) -> Option<u8> {
    (outline < 9).then_some(outline + 1)
}

// Gộp từng kiểu với kiểu cha đã gộp, mỗi kiểu một lần: dây `basedOn` rất dài hay nối vòng
// ở tệp hỏng vẫn chỉ tốn thời gian tuyến tính.
fn resolve_all(
    definitions: &BTreeMap<String, Definition>,
    defaults: RunStyle,
    budget: &mut Budget,
) -> Result<HashMap<String, Rc<Style>>, AppError> {
    let root = Rc::new(Style {
        run: defaults,
        ..Style::default()
    });
    let mut resolved: HashMap<String, Rc<Style>> = HashMap::new();
    for id in definitions.keys() {
        let mut chain = Vec::new();
        let mut seen = HashSet::new();
        let mut next = Some(id);
        while let Some((id, definition)) = next.and_then(|id| definitions.get_key_value(id))
            && !resolved.contains_key(id)
            && seen.insert(id)
        {
            chain.push((id, definition));
            next = definition.parent.as_ref();
        }
        let mut parent = next
            .and_then(|id| resolved.get(id))
            .unwrap_or(&root)
            .clone();
        for (id, definition) in chain.into_iter().rev() {
            let style = definition.resolve(&parent);
            // Kiểu con chép số danh sách của kiểu cha, nên trần đọc chưa đủ chặn.
            let list = style.list.list.as_deref().map_or(0, str::len);
            budget.spend(size_of::<Style>() + id.len() + list)?;
            parent = Rc::new(style);
            resolved.insert(id.clone(), parent.clone());
        }
    }
    Ok(resolved)
}

const HEADING_NAMES: [&str; 11] = [
    "heading",
    "đầu đề",
    "tiêu đề",
    "đề mục",
    "見出し",
    "标题",
    "標題",
    "제목",
    "titre",
    "überschrift",
    "título",
];

fn heading_level(name: &str) -> Option<u8> {
    match numbered_name(name, &HEADING_NAMES)? {
        level @ 1..=9 => Some(level),
        _ => None,
    }
}

// Kiểu của từng dòng trong mục lục do Word tạo: «toc 1», «Mục lục 1».
fn is_contents(name: &str) -> bool {
    numbered_name(name, &["toc", "mục lục"]).is_some()
}

// Tên dựng sẵn của Word và của LibreOffice; Word không dịch hai tên này trong tệp.
fn is_link_style(name: &str) -> bool {
    [
        "Hyperlink",
        "FollowedHyperlink",
        "Internet Link",
        "Visited Internet Link",
    ]
    .iter()
    .any(|known| name.trim().eq_ignore_ascii_case(known))
}

fn numbered_name(name: &str, names: &[&str]) -> Option<u8> {
    let name = name.trim().to_lowercase();
    names
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))?
        .trim()
        .parse()
        .ok()
}
