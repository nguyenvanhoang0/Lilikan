//! Lượt xét lại sau khi nhập gói hoặc bật lại công cụ.
use super::*;

/// Làm lệch cả ba mô-đun mà không mô-đun nào được báo: Quyển ở Lưu trữ, mã của lượt như cũ,
/// không còn việc nào.
fn skew(c: &Case) {
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    c.sql("UPDATE prop_turns SET orphan_code='none', orphan_hidden=0; DELETE FROM review_queue;");
}
fn commit_seq(c: &Case) -> i64 {
    c.number("SELECT commit_seq FROM workspace_marks")
}

// Nghiệm thu P-A84: ca 8, 10.
#[test]
fn recheck_repairs_once_and_then_writes_nothing() {
    let c = Case::new();
    let healthy = commit_seq(&c);
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!(
        commit_seq(&c),
        healthy,
        "a healthy story must not be written"
    );

    skew(&c);
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!((c.open_in("m06_prop"), c.open_in("m07_moc")), (1, 1));
    assert_eq!(
        c.number("SELECT count(*) FROM prop_turns WHERE orphan_code='chapter_archived'"),
        1
    );
    let (seq, rows) = (commit_seq(&c), c.dump());
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!((commit_seq(&c), c.dump()), (seq, rows));

    // Việc thiếu giờ của M5 cũng được dựng lại.
    c.app.call("vault_restore", c.restore(c.volume));
    c.sql("DELETE FROM review_queue");
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!(c.open_in("m05_cal"), 2);
}

// Nghiệm thu P-A84: Bất biến 6, việc đã xong hay đã bỏ qua mà lý do như cũ thì giữ nguyên.
#[test]
fn work_marked_done_stays_done_until_its_reason_changes() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    let resolve = |state: &str| {
        for row in c.rows("SELECT lower(hex(item_id)) FROM review_queue WHERE state='open'") {
            let Stored::Text(item) = &row[0] else {
                unreachable!()
            };
            c.app.call(
                "lib_review_resolve",
                json!({"op_id":op(),"item_id":Uuid::parse_str(item).unwrap(),
                    "expected_state":"open","state":state}),
            );
        }
    };
    resolve("done");
    let all = "SELECT * FROM review_queue ORDER BY dedupe_key";
    let (rows, seq) = (c.rows(all), commit_seq(&c));
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!((c.rows(all), commit_seq(&c)), (rows, seq));

    // Quyển trở lại: các việc của M5 vừa đóng cùng cảnh 2 nay lại thiếu giờ. Đánh dấu rồi xét lại.
    c.app.call("vault_restore", c.restore(c.volume));
    assert_eq!(c.open_in("m05_cal"), 2);
    resolve("done");
    let rows = c.rows(all);
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!(c.rows(all), rows);

    // Lý do khác với lúc đánh dấu thì mở lại.
    c.sql(
        "UPDATE review_queue SET payload=json_set(payload,'$.missing','end')
         WHERE source_part='m05_cal'",
    );
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!(c.open_in("m05_cal"), 1);

    // Mạch kể đổi thật thì vẫn theo luật của mô-đun: mở lại cả việc đã xong.
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    assert_eq!((c.open_in("m06_prop"), c.open_in("m07_moc")), (1, 1));
}

/// Truyện thứ hai trong cùng kho. `Case` thứ hai giữ thư mục tạm rỗng của riêng nó.
fn second_story(c: Case) -> (Case, StoryId) {
    let Case {
        app, root, story, ..
    } = c;
    let mut other = Case::story_in(app, root);
    other.modules();
    (other, story)
}

// Nghiệm thu P-A84: ca 8. Truyện lỗi không chặn Truyện sau, ngữ cảnh Thư viện không bị đụng tới.
#[test]
fn a_broken_story_does_not_stop_the_next_one() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    let (c, broken) = second_story(c);
    skew(&c);
    c.sql(&format!(
        "CREATE TRIGGER refuse_review BEFORE INSERT ON review_queue
         WHEN lower(hex(NEW.scope_id))='{}' BEGIN SELECT RAISE(ABORT,'probe'); END;",
        broken.0.simple()
    ));
    let missing = StoryId(Uuid::new_v4());
    recheck_stories(&c.vault(), &[broken, missing, c.story]);
    let of = |story: StoryId| {
        c.number(&format!(
            "SELECT count(*) FROM review_queue WHERE lower(hex(scope_id))='{}'",
            story.0.simple()
        ))
    };
    assert_eq!((of(broken), of(c.story)), (0, 2));
    c.sql("DROP TRIGGER refuse_review");
    recheck_stories(&c.vault(), &[broken]);
    assert_eq!(of(broken), 2);
}

// Nghiệm thu P-A84: Hợp đồng, kho chỉ đọc thì bỏ qua.
#[test]
fn a_read_only_vault_is_left_alone() {
    let c = Case::new();
    skew(&c);
    c.sql(
        "INSERT INTO vault_capabilities
         (capability_key, owner_part, format_version, need_to_write, first_app_version, added_utc_ms)
         VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
    );
    c.app.state().close_vault();
    c.app.open_vault();
    assert!(c.vault().is_read_only());
    recheck_stories(&c.vault(), &[c.story]);
    assert_eq!(c.number("SELECT count(*) FROM review_queue"), 0);
}

fn package(c: &Case) -> PathBuf {
    let base = c.root.path().join("packages");
    std::fs::create_dir(&base).unwrap();
    let request = CaptureRequest {
        destination: &base,
        job_id: Uuid::new_v4(),
        scope: PackageScope::Story(c.story.0),
        history: HistoryPolicy::Full,
        policy_version: 1,
        config_version: 1,
    };
    let (codecs, _) = crate::backup::package_codecs().unwrap();
    capture_package(&c.vault(), &request, &codecs, || false)
        .unwrap()
        .directory
}

// Nghiệm thu P-A84: ca 8, 12, 13. Nhập lại chính gói của Truyện khi kho còn một Truyện khác.
#[test]
fn an_import_rechecks_only_the_story_it_brought() {
    let c = Case::new();
    c.app.call("lib_volume_delete", c.delete_volume("archive"));
    c.sql("UPDATE review_queue SET state='done', resolved_utc_ms=7 WHERE source_part='m07_moc'");
    let Case { app, root, .. } = c;
    let mut c = Case::story_in(app, root);
    // Gói chụp trước khi có mệnh đề, nên lượt nhập không mang việc nào của M6.
    let package = package(&c);
    let elsewhere = "SELECT q.* FROM review_queue q JOIN contexts x USING(context_id)
         WHERE x.context_id<>(SELECT context_id FROM contexts WHERE context_kind='main'
                              ORDER BY rowid DESC LIMIT 1) ORDER BY q.dedupe_key";
    let other = c.rows(elsewhere);
    assert!(!other.is_empty());
    c.modules();
    // Hai giá trị cùng chỗ do tác giả tự ghi, và một lượt lệch mã.
    let profile = c.fact("Chợ Đêm", 1, 3);
    c.record(profile, "Bến Gió", 1, 3);
    c.sql(
        "UPDATE prop_turns SET orphan_code='scene_deleted'
         WHERE context_id=(SELECT context_id FROM contexts WHERE context_kind='main'
                           ORDER BY rowid DESC LIMIT 1)",
    );
    let lost = "SELECT count(*) FROM prop_turns WHERE orphan_code='scene_deleted'";
    assert_eq!(c.number(lost), 2);

    let job = Uuid::new_v4();
    c.app.call(
        "vault_import",
        json!({"op_id":job,"package_path":package,"decisions":{},"allow_partial":false}),
    );
    let done = finish(&c.app, job);
    assert_eq!(done["phase"], "done", "{done}");
    assert_eq!(c.number(lost), 0);
    assert_eq!(c.open_in("m07_moc"), 0);
    assert_eq!(c.rows(elsewhere), other);
}

// Nghiệm thu P-A84: Bất biến 5, chỉ Truyện mà gói vừa ghi.
#[test]
fn only_stories_written_by_the_package_are_chosen() {
    use crate::import_export::imported_stories;
    use lilikan_core::foundation::n1_vault::import::{ImportDecision, ImportRequest};

    let [original, copy, other] = [(); 3].map(|()| StoryId(Uuid::new_v4()));
    let known = [original, other];
    let shelf = vec![original, copy, other];
    let choose = |scope, decision: Option<ImportDecision>| {
        let request = ImportRequest {
            decisions: decision
                .map(|kind| (original.0, kind))
                .into_iter()
                .collect(),
            allow_partial: false,
        };
        imported_stories(&known, shelf.clone(), scope, &request)
    };
    let story = PackageScope::Story(original.0);
    assert_eq!(choose(story, Some(ImportDecision::Copy)), [copy]);
    assert_eq!(choose(story, None), [original, copy]);
    assert_eq!(choose(PackageScope::LibraryItem(other.0), None), [copy]);
    assert_eq!(choose(PackageScope::Library, None), shelf);
}

// Nghiệm thu P-E04: lượt làm một công cụ của Truyện bật lên thì xét lại Truyện đó; xem trước và lượt chỉ tắt thì không.
#[test]
fn turning_a_tool_on_rechecks_the_story() {
    let c = Case::new();
    let target = json!({"kind":"story","id":c.story});
    let send = |action: Value| {
        let stamp = c.app.call("cfg_tools_get", json!({"target":target}))["stamp"].clone();
        let op_id = op();
        c.app.call(
            "cfg_tools_change",
            json!({"op_id":op_id,"target":target,"stamp":stamp,"action":action}),
        );
        op_id
    };
    let switch = |kind: &str, module: &str, on: bool| json!({"kind":kind,"edit":{"kind":"switch","module":module,"on":on}});
    let open = || (c.open_in("m06_prop"), c.open_in("m07_moc"));

    let off = send(switch("apply", "m06_prop", false));
    skew(&c);
    send(switch("apply", "m01_idea", false));
    send(switch("preview", "m06_prop", true));
    assert_eq!(open(), (0, 0));
    send(json!({"kind":"undo","op_id":off}));
    assert_eq!(open(), (1, 1));

    send(switch("apply", "m06_prop", false));
    c.sql("DELETE FROM review_queue");
    send(switch("apply", "m06_prop", true));
    assert_eq!(open(), (1, 1));
}
