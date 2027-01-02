//! Nghiệm thu P-A67 ca 1–9, 11–14: hòa giải cấu hình theo lựa chọn của chủ.

use super::*;
use lilikan_core::{
    common::id::VolumeId,
    foundation::{
        n1_vault::package::PackageScope,
        n2_library::{
            ChapterListScope, LibChapterListReq, LibChapterUpdateReq, LibVolumeCreateReq,
            lib_chapter_list, lib_chapter_update, lib_volume_create,
        },
        n6_framework::configuration::{
            CfgScopeGetReq, CfgScopeSetReq, ScopeTarget, cfg_scope_get, cfg_scope_set,
        },
    },
};
use serde_json::Value;

fn receipt_of(fixture: &Fixture, imported: ImportResult) -> Value {
    assert_eq!(imported.status.phase, JobPhase::Done);
    let receipt = imported.status.receipt.unwrap();
    let job: Uuid = fixture.read(|db| {
        db.query_row(
            "SELECT job_id FROM import_receipts ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(
        fixture.vault.job_status(job).unwrap().receipt.as_ref(),
        Some(&receipt)
    );
    receipt
}

fn item_results(fixture: &Fixture) -> Vec<(String, String)> {
    fixture.read(|db| {
        let job: [u8; 16] = db.query_row(
            "SELECT job_id FROM import_receipts ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )?;
        let mut query = db.prepare(
            "SELECT item_key, result FROM op_item_results WHERE job_id = ?1 ORDER BY item_key",
        )?;
        query
            .query_map([job], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    })
}

fn result_for(fixture: &Fixture, prefix: &str) -> String {
    item_results(fixture)
        .into_iter()
        .find(|(key, _)| key.starts_with(prefix))
        .map(|(_, result)| result)
        .unwrap_or_else(|| panic!("Missing receipt item for prefix {prefix}"))
}

fn exec(fixture: &Fixture, sql: &str, params: impl rusqlite::Params) {
    fixture
        .vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(sql, params)?;
            Ok(())
        })
        .unwrap();
}

fn reopen(fixture: Fixture) -> Fixture {
    let Fixture { vault, root } = fixture;
    drop(vault);
    let vault = Vault::open(root.0.join("workspace")).unwrap();
    Fixture { vault, root }
}

fn story_context(fixture: &Fixture, story: Uuid) -> Uuid {
    fixture.read(|db| {
        db.query_row(
            "SELECT context_id FROM contexts WHERE scope_id = ?1 ORDER BY context_id LIMIT 1",
            [story.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

fn library_scope(fixture: &Fixture) -> Uuid {
    fixture.read(|db| {
        db.query_row(
            "SELECT scope_id FROM scopes WHERE scope_kind = 'library'",
            [],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

fn library_context(fixture: &Fixture) -> Uuid {
    fixture.read(|db| {
        db.query_row(
            "SELECT context_id FROM contexts WHERE context_kind = 'library'",
            [],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    })
}

fn add_volume(fixture: &Fixture, story: StoryId) -> Uuid {
    lib_volume_create(
        &fixture.vault,
        LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id: story,
        },
        1,
    )
    .unwrap()
    .volume_id
    .0
}

fn feature_enabled(fixture: &Fixture, target: Uuid, key: &str) -> Option<i64> {
    fixture.read(|db| {
        db.query_row(
            "SELECT enabled FROM feature_overrides WHERE target_id = ?1 AND feature_key = ?2",
            params![target.as_bytes(), key],
            |row| row.get(0),
        )
        .ok()
        .map(Some)
        .unwrap_or(None)
        .pipe(Ok)
    })
}

trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl<T> Pipe for T {}

fn active_kit_ids(fixture: &Fixture, target: Uuid) -> Vec<Uuid> {
    fixture.read(|db| {
        let mut query = db.prepare(
            "SELECT current.apply_id FROM kit_applies current
             WHERE current.target_id = ?1 AND current.undone_utc_ms IS NULL
               AND NOT EXISTS (
                   SELECT 1 FROM kit_applies next
                   WHERE next.prev_apply_id = current.apply_id AND next.undone_utc_ms IS NULL
               )
             ORDER BY current.apply_id",
        )?;
        query
            .query_map([target.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))?
            .collect()
    })
}

fn seed_all_seven(
    fixture: &Fixture,
    story: Uuid,
    context: Uuid,
    exception_id: Uuid,
    apply_id: Uuid,
) {
    exec(
        fixture,
        "INSERT OR REPLACE INTO story_received_defaults
         (story_id, setting_key, value, defaults_version, received_utc_ms)
         VALUES (?1, 'lang', '\"vi\"', 1, 10)",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "INSERT OR REPLACE INTO scope_settings
         (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'ui.locale', '{\"a\":1,\"z\":2}', 10)",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "INSERT OR REPLACE INTO module_preferences
         (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm04_tl', 'basic', 0, 10)",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "INSERT OR REPLACE INTO feature_overrides
         (target_id, feature_key, target_kind, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'm07.props', 'story', 0, 0, 10)",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "INSERT OR REPLACE INTO policy_rules
         (target_id, target_kind, rule_code, rule_version, level, updated_utc_ms)
         VALUES (?1, 'story', 'ed.repeat_words', 1, 'warn', 10)",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "INSERT OR REPLACE INTO policy_exceptions
         (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
          evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
         VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'story', 'stamp-pkg', 'reason-pkg', 10, NULL)",
        params![
            exception_id.as_bytes(),
            context.as_bytes(),
            story.as_bytes()
        ],
    );
    exec(
        fixture,
        "INSERT OR REPLACE INTO kit_applies
         (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'story', '{\"style\":\"pkg\",\"pack\":\"p1\"}', NULL, 10, NULL)",
        params![apply_id.as_bytes(), story.as_bytes()],
    );
}

fn mutate_all_seven_local(fixture: &Fixture, story: Uuid, exception_id: Uuid, apply_id: Uuid) {
    exec(
        fixture,
        "UPDATE story_received_defaults SET value = '\"en\"', defaults_version = 2, received_utc_ms = 20
         WHERE story_id = ?1 AND setting_key = 'lang'",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "UPDATE scope_settings SET value = '{\"a\":9,\"z\":8}', updated_utc_ms = 20
         WHERE target_id = ?1 AND setting_key = 'ui.locale'",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "UPDATE module_preferences SET level = 'adv', pinned = 1, updated_utc_ms = 20
         WHERE target_id = ?1 AND module_code = 'm04_tl'",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "UPDATE feature_overrides SET enabled = 1, pinned = 1, updated_utc_ms = 20
         WHERE target_id = ?1 AND feature_key = 'm07.props'",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "UPDATE policy_rules SET rule_version = 2, level = 'confirm', updated_utc_ms = 20
         WHERE target_id = ?1 AND rule_code = 'ed.repeat_words'",
        [story.as_bytes()],
    );
    exec(
        fixture,
        "UPDATE policy_exceptions SET rule_version = 2, evidence_stamp = 'stamp-loc', reason = 'reason-loc'
         WHERE exception_id = ?1",
        [exception_id.as_bytes()],
    );
    exec(
        fixture,
        "UPDATE kit_applies SET kit = '{\"style\":\"loc\",\"pack\":\"p2\"}'
         WHERE apply_id = ?1",
        [apply_id.as_bytes()],
    );
}

// Nghiệm thu P-A67 ca 1: Giữ và Lấy feature_override rồi mở lại kho đọc lại.
#[test]
fn c01_feature_override_keep_and_take_reopened() {
    let source = Fixture::new();
    let story = source.story();
    let codecs = CodecRegistry::default();
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm07.props', 0, 0, 10)",
        [story.0.as_bytes()],
    );
    let package = source.package(story, &codecs);

    let kept = Fixture::from_package(&package).unwrap();
    exec(
        &kept,
        "UPDATE feature_overrides SET enabled = 1, updated_utc_ms = 20
         WHERE target_id = ?1 AND feature_key = 'm07.props'",
        [story.0.as_bytes()],
    );
    let receipt = receipt_of(
        &kept,
        kept.import(&package, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(result_for(&kept, "feature_override:"), "keep_local");
    let kept = reopen(kept);
    assert_eq!(feature_enabled(&kept, story.0, "m07.props"), Some(1));

    let taken = Fixture::from_package(&package).unwrap();
    exec(
        &taken,
        "UPDATE feature_overrides SET enabled = 1, updated_utc_ms = 20
         WHERE target_id = ?1 AND feature_key = 'm07.props'",
        [story.0.as_bytes()],
    );
    let receipt = receipt_of(
        &taken,
        taken
            .import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(result_for(&taken, "feature_override:"), "take_incoming");
    let taken = reopen(taken);
    assert_eq!(feature_enabled(&taken, story.0, "m07.props"), Some(0));
}

// Nghiệm thu P-A67 ca 2 (hồi quy, xanh trên mã cũ): không chọn gì thì vẫn unresolved.
#[test]
fn c02_unselected_feature_override_stays_unresolved() {
    let source = Fixture::new();
    let story = source.story();
    let codecs = CodecRegistry::default();
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm07.props', 0, 0, 10)",
        [story.0.as_bytes()],
    );
    let package = source.package(story, &codecs);
    let target = Fixture::from_package(&package).unwrap();
    exec(
        &target,
        "UPDATE feature_overrides SET enabled = 1, updated_utc_ms = 20
         WHERE target_id = ?1 AND feature_key = 'm07.props'",
        [story.0.as_bytes()],
    );
    let receipt = receipt_of(
        &target,
        target.import(&package, &codecs, &[], false).unwrap(),
    );
    let unresolved = receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(unresolved.len(), 1);
    assert!(
        unresolved[0]["item_key"]
            .as_str()
            .unwrap()
            .starts_with("feature_override:")
    );
    assert_eq!(feature_enabled(&target, story.0, "m07.props"), Some(1));
}

// Nghiệm thu P-A67 ca 3 (kèm TL #6a): cả 7 loại theo chủ Truyện; ID riêng bị bỏ qua.
#[test]
fn c03_all_seven_config_kinds_keep_and_take_by_owner() {
    let source = Fixture::new();
    let story = source.story();
    let context = story_context(&source, story.0);
    let exception_id = Uuid::new_v4();
    let apply_id = Uuid::new_v4();
    seed_all_seven(&source, story.0, context, exception_id, apply_id);
    let codecs = CodecRegistry::default();
    let package = source.package(story, &codecs);

    // TL #6a: gửi TakeIncoming theo ID riêng của policy_exception và kit_apply không có tác dụng.
    let direct = Fixture::from_package(&package).unwrap();
    mutate_all_seven_local(&direct, story.0, exception_id, apply_id);
    let receipt = receipt_of(
        &direct,
        direct
            .import(
                &package,
                &codecs,
                &[(exception_id, "take_incoming"), (apply_id, "take_incoming")],
                false,
            )
            .unwrap(),
    );
    let unresolved = receipt["unresolved_items"].as_array().unwrap();
    assert!(
        unresolved.iter().any(|u| u["item_key"]
            .as_str()
            .unwrap()
            .starts_with("policy_exception:")),
        "{unresolved:?}"
    );
    assert!(
        unresolved
            .iter()
            .any(|u| u["item_key"].as_str().unwrap().starts_with("kit_apply:")),
        "{unresolved:?}"
    );

    let kept = Fixture::from_package(&package).unwrap();
    mutate_all_seven_local(&kept, story.0, exception_id, apply_id);
    let receipt = receipt_of(
        &kept,
        kept.import(&package, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    for prefix in [
        "story_received_default:{\"setting_key\":\"lang\"",
        "scope_setting:",
        "module_preference:",
        "feature_override:",
        "policy_rule:",
        "policy_exception:",
        "kit_apply:",
    ] {
        assert_eq!(result_for(&kept, prefix), "keep_local", "{prefix}");
    }
    let kept_level: String = kept.read(|db| {
        db.query_row(
            "SELECT level FROM module_preferences WHERE target_id = ?1",
            [story.0.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(kept_level, "adv");
    let kept_rule: (i64, String) = kept.read(|db| {
        db.query_row(
            "SELECT rule_version, level FROM policy_rules WHERE target_id = ?1",
            [story.0.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
    });
    assert_eq!(kept_rule, (2, "confirm".into()));
    let kept_exc: String = kept.read(|db| {
        db.query_row(
            "SELECT reason FROM policy_exceptions WHERE exception_id = ?1",
            [exception_id.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(kept_exc, "reason-loc");

    let taken = Fixture::from_package(&package).unwrap();
    mutate_all_seven_local(&taken, story.0, exception_id, apply_id);
    let receipt = receipt_of(
        &taken,
        taken
            .import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    for prefix in [
        "story_received_default:{\"setting_key\":\"lang\"",
        "scope_setting:",
        "module_preference:",
        "feature_override:",
        "policy_rule:",
        "policy_exception:",
        "kit_apply:",
    ] {
        assert_eq!(result_for(&taken, prefix), "take_incoming", "{prefix}");
    }
    let taken_default: (String, i64, i64) = taken.read(|db| {
        db.query_row(
            "SELECT value, defaults_version, received_utc_ms FROM story_received_defaults
             WHERE story_id = ?1 AND setting_key = 'lang'",
            [story.0.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
    });
    assert_eq!(taken_default.1, 1);
    assert_eq!(taken_default.2, 10);
    assert_eq!(
        serde_json::from_str::<Value>(&taken_default.0).unwrap(),
        json!("vi")
    );
    let taken_setting: (String, i64) = taken.read(|db| {
        db.query_row(
            "SELECT value, updated_utc_ms FROM scope_settings
             WHERE target_id = ?1 AND setting_key = 'ui.locale'",
            [story.0.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
    });
    assert_eq!(taken_setting.1, 10);
    assert_eq!(
        serde_json::from_str::<Value>(&taken_setting.0).unwrap(),
        json!({"a": 1, "z": 2})
    );
    let taken_mod: (String, i64, i64) = taken.read(|db| {
        db.query_row(
            "SELECT level, pinned, updated_utc_ms FROM module_preferences WHERE target_id = ?1",
            [story.0.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
    });
    assert_eq!(taken_mod, ("basic".into(), 0, 10));
    let taken_feat: (i64, i64, i64) = taken.read(|db| {
        db.query_row(
            "SELECT enabled, pinned, updated_utc_ms FROM feature_overrides WHERE target_id = ?1",
            [story.0.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
    });
    assert_eq!(taken_feat, (0, 0, 10));
    let taken_rule: (i64, String, i64) = taken.read(|db| {
        db.query_row(
            "SELECT rule_version, level, updated_utc_ms FROM policy_rules WHERE target_id = ?1",
            [story.0.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
    });
    assert_eq!(taken_rule, (1, "warn".into(), 10));
    let taken_exc: (i64, String, String) = taken.read(|db| {
        db.query_row(
            "SELECT rule_version, evidence_stamp, reason FROM policy_exceptions WHERE exception_id = ?1",
            [exception_id.as_bytes()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
    });
    assert_eq!(taken_exc, (1, "stamp-pkg".into(), "reason-pkg".into()));
    let taken_kit: String = taken.read(|db| {
        db.query_row(
            "SELECT kit FROM kit_applies WHERE apply_id = ?1",
            [apply_id.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(
        serde_json::from_str::<Value>(&taken_kit).unwrap(),
        json!({"style": "pkg", "pack": "p1"})
    );
}

// Nghiệm thu P-A67 ca 4 (kèm TL #6b): Quyển lùi về Truyện; Quyển đã xóa hẳn thì keep_local.
#[test]
fn c04_volume_decision_fallback_and_purged_volume() {
    let source = Fixture::new();
    let story = source.story();
    let vol = add_volume(&source, story);
    let codecs = CodecRegistry::default();
    for (target, kind) in [(story.0, "story"), (vol, "volume")] {
        exec(
            &source,
            "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
             VALUES (?1, ?2, 'm04_tl', 'adv', 0, 10)",
            params![target.as_bytes(), kind],
        );
    }
    let package = source.package(story, &codecs);

    // (a) Chỉ Lấy Truyện -> cả Truyện và Quyển 2 theo gói.
    let both = Fixture::from_package(&package).unwrap();
    exec(
        &both,
        "UPDATE module_preferences SET level = 'basic', updated_utc_ms = 20",
        [],
    );
    let receipt = receipt_of(
        &both,
        both.import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    for target in [story.0, vol] {
        let level: String = both.read(|db| {
            db.query_row(
                "SELECT level FROM module_preferences WHERE target_id = ?1",
                [target.as_bytes()],
                |r| r.get(0),
            )
        });
        assert_eq!(level, "adv");
    }

    // (b) Giữ Quyển 2 + Lấy Truyện -> Quyển 2 theo máy, Truyện theo gói.
    let split = Fixture::from_package(&package).unwrap();
    exec(
        &split,
        "UPDATE module_preferences SET level = 'basic', updated_utc_ms = 20",
        [],
    );
    let receipt = receipt_of(
        &split,
        split
            .import(
                &package,
                &codecs,
                &[(vol, "keep_local"), (story.0, "take_incoming")],
                false,
            )
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    let story_level: String = split.read(|db| {
        db.query_row(
            "SELECT level FROM module_preferences WHERE target_id = ?1",
            [story.0.as_bytes()],
            |r| r.get(0),
        )
    });
    let vol_level: String = split.read(|db| {
        db.query_row(
            "SELECT level FROM module_preferences WHERE target_id = ?1",
            [vol.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(story_level, "adv");
    assert_eq!(vol_level, "basic");

    // TL #6b: Quyển 2 đã xóa hẳn ở máy (purged_stub) -> cấu hình của nó là keep_local, không lùi về Truyện.
    let purged = Fixture::from_package(&package).unwrap();
    exec(
        &purged,
        "DELETE FROM module_preferences WHERE target_id = ?1",
        [vol.as_bytes()],
    );
    exec(
        &purged,
        "DELETE FROM volumes WHERE volume_id = ?1",
        [vol.as_bytes()],
    );
    exec(
        &purged,
        "UPDATE objects SET lifecycle = 'purged_stub' WHERE object_id = ?1",
        [vol.as_bytes()],
    );
    let receipt = receipt_of(
        &purged,
        purged
            .import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    let vol_key =
        format!("module_preference:{{\"module_code\":\"m04_tl\",\"target_id\":\"{vol}\"}}");
    assert_eq!(result_for(&purged, &vol_key), "keep_local");
    assert_eq!(
        purged.number(&format!(
            "SELECT count(*) FROM module_preferences WHERE target_id = X'{}'",
            vol.simple()
        )),
        0
    );
}

// Nghiệm thu P-A67 ca 5 (hồi quy, xanh trên mã cũ): Lấy không xóa dòng chỉ có ở máy.
#[test]
fn c05_take_incoming_keeps_local_only_and_adds_package_only() {
    let source = Fixture::new();
    let story = source.story();
    let codecs = CodecRegistry::default();
    exec(
        &source,
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'only_pkg', '1', 10)",
        [story.0.as_bytes()],
    );
    let package = source.package(story, &codecs);
    let target = Fixture::from_package(&package).unwrap();
    exec(
        &target,
        "DELETE FROM scope_settings WHERE target_id = ?1 AND setting_key = 'only_pkg'",
        [story.0.as_bytes()],
    );
    exec(
        &target,
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'only_local', '2', 20)",
        [story.0.as_bytes()],
    );
    let receipt = receipt_of(
        &target,
        target
            .import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    let mut keys: Vec<String> = target.read(|db| {
        let mut q = db.prepare(
            "SELECT setting_key FROM scope_settings WHERE target_id = ?1 ORDER BY setting_key",
        )?;
        q.query_map([story.0.as_bytes()], |r| r.get(0))?.collect()
    });
    keys.sort();
    assert_eq!(keys, vec!["only_local", "only_pkg"]);
}

// Nghiệm thu P-A67 ca 6: chỉ khác giờ sửa thì coi là giống, giữ nguyên giờ sửa máy.
#[test]
fn c06_timestamp_only_difference_is_reused() {
    let source = Fixture::new();
    let story = source.story();
    let codecs = CodecRegistry::default();
    exec(
        &source,
        "INSERT OR REPLACE INTO story_received_defaults (story_id, setting_key, value, defaults_version, received_utc_ms)
         VALUES (?1, 'lang', '\"vi\"', 1, 8)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'ui.locale', '{\"a\":1}', 8)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm04_tl', 'basic', 0, 8)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm07.props', 0, 0, 8)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO policy_rules (target_id, target_kind, rule_code, rule_version, level, updated_utc_ms)
         VALUES (?1, 'story', 'ed.repeat_words', 1, 'warn', 8)",
        [story.0.as_bytes()],
    );
    let package = source.package(story, &codecs);
    let target = Fixture::from_package(&package).unwrap();
    for sql in [
        "UPDATE story_received_defaults SET received_utc_ms = 9",
        "UPDATE scope_settings SET updated_utc_ms = 9",
        "UPDATE module_preferences SET updated_utc_ms = 9",
        "UPDATE feature_overrides SET updated_utc_ms = 9",
        "UPDATE policy_rules SET updated_utc_ms = 9",
    ] {
        exec(&target, sql, []);
    }
    let receipt = receipt_of(
        &target,
        target.import(&package, &codecs, &[], false).unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    for prefix in [
        "story_received_default:{\"setting_key\":\"lang\"",
        "scope_setting:",
        "module_preference:",
        "feature_override:",
        "policy_rule:",
    ] {
        assert_eq!(result_for(&target, prefix), "reuse", "{prefix}");
    }
    assert_eq!(
        target.number(
            "SELECT received_utc_ms FROM story_received_defaults WHERE setting_key = 'lang'"
        ),
        9
    );
    assert_eq!(
        target.number("SELECT updated_utc_ms FROM feature_overrides"),
        9
    );
}

// Nghiệm thu P-A67 ca 7 (hồi quy): gói Toàn Thư viện gửi Lấy cho ID Thư viện vẫn không đổi cấu hình Thư viện.
#[test]
fn c07_full_library_config_ignores_take_incoming_for_library() {
    let source = Fixture::new();
    let _story = source.story();
    let lib = library_scope(&source);
    let lib_ctx = library_context(&source);
    let lib_exc = Uuid::new_v4();
    let lib_kit = Uuid::new_v4();
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'library', 'm07.props', 0, 0, 10)",
        [lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO policy_exceptions
         (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
          evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
         VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'library', 'stamp-pkg', 'pkg', 10, NULL)",
        params![lib_exc.as_bytes(), lib_ctx.as_bytes(), lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO kit_applies
         (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'library', '{\"style\":\"pkg\"}', NULL, 10, NULL)",
        params![lib_kit.as_bytes(), lib.as_bytes()],
    );
    let codecs = CodecRegistry::default();
    let package = source.capture_scope(PackageScope::Library, &codecs);
    exec(
        &source,
        "UPDATE feature_overrides SET enabled = 1, updated_utc_ms = 20 WHERE target_id = ?1",
        [lib.as_bytes()],
    );
    exec(
        &source,
        "UPDATE policy_exceptions SET reason = 'local' WHERE exception_id = ?1",
        [lib_exc.as_bytes()],
    );
    exec(
        &source,
        "UPDATE kit_applies SET kit = '{\"style\":\"local\"}' WHERE apply_id = ?1",
        [lib_kit.as_bytes()],
    );
    let receipt = receipt_of(
        &source,
        source
            .import(&package, &codecs, &[(lib, "take_incoming")], false)
            .unwrap(),
    );
    let unresolved = receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(unresolved.len(), 3, "{unresolved:?}");
    assert_eq!(feature_enabled(&source, lib, "m07.props"), Some(1));
    let exc_reason: String = source.read(|db| {
        db.query_row(
            "SELECT reason FROM policy_exceptions WHERE exception_id = ?1",
            [lib_exc.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(exc_reason, "local");
    let kit_text: String = source.read(|db| {
        db.query_row(
            "SELECT kit FROM kit_applies WHERE apply_id = ?1",
            [lib_kit.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(
        serde_json::from_str::<Value>(&kit_text).unwrap(),
        json!({"style": "local"})
    );
}

// Nghiệm thu P-A67 ca 8 (hồi quy, xanh trên mã cũ): bản sao riêng mang cấu hình gói, bản máy giữ nguyên.
#[test]
fn c08_copy_story_copies_all_seven_config_kinds() {
    let source = Fixture::new();
    let story = source.story();
    let context = story_context(&source, story.0);
    let exception_id = Uuid::new_v4();
    let apply_id = Uuid::new_v4();
    seed_all_seven(&source, story.0, context, exception_id, apply_id);
    let codecs = CodecRegistry::default();
    let package = source.package(story, &codecs);
    let target = Fixture::from_package(&package).unwrap();
    mutate_all_seven_local(&target, story.0, exception_id, apply_id);

    let receipt = receipt_of(
        &target,
        target
            .import(&package, &codecs, &[(story.0, "copy")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    let copied_story: Uuid = target.read(|db| {
        db.query_row(
            "SELECT story_id FROM stories WHERE story_id != ?1",
            [story.0.as_bytes()],
            |r| r.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(feature_enabled(&target, story.0, "m07.props"), Some(1));
    assert_eq!(feature_enabled(&target, copied_story, "m07.props"), Some(0));
    assert_eq!(target.number("SELECT count(*) FROM policy_exceptions"), 2);
    assert_eq!(target.number("SELECT count(*) FROM kit_applies"), 2);
}

// Nghiệm thu P-A67 ca 9: khác cả tên Truyện và tính năng, chọn Lấy chỉ cập nhật tính năng.
#[test]
fn c09_title_and_feature_diff_take_incoming_updates_feature_only() {
    let source = Fixture::new();
    let story = source.story();
    let codecs = CodecRegistry::default();
    exec(
        &source,
        "UPDATE stories SET title = 'Tên gói' WHERE story_id = ?1",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm07.props', 0, 0, 10)",
        [story.0.as_bytes()],
    );
    let package = source.package(story, &codecs);
    let target = Fixture::from_package(&package).unwrap();
    exec(
        &target,
        "UPDATE stories SET title = 'Tên máy' WHERE story_id = ?1",
        [story.0.as_bytes()],
    );
    exec(
        &target,
        "UPDATE feature_overrides SET enabled = 1 WHERE target_id = ?1",
        [story.0.as_bytes()],
    );
    let receipt = receipt_of(
        &target,
        target
            .import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(feature_enabled(&target, story.0, "m07.props"), Some(0));
    let title: String = target.read(|db| {
        db.query_row(
            "SELECT title FROM stories WHERE story_id = ?1",
            [story.0.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(title, "Tên máy");
    let unresolved = receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(unresolved.len(), 1, "{unresolved:?}");
    assert!(
        unresolved[0]["item_key"]
            .as_str()
            .unwrap()
            .starts_with("story:")
    );
}

// Nghiệm thu P-A67 ca 11: revoked_utc_ms từ có giá trị về NULL khi Lấy, giữ nguyên khi Giữ.
#[test]
fn c11_policy_exception_revoked_keep_and_take() {
    let source = Fixture::new();
    let story = source.story();
    let context = story_context(&source, story.0);
    let exc = Uuid::new_v4();
    exec(
        &source,
        "INSERT INTO policy_exceptions
         (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
          evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
         VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'story', 'stamp', 'note', 5, NULL)",
        params![exc.as_bytes(), context.as_bytes(), story.0.as_bytes()],
    );
    let codecs = CodecRegistry::default();
    let package = source.package(story, &codecs);

    let kept = Fixture::from_package(&package).unwrap();
    exec(
        &kept,
        "UPDATE policy_exceptions SET revoked_utc_ms = 9 WHERE exception_id = ?1",
        [exc.as_bytes()],
    );
    let receipt = receipt_of(
        &kept,
        kept.import(&package, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    let revoked: Option<i64> = kept.read(|db| {
        db.query_row(
            "SELECT revoked_utc_ms FROM policy_exceptions WHERE exception_id = ?1",
            [exc.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(revoked, Some(9));

    let taken = Fixture::from_package(&package).unwrap();
    exec(
        &taken,
        "UPDATE policy_exceptions SET revoked_utc_ms = 9 WHERE exception_id = ?1",
        [exc.as_bytes()],
    );
    let receipt = receipt_of(
        &taken,
        taken
            .import(&package, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    let revoked: Option<i64> = taken.read(|db| {
        db.query_row(
            "SELECT revoked_utc_ms FROM policy_exceptions WHERE exception_id = ?1",
            [exc.as_bytes()],
            |r| r.get(0),
        )
    });
    assert_eq!(revoked, None);
}

// Nghiệm thu P-A67 ca 12 (TL #1): kit_apply hai nhánh, gói dừng ở lượt cũ, máy chưa áp sau lượt chung.
#[test]
fn c12_kit_apply_branches_and_older_package() {
    let base = Fixture::new();
    let story = base.story();
    let codecs = CodecRegistry::default();
    let a = Uuid::new_v4();
    let b1 = Uuid::new_v4();
    let b2 = Uuid::new_v4();
    exec(
        &base,
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'story', '{\"style\":\"base\"}', NULL, 10, NULL)",
        params![a.as_bytes(), story.0.as_bytes()],
    );
    let older_pkg = base.package(story, &codecs);

    exec(
        &base,
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'story', '{\"style\":\"pkg\"}', ?3, 20, NULL)",
        params![b2.as_bytes(), story.0.as_bytes(), a.as_bytes()],
    );
    let branch_pkg = base.package(story, &codecs);

    let add_b1 = |f: &Fixture| {
        exec(
            f,
            "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
             VALUES (?1, ?2, 'story', '{\"style\":\"local\"}', ?3, 25, NULL)",
            params![b1.as_bytes(), story.0.as_bytes(), a.as_bytes()],
        );
    };

    // (a) Hai nhánh A->B1 (máy) và A->B2 (gói): chưa chọn, Giữ, Lấy.
    let undecided = Fixture::from_package(&older_pkg).unwrap();
    add_b1(&undecided);
    let receipt = receipt_of(
        &undecided,
        undecided.import(&branch_pkg, &codecs, &[], false).unwrap(),
    );
    assert!(!receipt["unresolved_items"].as_array().unwrap().is_empty());
    assert_eq!(active_kit_ids(&undecided, story.0), vec![b1]);

    let kept = Fixture::from_package(&older_pkg).unwrap();
    add_b1(&kept);
    let receipt = receipt_of(
        &kept,
        kept.import(&branch_pkg, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&kept, story.0), vec![b1]);
    assert_eq!(kept.number("SELECT count(*) FROM kit_applies"), 2);

    let taken = Fixture::from_package(&older_pkg).unwrap();
    add_b1(&taken);
    let receipt = receipt_of(
        &taken,
        taken
            .import(&branch_pkg, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&taken, story.0), vec![b2]);
    let b1_undone: Option<i64> = taken.read(|db| {
        db.query_row(
            "SELECT undone_utc_ms FROM kit_applies WHERE apply_id = ?1",
            [b1.as_bytes()],
            |r| r.get(0),
        )
    });
    assert!(b1_undone.is_some());

    // (b) Gói dừng ở lượt cũ hơn máy (A trong gói, A->B1 ở máy): chưa chọn, Giữ, Lấy.
    let old_undecided = Fixture::from_package(&older_pkg).unwrap();
    add_b1(&old_undecided);
    let receipt = receipt_of(
        &old_undecided,
        old_undecided
            .import(&older_pkg, &codecs, &[], false)
            .unwrap(),
    );
    assert!(!receipt["unresolved_items"].as_array().unwrap().is_empty());
    assert_eq!(active_kit_ids(&old_undecided, story.0), vec![b1]);

    let old_kept = Fixture::from_package(&older_pkg).unwrap();
    add_b1(&old_kept);
    let receipt = receipt_of(
        &old_kept,
        old_kept
            .import(&older_pkg, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&old_kept, story.0), vec![b1]);

    let old_taken = Fixture::from_package(&older_pkg).unwrap();
    add_b1(&old_taken);
    let receipt = receipt_of(
        &old_taken,
        old_taken
            .import(&older_pkg, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&old_taken, story.0), vec![a]);

    // (c) Máy chưa áp gì sau lượt chung (A ở máy, A->B2 trong gói): chưa chọn, Giữ, Lấy.
    let behind_undecided = Fixture::from_package(&older_pkg).unwrap();
    let receipt = receipt_of(
        &behind_undecided,
        behind_undecided
            .import(&branch_pkg, &codecs, &[], false)
            .unwrap(),
    );
    assert!(!receipt["unresolved_items"].as_array().unwrap().is_empty());
    assert_eq!(active_kit_ids(&behind_undecided, story.0), vec![a]);
    assert_eq!(
        behind_undecided.number("SELECT count(*) FROM kit_applies"),
        1
    );

    let behind_kept = Fixture::from_package(&older_pkg).unwrap();
    let receipt = receipt_of(
        &behind_kept,
        behind_kept
            .import(&branch_pkg, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&behind_kept, story.0), vec![a]);
    assert_eq!(behind_kept.number("SELECT count(*) FROM kit_applies"), 1);

    let behind_taken = Fixture::from_package(&older_pkg).unwrap();
    let receipt = receipt_of(
        &behind_taken,
        behind_taken
            .import(&branch_pkg, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&behind_taken, story.0), vec![b2]);
    assert_eq!(behind_taken.number("SELECT count(*) FROM kit_applies"), 2);

    // (d) Bộ công cụ trên Quyển (hai nhánh V_A->V_B1 ở máy và V_A->V_B2 trong gói): chưa chọn, Giữ, Lấy.
    let vol_base = Fixture::new();
    let vol_story = vol_base.story();
    let vol = add_volume(&vol_base, vol_story);
    let va = Uuid::new_v4();
    let vb1 = Uuid::new_v4();
    let vb2 = Uuid::new_v4();
    exec(
        &vol_base,
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'volume', '{\"style\":\"base\"}', NULL, 10, NULL)",
        params![va.as_bytes(), vol.as_bytes()],
    );
    let vol_older_pkg = vol_base.package(vol_story, &codecs);
    exec(
        &vol_base,
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'volume', '{\"style\":\"pkg\"}', ?3, 20, NULL)",
        params![vb2.as_bytes(), vol.as_bytes(), va.as_bytes()],
    );
    let vol_branch_pkg = vol_base.package(vol_story, &codecs);
    let add_vb1 = |f: &Fixture| {
        exec(
            f,
            "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
             VALUES (?1, ?2, 'volume', '{\"style\":\"local\"}', ?3, 25, NULL)",
            params![vb1.as_bytes(), vol.as_bytes(), va.as_bytes()],
        );
    };

    let vol_undecided = Fixture::from_package(&vol_older_pkg).unwrap();
    add_vb1(&vol_undecided);
    let receipt = receipt_of(
        &vol_undecided,
        vol_undecided
            .import(&vol_branch_pkg, &codecs, &[], false)
            .unwrap(),
    );
    assert!(!receipt["unresolved_items"].as_array().unwrap().is_empty());
    assert_eq!(active_kit_ids(&vol_undecided, vol), vec![vb1]);

    let vol_kept = Fixture::from_package(&vol_older_pkg).unwrap();
    add_vb1(&vol_kept);
    let receipt = receipt_of(
        &vol_kept,
        vol_kept
            .import(&vol_branch_pkg, &codecs, &[(vol, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&vol_kept, vol), vec![vb1]);
    assert_eq!(vol_kept.number("SELECT count(*) FROM kit_applies"), 2);

    let vol_taken = Fixture::from_package(&vol_older_pkg).unwrap();
    add_vb1(&vol_taken);
    let receipt = receipt_of(
        &vol_taken,
        vol_taken
            .import(&vol_branch_pkg, &codecs, &[(vol, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&vol_taken, vol), vec![vb2]);
    let vb1_undone: Option<i64> = vol_taken.read(|db| {
        db.query_row(
            "SELECT undone_utc_ms FROM kit_applies WHERE apply_id = ?1",
            [vb1.as_bytes()],
            |r| r.get(0),
        )
    });
    assert!(vb1_undone.is_some());
}

// Nghiệm thu P-A67 ca 13 (TL #2): máy theo cấp trên (không có dòng), gói có dòng.
#[test]
fn c13_inherit_local_package_has_row() {
    let source = Fixture::new();
    let story = source.story();
    let codecs = CodecRegistry::default();
    let base_pkg = source.package(story, &codecs);
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'story', 'm07.props', 1, 0, 10)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'ui.locale', '\"en\"', 10)",
        [story.0.as_bytes()],
    );
    let with_rows_pkg = source.package(story, &codecs);

    let kept = Fixture::from_package(&base_pkg).unwrap();
    let receipt = receipt_of(
        &kept,
        kept.import(&with_rows_pkg, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(feature_enabled(&kept, story.0, "m07.props"), None);
    assert_eq!(kept.number("SELECT count(*) FROM scope_settings"), 0);
    assert_eq!(result_for(&kept, "feature_override:"), "keep_local");
    assert_eq!(result_for(&kept, "scope_setting:"), "keep_local");

    let undecided = Fixture::from_package(&base_pkg).unwrap();
    let receipt = receipt_of(
        &undecided,
        undecided
            .import(&with_rows_pkg, &codecs, &[], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"].as_array().unwrap().len(), 2);
    assert_eq!(feature_enabled(&undecided, story.0, "m07.props"), None);
    assert_eq!(undecided.number("SELECT count(*) FROM scope_settings"), 0);

    let taken = Fixture::from_package(&base_pkg).unwrap();
    let receipt = receipt_of(
        &taken,
        taken
            .import(
                &with_rows_pkg,
                &codecs,
                &[(story.0, "take_incoming")],
                false,
            )
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(feature_enabled(&taken, story.0, "m07.props"), Some(1));
    assert_eq!(taken.number("SELECT count(*) FROM scope_settings"), 1);

    // Chủ mới từ gói vẫn nạp đủ khi chưa có trong kho đích.
    let empty_target = Fixture::new();
    let receipt = receipt_of(
        &empty_target,
        empty_target
            .import(&with_rows_pkg, &codecs, &[], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(
        feature_enabled(&empty_target, story.0, "m07.props"),
        Some(1)
    );
    assert_eq!(
        empty_target.number("SELECT count(*) FROM scope_settings"),
        1
    );
}

// Nghiệm thu P-A67 ca 14 (TL #3): nhập lại gói vào chính kho nguồn với khóa JSON khác thứ tự.
#[test]
fn c14_reimport_into_source_vault_reuses_all_config_rows() {
    let source = Fixture::new();
    let story = source.story();
    let context = story_context(&source, story.0);
    let exc = Uuid::new_v4();
    let kit = Uuid::new_v4();
    exec(
        &source,
        "INSERT OR REPLACE INTO story_received_defaults (story_id, setting_key, value, defaults_version, received_utc_ms)
         VALUES (?1, 'prefs', '{\"z\": 1, \"a\": 2}', 1, 10)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'story', 'ui.prefs', '{\"z\": 1, \"a\": 2}', 10)",
        [story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'story', '{\"style\": \"web\", \"pack\": \"p1\", \"manual\": []}', NULL, 10, NULL)",
        params![kit.as_bytes(), story.0.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO policy_exceptions
         (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
          evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
         VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'story', 'stamp', 'note', 10, NULL)",
        params![exc.as_bytes(), context.as_bytes(), story.0.as_bytes()],
    );
    let codecs = CodecRegistry::default();
    let package = source.package(story, &codecs);
    let receipt = receipt_of(
        &source,
        source.import(&package, &codecs, &[], false).unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    for prefix in [
        "story_received_default:{\"setting_key\":\"prefs\"",
        "scope_setting:",
        "kit_apply:",
        "policy_exception:",
    ] {
        assert_eq!(result_for(&source, prefix), "reuse", "{prefix}");
    }
}

// Nghiệm thu P-A67 ca 7 (Quyết định TL 25/12 mục 1a): gói có dòng cấu hình Thư viện mà máy chưa có thì bỏ qua.
#[test]
fn c07b_full_library_new_config_rows_are_skipped() {
    let source = Fixture::new();
    let _story = source.story();
    let codecs = CodecRegistry::default();
    let source_vault_id: [u8; 16] =
        source.read(|db| db.query_row("SELECT vault_id FROM vault_info", [], |r| r.get(0)));
    let lib = library_scope(&source);
    let lib_ctx = library_context(&source);
    let lib_exc = Uuid::new_v4();
    let lib_kit = Uuid::new_v4();
    exec(
        &source,
        "INSERT INTO scope_settings (target_id, target_kind, setting_key, value, updated_utc_ms)
         VALUES (?1, 'library', 'ui.theme', '\"dark\"', 10)",
        [lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO module_preferences (target_id, target_kind, module_code, level, pinned, updated_utc_ms)
         VALUES (?1, 'library', 'm02_wiki', 'off', 0, 10)",
        [lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO feature_overrides (target_id, target_kind, feature_key, enabled, pinned, updated_utc_ms)
         VALUES (?1, 'library', 'm07.props', 0, 0, 10)",
        [lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO policy_rules (target_id, target_kind, rule_code, rule_version, level, updated_utc_ms)
         VALUES (?1, 'library', 'ed.repeat_words', 1, 'off', 10)",
        [lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO policy_exceptions
         (exception_id, rule_code, rule_version, context_id, object_id, object_kind,
          evidence_stamp, reason, created_utc_ms, revoked_utc_ms)
         VALUES (?1, 'ed.repeat_words', 1, ?2, ?3, 'library', 'stamp-pkg', 'pkg', 10, NULL)",
        params![lib_exc.as_bytes(), lib_ctx.as_bytes(), lib.as_bytes()],
    );
    exec(
        &source,
        "INSERT INTO kit_applies
         (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'library', '{\"style\":\"pkg\"}', NULL, 10, NULL)",
        params![lib_kit.as_bytes(), lib.as_bytes()],
    );
    let package = source.capture_scope(PackageScope::Library, &codecs);

    let assert_library_unchanged = |fixture: &Fixture, target_lib: Uuid| {
        for table in [
            "scope_settings",
            "module_preferences",
            "feature_overrides",
            "policy_rules",
            "kit_applies",
        ] {
            let count: i64 = fixture.read(|db| {
                db.query_row(
                    &format!("SELECT count(*) FROM {table} WHERE target_id = ?1"),
                    [target_lib.as_bytes()],
                    |r| r.get(0),
                )
            });
            assert_eq!(count, 0, "{table} must stay unchanged");
        }
        assert_eq!(
            fixture.number("SELECT count(*) FROM policy_exceptions"),
            0,
            "policy_exceptions must stay unchanged"
        );
    };

    // (a) Cùng vault_id và cùng library_scope_id, máy chưa có các dòng cấu hình Thư viện.
    for table in [
        "scope_settings",
        "module_preferences",
        "feature_overrides",
        "policy_rules",
        "policy_exceptions",
        "kit_applies",
    ] {
        exec(&source, &format!("DELETE FROM {table}"), []);
    }
    for decisions in [
        vec![(lib, "take_incoming")],
        vec![(lib, "keep_local")],
        vec![],
    ] {
        let receipt = receipt_of(
            &source,
            source.import(&package, &codecs, &decisions, false).unwrap(),
        );
        assert_eq!(receipt["unresolved_items"], json!([]));
        assert_library_unchanged(&source, lib);
    }

    // (b) Cùng vault_id nhưng khác library_scope_id (đi qua library_aliases).
    for decisions in [
        vec![(lib, "take_incoming")],
        vec![(lib, "keep_local")],
        vec![],
    ] {
        let target = Fixture::new();
        let _ = target.story();
        exec(
            &target,
            "UPDATE vault_info SET vault_id = ?1",
            [source_vault_id],
        );
        let target_lib = library_scope(&target);
        assert_ne!(target_lib, lib);
        let receipt = receipt_of(
            &target,
            target.import(&package, &codecs, &decisions, false).unwrap(),
        );
        assert_eq!(receipt["unresolved_items"], json!([]));
        assert_library_unchanged(&target, target_lib);
    }
}

// Nghiệm thu P-A67 ca 12 (Quyết định TL 25/12 mục 2a): gói chưa áp bộ công cụ nào, máy đã áp một bộ.
#[test]
fn c12b_no_kit_in_package_and_active_kit_in_vault() {
    let base = Fixture::new();
    let story = base.story();
    let vol = add_volume(&base, story);
    let codecs = CodecRegistry::default();
    let empty_pkg = base.package(story, &codecs);

    let add_active = |f: &Fixture, target: Uuid, target_kind: &str| -> Uuid {
        let id = Uuid::new_v4();
        exec(
            f,
            "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
             VALUES (?1, ?2, ?3, '{\"style\":\"local\"}', NULL, 20, NULL)",
            params![id.as_bytes(), target.as_bytes(), target_kind],
        );
        id
    };

    // (a) Truyện: gói không có dòng kit_apply nào, máy có một bộ đang áp.
    let undecided = Fixture::from_package(&empty_pkg).unwrap();
    let k1 = add_active(&undecided, story.0, "story");
    let receipt = receipt_of(
        &undecided,
        undecided.import(&empty_pkg, &codecs, &[], false).unwrap(),
    );
    let unresolved = receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(unresolved.len(), 1, "{unresolved:?}");
    assert_eq!(unresolved[0]["outcome"]["code"], "conflict.state");
    assert!(
        unresolved[0]["item_key"]
            .as_str()
            .unwrap()
            .starts_with("kit_apply:")
    );
    assert_eq!(active_kit_ids(&undecided, story.0), vec![k1]);

    let kept = Fixture::from_package(&empty_pkg).unwrap();
    let k1 = add_active(&kept, story.0, "story");
    let receipt = receipt_of(
        &kept,
        kept.import(&empty_pkg, &codecs, &[(story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&kept, story.0), vec![k1]);

    let taken = Fixture::from_package(&empty_pkg).unwrap();
    let k1 = add_active(&taken, story.0, "story");
    let receipt = receipt_of(
        &taken,
        taken
            .import(&empty_pkg, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert!(active_kit_ids(&taken, story.0).is_empty());
    let undone: Option<i64> = taken.read(|db| {
        db.query_row(
            "SELECT undone_utc_ms FROM kit_applies WHERE apply_id = ?1",
            [k1.as_bytes()],
            |r| r.get(0),
        )
    });
    assert!(undone.is_some());

    let copied = Fixture::from_package(&empty_pkg).unwrap();
    let k1 = add_active(&copied, story.0, "story");
    let receipt = receipt_of(
        &copied,
        copied
            .import(&empty_pkg, &codecs, &[(story.0, "copy")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&copied, story.0), vec![k1]);

    // (b) Quyển: gói không có dòng kit_apply nào, máy có bộ đang áp trên Quyển.
    let vol_undecided = Fixture::from_package(&empty_pkg).unwrap();
    let vk1 = add_active(&vol_undecided, vol, "volume");
    let receipt = receipt_of(
        &vol_undecided,
        vol_undecided
            .import(&empty_pkg, &codecs, &[], false)
            .unwrap(),
    );
    let unresolved = receipt["unresolved_items"].as_array().unwrap();
    assert_eq!(unresolved.len(), 1, "{unresolved:?}");
    assert_eq!(unresolved[0]["outcome"]["code"], "conflict.state");
    assert_eq!(active_kit_ids(&vol_undecided, vol), vec![vk1]);

    let vol_kept = Fixture::from_package(&empty_pkg).unwrap();
    let vk1 = add_active(&vol_kept, vol, "volume");
    let receipt = receipt_of(
        &vol_kept,
        vol_kept
            .import(
                &empty_pkg,
                &codecs,
                &[(story.0, "take_incoming"), (vol, "keep_local")],
                false,
            )
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&vol_kept, vol), vec![vk1]);

    let vol_taken = Fixture::from_package(&empty_pkg).unwrap();
    let vk1 = add_active(&vol_taken, vol, "volume");
    let receipt = receipt_of(
        &vol_taken,
        vol_taken
            .import(&empty_pkg, &codecs, &[(story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert!(active_kit_ids(&vol_taken, vol).is_empty());
    let vol_undone: Option<i64> = vol_taken.read(|db| {
        db.query_row(
            "SELECT undone_utc_ms FROM kit_applies WHERE apply_id = ?1",
            [vk1.as_bytes()],
            |r| r.get(0),
        )
    });
    assert!(vol_undone.is_some());

    // (c) Ca kề bên: gói có một dòng kit_apply đã hoàn tác (không bộ nào đang áp), máy đã áp thêm bộ mới.
    let undone_base = Fixture::new();
    let u_story = undone_base.story();
    let k0 = Uuid::new_v4();
    exec(
        &undone_base,
        "INSERT INTO kit_applies (apply_id, target_id, target_kind, kit, prev_apply_id, applied_utc_ms, undone_utc_ms)
         VALUES (?1, ?2, 'story', '{\"style\":\"base\"}', NULL, 10, 15)",
        params![k0.as_bytes(), u_story.0.as_bytes()],
    );
    let undone_pkg = undone_base.package(u_story, &codecs);

    let u_undecided = Fixture::from_package(&undone_pkg).unwrap();
    let u_k1 = add_active(&u_undecided, u_story.0, "story");
    let receipt = receipt_of(
        &u_undecided,
        u_undecided
            .import(&undone_pkg, &codecs, &[], false)
            .unwrap(),
    );
    assert!(!receipt["unresolved_items"].as_array().unwrap().is_empty());
    assert_eq!(active_kit_ids(&u_undecided, u_story.0), vec![u_k1]);

    let u_kept = Fixture::from_package(&undone_pkg).unwrap();
    let u_k1 = add_active(&u_kept, u_story.0, "story");
    let receipt = receipt_of(
        &u_kept,
        u_kept
            .import(&undone_pkg, &codecs, &[(u_story.0, "keep_local")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert_eq!(active_kit_ids(&u_kept, u_story.0), vec![u_k1]);

    let u_taken = Fixture::from_package(&undone_pkg).unwrap();
    let _u_k1 = add_active(&u_taken, u_story.0, "story");
    let receipt = receipt_of(
        &u_taken,
        u_taken
            .import(&undone_pkg, &codecs, &[(u_story.0, "take_incoming")], false)
            .unwrap(),
    );
    assert_eq!(receipt["unresolved_items"], json!([]));
    assert!(active_kit_ids(&u_taken, u_story.0).is_empty());
}

fn set_language(fixture: &Fixture, target: ScopeTarget, value: Value) {
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target,
        key: "lang.default".into(),
        value,
    };
    cfg_scope_set(&fixture.vault, req, 20).unwrap();
}

fn language(fixture: &Fixture, target: ScopeTarget) -> Value {
    cfg_scope_get(&fixture.vault, CfgScopeGetReq { target })
        .unwrap()
        .settings["lang.default"]
        .value
        .clone()
}

// Nghiệm thu P-C40 ca 7 (codec, hòa giải là hồi quy): giá trị đặt bằng lệnh đi theo phục hồi, nhập và Sao chép.
#[test]
fn scope_language_set_by_the_author_travels_with_the_story() {
    let source = Fixture::new();
    let story = source.story();
    let volume = VolumeId(add_volume(&source, story));
    let at_story = ScopeTarget::Story(story);
    let at_volume = ScopeTarget::Volume(volume);
    set_language(&source, at_story, json!("en"));
    set_language(&source, at_volume, json!("fr"));
    let codecs = CodecRegistry::default();
    let package = source.package(story, &codecs);

    // Phục hồi.
    let restored = Fixture::from_package(&package).unwrap();
    assert_eq!(language(&restored, at_story), "en");
    assert_eq!(language(&restored, at_volume), "fr");

    // Nhập vào kho chưa có Truyện.
    let imported = Fixture::new();
    receipt_of(
        &imported,
        imported.import(&package, &codecs, &[], false).unwrap(),
    );
    assert_eq!(language(&imported, at_story), "en");
    assert_eq!(language(&imported, at_volume), "fr");

    // Sao chép: bản mới mang giá trị của gói, bản ở máy giữ giá trị đã đổi.
    set_language(&restored, at_story, json!("de"));
    set_language(&restored, at_volume, json!(null));
    receipt_of(
        &restored,
        restored
            .import(&package, &codecs, &[(story.0, "copy")], false)
            .unwrap(),
    );
    let copied: Uuid = restored.read(|db| {
        db.query_row(
            "SELECT story_id FROM stories WHERE story_id <> ?1",
            [story.0.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    let copied_volume: Uuid = restored.read(|db| {
        db.query_row(
            "SELECT volume_id FROM volumes WHERE story_id = ?1",
            [copied.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(
        language(&restored, ScopeTarget::Story(StoryId(copied))),
        "en"
    );
    assert_eq!(
        language(&restored, ScopeTarget::Volume(VolumeId(copied_volume))),
        "fr"
    );
    assert_eq!(language(&restored, at_story), "de");
    assert_eq!(language(&restored, at_volume), "de");
}

fn story_settings(fixture: &Fixture, story: StoryId) -> (Value, Value, Vec<Option<i64>>) {
    let target = ScopeTarget::Story(story);
    let settings = cfg_scope_get(&fixture.vault, CfgScopeGetReq { target })
        .unwrap()
        .settings;
    let req = LibChapterListReq {
        story_id: story,
        context_id: None,
        volume_id: None,
        scope: ChapterListScope::Story,
    };
    let numbers = lib_chapter_list(&fixture.vault, req)
        .unwrap()
        .chapters
        .into_iter()
        .map(|chapter| chapter.chapter_no)
        .collect();
    (
        settings["ed.quote_style"].value.clone(),
        settings["lib.first_chapter_no"].value.clone(),
        numbers,
    )
}

// Nghiệm thu P-G69 ca 9 (codec, hòa giải là hồi quy): hai thiết lập và số Chương đi theo Truyện; bản xem trước khi
// nhập cũng nói số đó.
#[test]
fn quote_style_and_first_number_travel_with_the_story() {
    let source = Fixture::new();
    let story = source.story();
    let add = |fixture: &Fixture| {
        let req = LibChapterCreateReq {
            op_id: OpId::new(),
            story_id: story,
            context_id: None,
            volume_id: None,
        };
        lib_chapter_create(&fixture.vault, req, 5).unwrap()
    };
    let set = |fixture: &Fixture, key: &str, value: Value| {
        let req = CfgScopeSetReq {
            op_id: OpId::new(),
            target: ScopeTarget::Story(story),
            key: key.into(),
            value,
        };
        cfg_scope_set(&fixture.vault, req, 20).unwrap();
    };
    let chapter = add(&source).chapter_id;
    let rename = |fixture: &Fixture, title: &str| {
        let req = LibChapterUpdateReq {
            op_id: OpId::new(),
            story_id: story,
            chapter_id: chapter,
            title: Some(title.into()),
        };
        lib_chapter_update(&fixture.vault, req, 30).unwrap();
    };
    rename(&source, "Mở đầu");
    set(&source, "ed.quote_style", json!("straight"));
    set(&source, "lib.first_chapter_no", json!(41));
    let expected = (json!("straight"), json!(41), vec![Some(41)]);
    assert_eq!(story_settings(&source, story), expected);
    let codecs = CodecRegistry::default();
    let package = source.package(story, &codecs);

    // Phục hồi.
    let restored = Fixture::from_package(&package).unwrap();
    assert_eq!(story_settings(&restored, story), expected);

    // Nhập vào kho chưa có Truyện.
    let imported = Fixture::new();
    receipt_of(
        &imported,
        imported.import(&package, &codecs, &[], false).unwrap(),
    );
    assert_eq!(story_settings(&imported, story), expected);

    // Sao chép: bản mới mang giá trị của gói, bản ở máy giữ giá trị đã đổi.
    set(&restored, "ed.quote_style", json!("curly"));
    set(&restored, "lib.first_chapter_no", json!(7));
    rename(&restored, "Bến Gió");
    let preview = vault_import_preview(
        &restored.vault,
        &package,
        &codecs,
        &RestoreCodecRegistry::default(),
    )
    .unwrap();
    let shown: Vec<_> = preview
        .items
        .iter()
        .filter(|item| item.id == chapter.0)
        .map(|item| item.chapter_no)
        .collect();
    assert_eq!(shown, [Some(7)]);
    receipt_of(
        &restored,
        restored
            .import(&package, &codecs, &[(story.0, "copy")], false)
            .unwrap(),
    );
    let copied: Uuid = restored.read(|db| {
        db.query_row(
            "SELECT story_id FROM stories WHERE story_id <> ?1",
            [story.0.as_bytes()],
            |row| row.get(0).map(Uuid::from_bytes),
        )
    });
    assert_eq!(story_settings(&restored, StoryId(copied)), expected);
    assert_eq!(
        story_settings(&restored, story),
        (json!("curly"), json!(7), vec![Some(7)])
    );
}
