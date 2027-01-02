//! Bản xem trước của một lượt nhập tệp. Không ghi gì vào kho.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::atomic::AtomicBool,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{
    FileImportDestination, FileImportKind, FileImportSource, FileImportSplit, plan::Batch,
    write::check_destination,
};
use crate::{
    common::error::AppError,
    foundation::{
        n1_vault::{
            manuscript::{
                Loss, Manuscript, QuoteStyle, Split, SplitChapter, blank_paragraphs,
                main_quote_style, split_files_by, suggest_split_files,
            },
            storage::{DbFile, Vault},
        },
        n2_library::{chapter::read_chapters, storage::story_context},
        n4_versions::{first_written_line, read_content, read_working_revision},
    },
};

/// Chữ đầu mỗi Chương ở bản xem trước, theo hợp đồng của lệnh.
const EXCERPT_CHARS: usize = 300;

/// Loại «Chương» có sẵn của mọi Truyện.
const MAIN_KIND: &str = "main";

/// Xem trước các tệp ở `paths`. Cách tách trống thì dùng cách gợi ý, lựa chọn dòng trống cũng vậy.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileImportPreviewReq {
    pub paths: Vec<String>,
    pub split: Option<FileImportSplit>,
    pub drop_blank_paragraphs: Option<bool>,
    pub skip_volumes: bool,
    /// Trống khi tác giả chưa chọn nơi nhận.
    pub destination: Option<FileImportDestination>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportOption {
    pub split: FileImportSplit,
    pub chapters: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportChapter {
    /// Vị trí trong `files`.
    pub file: u32,
    /// Vị trí trong `volumes`.
    pub volume: Option<u32>,
    pub title: Option<String>,
    pub kind: FileImportKind,
    /// Số tác giả ghi trong tệp, ví dụ «12», «5-6».
    pub source_number: Option<String>,
    #[ts(type = "number")]
    pub words: u64,
    /// Chữ đầu Chương, đúng như sẽ nằm trong kho.
    pub excerpt: String,
    pub selected: bool,
    /// Chương này có thể đã có trong Truyện đích: có Chương cùng tên, hoặc cả hai chưa đặt tên và
    /// trùng cả số lẫn dòng đầu của bài.
    pub title_exists: bool,
    /// Chương không số đứng sau các Chương có số vì tên tệp không nói vị trí.
    pub unplaced: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportJump {
    /// Vị trí trong `chapters` của Chương mang số `to`.
    pub chapter: u32,
    #[ts(type = "number")]
    pub from: u64,
    #[ts(type = "number")]
    pub to: u64,
}

/// Khoảng số gốc của một Quyển, kèm chỗ trùng và chỗ nhảy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportNumbers {
    pub volume: Option<u32>,
    #[ts(type = "number")]
    pub first: u64,
    #[ts(type = "number")]
    pub last: u64,
    pub repeated: Vec<u32>,
    pub jumps: Vec<FileImportJump>,
}

/// Một thứ không giữ được, `kind` là mã của [`Loss`] dạng `snake_case`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportLoss {
    pub kind: String,
    #[ts(type = "number")]
    pub count: u64,
}

/// Mã của thiết lập `ed.quote_style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FileImportQuoteStyle {
    Curly,
    Straight,
}

impl From<QuoteStyle> for FileImportQuoteStyle {
    fn from(style: QuoteStyle) -> Self {
        match style {
            QuoteStyle::Curly => Self::Curly,
            QuoteStyle::Straight => Self::Straight,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileImportPreview {
    /// Gửi lại nguyên danh sách này khi nhập.
    pub files: Vec<FileImportSource>,
    pub split: FileImportSplit,
    pub options: Vec<FileImportOption>,
    /// Tên các Quyển trong tệp.
    pub volumes: Vec<Option<String>>,
    /// Tệp có Quyển nhưng nơi nhận không chứa được, hoặc tác giả chọn bỏ cấp Quyển.
    pub volumes_dropped: bool,
    pub chapters: Vec<FileImportChapter>,
    pub numbers: Vec<FileImportNumbers>,
    pub losses: Vec<FileImportLoss>,
    pub has_blank_paragraphs: bool,
    pub suggest_drop_blank: bool,
    /// Lựa chọn đã dùng để dựng `excerpt`.
    pub drop_blank_paragraphs: bool,
    /// Kiểu ngoặc kép tệp dùng nhiều hơn; trống khi không có ngoặc kép hoặc hai kiểu bằng nhau.
    pub quote_style: Option<FileImportQuoteStyle>,
}

/// Đọc và tách các tệp. Lỗi như [`vault_file_import`](super::vault_file_import), trừ `conflict.*`.
/// Không đọc được một tệp thì `fields` nói vị trí của nó trong `paths`, dạng `files:<vị trí>`.
pub fn vault_file_import_preview(
    vault: &Vault,
    req: &FileImportPreviewReq,
) -> Result<FileImportPreview, AppError> {
    if let Some(destination) = &req.destination {
        check_destination(vault, destination)?;
    }
    let paths: Vec<&Path> = req.paths.iter().map(Path::new).collect();
    let batch = Batch::read(&paths, &AtomicBool::new(false))?;
    let suggestion = suggest_split_files(&batch.files)?;
    let by = match req.split.clone() {
        Some(split) => split.into(),
        None => suggestion.recommended,
    };
    let split = split_files_by(&batch.files, by.clone())?;
    let existing = match &req.destination {
        Some(destination) => Existing::read(vault, destination, &split)?,
        None => Existing::default(),
    };
    let blanks = blank_paragraphs(&batch.files, &split);
    let drop_blank = req.drop_blank_paragraphs.unwrap_or(blanks.suggest_drop);
    let chapters = split
        .chapters
        .iter()
        .map(|chapter| {
            let file = batch.files.get(chapter.file);
            let content = file.map(|file| {
                file.chapter_content(chapter, drop_blank)
                    .excerpt(EXCERPT_CHARS)
            });
            Ok(FileImportChapter {
                file: number(chapter.file)?,
                volume: chapter.volume.map(number).transpose()?,
                title: chapter.title.clone(),
                kind: FileImportKind::of(chapter),
                source_number: chapter
                    .source_number
                    .as_ref()
                    .map(|found| found.text.clone()),
                words: chapter.words,
                excerpt: content.unwrap_or_default(),
                selected: !chapter.unselected,
                title_exists: file.is_some_and(|file| existing.has(file, chapter)),
                unplaced: chapter.unplaced,
            })
        })
        .collect::<Result<_, AppError>>()?;
    let numbers = split
        .numbers
        .iter()
        .map(|found| {
            let jumps = found.jumps.iter().map(|jump| {
                Ok(FileImportJump {
                    chapter: number(jump.chapter)?,
                    from: jump.from,
                    to: jump.to,
                })
            });
            Ok(FileImportNumbers {
                volume: found.volume.map(number).transpose()?,
                first: found.first,
                last: found.last,
                repeated: found
                    .repeated
                    .iter()
                    .copied()
                    .map(number)
                    .collect::<Result<_, _>>()?,
                jumps: jumps.collect::<Result<_, AppError>>()?,
            })
        })
        .collect::<Result<_, AppError>>()?;
    let mut report = split.report.clone();
    for file in &batch.files {
        report.merge(&file.report);
    }
    let options = suggestion.options.into_iter().map(|option| {
        Ok(FileImportOption {
            split: option.by.into(),
            chapters: number(option.chapters)?,
        })
    });
    let keeps = req
        .destination
        .as_ref()
        .is_none_or(FileImportDestination::takes_volumes);
    Ok(FileImportPreview {
        files: req
            .paths
            .iter()
            .zip(&batch.hashes)
            .map(|(path, sha256)| FileImportSource {
                path: path.clone(),
                sha256: sha256.clone(),
            })
            .collect(),
        split: by.into(),
        options: options.collect::<Result<_, AppError>>()?,
        volumes_dropped: !split.volumes.is_empty() && (req.skip_volumes || !keeps),
        volumes: split
            .volumes
            .into_iter()
            .map(|volume| volume.title)
            .collect(),
        chapters,
        numbers,
        losses: report
            .iter()
            .map(|(loss, count)| FileImportLoss {
                kind: loss_code(loss).to_owned(),
                count,
            })
            .collect(),
        has_blank_paragraphs: blanks.present,
        suggest_drop_blank: blanks.suggest_drop,
        drop_blank_paragraphs: drop_blank,
        quote_style: main_quote_style(&batch.files).map(Into::into),
    })
}

/// Những gì dùng để nhận ra Chương đã có trong Truyện đích.
#[derive(Default)]
struct Existing {
    // Chữ thường: «Bến Sớm» và «Bến sớm» là trùng với mắt tác giả.
    titles: HashSet<String>,
    // Dòng đầu của các Chương chưa đặt tên, theo số.
    untitled: HashMap<i64, String>,
}

impl Existing {
    fn read(
        vault: &Vault,
        destination: &FileImportDestination,
        split: &Split,
    ) -> Result<Self, AppError> {
        let Some(story_id) = destination.story_id() else {
            return Ok(Self::default());
        };
        // Chỉ mở bài của Chương có số trùng với một Chương không tên trong tệp.
        let wanted: HashSet<i64> = split.chapters.iter().filter_map(untitled_number).collect();
        vault.read(DbFile::Workspace, |conn| {
            let context_id = story_context(conn, story_id, None)?;
            let mut existing = Self::default();
            for chapter in read_chapters(conn, context_id)? {
                if !chapter.title.is_empty() {
                    existing.titles.insert(chapter.title.to_lowercase());
                } else if let (Some(number), Some(doc_id)) = (chapter.chapter_no, chapter.doc_id)
                    // Ngoại truyện có dãy số riêng, trùng số không nói lên gì.
                    && chapter.kind_id == MAIN_KIND
                    && wanted.contains(&number)
                {
                    let revision = read_working_revision(conn, context_id, doc_id)?;
                    let line = match read_content(conn, &revision.content_key) {
                        Ok(content) => first_written_line(&content),
                        // Một bài hỏng thì không so được, nhưng không chặn lượt nhập.
                        Err(error) if error.code == "db.integrity" => None,
                        Err(error) => return Err(error),
                    };
                    existing.untitled.extend(line.map(|line| (number, line)));
                }
            }
            Ok(existing)
        })
    }

    fn has(&self, file: &Manuscript, chapter: &SplitChapter) -> bool {
        if chapter.front_matter {
            return false;
        }
        match &chapter.title {
            Some(title) => self.titles.contains(&title.to_lowercase()),
            None => untitled_number(chapter)
                .and_then(|number| self.untitled.get(&number))
                .is_some_and(|line| first_line(file, chapter).as_ref() == Some(line)),
        }
    }
}

// Số trong tệp của Chương chưa có tên.
fn untitled_number(chapter: &SplitChapter) -> Option<i64> {
    if chapter.title.is_some() {
        return None;
    }
    i64::try_from(chapter.source_number.as_ref()?.value?).ok()
}

// Dòng đầu lấy trên đúng nội dung sẽ ghi, cùng phép cắt với Chương đang có.
fn first_line(file: &Manuscript, chapter: &SplitChapter) -> Option<String> {
    let content = serde_json::to_value(file.chapter_content(chapter, false)).ok()?;
    first_written_line(&content)
}

fn number(value: usize) -> Result<u32, AppError> {
    u32::try_from(value)
        .map_err(|_| AppError::new("internal.bug").with_detail("Import index overflow"))
}

fn loss_code(loss: Loss) -> &'static str {
    match loss {
        Loss::Image => "image",
        Loss::Comment => "comment",
        Loss::HeaderFooter => "header_footer",
        Loss::TableOfContents => "table_of_contents",
        Loss::HiddenText => "hidden_text",
        Loss::TrackedChange => "tracked_change",
        Loss::TextStyle => "text_style",
        Loss::Underline => "underline",
        Loss::Strikethrough => "strikethrough",
        Loss::Link => "link",
        Loss::TextBox => "text_box",
        Loss::Table => "table",
        Loss::ListItem => "list_item",
        Loss::Footnote => "footnote",
        Loss::Equation => "equation",
        Loss::Symbol => "symbol",
        Loss::NumberLabel => "number_label",
        Loss::LongTitle => "long_title",
        Loss::Unselected => "unselected",
    }
}
