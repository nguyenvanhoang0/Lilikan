//! Nghiệm thu P-G62 ở cảnh: mô-đun đọc được thứ tự cũ trước khi thao tác ghi, rồi nhận lại đúng
//! thứ đã giữ.
use std::{any::Any, cell::Cell};

use super::*;

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Before {
        name: u8,
        seen: Vec<Pair>,
    },
    After {
        name: u8,
        held: Vec<Pair>,
        seen: Vec<Pair>,
    },
}

struct Keeper<'a> {
    name: u8,
    steps: &'a RefCell<Vec<Step>>,
}

impl SceneChangeHook for Keeper<'_> {
    fn before(
        &self,
        tx: &Transaction<'_>,
        context_id: ContextId,
        _: Option<&[Uuid]>,
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        let (name, seen) = (self.name, pairs(&read(tx, context_id)));
        self.steps.borrow_mut().push(Step::Before {
            name,
            seen: seen.clone(),
        });
        Ok(Some(Box::new((name, seen))))
    }
    fn apply(&self, _: &Transaction<'_>, _: &SceneChange<'_>) -> Result<(), AppError> {
        unreachable!("Timeline calls apply_after")
    }
    fn apply_after(
        &self,
        tx: &Transaction<'_>,
        change: &SceneChange<'_>,
        held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        let held = held.expect("the first call kept something");
        let (name, held) = *held.downcast::<(u8, Vec<Pair>)>().unwrap();
        assert_eq!(name, self.name);
        self.steps.borrow_mut().push(Step::After {
            name,
            held,
            seen: pairs(&read(tx, change.context_id)),
        });
        Ok(())
    }
}

/// Chạy một lượt với hai mô-đun cùng nghe.
fn listen<T>(run: impl FnOnce(&[&dyn SceneChangeHook]) -> Result<T, AppError>) -> Vec<Step> {
    let steps = RefCell::default();
    let [first, second] = [1, 2].map(|name| Keeper {
        name,
        steps: &steps,
    });
    run(&[&first, &second]).unwrap();
    steps.into_inner()
}

fn before(seen: &[Pair]) -> [Step; 2] {
    [1, 2].map(|name| Step::Before {
        name,
        seen: seen.to_vec(),
    })
}

/// Lượt đổi mạch kể: mỗi mô-đun một cặp. Trả thứ tự mới.
fn pair<T>(
    c: &Case,
    run: impl FnOnce(&[&dyn SceneChangeHook]) -> Result<T, AppError>,
) -> Vec<Pair> {
    let old = c.units();
    let steps = listen(run);
    let new = c.units();
    assert_ne!(old, new);
    let after = [1, 2].map(|name| Step::After {
        name,
        held: old.clone(),
        seen: new.clone(),
    });
    assert_eq!(steps, [before(&old), after].concat());
    new
}

fn place(before_scene_id: Option<Uuid>) -> ScenePosition {
    ScenePosition {
        volume_id: None,
        before_scene_id,
    }
}

// Nghiệm thu P-G62 ca 3: đảo hai cảnh trong Chương, rồi dời cảnh sang Chương khác.
#[test]
fn reordering_and_moving_scenes_call_before_and_after() {
    let c = Case::new();
    let key = c.f.timeline();
    let [a, b, other] = ["20.1", "20.2", "21.1"].map(|title| c.f.scene(key, title));
    c.part(other, c.doc21, "p", Role::Prose);
    // Cả hai cảnh cùng đoạn nên thứ tự trong Chương theo vị trí cảnh.
    c.part(a, c.doc20, "p", Role::Prose);
    let part = c.part(b, c.doc20, "p", Role::Prose);
    let (vault, context) = (&c.f.vault, c.f.context);
    let in20 = |scene| (Some(c.c20), Some(scene));
    assert_eq!(c.units()[..2], [in20(a), in20(b)]);

    let swapped = pair(&c, |h| {
        move_scene_with_hooks(vault, context, b, place(Some(a)), NOW, h)
    });
    assert_eq!(swapped[..2], [in20(b), in20(a)]);

    let away = pair(&c, |h| {
        c.wrap(h, &[b], |tx| {
            parts::unlink(tx, part, Role::Prose, NOW)?;
            let (target, revision) = c.doc21;
            parts::attach(tx, part, Role::Prose, target, &range(revision, 1, 2), NOW)
        })
    });
    assert!(away.contains(&(Some(c.c21), Some(b))));
    assert!(!away.contains(&in20(b)));
}

// Nghiệm thu P-G62 ca 2, 4 ở cảnh: Lưu trữ, khôi phục có đủ cặp. Lần gửi lại và lượt đứng yên có
// thể đã gọi lần trước nhưng không gọi lần sau.
#[test]
fn quiet_scene_operations_never_reach_the_second_call() {
    let c = Case::new();
    let key = c.f.timeline();
    let [a, b] = ["A", "B"].map(|title| c.f.scene(key, title));
    let (vault, context) = (&c.f.vault, c.f.context);
    let [away, back] = [(); 2].map(|()| OpId::new());

    let archive =
        |h: &[&dyn SceneChangeHook]| archive_scene_with_hooks(vault, context, b, away, 11, h);
    let gone = pair(&c, archive);
    assert_eq!(listen(archive), before(&gone));
    let restore =
        |h: &[&dyn SceneChangeHook]| restore_scene_with_hooks(vault, context, b, back, 12, h);
    let whole = pair(&c, restore);
    assert_eq!(listen(restore), before(&whole));

    for (scene, next) in [(a, Some(b)), (a, Some(a)), (b, None)] {
        let still = listen(|h| move_scene_with_hooks(vault, context, scene, place(next), 13, h));
        assert_eq!(still, before(&whole));
    }
}

// Nghiệm thu P-G62 ca 6 và Bất biến 4: lỗi ở lần gọi trước đi nguyên mã, thân lượt không chạy.
#[test]
fn an_error_in_the_first_call_skips_the_operation() {
    struct Refuse;
    impl SceneChangeHook for Refuse {
        fn before(
            &self,
            _: &Transaction<'_>,
            _: ContextId,
            _: Option<&[Uuid]>,
        ) -> Result<Option<Box<dyn Any>>, AppError> {
            Err(AppError::new("db.busy"))
        }
        fn apply(&self, _: &Transaction<'_>, _: &SceneChange<'_>) -> Result<(), AppError> {
            unreachable!("the operation stopped at the first call")
        }
    }
    let c = Case::new();
    let scene = c.f.scene(c.f.timeline(), "20.3");
    let ran = Cell::new(false);
    let error = c
        .wrap(&[&Refuse], &[scene], |_| {
            ran.set(true);
            Ok(())
        })
        .unwrap_err();
    assert_eq!(error.code, "db.busy");
    assert!(!ran.get());

    let (units, events) = (c.units(), c.count("core_events"));
    let (vault, context) = (&c.f.vault, c.f.context);
    let error = archive_scene_with_hooks(vault, context, scene, OpId::new(), NOW, &[&Refuse]);
    assert_eq!(error.unwrap_err().code, "db.busy");
    assert_eq!((c.units(), c.count("core_events")), (units, events));
}
