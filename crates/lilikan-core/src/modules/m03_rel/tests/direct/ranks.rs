//! P-M54 · Kho thật và hai cổng đọc kiểm soát được.
use super::*;
use crate::{common::id::ChapterId, contracts::timeline::v1::*, foundation::n1_vault::archive};

struct Line(Uuid, [Uuid; 2]);
impl TimelineProvider<Transaction<'_>> for Line {
    fn narrative_units(
        &self,
        tx: &Transaction,
        q: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        let mut stmt = tx.prepare(
            "SELECT chapter_id FROM chapter_placements JOIN objects ON object_id=chapter_id WHERE
            context_id=? AND lifecycle='active' ORDER BY sort_key",
        )?;
        let mut units = vec![];
        for row in stmt.query_map([q.context_id.to_bytes()], |r| r.get(0))? {
            let c = ChapterId::from_bytes(row?);
            let scenes = if c.0 == self.0 {
                self.1.map(Some).to_vec()
            } else {
                vec![None]
            };
            for scene in scenes {
                units.push(NarrativeUnit {
                    chapter_id: Some(c),
                    scene_id: scene,
                    index: ((units.len() + 1) as u64).try_into().unwrap(),
                    kind: if scene.is_some() {
                        NarrativeUnitKind::Scene
                    } else {
                        NarrativeUnitKind::Chapter
                    },
                });
            }
        }
        Ok(units)
    }
    fn scene_get(&self, _: &Transaction, _: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        unreachable!()
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        unreachable!()
    }
}
fn flag(tx: &Transaction, f: &Fixture, key: &str, on: bool) {
    tx.execute(
        "INSERT OR REPLACE INTO
            feature_overrides(target_id,target_kind,feature_key,enabled,updated_utc_ms)
            VALUES(?,'story',?,?,1)",
        params![f.scope.as_bytes(), key, on],
    )
    .unwrap();
}
// Nghiệm thu P-M54 ca 2, 3, 11, 17: kiểm trực tiếp các ràng buộc.
#[test]
fn holding_constraints() {
    let f = Fixture::new();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let s = Uuid::new_v4();
            create_object(tx, s, "rel_rank_system", Some(f.scope), 1)?;
            let sql =
                "INSERT INTO rel_rank_systems(system_id,scope_id,name,applies_to,created_utc_ms)
            VALUES(?,?,'S','character',1)";
            tx.execute(sql, params![s.as_bytes(), f.scope.as_bytes()])?;
            tx.execute(
                "INSERT INTO rel_ranks(system_id,rank_id,name,sort) VALUES(?,'a','A',1)",
                [s.as_bytes()],
            )?;
            let sql = "INSERT INTO rel_rank_holdings
            VALUES(randomblob(16),?,?,?,NULL,?,'wiki_profile',?,?,NULL,NULL)";
            let insert = |sys: Uuid, r: Option<&str>, mode: &str, c: Option<Uuid>| {
                let owner = f.wiki.0[0].as_bytes();
                let chapter = c.map(|v| *v.as_bytes());
                tx.execute(
                    sql,
                    params![
                        f.context.as_bytes(),
                        sys.as_bytes(),
                        r,
                        owner,
                        mode,
                        chapter
                    ],
                )
            };
            let chapter = Some(f.chapters[4]);
            assert!(insert(s, Some("a"), "chapter", chapter).is_ok());
            assert!(insert(s, Some("a"), "unknown", None).is_ok());
            assert!(insert(s, Some("a"), "chapter", chapter).is_err());
            assert!(insert(s, Some("a"), "unknown", None).is_err());
            insert(s, None, "chapter", Some(f.chapters[8]))?;
            let error = insert(Uuid::new_v4(), None, "unknown", None).unwrap_err();
            let expected = rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY;
            assert!(
                matches!(error,rusqlite::Error::SqliteFailure(e,_) if e.extended_code==expected)
            );
            assert!(insert(s, Some("a"), "unknown", chapter).is_err());
            Ok(())
        })
        .unwrap();
}
fn levels(ids: &[&str]) -> Vec<RankInput> {
    ids.iter()
        .map(|id| RankInput {
            rank_id: id.to_string(),
            name: id.to_uppercase(),
        })
        .collect()
}

fn exercise(case: u8) {
    let f = Fixture::new();
    let line = Line(f.chapters[2], [Uuid::new_v4(), Uuid::new_v4()]);
    let h = f.wiki.0[0];
    let c = |i: usize| Bound::Chapter(f.chapters[i - 1]);
    let scene = |i: usize| Bound::Scene(line.1[i - 1]);
    let s = f
        .vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.stat", true);
            flag(tx, &f, "tl.lin", true);
            for id in line.1 {
                create_object(tx, id, "tl_scene", Some(f.scope), 1)?;
            }
            let a = Ranks::new(tx, &f.wiki, &line);
            let s = a.create_rank_system(OpId::new(), f.scope, "Cultivation", "character", 1)?;
            a.set_ranks(s, &levels(&["a", "b", "c"]))?;
            let add = |holder, r: Option<&str>, from| {
                a.hold_rank(OpId::new(), f.context, s, holder, r, from)
            };
            let at = |unit| a.rank_at(f.context, s, h, unit);
            let check = |unit, r: &str, u| {
                let v = at(unit).unwrap();
                assert_eq!(v.rank_id.as_deref(), Some(r));
                assert_eq!(v.uncertain, u);
            };
            let conflict = |e: AppError| assert_eq!(e.code, "conflict.state");
            let first = add(h, Some("a"), c(2))?;
            match case {
                1 => {
                    add(h, Some("b"), c(5))?;
                    add(h, None, c(9))?;
                }
                2 => {
                    add(h, Some("b"), c(5))?;
                    conflict(add(h, Some("b"), c(5)).unwrap_err());
                }
                3 => {
                    add(h, Some("c"), Bound::Unknown)?;
                    conflict(add(h, None, Bound::Unknown).unwrap_err());
                    check(c(1), "c", false);
                }
                4 => {
                    add(h, Some("b"), c(5))?;
                    let before = rows(tx, "SELECT * FROM rel_rank_holdings ORDER BY holding_id");
                    tx.execute(
                        "UPDATE chapter_placements SET sort_key='a' WHERE chapter_id=?",
                        [f.chapters[4].as_bytes()],
                    )?;
                    check(c(2), "a", false);
                    check(c(5), "b", false);
                    assert_eq!(
                        before,
                        rows(tx, "SELECT * FROM rel_rank_holdings ORDER BY holding_id")
                    );
                }
                5 | 6 | 18 => {
                    add(h, Some("b"), scene(2))?;
                    if case == 5 {
                        check(scene(1), "a", false);
                        check(scene(2), "b", false);
                    } else {
                        flag(tx, &f, "tl.lin", false);
                        if case == 6 {
                            check(c(4), "a", true);
                        } else {
                            let e = at(scene(2)).unwrap_err();
                            assert_eq!(e.code, "module.off");
                            assert_eq!(e.detail.as_deref(), Some("tl.lin"));
                        }
                    }
                }
                7 => {
                    add(h, Some("b"), c(5))?;
                    conflict(a.set_ranks(s, &levels(&["a"])).unwrap_err());
                    let mut input = levels(&["b", "a"]);
                    input[0].name = "New".into();
                    a.set_ranks(s, &input)?;
                    assert_eq!(a.list_rank_systems(f.scope)?[0].ranks, input);
                    check(c(5), "b", false);
                    let key = |id: &str| RankRef {
                        system_id: s,
                        rank_id: id.into(),
                    };
                    assert_eq!(a.compare_ranks(key("b"), key("a"))?, RankOrder::Less);
                }
                8 => {
                    let e = add(f.wiki.0[4], Some("b"), c(5)).unwrap_err();
                    assert_eq!(e.fields.unwrap()[0].reason_key, "profile_type_mismatch");
                }
                9 => {
                    let other =
                        a.create_rank_system(OpId::new(), f.scope, "Medicine", "place", 1)?;
                    a.set_ranks(other, &levels(&["d"]))?;
                    assert_eq!(
                        a.compare_ranks(
                            RankRef {
                                system_id: s,
                                rank_id: "c".into()
                            },
                            RankRef {
                                system_id: other,
                                rank_id: "d".into()
                            }
                        )?,
                        RankOrder::CrossSystem
                    );
                }
                10 => {
                    add(h, None, c(7))?;
                    add(f.wiki.0[5], Some("b"), c(2))?;
                    let all = a.ranks_at(f.context, s, c(7))?;
                    assert!(!all.uncertain);
                    assert_eq!(all.groups.len(), 3);
                    assert!(all.groups[0].holders.is_empty());
                    assert_eq!(all.groups[1].holders, [f.wiki.0[1]]);
                }
                12 => {
                    flag(tx, &f, "wiki.stat", false);
                    let e = add(h, None, c(5)).unwrap_err();
                    assert_eq!(e.code, "module.off");
                    assert_eq!(e.detail.as_deref(), Some("wiki.stat"));
                    check(c(7), "a", false);
                }
                13 => {
                    let id = add(h, Some("b"), c(5))?;
                    for on in [true, false] {
                        flag(tx, &f, "tl.lin", on);
                        let mut req = archive::ArchiveOperation {
                            root_object_id: f.chapters[4],
                            op_id: OpId::new(),
                            reason: None,
                            now: 2,
                        };
                        archive::archive(tx, &req, &[])?;
                        check(c(7), "a", true);
                        let history = a.rank_history(f.context, h)?;
                        assert_eq!(history[1].holding_id, id);
                        assert!(history[1].position.is_none());
                        req.op_id = OpId::new();
                        archive::restore(tx, &req, |_, _| Ok(()))?;
                        check(c(7), "b", false);
                    }
                }
                14 => {
                    let retry = |rank| a.hold_rank(OpId(first), f.context, s, h, rank, c(2));
                    assert_eq!(retry(Some("a"))?, first);
                    conflict(retry(None).unwrap_err());
                    conflict(
                        a.hold_rank(OpId(first), f.context, s, f.wiki.0[4], Some("a"), c(2))
                            .unwrap_err(),
                    );
                    assert_eq!(a.rank_history(f.context, h)?.len(), 1);
                }
                15 => {
                    a.set_rank_system_archived(s, true, OpId::new(), 2)?;
                    for e in [
                        add(h, None, c(5)).unwrap_err(),
                        a.rename_rank_system(s, "Changed").unwrap_err(),
                        a.set_ranks(s, &[]).unwrap_err(),
                        a.delete_holding(first).unwrap_err(),
                    ] {
                        assert_eq!(e.code, "notfound.archived");
                    }
                    assert!(a.list_rank_systems(f.scope)?[0].archived);
                    check(c(7), "a", false);
                    a.set_rank_system_archived(s, false, OpId::new(), 3)?;
                }
                16 => {
                    let e = add(h, None, Bound::World(1.)).unwrap_err();
                    assert_eq!(e.code, "input.invalid");
                    assert_eq!(e.fields.unwrap()[0].reason_key, "mode_not_supported");
                    archive::archive(
                        tx,
                        &archive::ArchiveOperation {
                            root_object_id: f.chapters[4],
                            op_id: OpId::new(),
                            reason: None,
                            now: 2,
                        },
                        &[],
                    )?;
                    let e = add(h, None, c(5)).unwrap_err();
                    assert_eq!(e.code, "notfound.archived");
                    assert_eq!(e.detail.as_deref(), Some("from"));
                }
                19 => {
                    add(h, Some("c"), scene(1))?;
                    add(h, Some("b"), c(3))?;
                    check(c(3), "c", false);
                }
                21 => {
                    assert_eq!(
                        a.create_rank_system(OpId(s), f.scope, "Cultivation", "character", 2)?,
                        s
                    );
                }
                22 => {
                    assert_eq!(at(Bound::Unknown).unwrap_err().code, "input.invalid");
                    let scene = Uuid::new_v4();
                    create_object(tx, scene, "tl_scene", Some(f.scope), 1)?;
                    add(h, Some("b"), Bound::Scene(scene))?;
                    check(c(7), "a", true);
                    assert_eq!(at(Bound::Scene(scene)).unwrap_err().code, "notfound.object");
                }
                23 => {
                    flag(tx, &f, "wiki.rel", false);
                    add(h, None, c(3))?;
                    flag(tx, &f, "wiki.prof", false);
                    assert_eq!(
                        a.delete_holding(first).unwrap_err().detail.as_deref(),
                        Some("wiki.prof")
                    );
                }
                _ => {
                    a.edit_holding(first, Some("b"), c(4))?;
                    check(c(5), "b", false);
                    a.delete_holding(first)?;
                    assert!(at(c(7))?.holding_id.is_none());
                }
            }
            Ok(s)
        })
        .unwrap();
    if case == 1 {
        drop(f.vault);
        let vault = f._dir.open();
        vault
            .write(DbFile::Workspace, |tx| {
                let a = Ranks::new(tx, &f.wiki, &line);
                let at = |i| a.rank_at(f.context, s, h, c(i));
                assert!(at(1)?.holding_id.is_none());
                assert_eq!(at(7)?.rank_id.as_deref(), Some("b"));
                let exit = at(10)?;
                assert!(exit.holding_id.is_some() && exit.rank_id.is_none());
                Ok(())
            })
            .unwrap();
    }
}
// Nghiệm thu P-M54 ca 1.
#[test]
fn reopen() {
    exercise(1)
}
// Nghiệm thu P-M54 ca 2.
#[test]
fn duplicate_chapter() {
    exercise(2)
}
// Nghiệm thu P-M54 ca 3.
#[test]
fn duplicate_unknown() {
    exercise(3)
}
// Nghiệm thu P-M54 ca 4.
#[test]
fn reorder() {
    exercise(4)
}
// Nghiệm thu P-M54 ca 5.
#[test]
fn scenes() {
    exercise(5)
}
// Nghiệm thu P-M54 ca 6.
#[test]
fn fallback() {
    exercise(6)
}
// Nghiệm thu P-M54 ca 7.
#[test]
fn replace() {
    exercise(7)
}
// Nghiệm thu P-M54 ca 8.
#[test]
fn wrong_type() {
    exercise(8)
}
// Nghiệm thu P-M54 ca 9.
#[test]
fn cross_system() {
    exercise(9)
}
// Nghiệm thu P-M54 ca 10.
#[test]
fn groups() {
    exercise(10)
}
// Nghiệm thu P-M54 ca 12.
#[test]
fn disabled() {
    exercise(12)
}
// Nghiệm thu P-M54 ca 13.
#[test]
fn restore_chapter() {
    exercise(13)
}
// Nghiệm thu P-M54 ca 14.
#[test]
fn retry() {
    exercise(14)
}
// Nghiệm thu P-M54 ca 15.
#[test]
fn archived_system() {
    exercise(15)
}
// Nghiệm thu P-M54 ca 16.
#[test]
fn invalid_start() {
    exercise(16)
}
// Nghiệm thu P-M54 ca 18.
#[test]
fn disabled_scene() {
    exercise(18)
}
// Nghiệm thu P-M54 ca 19.
#[test]
fn ties() {
    exercise(19)
}
// Nghiệm thu P-M54 ca bổ sung sửa và xóa.
#[test]
fn edit_delete() {
    exercise(20)
}
// Nghiệm thu P-M54 bổ sung MHT-06, tạo hệ.
#[test]
fn retry_create() {
    exercise(21)
}
// Nghiệm thu P-M54 bất biến 1, cảnh chưa có bản văn.
#[test]
fn unplaced_scene() {
    exercise(22)
}
// Nghiệm thu P-M54 công tắc ghi độc lập wiki.rel.
#[test]
fn feature_gates() {
    exercise(23)
}
