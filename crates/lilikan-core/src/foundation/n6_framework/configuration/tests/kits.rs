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
            enabled: true.into(),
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

fn apply(vault: &Vault, target: ScopeTarget, kit: Kit) -> OpId {
    let op_id = OpId::new();
    cfg_kit_apply(
        vault,
        CfgKitApplyReq {
            op_id,
            target,
            action: KitAction::Apply { kit },
        },
        9,
    )
    .unwrap();
    op_id
}

#[test]
fn review_c02_2_pinned_feature_survives_kit_pack_removal() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("free", &["life"]));
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: STORY,
            change: ModuleChange::Feature {
                feature_key: "jour.goal".into(),
                enabled: true.into(),
            },
        },
        10,
    )
    .unwrap();
    assert!(get_scope(&vault, STORY).features["jour.goal"].value);
    apply(&vault, STORY, kit("free", &[]));
    let scope = get_scope(&vault, STORY);
    assert_eq!(scope.modules["m08_journey"].value, ModuleLevel::Basic);
    assert!(scope.features["jour.goal"].value);
    write_module(&vault, STORY, "m08_journey", ModuleLevel::Off);
    assert!(!get_scope(&vault, STORY).features["jour.goal"].value);
}

#[test]
fn review_c02_3_volume_kit_keeps_unrelated_story_keys() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("free", &[]));
    write_module(&vault, STORY, "m08_journey", ModuleLevel::Basic);
    let before = get_scope(&vault, VOLUME);
    let apply_id = apply(&vault, VOLUME, kit("free", &["pov"]));
    let volume = get_scope(&vault, VOLUME);
    assert_eq!(volume.modules["m08_journey"], before.modules["m08_journey"]);
    assert_eq!(volume.features["jour.goal"], before.features["jour.goal"]);
    assert!(volume.features["tl.multi"].value);
    assert!(!get_scope(&vault, STORY).features["tl.multi"].value);
    cfg_kit_apply(
        &vault,
        CfgKitApplyReq {
            op_id: OpId::new(),
            target: VOLUME,
            action: KitAction::Undo { apply_id },
        },
        10,
    )
    .unwrap();
    assert_eq!(get_scope(&vault, VOLUME), before);
}

#[test]
fn inherit_drops_only_the_selected_module_or_feature_override() {
    let (_directory, vault) = sample_vault();
    write_module(&vault, STORY, "m04_tl", ModuleLevel::Adv);
    write_module(&vault, VOLUME, "m04_tl", ModuleLevel::Off);
    let set = |change| {
        cfg_module_set(
            &vault,
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: VOLUME,
                change,
            },
            10,
        )
        .unwrap()
    };
    set(ModuleChange::Feature {
        feature_key: "tl.lin".into(),
        enabled: false.into(),
    });

    // Kiểm giá trị dây theo quyết định 06/12 và việc xóa đúng một khóa.
    let module = serde_json::from_value(
        json!({ "kind": "module", "module_code": "m04_tl", "level": "inherit" }),
    )
    .unwrap();
    set(module);
    let scope = get_scope(&vault, VOLUME);
    assert_eq!(scope.modules["m04_tl"].source, ScopeSource::Scope(STORY));
    assert!(!scope.features["tl.lin"].value);

    let feature = serde_json::from_value(
        json!({ "kind": "feature", "feature_key": "tl.lin", "enabled": "inherit" }),
    )
    .unwrap();
    set(feature);
    let scope = get_scope(&vault, VOLUME);
    assert!(scope.features["tl.lin"].value);
    assert_eq!(scope.features["tl.lin"].source, ScopeSource::Scope(STORY));
    vault.read(DbFile::Workspace, |conn| {
        let local: i64 = conn.query_row(
            "SELECT (SELECT count(*) FROM module_preferences WHERE target_id = ?1 AND module_code = 'm04_tl')
                  + (SELECT count(*) FROM feature_overrides WHERE target_id = ?1 AND feature_key = 'tl.lin')",
            [VOLUME.id().as_bytes()], |row| row.get(0),
        )?;
        assert_eq!(local, 0);
        Ok(())
    }).unwrap();
}

#[test]
fn pinned_feature_still_requires_its_module_dependencies() {
    let (_directory, vault) = sample_vault();
    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Off);
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: VOLUME,
            change: ModuleChange::Feature {
                feature_key: "tl.clue".into(),
                enabled: true.into(),
            },
        },
        10,
    )
    .unwrap();
    let scope = get_scope(&vault, VOLUME);
    assert!(!scope.features["tl.clue"].value);
    assert_eq!(scope.missing_dependencies["m07_moc"], ["m02_wiki"]);
    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Basic);
    assert!(get_scope(&vault, VOLUME).features["tl.clue"].value);
}

#[test]
fn active_kit_follows_history_link_when_rowids_are_reordered() {
    let (_directory, vault) = sample_vault();
    let first = apply(&vault, STORY, kit("free", &["life"]));
    let second = apply(&vault, STORY, kit("free", &[]));
    vault
        .write(DbFile::Workspace, |tx| {
            // Mô phỏng thứ tự vật lý khác sau khi dựng lại dữ liệu.
            tx.execute(
                "UPDATE kit_applies SET rowid = -rowid WHERE target_id = ?1",
                [STORY.id().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert!(!get_scope(&vault, STORY).features["jour.goal"].value);
    cfg_kit_apply(
        &vault,
        CfgKitApplyReq {
            op_id: OpId::new(),
            target: STORY,
            action: KitAction::Undo { apply_id: second },
        },
        10,
    )
    .unwrap();
    assert!(get_scope(&vault, STORY).features["jour.goal"].value);
    cfg_kit_apply(
        &vault,
        CfgKitApplyReq {
            op_id: OpId::new(),
            target: STORY,
            action: KitAction::Undo { apply_id: first },
        },
        10,
    )
    .unwrap();
}
