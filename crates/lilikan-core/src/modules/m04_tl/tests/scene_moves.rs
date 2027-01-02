//! Nghiệm thu P-F82, Phần 2: dời nhiều cảnh trong một lượt (ca 14, 18, 19).
use std::cell::RefCell;

use super::*;
use crate::{
    contracts::scene_change::{SceneChange, SceneChangeHook},
    modules::m04_tl::scene_moves::SCENES_PER_MOVE,
};
use rusqlite::Transaction;

#[derive(Default)]
struct Log(RefCell<Vec<Vec<Uuid>>>);

impl SceneChangeHook for Log {
    fn apply(&self, _: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError> {
        self.0.borrow_mut().push(change.scenes.to_vec());
        Ok(())
    }
}

fn at(scene_id: Uuid, volume_id: Option<VolumeId>, before_scene_id: Option<Uuid>) -> SceneMove {
    SceneMove {
        scene_id,
        position: ScenePosition {
            volume_id,
            before_scene_id,
        },
    }
}

fn run(
    f: &Fixture,
    op_id: OpId,
    moves: &[SceneMove],
    log: &Log,
) -> Result<Vec<SceneMove>, AppError> {
    move_scenes_with_hooks(&f.vault, f.context, op_id, moves, NOW, &[log])
}

fn encoded(moves: &[SceneMove]) -> Vec<(Uuid, Option<VolumeId>, Option<Uuid>)> {
    moves
        .iter()
        .map(|step| {
            let ScenePosition {
                volume_id,
                before_scene_id,
            } = step.position;
            (step.scene_id, volume_id, before_scene_id)
        })
        .collect()
}

/// Cảnh của từng Quyển, rồi Chưa phân bổ.
fn order(f: &Fixture, key: TimelineKey) -> Vec<Vec<Uuid>> {
    let view = f.view(key);
    view.volumes
        .iter()
        .map(|volume| scene_ids(&volume.planned_scenes))
        .chain([scene_ids(&view.unallocated)])
        .collect()
}

fn scenes(f: &Fixture, key: TimelineKey, volume: Option<VolumeId>, count: usize) -> Vec<Uuid> {
    (0..count)
        .map(|_| {
            let scene = f.scene(key, "Cảnh");
            move_scene(&f.vault, f.context, scene, at(scene, volume, None).position).unwrap();
            scene
        })
        .collect()
}

#[test]
fn scenes_of_three_places_move_together_and_come_back() {
    let f = Fixture::new();
    let key = f.timeline();
    let [one, two, three] = [f.volume(), f.volume(), f.volume()];
    let [a, b, c] = [one, two, three].map(|volume| scenes(&f, key, Some(volume), 4));
    let loose = scenes(&f, key, None, 2);
    let before = order(&f, key);
    let log = Log::default();

    // Trong Quyển 1 có hai cảnh kề nhau; hai cảnh của chính Quyển 3 cũng nằm trong lượt.
    let batch = [a[1], a[2], b[0], b[3], loose[0], c[0], c[3]];
    let moves = batch.map(|scene| at(scene, Some(three), Some(c[2])));
    let op = OpId::new();
    let old = run(&f, op, &moves, &log).unwrap();
    let after = order(&f, key);
    assert_eq!(
        after,
        [
            vec![a[0], a[3]],
            vec![b[1], b[2]],
            vec![c[1], a[1], a[2], b[0], b[3], loose[0], c[0], c[3], c[2]],
            vec![loose[1]],
        ]
    );
    // Mỗi lượt báo đúng một lần, kèm mọi cảnh được dời.
    assert_eq!(log.0.take(), [batch.to_vec()]);

    // Gửi lại: kết quả cũ, không dời thêm, không báo thêm.
    let again = run(&f, op, &moves, &log).unwrap();
    assert_eq!(encoded(&again), encoded(&old));
    let error = run(&f, op, &moves[1..], &log).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!(order(&f, key), after);
    assert!(log.0.take().is_empty());

    run(&f, OpId::new(), &old, &log).unwrap();
    assert_eq!(order(&f, key), before);
    assert_eq!(log.0.take().len(), 1);
}

#[test]
fn a_neighbour_in_the_same_batch_is_skipped() {
    let f = Fixture::new();
    let key = f.timeline();
    let s = scenes(&f, key, None, 5);
    let log = Log::default();
    // Cảnh 2 đứng trước cảnh 4, mà cảnh 4 cũng đi: lấy cảnh 5. Cảnh đứng trước chính nó cũng vậy.
    let moves = [at(s[1], None, Some(s[3])), at(s[3], None, Some(s[3]))];
    run(&f, OpId::new(), &moves, &log).unwrap();
    assert_eq!(order(&f, key), [vec![s[0], s[2], s[1], s[3], s[4]]]);
    // Hết cảnh ngoài lượt thì về cuối.
    let moves = [at(s[0], None, Some(s[4])), at(s[4], None, None)];
    run(&f, OpId::new(), &moves, &log).unwrap();
    assert_eq!(order(&f, key), [vec![s[2], s[1], s[3], s[0], s[4]]]);
}

#[test]
fn one_bad_scene_moves_nothing() {
    let f = Fixture::new();
    let key = f.timeline();
    let volume = f.volume();
    let s = scenes(&f, key, None, 3);
    let other = scenes(&f, key, Some(volume), 1);
    let before = order(&f, key);
    let log = Log::default();
    let gone = scenes(&f, key, None, 1)[0];
    archive_scene(&f.vault, f.context, gone, OpId::new(), NOW).unwrap();
    for (bad, code) in [
        (at(gone, Some(volume), None), "notfound.archived"),
        (at(Uuid::new_v4(), Some(volume), None), "notfound.object"),
        (at(s[1], Some(VolumeId::new()), None), "input.invalid"),
        // Cảnh đứng kế ở nhóm khác, và cảnh đứng kế đang ở Lưu trữ.
        (at(s[1], None, Some(other[0])), "input.invalid"),
        (at(s[1], None, Some(gone)), "input.invalid"),
        (at(s[0], None, None), "input.invalid"),
    ] {
        let moves = [at(s[0], Some(volume), None), bad];
        let error = run(&f, OpId::new(), &moves, &log).unwrap_err();
        assert_eq!(error.code, code);
        assert_eq!(order(&f, key), before);
    }
    assert!(log.0.take().is_empty());
    set_feature(&f.vault, ScopeTarget::Volume(volume), false);
    let moves = [at(s[0], Some(volume), None)];
    let error = run(&f, OpId::new(), &moves, &log).unwrap_err();
    assert_eq!(error.code, "module.off");
    assert_eq!(order(&f, key), before);
}

#[test]
fn a_move_takes_at_most_a_hundred_scenes() {
    let parameters: toml::Table = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
    ))
    .parse()
    .unwrap();
    assert_eq!(
        parameters["timeline"]["canh_doi_moi_luot"]["gia_tri"].as_integer(),
        Some(SCENES_PER_MOVE as i64)
    );
    let f = Fixture::new();
    let key = f.timeline();
    let s = scenes(&f, key, None, SCENES_PER_MOVE + 1);
    let log = Log::default();
    let all: Vec<_> = s.iter().map(|&scene| at(scene, None, None)).collect();
    for moves in [&all[..], &[]] {
        let error = run(&f, OpId::new(), moves, &log).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "moves");
    }
    let moves: Vec<_> = s[1..]
        .iter()
        .map(|&scene| at(scene, None, Some(s[0])))
        .collect();
    let old = run(&f, OpId::new(), &moves, &log).unwrap();
    assert_eq!(order(&f, key)[0], [&s[1..], &s[..1]].concat());
    run(&f, OpId::new(), &old, &log).unwrap();
    assert_eq!(order(&f, key)[0], s);
}
