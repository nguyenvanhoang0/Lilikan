//! Đọc tệp, áp phần chỉnh và nén nội dung từng Chương, trước khi mở giao dịch ghi.

use std::{collections::HashMap, path::Path, sync::atomic::AtomicBool};

use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

use super::{FileImportKind, VaultFileImportReq, check_cancel};
use crate::{
    common::error::{AppError, FieldError},
    foundation::{
        n1_vault::manuscript::{
            Manuscript, ManuscriptFormat, Split, SplitChapter, merged_content,
            read_hashed_manuscript_file, split_files_by,
        },
        n2_library::update::{TITLE_LIMIT, checked_title, invalid_field},
        n4_versions::{ContentBlob, PackedBlob},
    },
};

/// Các tệp của một lượt, đã đọc.
pub(super) struct Batch {
    pub files: Vec<Manuscript>,
    pub names: Vec<String>,
    pub hashes: Vec<String>,
}

/// Lượt nhập đã sẵn sàng ghi.
pub(super) struct Prepared {
    /// Tên Quyển của tệp, theo thứ tự. Rỗng là Quyển mà tác giả bỏ hết Chương: không tạo.
    pub volumes: Vec<Option<String>>,
    pub items: Vec<Item>,
    /// Tên tệp bỏ đuôi khi chỉ nhập một tệp; tên đề sẵn của Truyện mới.
    pub stem: String,
    pub source_kind: &'static str,
    pub source_name: String,
    pub source_hash: String,
}

pub(super) struct Item {
    /// Vị trí trong [`Prepared::volumes`].
    pub volume: Option<usize>,
    pub title: String,
    pub kind: FileImportKind,
    pub content: PackedBlob,
    /// Tên của mốc đầu.
    pub label: String,
}

// Một mục sẽ ghi và các Chương của tệp gộp vào nó.
struct Group {
    parts: Vec<usize>,
    title: String,
    kind: FileImportKind,
}

impl Batch {
    pub(super) fn read(paths: &[&Path], cancel: &AtomicBool) -> Result<Self, AppError> {
        if paths.is_empty() {
            return Err(invalid_field("files"));
        }
        let mut batch = Self {
            files: Vec::with_capacity(paths.len()),
            names: Vec::with_capacity(paths.len()),
            hashes: Vec::with_capacity(paths.len()),
        };
        for (index, path) in paths.iter().enumerate() {
            check_cancel(cancel)?;
            let (file, hash) =
                read_hashed_manuscript_file(path).map_err(|error| in_file(error, index))?;
            batch.files.push(file);
            batch.hashes.push(hash);
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            batch.names.push(clean(&name));
        }
        Ok(batch)
    }

    /// Dựng, kiểm và nén nội dung của từng mục được chọn.
    pub(super) fn prepare(
        &self,
        request: &VaultFileImportReq,
        cancel: &AtomicBool,
    ) -> Result<Prepared, AppError> {
        let split = split_files_by(&self.files, request.split.clone().into())?;
        let keep_volumes = !request.skip_volumes && request.destination.takes_volumes();
        let mut items = Vec::new();
        for group in groups(&split, request, keep_volumes)? {
            check_cancel(cancel)?;
            let parts: Vec<_> = group
                .parts
                .iter()
                .filter_map(|index| {
                    let chapter = split.chapters.get(*index)?;
                    Some((self.files.get(chapter.file)?, chapter))
                })
                .collect();
            let first = parts.first().map(|(_, chapter)| *chapter);
            let content = merged_content(&parts, request.drop_blank_paragraphs);
            let content = serde_json::to_value(content)
                .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
            let name = first.and_then(|chapter| self.names.get(chapter.file));
            items.push(Item {
                volume: first
                    .and_then(|chapter| chapter.volume)
                    .filter(|_| keep_volumes),
                title: group.title,
                kind: group.kind,
                content: ContentBlob::from_content(content)?.pack()?,
                label: limited(&format!("Nhập từ {}", name.map_or("", String::as_str))),
            });
        }
        if items.is_empty() {
            return Err(invalid_field("edits"));
        }
        let titles = volume_titles(&split, &request.volume_titles)?;
        let volumes = titles.into_iter().enumerate().filter(|_| keep_volumes);
        let volumes = volumes
            .map(|(index, title)| {
                let had_chapters = split
                    .chapters
                    .iter()
                    .any(|chapter| chapter.volume == Some(index));
                let kept = !had_chapters || items.iter().any(|item| item.volume == Some(index));
                kept.then_some(title)
            })
            .collect();
        Ok(Prepared {
            volumes,
            items,
            stem: match self.files.as_slice() {
                // macOS ghi tên tệp ở dạng tách dấu.
                [only] => limited(&only.stem.nfc().collect::<String>()),
                _ => String::new(),
            },
            source_kind: match self.files.first().map(|file| file.format) {
                Some(ManuscriptFormat::Markdown) => "md",
                Some(ManuscriptFormat::Text) => "txt",
                _ => "docx",
            },
            source_name: self.names.join(", "),
            source_hash: match self.hashes.as_slice() {
                [only] => only.clone(),
                many => Sha256::digest(many.concat())
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect(),
            },
        })
    }
}

// Lỗi đọc kèm vị trí của tệp, để màn nói tệp nào hỏng. Tên tệp không đi theo: lỗi vào nhật ký chẩn đoán.
fn in_file(mut error: AppError, index: usize) -> AppError {
    error.fields = Some(vec![FieldError {
        field: format!("files:{index}"),
        reason_key: "invalid".into(),
    }]);
    error
}

fn groups(
    split: &Split,
    request: &VaultFileImportReq,
    keep_volumes: bool,
) -> Result<Vec<Group>, AppError> {
    let mut edits = HashMap::new();
    for edit in &request.edits {
        let index = edit.chapter as usize;
        // Chỉnh hai lần một mục, hay mục không có, là bản xem trước khác với lượt này.
        if index >= split.chapters.len() || edits.insert(index, edit).is_some() {
            return Err(invalid_field("edits"));
        }
    }
    let order = chapter_order(split, &request.order, keep_volumes)?;
    let mut groups: Vec<Group> = Vec::new();
    // Mục liền trước có được chọn không: gộp vào mục đã bỏ là mất chữ mà không báo.
    let mut target = None;
    for (index, chapter) in order {
        let edit = edits.get(&index);
        let selected = edit
            .and_then(|edit| edit.selected)
            .unwrap_or(!chapter.unselected);
        if edit.is_some_and(|edit| edit.merge_into_previous) && selected {
            let previous = target
                .filter(|volume| !keep_volumes || *volume == chapter.volume)
                .and_then(|_| groups.last_mut())
                .ok_or_else(|| invalid_field("edits"))?;
            previous.parts.push(index);
            continue;
        }
        target = selected.then_some(chapter.volume);
        if !selected {
            continue;
        }
        let title = match edit.and_then(|edit| edit.title.as_deref()) {
            Some(title) => checked_title(title)?,
            None => limited(chapter.title.as_deref().unwrap_or_default()),
        };
        groups.push(Group {
            parts: vec![index],
            title,
            kind: edit
                .and_then(|edit| edit.kind)
                .unwrap_or_else(|| FileImportKind::of(chapter)),
        });
    }
    Ok(groups)
}

fn volume_titles(split: &Split, edited: &[Option<String>]) -> Result<Vec<String>, AppError> {
    if !edited.is_empty() && edited.len() != split.volumes.len() {
        return Err(invalid_field("volume_titles"));
    }
    let volumes = split.volumes.iter().enumerate();
    volumes
        .map(|(index, volume)| match edited.get(index) {
            Some(Some(title)) => checked_title(title),
            _ => Ok(limited(volume.title.as_deref().unwrap_or_default())),
        })
        .collect()
}

// Các mục theo thứ tự tác giả xếp. Còn cấp Quyển mà hai Quyển xen nhau thì số Chương không còn theo
// thứ tự Quyển, nên từ chối.
fn chapter_order<'a>(
    split: &'a Split,
    order: &[u32],
    keep_volumes: bool,
) -> Result<Vec<(usize, &'a SplitChapter)>, AppError> {
    if order.is_empty() {
        return Ok(split.chapters.iter().enumerate().collect());
    }
    let mut seen = vec![false; split.chapters.len()];
    let mut ordered = Vec::with_capacity(order.len());
    for index in order {
        let index = *index as usize;
        match (seen.get_mut(index), split.chapters.get(index)) {
            (Some(seen @ false), Some(chapter)) => {
                *seen = true;
                ordered.push((index, chapter));
            }
            _ => return Err(invalid_field("order")),
        }
    }
    let volumes = ordered.iter().map(|(_, chapter)| chapter.volume);
    if ordered.len() != split.chapters.len()
        || (keep_volumes && !volumes.eq(split.chapters.iter().map(|chapter| chapter.volume)))
    {
        return Err(invalid_field("order"));
    }
    Ok(ordered)
}

// Tên lấy từ tệp hay tên tệp có thể mang ký tự điều khiển; đổi ra khoảng trắng như luật đặt tên đòi.
fn clean(text: &str) -> String {
    let text = text.replace(
        |character: char| character.is_control() || matches!(character, '\u{2028}' | '\u{2029}'),
        " ",
    );
    text.trim().to_owned()
}

/// Chữ vừa với mọi ô tên của kho: không ký tự điều khiển, cắt ở ranh giới ký tự.
pub(super) fn limited(text: &str) -> String {
    let text: String = clean(text).chars().take(TITLE_LIMIT).collect();
    text.trim_end().to_owned()
}
