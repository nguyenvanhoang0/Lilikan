//! Đọc `.docx`: chỉ mở các phần có chữ, kiểu, số danh sách và chú thích; ảnh không đọc.

mod body;
mod container;
mod numbering;
mod styles;
mod xml;

use std::io::{Read, Seek};

use self::{
    body::{Notes, Story, read_story},
    container::Container,
    numbering::Numbering,
    styles::Styles,
    xml::{Event, Xml, attribute},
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
    let main = relationships(&mut container, "")?
        .into_iter()
        .find(|link| link.kind == "officeDocument")
        .map_or_else(|| "word/document.xml".to_owned(), |link| link.target);
    let links = relationships(&mut container, &main)?;
    let part = |kind: &str| {
        links
            .iter()
            .find(|link| link.kind == kind)
            .map(|link| link.target.as_str())
    };

    let mut budget = Budget::new(limits);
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
        let story = read_story(
            &mut container,
            name,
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

struct Link {
    // Phần cuối của URI loại quan hệ; bản Strict và Transitional chỉ khác phần đầu.
    kind: String,
    target: String,
}

fn relationships<R: Read + Seek>(
    container: &mut Container<R>,
    part: &str,
) -> Result<Vec<Link>, AppError> {
    let (folder, name) = part.rsplit_once('/').unwrap_or(("", part));
    let prefix = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    let path = format!("{prefix}_rels/{name}.rels");
    let mut links = Vec::new();
    let Some(reader) = container.part(&path)? else {
        return Ok(links);
    };
    let mut xml = Xml::new(reader, &path);
    loop {
        match xml.next()? {
            Event::Start(element) if element.local_name().as_ref() == "Relationship" => {
                let external = attribute(&element, "TargetMode")?.as_deref() == Some("External");
                if let (false, Some(kind), Some(target)) = (
                    external,
                    attribute(&element, "Type")?,
                    attribute(&element, "Target")?,
                ) {
                    links.push(Link {
                        kind: kind.rsplit('/').next().unwrap_or_default().to_owned(),
                        target: resolve(folder, &target),
                    });
                }
            }
            Event::Eof => return Ok(links),
            _ => {}
        }
    }
}

// Đường dẫn trong gói, tính từ thư mục của phần nguồn; `/` ở đầu là gốc gói.
fn resolve(folder: &str, target: &str) -> String {
    let (mut parts, target) = match target.strip_prefix('/') {
        Some(absolute) => (Vec::new(), absolute),
        None => (
            folder.split('/').filter(|part| !part.is_empty()).collect(),
            target,
        ),
    };
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}
