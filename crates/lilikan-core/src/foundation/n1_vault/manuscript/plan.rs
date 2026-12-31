//! Chọn chỗ cắt của một lượt tách: khối nào là tên Chương, tên Quyển, và tên ở dòng dưới.
//!
//! Tên ở dòng dưới chỉ chắc khi nhiều Chương cùng trình bày như vậy, nên các tệp của một lượt
//! được cắt hết trước, đếm chung, rồi mới nhận tên.

use std::{collections::HashMap, ops::Range};

use super::{
    cut::{Cutter, title_text},
    label::unnumbered_name,
    limits::Limits,
    model::{BlockKind, Manuscript},
    prefix::LinePrefix,
    split::SplitBy,
};
use crate::common::error::{AppError, FieldError};

/// Một mảnh liền nhau của tệp: Quyển, Chương, hoặc «Phần đầu».
pub(super) struct Piece {
    /// Khối mang nhãn số hoặc tên; `None` là không có tên.
    pub head: Option<usize>,
    pub volume: bool,
    /// Chữ đứng trước Chương đầu tiên của tệp.
    pub front: bool,
    /// Nhãn là «Chương N».
    pub numbered: bool,
    /// «Mở đầu», «Vĩ thanh» trong tệp có «Chương N».
    pub unnumbered: bool,
    /// Dòng tên ngay dưới dòng «Chương N».
    pub below: Option<Below>,
    pub body: Range<usize>,
}

impl Piece {
    pub(super) fn is_chapter(&self) -> bool {
        !self.volume && !self.front
    }
}

pub(super) struct Below {
    pub block: usize,
    pub form: Form,
    /// Dòng tên là đề mục cùng cấp với dòng «Chương N».
    pub same_level: bool,
    /// Chương không còn đề mục nào cùng cấp hay cao hơn dòng này.
    pub alone: bool,
    /// Chữ là «Mở đầu», «Kết»…: có thể là một Chương riêng.
    pub unnumbered: bool,
}

/// Cách trình bày của dòng tên, để biết các Chương có làm giống nhau không.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Form {
    Heading,
    Line { centered: bool, bold: bool },
}

pub(super) struct FilePlan {
    pub pieces: Vec<Piece>,
    /// Tệp tự có nhiều Chương nên tách bên trong.
    pub many: bool,
}

pub(super) struct Plan {
    pub files: Vec<FilePlan>,
    /// Có tệp mang dấu hiệu của đúng cách tách này.
    pub signs: bool,
    /// Chữ đầu dòng của cách tách, để đọc số và tên.
    pub prefix: Option<LinePrefix>,
}

impl Plan {
    pub(super) fn of_one(
        manuscript: &Manuscript,
        by: &SplitBy,
        limits: Limits,
    ) -> Result<Self, AppError> {
        let prefix = line_prefix(by, limits)?;
        let cutter = Cutter::new(manuscript, prefix.as_ref(), limits);
        let pieces = cutter.cut(by);
        let signs = pieces.is_some();
        let pieces = pieces.unwrap_or_else(|| {
            // Không có dấu hiệu Chương nào theo cách này: cả tệp là một Chương. Chữ đầu dòng do
            // tác giả gõ thì khác: không khớp là không có Chương nào.
            if prefix.is_some() {
                Vec::new()
            } else {
                vec![cutter.whole()]
            }
        });
        let mut files = vec![FilePlan { pieces, many: true }];
        settle(&[manuscript], &mut files, prefix.is_none());
        Ok(Self {
            files,
            signs,
            prefix,
        })
    }

    /// Tệp có từ hai dòng «Chương N» hay từ hai đề mục thì tách bên trong, tệp còn lại là một
    /// Chương.
    pub(super) fn of_batch(
        manuscripts: &[Manuscript],
        by: &SplitBy,
        limits: Limits,
    ) -> Result<Self, AppError> {
        let prefix = line_prefix(by, limits)?;
        // Một lượt hay lẫn tệp gõ tay với tệp dùng Heading 1.
        let others: &[SplitBy] = match by {
            SplitBy::Heading(_) | SplitBy::ChapterLine => {
                &[SplitBy::ChapterLine, SplitBy::Heading(1)]
            }
            _ => &[],
        };
        let mut signs = false;
        let mut files: Vec<FilePlan> = manuscripts
            .iter()
            .map(|manuscript| {
                let cutter = Cutter::new(manuscript, prefix.as_ref(), limits);
                let own = cutter.cut(by);
                signs |= own.is_some();
                let many = own.filter(|pieces| has_many(pieces, by)).or_else(|| {
                    others
                        .iter()
                        .filter(|other| *other != by)
                        .find_map(|by| cutter.cut(by).filter(|pieces| has_many(pieces, by)))
                });
                match many {
                    Some(pieces) => FilePlan { pieces, many: true },
                    None => FilePlan {
                        pieces: vec![cutter.whole()],
                        many: false,
                    },
                }
            })
            .collect();
        if prefix.is_some() && !signs {
            for file in &mut files {
                file.pieces.clear();
            }
        }
        settle(
            &manuscripts.iter().collect::<Vec<_>>(),
            &mut files,
            prefix.is_none(),
        );
        Ok(Self {
            files,
            signs,
            prefix,
        })
    }

    /// Số Chương sẽ ra, không tính «Phần đầu».
    pub(super) fn chapters(&self) -> usize {
        let pieces = self.files.iter().flat_map(|file| &file.pieces);
        pieces.filter(|piece| piece.is_chapter()).count()
    }
}

fn line_prefix(by: &SplitBy, limits: Limits) -> Result<Option<LinePrefix>, AppError> {
    let SplitBy::LinePrefix(prefix) = by else {
        return Ok(None);
    };
    LinePrefix::new(prefix, limits.title)
        .map(Some)
        .ok_or_else(|| {
            let mut error = AppError::new("input.invalid");
            error.fields = Some(vec![FieldError {
                field: "prefix".into(),
                reason_key: "required".into(),
            }]);
            error
        })
}

fn has_many(pieces: &[Piece], by: &SplitBy) -> bool {
    let absorbed = |piece: &Piece| {
        let below = piece.below.as_ref();
        below.is_some_and(|below| below.same_level && !below.unnumbered)
    };
    match by {
        SplitBy::ChapterLine => pieces.iter().filter(|piece| piece.numbered).count() >= 2,
        _ => {
            let chapters = pieces.iter().filter(|piece| piece.is_chapter()).count();
            let names = pieces.iter().filter(|piece| absorbed(piece)).count();
            chapters.saturating_sub(names) >= 2
        }
    }
}

// Nhận hay bỏ các dòng tên và các Chương không số, sau khi đã thấy cả lượt.
fn settle(manuscripts: &[&Manuscript], files: &mut [FilePlan], by_label: bool) {
    let pieces = || files.iter().flat_map(|file| &file.pieces);
    let chapters = pieces().filter(|piece| piece.numbered).count();
    let mut forms: HashMap<Form, usize> = HashMap::new();
    let (mut lower, mut alone) = (0, 0);
    for below in pieces().filter_map(|piece| piece.below.as_ref()) {
        *forms.entry(below.form).or_default() += 1;
        if below.form == Form::Heading && !below.same_level {
            lower += 1;
            alone += usize::from(below.alone);
        }
    }
    let common = |form| chapters >= 3 && forms.get(&form).is_some_and(|count| count * 2 > chapters);
    let accepted = |below: &Below| match below.form {
        Form::Line { .. } => common(below.form),
        Form::Heading => {
            (below.same_level || alone * 2 > lower) && (!below.unnumbered || common(below.form))
        }
    };
    for (manuscript, file) in manuscripts.iter().zip(files) {
        let mut settled: Vec<Piece> = Vec::with_capacity(file.pieces.len());
        for mut piece in file.pieces.drain(..) {
            if let Some(last) = settled.last_mut()
                && let Some(below) = &last.below
                && piece.head == Some(below.block)
            {
                // Dòng này đã là tên của Chương liền trước.
                last.body.end = piece.body.end;
                continue;
            }
            piece.below = piece.below.filter(accepted);
            if let Some(below) = &piece.below {
                piece.body.start = below.block + 1;
            }
            let name = piece
                .head
                .filter(|_| by_label && !piece.volume)
                .and_then(|head| {
                    let block = &manuscript.blocks[head];
                    unnumbered_name(&title_text(block)).map(|_| (head, block.kind))
                });
            if let Some((head, kind)) = name {
                piece.unnumbered = chapters > 0;
                // Đoạn thường «Mở đầu» ở lượt không có «Chương N» nào chỉ là chữ của bài.
                if chapters == 0 && kind == BlockKind::Paragraph {
                    piece.head = None;
                    piece.body.start = head;
                }
            }
            settled.push(piece);
        }
        file.pieces = settled;
    }
}
