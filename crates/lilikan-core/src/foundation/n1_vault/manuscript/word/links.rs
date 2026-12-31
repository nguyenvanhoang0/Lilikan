//! Tệp quan hệ của một phần: đường dẫn các phần trong gói và địa chỉ của liên kết. Liên kết
//! của Word ghi ở đây (`w:hyperlink r:id`) hoặc ngay trong mã trường `HYPERLINK`.

use std::{
    collections::HashMap,
    io::{Read, Seek},
    sync::Arc,
};

use super::{
    super::limits::Budget,
    container::Container,
    xml::{Event, Xml, attribute},
};
use crate::{common::error::AppError, foundation::n1_vault::link_address::link_address};

#[derive(Default)]
pub(super) struct Relationships {
    /// Đường dẫn trong gói theo phần cuối của URI loại quan hệ; bản Strict và Transitional chỉ
    /// khác phần đầu.
    pub parts: HashMap<String, String>,
    /// Địa chỉ được phép của liên kết, theo `Id`.
    pub addresses: HashMap<String, Arc<str>>,
}

impl Relationships {
    pub(super) fn part(&self, kind: &str) -> Option<&str> {
        self.parts.get(kind).map(String::as_str)
    }
}

pub(super) fn relationships<R: Read + Seek>(
    container: &mut Container<R>,
    part: &str,
    budget: &mut Budget,
) -> Result<Relationships, AppError> {
    let (folder, name) = part.rsplit_once('/').unwrap_or(("", part));
    let prefix = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    let path = format!("{prefix}_rels/{name}.rels");
    let mut found = Relationships::default();
    let Some(reader) = container.part(&path)? else {
        return Ok(found);
    };
    let mut xml = Xml::new(reader, &path);
    loop {
        match xml.next()? {
            Event::Start(element) if element.local_name().as_ref() == "Relationship" => {
                let external = attribute(&element, "TargetMode")?.as_deref() == Some("External");
                let (Some(kind), Some(target)) =
                    (attribute(&element, "Type")?, attribute(&element, "Target")?)
                else {
                    continue;
                };
                let kind = kind.rsplit('/').next().unwrap_or_default();
                if !external {
                    // Phần khai trùng loại thì phần đầu thắng.
                    found
                        .parts
                        .entry(kind.to_owned())
                        .or_insert_with(|| resolve(folder, &target));
                } else if kind == "hyperlink"
                    && let Some(id) = attribute(&element, "Id")?
                    && let Some(address) = link_address(&target)
                {
                    budget.spend(size_of::<(String, Arc<str>)>() + id.len() + address.len())?;
                    found.addresses.insert(id.into_owned(), address.into());
                }
            }
            Event::Eof => return Ok(found),
            _ => {}
        }
    }
}

/// Địa chỉ kèm chỗ trong trang; Word tách phần sau `#` ra thuộc tính riêng.
pub(super) fn with_anchor(address: &str, anchor: Option<&str>) -> Option<Arc<str>> {
    let address = link_address(address)?;
    match anchor.filter(|anchor| !anchor.is_empty() && !address.contains('#')) {
        Some(anchor) => link_address(&format!("{address}#{anchor}")).map(Arc::from),
        None => Some(address.into()),
    }
}

/// Mã trường `HYPERLINK`: `None` khi là trường khác, `Some(None)` khi không có địa chỉ được phép.
pub(super) fn link_field(code: &str) -> Option<Option<Arc<str>>> {
    let mut arguments = arguments(code);
    let (_, name) = arguments.next()?;
    if !name.eq_ignore_ascii_case("HYPERLINK") {
        return None;
    }
    let (mut address, mut anchor) = (None, None);
    while let Some((quoted, argument)) = arguments.next() {
        match argument.to_ascii_lowercase().as_str() {
            r"\l" if !quoted => anchor = arguments.next().map(|(_, anchor)| anchor),
            // Chữ gợi ý và khung mở trang, mỗi thứ có một đối số.
            r"\o" | r"\t" if !quoted => {
                arguments.next();
            }
            switch if !quoted && switch.starts_with('\\') => {}
            _ => address = address.or(Some(argument)),
        }
    }
    Some(address.and_then(|address| with_anchor(&address, anchor.as_deref())))
}

// Từng phần của mã trường; cờ cho biết phần đó nằm trong ngoặc kép.
fn arguments(code: &str) -> impl Iterator<Item = (bool, String)> {
    let mut characters = code.chars().peekable();
    std::iter::from_fn(move || {
        while characters.next_if(|next| next.is_whitespace()).is_some() {}
        let quoted = characters.next_if_eq(&'"').is_some();
        let mut argument = String::new();
        while let Some(character) = characters.next_if(|next| quoted || !next.is_whitespace()) {
            match character {
                '"' if quoted => return Some((quoted, argument)),
                // Trong ngoặc kép, Word ghi `\` thành `\\`.
                '\\' if quoted => argument.extend(
                    characters
                        .next_if(|next| matches!(next, '\\' | '"'))
                        .or(Some('\\')),
                ),
                _ => argument.push(character),
            }
        }
        (quoted || !argument.is_empty()).then_some((quoted, argument))
    })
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
