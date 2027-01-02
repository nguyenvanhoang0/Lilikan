//! Tính lại bảng câu trả lời theo P-M67 trong ảnh chụp của bên gọi. Một người giữ nhiều điều cùng
//! lúc theo P-G54, xem [`mind`].
use super::*;

/// Điều đại diện của một ô. Sự thật theo toàn bộ đáp án cuối hiện hành.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    Unknown,
    Answer(SpokenAnswer),
    Truth,
}
/// Mức tin, để trống nếu chưa giữ điều gì.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Know,
    Believe,
    Doubt,
    Hard,
}
/// Nguồn của tin thật, độc lập với điều thể hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Witness,
    Heard,
    HeardLie,
    SelfReported,
}
/// Nhãn ô theo thứ tự ưu tiên ở Bất biến 11. Nghi kèm kết quả đối chiếu nếu có.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Unaware,
    Unknown,
    Doubt(Option<bool>),
    Undetermined,
    RightForWrongReason,
    /// Chỉ biết ai không phải, hoặc mới biết một số trong nhiều đáp án cuối, kể cả khi còn tin sai
    /// thêm một người.
    Partial,
    Known,
    HardWrong,
    Wrong,
}
/// Loại lời nói, xét trước khi cập nhật người nói.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementKind {
    GuessRight,
    GuessWrong,
    Unfounded,
    Honest,
    Mistaken,
    LuckyLie,
    Lie,
    Unclassified,
}
/// Chủ ý của lời có ngụ ý sai.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Implied {
    Deceptive,
    Unintentional,
}
/// Một điều đang giữ, có mức và căn cứ riêng.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Belief {
    pub answer: SpokenAnswer,
    pub level: Level,
    pub basis: Basis,
}
/// Số đáp án cuối mà một người đang giữ chắc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    /// Số đáp án cuối đã biết. Chỉ biết ai không phải thì là 0.
    pub known: usize,
    /// Phần của `known` không đến từ lời dối.
    pub sound: usize,
    /// Số đáp án cuối của mệnh đề.
    pub total: usize,
    /// Còn tin thêm một người không phải đáp án cuối.
    pub astray: bool,
}
/// Trạng thái một người sau bước kể, tách tin thật và điều thể hiện.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub verdict: Verdict,
    /// Điều đại diện khi người đó giữ nhiều điều, xem `beliefs`.
    pub held: Held,
    pub level: Option<Level>,
    pub basis: Option<Basis>,
    pub shown: Held,
    /// Điều thể hiện khác điều tin.
    pub pretends: bool,
    pub score: Score,
    /// Mọi điều đang giữ, theo thứ tự nhận. Khi `held` là sự thật thì chỉ gồm điều giữ thêm.
    pub beliefs: Vec<Belief>,
}
/// Mỗi người nói có nhãn riêng, kể cả khi có nhiều người nói cùng lượt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Statement {
    pub speaker: TurnSubject,
    pub kind: StatementKind,
    pub implied: Option<Implied>,
}
/// Một lượt gốc, hoặc bước cuối không có ID gom các ngụ ý còn lại.
#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub turn_id: Option<Uuid>,
    pub statements: Vec<Statement>,
    pub cells: Vec<Cell>,
}
/// Các cột theo thứ tự người tham gia, người xuất hiện thêm, rồi Độc giả.
#[derive(Debug, PartialEq, Eq)]
pub struct AnswerTable {
    pub people: Vec<TurnSubject>,
    pub steps: Vec<Step>,
}

mod load;
mod mind;
#[cfg(test)]
mod single_final;
use mind::{Claim, Mind, correct};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Đọc trong cùng giao dịch, kể cả khi mệnh đề đang lưu trữ.
/// Trả `notfound.object` nếu không có mệnh đề trong ngữ cảnh.
/// Lượt sau chỗ đóng của mệnh đề nguồn hoặc của mệnh đề đang đọc không tính (P-M91).
/// Không lưu kết quả, không đi tiếp qua tầng ngụ ý thứ hai.
pub fn answer_table<'a>(
    tx: &Transaction<'a>,
    timeline: &impl timeline::TimelineProvider<Transaction<'a>>,
    ctx: ContextId,
    proposition: Uuid,
) -> Result<AnswerTable, AppError> {
    turn_read::start_of(tx, ctx, proposition)?;
    let map = closings::ClosingMap::load(tx, timeline, ctx)?;
    let limits = map.limits(tx, ctx)?;
    Ok(board(tx, ctx, proposition, &map.order, &limits)?.table)
}

/// Vị trí cuối còn được tính của từng mệnh đề đã đóng (P-M91 Bất biến 6).
pub(super) type Limits = HashMap<Uuid, turn_read::Position>;

/// Bảng đã cắt theo chỗ đóng, kèm phần mà P-M91 cần để gợi ý và báo trạng thái.
pub(super) struct Board {
    pub table: AnswerTable,
    /// Ô của từng cột sau lượt cuối, có cả khi chưa có lượt nào.
    pub standing: Vec<Cell>,
    pub truth: HashSet<Uuid>,
    /// Lượt của chính mệnh đề đứng sau chỗ đóng, theo thứ tự kể.
    pub late: Vec<Uuid>,
}

/// Đọc và chạy lượt một lần. Bên gọi đưa thứ tự kể và chỗ cắt của mọi mệnh đề.
pub(super) fn board(
    tx: &Transaction,
    ctx: ContextId,
    proposition: Uuid,
    order: &turn_read::NarrativeOrder,
    limits: &Limits,
) -> Result<Board, AppError> {
    let inputs = load::read(tx, order, limits, ctx, proposition)?;
    let (table, standing) = replay(&inputs.main, &inputs.others, inputs.people);
    Ok(Board {
        table,
        standing,
        truth: inputs.main.truth,
        late: inputs.late,
    })
}

type Truth = HashSet<Uuid>;
#[derive(Default)]
struct Script {
    truth: Truth,
    events: Vec<Event>,
}
struct Event {
    id: Uuid,
    /// Mệnh đề sở hữu lượt, khác mệnh đề của bảng khi là lượt ngụ ý.
    source: Uuid,
    position: Option<turn_read::Position>,
    sort: i64,
    incoming: bool,
    kind: TurnKind,
    spoken: Claim,
    from: Vec<TurnSubject>,
    to: Vec<Recipient>,
}

impl Event {
    /// Lời sai so với đáp án cuối. Chứng kiến, Bằng chứng không phải lời nói.
    fn is_false(&self, truth: &Truth) -> bool {
        self.spoken.spoken().and_then(|a| correct(a, truth)) == Some(false)
    }
}

impl Score {
    /// Biết đủ mọi đáp án cuối và không tin thêm ai.
    pub(super) fn is_complete(self) -> bool {
        self.total > 0 && self.known == self.total && !self.astray
    }
}

/// Một người giữa hai lượt: điều giữ trong lòng, và điều đang giả vờ nếu có.
#[derive(Default)]
struct Person {
    mind: Mind,
    mask: Option<SpokenAnswer>,
    /// Ô của lượt trước, bỏ khi một trong hai phần trên đổi. Đa số lượt không đổi đa số người.
    cell: Option<Cell>,
}

impl Person {
    /// Điều giữ đổi thì thể hiện đổi theo, tới lượt Giả vờ kế tiếp (P-M67 Bất biến 7).
    fn learn(&mut self, answer: SpokenAnswer, level: Level, basis: Basis, truth: &Truth) {
        let before = self.mind.contents(truth);
        let belief = Belief {
            answer,
            level,
            basis,
        };
        self.mind.take(vec![belief], truth);
        self.cell = None;
        if self.mind.contents(truth) != before {
            self.mask = None;
        }
    }
    fn receive(&mut self, e: &Event, r: &Recipient, basis: Basis, truth: &Truth) {
        use TurnKind::*;
        if matches!(e.kind, Witness | Evidence | Unmask) {
            self.mind.witness(&e.spoken, truth);
            self.mask = None;
            self.cell = None;
            return;
        }
        let Some(told) = e.spoken.spoken() else {
            return;
        };
        if self.mind.is_locked() {
            return;
        }
        if e.kind == Propaganda && r.reaction.is_none() && r.subject != TurnSubject::Reader {
            self.learn(told, Level::Hard, basis, truth);
            return;
        }
        match r.reaction.unwrap_or(Reaction::Believe) {
            Reaction::Believe if !self.mind.settles(told, truth) => {
                self.learn(told, Level::Believe, basis, truth)
            }
            Reaction::Doubt => self.learn(told, Level::Doubt, basis, truth),
            _ => {}
        }
    }
}

type State = BTreeMap<TurnSubject, Person>;
type Intent = BTreeMap<(Uuid, TurnSubject), bool>;

/// Cùng một luật cho hai bước. Bước đầu chỉ giữ tin thật, không cần căn cứ để xét chủ ý.
fn apply(e: &Event, truth: &Truth, state: &mut State, labels: Option<&Intent>) -> Vec<Statement> {
    use TurnKind::*;
    let mut statements = Vec::new();
    let mut basis = if e.kind == Reveal {
        Basis::Witness
    } else if e.incoming && e.is_false(truth) {
        Basis::HeardLie
    } else {
        Basis::Heard
    };
    if !e.incoming {
        for &speaker in &e.from {
            let person = state.entry(speaker).or_default();
            let Some(said) = e.spoken.spoken() else {
                continue;
            };
            match e.kind {
                Pretend => {
                    person.mask = Some(said);
                    person.cell = None;
                }
                Say | Rebut | Propaganda => {
                    if let Some(labels) = labels {
                        let kind = person.mind.classify(said, truth);
                        if matches!(
                            kind,
                            StatementKind::Lie
                                | StatementKind::LuckyLie
                                | StatementKind::GuessRight
                        ) {
                            basis = Basis::HeardLie
                        }
                        let implied = labels.get(&(e.id, speaker)).map(|&knows| {
                            if knows && !e.is_false(truth) {
                                Implied::Deceptive
                            } else {
                                Implied::Unintentional
                            }
                        });
                        statements.push(Statement {
                            speaker,
                            kind,
                            implied,
                        });
                    }
                    if person.mind.is_empty() {
                        person.learn(said, Level::Believe, Basis::SelfReported, truth);
                    }
                }
                _ => {}
            }
        }
    }
    if e.kind != Pretend {
        for r in &e.to {
            state
                .entry(r.subject)
                .or_default()
                .receive(e, r, basis, truth);
        }
    }
    statements
}

fn replay(
    main: &Script,
    others: &HashMap<Uuid, Script>,
    mut people: Vec<TurnSubject>,
) -> (AnswerTable, Vec<Cell>) {
    // Lượt ngụ ý vào P mang cùng ID với lời gốc ở Q. Đọc ngay trước khi áp dụng
    // lượt đó để lời sau không thể thay đổi chủ ý của lời trước, kể cả vòng Q ↔ P.
    let mut labels = Intent::new();
    for script in others.values() {
        let mut state = State::new();
        for e in &script.events {
            if e.incoming && e.is_false(&script.truth) {
                for &who in &e.from {
                    let knows = state.get(&who).is_some_and(|x| x.mind.knows(&script.truth));
                    labels.insert((e.id, who), knows);
                }
            }
            apply(e, &script.truth, &mut state, None);
        }
    }
    let mut state: State = people
        .iter()
        .copied()
        .chain([TurnSubject::Reader])
        .map(|s| (s, Person::default()))
        .collect();
    let mut seen: BTreeSet<_> = state.keys().copied().collect();
    for e in &main.events {
        if !e.incoming {
            people.extend(e.from.iter().copied().filter(|s| seen.insert(*s)));
        }
        if e.kind != TurnKind::Pretend {
            people.extend(e.to.iter().map(|r| r.subject).filter(|s| seen.insert(*s)));
        }
    }
    people.push(TurnSubject::Reader);
    let unaware = Cell {
        verdict: Verdict::Unaware,
        ..Mind::EMPTY.cell(None, &main.truth)
    };
    let snapshot = |state: &mut State| -> Vec<Cell> {
        people
            .iter()
            .map(|who| {
                let Some(Person { mind, mask, cell }) = state.get_mut(who) else {
                    return unaware.clone();
                };
                cell.get_or_insert_with(|| mind.cell(*mask, &main.truth))
                    .clone()
            })
            .collect()
    };
    let mut steps = vec![];
    for (i, e) in main.events.iter().enumerate() {
        let statements = apply(e, &main.truth, &mut state, Some(&labels));
        if e.incoming && i + 1 < main.events.len() {
            continue;
        }
        let cells = snapshot(&mut state);
        steps.push(Step {
            turn_id: (!e.incoming).then_some(e.id),
            statements,
            cells,
        });
    }
    let standing = snapshot(&mut state);
    (AnswerTable { people, steps }, standing)
}
