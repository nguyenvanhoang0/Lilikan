//! Tính lại bảng câu trả lời theo P-M67 trong ảnh chụp của bên gọi.
use super::*;

/// Điều đang giữ. Sự thật theo toàn bộ đáp án cuối hiện hành.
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
/// Trạng thái một người sau bước kể, tách tin thật và điều thể hiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub verdict: Verdict,
    pub held: Held,
    pub level: Option<Level>,
    pub basis: Option<Basis>,
    pub shown: Held,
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
    spoken: Held,
    from: Vec<TurnSubject>,
    to: Vec<Recipient>,
}

impl Held {
    fn correct(self, truth: &Truth) -> Option<bool> {
        if truth.is_empty() {
            return None;
        }
        match self {
            Self::Unknown => None,
            Self::Truth => Some(true),
            Self::Answer(a) => Some(truth.contains(&a.answer_id) != a.negated),
        }
    }
    fn consistent(self, spoken: Self, truth: &Truth) -> bool {
        match (self, spoken) {
            (Self::Truth, _) => spoken.correct(truth) == Some(true),
            // Chỉ suy từ Y ra «không phải X». Chiều ngược lại vẫn là đoán.
            (Self::Answer(h), Self::Answer(s)) => {
                h == s
                    || (!h.negated && s.negated && h.answer_id != s.answer_id && truth.len() <= 1)
            }
            _ => false,
        }
    }
    fn classify(self, spoken: Self, truth: &Truth) -> StatementKind {
        use StatementKind::*;
        let right = spoken.correct(truth);
        if self == Self::Truth && right.is_none() {
            return Unclassified;
        }
        let guess = matches!((self,spoken),(Self::Answer(h),Self::Answer(s)) if h.negated && h.answer_id!=s.answer_id);
        if self == Self::Unknown || guess {
            match right {
                Some(true) => GuessRight,
                Some(false) => GuessWrong,
                None => Unfounded,
            }
        } else if self.consistent(spoken, truth) {
            if right == Some(false) {
                Mistaken
            } else {
                Honest
            }
        } else if right == Some(true) {
            LuckyLie
        } else {
            Lie
        }
    }
}

impl Cell {
    const EMPTY: Self = Self {
        verdict: Verdict::Unknown,
        held: Held::Unknown,
        level: None,
        basis: None,
        shown: Held::Unknown,
    };
    fn update(&mut self, held: Held, level: Level, basis: Basis) {
        if self.held != held || level == Level::Know {
            self.shown = held;
        }
        self.held = held;
        self.level = Some(level);
        self.basis = Some(basis);
    }
    fn snapshot(mut self, truth: &Truth) -> Self {
        use Verdict::*;
        self.verdict = match (self.held, self.level, self.held.correct(truth)) {
            (Held::Unknown, _, _) => Unknown,
            (_, Some(Level::Doubt), right) => Doubt(right),
            (_, _, None) => Undetermined,
            (_, _, Some(true)) if self.basis == Some(Basis::HeardLie) => RightForWrongReason,
            (Held::Answer(a), _, Some(true)) if a.negated => Partial,
            (_, _, Some(true)) => Known,
            (_, Some(Level::Hard), _) => HardWrong,
            _ => Wrong,
        };
        self
    }
    fn receive(&mut self, e: &Event, r: &Recipient, basis: Basis, truth: &Truth) {
        use TurnKind::*;
        if matches!(e.kind, Witness | Evidence | Unmask) {
            self.update(e.spoken, Level::Know, Basis::Witness);
            return;
        }
        if self.level == Some(Level::Hard) {
            return;
        }
        if e.kind == Propaganda && r.reaction.is_none() && r.subject != TurnSubject::Reader {
            self.update(e.spoken, Level::Hard, basis);
            return;
        }
        match r.reaction.unwrap_or(Reaction::Believe) {
            Reaction::Believe if !self.held.consistent(e.spoken, truth) => {
                self.update(e.spoken, Level::Believe, basis)
            }
            Reaction::Doubt => self.update(e.spoken, Level::Doubt, basis),
            _ => {}
        }
    }
}

type State = BTreeMap<TurnSubject, Cell>;
type Intent = BTreeMap<(Uuid, TurnSubject), bool>;

/// Cùng một luật cho hai bước. Bước đầu chỉ giữ tin thật, không cần căn cứ để xét chủ ý.
fn apply(e: &Event, truth: &Truth, state: &mut State, labels: Option<&Intent>) -> Vec<Statement> {
    use TurnKind::*;
    let mut statements = Vec::new();
    let mut basis = if e.kind == Reveal {
        Basis::Witness
    } else if e.incoming && e.spoken.correct(truth) == Some(false) {
        Basis::HeardLie
    } else {
        Basis::Heard
    };
    if !e.incoming {
        for &speaker in &e.from {
            let cell = state.entry(speaker).or_insert(Cell::EMPTY);
            match e.kind {
                Pretend => cell.shown = e.spoken,
                Say | Rebut | Propaganda => {
                    if let Some(labels) = labels {
                        let kind = cell.held.classify(e.spoken, truth);
                        if matches!(
                            kind,
                            StatementKind::Lie
                                | StatementKind::LuckyLie
                                | StatementKind::GuessRight
                        ) {
                            basis = Basis::HeardLie
                        }
                        let implied = labels.get(&(e.id, speaker)).map(|&knows| {
                            if knows && e.spoken.correct(truth) != Some(false) {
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
                    if cell.held == Held::Unknown {
                        cell.update(e.spoken, Level::Believe, Basis::SelfReported);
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
                .or_insert(Cell::EMPTY)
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
            if e.incoming && e.spoken.correct(&script.truth) == Some(false) {
                for &who in &e.from {
                    let knows = state.get(&who).is_some_and(|x| {
                        x.level != Some(Level::Doubt) && x.held.correct(&script.truth) == Some(true)
                    });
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
        .map(|s| (s, Cell::EMPTY))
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
    let snapshot = |state: &State| -> Vec<Cell> {
        people
            .iter()
            .map(|who| {
                state.get(who).map_or(
                    Cell {
                        verdict: Verdict::Unaware,
                        ..Cell::EMPTY
                    },
                    |x| x.snapshot(&main.truth),
                )
            })
            .collect()
    };
    let mut steps = vec![];
    for (i, e) in main.events.iter().enumerate() {
        let statements = apply(e, &main.truth, &mut state, Some(&labels));
        if e.incoming && i + 1 < main.events.len() {
            continue;
        }
        let cells = snapshot(&state);
        steps.push(Step {
            turn_id: (!e.incoming).then_some(e.id),
            statements,
            cells,
        });
    }
    let standing = snapshot(&state);
    (AnswerTable { people, steps }, standing)
}
