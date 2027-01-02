//! Nghiệm thu P-M89 với Timeline và Thư viện thật: việc thiếu giờ đi theo mạch kể trong cùng giao dịch.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::{error::AppError, id::*},
    contracts::{calendar::v1 as calendar, timeline::v1::*},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
        n3_editor::{
            anchor::{AnchorRange, Boundary},
            *,
        },
        n6_framework::configuration::*,
    },
    modules::{
        m04_tl::{
            SceneFields, ScenePosition, TimelineKey, TimelineReadProvider,
            archive_scene_with_hooks, create_scene, create_timeline, parts,
            restore_scene_with_hooks,
        },
        m05_cal::*,
    },
};
use rusqlite::{Transaction, params, types::Value as Cell};
use serde_json::json;
use std::collections::BTreeMap;
use uuid::Uuid;

struct Dir(std::path::PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Mỗi Chương một cảnh có bản văn, nên dời Chương là đổi thứ tự kể của cảnh.
struct Case {
    v: Vault,
    _dir: Dir,
    story: StoryId,
    ctx: ContextId,
    key: TimelineKey,
    chapters: Vec<ChapterId>,
    scenes: Vec<Uuid>,
}

const HOOK: SceneTimeReviews = SceneTimeReviews(&TimelineReadProvider);

impl Case {
    fn new(n: usize) -> Self {
        let dir = Dir(std::env::temp_dir().join(Uuid::new_v4().to_string()));
        template::seed(&dir.0);
        let v = Vault::open(&dir.0).unwrap();
        let story = lib_story_create(&v, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        let ctx = lib_story_get(&v, LibStoryGetReq { story_id: story })
            .unwrap()
            .context_id;
        for key in ["tl.lin", "tl.world"] {
            switch(&v, story, key, true);
        }
        let key = create_timeline(&v, ctx, OpId::new(), "Mạch").unwrap().key;
        let mut c = Self {
            v,
            _dir: dir,
            story,
            ctx,
            key,
            chapters: vec![],
            scenes: vec![],
        };
        for _ in 0..n {
            let chapter = c.chapter();
            let scene = c.scene();
            c.write(chapter, scene);
            c.chapters.push(chapter);
            c.scenes.push(scene);
        }
        c
    }
    fn run<T>(&self, action: impl FnOnce(&Transaction) -> T) -> T {
        self.v
            .write(DbFile::Workspace, |tx| Ok(action(tx)))
            .unwrap()
    }
    fn chapter(&self) -> ChapterId {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: self.story,
            context_id: Some(self.ctx),
            volume_id: None,
        };
        lib_chapter_create(&self.v, req, 1).unwrap().chapter_id
    }
    fn scene(&self) -> Uuid {
        let fields = SceneFields {
            title: "Cảnh",
            summary: None,
            type_code: None,
        };
        let last = ScenePosition {
            volume_id: None,
            before_scene_id: None,
        };
        create_scene(&self.v, self.key, OpId::new(), fields, last, 1).unwrap()
    }
    /// Lưu một đoạn cho Chương rồi neo cảnh vào đoạn đó.
    fn write(&self, chapter: ChapterId, scene: Uuid) {
        let doc: [u8; 16] = self.run(|tx| {
            let sql = "SELECT doc_id FROM chapter_docs WHERE chapter_id=?1 AND role_code='main'";
            tx.query_row(sql, [chapter.to_bytes()], |r| r.get(0))
                .unwrap()
        });
        let target = DocTarget {
            doc_id: DocId::from_bytes(doc),
            context_id: self.ctx,
        };
        let e = Editor::new(self.v.clone());
        let pane_id = "pane".to_string();
        let edit_token = e.acquire_edit_rights(target, &pane_id).unwrap();
        let open = EdDocOpenReq {
            continue_writing: false,
            target,
            pane_id: pane_id.clone(),
            is_main_pane: true,
            workspace_key: None,
        };
        let expected_rev = e.ed_doc_open(open).unwrap().revision_id;
        let save = EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id,
            edit_token,
            expected_rev,
            save_kind: SaveKind::Auto,
            content: json!({"type":"doc","content":[
                {"type":"paragraph","attrs":{"id":"p"},"content":[{"type":"text","text":"abcd"}]}
            ]}),
        };
        let revision_id = e.ed_doc_save(save).unwrap().revision_id;
        e.release_edit_rights(edit_token).unwrap();
        let at = |offset| Boundary {
            paragraph_id: "p".into(),
            offset,
        };
        let range = AnchorRange {
            revision_id,
            start: at(0),
            end: at(1),
        };
        self.run(|tx| {
            let prose = Some((parts::Role::Prose, target, range));
            parts::append(tx, self.ctx, scene, None, prose, 1).unwrap();
        });
    }
    fn set(&self, scene: Uuid, start: i64, end: Option<i64>) {
        let mark = |minute| MarkJson(json!(["w", minute]));
        let input = SceneTimeInput {
            start: Some(mark(start)),
            end: end.map(mark),
            ..Default::default()
        };
        self.put(scene, Some(input)).unwrap();
    }
    fn put(&self, scene: Uuid, input: Option<SceneTimeInput>) -> Result<(), AppError> {
        self.v.write(DbFile::Workspace, |tx| {
            set_scene_time(tx, &TimelineReadProvider, self.ctx, scene, input, 5).map(|_| ())
        })
    }
    fn view(&self, scene: Uuid) -> SceneTimeView {
        self.run(|tx| scene_times(tx, &TimelineReadProvider, self.ctx, &[scene]).unwrap())
            .remove(0)
    }
    fn move_chapter(
        &self,
        i: usize,
        before: Option<usize>,
        hook: &SceneTimeReviews,
    ) -> Result<(), AppError> {
        let req = LibChapterMoveReq {
            op_id: OpId::new(),
            story_id: self.story,
            context_id: Some(self.ctx),
            chapter_id: self.chapters[i],
            volume_id: None,
            before_chapter_id: before.map(|i| self.chapters[i]),
        };
        lib_chapter_move_with_hooks(&self.v, req, 6, &[hook]).map(|_| ())
    }
    fn chapter_life(
        &self,
        i: usize,
        archive: bool,
        hook: &SceneTimeReviews,
    ) -> Result<(), AppError> {
        let req = LifecycleReq {
            op_id: OpId::new(),
            story_id: self.story,
            context_id: Some(self.ctx),
            id: self.chapters[i],
        };
        if archive {
            archive_chapter(&self.v, req, 7, &[hook])
        } else {
            restore_chapter(&self.v, req, true, 7, &[hook])
        }
    }
    fn scene_life(&self, i: usize, archive: bool, hook: &SceneTimeReviews) -> Result<(), AppError> {
        let action = if archive {
            archive_scene_with_hooks
        } else {
            restore_scene_with_hooks
        };
        action(&self.v, self.ctx, self.scenes[i], OpId::new(), 8, &[hook]).map(|_| ())
    }
    /// Việc đang mở theo số thứ tự cảnh.
    fn open(&self) -> BTreeMap<usize, String> {
        self.run(|tx| {
            tx.prepare(
                "SELECT target_id,json_extract(payload,'$.missing') FROM review_queue
                 WHERE source_part='m05_cal' AND item_kind='scene_missing_time' AND state='open'",
            )
            .unwrap()
            .query_map([], |r| Ok((Uuid::from_bytes(r.get(0)?), r.get(1)?)))
            .unwrap()
            .map(|row| {
                let (id, part) = row.unwrap();
                (self.scenes.iter().position(|s| *s == id).unwrap(), part)
            })
            .collect()
        })
    }
    fn dump(&self) -> Vec<Vec<Cell>> {
        self.run(|tx| {
            let mut all = vec![];
            for table in [
                "cal_scene_times",
                "review_queue",
                "chapter_placements",
                "objects",
                "core_events",
            ] {
                let mut q = tx.prepare(&format!("SELECT * FROM {table}")).unwrap();
                let n = q.column_count();
                let rows = q
                    .query_map([], |r| (0..n).map(|i| r.get(i)).collect())
                    .unwrap()
                    .collect::<rusqlite::Result<Vec<Vec<Cell>>>>()
                    .unwrap();
                all.extend(rows);
            }
            all
        })
    }
}

fn switch(v: &Vault, story: StoryId, key: &str, on: bool) {
    let req = CfgModuleSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(story),
        change: ModuleChange::Feature {
            feature_key: key.into(),
            enabled: on.into(),
        },
    };
    cfg_module_set(v, req, 2).unwrap();
}
fn todo(items: &[(usize, &str)]) -> BTreeMap<usize, String> {
    items
        .iter()
        .map(|(i, part)| (*i, part.to_string()))
        .collect()
}

// Nghiệm thu P-M89: 1, 3, 11
#[test]
fn moving_chapters_updates_ends_and_reviews() {
    let c = Case::new(5);
    let s = &c.scenes;
    c.set(s[1], 30, None);
    c.set(s[2], 50, None);
    c.set(s[4], 20, None);
    assert_eq!(c.open(), todo(&[(2, "end"), (3, "start")]));
    assert_eq!(c.view(s[1]).end_world_min, Some(50.));

    // Dời D lên đầu: D đứng trước cảnh đầu tiên có giờ, C nay đứng trước E là cảnh sớm hơn.
    c.move_chapter(3, Some(0), &HOOK).unwrap();
    assert_eq!(c.open(), todo(&[(2, "end")]));
    assert_eq!(c.view(s[2]).end_reason, Some(EndReason::NextEarlier));

    // Dời C lên trước B rồi E lên trước cả hai trong một lượt: E, C, B.
    let stamp = c.run(|tx| narrative_stamp(tx, c.ctx).unwrap());
    let req = MoveChapters {
        op_id: OpId::new(),
        story_id: c.story,
        context_id: c.ctx,
        stamp,
        volume: MoveVolume::None,
        moves: vec![
            (c.chapters[2], Some(c.chapters[1])),
            (c.chapters[4], Some(c.chapters[2])),
        ],
    };
    move_chapters(&c.v, req, 6, &[&HOOK]).unwrap();
    assert_eq!(c.view(s[4]).end_world_min, Some(50.));
    assert_eq!(c.view(s[2]).end_reason, Some(EndReason::NextEarlier));
    assert_eq!(c.view(s[1]).end_reason, Some(EndReason::NoNext));
    assert_eq!(c.open(), todo(&[(2, "end")]));
}

// Nghiệm thu P-M89: 5
#[test]
fn planned_scene_and_undivided_chapter_are_skipped() {
    let mut c = Case::new(1);
    c.chapter();
    let planned = c.scene();
    let chapter = c.chapter();
    let last = c.scene();
    c.write(chapter, last);
    c.scenes.extend([planned, last]);
    c.set(c.scenes[0], 0, None);
    c.set(last, 9, None);
    let first = c.view(c.scenes[0]);
    assert_eq!(
        (first.end_world_min, first.next_scene_id),
        (Some(9.), Some(last))
    );
    // Cảnh dự kiến gắn được giờ nhưng chưa có vị trí trong mạch kể.
    c.set(planned, 4, None);
    assert_eq!(c.view(planned).end_reason, Some(EndReason::NotWritten));
    assert_eq!(c.open(), todo(&[]));
}

// Nghiệm thu P-M89: 10
#[test]
fn archiving_closes_and_restoring_reopens() {
    let c = Case::new(3);
    c.set(c.scenes[0], 0, None);
    let opened = todo(&[(0, "end"), (1, "start"), (2, "start")]);
    assert_eq!(c.open(), opened);
    c.scene_life(1, true, &HOOK).unwrap();
    assert_eq!(c.open(), todo(&[(0, "end"), (2, "start")]));
    c.chapter_life(0, true, &HOOK).unwrap();
    assert_eq!(c.open(), todo(&[]));
    assert_eq!(c.view(c.scenes[0]).start_world_min, Some(0.));
    c.chapter_life(0, false, &HOOK).unwrap();
    c.scene_life(1, false, &HOOK).unwrap();
    assert_eq!(c.open(), opened);

    // Việc đã bỏ qua còn nguyên sau một lượt Lưu trữ và khôi phục.
    c.run(|tx| {
        let sql = "UPDATE review_queue SET state='dismissed',resolved_utc_ms=9 WHERE target_id=?1";
        assert_eq!(tx.execute(sql, [c.scenes[1].as_bytes()]).unwrap(), 1);
    });
    c.scene_life(1, true, &HOOK).unwrap();
    c.scene_life(1, false, &HOOK).unwrap();
    assert_eq!(c.open(), todo(&[(0, "end"), (2, "start")]));
}

/// Timeline đọc cảnh được nhưng không đọc nổi mạch kể.
struct Broken;
impl TimelineProvider<Transaction<'_>> for Broken {
    fn narrative_units(
        &self,
        _: &Transaction,
        _: NarrativeUnitsRequest,
    ) -> Result<Vec<NarrativeUnit>, AppError> {
        Err(AppError::new("db.integrity"))
    }
    fn scene_get(&self, tx: &Transaction, r: SceneGetRequest) -> Result<SceneGetResult, AppError> {
        TimelineReadProvider.scene_get(tx, r)
    }
    fn presence(&self, _: &Transaction, _: PresenceRequest) -> Result<Vec<Presence>, AppError> {
        unreachable!()
    }
}

// Nghiệm thu P-M89: 12
#[test]
fn hook_errors_roll_the_whole_action_back() {
    let c = Case::new(3);
    c.set(c.scenes[0], 0, None);
    let before = c.dump();
    let broken = SceneTimeReviews(&Broken);
    for result in [
        c.move_chapter(0, None, &broken),
        c.chapter_life(1, true, &broken),
        c.scene_life(1, true, &broken),
    ] {
        assert_eq!(result.unwrap_err().code, "db.integrity");
        assert_eq!(c.dump(), before);
    }
    // Lỗi đọc lúc ghi giờ: bên gọi có bỏ qua lỗi mà vẫn commit thì cũng không còn hàng dở.
    let e = c.run(|tx| set_scene_time(tx, &Broken, c.ctx, c.scenes[0], None, 9).unwrap_err());
    assert_eq!(e.code, "db.integrity");
    assert_eq!(c.dump(), before);
}

// Nghiệm thu P-M89: 19, 20
#[test]
fn switched_off_moves_leave_reviews_alone() {
    let c = Case::new(3);
    c.set(c.scenes[0], 0, None);
    c.set(c.scenes[1], 5, None);
    let old = todo(&[(1, "end"), (2, "start")]);
    assert_eq!(c.open(), old);
    for key in ["tl.world", "tl.lin"] {
        switch(&c.v, c.story, key, false);
        c.move_chapter(2, Some(0), &HOOK).unwrap();
        assert_eq!(c.open(), old, "{key}");
        let refused = c.put(c.scenes[0], None).unwrap_err().code;
        let expected = if key == "tl.lin" {
            "contract.provider_off"
        } else {
            "module.off"
        };
        assert_eq!(refused, expected);
        if key == "tl.lin" {
            let view = c.view(c.scenes[0]);
            assert_eq!((view.start_world_min, view.end_world_min), (Some(0.), None));
        }
        switch(&c.v, c.story, key, true);
        c.run(|tx| refresh_scene_time_reviews(tx, &TimelineReadProvider, c.ctx, 9).unwrap());
        assert_eq!(c.open(), todo(&[]), "{key}");
        c.move_chapter(2, None, &HOOK).unwrap();
        assert_eq!(c.open(), old);
    }
}

// Nghiệm thu P-M89: 17, 24
#[test]
fn real_timeline_refuses_unusable_scenes() {
    let c = Case::new(3);
    c.scene_life(0, true, &HOOK).unwrap();
    c.run(|tx| {
        let sql = "UPDATE tl_scenes SET planning_code='cut' WHERE scene_id=?1";
        tx.execute(sql, [c.scenes[1].as_bytes()]).unwrap();
        let sql = "UPDATE objects SET lifecycle='purged_stub' WHERE object_id=?1";
        tx.execute(sql, [c.scenes[2].as_bytes()]).unwrap();
    });
    for (i, code) in [
        (0, "notfound.archived"),
        (1, "input.invalid"),
        (2, "notfound.object"),
    ] {
        assert_eq!(c.put(c.scenes[i], None).unwrap_err().code, code);
    }
}

/// Tập việc tính lại từ bảng, không dùng Timeline hay mã của M5.
fn expected(c: &Case, gap: i64) -> BTreeMap<usize, String> {
    let rows: Vec<(usize, Option<i64>, Option<i64>)> = c.run(|tx| {
        tx.prepare(
            "SELECT p.chapter_id,CAST(t.start_world_min AS INTEGER),CAST(t.end_world_min AS INTEGER)
             FROM chapter_placements p JOIN objects co ON co.object_id=p.chapter_id
             JOIN chapter_docs d ON d.chapter_id=p.chapter_id AND d.role_code='main'
             JOIN text_anchors a ON a.doc_id=d.doc_id
             JOIN tl_scene_parts s ON s.prose_anchor_id=a.anchor_id
             JOIN objects so ON so.object_id=s.scene_id
             LEFT JOIN cal_scene_times t ON t.scene_id=s.scene_id AND t.context_id=p.context_id
             WHERE p.context_id=?1 AND co.lifecycle='active' AND so.lifecycle='active'
             ORDER BY p.sort_key",
        )
        .unwrap()
        .query_map(params![c.ctx.to_bytes()], |r| {
            let chapter = ChapterId::from_bytes(r.get(0)?);
            let i = c.chapters.iter().position(|x| *x == chapter).unwrap();
            Ok((i, r.get(1)?, r.get(2)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
    });
    let mut out = BTreeMap::new();
    let first = rows.iter().position(|(_, start, _)| start.is_some());
    for n in first.unwrap_or(rows.len())..rows.len() {
        let (i, start, end) = rows[n];
        let Some(start) = start else {
            out.insert(i, "start".to_string());
            continue;
        };
        if end.is_none()
            && let Some((_, next, _)) = rows.get(n + 1)
            && !next.is_some_and(|next| (start..=start + gap).contains(&next))
        {
            out.insert(i, "end".to_string());
        }
    }
    out
}

/// Tập việc sau mỗi thao tác ngẫu nhiên khớp tập tính lại từ đầu (Nghiệm thu P-M89).
#[test]
fn random_actions_match_a_full_recount() {
    const GAP: i64 = 12;
    let c = Case::new(12);
    c.run(|tx| {
        let sql = "INSERT INTO cal_story_origins(story_id,gap_threshold_min) VALUES(?1,?2)";
        tx.execute(sql, params![c.story.to_bytes(), GAP as f64])
            .unwrap();
    });
    let mut seed = 89_u64;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let (mut scenes, mut chapters) = ([false; 12], [false; 12]);
    let mut done = [0; 5];
    for step in 0..200 {
        let i = pick(12);
        let kind = [0, 0, 0, 1, 2, 2, 3, 4][pick(8)];
        done[kind] += 1;
        match kind {
            0 | 1 if scenes[i] => {
                assert_eq!(
                    c.put(c.scenes[i], None).unwrap_err().code,
                    "notfound.archived"
                )
            }
            0 => {
                let start = pick(30) as i64;
                let end = (pick(4) == 0).then(|| pick(30) as i64);
                c.set(c.scenes[i], start, end)
            }
            1 => c.put(c.scenes[i], None).unwrap(),
            2 => {
                let j = pick(12);
                if i != j && !chapters[i] && !chapters[j] {
                    c.move_chapter(i, Some(j), &HOOK).unwrap()
                }
            }
            3 => {
                c.scene_life(i, !scenes[i], &HOOK).unwrap();
                scenes[i] = !scenes[i];
            }
            _ => {
                c.chapter_life(i, !chapters[i], &HOOK).unwrap();
                chapters[i] = !chapters[i];
            }
        }
        assert_eq!(
            c.open(),
            expected(&c, GAP),
            "step {step}, action {kind} on {i}"
        );
    }
    assert!(done.iter().all(|n| *n > 5), "{done:?}");
}

// Nghiệm thu P-M98: ca ở Mục tiêu trên kho thật có Timeline.
#[test]
fn calendar_contract_answers_the_goal_with_the_real_timeline() {
    use calendar::CalendarProvider;
    let reader = CalendarReader {
        timeline: &TimelineReadProvider,
    };
    let c = Case::new(3);
    switch(&c.v, c.story, "tl.cal", true);
    c.set(c.scenes[0], 100, None);
    c.set(c.scenes[1], 160, None);
    c.set(c.scenes[2], 300, Some(360));
    c.run(|tx| {
        let lunar = create_calendar(tx, OpId::new(), c.story.0, "amduong", "Âm", 0., 3).unwrap();
        let flood = create_event(tx, OpId::new(), c.ctx, "Lũ về", None, 6).unwrap();
        let time = EventTime {
            start: Mark::World(120.),
            start_length_min: None,
            end: None,
            end_length_min: None,
        };
        set_event_time(tx, c.ctx, flood, Some(time), 7).unwrap();
        let lines = reader
            .lines(tx, calendar::LinesRequest { context_id: c.ctx })
            .unwrap();
        assert_eq!(lines.len(), 1);
        let request = calendar::SceneTimesRequest {
            context_id: c.ctx,
            scene_ids: c.scenes.clone(),
        };
        let times: Vec<_> = reader
            .scene_times(tx, request)
            .unwrap()
            .into_iter()
            .map(|t| {
                (
                    t.line_id,
                    t.start_world_min,
                    t.end_world_min,
                    t.end_inferred,
                )
            })
            .collect();
        let line = Some(lines[0].id);
        assert_eq!(
            times,
            [
                (line, Some(100.), Some(160.), true),
                (line, Some(160.), Some(300.), true),
                (line, Some(300.), Some(360.), false),
            ]
        );
        let request = calendar::EventsInRangeRequest {
            context_id: c.ctx,
            line_id: lines[0].id,
            from_world_min: Some(100.),
            to_world_min: Some(160.),
        };
        let events = reader.events_in_range(tx, request).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_id, flood);
        let request = calendar::FormatRequest {
            calendar_id: lunar,
            world_min: 1_192_385.,
            min_level: None,
            length_min: None,
            style: None,
        };
        assert_eq!(
            reader.format(tx, request).unwrap().text,
            "ngày 3 tháng Tư nhuận năm 3 (Bính Dần) · Nhâm Tý · 01:05"
        );
    });
}
