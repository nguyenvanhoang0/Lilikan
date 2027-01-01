//! Cắt một tệp theo một cách tách: tìm các khối mở đầu Quyển, Chương, và dòng có thể là tên.

use std::ops::Range;

use super::{
    label::{Label, LabelKind, heading_label, paragraph_label, unnumbered_name},
    limits::Limits,
    model::{Block, BlockKind, Inline, Manuscript},
    plan::{Below, Form, Piece},
    prefix::LinePrefix,
    split::SplitBy,
};

/// Khối mở đầu một mảnh.
struct Head {
    block: usize,
    kind: HeadKind,
    /// Dòng chỉ có nhãn số, chưa có tên.
    bare: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HeadKind {
    Volume,
    /// «Chương N».
    Numbered,
    Other,
}

/// Dòng mang nhãn, kèm số hay tên để nhận ra mục lục gõ tay.
struct Line {
    block: usize,
    kind: LabelKind,
    key: Option<String>,
    bare: bool,
}

pub(super) struct Cutter<'a> {
    manuscript: &'a Manuscript,
    prefix: Option<&'a LinePrefix>,
    title_limit: usize,
    exported: bool,
}

impl<'a> Cutter<'a> {
    pub(super) fn new(
        manuscript: &'a Manuscript,
        prefix: Option<&'a LinePrefix>,
        limits: Limits,
    ) -> Self {
        Self {
            manuscript,
            prefix,
            title_limit: limits.title,
            exported: is_exported(&manuscript.stem),
        }
    }

    /// `None` khi tệp không có dấu hiệu Chương nào theo cách này.
    pub(super) fn cut(&self, by: &SplitBy) -> Option<Vec<Piece>> {
        let blocks = &self.manuscript.blocks;
        let heads = match by {
            SplitBy::Whole => return None,
            SplitBy::PageBreak => {
                let pages: Vec<_> = pages(blocks).collect();
                return (pages.len() >= 2)
                    .then(|| pages.into_iter().map(|page| self.segment(page)).collect());
            }
            SplitBy::Heading(level) => heading_heads(blocks, *level),
            SplitBy::ChapterLine => self.line_heads(false),
            SplitBy::LinePrefix(_) => self.line_heads(true),
        };
        if heads.iter().all(|head| head.kind == HeadKind::Volume) {
            return None;
        }
        let starts = heads.iter().map(|head| head.block);
        let ends: Vec<usize> = starts.skip(1).chain([blocks.len()]).collect();
        let mut pieces = Vec::with_capacity(heads.len() + 1);
        if let Some(first) = heads.first() {
            pieces.push(Piece {
                head: None,
                volume: false,
                front: true,
                numbered: false,
                unnumbered: false,
                below: None,
                body: 0..first.block,
            });
        }
        for (head, end) in heads.into_iter().zip(ends) {
            pieces.push(self.piece(&head, end));
        }
        Some(pieces)
    }

    pub(super) fn whole(&self) -> Piece {
        self.segment(0..self.manuscript.blocks.len())
    }

    // Cả một khoảng là một Chương; đề mục hay dòng nhãn đứng đầu khoảng là tên.
    fn segment(&self, range: Range<usize>) -> Piece {
        let blocks = &self.manuscript.blocks;
        let first = range.clone().find(|index| {
            let block = &blocks[*index];
            matches!(block.kind, BlockKind::Heading(_)) || !block.is_blank_or_page()
        });
        let head = first.and_then(|index| {
            let block = &blocks[index];
            let is_heading = matches!(block.kind, BlockKind::Heading(_));
            let matches_prefix = self
                .prefix
                .is_some_and(|prefix| prefix.read(self.manuscript.format, block).is_some());
            let label = line_label(block, self.title_limit)
                .filter(|label| !matches_prefix && label.kind != LabelKind::Volume);
            let titled = is_heading
                || matches_prefix
                || label.is_some()
                || (self.prefix.is_none()
                    && block.kind == BlockKind::Paragraph
                    && unnumbered_name(&block.text()).is_some());
            titled.then(|| Head {
                block: index,
                kind: match &label {
                    Some(label) if label.kind == LabelKind::Chapter => HeadKind::Numbered,
                    _ => HeadKind::Other,
                },
                bare: label.is_some_and(|label| label.bare),
            })
        });
        match head {
            Some(head) => self.piece(&head, range.end),
            None => Piece {
                head: None,
                volume: false,
                front: false,
                numbered: false,
                unnumbered: false,
                below: None,
                body: range,
            },
        }
    }

    fn piece(&self, head: &Head, end: usize) -> Piece {
        let numbered = head.kind == HeadKind::Numbered;
        // Tệp Lilikan xuất ghi tên ngay ở đề mục, nên dòng dưới luôn là chữ của bài.
        let named_below = numbered && head.bare && !self.exported;
        Piece {
            head: Some(head.block),
            volume: head.kind == HeadKind::Volume,
            front: false,
            numbered,
            unnumbered: false,
            below: named_below.then(|| self.below(head.block, end)).flatten(),
            body: head.block + 1..end,
        }
    }

    // Dòng tên có thể đứng đúng ở `end`: hai đề mục cùng cấp thì nó cũng là một đầu mảnh.
    fn below(&self, label: usize, end: usize) -> Option<Below> {
        let blocks = &self.manuscript.blocks;
        let index = (label + 1..blocks.len()).find(|index| {
            let block = &blocks[*index];
            block.kind != BlockKind::Paragraph || !block.is_blank()
        })?;
        let block = &blocks[index];
        let text = title_text(block);
        if text.trim().is_empty() || line_label(block, self.title_limit).is_some() {
            return None;
        }
        let unnumbered = unnumbered_name(&text).is_some();
        match (block.kind, blocks[label].kind) {
            (BlockKind::Heading(depth), BlockKind::Heading(above)) if depth < above => None,
            (BlockKind::Heading(depth), above) => Some(Below {
                block: index,
                form: Form::Heading,
                same_level: above == BlockKind::Heading(depth),
                alone: !blocks[(index + 1).min(end)..end]
                    .iter()
                    .any(|block| matches!(block.kind, BlockKind::Heading(other) if other <= depth)),
                unnumbered,
            }),
            (BlockKind::Paragraph, _)
                if block.label.is_none() && is_title_line(&text, self.title_limit) =>
            {
                Some(Below {
                    block: index,
                    form: Form::Line {
                        centered: block.centered,
                        bold: is_bold(block),
                    },
                    same_level: false,
                    alone: true,
                    unnumbered,
                })
            }
            _ => None,
        }
    }

    // Đầu mảnh là dòng «Chương N», hoặc dòng bắt đầu bằng chữ tác giả gõ.
    fn line_heads(&self, by_prefix: bool) -> Vec<Head> {
        let blocks = &self.manuscript.blocks;
        let format = self.manuscript.format;
        let prefix = self.prefix.filter(|_| by_prefix);
        let mut lines: Vec<Line> = Vec::new();
        for (index, block) in blocks.iter().enumerate() {
            let line = match prefix.map(|prefix| prefix.read(format, block)) {
                Some(Some(line)) => Some(Line {
                    block: index,
                    kind: LabelKind::Chapter,
                    // Dòng không có gì ngoài chữ đầu dòng thì không so được với nhau.
                    key: line
                        .number
                        .or_else(|| (!line.title.is_empty()).then_some(line.title))
                        .or_else(|| Some(format!("#{index}"))),
                    bare: false,
                }),
                Some(None) => line_label(block, self.title_limit)
                    .filter(|label| label.kind == LabelKind::Volume),
                None => line_label(block, self.title_limit).or_else(|| unnumbered_line(block)),
            };
            lines.extend(line.map(|line| Line {
                block: index,
                ..line
            }));
        }
        lines.drain(..typed_contents(blocks, &lines));
        if !lines.iter().any(|line| line.kind == LabelKind::Chapter) {
            return Vec::new();
        }
        lines
            .into_iter()
            .map(|line| Head {
                block: line.block,
                kind: match line.kind {
                    LabelKind::Volume => HeadKind::Volume,
                    LabelKind::Chapter if prefix.is_none() => HeadKind::Numbered,
                    _ => HeadKind::Other,
                },
                bare: line.bare,
            })
            .collect()
    }
}

/// Tệp do Lilikan xuất (P-G29): `001-…`, `NT-001-…`, `KS-…`, `LT-…`.
pub(super) fn is_exported(stem: &str) -> bool {
    if stem.starts_with("KS-") || stem.starts_with("LT-") {
        return true;
    }
    let numbered = stem.strip_prefix("NT-").unwrap_or(stem);
    let digits = numbered.bytes().take_while(u8::is_ascii_digit).count();
    digits >= 3 && numbered[digits..].starts_with('-')
}

fn heading_heads(blocks: &[Block], level: u8) -> Vec<Head> {
    let label_at = |block: &Block| {
        let text = title_text(block);
        heading_label(&text).map(|label| (label.kind, label.title.is_empty()))
    };
    let headings: Vec<_> = blocks
        .iter()
        .enumerate()
        .filter_map(|(index, block)| match block.kind {
            BlockKind::Heading(depth) if depth <= level => Some((index, depth, label_at(block))),
            _ => None,
        })
        .collect();
    let is = |label: Option<(LabelKind, bool)>, kind| label.is_some_and(|(found, _)| found == kind);
    let has_chapter_labels = headings
        .iter()
        .any(|(_, depth, label)| *depth == level && is(*label, LabelKind::Chapter));
    headings
        .into_iter()
        .map(|(block, depth, label)| Head {
            block,
            // «Quyển 1» và «Chương 1» cùng một cấp đề mục thì dòng trước vẫn là Quyển.
            kind: if depth < level || (has_chapter_labels && is(label, LabelKind::Volume)) {
                HeadKind::Volume
            } else if is(label, LabelKind::Chapter) {
                HeadKind::Numbered
            } else {
                HeadKind::Other
            },
            bare: label.is_some_and(|(_, bare)| bare),
        })
        .collect()
}

fn line_label(block: &Block, title_limit: usize) -> Option<Line> {
    let owned = |label: Label<'_>| Line {
        block: 0,
        kind: label.kind,
        bare: label.title.is_empty(),
        key: label.number,
    };
    match block.kind {
        BlockKind::Paragraph => paragraph_label(&block.text(), title_limit).map(owned),
        BlockKind::Heading(_) => heading_label(&title_text(block)).map(owned),
        _ => None,
    }
}

fn unnumbered_line(block: &Block) -> Option<Line> {
    if !matches!(block.kind, BlockKind::Paragraph | BlockKind::Heading(_)) {
        return None;
    }
    unnumbered_name(&title_text(block)).map(|name| Line {
        block: 0,
        kind: LabelKind::Unnumbered,
        key: Some(name.into()),
        bare: false,
    })
}

// Dòng ngắn có thể là tên. Câu mở đầu của bài thì dài, kết bằng dấu câu, hoặc là lời thoại.
fn is_title_line(text: &str, title_limit: usize) -> bool {
    const ENDINGS: [char; 24] = [
        '.', '!', '?', '…', ':', ',', ';', ')', ']', '}', '»', '”', '"', '’', '\'', '。', '！',
        '？', '：', '」', '』', '）', '】', '›',
    ];
    const OPENINGS: [char; 19] = [
        '-', '–', '—', '―', '−', '•', '(', '[', '{', '«', '“', '"', '‘', '\'', '「', '『', '（',
        '【', '‹',
    ];
    let text = text.trim();
    !text.contains('\n')
        && !text.ends_with(ENDINGS)
        && !text.starts_with(OPENINGS)
        && text.contains(char::is_alphanumeric)
        && text.chars().nth(title_limit).is_none()
}

fn is_bold(block: &Block) -> bool {
    block.content.iter().all(|inline| match inline {
        Inline::Text { text, marks } => marks.bold || text.trim().is_empty(),
        _ => true,
    })
}

// Số dòng đầu thuộc mục lục gõ tay: các dòng nhãn liền nhau, giữa chúng không có chữ, và
// nhãn đầu tiên còn gặp lại ở sau. Không gặp lại thì đó là các Chương chưa viết gì, hoặc
// mục lục mở đầu bằng dòng Quyển mà thân tệp không ghi.
fn typed_contents(blocks: &[Block], lines: &[Line]) -> usize {
    let same = |one: &Line, other: &Line| one.kind == other.kind && one.key == other.key;
    let Some(first) = lines.first() else {
        return 0;
    };
    let run = 1 + lines
        .windows(2)
        .take_while(|pair| {
            blocks[pair[0].block + 1..pair[1].block]
                .iter()
                .all(|block| block.is_blank() || block.kind == BlockKind::PageBreak)
        })
        .count();
    if let Some(again) = lines.iter().skip(1).position(|line| same(line, first)) {
        let length = run.min(again + 1);
        return if length >= 2 { length } else { 0 };
    }
    let is_volume = |index: usize| lines[index].kind == LabelKind::Volume;
    let Some(chapter) = (1..run).find(|index| !is_volume(*index)) else {
        return 0;
    };
    // Gặp lại sau một dòng Quyển là số Chương đếm lại ở Quyển đó, không phải thân của mục lục.
    let end = (run..lines.len())
        .find(|index| is_volume(*index))
        .unwrap_or(lines.len());
    let again = (chapter + 1..end)
        .find(|index| same(&lines[*index], &lines[chapter]) && !is_volume(index - 1));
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

/// Chữ làm tên của một đề mục. Số Word tự đánh như «1.» hay «I.» cũng là nhãn số; chỉ giữ
/// khi chính nó là «Chương 1:», để nhận ra loại nhãn.
pub(super) fn title_text(block: &Block) -> String {
    let text = block.text();
    match &block.label {
        Some(label)
            if matches!(block.kind, BlockKind::Heading(_)) && heading_label(&text).is_none() =>
        {
            text[label.len()..].to_owned()
        }
        _ => text,
    }
}
