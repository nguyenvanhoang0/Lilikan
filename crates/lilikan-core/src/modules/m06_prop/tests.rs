//! Nghiệm thu P-M40 trên kho thật với hai cổng đọc giả.
use super::*;
use crate::{
    common::file_ops::TempDir,
    foundation::{n2_library::*, n6_framework::configuration::*},
};
use timeline::*;
use wiki::*;
/// Chỗ theo hai ID như bên gọi gửi: có cảnh thì là cảnh, thiếu Chương vẫn giữ để thử lỗi.
fn place(chapter_id: Option<ChapterId>, scene_id: Option<Uuid>) -> NarrativePlace {
    match (chapter_id, scene_id) {
        (chapter_id, Some(scene_id)) => NarrativePlace::Scene {
            chapter_id,
            scene_id,
        },
        (Some(chapter), None) => NarrativePlace::Chapter(chapter),
        (None, None) => NarrativePlace::BeforeStory,
    }
}
impl TurnContent {
    /// Đổi cảnh, giữ Chương.
    fn in_scene(mut self, scene: Option<Uuid>) -> Self {
        self.place = place(self.place.chapter(), scene);
        self
    }
    /// Đổi Chương, giữ cảnh.
    fn in_chapter(mut self, chapter: ChapterId) -> Self {
        self.place = place(Some(chapter), self.place.scene());
        self
    }
}
struct Fixture {
    vault: Vault,
    _dir: TempDir,
    filtered: Option<ScenePlanning>,
    timeline_off: bool,
    unplaced: bool,
    story: StoryId,
    context: ContextId,
    chapter: ChapterId,
    other: ChapterId,
    scene: Uuid,
    dung: Uuid,
    old: Uuid,
    tu: Uuid,
    foreign: Uuid,
    foreign_scene: Uuid,
}
impl WikiProvider<Transaction<'_>> for Fixture {
    fn resolve(&self, _: &Transaction, r: ResolveRequest) -> Result<Uuid, AppError> {
        Ok(if r.id == self.old { self.dung } else { r.id })
    }
    fn profile_get(
        &self,
        tx: &Transaction,
        r: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        let id = self.resolve(tx, ResolveRequest { id: r.ids[0] })?;
        assert!([self.dung, self.tu].contains(&id));
        Ok(ProfileGetResult {
            profiles: vec![ProfileCard {
                id,
                title: "Dũng".into(),
                summary: None,
                types: vec![],
                names: vec![],
                lifecycle: Lifecycle::Active,
                gender: None,
                redirected_from: None,
            }],
            missing: vec![],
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
impl TimelineProvider<Transaction<'_>> for Fixture {
    fn scene_get(&self, _: &Transaction, r: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        if self.timeline_off {
            return Err(AppError::new("contract.provider_off"));
        }
        assert_eq!(r.context_id, self.context);
        assert_eq!(r.ids, [self.scene]);
        Ok(SceneGetResult {
            scenes: vec![Scene {
                id: self.scene,
                title: "3.2".into(),
                summary: None,
                planning: self.filtered.unwrap_or(ScenePlanning::Written),
                type_code: None,
                lane_id: None,
            }],
            missing: vec![],
        })
    }
    fn narrative_units(
        &self,
        _: &Transaction,
        request: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        if self.timeline_off {
            return Err(AppError::new("contract.provider_off"));
        }
        assert_eq!(request.context_id, self.context);
        assert!(request.from_chapter_id.is_none() && request.to_chapter_id.is_none());
        if self.filtered.is_some() {
            return Ok(vec![NarrativeUnit {
                index: 1.try_into().unwrap(),
                kind: NarrativeUnitKind::Chapter,
                chapter_id: Some(self.chapter),
                scene_id: None,
            }]);
        }
        Ok(vec![NarrativeUnit {
            index: 1.try_into().unwrap(),
            kind: NarrativeUnitKind::Scene,
            chapter_id: (!self.unplaced).then_some(self.chapter),
            scene_id: Some(self.scene),
        }])
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        unreachable!()
    }
}
fn feature(v: &Vault, story: StoryId, key: &str, on: bool) {
    cfg_module_set(
        v,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: on.into(),
            },
        },
        1,
    )
    .unwrap();
}
impl Fixture {
    fn new() -> Self {
        let dir = TempDir::new();
        let vault = Vault::open(&dir.0).unwrap();
        let create = || {
            lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
                .unwrap()
                .story_id
        };
        let story = create();
        let context = lib_story_get(&vault, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        for key in ["wiki.prof", "wiki.prop"] {
            feature(&vault, story, key, true)
        }
        let chapter = || {
            lib_chapter_create(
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
            .chapter_id
        };
        let first = chapter();
        vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title='3' WHERE chapter_id=?1",
                    [first.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        let other = chapter();
        assert_ne!(first, other);
        let second = create();
        assert_ne!(story, second);
        let object = |kind, scope| {
            let id = Uuid::new_v4();
            vault
                .write(DbFile::Workspace, |tx| {
                    create_object(tx, id, kind, Some(scope), 1)
                })
                .unwrap();
            id
        };
        Self {
            scene: object("tl_scene", story.0),
            dung: object("wiki_profile", story.0),
            old: object("wiki_profile", story.0),
            tu: object("wiki_profile", story.0),
            foreign: object("wiki_profile", second.0),
            foreign_scene: object("tl_scene", second.0),
            vault,
            _dir: dir,
            filtered: None,
            timeline_off: false,
            unplaced: false,
            story,
            context,
            chapter: first,
            other,
        }
    }
    fn request(&self) -> CreateProposition {
        CreateProposition {
            op_id: OpId::new(),
            context_id: self.context,
            question: "Ai làm vỡ chậu cây?".into(),
            note: String::new(),
            answers: vec!["Dũng".into(), "Mèo".into()],
            participants: vec![(self.dung, "subject".into()), (self.tu, "knower".into())],
            start: place(Some(self.chapter), None),
        }
    }
    fn create(&self, r: &CreateProposition) -> Result<Uuid, AppError> {
        create_proposition(&self.vault, self, self, r, 2)
    }
    fn add(&self, q: &str) -> Uuid {
        self.create(&CreateProposition {
            question: q.into(),
            ..self.request()
        })
        .unwrap()
    }
    fn get(&self, id: Uuid) -> Proposition {
        self.try_get(id).unwrap()
    }
    fn try_get(&self, id: Uuid) -> Result<Proposition, AppError> {
        self.vault.write(DbFile::Workspace, |tx| {
            get_proposition(tx, self, self.context, id)
        })
    }
    fn list(&self, f: Filter) -> Vec<Uuid> {
        self.vault
            .write(DbFile::Workspace, |tx| {
                list_propositions(tx, self, self.context, f)
            })
            .unwrap()
            .iter()
            .map(|p| p.id)
            .collect()
    }
    fn archive(&self, id: Uuid, archived: bool) -> Result<(), AppError> {
        set_archived(
            &self.vault,
            self,
            self.context,
            &ArchiveOperation {
                op_id: OpId::new(),
                root_object_id: id,
                reason: None,
                now: 5,
            },
            archived,
        )
    }
    fn invalid(&self, r: CreateProposition, field: &str) {
        let e = self.create(&r).unwrap_err();
        assert_eq!(e.code, "input.invalid");
        assert_eq!(e.fields.unwrap()[0].field, field);
        assert!(self.vault.read_object(r.op_id.0).unwrap().is_none());
        assert_eq!(self.try_get(r.op_id.0).unwrap_err().code, "notfound.object");
    }
}
fn conflict(e: AppError, id: Uuid) {
    assert_eq!(e.code, "conflict.state");
    assert_eq!(e.detail, Some(id.to_string()));
}

// Nghiệm thu P-M40 ca 1.
#[test]
fn author_workflow() {
    let f = Fixture::new();
    let r = f.request();
    let id = f.create(&r).unwrap();
    let p = f.get(id);
    let answer = |s: &str| p.answers.iter().find(|a| a.text == s).unwrap().id;
    revise_answer(&f.vault, f.context, id, answer("Mèo"), "Con mèo mướp", 3).unwrap();
    set_final(&f.vault, f.context, id, answer("Dũng"), true).unwrap();
    for closed in [true, false] {
        set_closed(&f.vault, f.context, id, closed).unwrap();
        assert_eq!(f.get(id).closed, closed);
    }
    assert_eq!(
        f.list(Filter {
            closed: Some(false),
            subject: Some(f.dung),
            ..Default::default()
        }),
        [id]
    );
    assert!(
        f.get(id)
            .answers
            .iter()
            .any(|a| a.text == "Con mèo mướp" && a.version == 2)
    );
    assert!(
        f.get(id)
            .answers
            .iter()
            .any(|a| a.text == "Dũng" && a.is_final)
    );
}

// Nghiệm thu P-M40 ca 2.
#[test]
fn duplicate() {
    let f = Fixture::new();
    let id = f.create(&f.request()).unwrap();
    for q in ["ai  làm vỡ chậu cây", " ai làm vỡ chậu cây …?! "] {
        conflict(
            f.create(&CreateProposition {
                question: q.into(),
                ..f.request()
            })
            .unwrap_err(),
            id,
        )
    }
}

// Nghiệm thu P-M40 ca 2b.
#[test]
fn accents() {
    let f = Fixture::new();
    f.create(&f.request()).unwrap();
    f.add("Ai làm vợ chậu cây?");
}

// Nghiệm thu P-M40 ca 3.
#[test]
fn archived_duplicate() {
    let f = Fixture::new();
    f.archive(f.add("X"), true).unwrap();
    f.add("X");
}

// Nghiệm thu P-M40 ca 4.
#[test]
fn wrong_scene() {
    let f = Fixture::new();
    f.invalid(
        CreateProposition {
            start: place(Some(f.chapter), Some(f.foreign_scene)),
            ..f.request()
        },
        "start_scene_id",
    )
}

// Nghiệm thu P-M40 ca 5.
#[test]
fn chapter_required() {
    let f = Fixture::new();
    f.invalid(
        CreateProposition {
            start: place(None, Some(f.scene)),
            ..f.request()
        },
        "start_chapter_id",
    )
}

// Nghiệm thu P-M40 ca 5b.
#[test]
fn mismatch() {
    let f = Fixture::new();
    f.invalid(
        CreateProposition {
            start: place(Some(f.other), Some(f.scene)),
            ..f.request()
        },
        "start_chapter_id",
    )
}

// Nghiệm thu P-M40 ca 5c.
#[test]
fn scene_chapter() {
    let f = Fixture::new();
    let id = f
        .create(&CreateProposition {
            start: place(Some(f.chapter), Some(f.scene)),
            ..f.request()
        })
        .unwrap();
    assert_eq!(
        f.list(Filter {
            chapter: Some(f.chapter),
            ..Default::default()
        }),
        [id]
    );
}

// Nghiệm thu P-M40 ca 6.
#[test]
fn versions() {
    let f = Fixture::new();
    let id = f.add("X");
    let a = f.get(id).answers[0].id;
    for text in ["2", "3"] {
        revise_answer(&f.vault, f.context, id, a, text, 3).unwrap();
    }
    assert!(
        f.get(id)
            .answers
            .iter()
            .any(|x| x.version == 3 && x.text == "3")
    );
    assert_eq!(
        f.vault
            .read(DbFile::Workspace, |c| Ok(c.query_row(
                "SELECT count(*) FROM prop_answers WHERE answer_id=?1",
                [a.as_bytes()],
                |r| r.get::<_, i64>(0)
            )?))
            .unwrap(),
        3
    );
}

// Nghiệm thu P-M40 ca 6b.
#[test]
fn final_copied() {
    let f = Fixture::new();
    let id = f.add("X");
    let a = f
        .get(id)
        .answers
        .into_iter()
        .find(|a| a.text == "Dũng")
        .unwrap()
        .id;
    set_final(&f.vault, f.context, id, a, true).unwrap();
    revise_answer(&f.vault, f.context, id, a, "Lê Dũng", 4).unwrap();
    assert!(
        f.get(id)
            .answers
            .iter()
            .any(|x| x.version == 2 && x.is_final)
    );
}

// Nghiệm thu P-M40 ca 7.
#[test]
fn merged() {
    let f = Fixture::new();
    let mut r = f.request();
    r.participants[0].0 = f.old;
    let id = f.create(&r).unwrap();
    assert!(f.get(id).participants.contains(&(f.dung, "subject".into())));
}

// Nghiệm thu P-M40 ca 8.
#[test]
fn foreign() {
    let f = Fixture::new();
    let mut r = f.request();
    r.participants[1].0 = f.foreign;
    f.invalid(r, "subject_id")
}

// Nghiệm thu P-M40 ca 9.
#[test]
fn retry() {
    let f = Fixture::new();
    let mut r = f.request();
    let id = f.create(&r).unwrap();
    assert_eq!(id, r.op_id.0);
    assert_eq!(f.create(&r).unwrap(), id);
    assert_eq!(f.list(Filter::default()), [id]);
    r.answers.pop();
    assert_eq!(f.create(&r).unwrap_err().code, "conflict.state");
}

// Nghiệm thu P-M40 ca 10.
#[test]
fn disabled() {
    let f = Fixture::new();
    let id = f.add("X");
    feature(&f.vault, f.story, "wiki.prop", false);
    let e = f.create(&f.request()).unwrap_err();
    assert_eq!(e.code, "module.off");
    assert_eq!(e.detail.as_deref(), Some("wiki.prop"));
    assert_eq!(f.list(Filter::default()), [id]);
}

// Nghiệm thu P-M40 ca 11.
#[test]
fn restore() {
    let f = Fixture::new();
    let id = f.add("X");
    let p = f.get(id);
    f.archive(id, true).unwrap();
    assert!(f.list(Filter::default()).is_empty());
    f.archive(id, false).unwrap();
    assert_eq!(f.list(Filter::default()), [id]);
    assert_eq!(p, f.get(id));
}

// Nghiệm thu P-M40 ca 12.
#[test]
fn filters() {
    let f = Fixture::new();
    let x = f.add("X");
    let y = f
        .create(&CreateProposition {
            participants: vec![],
            question: "Y".into(),
            start: place(Some(f.other), None),
            ..f.request()
        })
        .unwrap();
    set_closed(&f.vault, f.context, y, true).unwrap();
    let mut ids = [x, y];
    ids.sort();
    assert_eq!(f.list(Filter::default()), ids);
    assert_eq!(
        f.list(Filter {
            closed: Some(true),
            ..Default::default()
        }),
        [y]
    );
    assert_eq!(
        f.list(Filter {
            subject: Some(f.tu),
            ..Default::default()
        }),
        [x]
    );
    assert_eq!(
        f.list(Filter {
            chapter: Some(f.other),
            ..Default::default()
        }),
        [y]
    );
}

// Nghiệm thu P-M40 ca 13.
#[test]
fn restore_conflict() {
    let f = Fixture::new();
    let x = f.add("X");
    f.archive(x, true).unwrap();
    let y = f.add("x?");
    conflict(f.archive(x, false).unwrap_err(), y);
    assert_eq!(f.list(Filter::default()), [y]);
}

// Nghiệm thu P-M40 ca 14.
#[test]
fn edit_conflict() {
    let f = Fixture::new();
    let y = f.add("Y");
    let z = f.add("Z");
    conflict(edit_question(&f.vault, f.context, y, "z!").unwrap_err(), z);
    assert_eq!(f.get(y).question, "Y");
}

#[test]
fn rejected_answer_rolls_back_the_whole_request() {
    let f = Fixture::new();
    let mut r = f.request();
    r.answers.push(" Chưa RÕ ".into());
    f.invalid(r, "answer_text");
    assert!(f.list(Filter::default()).is_empty());
}

#[test]
fn independent_roles_and_answer_retries() {
    let f = Fixture::new();
    let id = f.add("X");
    let op = OpId::new();
    for _ in 0..2 {
        add_participant(&f.vault, &f, f.context, id, f.dung, "witness").unwrap();
        add_answer(&f.vault, f.context, id, op, "Bà Tư", 3).unwrap();
    }
    assert_eq!(f.get(id).participants.len(), 3);
    assert_eq!(f.get(id).answers.len(), 3);
    remove_participant(&f.vault, f.context, id, f.dung, "witness").unwrap();
    assert!(f.get(id).participants.contains(&(f.dung, "subject".into())));
    assert_eq!(f.get(id).participants.len(), 2);
    let err = revise_answer(&f.vault, f.context, id, op.0, "chua ro", 4).unwrap_err();
    assert_eq!(err.code, "input.invalid");
    assert!(
        f.get(id)
            .answers
            .iter()
            .any(|a| a.text == "Bà Tư" && a.version == 1)
    );
}

#[test]
fn wiki_disabled_blocks_existing_writes() {
    let f = Fixture::new();
    let id = f.add("X");
    feature(&f.vault, f.story, "wiki.prof", false);
    let e = set_closed(&f.vault, f.context, id, true).unwrap_err();
    assert_eq!(e.code, "module.off");
    assert_eq!(e.detail.as_deref(), Some("wiki.prof"));
    assert!(!f.get(id).closed);
}

#[test]
fn nfc_and_unicode_punctuation() {
    use unicode_normalization::UnicodeNormalization;
    let f = Fixture::new();
    let id = f.add("Vỡ chậu");
    conflict(
        f.create(&CreateProposition {
            question: "VỠ chậu。".nfd().collect(),
            ..f.request()
        })
        .unwrap_err(),
        id,
    );
}

#[test]
fn fallback_chapter_when_off_or_unplaced() {
    let mut f = Fixture::new();
    for off in [false, true] {
        f.timeline_off = off;
        f.unplaced = !off;
        let id = f
            .create(&CreateProposition {
                question: format!("Question {off}"),
                start: place(Some(f.other), Some(f.scene)),
                ..f.request()
            })
            .unwrap();
        let p = f.get(id);
        assert_eq!((p.scene, p.chapter), (Some(f.scene), Some(f.other)));
    }
}

#[test]
fn retry_rejects_changed_role_or_start() {
    let f = Fixture::new();
    let mut r = f.request();
    f.create(&r).unwrap();
    r.start = NarrativePlace::Chapter(f.other);
    assert_eq!(f.create(&r).unwrap_err().code, "conflict.state");
    r.start = NarrativePlace::Chapter(f.chapter);
    r.participants[0].1 = "asker".into();
    assert_eq!(f.create(&r).unwrap_err().code, "conflict.state");
}

#[test]
fn changed_retry_with_foreign_subject_is_still_a_conflict() {
    let f = Fixture::new();
    let mut r = f.request();
    let id = f.create(&r).unwrap();
    let original = f.get(id);
    r.participants[0].0 = f.foreign;
    conflict(f.create(&r).unwrap_err(), id);
    assert_eq!(f.get(id), original);
}

// Nghiệm thu P-M40 ca 9, hồi quy theo quyết định trên PR #530.
#[test]
fn reordered_retry_preserves_multiplicity_and_resolved_roles() {
    let f = Fixture::new();
    let mut r = f.request();
    r.answers.push("Dũng".into());
    r.participants.push((f.old, "subject".into()));
    r.participants.push((f.dung, "knower".into()));
    let id = f.create(&r).unwrap();
    let initial = f.get(id);
    assert_eq!(initial.answers.len(), 3);
    assert_eq!(initial.participants.len(), 3);

    r.answers.swap(0, 1);
    r.participants.remove(2);
    r.participants.reverse();
    assert_eq!(f.create(&r).unwrap(), id);
    assert_eq!(f.get(id), initial);

    r.answers.pop();
    conflict(f.create(&r).unwrap_err(), id);
    assert_eq!(f.get(id), initial);
}

// Nghiệm thu P-M40 B1: scene_get thấy cảnh nhưng thứ tự kể chỉ còn Chương.
#[test]
fn filtered_scene_cannot_borrow_a_chapter() {
    let mut f = Fixture::new();
    for planning in [ScenePlanning::Cut, ScenePlanning::Written] {
        f.filtered = Some(planning);
        for chapter in [f.other, f.chapter] {
            f.invalid(
                CreateProposition {
                    start: place(Some(chapter), Some(f.scene)),
                    ..f.request()
                },
                "start_scene_id",
            );
        }
    }
}

// Nghiệm thu P-M40 ca 12: ID nhỏ hơn nhưng tạo muộn hơn phải đứng sau.
#[test]
fn creation_time_precedes_id() {
    let f = Fixture::new();
    let mut ids = [OpId::new(), OpId::new()];
    ids.sort();
    let create = |op_id, question: &str, now| {
        create_proposition(
            &f.vault,
            &f,
            &f,
            &CreateProposition {
                op_id,
                question: question.into(),
                ..f.request()
            },
            now,
        )
        .unwrap()
    };
    let later = create(ids[0], "Y", 3);
    let earlier = create(ids[1], "X", 2);
    assert_eq!(f.list(Filter::default()), [earlier, later]);
}

mod turns;
