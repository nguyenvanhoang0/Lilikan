//! Bộ thử xếp lớp, xem trước và lịch sử bộ công cụ.

use super::*;

fn kit(base: &str, packs: &[&str]) -> Kit {
    Kit {
        base: base.into(),
        packs: packs.iter().map(|pack| (*pack).to_owned()).collect(),
        manual: BTreeMap::new(),
        policy: None,
    }
}

#[test]
fn previews_and_undoes_kit_while_preserving_pinned_choices() {
    // Nghiệm thu P-C02: áp rồi hoàn tác trả đúng trạng thái trước.
    let (_directory, vault) = sample_vault();
    write_module(&vault, STORY, "m01_idea", ModuleLevel::Adv);
    let before = get_scope(&vault, STORY);
    let mut chosen = kit("mix", &["mys", "pov"]);
    chosen.manual.insert("wiki.rel".into(), false);
    let apply_id = OpId::new();
    let request = |op_id, action| CfgKitApplyReq {
        op_id,
        target: STORY,
        action,
    };
    let CfgKitApplyRes::Preview { configuration } = cfg_kit_apply(
        &vault,
        request(
            OpId::new(),
            KitAction::Preview {
                kit: chosen.clone(),
            },
        ),
        9,
    )
    .unwrap() else {
        panic!("Expected a configuration preview")
    };
    assert_eq!(get_scope(&vault, STORY), before);
    assert_eq!(configuration.modules["m04_tl"].value, ModuleLevel::Adv);
    assert_eq!(configuration.modules["m01_idea"].value, ModuleLevel::Adv);
    assert_eq!(
        configuration.rules["wiki.name_ambiguous"].value.level,
        RuleLevel::Warn
    );
    assert!(!configuration.features["wiki.rel"].value);

    for now in [12, 13] {
        assert!(matches!(cfg_kit_apply(
            &vault, request(apply_id, KitAction::Apply { kit: chosen.clone() }), now,
        ).unwrap(), CfgKitApplyRes::Applied { apply_id: id } if id == apply_id));
    }
    assert_eq!(configuration, get_scope(&vault, STORY));

    let second = OpId::new();
    cfg_kit_apply(
        &vault,
        request(
            second,
            KitAction::Apply {
                kit: kit("mix", &[]),
            },
        ),
        11,
    )
    .unwrap();
    assert!(!get_scope(&vault, STORY).features["wiki.rel"].value);
    let error = cfg_kit_apply(
        &vault,
        request(OpId::new(), KitAction::Undo { apply_id }),
        11,
    )
    .unwrap_err();
    assert_eq!(error.code, "conflict.state");
    for id in [second, apply_id, apply_id] {
        cfg_kit_apply(
            &vault,
            request(OpId::new(), KitAction::Undo { apply_id: id }),
            11,
        )
        .unwrap();
    }
    assert_eq!(get_scope(&vault, STORY), before);
    let (kits, events): (i64, i64) = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM kit_applies), (SELECT count(*) FROM core_events)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?)
        })
        .unwrap();
    assert_eq!((kits, events), (2, 5));
}

#[test]
fn invalid_scope_and_kit_codes_leave_history_empty() {
    let (_directory, vault) = sample_vault();
    let before = get_scope(&vault, STORY);
    for change in [
        module_change("m99_unknown", ModuleLevel::Basic),
        ModuleChange::Feature {
            feature_key: "unknown".into(),
            enabled: true,
        },
    ] {
        let error = cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: STORY,
                change,
            },
            9,
        )
        .unwrap_err();
        assert_eq!(error.code, "input.invalid");
    }
    for invalid in [
        kit("unknown", &[]),
        kit("mix", &["mys", "mys"]),
        kit("mix", &["unknown"]),
    ] {
        let error = cfg_kit_apply(
            &vault,
            CfgKitApplyReq {
                op_id: OpId::new(),
                target: STORY,
                action: KitAction::Apply { kit: invalid },
            },
            9,
        )
        .unwrap_err();
        assert_eq!(error.code, "input.invalid");
    }
    assert_eq!(get_scope(&vault, STORY), before);
    let history: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT (SELECT count(*) FROM kit_applies) + (SELECT count(*) FROM core_events)",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(history, 0);
}
