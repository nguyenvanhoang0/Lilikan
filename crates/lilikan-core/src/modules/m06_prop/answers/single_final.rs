//! Bất biến 1 của P-G54: có tối đa một đáp án cuối thì bảng đúng như luật P-M67 cũ, trừ người đang
//! giữ nhiều điều. So từng ô với bản chép của luật cũ trên kịch bản sinh ngẫu nhiên có hạt giống.
use super::*;

/// Một người theo luật cũ: đúng một điều, một mức, một căn cứ.
#[derive(Clone, Copy)]
struct Old {
    held: Held,
    level: Option<Level>,
    basis: Option<Basis>,
    shown: Held,
}

fn right(held: Held, truth: &Truth) -> Option<bool> {
    if truth.is_empty() {
        return None;
    }
    match held {
        Held::Unknown => None,
        Held::Truth => Some(true),
        Held::Answer(a) => Some(truth.contains(&a.answer_id) != a.negated),
    }
}

fn consistent(held: Held, spoken: Held, truth: &Truth) -> bool {
    match (held, spoken) {
        (Held::Truth, _) => right(spoken, truth) == Some(true),
        (Held::Answer(h), Held::Answer(s)) => {
            h == s || (!h.negated && s.negated && h.answer_id != s.answer_id)
        }
        _ => false,
    }
}

fn classify(held: Held, spoken: Held, truth: &Truth) -> StatementKind {
    use StatementKind::*;
    let told = right(spoken, truth);
    if held == Held::Truth && told.is_none() {
        return Unclassified;
    }
    let guess = matches!((held, spoken), (Held::Answer(h), Held::Answer(s))
        if h.negated && h.answer_id != s.answer_id);
    if held == Held::Unknown || guess {
        match told {
            Some(true) => GuessRight,
            Some(false) => GuessWrong,
            None => Unfounded,
        }
    } else if consistent(held, spoken, truth) {
        if told == Some(false) {
            Mistaken
        } else {
            Honest
        }
    } else if told == Some(true) {
        LuckyLie
    } else {
        Lie
    }
}

impl Old {
    const NEW: Self = Self {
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
    fn verdict(&self, truth: &Truth) -> Verdict {
        use Verdict::*;
        match (self.held, self.level, right(self.held, truth)) {
            (Held::Unknown, _, _) => Unknown,
            (_, Some(Level::Doubt), right) => Doubt(right),
            (_, _, None) => Undetermined,
            (_, _, Some(true)) if self.basis == Some(Basis::HeardLie) => RightForWrongReason,
            (Held::Answer(a), _, Some(true)) if a.negated => Partial,
            (_, _, Some(true)) => Known,
            (_, Some(Level::Hard), _) => HardWrong,
            _ => Wrong,
        }
    }
    fn receive(&mut self, e: &Event, r: &Recipient, basis: Basis, truth: &Truth) {
        use TurnKind::*;
        let spoken = held_of(&e.spoken);
        if matches!(e.kind, Witness | Evidence | Unmask) {
            self.update(spoken, Level::Know, Basis::Witness);
        } else if self.level == Some(Level::Hard) {
        } else if e.kind == Propaganda && r.reaction.is_none() && r.subject != TurnSubject::Reader {
            self.update(spoken, Level::Hard, basis);
        } else {
            match r.reaction.unwrap_or(Reaction::Believe) {
                Reaction::Believe if !consistent(self.held, spoken, truth) => {
                    self.update(spoken, Level::Believe, basis)
                }
                Reaction::Doubt => self.update(spoken, Level::Doubt, basis),
                _ => {}
            }
        }
    }
}

fn held_of(claim: &Claim) -> Held {
    claim.spoken().map_or(Held::Truth, Held::Answer)
}

/// Dãy giả ngẫu nhiên lặp lại được.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from((self.0 >> 33) % sides as u64).unwrap()
    }
}

const KINDS: [TurnKind; 10] = [
    TurnKind::Witness,
    TurnKind::Say,
    TurnKind::Say,
    TurnKind::Say,
    TurnKind::Rebut,
    TurnKind::Reveal,
    TurnKind::Pretend,
    TurnKind::Evidence,
    TurnKind::Propaganda,
    TurnKind::Unmask,
];

fn event(dice: &mut Dice, people: &[TurnSubject], answers: &[Uuid]) -> Event {
    let kind = KINDS[dice.roll(KINDS.len())];
    let rules = kind.rules();
    let spoken = if rules.answer {
        Claim::Answer(SpokenAnswer {
            answer_id: answers[dice.roll(answers.len())],
            negated: dice.roll(3) == 0,
        })
    } else {
        Claim::Truth
    };
    let reaction = match kind {
        TurnKind::Say | TurnKind::Rebut | TurnKind::Reveal => {
            Some(Reaction::ALL[[0, 0, 1, 2][dice.roll(4)]])
        }
        TurnKind::Propaganda if dice.roll(2) == 0 => Some(Reaction::Believe),
        _ => None,
    };
    Event {
        id: Uuid::new_v4(),
        source: Uuid::nil(),
        position: None,
        sort: 0,
        incoming: false,
        kind,
        spoken,
        from: if rules.from {
            vec![people[dice.roll(people.len())]]
        } else {
            vec![]
        },
        to: vec![Recipient {
            subject: people[dice.roll(people.len())],
            reaction,
        }],
    }
}

/// Người đang giữ một đáp án mà được dạy «không phải» người khác. Luật cũ bỏ đáp án đang biết, Bất
/// biến 2 của P-G54 giữ lại, nên đây là chỗ khác có chủ đích.
fn drops_an_answer(e: &Event, held: Held) -> bool {
    let taught = e.kind == TurnKind::Unmask
        || e.kind == TurnKind::Propaganda && e.to.iter().any(|r| r.reaction.is_none());
    taught
        && match (held, e.spoken.spoken()) {
            (Held::Answer(h), Some(s)) => s.negated && !h.negated && h.answer_id != s.answer_id,
            (Held::Truth, Some(s)) => s.negated,
            _ => false,
        }
}

#[test]
fn one_final_answer_reads_as_before() {
    let mut compared = 0_usize;
    let mut labels = 0_usize;
    for seed in 0..6_000_u64 {
        let mut dice = Dice(seed);
        let answers: Vec<_> = (0..4).map(|_| Uuid::new_v4()).collect();
        let truth: Truth = answers.iter().copied().take(dice.roll(4).min(1)).collect();
        let mut people: Vec<_> = (0..3)
            .map(|_| TurnSubject::Profile(Uuid::new_v4()))
            .collect();
        people.push(TurnSubject::Reader);
        let mut state = State::new();
        let mut old = BTreeMap::<TurnSubject, Old>::new();
        // Người từng giữ nhiều điều, và người nghe lời của họ, không còn so được.
        let mut skipped = BTreeSet::new();
        for turn in 0..12 {
            let e = event(&mut dice, &people, &answers);
            let (from, to) = (e.from.first().copied(), e.to[0]);
            let held = old.get(&to.subject).map_or(Held::Unknown, |x| x.held);
            if drops_an_answer(&e, held) {
                skipped.insert(to.subject);
            }
            if from.is_some_and(|who| skipped.contains(&who)) && e.kind != TurnKind::Reveal {
                skipped.insert(to.subject);
            }
            let said = apply(&e, &truth, &mut state, Some(&Intent::new()));
            let mut basis = if e.kind == TurnKind::Reveal {
                Basis::Witness
            } else {
                Basis::Heard
            };
            if let Some(who) = from {
                let spoken = held_of(&e.spoken);
                let person = old.entry(who).or_insert(Old::NEW);
                if e.kind == TurnKind::Pretend {
                    person.shown = spoken;
                } else if e.kind != TurnKind::Reveal {
                    let kind = classify(person.held, spoken, &truth);
                    if !skipped.contains(&who) {
                        assert_eq!(said[0].kind, kind, "seed {seed} turn {turn}");
                        labels += 1;
                    }
                    if matches!(
                        kind,
                        StatementKind::Lie | StatementKind::LuckyLie | StatementKind::GuessRight
                    ) {
                        basis = Basis::HeardLie;
                    }
                    if person.held == Held::Unknown {
                        person.update(spoken, Level::Believe, Basis::SelfReported);
                    }
                }
            }
            if e.kind != TurnKind::Pretend {
                old.entry(to.subject)
                    .or_insert(Old::NEW)
                    .receive(&e, &to, basis, &truth);
            }
            for (who, old) in &old {
                let new = &state[who];
                if new.mind.holds_many(&truth) {
                    skipped.insert(*who);
                }
                if skipped.contains(who) {
                    continue;
                }
                let cell = new.mind.cell(new.mask, &truth);
                assert_eq!(
                    (cell.verdict, cell.held, cell.level, cell.basis, cell.shown),
                    (
                        old.verdict(&truth),
                        old.held,
                        old.level,
                        old.basis,
                        old.shown
                    ),
                    "seed {seed} turn {turn}"
                );
                assert_eq!(cell.pretends, old.shown != old.held);
                assert!(cell.beliefs.len() <= 1);
                compared += 1;
            }
        }
    }
    eprintln!("compared {compared} cells, {labels} statements");
    assert!(compared > 50_000 && labels > 10_000);
}
