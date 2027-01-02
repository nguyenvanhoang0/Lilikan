//! Chuyển neo đi theo chữ sang một Doc khác của cùng ngữ cảnh (P-A99).
//!
//! Lượt chuyển chia hai bước: `plan` chỉ đọc và xếp từng neo, `transfer` ghi neo mới sau khi bên gọi
//! đã lưu nội dung của cả hai Doc. Đích có thể là Doc đã có chữ và neo: vùng chuyển là bảng đoạn cũ
//! sang đoạn mới kèm độ lệch, không giả định ID đoạn giữ nguyên.

use std::collections::BTreeMap;

use rusqlite::{Connection, Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    AnchorBinding, AnchorRange, Attachment, Boundary, append_binding, collect_paragraphs,
    paragraph_text, read_current,
};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    contracts::text_move::{CutAnchor, MovedAnchor},
    foundation::n3_editor::{DocTarget, notes::is_range_note},
};

/// Một khúc của đoạn nguồn, từ `from` đến trước `to`, nay đứng ở đoạn `paragraph_id` của đích từ `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::foundation) struct MovedText {
    pub source_paragraph_id: String,
    pub from: i64,
    pub to: i64,
    pub paragraph_id: String,
    pub at: i64,
}

/// Chỗ của một neo sau lượt chuyển, theo nội dung nguồn trước khi chuyển.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::foundation) enum Fate {
    /// Đứng trước hoặc sau vùng chuyển, hoặc không còn tìm thấy đoạn: không đổi gì.
    Stays,
    /// Đã mất từ trước: ở lại Doc nguồn, việc đang mở giữ nguyên. Trừ ghi chú «chữ đã đổi» trong vùng
    /// chuyển: nó đi theo đoạn.
    Lost,
    /// Đầu nằm trong vùng chuyển nên đi theo. Biên cuối vượt vùng thì rút về cuối vùng.
    Moves { range: Span, excerpt: String },
    /// Đầu nằm trước vùng chuyển còn cuối nằm trong vùng.
    Cut {
        head: Span,
        head_excerpt: String,
        tail: Span,
        tail_excerpt: String,
    },
}

/// Hai biên chưa gắn với một revision, vì revision mới chưa được ghi lúc lập kế hoạch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::foundation) struct Span {
    pub start: Boundary,
    pub end: Boundary,
}

pub(in crate::foundation) struct PlannedAnchor {
    pub anchor_id: Uuid,
    pub binding: AnchorBinding,
    pub fate: Fate,
}

/// Neo đã chuyển hoặc đã rút biên, kèm lần gắn trước đó để hoàn tác.
pub(in crate::foundation) struct Transferred {
    pub moved: Vec<MovedAnchor>,
    pub cut: Vec<CutAnchor>,
    /// Lần gắn hiện hành của từng neo cũ trước lượt chuyển.
    pub previous: BTreeMap<Uuid, i64>,
}

type Position = (usize, i64);

struct SourceText<'a> {
    ids: Vec<&'a str>,
    texts: Vec<String>,
    order: BTreeMap<&'a str, usize>,
}

impl<'a> SourceText<'a> {
    fn new(content: &'a Value) -> Self {
        let mut paragraphs = Vec::new();
        collect_paragraphs(content, &mut paragraphs);
        let ids: Vec<_> = paragraphs
            .iter()
            .map(|paragraph| paragraph["attrs"]["id"].as_str().unwrap_or_default())
            .collect();
        Self {
            texts: paragraphs
                .iter()
                .map(|paragraph| paragraph_text(paragraph))
                .collect(),
            order: ids
                .iter()
                .enumerate()
                .map(|(index, id)| (*id, index))
                .collect(),
            ids,
        }
    }

    fn length(&self, index: usize) -> i64 {
        self.texts
            .get(index)
            .and_then(|text| i64::try_from(text.chars().count()).ok())
            .unwrap_or_default()
    }

    fn boundary(&self, (index, offset): Position) -> Option<Boundary> {
        Some(Boundary {
            paragraph_id: (*self.ids.get(index)?).to_owned(),
            offset,
        })
    }

    fn excerpt(&self, start: Position, end: Position) -> String {
        let mut excerpt = String::new();
        for (index, text) in self.texts.iter().enumerate().take(end.0 + 1).skip(start.0) {
            if index != start.0 {
                excerpt.push('\n');
            }
            let from = if index == start.0 { start.1 } else { 0 };
            let to = if index == end.0 {
                end.1
            } else {
                self.length(index)
            };
            let from = usize::try_from(from).unwrap_or_default();
            let count = usize::try_from(to).unwrap_or_default().saturating_sub(from);
            excerpt.extend(text.chars().skip(from).take(count));
        }
        excerpt
    }

    /// Vị trí hiện có của lần gắn. Phần chủ không nhận dò khi lưu có thể giữ vị trí của một mốc cũ, nên
    /// chữ trích lệch chỗ thì tìm lại trong đúng đoạn, còn biên vượt đoạn thì rút về cuối đoạn.
    fn locate(&self, binding: &AnchorBinding) -> Option<(Position, Position)> {
        let index_of =
            |boundary: &Boundary| self.order.get(boundary.paragraph_id.as_str()).copied();
        let range = &binding.range;
        let (first, last) = (index_of(&range.start)?, index_of(&range.end)?);
        let clamp = |index: usize, offset: i64| (index, offset.min(self.length(index)));
        let (start, end) = (
            clamp(first, range.start.offset),
            clamp(last, range.end.offset),
        );
        if start > end {
            return None;
        }
        if first == last
            && let Some(excerpt) = binding.boundary_excerpt.as_deref()
            && !excerpt.is_empty()
            && self.excerpt(start, end) != excerpt
            && let Some(text) = self.texts.get(first)
        {
            let mut found = text.match_indices(excerpt);
            if let (Some((at, _)), None) = (found.next(), found.next()) {
                let from = i64::try_from(text.get(..at)?.chars().count()).ok()?;
                let length = i64::try_from(excerpt.chars().count()).ok()?;
                return Some(((first, from), (first, from + length)));
            }
        }
        Some((start, end))
    }
}

/// Vùng chuyển theo thứ tự đoạn của nguồn.
struct Region<'a> {
    source: &'a SourceText<'a>,
    start: Position,
    end: Position,
    segments: BTreeMap<usize, &'a MovedText>,
}

impl<'a> Region<'a> {
    fn new(source: &'a SourceText<'a>, segments: &'a [MovedText]) -> Result<Self, AppError> {
        let segments: BTreeMap<_, _> = segments
            .iter()
            .filter_map(|segment| {
                let index = source.order.get(segment.source_paragraph_id.as_str())?;
                Some((*index, segment))
            })
            .collect();
        let edge = segments.first_key_value().zip(segments.last_key_value());
        let ((first, start), (last, end)) =
            edge.ok_or_else(|| AppError::new("internal.bug").with_detail("No text to transfer"))?;
        Ok(Self {
            source,
            start: (*first, start.from),
            end: (*last, end.to),
            segments,
        })
    }

    /// Biên ở Doc đích của một vị trí trong vùng.
    fn target(&self, (index, offset): Position) -> Option<Boundary> {
        let segment = self.segments.get(&index)?;
        Some(Boundary {
            paragraph_id: segment.paragraph_id.clone(),
            offset: segment.at + (offset.clamp(segment.from, segment.to) - segment.from),
        })
    }

    fn span(&self, start: Position, end: Position) -> Option<(Span, String)> {
        Some((
            Span {
                start: self.target(start)?,
                end: self.target(end)?,
            },
            self.source.excerpt(start, end),
        ))
    }

    /// Cuối của phần ở lại. Vùng lấy từ đầu đoạn thì đoạn đó rời Doc nguồn, nên biên lùi về cuối đoạn trước.
    fn head_end(&self) -> Position {
        match self.start {
            (index, 0) if index > 0 => (index - 1, self.source.length(index - 1)),
            start => start,
        }
    }

    fn fate(&self, binding: &AnchorBinding) -> Option<Fate> {
        let (mut start, mut end) = self.source.locate(binding)?;
        // Đầu ở cuối đoạn trước và đầu vùng chuyển là cùng một chỗ trong bài.
        if start < self.start && start == self.head_end() && end > self.start {
            start = self.start;
        }
        if start >= self.end && !(start == end && start == self.end && self.is_last()) {
            return Some(Fate::Stays);
        }
        if start >= self.start {
            end = end.min(self.end);
            let (range, excerpt) = self.span(start, end.max(start))?;
            return Some(Fate::Moves { range, excerpt });
        }
        if end < self.start || end <= self.head_end() {
            return Some(Fate::Stays);
        }
        let head_end = self.head_end();
        let (tail, tail_excerpt) = self.span(self.start, end.min(self.end))?;
        Some(Fate::Cut {
            head: Span {
                start: self.source.boundary(start)?,
                end: self.source.boundary(head_end.max(start))?,
            },
            head_excerpt: self.source.excerpt(start, head_end.max(start)),
            tail,
            tail_excerpt,
        })
    }

    /// Ghi chú «chữ đã đổi» vẫn hiện ở đoạn của nó, nên đi theo đoạn đó và giữ chữ trích cũ để còn trở về được
    /// (P-G01). Neo mất của phần khác, hay ghi chú đã mất đoạn, ở lại.
    fn lost_fate(&self, binding: &AnchorBinding) -> Fate {
        if !is_range_note(binding) {
            return Fate::Lost;
        }
        match (self.fate(binding), &binding.boundary_excerpt) {
            (Some(Fate::Moves { range, .. }), Some(excerpt)) => Fate::Moves {
                range,
                excerpt: excerpt.clone(),
            },
            _ => Fate::Lost,
        }
    }

    fn is_last(&self) -> bool {
        self.end.0 + 1 == self.source.ids.len() && self.end.1 == self.source.length(self.end.0)
    }
}

/// Xếp chỗ cho mọi neo của Doc nguồn theo nội dung trước khi chuyển, không ghi gì. Nội dung chỉ đọc một
/// lần nên số neo không làm số lượt giải nén tăng. `kept_owners` là các phần giữ neo cũ tại mốc cũ.
pub(in crate::foundation) fn plan(
    conn: &Connection,
    source: DocTarget,
    content: &Value,
    segments: &[MovedText],
    kept_owners: &[&str],
) -> Result<Vec<PlannedAnchor>, AppError> {
    let text = SourceText::new(content);
    let region = Region::new(&text, segments)?;
    let ids = conn
        .prepare(
            "SELECT anchor_id, owner_part FROM text_anchors
             WHERE doc_id = ?1 AND context_id = ?2 AND current_binding_no IS NOT NULL
             ORDER BY anchor_id",
        )?
        .query_map(
            params![source.doc_id.to_bytes(), source.context_id.to_bytes()],
            |row| Ok((Uuid::from_bytes(row.get(0)?), row.get::<_, String>(1)?)),
        )?
        .collect::<Result<Vec<_>, _>>()?;
    let mut planned = Vec::with_capacity(ids.len());
    for (anchor_id, owner) in ids {
        if kept_owners.contains(&owner.as_str()) {
            continue;
        }
        let Some(binding) = read_current(conn, anchor_id)? else {
            continue;
        };
        let fate = if binding.attachment == Attachment::Lost {
            region.lost_fate(&binding)
        } else {
            region.fate(&binding).unwrap_or(Fate::Stays)
        };
        planned.push(PlannedAnchor {
            anchor_id,
            binding,
            fate,
        });
    }
    Ok(planned)
}

/// Ghi kết quả của [`plan`] sau khi hai Doc đã có mốc mới. Neo đi theo chữ có neo mới ở Doc đích; neo cũ
/// giữ mọi lần gắn nhưng không còn lần gắn hiện hành, nên lượt lưu sau không dò nó và không tính là mất.
pub(in crate::foundation) fn transfer(
    tx: &Transaction<'_>,
    (source, source_revision): (DocTarget, Uuid),
    (destination, destination_revision): (DocTarget, Uuid),
    planned: &[PlannedAnchor],
    continuing: &dyn Fn(&str, &str) -> bool,
    now: UtcMs,
) -> Result<Transferred, AppError> {
    let at = |span: &Span, revision_id| AnchorRange {
        revision_id,
        start: span.start.clone(),
        end: span.end.clone(),
    };
    let mut result = Transferred {
        moved: Vec::new(),
        cut: Vec::new(),
        previous: BTreeMap::new(),
    };
    for PlannedAnchor {
        anchor_id,
        binding,
        fate,
    } in planned
    {
        let create = |span: &Span, excerpt: &str| {
            let id = Uuid::new_v4();
            tx.prepare_cached(
                "INSERT INTO text_anchors
                    (anchor_id, doc_id, context_id, anchor_role, owner_part, created_utc_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?
            .execute(params![
                id.as_bytes(),
                destination.doc_id.to_bytes(),
                destination.context_id.to_bytes(),
                binding.anchor_role,
                binding.owner_part,
                now,
            ])?;
            let range = at(span, destination_revision);
            append_binding(
                tx,
                id,
                destination,
                &range,
                binding.attachment,
                Some(excerpt),
                now,
            )?;
            Ok::<_, AppError>(id)
        };
        match fate {
            Fate::Stays | Fate::Lost => continue,
            Fate::Moves { range, excerpt } => {
                let to = create(range, excerpt)?;
                tx.prepare_cached(
                    "UPDATE text_anchors SET current_binding_no = NULL WHERE anchor_id = ?1",
                )?
                .execute([anchor_id.as_bytes()])?;
                result.moved.push(MovedAnchor {
                    from: *anchor_id,
                    to,
                });
            }
            Fate::Cut {
                head,
                head_excerpt,
                tail,
                tail_excerpt,
            } => {
                let range = at(head, source_revision);
                let binding_no = append_binding(
                    tx,
                    *anchor_id,
                    source,
                    &range,
                    binding.attachment,
                    Some(head_excerpt),
                    now,
                )?;
                let continues = continuing(&binding.owner_part, &binding.anchor_role);
                result.cut.push(CutAnchor {
                    anchor_id: *anchor_id,
                    binding_no,
                    tail: continues.then(|| create(tail, tail_excerpt)).transpose()?,
                });
            }
        }
        result.previous.insert(*anchor_id, binding.binding_no);
        breakpoint!("n3.transfer.after_anchor");
    }
    Ok(result)
}

/// Bỏ neo mới và trả lần gắn hiện hành cũ. Bên gọi đã trỏ mọi tham chiếu về neo cũ.
pub(in crate::foundation) fn undo_transfer(
    tx: &Transaction<'_>,
    moved: &[MovedAnchor],
    cut: &[CutAnchor],
    previous: &BTreeMap<Uuid, i64>,
) -> Result<(), AppError> {
    for (anchor_id, binding_no) in previous {
        tx.prepare_cached("UPDATE text_anchors SET current_binding_no = ?2 WHERE anchor_id = ?1")?
            .execute(params![anchor_id.as_bytes(), binding_no])?;
    }
    for anchor in cut {
        tx.prepare_cached("DELETE FROM anchor_revisions WHERE anchor_id = ?1 AND binding_no = ?2")?
            .execute(params![anchor.anchor_id.as_bytes(), anchor.binding_no])?;
    }
    let created = moved
        .iter()
        .map(|anchor| anchor.to)
        .chain(cut.iter().filter_map(|anchor| anchor.tail));
    for id in created {
        tx.prepare_cached(
            "UPDATE text_anchors SET current_binding_no = NULL WHERE anchor_id = ?1",
        )?
        .execute([id.as_bytes()])?;
        tx.prepare_cached("DELETE FROM anchor_revisions WHERE anchor_id = ?1")?
            .execute([id.as_bytes()])?;
        tx.prepare_cached("DELETE FROM text_anchors WHERE anchor_id = ?1")?
            .execute([id.as_bytes()])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
