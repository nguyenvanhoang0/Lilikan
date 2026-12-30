//! So sánh nội dung hai revision: ghép đoạn theo ID của editor, theo vị trí, rồi theo chữ.

use std::{collections::HashMap, ops::Range};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use super::{
    read_content,
    storage::{read_head, read_source},
};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

// Bản sao [so_sanh] trong tham_so_mac_dinh.toml, đối chiếu trong bộ thử.
pub(super) const PARAGRAPH_PAIR_LIMIT: usize = 1_000_000;

/// Hai mốc trong cùng Doc và ngữ cảnh, theo chiều trước → sau.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCompareReq {
    pub context_id: ContextId,
    pub doc_id: DocId,
    pub before_revision_id: Uuid,
    pub after_revision_id: Uuid,
}

/// Trạng thái của một đoạn theo schema nội dung và vị trí tính từ 0 ở mỗi mốc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagraphChange {
    pub paragraph_id: Option<String>,
    pub before_position: Option<usize>,
    pub after_position: Option<usize>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// Cặp vị trí tính từ 0 của một đoạn không đổi giữa hai mốc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagraphPair {
    pub before_position: usize,
    pub after_position: usize,
}

/// Đoạn thêm, bỏ, sửa, đổi chỗ và không đổi, theo vị trí mới hoặc vị trí cũ nếu bị bỏ.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VerCompareRes {
    pub added: Vec<ParagraphChange>,
    pub removed: Vec<ParagraphChange>,
    pub changed: Vec<ParagraphChange>,
    pub moved: Vec<ParagraphChange>,
    pub unchanged: Vec<ParagraphPair>,
}

/// So sánh các đoạn của hai revision trong cùng ảnh chụp của Kho.
/// Mốc hoặc đích không dùng được trả `notfound.*`, blob hỏng trả `db.integrity`.
pub fn ver_compare(vault: &Vault, req: VerCompareReq) -> Result<VerCompareRes, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        read_head(conn, req.context_id, req.doc_id)?;
        let before = read_source(conn, req.context_id, req.doc_id, req.before_revision_id)?;
        let after = read_source(conn, req.context_id, req.doc_id, req.after_revision_id)?;
        let before_content = read_content(conn, &before.content_key)?;
        if before.content_key == after.content_key {
            let mut count = 0;
            count_paragraphs(&before_content, &mut count);
            return Ok(VerCompareRes {
                unchanged: (0..count)
                    .map(|position| ParagraphPair {
                        before_position: position,
                        after_position: position,
                    })
                    .collect(),
                ..VerCompareRes::default()
            });
        }
        let after_content = read_content(conn, &after.content_key)?;
        Ok(compare_paragraphs(&before_content, &after_content))
    })
}

fn is_paragraph(node: &Value) -> bool {
    matches!(node["type"].as_str(), Some("paragraph" | "heading"))
}

fn count_paragraphs(node: &Value, count: &mut usize) {
    if is_paragraph(node) {
        *count += 1;
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            count_paragraphs(child, count);
        }
    }
}

fn paragraphs<'a>(node: &'a Value, output: &mut Vec<&'a Value>) {
    if is_paragraph(node) {
        output.push(node);
    }
    if let Some(children) = node["content"].as_array() {
        for child in children {
            paragraphs(child, output);
        }
    }
}

fn paragraph_id(node: &Value) -> Option<&str> {
    node["attrs"]["id"].as_str().filter(|id| !id.is_empty())
}

fn same_map_without(
    left: &serde_json::Map<String, Value>,
    right: &serde_json::Map<String, Value>,
    ignored: &str,
) -> bool {
    left.iter()
        .filter(|(key, _)| key.as_str() != ignored)
        .all(|(key, value)| right.get(key) == Some(value))
        && right
            .keys()
            .filter(|key| key.as_str() != ignored)
            .all(|key| left.contains_key(key))
}

fn same_attrs_without_id(before: Option<&Value>, after: Option<&Value>) -> bool {
    match (before, after) {
        (None, None) => true,
        (Some(Value::Object(left)), Some(Value::Object(right))) => {
            same_map_without(left, right, "id")
        }
        (Some(Value::Object(map)), None) | (None, Some(Value::Object(map))) => {
            map.keys().all(|key| key == "id")
        }
        _ => before == after,
    }
}

/// So hai đoạn theo mọi trường trừ `attrs.id` của chính đoạn, không chép cây nội dung.
fn same_without_id(before: &Value, after: &Value) -> bool {
    let (Some(before_obj), Some(after_obj)) = (before.as_object(), after.as_object()) else {
        return before == after;
    };
    same_map_without(before_obj, after_obj, "attrs")
        && same_attrs_without_id(before_obj.get("attrs"), after_obj.get("attrs"))
}

fn paragraph_change(
    before: Option<(usize, &Value)>,
    after: Option<(usize, &Value)>,
) -> ParagraphChange {
    ParagraphChange {
        paragraph_id: after
            .and_then(|(_, node)| paragraph_id(node))
            .or_else(|| before.and_then(|(_, node)| paragraph_id(node)))
            .map(str::to_owned),
        before_position: before.map(|(position, _)| position),
        after_position: after.map(|(position, _)| position),
        before: before.map(|(_, node)| node.clone()),
        after: after.map(|(_, node)| node.clone()),
    }
}

fn longest_increasing_subsequence(matches: &[Option<usize>]) -> Vec<bool> {
    // Mỗi đuôi lưu vị trí cũ nhỏ nhất của một dãy có độ dài tương ứng
    // và vị trí mới để lần ngược các phần tử của dãy dài nhất.
    let mut tails: Vec<(usize, usize)> = Vec::new();
    let mut previous = vec![None; matches.len()];
    for (after, &before) in matches.iter().enumerate() {
        let Some(before) = before else { continue };
        let length = tails.partition_point(|&(tail, _)| tail < before);
        previous[after] = length.checked_sub(1).map(|index| tails[index].1);
        if let Some(tail) = tails.get_mut(length) {
            *tail = (before, after);
        } else {
            tails.push((before, after));
        }
    }
    let mut in_order = vec![false; matches.len()];
    let mut position = tails.last().map(|&(_, after)| after);
    while let Some(index) = position {
        in_order[index] = true;
        position = previous[index];
    }
    in_order
}

/// Bỏ phần khác nhau mắt không thấy: dạng tổ hợp dấu và khoảng trắng cuối đoạn.
fn without_invisible_differences(paragraph: &Value) -> Value {
    let mut paragraph = paragraph.clone();
    let Some(inlines) = paragraph.get_mut("content").and_then(Value::as_array_mut) else {
        return paragraph;
    };
    for inline in inlines.iter_mut() {
        if let Some(text) = inline["text"].as_str() {
            inline["text"] = text.nfc().collect::<String>().into();
        }
    }
    while let Some(last) = inlines.last_mut() {
        let Some(text) = last["text"].as_str() else {
            break;
        };
        let visible = text.trim_end().to_owned();
        if !visible.is_empty() {
            last["text"] = visible.into();
            break;
        }
        inlines.pop();
    }
    if inlines.is_empty()
        && let Some(paragraph) = paragraph.as_object_mut()
    {
        paragraph.remove("content");
    }
    paragraph
}

/// Chữ của một đoạn còn thừa, đổi thành số để so nhanh. Chỉ so được trong cùng một `Wordings`.
struct Wording {
    position: usize,
    text: usize,
    words: Vec<usize>,
}

#[derive(Default)]
struct Wordings {
    texts: HashMap<String, usize>,
    words: HashMap<String, usize>,
}

impl Wordings {
    fn read(&mut self, position: usize, paragraph: &Value) -> Wording {
        let text: String = paragraph["content"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|inline| inline["text"].as_str().unwrap_or("\n"))
            .collect();
        let text: String = text.nfc().collect();
        let mut words: Vec<_> = text
            .split_whitespace()
            .map(|word| word.trim_matches(|sign: char| !sign.is_alphanumeric()))
            .filter(|word| !word.is_empty())
            .map(|word| {
                let next = self.words.len();
                *self.words.entry(word.to_lowercase()).or_insert(next)
            })
            .collect();
        words.sort_unstable();
        words.dedup();
        let next = self.texts.len();
        let text = *self.texts.entry(text.trim_end().to_owned()).or_insert(next);
        Wording {
            position,
            text,
            words,
        }
    }
}

/// Điểm của hai đoạn cùng tập tiếng; chữ giống hệt hơn đúng một điểm nên luôn đứng trên.
const SAME_WORDS_SCORE: usize = 1_000_000;

/// Hệ số Dice trên tập tiếng, quy ra số nguyên để cộng điểm không lệch theo thứ tự cộng.
/// Chung chưa tới nửa số tiếng thì 0: viết lại hẳn, không ghép gượng.
fn similarity(before: &Wording, after: &Wording, shared: usize) -> usize {
    if before.text == after.text {
        return SAME_WORDS_SCORE + 1;
    }
    let total = before.words.len() + after.words.len();
    if shared == 0 || 4 * shared < total {
        return 0;
    }
    2 * shared * SAME_WORDS_SCORE / total
}

#[derive(Clone, Copy)]
enum Step {
    Pair,
    SkipBefore,
    SkipAfter,
}

/// Dãy cặp không chéo có tổng điểm cao nhất; hòa điểm thì lấy cặp đứng trước.
/// Chữ giống hệt và giống phần lớn chấm chung một lượt: ghép riêng chữ giống hệt trước thì
/// một dấu ngăn thêm ở đầu kéo lệch mọi dấu ngăn sau và che mất các đoạn sửa ở giữa.
fn best_pairs(before: &[Wording], after: &[Wording]) -> Vec<(usize, usize)> {
    let mut after_by_word: HashMap<usize, Vec<usize>> = HashMap::new();
    for (index, paragraph) in after.iter().enumerate() {
        for &word in &paragraph.words {
            after_by_word.entry(word).or_default().push(index);
        }
    }
    let width = after.len();
    let mut steps = vec![Step::SkipBefore; before.len() * width];
    // Điểm tốt nhất của phần đuôi, chỉ giữ hai hàng.
    let mut below = vec![0; width + 1];
    let mut row = vec![0; width + 1];
    let mut shared = vec![0; width];
    for (old, paragraph) in before.iter().enumerate().rev() {
        shared.fill(0);
        for word in &paragraph.words {
            for &index in after_by_word.get(word).into_iter().flatten() {
                shared[index] += 1;
            }
        }
        for new in (0..width).rev() {
            let score = similarity(paragraph, &after[new], shared[new]);
            let paired = score + below[new + 1];
            let skipped = below[new].max(row[new + 1]);
            (row[new], steps[old * width + new]) = if score > 0 && paired >= skipped {
                (paired, Step::Pair)
            } else if row[new + 1] == skipped {
                (skipped, Step::SkipAfter)
            } else {
                (skipped, Step::SkipBefore)
            };
        }
        std::mem::swap(&mut row, &mut below);
    }
    let mut pairs = Vec::new();
    let (mut old, mut new) = (0, 0);
    while old < before.len() && new < width {
        match steps[old * width + new] {
            Step::Pair => {
                pairs.push((old, new));
                old += 1;
                new += 1;
            }
            Step::SkipBefore => old += 1,
            Step::SkipAfter => new += 1,
        }
    }
    pairs
}

/// Dãy cặp chữ giống hệt không chéo, tìm được mà không xét mọi cặp. Chữ chỉ có một ở mỗi bên
/// thì chắc là cùng đoạn nên được ưu tiên; không có thì ghép chữ lặp theo thứ tự.
fn same_text_pairs(before: &[Wording], after: &[Wording]) -> Vec<(usize, usize)> {
    let mut places: HashMap<usize, (Vec<usize>, usize)> = HashMap::new();
    for (index, paragraph) in before.iter().enumerate() {
        places.entry(paragraph.text).or_default().0.push(index);
    }
    for paragraph in after {
        places.entry(paragraph.text).or_default().1 += 1;
    }
    let is_unique = |paragraph: &Wording| {
        places
            .get(&paragraph.text)
            .is_some_and(|(old, new)| old.len() == 1 && *new == 1)
    };
    let only_unique = after.iter().any(is_unique);
    let mut seen: HashMap<usize, usize> = HashMap::new();
    let matches: Vec<_> = after
        .iter()
        .map(|paragraph| {
            if only_unique && !is_unique(paragraph) {
                return None;
            }
            let turn = seen.entry(paragraph.text).or_default();
            *turn += 1;
            places.get(&paragraph.text)?.0.get(*turn - 1).copied()
        })
        .collect();
    increasing_pairs(&matches)
}

/// Các cặp thuộc dãy dài nhất cùng tăng ở cả hai bên.
fn increasing_pairs(matches: &[Option<usize>]) -> Vec<(usize, usize)> {
    let in_order = longest_increasing_subsequence(matches);
    matches
        .iter()
        .enumerate()
        .filter(|&(after, _)| in_order[after])
        .filter_map(|(after, before)| Some(((*before)?, after)))
        .collect()
}

/// Các khoảng nằm giữa những cặp mốc, theo thứ tự.
fn gaps_between(
    pairs: &[(usize, usize)],
    before: Range<usize>,
    after: Range<usize>,
) -> Vec<(Range<usize>, Range<usize>)> {
    let (mut old_start, mut new_start) = (before.start, after.start);
    pairs
        .iter()
        .copied()
        .chain([(before.end, after.end)])
        .map(|(old, new)| {
            let gap = (old_start..old, new_start..new);
            (old_start, new_start) = (old + 1, new + 1);
            gap
        })
        .collect()
}

/// Ghép theo chữ trong một khoảng; trả cặp vị trí của đoạn trong bài.
fn pair_gap_by_text(before: &[Wording], after: &[Wording]) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let mut gaps = vec![(0..before.len(), 0..after.len())];
    while let Some((old, new)) = gaps.pop() {
        let (old_gap, new_gap) = (&before[old.clone()], &after[new.clone()]);
        let within_limit = old_gap.len().saturating_mul(new_gap.len()) <= PARAGRAPH_PAIR_LIMIT;
        let pairs = if within_limit {
            best_pairs(old_gap, new_gap)
        } else {
            same_text_pairs(old_gap, new_gap)
        };
        let pairs: Vec<_> = pairs
            .into_iter()
            .map(|(left, right)| (old.start + left, new.start + right))
            .collect();
        // Quá trần thì các cặp giống hệt chia tiếp khoảng; không còn cặp nào thì dừng.
        if !within_limit && !pairs.is_empty() {
            gaps.extend(gaps_between(&pairs, old, new));
        }
        result.extend(
            pairs
                .into_iter()
                .map(|(left, right)| (before[left].position, after[right].position)),
        );
    }
    result
}

/// Ghép theo chữ các đoạn còn thừa ở cả hai bên, trong từng khoảng giữa các cặp mốc.
fn pair_leftovers(
    before: &[&Value],
    after: &[&Value],
    used_before: &[bool],
    matches: &[Option<usize>],
    fixed: &[Option<usize>],
) -> Vec<(usize, usize)> {
    // Cặp theo ID và cặp theo vị trí có thể chéo nhau, nên mốc phải cùng tăng ở cả hai bên.
    gaps_between(&increasing_pairs(fixed), 0..before.len(), 0..after.len())
        .into_iter()
        .flat_map(|(old, new)| {
            let mut wordings = Wordings::default();
            let old: Vec<_> = old.filter(|&position| !used_before[position]).collect();
            let new: Vec<_> = new
                .filter(|&position| matches[position].is_none())
                .collect();
            if old.is_empty() || new.is_empty() {
                return Vec::new();
            }
            let mut read = |positions: Vec<usize>, paragraphs: &[&Value]| -> Vec<_> {
                positions
                    .into_iter()
                    .map(|position| wordings.read(position, paragraphs[position]))
                    .collect()
            };
            let (old, new) = (read(old, before), read(new, after));
            pair_gap_by_text(&old, &new)
        })
        .collect()
}

pub(super) fn compare_paragraphs(before_content: &Value, after_content: &Value) -> VerCompareRes {
    let mut before = Vec::new();
    let mut after = Vec::new();
    paragraphs(before_content, &mut before);
    paragraphs(after_content, &mut after);
    let before_by_id: HashMap<_, _> = before
        .iter()
        .enumerate()
        .filter_map(|(index, paragraph)| Some((paragraph_id(paragraph)?, index)))
        .collect();
    let mut used_before = vec![false; before.len()];
    let mut matches: Vec<_> = after
        .iter()
        .map(|paragraph| {
            let index = *before_by_id.get(paragraph_id(paragraph)?)?;
            if used_before[index] {
                return None;
            }
            used_before[index] = true;
            Some(index)
        })
        .collect();
    let in_order = longest_increasing_subsequence(&matches);
    // Mốc chia khoảng cho bước ghép theo chữ: đoạn đứng yên theo ID và đoạn khớp theo vị trí.
    let mut fixed: Vec<_> = matches
        .iter()
        .zip(&in_order)
        .map(|(matched, &stays)| matched.filter(|_| stays))
        .collect();
    // Đoạn cũ có thể vừa được cấp ID khi mở. Chỉ khớp vị trí sau khi đã dành
    // các đoạn có ID trùng, để việc đổi thứ tự không lấy mất đoạn đã nhận diện.
    for (index, matched) in matches.iter_mut().enumerate() {
        if matched.is_none()
            && let Some(previous) = before.get(index)
            && !used_before[index]
            && (paragraph_id(previous).is_none() || paragraph_id(after[index]).is_none())
        {
            *matched = Some(index);
            fixed[index] = Some(index);
            used_before[index] = true;
        }
    }
    // Đoạn dán về mang ID mới: tìm theo chữ, chỉ trong các đoạn cả hai bước trên đều bỏ lại.
    let mut by_text = vec![false; after.len()];
    for (old, new) in pair_leftovers(&before, &after, &used_before, &matches, &fixed) {
        matches[new] = Some(old);
        used_before[old] = true;
        by_text[new] = true;
    }
    let mut result = VerCompareRes::default();
    for (position, (paragraph, matched)) in after.into_iter().zip(matches).enumerate() {
        let after = Some((position, paragraph));
        let Some(before_position) = matched else {
            result.added.push(paragraph_change(None, after));
            continue;
        };
        let previous = before[before_position];
        let before = Some((before_position, previous));
        // Cặp ghép theo chữ không chéo nhau nên không «dời», kể cả khi hai đoạn trùng ID.
        let shared_id = !by_text[position]
            && paragraph_id(previous).is_some_and(|id| paragraph_id(paragraph) == Some(id));
        let moved = shared_id && !in_order[position];
        let changed = !same_without_id(previous, paragraph)
            && !(by_text[position]
                && same_without_id(
                    &without_invisible_differences(previous),
                    &without_invisible_differences(paragraph),
                ));
        if moved {
            result.moved.push(paragraph_change(before, after));
        }
        if changed {
            result.changed.push(paragraph_change(before, after));
        }
        if !moved && !changed {
            result.unchanged.push(ParagraphPair {
                before_position,
                after_position: position,
            });
        }
    }
    result.removed = before
        .into_iter()
        .enumerate()
        .filter(|(position, _)| !used_before[*position])
        .map(|before| paragraph_change(Some(before), None))
        .collect();
    result
}
