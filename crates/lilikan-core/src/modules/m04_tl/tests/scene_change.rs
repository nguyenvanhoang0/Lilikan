//! Nghiệm thu P-M66 bằng điểm nối giả ghi lại từng lời gọi.
use super::super::{
    parts::{self, PartKey, Role},
    reader::narrative,
};
use super::*;
use crate::{
    common::breakpoint::with_breakpoints,
    contracts::{
        scene_change::{RelocatedScene, SceneChange, SceneChangeHook},
        timeline::v1::{NarrativeUnit, NarrativeUnitKind, NarrativeUnitsRequest},
    },
    foundation::n3_editor::{
        DocTarget,
        anchor::{AnchorRange, Boundary},
    },
};
use rusqlite::Transaction;
use std::cell::RefCell;

mod before;

type Pair = (Option<ChapterId>, Option<Uuid>);

fn pairs(units: &[NarrativeUnit]) -> Vec<Pair> {
    units.iter().map(|u| (u.chapter_id, u.scene_id)).collect()
}

fn read(tx: &Transaction, context_id: ContextId) -> Vec<NarrativeUnit> {
    let request = NarrativeUnitsRequest {
        context_id,
        from_chapter_id: None,
        to_chapter_id: None,
    };
    narrative(tx, request).unwrap()
}

#[derive(Debug, PartialEq)]
struct Call {
    scenes: Vec<Uuid>,
    before: Vec<Pair>,
    after: Vec<Pair>,
    relocated: Vec<RelocatedScene>,
    now: UtcMs,
}

/// Mỗi lời gọi còn kiểm rằng kho lúc báo đã ở trạng thái sau ghi.
#[derive(Default)]
struct Log(RefCell<Vec<Call>>);

impl Log {
    fn take(&self) -> Vec<Call> {
        self.0.take()
    }
    fn one(&self) -> Call {
        let mut calls = self.take();
        assert_eq!(calls.len(), 1);
        calls.remove(0)
    }
}

impl SceneChangeHook for Log {
    fn apply(&self, tx: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError> {
        let full = read(tx, change.context_id);
        let projected: Vec<_> = full
            .iter()
            .filter(|unit| {
                change
                    .after
                    .iter()
                    .chain(change.before)
                    .any(|other| other.chapter_id == unit.chapter_id)
            })
            .cloned()
            .collect();
        assert_eq!(projected, change.after);
        self.0.borrow_mut().push(Call {
            scenes: change.scenes.to_vec(),
            before: pairs(change.before),
            after: pairs(change.after),
            relocated: change.relocated(),
            now: change.now,
        });
        Ok(())
    }
}

fn moved(scene_id: Uuid, from: Option<ChapterId>, to: Option<ChapterId>) -> RelocatedScene {
    RelocatedScene { scene_id, from, to }
}

struct Case {
    f: Fixture,
    log: Log,
    c20: ChapterId,
    c21: ChapterId,
    doc20: (DocTarget, Uuid),
    doc21: (DocTarget, Uuid),
}

impl Case {
    fn new() -> Self {
        let f = Fixture::new();
        let [c20, c21] = [f.chapter(None), f.chapter(None)];
        let [doc20, doc21] = [c20, c21].map(|chapter| {
            let target = f.prose(chapter);
            (target, f.save_text(target, &["p", "q"]))
        });
        Self {
            f,
            log: Log::default(),
            c20,
            c21,
            doc20,
            doc21,
        }
    }

    fn part(&self, scene: Uuid, doc: (DocTarget, Uuid), paragraph: &str, role: Role) -> PartKey {
        self.f.link(scene, doc.0, doc.1, paragraph, 0, role);
        self.f.run(|tx| {
            parts::list(tx, self.f.context, scene)
                .unwrap()
                .pop()
                .unwrap()
                .key
        })
    }

    /// Bọc một thao tác trên phần cảnh như bên gọi thật.
    fn wrap<T>(
        &self,
        hooks: &[&dyn SceneChangeHook],
        scenes: &[Uuid],
        body: impl FnOnce(&Transaction) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        self.f.vault.write(DbFile::Workspace, |tx| {
            with_scene_hooks(
                tx,
                self.f.context,
                NOW,
                hooks,
                Some(scenes),
                body,
                |_, _| Ok(scenes.to_vec()),
            )
        })
    }

    fn units(&self) -> Vec<Pair> {
        self.f.run(|tx| pairs(&read(tx, self.f.context)))
    }

    fn move_before(&self, scene: Uuid, before: Option<Uuid>, now: UtcMs) {
        let position = ScenePosition {
            volume_id: None,
            before_scene_id: before,
        };
        let hooks: &[&dyn SceneChangeHook] = &[&self.log];
        move_scene_with_hooks(&self.f.vault, self.f.context, scene, position, now, hooks).unwrap();
    }

    fn count(&self, table: &str) -> i64 {
        self.f.run(|tx| {
            tx.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                .unwrap()
        })
    }
}

fn range(revision_id: Uuid, start: i64, end: i64) -> AnchorRange {
    let at = |offset| Boundary {
        paragraph_id: "p".into(),
        offset,
    };
    AnchorRange {
        revision_id,
        start: at(start),
        end: at(end),
    }
}

// Nghiệm thu P-M78 ca 4 và P-M66 ca 1: gỡ neo rồi gắn sang Chương 21 là hai lời gọi.
#[test]
fn unlink_then_attach_reports_each_step() {
    let c = Case::new();
    let key = c.f.timeline();
    let scene = c.f.scene(key, "20.3");
    let left = c.f.scene(key, "left");
    let right = c.f.scene(key, "right");
    c.part(left, c.doc21, "p", Role::Prose);
    c.part(right, c.doc21, "q", Role::Prose);
    let part = c.part(scene, c.doc20, "p", Role::Prose);
    let at20 = vec![(Some(c.c20), Some(scene))];
    let nowhere = vec![(Some(c.c20), None), (None, Some(scene))];
    let at21 = vec![
        (Some(c.c21), Some(left)),
        (Some(c.c21), Some(scene)),
        (Some(c.c21), Some(right)),
    ];

    c.wrap(&[&c.log], &[scene], |tx| {
        parts::unlink(tx, part, Role::Prose, NOW)
    })
    .unwrap();
    c.wrap(&[&c.log], &[scene], |tx| {
        let (target, revision) = c.doc21;
        parts::attach(tx, part, Role::Prose, target, &range(revision, 1, 2), NOW)
    })
    .unwrap();

    assert_eq!(
        c.log.take(),
        [
            Call {
                scenes: vec![scene],
                before: at20,
                after: nowhere,
                relocated: vec![moved(scene, Some(c.c20), None)],
                now: NOW,
            },
            Call {
                scenes: vec![scene],
                before: vec![
                    (Some(c.c21), Some(left)),
                    (Some(c.c21), Some(right)),
                    (None, Some(scene))
                ],
                after: at21,
                relocated: vec![moved(scene, None, Some(c.c21))],
                now: NOW,
            },
        ]
    );
}

// Nghiệm thu P-M66 ca 2 và 11: mỗi lượt một lời gọi, gửi lại không gọi thêm.
#[test]
fn archive_and_restore_report_once_even_when_resent() {
    let c = Case::new();
    let key = c.f.timeline();
    let [first, scene] = ["20.1", "20.2"].map(|title| c.f.scene(key, title));
    c.part(first, c.doc20, "p", Role::Prose);
    c.part(scene, c.doc20, "q", Role::Prose);
    let whole = c.units()[..2].to_vec();
    let without = vec![(Some(c.c20), Some(first))];
    let (vault, context) = (&c.f.vault, c.f.context);
    let hooks: &[&dyn SceneChangeHook] = &[&c.log];

    let op = OpId::new();
    archive_scene_with_hooks(vault, context, scene, op, 11, hooks).unwrap();
    assert_eq!(
        c.log.one(),
        Call {
            scenes: vec![scene],
            before: whole.clone(),
            after: without.clone(),
            relocated: vec![moved(scene, Some(c.c20), None)],
            now: 11,
        }
    );
    archive_scene_with_hooks(vault, context, scene, op, 12, hooks).unwrap();
    assert_eq!(c.log.take(), []);

    let op = OpId::new();
    restore_scene_with_hooks(vault, context, scene, op, 13, hooks).unwrap();
    assert_eq!(
        c.log.one(),
        Call {
            scenes: vec![scene],
            before: without,
            after: whole,
            relocated: vec![moved(scene, None, Some(c.c20))],
            now: 13,
        }
    );
    restore_scene_with_hooks(vault, context, scene, op, 14, hooks).unwrap();
    assert_eq!(c.log.take(), []);
}

// Nghiệm thu P-M66 ca 3: dời cảnh chưa có bản văn, rồi dời về đúng chỗ đang đứng.
#[test]
fn move_reports_only_a_new_order() {
    let c = Case::new();
    let key = c.f.timeline();
    let [a, b, last] = ["A", "B", "C"].map(|title| c.f.scene(key, title));
    c.move_before(b, Some(a), 21);
    let call = c.log.one();
    assert_eq!((call.now, &call.scenes), (21, &vec![b]));
    assert_eq!(
        call.before[..],
        [(None, Some(a)), (None, Some(b)), (None, Some(last))]
    );
    assert_eq!(
        call.after[..],
        [(None, Some(b)), (None, Some(a)), (None, Some(last))]
    );
    // Trống ở cả hai phía: đổi thứ tự nhưng không đổi Chương.
    assert_eq!(call.relocated, []);

    c.move_before(b, Some(a), 22);
    c.move_before(b, Some(b), 22);
    c.move_before(last, None, 22);
    assert_eq!(c.log.take(), []);
}

// Nghiệm thu P-M66 ca 4: đơn vị Chương được thay bằng đơn vị cảnh.
#[test]
fn first_scene_replaces_the_chapter_unit() {
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "20.1");
    c.wrap(&[&c.log], &[scene], |tx| {
        let (target, revision) = c.doc20;
        let source = Some((Role::Prose, target, range(revision, 0, 2)));
        parts::append(tx, c.f.context, scene, None, source, NOW)
    })
    .unwrap();
    let call = c.log.one();
    assert_eq!(call.before, [(Some(c.c20), None), (None, Some(scene))]);
    assert_eq!(call.after, [(Some(c.c20), Some(scene))]);
    assert_eq!(call.relocated, [moved(scene, None, Some(c.c20))]);
}

// Nghiệm thu P-M78 ca 8 và P-M66 ca 5: phần khác lên đầu thì cảnh theo Chương của phần đó.
#[test]
fn reordering_parts_can_move_the_scene() {
    let c = Case::new();
    c.f.chapter(None);
    let scene = c.f.scene(c.f.timeline(), "20.3");
    c.part(scene, c.doc20, "p", Role::Prose);
    let second = c.part(scene, c.doc21, "p", Role::Prose);
    c.wrap(&[&c.log], &[scene], |tx| parts::reorder(tx, second, 1))
        .unwrap();
    let call = c.log.one();
    assert_eq!(
        call.before,
        [(Some(c.c20), Some(scene)), (Some(c.c21), None)]
    );
    assert_eq!(
        call.after,
        [(Some(c.c20), None), (Some(c.c21), Some(scene))]
    );
    assert_eq!(call.relocated, [moved(scene, Some(c.c20), Some(c.c21))]);
}

// Nghiệm thu P-M66 ca 6: danh sách cảnh lấy từ kết quả của thân, trong cùng giao dịch.
#[test]
fn split_reports_both_scenes_once() {
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "20.3");
    let (target, revision) = c.doc20;
    let part = c.f.run(|tx| {
        let source = Some((Role::Prose, target, range(revision, 0, 4)));
        parts::append(tx, c.f.context, scene, None, source, NOW).unwrap()
    });
    let split = |new| {
        c.f.vault
            .write(DbFile::Workspace, |tx| {
                with_scene_hooks(
                    tx,
                    c.f.context,
                    NOW,
                    &[&c.log],
                    None,
                    |tx| {
                        let point = range(revision, 2, 4).start;
                        parts::split(tx, part, Role::Prose, point, new, NOW)
                    },
                    |tx, second| {
                        let new_scene = tx.query_row(
                            "SELECT scene_id FROM tl_scene_parts WHERE scene_part_id = ?1",
                            [second.part_id.as_bytes()],
                            |r| r.get(0).map(Uuid::from_bytes),
                        )?;
                        Ok(vec![scene, new_scene])
                    },
                )
            })
            .unwrap()
    };
    let op = OpId::new();
    split(Some(parts::NewScene {
        op_id: op,
        title: "20.4",
        position: ScenePosition {
            volume_id: None,
            before_scene_id: None,
        },
    }));
    let call = c.log.one();
    let created = call.scenes[1];
    assert_eq!(call.scenes, [scene, created]);
    assert_ne!(created, scene);
    assert_eq!(call.before, [(Some(c.c20), Some(scene))]);
    assert_eq!(
        call.after,
        [(Some(c.c20), Some(scene)), (Some(c.c20), Some(created)),]
    );
    assert_eq!(call.relocated, [moved(created, None, Some(c.c20))]);
}

// Nghiệm thu P-M66 ca 7: mất phần duy nhất có neo thì cảnh về chưa có vị trí.
#[test]
fn removing_the_only_anchored_part_unplaces_the_scene() {
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "20.3");
    let part = c.part(scene, c.doc20, "p", Role::Prose);
    c.wrap(&[&c.log], &[scene], |tx| parts::remove(tx, part))
        .unwrap();
    let call = c.log.one();
    assert_eq!(call.after, [(Some(c.c20), None), (None, Some(scene))]);
    assert_eq!(call.relocated, [moved(scene, Some(c.c20), None)]);
}

// Nghiệm thu P-M66 ca 9 (hồi quy, xanh trên mã cũ): mạch kể giữ nguyên thì không gọi.
#[test]
fn edits_outside_the_narrative_are_silent() {
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "20.3");
    c.part(scene, c.doc20, "p", Role::Prose);
    let before = c.units();
    // Sửa cảnh không đi qua hàm bọc: chứng minh nó không đổi mạch kể.
    let fields = SceneFields {
        title: "Tên khác",
        summary: Some("Tóm tắt"),
        type_code: Some("action"),
    };
    update_scene(&c.f.vault, c.f.context, scene, fields).unwrap();
    assert_eq!(c.units(), before);

    let empty = c
        .wrap(&[&c.log], &[scene], |tx| {
            parts::append(tx, c.f.context, scene, Some("ghi chú"), None, NOW)
        })
        .unwrap();
    let (target, revision) = c.doc21;
    for role in [Role::Outline, Role::Prose] {
        // Neo bản văn ở phần thứ hai không đổi chỗ của cảnh.
        c.wrap(&[&c.log], &[scene], |tx| {
            parts::attach(tx, empty, role, target, &range(revision, 0, 2), NOW)
        })
        .unwrap();
    }
    c.wrap(&[&c.log], &[scene], |tx| {
        parts::relink(tx, empty, Role::Prose, &range(revision, 1, 3), NOW)
    })
    .unwrap();
    assert_eq!(c.log.take(), []);
    assert_eq!(c.units(), before);
}

/// Ghi một hàng rồi báo thành công hoặc lỗi theo `fail`.
struct Writer<'a> {
    title: &'a str,
    fail: bool,
}

impl SceneChangeHook for Writer<'_> {
    fn apply(&self, tx: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError> {
        // Điểm nối sau thấy phần điểm nối trước đã ghi.
        tx.execute(
            "UPDATE tl_scenes SET title = title || ?2 WHERE scene_id = ?1",
            rusqlite::params![change.scenes[0].as_bytes(), self.title],
        )?;
        if self.fail {
            return Err(AppError::new("conflict.state").with_detail("second hook"));
        }
        Ok(())
    }
}

fn title(c: &Case, scene: Uuid) -> String {
    c.f.run(|tx| {
        tx.query_row(
            "SELECT title FROM tl_scenes WHERE scene_id = ?1",
            [scene.as_bytes()],
            |r| r.get(0),
        )
        .unwrap()
    })
}

// Nghiệm thu P-M66 ca 10: lỗi của điểm nối thứ hai hủy cả thao tác và phần đã ghi.
// Nghiệm thu P-M78 ca 12: hồi quy, xanh trên mã cũ.
#[test]
fn second_hook_error_rolls_everything_back() {
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "20.3");
    let part = c.part(scene, c.doc20, "p", Role::Prose);
    let before = c.units();
    let counts = || ["core_events", "archive_ops", "archive_op_items"].map(|t| c.count(t));
    let rows = counts();
    let first = Writer {
        title: "+1",
        fail: false,
    };
    let second = Writer {
        title: "+2",
        fail: true,
    };
    let hooks: &[&dyn SceneChangeHook] = &[&first, &second];
    let unchanged = |error: AppError| {
        assert_eq!(error.code, "conflict.state");
        assert_eq!(error.detail.as_deref(), Some("second hook"));
        assert_eq!(c.units(), before);
        assert_eq!(counts(), rows);
        assert_eq!(title(&c, scene), "20.3");
    };

    let (vault, context) = (&c.f.vault, c.f.context);
    let op = OpId::new();
    unchanged(archive_scene_with_hooks(vault, context, scene, op, NOW, hooks).unwrap_err());
    // Bên gọi giữ giao dịch sau lỗi cũng không được để lại nửa thao tác.
    unchanged(c.f.run(|tx| {
        with_scene_hooks(
            tx,
            context,
            NOW,
            hooks,
            Some(&[scene]),
            |tx| parts::remove(tx, part),
            |_, ()| Ok(vec![scene]),
        )
        .unwrap_err()
    }));

    // Cùng op_id còn dùng được, hai điểm nối chạy đúng thứ tự truyền vào.
    let second = Writer {
        title: "+2",
        fail: false,
    };
    archive_scene_with_hooks(vault, context, scene, op, NOW, &[&first, &second]).unwrap();
    assert_eq!(title(&c, scene), "20.3+1+2");
}

// Nghiệm thu P-M66 ca 12 (hồi quy, xanh trên mã cũ): không điểm nối thì không đọc mạch kể.
// Nghiệm thu P-M78 ca 12: hồi quy, xanh trên mã cũ.
#[test]
fn no_hooks_never_read_the_narrative() {
    let c = Case::new();
    let key = c.f.timeline();
    let [a, b] = ["A", "B"].map(|title| c.f.scene(key, title));
    let part = c.part(a, c.doc20, "p", Role::Prose);
    let (vault, context) = (&c.f.vault, c.f.context);
    let position = ScenePosition {
        volume_id: None,
        before_scene_id: Some(a),
    };
    let count = |operation: &dyn Fn()| {
        let (_, visits) = with_breakpoints(&[], operation).unwrap();
        visits.get("m4.narrative.read").copied().unwrap_or_default()
    };
    let reads = count(&|| {
        move_scene(vault, context, b, position).unwrap();
        archive_scene(vault, context, b, OpId::new(), NOW).unwrap();
        restore_scene(vault, context, b, OpId::new(), NOW).unwrap();
        c.wrap(&[], &[a], |tx| parts::unlink(tx, part, Role::Prose, NOW))
            .unwrap();
    });
    assert_eq!(reads, 0);
    assert_eq!(c.units()[2..], [(None, Some(b)), (None, Some(a))]);
    // Đối chứng: có điểm nối thì cùng phép đếm thấy đúng hai lần đọc.
    let hook = Writer {
        title: "+",
        fail: false,
    };
    let reads = count(&|| {
        archive_scene_with_hooks(vault, context, b, OpId::new(), NOW, &[&hook, &hook]).unwrap();
    });
    assert_eq!(reads, 2);
}

// P-M66 bất biến 6: Truyện tắt tl.lin mà Quyển bật thì thao tác chạy được và vẫn báo.
#[test]
fn reports_when_the_story_switch_is_off() {
    let c = Case::new();
    let (_, volume, scene) = c.f.volume_scene();
    set_feature(&c.f.vault, ScopeTarget::Story(c.f.story), false);
    set_feature(&c.f.vault, ScopeTarget::Volume(volume), true);
    let hooks: &[&dyn SceneChangeHook] = &[&c.log];
    archive_scene_with_hooks(&c.f.vault, c.f.context, scene, OpId::new(), NOW, hooks).unwrap();
    let call = c.log.one();
    assert_eq!(call.scenes, [scene]);
    assert!(!call.after.contains(&(None, Some(scene))));
}

// P-M66 Hợp đồng: thứ tự theo `scenes`, bỏ ID lặp và cảnh không đổi Chương.
#[test]
fn relocated_follows_scenes_and_skips_duplicates() {
    let [c1, c2] = [ChapterId::new(), ChapterId::new()];
    let [a, b, still, gone, pushed] = std::array::from_fn(|_| Uuid::new_v4());
    let units = |list: &[Pair]| -> Vec<NarrativeUnit> {
        list.iter()
            .zip(1..)
            .map(|(&(chapter_id, scene_id), index)| NarrativeUnit {
                index: std::num::NonZeroU64::new(index).unwrap(),
                kind: NarrativeUnitKind::Scene,
                chapter_id,
                scene_id,
            })
            .collect()
    };
    let before = units(&[
        (Some(c1), Some(a)),
        (Some(c1), Some(still)),
        (Some(c1), Some(pushed)),
        (None, Some(b)),
        (None, Some(gone)),
    ]);
    let after = units(&[
        (Some(c1), Some(still)),
        (Some(c2), Some(a)),
        (Some(c2), Some(b)),
        (Some(c2), Some(pushed)),
    ]);
    let change = SceneChange {
        context_id: ContextId::new(),
        scenes: &[b, still, a, gone, b],
        before: &before,
        after: &after,
        now: NOW,
    };
    assert_eq!(
        change.relocated(),
        [moved(b, None, Some(c2)), moved(a, Some(c1), Some(c2))]
    );
}

/// P-M72 gộp sau P-M66: tạo cảnh từ vùng chọn cũng báo, đúng một lần cho mỗi lượt.
#[test]
fn scene_from_selection_reports_once_and_rolls_back_with_the_hook() {
    struct Refuse;
    impl SceneChangeHook for Refuse {
        fn apply(&self, _: &Transaction<'_>, _: &SceneChange<'_>) -> Result<(), AppError> {
            Err(AppError::new("conflict.state"))
        }
    }
    let case = Case::new();
    let (target, revision_id) = case.doc20;
    let create = |op: OpId, hooks: &[&dyn SceneChangeHook]| {
        let boundary = |offset| Boundary {
            paragraph_id: "p".into(),
            offset,
        };
        let range = AnchorRange {
            revision_id,
            start: boundary(0),
            end: boundary(1),
        };
        create_scene_from_text_with_hooks(
            &case.f.vault,
            case.f.context,
            op,
            "Tuyến kể",
            fields("Trên cầu"),
            target,
            range,
            NOW,
            hooks,
        )
    };
    let before = case.units();

    let refused = create(OpId::new(), &[&Refuse]).unwrap_err();
    assert_eq!(refused.code, "conflict.state");
    assert_eq!(case.units(), before);

    let op = OpId::new();
    let scene = create(op, &[&case.log]).unwrap();
    let call = case.log.one();
    assert_eq!(call.scenes, [scene]);
    assert_eq!(call.before, before[..1]);
    assert_eq!(call.after, case.units()[..1]);
    assert!(call.after.contains(&(Some(case.c20), Some(scene))));

    assert_eq!(create(op, &[&case.log]).unwrap(), scene);
    assert!(case.log.take().is_empty());
}

#[derive(Default)]
struct Capture(RefCell<Vec<Snapshots>>);
type Snapshots = (Vec<NarrativeUnit>, Vec<NarrativeUnit>);
impl SceneChangeHook for Capture {
    fn apply(&self, _: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError> {
        self.0
            .borrow_mut()
            .push((change.before.to_vec(), change.after.to_vec()));
        Ok(())
    }
}
fn reads(action: impl FnOnce()) -> usize {
    let (_, hits) = with_breakpoints(&[], action).unwrap();
    hits.get("m4.narrative.doc").copied().unwrap_or_default()
}
struct Story {
    key: TimelineKey,
    f: Fixture,
    chapters: Vec<ChapterId>,
    docs: Vec<(DocTarget, Uuid)>,
    scenes: Vec<Uuid>,
    log: Capture,
}
impl Story {
    fn new(n: usize, count: usize) -> Self {
        let f = Fixture::new();
        let key = f.timeline();
        let chapters: Vec<_> = (0..n).map(|_| f.chapter(None)).collect();
        let docs: Vec<_> = chapters
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let doc = f.prose(c);
                (
                    doc,
                    f.save_text(doc, &["p", "q", "r", &format!("extra{i}")]),
                )
            })
            .collect();
        let scenes = (0..count)
            .map(|i| {
                let s = f.scene(key, &format!("scene {i}"));
                let (doc, rev) = docs[i % n];
                f.link(s, doc, rev, ["p", "q", "r"][i / n], 0, Role::Prose);
                s
            })
            .collect();
        Self {
            key,
            f,
            chapters,
            docs,
            scenes,
            log: Capture::default(),
        }
    }
    fn archive(&self, i: usize, op: OpId, restore: bool) -> Result<(), AppError> {
        let action = if restore {
            restore_scene_with_hooks
        } else {
            archive_scene_with_hooks
        };
        action(
            &self.f.vault,
            self.f.context,
            self.scenes[i],
            op,
            NOW,
            &[&self.log],
        )
        .map(|_| ())
    }
    fn damage(&self, i: usize) {
        self.f.run(|tx|assert_eq!(tx.execute("UPDATE content_blobs SET payload=zeroblob(stored_bytes) WHERE content_key=(SELECT content_key FROM doc_revisions WHERE revision_id=?1)",[self.docs[i].1.as_bytes()]).unwrap(),1));
    }
    fn check(&self, before: &[NarrativeUnit], after: &[NarrativeUnit], group: Option<ChapterId>) {
        let slice = |units: &[NarrativeUnit]| {
            units
                .iter()
                .filter(|u| u.chapter_id == group)
                .cloned()
                .collect::<Vec<_>>()
        };
        let rest = |units: &[NarrativeUnit]| {
            pairs(units)
                .into_iter()
                .filter(|p| p.0 != group)
                .collect::<Vec<_>>()
        };
        assert_eq!(rest(before), rest(after));
        assert_eq!(self.log.0.take(), [(slice(before), slice(after))]);
    }
}

// Nghiệm thu P-M78 ca 1, 11: gửi lại giống hệt không cần đọc chữ.
#[test]
fn archive_and_restore_only_read_one_doc() {
    let s = Story::new(3, 9);
    for restore in [false, true] {
        let before = s.f.units();
        let op = OpId::new();
        let count = reads(|| s.archive(7, op, restore).unwrap());
        let after = s.f.units();
        assert_eq!(count, 1);
        s.check(&before, &after, Some(s.chapters[1]));
        assert_eq!(reads(|| s.archive(7, op, restore).unwrap()), 0);
        assert!(s.log.0.take().is_empty());
    }
}

// Nghiệm thu P-M78 ca 2.
#[test]
fn unrelated_corruption_is_ignored() {
    let s = Story::new(3, 9);
    let before = s.f.units();
    s.damage(0);
    s.damage(2);
    s.archive(7, OpId::new(), false).unwrap();
    assert_eq!(
        s.log.0.take(),
        [(before[3..6].to_vec(), before[3..5].to_vec())]
    );
}

// Nghiệm thu P-M78 ca 3: hồi quy, xanh trên mã cũ.
#[test]
fn touched_corruption_aborts_archive() {
    let s = Story::new(3, 9);
    s.damage(1);
    let state = || {
        s.f.run(|tx| {
            tx.query_row(
                "SELECT lifecycle FROM objects WHERE object_id=?1",
                [s.scenes[7].as_bytes()],
                |r| r.get::<_, String>(0),
            )
            .unwrap()
        })
    };
    let expected = s.f.run(|tx| {
        crate::foundation::n3_editor::anchor::paragraph_order(tx, s.docs[1].0).unwrap_err()
    });
    assert_eq!(
        s.archive(7, OpId::new(), false).unwrap_err().code,
        expected.code
    );
    assert_eq!(state(), "active");
    assert!(s.log.0.take().is_empty());
}

// Nghiệm thu P-M78 ca 5.
#[test]
fn moving_unplaced_reads_no_docs() {
    let s = Story::new(3, 9);
    let key = s.key;
    let [a, b] = ["a", "b"].map(|name| s.f.scene(key, name));
    let before = s.f.units();
    assert_eq!(
        reads(|| move_scene_with_hooks(
            &s.f.vault,
            s.f.context,
            b,
            ScenePosition {
                volume_id: None,
                before_scene_id: Some(a)
            },
            NOW,
            &[&s.log]
        )
        .unwrap()),
        0
    );
    s.check(&before, &s.f.units(), None);
}

// Nghiệm thu P-M78 ca 6.
#[test]
fn plan_change_without_narrative_change_reads_one_doc() {
    let s = Story::new(3, 9);
    let before = s.f.units();
    let count = reads(|| {
        move_scene_with_hooks(
            &s.f.vault,
            s.f.context,
            s.scenes[7],
            ScenePosition {
                volume_id: None,
                before_scene_id: Some(s.scenes[1]),
            },
            NOW,
            &[&s.log],
        )
        .unwrap()
    });
    assert_eq!(before, s.f.units());
    assert!(s.log.0.take().is_empty());
    assert_eq!(count, 1);
}

// Nghiệm thu P-M78 ca 7.
#[test]
fn plan_breaks_a_tie() {
    let c = Case::new();
    let key = c.f.timeline();
    let [a, b] = ["a", "b"].map(|name| c.f.scene(key, name));
    for scene in [a, b] {
        c.part(scene, c.doc20, "p", Role::Prose);
    }
    c.move_before(b, Some(a), NOW);
    let call = c.log.one();
    assert_eq!(
        call.before,
        [(Some(c.c20), Some(a)), (Some(c.c20), Some(b))]
    );
    assert_eq!(call.after, [(Some(c.c20), Some(b)), (Some(c.c20), Some(a))]);
}

// Nghiệm thu P-M78 ca 10.
#[test]
fn last_scene_leaves_a_globally_indexed_chapter() {
    let s = Story::new(3, 9);
    for i in [1, 4] {
        s.archive(i, OpId::new(), false).unwrap();
    }
    s.log.0.take();
    let before = s.f.units();
    s.archive(7, OpId::new(), false).unwrap();
    let after = s.f.units();
    assert_eq!(after[3].index.get(), 4);
    assert_eq!(after[3].kind, NarrativeUnitKind::Chapter);
    s.check(&before, &after, Some(s.chapters[1]));
}

// Nghiệm thu P-M78 ca 11: chuỗi giả ngẫu nhiên tái hiện được.
#[test]
fn projected_units_match_full_snapshots() {
    let s = Story::new(12, 30);
    let mut archived = [false; 30];
    let mut seed = 78_u32;
    let mut before = s.f.units();
    for _ in 0..200 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = (seed as usize >> 8) % 30;
        let op = OpId::new();
        s.archive(i, op, archived[i]).unwrap();
        let after = s.f.units();
        s.check(&before, &after, Some(s.chapters[i % 12]));
        assert_eq!(reads(|| s.archive(i, op, archived[i]).unwrap()), 0);
        assert!(s.log.0.take().is_empty());
        archived[i] = !archived[i];
        before = after;
    }
}

// Nghiệm thu P-M78 ca 9: phần đầu giữ nguyên khi tách chính nó hoặc phần sau.
#[test]
fn split_includes_unchanged_source_group() {
    for other in [false, true] {
        let c = Case::new();
        c.f.chapter(None);
        let scene = c.f.scene(c.f.timeline(), "source");
        if other {
            c.part(scene, c.doc20, "p", Role::Prose);
        }
        let (doc, rev) = if other { c.doc21 } else { c.doc20 };
        let part = c.f.run(|tx| {
            parts::append(
                tx,
                c.f.context,
                scene,
                None,
                Some((Role::Prose, doc, range(rev, 0, 4))),
                NOW,
            )
            .unwrap()
        });
        let log = Capture::default();
        let mut created = None;
        let count = reads(|| {
            c.f.run(|tx| {
                with_scene_hooks(
                    tx,
                    c.f.context,
                    NOW,
                    &[&log],
                    None,
                    |tx| {
                        parts::split(
                            tx,
                            part,
                            Role::Prose,
                            range(rev, 2, 4).start,
                            Some(parts::NewScene {
                                op_id: OpId::new(),
                                title: "split",
                                position: ScenePosition {
                                    volume_id: None,
                                    before_scene_id: None,
                                },
                            }),
                            NOW,
                        )
                    },
                    |tx, second| {
                        let id = tx.query_row(
                            "SELECT scene_id FROM tl_scene_parts WHERE scene_part_id=?1",
                            [second.part_id.as_bytes()],
                            |r| r.get(0).map(Uuid::from_bytes),
                        )?;
                        created = Some(id);
                        Ok(vec![scene, id])
                    },
                )
                .unwrap();
            });
        });
        let calls = log.0.take();
        assert_eq!(calls.len(), 1);
        let (before, after) = &calls[0];
        assert_eq!(before[0], after[0]);
        assert_eq!(
            pairs(after),
            [
                (Some(c.c20), Some(scene)),
                (
                    Some(if other { c.c21 } else { c.c20 }),
                    Some(created.unwrap())
                )
            ]
        );
        // P-E65: Chương một cảnh không đọc bản văn, chỉ lượt sau khi tách cùng Chương phải so hai cảnh.
        assert_eq!(count, if other { 0 } else { 1 });
    }
}
