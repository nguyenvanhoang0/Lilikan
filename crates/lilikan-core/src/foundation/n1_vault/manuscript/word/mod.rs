//! Đọc `.docx`: chỉ mở các phần có chữ, kiểu, số danh sách và chú thích; ảnh không đọc.

mod body;
mod container;
mod links;
mod numbering;
mod styles;
mod xml;

use std::io::{Read, Seek};

use self::{
    body::{Notes, Story, read_story},
    container::Container,
    links::{Relationships, relationships},
    numbering::Numbering,
    styles::Styles,
};
use super::{
    legacy::legacy_error,
    limits::{Budget, Limits},
    model::{Manuscript, ManuscriptFormat},
    rejected,
};
use crate::common::error::AppError;

pub(super) fn read(
    reader: impl Read + Seek,
    stem: &str,
    limits: Limits,
) -> Result<Manuscript, AppError> {
    let mut container = Container::open(reader, limits)?;
    let mut budget = Budget::new(limits);
    let main = relationships(&mut container, "", &mut budget)?
        .part("officeDocument")
        .unwrap_or("word/document.xml")
        .to_owned();
    let Relationships { parts, addresses } = relationships(&mut container, &main, &mut budget)?;
    let part = |kind: &str| parts.get(kind).map(String::as_str);

    let styles = match part("styles") {
        Some(name) => Styles::read(&mut container, name, &mut budget)?,
        None => Styles::default(),
    };
    let mut numbering = match part("numbering") {
        Some(name) => Numbering::read(&mut container, name, &mut budget)?,
        None => Numbering::default(),
    };
    let mut notes = Notes::default();
    let Story {
        blocks,
        mut report,
        mut fonts,
        ..
    } = read_story(
        &mut container,
        &main,
        &addresses,
        &styles,
        &mut numbering,
        &mut budget,
        &mut notes,
    )?
    .ok_or_else(|| rejected("wrong_format", "Main document part is missing"))?;

    let mut bodies = vec![Vec::new(); notes.len()];
    for (kind, name) in [
        ("footnotes", part("footnotes")),
        ("endnotes", part("endnotes")),
    ] {
        let Some(name) = name.filter(|_| notes.has(kind)) else {
            continue;
        };
        // Chú thích có tệp quan hệ riêng, nên cùng một ID có thể là liên kết khác.
        let addresses = relationships(&mut container, name, &mut budget)?.addresses;
        let story = read_story(
            &mut container,
            name,
            &addresses,
            &styles,
            &mut numbering,
            &mut budget,
            &mut Notes::default(),
        )?;
        if let Some(story) = story {
            report.merge(&story.report);
            fonts.merge(&story.fonts);
            for (id, blocks) in story.notes {
                if let Some(index) = notes.index(kind, id) {
                    bodies[index] = blocks;
                }
            }
        }
    }
    if fonts.is_legacy() {
        return Err(legacy_error());
    }
    Ok(Manuscript {
        stem: stem.to_owned(),
        format: ManuscriptFormat::Word,
        report,
        blocks,
        notes: bodies,
    })
}
