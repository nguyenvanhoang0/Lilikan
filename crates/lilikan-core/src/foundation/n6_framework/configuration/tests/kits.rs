//! Bộ thử xếp lớp, xem trước và lịch sử bộ công cụ.

use super::*;

pub(super) fn kit(base: &str, packs: &[&str]) -> Kit {
    Kit {
        base: base.into(),
        packs: packs.iter().map(|pack| (*pack).to_owned()).collect(),
        manual: BTreeMap::new(),
        policy: None,
        features: None,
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

pub(super) fn apply(vault: &Vault, target: ScopeTarget, kit: Kit) -> OpId {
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
    apply(&vault, STORY, kit("free", &["serial"]));
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: STORY,
            change: ModuleChange::Feature {
                feature_key: "lib.pub".into(),
                enabled: true.into(),
            },
        },
        10,
    )
    .unwrap();
    assert!(get_scope(&vault, STORY).features["lib.pub"].value);
    apply(&vault, STORY, kit("free", &[]));
    let scope = get_scope(&vault, STORY);
    assert_eq!(scope.modules["m09_pub"].value, ModuleLevel::Basic);
    assert!(scope.features["lib.pub"].value);
    write_module(&vault, STORY, "m09_pub", ModuleLevel::Off);
    assert!(!get_scope(&vault, STORY).features["lib.pub"].value);
}

#[test]
fn review_c02_3_volume_kit_keeps_unrelated_story_keys() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("free", &[]));
    write_module(&vault, STORY, "m09_pub", ModuleLevel::Basic);
    let before = get_scope(&vault, VOLUME);
    let apply_id = apply(&vault, VOLUME, kit("free", &["pov"]));
    let volume = get_scope(&vault, VOLUME);
    assert_eq!(volume.modules["m09_pub"], before.modules["m09_pub"]);
    assert_eq!(volume.features["lib.pub"], before.features["lib.pub"]);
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
            target: STORY,
            change: ModuleChange::Feature {
                feature_key: "tl.clue".into(),
                enabled: true.into(),
            },
        },
        10,
    )
    .unwrap();
    let scope = get_scope(&vault, STORY);
    assert!(!scope.features["tl.clue"].value);
    assert_eq!(scope.missing_dependencies["m07_moc"], ["m02_wiki"]);
    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Basic);
    assert!(get_scope(&vault, STORY).features["tl.clue"].value);
}

#[test]
fn active_kit_follows_history_link_when_rowids_are_reordered() {
    let (_directory, vault) = sample_vault();
    let first = apply(&vault, STORY, kit("free", &["serial"]));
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
    assert!(!get_scope(&vault, STORY).features["lib.pub"].value);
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
    assert!(get_scope(&vault, STORY).features["lib.pub"].value);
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

#[test]
fn review_c02_5_volume_pack_does_not_enable_unselected_features() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("free", &[]));
    let inherited = get_scope(&vault, STORY);
    let before = get_scope(&vault, VOLUME);
    for key in ["tl.series", "tl.cal"] {
        assert!(!before.features[key].value);
    }
    apply(&vault, VOLUME, kit("free", &["pov"]));
    let volume = get_scope(&vault, VOLUME);
    assert!(volume.features["tl.multi"].value);
    for key in ["tl.series", "tl.cal"] {
        assert_eq!(volume.features[key], inherited.features[key], "{key}");
    }
    assert_eq!(get_scope(&vault, STORY), inherited);
}

#[test]
fn review_c02_5_pinned_feature_does_not_enable_its_sibling_after_pack_removal() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("free", &["serial"]));
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: STORY,
            change: ModuleChange::Feature {
                feature_key: "wiki.prof".into(),
                enabled: true.into(),
            },
        },
        9,
    )
    .unwrap();
    let before = get_scope(&vault, STORY);
    assert!(before.features["wiki.prof"].value);
    assert!(!before.features["wiki.cite"].value);

    apply(&vault, STORY, kit("free", &[]));
    let after = get_scope(&vault, STORY);
    assert_eq!(after.modules["m02_wiki"].value, ModuleLevel::Basic);
    assert!(after.features["wiki.prof"].value);
    assert!(!after.features["wiki.cite"].value);
}

fn set_feature(vault: &Vault, target: ScopeTarget, key: &str, enabled: bool) {
    cfg_module_set(
        vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target,
            change: ModuleChange::Feature {
                feature_key: key.into(),
                enabled: enabled.into(),
            },
        },
        9,
    )
    .unwrap();
}

#[test]
fn review_c02_feature_sources_resolve_in_order_at_each_scope() {
    let (_directory, vault) = sample_vault();
    // Truyện chưa áp bộ nào thì mới còn nhận Thư viện (P-C25, bất biến 7).
    apply(&vault, VOLUME, kit("none", &[]));
    assert_eq!(
        get_scope(&vault, VOLUME).features["wiki.prof"],
        Effective {
            value: false,
            source: ScopeSource::Catalog,
        }
    );
    apply(&vault, LIBRARY, kit("free", &["life"]));
    assert_eq!(
        get_scope(&vault, VOLUME).features["wiki.prof"],
        Effective {
            value: true,
            source: ScopeSource::Scope(LIBRARY),
        }
    );
    let mut local = kit("none", &[]);
    local.manual.insert("wiki.prof".into(), false);
    apply(&vault, STORY, local.clone());
    assert_eq!(
        get_scope(&vault, VOLUME).features["wiki.prof"],
        Effective {
            value: false,
            source: ScopeSource::Scope(STORY),
        }
    );
    set_feature(&vault, STORY, "wiki.prof", true);
    assert_eq!(
        get_scope(&vault, VOLUME).features["wiki.prof"],
        Effective {
            value: true,
            source: ScopeSource::Scope(STORY),
        }
    );
    apply(&vault, VOLUME, local);
    assert_eq!(
        get_scope(&vault, VOLUME).features["wiki.prof"],
        Effective {
            value: false,
            source: ScopeSource::Scope(VOLUME),
        }
    );
    set_feature(&vault, VOLUME, "wiki.prof", true);
    assert_eq!(
        get_scope(&vault, VOLUME).features["wiki.prof"],
        Effective {
            value: true,
            source: ScopeSource::Scope(VOLUME),
        }
    );
}

#[test]
fn review_c02_module_pin_selects_tiers_without_overriding_an_individual_choice() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("none", &[]));
    set_feature(&vault, STORY, "wiki.canon", true);
    set_feature(&vault, STORY, "wiki.cite", false);
    let from_feature = get_scope(&vault, STORY);
    assert_eq!(from_feature.modules["m02_wiki"].value, ModuleLevel::Adv);
    assert!(!from_feature.features["wiki.prof"].value);

    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Basic);
    let from_module = get_scope(&vault, STORY);
    assert_eq!(from_module.modules["m02_wiki"].value, ModuleLevel::Adv);
    assert!(from_module.features["wiki.prof"].value);
    assert!(!from_module.features["wiki.cite"].value);
    assert!(from_module.features["wiki.canon"].value);
}

#[test]
fn review_c02_required_module_raises_level_without_selecting_its_features() {
    let (_directory, vault) = sample_vault();
    apply(&vault, STORY, kit("none", &[]));
    set_feature(&vault, STORY, "wiki.relx", true);

    let scope = get_scope(&vault, STORY);
    assert_eq!(scope.modules["m03_rel"].value, ModuleLevel::Adv);
    assert_eq!(scope.modules["m02_wiki"].value, ModuleLevel::Basic);
    assert!(scope.features["wiki.relx"].value);
    for key in ["wiki.rel", "wiki.prof", "wiki.cite"] {
        assert!(!scope.features[key].value, "{key}");
    }

    write_module(&vault, STORY, "m02_wiki", ModuleLevel::Off);
    let scope = get_scope(&vault, STORY);
    assert!(!scope.features["wiki.relx"].value);
    assert_eq!(scope.missing_dependencies["m03_rel"], ["m02_wiki"]);

    let change = serde_json::from_value(json!({
        "kind": "module", "module_code": "m02_wiki", "level": "inherit"
    }))
    .unwrap();
    cfg_module_set(
        &vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: STORY,
            change,
        },
        11,
    )
    .unwrap();
    assert!(get_scope(&vault, STORY).features["wiki.relx"].value);
}

#[test]
fn review_c02_volume_reopening_module_inherits_gated_story_keys() {
    let (_directory, vault) = sample_vault();
    set_feature(&vault, STORY, "tl.series", true);
    write_module(&vault, STORY, "m04_tl", ModuleLevel::Off);
    apply(&vault, VOLUME, kit("free", &["pov"]));
    let story = get_scope(&vault, STORY);
    let volume = get_scope(&vault, VOLUME);
    assert!(!story.features["tl.series"].value);
    assert_eq!(volume.features["tl.series"], story.features["tl.series"]);
    assert_eq!(volume.modules["m04_tl"].value, ModuleLevel::Adv);
    assert!(volume.features["tl.multi"].value);
}

#[test]
fn review_c02_defaults_version_tracks_changes_and_kit_undo() {
    let (_directory, vault) = sample_vault();
    assert_eq!(library_defaults_counter(&vault), None);
    write_module(&vault, STORY, "m04_tl", ModuleLevel::Basic);
    assert_eq!(library_defaults_counter(&vault), None);

    let request = |op_id, action| CfgKitApplyReq {
        op_id,
        target: LIBRARY,
        action,
    };
    cfg_kit_apply(
        &vault,
        request(
            OpId::new(),
            KitAction::Preview {
                kit: kit("free", &["serial"]),
            },
        ),
        9,
    )
    .unwrap();
    assert_eq!(library_defaults_counter(&vault), None);
    let first = OpId::new();
    for _ in 0..2 {
        cfg_kit_apply(
            &vault,
            request(
                first,
                KitAction::Apply {
                    kit: kit("free", &["serial"]),
                },
            ),
            9,
        )
        .unwrap();
    }
    assert_eq!(library_defaults_counter(&vault), Some(1));
    let same = apply(&vault, LIBRARY, kit("free", &["serial"]));
    assert_eq!(library_defaults_counter(&vault), Some(1));

    cfg_kit_apply(
        &vault,
        request(OpId::new(), KitAction::Undo { apply_id: same }),
        10,
    )
    .unwrap();
    assert_eq!(library_defaults_counter(&vault), Some(1));
    for _ in 0..2 {
        cfg_kit_apply(
            &vault,
            request(OpId::new(), KitAction::Undo { apply_id: first }),
            11,
        )
        .unwrap();
    }
    assert_eq!(library_defaults_counter(&vault), Some(2));
    for target in [LIBRARY, STORY, VOLUME] {
        assert!(
            !get_scope(&vault, target)
                .settings
                .contains_key("cfg.defaults_version")
        );
    }
}

// C02-6: so sánh mức sàn với ghim Tắt thật, rồi bỏ ghim tại cùng đích.
#[test]
fn review_c02_6_module_choice_matrix() {
    #[derive(Clone, Copy, Debug)]
    enum ModuleRow {
        SuggestedOff,
        SuggestedBasic,
        PinnedOff,
        Inherit,
    }
    use ModuleRow::*;

    // Lịch chạy theo cả Truyện nên không còn lựa chọn ở Quyển (P-F62 hàng 9).
    for target in [STORY] {
        for row in [SuggestedOff, SuggestedBasic, PinnedOff, Inherit] {
            let (_directory, vault) = sample_vault();
            match row {
                SuggestedOff | SuggestedBasic => {
                    // Dữ liệu mẫu có Tắt ở Truyện và Cơ bản ở Quyển; dùng cả hai mức ở mỗi đích.
                    let level = if matches!(row, SuggestedOff) {
                        "off"
                    } else {
                        "basic"
                    };
                    vault
                        .write(DbFile::Workspace, |tx| {
                            tx.execute(
                                "UPDATE module_preferences SET level = ?2
                             WHERE target_id = ?1 AND module_code = 'm04_tl' AND pinned = 0",
                                rusqlite::params![target.id().as_bytes(), level],
                            )?;
                            Ok(())
                        })
                        .unwrap();
                }
                PinnedOff | Inherit => write_module(&vault, target, "m04_tl", ModuleLevel::Off),
            }

            let state = || {
                let scope = get_scope(&vault, target);
                let expects = (
                    scope.modules["m04_tl"].value,
                    scope.modules["m05_cal"].value,
                    scope.features["tl.cal"].value,
                    scope.features["tl.lin"].value,
                    scope.features["tl.world"].value,
                );
                (expects, scope.missing_dependencies.get("m05_cal").cloned())
            };
            let initial_timeline = if matches!(row, SuggestedBasic) {
                ModuleLevel::Basic
            } else {
                ModuleLevel::Off
            };
            let initial = state();
            set_feature(&vault, target, "tl.cal", true);
            let calendar_pinned = state();
            set_feature(&vault, target, "tl.lin", true);

            let blocked = matches!(row, PinnedOff | Inherit);
            let (timeline, calendar, missing) = if blocked {
                (
                    ModuleLevel::Off,
                    ModuleLevel::Off,
                    Some(vec!["m04_tl".to_string()]),
                )
            } else {
                (ModuleLevel::Basic, ModuleLevel::Basic, None)
            };
            assert_eq!(
                (initial, calendar_pinned, state()),
                (
                    (
                        (initial_timeline, ModuleLevel::Off, false, false, false),
                        None
                    ),
                    (
                        (timeline, calendar, !blocked, false, false),
                        missing.clone()
                    ),
                    ((timeline, calendar, !blocked, !blocked, false), missing),
                ),
                "{target:?}, {row:?}",
            );

            if matches!(row, Inherit) {
                cfg_module_set(
                    &vault,
                    CfgModuleSetReq {
                        op_id: OpId::new(),
                        target,
                        change: ModuleChange::Module {
                            module_code: "m04_tl".into(),
                            level: Selection::Inherited(InheritedChoice::Inherit),
                        },
                    },
                    10,
                )
                .unwrap();
                assert_eq!(
                    state(),
                    (
                        (ModuleLevel::Basic, ModuleLevel::Basic, true, true, false),
                        None
                    ),
                    "{target:?}, {row:?}",
                );
                vault
                    .read(DbFile::Workspace, |conn| {
                        let (modules, features) = conn.query_row(
                            "SELECT
                            (SELECT count(*) FROM module_preferences
                             WHERE target_id = ?1 AND module_code = 'm04_tl'),
                            (SELECT count(*) FROM feature_overrides
                             WHERE target_id = ?1 AND feature_key IN ('tl.lin', 'tl.cal')
                               AND enabled = 1 AND pinned = 1)",
                            [target.id().as_bytes()],
                            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
                        )?;
                        assert_eq!((modules, features), (0, 2));
                        Ok(())
                    })
                    .unwrap();
            }
        }
    }
}

#[test]
fn review_c02_defaults_version_ignores_pack_order_on_apply_and_undo() {
    let (_directory, vault) = sample_vault();
    apply(&vault, LIBRARY, kit("free", &["pov", "life"]));
    let first = get_scope(&vault, LIBRARY);
    let initial_version = library_defaults_counter(&vault);

    let second = apply(&vault, LIBRARY, kit("free", &["life", "pov"]));
    let after_apply = get_scope(&vault, LIBRARY);
    let applied_version = library_defaults_counter(&vault);
    cfg_kit_apply(
        &vault,
        CfgKitApplyReq {
            op_id: OpId::new(),
            target: LIBRARY,
            action: KitAction::Undo { apply_id: second },
        },
        10,
    )
    .unwrap();

    assert_eq!(after_apply, first);
    assert_eq!(get_scope(&vault, LIBRARY), first);
    assert_eq!(
        (
            initial_version,
            applied_version,
            library_defaults_counter(&vault)
        ),
        (Some(1), Some(1), Some(1))
    );
}
