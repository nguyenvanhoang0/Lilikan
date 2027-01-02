//! Nghiệm thu P-M41 trên kho thật với hai cổng đọc giả.
use super::super::*;
use super::{TempDir, feature, place};
use crate::foundation::n1_vault::storage::open_with_workspace_migrations_through;
use crate::foundation::n2_library::*;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};
use timeline::*;
use wiki::*;

/// Truyện A có Chương 20, 21, 22 và các cảnh 20.1, 20.2, 20.3, 22.2.
struct Story {
    vault: Vault,
    dir: TempDir,
    story: StoryId,
    context: ContextId,
    chapters: [ChapterId; 3],
    s20_1: Uuid,
    s20_2: Uuid,
    s20_3: Uuid,
    s22_2: Uuid,
    /// Vị trí hiện hành của cảnh theo thứ tự kể.
    placed: RefCell<Vec<(Uuid, Option<ChapterId>)>>,
    cut: RefCell<Vec<Uuid>>,
    timeline_off: RefCell<bool>,
    /// Mã lỗi thật mà `narrative_units` trả, khác với Timeline tắt.
    units_error: Cell<Option<&'static str>>,
    units_calls: Cell<usize>,
    titles: RefCell<HashMap<Uuid, String>>,
    merged: RefCell<HashMap<Uuid, Uuid>>,
}

impl WikiProvider<Transaction<'_>> for Story {
    fn resolve(&self, _: &Transaction, r: ResolveRequest) -> Result<Uuid, AppError> {
        Ok(*self.merged.borrow().get(&r.id).unwrap_or(&r.id))
    }
    fn profile_get(
        &self,
        _: &Transaction,
        r: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        let titles = self.titles.borrow();
        let (found, missing): (Vec<_>, Vec<_>) =
            r.ids.into_iter().partition(|id| titles.contains_key(id));
        Ok(ProfileGetResult {
            profiles: found
                .into_iter()
                .map(|id| ProfileCard {
                    id,
                    title: titles[&id].clone(),
                    summary: None,
                    types: vec![],
                    names: vec![],
                    lifecycle: Lifecycle::Active,
                    gender: None,
                    redirected_from: None,
                })
                .collect(),
            missing,
        })
    }
    fn find_by_name(
        &self,
        _: &Transaction,
        _: FindByNameRequest,
    ) -> Result<Vec<NameMatch>, AppError> {
        unreachable!()
    }
    fn profiles_list(
        &self,
        _: &Transaction,
        _: ProfilesListRequest,
    ) -> Result<ProfilePage, AppError> {
        unreachable!()
    }
    fn linked_profiles(
        &self,
        _: &Transaction,
        _: LinkedProfilesRequest,
    ) -> Result<Vec<LinkedProfile>, AppError> {
        unreachable!()
    }
    fn idea_adoptions(
        &self,
        _: &Transaction,
        _: IdeaAdoptionsRequest,
    ) -> Result<Vec<IdeaAdoption>, AppError> {
        unreachable!()
    }
    fn attribute_definitions(
        &self,
        _: &Transaction,
        _: AttributeDefinitionsRequest,
    ) -> Result<AttributeDefinitionsResult, AppError> {
        unreachable!()
    }
    fn many_value_codes(
        &self,
        _: &Transaction,
        _: ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        unreachable!()
    }
    fn base_values(
        &self,
        _: &Transaction,
        _: BaseValuesRequest,
    ) -> Result<Vec<BaseValue>, AppError> {
        unreachable!()
    }
}

impl TimelineProvider<Transaction<'_>> for Story {
    // Như M4: trả cả cảnh đã cut và đã Lưu trữ.
    fn scene_get(&self, _: &Transaction, r: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        self.require_timeline()?;
        assert_eq!(r.context_id, self.context);
        let known = self.placed.borrow();
        let (found, missing): (Vec<_>, Vec<_>) = r
            .ids
            .into_iter()
            .partition(|id| known.iter().any(|(scene, _)| scene == id));
        Ok(SceneGetResult {
            scenes: found
                .into_iter()
                .map(|id| Scene {
                    id,
                    title: "scene".into(),
                    summary: None,
                    planning: if self.cut.borrow().contains(&id) {
                        ScenePlanning::Cut
                    } else {
                        ScenePlanning::Written
                    },
                    type_code: None,
                    lane_id: None,
                })
                .collect(),
            missing,
        })
    }
    // Như M4: bỏ cảnh cut, Chương không cảnh là một đơn vị, cảnh chưa có vị trí ở cuối.
    fn narrative_units(
        &self,
        _: &Transaction,
        r: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        self.units_calls.set(self.units_calls.get() + 1);
        self.require_timeline()?;
        if let Some(code) = self.units_error.get() {
            return Err(AppError::new(code));
        }
        assert_eq!(r.context_id, self.context);
        assert!(r.from_chapter_id.is_none() && r.to_chapter_id.is_none());
        let cut = self.cut.borrow();
        let placed = self.placed.borrow();
        let scenes = |chapter: Option<ChapterId>| {
            placed
                .iter()
                .filter(|(scene, at)| *at == chapter && !cut.contains(scene))
                .map(|(scene, _)| (chapter, Some(*scene)))
                .collect::<Vec<_>>()
        };
        let mut places = Vec::new();
        for chapter in self.chapters {
            let inside = scenes(Some(chapter));
            if inside.is_empty() {
                places.push((Some(chapter), None));
            }
            places.extend(inside);
        }
        places.extend(scenes(None));
        Ok(places
            .into_iter()
            .zip(1u64..)
            .map(|((chapter_id, scene_id), index)| NarrativeUnit {
                index: index.try_into().unwrap(),
                kind: if scene_id.is_some() {
                    NarrativeUnitKind::Scene
                } else {
                    NarrativeUnitKind::Chapter
                },
                chapter_id,
                scene_id,
            })
            .collect())
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        unreachable!()
    }
}

fn person(id: Uuid) -> TurnSubject {
    TurnSubject::Profile(id)
}
fn hears(id: Uuid, reaction: Reaction) -> Recipient {
    Recipient {
        subject: person(id),
        reaction: Some(reaction),
    }
}
fn silent(subject: TurnSubject) -> Recipient {
    Recipient {
        subject,
        reaction: None,
    }
}
fn rejects<T: std::fmt::Debug>(result: Result<T, AppError>, field: &str) {
    let e = result.unwrap_err();
    assert_eq!(e.code, "input.invalid", "{e:?}");
    assert_eq!(e.fields.unwrap()[0].field, field);
}
fn object(vault: &Vault, kind: &str, scope: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, kind, Some(scope), 1)
        })
        .unwrap();
    id
}

impl Story {
    fn new() -> Self {
        let dir = TempDir::new();
        let vault = Vault::open(&dir.0).unwrap();
        Self::in_vault(dir, vault)
    }
    fn in_vault(dir: TempDir, vault: Vault) -> Self {
        let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let context = lib_story_get(&vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        for key in ["wiki.prof", "wiki.prop"] {
            feature(&vault, story, key, true)
        }
        let chapters = ["20", "21", "22"].map(|title| {
            let id = lib_chapter_create(
                &vault,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id: story,
                    context_id: Some(context),
                    volume_id: None,
                },
                1,
            )
            .unwrap()
            .chapter_id;
            // Chương trống không tên được dùng lại ở lần tạo sau.
            vault
                .write(DbFile::Workspace, |tx| {
                    tx.execute(
                        "UPDATE chapters SET title=?2 WHERE chapter_id=?1",
                        params![id.to_bytes(), title],
                    )?;
                    Ok(())
                })
                .unwrap();
            id
        });
        let [s20_1, s20_2, s20_3, s22_2] = [(); 4].map(|()| object(&vault, "tl_scene", story.0));
        Self {
            placed: RefCell::new(vec![
                (s20_1, Some(chapters[0])),
                (s20_2, Some(chapters[0])),
                (s20_3, Some(chapters[0])),
                (s22_2, Some(chapters[2])),
            ]),
            cut: RefCell::default(),
            timeline_off: RefCell::new(false),
            units_error: Cell::default(),
            units_calls: Cell::default(),
            titles: RefCell::default(),
            merged: RefCell::default(),
            vault,
            dir,
            story,
            context,
            chapters,
            s20_1,
            s20_2,
            s20_3,
            s22_2,
        }
    }
    fn require_timeline(&self) -> Result<(), AppError> {
        if *self.timeline_off.borrow() {
            return Err(AppError::new("contract.provider_off"));
        }
        Ok(())
    }
    fn profile(&self, title: &str) -> Uuid {
        let id = object(&self.vault, "wiki_profile", self.story.0);
        self.titles.borrow_mut().insert(id, title.into());
        id
    }
    fn proposition(&self, question: &str, scene: Option<Uuid>, answers: &[&str]) -> Uuid {
        create_proposition(
            &self.vault,
            self,
            self,
            &CreateProposition {
                op_id: OpId::new(),
                context_id: self.context,
                question: question.into(),
                note: String::new(),
                answers: answers.iter().map(|text| (*text).into()).collect(),
                participants: vec![],
                start: place(Some(self.chapters[0]), scene),
            },
            2,
        )
        .unwrap()
    }
    /// Ghi thẳng theo cột có từ migration 0001, vì lệnh hiện hành cần lược đồ hiện hành.
    fn old_proposition(&self, question: &str, scene: Option<Uuid>, answers: &[&str]) -> Uuid {
        let id = object(&self.vault, "prop_proposition", self.story.0);
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO prop_propositions(context_id, proposition_id, question,
                         start_chapter_id, start_scene_id, start_scene_kind, created_utc_ms)
                     VALUES(?1, ?2, ?3, ?4, ?5, ?6, 2)",
                    params![
                        self.context.to_bytes(),
                        id.as_bytes(),
                        question,
                        self.chapters[0].to_bytes(),
                        scene.map(Uuid::into_bytes),
                        scene.map(|_| "tl_scene")
                    ],
                )?;
                for text in answers {
                    insert_answer(tx, self.context, id, Uuid::new_v4(), text, 2)?;
                }
                Ok(())
            })
            .unwrap();
        id
    }
    /// Như [`Self::evidence`] ở cảnh 22.2, ghi thẳng theo cột có từ migration 0002.
    fn old_evidence(&self, proposition: Uuid, sort: i64, to: Uuid) -> Uuid {
        let id = Uuid::new_v4();
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT INTO prop_turns(turn_id, context_id, proposition_id, turn_kind,
                         chapter_id, scene_id, scene_kind, sort)
                     VALUES(?1, ?2, ?3, 'evidence', ?4, ?5, 'tl_scene', ?6)",
                    params![
                        id.as_bytes(),
                        self.context.to_bytes(),
                        proposition.as_bytes(),
                        self.chapters[2].to_bytes(),
                        self.s22_2.as_bytes(),
                        sort
                    ],
                )?;
                tx.execute(
                    "INSERT INTO prop_turn_people(turn_id, subject_id, subject_kind, role_code)
                     VALUES(?1, ?2, 'wiki_profile', 'to')",
                    params![id.as_bytes(), to.as_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        id
    }
    /// Mệnh đề của Mục tiêu, bắt đầu ở cảnh 20.1.
    fn pot(&self) -> Uuid {
        self.proposition("Ai làm vỡ chậu cây?", Some(self.s20_1), &["Dũng", "Mèo"])
    }
    fn get(&self, proposition: Uuid) -> Result<Proposition, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            get_proposition(tx, self, self.context, proposition)
        })
    }
    fn list(&self, filter: Filter) -> Result<Vec<Proposition>, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            list_propositions(tx, self, self.context, filter)
        })
    }
    fn answer(&self, proposition: Uuid, text: &str) -> Uuid {
        self.get(proposition)
            .unwrap()
            .answers
            .iter()
            .find(|a| a.text == text)
            .unwrap()
            .id
    }
    fn witness(&self, to: TurnSubject) -> TurnContent {
        TurnContent {
            kind: TurnKind::Witness,
            sort: None,
            from: vec![],
            to: vec![silent(to)],
            answer: None,
            implication: None,
            quote: String::new(),
            place: place(Some(self.chapters[0]), Some(self.s20_1)),
        }
    }
    /// Thêm một cảnh ở cuối danh sách của Chương, hoặc cảnh chưa có vị trí.
    fn scene(&self, chapter: Option<ChapterId>) -> Uuid {
        let id = object(&self.vault, "tl_scene", self.story.0);
        self.placed.borrow_mut().push((id, chapter));
        id
    }
    /// «Nói» ở cảnh 20.3, một người nghe Tin.
    fn say(&self, proposition: Uuid, from: Uuid, to: Uuid) -> TurnContent {
        TurnContent {
            kind: TurnKind::Say,
            from: vec![person(from)],
            to: vec![hears(to, Reaction::Believe)],
            answer: Some(SpokenAnswer {
                answer_id: self.answer(proposition, "Dũng"),
                negated: false,
            }),
            ..self.witness(TurnSubject::Reader).in_scene(Some(self.s20_3))
        }
    }
    fn evidence(&self, to: TurnSubject) -> TurnContent {
        TurnContent {
            kind: TurnKind::Evidence,
            ..self
                .witness(to)
                .in_chapter(self.chapters[2])
                .in_scene(Some(self.s22_2))
        }
    }
    fn create(&self, proposition: Uuid, r: &TurnContent) -> Result<Uuid, AppError> {
        self.create_as(OpId::new(), proposition, r)
    }
    fn create_as(&self, op: OpId, proposition: Uuid, r: &TurnContent) -> Result<Uuid, AppError> {
        create_turn(&self.vault, self, self, self.context, proposition, op, r)
    }
    fn update(&self, proposition: Uuid, turn: Uuid, r: &TurnContent) -> Result<(), AppError> {
        update_turn(
            &self.vault,
            self,
            self,
            self.context,
            proposition,
            turn,
            r,
            10,
        )
    }
    fn hide(&self, proposition: Uuid, turn: Uuid, hidden: bool) -> Result<(), AppError> {
        set_turn_hidden(&self.vault, self.context, proposition, turn, hidden, 10)
    }
    fn turns(&self, proposition: Uuid) -> Vec<Turn> {
        self.vault
            .write(DbFile::Workspace, |tx| {
                list_turns(tx, self, self.context, proposition)
            })
            .unwrap()
    }
    fn ids(&self, proposition: Uuid) -> Vec<Uuid> {
        self.turns(proposition).iter().map(|turn| turn.id).collect()
    }
    fn turn(&self, proposition: Uuid, id: Uuid) -> Turn {
        self.turns(proposition)
            .into_iter()
            .find(|turn| turn.id == id)
            .unwrap()
    }
    /// Từ chối thì không để lại hàng nào ở hai bảng của lượt.
    fn refuses(&self, proposition: Uuid, r: &TurnContent, field: &str) {
        let before = self.rows();
        rejects(self.create(proposition, r), field);
        assert_eq!(self.rows(), before);
    }
    /// Ảnh chụp mọi hàng lượt và người, để chứng minh thao tác không ghi.
    fn rows(&self) -> Vec<String> {
        self.vault
            .read(DbFile::Workspace, |c| {
                let mut rows = Vec::new();
                for sql in [
                    "SELECT * FROM prop_turns ORDER BY turn_id",
                    "SELECT * FROM prop_turn_people ORDER BY turn_id, role_code, subject_id",
                ] {
                    let mut stmt = c.prepare(sql)?;
                    let width = stmt.column_count();
                    let found = stmt.query_map([], |r| {
                        (0..width)
                            .map(|i| Ok(format!("{:?}", r.get_ref(i)?)))
                            .collect::<rusqlite::Result<Vec<_>>>()
                    })?;
                    for row in found {
                        rows.push(row?.join("|"));
                    }
                }
                Ok(rows)
            })
            .unwrap()
    }
    fn set_archived(&self, id: Uuid, archived: bool) {
        let op = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: id,
            reason: None,
            now: 5,
        };
        self.vault
            .write(DbFile::Workspace, |tx| {
                if archived {
                    archive::archive(tx, &op, &[])
                } else {
                    archive::restore(tx, &op, |_, _| Ok(()))
                }
            })
            .unwrap();
    }
    fn move_scene(&self, scene: Uuid, chapter: Option<ChapterId>) {
        for (id, at) in self.placed.borrow_mut().iter_mut() {
            if *id == scene {
                *at = chapter;
            }
        }
    }
}

// Nghiệm thu P-M41 ca 1.
#[test]
fn three_turns_read_in_narrative_order() {
    let f = Story::new();
    let pot = f.pot();
    let lie = f.proposition("Dũng có nói dối không?", None, &["Có", "Không"]);
    let [worker, lan, minh, elder] = ["Anh thợ", "Lan", "Minh", "Ông lão"].map(|n| f.profile(n));
    // Tạo ngược thứ tự kể để thứ tự đọc không trùng thứ tự tạo.
    let evidence = f.create(pot, &f.evidence(person(elder))).unwrap();
    let say = f
        .create(
            pot,
            &TurnContent {
                to: vec![hears(lan, Reaction::Believe), hears(minh, Reaction::Doubt)],
                implication: Some(Implication {
                    proposition_id: lie,
                    answer_id: f.answer(lie, "Có"),
                }),
                ..f.say(pot, worker, lan)
            },
        )
        .unwrap();
    let witness = f.create(pot, &f.witness(person(worker))).unwrap();
    assert_eq!(f.ids(pot), [witness, say, evidence]);

    let first = f.turn(pot, witness);
    assert_eq!(first.kind, TurnKind::Witness);
    assert_eq!(
        (first.from, first.to),
        (vec![], vec![silent(person(worker))])
    );
    assert_eq!((first.answer, first.implication), (None, None));

    let second = f.turn(pot, say);
    assert_eq!(second.kind, TurnKind::Say);
    assert_eq!(second.scene, Some(f.s20_3));
    assert_eq!(second.from, [person(worker)]);
    assert_eq!(second.to.len(), 2);
    assert!(second.to.contains(&hears(lan, Reaction::Believe)));
    assert!(second.to.contains(&hears(minh, Reaction::Doubt)));
    assert_eq!(second.answer.unwrap().text, "Dũng");
    let (implied, answer) = second.implication.unwrap();
    assert_eq!((implied, answer.text.as_str()), (lie, "Có"));

    let third = f.turn(pot, evidence);
    assert_eq!(third.kind, TurnKind::Evidence);
    assert_eq!((third.answer, third.answer_negated), (None, false));
}

// Nghiệm thu P-M41 ca 2, 3, 4.
#[test]
fn missing_people_and_reactions_are_rejected() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan, minh] = ["Anh thợ", "Lan", "Minh"].map(|n| f.profile(n));
    let say = f.say(pot, worker, lan);
    f.refuses(
        pot,
        &TurnContent {
            from: vec![],
            ..say.clone()
        },
        "from",
    );
    f.refuses(
        pot,
        &TurnContent {
            to: vec![hears(lan, Reaction::Believe), silent(person(minh))],
            ..say
        },
        "reaction",
    );
    f.refuses(
        pot,
        &TurnContent {
            to: vec![],
            ..f.witness(person(worker))
        },
        "to",
    );
}

// Nghiệm thu P-M41 Bất biến 2: đủ từng ô của bảng trường, cả thiếu lẫn thừa.
#[test]
fn every_kind_follows_the_field_table() {
    let f = Story::new();
    let pot = f.pot();
    let lie = f.proposition("Dũng có nói dối không?", None, &["Có"]);
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let full = TurnContent {
        implication: Some(Implication {
            proposition_id: lie,
            answer_id: f.answer(lie, "Có"),
        }),
        ..f.say(pot, worker, lan)
    };
    // Mỗi lượt hợp lệ ở một cảnh riêng để đọc lại theo cảnh.
    let accepts = |r: &TurnContent| {
        f.create(
            pot,
            &TurnContent {
                ..r.clone().in_scene(Some(f.scene(Some(f.chapters[0]))))
            },
        )
        .unwrap();
    };
    // Cột: from, phản ứng (Some bắt buộc hay cấm, None tùy chọn), đáp án, ngụ ý.
    let table = [
        (TurnKind::Say, true, Some(true), true, true),
        (TurnKind::Rebut, true, Some(true), true, true),
        (TurnKind::Reveal, true, Some(true), true, false),
        (TurnKind::Propaganda, true, None, true, true),
        (TurnKind::Pretend, true, Some(false), true, false),
        (TurnKind::Unmask, false, Some(false), true, true),
        (TurnKind::Evidence, false, Some(false), false, true),
        (TurnKind::Witness, false, Some(false), false, false),
    ];
    for (kind, from, reaction, answer, implication) in table {
        let mut valid = TurnContent {
            kind,
            ..full.clone()
        };
        if !from {
            valid.from.clear();
        }
        if reaction == Some(false) {
            valid.to = vec![silent(person(lan))];
        }
        if !answer {
            valid.answer = None;
        }
        if !implication {
            valid.implication = None;
        }
        accepts(&valid);

        let mut wrong = valid.clone();
        wrong.from = if from { vec![] } else { full.from.clone() };
        f.refuses(pot, &wrong, "from");
        let mut wrong = valid.clone();
        wrong.to.clear();
        f.refuses(pot, &wrong, "to");
        let mut wrong = valid.clone();
        wrong.answer = if answer { None } else { full.answer };
        f.refuses(pot, &wrong, "answer");
        let mut flipped = valid.clone();
        flipped.to = match reaction {
            Some(true) | None => vec![silent(person(lan))],
            Some(false) => full.to.clone(),
        };
        if reaction.is_some() {
            f.refuses(pot, &flipped, "reaction");
        } else {
            accepts(&flipped);
        }
        let mut other = valid.clone();
        other.implication = if implication { None } else { full.implication };
        if implication {
            accepts(&other);
        } else {
            f.refuses(pot, &other, "implication");
        }
    }
}

// Nghiệm thu P-M41 ca 5, 24, cộng ca kề bên: đúng điểm bắt đầu và lượt gắn cả Chương.
#[test]
fn turns_cannot_precede_the_start() {
    let f = Story::new();
    let late = f.proposition("Ai giấu mảnh vỡ?", Some(f.s20_3), &["Dũng"]);
    let reader = TurnSubject::Reader;
    for scene in [f.s20_1, f.s20_2] {
        f.refuses(
            late,
            &TurnContent {
                ..f.witness(reader).in_scene(Some(scene))
            },
            "scene_id",
        );
    }
    f.create(
        late,
        &TurnContent {
            ..f.witness(reader).in_scene(Some(f.s20_3))
        },
    )
    .unwrap();
    // Lượt gắn Chương 20 đứng trước cảnh đầu của Chương 20, tức trước 20.3.
    let whole_chapter = TurnContent {
        ..f.witness(reader).in_scene(None)
    };
    f.refuses(late, &whole_chapter, "chapter_id");
    // Timeline tắt chỉ so theo Chương.
    *f.timeline_off.borrow_mut() = true;
    f.create(late, &whole_chapter).unwrap();

    // Mệnh đề bắt đầu ở Chương 21 không nhận lượt gắn Chương 20.
    let next = create_proposition(
        &f.vault,
        &f,
        &f,
        &CreateProposition {
            op_id: OpId::new(),
            context_id: f.context,
            question: "Ai dọn sân?".into(),
            note: String::new(),
            answers: vec!["Lan".into()],
            participants: vec![],
            start: place(Some(f.chapters[1]), None),
        },
        2,
    )
    .unwrap();
    f.refuses(next, &whole_chapter, "chapter_id");
}

// Nghiệm thu P-M41 ca 6, 23.
#[test]
fn implication_targets_another_active_proposition() {
    let f = Story::new();
    let pot = f.pot();
    let lie = f.proposition("Dũng có nói dối không?", None, &["Có"]);
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let implying = |proposition_id, answer_id| TurnContent {
        implication: Some(Implication {
            proposition_id,
            answer_id,
        }),
        ..f.say(pot, worker, lan)
    };
    let yes = f.answer(lie, "Có");
    f.refuses(pot, &implying(pot, f.answer(pot, "Mèo")), "implication");
    // Đáp án phải thuộc đúng mệnh đề được ngụ ý.
    f.refuses(pot, &implying(lie, f.answer(pot, "Mèo")), "implication");
    f.refuses(
        pot,
        &TurnContent {
            implication: implying(lie, yes).implication,
            ..f.witness(person(worker))
        },
        "implication",
    );
    f.create(pot, &implying(lie, yes)).unwrap();
    f.set_archived(lie, true);
    f.refuses(pot, &implying(lie, yes), "implication");
}

// Nghiệm thu P-M41 ca 7.
#[test]
fn negated_answer_keeps_the_answer() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let mut r = f.say(pot, worker, lan);
    r.answer.as_mut().unwrap().negated = true;
    let turn = f.turn(pot, f.create(pot, &r).unwrap());
    assert_eq!(turn.answer.unwrap().text, "Dũng");
    assert!(turn.answer_negated);
}

// Nghiệm thu P-M41 ca 8, cho cả đáp án chính và đáp án ngụ ý.
#[test]
fn turn_keeps_the_answer_version_it_recorded() {
    let f = Story::new();
    let pot = f.pot();
    let lie = f.proposition("Dũng có nói dối không?", None, &["Có"]);
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let (dung, yes) = (f.answer(pot, "Dũng"), f.answer(lie, "Có"));
    let mut r = TurnContent {
        implication: Some(Implication {
            proposition_id: lie,
            answer_id: yes,
        }),
        ..f.say(pot, worker, lan)
    };
    let old = f.create(pot, &r).unwrap();
    revise_answer(&f.vault, f.context, pot, dung, "Lê Dũng", 3).unwrap();
    revise_answer(&f.vault, f.context, lie, yes, "Có nói dối", 3).unwrap();
    let recorded = |id| {
        let turn = f.turn(pot, id);
        let (answer, (_, implied)) = (turn.answer.unwrap(), turn.implication.unwrap());
        (answer.version, answer.text, implied.version, implied.text)
    };
    let first = (1, "Dũng".to_owned(), 1, "Có".to_owned());
    assert_eq!(recorded(old), first);
    // Sửa phản ứng không đổi câu đã nói.
    r.to[0].reaction = Some(Reaction::Doubt);
    f.update(pot, old, &r).unwrap();
    assert_eq!(recorded(old), first);
    // Lượt mới lấy phiên bản hiện hành.
    r = r.in_scene(Some(f.s20_2));
    let new = f.create(pot, &r).unwrap();
    assert_eq!(
        recorded(new),
        (2, "Lê Dũng".to_owned(), 2, "Có nói dối".to_owned())
    );
}

// Nghiệm thu P-M41 ca 9, 16.
#[test]
fn hiding_changes_only_the_flag() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let id = f.create(pot, &f.say(pot, worker, lan)).unwrap();
    let (rows, shown) = (f.rows(), f.turn(pot, id));
    for _ in 0..2 {
        f.hide(pot, id, true).unwrap();
        assert_eq!(
            f.turn(pot, id),
            Turn {
                hidden: true,
                ..shown.clone()
            }
        );
    }
    let stored: (bool, String) = f
        .vault
        .read(DbFile::Workspace, |c| {
            Ok(c.query_row(
                "SELECT hidden, orphan_code FROM prop_turns WHERE turn_id=?1",
                [id.as_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!(stored, (true, "none".into()));
    f.hide(pot, id, false).unwrap();
    assert_eq!(f.rows(), rows);
    assert_eq!(
        f.hide(pot, Uuid::new_v4(), true).unwrap_err().code,
        "notfound.object"
    );
}

// Nghiệm thu P-M41 ca 10, 22.
#[test]
fn timeline_off_reads_by_chapter_without_writing() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let made = [
        f.create(pot, &f.witness(person(worker))).unwrap(),
        f.create(pot, &f.say(pot, worker, lan)).unwrap(),
        f.create(pot, &f.evidence(person(lan))).unwrap(),
    ];
    let on = f.turns(pot);
    assert_eq!(on.iter().map(|t| t.sort).collect::<Vec<_>>(), [1, 2, 3]);
    let rows = f.rows();
    *f.timeline_off.borrow_mut() = true;
    let off = f.turns(pot);
    assert_eq!(off.iter().map(|t| t.id).collect::<Vec<_>>(), made);
    assert_eq!(
        off.iter()
            .map(|t| (t.chapter.unwrap(), t.scene))
            .collect::<Vec<_>>(),
        [f.chapters[0], f.chapters[0], f.chapters[2]].map(|c| (c, None))
    );
    *f.timeline_off.borrow_mut() = false;
    assert_eq!(f.turns(pot), on);
    assert_eq!(f.rows(), rows);
}

// Nghiệm thu P-M41 Bất biến 5: lượt gắn Chương, cảnh chưa có vị trí, sort rồi turn_id.
#[test]
fn chapter_turns_come_before_the_first_scene() {
    let f = Story::new();
    let open = f.proposition("Ai đến trước?", None, &["Lan"]);
    let reader = TurnSubject::Reader;
    let scene = f.create(open, &f.witness(reader)).unwrap();
    let chapter = f
        .create(
            open,
            &TurnContent {
                ..f.witness(reader).in_scene(None)
            },
        )
        .unwrap();
    let loose_at = |sort| {
        f.create(
            open,
            &TurnContent {
                sort,
                ..f.witness(reader).in_scene(Some(f.scene(None)))
            },
        )
        .unwrap()
    };
    let loose = loose_at(None);
    assert_eq!(f.ids(open), [chapter, loose, scene]);
    // Các cảnh chưa có vị trí đứng cùng chỗ: theo sort, bằng sort thì theo turn_id.
    let mut tied = [loose_at(Some(-1)), loose_at(Some(-1))];
    tied.sort();
    assert_eq!(f.ids(open), [tied[0], tied[1], chapter, loose, scene]);
    f.refuses(
        open,
        &TurnContent {
            sort: Some(1 << 53),
            ..f.witness(reader)
        },
        "sort",
    );
}

// Nghiệm thu P-M41 ca 11.
#[test]
fn merged_profile_is_stored_as_its_target() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, old, lan] = ["Anh thợ", "Bé Lan", "Lan"].map(|n| f.profile(n));
    f.merged.borrow_mut().insert(old, lan);
    let op = OpId::new();
    let r = f.say(pot, worker, old);
    let id = f.create_as(op, pot, &r).unwrap();
    assert_eq!(f.turn(pot, id).to, [hears(lan, Reaction::Believe)]);
    // Gửi lại với ID cũ vẫn là cùng nội dung.
    assert_eq!(f.create_as(op, pot, &r).unwrap(), id);
    // Hồ sơ của Truyện khác không vào lượt.
    let other = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let foreign = object(&f.vault, "wiki_profile", other.0);
    f.refuses(pot, &f.say(pot, worker, foreign), "to");
    f.refuses(pot, &f.say(pot, foreign, lan), "from");
}

// Nghiệm thu P-M41 ca 12: nâng cấp kho có đáp án, lượt và điểm kết thúc cũ.
#[test]
fn migration_keeps_existing_turns() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 1).unwrap();
    let f = Story::in_vault(dir, old);
    let (id, answer, turn) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    f.vault
        .write(DbFile::Workspace, |tx| {
            create_object(tx, id, "prop_proposition", Some(f.story.0), 1)?;
            tx.execute(
                "INSERT INTO prop_propositions(context_id, proposition_id, question, start_chapter_id, created_utc_ms)
                 VALUES(?1, ?2, 'Cũ?', ?3, 1)",
                params![f.context.to_bytes(), id.as_bytes(), f.chapters[0].to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO prop_answers(context_id, proposition_id, answer_id, answer_version, answer_text, group_key, is_final, created_utc_ms)
                 VALUES(?1, ?2, ?3, 1, 'Dũng', 'nhom', 1, 7)",
                params![f.context.to_bytes(), id.as_bytes(), answer.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO prop_turns(turn_id, context_id, proposition_id, chapter_id, scene_id, scene_kind, sort, implication, leans_answer_id, leans_version, hidden, orphan_code)
                 VALUES(?1, ?2, ?3, ?4, ?5, 'tl_scene', 4, 'chữ cũ', ?6, 1, 1, 'scene_moved')",
                params![turn.as_bytes(), f.context.to_bytes(), id.as_bytes(), f.chapters[0].to_bytes(), f.s20_1.as_bytes(), answer.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO prop_endpoints(context_id, proposition_id, rule_code, endpoint_turn_id, state)
                 VALUES(?1, ?2, 'R01', ?3, 'reached')",
                params![f.context.to_bytes(), id.as_bytes(), turn.as_bytes()],
            )?;
            // Hàng thứ hai ở mỗi bảng để trống các cột cho phép trống.
            tx.execute(
                "INSERT INTO prop_answers(context_id, proposition_id, answer_id, answer_text, created_utc_ms)
                 VALUES(?1, ?2, ?3, 'Mèo', 8)",
                params![f.context.to_bytes(), id.as_bytes(), Uuid::new_v4().as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO prop_turns(turn_id, context_id, proposition_id, chapter_id, sort)
                 VALUES(?1, ?2, ?3, ?4, 5)",
                params![Uuid::new_v4().as_bytes(), f.context.to_bytes(), id.as_bytes(), f.chapters[1].to_bytes()],
            )?;
            tx.execute(
                "INSERT INTO prop_endpoints(context_id, proposition_id, rule_code, state)
                 VALUES(?1, ?2, 'R02', 'pending')",
                params![f.context.to_bytes(), id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    // Danh sách cột lấy từ schema 0001 nên không sót cột cũ nào.
    let selects = f
        .vault
        .read(DbFile::Workspace, |c| {
            ["prop_answers", "prop_turns", "prop_endpoints"]
                .into_iter()
                .map(|table| {
                    let columns: String = c.query_row(
                        "SELECT group_concat(name, ', ') FROM pragma_table_info(?1)",
                        [table],
                        |r| r.get(0),
                    )?;
                    Ok(format!("SELECT {columns} FROM {table} ORDER BY {columns}"))
                })
                .collect::<Result<Vec<_>, AppError>>()
        })
        .unwrap();
    let old_columns = |v: &Vault| {
        v.read(DbFile::Workspace, |c| {
            selects
                .iter()
                .map(|sql| {
                    let mut stmt = c.prepare(sql)?;
                    let width = stmt.column_count();
                    let rows = stmt
                        .query_map([], |r| {
                            (0..width)
                                .map(|i| Ok(format!("{:?}", r.get_ref(i)?)))
                                .collect::<rusqlite::Result<Vec<_>>>()
                        })?
                        .collect::<rusqlite::Result<Vec<_>>>()?;
                    Ok(rows)
                })
                .collect::<Result<Vec<_>, AppError>>()
        })
        .unwrap()
    };
    let before = old_columns(&f.vault);
    assert_eq!(before.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2, 2]);
    let Story {
        vault,
        dir,
        placed,
        story,
        context,
        chapters,
        s20_1,
        s20_2,
        s20_3,
        s22_2,
        ..
    } = f;
    drop(vault);
    let vault = Vault::open(&dir.0).unwrap();
    assert_eq!(old_columns(&vault), before);
    vault
        .read(DbFile::Workspace, |c| {
            let broken: i64 =
                c.query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |r| {
                    r.get(0)
                })?;
            assert_eq!(broken, 0);
            // Bảng tạm của migration không còn.
            let left: i64 = c.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE name LIKE 'prop%old' OR sql LIKE '%_old%' AND name LIKE 'prop%'",
                [],
                |r| r.get(0),
            )?;
            assert_eq!(left, 0);
            Ok(())
        })
        .unwrap();
    let f = Story {
        vault,
        dir,
        story,
        context,
        chapters,
        s20_1,
        s20_2,
        s20_3,
        s22_2,
        placed,
        cut: RefCell::default(),
        timeline_off: RefCell::new(false),
        units_error: Cell::default(),
        units_calls: Cell::default(),
        titles: RefCell::default(),
        merged: RefCell::default(),
    };
    let read = f.turn(id, turn);
    assert_eq!((read.kind, read.hidden), (TurnKind::Say, true));
    assert_eq!((read.from, read.to), (vec![], vec![]));
    assert_eq!(read.answer.unwrap().text, "Dũng");
}

// Nghiệm thu P-M41 ca 13.
#[test]
fn update_follows_the_scene_to_its_new_chapter() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let mut r = f.say(pot, worker, lan);
    let id = f.create(pot, &r).unwrap();
    f.move_scene(f.s20_3, Some(f.chapters[1]));
    let rows = f.rows();
    rejects(f.update(pot, id, &r), "chapter_id");
    assert_eq!(f.rows(), rows);
    r = r.in_chapter(f.chapters[1]);
    for _ in 0..2 {
        f.update(pot, id, &r).unwrap();
        let turn = f.turn(pot, id);
        assert_eq!(turn.chapter, Some(f.chapters[1]));
        assert_eq!((turn.scene, turn.sort), (Some(f.s20_3), 1));
    }
    *f.timeline_off.borrow_mut() = true;
    assert_eq!(f.turn(pot, id).chapter, Some(f.chapters[1]));
    assert_eq!(
        f.update(pot, Uuid::new_v4(), &TurnContent { ..r.in_scene(None) })
            .unwrap_err()
            .code,
        "notfound.object"
    );
}

// Nghiệm thu P-M41 ca 14, 17.
#[test]
fn reader_is_one_row_without_a_profile() {
    let f = Story::new();
    let pot = f.pot();
    let id = f.create(pot, &f.evidence(TurnSubject::Reader)).unwrap();
    assert_eq!(f.turn(pot, id).to, [silent(TurnSubject::Reader)]);
    let stored: (i64, bool, bool, String) = f
        .vault
        .read(DbFile::Workspace, |c| {
            Ok(c.query_row(
                "SELECT count(*), is_reader, subject_id IS NULL, role_code FROM prop_turn_people WHERE turn_id=?1",
                [id.as_bytes()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )?)
        })
        .unwrap();
    assert_eq!(stored, (1, true, true, "to".into()));
    let mut twice = f.evidence(TurnSubject::Reader);
    twice.to.push(silent(TurnSubject::Reader));
    f.refuses(pot, &twice, "to");
}

// Nghiệm thu P-M41 Chốt 21/12: một người giữ cả hai vai, trùng cùng vai thì gộp.
#[test]
fn one_person_may_hold_both_roles() {
    let f = Story::new();
    let pot = f.pot();
    let lan = f.profile("Lan");
    let mut r = f.say(pot, lan, lan);
    r.from.push(person(lan));
    r.to.push(hears(lan, Reaction::Believe));
    let id = f.create(pot, &r).unwrap();
    let turn = f.turn(pot, id);
    assert_eq!(turn.from, [person(lan)]);
    assert_eq!(turn.to, [hears(lan, Reaction::Believe)]);
    // Cùng người mà hai phản ứng thì không biết giữ cái nào.
    r.to.push(hears(lan, Reaction::Doubt));
    f.refuses(pot, &r, "to");
}

// Nghiệm thu P-M41 ca 15, 27.
#[test]
fn profile_answer_keeps_its_link_and_text() {
    let f = Story::new();
    let pot = f.pot();
    let dung = f.profile("Dũng");
    let op = OpId::new();
    let add = |op, profile| add_profile_answer(&f.vault, &f, f.context, pot, op, profile, 3);
    let id = add(op, dung).unwrap();
    f.titles.borrow_mut().insert(dung, "Lê Dũng".into());
    let read = || {
        let p = f.get(pot).unwrap();
        let a = p.answers.into_iter().find(|a| a.id == id).unwrap();
        (a.text, a.version, a.profile)
    };
    assert_eq!(read(), ("Dũng".into(), 1, Some(dung)));
    // Gửi lại sau khi đổi tên vẫn là cùng một đáp án.
    assert_eq!(add(op, dung).unwrap(), id);
    assert_eq!(read(), ("Dũng".into(), 1, Some(dung)));
    assert_eq!(
        add(op, f.profile("Mèo")).unwrap_err().code,
        "conflict.state"
    );
    revise_answer(&f.vault, f.context, pot, id, "Dũng con", 4).unwrap();
    assert_eq!(read(), ("Dũng con".into(), 2, Some(dung)));
    rejects(add(OpId::new(), Uuid::new_v4()), "answer_profile_id");
}

// Nghiệm thu P-M41 ca 18, cộng ca kề bên: cảnh cut, cảnh không có, cảnh sai Chương.
#[test]
fn scene_must_be_active_and_in_its_chapter() {
    let f = Story::new();
    let pot = f.pot();
    let at = |scene, chapter_id| TurnContent {
        ..f.witness(TurnSubject::Reader)
            .in_chapter(chapter_id)
            .in_scene(Some(scene))
    };
    f.refuses(pot, &at(f.s20_3, f.chapters[1]), "chapter_id");
    f.refuses(pot, &at(Uuid::new_v4(), f.chapters[0]), "scene_id");
    f.set_archived(f.s20_3, true);
    f.refuses(pot, &at(f.s20_3, f.chapters[0]), "scene_id");
    f.cut.borrow_mut().push(f.s20_2);
    f.refuses(pot, &at(f.s20_2, f.chapters[0]), "scene_id");
}

// Nghiệm thu P-M41 ca 19 và tính năng tắt.
#[test]
fn archived_and_missing_propositions_differ() {
    let f = Story::new();
    let pot = f.pot();
    let r = f.witness(TurnSubject::Reader);
    let turn = f.create(pot, &r).unwrap();
    f.set_archived(pot, true);
    for e in [
        f.create(pot, &r).unwrap_err(),
        f.update(pot, turn, &r).unwrap_err(),
        f.hide(pot, turn, true).unwrap_err(),
    ] {
        super::conflict(e, pot);
    }
    assert_eq!(f.ids(pot), [turn]);
    assert_eq!(
        f.create(Uuid::new_v4(), &r).unwrap_err().code,
        "notfound.object"
    );
    f.set_archived(pot, false);
    for key in ["wiki.prop", "wiki.prof"] {
        feature(&f.vault, f.story, key, false);
        for e in [
            f.create(pot, &r).unwrap_err(),
            f.update(pot, turn, &r).unwrap_err(),
            f.hide(pot, turn, true).unwrap_err(),
        ] {
            assert_eq!(
                (e.code.as_str(), e.detail.as_deref()),
                ("module.off", Some(key))
            );
        }
        assert_eq!(f.ids(pot), [turn]);
        feature(&f.vault, f.story, key, true);
    }
}

// Nghiệm thu P-M41 ca 20 và Bất biến 6 khi sửa lúc Timeline tắt.
#[test]
fn timeline_off_accepts_only_chapter_turns() {
    let f = Story::new();
    let pot = f.pot();
    let r = f.witness(TurnSubject::Reader);
    let placed = f.create(pot, &r).unwrap();
    *f.timeline_off.borrow_mut() = true;
    let rows = f.rows();
    for e in [
        f.create(pot, &r).unwrap_err(),
        f.update(
            pot,
            placed,
            &TurnContent {
                ..r.clone().in_scene(Some(f.s20_2))
            },
        )
        .unwrap_err(),
    ] {
        assert_eq!(
            (e.code.as_str(), e.detail.as_deref()),
            ("module.off", Some("tl.lin"))
        );
    }
    assert_eq!(f.rows(), rows);
    let by_chapter = TurnContent { ..r.in_scene(None) };
    let chapter = f.create(pot, &by_chapter).unwrap();
    // Sửa trong cùng Chương không làm mất cảnh đã lưu.
    f.update(pot, placed, &by_chapter).unwrap();
    // Đổi Chương thì cảnh cũ không còn đúng.
    f.update(
        pot,
        chapter,
        &TurnContent {
            ..by_chapter.clone().in_chapter(f.chapters[1])
        },
    )
    .unwrap();
    *f.timeline_off.borrow_mut() = false;
    assert_eq!(f.turn(pot, placed).scene, Some(f.s20_1));
    *f.timeline_off.borrow_mut() = true;
    f.update(
        pot,
        placed,
        &TurnContent {
            ..by_chapter.in_chapter(f.chapters[2])
        },
    )
    .unwrap();
    *f.timeline_off.borrow_mut() = false;
    let moved = f.turn(pot, placed);
    assert_eq!((moved.chapter, moved.scene), (Some(f.chapters[2]), None));
}

// Nghiệm thu P-M41 ca 21.
#[test]
fn retry_returns_the_same_turn() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan, minh] = ["Anh thợ", "Lan", "Minh"].map(|n| f.profile(n));
    let op = OpId::new();
    let mut r = f.say(pot, worker, lan);
    r.to.push(hears(minh, Reaction::Doubt));
    let id = f.create_as(op, pot, &r).unwrap();
    assert_eq!(id, op.0);
    let rows = f.rows();
    // Thứ tự người không phải nội dung. Đáp án có phiên bản mới cũng không làm lệch lượt gửi lại.
    r.to.reverse();
    revise_answer(
        &f.vault,
        f.context,
        pot,
        f.answer(pot, "Dũng"),
        "Lê Dũng",
        3,
    )
    .unwrap();
    assert_eq!(f.create_as(op, pot, &r).unwrap(), id);
    // Cảnh bị cắt sau khi ghi không biến lượt gửi lại thành lỗi.
    f.cut.borrow_mut().push(f.s20_3);
    assert_eq!(f.create_as(op, pot, &r).unwrap(), id);
    f.cut.borrow_mut().clear();
    assert_eq!(f.ids(pot), [id]);

    let mut changed = vec![r.clone(); 5];
    changed[0].to.pop();
    changed[1].answer.as_mut().unwrap().negated = true;
    changed[2] = changed[2].clone().in_scene(Some(f.s20_2));
    changed[3].sort = Some(9);
    changed[4].kind = TurnKind::Rebut;
    for r in &changed {
        super::conflict(f.create_as(op, pot, r).unwrap_err(), id);
    }
    // Cùng op_id ở mệnh đề khác, hoặc op_id đã là một đối tượng khác.
    let other = f.proposition("Ai quét sân?", None, &["Dũng"]);
    super::conflict(f.create_as(op, other, &r).unwrap_err(), id);
    super::conflict(f.create_as(OpId(other), pot, &r).unwrap_err(), other);
    assert_eq!(f.rows(), rows);
}

// Nghiệm thu P-M41 ca 25.
#[test]
fn forbidden_fields_are_rejected() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let say = f.say(pot, worker, lan);
    f.refuses(
        pot,
        &TurnContent {
            answer: say.answer,
            ..f.evidence(person(lan))
        },
        "answer",
    );
    f.refuses(
        pot,
        &TurnContent {
            kind: TurnKind::Unmask,
            to: vec![silent(person(lan))],
            ..say
        },
        "from",
    );
}

// Nghiệm thu P-M41 ca 26.
#[test]
fn propaganda_reactions_are_optional_per_recipient() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, villagers] = ["Anh thợ", "Dân làng"].map(|n| f.profile(n));
    let reader = Recipient {
        subject: TurnSubject::Reader,
        reaction: Some(Reaction::Doubt),
    };
    let id = f
        .create(
            pot,
            &TurnContent {
                kind: TurnKind::Propaganda,
                to: vec![reader, silent(person(villagers))],
                ..f.say(pot, worker, villagers)
            },
        )
        .unwrap();
    let to = f.turn(pot, id).to;
    assert_eq!(to.len(), 2);
    assert!(to.contains(&reader) && to.contains(&silent(person(villagers))));
}

// Nghiệm thu P-M41 ca 28.
#[test]
fn turn_in_a_cut_scene_can_still_be_hidden() {
    let f = Story::new();
    let pot = f.pot();
    let id = f.create(pot, &f.witness(TurnSubject::Reader)).unwrap();
    f.cut.borrow_mut().push(f.s20_1);
    f.hide(pot, id, true).unwrap();
    let turn = f.turn(pot, id);
    assert!(turn.hidden);
    assert_eq!(turn.scene, Some(f.s20_1));
}

// Mã trong lõi khớp danh mục, cùng thứ tự.
#[test]
fn codes_match_the_catalog() {
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    )))
    .unwrap();
    let codes = |key: &str| -> Vec<String> {
        catalog["m06"]["prop"][key]
            .as_array()
            .unwrap()
            .iter()
            .map(|code| code.as_str().unwrap().into())
            .collect()
    };
    assert_eq!(codes("turn_kind"), TurnKind::ALL.map(TurnKind::code));
    assert_eq!(codes("reaction"), Reaction::ALL.map(Reaction::code));
    assert_eq!(codes("turn_role"), ["from", "to"]);
    // Nghiệm thu P-M91: kiểu đóng theo danh mục.
    assert_eq!(
        codes("closing_kind"),
        ClosingKind::ALL.map(ClosingKind::code)
    );
}

/// Quyết định TL 23/12 mục 2.
#[test]
fn timeline_off_accepts_the_stored_scene() {
    let f = Story::new();
    let pot = f.pot();
    let [worker, lan] = ["Anh thợ", "Lan"].map(|n| f.profile(n));
    let said = f.say(pot, worker, lan);
    let turn = f.create(pot, &said).unwrap();
    *f.timeline_off.borrow_mut() = true;
    let doubted = TurnContent {
        to: vec![hears(lan, Reaction::Doubt)],
        ..said.clone()
    };
    for scene_id in [Some(f.s20_3), None] {
        f.update(
            pot,
            turn,
            &TurnContent {
                ..doubted.clone().in_scene(scene_id)
            },
        )
        .unwrap();
    }
    *f.timeline_off.borrow_mut() = false;
    let back = f.turn(pot, turn);
    assert_eq!(
        (back.chapter, back.scene),
        (Some(f.chapters[0]), Some(f.s20_3))
    );
    assert_eq!(back.to, doubted.to);

    // Đổi Chương thì bỏ cảnh, kể cả khi bên gọi còn gửi cảnh cũ.
    *f.timeline_off.borrow_mut() = true;
    f.update(
        pot,
        turn,
        &TurnContent {
            ..said.clone().in_chapter(f.chapters[1])
        },
    )
    .unwrap();
    // Lượt không còn cảnh thì cảnh nào gửi lên cũng là cảnh khác.
    let rows = f.rows();
    let e = f.update(pot, turn, &said).unwrap_err();
    assert_eq!(
        (e.code.as_str(), e.detail.as_deref()),
        ("module.off", Some("tl.lin"))
    );
    assert_eq!(f.rows(), rows);
    // Để trống cảnh khi đổi Chương thì gửi lại cho cùng kết quả (Quyết định TL 23/12 19:47).
    let blank = TurnContent {
        ..said.clone().in_chapter(f.chapters[1]).in_scene(None)
    };
    for _ in 0..2 {
        f.update(pot, turn, &blank).unwrap();
        assert_eq!(f.rows(), rows);
    }
    *f.timeline_off.borrow_mut() = false;
    let moved = f.turn(pot, turn);
    assert_eq!((moved.chapter, moved.scene), (Some(f.chapters[1]), None));
}

/// Quyết định TL 23/12 mục 3.
#[test]
fn timeline_off_compares_the_start_by_chapter() {
    let f = Story::new();
    // 21.1 đứng giữa các cảnh Chương 20 và 22.2.
    let s21_1 = object(&f.vault, "tl_scene", f.story.0);
    f.placed
        .borrow_mut()
        .insert(3, (s21_1, Some(f.chapters[1])));
    let late = create_proposition(
        &f.vault,
        &f,
        &f,
        &CreateProposition {
            op_id: OpId::new(),
            context_id: f.context,
            question: "Ai giấu mảnh vỡ?".into(),
            note: String::new(),
            answers: vec!["Dũng".into()],
            participants: vec![],
            start: place(Some(f.chapters[1]), Some(s21_1)),
        },
        2,
    )
    .unwrap();
    let whole = |chapter_id| TurnContent {
        ..f.witness(TurnSubject::Reader)
            .in_chapter(chapter_id)
            .in_scene(None)
    };
    let [before, same, after] = f.chapters.map(whole);
    f.refuses(late, &before, "chapter_id");
    f.refuses(late, &same, "chapter_id");

    *f.timeline_off.borrow_mut() = true;
    f.refuses(late, &before, "chapter_id");
    let kept = f.create(late, &same).unwrap();
    let next = f.create(late, &after).unwrap();

    // Bật lại không sửa, không ẩn lượt đã ghi, nhưng lượt mới lại bị từ chối.
    let rows = f.rows();
    *f.timeline_off.borrow_mut() = false;
    let turns = f.turns(late);
    assert_eq!(
        turns
            .iter()
            .map(|t| (t.id, t.chapter, t.scene, t.hidden))
            .collect::<Vec<_>>(),
        [
            (kept, Some(f.chapters[1]), None, false),
            (next, Some(f.chapters[2]), None, false)
        ]
    );
    assert_eq!(f.rows(), rows);
    f.refuses(late, &same, "chapter_id");
}

// P-G09 Bất biến 1, thay luật một lượt mỗi cảnh của #605 mục A: cảnh chứa nhiều sự việc.
#[test]
fn a_scene_holds_many_turns_per_proposition() {
    let f = Story::new();
    let pot = f.pot();
    let reader = TurnSubject::Reader;
    let at = |scene| TurnContent {
        ..f.witness(reader).in_scene(Some(scene))
    };
    let evidence = |scene| TurnContent {
        kind: TurnKind::Evidence,
        ..at(scene)
    };
    let first = f.create(pot, &at(f.s20_1)).unwrap();
    let second = f.create(pot, &evidence(f.s20_1)).unwrap();
    // Ca 5: việc đang ẩn không cản việc khác và vẫn giữ thứ tự khi hiện lại.
    f.hide(pot, first, true).unwrap();
    let third = f.create(pot, &at(f.s20_1)).unwrap();
    assert_eq!(f.ids(pot), [first, second, third]);
    f.hide(pot, first, false).unwrap();
    assert_eq!(f.ids(pot), [first, second, third]);

    // Dời sang cảnh đã có việc.
    let moved = f.create(pot, &at(f.s20_2)).unwrap();
    f.update(pot, moved, &at(f.s20_1)).unwrap();
    assert_eq!(f.ids(pot), [first, second, third, moved]);

    // Cảnh đổi Chương vẫn là cảnh đó.
    let before = f.create(pot, &at(f.s20_3)).unwrap();
    f.move_scene(f.s20_3, Some(f.chapters[1]));
    let after = f
        .create(
            pot,
            &TurnContent {
                ..at(f.s20_3).in_chapter(f.chapters[1])
            },
        )
        .unwrap();
    assert_eq!(f.ids(pot), [first, second, third, moved, before, after]);
}

// P-G09 Bất biến 1: Chương chưa chia cảnh, Timeline bật và tắt.
#[test]
fn a_chapter_holds_many_turns_per_proposition() {
    let f = Story::new();
    let pot = f.pot();
    let reader = TurnSubject::Reader;
    let whole = |chapter_id| TurnContent {
        ..f.witness(reader).in_chapter(chapter_id).in_scene(None)
    };
    let first = f.create(pot, &f.witness(reader)).unwrap();
    let second = f
        .create(
            pot,
            &TurnContent {
                ..f.witness(reader).in_scene(Some(f.s20_3))
            },
        )
        .unwrap();
    let mut in_21 = vec![f.create(pot, &whole(f.chapters[1])).unwrap()];
    for off in [false, true] {
        *f.timeline_off.borrow_mut() = off;
        let evidence = TurnContent {
            kind: TurnKind::Evidence,
            ..whole(f.chapters[1])
        };
        in_21.push(f.create(pot, &evidence).unwrap());
        f.update(pot, in_21[0], &whole(f.chapters[1])).unwrap();
    }
    for id in [first, second] {
        f.update(pot, id, &whole(f.chapters[0])).unwrap();
    }
    // Đổi Chương lúc Timeline tắt làm lượt bỏ cảnh và đứng cuối Chương 21.
    f.update(pot, first, &whole(f.chapters[1])).unwrap();
    *f.timeline_off.borrow_mut() = false;
    assert_eq!(f.ids(pot), [second, in_21[0], in_21[1], in_21[2], first]);
    assert_eq!(f.turn(pot, second).scene, Some(f.s20_3));
    assert_eq!(f.turn(pot, first).scene, None);
}

// Duyệt vòng 1 #605 mục B: bỏ `sort` khi gửi lại chỉ khớp số mà lõi đã tự gán.
#[test]
fn retry_without_sort_matches_only_the_automatic_order() {
    let f = Story::new();
    let pot = f.pot();
    let at = |scene, sort| TurnContent {
        sort,
        ..f.witness(TurnSubject::Reader).in_scene(Some(scene))
    };
    // Lượt đầu tiên, số gửi rõ là 9 trong khi số tự gán là 1.
    let explicit = OpId::new();
    f.create_as(explicit, pot, &at(f.s20_1, Some(9))).unwrap();
    let rows = f.rows();
    super::conflict(
        f.create_as(explicit, pot, &at(f.s20_1, None)).unwrap_err(),
        explicit.0,
    );
    f.create_as(explicit, pot, &at(f.s20_1, Some(9))).unwrap();
    assert_eq!(f.rows(), rows);

    // Số tự gán tiếp theo là 10, gửi lại vẫn khớp kể cả khi đã có lượt tạo sau.
    let automatic = OpId::new();
    f.create_as(automatic, pot, &at(f.s20_2, None)).unwrap();
    assert_eq!(f.turn(pot, automatic.0).sort, 10);
    f.create_as(automatic, pot, &at(f.s20_2, None)).unwrap();
    let below = OpId::new();
    f.create_as(below, pot, &at(f.s20_3, Some(3))).unwrap();
    f.create_as(automatic, pot, &at(f.s20_2, None)).unwrap();
    super::conflict(
        f.create_as(below, pot, &at(f.s20_3, None)).unwrap_err(),
        below.0,
    );
    super::conflict(
        f.create_as(automatic, pot, &at(f.s20_2, Some(11)))
            .unwrap_err(),
        automatic.0,
    );
}

// Duyệt vòng 2 #605, Nên sửa: số tự gán được suy lại từ `sort` hiện tại của các lượt tạo trước.
// Sửa một lượt trước đó rồi mới gửi lại là ngoài MHT-06: trả `conflict.state`, không ghi gì.
#[test]
fn retry_without_sort_conflicts_after_an_earlier_turn_moves() {
    let f = Story::new();
    let pot = f.pot();
    let at = |scene, sort| TurnContent {
        sort,
        ..f.witness(TurnSubject::Reader).in_scene(Some(scene))
    };
    let first = f.create(pot, &at(f.s20_1, Some(9))).unwrap();
    let automatic = OpId::new();
    let retry = |sort| f.create_as(automatic, pot, &at(f.s20_2, sort));
    retry(None).unwrap();
    let later = f.create(pot, &at(f.s20_3, None)).unwrap();
    // Sửa lượt tạo sau không ảnh hưởng.
    f.update(pot, later, &at(f.s20_3, Some(40))).unwrap();
    retry(None).unwrap();

    for moved in [12, 3] {
        f.update(pot, first, &at(f.s20_1, Some(moved))).unwrap();
        let rows = f.rows();
        super::conflict(retry(None).unwrap_err(), automatic.0);
        // Gửi rõ số đang lưu vẫn khớp.
        assert_eq!(retry(Some(10)).unwrap(), automatic.0);
        assert_eq!(f.rows(), rows);
    }
}

// Duyệt vòng 1 #605, Nên sửa: sửa lượt mà bỏ `sort` thì giữ chỗ cũ, không nhảy xuống cuối.
#[test]
fn update_without_sort_keeps_the_position() {
    let f = Story::new();
    let pot = f.pot();
    let first = f.create(pot, &f.witness(TurnSubject::Reader)).unwrap();
    let second = f.create(pot, &f.evidence(TurnSubject::Reader)).unwrap();
    f.update(pot, first, &f.witness(person(f.profile("Lan"))))
        .unwrap();
    assert_eq!([first, second].map(|id| f.turn(pot, id).sort), [1, 2]);
}

/// Kho nạp dữ liệu mẫu: mệnh đề 2A chỉ lưu cảnh bắt đầu 26, ở Chương 13.
fn sample() -> (Story, ChapterId, Uuid, Uuid) {
    let dir = TempDir::new();
    let vault = Vault::open(&dir.0).unwrap();
    let conn = Connection::open(dir.0.join("workspace.sqlite3")).unwrap();
    conn.execute_batch(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/du_lieu_mau/workspace.sql"
    )))
    .unwrap();
    drop(conn);
    let id = Uuid::from_u128;
    let (chapter, scene, question) = (ChapterId(id(0x13)), id(0x26), id(0x2A));
    let story = StoryId(id(0x10));
    for key in ["wiki.prof", "wiki.prop"] {
        feature(&vault, story, key, true)
    }
    let f = Story {
        vault,
        dir,
        story,
        context: ContextId(id(0x11)),
        chapters: [chapter; 3],
        s20_1: scene,
        s20_2: scene,
        s20_3: scene,
        s22_2: scene,
        placed: RefCell::new(vec![(scene, Some(chapter))]),
        cut: RefCell::default(),
        timeline_off: RefCell::new(false),
        units_error: Cell::default(),
        units_calls: Cell::default(),
        titles: RefCell::new(HashMap::from([(id(0x21), "Hạnh".into())])),
        merged: RefCell::default(),
    };
    (f, chapter, scene, question)
}

// Duyệt vòng 1 #605 mục C: mệnh đề của dữ liệu mẫu chỉ có cảnh bắt đầu, không có Chương.
#[test]
fn sample_proposition_without_a_start_chapter_works() {
    let id = Uuid::from_u128;
    let (f, chapter, scene, question) = sample();
    let [turn] = f.turns(question).try_into().unwrap();
    assert_eq!(
        (turn.id, turn.kind, turn.chapter, turn.scene),
        (id(0xE2), TurnKind::Say, Some(chapter), Some(scene))
    );
    assert_eq!(turn.answer.unwrap().text, "Ông Sáu");
    let missing = f.vault.write(DbFile::Workspace, |tx| {
        list_turns(tx, &f, f.context, id(0xFFFF))
    });
    assert_eq!(missing.unwrap_err().code, "notfound.object");

    // Ghi cũng không cần Chương bắt đầu: cảnh bắt đầu vẫn là mốc khi Timeline bật.
    let whole = TurnContent {
        ..f.witness(TurnSubject::Reader).in_scene(None)
    };
    f.refuses(question, &whole, "chapter_id");
    let later = f.scene(Some(chapter));
    f.create(
        question,
        &TurnContent {
            ..whole.clone().in_scene(Some(later))
        },
    )
    .unwrap();
    // Timeline tắt thì không còn mốc nào để so.
    *f.timeline_off.borrow_mut() = true;
    f.create(question, &whole).unwrap();
    let op = OpId::new();
    for _ in 0..2 {
        let added = add_profile_answer(&f.vault, &f, f.context, question, op, id(0x21), 3);
        assert_eq!(added.unwrap(), op.0);
    }
}

// Quyết định TL 23/12 19:47 mục 2: DDL cho phép mệnh đề chỉ có cảnh bắt đầu, nên đọc được.
#[test]
fn proposition_without_a_start_chapter_reads() {
    let (f, chapter, scene, question) = sample();
    let p = f.get(question).unwrap();
    // P-M64: Chương không lưu thì lấy Chương đang chứa cảnh.
    assert_eq!((p.chapter, p.scene), (Some(chapter), Some(scene)));
    assert_eq!(p.answers[0].text, "Ông Sáu");
    assert_eq!(f.list(Filter::default()).unwrap(), [p]);

    // Các ca dùng đọc lại mệnh đề trước khi ghi cũng không vướng Chương trống.
    let op = OpId::new();
    for _ in 0..2 {
        let added = add_answer(&f.vault, f.context, question, op, "Hạnh", 3);
        assert_eq!(added.unwrap(), op.0);
    }
    revise_answer(&f.vault, f.context, question, op.0, "Bé Hạnh", 4).unwrap();
    for (archived, shown) in [(true, 0), (false, 1)] {
        let op = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: question,
            reason: None,
            now: 5,
        };
        set_archived(&f.vault, &f, f.context, &op, archived).unwrap();
        assert_eq!(f.list(Filter::default()).unwrap().len(), shown);
    }
    let by_chapter = Filter {
        chapter: Some(chapter),
        ..Filter::default()
    };
    assert_eq!(f.list(by_chapter).unwrap().len(), 1);
}

mod answers;
mod before_story;
mod commands;
mod note;
mod orphans;
mod quote;
mod start_chapter;
