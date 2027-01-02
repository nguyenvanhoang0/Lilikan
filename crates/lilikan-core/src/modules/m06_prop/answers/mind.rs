//! Điều một người đang giữ: nhiều đáp án, nhiều «không phải» cùng lúc (P-G54). Hàm thuần.
use super::*;

/// Lời hay điều thấy mà một lượt đưa ra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Claim {
    Answer(SpokenAnswer),
    /// Chứng kiến, Bằng chứng thấy đủ mọi đáp án cuối, đổi sự thật thì đổi theo.
    Truth,
    /// Chỉ thấy các đáp án tác giả đã chọn, dù nay có còn là đáp án cuối hay không.
    Seen(Vec<Uuid>),
}

impl Claim {
    pub fn spoken(&self) -> Option<SpokenAnswer> {
        match self {
            Self::Answer(answer) => Some(*answer),
            Self::Truth | Self::Seen(_) => None,
        }
    }
}

/// Lời đúng hay sai so với đáp án cuối, trống khi chưa có đáp án cuối.
pub(super) fn correct(a: SpokenAnswer, truth: &Truth) -> Option<bool> {
    (!truth.is_empty()).then(|| truth.contains(&a.answer_id) != a.negated)
}

impl Belief {
    /// Giữ chắc «là X».
    fn affirms(&self) -> bool {
        !self.answer.negated && !self.doubts()
    }
    fn doubts(&self) -> bool {
        self.level == Level::Doubt
    }
    /// Điều sau thay điều trước (Bất biến 2): cùng một đáp án thì chỉ giữ một điều; khác đáp án thì
    /// «là X» chỉ trái với «là Y», «nghi Y» khi mệnh đề có tối đa một đáp án cuối.
    fn replaces(&self, old: &Self, single: bool) -> bool {
        self.answer.answer_id == old.answer.answer_id
            || single
                && (self.affirms() && (old.affirms() || old.doubts())
                    || old.affirms() && self.doubts())
    }
}

/// Mọi điều một người đang giữ, theo thứ tự nhận được. Trống là chưa rõ.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Mind {
    /// Giữ trọn sự thật, tận mắt. `beliefs` chỉ còn điều không trái với sự thật đó.
    whole: bool,
    beliefs: Vec<Belief>,
}

/// Tối đa một đáp án cuối: các đáp án loại trừ nhau.
fn is_single(truth: &Truth) -> bool {
    truth.len() <= 1
}

impl Mind {
    pub const EMPTY: Self = Self {
        whole: false,
        beliefs: Vec::new(),
    };

    pub fn is_empty(&self) -> bool {
        !self.whole && self.beliefs.is_empty()
    }

    /// Tin cứng khóa cả người, chỉ Chứng kiến, Bằng chứng, Lật vỏ phá được (R13).
    pub fn is_locked(&self) -> bool {
        self.beliefs.iter().any(|b| b.level == Level::Hard)
    }

    /// Đáp án cuối như các điều riêng, xếp theo ID để kết quả ổn định.
    fn seen(ids: impl IntoIterator<Item = Uuid>) -> Vec<Belief> {
        let ids: BTreeSet<_> = ids.into_iter().collect();
        ids.into_iter()
            .map(|answer_id| Belief {
                answer: SpokenAnswer {
                    answer_id,
                    negated: false,
                },
                level: Level::Know,
                basis: Basis::Witness,
            })
            .collect()
    }

    /// Nhận các điều mới của một lượt. Các điều trong cùng lượt không thay nhau.
    pub fn take(&mut self, new: Vec<Belief>, truth: &Truth) {
        let single = is_single(truth);
        // Sự thật giữ trọn mà bị chạm tới thì tách thành từng đáp án, phần không trái ở lại.
        if self.whole
            && (truth.is_empty()
                || new.iter().any(|b| {
                    truth.contains(&b.answer.answer_id)
                        || single && (!b.answer.negated || b.doubts())
                }))
        {
            self.whole = false;
            self.beliefs.splice(0..0, Self::seen(truth.iter().copied()));
        }
        self.beliefs
            .retain(|old| !new.iter().any(|b| b.replaces(old, single)));
        if new.iter().any(|b| b.level == Level::Know) {
            self.unlock();
        }
        self.beliefs.extend(new);
    }

    /// Thấy đủ sự thật: mọi điều khác được thay, trừ người đã loại đúng.
    fn take_whole(&mut self, truth: &Truth) {
        self.whole = true;
        self.beliefs
            .retain(|b| b.answer.negated && !b.doubts() && !truth.contains(&b.answer.answer_id));
        self.unlock();
    }

    /// Nhận điều tận mắt thấy hay nhận ra, ở mức biết.
    pub fn witness(&mut self, claim: &Claim, truth: &Truth) {
        match claim {
            Claim::Truth => self.take_whole(truth),
            Claim::Seen(ids) => self.take(Self::seen(ids.iter().copied()), truth),
            Claim::Answer(answer) => self.take(
                vec![Belief {
                    answer: *answer,
                    level: Level::Know,
                    basis: Basis::Witness,
                }],
                truth,
            ),
        }
    }

    fn unlock(&mut self) {
        for b in &mut self.beliefs {
            if b.level == Level::Hard {
                b.level = Level::Believe;
            }
        }
    }

    /// Lời này không thêm gì: đã giữ đúng điều đó, và nó không trái với điều khác đang giữ.
    pub fn settles(&self, a: SpokenAnswer, truth: &Truth) -> bool {
        if self.whole && (truth.is_empty() || !a.negated && truth.contains(&a.answer_id)) {
            return !truth.is_empty();
        }
        let told = Belief {
            answer: a,
            level: Level::Believe,
            basis: Basis::Heard,
        };
        self.beliefs.iter().any(|b| b.answer == a)
            && !self
                .beliefs
                .iter()
                .any(|b| b.answer.answer_id != a.answer_id && told.replaces(b, is_single(truth)))
    }

    /// Các điều hiện ra bảng. Mệnh đề có tối đa một đáp án cuối mà người đó đã giữ một đáp án thì
    /// những người đã loại không nói thêm gì, nên ô đúng như trước P-G54 (Bất biến 1).
    pub fn visible(&self, truth: &Truth) -> Vec<Belief> {
        let answered = self.whole || self.beliefs.iter().any(Belief::affirms);
        self.beliefs
            .iter()
            .filter(|b| !(is_single(truth) && answered) || b.affirms())
            .copied()
            .collect()
    }

    /// Giữ từ hai điều trong đó có «không phải» hoặc «nghi», ngoại lệ của Bất biến 1.
    #[cfg(test)]
    pub fn holds_many(&self, truth: &Truth) -> bool {
        self.visible(truth).len() > 1
    }

    /// Nội dung để biết điều giữ có đổi, không kể mức và căn cứ.
    pub fn contents(&self, truth: &Truth) -> (bool, BTreeSet<(Uuid, bool)>) {
        let visible = self.visible(truth);
        (
            self.whole,
            visible
                .iter()
                .map(|b| (b.answer.answer_id, b.answer.negated))
                .collect(),
        )
    }

    /// Xếp loại lời nói so với tin thật ngay trước lượt (P-M67 Bất biến 9, P-G54 Bất biến 4).
    pub fn classify(&self, a: SpokenAnswer, truth: &Truth) -> StatementKind {
        use StatementKind::*;
        let right = correct(a, truth);
        if self.whole && right.is_none() {
            return Unclassified;
        }
        let mut held = self.beliefs.clone();
        if self.whole {
            held.extend(Self::seen(truth.iter().copied()));
        }
        let same = held.iter().any(|b| b.answer == a);
        let opposite = held
            .iter()
            .any(|b| b.answer.answer_id == a.answer_id && b.answer.negated != a.negated);
        let names_other = held
            .iter()
            .any(|b| !b.answer.negated && b.answer.answer_id != a.answer_id);
        let sure = held.iter().any(|b| b.answer == a && !b.doubts());
        let (contrary, agrees) = if a.negated {
            // Chỉ suy từ «là Y» ra «không phải X». Chiều ngược lại vẫn là đoán.
            (opposite, same || names_other)
        } else {
            // Nghi hai người mà quả quyết một người là trái với điều nghi kia (ca 12d).
            let wavers = is_single(truth) && !sure;
            (opposite || names_other && (!same || wavers), same)
        };
        match (contrary, agrees, right) {
            (true, _, Some(true)) => LuckyLie,
            (true, ..) => Lie,
            (_, true, Some(false)) => Mistaken,
            (_, true, _) => Honest,
            (.., Some(true)) => GuessRight,
            (.., Some(false)) => GuessWrong,
            (.., None) => Unfounded,
        }
    }

    /// Đang giữ chắc một điều đúng. Nghi thì chưa đủ (P-M67 Bất biến 10).
    pub fn knows(&self, truth: &Truth) -> bool {
        if self.whole {
            return !truth.is_empty();
        }
        let visible = self.visible(truth);
        let deciding = Group::of(&visible);
        deciding != Group::Doubted
            && visible
                .iter()
                .any(|b| deciding.includes(b) && correct(b.answer, truth) == Some(true))
    }

    /// Ô của bảng từ điều đang giữ. `mask` là điều đang giả vờ.
    pub fn cell(&self, mask: Option<SpokenAnswer>, truth: &Truth) -> Cell {
        let beliefs = self.visible(truth);
        let group = Group::of(&beliefs);
        let rated: Vec<_> = beliefs.iter().filter(|b| group.includes(b)).collect();
        let is_right = |b: &Belief| correct(b.answer, truth) == Some(true);
        let named: Vec<_> = beliefs
            .iter()
            .filter(|b| b.affirms() && is_right(b))
            .collect();
        let sound = named.iter().filter(|b| b.basis != Basis::HeardLie).count();
        let (known, sound) = if self.whole {
            (truth.len(), truth.len())
        } else {
            (named.len(), sound)
        };
        let score = Score {
            known,
            sound,
            total: truth.len(),
            astray: beliefs.iter().any(|b| b.affirms() && !is_right(b)),
        };
        // Một ô chỉ có một mức và một căn cứ: của điều đúng nhận sau cùng, không có thì điều sau cùng.
        let main = rated
            .iter()
            .rfind(|b| is_right(b))
            .filter(|_| group != Group::Doubted)
            .or(rated.last())
            .copied();
        let held = match main {
            _ if self.whole => Held::Truth,
            Some(b) => Held::Answer(b.answer),
            None => Held::Unknown,
        };
        let pretends = mask.is_some_and(|mask| {
            self.contents(truth) != (false, [(mask.answer_id, mask.negated)].into())
        });
        Cell {
            verdict: self.verdict(&rated, group, score, truth),
            held,
            level: if self.whole {
                Some(Level::Know)
            } else {
                main.map(|b| b.level)
            },
            basis: if self.whole {
                Some(Basis::Witness)
            } else {
                main.map(|b| b.basis)
            },
            shown: mask.map_or(held, Held::Answer),
            pretends,
            score,
            beliefs,
        }
    }

    /// Nhãn theo P-M67 Bất biến 11, mở cho nhiều điều. `rated` là nhóm quyết định nhãn.
    fn verdict(&self, rated: &[&Belief], group: Group, score: Score, truth: &Truth) -> Verdict {
        use Verdict::*;
        if self.is_empty() {
            return Unknown;
        }
        if group == Group::Doubted && !self.whole {
            let mut rights = rated.iter().map(|b| correct(b.answer, truth));
            let first = rights.next().flatten();
            // Nghi hai người, một đúng một sai thì chưa xác định (ca 12b).
            return Doubt(first.filter(|_| rights.all(|right| right == first)));
        }
        if score.total == 0 {
            return Undetermined;
        }
        if self.whole {
            return if score.astray { Partial } else { Known };
        }
        let mut right = rated
            .iter()
            .filter(|b| correct(b.answer, truth) == Some(true))
            .peekable();
        if right.peek().is_none() {
            return if rated.iter().any(|b| b.level == Level::Hard) {
                HardWrong
            } else {
                Wrong
            };
        }
        if right.all(|b| b.basis == Basis::HeardLie) {
            RightForWrongReason
        } else if score.is_complete() {
            Known
        } else {
            Partial
        }
    }
}

/// Nhóm điều quyết định nhãn của ô: giữ đáp án, rồi nghi, rồi chỉ loại người (ca 12e).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
    Affirmed,
    Doubted,
    Excluded,
}

impl Group {
    fn of(beliefs: &[Belief]) -> Self {
        if beliefs.iter().any(Belief::affirms) {
            Self::Affirmed
        } else if beliefs.iter().any(Belief::doubts) {
            Self::Doubted
        } else {
            Self::Excluded
        }
    }
    fn includes(self, b: &Belief) -> bool {
        match self {
            Self::Affirmed => b.affirms(),
            Self::Doubted => b.doubts(),
            Self::Excluded => true,
        }
    }
}
