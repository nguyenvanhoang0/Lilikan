//! Nghiệm thu P-F62 hàng 9b, 11b đến 11g: công cụ của Thư viện tách khỏi mặc định cho Truyện mới.

use super::*;
use crate::foundation::n6_framework::configuration::{
    CfgScopeSetReq, CfgScopeSetRes, cfg_scope_set, scope,
};

const LOOSE: &str = "lang.loose_drafts";

fn library_id(test: &Tools) -> ScopeTarget {
    test.vault()
        .read(DbFile::Workspace, |conn| {
            Ok(ScopeTarget::Library(scope::library_id(conn)?))
        })
        .unwrap()
}

/// Công cụ Thư viện đang dùng được, như màn Ý tưởng, Wiki Dùng chung và Hành trình viết đọc.
fn in_library(test: &Tools) -> Vec<String> {
    let target = library_id(test);
    let catalog = catalog::catalog().unwrap();
    cfg_scope_get(test.vault(), CfgScopeGetReq { target })
        .unwrap()
        .features
        .into_iter()
        .filter(|(key, entry)| entry.value && catalog.contains_module(&catalog.features[key].owner))
        .map(|(key, _)| key)
        .collect()
}

const FOUR: [&str; 4] = ["idea.quick", "idea.review", "tl.lin", "wiki.prof"];

fn four_and(extra: &str) -> Vec<String> {
    let mut all: Vec<String> = FOUR.iter().map(|key| (*key).to_owned()).collect();
    all.push(extra.to_owned());
    all.sort_unstable();
    all
}

fn with_journey(base: &str, packs: &[&str]) -> ToolsEdit {
    ToolsEdit::Kit {
        base: base.into(),
        packs: packs.iter().map(|pack| (*pack).to_owned()).collect(),
        keep_received: false,
        library_journey: true,
    }
}

/// Kho từ trước P-F62: bộ của mặc định chỉ có tên, hai công tắc chưa có dòng riêng.
fn old_default(test: &Tools, kit: &str) {
    test.apply(ToolsTarget::Library, &style("free", &[]));
    test.sql(
        "UPDATE kit_applies SET kit = ?1 WHERE target_kind = 'library'",
        [kit],
    );
    test.sql(
        "DELETE FROM module_preferences WHERE target_kind = 'library'",
        [],
    );
    test.sql(
        "DELETE FROM scope_settings WHERE setting_key = 'lang.loose_drafts'",
        [],
    );
}

fn set_loose(test: &Tools, value: serde_json::Value) -> Result<CfgScopeSetRes, AppError> {
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target: library_id(test),
        key: LOOSE.into(),
        value,
    };
    cfg_scope_set(test.vault(), req, 9)
}

#[test]
fn row_11b_free_default_leaves_library_tools_alone() {
    let mut test = Tools::new();
    assert_eq!(in_library(&test), FOUR);
    test.apply(ToolsTarget::Library, &style("free", &[]));
    assert_eq!(in_library(&test), FOUR);
    test.reopen();
    assert_eq!(in_library(&test), FOUR);
    let story = ToolsTarget::Story(test.new_story());
    assert_eq!(on(&test.state(story)), [(IDEA, ADV)]);
}

#[test]
fn row_9b_a_pack_turns_the_library_journey_on_in_one_turn_and_one_undo() {
    let test = Tools::new();
    let at = test.at();
    let plain = test.preview(at, &style("mix", &["serial"]));
    assert_eq!(plain.after.modules[JOURNEY], OFF);
    let before = (test.rows(), in_library(&test));
    let seen = test.preview(at, &with_journey("mix", &["serial"]));
    assert_eq!(seen.after.modules[JOURNEY], BASIC);
    let op_id = OpId::new();
    let action = ToolsAction::Apply {
        edit: with_journey("mix", &["serial"]),
    };
    let done = test
        .send(op_id, at, Some(seen.stamp.clone()), action.clone())
        .unwrap();
    assert_eq!((&done.before, &done.after), (&seen.before, &seen.after));
    assert_eq!(in_library(&test), four_and("jour.goal"));
    assert_eq!(test.state(at).modules[JOURNEY], BASIC);
    // Gửi lại cùng mã: cùng kết quả, không ghi thêm.
    let stored = test.stored();
    assert_eq!(
        test.send(op_id, at, Some(seen.stamp), action).unwrap(),
        done
    );
    assert_eq!(test.stored(), stored);

    let back = test.undo(at, op_id).unwrap();
    assert_eq!(back.after.modules[JOURNEY], OFF);
    assert_eq!((test.rows(), in_library(&test)), before);
}

#[test]
fn row_9b_undo_yields_to_a_later_choice_in_the_library() {
    let test = Tools::new();
    let at = test.at();
    let (op_id, _) = {
        let seen = test.preview(at, &with_journey("mix", &["life"]));
        let op_id = OpId::new();
        let action = ToolsAction::Apply {
            edit: with_journey("mix", &["life"]),
        };
        (
            op_id,
            test.send(op_id, at, Some(seen.stamp), action).unwrap(),
        )
    };
    // Tắt rồi bật lại ở Thư viện: giá trị giống nhau nhưng dòng đã bị chạm.
    test.apply(ToolsTarget::Library, &switch(JOURNEY, false));
    test.apply(ToolsTarget::Library, &switch(JOURNEY, true));
    let stored = test.stored();
    assert_eq!(test.undo(at, op_id).unwrap_err().code, "conflict.state");
    assert_eq!(test.stored(), stored);
}

#[test]
fn row_9b_the_switch_is_the_same_in_every_scope() {
    let test = Tools::new();
    let volume = ToolsTarget::Volume(test.volume("a"));
    let (op_id, _) = test.apply(ToolsTarget::Library, &switch(JOURNEY, true));
    for target in [test.at(), volume] {
        assert_eq!(test.state(target).modules[JOURNEY], BASIC);
    }
    assert_eq!(in_library(&test), four_and("jour.goal"));
    // Công tắc không phải một mục tự chỉnh của mặc định.
    let defaults = read_tools(test.vault(), ToolsTarget::Library).unwrap();
    assert!(defaults.own_modules.is_empty());
    test.undo(ToolsTarget::Library, op_id).unwrap();
    assert_eq!(test.state(test.at()).modules[JOURNEY], OFF);
}

#[test]
fn row_11d_changing_the_default_never_moves_the_journey() {
    let test = Tools::new();
    let library = ToolsTarget::Library;
    old_default(
        &test,
        r#"{"base":"mix","packs":["serial"],"man":{},"pol":null}"#,
    );
    assert_eq!(in_library(&test), four_and("jour.goal"));
    for edit in [style("free", &[]), style("free", &["life"])] {
        let (_, done) = test.apply(library, &edit);
        assert_eq!(done.after.modules[JOURNEY], BASIC);
        assert_eq!(in_library(&test), four_and("jour.goal"));
    }

    let test = Tools::new();
    for edit in [style("free", &[]), style("free", &["life"])] {
        test.apply(library, &edit);
        assert_eq!(in_library(&test), FOUR);
    }
}

#[test]
fn row_11d_undoing_the_first_default_keeps_the_journey() {
    let test = Tools::new();
    old_default(
        &test,
        r#"{"base":"mix","packs":["life"],"man":{},"pol":null}"#,
    );
    let (op_id, _) = test.apply(ToolsTarget::Library, &style("free", &[]));
    test.undo(ToolsTarget::Library, op_id).unwrap();
    assert_eq!(in_library(&test), four_and("jour.goal"));
}

#[test]
fn row_11e_a_marked_line_turns_the_journey_on_with_the_default() {
    let test = Tools::new();
    let library = ToolsTarget::Library;
    let (op_id, done) = test.apply(library, &with_journey("mix", &["serial"]));
    assert_eq!(done.after.modules[JOURNEY], BASIC);
    assert_eq!(in_library(&test), four_and("jour.goal"));
    test.undo(library, op_id).unwrap();
    assert_eq!(in_library(&test), FOUR);
}

#[test]
fn row_11f_loose_drafts_have_their_own_switch() {
    let test = Tools::new();
    let library = ToolsTarget::Library;
    assert_eq!(in_library(&test), FOUR);
    let set = set_loose(&test, json!(true)).unwrap();
    assert_eq!(set.value, json!(true));
    assert_eq!(set.source, ScopeSource::Scope(library_id(&test)));
    assert_eq!(in_library(&test), four_and("lang.pair"));
    let target = library_id(&test);
    let read = cfg_scope_get(test.vault(), CfgScopeGetReq { target }).unwrap();
    assert_eq!(read.settings[LOOSE].value, json!(true));
    // Hàng 11g: Truyện mới theo đúng mặc định, và đổi mặc định không tắt công tắc này.
    let story = ToolsTarget::Story(test.new_story());
    assert!(!test.state(story).features["lang.pair"]);
    test.apply(library, &switch("m10_tr", true));
    test.apply(library, &switch("m10_tr", false));
    assert_eq!(in_library(&test), four_and("lang.pair"));
    set_loose(&test, json!(false)).unwrap();
    assert_eq!(in_library(&test), FOUR);
}

#[test]
fn row_11f_an_older_vault_keeps_translating_loose_drafts() {
    let test = Tools::new();
    old_default(
        &test,
        r#"{"base":"mix","packs":["trans"],"man":{},"pol":null}"#,
    );
    assert_eq!(in_library(&test), four_and("lang.pair"));
    test.apply(ToolsTarget::Library, &style("free", &[]));
    assert_eq!(in_library(&test), four_and("lang.pair"));
}

#[test]
fn row_11f_the_switch_only_takes_a_value_at_the_library() {
    let test = Tools::new();
    for value in [json!(null), json!("on"), json!(1)] {
        assert_eq!(set_loose(&test, value).unwrap_err().code, "input.invalid");
    }
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(test.story),
        key: LOOSE.into(),
        value: json!(true),
    };
    let error = cfg_scope_set(test.vault(), req, 9).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    let story = get_scope(test.vault(), ScopeTarget::Story(test.story));
    assert!(!story.settings.contains_key(LOOSE));
}
