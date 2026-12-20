//! N3 dò vùng neo trong hai revision của một lượt lưu.

use std::{collections::BTreeMap, ops::Range};

use rusqlite::{Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    AnchorBinding, AnchorRange, Attachment, collect_paragraphs, paragraph_text, read_current,
    relink,
};
use crate::{
    common::{UtcMs, error::AppError},
    foundation::{
        n3_editor::DocTarget,
        n4_versions::{self, Revision},
    },
};

/// Lý do dấu biên chưa đủ để tự gắn lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorProblem {
    Lost,
    Ambiguous,
}

/// Kết quả cần phần sở hữu áp vào các tham chiếu của mình.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorSaveChange {
    Relinked(i64),
    NeedsRelink(AnchorProblem),
}

/// Kết quả dò một neo, kèm lần gắn mà các tham chiếu đang dùng.
pub struct AnchorSaveNotice<'a> {
    pub anchor_id: Uuid,
    pub original: &'a AnchorBinding,
    pub change: AnchorSaveChange,
    pub now: UtcMs,
}

/// Phần sở hữu neo nhận kết quả trong giao dịch Workspace của lượt lưu.
pub trait AnchorSaveHook {
    /// Mã phần sở hữu neo theo danh mục.
    fn owner_part(&self) -> &'static str;

    /// Xét điểm nối có hoạt động ở đích này. Lỗi làm quay lui lượt lưu.
    fn accepts(&self, tx: &Transaction<'_>, target: DocTarget) -> Result<bool, AppError>;

    /// Cập nhật tham chiếu hoặc ghi dấu mất qua ca dùng của phần sở hữu.
    /// Lỗi làm quay lui cả revision vừa lưu.
    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError>;
}

pub(in crate::foundation::n3_editor) fn scan_saved_doc(
    tx: &Transaction<'_>,
    parent: &Revision,
    revision_id: Uuid,
    content_key: &str,
    now: UtcMs,
    hooks: &[&dyn AnchorSaveHook],
) -> Result<(), AppError> {
    if hooks.is_empty() {
        return Ok(());
    }
    let target = DocTarget {
        doc_id: parent.doc_id,
        context_id: parent.context_id,
    };
    let anchors = tx
        .prepare(
            "SELECT a.anchor_id, a.owner_part FROM text_anchors a
             JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
                 AND b.binding_no = a.current_binding_no
             WHERE a.doc_id = ?1 AND a.context_id = ?2 AND b.attachment_code <> 'lost'
             ORDER BY a.anchor_id",
        )?
        .query_map(
            params![target.doc_id.to_bytes(), target.context_id.to_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?)),
        )?
        .collect::<Result<Vec<_>, _>>()?;

    let mut active = BTreeMap::new();
    for &hook in hooks {
        let owner = hook.owner_part();
        if !active.contains_key(owner)
            && anchors.iter().any(|(_, part)| part == owner)
            && hook.accepts(tx, target)?
        {
            active.insert(owner, hook);
        }
    }
    if active.is_empty() {
        return Ok(());
    }
    let previous_tree = n4_versions::read_content(tx, &parent.content_key)?;
    let next_tree = n4_versions::read_content(tx, content_key)?;
    let previous = Text::new(&previous_tree);
    let next = Text::new(&next_tree);

    for (anchor_id, owner) in anchors {
        let Some(hook) = active.get(owner.as_str()) else {
            continue;
        };
        let Some(original) = read_current(tx, anchor_id)? else {
            continue;
        };
        let change = match compare(&previous, &next, &original, revision_id) {
            Scan::Untouched => continue,
            Scan::MoveTo(range) => AnchorSaveChange::Relinked(relink(
                tx,
                anchor_id,
                &owner,
                &range,
                Attachment::Relinked,
                now,
            )?),
            Scan::Problem(problem) => AnchorSaveChange::NeedsRelink(problem),
        };
        hook.apply(
            tx,
            &AnchorSaveNotice {
                anchor_id,
                original: &original,
                change,
                now,
            },
        )?;
    }
    Ok(())
}

/// Giữ cách trích chữ và dấu xuống đoạn của lần gắn gốc.
struct Text<'a> {
    text: String,
    paragraphs: BTreeMap<&'a str, Range<usize>>,
}

impl<'a> Text<'a> {
    fn new(tree: &'a Value) -> Self {
        let mut nodes = Vec::new();
        collect_paragraphs(tree, &mut nodes);
        let mut text = String::new();
        let mut paragraphs = BTreeMap::new();
        for (index, node) in nodes.into_iter().enumerate() {
            if index != 0 {
                text.push('\n');
            }
            let start = text.len();
            text.push_str(&paragraph_text(node));
            if let Some(id) = node["attrs"]["id"].as_str() {
                paragraphs.entry(id).or_insert(start..text.len());
            }
        }
        Self { text, paragraphs }
    }

    fn between(&self, range: &AnchorRange) -> Option<Passage<'_>> {
        let first = self.paragraphs.get(range.start.paragraph_id.as_str())?;
        let last = self.paragraphs.get(range.end.paragraph_id.as_str())?;
        if first.start > last.start {
            return None;
        }
        Some(Passage {
            text: self.text.get(first.start..last.end)?,
            first_end: first.len(),
            last_start: last.start - first.start,
        })
    }
}

struct Passage<'a> {
    text: &'a str,
    first_end: usize,
    last_start: usize,
}

impl<'a> Passage<'a> {
    fn at(&self, range: &AnchorRange) -> Option<&'a str> {
        let start = scalar_byte(&self.text[..self.first_end], range.start.offset)?;
        let end = scalar_byte(&self.text[self.last_start..], range.end.offset)?;
        self.text.get(start..self.last_start + end)
    }

    fn locate(&self, excerpt: &str) -> Result<(i64, i64), AnchorProblem> {
        if excerpt.is_empty() {
            return Err(AnchorProblem::Ambiguous);
        }
        let first_scalar_bytes = excerpt.chars().next().map_or(0, char::len_utf8);
        let mut from = 0;
        let mut position = None;
        while let Some(relative) = self.text[from..].find(excerpt) {
            let start = from + relative;
            if start > self.first_end {
                break;
            }
            let end = start + excerpt.len();
            if end >= self.last_start {
                if position.is_some() {
                    return Err(AnchorProblem::Ambiguous);
                }
                position = Some((start, end));
            }
            // Tiến một scalar để vẫn nhận ra hai vị trí khớp chồng nhau.
            from = start + first_scalar_bytes;
        }
        let (start, end) = position.ok_or(AnchorProblem::Lost)?;
        Ok((
            self.text[..start].chars().count() as i64,
            self.text[self.last_start..end].chars().count() as i64,
        ))
    }
}

fn scalar_byte(text: &str, offset: i64) -> Option<usize> {
    text.char_indices()
        .map(|(index, _)| index)
        .chain(std::iter::once(text.len()))
        .nth(usize::try_from(offset).ok()?)
}

enum Scan {
    Untouched,
    MoveTo(AnchorRange),
    Problem(AnchorProblem),
}

fn compare(
    previous: &Text<'_>,
    next: &Text<'_>,
    binding: &AnchorBinding,
    revision_id: Uuid,
) -> Scan {
    let range = &binding.range;
    let Some(passage) = next.between(range) else {
        return Scan::Problem(AnchorProblem::Lost);
    };
    let before = previous.between(range).and_then(|old| old.at(range));
    let after = passage.at(range);
    let excerpt = binding.boundary_excerpt.as_deref();
    if before.is_some() && before == after && excerpt.is_none_or(|text| Some(text) == after) {
        return Scan::Untouched;
    }

    let Some(excerpt) = excerpt else {
        return Scan::Problem(AnchorProblem::Lost);
    };
    match passage.locate(excerpt) {
        Ok((start, end)) => {
            let mut moved = range.clone();
            moved.revision_id = revision_id;
            moved.start.offset = start;
            moved.end.offset = end;
            Scan::MoveTo(moved)
        }
        Err(problem) => Scan::Problem(problem),
    }
}
