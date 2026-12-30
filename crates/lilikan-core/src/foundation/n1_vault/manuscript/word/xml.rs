//! Đọc XML theo luồng: không DTD, không thực thể tự khai, có trần độ sâu.

use std::{borrow::Cow, io::BufRead};

use quick_xml::{Error, Reader, XmlVersion, events::BytesStart};

use super::super::{limits::XML_DEPTH, read_failure, rejected};
use crate::{common::error::AppError, foundation::n1_vault::import::directory::carried_error};

pub(super) use quick_xml::events::Event;

pub(super) struct Xml<R> {
    reader: Reader<R>,
    buffer: Vec<u8>,
    depth: usize,
    part: String,
}

impl<R: BufRead> Xml<R> {
    pub(super) fn new(reader: R, part: &str) -> Self {
        let mut reader = Reader::from_reader(reader);
        // Phần tử rỗng cũng ra cặp mở, đóng, để bên đọc chỉ có một đường xử lý.
        reader.config_mut().expand_empty_elements = true;
        Self {
            reader,
            buffer: Vec::new(),
            depth: 0,
            part: part.to_owned(),
        }
    }

    pub(super) fn next(&mut self) -> Result<Event<'_>, AppError> {
        self.buffer.clear();
        let event = self
            .reader
            .read_event_into(&mut self.buffer)
            .map_err(|error| failure(&self.part, &error))?;
        match &event {
            Event::Start(_) => {
                self.depth += 1;
                if self.depth > XML_DEPTH {
                    return Err(rejected(
                        "xml_depth",
                        format!("{}: XML is nested too deeply", self.part),
                    ));
                }
            }
            Event::End(_) => self.depth = self.depth.saturating_sub(1),
            // OOXML cấm DTD; đó cũng là chỗ duy nhất khai được thực thể ngoài.
            Event::DocType(_) => {
                return Err(rejected(
                    "wrong_format",
                    format!("{}: DTD is not allowed", self.part),
                ));
            }
            Event::Eof if self.depth > 0 => {
                return Err(rejected(
                    "wrong_format",
                    format!("{}: XML ends too early", self.part),
                ));
            }
            _ => {}
        }
        Ok(event)
    }
}

fn failure(part: &str, error: &Error) -> AppError {
    match error {
        Error::Io(io) => carried_error(io).unwrap_or_else(|| {
            read_failure(std::io::Error::new(io.kind(), format!("{part}: {io}")))
        }),
        other => rejected("wrong_format", format!("{part}: {other}")),
    }
}

/// Giá trị một thuộc tính theo tên không kể tiền tố không gian tên.
pub(super) fn attribute<'a>(
    element: &'a BytesStart<'_>,
    name: &str,
) -> Result<Option<Cow<'a, str>>, AppError> {
    for attribute in element.attributes().with_checks(false) {
        let attribute = attribute.map_err(|error| rejected("wrong_format", error))?;
        if attribute.key.local_name().as_ref() == name {
            return attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map(Some)
                .map_err(|error| rejected("wrong_format", error));
        }
    }
    Ok(None)
}

/// `w:val` của phần tử.
pub(super) fn value<'a>(element: &'a BytesStart<'_>) -> Result<Option<Cow<'a, str>>, AppError> {
    attribute(element, "val")
}

/// Thuộc tính bật tắt: có phần tử mà không có `w:val` là bật.
pub(super) fn toggle(element: &BytesStart<'_>) -> Result<bool, AppError> {
    Ok(!matches!(
        value(element)?.as_deref(),
        Some("0" | "false" | "off")
    ))
}

/// Chữ của một thực thể dựng sẵn hoặc `&#…;`.
pub(super) fn entity(reference: &quick_xml::events::BytesRef<'_>) -> Result<char, AppError> {
    let decoded = reference
        .resolve_char_ref()
        .map_err(|error| rejected("wrong_format", error))?;
    match (decoded, reference.as_ref()) {
        (Some(character), _) => Ok(character),
        (None, "amp") => Ok('&'),
        (None, "lt") => Ok('<'),
        (None, "gt") => Ok('>'),
        (None, "quot") => Ok('"'),
        (None, "apos") => Ok('\''),
        _ => Err(rejected("wrong_format", "Unknown XML entity")),
    }
}
