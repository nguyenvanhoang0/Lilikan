//! P-M54 · Kho thật và hai cổng đọc kiểm soát được.
use super::*;
use crate::{common::id::ChapterId, contracts::timeline::v1::*, foundation::n1_vault::archive};

pub(super) struct Line(pub(super) Uuid, pub(super) [Uuid; 2]);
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
                    continued_scene_id: None,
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
pub(super) fn flag(tx: &Transaction, f: &Fixture, key: &str, on: bool) {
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
            VALUES(randomblob(16),?,?,?,NULL,?,'wiki_profile',?,?,NULL,NULL,0)";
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
const A: &str = "00000000-0000-4000-8000-000000000001";
const B: &str = "00000000-0000-4000-8000-000000000002";
const C: &str = "00000000-0000-4000-8000-000000000003";
const D: &str = "00000000-0000-4000-8000-000000000004";
fn levels(ids: &[&str]) -> Vec<RankInput> {
    ids.iter()
        .map(|id| RankInput {
            rank_id: id.to_string(),
            name: format!("Rank {id}"),
        })
        .collect()
}

fn exercise(case: u16) {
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
            a.set_ranks(s, &levels(&[A, B, C]))?;
            let add = |holder, r: Option<&str>, from| {
                a.hold_rank(OpId::new(), f.context, s, holder, r, from, false)
            };
            let at = |unit| a.rank_at(f.context, s, h, unit);
            let check = |unit, r: &str, u| {
                let v = at(unit).unwrap();
                assert_eq!(v.rank_id.as_deref(), Some(r));
                assert_eq!(v.uncertain, u);
            };
            let conflict = |e: AppError| assert_eq!(e.code, "conflict.state");
            let first = add(h, Some(A), c(2))?;
            match case {
                1 => {
                    add(h, Some(B), c(5))?;
                    add(h, None, c(9))?;
                }
                2 => {
                    add(h, Some(B), c(5))?;
                    conflict(add(h, Some(B), c(5)).unwrap_err());
                }
                3 => {
                    add(h, Some(C), Bound::Unknown)?;
                    conflict(add(h, None, Bound::Unknown).unwrap_err());
                    check(c(1), C, false);
                }
                4 => {
                    add(h, Some(B), c(5))?;
                    let before = rows(tx, "SELECT * FROM rel_rank_holdings ORDER BY holding_id");
                    tx.execute(
                        "UPDATE chapter_placements SET sort_key='a' WHERE chapter_id=?",
                        [f.chapters[4].as_bytes()],
                    )?;
                    check(c(2), A, false);
                    check(c(5), B, false);
                    assert_eq!(
                        before,
                        rows(tx, "SELECT * FROM rel_rank_holdings ORDER BY holding_id")
                    );
                }
                5 | 6 | 18 => {
                    add(h, Some(B), scene(2))?;
                    if case == 5 {
                        check(scene(1), A, false);
                        check(scene(2), B, false);
                    } else {
                        flag(tx, &f, "tl.lin", false);
                        if case == 6 {
                            check(c(4), A, true);
                        } else {
                            let e = at(scene(2)).unwrap_err();
                            assert_eq!(e.code, "module.off");
                            assert_eq!(e.detail.as_deref(), Some("tl.lin"));
                        }
                    }
                }
                7 => {
                    add(h, Some(B), c(5))?;
                    conflict(a.set_ranks(s, &levels(&[A])).unwrap_err());
                    let mut input = levels(&[B, A]);
                    input[0].name = "New".into();
                    a.set_ranks(s, &input)?;
                    assert_eq!(a.list_rank_systems(f.scope)?[0].ranks, input);
                    check(c(5), B, false);
                    let key = |id: &str| RankRef {
                        system_id: s,
                        rank_id: id.into(),
                    };
                    assert_eq!(a.compare_ranks(key(B), key(A))?, RankOrder::Less);
                }
                8 => {
                    let e = add(f.wiki.0[4], Some(B), c(5)).unwrap_err();
                    assert_eq!(e.fields.unwrap()[0].reason_key, "profile_type_mismatch");
                }
                9 => {
                    let other =
                        a.create_rank_system(OpId::new(), f.scope, "Medicine", "place", 1)?;
                    a.set_ranks(other, &levels(&[D]))?;
                    assert_eq!(
                        a.compare_ranks(
                            RankRef {
                                system_id: s,
                                rank_id: C.into()
                            },
                            RankRef {
                                system_id: other,
                                rank_id: D.into()
                            }
                        )?,
                        RankOrder::CrossSystem
                    );
                }
                10 => {
                    add(h, None, c(7))?;
                    add(f.wiki.0[5], Some(B), c(2))?;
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
                    check(c(7), A, false);
                }
                13 => {
                    let id = add(h, Some(B), c(5))?;
                    for on in [true, false] {
                        flag(tx, &f, "tl.lin", on);
                        let mut req = archive::ArchiveOperation {
                            root_object_id: f.chapters[4],
                            op_id: OpId::new(),
                            reason: None,
                            now: 2,
                        };
                        archive::archive(tx, &req, &[])?;
                        check(c(7), A, true);
                        let history = a.rank_history(f.context, h)?;
                        assert_eq!(history[1].holding_id, id);
                        assert!(history[1].position.is_none());
                        req.op_id = OpId::new();
                        archive::restore(tx, &req, |_, _| Ok(()))?;
                        check(c(7), B, false);
                    }
                }
                14 => {
                    let retry = |rank| a.hold_rank(OpId(first), f.context, s, h, rank, c(2), false);
                    assert_eq!(retry(Some(A))?, first);
                    conflict(retry(None).unwrap_err());
                    conflict(
                        a.hold_rank(OpId(first), f.context, s, f.wiki.0[4], Some(A), c(2), false)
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
                    check(c(7), A, false);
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
                19 | 190 | 613 | 614 => {
                    let low = Uuid::from_u128(0x10000000_0000_4000_8000_000000000001);
                    let high = Uuid::from_u128(0x20000000_0000_4000_8000_000000000002);
                    let (scene_id, chapter_id) = if matches!(case, 19 | 613) {
                        (low, high)
                    } else {
                        (high, low)
                    };
                    let tied = matches!(case, 19 | 190);
                    let unknown = add(h, None, Bound::Unknown)?;
                    a.hold_rank(
                        OpId(scene_id),
                        f.context,
                        s,
                        h,
                        Some(C),
                        scene(if tied { 1 } else { 2 }),
                        false,
                    )?;
                    a.hold_rank(
                        OpId(chapter_id),
                        f.context,
                        s,
                        h,
                        Some(B),
                        c(if tied { 3 } else { 5 }),
                        false,
                    )?;
                    let history = || a.rank_history(f.context, h);
                    let ids = || {
                        history()
                            .unwrap()
                            .iter()
                            .map(|row| row.holding_id)
                            .collect::<Vec<_>>()
                    };
                    if tied {
                        assert_eq!(ids(), [unknown, first, chapter_id, scene_id]);
                        check(c(3), C, false);
                    } else {
                        assert_eq!(ids(), [unknown, first, scene_id, chapter_id]);
                        let mut req = archive::ArchiveOperation {
                            root_object_id: f.chapters[4],
                            op_id: OpId::new(),
                            reason: None,
                            now: 2,
                        };
                        archive::archive(tx, &req, &[])?;
                        check(c(7), C, true);
                        assert_eq!(ids(), [unknown, first, scene_id, chapter_id]);
                        flag(tx, &f, "tl.lin", false);
                        check(c(7), A, true);
                        assert!(history()?[2..].iter().all(|r| r.position.is_none()));
                        assert_eq!(ids(), [unknown, first, low, high]);
                        req.op_id = OpId::new();
                        archive::restore(tx, &req, |_, _| Ok(()))?;
                        assert_eq!(ids(), [unknown, first, chapter_id, scene_id]);
                        check(c(7), B, true);
                        flag(tx, &f, "tl.lin", true);
                        assert_eq!(ids(), [unknown, first, scene_id, chapter_id]);
                        check(c(7), B, false);
                    }
                }
                20 => {
                    let mut before = Wiki(f.wiki.0);
                    let old = before.0[5];
                    before.0[5] = Uuid::new_v4();
                    let prior = Ranks::new(tx, &before, &line);
                    prior.hold_rank(OpId::new(), f.context, s, old, Some(C), c(3), false)?;
                    let target = f.wiki.0[1];
                    let current = add(target, Some(B), c(3))?;
                    assert_eq!(prior.ranks_at(f.context, s, c(7))?.groups[2].holders, [old]);
                    let groups = a.ranks_at(f.context, s, c(7))?.groups;
                    assert_eq!(groups[1].holders, [target]);
                    assert!(groups[2].holders.is_empty());
                    assert_eq!(
                        a.rank_at(f.context, s, old, c(7))?.holding_id,
                        Some(current)
                    );
                    let history = a.rank_history(f.context, old)?;
                    assert_eq!(history.len(), 1);
                    assert_eq!(history[0].holding_id, current);
                }
                21 | 22 => {
                    assert_eq!(at(Bound::Unknown).unwrap_err().code, "input.invalid");
                    let planned = Uuid::new_v4();
                    create_object(tx, planned, "tl_scene", Some(f.scope), 1)?;
                    assert_eq!(
                        at(Bound::Scene(planned)).unwrap_err().code,
                        "notfound.object"
                    );
                    if case == 21 {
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
                        assert_eq!(at(c(5)).unwrap_err().code, "notfound.object");
                    } else {
                        add(h, Some(B), Bound::Scene(planned))?;
                        check(c(7), A, true);
                        let attached = Line(f.chapters[4], [planned, Uuid::new_v4()]);
                        let after =
                            Ranks::new(tx, &f.wiki, &attached).rank_at(f.context, s, h, c(7))?;
                        assert_eq!(after.rank_id.as_deref(), Some(B));
                        assert!(!after.uncertain);
                    }
                }
                23 => {
                    assert_eq!(
                        a.create_rank_system(OpId(s), f.scope, "Cultivation", "character", 2)?,
                        s
                    );
                    conflict(
                        a.create_rank_system(OpId(s), f.scope, "Changed", "character", 2)
                            .unwrap_err(),
                    );
                    conflict(
                        a.create_rank_system(OpId(s), f.scope, "Cultivation", "place", 2)
                            .unwrap_err(),
                    );
                    assert_eq!(a.list_rank_systems(f.scope)?.len(), 1);
                }
                231..=233 => {
                    let mut input = levels(&[A, B, C]);
                    match case {
                        231 => input.push(levels(&[A]).remove(0)),
                        232 => input[1].name = "  ".into(),
                        _ => input[1].rank_id = "not-a-uuid".into(),
                    }
                    let err = a.set_ranks(s, &input).unwrap_err();
                    assert_eq!(err.code, "input.invalid");
                    assert_eq!(err.fields.unwrap()[0].field, "ranks");
                    assert_eq!(a.list_rank_systems(f.scope)?[0].ranks, levels(&[A, B, C]));
                }
                234 => {
                    tx.execute("INSERT INTO rel_ranks(system_id,rank_id,name,sort) VALUES(?,'old','Old',4)",[s.as_bytes()])?;
                    let old=a.list_rank_systems(f.scope)?.remove(0).ranks;
                    assert_eq!(old.last().unwrap().rank_id,"old");
                    a.set_ranks(s,&old)?;
                    add(h,Some("old"),c(5))?;
                    check(c(7),"old",false);
                }
                25 => {
                    flag(tx, &f, "wiki.rel", false);
                    add(h, None, c(3))?;
                    flag(tx, &f, "wiki.prof", false);
                    assert_eq!(
                        a.delete_holding(first).unwrap_err().detail.as_deref(),
                        Some("wiki.prof")
                    );
                }
                _ => {
                    a.edit_holding(first, Some(B), c(4), false)?;
                    check(c(5), B, false);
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
                assert_eq!(at(7)?.rank_id.as_deref(), Some(B));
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
    exercise(19);
    exercise(190);
}
// Nghiệm thu P-M54 B1, ca 6 và 13 khi cả hai mốc mất vị trí.
#[test]
fn mixed_unplaced() {
    exercise(613)
}
// Nghiệm thu P-M54 B1, đảo thứ tự hai ID.
#[test]
fn reversed_unplaced() {
    exercise(614)
}
// Nghiệm thu P-M54 ca 20.
#[test]
fn redirected_holder() {
    exercise(20)
}
// Nghiệm thu P-M54 ca 21.
#[test]
fn unavailable_query() {
    exercise(21)
}
// Nghiệm thu P-M54 ca 22.
#[test]
fn unplaced_scene() {
    exercise(22)
}
// Nghiệm thu P-M54 ca 23.
#[test]
fn retry_create() {
    exercise(23)
}
// Nghiệm thu P-M54 ca 23, mã trùng.
#[test]
fn duplicate_id() {
    exercise(231)
}
// Nghiệm thu P-M54 ca 23, tên trống.
#[test]
fn blank_name() {
    exercise(232)
}
// Nghiệm thu P-M54 ca 23, mã mới phải là UUID.
#[test]
fn malformed_id() {
    exercise(233)
}
// Nghiệm thu P-M54 công tắc ghi độc lập wiki.rel.
#[test]
fn feature_gates() {
    exercise(25)
}
// Nghiệm thu P-M54 bổ sung sửa và xóa.
#[test]
fn edit_delete() {
    exercise(26)
}

// Nghiệm thu P-M54 ca 23, giữ mã chữ cũ.
#[test]
fn legacy_text_id() {
    exercise(234)
}

use crate::contracts::profile_merge::{ProfileMerge, ProfileMergeHook, ReviewItem, ReviewKind};

pub(super) fn review_items(kind: ReviewKind, ids: &[Uuid]) -> Vec<ReviewItem> {
    ids.iter().map(|&id| ReviewItem { kind, id }).collect()
}

pub(super) fn merge_request(f: &Fixture) -> ProfileMerge {
    ProfileMerge {
        op_id: OpId::new(),
        scope_id: f.scope,
        source: f.wiki.0[0],
        destination: f.wiki.0[1],
        now: 4,
    }
}

// Nghiệm thu P-M54 ca 24. Không có cạnh, chuyển cả hàng rời hệ và chỉ trả hàng đã chuyển.
#[test]
fn merge_only_holdings() {
    let f = Fixture::new();
    let op = merge_request(&f);
    let line = Line(f.chapters[2], [Uuid::new_v4(), Uuid::new_v4()]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.stat", true);
            let a = Ranks::new(tx, &f.wiki, &line);
            let s = a.create_rank_system(OpId::new(), f.scope, "System", "character", 1)?;
            a.set_ranks(s, &levels(&[A, B]))?;
            let start = Bound::Chapter(f.chapters[1]);
            let exit = Bound::Chapter(f.chapters[4]);
            let held = a.hold_rank(
                OpId::new(),
                f.context,
                s,
                op.source,
                Some(A),
                start.clone(),
                false,
            )?;
            let left = a.hold_rank(
                OpId::new(),
                f.context,
                s,
                op.source,
                None,
                exit.clone(),
                false,
            )?;
            let hook = RelationMerge(&f.wiki);
            let part = hook.merge(tx, &op)?;
            assert!(part.needs_review.is_empty());
            let at = |h, b| a.rank_at(f.context, s, h, b);
            assert_eq!(at(op.destination, start.clone())?.holding_id, Some(held));
            assert_eq!(at(op.destination, exit.clone())?.holding_id, Some(left));
            assert!(a.rank_history(f.context, op.source)?.is_empty());
            let new = a.hold_rank(
                OpId::new(),
                f.context,
                s,
                op.destination,
                Some(B),
                Bound::Chapter(f.chapters[8]),
                false,
            )?;
            hook.undo(tx, &op, &part.log)?;
            assert_eq!(at(op.source, start)?.holding_id, Some(held));
            assert_eq!(at(op.source, exit)?.holding_id, Some(left));
            let dest = a.rank_history(f.context, op.destination)?;
            assert_eq!(dest.len(), 1);
            assert_eq!(dest[0].holding_id, new);
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M54 hợp đồng gộp. Trùng đúng mốc khác với trùng vị trí kể.
#[test]
fn merge_exact_bounds_and_relation() {
    let f = ready();
    let op = merge_request(&f);
    let relation = f.edge(MASTER, 0, 2, vec![]);
    f.add(&relation).unwrap();
    let line = Line(f.chapters[2], [Uuid::new_v4(), Uuid::new_v4()]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.stat", true);
            flag(tx, &f, "tl.lin", true);
            for id in line.1 {
                create_object(tx, id, "tl_scene", Some(f.scope), 1)?;
            }
            let a = Ranks::new(tx, &f.wiki, &line);
            let s = a.create_rank_system(OpId::new(), f.scope, "System", "character", 1)?;
            a.set_ranks(s, &levels(&[A, B]))?;
            let hold = |h, r, b| a.hold_rank(OpId::new(), f.context, s, h, Some(r), b, false);
            let mut review = vec![];
            for b in [
                Bound::Unknown,
                Bound::Chapter(f.chapters[1]),
                Bound::Scene(line.1[1]),
            ] {
                review.push(hold(op.source, A, b.clone())?);
                hold(op.destination, B, b)?;
            }
            let chapter = Bound::Chapter(line.0);
            hold(op.destination, B, chapter.clone())?;
            let moved = hold(op.source, A, Bound::Scene(line.1[0]))?;
            let snapshot = || rows(tx, "SELECT * FROM rel_rank_holdings ORDER BY holding_id");
            let before = snapshot();
            let hook = RelationMerge(&f.wiki);
            let part = hook.merge(tx, &op)?;
            review.sort();
            assert_eq!(
                part.needs_review,
                review_items(ReviewKind::RankHolding, &review)
            );
            assert_eq!(
                a.rank_at(f.context, s, op.destination, chapter)?.holding_id,
                Some(moved)
            );
            assert_eq!(
                a.rank_at(f.context, s, op.destination, Bound::Scene(line.1[1]))?
                    .rank_id
                    .as_deref(),
                Some(B)
            );
            assert_eq!(a.rank_history(f.context, op.source)?.len(), 3);
            let log = serde_json::from_str(&part.log.to_string()).unwrap();
            hook.undo(tx, &op, &log)?;
            assert_eq!(snapshot(), before);
            Ok(())
        })
        .unwrap();
    assert_eq!(
        get_relation(&f.vault, f.context, relation.id).unwrap(),
        relation
    );
}

// Nghiệm thu P-M54 và P-M57. Ảnh sau gộp bị sửa hoặc xóa phải chặn hoàn tác.
#[test]
fn merge_undo_checks_holding_image() {
    let f = Fixture::new();
    let op = merge_request(&f);
    let line = Line(f.chapters[2], [Uuid::new_v4(), Uuid::new_v4()]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.stat", true);
            let a = Ranks::new(tx, &f.wiki, &line);
            let s = a.create_rank_system(OpId::new(), f.scope, "System", "character", 1)?;
            a.set_ranks(s, &levels(&[A, B]))?;
            let id = a.hold_rank(
                OpId::new(),
                f.context,
                s,
                op.source,
                Some(A),
                Bound::Unknown,
                false,
            )?;
            let hook = RelationMerge(&f.wiki);
            let part = hook.merge(tx, &op)?;
            assert!(!part.log.is_null());
            assert_eq!(a.rank_history(f.context, op.destination)?[0].holding_id, id);
            a.edit_holding(id, Some(B), Bound::Unknown, false)?;
            assert_eq!(
                hook.undo(tx, &op, &part.log).unwrap_err().code,
                "conflict.state"
            );
            a.delete_holding(id)?;
            assert_eq!(
                hook.undo(tx, &op, &part.log).unwrap_err().code,
                "conflict.state"
            );
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-M54, nhật ký P-M57 cũ là mảng thay đổi quan hệ.
#[test]
fn merge_legacy_array() {
    let f = ready();
    let op = merge_request(&f);
    let relation = f.edge(MASTER, 0, 2, vec![]);
    f.add(&relation).unwrap();
    f.vault
        .write(DbFile::Workspace, |tx| {
            let hook = RelationMerge(&f.wiki);
            let part = hook.merge(tx, &op)?;
            assert!(part.log.is_array());
            hook.undo(tx, &op, &part.log)
        })
        .unwrap();
    assert_eq!(
        get_relation(&f.vault, f.context, relation.id).unwrap(),
        relation
    );
}

// Nghiệm thu P-M55 ca 20, hồi quy, xanh trên mã cũ. Dạng mảng ở `merge_legacy_array`.
#[test]
fn undoes_holdings_log_without_learned() {
    let f = Fixture::new();
    let op = merge_request(&f);
    let line = Line(f.chapters[2], [Uuid::nil(); 2]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            flag(tx, &f, "wiki.stat", true);
            let ranks = Ranks::new(tx, &f.wiki, &line);
            let s = ranks.create_rank_system(OpId::new(), f.scope, "S", "character", 1)?;
            let id = OpId::new();
            ranks.hold_rank(id, f.context, s, op.source, None, Bound::Unknown, false)?;
            let before = rows(tx, "SELECT * FROM rel_rank_holdings");
            let hook = RelationMerge(&f.wiki);
            let mut log = hook.merge(tx, &op)?.log;
            log.as_object_mut().unwrap().remove("learned");
            assert_eq!(log.as_object().unwrap().len(), 2);
            hook.undo(tx, &op, &log)?;
            assert_eq!(rows(tx, "SELECT * FROM rel_rank_holdings"), before);
            Ok(())
        })
        .unwrap();
}
