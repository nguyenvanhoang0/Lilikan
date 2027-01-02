//! Nghiệm thu P-M70 trên kho thật, thay cổng Timeline như P-M41.
use super::*;
use crate::contracts::scene_change::{SceneChange, SceneChangeHook};

fn recalculate(f: &Story) {
    f.vault
        .write(DbFile::Workspace, |tx| {
            f.hook().recalculate(tx, f.context, None, 15)
        })
        .unwrap()
}
pub(super) fn archive_prop(f: &Story, p: Uuid, on: bool) {
    set_archived(&f.vault, f, f.context, &operation(p), on).unwrap()
}

fn operation(id: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: id,
        reason: None,
        now: 10,
    }
}
fn sample() -> (Story, Uuid, Uuid, Uuid) {
    let f = Story::new();
    let p = f.pot();
    let a = f
        .create(
            p,
            &TurnContent {
                ..f.witness(TurnSubject::Reader).in_scene(Some(f.s20_3))
            },
        )
        .unwrap();
    let b = f.create(p, &f.evidence(TurnSubject::Reader)).unwrap();
    (f, p, a, b)
}
impl Story {
    fn late_chapter(&mut self) -> ChapterId {
        let late = lib_chapter_create(
            &self.vault,
            LibChapterCreateReq {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: Some(self.context),
                volume_id: None,
            },
            3,
        )
        .unwrap()
        .chapter_id;
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "UPDATE chapters SET title='25' WHERE chapter_id=?1",
                    [late.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap();
        // Cổng giả chỉ cần ba Chương chứa cảnh.
        self.chapters = [self.chapters[0], self.chapters[2], late];
        late
    }
    pub(super) fn hook(&self) -> PropositionPlaces<'_, Self> {
        PropositionPlaces {
            timeline: self,
            hide: None,
        }
    }
    pub(super) fn notify_scene(
        &self,
        id: Uuid,
        archive: Option<bool>,
        hide: Option<bool>,
    ) -> Result<(), AppError> {
        if let Some(on) = archive {
            self.cut.borrow_mut().retain(|s| *s != id);
            if on {
                self.cut.borrow_mut().push(id)
            }
        }
        let result = self.vault.write(DbFile::Workspace, |tx| {
            match archive {
                Some(true) => archive::archive(tx, &operation(id), &[])?,
                Some(false) => archive::restore(tx, &operation(id), |_, _| Ok(()))?,
                None => {}
            }
            SceneChangeHook::apply(
                &PropositionPlaces {
                    timeline: self,
                    hide,
                },
                tx,
                &SceneChange {
                    context_id: self.context,
                    scenes: &[id],
                    before: &[],
                    after: &[],
                    now: 10,
                },
            )
        });
        if result.is_err() && archive == Some(true) {
            self.cut.borrow_mut().retain(|s| *s != id)
        }
        result
    }
    fn lost(&self, on: bool) {
        self.notify_scene(self.s20_3, Some(on), None).unwrap()
    }
    pub(super) fn place(&self, id: Uuid, c: Option<ChapterId>) {
        self.move_scene(id, c);
        self.notify_scene(id, None, None).unwrap()
    }
    pub(super) fn chapter_change(&self, index: usize, on: bool) {
        let req = LifecycleReq {
            story_id: self.story,
            context_id: Some(self.context),
            op_id: OpId::new(),
            id: self.chapters[index],
        };
        if on {
            archive_chapter(&self.vault, req, 11, &[&self.hook()])
        } else {
            restore_chapter(&self.vault, req, false, 12, &[&self.hook()])
        }
        .unwrap()
    }
    fn earlier(&self, before: ChapterId) {
        self.shift(self.chapters[2], Some(before))
    }
    pub(super) fn shift(&self, id: ChapterId, before: Option<ChapterId>) {
        self.try_shift(id, before).unwrap();
    }
    pub(super) fn try_shift(
        &self,
        id: ChapterId,
        before: Option<ChapterId>,
    ) -> Result<(), AppError> {
        let stamp = self
            .vault
            .read(DbFile::Workspace, |c| narrative_stamp(c, self.context))
            .unwrap();
        move_chapters(
            &self.vault,
            MoveChapters {
                op_id: OpId::new(),
                story_id: self.story,
                context_id: self.context,
                stamp,
                volume: MoveVolume::None,
                moves: vec![(id, before)],
            },
            12,
            &[&self.hook()],
        )
        .map(|_| ())
    }
    fn code(&self, id: Uuid) -> String {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT orphan_code FROM prop_turns WHERE turn_id=?1",
                    [id.as_bytes()],
                    |r| r.get(0),
                )?)
            })
            .unwrap()
    }
    fn task(&self, id: Uuid) -> String {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT state FROM review_queue WHERE source_part='m06_prop'
                 AND item_kind='turn_orphaned' AND dedupe_key=?1",
                    [format!("turn:{id}")],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or_default())
            })
            .unwrap()
    }
    pub(super) fn sql(&self, sql: &str) {
        self.vault
            .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
            .unwrap()
    }
    fn auto(&self) {
        self.vault
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "INSERT OR REPLACE INTO scope_settings
                 VALUES(?1,'story','prop.hide_orphans_on_delete','true',9)",
                    [self.story.to_bytes()],
                )?;
                Ok(())
            })
            .unwrap()
    }
    fn flags(&self, id: Uuid) -> (bool, bool) {
        self.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT hidden,orphan_hidden FROM prop_turns WHERE turn_id=?1",
                    [id.as_bytes()],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?)
            })
            .unwrap()
    }
    pub(super) fn reopen(mut self) -> Self {
        drop(self.vault);
        self.vault = Vault::open(&self.dir.0).unwrap();
        self
    }
}
// Nghiệm thu P-M70 ca 1.
#[test]
fn persists_and_relinks() {
    let (f, p, a, _) = sample();
    f.lost(true);
    let f = f.reopen();
    assert_eq!(f.task(a), "open");
    f.lost(false);
    let f = f.reopen();
    assert_eq!(f.task(a), "done");
    f.lost(true);
    let f = f.reopen();
    let other = f.scene(Some(f.chapters[0]));
    f.update(
        p,
        a,
        &TurnContent {
            ..f.witness(TurnSubject::Reader).in_scene(Some(other))
        },
    )
    .unwrap();
    let f = f.reopen();
    assert_eq!(f.task(a), "done");
    assert_eq!(f.code(a), "none");
}
// Nghiệm thu P-M70 ca 2.
#[test]
fn follows_scene() {
    let (f, p, a, _) = sample();
    f.place(f.s20_3, Some(f.chapters[1]));
    f.timeline_off.replace(true);
    assert_eq!(f.turn(p, a).chapter, Some(f.chapters[1]));
    f.timeline_off.replace(false);
    assert_eq!(f.turn(p, a).scene, Some(f.s20_3));
}
// Nghiệm thu P-M70 ca 3.
#[test]
fn chapter_and_scene() {
    let (f, _, a, _) = sample();
    let p = f.proposition("Khác?", None, &["A"]);
    let b = f
        .create(
            p,
            &TurnContent {
                ..f.witness(TurnSubject::Reader).in_scene(None)
            },
        )
        .unwrap();
    for (on, code) in [(true, "chapter_archived"), (false, "none")] {
        f.chapter_change(0, on);
        for id in [a, b] {
            assert_eq!(f.code(id), code)
        }
    }
}
// Nghiệm thu P-M70 ca 4.
#[test]
fn priority() {
    let (f, _, a, _) = sample();
    f.lost(true);
    let x = f.code(a);
    f.chapter_change(0, true);
    let y = f.code(a);
    f.chapter_change(0, false);
    assert_eq!(
        [x, y, f.code(a)],
        ["scene_deleted", "chapter_archived", "scene_deleted"]
    )
}
// Nghiệm thu P-M70 ca 5.
#[test]
fn moves_start() {
    let (mut f, p, a, b) = sample();
    let late = f.late_chapter();
    f.place(f.s20_1, Some(late));
    assert_eq!(
        f.vault
            .read(DbFile::Workspace, |c| turn_read::start_of(c, f.context, p))
            .unwrap()
            .chapter(),
        Some(late)
    );
    for id in [a, b] {
        assert_eq!(f.code(id), "scene_moved")
    }
    f.place(f.s20_1, Some(f.chapters[0]));
    for id in [a, b] {
        assert_eq!(f.code(id), "none")
    }
}
// Nghiệm thu P-M70 ca 6.
#[test]
fn moves_chapter() {
    let (f, _, _, b) = sample();
    f.earlier(f.chapters[0]);
    assert_eq!(f.code(b), "scene_moved");
    assert_eq!(f.task(b), "open")
}
// Nghiệm thu P-M70 ca 7.
#[test]
fn automatic() {
    let (f, _, a, _) = sample();
    f.auto();
    f.lost(true);
    assert_eq!(f.flags(a), (false, true));
    assert_eq!(f.task(a), "");
    f.lost(false);
    assert_eq!(f.flags(a), (false, false))
}
// Nghiệm thu P-M70 ca 8.
#[test]
fn author_flag() {
    let (f, p, a, _) = sample();
    f.hide(p, a, true).unwrap();
    f.lost(true);
    let code = f.code(a);
    assert!(f.turn(p, a).hidden);
    f.lost(false);
    assert!(f.turn(p, a).hidden);
    assert_eq!(code, "scene_deleted");
    assert_eq!(f.task(a), "")
}
// Nghiệm thu P-M70 ca 9.
#[test]
fn overrides() {
    let (f, _, a, _) = sample();
    f.auto();
    f.notify_scene(f.s20_3, Some(true), Some(false)).unwrap();
    assert_eq!(f.task(a), "open");
    assert_eq!(f.flags(a), (false, false))
}
// Nghiệm thu P-M70 ca 10, đổi theo P-G09 ca 6: gắn lại vào cảnh đã có việc thì đứng cuối cảnh.
#[test]
fn occupied() {
    let (f, p, a, b) = sample();
    f.lost(true);
    f.update(p, a, &f.evidence(TurnSubject::Reader)).unwrap();
    assert_eq!(f.task(a), "done");
    assert_eq!(f.code(a), "none");
    assert_eq!(f.ids(p), [b, a]);
}
// Nghiệm thu P-G09 ca 6: dời, xóa, khôi phục cảnh thì mọi việc đi theo, giữ thứ tự.
#[test]
fn every_turn_follows_its_scene() {
    let (f, p, a, _) = sample();
    let here = TurnContent {
        ..f.witness(TurnSubject::Reader).in_scene(Some(f.s20_3))
    };
    let [b, c] = [(); 2].map(|()| f.create(p, &here).unwrap());
    let scene = NarrativePlace::Scene {
        chapter_id: Some(f.chapters[0]),
        scene_id: f.s20_3,
    };
    let order = [c, a, b];
    reorder_turns(&f.vault, f.context, p, scene, &order).unwrap();
    let there = |f: &Story| -> Vec<_> {
        let turns = f.turns(p).into_iter();
        turns.filter(|t| t.scene == Some(f.s20_3)).collect()
    };
    f.place(f.s20_3, Some(f.chapters[1]));
    let moved = there(&f);
    assert_eq!(moved.iter().map(|t| t.id).collect::<Vec<_>>(), order);
    assert!(moved.iter().all(|t| t.chapter == Some(f.chapters[1])));
    for (on, code, task) in [(true, "scene_deleted", "open"), (false, "none", "done")] {
        f.lost(on);
        for id in order {
            assert_eq!((&*f.code(id), &*f.task(id)), (code, task));
        }
        assert_eq!(there(&f).iter().map(|t| t.id).collect::<Vec<_>>(), order);
    }
}
// Nghiệm thu P-M70 ca 11.
#[test]
fn toggle() {
    let (f, p, a, _) = sample();
    f.lost(true);
    f.hide(p, a, true).unwrap();
    let state = f.task(a);
    f.hide(p, a, false).unwrap();
    assert_eq!(state, "done");
    assert_eq!(f.task(a), "open")
}
// Nghiệm thu P-M70 ca 12.
#[test]
fn dismissal() {
    let (f, _, _, b) = sample();
    f.shift(f.chapters[1], Some(f.chapters[0]));
    f.earlier(f.chapters[0]);
    f.sql("UPDATE review_queue SET state='dismissed'");
    f.earlier(f.chapters[1]);
    assert_eq!(f.task(b), "dismissed");
    f.notify_scene(f.s22_2, Some(true), None).unwrap();
    assert_eq!(f.task(b), "open")
}
// Nghiệm thu P-M70 ca 13.
#[test]
fn inactive() {
    for archived in [false, true] {
        let (f, p, a, _) = sample();
        if archived {
            archive_prop(&f, p, true)
        } else {
            set_closed(&f.vault, f.context, p, true).unwrap()
        }
        f.auto();
        f.lost(true);
        assert_eq!(f.code(a), "scene_deleted");
        assert_eq!(f.flags(a), (false, true));
        assert_eq!(f.task(a), "")
    }
}
// Nghiệm thu P-M70 ca 14, hồi quy xanh trên mã cũ.
#[test]
fn unplaced() {
    let (f, _, a, _) = sample();
    f.place(f.s20_3, None);
    assert_eq!(f.code(a), "none")
}
// Nghiệm thu P-M70 ca 15.
#[test]
fn disabled() {
    let (f, _, a, _) = sample();
    feature(&f.vault, f.story, "wiki.prop", false);
    f.lost(true);
    feature(&f.vault, f.story, "wiki.prop", true);
    assert_eq!(f.code(a), "scene_deleted");
    assert_eq!(f.task(a), "")
}
// Nghiệm thu P-M70 ca 16.
#[test]
fn rollback() {
    let (f, _, a, _) = sample();
    f.sql("CREATE TRIGGER fail_review BEFORE INSERT ON review_queue BEGIN SELECT RAISE(ABORT,'review failure'); END");
    assert!(f.notify_scene(f.s20_3, Some(true), None).is_err());
    assert_eq!(f.code(a), "none");
    f.vault
        .read(DbFile::Workspace, |c| {
            assert!(c.query_row(
                "SELECT lifecycle='active' FROM objects WHERE object_id=?1",
                [f.s20_3.as_bytes()],
                |r| r.get::<_, bool>(0)
            )?);
            Ok(())
        })
        .unwrap()
}
// Nghiệm thu P-M70 ca 17.
#[test]
fn upgrade() {
    let dir = TempDir::new();
    let old = open_with_workspace_migrations_through(&dir.0, "m06_prop", 2).unwrap();
    let f = Story::in_vault(dir, old);
    let p = f.old_proposition("Ai làm vỡ chậu cây?", Some(f.s20_1), &["Dũng", "Mèo"]);
    f.vault
        .write(DbFile::Workspace, |tx| {
            for (id, sort) in [(f.s20_3, 2), (f.s20_1, 1)] {
                tx.execute(
                    "INSERT INTO prop_turns(turn_id,context_id,proposition_id,chapter_id,sort)
                 VALUES(?1,?2,?3,?4,?5)",
                    params![
                        id.as_bytes(),
                        f.context.to_bytes(),
                        p.as_bytes(),
                        f.chapters[0].to_bytes(),
                        sort
                    ],
                )?;
            }
            tx.execute_batch(
                "INSERT INTO prop_turn_people(turn_id,is_reader,role_code)
             SELECT turn_id,1,'to' FROM prop_turns;
             INSERT INTO prop_endpoints SELECT context_id,proposition_id,'R01',turn_id,'reached'
             FROM prop_turns WHERE sort=2",
            )?;
            Ok(())
        })
        .unwrap();
    let f = f.reopen();
    assert_eq!(f.flags(f.s20_3), (false, false));
    f.vault.read(DbFile::Workspace, |c| {
        for (sql,n) in [
            ("SELECT count(*) FROM prop_turn_people JOIN prop_endpoints ON turn_id=endpoint_turn_id",1),
            ("SELECT count(*) FROM prop_turn_people",2),
            ("SELECT sort FROM prop_turns ORDER BY rowid LIMIT 1",2),
            ("SELECT count(*) FROM pragma_foreign_key_check",0),
            ("SELECT count(*) FROM sqlite_master WHERE type='index' AND name LIKE 'ix_prop_turns_%'",4),
            ("SELECT count(*) FROM pragma_index_list('prop_turn_people')",3),
            ("SELECT count(*) FROM pragma_foreign_key_list('prop_endpoints') WHERE [table]='prop_turns'",1),
            ("SELECT count(*) FROM pragma_foreign_key_list('prop_turn_people') WHERE [table]='prop_turns'",1),
        ] {
            assert_eq!(c.query_row(sql,[],|r|r.get::<_,i32>(0))?,n,"{sql}")
        }
        Ok(())
    }).unwrap()
}
// Nghiệm thu P-M70 ca 18.
#[test]
fn missing_start() {
    let (mut f, _, a, _) = sample();
    let late = f.late_chapter();
    f.place(f.s20_1, Some(late));
    let code = f.code(a);
    f.notify_scene(f.s20_1, Some(true), None).unwrap();
    assert_eq!(code, "scene_moved");
    assert_eq!(f.code(a), "none")
}
// Nghiệm thu P-M70 ca 19.
#[test]
fn restores_proposition() {
    let (f, p, a, b) = sample();
    f.lost(true);
    archive_prop(&f, p, true);
    let state = f.task(a);
    f.notify_scene(f.s22_2, Some(true), None).unwrap();
    assert_eq!(f.task(b), "");
    archive_prop(&f, p, false);
    assert_eq!(state, "done");
    for id in [a, b] {
        assert_eq!(f.task(id), "open")
    }
}
// Nghiệm thu P-M70 ca 20.
#[test]
fn resync() {
    let (f, p, a, _) = sample();
    f.timeline_off.replace(true);
    f.chapter_change(0, true);
    let code = f.code(a);
    f.chapter_change(0, false);
    assert_eq!(f.code(a), "none");
    f.place(f.s20_3, Some(f.chapters[1]));
    assert_eq!(f.turn(p, a).chapter, Some(f.chapters[0]));
    f.timeline_off.replace(false);
    recalculate(&f);
    assert_eq!(code, "chapter_archived");
    assert_eq!(f.turn(p, a).chapter, Some(f.chapters[1]))
}
// Nghiệm thu P-M70 ca 21.
#[test]
fn reads_once() {
    let empty = Story::new();
    empty.sql("UPDATE content_blobs SET payload=x'ff'");
    empty.units_error.set(Some("db.integrity"));
    empty.chapter_change(1, true);
    assert_eq!(empty.units_calls.get(), 0);
    let (f, p, a, _) = sample();
    let b = f
        .create(
            p,
            &TurnContent {
                ..f.witness(TurnSubject::Reader).in_scene(Some(f.s20_2))
            },
        )
        .unwrap();
    f.units_calls.set(0);
    f.chapter_change(1, true);
    assert_eq!(f.units_calls.get(), 0);
    f.chapter_change(0, true);
    assert_eq!(f.units_calls.get(), 1);
    for id in [a, b] {
        assert_eq!(f.code(id), "chapter_archived")
    }
}
// Nghiệm thu P-M70 điều kiện 1.
#[test]
fn direct_transition() {
    let (f, _, a, b) = sample();
    f.auto();
    f.lost(true);
    f.place(f.s20_1, Some(f.chapters[1]));
    f.lost(false);
    assert_eq!(f.code(a), "scene_moved");
    assert_eq!(f.flags(a), (false, true));
    assert_eq!(f.task(a), "");
    f.earlier(f.chapters[1]);
    assert_eq!(f.flags(b), (false, false));
    assert_eq!(f.task(b), "open");
    f.place(f.s20_1, Some(f.chapters[0]));
    assert_eq!(f.flags(a), (false, false))
}

// Nghiệm thu P-M70 ca kề 11: cờ mất cảnh độc lập, không dùng cho lượt bình thường.
#[test]
fn orphan_visibility_is_separate() {
    let (f, p, a, _) = sample();
    let hide = |value| set_orphan_hidden(&f.vault, f.context, a, value, 20);
    rejects(hide(true), "turn_id");
    f.lost(true);
    hide(true).unwrap();
    let turn = f.turn(p, a);
    assert_eq!(turn.orphan, "scene_deleted");
    assert!(turn.orphan_hidden && !turn.hidden);
    assert_eq!(f.task(a), "done");
    hide(false).unwrap();
    assert_eq!(f.task(a), "open");
    f.sql("UPDATE review_queue SET state='dismissed'");
    f.lost(false);
    assert_eq!(f.task(a), "done");
    f.lost(true);
    assert_eq!(f.task(a), "open");
}

// Nghiệm thu P-M70 R1: khi tắt M6, việc mở theo mã mới nhưng không đổi ID.
#[test]
fn review_disabled_tracks_reason_before_dismissal() {
    let (f, _, a, _) = sample();
    let task = || {
        f.vault
            .read(DbFile::Workspace, |c| {
                Ok(c.query_row(
                    "SELECT item_id, state, json_extract(payload,'$.orphan_code'),
                        (SELECT count(*) FROM review_queue WHERE item_kind='turn_orphaned')
                 FROM review_queue WHERE source_part='m06_prop' AND dedupe_key=?1
                   AND json_extract(payload,'$.turn_id')=?2",
                    params![format!("turn:{a}"), a.to_string()],
                    |r| {
                        Ok((
                            uuid(r, 0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, i64>(3)?,
                        ))
                    },
                )?)
            })
            .unwrap()
    };
    f.lost(true);
    let id = task().0;
    feature(&f.vault, f.story, "wiki.prop", false);
    f.chapter_change(0, true);
    let archived = task();
    assert_eq!(f.code(a), "chapter_archived");
    feature(&f.vault, f.story, "wiki.prop", true);
    f.sql("UPDATE review_queue SET state='dismissed' WHERE item_kind='turn_orphaned'");
    f.chapter_change(0, false);
    assert_eq!(f.code(a), "scene_deleted");
    assert_eq!(
        [archived, task()],
        [
            (id, "open".into(), "chapter_archived".into(), 1),
            (id, "open".into(), "scene_deleted".into(), 1),
        ]
    );
}

// Nghiệm thu P-M70 R1: cùng mã vẫn bỏ qua, lượt mất cảnh mới không sinh việc.
#[test]
fn review_disabled_preserves_dismissal_and_creates_nothing() {
    let (f, _, a, b) = sample();
    f.lost(true);
    f.sql("UPDATE review_queue SET state='dismissed' WHERE item_kind='turn_orphaned'");
    feature(&f.vault, f.story, "wiki.prop", false);
    recalculate(&f);
    assert_eq!(f.task(a), "dismissed");
    f.notify_scene(f.s22_2, Some(true), None).unwrap();
    assert_eq!(f.code(b), "scene_deleted");
    assert_eq!(f.task(b), "");
    f.chapter_change(0, true);
    assert_eq!(f.task(a), "done");
    f.chapter_change(0, false);
    assert_eq!(f.task(a), "done");
}

// Nghiệm thu P-M70 vòng 1: kiểm vị trí và tính lại dùng chung mạch kể.
#[test]
fn review_edit_reads_order_once() {
    let (f, p, a, _) = sample();
    f.lost(true);
    let content = TurnContent {
        ..f.witness(TurnSubject::Reader).in_scene(Some(f.s20_2))
    };
    f.units_calls.set(0);
    f.update(p, a, &content).unwrap();
    assert_eq!(f.code(a), "none");
    assert_eq!(f.task(a), "done");
    assert_eq!(f.units_calls.get(), 1);
}

// Nghiệm thu P-A84: ca 7. Đọc bằng giao dịch chỉ đọc, không mượn đường ghi.
#[test]
fn propositions_are_read_in_a_read_transaction() {
    let (f, p, a, b) = sample();
    f.vault
        .read_transaction(DbFile::Workspace, |tx| {
            assert_eq!(get_proposition(tx, &f, f.context, p)?.id, p);
            let turns = list_turns(tx, &f, f.context, p)?;
            assert!([a, b].iter().all(|id| turns.iter().any(|t| t.id == *id)));
            assert!(tx.execute("DELETE FROM prop_turns", []).is_err());
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-E41: xóa lượt mất cảnh thì việc đóng, Hoàn tác thì về như cũ.
#[test]
fn removing_a_lost_turn_closes_its_review_until_undo() {
    let (f, p, a, _) = sample();
    f.lost(true);
    assert_eq!((&*f.code(a), &*f.task(a)), ("scene_deleted", "open"));
    let before = f.rows();
    let gone = f.remove(p, a).unwrap().unwrap();
    assert_eq!(f.task(a), "done");
    f.put_back(p, &gone).unwrap();
    assert_eq!(f.task(a), "open");
    assert_eq!(f.rows(), before);
    // Việc tác giả đã tự đóng thì xóa rồi Hoàn tác không mở lại.
    f.sql("UPDATE review_queue SET state='dismissed'");
    let gone = f.remove(p, a).unwrap().unwrap();
    f.put_back(p, &gone).unwrap();
    assert_eq!(f.task(a), "dismissed");
    // Cảnh về trong lúc lượt đã xóa: đặt lại thì lượt không còn mất cảnh.
    f.remove(p, a).unwrap();
    f.lost(false);
    f.put_back(p, &gone).unwrap();
    assert_eq!(f.code(a), "none");
}
