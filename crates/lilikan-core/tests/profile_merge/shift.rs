//! Nghiệm thu P-M69 trên kho thật, dùng cùng hồ sơ với P-M57.
use super::*;
use facts::Bound::*;
use facts::FactsShift;
use lilikan_core::contracts::scene_change::{SceneChange, SceneChangeHook};
impl Case {
    fn snapshot(&self) -> Vec<Vec<rusqlite::types::Value>> {
        self.v
            .read(DbFile::Workspace, |db| {
                let mut stmt = db.prepare("SELECT * FROM moc_fact_states ORDER BY fact_id")?;
                let columns = stmt.column_count();
                let rows = stmt.query_map([], |r| {
                    (0..columns)
                        .map(|i| r.get(i))
                        .collect::<rusqlite::Result<Vec<_>>>()
                })?;
                Ok(rows.collect::<rusqlite::Result<_>>()?)
            })
            .unwrap()
    }

    fn pair(&self) -> [Uuid; 2] {
        [self.fact(0, 3, A), self.fact(0, 7, B)]
    }
    fn slide(&self, n: usize, b: Option<usize>) -> Result<(), AppError> {
        lib_chapter_move_with_hooks(
            &self.v,
            LibChapterMoveReq {
                op_id: OpId::new(),
                story_id: self.s,
                context_id: None,
                chapter_id: self.ch[n],
                volume_id: None,
                before_chapter_id: b.map(|i| self.ch[i]),
            },
            5,
            &[&FactsShift(&self.timeline)],
        )?;
        Ok(())
    }
    fn archive(&self, n: usize, on: bool) {
        let req = LifecycleReq {
            op_id: OpId::new(),
            story_id: self.s,
            context_id: None,
            id: self.ch[n],
        };
        let hook = FactsShift(&self.timeline);
        if on {
            archive_chapter(&self.v, req, 6, &[&hook])
        } else {
            restore_chapter(&self.v, req, false, 7, &[&hook])
        }
        .unwrap()
    }
    fn sql(&self, s: &str) {
        self.v
            .write(DbFile::Workspace, |tx| {
                tx.execute_batch(s)?;
                Ok(())
            })
            .unwrap()
    }
    fn count_jobs(&self, n: i64) {
        assert_eq!(
            self.v
                .read(DbFile::Workspace, |db| Ok(db.query_row(
                    "SELECT count(*) FROM review_queue WHERE source_part='m07_moc'",
                    [],
                    |r| r.get::<_, i64>(0)
                )?))
                .unwrap(),
            n
        )
    }
    fn job(&self, id: Uuid, state: &str, reason: &str, p: usize) {
        self.check_job(id, state, json!({"reason":reason}), p)
    }
    /// Việc «Cần gắn lại» ghi đúng các mốc đang mất (P-F77, ca 3).
    fn lost(&self, id: Uuid, state: &str, missing: &[facts::Bound], p: usize) {
        let missing: Vec<_> = missing
            .iter()
            .map(|bound| match bound {
                Chapter(id) => json!({"kind":"chapter","id":id}),
                Scene(id) => json!({"kind":"scene","id":id}),
                other => panic!("{other:?} can not go missing"),
            })
            .collect();
        self.check_job(id, state, json!({"reason":LOST,"missing":missing}), p)
    }
    fn check_job(&self, id: Uuid, state: &str, mut payload: Value, p: usize) {
        payload["fact_id"] = json!(id);
        payload["attribute_code"] = json!("job");
        self.v
            .read(DbFile::Workspace, |db| {
                let row = db.query_row(
                    "SELECT state,payload,target_id,context_id,scope_id FROM review_queue
                 WHERE source_part='m07_moc' AND item_kind='moc_shift_impact'
                   AND target_kind='wiki_profile' AND dedupe_key=?",
                    [format!("shift:{id}")],
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, [u8; 16]>(2)?,
                            r.get::<_, [u8; 16]>(3)?,
                            r.get::<_, [u8; 16]>(4)?,
                        ))
                    },
                )?;
                assert_eq!(row.0, state);
                assert_eq!(serde_json::from_str::<Value>(&row.1).unwrap(), payload);
                assert_eq!(row.2, *self.p[p].as_bytes());
                assert_eq!(row.3, self.c.to_bytes());
                assert_eq!(row.4, self.s.to_bytes());
                Ok(())
            })
            .unwrap()
    }
    fn dismiss(&self) {
        self.sql("UPDATE review_queue SET state='dismissed' WHERE source_part='m07_moc'")
    }
    fn notify_scene(&self) {
        self.v
            .write(DbFile::Workspace, |tx| {
                SceneChangeHook::apply(
                    &FactsShift(&self.timeline),
                    tx,
                    &SceneChange {
                        context_id: self.c,
                        scenes: &[self.timeline.1],
                        before: &[],
                        after: &[],
                        now: 6,
                    },
                )
            })
            .unwrap()
    }
}
const EMPTY: &str = "empty_range";
const LOST: &str = "boundary_missing";
#[test]
fn inverted_01() {
    let f = Case::new();
    let [a, _] = f.pair();
    let rows = f.snapshot();
    f.timeline.2.set(0);
    f.slide(3, None).unwrap();
    assert_eq!(f.timeline.2.get(), 1);
    let f = f.reopen();
    f.job(a, "open", EMPTY, 0);
    assert_eq!(f.snapshot(), rows);
    f.slide(3, Some(4)).unwrap();
    let f = f.reopen();
    f.job(a, "done", EMPTY, 0);
    assert_eq!(f.snapshot(), rows)
}
#[test]
fn ordered_02() {
    let f = Case::new();
    f.pair();
    f.slide(3, Some(2)).unwrap();
    f.count_jobs(0)
}
#[test]
fn shared_03() {
    let f = Case::new();
    let ids = f.pair();
    for on in [true, false] {
        f.archive(7, on);
        for id in ids {
            let state = if on { "open" } else { "done" };
            f.lost(id, state, &[Chapter(f.ch[7])], 0)
        }
    }
}
#[test]
fn scene_04() {
    let mut f = Case::new();
    let a = f.scene();
    let original = f.timeline.0;
    f.timeline.0 = ChapterId::new();
    f.notify_scene();
    let scene = [Scene(f.timeline.1)];
    f.lost(a, "open", &scene, 0);
    f.timeline.0 = original;
    f.notify_scene();
    f.lost(a, "done", &scene, 0);
    f.archive(3, true);
    f.lost(a, "open", &scene, 0)
}
#[test]
fn overlap_05() {
    let mut f = Case::new();
    let a = f.scene();
    f.facts(0, |x| {
        x.record_span(OpId::new(), B, Chapter(f.ch[0]), Chapter(f.ch[2]), 4)
            .unwrap()
            .fact_id
    });
    f.timeline.0 = f.ch[1];
    f.notify_scene();
    f.job(a, "open", "conflict", 0);
    f.count_jobs(1)
}
#[test]
fn unrelated_06() {
    let f = Case::new();
    f.fact(0, 1, A);
    f.facts(0, |x| {
        x.record_span(OpId::new(), B, Chapter(f.ch[2]), Ongoing, 4)
            .unwrap()
            .fact_id
    });
    f.slide(3, None).unwrap();
    f.count_jobs(0)
}
fn dismissed() -> (Case, Uuid) {
    let f = Case::new();
    let [a, _] = f.pair();
    f.slide(3, None).unwrap();
    f.dismiss();
    (f, a)
}
#[test]
fn ignored_07() {
    let (f, a) = dismissed();
    f.slide(3, Some(9)).unwrap();
    f.job(a, "dismissed", EMPTY, 0)
}
#[test]
fn changed_08() {
    let (f, a) = dismissed();
    f.archive(3, true);
    f.lost(a, "open", &[Chapter(f.ch[3])], 0)
}
#[test]
fn replaced_09() {
    let f = Case::new();
    let [a, _] = f.pair();
    f.slide(3, None).unwrap();
    f.fact(0, 2, A);
    f.remove(0, a);
    f.job(a, "done", EMPTY, 0);
    f.restore(0, a);
    f.job(a, "done", EMPTY, 0)
}
#[test]
fn ongoing_10() {
    let f = Case::new();
    f.fact(0, 3, A);
    f.slide(3, None).unwrap();
    f.count_jobs(0)
}
#[test]
fn removed_11() {
    let f = Case::new();
    let [a, _] = f.pair();
    f.remove(0, a);
    f.slide(3, None).unwrap();
    f.count_jobs(0)
}
#[test]
fn merged_12() {
    let (f, a) = dismissed();
    let m = f.go();
    f.job(a, "dismissed", EMPTY, 1);
    f.sql("UPDATE review_queue SET state='done'");
    f.undo(m).unwrap();
    f.job(a, "done", EMPTY, 0)
}
#[test]
fn disabled_13() {
    let f = Case::new();
    f.pair();
    f.feature("wiki.time", false);
    f.slide(3, None).unwrap();
    f.count_jobs(0)
}
#[test]
fn rollback_14() {
    let f = Case::new();
    f.pair();
    f.sql("CREATE TRIGGER reject_job BEFORE INSERT ON review_queue BEGIN SELECT RAISE(ABORT,'reject'); END");
    assert!(f.slide(3, None).is_err());
    assert_eq!(f.at(0, 4), Status::Value(json!("chèo đò")))
}
#[test]
fn branch_15() {
    let f = Case::new();
    let [a, _] = f.pair();
    let branch = ContextId::new();
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute("INSERT INTO objects(object_id,kind,owner_part,owner_scope_id,
                                 created_utc_ms,updated_utc_ms)
             SELECT ?1,kind,owner_part,owner_scope_id,0,0 FROM objects WHERE object_id=?2",
             params![branch.to_bytes(),f.c.to_bytes()])?;
        tx.execute("INSERT INTO contexts(context_id,scope_id,parent_context_id,context_kind,created_utc_ms)
             VALUES(?,?,?,'branch',0)",
             params![branch.to_bytes(),f.s.to_bytes(),f.c.to_bytes()])?;
        Ok(())
    }).unwrap();
    f.v.write(DbFile::Workspace, |tx| {
        tx.execute(
            "INSERT INTO moc_fact_states(fact_id,context_id,profile_id,profile_kind,
             attribute_code,value,start_mode,start_chapter_id,end_mode,end_chapter_id,
             basis_code,created_utc_ms)
             SELECT ?,?,profile_id,profile_kind,attribute_code,value,start_mode,
             start_chapter_id,end_mode,end_chapter_id,basis_code,created_utc_ms
             FROM moc_fact_states WHERE fact_id=?",
            params![Uuid::new_v4().as_bytes(), branch.to_bytes(), a.as_bytes()],
        )?;
        Ok(())
    })
    .unwrap();
    f.slide(3, None).unwrap();
    f.job(a, "open", EMPTY, 0);
    f.count_jobs(1)
}
#[test]
fn recurrent_16() {
    let (f, a) = dismissed();
    f.slide(3, Some(4)).unwrap();
    f.job(a, "done", EMPTY, 0);
    f.slide(3, None).unwrap();
    f.job(a, "open", EMPTY, 0)
}
#[test]
fn no_timeline_17() {
    let f = Case::new();
    let ids = f.pair();
    let scene = f.facts(1, |x| {
        x.record_from(OpId::new(), A, Scene(f.timeline.1), 4)
            .unwrap()
            .fact_id
    });
    f.archive(3, true);
    f.archive(3, false);
    f.feature("tl.lin", false);
    f.slide(3, None).unwrap();
    f.lost(ids[0], "done", &[Chapter(f.ch[3])], 0);
    f.lost(scene, "done", &[Scene(f.timeline.1)], 1);
    f.count_jobs(2);
    f.archive(7, true);
    for id in ids {
        f.lost(id, "open", &[Chapter(f.ch[7])], 0)
    }
    f.lost(scene, "done", &[Scene(f.timeline.1)], 1)
}
#[test]
fn unrelated_scene_18() {
    let f = Case::new();
    f.fact(0, 1, A);
    f.bind_scene();
    // Làm hỏng byte nội dung của Doc ở xa, giữ nguyên revision bất biến của N4.
    f.v.write(DbFile::Workspace, |tx| {
        let changed = tx.execute(
            "UPDATE content_blobs SET payload=x'FF' WHERE content_key IN
             (SELECT content_key FROM doc_revisions JOIN chapter_docs USING(doc_id)
              WHERE chapter_id=?)",
            [f.ch[9].to_bytes()],
        )?;
        assert_eq!(changed, 1);
        Ok(())
    })
    .unwrap();
    f.timeline.2.set(0);
    lilikan_core::modules::m04_tl::archive_scene_with_hooks(
        &f.v,
        f.c,
        f.timeline.1,
        OpId::new(),
        7,
        &[&FactsShift(&f.timeline)],
    )
    .unwrap();
    assert_eq!(f.timeline.2.get(), 0);
    f.count_jobs(0)
}

// Neo mất vị trí vẫn còn nằm trong Chương theo Doc của phần đầu.
impl Case {
    fn bind_scene(&self) {
        self.v.write(DbFile::Workspace,|tx|{
            let scene=self.timeline.1;
            tx.execute(
                "INSERT INTO tl_scenes(context_id,scene_id,title,created_utc_ms)
                 VALUES(?,?,'A',1)",params![self.c.to_bytes(),scene.as_bytes()])?;
            for n in [3,4]{
                let anchor=Uuid::new_v4();
                tx.execute(
                    "INSERT INTO text_anchors(anchor_id,doc_id,context_id,anchor_role,owner_part,created_utc_ms)
                     SELECT ?,doc_id,context_id,'prose','m04_tl',1 FROM chapter_docs
                     WHERE context_id=? AND chapter_id=?",
                    params![anchor.as_bytes(),self.c.to_bytes(),self.ch[n].to_bytes()])?;
                tx.execute(
                    "INSERT INTO anchor_revisions(anchor_id,binding_no,doc_id,revision_id,
                     start_paragraph_id,start_offset,end_paragraph_id,end_offset,attachment_code,bound_utc_ms)
                     SELECT a.anchor_id,1,a.doc_id,r.revision_id,'p',0,'p',0,'lost',1
                     FROM text_anchors a JOIN doc_revisions r USING(doc_id) WHERE a.anchor_id=? LIMIT 1",
                    [anchor.as_bytes()])?;
                tx.execute("UPDATE text_anchors SET current_binding_no=1 WHERE anchor_id=?",[anchor.as_bytes()])?;
                tx.execute(
                    "INSERT INTO tl_scene_parts(context_id,scene_part_id,scene_id,part_order,
                     prose_anchor_id,prose_binding_no) VALUES(?,?,?,?,?,1)",
                    params![self.c.to_bytes(),Uuid::new_v4().as_bytes(),scene.as_bytes(),n as i64,anchor.as_bytes()])?;
            }
            Ok(())}).unwrap()
    }
}

#[test]
fn first_part_after_archive_across_batches() {
    let f = Case::new();
    f.bind_scene();
    let a = f.scene();
    archive_chapter(
        &f.v,
        LifecycleReq {
            op_id: OpId::new(),
            story_id: f.s,
            context_id: None,
            id: f.ch[3],
        },
        7,
        &[&FactsShift(&TimelineReadProvider)],
    )
    .unwrap();
    f.lost(a, "open", &[Scene(f.timeline.1)], 0);
    f.sql("UPDATE tl_scenes SET planning_code='cut'");
    f.v.write(DbFile::Workspace, |tx| {
        let mut chapters = vec![f.ch[4]; 500];
        assert!(
            TimelineReadProvider
                .scenes_of_chapters(tx, f.c, &chapters)?
                .is_empty()
        );
        chapters.push(f.ch[3]);
        assert_eq!(
            TimelineReadProvider.scenes_of_chapters(tx, f.c, &chapters)?,
            [f.timeline.1]
        );
        Ok(())
    })
    .unwrap();
}

#[test]
fn removed_missing_stays_done_until_rechecked() {
    let f = Case::new();
    let a = f.fact(0, 3, A);
    let missing = [Chapter(f.ch[3])];
    f.archive(3, true);
    f.lost(a, "open", &missing, 0);
    f.remove(0, a);
    f.restore(0, a);
    f.lost(a, "done", &missing, 0);
}

#[test]
fn removing_other_span_closes_existing_conflict() {
    let mut f = Case::new();
    let a = f.scene();
    let b = f.facts(0, |x| {
        x.record_span(OpId::new(), B, Chapter(f.ch[0]), Chapter(f.ch[2]), 4)
            .unwrap()
            .fact_id
    });
    f.timeline.0 = f.ch[1];
    f.notify_scene();
    f.job(a, "open", "conflict", 0);
    f.facts(0, |x| {
        x.record_span(OpId::new(), B, Chapter(f.ch[0]), Chapter(f.ch[1]), 6)
            .unwrap()
            .fact_id
    });
    f.remove(0, b);
    f.job(a, "done", "conflict", 0);
    f.count_jobs(1)
}

// P-M69, ca 17 và P-F77, ca 3: biên kia là cảnh, nhưng việc chỉ do Chương thì Chương trở lại là đóng,
// Timeline bật hay tắt đều vậy. Việc do cảnh thì ca 17 ở trên giữ nguyên.
fn only_job_id(f: &Case) -> Uuid {
    f.count_jobs(1);
    f.v.read(DbFile::Workspace, |db| {
        Ok(db.query_row(
            "SELECT item_id FROM review_queue WHERE source_part='m07_moc'",
            [],
            |row| row.get(0).map(Uuid::from_bytes),
        )?)
    })
    .unwrap()
}

fn mixed_span(f: &Case, chapter: usize) -> Uuid {
    let scene = Scene(f.timeline.1);
    let bound = Chapter(f.ch[chapter]);
    let (start, end) = if chapter < 3 {
        (bound, scene)
    } else {
        (scene, bound)
    };
    f.facts(0, |x| {
        x.record_span(OpId::new(), A, start, end, 4)
            .unwrap()
            .fact_id
    })
}

fn check_mixed_boundary(chapter: usize, enabled: bool) {
    let f = Case::new();
    let id = mixed_span(&f, chapter);
    if !enabled {
        f.feature("tl.lin", false);
    }
    let missing = [Chapter(f.ch[chapter])];
    f.archive(chapter, true);
    f.lost(id, "open", &missing, 0);
    let item = only_job_id(&f);
    f.archive(chapter, false);
    f.lost(id, "done", &missing, 0);
    assert_eq!(only_job_id(&f), item);
}

#[test]
fn mixed_boundary_chapter_first() {
    check_mixed_boundary(1, false);
}

#[test]
fn mixed_boundary_chapter_last() {
    check_mixed_boundary(7, false);
}

#[test]
fn mixed_boundary_timeline_enabled() {
    check_mixed_boundary(1, true);
    check_mixed_boundary(7, true);
}

// P-M69, bất biến 4: hết lý do thì đóng cả việc đã bỏ qua, nên lý do trở lại là mở lại.
#[test]
fn mixed_boundary_closes_dismissed_work() {
    let f = Case::new();
    let id = mixed_span(&f, 1);
    let missing = [Chapter(f.ch[1])];
    f.archive(1, true);
    f.dismiss();
    let item = only_job_id(&f);
    f.feature("tl.lin", false);
    f.archive(1, false);
    f.lost(id, "done", &missing, 0);
    f.archive(1, true);
    f.lost(id, "open", &missing, 0);
    assert_eq!(only_job_id(&f), item);
}

#[test]
fn chapter_only_move_still_checks_order() {
    let f = Case::new();
    let id = f.facts(0, |x| {
        x.record_span(OpId::new(), A, Chapter(f.ch[1]), Chapter(f.ch[7]), 4)
            .unwrap()
            .fact_id
    });
    f.slide(1, None).unwrap();
    f.job(id, "open", EMPTY, 0);
    f.count_jobs(1);
}
