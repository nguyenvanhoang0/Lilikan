//! Các cách tách dùng được với một tệp hay một lượt nhiều tệp, và cách nên chọn sẵn.

use std::collections::BTreeMap;

use super::{
    cut::title_text,
    label::{LabelKind, heading_label},
    limits::Limits,
    model::{Block, BlockKind, Manuscript, ManuscriptFormat},
    plan::{FilePlan, Piece, Plan},
    split::SplitBy,
};
use crate::common::error::AppError;

/// Một cách tách kèm số Chương nó cho ra, không tính «Phần đầu».
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitOption {
    pub by: SplitBy,
    pub chapters: usize,
}

/// Các cách tách dùng được và cách nên chọn sẵn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitSuggestion {
    pub recommended: SplitBy,
    pub options: Vec<SplitOption>,
}

/// Gợi ý cách tách một tệp. `options` luôn có [`SplitBy::Whole`], các cách khác chỉ có mặt
/// khi tệp có dấu hiệu tương ứng.
pub fn suggest_split(manuscript: &Manuscript) -> Result<SplitSuggestion, AppError> {
    let limits = Limits::from_catalog()?;
    let levels = levels(&manuscript.blocks);
    let mut options = Vec::new();
    let mut lines = None;
    for by in choices(levels.keys().copied()) {
        let plan = Plan::of_one(manuscript, &by, limits)?;
        let chapters = plan.chapters();
        if plan.signs && chapters > 0 {
            if by == SplitBy::ChapterLine {
                lines = plan.files.into_iter().next();
            }
            options.push(SplitOption { by, chapters });
        }
    }
    options.push(SplitOption {
        by: SplitBy::Whole,
        chapters: 1,
    });
    let mut recommended = recommend(manuscript, &levels, lines.as_ref());
    if let (SplitBy::Heading(_), Some(lines)) = (&recommended, &lines) {
        let headings = Plan::of_one(manuscript, &recommended, limits)?;
        if adds_unnumbered(&headings.files, lines) {
            recommended = SplitBy::ChapterLine;
        }
    }
    Ok(SplitSuggestion {
        recommended,
        options,
    })
}

/// Gợi ý cho một lượt nhiều tệp. [`SplitBy::Whole`] là «Mỗi tệp một Chương», chọn sẵn khi
/// không tệp nào có từ hai dòng «Chương N» hay hai Heading 1.
pub fn suggest_split_files(files: &[Manuscript]) -> Result<SplitSuggestion, AppError> {
    if let [only] = files {
        return suggest_split(only);
    }
    let limits = Limits::from_catalog()?;
    let mut depths: Vec<u8> = files
        .iter()
        .flat_map(|file| levels(&file.blocks).into_keys())
        .collect();
    depths.sort_unstable();
    depths.dedup();
    let mut options = Vec::new();
    for by in choices(depths) {
        let plan = Plan::of_batch(files, &by, limits)?;
        if plan.signs {
            options.push(SplitOption {
                chapters: plan.chapters(),
                by,
            });
        }
    }
    options.push(SplitOption {
        by: SplitBy::Whole,
        chapters: files.len(),
    });
    // Mỗi tệp nhiều Chương nói một cách; lấy cách hợp với nhiều tệp nhất.
    let mut votes: Vec<(SplitBy, usize)> = Vec::new();
    let lines = Plan::of_batch(files, &SplitBy::ChapterLine, limits)?;
    for (file, plan) in files.iter().zip(&lines.files) {
        if !plan.many {
            continue;
        }
        let by = suggest_split(file)?.recommended;
        match votes.iter_mut().find(|(voted, _)| *voted == by) {
            Some((_, count)) => *count += 1,
            None => votes.push((by, 1)),
        }
    }
    let most = votes.iter().map(|(_, count)| *count).max();
    let recommended = votes
        .into_iter()
        .find(|(_, count)| Some(*count) == most)
        .map_or(SplitBy::Whole, |(by, _)| by);
    Ok(SplitSuggestion {
        recommended,
        options,
    })
}

fn choices(depths: impl IntoIterator<Item = u8>) -> impl Iterator<Item = SplitBy> {
    depths
        .into_iter()
        .map(SplitBy::Heading)
        .chain([SplitBy::ChapterLine, SplitBy::PageBreak])
}

#[derive(Default)]
struct Level {
    headings: usize,
    volumes: usize,
    chapters: usize,
}

fn levels(blocks: &[Block]) -> BTreeMap<u8, Level> {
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
    levels
}

fn recommend(
    manuscript: &Manuscript,
    levels: &BTreeMap<u8, Level>,
    by_line: Option<&FilePlan>,
) -> SplitBy {
    // «Mở đầu», «Vĩ thanh» không kể: chúng không nói tệp đánh dấu Chương bằng cách nào.
    let lines = by_line.map_or(0, |plan| {
        let chapters = plan.pieces.iter().filter(|piece| piece.is_chapter());
        chapters.filter(|piece| !piece.unnumbered).count()
    });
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
    // Đề mục đứng ngay dưới dòng «Chương N» gõ tay là tên của Chương đó, không phải Chương khác.
    let names = by_line.map_or(0, |plan| {
        let below = plan.pieces.iter().filter_map(|piece| piece.below.as_ref());
        below
            .filter(|below| manuscript.blocks[below.block].kind == BlockKind::Heading(*depth))
            .count()
    });
    if lines > top.headings.saturating_sub(names) {
        return SplitBy::ChapterLine;
    }
    match depths.next() {
        Some((next, _)) if top.volumes > 0 || is_book_title(manuscript, *depth, top) => {
            SplitBy::Heading(*next)
        }
        _ => SplitBy::Heading(*depth),
    }
}

// Tách theo dòng ra đủ các Chương của cách tách theo đề mục, và chỉ thêm «Mở đầu», «Vĩ thanh»
// mà tác giả gõ bằng đoạn thường. Thêm bất cứ dòng nào khác, như «Phần 1» trong bài, thì cách
// tách theo dòng có thể cắt đôi một Chương đang đúng.
fn adds_unnumbered(headings: &[FilePlan], lines: &FilePlan) -> bool {
    let pieces = headings.iter().flat_map(|plan| &plan.pieces);
    let headings: Vec<usize> = pieces.filter_map(|piece| piece.head).collect();
    let heads = lines.pieces.iter().filter(|piece| piece.head.is_some());
    let (kept, added): (Vec<&Piece>, Vec<&Piece>) = heads.partition(|piece| {
        piece
            .head
            .is_some_and(|head| headings.binary_search(&head).is_ok())
    });
    kept.len() == headings.len() && !added.is_empty() && added.iter().all(|piece| piece.unnumbered)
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
