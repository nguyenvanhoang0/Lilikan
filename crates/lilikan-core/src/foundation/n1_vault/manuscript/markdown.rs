//! Đọc Markdown: đúng tập mà `export/markdown.rs` sinh ra, cộng danh sách và dấu ngăn cảnh.
//! Thứ ngoài tập (ảnh, bảng, trích dẫn, khối mã) giữ nguyên chữ.

mod inline;

use self::inline::inline;
use super::{
    label::is_scene_break,
    limits::{Budget, Limits},
    model::{Block, BlockKind, Loss, Manuscript, ManuscriptFormat, Report, finish},
};
use crate::common::error::AppError;

pub(super) fn read(text: &str, stem: &str, limits: Limits) -> Result<Manuscript, AppError> {
    let mut parser = Parser {
        blocks: Vec::new(),
        budget: Budget::new(limits),
        report: Report::default(),
        open: None,
    };
    let mut blank_lines = 0_usize;
    for line in text.lines() {
        if line.trim().is_empty() {
            parser.close()?;
            blank_lines += 1;
            continue;
        }
        // Hai khối cách nhau một dòng trống; mỗi đoạn rỗng Lilikan xuất ra thêm hai dòng nữa.
        if !parser.blocks.is_empty() {
            for _ in 0..blank_lines.saturating_sub(1) / 2 {
                parser.push(Block::bare(BlockKind::Paragraph))?;
            }
        }
        blank_lines = 0;
        parser.line(line)?;
    }
    parser.close()?;
    Ok(Manuscript {
        stem: stem.to_owned(),
        format: ManuscriptFormat::Markdown,
        report: parser.report,
        blocks: parser.blocks,
        notes: Vec::new(),
    })
}

struct Parser {
    blocks: Vec<Block>,
    budget: Budget,
    report: Report,
    // Đoạn đang mở: nhãn danh sách và chữ thô của các dòng.
    open: Option<(Option<Box<str>>, String)>,
}

impl Parser {
    fn line(&mut self, line: &str) -> Result<(), AppError> {
        let trimmed = line.trim();
        if let Some((level, content)) = heading(line.trim_start(), self.blocks.is_empty()) {
            self.close()?;
            let content = inline(content, &mut self.report);
            return self.push(Block {
                kind: BlockKind::Heading(level),
                label: None,
                mark: None,
                centered: false,
                content,
            });
        }
        if is_scene_break(trimmed) {
            self.close()?;
            return self.push(Block::scene_break(trimmed));
        }
        let in_list = matches!(self.open, Some((Some(_), _)));
        if let Some((label, content)) = list_item(trimmed)
            // Dòng giữa đoạn văn có thể tình cờ bắt đầu bằng «1990. »; chỉ số 1 mới mở danh sách.
            && (self.open.is_none() || in_list || matches!(label, "-" | "*" | "+" | "1." | "1)"))
        {
            self.close()?;
            self.report.add(Loss::ListItem, 1);
            let label = match label {
                "*" | "+" | "-" => "- ".into(),
                number => format!("{number} ").into_boxed_str(),
            };
            self.open = Some((Some(label), content.to_owned()));
            return Ok(());
        }
        let line = line.trim_start();
        match &mut self.open {
            Some((_, text)) => {
                text.push('\n');
                text.push_str(line);
            }
            None => self.open = Some((None, line.to_owned())),
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), AppError> {
        let Some((label, text)) = self.open.take() else {
            return Ok(());
        };
        let content = inline(text.trim_end(), &mut self.report);
        self.push(Block {
            kind: BlockKind::Paragraph,
            label,
            mark: None,
            centered: false,
            content,
        })
    }

    fn push(&mut self, block: Block) -> Result<(), AppError> {
        self.blocks.push(finish(block, &mut self.budget)?);
        Ok(())
    }
}

// Đề mục `#`. Dòng chỉ có dấu `#` là đề mục rỗng khi đứng đầu tệp (Chương chưa tên) hoặc
// còn khoảng trắng sau dấu (Lilikan xuất đề mục rỗng); ngoài ra là dấu ngăn cảnh.
fn heading(line: &str, first_block: bool) -> Option<(u8, &str)> {
    let level = line.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    if rest.trim().is_empty() {
        let kept_space = level > 1 && rest.starts_with(' ');
        return (first_block || kept_space).then_some((level as u8, ""));
    }
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let content = rest.trim();
    // Dãy `#` đóng ở cuối là cú pháp, trừ khi dính chữ hay có `\` đứng trước.
    let body = content.trim_end_matches('#');
    let closing = body.len() < content.len() && (body.is_empty() || body.ends_with([' ', '\t']));
    Some((level as u8, if closing { body.trim_end() } else { content }))
}

fn list_item(line: &str) -> Option<(&str, &str)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let marker = match (digits, line.as_bytes().get(digits)?) {
        (0, b'-' | b'*' | b'+') => 1,
        (1..=9, b'.' | b')') => digits + 1,
        _ => return None,
    };
    let (label, rest) = line.split_at(marker);
    (rest.starts_with([' ', '\t']) && !rest.trim().is_empty()).then_some((label, rest.trim_start()))
}
