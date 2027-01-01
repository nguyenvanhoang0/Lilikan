//! Nghiệm thu P-G69: kiểu ngoặc kép và số của Chương đầu tiên theo Truyện. Tên ca theo số ở Bảng ca.

use serde_json::{Value, json};

use super::*;
use crate::foundation::{
    n1_vault::archive::{ArchiveOperation, archive},
    n2_library::{LibVolumeCreateReq, lib_story_create, lib_volume_create},
};

const QUOTE: &str = "ed.quote_style";
const FIRST: &str = "lib.first_chapter_no";

fn machine(vault: &Vault, value: &str) {
    let req = CfgLocalSetReq {
        op_id: OpId::new(),
        key: QUOTE.into(),
        target: None,
        value: json!(value),
    };
    cfg_local_set(vault, req, 5).unwrap();
}

fn add(vault: &Vault) -> StoryId {
    let req = LibStoryCreateReq { op_id: OpId::new() };
    lib_story_create(vault, req, 20).unwrap().story_id
}

fn set(vault: &Vault, target: ScopeTarget, key: &str, value: Value) -> Result<Value, AppError> {
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target,
        key: key.into(),
        value,
    };
    cfg_scope_set(vault, req, 30).map(|res| res.value)
}

fn read(vault: &Vault, story: StoryId, key: &str) -> Effective<Value> {
    get_scope(vault, ScopeTarget::Story(story)).settings[key].clone()
}

fn count(vault: &Vault, sql: &str) -> i64 {
    vault
        .read(DbFile::Workspace, |db| {
            Ok(db.query_row(sql, [], |r| r.get(0))?)
        })
        .unwrap()
}

// Ca 1 và 2: Truyện mới chụp kiểu của máy, đổi máy sau đó không đổi Truyện; hai Truyện giữ hai kiểu.
#[test]
fn cases_1_and_2_a_new_story_keeps_the_machine_style_it_received() {
    let t = NewVault::new();
    machine(t.vault(), "straight");
    let first = add(t.vault());
    assert_eq!(
        read(t.vault(), first, QUOTE),
        Effective {
            value: json!("straight"),
            source: ScopeSource::Received(first)
        }
    );
    // Có nội dung riêng thì lượt Thêm sau tạo Truyện khác.
    set(t.vault(), ScopeTarget::Story(first), FIRST, json!(41)).unwrap();
    machine(t.vault(), "curly");
    let second = add(t.vault());
    assert_ne!(first, second);
    assert_eq!(read(t.vault(), first, QUOTE).value, json!("straight"));
    assert_eq!(read(t.vault(), second, QUOTE).value, json!("curly"));
    set(
        t.vault(),
        ScopeTarget::Story(second),
        QUOTE,
        json!("straight"),
    )
    .unwrap();
    assert_eq!(
        read(t.vault(), second, QUOTE).source,
        ScopeSource::Scope(ScopeTarget::Story(second))
    );
    assert_eq!(read(t.vault(), second, FIRST).value, json!(1));
}

// Ca 2a: kiểu đã nhận không phải chỉnh riêng nên Truyện vẫn trống, và theo kịp lần đổi máy trước lượt Thêm sau.
#[test]
fn case_2a_a_received_style_leaves_the_story_empty() {
    let t = NewVault::new();
    machine(t.vault(), "straight");
    let first = add(t.vault());
    assert_eq!(add(t.vault()), first);
    assert_eq!(count(t.vault(), "SELECT count(*) FROM stories"), 1);
    assert_eq!(read(t.vault(), first, QUOTE).value, json!("straight"));
    let own = |story| {
        t.vault()
            .read(DbFile::Workspace, |db| {
                scope::has_story_overrides(db, story)
            })
            .unwrap()
    };
    assert!(!own(first));
    machine(t.vault(), "curly");
    assert_eq!(add(t.vault()), first);
    assert_eq!(read(t.vault(), first, QUOTE).value, json!("curly"));
    set(t.vault(), ScopeTarget::Story(first), QUOTE, json!("curly")).unwrap();
    assert!(own(first));
}

// Ca 2b: bộ đã nhận từ trước phiếu này không có hai khóa; Truyện đi theo máy cho tới khi đặt riêng.
#[test]
fn case_2b_an_older_story_follows_the_machine() {
    let t = NewVault::new();
    let story = add(t.vault());
    t.vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM story_received_defaults WHERE setting_key IN (?1, ?2)",
                [QUOTE, FIRST],
            )?;
            Ok(())
        })
        .unwrap();
    let from = |value: &str, source| Effective {
        value: json!(value),
        source,
    };
    let on_machine = ScopeSource::Local(LocalSettingSource::Library);
    assert_eq!(
        read(t.vault(), story, QUOTE),
        from("curly", ScopeSource::Catalog)
    );
    machine(t.vault(), "straight");
    assert_eq!(read(t.vault(), story, QUOTE), from("straight", on_machine));
    machine(t.vault(), "curly");
    assert_eq!(read(t.vault(), story, QUOTE), from("curly", on_machine));
    assert_eq!(read(t.vault(), story, FIRST).value, json!(1));
}

// Ca 7: 0 tới 99.999; còn lại bị từ chối và không ghi gì.
#[test]
fn case_7_only_whole_numbers_up_to_the_limit_are_stored() {
    let t = NewVault::new();
    let story = ScopeTarget::Story(add(t.vault()));
    for good in [0, 1, 41, 99_999] {
        assert_eq!(
            set(t.vault(), story, FIRST, json!(good)).unwrap(),
            json!(good)
        );
    }
    let events = "SELECT count(*) FROM core_events WHERE event_kind = 'scope.setting_changed'";
    let before = count(t.vault(), events);
    for bad in [
        json!(-1),
        json!(100_000),
        json!(1.5),
        json!("41"),
        json!(true),
    ] {
        let error = set(t.vault(), story, FIRST, bad).unwrap_err();
        assert_eq!(error.code, "input.invalid");
    }
    let error = set(t.vault(), story, QUOTE, json!("guill")).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(count(t.vault(), events), before);
    assert_eq!(set(t.vault(), story, FIRST, Value::Null).unwrap(), json!(1));
}

// Ca 8: chỉ nhận Truyện đang dùng; gửi lại cùng `op_id` là một lượt.
#[test]
fn case_8_only_an_active_story_takes_the_settings_once() {
    let t = NewVault::new();
    let story = add(t.vault());
    let req = LibVolumeCreateReq {
        op_id: OpId::new(),
        story_id: story,
    };
    let volume = ScopeTarget::Volume(lib_volume_create(t.vault(), req, 21).unwrap().volume_id);
    for (key, value) in [(QUOTE, json!("straight")), (FIRST, json!(41))] {
        for target in [t.library, volume] {
            let error = set(t.vault(), target, key, value.clone()).unwrap_err();
            assert_eq!(error.code, "input.invalid");
        }
    }
    let req = CfgScopeSetReq {
        op_id: OpId::new(),
        target: ScopeTarget::Story(story),
        key: FIRST.into(),
        value: json!(41),
    };
    let sent = cfg_scope_set(t.vault(), req.clone(), 30).unwrap();
    assert_eq!(cfg_scope_set(t.vault(), req, 31).unwrap(), sent);
    let events = "SELECT count(*) FROM core_events WHERE event_kind = 'scope.setting_changed'";
    assert_eq!(count(t.vault(), events), 1);
    let op = ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: story.0,
        reason: None,
        now: 40,
    };
    t.vault()
        .write(DbFile::Workspace, |tx| archive(tx, &op, &[]))
        .unwrap();
    let error = set(t.vault(), ScopeTarget::Story(story), FIRST, json!(1)).unwrap_err();
    assert_eq!(error.code, "notfound.archived");
}
