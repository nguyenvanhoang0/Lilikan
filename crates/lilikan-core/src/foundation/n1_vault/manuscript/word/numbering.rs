//! `numbering.xml`: số và dấu đầu dòng do Word tự đánh, không nằm trong chữ của đoạn.

use std::{
    collections::HashMap,
    io::{Read, Seek},
};

use super::{
    super::label::roman_numeral,
    container::Container,
    styles::ListRef,
    xml::{Event, Xml, attribute, value},
};
use crate::common::error::AppError;

/// Word có chín cấp danh sách.
const LEVELS: usize = 9;

#[derive(Clone, Debug, Default)]
struct Level {
    start: Option<u32>,
    format: String,
    text: String,
    style: Option<String>,
}

type Levels = [Level; LEVELS];

#[derive(Default)]
struct List {
    pattern: String,
    starts: [Option<u32>; LEVELS],
    // Cấp khai lại cả dạng ở `w:lvlOverride`.
    levels: HashMap<usize, Level>,
    used: bool,
}

#[derive(Default)]
pub(super) struct Numbering {
    patterns: HashMap<String, Levels>,
    lists: HashMap<String, List>,
    // Các danh sách cùng mẫu đếm chung một dãy.
    counters: HashMap<String, [Option<u32>; LEVELS]>,
}

impl Numbering {
    pub(super) fn read<R: Read + Seek>(
        container: &mut Container<R>,
        part: &str,
    ) -> Result<Self, AppError> {
        let mut numbering = Self::default();
        let Some(reader) = container.part(part)? else {
            return Ok(numbering);
        };
        let mut xml = Xml::new(reader, part);
        let mut pattern: Option<(String, Levels)> = None;
        let mut list: Option<(String, List)> = None;
        let mut level: Option<(usize, Level)> = None;
        let mut overridden = 0;
        loop {
            match xml.next()? {
                Event::Start(element) => {
                    let index = |name| -> Result<usize, AppError> {
                        Ok(attribute(&element, name)?
                            .and_then(|index| index.parse().ok())
                            .unwrap_or(0))
                    };
                    let text =
                        || Ok::<_, AppError>(value(&element)?.unwrap_or_default().into_owned());
                    match element.local_name().as_ref() {
                        "abstractNum" => {
                            let id = attribute(&element, "abstractNumId")?.unwrap_or_default();
                            pattern = Some((id.into_owned(), Levels::default()));
                        }
                        "num" => {
                            let id = attribute(&element, "numId")?.unwrap_or_default();
                            list = Some((id.into_owned(), List::default()));
                        }
                        "abstractNumId" => {
                            if let Some((_, list)) = &mut list {
                                list.pattern = text()?;
                            }
                        }
                        "lvlOverride" => overridden = index("ilvl")?,
                        "startOverride" => {
                            if let Some((_, list)) = &mut list
                                && let Some(start) = list.starts.get_mut(overridden)
                            {
                                *start = text()?.parse().ok();
                            }
                        }
                        "lvl" => level = Some((index("ilvl")?, Level::default())),
                        name => {
                            if let Some((_, level)) = &mut level {
                                match name {
                                    "start" => level.start = text()?.parse().ok(),
                                    "numFmt" => level.format = text()?,
                                    "lvlText" => level.text = text()?,
                                    "pStyle" => level.style = Some(text()?),
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                Event::End(element) => match element.local_name().as_ref() {
                    "lvl" => {
                        if let Some((index, level)) = level.take() {
                            if let Some((_, list)) = &mut list {
                                list.levels.insert(index, level);
                            } else if let Some((_, levels)) = &mut pattern
                                && let Some(slot) = levels.get_mut(index)
                            {
                                *slot = level;
                            }
                        }
                    }
                    "abstractNum" => numbering.patterns.extend(pattern.take()),
                    "num" => numbering.lists.extend(list.take()),
                    _ => {}
                },
                Event::Eof => return Ok(numbering),
                _ => {}
            }
        }
    }

    /// Nhãn của đoạn kế tiếp trong danh sách, kèm khoảng trắng ở cuối: `3. `, `- `.
    /// `None` khi đoạn không thuộc danh sách nào hoặc cấp đó không hiện nhãn.
    pub(super) fn next_label(
        &mut self,
        reference: &ListRef,
        style: Option<&str>,
    ) -> Option<String> {
        let list = self.lists.get_mut(reference.list.as_deref()?)?;
        let levels = self.patterns.get(&list.pattern)?;
        let depth = reference
            .level
            .or_else(|| {
                // Kiểu đề mục gắn với một cấp của danh sách thay vì ghi cấp ở chính kiểu.
                levels
                    .iter()
                    .position(|level| level.style.is_some() && level.style.as_deref() == style)
            })
            .unwrap_or(0)
            .min(LEVELS - 1);
        let level = |index: usize| list.levels.get(&index).unwrap_or(&levels[index]);
        let counters = self.counters.entry(list.pattern.clone()).or_default();
        if !list.used {
            for (counter, start) in counters.iter_mut().zip(&list.starts) {
                if start.is_some() {
                    *counter = None;
                }
            }
        }
        let start = |index: usize| list.starts[index].or(level(index).start).unwrap_or(1);
        for (index, counter) in counters.iter_mut().enumerate().take(depth + 1) {
            *counter = Some(match *counter {
                Some(count) if index == depth => count.saturating_add(1),
                Some(count) => count,
                None => start(index),
            });
        }
        for counter in &mut counters[depth + 1..] {
            *counter = None;
        }
        let current = level(depth);
        let label = match current.format.as_str() {
            "none" => String::new(),
            "bullet" => "-".to_owned(),
            _ => {
                let mut label = String::new();
                let mut pattern = current.text.chars().peekable();
                while let Some(character) = pattern.next() {
                    let index = (character == '%')
                        .then(|| pattern.peek()?.to_digit(10))
                        .flatten()
                        .filter(|digit| (1..=LEVELS as u32).contains(digit));
                    match index {
                        Some(digit) => {
                            pattern.next();
                            let index = digit as usize - 1;
                            let count = counters[index].unwrap_or_else(|| start(index));
                            label.push_str(&number(count, &level(index).format));
                        }
                        None => label.push(character),
                    }
                }
                label
            }
        };
        list.used = true;
        let label = label.trim();
        (!label.is_empty()).then(|| format!("{label} "))
    }
}

fn number(count: u32, format: &str) -> String {
    match format {
        "decimalZero" => format!("{count:02}"),
        // Trên giới hạn này Word cũng quay về số thường.
        "upperRoman" if count < 4000 => roman_numeral(count),
        "lowerRoman" if count < 4000 => roman_numeral(count).to_lowercase(),
        "upperLetter" => letters(count),
        "lowerLetter" => letters(count).to_lowercase(),
        "bullet" | "none" => String::new(),
        _ => count.to_string(),
    }
}

// Word lặp chữ khi hết bảng: a … z, aa, bb.
fn letters(count: u32) -> String {
    let Some(index) = count.checked_sub(1).filter(|index| *index < 780) else {
        return count.to_string();
    };
    let letter = char::from(b'A' + (index % 26) as u8);
    (0..=index / 26).map(|_| letter).collect()
}
