//! N3 dò lần gắn hiện hành khi ghi nội dung Doc.

use std::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    ops::Range,
};

use rusqlite::{Transaction, params};
use serde_json::Value;
use uuid::Uuid;

use super::{
    AnchorBinding, AnchorRange, Attachment, collect_paragraphs, paragraph_text, read_binding,
    read_current, relink_found, validate_range,
};
use crate::{
    common::{UtcMs, breakpoint::breakpoint, error::AppError},
    foundation::{n3_editor::DocTarget, n4_versions},
};

mod edit;
mod flow;
mod follow;
mod hunks;
mod incoming;
mod rebind;
mod regain;
mod span;
mod stray;
mod verbatim;
use edit::ParagraphEdit;
pub(in crate::foundation) use incoming::{BindingNumbers, IncomingAnchor, take_incoming};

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

/// Neo đã mất trước lượt lưu, có chữ vừa trở về đúng vùng của lần gắn `lost`. Vai vùng hai đầu còn xét
/// các lần gắn trước nữa, và chỗ duy nhất có nguyên văn.
pub struct ReturningAnchor {
    pub anchor_id: Uuid,
    pub lost: AnchorBinding,
    /// Chỗ sẽ gắn trong bản vừa lưu.
    pub range: AnchorRange,
    /// Chữ ở `range`, là nguyên văn của lần gắn mới.
    excerpt: Option<String>,
    /// Neo khác của cùng phần sở hữu đang giữ, hoặc cùng đòi, chỗ này. Chỉ có ở vai vùng hai đầu.
    pub rivals: Vec<Uuid>,
    /// Chữ vừa về đúng chỗ cũ, nên vùng kề đã lan sang thì nhường lại.
    came_back: bool,
}

/// Phần sở hữu neo nhận kết quả trong giao dịch Workspace của lượt lưu.
pub trait AnchorSaveHook: Send + Sync {
    /// Mã phần sở hữu neo theo danh mục.
    fn owner_part(&self) -> &'static str;

    /// Xét điểm nối có hoạt động ở đích này. Lỗi làm quay lui lượt lưu.
    fn accepts(&self, tx: &Transaction<'_>, target: DocTarget) -> Result<bool, AppError>;

    /// Vai của neo được thử gắn lại khi lượt lưu đưa chữ đã mất về đúng chỗ cũ (P-G03). Neo từng mang
    /// chữ khác, như tên trước lượt đổi tên hồ sơ, còn được thử bằng chữ của các lần gắn đó (P-F21).
    /// Mặc định không có vai nào: neo đã mất đứng yên tới khi phần sở hữu tự gắn lại.
    fn returning_roles(&self) -> &'static [&'static str] {
        &[]
    }

    /// Vai của neo giữ đúng chữ trích mà đi theo đoạn bị tách, nối, hay cắt đi dán chỗ khác (P-G47).
    /// Neo đã mất của vai này cũng trở lại khi cả đoạn chứa nó được dán lại ở đúng một chỗ.
    fn paragraph_roles(&self) -> &'static [&'static str] {
        &[]
    }

    /// Vai của neo là một vùng có hai đầu (P-G36): sửa chữ bên trong không làm mất chỗ, và neo đã mất
    /// luôn được thử lại. Vai khác tìm đúng chữ trích.
    fn span_roles(&self) -> &'static [&'static str] {
        &[]
    }

    /// Bảng mà `apply` tự chuyển sang lần gắn mới. Chỉ các bảng này trỏ tới lần gắn thì N3 được
    /// cập nhật lần gắn đó tại chỗ và không gọi `apply`, vì số lần gắn không đổi.
    fn followed_tables(&self) -> &'static [&'static str] {
        &[]
    }

    /// Chọn neo được gắn trong các neo có chữ vừa trở về. Neo tìm theo chữ trích: N3 gọi sau khi neo
    /// còn chỗ đã dời xong, nên vị trí đọc được là vị trí trong bản vừa lưu. Vai vùng hai đầu: gọi
    /// trước khi ghi, chỗ tranh nhau nằm ở `rivals`. Lỗi làm quay lui lượt lưu.
    fn choose_returning(
        &self,
        _tx: &Transaction<'_>,
        _target: DocTarget,
        _returning: Vec<ReturningAnchor>,
    ) -> Result<Vec<ReturningAnchor>, AppError> {
        Ok(Vec::new())
    }

    /// Cập nhật tham chiếu hoặc ghi dấu mất qua ca dùng của phần sở hữu.
    /// Lỗi làm quay lui cả revision vừa lưu.
    fn apply(&self, tx: &Transaction<'_>, notice: &AnchorSaveNotice<'_>) -> Result<(), AppError>;
}

/// Dò mọi neo của Doc trong bản vừa ghi. `settled` là các neo bên gọi vừa đặt vào chính bản đó:
/// không dời, chỉ tính là đang giữ chỗ khi xét vùng hai đầu của neo khác.
pub(in crate::foundation::n3_editor) fn scan_saved_doc(
    tx: &Transaction<'_>,
    target: DocTarget,
    revision_id: Uuid,
    content_key: &str,
    now: UtcMs,
    hooks: &[&dyn AnchorSaveHook],
    settled: &BTreeSet<Uuid>,
) -> Result<(), AppError> {
    if hooks.is_empty() {
        return Ok(());
    }
    let mut anchors = tx
        .prepare(
            "SELECT a.anchor_id, a.owner_part, a.anchor_role, b.attachment_code = 'lost'
             FROM text_anchors a
             JOIN anchor_revisions b ON b.anchor_id = a.anchor_id
                 AND b.binding_no = a.current_binding_no
             WHERE a.doc_id = ?1 AND a.context_id = ?2
             ORDER BY a.anchor_id",
        )?
        .query_map(
            params![target.doc_id.to_bytes(), target.context_id.to_bytes()],
            |row| {
                Ok(Candidate {
                    anchor_id: Uuid::from_bytes(row.get(0)?),
                    owner: row.get(1)?,
                    role: row.get(2)?,
                    is_lost: row.get(3)?,
                })
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;
    anchors.retain(|anchor| {
        let has_role = |roles: &[&str]| roles.contains(&anchor.role.as_str());
        if settled.contains(&anchor.anchor_id) {
            return !anchor.is_lost
                && hooks
                    .iter()
                    .any(|hook| hook.owner_part() == anchor.owner && has_role(hook.span_roles()));
        }
        !anchor.is_lost
            || hooks.iter().any(|hook| {
                hook.owner_part() == anchor.owner
                    && (has_role(hook.returning_roles()) || has_role(hook.span_roles()))
            })
    });

    if anchors
        .iter()
        .all(|anchor| settled.contains(&anchor.anchor_id))
    {
        return Ok(());
    }

    let mut active = BTreeMap::new();
    for &hook in hooks {
        let owner = hook.owner_part();
        if !active.contains_key(owner)
            && anchors.iter().any(|anchor| anchor.owner == owner)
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
    let mut returning: BTreeMap<_, Vec<ReturningAnchor>> = BTreeMap::new();
    let mut lost_with_paragraph = Vec::new();
    let mut spans: BTreeMap<_, (Vec<_>, Vec<_>)> = BTreeMap::new();
    for Candidate {
        anchor_id,
        owner,
        role,
        is_lost,
    } in anchors
    {
        if let Some((&owner, &hook)) = active.get_key_value(owner.as_str())
            && let Some(original) = read_current(tx, anchor_id)?
        {
            if hook.span_roles().contains(&role.as_str()) {
                let (live, lost) = spans.entry(owner).or_default();
                if is_lost { lost } else { live }.push(span::Item {
                    anchor_id,
                    binding: original,
                    is_settled: settled.contains(&anchor_id),
                });
                continue;
            }
            let follows_paragraph = hook.paragraph_roles().contains(&role.as_str());
            if is_lost {
                if sources.brings_back(&original)? {
                    let mut range = original.range.clone();
                    range.revision_id = revision_id;
                    returning.entry(owner).or_default().push(ReturningAnchor {
                        anchor_id,
                        excerpt: original.boundary_excerpt.clone(),
                        lost: original,
                        range,
                        rivals: Vec::new(),
                        came_back: true,
                    });
                } else if let Some(earlier) =
                    sources.earlier_wording(anchor_id, &original, revision_id)?
                {
                    returning.entry(owner).or_default().push(earlier);
                } else if follows_paragraph {
                    lost_with_paragraph.push((owner, anchor_id, original));
                }
                continue;
            }
            let outcome = sources.scan(&original)?;
            scanned.push(Scanned {
                anchor_id,
                hook,
                original,
                outcome,
                follows_paragraph,
            });
        }
    }
    let mut following: Vec<_> = scanned
        .iter_mut()
        .filter(|item| item.follows_paragraph)
        .map(|item| (&item.original, &mut item.outcome))
        .collect();
    follow::follow_paragraphs(&mut sources, &mut following)?;
    let lost: Vec<_> = lost_with_paragraph
        .iter()
        .map(|(_, _, lost)| lost)
        .collect();
    let pasted = follow::find_pasted(&mut sources, &lost)?;
    for ((owner, anchor_id, lost), place) in lost_with_paragraph.into_iter().zip(pasted) {
        if let Some(place) = place {
            returning.entry(owner).or_default().push(ReturningAnchor {
                anchor_id,
                range: place.range(&lost.range, revision_id),
                excerpt: lost.boundary_excerpt.clone(),
                lost,
                rivals: Vec::new(),
                came_back: false,
            });
        }
    }
    // Xét tranh chỗ khi đã có đủ nhóm rồi mới ghi, để kết quả không theo thứ tự ID.
    let goals: Vec<_> = scanned
        .iter()
        .map(|item| (&item.original, &item.outcome))
        .collect();
    for (index, problem) in contest_losers(&goals) {
        scanned[index].outcome = Outcome::Problem(problem);
    }

    for Scanned {
        anchor_id,
        hook,
        original,
        outcome,
        ..
    } in &scanned
    {
        let change = match outcome {
            Outcome::Untouched => continue,
            Outcome::Found(place) if place.is_at(&original.range) => continue,
            Outcome::Found(place) => {
                let range = place.range(&original.range, revision_id);
                let excerpt = original.boundary_excerpt.as_deref();
                AnchorSaveChange::Relinked(relink_found(
                    tx, *anchor_id, original, &range, excerpt, now,
                )?)
            }
            Outcome::Problem(problem) => {
                // Khôi phục bản trước lượt đổi tên: chữ của lần gắn cũ đã về, neo gắn lại sau dấu mất.
                if hook
                    .returning_roles()
                    .contains(&original.anchor_role.as_str())
                    && let Some(earlier) =
                        sources.earlier_wording(*anchor_id, original, revision_id)?
                {
                    returning
                        .entry(hook.owner_part())
                        .or_default()
                        .push(earlier);
                }
                AnchorSaveChange::NeedsRelink(*problem)
            }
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

    let mut chosen = Vec::new();
    for (owner, found) in returning {
        if let Some(&hook) = active.get(owner) {
            chosen.push((hook, hook.choose_returning(tx, target, found)?));
        }
    }
    for (owner, (live, lost)) in spans {
        if let Some(&hook) = active.get(owner) {
            let (changes, back) = span::plan(&mut sources, hook, revision_id, &live, &lost)?;
            write_spans(tx, hook, &live, changes, now)?;
            chosen.push((hook, back));
        }
    }
    for (hook, found) in chosen {
        for ReturningAnchor {
            anchor_id,
            lost,
            range,
            excerpt,
            ..
        } in found
        {
            let excerpt = excerpt.as_deref();
            let binding_no = relink_found(tx, anchor_id, &lost, &range, excerpt, now)?;
            hook.apply(
                tx,
                &AnchorSaveNotice {
                    anchor_id,
                    original: &lost,
                    change: AnchorSaveChange::Relinked(binding_no),
                    now,
                },
            )?;
        }
    }
    Ok(())
}

/// Ghi kết quả của các neo hai đầu còn chỗ: cập nhật tại chỗ khi được, không thì thêm lần gắn mới.
fn write_spans(
    tx: &Transaction<'_>,
    hook: &dyn AnchorSaveHook,
    live: &[span::Item],
    changes: Vec<span::Change>,
    now: UtcMs,
) -> Result<(), AppError> {
    let mut references = None;
    for (item, change) in live.iter().zip(changes) {
        let span::Item {
            anchor_id, binding, ..
        } = item;
        if item.is_settled {
            continue;
        }
        let change = match change {
            span::Change::Keep => continue,
            span::Change::Problem(problem) => AnchorSaveChange::NeedsRelink(problem),
            span::Change::Move {
                range,
                excerpt,
                keeps_previous,
            } => {
                let references = match &references {
                    Some(known) => known,
                    None => {
                        references.insert(rebind::References::read(tx, hook.followed_tables())?)
                    }
                };
                if !keeps_previous
                    && rebind::update_in_place(
                        tx, references, *anchor_id, binding, &range, &excerpt, now,
                    )?
                {
                    continue;
                }
                AnchorSaveChange::Relinked(relink_found(
                    tx,
                    *anchor_id,
                    binding,
                    &range,
                    Some(&excerpt),
                    now,
                )?)
            }
        };
        hook.apply(
            tx,
            &AnchorSaveNotice {
                anchor_id: *anchor_id,
                original: binding,
                change,
                now,
            },
        )?;
    }
    Ok(())
}

/// Neo của Doc cần xét: neo còn chỗ, và neo đã mất thuộc vai được thử lại.
struct Candidate {
    anchor_id: Uuid,
    owner: String,
    role: String,
    is_lost: bool,
}

struct Scanned<'a> {
    anchor_id: Uuid,
    hook: &'a dyn AnchorSaveHook,
    original: AnchorBinding,
    outcome: Outcome,
    follows_paragraph: bool,
}

enum Outcome {
    Untouched,
    Found(Place),
    Problem(AnchorProblem),
}

/// Chỗ có đúng chữ trích trong bản mới.
struct Place {
    offsets: (i64, i64),
    score: usize,
    /// Đoạn khác đang chứa cả neo; `None` là vẫn ở các đoạn biên cũ.
    paragraph_id: Option<String>,
}

impl Place {
    fn is_at(&self, range: &AnchorRange) -> bool {
        self.paragraph_id.is_none() && self.offsets == offsets(range)
    }

    fn range(&self, old: &AnchorRange, revision_id: Uuid) -> AnchorRange {
        let mut range = old.clone();
        range.revision_id = revision_id;
        (range.start.offset, range.end.offset) = self.offsets;
        if let Some(paragraph_id) = &self.paragraph_id {
            range.start.paragraph_id.clone_from(paragraph_id);
            range.end.paragraph_id.clone_from(paragraph_id);
        }
        range
    }

    /// Đoạn đầu, đoạn cuối và hai biên, để so hai chỗ.
    fn spot<'a>(&'a self, old: &'a AnchorRange) -> Spot<'a> {
        let moved = self.paragraph_id.as_deref();
        (
            moved.unwrap_or(&old.start.paragraph_id),
            moved.unwrap_or(&old.end.paragraph_id),
            self.offsets,
        )
    }
}

type Spot<'a> = (&'a str, &'a str, (i64, i64));

fn spot_of(range: &AnchorRange) -> Spot<'_> {
    (
        &range.start.paragraph_id,
        &range.end.paragraph_id,
        offsets(range),
    )
}

fn offsets(range: &AnchorRange) -> (i64, i64) {
    (range.start.offset, range.end.offset)
}

/// Neo thua khi nhiều neo cùng chủ, cùng chữ trích, vốn ở các chỗ khác nhau lại nhắm một chỗ.
/// Neo vốn cùng vùng luôn được xử như nhau.
fn contest_losers(scanned: &[(&AnchorBinding, &Outcome)]) -> Vec<(usize, AnchorProblem)> {
    let mut contests: BTreeMap<_, Vec<(usize, usize)>> = BTreeMap::new();
    for (index, &(original, outcome)) in scanned.iter().enumerate() {
        if let Outcome::Found(place) = outcome {
            contests
                .entry((
                    &original.owner_part,
                    &original.boundary_excerpt,
                    place.spot(&original.range),
                ))
                .or_default()
                .push((index, place.score));
        }
    }

    let mut losers = Vec::new();
    for ((.., goal), members) in contests {
        let mut origins: BTreeMap<_, usize> = BTreeMap::new();
        for &(index, score) in &members {
            let best = origins.entry(spot_of(&scanned[index].0.range)).or_default();
            *best = score.max(*best);
        }
        if origins.len() < 2 {
            continue;
        }
        let top = origins.values().copied().max().unwrap_or_default();
        let leads = |origin| origins.get(&origin) == Some(&top);
        let tied = origins.values().filter(|&&score| score == top).count() > 1;
        for &(index, _) in &members {
            let origin = spot_of(&scanned[index].0.range);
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
                            paragraph_id: None,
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
            Ok(offsets) => Outcome::Found(Place {
                offsets,
                score: 0,
                paragraph_id: None,
            }),
            Err(problem) => Outcome::Problem(problem),
        })
    }

    /// Chữ trích của neo đã mất vừa trở về đúng đoạn, đúng vị trí cũ so với bản ngay trước lượt lưu.
    fn brings_back(&mut self, lost: &AnchorBinding) -> Result<bool, AppError> {
        let AnchorRange { start, end, .. } = &lost.range;
        let (Some(parent), Some(excerpt), Ok(offset)) = (
            self.parent,
            lost.boundary_excerpt.as_deref(),
            usize::try_from(start.offset),
        ) else {
            return Ok(false);
        };
        if excerpt.is_empty() || start.paragraph_id != end.paragraph_id {
            return Ok(false);
        }
        let excerpt: Vec<_> = excerpt.chars().collect();
        Ok(self
            .edit(parent, &start.paragraph_id)?
            .is_some_and(|edit| edit.brings_back(offset, &excerpt)))
    }

    /// Lần gắn gần nhất mang chữ khác lần hiện hành mà chữ đó đang đứng đúng chỗ cũ trong bản vừa lưu.
    /// Neo đã mất từ trước còn đòi chữ vừa trở về trong lượt này, như [`Self::brings_back`].
    fn earlier_wording(
        &mut self,
        anchor_id: Uuid,
        current: &AnchorBinding,
        revision_id: Uuid,
    ) -> Result<Option<ReturningAnchor>, AppError> {
        let numbers = self
            .tx
            .prepare_cached(
                "SELECT binding_no FROM anchor_revisions
                 WHERE anchor_id = ?1 AND binding_no < ?2 AND boundary_excerpt <> ?3
                 ORDER BY binding_no DESC",
            )?
            .query_map(
                params![
                    anchor_id.as_bytes(),
                    current.binding_no,
                    current.boundary_excerpt
                ],
                |row| row.get::<_, i64>(0),
            )?
            .collect::<Result<Vec<_>, _>>()?;
        for number in numbers {
            let Some(earlier) = read_binding(self.tx, anchor_id, number)? else {
                continue;
            };
            let stands = earlier.attachment != Attachment::Lost
                && earlier
                    .boundary_excerpt
                    .as_deref()
                    .is_some_and(|text| !text.is_empty() && self.next.reads(&earlier.range, text));
            if stands && (current.attachment != Attachment::Lost || self.brings_back(&earlier)?) {
                let mut range = earlier.range;
                range.revision_id = revision_id;
                return Ok(Some(ReturningAnchor {
                    anchor_id,
                    lost: current.clone(),
                    range,
                    excerpt: earlier.boundary_excerpt,
                    rivals: Vec::new(),
                    came_back: true,
                }));
            }
        }
        Ok(None)
    }

    /// Đoạn ở bản cũ so với bản vừa lưu. Bản cũ chưa có đoạn đó thì so với đoạn rỗng; `None` khi
    /// không đọc được bản cũ hoặc bản vừa lưu không có đoạn.
    fn edit(
        &mut self,
        revision_id: Uuid,
        paragraph_id: &str,
    ) -> Result<Option<&ParagraphEdit>, AppError> {
        let edit = match self.edits.entry((revision_id, paragraph_id.to_owned())) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(slot) => {
                let source = known_text(&mut self.texts, self.tx, self.target, revision_id)?;
                let edit = match (source, self.next.paragraph(paragraph_id)) {
                    (Some(source), Some(after)) => {
                        breakpoint!("n3.anchor.compare_paragraph");
                        let before = source.paragraph(paragraph_id).unwrap_or_default();
                        Some(ParagraphEdit::new(before, after))
                    }
                    _ => None,
                };
                slot.insert(edit)
            }
        };
        Ok(edit.as_ref())
    }

    /// Chữ của một bản cũ; `None` khi không đọc được bản đó.
    fn text(&mut self, revision_id: Uuid) -> Result<Option<&Text>, AppError> {
        known_text(&mut self.texts, self.tx, self.target, revision_id)
    }
}

fn known_text<'t>(
    texts: &'t mut BTreeMap<Uuid, Option<Text>>,
    tx: &Transaction<'_>,
    target: DocTarget,
    revision_id: Uuid,
) -> Result<Option<&'t Text>, AppError> {
    let text = match texts.entry(revision_id) {
        Entry::Occupied(known) => known.into_mut(),
        Entry::Vacant(slot) => slot.insert(read_text(tx, target, revision_id)?),
    };
    Ok(text.as_ref())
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
    /// Mọi đoạn theo thứ tự, kể cả đoạn chưa có ID (chuỗi rỗng).
    nodes: Vec<(String, Range<usize>)>,
}

impl Text {
    fn new(tree: &Value) -> Self {
        let mut nodes = Vec::new();
        collect_paragraphs(tree, &mut nodes);
        let mut text = String::new();
        let mut paragraphs = BTreeMap::new();
        let mut ranges = Vec::with_capacity(nodes.len());
        for (index, node) in nodes.into_iter().enumerate() {
            if index != 0 {
                text.push('\n');
            }
            let start = text.len();
            text.push_str(&paragraph_text(node));
            let id = node["attrs"]["id"].as_str();
            if let Some(id) = id {
                paragraphs.entry(id.to_owned()).or_insert(start..text.len());
            }
            ranges.push((id.unwrap_or_default().to_owned(), start..text.len()));
        }
        Self {
            text,
            paragraphs,
            nodes: ranges,
        }
    }

    fn paragraph(&self, id: &str) -> Option<&str> {
        self.text.get(self.paragraphs.get(id)?.clone())
    }

    /// Vùng có đúng chữ này hay không.
    fn reads(&self, range: &AnchorRange, text: &str) -> bool {
        self.between(range).and_then(|passage| passage.at(range)) == Some(text)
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
