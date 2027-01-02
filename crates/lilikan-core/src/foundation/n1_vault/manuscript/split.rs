//! Tách danh sách khối thành Quyển và Chương. Không đọc lại tệp, không chép chữ.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;

use super::{
    cut::title_text,
    label::{LabelKind, UnnumberedPlace, heading_label, paragraph_label, unnumbered_name},
    limits::Limits,
    model::{Block, BlockKind, Inline, Loss, Manuscript, Marks, Report},
    numbers::{SourceNumber, VolumeNumbers, summarize},
    plan::{Piece, Plan},
    prefix::LinePrefix,
    words::count_words,
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::{
        export::{ExportGroup, read_prefix},
        import::limits::limit_error,
    },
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
    /// «Mở đầu», «Vĩ thanh»… trong lượt có «Chương N», hoặc là tên tệp: Chương không mang số.
    pub unnumbered: bool,
    /// «Phần đầu»: chữ đứng trước Chương đầu tiên của tệp hay của Quyển.
    pub front_matter: bool,
    /// Nên bỏ chọn sẵn ở bản xem trước: tệp Lilikan xuất từ Lưu trữ hoặc loại không số.
    pub unselected: bool,
    /// Tệp Lilikan xuất của Chương không số mà tên không nói vị trí, nên đứng sau các tệp có số.
    pub unplaced: bool,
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

/// Mỗi tệp một Chương, xếp theo số ở tên tệp rồi tới tên. Tệp không số đứng sau tệp có số, riêng
/// «Mở đầu», «Lời mở đầu», «Tiền truyện» đứng đầu và «Kết», «Vĩ thanh» đứng cuối. Dấu của tệp
/// Lilikan xuất (P-G29): `KS-` là Chương không số, xếp theo tên như trên; `NT-` là ngoại
/// truyện, xếp sau; `LT-` xếp cuối và bỏ chọn sẵn.
pub fn split_files(files: &[Manuscript]) -> Result<Split, AppError> {
    split_files_by(files, SplitBy::Whole)
}

/// Tách một lượt nhiều tệp, xếp như [`split_files`]. Một tệp thì như [`split`].
///
/// Tệp có từ hai dòng «Chương N», hoặc từ hai đề mục, thì tách bên trong; tệp còn lại là một
/// Chương, không có dòng tên thì lấy tên từ tên tệp. Mọi tệp đều nhiều Chương thì mỗi tệp không tự
/// ghi dòng «Quyển» là một Quyển, tên lấy từ tên tệp. Lỗi như [`split`].
pub fn split_files_by(files: &[Manuscript], by: SplitBy) -> Result<Split, AppError> {
    let limits = Limits::from_catalog()?;
    let plan = match files {
        [only] => Plan::of_one(only, &by, limits)?,
        _ => Plan::of_batch(files, &by, limits)?,
    };
    let volumes = files.len() > 1 && plan.files.iter().all(|file| file.many);
    let places: Vec<_> = files.iter().map(|file| file_order(&file.stem)).collect();
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_key(|index| &places[*index]);
    let follows_numbers = places
        .iter()
        .any(|place| (place.0, &place.1) == (ExportGroup::Main, &FilePlace::Numbered));
    // Không tệp nào có số thì «Mở đầu» cũng chỉ là một tên, như đề mục cùng tên trong một tệp.
    let numbered = files.iter().zip(&plan.files).any(|(file, plan)| {
        plan.pieces.iter().any(|piece| piece.numbered)
            || (!stem_is_unnumbered(&file.stem)
                && file
                    .stem
                    .contains(|character: char| character.is_ascii_digit()))
    });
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
        let unnamed = files.len() > 1
            && !plan.files[index].many
            && pieces.iter().all(|piece| piece.head.is_none());
        let unnumbered = match group {
            // Lilikan chỉ ghi dấu này cho Chương không số, mỗi tệp một Chương.
            ExportGroup::Unnumbered => {
                pieces.iter().filter(|piece| piece.is_chapter()).count() == 1
            }
            _ => {
                files.len() > 1
                    && !plan.files[index].many
                    && numbered
                    && stem_is_unnumbered(&manuscript.stem)
            }
        };
        for chapter in &mut builder.split.chapters[first..] {
            if unnamed {
                (chapter.title, chapter.kind) = stem_title(&manuscript.stem, limits.title);
            }
            // Tên viết trong tệp được giữ; số viết trong tệp thì thắng tên tệp.
            if unnumbered && chapter.source_number.is_none() && !chapter.front_matter {
                chapter.unnumbered = true;
                chapter.unplaced = follows_numbers
                    && group == ExportGroup::Unnumbered
                    && places[index].1 == FilePlace::Other;
            }
            match group {
                ExportGroup::Main | ExportGroup::Unnumbered => {}
                ExportGroup::Side => chapter.kind = ChapterKind::Side,
                ExportGroup::Archived => {
                    chapter.unselected = true;
                    builder.split.report.add(Loss::Unselected, 1);
                }
            }
        }
    }
    Ok(builder.done())
}

fn file_group(stem: &str) -> ExportGroup {
    read_prefix(stem).map_or(ExportGroup::Main, |(group, _)| group)
}

/// Tên Chương đề sẵn từ tên tệp, khi trong tệp không có dòng nào làm tên: bỏ dấu của tệp xuất,
/// «Chương N», hoặc số đứng một mình có dấu ngăn liền sau. Chỉ còn số thì chưa có tên.
fn stem_title(stem: &str, title_limit: usize) -> (Option<String>, ChapterKind) {
    let stem = read_prefix(stem).map_or(stem, |(_, name)| name);
    let stem: String = one_line(stem).nfc().collect();
    // Windows không cho «:» ở tên tệp; Word ghi «_» thay vào.
    let typed = stem.replace('_', ":");
    let label = heading_label(&typed).filter(|label| label.kind != LabelKind::Volume);
    let (title, kind) = match &label {
        Some(label) => {
            let kind = match label.kind {
                LabelKind::Side => ChapterKind::Side,
                LabelKind::Appendix => ChapterKind::Appendix,
                _ => ChapterKind::Main,
            };
            // Hai chuỗi cùng độ dài, nên đoạn đuôi của tên gốc giữ đúng dấu «_» ở giữa tên.
            let title = match typed.strip_suffix(label.title) {
                Some(before) => &stem[before.len()..],
                None => label.title,
            };
            // App không đánh số phụ lục, nên bỏ «Phụ lục 1» là mất tên.
            let keeps_label = title.is_empty() && kind == ChapterKind::Appendix;
            (if keeps_label { stem.as_str() } else { title }, kind)
        }
        None => (strip_file_number(&stem), ChapterKind::Main),
    };
    let title: String = title.chars().take(title_limit).collect();
    let title = title.trim().to_owned();
    ((!title.is_empty()).then_some(title), kind)
}

// «Mở đầu», «00 - Vĩ thanh» ở tên tệp: Chương không số, như đề mục cùng tên trong tệp. Tệp Lilikan
// xuất mà có số thì giữ số.
fn stem_is_unnumbered(stem: &str) -> bool {
    let name = match read_prefix(stem) {
        Some((ExportGroup::Main | ExportGroup::Side, _)) => return false,
        Some((_, name)) => name,
        None => stem,
    };
    let name: String = one_line(name).nfc().collect();
    unnumbered_name(strip_file_number(&name)).is_some()
}

// «12 - Bến sớm», «03. Bến sớm» thành «Bến sớm»; «3 ngày mưa», «1.5 triệu» giữ nguyên.
fn strip_file_number(stem: &str) -> &str {
    let digits = stem.bytes().take_while(u8::is_ascii_digit).count();
    let rest = stem[digits..].trim_start();
    if digits == 0 || rest.is_empty() {
        return rest;
    }
    let title = rest.trim_start_matches(['-', '–', '—', '.', '_', ':']);
    if title.len() == rest.len() || title.starts_with(|next: char| next.is_ascii_digit()) {
        return stem;
    }
    title.trim_start()
}

/// Chỗ của tệp trong nhóm của nó, theo đúng thứ tự khai báo.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum FilePlace {
    Opening,
    Numbered,
    Other,
    Closing,
}

// Mọi số trong tên, để «Quyển 1 Chương 10» đứng sau «Quyển 1 Chương 2».
fn file_order(stem: &str) -> (ExportGroup, FilePlace, Vec<u64>, String) {
    let numbers: Vec<u64> = stem
        .split(|character: char| !character.is_ascii_digit())
        .filter(|digits| !digits.is_empty())
        .map(|digits| digits.parse().unwrap_or(u64::MAX))
        .collect();
    let (group, name) = read_prefix(stem).unwrap_or((ExportGroup::Main, stem));
    // Chương không số đứng cùng nhóm với Chương thường; số trong tên của nó chỉ là chữ.
    let (group, named) = match group {
        ExportGroup::Unnumbered => (ExportGroup::Main, true),
        group => (group, numbers.is_empty()),
    };
    let place = if named {
        let name: String = one_line(name).nfc().collect();
        match unnumbered_name(&name) {
            Some((_, UnnumberedPlace::Opening)) => FilePlace::Opening,
            Some((_, UnnumberedPlace::Closing)) => FilePlace::Closing,
            None => FilePlace::Other,
        }
    } else {
        FilePlace::Numbered
    };
    (group, place, numbers, name.to_lowercase())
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
            unplaced: false,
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
