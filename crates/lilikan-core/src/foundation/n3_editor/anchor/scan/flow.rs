//! Dòng chữ của một đoạn từ bản cũ sang bản mới, kể cả khi đoạn bị tách hoặc nhận chữ của đoạn dưới (P-G36).
//! Không biết neo hay cảnh: bên gọi đưa các vùng cần giữ nguyên mép và hỏi một vị trí cũ nay ở đâu.

use std::{
    collections::{BTreeSet, HashMap},
    ops::Range,
};

use super::{
    Text,
    edit::is_word,
    hunks::{Hunk, hunks, word_chars, words},
};

/// Chữ của một bản theo Unicode scalar, các đoạn cách nhau một dấu xuống dòng.
pub(super) struct Flat {
    pub(super) chars: Vec<char>,
    paragraphs: Vec<(String, Range<usize>)>,
    by_id: HashMap<String, usize>,
}

impl Flat {
    pub(super) fn new(text: &Text) -> Self {
        let mut chars = Vec::with_capacity(text.text.len());
        let mut paragraphs = Vec::with_capacity(text.nodes.len());
        let mut by_id = HashMap::new();
        for (index, (id, bytes)) in text.nodes.iter().enumerate() {
            if index != 0 {
                chars.push('\n');
            }
            let start = chars.len();
            chars.extend(text.text[bytes.clone()].chars());
            if !id.is_empty() {
                by_id.entry(id.clone()).or_insert(index);
            }
            paragraphs.push((id.clone(), start..chars.len()));
        }
        Self {
            chars,
            paragraphs,
            by_id,
        }
    }

    pub(super) fn paragraph(&self, index: usize) -> Range<usize> {
        self.paragraphs[index].1.clone()
    }

    pub(super) fn id(&self, index: usize) -> &str {
        &self.paragraphs[index].0
    }

    pub(super) fn ids(&self) -> impl Iterator<Item = &str> {
        self.paragraphs.iter().map(|(id, _)| id.as_str())
    }

    /// Đoạn chứa vị trí này không có chữ.
    pub(super) fn is_blank_at(&self, position: usize) -> bool {
        self.chars[self.paragraph(self.paragraph_at(position))]
            .iter()
            .all(|c| c.is_whitespace())
    }

    pub(super) fn index_of(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// Vị trí trong cả bản của một biên neo; `None` khi thiếu đoạn hoặc biên vượt đoạn.
    pub(super) fn position(&self, id: &str, offset: i64) -> Option<usize> {
        let range = &self.paragraphs[self.index_of(id)?].1;
        let at = range.start.checked_add(usize::try_from(offset).ok()?)?;
        (at <= range.end).then_some(at)
    }

    /// Đoạn chứa vị trí, tính cả hai mép.
    pub(super) fn paragraph_at(&self, position: usize) -> usize {
        self.paragraphs
            .partition_point(|(_, range)| range.end < position)
    }

    /// Biên neo của một vị trí; `None` khi đoạn ở đó không có ID để gắn.
    pub(super) fn boundary(&self, position: usize) -> Option<(&str, i64)> {
        let index = self.paragraph_at(position);
        let (id, range) = self.paragraphs.get(index)?;
        (self.index_of(id) == Some(index)).then_some((id, (position - range.start) as i64))
    }

    pub(super) fn len(&self) -> usize {
        self.paragraphs.len()
    }
}

/// Mép các vùng ở bản cũ. Chỗ sửa nằm giữa chữ lặp được đọc theo cách ít cắt vào vùng nhất.
#[derive(Default)]
pub(super) struct Marks {
    starts: BTreeSet<usize>,
    ends: BTreeSet<usize>,
    /// Theo thứ tự mép đầu, kèm mép cuối xa nhất tính từ vùng đầu tiên.
    spans: Vec<(Range<usize>, usize)>,
}

impl Marks {
    pub(super) fn new(spans: impl IntoIterator<Item = Range<usize>>) -> Self {
        let mut spans: Vec<_> = spans
            .into_iter()
            .filter(|span| !span.is_empty())
            .map(|span| (span, 0))
            .collect();
        spans.sort_by_key(|(span, _)| (span.start, span.end));
        let mut farthest = 0;
        for (span, reach) in &mut spans {
            farthest = farthest.max(span.end);
            *reach = farthest;
        }
        Self {
            starts: spans.iter().map(|(span, _)| span.start).collect(),
            ends: spans.iter().map(|(span, _)| span.end).collect(),
            spans,
        }
    }

    /// Một vùng kết thúc và một vùng khác bắt đầu tại đây.
    fn joins(&self, at: usize) -> bool {
        self.starts.contains(&at) && self.ends.contains(&at)
    }

    /// Có vùng chung chữ với khoảng này; khoảng rỗng thì hỏi có nằm hẳn trong vùng nào không.
    fn cut_by(&self, range: &Range<usize>) -> bool {
        let before = self
            .spans
            .partition_point(|(span, _)| span.start < range.end);
        before > 0 && self.spans[before - 1].1 > range.start
    }

    fn holds_whole_span(&self, range: &Range<usize>) -> bool {
        let from = self
            .spans
            .partition_point(|(span, _)| span.start < range.start);
        self.spans[from..]
            .iter()
            .take_while(|(span, _)| span.start < range.end)
            .any(|(span, _)| span.end <= range.end)
    }

    fn within(&self, range: Range<usize>) -> impl Iterator<Item = usize> + '_ {
        let ends = self.ends.range(range.start..=range.end);
        self.starts
            .range(range.start..=range.end)
            .chain(ends)
            .copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Start,
    End,
}

/// Chỗ mới của một mép vùng.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    pub(super) at: usize,
    /// Tìm theo chính đoạn chứa mép; không thì đoạn đó đã mất và mép co về đoạn kế.
    pub(super) is_own: bool,
}

/// Một đoạn cũ, cùng các đoạn dưới đã nối vào nó, và nơi chữ của chúng nằm ở bản mới.
pub(super) struct Flow {
    old: Range<usize>,
    new: Range<usize>,
    /// Đầu đoạn mới chứa chữ đầu tiên còn lại.
    first: usize,
    hunks: Vec<Hunk>,
}

/// Chỗ mới của một khúc chữ phải giữ nguyên (P-G47).
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Trace {
    /// Đoạn chứa khúc không tách cũng không nối: bên gọi tự dò trong đoạn đó.
    SameParagraph,
    At(Range<usize>),
    /// Khúc đã bị sửa, hoặc còn đọc được là ở chỗ khác.
    Unsure,
}

/// Hai bản đã ghép đoạn theo ID.
pub(super) struct Alignment<'a> {
    old: &'a Flat,
    new: &'a Flat,
    marks: Marks,
    /// Đoạn mới của từng đoạn cũ, theo ID.
    pairs: Vec<Option<usize>>,
    taken: Vec<bool>,
    in_order: Vec<bool>,
    flows: HashMap<usize, Flow>,
}

impl<'a> Alignment<'a> {
    pub(super) fn new(old: &'a Flat, new: &'a Flat, marks: Marks) -> Self {
        let mut taken = vec![false; new.len()];
        let pairs: Vec<_> = (0..old.len())
            .map(|index| {
                let id = &old.paragraphs[index].0;
                let to = new
                    .index_of(id)
                    .filter(|_| old.index_of(id) == Some(index))?;
                taken[to] = true;
                Some(to)
            })
            .collect();
        Self {
            in_order: longest_in_order(&pairs),
            old,
            new,
            marks,
            pairs,
            taken,
            flows: HashMap::new(),
        }
    }

    /// Vùng mới của `span`, và vùng có phải bỏ đoạn đầu hay đoạn cuối đã mất không. `None` khi không
    /// còn đoạn nào. `on_compare` chạy trước mỗi lần so một đoạn.
    pub(super) fn follow<E>(
        &mut self,
        span: &Range<usize>,
        on_compare: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<Option<(Range<usize>, bool)>, E> {
        Ok(match self.edges(span, on_compare)? {
            [Some(start), Some(end)] if start.at <= end.at => {
                Some((start.at..end.at, !start.is_own || !end.is_own))
            }
            _ => None,
        })
    }

    /// Chỗ mới của mép đầu và mép cuối, mỗi mép tìm riêng.
    pub(super) fn edges<E>(
        &mut self,
        span: &Range<usize>,
        on_compare: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<[Option<Edge>; 2], E> {
        let first = self.old.paragraph_at(span.start);
        let last = self.old.paragraph_at(span.end);
        let moved = self.moved_together(first, last);

        let mut start = None;
        for index in first..=last {
            let at = span.start.max(self.old.paragraph(index).start);
            if let Some(host) = self.host(index, at, on_compare)?
                && self.is_usable(host, first, moved.as_deref())
            {
                start = Some(Edge {
                    at: self.opening(at, self.position(host, at, Side::Start)),
                    is_own: index == first,
                });
                break;
            }
        }
        let mut end = None;
        for index in (first..=last).rev() {
            let at = span.end.min(self.old.paragraph(index).end);
            if let Some(host) = self.host(index, at, on_compare)?
                && self.is_usable(host, first, moved.as_deref())
            {
                end = Some(Edge {
                    at: self.position(host, at, Side::End),
                    is_own: index == last,
                });
                break;
            }
        }
        Ok([start, end])
    }

    /// Vùng vốn mở trước một chữ thì không mở ở cuối đoạn trên: mép đó sang đầu đoạn kế (P-G63).
    fn opening(&self, from: usize, at: usize) -> usize {
        let opens_text = self.old.chars.get(from).is_some_and(|&c| c != '\n');
        let ends_above = self.new.chars.get(at) == Some(&'\n')
            && self.new.paragraph(self.new.paragraph_at(at)).start < at;
        if opens_text && ends_above { at + 1 } else { at }
    }

    /// Lượt sửa nối đoạn chứa một mép của vùng lên đoạn trên, hoặc xóa một khúc ở mép đó. Hỏi sau
    /// khi đã dời vùng.
    pub(super) fn cuts_edge(&self, span: &Range<usize>) -> bool {
        [(span.start, Side::Start), (span.end, Side::End)]
            .into_iter()
            .any(|(at, side)| {
                let index = self.old.paragraph_at(at);
                self.pairs[index].is_none()
                    || self
                        .flows
                        .get(&index)
                        .is_some_and(|flow| flow.cuts(at, side, self.old, &self.marks))
            })
    }

    /// Dòng chữ nhận đoạn cũ `index` còn giữ ít nhất nửa số chữ của đoạn, tính cả dấu câu vì có đoạn chỉ có
    /// dấu. Đoạn trống không có gì để giữ. Hỏi sau `follow`.
    pub(super) fn keeps_half_of(&self, index: usize) -> bool {
        let paragraph = self.old.paragraph(index);
        let Some(flow) = (0..=index)
            .rev()
            .find(|&at| self.pairs[at].is_some())
            .and_then(|host| self.flows.get(&host))
            .filter(|flow| paragraph.end <= flow.old.end)
        else {
            return false;
        };
        let written = |range: Range<usize>| {
            let text = &self.old.chars[range];
            text.iter().filter(|c| !c.is_whitespace()).count()
        };
        let all = written(paragraph.clone());
        let gone: usize = flow
            .hunks
            .iter()
            .map(|hunk| {
                let start = hunk.old.start.clamp(paragraph.start, paragraph.end);
                written(start..hunk.old.end.clamp(start, paragraph.end))
            })
            .sum();
        all > 0 && (all - gone) * 2 >= all
    }

    /// Khúc chữ `span` của một đoạn nay ở đâu khi đoạn đó bị tách hoặc nối. `on_compare` chạy trước mỗi
    /// lần so một đoạn.
    pub(super) fn trace<E>(
        &mut self,
        span: &Range<usize>,
        on_compare: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<Trace, E> {
        let index = self.old.paragraph_at(span.start);
        let Some(host) = self.host(index, span.end, on_compare)? else {
            return Ok(Trace::Unsure);
        };
        let (Some(flow), Some(to)) = (self.flows.get(&host), self.pairs[host]) else {
            return Ok(Trace::Unsure);
        };
        if flow.old == self.old.paragraph(host) && flow.new == self.new.paragraph(to) {
            return Ok(Trace::SameParagraph);
        }
        Ok(flow
            .trace(span, self.old, self.new)
            .map_or(Trace::Unsure, Trace::At))
    }

    /// Chữ ở `range` của bản mới là chữ thêm vào dòng chữ chứa vị trí cũ `at`. Hỏi sau `trace`.
    pub(super) fn is_added(&self, at: usize, range: &Range<usize>) -> bool {
        let index = self.old.paragraph_at(at);
        (0..=index)
            .rev()
            .find(|&at| self.pairs[at].is_some())
            .and_then(|host| self.flows.get(&host))
            .is_some_and(|flow| {
                flow.hunks
                    .iter()
                    .any(|hunk| hunk.new.start <= range.start && range.end <= hunk.new.end)
            })
    }

    /// Khi mọi đoạn còn lại của vùng cùng bị kéo đi: các đoạn vẫn đúng thứ tự với nhau.
    fn moved_together(&self, first: usize, last: usize) -> Option<Vec<bool>> {
        if self.in_order[first..=last].contains(&true) {
            return None;
        }
        Some(longest_in_order(&self.pairs[first..=last])).filter(|moved| moved.contains(&true))
    }

    /// Một đoạn bị kéo đi chỗ khác không kéo vùng theo, trừ khi cả vùng cùng bị kéo.
    fn is_usable(&self, host: usize, first: usize, moved: Option<&[bool]>) -> bool {
        match moved {
            Some(moved) => host >= first && moved.get(host - first) == Some(&true),
            None => self.in_order[host],
        }
    }

    /// Đoạn cũ còn ở bản mới mà dòng chữ của nó chứa vị trí này.
    fn host<E>(
        &mut self,
        index: usize,
        at: usize,
        on_compare: &mut impl FnMut() -> Result<(), E>,
    ) -> Result<Option<usize>, E> {
        let Some(host) = (0..=index).rev().find(|&at| self.pairs[at].is_some()) else {
            return Ok(None);
        };
        if !self.flows.contains_key(&host) {
            on_compare()?;
            if let Some(flow) = self.flow(host) {
                self.flows.insert(host, flow);
            }
        }
        Ok(self
            .flows
            .get(&host)
            .is_some_and(|flow| at <= flow.old.end)
            .then_some(host))
    }

    fn position(&self, host: usize, at: usize, side: Side) -> usize {
        self.flows.get(&host).map_or(0, |flow| {
            flow.position(at, side, self.old, self.new, &self.marks)
        })
    }

    /// So một đoạn, rồi xét chữ thiếu có sang các đoạn mới ngay dưới (tách), chữ thừa có từ các đoạn
    /// vừa mất ngay dưới (nối) hay không. Một lượt lưu có thể gộp nhiều lần tách và nối, nên xét tới khi
    /// không thêm được đoạn nào.
    fn flow(&self, index: usize) -> Option<Flow> {
        let to = self.pairs[index]?;
        let mut old = self.old.paragraph(index);
        let mut new = self.new.paragraph(to);
        let mut found = self.compare(&old, &new);
        loop {
            let new_end = self.split_end(&old, &new, &found);
            if new_end != new.end {
                new.end = new_end;
                found = self.compare(&old, &new);
            }
            let old_end = self.joined_end(&old, &new, &found);
            if old_end == old.end {
                break;
            }
            old.end = old_end;
            found = self.compare(&old, &new);
        }
        self.settle(&old, &mut found);
        let first = match found.first() {
            Some(hunk) if hunk.old.start == old.start && hunk.old.end < old.end => {
                self.new
                    .paragraph(self.new.paragraph_at(hunk.new.end))
                    .start
            }
            _ => new.start,
        };
        Some(Flow {
            first,
            hunks: found,
            old,
            new,
        })
    }

    /// Mép cuối của đoạn mới dưới cùng nhận chữ từ `old`; không có thì mép cũ. Chỉ nhận khi giải thích
    /// được ít nhất nửa số chữ thiếu.
    fn split_end(&self, old: &Range<usize>, new: &Range<usize>, found: &[Hunk]) -> usize {
        let last = self.new.paragraph_at(new.end);
        let fresh = last
            + self.taken[last + 1..]
                .iter()
                .take_while(|&&used| !used)
                .count();
        if old_text(found) == 0 || fresh == last {
            return new.end;
        }
        let removed = visible(&self.old.chars, found.iter().map(|hunk| &hunk.old));
        let below = self.new.paragraph(last + 1);
        if !removed.is_empty() && removed == visible(&self.new.chars, [&below]) {
            return below.end;
        }
        let kept = self.kept_words(old, found);
        let missing = word_chars(&self.old.chars[old.clone()]) - kept;
        let extra = word_chars(&self.new.chars[new.clone()]).saturating_sub(kept);
        let wide = new.start..self.new.paragraph(fresh).end;
        let split = self.compare(old, &wide);
        let gain = self.kept_words(old, &split).saturating_sub(kept);
        // Chữ thay ngay trong đoạn nhiều hơn chữ tìm lại được thì đoạn dưới là chữ viết mới.
        if missing > 0
            && gain * 2 >= missing
            && gain > extra
            && let Some(last) = self.last_kept_word(old, &wide, &split)
        {
            return new
                .end
                .max(self.new.paragraph(self.new.paragraph_at(last.1)).end);
        }
        new.end
    }

    /// Mép cuối của đoạn dưới cùng có chữ đã nối vào `new`; không có thì mép cũ.
    fn joined_end(&self, old: &Range<usize>, new: &Range<usize>, found: &[Hunk]) -> usize {
        let last = self.old.paragraph_at(old.end);
        let gone = last
            + self.pairs[last + 1..]
                .iter()
                .take_while(|to| to.is_none())
                .count();
        if new_text(found) == 0 || gone == last {
            return old.end;
        }
        let added = visible(&self.new.chars, found.iter().map(|hunk| &hunk.new));
        let below = self.old.paragraph(last + 1);
        if !added.is_empty() && added == visible(&self.old.chars, [&below]) {
            return below.end;
        }
        let kept = self.kept_words(old, found);
        let extra = word_chars(&self.new.chars[new.clone()]).saturating_sub(kept);
        let wide = old.start..self.old.paragraph(gone).end;
        let joined = self.compare(&wide, new);
        let gain = self.kept_words(&wide, &joined).saturating_sub(kept);
        let Some(last) = self.last_kept_word(&wide, new, &joined) else {
            return old.end;
        };
        if extra == 0 || gain * 2 < extra || last.0 <= old.end {
            return old.end;
        }
        let end = self.old.paragraph(self.old.paragraph_at(last.0)).end;
        // Một từ trùng ở giữa đoạn chưa phải là đoạn dưới được nối vào.
        let at_the_end = word_chars(&self.new.chars[last.1..new.end]) == 0;
        if at_the_end
            || gain * 2 >= word_chars(&self.old.chars[old.end..end])
            || self.kept_word_count(&(old.end..end), &joined) > 1
        {
            end
        } else {
            old.end
        }
    }

    fn compare(&self, old: &Range<usize>, new: &Range<usize>) -> Vec<Hunk> {
        let mut found = hunks(&self.old.chars[old.clone()], &self.new.chars[new.clone()]);
        for hunk in &mut found {
            hunk.old = hunk.old.start + old.start..hunk.old.end + old.start;
            hunk.new = hunk.new.start + new.start..hunk.new.end + new.start;
        }
        found
    }

    fn kept_words(&self, old: &Range<usize>, found: &[Hunk]) -> usize {
        word_chars(&self.old.chars[old.clone()])
            - found
                .iter()
                .map(|hunk| word_chars(&self.old.chars[hunk.old.clone()]))
                .sum::<usize>()
    }

    /// Số từ của bản cũ trong `within` còn nguyên.
    fn kept_word_count(&self, within: &Range<usize>, found: &[Hunk]) -> usize {
        words(&self.old.chars, within.clone())
            .iter()
            .filter(|word| {
                !found
                    .iter()
                    .any(|hunk| hunk.old.start < word.end && word.start < hunk.old.end)
            })
            .count()
    }

    /// Vị trí ngay sau chữ cuối cùng còn giữ, ở bản cũ và bản mới. Dấu câu lẻ không tính.
    fn last_kept_word(
        &self,
        old: &Range<usize>,
        new: &Range<usize>,
        found: &[Hunk],
    ) -> Option<(usize, usize)> {
        let mut end = (old.end, new.end);
        for hunk in found.iter().map(Some).rev().chain([None]) {
            let from = hunk.map_or(old.start, |hunk| hunk.old.end);
            let kept = &self.old.chars[from..end.0];
            if let Some(last) = kept.iter().rposition(|c| word_chars(&[*c]) > 0) {
                let after = kept.len() - last - 1;
                return Some((end.0 - after, end.1 - after));
            }
            if let Some(hunk) = hunk {
                end = (hunk.old.start, hunk.new.start);
            }
        }
        None
    }

    /// Chữ lặp cho phép đọc cùng một chỗ thêm hoặc bỏ ở nhiều vị trí. Chọn vị trí khớp mép vùng.
    fn settle(&self, within: &Range<usize>, found: &mut [Hunk]) {
        for index in 0..found.len() {
            let hunk = found[index].clone();
            let (text, moving) = match (hunk.old.is_empty(), hunk.new.is_empty()) {
                (true, false) => (&self.new.chars, &hunk.new),
                (false, true) => (&self.old.chars, &hunk.old),
                _ => continue,
            };
            // Chừa ít nhất một chữ giống trước khúc bên cạnh.
            let room_before = match index.checked_sub(1) {
                Some(previous) => (hunk.old.start - found[previous].old.end).saturating_sub(1),
                None => hunk.old.start - within.start,
            };
            let room_after = match found.get(index + 1) {
                Some(next) => (next.old.start - hunk.old.end).saturating_sub(1),
                None => within.end - hunk.old.end,
            };
            let back = (0..room_before)
                .take_while(|by| text[moving.start - 1 - by] == text[moving.end - 1 - by])
                .count();
            let ahead = (0..room_after)
                .take_while(|by| text[moving.start + by] == text[moving.end + by])
                .count();
            let reach = hunk.old.start - back..hunk.old.start + ahead;
            let start = if hunk.old.is_empty() {
                self.insertion_point(hunk.old.start, reach)
            } else {
                self.deletion_point(&hunk.old, reach)
            };
            let shift = |range: &Range<usize>| {
                range.start + start - hunk.old.start..range.end + start - hunk.old.start
            };
            found[index] = Hunk {
                old: shift(&hunk.old),
                new: shift(&hunk.new),
            };
        }
    }

    fn insertion_point(&self, at: usize, reach: Range<usize>) -> usize {
        if !self.marks.cut_by(&(at..at)) {
            return at;
        }
        self.marks
            .within(reach)
            .min_by_key(|&mark| (!self.marks.joins(mark), mark.abs_diff(at)))
            .unwrap_or(at)
    }

    fn deletion_point(&self, removed: &Range<usize>, reach: Range<usize>) -> usize {
        if reach.is_empty() || !self.marks.cut_by(removed) {
            return removed.start;
        }
        let length = removed.len();
        let at_the_end = self
            .marks
            .within(reach.start + length..reach.end + length)
            .map(|mark| mark - length);
        self.marks
            .within(reach.clone())
            .chain(at_the_end)
            .min_by_key(|&start| {
                let range = start..start + length;
                (
                    self.marks.holds_whole_span(&range),
                    self.marks.cut_by(&range),
                    start.abs_diff(removed.start),
                )
            })
            .unwrap_or(removed.start)
    }
}

impl Flow {
    /// Chỗ mới của khúc `span` khi chữ của nó còn nguyên và phép so chỉ ra đúng một chỗ.
    fn trace(&self, span: &Range<usize>, old: &Flat, new: &Flat) -> Option<Range<usize>> {
        let length = span.len();
        let is_cut = self.hunks.iter().any(|hunk| {
            if hunk.old.is_empty() {
                span.start < hunk.old.start && hunk.old.start < span.end
            } else {
                hunk.old.start < span.end && span.start < hunk.old.end
            }
        });
        if is_cut {
            return None;
        }
        let next = self
            .hunks
            .partition_point(|hunk| hunk.old.end <= span.start);
        let start = match next.checked_sub(1).map(|previous| &self.hunks[previous]) {
            Some(previous) => span.start - previous.old.end + previous.new.end,
            None => span.start - self.old.start + self.new.start,
        };
        let text = &old.chars[span.clone()];
        let is_only_one = || {
            [&old.chars[self.old.clone()], &new.chars[self.new.clone()]]
                .into_iter()
                .all(|chars| {
                    let mut found = chars.windows(length).filter(|window| *window == text);
                    found.nth(1).is_none()
                })
        };
        // Từ đầu đoạn tới hết khúc chưa đổi gì: khúc ở yên, kể cả khi có bản chép ngay sau.
        (next == 0 || self.is_certain(span, next, old, new) || is_only_one())
            .then_some(start..start + length)
    }

    /// Chữ của khúc có ở nhiều chỗ: chỉ chắc khi từ đứng cạnh cũng còn, và không khúc thêm hay bỏ nào
    /// đọc được là đã chạm tới khúc này.
    fn is_certain(&self, span: &Range<usize>, next: usize, old: &Flat, new: &Flat) -> bool {
        // Chỗ xuống đoạn và dấu cách không làm đổi từ đứng cạnh.
        let edits_words = |hunk: &&Hunk| {
            word_chars(&old.chars[hunk.old.clone()]) + word_chars(&new.chars[hunk.new.clone()]) > 0
        };
        let before = self.hunks[..next].iter().rev().find(edits_words);
        let after = self.hunks[next..].iter().find(edits_words);
        if before.is_none() && after.is_none() {
            return true;
        }
        let run = before.map_or(self.old.start, |hunk| hunk.old.end)
            ..after.map_or(self.old.end, |hunk| hunk.old.start);
        let is_inside_word = |at: usize| {
            at > self.old.start
                && at < self.old.end
                && is_word(old.chars[at - 1])
                && is_word(old.chars[at])
        };
        let first = (run.start..span.start)
            .find(|&at| !is_inside_word(at))
            .unwrap_or(span.start);
        let last = (span.end..=run.end)
            .rev()
            .find(|&at| !is_inside_word(at))
            .unwrap_or(span.end);
        let has_neighbour = old.chars[first..span.start]
            .iter()
            .rev()
            .any(|&c| is_word(c))
            || old.chars[span.end..last].iter().any(|&c| is_word(c));
        has_neighbour
            && [before, after]
                .into_iter()
                .flatten()
                .all(|hunk| !self.may_reach(hunk, span, old, new))
    }

    /// Khúc chỉ thêm hay chỉ bỏ từ mà nằm cạnh chữ lặp thì dời đi vài chữ vẫn ra cùng một bản mới. Có cách
    /// đọc nào chạm vào `span` không.
    fn may_reach(&self, hunk: &Hunk, span: &Range<usize>, old: &Flat, new: &Flat) -> bool {
        // Chỗ xuống đoạn vừa thêm nằm chung khúc với chữ bị bỏ thì khúc đó vẫn là khúc bỏ chữ.
        let removed = word_chars(&old.chars[hunk.old.clone()]) > 0;
        let added = word_chars(&new.chars[hunk.new.clone()]) > 0;
        let (text, moving, within) = match (removed, added) {
            (false, true) => (&new.chars, &hunk.new, &self.new),
            (true, false) => (&old.chars, &hunk.old, &self.old),
            _ => return false,
        };
        let back = (within.start..moving.start)
            .rev()
            .zip((within.start..moving.end).rev())
            .take_while(|&(left, right)| text[left] == text[right])
            .count();
        let ahead = (moving.end..within.end)
            .zip(moving.start..)
            .take_while(|&(right, left)| text[right] == text[left])
            .count();
        hunk.old.start.saturating_sub(back) < span.end && span.start < hunk.old.end + ahead
    }

    /// Các khúc sửa liền nhau bỏ từ của chính vùng và chữ bên kia mép. Ở ranh giới hai vùng thì chỉ bỏ
    /// phần đầu của vùng sau cũng tính, vì chữ thêm lại ở đó thuộc vùng trước.
    fn cuts(&self, at: usize, side: Side, old: &Flat, marks: &Marks) -> bool {
        let mut cut: Option<(Range<usize>, bool)> = None;
        for hunk in &self.hunks {
            match &mut cut {
                Some((cut, only_removes)) if cut.end == hunk.old.start => {
                    cut.end = hunk.old.end;
                    *only_removes &= hunk.new.is_empty();
                }
                _ if hunk.old.start > at => break,
                cut => *cut = Some((hunk.old.clone(), hunk.new.is_empty())),
            }
        }
        cut.is_some_and(|(cut, only_removes)| {
            let crosses = cut.start < at && at < cut.end;
            match side {
                Side::Start => {
                    (crosses || (cut.start == at && only_removes && marks.joins(at)))
                        && word_chars(&old.chars[at..cut.end]) > 0
                }
                Side::End => crosses && word_chars(&old.chars[cut.start..at]) > 0,
            }
        })
    }

    /// Vị trí mới của một mép vùng. Mép ở đầu hay cuối đoạn bám mép đoạn; chữ thêm đúng chỗ hai vùng
    /// giáp nhau thuộc vùng trước, tới chỗ xuống đoạn đầu tiên; chữ thêm sát ngoài một vùng đứng riêng
    /// thì không thuộc vùng đó, trừ chữ dính vào từ đầu hay từ cuối của vùng.
    fn position(&self, at: usize, side: Side, old: &Flat, new: &Flat, marks: &Marks) -> usize {
        // Đoạn trống có hai mép trùng nhau: vùng mở ở đó nhận chữ mới, trừ khi vùng trước cũng hết ở đó.
        if at == self.old.end && (side == Side::End || at != self.old.start || marks.joins(at)) {
            return self.new.end;
        }
        if at == self.old.start {
            // Đoạn bị tách ngay ở đầu: vùng mở ở đó theo chữ xuống đoạn dưới, vùng hết ở đó thì ở lại.
            return match side {
                Side::Start => self.first,
                Side::End => self.new.start,
            };
        }
        let next = self.hunks.partition_point(|hunk| hunk.old.end < at);
        if side == Side::End
            && let Some(place) = self.break_before_space(next, at, old, new)
        {
            return place;
        }
        let Some(hunk) = self.hunks.get(next).filter(|hunk| hunk.old.start <= at) else {
            return match next.checked_sub(1).map(|previous| &self.hunks[previous]) {
                Some(previous) => at - previous.old.end + previous.new.end,
                None => at - self.old.start + self.new.start,
            };
        };
        if hunk.old.is_empty() {
            let added = &new.chars[hunk.new.clone()];
            let before_break = added.iter().position(|&c| c == '\n');
            return match side {
                Side::End if marks.joins(at) => {
                    hunk.new.start + before_break.unwrap_or(added.len())
                }
                Side::Start if marks.joins(at) => hunk.new.end,
                Side::End => hunk.new.start + letters_joining(old.chars[at - 1], added.iter()),
                Side::Start => hunk.new.end - letters_joining(old.chars[at], added.iter().rev()),
            };
        }
        if let Some(place) = self.at_new_break(hunk, at, side, old, new, marks) {
            return place;
        }
        // Chỗ xuống đoạn ở cuối khúc thay là ranh giới với vùng sau, không thuộc vùng hết ở đây.
        let last_end = || {
            let breaks = new.chars[hunk.new.clone()]
                .iter()
                .rev()
                .take_while(|&&c| c == '\n' && old.chars[at - 1] != '\n')
                .count();
            hunk.new.end - breaks
        };
        // Chữ thêm sát sau một từ được sửa: dấu câu dính vào từ đó, còn ở ranh giới thì thuộc vùng trước.
        if at == hunk.old.end
            && let Some(typed) = self.hunks.get(next + 1)
            && typed.old == (at..at)
        {
            let added = &new.chars[typed.new.clone()];
            let joins = marks.joins(at);
            let stays = added
                .iter()
                .take_while(|&&c| c != '\n' && (joins || !c.is_whitespace()))
                .count();
            return match side {
                Side::End => typed.new.start + stays,
                Side::Start => typed.new.end,
            };
        }
        if at == hunk.old.end {
            return match side {
                Side::Start => hunk.new.end,
                Side::End => last_end(),
            };
        }
        if at == hunk.old.start {
            // Hai đoạn vừa nối: chữ gõ tại chỗ nối thuộc vùng trước như khi hai vùng cùng đoạn.
            let only_break = old.chars[hunk.old.clone()] == ['\n'];
            let joins = marks.ends.contains(&at)
                && (marks.starts.contains(&at) || marks.starts.contains(&(at + 1)));
            return if only_break && joins {
                hunk.new.end
            } else {
                hunk.new.start
            };
        }
        let after_another = marks.ends.range(hunk.old.start + 1..=at).next().is_some();
        match side {
            Side::End => last_end(),
            Side::Start if after_another => hunk.new.end,
            Side::Start => hunk.new.start,
        }
    }

    /// Khúc thay có thêm chỗ xuống đoạn: mép vùng ở chỗ xuống đoạn đó. Đoạn chen giữa không thuộc vùng nào.
    /// `None` khi chỗ xuống đoạn nằm trong chữ của chính vùng, hoặc khúc cũ đã có chỗ xuống đoạn.
    fn at_new_break(
        &self,
        hunk: &Hunk,
        at: usize,
        side: Side,
        old: &Flat,
        new: &Flat,
        marks: &Marks,
    ) -> Option<usize> {
        let removed = &old.chars[hunk.old.clone()];
        let added = &new.chars[hunk.new.clone()];
        let first = added.iter().position(|&c| c == '\n')?;
        let last = added.iter().rposition(|&c| c == '\n')?;
        if removed.contains(&'\n') {
            return None;
        }
        let joins = marks.joins(at);
        let rewritten = word_chars(removed) > 0;
        match side {
            // Từ cuối của vùng đứng riêng được viết lại thành nhiều đoạn thì cả phần viết lại thuộc vùng.
            Side::End if at == hunk.old.end && rewritten && !joins => None,
            Side::End if at == hunk.old.start && !joins => None,
            Side::End => Some(hunk.new.start + first),
            Side::Start if at == hunk.old.end && !(rewritten && joins) => None,
            Side::Start => Some(hunk.new.start + last + 1),
        }
    }

    /// Đoạn mới viết ngay trước dấu cách ở cuối vùng: vùng dừng ở chỗ xuống đoạn, kể cả khi đoạn đó mới
    /// chỉ có gạch đầu dòng (P-G63). Chỉ xuống đoạn mà chưa viết gì thì dấu cách vẫn thuộc vùng.
    fn break_before_space(&self, next: usize, at: usize, old: &Flat, new: &Flat) -> Option<usize> {
        let hunk = &self.hunks[next.checked_sub(1)?];
        let only_space = old.chars[hunk.old.end..at]
            .iter()
            .all(|c| c.is_whitespace());
        if !only_space || word_chars(&old.chars[hunk.old.clone()]) > 0 {
            return None;
        }
        let added = &new.chars[hunk.new.clone()];
        let first = added.iter().position(|&c| c == '\n')?;
        let is_written = added[first..].iter().any(|c| !c.is_whitespace());
        is_written.then_some(hunk.new.start + first)
    }
}

/// Số chữ thêm dính liền với chữ cái `edge` ở mép vùng, tính từ mép ra. Cả khúc thêm là một mảnh của từ
/// thì vẫn dính.
fn letters_joining<'c>(edge: char, added: impl Iterator<Item = &'c char>) -> usize {
    if !is_word(edge) {
        return 0;
    }
    added.take_while(|&&c| is_word(c)).count()
}

fn old_text(found: &[Hunk]) -> usize {
    found.iter().map(|hunk| hunk.old.len()).sum()
}

fn new_text(found: &[Hunk]) -> usize {
    found.iter().map(|hunk| hunk.new.len()).sum()
}

/// Chữ nhìn thấy trong các khoảng, bỏ khoảng trắng: tách hay nối đoạn có thể nuốt dấu cách.
fn visible<'r>(chars: &[char], ranges: impl IntoIterator<Item = &'r Range<usize>>) -> Vec<char> {
    ranges
        .into_iter()
        .flat_map(|range| &chars[range.clone()])
        .copied()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// Dãy dài nhất gồm các đoạn vẫn theo thứ tự cũ, để đoạn bị kéo đi không kéo theo đoạn khác.
fn longest_in_order(pairs: &[Option<usize>]) -> Vec<bool> {
    let mut tails: Vec<(usize, usize)> = Vec::new();
    let mut previous = vec![None; pairs.len()];
    for (index, to) in pairs.iter().enumerate() {
        let Some(to) = *to else { continue };
        let length = tails.partition_point(|&(tail, _)| tail < to);
        previous[index] = length.checked_sub(1).map(|at| tails[at].1);
        match tails.get_mut(length) {
            Some(tail) => *tail = (to, index),
            None => tails.push((to, index)),
        }
    }
    let mut in_order = vec![false; pairs.len()];
    let mut at = tails.last().map(|&(_, index)| index);
    while let Some(index) = at {
        in_order[index] = true;
        at = previous[index];
    }
    in_order
}

#[cfg(test)]
mod tests;
