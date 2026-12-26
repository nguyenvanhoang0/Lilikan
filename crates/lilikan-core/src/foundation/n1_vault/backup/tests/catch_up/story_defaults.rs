//! Nghiệm thu P-C27 qua hai đường chọn đích sao lưu.
use super::*;
use crate::foundation::{
    n1_vault::rebuild::restore_package_fixture,
    n2_library::library_scope_id,
    n6_framework::configuration::{
        CfgModuleSetReq, CfgScopeGetReq, ModuleChange, ScopeTarget, cfg_module_set, cfg_scope_get,
    },
};

fn backup_story(automatic: bool) {
    let f = Fixture::new();
    let id = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    let scope = PackageScope::Story(id.0);
    let target = ScopeTarget::Story(id);
    let read = |vault: &Vault| cfg_scope_get(vault, CfgScopeGetReq { target }).unwrap();
    assert!(read(&f.vault).features["wiki.rel"].value);
    cfg_module_set(
        &f.vault,
        CfgModuleSetReq {
            op_id: OpId::new(),
            target: if automatic {
                target
            } else {
                ScopeTarget::Library(library_scope_id(&f.vault).unwrap().unwrap())
            },
            change: ModuleChange::Feature {
                feature_key: "wiki.rel".into(),
                enabled: false.into(),
            },
        },
        2,
    )
    .unwrap();
    let request = if automatic {
        let scopes = Backup::new(&f.vault, f.clock.as_ref())
            .automatic_scopes()
            .unwrap();
        assert!(scopes.contains(&scope));
        auto(&f, scope)
    } else {
        let next = lib_story_create(&f.vault, LibStoryCreateReq { op_id: OpId::new() }, 3).unwrap();
        assert_eq!((next.story_id, next.reused), (id, true));
        manual(&f.destination, scope)
    };
    let before = read(&f.vault);
    let package = publish(&f, &request);
    let root = TempDir::new();
    let (_, restored) = restore_package_fixture(&package.package_directory(), &root.0);
    assert_eq!(read(&restored), before);
    assert!(!before.features["wiki.rel"].value);
}

#[test]
fn manual_after_refresh() {
    backup_story(false)
}

#[test]
fn automatic_with_only_feature_override() {
    backup_story(true)
}
