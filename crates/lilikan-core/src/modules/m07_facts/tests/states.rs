//! Nghiệm thu P-M47 trên kho thật với thứ tự lấy từ N2.
use super::super::*;
use super::{TestWorkspace, create_object, run_write};
use crate::{
    common::id::OpId,
    contracts::{timeline::v1::*, wiki::v1::*},
    foundation::{n2_library::*, n6_framework::configuration::*},
};
use Bound::*;
mod cases;
mod change_cases;
mod conversion_cases;
mod grid_cases;
mod history_cases;
mod many_cases;
mod neighbour_cases;
mod query_cases;
mod reach_cases;
mod recheck_cases;
mod relation_cases;
mod removal_cases;
use rusqlite::params;

struct Fixture {
    context: ContextId,
    chapters: [ChapterId; 5],
    scenes: [Uuid; 2],
    profile: Uuid,
    old: Uuid,
    off: bool,
    deleted: bool,
    archived: bool,
    // Hồ sơ `old` chưa gộp vào `profile`.
    apart: bool,
    // Cảnh thứ ba của Ch 2, khi bộ thử cần một chỗ nằm giữa Chương.
    third: Option<Uuid>,
    extra: usize,
}

impl WikiProvider<Transaction<'_>> for Fixture {
    fn resolve(&self, _: &Transaction, r: ResolveRequest) -> Result<Uuid, AppError> {
        Ok(self.target(r.id))
    }
    fn profile_get(
        &self,
        _: &Transaction,
        r: ProfileGetRequest,
    ) -> Result<ProfileGetResult, AppError> {
        assert!((1..=500).contains(&r.ids.len()));
        Ok(ProfileGetResult {
            profiles: r
                .ids
                .into_iter()
                .map(|id| ProfileCard {
                    id: self.target(id),
                    title: "Cha Hạnh".into(),
                    summary: None,
                    types: vec![],
                    names: vec![],
                    lifecycle: if self.archived && id == self.profile {
                        Lifecycle::Archived
                    } else {
                        Lifecycle::Active
                    },
                    gender: None,
                    redirected_from: (id != self.target(id)).then_some(id),
                })
                .collect(),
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
    // Đọc bảng thật như Wiki, để bộ thử đặt cờ và giá trị chung bằng SQL.
    fn many_value_codes(
        &self,
        tx: &Transaction,
        r: ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        assert!((1..=200).contains(&r.codes.len()));
        let mut many = vec![];
        for code in r.codes {
            let found = tx
                .prepare("SELECT 1 FROM wiki_attribute_defs WHERE scope_id=? AND attribute_code=? AND many=1")?
                .exists(params![r.scope_id.as_bytes(), code])?;
            if found {
                many.push(code);
            }
        }
        Ok(many)
    }
    fn base_values(
        &self,
        tx: &Transaction,
        r: BaseValuesRequest,
    ) -> Result<Vec<BaseValue>, AppError> {
        assert!((1..=500).contains(&r.profile_ids.len()) && (1..=200).contains(&r.codes.len()));
        let mut values = vec![];
        for &profile_id in &r.profile_ids {
            for code in &r.codes {
                let value: Option<String> = tx
                    .query_row(
                        "SELECT value FROM wiki_attributes WHERE profile_id=? AND attribute_code=?",
                        params![profile_id.as_bytes(), code],
                        |r| r.get(0),
                    )
                    .optional()?;
                values.extend(value.map(|value| BaseValue {
                    profile_id,
                    attribute_code: code.clone(),
                    value: serde_json::from_str(&value).unwrap(),
                }));
            }
        }
        Ok(values)
    }
}

impl TimelineProvider<Transaction<'_>> for Fixture {
    fn scenes_of_chapters(
        &self,
        _: &Transaction,
        _: ContextId,
        chapters: &[ChapterId],
    ) -> Result<Vec<Uuid>, AppError> {
        Ok(if chapters.contains(&self.chapters[1]) {
            self.scenes.to_vec()
        } else {
            vec![]
        })
    }
    fn scene_get(&self, _: &Transaction, _: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        unreachable!()
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        unreachable!()
    }
    fn narrative_units(
        &self,
        tx: &Transaction,
        r: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        let request = UnitPlacesRequest {
            context_id: r.context_id,
        };
        let mut places = self.unit_places(tx, request)?;
        places.retain(|place| !place.archived);
        Ok(places.into_iter().map(|place| place.unit).collect())
    }
    // Như Timeline thật: Chương ở Lưu trữ giữ chỗ mà không chiếm chỉ số.
    fn unit_places(
        &self,
        tx: &Transaction,
        r: UnitPlacesRequest,
    ) -> Result<Vec<UnitPlace>, AppError> {
        assert_eq!(r.context_id, self.context);
        if self.off {
            return Err(AppError::new("contract.provider_off"));
        }
        let mut places = vec![];
        let mut index = 1_u64;
        let mut stmt = tx.prepare(
            "SELECT chapter_id,lifecycle='archived' FROM chapter_placements
             JOIN objects ON object_id=chapter_id WHERE context_id=? ORDER BY sort_key",
        )?;
        for row in stmt.query_map([self.context.to_bytes()], |row| {
            Ok((row.get::<_, [u8; 16]>(0)?, row.get::<_, bool>(1)?))
        })? {
            let (ch, archived) = row?;
            let ch = ChapterId::from_bytes(ch);
            let mut add = |scene: Option<Uuid>| {
                places.push(UnitPlace {
                    unit: NarrativeUnit {
                        index: index.try_into().unwrap(),
                        chapter_id: Some(ch),
                        scene_id: scene,
                        kind: if scene.is_some() {
                            NarrativeUnitKind::Scene
                        } else {
                            NarrativeUnitKind::Chapter
                        },
                    },
                    archived,
                });
                index += u64::from(!archived);
            };
            if ch == self.chapters[1] {
                add(Some(self.scenes[0]));
                if !self.deleted {
                    add(Some(self.scenes[1]))
                }
                if self.third.is_some() {
                    add(self.third)
                }
            } else {
                add(None)
            }
        }
        for n in index..index + self.extra as u64 {
            places.push(UnitPlace {
                unit: NarrativeUnit {
                    index: n.try_into().unwrap(),
                    // ID suy từ vị trí để mọi lượt đọc thấy cùng một dãy.
                    chapter_id: Some(ChapterId(Uuid::from_u128(n.into()))),
                    scene_id: None,
                    kind: NarrativeUnitKind::Chapter,
                },
                archived: false,
            });
        }
        Ok(places)
    }
}

impl Fixture {
    fn target(&self, id: Uuid) -> Uuid {
        if id == self.old && !self.apart {
            self.profile
        } else {
            id
        }
    }
    fn facts<'a, 'db>(&'a self, tx: &'a Transaction<'db>) -> Facts<'a, 'db> {
        Facts {
            tx,
            timeline: self,
            wiki: self,
            context_id: self.context,
            profile_id: self.profile,
            attribute_code: "nghe",
        }
    }
    fn c(&self, n: usize) -> Bound {
        Chapter(self.chapters[n - 1])
    }
    fn s(&self, n: usize) -> Bound {
        Scene(self.scenes[n - 1])
    }
}

fn check(test: impl FnOnce(&Transaction, &mut Fixture)) {
    with_story(|vault, _, f| {
        run_write(vault, |tx| {
            test(tx, f);
            Ok(())
        })
    })
}

fn with_story(test: impl FnOnce(&super::Vault, crate::common::id::StoryId, &mut Fixture)) {
    let (_dir, vault, story, mut f) = story_fixture();
    test(&vault, story, &mut f)
}

fn story_fixture() -> (
    TestWorkspace,
    super::Vault,
    crate::common::id::StoryId,
    Fixture,
) {
    let dir = TestWorkspace::new();
    let vault = dir.open();
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let context = lib_story_get(&vault, LibStoryGetReq { story_id: story })
        .unwrap()
        .context_id;
    for key in ["wiki.prof", "tl.lin", "wiki.time"] {
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: ScopeTarget::Story(story),
                change: ModuleChange::Feature {
                    feature_key: key.into(),
                    enabled: true.into(),
                },
            },
            1,
        )
        .unwrap();
    }
    let chapters = std::array::from_fn(|i| {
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
        run_write(&vault, |tx| {
            tx.execute(
                "UPDATE chapters SET title=? WHERE chapter_id=?",
                params![format!("Ch {}", i + 1), id.to_bytes()],
            )?;
            Ok(())
        });
        id
    });
    let f = run_write(&vault, |tx| {
        let object = |kind| {
            let id = Uuid::new_v4();
            create_object(tx, id, kind, Some(story.0), 1).unwrap();
            id
        };
        let f = Fixture {
            context,
            chapters,
            scenes: [object("tl_scene"), object("tl_scene")],
            profile: object("wiki_profile"),
            old: object("wiki_profile"),
            off: false,
            deleted: false,
            archived: false,
            apart: false,
            third: None,
            extra: 0,
        };
        Ok(f)
    });
    (dir, vault, story, f)
}
const A: &str = r#""chài lưới""#;
const B: &str = r#""buôn ghe""#;
fn val(v: &str) -> Status {
    Status::Value(serde_json::from_str(v).unwrap())
}

fn rows(tx: &Transaction) -> Vec<Vec<rusqlite::types::Value>> {
    let mut q = tx
        .prepare("SELECT * FROM moc_fact_states ORDER BY fact_id")
        .unwrap();
    let n = q.column_count();
    q.query_map([], |r| {
        (0..n)
            .map(|i| r.get(i))
            .collect::<rusqlite::Result<Vec<_>>>()
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

/// Giờ gỡ và lý do gỡ là hai cột cuối bảng.
fn removal(row: &[rusqlite::types::Value]) -> [&rusqlite::types::Value; 2] {
    let [.., at, reason] = row else {
        unreachable!()
    };
    [at, reason]
}

// Hàng đang dùng.
fn live_rows(tx: &Transaction) -> Vec<Vec<rusqlite::types::Value>> {
    let mut rows = rows(tx);
    rows.retain(|row| removal(row)[0] == &rusqlite::types::Value::Null);
    rows
}

impl Facts<'_, '_> {
    fn at(&self, b: Bound) -> Status {
        self.state_at(b, Phase::During).unwrap().status
    }
    fn seed(&self, v: &str, start: Bound, end: Bound) -> Uuid {
        let id = Uuid::new_v4();
        let parts = |b| match b {
            Chapter(c) => ("chapter", Some(c.to_bytes()), None),
            Scene(s) => ("scene", None, Some(*s.as_bytes())),
            Unknown => ("unknown", None, None),
            Ongoing => ("ongoing", None, None),
            _ => unreachable!(),
        };
        let (m, c, s) = parts(start);
        let (n, d, t) = parts(end);
        self.tx
            .execute(
                "INSERT INTO moc_fact_states
                (fact_id, context_id, profile_id, profile_kind, attribute_code, value,
                 start_mode, start_chapter_id, start_scene_id,
                 end_mode, end_chapter_id, end_scene_id, basis_code, created_utc_ms)
             VALUES (?, ?, ?, 'wiki_profile', ?, ?, ?, ?, ?, ?, ?, ?, 'author', 1)",
                params![
                    id.as_bytes(),
                    self.context_id.to_bytes(),
                    self.profile_id.as_bytes(),
                    self.attribute_code,
                    v,
                    m,
                    c,
                    s,
                    n,
                    d,
                    t
                ],
            )
            .unwrap();
        id
    }
}
