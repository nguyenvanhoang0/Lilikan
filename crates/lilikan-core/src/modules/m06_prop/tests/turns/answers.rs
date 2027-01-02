//! Nghiệm thu P-M67 trên kho thật, dùng lại truyện của P-M41.
use super::*;
use StatementKind::*;
use TurnKind::*;
use TurnSubject::Reader;
use Verdict::*;

struct Case {
    s: Story,
    p: Uuid,
    d: Uuid,
    m: Uuid,
    t: Uuid,
    lan: Uuid,
    worker: Uuid,
    old: Uuid,
    mom: Uuid,
    minh: Uuid,
    dung: Uuid,
}
fn answer(id: Uuid) -> Held {
    Held::Answer(SpokenAnswer {
        answer_id: id,
        negated: false,
    })
}
fn negative(id: Uuid) -> Held {
    Held::Answer(SpokenAnswer {
        answer_id: id,
        negated: true,
    })
}
impl Case {
    fn new() -> Self {
        let s = Story::new();
        let p = s.proposition("Ai?", None, &["Dũng", "Minh", "Thợ"]);
        let c = Self {
            p,
            d: s.answer(p, "Dũng"),
            m: s.answer(p, "Minh"),
            t: s.answer(p, "Thợ"),
            lan: s.profile("Lan"),
            worker: s.profile("Thợ"),
            old: s.profile("Ông"),
            mom: s.profile("Mẹ"),
            minh: s.profile("Minh"),
            dung: s.profile("Dũng"),
            s,
        };
        c.mark(c.t, true);
        c
    }
    fn mark(&self, id: Uuid, value: bool) {
        set_final(&self.s.vault, self.s.context, self.p, id, value).unwrap()
    }
    fn read(&self, p: Uuid) -> AnswerTable {
        self.s
            .vault
            .write(DbFile::Workspace, |tx| {
                answer_table(tx, &self.s, self.s.context, p)
            })
            .unwrap()
    }
    fn table(&self) -> AnswerTable {
        self.read(self.p)
    }
    fn speech(&self, from: Uuid, to: Uuid, held: Held) -> TurnContent {
        let Held::Answer(a) = held else {
            unreachable!()
        };
        TurnContent {
            answer: Some(a),
            ..self.s.say(self.p, from, to).in_scene(None)
        }
    }
    fn add(&self, mut r: TurnContent) -> Uuid {
        if let NarrativePlace::Chapter(chapter) = r.place {
            r = r.in_scene(Some(self.s.scene(Some(chapter))));
        }
        self.s.create(self.p, &r).unwrap()
    }
    fn tell(&self, from: Uuid, to: Uuid, h: Held) {
        self.add(self.speech(from, to, h));
    }
    fn story(&self) -> Uuid {
        self.add(TurnContent {
            to: [
                person(self.dung),
                person(self.lan),
                person(self.minh),
                person(self.worker),
                Reader,
            ]
            .map(silent)
            .to_vec(),
            ..self.s.witness(Reader).in_scene(None)
        });
        let id = self.add(self.speech(self.worker, self.old, answer(self.d)));
        self.add(TurnContent {
            kind: Rebut,
            from: vec![person(self.lan), person(self.minh)],
            to: vec![hears(self.old, Reaction::Disbelieve)],
            ..self.speech(self.lan, self.old, negative(self.d))
        });
        self.tell(self.dung, self.mom, negative(self.d));
        self.add(TurnContent {
            to: vec![hears(self.old, Reaction::Disbelieve)],
            ..self.speech(self.minh, self.old, answer(self.m))
        });
        self.add(TurnContent {
            kind: Pretend,
            to: vec![silent(person(self.minh)), silent(person(self.lan))],
            ..self.speech(self.old, self.minh, answer(self.m))
        });
        id
    }
    fn hard(&self) {
        self.add(TurnContent {
            kind: Propaganda,
            to: vec![silent(person(self.lan)), silent(Reader)],
            ..self.speech(self.worker, self.lan, answer(self.d))
        });
        self.add(TurnContent {
            kind: Rebut,
            to: vec![
                hears(self.lan, Reaction::Believe),
                Recipient {
                    subject: Reader,
                    reaction: Some(Reaction::Believe),
                },
            ],
            ..self.speech(self.minh, self.lan, answer(self.t))
        });
    }
    fn imply(&self, p: Uuid, q: Uuid, target: Uuid) -> Uuid {
        let yes = self.s.answer(q, "Dũng");
        set_final(&self.s.vault, self.s.context, q, yes, true).unwrap();
        self.s
            .create(
                q,
                &TurnContent {
                    implication: Some(Implication {
                        proposition_id: p,
                        answer_id: target,
                    }),
                    ..self.s.say(q, self.worker, self.old)
                },
            )
            .unwrap()
    }
    fn ball(&self) -> Uuid {
        let q = self.s.proposition("Bóng?", None, &["Dũng", "Không"]);
        self.s
            .create(q, &self.s.witness(person(self.worker)))
            .unwrap();
        self.imply(self.p, q, self.d);
        q
    }
}
impl AnswerTable {
    fn at(&self, i: usize, who: TurnSubject) -> crate::modules::m06_prop::Cell {
        let j = self
            .people
            .iter()
            .position(|&p| p == who)
            .expect("missing person");
        self.steps[i].cells[j].clone()
    }
    fn last(&self, id: Uuid) -> crate::modules::m06_prop::Cell {
        self.at(self.steps.len() - 1, person(id))
    }
    fn label(&self, i: usize) -> Statement {
        self.steps[i].statements[0]
    }
}

mod cases;
mod closings;
mod edges;
mod many;
mod shared_place;
mod standing;
