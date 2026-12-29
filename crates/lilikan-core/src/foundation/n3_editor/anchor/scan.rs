//! N3 dò lần gắn hiện hành khi ghi nội dung Doc.

use std::{
    collections::{BTreeMap, btree_map::Entry},
    ops::Range,
};

use rusqlite::{Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    AnchorBinding, AnchorRange, collect_paragraphs, paragraph_text, read_current, relink_found,
    validate_range,
};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::{n3_editor::DocTarget, n4_versions},
};

mod edit;
use edit::ParagraphEdit;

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
pub trait AnchorSaveHook: Send + Sync {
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
    target: DocTarget,
    revision_id: Uuid,
    content_key: &str,
    now: UtcMs,
    hooks: &[&dyn AnchorSaveHook],
) -> Result<(), AppError> {
    if hooks.is_empty() {
        return Ok(());
    }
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
    let next = Text::new(&n4_versions::read_content(tx, content_key)?);
    let parent =
        n4_versions::find_visible_revision(tx, target.context_id, target.doc_id, revision_id)?
            .and_then(|revision| revision.parent_revision_id);
    let mut sources = Sources {
        tx,
        target,
        parent,
        next: &next,
        texts: BTreeMap::new(),
        edits: BTreeMap::new(),
    };

    let mut scanned = Vec::new();
    for (anchor_id, owner) in anchors {
        if let Some(&hook) = active.get(owner.as_str())
            && let Some(original) = read_current(tx, anchor_id)?
        {
            let outcome = sources.scan(&original)?;
            scanned.push(Scanned {
                anchor_id,
                hook,
                original,
                outcome,
            });
        }
    }
    // Xét tranh chỗ khi đã có đủ nhóm rồi mới ghi, để kết quả không theo thứ tự ID.
    for (index, problem) in contest_losers(&scanned) {
        scanned[index].outcome = Outcome::Problem(problem);
    }

    for Scanned {
        anchor_id,
        hook,
        original,
        outcome,
    } in &scanned
    {
        let change = match outcome {
            Outcome::Untouched => continue,
            Outcome::Found(place) if place.offsets == offsets(&original.range) => continue,
            Outcome::Found(place) => {
                let mut range = original.range.clone();
                range.revision_id = revision_id;
                (range.start.offset, range.end.offset) = place.offsets;
                AnchorSaveChange::Relinked(relink_found(tx, *anchor_id, original, &range, now)?)
            }
            Outcome::Problem(problem) => AnchorSaveChange::NeedsRelink(*problem),
        };
        hook.apply(
            tx,
            &AnchorSaveNotice {
                anchor_id: *anchor_id,
                original,
                change,
                now,
            },
        )?;
    }
    Ok(())
}

struct Scanned<'a> {
    anchor_id: Uuid,
    hook: &'a dyn AnchorSaveHook,
    original: AnchorBinding,
    outcome: Outcome,
}

enum Outcome {
    Untouched,
    Found(Place),
    Problem(AnchorProblem),
}

/// Chỗ có đúng chữ trích trong bản mới, vẫn ở các đoạn biên cũ.
struct Place {
    offsets: (i64, i64),
    score: usize,
}

fn offsets(range: &AnchorRange) -> (i64, i64) {
    (range.start.offset, range.end.offset)
}

/// Neo thua khi nhiều neo cùng chủ, cùng chữ trích, vốn ở các chỗ khác nhau lại nhắm một chỗ.
/// Neo vốn cùng vùng luôn được xử như nhau.
fn contest_losers(scanned: &[Scanned<'_>]) -> Vec<(usize, AnchorProblem)> {
    let mut contests: BTreeMap<_, Vec<(usize, usize)>> = BTreeMap::new();
    for (index, item) in scanned.iter().enumerate() {
        if let Outcome::Found(place) = &item.outcome {
            let range = &item.original.range;
            contests
                .entry((
                    &item.original.owner_part,
                    &item.original.boundary_excerpt,
                    &range.start.paragraph_id,
                    &range.end.paragraph_id,
                    place.offsets,
                ))
                .or_default()
                .push((index, place.score));
        }
    }

    let mut losers = Vec::new();
    for ((.., goal), members) in contests {
        let mut origins: BTreeMap<_, usize> = BTreeMap::new();
        for &(index, score) in &members {
            let best = origins
                .entry(offsets(&scanned[index].original.range))
                .or_default();
            *best = score.max(*best);
        }
        if origins.len() < 2 {
            continue;
        }
        let top = origins.values().copied().max().unwrap_or_default();
        let leads = |origin| origins.get(&origin) == Some(&top);
        let tied = origins.values().filter(|&&score| score == top).count() > 1;
        for &(index, _) in &members {
            let origin = offsets(&scanned[index].original.range);
            if !leads(origin) || (tied && leads(goal) && origin != goal) {
                losers.push((index, AnchorProblem::Lost));
            } else if tied && origin != goal {
                losers.push((index, AnchorProblem::Ambiguous));
            }
        }
    }
    losers
}

/// Các bản cũ dùng để so trong một lượt lưu. Mỗi bản chỉ đọc một lần, mỗi đoạn chỉ so một lần.
struct Sources<'a> {
    tx: &'a Transaction<'a>,
    target: DocTarget,
    parent: Option<Uuid>,
    next: &'a Text,
    texts: BTreeMap<Uuid, Option<Text>>,
    edits: BTreeMap<(Uuid, String), Option<ParagraphEdit>>,
}

impl Sources<'_> {
    fn scan(&mut self, binding: &AnchorBinding) -> Result<Outcome, AppError> {
        let range = &binding.range;
        let next = self.next;
        let Some(passage) = next.between(range) else {
            return Ok(Outcome::Problem(AnchorProblem::Lost));
        };
        let after = passage.at(range);
        let Some(excerpt) = binding.boundary_excerpt.as_deref() else {
            // Dòng cũ thiếu dấu chỉ đủ căn cứ giữ nguyên nếu mốc đã gắn còn khớp tại biên cũ.
            if let Some(after) = after
                && validate_range(self.tx, binding.target, range)? == after
            {
                return Ok(Outcome::Untouched);
            }
            return Ok(Outcome::Problem(AnchorProblem::Lost));
        };
        if !excerpt.is_empty()
            && range.start.paragraph_id == range.end.paragraph_id
            && let Ok(start) = usize::try_from(range.start.offset)
        {
            let excerpt: Vec<_> = excerpt.chars().collect();
            // Bản ngay trước lượt lưu đi trước; vừa đổi phiên bản thì lùi về bản neo đang gắn.
            for revision in [self.parent, Some(range.revision_id)].into_iter().flatten() {
                if let Some(edit) = self.edit(revision, &range.start.paragraph_id)?
                    && edit.holds(start, &excerpt)
                {
                    return Ok(match edit.place(start, &excerpt) {
                        Ok(spot) => Outcome::Found(Place {
                            offsets: (spot.start as i64, (spot.start + excerpt.len()) as i64),
                            score: spot.score,
                        }),
                        Err(problem) => Outcome::Problem(problem),
                    });
                }
            }
        }
        // Neo qua nhiều đoạn dò cả chữ trích: từng đầu xét riêng thì hỏi lại thừa.
        let found = if after == Some(excerpt) {
            Ok(offsets(range))
        } else {
            passage.locate(excerpt)
        };
        Ok(match found {
            Ok(offsets) => Outcome::Found(Place { offsets, score: 0 }),
            Err(problem) => Outcome::Problem(problem),
        })
    }

    /// Đoạn ở bản cũ so với bản vừa lưu; `None` khi một trong hai bản không có đoạn đó.
    fn edit(
        &mut self,
        revision_id: Uuid,
        paragraph_id: &str,
    ) -> Result<Option<&ParagraphEdit>, AppError> {
        let edit = match self.edits.entry((revision_id, paragraph_id.to_owned())) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(slot) => {
                let source = match self.texts.entry(revision_id) {
                    Entry::Occupied(known) => known.into_mut(),
                    Entry::Vacant(slot) => {
                        slot.insert(read_text(self.tx, self.target, revision_id)?)
                    }
                };
                let edit = match (
                    source
                        .as_ref()
                        .and_then(|text| text.paragraph(paragraph_id)),
                    self.next.paragraph(paragraph_id),
                ) {
                    (Some(before), Some(after)) => {
                        breakpoint!("n3.anchor.compare_paragraph");
                        Some(ParagraphEdit::new(before, after))
                    }
                    _ => None,
                };
                slot.insert(edit)
            }
        };
        Ok(edit.as_ref())
    }
}

fn read_text(
    tx: &Transaction<'_>,
    target: DocTarget,
    revision_id: Uuid,
) -> Result<Option<Text>, AppError> {
    let Some(revision) =
        n4_versions::find_visible_revision(tx, target.context_id, target.doc_id, revision_id)?
    else {
        return Ok(None);
    };
    breakpoint!("n3.anchor.read_source");
    let tree = n4_versions::read_content(tx, &revision.content_key)?;
    Ok(Some(Text::new(&tree)))
}

/// Giữ cách trích chữ và dấu xuống đoạn của lần gắn gốc.
struct Text {
    text: String,
    paragraphs: BTreeMap<String, Range<usize>>,
}

impl Text {
    fn new(tree: &Value) -> Self {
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
                paragraphs.entry(id.to_owned()).or_insert(start..text.len());
            }
        }
        Self { text, paragraphs }
    }

    fn paragraph(&self, id: &str) -> Option<&str> {
        self.text.get(self.paragraphs.get(id)?.clone())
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
