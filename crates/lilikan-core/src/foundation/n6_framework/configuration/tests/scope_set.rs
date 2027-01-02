//! Nghiệm thu P-C40: đặt, bỏ `lang.default` riêng của Truyện, Quyển. Tên ca theo số ở Bảng ca.

use super::*;
use crate::foundation::{
    n1_vault::archive::{ArchiveOperation, archive},
    n2_library::{
        LibStoryCreateReq, LibVolumeCreateReq, create_story_fixture, ensure_library_scope,
        lib_volume_create,
    },
};

/// Kho mới có một Truyện và một Quyển.
struct Scopes {
    _directory: TempDir,
    vault: Vault,
    library: ScopeTarget,
    story: ScopeTarget,
    volume: ScopeTarget,
}

impl Scopes {
    fn new() -> Self {
        let directory = TempDir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
        let vault = Vault::open(&directory.0).unwrap();
        vault
            .write(DbFile::Workspace, |tx| ensure_library_scope(tx, 1))
            .unwrap();
        let req = LibStoryCreateReq { op_id: OpId::new() };
        let story_id = create_story_fixture(&vault, req, 2).unwrap().story_id;
        let req = LibVolumeCreateReq {
            op_id: OpId::new(),
            story_id,
        };
        let volume_id = lib_volume_create(&vault, req, 3).unwrap().volume_id;
        let library = vault.read(DbFile::Workspace, scope::library_id).unwrap();
        Self {
            _directory: directory,
            vault,
            library: ScopeTarget::Library(library),
            story: ScopeTarget::Story(story_id),
            volume: ScopeTarget::Volume(volume_id),
        }
    }

    fn send(
        &self,
        op_id: OpId,
        target: ScopeTarget,
        key: &str,
        value: serde_json::Value,
        now: i64,
    ) -> Result<CfgScopeSetRes, AppError> {
        let req = CfgScopeSetReq {
            op_id,
            target,
            key: key.into(),
            value,
        };
        cfg_scope_set(&self.vault, req, now)
    }

    fn set(&self, target: ScopeTarget, value: serde_json::Value) -> CfgScopeSetRes {
        let done = self
            .send(OpId::new(), target, "lang.default", value, 9)
            .unwrap();
        // Kết quả của lệnh luôn là một mục của lượt đọc.
        let read = get_scope(&self.vault, target).settings["lang.default"].clone();
        assert_eq!((&done.value, done.source), (&read.value, read.source));
        done
    }

    /// Mọi dòng thiết lập và mọi sự kiện, gồm cả giờ ghi.
    fn stored(&self) -> (Rows, Rows) {
        let read = |sql: &str| {
            self.vault
                .read(DbFile::Workspace, |conn| {
                    let mut stmt = conn.prepare(sql)?;
                    let columns = stmt.column_count();
                    let rows = stmt
                        .query_map([], |row| (0..columns).map(|index| row.get(index)).collect())?;
                    Ok(rows.collect::<rusqlite::Result<Rows>>()?)
                })
                .unwrap()
        };
        (
            read("SELECT * FROM scope_settings ORDER BY target_id, setting_key"),
            read("SELECT * FROM core_events ORDER BY seq"),
        )
    }
}

fn from(value: &str, source: ScopeSource) -> CfgScopeSetRes {
    CfgScopeSetRes {
        value: json!(value),
        source,
    }
}

#[test]
fn cases_1_to_3_scopes_inherit_until_they_have_their_own_value() {
    let test = Scopes::new();
    let ScopeTarget::Story(story_id) = test.story else {
        unreachable!()
    };
    let at_story = from("en", ScopeSource::Scope(test.story));
    assert_eq!(test.set(test.story, json!("en")), at_story);
    assert_eq!(
        test.set(test.volume, json!("es-419")),
        from("es-419", ScopeSource::Scope(test.volume))
    );
    // Mặc định Thư viện đổi sau lúc tạo Truyện không phải là cấp trên của Truyện.
    test.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "INSERT INTO scope_settings VALUES (?1, 'library', 'lang.default', '\"de\"', 9)",
                [test.library.id().as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(test.set(test.volume, json!(null)), at_story);
    let received = from("vi", ScopeSource::Received(story_id));
    assert_eq!(test.set(test.story, json!(null)), received);
    assert_eq!(test.set(test.volume, json!(null)), received);
}

// Đặt trùng giá trị đang kế thừa vẫn là lựa chọn riêng: cấp trên đổi sau thì Quyển giữ nguyên.
#[test]
fn case_3_a_value_equal_to_the_inherited_one_is_still_an_own_choice() {
    let test = Scopes::new();
    let own = from("vi", ScopeSource::Scope(test.volume));
    assert_eq!(test.set(test.volume, json!("vi")), own);
    test.set(test.story, json!("en"));
    let read = get_scope(&test.vault, test.volume).settings["lang.default"].clone();
    assert_eq!((read.value, read.source), (own.value, own.source));
}

#[test]
fn case_4_invalid_requests_never_write() {
    let test = Scopes::new();
    test.set(test.story, json!("en"));
    let before = test.stored();
    let refused = |target, key: &str, value, field: &str| {
        let error = test.send(OpId::new(), target, key, value, 10).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{key}");
        assert_eq!(error.fields.unwrap()[0].field, field, "{key}");
    };
    // Hai khóa của P-G69 đặt được ở Truyện, có ca riêng ở `story_settings.rs`. Mọi khóa khác của danh mục, khóa nội bộ, khóa theo máy và khóa lạ, kể cả khi chỉ bỏ giá trị.
    let catalog = catalog::catalog().unwrap();
    let others = catalog
        .settings
        .scope
        .iter()
        .filter(|(key, _)| {
            !["lang.default", "ed.quote_style", "lib.first_chapter_no"].contains(&key.as_str())
        })
        .map(|(key, setting)| (key.as_str(), setting.default.clone()));
    for (key, value) in others.chain([
        ("journal.enabled", json!(true)),
        ("check.background", json!("sometimes")),
        ("lang.unknown", json!("en")),
        ("", json!("en")),
    ]) {
        refused(test.story, key, value, "key");
        refused(test.story, key, json!(null), "key");
    }
    for value in [
        json!(1),
        json!(true),
        json!(["en"]),
        json!({ "tag": "en" }),
        json!(""),
        json!("e"),
        json!("tiếng Anh"),
        json!("en_US"),
        json!("en-"),
    ] {
        refused(test.volume, "lang.default", value, "value");
    }
    refused(test.library, "lang.default", json!("en"), "target");
    let ScopeTarget::Story(story) = test.story else {
        unreachable!()
    };
    let wrong_kind = ScopeTarget::Volume(VolumeId(story.0));
    refused(wrong_kind, "lang.default", json!("en"), "target");
    let missing = ScopeTarget::Story(StoryId(Uuid::new_v4()));
    let error = test.send(OpId::new(), missing, "lang.default", json!("en"), 10);
    assert_eq!(error.unwrap_err().code, "notfound.object");
    assert_eq!(test.stored(), before);
}

#[test]
fn case_5_equal_values_and_resent_operations_write_once() {
    let test = Scopes::new();
    let start = test.stored();
    // Bỏ khi chưa có giá trị riêng thì không có gì để ghi.
    test.set(test.story, json!(null));
    assert_eq!(test.stored(), start);

    let op_id = OpId::new();
    let send = |target, value, now| test.send(op_id, target, "lang.default", value, now);
    let done = send(test.volume, json!("en"), 10).unwrap();
    let once = test.stored();
    assert_eq!(once.0.len(), start.0.len() + 1);
    assert_eq!(once.1.len(), start.1.len() + 1);
    assert_eq!(send(test.volume, json!("en"), 11).unwrap(), done);
    test.set(test.volume, json!("en"));
    assert_eq!(test.stored(), once);

    // Sự kiện nêu đúng Truyện, Quyển, khóa và giá trị, không dùng loại của công cụ.
    test.vault
        .read(DbFile::Workspace, |conn| {
            let event: (String, Vec<u8>, Vec<u8>, String, String) = conn.query_row(
                "SELECT event_kind, scope_id, object_id, object_kind, payload
                 FROM core_events ORDER BY seq DESC LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )?;
            assert_eq!(event.0, "scope.setting_changed");
            assert_eq!(event.1, test.story.id().as_bytes());
            assert_eq!(event.2, test.volume.id().as_bytes());
            assert_eq!(event.3, "volume");
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&event.4).unwrap(),
                json!({ "op_id": op_id, "key": "lang.default", "value": "en" })
            );
            Ok(())
        })
        .unwrap();

    // Cùng mã cho giá trị khác, đích khác không phải là gửi lại.
    for (target, value) in [
        (test.volume, json!("fr")),
        (test.volume, json!(null)),
        (test.story, json!("en")),
    ] {
        let error = send(target, value, 12).unwrap_err();
        assert_eq!(error.code, "conflict.state");
    }
    assert_eq!(test.stored(), once);

    // Gửi lại lượt bỏ cũng không có sự kiện thứ hai.
    let clear = OpId::new();
    let send = |now| test.send(clear, test.volume, "lang.default", json!(null), now);
    let cleared = send(13).unwrap();
    let after = test.stored();
    assert_eq!(after.1.len(), once.1.len() + 1);
    assert_eq!(send(14).unwrap(), cleared);
    assert_eq!(test.stored(), after);
}

// Nghiệm thu P-F77 ca 8m: lượt A được gửi lại sau khi lượt B đã đổi giá trị thì không ghi đè, và trả giá trị
// hiện có.
#[test]
fn a_resent_write_never_undoes_a_later_one() {
    let test = Scopes::new();
    let first = OpId::new();
    let send = |now| test.send(first, test.volume, "lang.default", json!("en"), now);
    send(10).unwrap();
    test.set(test.volume, json!("fr"));
    let after = test.stored();
    assert_eq!(
        send(12).unwrap(),
        from("fr", ScopeSource::Scope(test.volume))
    );
    assert_eq!(test.stored(), after);
}

#[test]
fn case_5_a_failed_event_rolls_the_value_back() {
    let test = Scopes::new();
    let before = test.stored();
    test.vault
        .write(DbFile::Workspace, |tx| {
            tx.execute_batch(
                "CREATE TRIGGER test_fail_event BEFORE INSERT ON core_events
                 BEGIN SELECT RAISE(ABORT, 'test event failure'); END",
            )?;
            Ok(())
        })
        .unwrap();
    let error = test.send(OpId::new(), test.story, "lang.default", json!("en"), 9);
    assert_eq!(error.unwrap_err().code, "db.integrity");
    assert_eq!(test.stored(), before);
}

#[test]
fn case_6_archived_scopes_are_refused() {
    let test = Scopes::new();
    test.set(test.story, json!("en"));
    let archive_root = |target: ScopeTarget| {
        let op = ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: target.id(),
            reason: None,
            now: 8,
        };
        test.vault
            .write(DbFile::Workspace, |tx| archive(tx, &op, &[]))
            .unwrap();
        let before = test.stored();
        for value in [json!("fr"), json!(null)] {
            let error = test.send(OpId::new(), target, "lang.default", value, 9);
            assert_eq!(error.unwrap_err().code, "notfound.archived");
        }
        assert_eq!(test.stored(), before);
    };
    archive_root(test.volume);
    archive_root(test.story);
}

// Hợp đồng: đổi thiết lập giữa hai lượt công cụ không chặn hoàn tác lượt trước nó.
#[test]
fn a_setting_change_does_not_block_a_tool_undo() {
    let test = Scopes::new();
    let ScopeTarget::Story(story_id) = test.story else {
        unreachable!()
    };
    let target = ToolsTarget::Story(story_id);
    let before = read_tools(&test.vault, target).unwrap();
    let op_id = OpId::new();
    let send = |op_id, stamp, action| {
        let req = ChangeToolsReq {
            op_id,
            target,
            stamp,
            action,
        };
        change_tools(&test.vault, req, 9)
    };
    let edit = ToolsEdit::Switch {
        module: "m02_wiki".into(),
        on: false,
    };
    send(
        op_id,
        Some(before.stamp.clone()),
        ToolsAction::Apply { edit },
    )
    .unwrap();
    test.set(test.story, json!("en"));
    send(OpId::new(), None, ToolsAction::Undo { op_id }).unwrap();
    assert_eq!(read_tools(&test.vault, target).unwrap().stamp, before.stamp);
    let read = get_scope(&test.vault, test.story).settings["lang.default"].clone();
    assert_eq!(read.value, json!("en"));
}
