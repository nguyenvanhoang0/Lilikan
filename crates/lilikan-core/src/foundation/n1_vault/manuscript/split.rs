//! Tách danh sách khối thành Quyển và Chương. Không đọc lại tệp, không chép chữ.

use std::{collections::BTreeMap, ops::Range};

use super::{
    label::{Label, LabelKind, heading_label, paragraph_label},
    limits::Limits,
    model::{Block, BlockKind, Inline, Loss, Manuscript, ManuscriptFormat, Marks, Report},
    words::count_words,
};
use crate::{common::error::AppError, foundation::n1_vault::import::limits::limit_error};

/// Cách tách một tệp thành Chương.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitBy {
    /// Mỗi đề mục cấp này là một Chương; đề mục cấp cao hơn là Quyển.
    Heading(u8),
    /// Mỗi dòng «Chương N» là một Chương; dòng «Quyển N» là Quyển.
    ChapterLine,
    PageBreak,
    /// Cả tệp là một Chương.
    Whole,
}

/// Một cách tách kèm số Chương nó cho ra, không tính «Phần đầu».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitOption {
    pub by: SplitBy,
    pub chapters: usize,
}

/// Các cách tách dùng được với một tệp và cách nên chọn sẵn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitSuggestion {
    pub recommended: SplitBy,
    pub options: Vec<SplitOption>,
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
    /// `None` khi tệp chỉ ghi nhãn số, ví dụ «Quyển 1».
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

/// Khối làm tên Chương hoặc Quyển đứng ngay trước Chương này.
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
    /// Những gì lượt tách bỏ hay đổi, cộng thêm vào báo cáo của lượt đọc.
    pub report: Report,
}

/// Tách một tệp. Vượt số Chương tối đa thì `io.unreadable`, `reason = limit`.
pub fn split(manuscript: &Manuscript, by: SplitBy) -> Result<Split, AppError> {
    split_with_limits(manuscript, by, Limits::from_catalog()?)
}

pub(super) fn split_with_limits(
    manuscript: &Manuscript,
    by: SplitBy,
    limits: Limits,
) -> Result<Split, AppError> {
    let mut builder = Builder::new(limits);
    let points = points(manuscript, by, limits.title);
    if points.iter().all(|point| point.volume) {
        // Không có dấu hiệu Chương nào theo cách này: cả tệp là một Chương.
        builder.segment(manuscript, 0, 0..manuscript.blocks.len())?;
        return Ok(builder.split);
    }
    if by == SplitBy::PageBreak {
        for range in pages(&manuscript.blocks) {
            builder.segment(manuscript, 0, range)?;
        }
        return Ok(builder.split);
    }
    let mut start = 0;
    let mut current: Option<Heading> = None;
    for point in &points {
        builder.close(manuscript, current.take(), start..point.block)?;
        let block = &manuscript.blocks[point.block];
        let heading = Heading::of(block, point.block, point.volume, limits.title);
        if point.volume {
            builder.volume(manuscript, heading);
        } else {
            current = Some(heading);
        }
        start = point.block + 1;
    }
    builder.close(manuscript, current, start..manuscript.blocks.len())?;
    builder.finish(manuscript)?;
    Ok(builder.split)
}

/// Gợi ý cách tách. `options` luôn có [`SplitBy::Whole`], các cách khác chỉ có mặt khi
/// tệp có dấu hiệu tương ứng.
pub fn suggest_split(manuscript: &Manuscript) -> Result<SplitSuggestion, AppError> {
    let limits = Limits::from_catalog()?;
    let blocks = &manuscript.blocks;
    let mut levels: BTreeMap<u8, Level> = BTreeMap::new();
    for block in blocks {
        if let BlockKind::Heading(level) = block.kind {
            let entry = levels.entry(level).or_default();
            entry.headings += 1;
            match heading_label(&title_text(block)).map(|label| label.kind) {
                Some(LabelKind::Volume) => entry.volumes += 1,
                Some(LabelKind::Chapter) => entry.chapters += 1,
                _ => {}
            }
        }
    }
    let count = |by| {
        points(manuscript, by, limits.title)
            .iter()
            .filter(|point| !point.volume)
            .count()
    };
    let mut options: Vec<SplitOption> = levels
        .keys()
        .map(|level| SplitBy::Heading(*level))
        .chain([SplitBy::ChapterLine, SplitBy::PageBreak])
        .map(|by| SplitOption {
            by,
            chapters: count(by),
        })
        .filter(|option| option.chapters > 0)
        .collect();
    options.push(SplitOption {
        by: SplitBy::Whole,
        chapters: 1,
    });
    let lines = options
        .iter()
        .find(|option| option.by == SplitBy::ChapterLine)
        .map_or(0, |option| option.chapters);
    Ok(SplitSuggestion {
        recommended: recommend(manuscript, &levels, lines),
        options,
    })
}

#[derive(Default)]
struct Level {
    headings: usize,
    volumes: usize,
    chapters: usize,
}

fn recommend(manuscript: &Manuscript, levels: &BTreeMap<u8, Level>, lines: usize) -> SplitBy {
    let labelled = levels
        .iter()
        .filter(|(_, level)| level.chapters > 0)
        .max_by_key(|(depth, level)| (level.chapters, std::cmp::Reverse(**depth)));
    if let Some((depth, level)) = labelled
        && level.chapters >= lines
    {
        return SplitBy::Heading(*depth);
    }
    let mut depths = levels.iter();
    let Some((depth, top)) = depths.next() else {
        return if lines > 0 {
            SplitBy::ChapterLine
        } else {
            SplitBy::Whole
        };
    };
    if lines > top.headings {
        return SplitBy::ChapterLine;
    }
    match depths.next() {
        Some((next, _)) if top.volumes > 0 || is_book_title(manuscript, *depth, top) => {
            SplitBy::Heading(*next)
        }
        _ => SplitBy::Heading(*depth),
    }
}

// Tệp Word có đúng một đề mục cấp cao nhất đứng ngay trước đề mục cấp dưới: đó là tên
// sách. Tệp `.md` thì một dòng `#` là tên Chương, đúng dạng Lilikan xuất ra.
fn is_book_title(manuscript: &Manuscript, depth: u8, level: &Level) -> bool {
    let mut seen = manuscript
        .blocks
        .iter()
        .filter(|block| !block.is_blank())
        .skip_while(|block| block.kind != BlockKind::Heading(depth))
        .skip(1);
    manuscript.format == ManuscriptFormat::Word
        && level.headings == 1
        && seen
            .next()
            .is_some_and(|block| matches!(block.kind, BlockKind::Heading(_)))
}

/// Mỗi tệp một Chương, xếp theo số ở tên tệp rồi tới tên. Dấu của tệp Lilikan xuất
/// (P-G29): `NT-` là ngoại truyện, xếp sau; `KS-`, `LT-` xếp cuối và bỏ chọn sẵn.
pub fn split_files(files: &[Manuscript]) -> Result<Split, AppError> {
    let limits = Limits::from_catalog()?;
    let mut order: Vec<usize> = (0..files.len()).collect();
    order.sort_by_cached_key(|index| file_order(&files[*index].stem));
    let mut builder = Builder::new(limits);
    for index in order {
        let manuscript = &files[index];
        builder.segment(manuscript, index, 0..manuscript.blocks.len())?;
        let Some(chapter) = builder.split.chapters.last_mut() else {
            continue;
        };
        match file_group(&manuscript.stem) {
            FileGroup::Main => {}
            FileGroup::Side => chapter.kind = ChapterKind::Side,
            FileGroup::Unnumbered | FileGroup::Archived => {
                chapter.unselected = true;
                builder.split.report.add(Loss::Unselected, 1);
            }
        }
    }
    Ok(builder.split)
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

pub(super) struct Point {
    pub block: usize,
    pub volume: bool,
}

pub(super) fn points(manuscript: &Manuscript, by: SplitBy, title_limit: usize) -> Vec<Point> {
    let blocks = &manuscript.blocks;
    match by {
        SplitBy::Whole => Vec::new(),
        SplitBy::Heading(level) => heading_points(blocks, level),
        SplitBy::ChapterLine => chapter_lines(blocks, title_limit),
        SplitBy::PageBreak => {
            let pages: Vec<_> = pages(blocks).collect();
            if pages.len() < 2 {
                return Vec::new();
            }
            pages
                .into_iter()
                .map(|range| Point {
                    block: range.start,
                    volume: false,
                })
                .collect()
        }
    }
}

fn heading_points(blocks: &[Block], level: u8) -> Vec<Point> {
    let kind_at = |block: &Block| heading_label(&title_text(block)).map(|label| label.kind);
    let has_chapter_labels = blocks.iter().any(|block| {
        block.kind == BlockKind::Heading(level) && kind_at(block) == Some(LabelKind::Chapter)
    });
    blocks
        .iter()
        .enumerate()
        .filter_map(|(index, block)| match block.kind {
            BlockKind::Heading(depth) if depth <= level => Some(Point {
                block: index,
                // «Quyển 1» và «Chương 1» cùng một cấp đề mục thì dòng trước vẫn là Quyển.
                volume: depth < level
                    || (has_chapter_labels && kind_at(block) == Some(LabelKind::Volume)),
            }),
            _ => None,
        })
        .collect()
}

fn line_label(block: &Block, title_limit: usize) -> Option<(LabelKind, Option<String>)> {
    let text = match block.kind {
        BlockKind::Paragraph => block.text(),
        BlockKind::Heading(_) => title_text(block),
        _ => return None,
    };
    let owned = |label: Label<'_>| (label.kind, label.number);
    if matches!(block.kind, BlockKind::Heading(_)) {
        heading_label(&text).map(owned)
    } else {
        paragraph_label(&text, title_limit).map(owned)
    }
}

fn chapter_lines(blocks: &[Block], title_limit: usize) -> Vec<Point> {
    let mut lines: Vec<(usize, (LabelKind, Option<String>))> = blocks
        .iter()
        .enumerate()
        .filter_map(|(index, block)| Some((index, line_label(block, title_limit)?)))
        .collect();
    lines.drain(..typed_contents(blocks, &lines));
    if !lines
        .iter()
        .any(|(_, (kind, _))| *kind == LabelKind::Chapter)
    {
        return Vec::new();
    }
    lines
        .into_iter()
        .map(|(block, (kind, _))| Point {
            block,
            volume: kind == LabelKind::Volume,
        })
        .collect()
}

// Số dòng đầu thuộc mục lục gõ tay: các dòng nhãn liền nhau, giữa chúng không có chữ, và
// nhãn đầu tiên còn gặp lại ở sau. Không gặp lại thì đó là các Chương chưa viết gì, hoặc
// mục lục mở đầu bằng dòng Quyển mà thân tệp không ghi.
fn typed_contents(blocks: &[Block], lines: &[(usize, (LabelKind, Option<String>))]) -> usize {
    let Some((_, first)) = lines.first() else {
        return 0;
    };
    let run = 1 + lines
        .windows(2)
        .take_while(|pair| {
            blocks[pair[0].0 + 1..pair[1].0]
                .iter()
                .all(|block| block.is_blank() || block.kind == BlockKind::PageBreak)
        })
        .count();
    if let Some(again) = lines.iter().skip(1).position(|(_, label)| label == first) {
        let length = run.min(again + 1);
        return if length >= 2 { length } else { 0 };
    }
    let is_volume = |index: usize| lines[index].1.0 == LabelKind::Volume;
    let Some(chapter) = (1..run).find(|index| !is_volume(*index)) else {
        return 0;
    };
    // Gặp lại sau một dòng Quyển là số Chương đếm lại ở Quyển đó, không phải thân của mục lục.
    let end = (run..lines.len())
        .find(|index| is_volume(*index))
        .unwrap_or(lines.len());
    let again = (chapter + 1..end)
        .find(|index| lines[*index].1 == lines[chapter].1 && !is_volume(index - 1));
    // Mục lục có ít nhất hai Chương; ít hơn thì là một số Chương gõ lặp.
    again
        .map(|again| run.min(again))
        .filter(|length| *length >= chapter + 2)
        .unwrap_or(0)
}

// Các đoạn có chữ giữa hai lần ngắt trang.
fn pages(blocks: &[Block]) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut start = 0;
    blocks
        .split(|block| block.kind == BlockKind::PageBreak)
        .map(move |page| {
            let range = start..start + page.len();
            start = range.end + 1;
            range
        })
        .filter(|range| blocks[range.clone()].iter().any(|block| !block.is_blank()))
}

/// Tên lấy từ một khối: đã bỏ nhãn số, gộp dòng, cắt theo giới hạn.
struct Heading {
    title: Option<String>,
    kind: ChapterKind,
    removed_label: bool,
    source: TitleBlock,
}

impl Heading {
    fn of(block: &Block, index: usize, volume: bool, title_limit: usize) -> Self {
        let is_heading = matches!(block.kind, BlockKind::Heading(_));
        let text = if is_heading {
            title_text(block)
        } else {
            block.text()
        };
        let label = if is_heading {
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
        let cut = title.char_indices().nth(title_limit).map(|(at, _)| at);
        if let Some(at) = cut {
            title.truncate(at);
            title.truncate(title.trim_end().len());
        }
        Self {
            title: (!title.is_empty()).then_some(title),
            kind,
            removed_label,
            source: TitleBlock {
                block: index,
                keep_text: cut.is_some(),
            },
        }
    }
}

// Chữ làm tên của một đề mục. Số Word tự đánh như «1.» hay «I.» cũng là nhãn số; chỉ giữ
// khi chính nó là «Chương 1:», để nhận ra loại nhãn.
fn title_text(block: &Block) -> String {
    let text = block.text();
    match &block.label {
        Some(label) if heading_label(&text).is_none() => text[label.len()..].to_owned(),
        _ => text,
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
    // Khối tên Quyển chờ Chương kế tiếp nhận phần chữ bị cắt và chú thích của nó.
    pending: Vec<TitleBlock>,
}

impl Builder {
    fn new(limits: Limits) -> Self {
        Self {
            split: Split {
                volumes: Vec::new(),
                chapters: Vec::new(),
                report: Report::default(),
            },
            limits,
            pending: Vec::new(),
        }
    }

    fn note_title(&mut self, manuscript: &Manuscript, heading: &Heading) {
        let report = &mut self.split.report;
        if !heading.source.keep_text {
            report_dropped_marks(&manuscript.blocks[heading.source.block], report);
        }
        report.add(Loss::NumberLabel, u64::from(heading.removed_label));
        report.add(Loss::LongTitle, u64::from(heading.source.keep_text));
    }

    fn volume(&mut self, manuscript: &Manuscript, heading: Heading) {
        self.note_title(manuscript, &heading);
        self.pending.push(heading.source);
        self.split.volumes.push(SplitVolume {
            title: heading.title,
        });
    }

    // Thân nằm giữa hai điểm tách: của Chương đang mở, hoặc là «Phần đầu».
    fn close(
        &mut self,
        manuscript: &Manuscript,
        heading: Option<Heading>,
        blocks: Range<usize>,
    ) -> Result<(), AppError> {
        let front_matter = heading.is_none();
        if front_matter
            && manuscript.blocks[blocks.clone()]
                .iter()
                .all(Block::is_edgeless)
        {
            return Ok(());
        }
        self.push(manuscript, 0, heading, blocks, front_matter)
    }

    // Tên Quyển cuối còn chữ bị cắt hay chú thích mà không có Chương nào theo sau.
    fn finish(&mut self, manuscript: &Manuscript) -> Result<(), AppError> {
        let owed = self.pending.iter().any(|title| {
            title.keep_text
                || manuscript.blocks[title.block]
                    .content
                    .iter()
                    .any(|inline| matches!(inline, Inline::Note(_)))
        });
        if owed {
            let end = manuscript.blocks.len();
            self.push(manuscript, 0, None, end..end, true)?;
        }
        Ok(())
    }

    // Cả một khoảng là một Chương; đề mục hay dòng nhãn đứng đầu khoảng là tên.
    fn segment(
        &mut self,
        manuscript: &Manuscript,
        file: usize,
        mut blocks: Range<usize>,
    ) -> Result<(), AppError> {
        let first = blocks.clone().find(|index| {
            let block = &manuscript.blocks[*index];
            matches!(block.kind, BlockKind::Heading(_)) || !block.is_blank_or_page()
        });
        let heading = first.and_then(|index| {
            let block = &manuscript.blocks[index];
            let titled = matches!(block.kind, BlockKind::Heading(_))
                || line_label(block, self.limits.title)
                    .is_some_and(|(kind, _)| kind != LabelKind::Volume);
            titled.then(|| Heading::of(block, index, false, self.limits.title))
        });
        if let Some(heading) = &heading {
            blocks.start = heading.source.block + 1;
        }
        self.push(manuscript, file, heading, blocks, false)
    }

    fn push(
        &mut self,
        manuscript: &Manuscript,
        file: usize,
        heading: Option<Heading>,
        blocks: Range<usize>,
        front_matter: bool,
    ) -> Result<(), AppError> {
        if self.split.chapters.len() >= self.limits.chapters {
            return Err(limit_error("chapters"));
        }
        let mut titles = std::mem::take(&mut self.pending);
        let (mut title, mut kind) = (None, ChapterKind::Main);
        if let Some(heading) = heading {
            self.note_title(manuscript, &heading);
            titles.push(heading.source);
            (title, kind) = (heading.title, heading.kind);
        }
        let mut chapter = SplitChapter {
            file,
            volume: self.split.volumes.len().checked_sub(1),
            title,
            kind,
            front_matter,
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
    fn is_blank_or_page(&self) -> bool {
        self.kind == BlockKind::PageBreak || (self.kind == BlockKind::Paragraph && self.is_blank())
    }

    // Không có gì để giữ ở «Phần đầu»: đoạn rỗng, ngắt trang, dấu ngăn cảnh đứng một mình.
    fn is_edgeless(&self) -> bool {
        self.kind == BlockKind::SceneBreak || self.is_blank_or_page()
    }
}
