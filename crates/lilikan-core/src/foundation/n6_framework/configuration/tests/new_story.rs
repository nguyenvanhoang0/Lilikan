//! Nghiệm thu P-C24: Thư viện chưa áp bộ nào đọc như đang áp Kết hợp.

use super::{
    kits::{apply, kit},
    *,
};
use crate::foundation::n2_library::{
    LibStoryCreateReq, create_story_fixture, ensure_library_scope,
};

const MIX_MODULES: [&str; 4] = ["m01_idea", "m02_wiki", "m03_rel", "m04_tl"];
const MIX_FEATURES: [&str; 6] = [
    "idea.quick",
    "idea.review",
    "wiki.prof",
    "wiki.rel",
    "wiki.stat",
    "tl.lin",
];

/// Kho mới có phạm vi Thư viện như sau `vault_open`, chưa có lựa chọn cấu hình nào.
struct NewVault {
    directory: TempDir,
    vault: Option<Vault>,
    library: ScopeTarget,
}

impl NewVault {
    fn new() -> Self {
        let directory = TempDir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
        let vault = Vault::open(&directory.0).unwrap();
        let library = vault
            .write(DbFile::Workspace, |tx| {
                ensure_library_scope(tx, 1)?;
                scope::library_id(tx)
            })
            .unwrap();
        Self {
            directory,
            vault: Some(vault),
            library: ScopeTarget::Library(library),
        }
    }

    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }

    fn reopen(&mut self) {
        drop(self.vault.take());
        self.vault = Some(Vault::open(&self.directory.0).unwrap());
    }

    fn story(&self) -> ScopeTarget {
        let req = LibStoryCreateReq { op_id: OpId::new() };
        ScopeTarget::Story(create_story_fixture(self.vault(), req, 2).unwrap().story_id)
    }

    fn library(&self) -> CfgScopeGetRes {
        get_scope(self.vault(), self.library)
    }

    fn undo(&self, apply_id: OpId) {
        cfg_kit_apply(
            self.vault(),
            CfgKitApplyReq {
                op_id: OpId::new(),
                target: self.library,
                action: KitAction::Undo { apply_id },
            },
            9,
        )
        .unwrap();
    }

    fn change(&self, change: ModuleChange) {
        cfg_module_set(
            self.vault(),
            CfgModuleSetReq {
                op_id: OpId::new(),
                target: self.library,
                change,
            },
            9,
        )
        .unwrap();
    }
}

fn enabled_modules(scope: &CfgScopeGetRes) -> Vec<&str> {
    scope
        .modules
        .iter()
        .filter(|(_, module)| module.value != ModuleLevel::Off)
        .map(|(code, _)| code.as_str())
        .collect()
}

fn enabled_features(scope: &CfgScopeGetRes) -> Vec<&str> {
    let catalog = catalog::catalog().unwrap();
    scope
        .features
        .iter()
        .filter(|(key, feature)| {
            feature.value && catalog.features[*key].tier != catalog::FeatureTier::Core
        })
        .map(|(key, _)| key.as_str())
        .collect()
}

fn sorted<const N: usize>(mut keys: [&str; N]) -> [&str; N] {
    keys.sort_unstable();
    keys
}

fn assert_mix(scope: &CfgScopeGetRes, source: ScopeSource) {
    assert_eq!(enabled_modules(scope), MIX_MODULES);
    assert_eq!(enabled_features(scope), sorted(MIX_FEATURES));
    for code in MIX_MODULES {
        assert_eq!(
            scope.modules[code],
            Effective {
                // «Duyệt nhanh, vòng đời» có sẵn nên Ý tưởng ở mức Nâng cao (P-F62 hàng 17).
                value: if code == "m01_idea" {
                    ModuleLevel::Adv
                } else {
                    ModuleLevel::Basic
                },
                source
            }
        );
    }
    for key in MIX_FEATURES {
        assert_eq!(scope.features[key].source, source);
    }
    for rule in scope.rules.values() {
        assert_eq!((rule.value.level, rule.source), (RuleLevel::Record, source));
    }
}

fn received(story: ScopeTarget) -> ScopeSource {
    ScopeSource::Received(StoryId(story.id()))
}

fn count(vault: &Vault, table: &str) -> i64 {
    vault
        .read(DbFile::Workspace, |conn| {
            Ok(
                conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap()
}

#[test]
fn case_1_later_library_choice_only_affects_later_stories() {
    let mut test = NewVault::new();
    let first = test.story();
    test.reopen();
    let before = get_scope(test.vault(), first);
    assert_mix(&before, received(first));

    apply(test.vault(), test.library, kit("free", &[]));
    test.reopen();
    let second = test.story();
    test.reopen();
    assert_eq!(
        enabled_modules(&get_scope(test.vault(), second)),
        ["m01_idea"]
    );
    assert_eq!(get_scope(test.vault(), first), before);
}

#[test]
fn case_2_new_vault_reads_mix_without_writing_it() {
    let test = NewVault::new();
    let library = test.library();
    assert_mix(&library, ScopeSource::Catalog);
    assert!(library.missing_dependencies.is_empty());
    let story = test.story();
    assert_mix(&get_scope(test.vault(), story), received(story));
    for table in [
        "kit_applies",
        "module_preferences",
        "feature_overrides",
        "scope_settings",
    ] {
        assert_eq!(count(test.vault(), table), 0, "{table}");
    }
    // Bản chụp giữ tính năng của bộ; mức mô-đun suy ra khi đọc.
    test.vault()
        .read(DbFile::Workspace, |conn| {
            let modules: i64 = conn.query_row(
                "SELECT count(*) FROM story_received_defaults WHERE setting_key GLOB 'm[0-9]*'",
                [],
                |row| row.get(0),
            )?;
            assert_eq!(modules, 0);
            Ok(())
        })
        .unwrap();
}

#[test]
fn case_3_module_pinned_off_overrides_mix() {
    let test = NewVault::new();
    write_module(test.vault(), test.library, "m02_wiki", ModuleLevel::Off);
    let library = test.library();
    assert_eq!(enabled_modules(&library), ["m01_idea", "m04_tl"]);
    assert_eq!(
        library.modules["m02_wiki"].source,
        ScopeSource::Scope(test.library)
    );
    assert_eq!(library.modules["m01_idea"].source, ScopeSource::Catalog);
    let story = get_scope(test.vault(), test.story());
    assert_eq!(enabled_modules(&story), ["m01_idea", "m04_tl"]);
    assert_eq!(
        enabled_features(&story),
        ["idea.quick", "idea.review", "tl.lin"]
    );
}

// Ca kề bên của ca 3: đặt riêng một tính năng, và thêm một mô-đun ngoài bộ.
#[test]
fn case_3_feature_and_extra_module_layer_over_mix() {
    let test = NewVault::new();
    test.change(ModuleChange::Feature {
        feature_key: "tl.lin".into(),
        enabled: false.into(),
    });
    write_module(test.vault(), test.library, "m09_pub", ModuleLevel::Basic);
    let story = get_scope(test.vault(), test.story());
    assert_eq!(
        enabled_modules(&story),
        ["m01_idea", "m02_wiki", "m03_rel", "m09_pub"]
    );
    assert!(!story.features["tl.lin"].value);
}

#[test]
fn case_4_undoing_first_library_kit_returns_to_mix() {
    let test = NewVault::new();
    let free = apply(test.vault(), test.library, kit("free", &[]));
    let first = test.story();
    let plan = apply(test.vault(), test.library, kit("plan", &[]));
    test.undo(plan);
    // Hoàn tác bộ thứ hai trở về bộ đầu, chưa phải Kết hợp.
    assert_eq!(enabled_modules(&test.library()), ["m01_idea"]);
    test.undo(free);
    assert_mix(&test.library(), ScopeSource::Catalog);
    let second = test.story();
    assert_eq!(
        enabled_modules(&get_scope(test.vault(), first)),
        ["m01_idea"]
    );
    assert_mix(&get_scope(test.vault(), second), received(second));
}

#[test]
fn case_5_empty_kit_and_its_preview_do_not_mix() {
    let test = NewVault::new();
    let CfgKitApplyRes::Preview { configuration } = cfg_kit_apply(
        test.vault(),
        CfgKitApplyReq {
            op_id: OpId::new(),
            target: test.library,
            action: KitAction::Preview {
                kit: kit("none", &[]),
            },
        },
        9,
    )
    .unwrap() else {
        panic!("Expected a configuration preview")
    };
    assert_mix(&test.library(), ScopeSource::Catalog);
    assert!(enabled_modules(&configuration).is_empty());
    assert!(enabled_features(&configuration).is_empty());
    assert!(
        configuration
            .rules
            .values()
            .all(|rule| rule.value.level == RuleLevel::Off)
    );
    apply(test.vault(), test.library, kit("none", &[]));
    assert_eq!(test.library(), configuration);
    assert!(enabled_modules(&get_scope(test.vault(), test.story())).is_empty());
}

// Hồi quy, xanh trên mã cũ: Truyện có trước phiếu không nhận Kết hợp.
#[test]
fn case_6_existing_stories_keep_their_configuration() {
    let (_directory, vault) = sample_vault();
    let catalog = catalog::catalog().unwrap();
    let assert_old = |source: ScopeSource| {
        for target in [STORY, VOLUME] {
            let scope = get_scope(&vault, target);
            assert!(enabled_features(&scope).is_empty());
            for code in ["m01_idea", "m03_rel"] {
                assert_eq!(scope.modules[code].value, ModuleLevel::Off);
            }
            // Dữ liệu mẫu có quy tắc tác giả đặt riêng tại Truyện, không thuộc lớp nhận từ Thư viện.
            let inherited: Vec<_> = scope
                .rules
                .iter()
                .filter(|(_, rule)| !matches!(rule.source, ScopeSource::Scope(_)))
                .collect();
            assert!(inherited.len() > scope.rules.len() / 2);
            for (key, rule) in inherited {
                assert_eq!(rule.value.level, catalog.rules[key].default);
                assert_eq!(rule.source, source);
            }
        }
    };
    // Truyện từ thời chưa có bản chụp mặc định.
    assert_old(ScopeSource::Catalog);
    // Bản chụp trước phiếu này: thiết lập và quy tắc, không có tính năng.
    vault
        .write(DbFile::Workspace, |tx| {
            for (key, rule) in &catalog.rules {
                tx.execute(
                    "INSERT INTO story_received_defaults
                         (story_id, setting_key, value, defaults_version, received_utc_ms)
                     VALUES (?1, ?2, ?3, 0, 1)",
                    rusqlite::params![
                        STORY_ID.to_bytes(),
                        key,
                        json!({ "level": rule.default, "version": rule.version }).to_string()
                    ],
                )?;
            }
            Ok(())
        })
        .unwrap();
    assert_old(ScopeSource::Received(STORY_ID));
}

#[test]
fn case_8_read_only_vault_reads_mix() {
    let mut test = NewVault::new();
    test.vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO vault_capabilities VALUES ('future.testing', 'test', 1, 0, 1, 'test', 0)",
                [],
            )?;
            Ok(())
        })
        .unwrap();
    test.reopen();
    assert!(test.vault().is_read_only());
    assert_mix(&test.library(), ScopeSource::Catalog);
    assert_eq!(count(test.vault(), "kit_applies"), 0);
}

#[test]
fn case_9_inheriting_a_library_pin_returns_to_mix() {
    let test = NewVault::new();
    write_module(test.vault(), test.library, "m02_wiki", ModuleLevel::Off);
    assert_eq!(test.library().modules["m02_wiki"].value, ModuleLevel::Off);
    test.change(ModuleChange::Module {
        module_code: "m02_wiki".into(),
        level: Selection::Inherited(InheritedChoice::Inherit),
    });
    assert_mix(&test.library(), ScopeSource::Catalog);
}

// Hợp đồng P-C24: có lớp mặc định thì bỏ qua dòng chưa ghim, như khi đang áp một bộ thật.
#[test]
fn unpinned_library_rows_do_not_change_mix() {
    let test = NewVault::new();
    test.vault()
        .write(DbFile::Workspace, |tx| {
            let id = test.library.id();
            tx.execute(
                "INSERT INTO module_preferences VALUES (?1, 'library', 'm08_journey', 'basic', 0, 1)",
                [id.as_bytes()],
            )?;
            tx.execute(
                "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
                 VALUES (?1, 'library', 'tl.lin', 0, 0, 1)",
                [id.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_mix(&test.library(), ScopeSource::Catalog);
}

mod reuse;
mod story_settings;
