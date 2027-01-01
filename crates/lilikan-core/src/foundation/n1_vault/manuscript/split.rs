//! Tách danh sách khối thành Quyển và Chương. Không đọc lại tệp, không chép chữ.

use std::ops::Range;

use super::{
    cut::title_text,
    label::{LabelKind, heading_label, paragraph_label},
    limits::Limits,
    model::{Block, BlockKind, Inline, Loss, Manuscript, Marks, Report},
    numbers::{SourceNumber, VolumeNumbers, summarize},
    plan::{Piece, Plan},
    prefix::LinePrefix,
};
use crate::{
    common::{error::AppError, words::count_words},
    foundation::n1_vault::import::limits::limit_error,
};

/// Cách tách một tệp thành Chương.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitBy {
    /// Mỗi đề mục cấp này là một Chương; đề mục cấp cao hơn là Quyển.
    Heading(u8),
    /// Mỗi dòng «Chương N» là một Chương; dòng «Quyển N» là Quyển. «Mở đầu», «Vĩ thanh» đứng
    /// riêng một dòng cũng là một Chương.
    ChapterLine,
    /// Mỗi dòng ngắn bắt đầu bằng chữ này là một Chương; số trong chữ đại diện cho mọi số.
    LinePrefix(String),
    PageBreak,
    /// Cả tệp là một Chương; nhiều tệp thì mỗi tệp một Chương.
    Whole,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChapterKind {
    Main,
    /// Tên bắt đầu bằng «Ngoại truyện», hoặc tệp có dấu `NT-`.
    Side,
    /// Tên bắt đầu bằng «Phụ lục».
    Appendix,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitVolume {
    /// `None` khi tệp, hay tên tệp, chỉ ghi nhãn số, ví dụ «Quyển 1».
    pub title: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitChapter {
    /// Vị trí tệp trong danh sách đưa vào [`split_files`]; 0 khi tách một tệp.
    pub file: usize,
    /// Vị trí trong [`Split::volumes`].
    pub volume: Option<usize>,
    /// Tên đã bỏ nhãn số; `None` là chưa có tên.
    pub title: Option<String>,
    pub kind: ChapterKind,
    /// Số tác giả ghi ở nhãn trong tệp.
    pub source_number: Option<SourceNumber>,
    /// «Mở đầu», «Vĩ thanh»… trong lượt có «Chương N»: Chương không mang số.
    pub unnumbered: bool,
    /// «Phần đầu»: chữ đứng trước Chương đầu tiên của tệp hay của Quyển.
    pub front_matter: bool,
    /// Nên bỏ chọn sẵn ở bản xem trước: tệp Lilikan xuất từ Lưu trữ hoặc loại không số.
    pub unselected: bool,
    /// Số tiếng của thân Chương theo quy tắc đếm bản 1.
    pub words: u64,
    /// Dòng đầu của thân Chương, cắt ở giới hạn độ dài tên.
    pub first_line: String,
    pub(super) blocks: Range<usize>,
    pub(super) titles: Vec<TitleBlock>,
}

/// Khối làm nhãn hay tên của Chương hoặc Quyển, đứng ngay trước Chương này.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TitleBlock {
    pub block: usize,
    /// Tên bị cắt: cả đề mục thành đoạn đầu của Chương.
    pub keep_text: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub volumes: Vec<SplitVolume>,
    /// Theo đúng thứ tự trong tệp.
    pub chapters: Vec<SplitChapter>,
    /// Khoảng số gốc của từng Quyển có số, kèm chỗ trùng và chỗ nhảy.
    pub numbers: Vec<VolumeNumbers>,
    /// Những gì lượt tách bỏ hay đổi, cộng thêm vào báo cáo của lượt đọc.
    pub report: Report,
}

/// Tách một tệp. Tệp không có dấu hiệu của cách tách thì là một Chương; riêng
/// [`SplitBy::LinePrefix`] không khớp dòng nào thì không có Chương nào.
///
/// Lỗi: vượt số Chương tối đa thì `io.unreadable`, `reason = limit`; chữ đầu dòng trống thì
/// `input.invalid`, trường `prefix`.
pub fn split(manuscript: &Manuscript, by: SplitBy) -> Result<Split, AppError> {
    split_with_limits(manuscript, by, Limits::from_catalog()?)
}

pub(super) fn split_with_limits(
    manuscript: &Manuscript,
    by: SplitBy,
    limits: Limits,
) -> Result<Split, AppError> {
    let plan = Plan::of_one(manuscript, &by, limits)?;
    let mut builder = Builder::new(limits, plan.prefix);
    for file in &plan.files {
        builder.file(manuscript, 0, &file.pieces)?;
    }
    Ok(builder.done())
}

/// Mỗi tệp một Chương, xếp theo số ở tên tệp rồi tới tên. Dấu của tệp Lilikan xuất
/// (P-G29): `NT-` là ngoại truyện, xếp sau; `KS-`, `LT-` xếp cuối và bỏ chọn sẵn.
pub fn split_files(files: &[Manuscript]) -> Result<Split, AppError> {
    split_files_by(files, SplitBy::Whole)
}

/// Tách một lượt nhiều tệp, xếp như [`split_files`]. Một tệp thì như [`split`].
///
/// Tệp có từ hai dòng «Chương N», hoặc từ hai đề mục, thì tách bên trong; tệp còn lại là một
/// Chương. Mọi tệp đều nhiều Chương thì mỗi tệp không tự ghi dòng «Quyển» là một Quyển, tên
/// lấy từ tên tệp. Lỗi như [`split`].
pub fn split_files_by(files: &[Manuscript], by: SplitBy) -> Result<Split, AppError> {
    let limits = Limits::from_catalog()?;
    let plan = match files {
        [only] => Plan::of_one(only, &by, limits)?,
        _ => Plan::of_batch(files, &by, limits)?,
    };
    let volumes = files.len() > 1 && plan.files.iter().all(|file| file.many);
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_cached_key(|index| file_order(&files[*index].stem));
    let mut builder = Builder::new(limits, plan.prefix);
    for index in order {
        let manuscript = &files[index];
        let pieces = &plan.files[index].pieces;
        if volumes && !pieces.iter().any(|piece| piece.volume) {
            builder.file_volume(&manuscript.stem);
        }
        let first = builder.split.chapters.len();
        builder.file(manuscript, index, pieces)?;
        let group = file_group(&manuscript.stem);
        for chapter in &mut builder.split.chapters[first..] {
            match group {
                FileGroup::Main => {}
                FileGroup::Side => chapter.kind = ChapterKind::Side,
                FileGroup::Unnumbered | FileGroup::Archived => {
                    chapter.unselected = true;
                    builder.split.report.add(Loss::Unselected, 1);
                }
            }
        }
    }
    Ok(builder.done())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FileGroup {
    Main,
    Side,
    Unnumbered,
    Archived,
}

fn file_group(stem: &str) -> FileGroup {
    match stem.get(..3) {
        Some("NT-") => FileGroup::Side,
        Some("KS-") => FileGroup::Unnumbered,
        Some("LT-") => FileGroup::Archived,
        _ => FileGroup::Main,
    }
}

// Mọi số trong tên, để «Quyển 1 Chương 10» đứng sau «Quyển 1 Chương 2». Tên không có
// số đứng sau tên có số.
fn file_order(stem: &str) -> (FileGroup, bool, Vec<u64>, String) {
    let numbers: Vec<u64> = stem
        .split(|character: char| !character.is_ascii_digit())
        .filter(|digits| !digits.is_empty())
        .map(|digits| digits.parse().unwrap_or(u64::MAX))
        .collect();
    (
        file_group(stem),
        numbers.is_empty(),
        numbers,
        stem.to_lowercase(),
    )
}

/// Tên lấy từ một khối: đã bỏ nhãn số, gộp dòng, cắt theo giới hạn.
struct Heading {
    title: Option<String>,
    kind: ChapterKind,
    number: Option<String>,
    removed_label: bool,
    source: TitleBlock,
}

impl Heading {
    fn of(
        manuscript: &Manuscript,
        index: usize,
        volume: bool,
        prefix: Option<&LinePrefix>,
        title_limit: usize,
    ) -> Self {
        let block = &manuscript.blocks[index];
        let prefixed = prefix.filter(|_| !volume);
        if let Some(line) = prefixed.and_then(|prefix| prefix.read(manuscript.format, block)) {
            let title = one_line(&line.title);
            return Self::cut(
                index,
                title,
                ChapterKind::Main,
                line.number,
                true,
                title_limit,
            );
        }
        let text = title_text(block);
        let label = if matches!(block.kind, BlockKind::Heading(_)) {
            heading_label(&text)
        } else {
            paragraph_label(&text, title_limit)
        };
        // App chỉ tự ghi «Chương N», nên Chương tên «Phần hai» mà bỏ nhãn là mất tên.
        let label = label.filter(|label| volume || label.kind != LabelKind::Volume);
        let kind = match label.as_ref().map(|label| label.kind) {
            Some(LabelKind::Side) => ChapterKind::Side,
            Some(LabelKind::Appendix) => ChapterKind::Appendix,
            _ => ChapterKind::Main,
        };
        let (mut title, mut removed_label) = match &label {
            Some(label) => (one_line(label.title), label.title.len() < text.trim().len()),
            None => (one_line(&text), false),
        };
        removed_label |= text.len() < block.text().len();
        if title.is_empty() && kind == ChapterKind::Appendix {
            // App không đánh số phụ lục, nên bỏ «Phụ lục 1» là mất tên.
            (title, removed_label) = (one_line(&text), false);
        }
        let number = label.and_then(|label| label.number);
        Self::cut(index, title, kind, number, removed_label, title_limit)
    }

    fn cut(
        block: usize,
        mut title: String,
        kind: ChapterKind,
        number: Option<String>,
        removed_label: bool,
        title_limit: usize,
    ) -> Self {
        let cut = title.char_indices().nth(title_limit).map(|(at, _)| at);
        if let Some(at) = cut {
            title.truncate(at);
            title.truncate(title.trim_end().len());
        }
        Self {
            title: (!title.is_empty()).then_some(title),
            kind,
            number,
            removed_label,
            source: TitleBlock {
                block,
                keep_text: cut.is_some(),
            },
        }
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// Tên là chữ trần. Đậm, nghiêng ở tên thường do kiểu đề mục nên không kể; ba dấu này thì tác giả
// tự đặt, mất phải nói. Mỗi vùng chữ liền nhau kể một lần.
fn report_dropped_marks(block: &Block, report: &mut Report) {
    let mut previous = Marks::default();
    for inline in &block.content {
        let Inline::Text { marks, .. } = inline else {
            continue;
        };
        let started = [
            (Loss::Underline, marks.underline && !previous.underline),
            (Loss::Strikethrough, marks.strike && !previous.strike),
            (
                Loss::Link,
                marks.link.is_some() && marks.link != previous.link,
            ),
        ];
        for (loss, started) in started {
            report.add(loss, u64::from(started));
        }
        previous = marks.clone();
    }
}

struct Builder {
    split: Split,
    limits: Limits,
    prefix: Option<LinePrefix>,
    // Khối tên Quyển chờ Chương kế tiếp nhận phần chữ bị cắt và chú thích của nó.
    pending: Vec<TitleBlock>,
}

impl Builder {
    fn new(limits: Limits, prefix: Option<LinePrefix>) -> Self {
        Self {
            split: Split {
                volumes: Vec::new(),
                chapters: Vec::new(),
                numbers: Vec::new(),
                report: Report::default(),
            },
            limits,
            prefix,
            pending: Vec::new(),
        }
    }

    fn done(mut self) -> Split {
        self.split.numbers = summarize(&self.split.chapters);
        self.split
    }

    // Quyển lấy tên từ tên tệp; «Quyển 1» chỉ là nhãn số, như khi đứng trong tệp.
    fn file_volume(&mut self, stem: &str) {
        let label = heading_label(stem).filter(|label| label.kind == LabelKind::Volume);
        let title = one_line(label.map_or(stem, |label| label.title));
        self.split.volumes.push(SplitVolume {
            title: (!title.is_empty()).then_some(title),
        });
    }

    fn file(
        &mut self,
        manuscript: &Manuscript,
        file: usize,
        pieces: &[Piece],
    ) -> Result<(), AppError> {
        for piece in pieces {
            let body = piece.body.clone();
            let mut front = piece.front;
            if let Some(head) = piece.head.filter(|_| piece.volume) {
                let heading = self.heading(manuscript, head, true);
                self.pending.push(heading.source);
                self.split.volumes.push(SplitVolume {
                    title: heading.title,
                });
                front = true;
            }
            if !front {
                self.push(manuscript, file, Some(piece), body)?;
            } else if !manuscript.blocks[body.clone()]
                .iter()
                .all(Block::is_edgeless)
            {
                self.push(manuscript, file, None, body)?;
            }
        }
        self.finish_file(manuscript, file)
    }

    fn heading(&mut self, manuscript: &Manuscript, block: usize, volume: bool) -> Heading {
        let prefix = self.prefix.as_ref();
        let heading = Heading::of(manuscript, block, volume, prefix, self.limits.title);
        let report = &mut self.split.report;
        if !heading.source.keep_text {
            report_dropped_marks(&manuscript.blocks[block], report);
        }
        report.add(Loss::NumberLabel, u64::from(heading.removed_label));
        report.add(Loss::LongTitle, u64::from(heading.source.keep_text));
        heading
    }

    // Tên Quyển cuối còn chữ bị cắt hay chú thích mà không có Chương nào theo sau.
    fn finish_file(&mut self, manuscript: &Manuscript, file: usize) -> Result<(), AppError> {
        let owed = self.pending.iter().any(|title| {
            title.keep_text
                || manuscript.blocks[title.block]
                    .content
                    .iter()
                    .any(|inline| matches!(inline, Inline::Note(_)))
        });
        if owed {
            let end = manuscript.blocks.len();
            self.push(manuscript, file, None, end..end)?;
        }
        // Khối đang chờ là của tệp này, Chương của tệp sau không nhận được.
        self.pending.clear();
        Ok(())
    }

    // Một Chương; không có `piece` là «Phần đầu».
    fn push(
        &mut self,
        manuscript: &Manuscript,
        file: usize,
        piece: Option<&Piece>,
        blocks: Range<usize>,
    ) -> Result<(), AppError> {
        if self.split.chapters.len() >= self.limits.chapters {
            return Err(limit_error("chapters"));
        }
        let mut titles = std::mem::take(&mut self.pending);
        let (mut title, mut kind, mut number) = (None, ChapterKind::Main, None);
        if let Some(head) = piece.and_then(|piece| piece.head) {
            let heading = self.heading(manuscript, head, false);
            titles.push(heading.source);
            (title, kind, number) = (heading.title, heading.kind, heading.number);
        }
        if let Some(below) = piece.and_then(|piece| piece.below.as_ref()) {
            let heading = self.heading(manuscript, below.block, false);
            titles.push(heading.source);
            title = heading.title;
        }
        let mut chapter = SplitChapter {
            file,
            volume: self.split.volumes.len().checked_sub(1),
            title,
            kind,
            source_number: number.map(SourceNumber::new),
            unnumbered: piece.is_some_and(|piece| piece.unnumbered),
            front_matter: piece.is_none(),
            unselected: false,
            words: 0,
            first_line: String::new(),
            blocks,
            titles,
        };
        self.measure(manuscript, &mut chapter);
        self.split.chapters.push(chapter);
        Ok(())
    }

    // Số tiếng và dòng đầu của đúng phần chữ sẽ nằm trong nội dung Chương.
    fn measure(&self, manuscript: &Manuscript, chapter: &mut SplitChapter) {
        let titles = chapter.titles.iter().map(|title| {
            let block = &manuscript.blocks[title.block];
            (block, title.keep_text)
        });
        let body = manuscript.chapter_blocks(chapter).iter();
        let mut words = 0;
        let mut first_line = String::new();
        for (block, visible) in titles.chain(body.map(|block| (block, true))) {
            if visible {
                let text = block.text();
                words += count_words(&text);
                if first_line.is_empty()
                    && let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty())
                {
                    first_line = line.chars().take(self.limits.title).collect();
                }
            }
            for inline in &block.content {
                if let Inline::Note(note) = inline {
                    let note = manuscript.notes.get(*note).into_iter().flatten();
                    words += note.map(|block| count_words(&block.text())).sum::<u64>();
                }
            }
        }
        (chapter.words, chapter.first_line) = (words, first_line);
    }
}

impl Block {
    pub(super) fn is_blank_or_page(&self) -> bool {
        self.kind == BlockKind::PageBreak || (self.kind == BlockKind::Paragraph && self.is_blank())
    }

    // Không có gì để giữ ở «Phần đầu»: đoạn rỗng, ngắt trang, dấu ngăn cảnh đứng một mình.
    fn is_edgeless(&self) -> bool {
        self.kind == BlockKind::SceneBreak || self.is_blank_or_page()
    }
}
