//! Nghiệm thu P-C27 qua lệnh Thêm thật.
use super::*;
use crate::foundation::n2_library::{LibStoryCreateRes, lib_story_create};

fn add(t: &NewVault, op_id: OpId) -> LibStoryCreateRes {
    lib_story_create(t.vault(), LibStoryCreateReq { op_id }, 20).unwrap()
}

fn edit(t: &NewVault, sql: &str) {
    t.vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(sql)?;
            Ok(())
        })
        .unwrap();
}

fn rows(t: &NewVault, id: StoryId) -> Vec<(String, String, i64, i64)> {
    t.vault()
        .read(DbFile::Workspace, |db| {
            let mut q = db.prepare(
                "SELECT setting_key, value, defaults_version, received_utc_ms
             FROM story_received_defaults WHERE story_id = ?1 ORDER BY setting_key",
            )?;
            Ok(q.query_map([id.to_bytes()], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<Result<_, _>>()?)
        })
        .unwrap()
}

fn metadata(t: &NewVault) -> (i64, i64) {
    t.vault()
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(
                "SELECT updated_utc_ms,
                    (SELECT count(*) FROM core_events WHERE event_kind = 'structure.created')
             FROM stories",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?)
        })
        .unwrap()
}

// Ca 1 và 6b. Kho đối chứng tạo mới cùng ID để so cả nguồn từng khóa.
fn refresh(replay: bool) {
    let mut t = NewVault::new();
    let id = StoryId(t.story().id());
    let op = OpId::new();
    if replay {
        let first = add(&t, op);
        assert_eq!((first.story_id, first.reused), (id, true));
    }
    apply(t.vault(), t.library, kit("free", &[]));
    if !replay {
        t.reopen();
    }
    let before = metadata(&t);
    let next = add(&t, op);
    assert_eq!((next.story_id, next.reused), (id, true));
    assert_eq!(metadata(&t), before);
    let fresh = NewVault::new();
    apply(fresh.vault(), fresh.library, kit("free", &[]));
    add(&fresh, OpId(id.0));
    let target = ScopeTarget::Story(id);
    // Hành trình viết mang nguồn là Thư viện, mà hai kho có ID Thư viện khác nhau (P-F62).
    let read = |vault| {
        let mut scope = get_scope(vault, target);
        scope.modules.remove("m08_journey");
        scope.features.remove("jour.goal");
        scope
    };
    assert_eq!(read(t.vault()), read(fresh.vault()));
    assert_eq!(rows(&t, id), rows(&fresh, id));
    if replay {
        edit(&t, "UPDATE stories SET title='A'");
        let next = add(&t, op);
        assert!(!next.reused);
        assert_ne!(next.story_id, id);
    }
}

#[test]
fn after_reopen() {
    refresh(false)
}
#[test]
fn replay_reuse() {
    refresh(true)
}

// Ca 2. Cùng phiên bản vẫn phải so từng giá trị và cả tập khóa.
#[test]
fn legacy_snapshot() {
    let t = NewVault::new();
    let target = t.story();
    let id = StoryId(target.id());
    let mut expected = rows(&t, id);
    // Trước P-C24 bản chụp không có các khóa tính năng.
    for key in catalog::catalog().unwrap().features.keys() {
        t.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(
                    "DELETE FROM story_received_defaults WHERE setting_key=?1",
                    [key],
                )?;
                Ok(())
            })
            .unwrap();
    }
    assert!(enabled_modules(&get_scope(t.vault(), target)).is_empty());
    assert!(rows(&t, id).iter().all(|row| row.2 == expected[0].2));
    let next = add(&t, OpId::new());
    assert_eq!((next.story_id, next.reused), (id, true));
    assert_mix(&get_scope(t.vault(), target), received(target));
    for row in &mut expected {
        row.3 = 20;
    }
    assert_eq!(rows(&t, id), expected);
}

#[test]
fn imported_snapshot() {
    for sql in [
        "UPDATE story_received_defaults SET value='false' WHERE setting_key='wiki.rel'",
        "DELETE FROM story_received_defaults WHERE setting_key='wiki.rel'",
        "UPDATE story_received_defaults SET defaults_version=defaults_version+1",
        "DELETE FROM story_received_defaults",
    ] {
        let t = NewVault::new();
        let target = t.story();
        let id = StoryId(target.id());
        let mut expected = rows(&t, id);
        edit(&t, sql);
        assert_ne!(rows(&t, id), expected);
        let next = add(&t, OpId::new());
        assert_eq!((next.story_id, next.reused), (id, true));
        assert_mix(&get_scope(t.vault(), target), received(target));
        for row in &mut expected {
            row.3 = 20;
        }
        assert_eq!(rows(&t, id), expected);
    }
}

fn protected(change: impl FnOnce(&NewVault, ScopeTarget)) {
    let t = NewVault::new();
    let target = t.story();
    let id = StoryId(target.id());
    change(&t, target);
    let old = rows(&t, id);
    let config = get_scope(t.vault(), target);
    apply(t.vault(), t.library, kit("free", &[]));
    let next = add(&t, OpId::new());
    assert!(!next.reused);
    assert_ne!(next.story_id, id);
    assert_eq!(rows(&t, id), old);
    assert_eq!(get_scope(t.vault(), target), config);
}

fn set(t: &NewVault, target: ScopeTarget, change: ModuleChange) {
    cfg_module_set(
        t.vault(),
        CfgModuleSetReq {
            target,
            op_id: OpId::new(),
            change,
        },
        4,
    )
    .unwrap();
}

// Ca 3. Mỗi loại lựa chọn đứng một mình.
#[test]
fn module() {
    protected(|t, s| write_module(t.vault(), s, "m09_pub", ModuleLevel::Basic))
}
#[test]
fn feature() {
    protected(|t, s| {
        set(
            t,
            s,
            ModuleChange::Feature {
                feature_key: "wiki.rel".into(),
                enabled: false.into(),
            },
        )
    })
}
#[test]
fn rule() {
    protected(|t, _| {
        edit(
            t,
            "INSERT INTO policy_rules SELECT story_id,'story','wiki.name_ambiguous',1,'warn',4 FROM stories",
        )
    })
}
#[test]
fn applied() {
    protected(|t, s| {
        apply(t.vault(), s, kit("free", &[]));
    })
}

// Ca 4. Hoàn tác vẫn để lại lịch sử áp bộ.
#[test]
fn undone() {
    protected(|t, target| {
        let apply_id = apply(t.vault(), target, kit("free", &[]));
        cfg_kit_apply(
            t.vault(),
            CfgKitApplyReq {
                op_id: OpId::new(),
                target,
                action: KitAction::Undo { apply_id },
            },
            10,
        )
        .unwrap();
        assert_eq!(count(t.vault(), "kit_applies"), 1);
    })
}

// Ca 4a, 5, 6a, 7 hồi quy, xanh trên mã cũ.
#[test]
fn inherited() {
    let t = NewVault::new();
    let target = t.story();
    write_module(t.vault(), target, "m09_pub", ModuleLevel::Basic);
    set(
        &t,
        target,
        ModuleChange::Module {
            module_code: "m09_pub".into(),
            level: Selection::Inherited(InheritedChoice::Inherit),
        },
    );
    assert_eq!(count(t.vault(), "module_preferences"), 0);
    assert!(add(&t, OpId::new()).reused);
}

#[test]
fn unchanged() {
    let t = NewVault::new();
    let id = StoryId(t.story().id());
    let before = rows(&t, id);
    for action in ["INSERT", "UPDATE", "DELETE"] {
        edit(
            &t,
            &format!(
                "CREATE TEMP TRIGGER forbid_{action} BEFORE {action} ON story_received_defaults BEGIN SELECT RAISE(ABORT,'unexpected write'); END;"
            ),
        );
    }
    let result = add(&t, OpId::new());
    assert_eq!((result.story_id, result.reused), (id, true));
    assert_eq!(rows(&t, id), before);
}

#[test]
fn replay_creation() {
    let t = NewVault::new();
    let op = OpId::new();
    let id = add(&t, op).story_id;
    let before = rows(&t, id);
    edit(&t, "UPDATE stories SET title='A'");
    apply(t.vault(), t.library, kit("free", &[]));
    let retry = add(&t, op);
    assert_eq!((retry.story_id, retry.reused), (id, false));
    assert_eq!(rows(&t, id), before);
}
#[test]
fn named() {
    protected(|t, _| edit(t, "UPDATE stories SET title='A'"))
}

// Ca 8. Điểm ngắt chỉ kích hoạt khi đã xóa hết bản cũ.
#[test]
fn rollback() {
    let t = NewVault::new();
    let id = StoryId(t.story().id());
    let before = rows(&t, id);
    apply(t.vault(), t.library, kit("free", &[]));
    edit(
        &t,
        "CREATE TEMP TRIGGER interrupt BEFORE INSERT ON story_received_defaults
        WHEN NOT EXISTS(SELECT 1 FROM story_received_defaults WHERE story_id=NEW.story_id)
        BEGIN SELECT RAISE(ABORT,'snapshot interrupted'); END;",
    );
    let err =
        lib_story_create(t.vault(), LibStoryCreateReq { op_id: OpId::new() }, 20).unwrap_err();
    assert!(
        err.detail
            .as_deref()
            .unwrap_or_default()
            .contains("snapshot interrupted"),
        "{err:?}"
    );
    assert_eq!(rows(&t, id), before);
}
