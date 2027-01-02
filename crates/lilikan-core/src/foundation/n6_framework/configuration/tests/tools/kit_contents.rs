//! Nghiệm thu P-F62, phần lõi: nội dung cách viết và gói, tên bộ Truyện đã nhận, công cụ theo cả Truyện. Tên ca theo
//! số hàng ở Bảng ca.

use super::*;
use crate::foundation::n2_library::lib_story_create;
use crate::foundation::n6_framework::configuration::{
    catalog::Catalog,
    scope::{scope_path, selections_at},
    tool_edit::ToolScope,
    tool_rows::ToolRows,
};

const CALENDAR: &str = "m05_cal";
const TRANSLATION: &str = "m10_tr";

fn adding(base: &str, packs: &[&str]) -> ToolsEdit {
    ToolsEdit::Kit {
        base: base.into(),
        packs: packs.iter().map(|pack| (*pack).to_owned()).collect(),
        keep_received: true,
        library_journey: false,
    }
}

fn received(test: &Tools, target: ToolsTarget) -> Option<(Option<String>, Vec<String>)> {
    read_tools(test.vault(), target)
        .unwrap()
        .received
        .map(|kit| (kit.base, kit.packs))
}

fn named(base: &str, packs: &[&str]) -> Option<(Option<String>, Vec<String>)> {
    let packs = packs.iter().map(|pack| (*pack).to_owned()).collect();
    Some((Some(base.to_owned()), packs))
}

/// Danh mục của một bản app sau: «Kết hợp» có thêm Mệnh đề, bớt Timeline.
fn later_catalog() -> Catalog {
    let mut later: Catalog = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    )))
    .unwrap();
    let mix = later.kit_bases.get_mut("mix").unwrap();
    mix.features.retain(|key| key != "tl.lin");
    mix.features.push("wiki.prop".into());
    later
}

fn enabled_with(test: &Tools, catalog: &Catalog, key: &str) -> bool {
    test.vault()
        .read(DbFile::Workspace, |conn| {
            let target = ScopeTarget::Story(test.story);
            let path = scope_path(conn, target)?;
            let found = selections_at(conn, catalog, &path, target, None)?;
            Ok(found.features.get(key).is_some_and(|entry| entry.value))
        })
        .unwrap()
}

/// Truyện tạo trước P-F62: bản chụp có tính năng theo nội dung cũ, chưa có tên bộ.
fn forget_received_name(test: &Tools, features: &[&str]) {
    test.sql(
        "DELETE FROM story_received_defaults WHERE setting_key = 'cfg.received_kit'",
        [],
    );
    let catalog = catalog::catalog().unwrap();
    for key in catalog.features.keys() {
        test.sql(
            "DELETE FROM story_received_defaults WHERE setting_key = ?1",
            [key],
        );
    }
    for key in features {
        test.sql(
            "INSERT INTO story_received_defaults
                 (story_id, setting_key, value, defaults_version, received_utc_ms)
             VALUES (?1, ?2, 'true', 0, 1)",
            rusqlite::params![test.story.to_bytes(), key],
        );
    }
}

const OLD_MIX: [&str; 4] = ["idea.quick", "wiki.prof", "wiki.rel", "tl.lin"];

#[test]
fn row_4_every_pack_on_a_free_story_can_open_what_it_turns_on() {
    let catalog = catalog::catalog().unwrap();
    let needs = [
        ("tl.world", "tl.cal"),
        ("tl.calx", "tl.cal"),
        ("tl.warp", "tl.cal"),
        ("wiki.relx", "wiki.rel"),
        ("wiki.place", "wiki.rel"),
        ("lang.term", "lang.pair"),
        ("jour.sched", "lib.pub"),
        // Hàng 18: nơi nào có Quan hệ thì có hệ cấp bậc.
        ("wiki.rel", "wiki.stat"),
    ];
    for pack in catalog.kit_packs.keys() {
        let test = Tools::new();
        let (_, done) = test.apply(test.at(), &style("free", &[pack]));
        for (key, needed) in needs {
            assert!(
                !done.after.features[key] || done.after.features[needed],
                "{pack}: {key} without {needed}"
            );
        }
    }
}

// Hàng 6: dấu «chưa có» không đổi giá trị đã lưu. Hồi quy, xanh trên mã cũ.
#[test]
fn row_6_features_without_a_screen_stay_stored() {
    let test = Tools::new();
    let (_, done) = test.apply(test.at(), &style("plan", &["tien"]));
    for key in ["wiki.relx", "tl.multi", "tl.warp", "search.state"] {
        assert!(done.after.features[key], "{key}");
    }
}

#[test]
fn row_8_a_new_story_knows_its_kit_and_keeps_it_when_a_pack_is_added() {
    let test = Tools::new();
    let at = test.at();
    assert_eq!(received(&test, at), named("mix", &[]));
    // Bản chụp không phải một lượt áp: Truyện trống vẫn dùng lại được.
    assert_eq!(test.count("SELECT count(*) FROM kit_applies"), 0);
    let before = test.state(at);
    let (_, done) = test.apply(at, &adding("mix", &["tien"]));
    for (key, on) in &before.features {
        assert!(!on || done.after.features[key], "{key} was lost");
    }
    assert!(done.after.features["tl.cal"] && done.after.features["wiki.time"]);
    assert_eq!(received(&test, at), None);
}

#[test]
fn row_8_what_the_author_turned_off_for_new_stories_stays_off_with_a_pack() {
    let test = Tools::new();
    test.apply(ToolsTarget::Library, &switch(WIKI, false));
    test.apply(ToolsTarget::Library, &switch(PUB, true));
    let at = ToolsTarget::Story(test.new_story());
    assert_eq!(received(&test, at), named("mix", &[]));
    // Gói mang cả phần Nâng cao của Wiki mà bộ cũ không có.
    let (_, done) = test.apply(at, &adding("mix", &["fanf"]));
    assert_eq!(done.after.modules[WIKI], OFF);
    assert_eq!(done.after.modules[PUB], BASIC);
    assert_eq!(done.after.modules[CALENDAR], BASIC);
}

#[test]
fn row_8b_an_older_story_is_named_by_the_old_content_of_the_kits() {
    let test = Tools::new();
    let at = test.at();
    forget_received_name(&test, &OLD_MIX);
    assert_eq!(received(&test, at), named("mix", &[]));
    let (_, done) = test.apply(at, &adding("mix", &["tien"]));
    for key in OLD_MIX {
        assert!(done.after.features[key], "{key}");
    }
    // Hành trình viết theo cả Thư viện nên không làm bộ khác đi.
    let test = Tools::new();
    forget_received_name(&test, &["idea.quick", "jour.goal"]);
    assert_eq!(received(&test, test.at()), named("free", &[]));
}

#[test]
fn row_8b_an_older_story_with_a_pack_has_no_name_and_still_keeps_everything() {
    let test = Tools::new();
    let at = test.at();
    let old = [
        "idea.quick",
        "wiki.prof",
        "wiki.rel",
        "wiki.relx",
        "wiki.stat",
        "wiki.time",
        "tl.lin",
        "tl.world",
        "tl.warp",
        "search.state",
    ];
    forget_received_name(&test, &old);
    assert_eq!(received(&test, at), Some((None, Vec::new())));
    let (_, done) = test.apply(at, &adding("none", &["serial"]));
    for key in old.into_iter().chain(["lib.pub"]) {
        assert!(done.after.features[key], "{key}");
    }
}

#[test]
fn row_8_removing_a_received_pack_takes_its_tools_away() {
    let test = Tools::new();
    test.apply(ToolsTarget::Library, &style("mix", &["tien", "trans"]));
    let at = ToolsTarget::Story(test.new_story());
    let (_, done) = test.apply(at, &adding("mix", &["trans"]));
    assert!(!done.after.features["wiki.time"] && !done.after.features["tl.cal"]);
    assert!(done.after.features["lang.pair"] && done.after.features["wiki.prof"]);
}

#[test]
fn row_8d_an_empty_story_is_reused_with_the_new_default_name() {
    let test = Tools::new();
    test.apply(ToolsTarget::Library, &style("plan", &["pov"]));
    let req = LibStoryCreateReq { op_id: OpId::new() };
    let again = lib_story_create(test.vault(), req, 3).unwrap();
    assert_eq!((again.story_id, again.reused), (test.story, true));
    assert_eq!(received(&test, test.at()), named("plan", &["pov"]));
}

#[test]
fn row_9_and_15_story_wide_tools_follow_the_story_in_every_volume() {
    let test = Tools::new();
    let at = test.at();
    let volume_id = test.volume("a");
    let volume = ToolsTarget::Volume(volume_id);
    test.apply(at, &style("plan", &[]));
    // Dòng của Quyển từ trước P-F62.
    test.sql(
        "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
         VALUES (?1, 'volume', 'm03_rel', 'off', 1, 1)",
        [volume_id.to_bytes()],
    );
    let stored = test.rows();
    let story = test.state(at);
    assert_eq!(test.state(volume), story);
    assert!(
        read_tools(test.vault(), volume)
            .unwrap()
            .own_modules
            .is_empty()
    );
    for module in [WIKI, TIMELINE] {
        let (_, done) = test.apply(volume, &switch(module, false));
        assert_eq!(done.after.modules[module], OFF);
        for code in [REL, CALENDAR, PROP, FACTS] {
            assert_eq!(done.after.modules[code], story.modules[code], "{code}");
        }
        assert!(done.after.missing_dependencies.is_empty());
    }
    assert_eq!(
        read_tools(test.vault(), volume).unwrap().own_modules,
        [WIKI, TIMELINE]
    );
    // Dòng cũ vẫn nằm trong kho.
    assert!(stored.iter().all(|row| test.rows().contains(row)));
}

#[test]
fn row_18_advanced_brings_the_missing_basic_part_unless_it_was_turned_off() {
    let test = Tools::new();
    let at = test.at();
    forget_received_name(&test, &OLD_MIX);
    assert!(!test.state(at).features["wiki.stat"]);
    let (_, done) = test.apply(at, &level(REL, ADV));
    assert!(done.after.features["wiki.stat"] && done.after.features["wiki.relx"]);

    let test = Tools::new();
    let at = test.at();
    let req = CfgModuleSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(test.story),
        change: ModuleChange::Feature {
            feature_key: "wiki.stat".into(),
            enabled: false.into(),
        },
    };
    cfg_module_set(test.vault(), req, 9).unwrap();
    let (_, done) = test.apply(at, &level(REL, ADV));
    assert!(!done.after.features["wiki.stat"] && done.after.features["wiki.relx"]);
}

#[test]
fn row_19_a_later_pack_adds_the_advanced_part_that_no_kit_had() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &style("mix", &[]));
    let (_, done) = test.apply(at, &switch(TRANSLATION, true));
    assert!(!done.after.features["lang.term"]);
    let (_, done) = test.apply(at, &style("mix", &["trans"]));
    assert!(done.after.features["lang.term"]);
    // Đang bật mà tác giả về Cơ bản thì vẫn ghim tắt, kể cả khi áp lại gói.
    test.apply(at, &level(TRANSLATION, BASIC));
    test.apply(at, &style("mix", &[]));
    let (_, done) = test.apply(at, &style("mix", &["trans"]));
    assert!(!done.after.features["lang.term"]);
}

#[test]
fn row_19_basic_after_advanced_is_kept_against_a_later_pack() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &style("mix", &[]));
    test.apply(at, &level(TRANSLATION, ADV));
    test.apply(at, &level(TRANSLATION, BASIC));
    let (_, done) = test.apply(at, &style("mix", &["trans"]));
    assert_eq!(done.after.modules[TRANSLATION], BASIC);
}

#[test]
fn row_20_a_kit_keeps_what_it_had_when_the_catalog_changes() {
    let later = later_catalog();
    let test = Tools::new();
    test.apply(test.at(), &style("mix", &[]));
    assert!(enabled_with(&test, &later, "tl.lin"));
    assert!(!enabled_with(&test, &later, "wiki.prop"));
    // Lượt áp trước P-F62 chỉ có tên bộ: đọc theo danh mục như cũ.
    test.sql(
        "UPDATE kit_applies SET kit = json_remove(kit, '$.features')",
        [],
    );
    assert!(!enabled_with(&test, &later, "tl.lin"));
    assert!(enabled_with(&test, &later, "wiki.prop"));
}

#[test]
fn row_20b_applying_the_same_kit_again_is_a_change_when_its_content_moved() {
    let later = later_catalog();
    let test = Tools::new();
    test.apply(test.at(), &style("mix", &[]));
    test.vault()
        .read(DbFile::Workspace, |conn| {
            let target = ScopeTarget::Story(test.story);
            let path = scope_path(conn, target)?;
            let rows = ToolRows::load(conn, target)?;
            let edited = |catalog: &Catalog| {
                let scope = ToolScope {
                    conn,
                    catalog,
                    path: &path,
                    target,
                };
                let next = scope.edited(&rows, &style("mix", &[]))?;
                Ok::<_, AppError>((rows.same_kit(&next, catalog)?, scope.state(&next)?))
            };
            let (same, _) = edited(catalog::catalog()?)?;
            assert!(same);
            let (same, state) = edited(&later)?;
            assert!(!same);
            assert!(state.features["wiki.prop"] && !state.features["tl.lin"]);
            Ok(())
        })
        .unwrap();
}
