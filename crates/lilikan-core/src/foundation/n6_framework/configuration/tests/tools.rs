//! Nghiệm thu P-C25: đổi từng công cụ, xem trước, áp và hoàn tác. Tên ca theo số ở Bảng ca.

use std::collections::BTreeSet;

use super::{
    kits::{apply as apply_kit, kit},
    *,
};
use crate::foundation::n2_library::{
    LibStoryCreateReq, create_story_fixture, ensure_library_scope,
};

const OFF: ModuleLevel = ModuleLevel::Off;
const BASIC: ModuleLevel = ModuleLevel::Basic;
const ADV: ModuleLevel = ModuleLevel::Adv;
const IDEA: &str = "m01_idea";
const WIKI: &str = "m02_wiki";
const REL: &str = "m03_rel";
const TIMELINE: &str = "m04_tl";
const PROP: &str = "m06_prop";
const FACTS: &str = "m07_moc";
const JOURNEY: &str = "m08_journey";
/// Mô-đun không cần mô-đun nào và không thuộc bộ Kết hợp.
const PUB: &str = "m09_pub";

/// Kho mới; Truyện nhận bộ Kết hợp lúc tạo.
struct Tools {
    directory: TempDir,
    vault: Option<Vault>,
    story: StoryId,
}

impl Tools {
    fn new() -> Self {
        let directory = TempDir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
        let vault = Vault::open(&directory.0).unwrap();
        vault
            .write(DbFile::Workspace, |tx| ensure_library_scope(tx, 1))
            .unwrap();
        let mut test = Self {
            directory,
            vault: Some(vault),
            story: STORY_ID,
        };
        test.story = test.new_story();
        test
    }

    fn vault(&self) -> &Vault {
        self.vault.as_ref().unwrap()
    }

    fn reopen(&mut self) {
        drop(self.vault.take());
        self.vault = Some(Vault::open(&self.directory.0).unwrap());
    }

    fn at(&self) -> ToolsTarget {
        ToolsTarget::Story(self.story)
    }

    fn new_story(&self) -> StoryId {
        let req = LibStoryCreateReq { op_id: OpId::new() };
        create_story_fixture(self.vault(), req, 2).unwrap().story_id
    }

    fn volume(&self, sort_key: &str) -> VolumeId {
        let id = VolumeId(Uuid::new_v4());
        self.sql(
            "INSERT INTO objects (object_id, kind, owner_part, owner_scope_id, created_utc_ms, updated_utc_ms)
             VALUES (?1, 'volume', 'n2', ?2, 1, 1)",
            rusqlite::params![id.to_bytes(), self.story.to_bytes()],
        );
        self.sql(
            "INSERT INTO volumes (volume_id, story_id, title, sort_key, created_utc_ms) VALUES (?1, ?2, ?3, ?3, 1)",
            rusqlite::params![id.to_bytes(), self.story.to_bytes(), sort_key],
        );
        id
    }

    fn archive(&self, volume: VolumeId) {
        let id = volume.to_bytes();
        self.sql(
            "INSERT INTO archive_ops (op_id, op_kind, root_object_id, requested_utc_ms, done_utc_ms)
             VALUES (?1, 'archive', ?1, 1, 1)",
            [id],
        );
        self.sql(
            "UPDATE objects SET lifecycle = 'archived', archive_op_id = ?1 WHERE object_id = ?1",
            [id],
        );
    }

    fn sql(&self, sql: &str, args: impl rusqlite::Params) {
        self.vault()
            .write(DbFile::Workspace, |tx| {
                tx.execute(sql, args)?;
                Ok(())
            })
            .unwrap();
    }

    fn count(&self, sql: &str) -> i64 {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                Ok(conn.query_row(sql, [], |row| row.get(0))?)
            })
            .unwrap()
    }

    fn send(
        &self,
        op_id: OpId,
        target: ToolsTarget,
        stamp: Option<String>,
        action: ToolsAction,
    ) -> Result<ChangeToolsRes, AppError> {
        let req = ChangeToolsReq {
            op_id,
            target,
            stamp,
            action,
        };
        change_tools(self.vault(), req, 9)
    }

    fn preview(&self, target: ToolsTarget, edit: &ToolsEdit) -> ChangeToolsRes {
        let action = ToolsAction::Preview { edit: edit.clone() };
        self.send(OpId::new(), target, None, action).unwrap()
    }

    /// Xem trước rồi áp đúng dấu vừa xem; hai kết quả phải giống nhau và khớp cấu hình đọc lại.
    fn apply(&self, target: ToolsTarget, edit: &ToolsEdit) -> (OpId, ChangeToolsRes) {
        let stored = self.stored();
        let seen = self.preview(target, edit);
        assert_eq!(self.stored(), stored, "preview wrote");
        let op_id = OpId::new();
        let action = ToolsAction::Apply { edit: edit.clone() };
        let done = self
            .send(op_id, target, Some(seen.stamp.clone()), action)
            .unwrap();
        assert_eq!((&seen.before, &seen.after), (&done.before, &done.after));
        assert_eq!(seen.volumes, done.volumes);
        let read = read_tools(self.vault(), target).unwrap();
        assert_eq!(read.stamp, done.stamp);
        assert_eq!(state_of(read.configuration), done.after);
        // Đúng một sự kiện khi có dòng đổi, không sự kiện nào khi không.
        let (rows, events) = self.stored();
        assert_eq!(events - stored.1, i64::from(rows != stored.0), "{edit:?}");
        (op_id, done)
    }

    fn undo(&self, target: ToolsTarget, op_id: OpId) -> Result<ChangeToolsRes, AppError> {
        self.send(OpId::new(), target, None, ToolsAction::Undo { op_id })
    }

    fn state(&self, target: ToolsTarget) -> ToolsState {
        state_of(read_tools(self.vault(), target).unwrap().configuration)
    }

    fn rows(&self) -> Rows {
        self.stored().0
    }

    fn events(&self) -> i64 {
        self.stored().1
    }

    /// Mọi dòng cấu hình của kho và số sự kiện, không gồm giờ, lịch sử bộ và bộ đếm mặc định.
    fn stored(&self) -> (Rows, i64) {
        self.vault()
            .read(DbFile::Workspace, |conn| {
                let mut all = Rows::new();
                for sql in [
                    "SELECT target_id, module_code, level, pinned FROM module_preferences ORDER BY 1, 2",
                    "SELECT target_id, feature_key, enabled, pinned FROM feature_overrides ORDER BY 1, 2",
                    "SELECT a.target_id, a.kit, '', '' FROM kit_applies a WHERE a.undone_utc_ms IS NULL
                       AND NOT EXISTS (SELECT 1 FROM kit_applies n
                           WHERE n.prev_apply_id = a.apply_id AND n.undone_utc_ms IS NULL) ORDER BY 1",
                ] {
                    let mut stmt = conn.prepare(sql)?;
                    let rows =
                        stmt.query_map([], |row| (0..4).map(|index| row.get(index)).collect())?;
                    all.extend(rows.collect::<rusqlite::Result<Rows>>()?);
                }
                let events = conn.query_row(
                    "SELECT count(*) FROM core_events WHERE event_kind = 'scope.level_changed'",
                    [],
                    |row| row.get(0),
                )?;
                Ok((all, events))
            })
            .unwrap()
    }

    fn defaults_version(&self) -> i64 {
        self.count(
            "SELECT coalesce((SELECT CAST(value AS INTEGER) FROM scope_settings
             WHERE setting_key = 'cfg.defaults_version'), 0)",
        )
    }
}

/// Mức suy từ kết quả `cfg_scope_get`, độc lập với phép tính của `change_tools`.
fn state_of(read: CfgScopeGetRes) -> ToolsState {
    let catalog = catalog::catalog().unwrap();
    let features: BTreeMap<String, bool> = read
        .features
        .iter()
        .filter(|(key, _)| catalog.contains_module(&catalog.features[*key].owner))
        .map(|(key, entry)| (key.clone(), entry.value))
        .collect();
    let level = |code: &String| {
        features
            .iter()
            .filter(|(key, on)| **on && catalog.features[*key].owner == *code)
            .map(|(key, _)| catalog.features[key].tier.minimum_level())
            .max()
            .unwrap_or(OFF)
    };
    ToolsState {
        modules: catalog
            .modules()
            .map(|code| (code.clone(), level(code)))
            .collect(),
        features,
        missing_dependencies: read.missing_dependencies,
    }
}

fn switch(module: &str, on: bool) -> ToolsEdit {
    ToolsEdit::Switch {
        module: module.into(),
        on,
    }
}

fn level(module: &str, level: ModuleLevel) -> ToolsEdit {
    ToolsEdit::Level {
        module: module.into(),
        level,
    }
}

fn reset(module: &str) -> ToolsEdit {
    ToolsEdit::Reset {
        module: module.into(),
    }
}

fn style(base: &str, packs: &[&str]) -> ToolsEdit {
    ToolsEdit::Kit {
        base: base.into(),
        packs: packs.iter().map(|pack| (*pack).to_owned()).collect(),
        keep_received: false,
        library_journey: false,
    }
}

/// Các mô-đun đang bật cùng mức.
fn on(state: &ToolsState) -> Vec<(&str, ModuleLevel)> {
    state
        .modules
        .iter()
        .filter(|(_, level)| **level != OFF)
        .map(|(code, level)| (code.as_str(), *level))
        .collect()
}

const MIX: [(&str, ModuleLevel); 4] = [(IDEA, ADV), (WIKI, BASIC), (REL, BASIC), (TIMELINE, BASIC)];

#[test]
fn case_1_switching_wiki_off_takes_relations_and_undo_restores_the_level() {
    let mut test = Tools::new();
    let at = test.at();
    assert_eq!(on(&test.state(at)), MIX);
    let (_, raised) = test.apply(at, &level(REL, ADV));
    assert_eq!(raised.after.modules[REL], ADV);
    test.reopen();
    let before = test.rows();
    let (op_id, done) = test.apply(at, &switch(WIKI, false));
    assert_eq!(done.before.modules[REL], ADV);
    assert_eq!(on(&done.after), [(IDEA, ADV), (TIMELINE, BASIC)]);
    assert_eq!(done.after.missing_dependencies[REL], [WIKI]);
    test.reopen();
    assert_eq!(test.state(at), done.after);
    let back = test.undo(at, op_id).unwrap();
    test.reopen();
    assert_eq!((back.before, &back.after), (done.after, &done.before));
    assert_eq!(test.state(at), done.before);
    assert_eq!(test.rows(), before);
}

#[test]
fn case_3_turning_relations_on_clears_the_authors_wiki_off_mark() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &switch(WIKI, false));
    let before = test.rows();
    let (op_id, done) = test.apply(at, &switch(REL, true));
    assert_eq!(on(&done.after), MIX);
    // Bỏ dấu tắt là đủ vì bộ đang áp đã bật Wiki, nên Wiki không có lựa chọn riêng.
    assert_eq!(
        read_tools(test.vault(), at).unwrap().own_modules,
        [REL.to_owned()]
    );
    let back = test.undo(at, op_id).unwrap();
    assert_eq!(on(&back.after), [(IDEA, ADV), (TIMELINE, BASIC)]);
    assert_eq!(test.rows(), before);
}

#[test]
fn case_4_basic_level_enables_the_basic_part_when_only_advanced_was_on() {
    let test = Tools::new();
    let at = test.at();
    let mut chosen = kit("free", &[]);
    for key in ["wiki.prof", "wiki.relx"] {
        chosen.manual.insert(key.into(), true);
    }
    apply_kit(test.vault(), ScopeTarget::Story(test.story), chosen);
    let before = test.state(at);
    assert_eq!(before.modules[REL], ADV);
    assert!(!before.features["wiki.rel"]);
    let (_, done) = test.apply(at, &level(REL, BASIC));
    assert_eq!(done.after.modules[REL], BASIC);
    assert!(done.after.features["wiki.rel"] && done.after.features["wiki.stat"]);
    assert!(!done.after.features["wiki.relx"]);
}

#[test]
fn case_5_basic_after_advanced_stays_basic_when_a_pack_adds_more() {
    let test = Tools::new();
    let at = test.at();
    let (_, up) = test.apply(at, &level(WIKI, ADV));
    assert_eq!(up.after.modules[WIKI], ADV);
    // P-F62 hàng 18: phần Cơ bản mà bộ không có cũng bật theo.
    assert!(up.after.features["wiki.canon"] && up.after.features["wiki.cite"]);
    let (_, down) = test.apply(at, &level(WIKI, BASIC));
    assert_eq!(down.after.modules[WIKI], BASIC);
    assert!(!down.after.features["wiki.canon"]);
    // Mức tác giả chọn giữ nguyên khi gói sau muốn thêm phần Nâng cao.
    let (_, pack) = test.apply(at, &style("mix", &["fanf"]));
    assert_eq!(pack.after.modules[WIKI], BASIC);
}

#[test]
fn case_6_dependents_return_unchanged_when_wiki_comes_back() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &level(REL, ADV));
    test.apply(at, &switch(PROP, true));
    test.apply(at, &switch(FACTS, true));
    let before = test.state(at);
    let (_, off) = test.apply(at, &switch(WIKI, false));
    for code in [WIKI, REL, PROP, FACTS] {
        assert_eq!(off.after.modules[code], OFF, "{code}");
    }
    let (_, back) = test.apply(at, &switch(WIKI, true));
    for code in [REL, PROP, FACTS] {
        assert_eq!(back.after.modules[code], before.modules[code], "{code}");
    }
    assert!(back.after.features["wiki.prof"] && back.after.features["wiki.cite"]);
    let relations = ["wiki.rel", "wiki.relx", "wiki.place", "wiki.stat"];
    for key in relations {
        assert_eq!(back.after.features[key], before.features[key], "{key}");
    }
}

#[test]
fn case_7_own_choice_survives_a_new_style_until_reset() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &switch(TIMELINE, false));
    let (_, plan) = test.apply(at, &style("plan", &[]));
    assert_eq!(plan.after.modules[TIMELINE], OFF);
    assert_eq!(plan.after.modules[FACTS], OFF);
    let (_, done) = test.apply(at, &reset(TIMELINE));
    assert_eq!(done.after.modules[TIMELINE], ADV);
    assert_eq!(done.after.modules[FACTS], BASIC);
    assert!(read_tools(test.vault(), at).unwrap().own_modules.is_empty());
}

#[test]
fn case_8_volume_change_stays_in_the_volume_and_reset_follows_the_story() {
    let test = Tools::new();
    let at = ToolsTarget::Volume(test.volume("a"));
    let story = test.state(test.at());
    let (_, done) = test.apply(at, &switch(WIKI, false));
    // Quan hệ chạy theo cả Truyện nên Quyển vẫn hiện mức của Truyện (P-F62 hàng 15).
    assert_eq!(
        on(&done.after),
        [(IDEA, ADV), (REL, BASIC), (TIMELINE, BASIC)]
    );
    assert!(done.volumes.is_empty());
    assert_eq!(test.state(test.at()), story);
    let (_, done) = test.apply(at, &reset(WIKI));
    assert_eq!(done.after, story);
    // Truyện tắt, Quyển bật riêng: chỉ Quyển ghi.
    test.apply(test.at(), &switch(WIKI, false));
    let (op_id, done) = test.apply(at, &switch(WIKI, true));
    assert_eq!(done.after.modules[WIKI], BASIC);
    assert_eq!(test.state(test.at()).modules[WIKI], OFF);
    test.undo(at, op_id).unwrap();
    assert_eq!(test.state(at).features, test.state(test.at()).features);
}

#[test]
fn case_9_story_change_reports_only_active_volumes_with_own_choices() {
    let test = Tools::new();
    let plain = test.volume("a");
    let second = test.volume("b");
    let archived = test.volume("c");
    for volume in [second, archived] {
        test.apply(ToolsTarget::Volume(volume), &level(TIMELINE, ADV));
    }
    test.archive(archived);
    let own = |test: &Tools| {
        let id = second.to_bytes().to_vec();
        let rows = test.rows();
        rows.into_iter()
            .filter(|row| row[0] == SqlValue::Blob(id.clone()))
            .collect::<Rows>()
    };
    let rows = own(&test);
    let (_, done) = test.apply(test.at(), &style("free", &[]));
    assert_eq!(done.volumes.len(), 1);
    let volume = &done.volumes[0];
    assert_eq!(volume.volume_id, second);
    assert_ne!(volume.volume_id, plain);
    assert_eq!(volume.before.modules[WIKI], BASIC);
    assert_eq!(on(&volume.after), [(IDEA, ADV), (TIMELINE, ADV)]);
    assert_eq!(
        volume.after,
        test.state(ToolsTarget::Volume(second)),
        "reported volume differs from the stored one"
    );
    assert_eq!(own(&test), rows);
}

#[test]
fn case_10_library_change_reaches_only_later_stories_and_counts_once() {
    let test = Tools::new();
    let library = ToolsTarget::Library;
    let first = test.state(test.at());
    let start = test.defaults_version();
    // Tắt Wiki kéo ba mô-đun, vẫn một lượt và một lần tăng.
    let (op_id, done) = test.apply(library, &switch(WIKI, false));
    assert_eq!(on(&done.after), [(IDEA, ADV), (TIMELINE, BASIC)]);
    assert_eq!(test.defaults_version(), start + 1);
    let second = ToolsTarget::Story(test.new_story());
    assert_eq!(test.state(second).modules[WIKI], OFF);
    assert_eq!(test.state(test.at()), first);
    test.undo(library, op_id).unwrap();
    assert_eq!(test.defaults_version(), start + 2);
    assert_eq!(on(&test.state(library)), MIX);
    // Không dòng nào khác đi thì không ghi, không tăng.
    let events = test.events();
    for edit in [switch(WIKI, true), level(WIKI, BASIC), reset(WIKI)] {
        test.apply(library, &edit);
    }
    assert_eq!(test.events(), events);
    assert_eq!(test.defaults_version(), start + 2);
}

#[test]
fn case_11_undo_is_blocked_only_by_a_later_change_of_the_same_row() {
    let test = Tools::new();
    let at = test.at();
    let (first, _) = test.apply(at, &switch(PUB, true));
    let (other, _) = test.apply(at, &switch(IDEA, false));
    // Đổi rồi đổi lại: giá trị giống lượt đầu nhưng dòng đã bị chạm.
    test.apply(at, &switch(PUB, false));
    test.apply(at, &switch(PUB, true));
    let before = (test.rows(), test.events());
    assert_eq!(test.undo(at, first).unwrap_err().code, "conflict.state");
    assert_eq!((test.rows(), test.events()), before);
    test.undo(at, other).unwrap();
    assert_eq!(test.state(at).modules[IDEA], ADV);
}

#[test]
fn case_11_a_later_change_that_was_undone_no_longer_blocks() {
    let test = Tools::new();
    let at = test.at();
    let (first, before) = test.apply(at, &switch(PUB, true));
    let (second, _) = test.apply(at, &switch(PUB, false));
    test.undo(at, second).unwrap();
    assert_eq!(test.undo(at, first).unwrap().after, before.before);
}

#[test]
fn case_11_older_commands_in_between_count_as_touching() {
    let test = Tools::new();
    let at = test.at();
    let story = ScopeTarget::Story(test.story);
    let (publishing, _) = test.apply(at, &switch(PUB, true));
    let (idea, _) = test.apply(at, &switch(IDEA, false));
    // Lệnh đặt một mô-đun chỉ nêu mã mô-đun trong sự kiện.
    write_module(test.vault(), story, PUB, BASIC);
    assert_eq!(
        test.undo(at, publishing).unwrap_err().code,
        "conflict.state"
    );
    test.undo(at, idea).unwrap();
    // Lệnh áp bộ cũ không nêu dòng nào: coi như chạm mọi dòng của đích.
    let (idea, _) = test.apply(at, &switch(IDEA, false));
    let applied = apply_kit(test.vault(), story, kit("mix", &[]));
    assert_eq!(test.undo(at, idea).unwrap_err().code, "conflict.state");
    test.undo(at, applied).unwrap();
}

#[test]
fn case_12_old_stamp_is_refused_and_a_resent_change_returns_the_old_result() {
    let test = Tools::new();
    let at = test.at();
    let seen = test.preview(at, &switch(PUB, true)).stamp;
    let (op_id, done) = test.apply(at, &switch(WIKI, false));
    let before = (test.rows(), test.events());
    let edit = switch(PUB, true);
    let action = ToolsAction::Apply { edit };
    let stale = test.send(OpId::new(), at, Some(seen.clone()), action.clone());
    assert_eq!(stale.unwrap_err().code, "conflict.stale");
    let missing = test.send(OpId::new(), at, None, action);
    assert_eq!(missing.unwrap_err().code, "input.invalid");
    let resent = ToolsAction::Apply {
        edit: switch(WIKI, false),
    };
    let again = test
        .send(op_id, at, Some(seen.clone()), resent.clone())
        .unwrap();
    assert_eq!(again, done);
    assert_eq!((test.rows(), test.events()), before);
    // Cùng mã cho đích khác không phải là gửi lại.
    let other = test.send(op_id, ToolsTarget::Library, Some(seen), resent);
    assert_eq!(other.unwrap_err().code, "conflict.state");
}

#[test]
fn case_13_read_returns_the_applied_style_and_own_modules() {
    let test = Tools::new();
    let at = test.at();
    let read = read_tools(test.vault(), at).unwrap();
    assert_eq!(read.kit, None);
    assert!(read.own_modules.is_empty());
    let (op_id, _) = test.apply(at, &style("plan", &["pov"]));
    test.apply(at, &level(TIMELINE, BASIC));
    test.apply(at, &switch(WIKI, false));
    let read = read_tools(test.vault(), at).unwrap();
    let expected = AppliedKit {
        apply_id: op_id,
        base: "plan".into(),
        packs: vec!["pov".into()],
        features: Some(
            [
                "ed.multi",
                "idea.quick",
                "idea.review",
                "search.scene",
                "tl.cal",
                "tl.lin",
                "tl.multi",
                "tl.world",
                "wiki.prof",
                "wiki.rel",
                "wiki.relx",
                "wiki.stat",
                "wiki.time",
            ]
            .map(str::to_owned)
            .into(),
        ),
    };
    assert_eq!(read.kit, Some(expected));
    assert_eq!(read.own_modules, [WIKI, TIMELINE]);
    assert_eq!(
        read.configuration,
        get_scope(test.vault(), ScopeTarget::Story(test.story))
    );
    let library = read_tools(test.vault(), ToolsTarget::Library).unwrap();
    assert_eq!(library.kit, None);
}

#[test]
fn case_14_and_18_invalid_edits_never_write() {
    let test = Tools::new();
    let volume = ToolsTarget::Volume(test.volume("a"));
    let before = (test.rows(), test.events());
    for (target, edit) in [
        (test.at(), switch("m99_unknown", true)),
        (test.at(), switch("n3", false)),
        (test.at(), reset("n2")),
        (test.at(), level(PROP, ADV)),
        (test.at(), level(JOURNEY, ADV)),
        (test.at(), level(WIKI, OFF)),
        (test.at(), style("unknown", &[])),
        (test.at(), style("mix", &["mys", "mys"])),
        (volume, style("mix", &[])),
        // P-F62 hàng 9, 9b: công cụ theo cả Truyện, và Hành trình viết theo cả Thư viện.
        (volume, switch(REL, false)),
        (volume, level("m05_cal", ADV)),
        (volume, reset(PROP)),
        (volume, switch(FACTS, true)),
        (volume, switch(JOURNEY, true)),
        (test.at(), switch(JOURNEY, true)),
    ] {
        let stamp = read_tools(test.vault(), target).unwrap().stamp;
        for action in [
            ToolsAction::Preview { edit: edit.clone() },
            ToolsAction::Apply { edit: edit.clone() },
        ] {
            let error = test
                .send(OpId::new(), target, Some(stamp.clone()), action)
                .unwrap_err();
            assert_eq!(error.code, "input.invalid", "{edit:?}");
        }
    }
    assert_eq!((test.rows(), test.events()), before);
}

#[test]
fn case_15_free_style_replaces_what_the_story_received() {
    let mut test = Tools::new();
    let at = test.at();
    let settings = read_tools(test.vault(), at).unwrap().configuration.settings;
    let (op_id, done) = test.apply(at, &style("free", &[]));
    assert_eq!(on(&done.after), [(IDEA, ADV)]);
    test.reopen();
    let read = read_tools(test.vault(), at).unwrap().configuration;
    assert_eq!(read.settings, settings);
    assert!(
        read.rules
            .values()
            .all(|rule| rule.value.level == RuleLevel::Off)
    );
    test.undo(at, op_id).unwrap();
    assert_eq!(on(&test.state(at)), MIX);
}

#[test]
fn case_15_a_story_without_a_snapshot_drops_library_features_too() {
    let test = Tools::new();
    test.sql("DELETE FROM story_received_defaults", []);
    let at = test.at();
    test.apply(ToolsTarget::Library, &style("mix", &[]));
    assert_eq!(on(&test.state(at)), MIX);
    let (_, done) = test.apply(at, &style("free", &[]));
    assert_eq!(on(&done.after), [(IDEA, ADV)]);
}

#[test]
fn case_16_and_19_style_change_backs_up_the_root_and_later_edit_blocks_undo() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &level(REL, ADV));
    let (kit_op, done) = test.apply(at, &style("free", &[]));
    assert_eq!(on(&done.after), [(IDEA, ADV), (WIKI, BASIC), (REL, ADV)]);
    assert!(done.after.features["wiki.prof"]);
    assert!(done.after.missing_dependencies.is_empty());
    let (off, _) = test.apply(at, &switch(WIKI, false));
    let before = test.rows();
    assert_eq!(test.undo(at, kit_op).unwrap_err().code, "conflict.state");
    assert_eq!(test.rows(), before);
    test.undo(at, off).unwrap();
    assert_eq!(test.undo(at, kit_op).unwrap().after, done.before);
}

#[test]
fn case_17_undo_never_leaves_a_module_without_its_root() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &style("free", &[]));
    let (relations, _) = test.apply(at, &switch(REL, true));
    let (propositions, _) = test.apply(at, &switch(PROP, true));
    let before = (test.rows(), test.events());
    assert_eq!(test.undo(at, relations).unwrap_err().code, "conflict.state");
    assert_eq!((test.rows(), test.events()), before);
    test.undo(at, propositions).unwrap();
    assert_eq!(on(&test.undo(at, relations).unwrap().after), [(IDEA, ADV)]);
}

#[test]
fn case_19_reset_drops_the_manual_part_of_the_kit_and_undo_returns_it() {
    let test = Tools::new();
    let at = test.at();
    let mut chosen = kit("mix", &[]);
    chosen.manual.insert("wiki.relx".into(), true);
    chosen.manual.insert("idea.review".into(), true);
    apply_kit(test.vault(), ScopeTarget::Story(test.story), chosen);
    assert_eq!(test.state(at).modules[REL], ADV);
    assert_eq!(
        read_tools(test.vault(), at).unwrap().own_modules,
        [IDEA, REL]
    );
    let before = test.rows();
    let (op_id, done) = test.apply(at, &reset(REL));
    assert_eq!(done.after.modules[REL], BASIC);
    assert_eq!(done.after.modules[IDEA], ADV);
    assert_eq!(read_tools(test.vault(), at).unwrap().own_modules, [IDEA]);
    assert_eq!(test.count("SELECT count(*) FROM kit_applies"), 2);
    test.undo(at, op_id).unwrap();
    assert_eq!(test.rows(), before);
}

#[test]
fn case_20_library_change_only_ages_the_stamp_of_a_story_that_reads_it() {
    let test = Tools::new();
    let at = test.at();
    let apply = ToolsAction::Apply {
        edit: switch(PUB, true),
    };
    let seen = test.preview(at, &switch(PUB, true)).stamp;
    test.apply(ToolsTarget::Library, &style("free", &[]));
    test.send(OpId::new(), at, Some(seen), apply.clone())
        .unwrap();

    let old = ToolsTarget::Story(test.new_story());
    test.sql("DELETE FROM story_received_defaults", []);
    let seen = test.preview(old, &switch(PUB, true)).stamp;
    test.apply(ToolsTarget::Library, &style("plan", &[]));
    let stale = test.send(OpId::new(), old, Some(seen), apply);
    assert_eq!(stale.unwrap_err().code, "conflict.stale");
}

#[test]
fn case_21_repeated_undo_succeeds_without_writing() {
    let test = Tools::new();
    let at = test.at();
    for edit in [switch(WIKI, false), style("free", &[])] {
        let (op_id, _) = test.apply(at, &edit);
        let undo = OpId::new();
        let action = ToolsAction::Undo { op_id };
        let first = test.send(undo, at, None, action.clone()).unwrap();
        // Lượt sau chạm cùng dòng: gửi lại vẫn thành công vì lượt cũ đã hoàn tác xong.
        let (later, _) = test.apply(at, &edit);
        let before = (test.rows(), test.events());
        test.send(undo, at, None, action).unwrap();
        test.undo(at, op_id).unwrap();
        assert_eq!((test.rows(), test.events()), before);
        assert_eq!(test.undo(at, later).unwrap().after, first.after);
    }
    let unknown = test.undo(at, OpId::new()).unwrap_err();
    assert_eq!(unknown.code, "notfound.object");
}

#[test]
fn undo_after_the_event_was_pruned_is_not_found() {
    let test = Tools::new();
    let at = test.at();
    for edit in [switch(WIKI, false), style("free", &[])] {
        let (op_id, done) = test.apply(at, &edit);
        test.sql("DELETE FROM core_events", []);
        assert_eq!(test.undo(at, op_id).unwrap_err().code, "notfound.object");
        assert_eq!(test.state(at), done.after);
    }
}

#[test]
fn undo_of_another_scope_or_of_an_undo_is_refused() {
    let test = Tools::new();
    let at = test.at();
    for edit in [switch(WIKI, false), style("free", &[])] {
        let (op_id, _) = test.apply(at, &edit);
        let other = test.undo(ToolsTarget::Library, op_id).unwrap_err();
        assert_eq!(other.code, "conflict.state");
        let undo = OpId::new();
        test.send(undo, at, None, ToolsAction::Undo { op_id })
            .unwrap();
        assert_eq!(test.undo(at, undo).unwrap_err().code, "conflict.state");
    }
}

#[test]
fn case_22_story_turns_on_what_the_library_turned_off() {
    let test = Tools::new();
    test.apply(ToolsTarget::Library, &switch(WIKI, false));
    let story = ToolsTarget::Story(test.new_story());
    let other = ToolsTarget::Story(test.new_story());
    let library = test.state(ToolsTarget::Library);
    let untouched = test.state(other);
    assert_eq!(test.state(story).modules[WIKI], OFF);
    let (_, done) = test.apply(story, &switch(REL, true));
    assert_eq!(done.after.modules[REL], BASIC);
    assert_eq!(done.after.modules[WIKI], BASIC);
    assert!(done.after.features["wiki.prof"]);
    assert_eq!(test.state(ToolsTarget::Library), library);
    assert_eq!(test.state(other), untouched);
}

#[test]
fn undo_may_return_to_a_root_that_was_already_missing() {
    let test = Tools::new();
    let at = test.at();
    test.apply(at, &style("free", &[]));
    // Lệnh cũ ghim được một tính năng mà không bật mô-đun gốc.
    let change = ModuleChange::Feature {
        feature_key: "wiki.rel".into(),
        enabled: true.into(),
    };
    let req = CfgModuleSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(test.story),
        change,
    };
    cfg_module_set(test.vault(), req, 9).unwrap();
    let before = test.rows();
    let (op_id, done) = test.apply(at, &switch(PUB, true));
    assert_eq!(done.before.missing_dependencies[REL], [WIKI]);
    assert_eq!(done.after.modules[WIKI], BASIC);
    test.undo(at, op_id).unwrap();
    assert_eq!(test.rows(), before);
}

/// Truyện từ thời chưa có bản chụp mặc định: đọc thẳng Thư viện, nên mô-đun gốc có thể mất vì phạm vi trên đổi.
/// Từ P-F62 Quyển không còn mô-đun nào cần mô-đun khác, nên ca của P-C40 dựng ở đây.
fn following_the_library(test: &Tools) -> ToolsTarget {
    test.sql("DELETE FROM story_received_defaults", []);
    test.at()
}

// Nghiệm thu P-C40 phần 2 ca 1: Truyện thiếu Wiki vì Thư viện đổi sau lượt này, không phải vì hoàn tác.
#[test]
fn undo_ignores_a_root_that_the_library_removed_later() {
    let test = Tools::new();
    let at = following_the_library(&test);
    test.apply(ToolsTarget::Library, &style("mix", &[]));
    test.apply(at, &switch(REL, false));
    test.apply(at, &switch(REL, true));
    let before = test.rows();
    let (op_id, _) = test.apply(at, &switch(PUB, true));
    test.apply(ToolsTarget::Library, &style("free", &[]));
    // Dòng của Truyện, và dòng của Thư viện.
    let split = |rows: Rows| -> (Rows, Rows) {
        rows.into_iter()
            .partition(|row| row[0] == SqlValue::Blob(test.story.to_bytes().to_vec()))
    };
    let (_, library_rows) = split(test.rows());
    let back = test.undo(at, op_id).unwrap();
    assert_eq!(back.after.modules[PUB], OFF);
    assert_eq!(back.after.modules[REL], BASIC);
    assert_eq!(back.after.missing_dependencies[REL], [WIKI]);
    // Chỉ dòng của Tiến độ đổi: Truyện về đúng các dòng trước lượt, Thư viện giữ nguyên.
    assert_eq!(split(test.rows()), (split(before).0, library_rows));
}

// Nghiệm thu P-C40 phần 2 ca 1, 2: một công cụ thiếu hai mô-đun gốc từ hai nguồn, nên phải xét từng cặp.
#[test]
fn undo_checks_each_missing_root_on_its_own() {
    let test = Tools::new();
    let at = following_the_library(&test);
    let library = ToolsTarget::Library;
    test.apply(library, &style("free", &[]));
    test.apply(library, &switch(TIMELINE, true));
    // Lệnh cũ ghim Dữ kiện mà không bật Wiki: thiếu Wiki từ trước lượt.
    let req = CfgModuleSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(test.story),
        change: ModuleChange::Feature {
            feature_key: "moc.know".into(),
            enabled: true.into(),
        },
    };
    cfg_module_set(test.vault(), req, 9).unwrap();
    let (op_id, done) = test.apply(at, &switch(PUB, true));
    assert_eq!(done.before.missing_dependencies[FACTS], [WIKI]);
    assert!(done.after.missing_dependencies.is_empty());
    // Timeline mất ở Thư viện sau lượt đó.
    test.apply(library, &reset(TIMELINE));
    let back = test.undo(at, op_id).unwrap();
    assert_eq!(
        back.after.missing_dependencies[FACTS],
        [WIKI.to_owned(), TIMELINE.to_owned()]
    );
    assert_eq!(back.after.modules[PUB], OFF);
}

// Nghiệm thu P-C40 phần 2 ca 2: hồi quy, xanh trên mã cũ. Chỗ thiếu sẵn không mở đường cho chỗ thiếu mới.
#[test]
fn undo_that_adds_a_missing_root_is_still_refused() {
    let test = Tools::new();
    let at = following_the_library(&test);
    test.apply(ToolsTarget::Library, &style("free", &[]));
    let (relations, _) = test.apply(at, &switch(REL, true));
    test.apply(at, &switch(PROP, true));
    let before = (test.rows(), test.events());
    assert_eq!(test.undo(at, relations).unwrap_err().code, "conflict.state");
    assert_eq!((test.rows(), test.events()), before);
}

/// Bộ có mục tự chỉnh `wiki.relx`, rồi đặt lại Quan hệ: lượt chỉ đổi phần tự chỉnh của bộ.
fn reset_manual_relations(test: &Tools) -> OpId {
    let mut chosen = kit("mix", &[]);
    chosen.manual.insert("wiki.relx".into(), true);
    apply_kit(test.vault(), ScopeTarget::Story(test.story), chosen);
    test.apply(test.at(), &reset(REL)).0
}

// Nghiệm thu P-C40 phần 2 ca 3, 4: khóa tự chỉnh trong bộ cũng là dòng đã chạm.
#[test]
fn undo_of_a_reset_yields_to_a_later_level_of_the_same_module() {
    let test = Tools::new();
    let at = test.at();
    let story = ScopeTarget::Story(test.story);
    let undone = reset_manual_relations(&test);
    // Ca 4: hồi quy, xanh trên mã cũ. Đặt mô-đun khác thì hoàn tác được.
    write_module(test.vault(), story, IDEA, ADV);
    test.undo(at, undone).unwrap();
    assert_eq!(test.state(at).modules[REL], ADV);

    let (again, _) = test.apply(at, &reset(REL));
    write_module(test.vault(), story, REL, BASIC);
    let before = (test.rows(), test.events());
    assert_eq!(test.undo(at, again).unwrap_err().code, "conflict.state");
    assert_eq!((test.rows(), test.events()), before);
    assert_eq!(test.state(at).modules[REL], BASIC);
}

// Nghiệm thu P-C40 phần 2 ca 3, 4 với lượt đổi công cụ thay cho lệnh đặt mức cũ.
#[test]
fn undo_of_a_reset_yields_to_a_later_tool_change_of_the_same_module() {
    let test = Tools::new();
    let at = test.at();
    let undone = reset_manual_relations(&test);
    test.apply(at, &switch(PUB, true));
    let (raised, _) = test.apply(at, &level(REL, ADV));
    let before = (test.rows(), test.events());
    assert_eq!(test.undo(at, undone).unwrap_err().code, "conflict.state");
    assert_eq!((test.rows(), test.events()), before);
    // Lượt chạm đã hoàn tác thì không còn chặn; lượt ở mô-đun khác không chặn.
    test.undo(at, raised).unwrap();
    let op_id = OpId::new();
    let action = ToolsAction::Undo { op_id: undone };
    let back = test.send(op_id, at, None, action.clone()).unwrap();
    assert!(back.after.features["wiki.relx"]);
    // Ca 5: hồi quy, xanh trên mã cũ. Gửi lại lượt hoàn tác không ghi thêm.
    let after = (test.rows(), test.events());
    assert_eq!(test.send(op_id, at, None, action).unwrap(), back);
    test.undo(at, undone).unwrap();
    assert_eq!((test.rows(), test.events()), after);
}

#[test]
fn a_story_with_one_hundred_volumes_is_answered_quickly() {
    let test = Tools::new();
    for index in 0..100 {
        let volume = ToolsTarget::Volume(test.volume(&format!("{index:03}")));
        let stamp = read_tools(test.vault(), volume).unwrap().stamp;
        let action = ToolsAction::Apply {
            edit: level(TIMELINE, ADV),
        };
        test.send(OpId::new(), volume, Some(stamp), action).unwrap();
    }
    let done = test.preview(test.at(), &switch(WIKI, false));
    assert_eq!(done.volumes.len(), 100);
    assert!(
        done.volumes
            .iter()
            .all(|volume| on(&volume.after) == [(IDEA, ADV), (TIMELINE, ADV)])
    );
}

/// Bộ sinh số cố định để chuỗi lặp lại được.
struct Pick(u32);

impl Pick {
    fn of(&mut self, len: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as usize % len
    }
}

#[test]
fn random_chains_undo_back_to_the_start() {
    // Nghiệm thu P-C25: 200 chuỗi. `apply` so xem trước với kết quả áp và với cấu hình đọc lại.
    let catalog = catalog::catalog().unwrap();
    let modules: Vec<&String> = catalog.modules().collect();
    let bases: Vec<&String> = catalog.kit_bases.keys().collect();
    let packs: Vec<&String> = catalog.kit_packs.keys().collect();
    let has_advanced: BTreeSet<&String> = catalog
        .features
        .values()
        .filter(|feature| feature.tier == catalog::FeatureTier::Adv)
        .map(|feature| &feature.owner)
        .collect();
    let test = Tools::new();
    let targets = [
        ToolsTarget::Library,
        test.at(),
        ToolsTarget::Volume(test.volume("a")),
        ToolsTarget::Volume(test.volume("b")),
    ];
    // Lượt đổi mặc định đầu tiên ghim Hành trình viết và dòng đó ở lại sau hoàn tác (P-F62 hàng 11d).
    let (first, _) = test.apply(ToolsTarget::Library, &switch(PUB, true));
    test.undo(ToolsTarget::Library, first).unwrap();
    let start = test.rows();
    let mut pick = Pick(11);
    let mut written = 0;
    for chain in 0..200 {
        let mut undo = Vec::new();
        for _ in 0..=pick.of(4) {
            let target = targets[pick.of(targets.len())];
            let module = modules[pick.of(modules.len())];
            if !catalog::Catalog::is_chosen_at(module, target.kind()) {
                continue;
            }
            let edit = match pick.of(6) {
                0 | 1 => switch(module, pick.of(2) == 0),
                2 if has_advanced.contains(module) => level(module, ADV),
                2 | 3 => level(module, BASIC),
                4 if !matches!(target, ToolsTarget::Volume(_)) => {
                    let pack = packs[pick.of(packs.len())];
                    let chosen = [pack.as_str()];
                    style(bases[pick.of(bases.len())], &chosen[..pick.of(2)])
                }
                _ => reset(module),
            };
            let (rows, events) = test.stored();
            let (op_id, done) = test.apply(target, &edit);
            // Mô-đun bật tại đích luôn có mô-đun gốc với ít nhất một tính năng.
            for (code, roots) in &catalog.dependencies {
                // Công cụ theo cả Truyện giữ mức của Truyện khi Quyển tắt mô-đun gốc (P-F62 hàng 15).
                if !catalog::Catalog::is_chosen_at(code, target.kind()) {
                    continue;
                }
                for root in roots {
                    assert!(
                        done.after.modules[code] == OFF || done.after.modules[root] != OFF,
                        "chain {chain}: {edit:?} left {code} without {root}"
                    );
                }
            }
            if test.events() != events {
                undo.push((target, op_id, rows, done.before));
            }
        }
        written += undo.len();
        for (target, op_id, rows, before) in undo.into_iter().rev() {
            let back = test
                .undo(target, op_id)
                .unwrap_or_else(|error| panic!("chain {chain}: {error:?}"));
            assert_eq!(back.after, before);
            assert_eq!(test.rows(), rows);
        }
        assert_eq!(test.rows(), start, "chain {chain}");
    }
    assert!(written > 200, "too few changes: {written}");
}

mod kit_contents;
mod library_tools;
