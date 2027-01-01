//! Nghiệm thu P-G61. Tên bộ thử theo số ô của Bảng ca; trường mới đọc qua JSON để chạy được trên mã cũ.
use super::{
    g22::{DAY, DEC_1, HOUR, add_many, batch_req, one, page, record, setup, void, write},
    *,
};
use crate::foundation::{
    n2_library::{LibProgressConfirmReq, lib_progress_confirm},
    n4_versions::{VerSetMainReq, ver_set_main},
};
use serde_json::Value;

/// Cặp của một Chương; `target` trống là mốc không đích.
fn pair(f: &Fixture, chapter: ChapterId, target: Option<Uuid>) -> Value {
    let page = json!(page(f));
    let pairs = page["chapter_targets"].as_array().cloned();
    pairs
        .unwrap_or_default()
        .into_iter()
        .find(|p| p["chapter_id"] == json!(chapter) && p["target_id"] == json!(target))
        .unwrap_or_default()
}

fn after_published(f: &Fixture, scope: PublicationScope<'_>) -> Value {
    pair(f, scope.chapter_id, Some(scope.target_id))["edited_after_published"].clone()
}

fn after_ready(f: &Fixture, scope: PublicationScope<'_>) -> Value {
    pair(f, scope.chapter_id, Some(scope.target_id))["edited_after_ready"].clone()
}

fn execute(f: &Fixture, sql: &str) {
    f.vault
        .write(DbFile::Workspace, |tx| Ok(tx.execute_batch(sql)?))
        .unwrap();
}

#[test]
fn case_1_lists_exactly_the_chapters_edited_after_publishing() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let chapters: Vec<_> = (0..41).map(|_| f.chapter()).collect();
    for (chapter, rev) in &chapters {
        record(&f, f.scope(*chapter, target, "vi"), Some(*rev), 10, 10);
    }
    let edited = || -> Vec<usize> {
        let page = json!(page(&f));
        let pairs = page["chapter_targets"].as_array().unwrap();
        assert_eq!(pairs.len(), 41);
        let changed = |p: &&Value| p["edited_after_published"] == "yes";
        pairs
            .iter()
            .filter(changed)
            .map(|p| {
                let same = |(id, _): &(ChapterId, _)| json!(id) == p["chapter_id"];
                chapters.iter().position(same).unwrap() + 1
            })
            .collect()
    };
    for number in [3, 12, 20, 33, 41] {
        f.save(chapters[number - 1].1.doc_id, "Đã sửa một câu");
    }
    assert_eq!(edited(), [3, 12, 20, 33, 41]);
    // Hoàn tác câu đó về đúng bản đã đăng thì hết dấu, dù số lần lưu đã khác.
    f.save(chapters[19].1.doc_id, "Bản v2");
    assert_eq!(edited(), [3, 12, 33, 41]);
}

#[test]
fn case_2_compares_the_working_version_with_the_latest_publication() {
    let (f, scope, v1) = setup();
    // Giữ v1 làm bản chính: bản đem so vẫn là bản đang viết.
    let version: Uuid = f
        .vault
        .read(DbFile::Workspace, |conn| {
            let sql = "SELECT version_id FROM doc_revisions WHERE revision_id = ?1";
            Ok(conn.query_row(sql, [v1.revision_id.as_bytes()], |r| {
                r.get(0).map(Uuid::from_bytes)
            })?)
        })
        .unwrap();
    let keep = VerSetMainReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        doc_id: v1.doc_id,
        expected_rev: v1.revision_id,
        version_id: Some(version),
    };
    ver_set_main(&f.vault, keep, 5).unwrap();
    record(&f, scope, Some(v1), 10, 10);
    f.fork_version(v1, 20);
    assert_eq!(after_published(&f, scope), "no");
    let v2 = f.save(v1.doc_id, "Viết lại ở v2");
    assert_eq!(after_published(&f, scope), "yes");
    let second = record(&f, scope, Some(v2), 30, 30);
    assert_eq!(after_published(&f, scope), "no");
    // Bỏ lần ghi nhầm thì so lại với lần trước đó.
    void(&f, one(second), 40).unwrap();
    assert_eq!(after_published(&f, scope), "yes");
}

#[test]
fn case_3_says_unknown_when_the_published_text_is_not_known() {
    let (f, scope, v1) = setup();
    let first = record(&f, scope, None, 10, 10);
    assert_eq!(after_published(&f, scope), "unknown");
    void(&f, one(first), 11).unwrap();
    record(&f, scope, Some(v1), 12, 12);
    f.fork_version(v1, 20);
    assert_eq!(after_published(&f, scope), "no");
    // Nội dung không còn: xem trong một giao dịch sẽ bỏ, vì khóa ngoại không cho lưu trạng thái này.
    let mut seen = Value::Null;
    let rolled_back: Result<(), AppError> = f.vault.write(DbFile::Workspace, |tx| {
        tx.execute_batch("PRAGMA defer_foreign_keys = ON; DELETE FROM content_blobs;")?;
        seen = json!(super::super::snapshot::read(tx, f.context_id)?);
        Err(AppError::new("conflict.state"))
    });
    assert!(rolled_back.is_err());
    let flags = &seen["chapter_targets"][0];
    assert_eq!(flags["edited_after_published"], "unknown");
    for lost in ["lifecycle = 'purged_stub'", "presence = 'missing'"] {
        execute(
            &f,
            &format!(
                "UPDATE objects SET {lost} WHERE object_id IN
                 (SELECT version_id FROM doc_versions WHERE version_no = 1)"
            ),
        );
        assert_eq!(after_published(&f, scope), "unknown", "{lost}");
        execute(
            &f,
            "UPDATE objects SET lifecycle = 'active', presence = 'present' WHERE kind = 'doc_version'",
        );
    }
}

#[test]
fn case_4_writing_on_after_the_ready_mark_is_reported_with_the_confirmed_save() {
    let (f, scope, v1) = setup();
    let named = ver_create(
        &f.vault,
        VerCreateReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            doc_id: v1.doc_id,
            expected_rev: v1.revision_id,
            source_revision_id: None,
            label: Some("Bản gửi biên tập".into()),
        },
        5,
    )
    .unwrap();
    write(&f, v1.doc_id, &[(1, "auto", DEC_1)]);
    let confirmed = PublishedRevision {
        doc_id: v1.doc_id,
        revision_id: Uuid::from_u128(1),
    };
    confirm_readiness(&f.vault, scope, confirmed, DEC_1 + 1).unwrap();
    assert_eq!(after_ready(&f, scope), "no");
    // Hai phút sau, cùng buổi và cùng phiên bản.
    write(&f, v1.doc_id, &[(2, "auto", DEC_1 + 120_000)]);
    let row = pair(&f, scope.chapter_id, Some(scope.target_id));
    assert_eq!(row["edited_after_ready"], "yes");
    assert_eq!(row["edited_after_published"], "no");
    assert_eq!(row["ready_saved_utc_ms"], DEC_1);
    assert_eq!(row["ready_version_no"], named.version_no);
    assert_eq!(row["ready_version_label"], "Bản gửi biên tập");
}

#[test]
fn case_4_marks_without_a_target_carry_the_same_flags() {
    let (f, scope, rev) = setup();
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    for stage in ["ready", "published"] {
        let req = LibProgressConfirmReq {
            op_id: OpId::new(),
            context_id: f.context_id,
            chapter_id: scope.chapter_id,
            language_tag: "vi".into(),
            stage_code: stage.into(),
            doc_id: Some(rev.doc_id),
            revision_id: Some(rev.revision_id),
        };
        confirm_untargeted(&f.vault, req, 10).unwrap();
    }
    let row = pair(&f, scope.chapter_id, None);
    assert_eq!(row["edited_after_ready"], "no");
    assert_eq!(row["edited_after_published"], "no");
    f.save(rev.doc_id, "Viết thêm");
    let row = pair(&f, scope.chapter_id, None);
    assert_eq!(row["edited_after_ready"], "yes");
    assert_eq!(row["edited_after_published"], "yes");
}

#[test]
fn turning_publishing_off_merges_the_targets_of_a_chapter() {
    let (f, scope, v1) = setup();
    record(&f, scope, Some(v1), 10, 10);
    let v2 = f.save(v1.doc_id, "v2");
    let other = create_target(&f.vault, f.story_id, "Diễn đàn", 11).unwrap();
    set_default_target(&f.vault, other).unwrap();
    let second = f.scope(scope.chapter_id, other, "vi");
    record(&f, second, Some(v2), 20, 20);
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let pairs = json!(page(&f))["chapter_targets"].clone();
    assert_eq!(pairs.as_array().map(Vec::len), Some(1));
    // Lần đăng gần nhất trong mọi nơi là v2, đúng bản đang viết.
    assert_eq!(pairs[0]["target_id"], Value::Null);
    assert_eq!(pairs[0]["edited_after_published"], "no");
}

#[test]
fn case_5_only_the_text_and_its_formatting_count() {
    use crate::foundation::n2_library::{LibChapterUpdateReq, lib_chapter_update};
    let (f, scope, rev) = setup();
    record(&f, scope, Some(rev), 10, 10);
    let rename = json!({"op_id": OpId::new(), "story_id": f.story_id,
                        "chapter_id": scope.chapter_id, "title": "Tên mới"});
    let rename: LibChapterUpdateReq = serde_json::from_value(rename).unwrap();
    lib_chapter_update(&f.vault, rename, 20).unwrap();
    execute(
        &f,
        "INSERT INTO chapter_notes (note_id, context_id, chapter_id, body, created_utc_ms, updated_utc_ms)
         SELECT randomblob(16), context_id, chapter_id, 'Xem lại', 5, 5 FROM chapter_placements",
    );
    assert_eq!(after_published(&f, scope), "no");
    let bold = json!([{"type":"text","text":"Bản v2","marks":[{"type":"bold"}]}]);
    let target = DocTarget {
        context_id: f.context_id,
        doc_id: rev.doc_id,
    };
    f.save_nodes(target, bold, SaveKind::Auto);
    assert_eq!(after_published(&f, scope), "yes");
}

#[test]
fn case_6_each_target_answers_for_itself() {
    let (f, scope, v1) = setup();
    record(&f, scope, Some(v1), 10, 10);
    let v2 = f.save(v1.doc_id, "v2");
    let other = create_target(&f.vault, f.story_id, "Diễn đàn", 11).unwrap();
    set_default_target(&f.vault, other).unwrap();
    let second = f.scope(scope.chapter_id, other, "vi");
    record(&f, second, Some(v2), 20, 20);
    assert_eq!(after_published(&f, scope), "yes");
    assert_eq!(after_published(&f, second), "no");
}

#[test]
fn a_chapter_taken_down_has_no_publication_to_compare() {
    let (f, scope, rev) = setup();
    let id = f.append_publication(scope, 1, None, "publish", 10, Some(rev));
    f.append_publication(scope, 2, Some(id), "unpublish", 20, None);
    f.save(rev.doc_id, "Viết tiếp");
    assert_eq!(json!(page(&f))["chapter_targets"], json!([]));
}

#[test]
fn reading_flags_changes_nothing_and_opens_no_task() {
    let (f, scope, rev) = setup();
    record(&f, scope, Some(rev), 10, 10);
    f.save(rev.doc_id, "Đã sửa");
    let counts = || -> (i64, i64, i64) {
        f.vault
            .read(DbFile::Workspace, |conn| {
                let sql = "SELECT (SELECT count(*) FROM review_queue), (SELECT count(*) FROM work_progress),
                                  (SELECT count(*) FROM core_events)";
                Ok(conn.query_row(sql, [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?)
            })
            .unwrap()
    };
    let before = counts();
    assert_eq!(after_published(&f, scope), "yes");
    assert_eq!(counts(), before);
}

#[test]
fn case_7b_labels_do_not_touch_the_published_sign() {
    let (f, scope, rev) = setup();
    record(&f, scope, Some(rev), 10, 10);
    let req = LibProgressConfirmReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        chapter_id: scope.chapter_id,
        language_tag: "vi".into(),
        stage_code: "writing".into(),
        doc_id: None,
        revision_id: None,
    };
    lib_progress_confirm(&f.vault, req, 20).unwrap();
    let chapter = &page(&f).chapters[0];
    assert_eq!(chapter.stage.as_deref(), Some("writing"));
    assert_eq!(chapter.published, Some(true));
}

#[test]
fn case_10_statement_count_does_not_follow_the_chapters() {
    use rusqlite::trace::{TraceEvent, TraceEventCodes};
    use std::sync::atomic::{AtomicUsize, Ordering};
    static STATEMENTS: AtomicUsize = AtomicUsize::new(0);
    fn hook(event: TraceEvent<'_>) {
        if matches!(event, TraceEvent::Stmt(..)) {
            STATEMENTS.fetch_add(1, Ordering::Relaxed);
        }
    }
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let add = |count: usize| {
        for _ in 0..count {
            let (chapter, rev) = f.chapter();
            record(&f, f.scope(chapter, target, "vi"), Some(rev), 10, 10);
        }
    };
    let statements = || {
        f.vault
            .read(DbFile::Workspace, |conn| {
                STATEMENTS.store(0, Ordering::Relaxed);
                conn.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(hook));
                let page = super::super::snapshot::read(conn, f.context_id);
                conn.trace_v2(TraceEventCodes::empty(), None);
                let pairs = json!(page?)["chapter_targets"].as_array().map(Vec::len);
                Ok((pairs, STATEMENTS.load(Ordering::Relaxed)))
            })
            .unwrap()
    };
    add(2);
    let (pairs, few) = statements();
    assert_eq!(pairs, Some(2));
    add(20);
    assert_eq!(statements(), (Some(22), few));
}

#[test]
fn case_11_an_update_batch_takes_only_chapters_already_published() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Blog", 3).unwrap();
    let chapters: Vec<_> = (0..31).map(|_| f.chapter()).collect();
    for (chapter, rev) in &chapters[..30] {
        record(&f, f.scope(*chapter, target, "vi"), Some(*rev), 10, 10);
    }
    let edited: Vec<_> = chapters
        .iter()
        .map(|(chapter, rev)| (*chapter, f.save(rev.doc_id, "Bản sửa")))
        .collect();
    let mut req = batch_req(&f, target, &edited);
    // Vắng cờ thì như trước: 30 Chương đã đăng bị nêu tên.
    let plain = add_many(&f, &req).unwrap();
    assert_eq!(plain["chapters"].as_array().map(Vec::len), Some(30));
    req["is_update"] = json!(true);
    let blocked = add_many(&f, &req).unwrap();
    assert_eq!(blocked["kind"], "blocked");
    let named = blocked["chapters"].as_array().unwrap();
    assert_eq!(named.len(), 1);
    assert_eq!(named[0]["chapter_id"], json!(chapters[30].0));
    assert!(named[0]["title"].is_string());
    assert_eq!(page(&f).records.len(), 30);

    req["items"].as_array_mut().unwrap().pop();
    for _ in 0..2 {
        let done = add_many(&f, &req).unwrap();
        assert_eq!(done, json!({"kind": "recorded", "batch_id": req["op_id"]}));
    }
    let records = page(&f).records;
    assert_eq!(records.len(), 60);
    assert!(records.iter().all(|r| r.record_kind == "publish"));
    let pairs = json!(page(&f))["chapter_targets"].clone();
    let pairs = pairs.as_array().unwrap();
    assert!(pairs.iter().all(|p| p["edited_after_published"] == "no"));
    // Chương không có trong Truyện không có tên để nêu.
    let mut wrong = req.clone();
    wrong["op_id"] = json!(OpId::new());
    wrong["items"][0]["chapter_id"] = json!(Uuid::new_v4());
    assert_eq!(add_many(&f, &wrong).unwrap_err().code, "notfound.object");
}

#[test]
fn case_12_the_imported_save_is_always_listed() {
    let (f, scope, rev) = setup();
    write(
        &f,
        rev.doc_id,
        &[
            (1, "import", DEC_1),
            (2, "auto", DEC_1 + 600_000),
            (3, "auto", DEC_1 + 1_200_000),
        ],
    );
    let saves = || {
        let page = json!(page(&f));
        let chapters = page["chapters"].as_array().unwrap();
        let same = |c: &&Value| c["chapter_id"] == json!(scope.chapter_id);
        chapters.iter().find(same).unwrap()["saves"].clone()
    };
    let listed = saves();
    assert_eq!(listed[0]["revision_id"], json!(Uuid::from_u128(3)));
    assert_eq!(listed[0]["imported"], false);
    assert_eq!(listed[1]["revision_id"], json!(Uuid::from_u128(1)));
    assert_eq!(listed[1]["imported"], true);
    // Quá trần số bản vẫn còn mốc nhập, ở cuối.
    let later: Vec<_> = (10..150)
        .map(|n| (n as u128, "auto", DEC_1 + n * 5 * HOUR + DAY))
        .collect();
    write(&f, rev.doc_id, &later);
    let listed = saves();
    let listed = listed.as_array().unwrap();
    assert_eq!(listed.len(), 101);
    assert_eq!(listed[100]["revision_id"], json!(Uuid::from_u128(1)));
}

#[test]
fn case_9_a_read_only_vault_previews_but_labels_nothing() {
    use crate::foundation::n2_library::{
        LibProgressConfirmManyReq, LibProgressConfirmManyUndoReq, lib_progress_confirm_many,
        lib_progress_confirm_many_preview, lib_progress_confirm_many_undo,
    };
    let (mut f, scope, _) = setup();
    let req = |op_id| LibProgressConfirmManyReq {
        op_id,
        context_id: scope.context_id,
        chapter_ids: vec![scope.chapter_id],
        stage_code: "edited".into(),
    };
    let done = OpId::new();
    lib_progress_confirm_many(&f.vault, req(done), 10).unwrap();
    f.reopen_read_only();
    let preview = json!(req(OpId::new()));
    let preview =
        lib_progress_confirm_many_preview(&f.vault, serde_json::from_value(preview).unwrap());
    assert!(preview.unwrap().blocked.is_empty());
    let undo = LibProgressConfirmManyUndoReq { target_op_id: done };
    for error in [
        lib_progress_confirm_many(&f.vault, req(OpId::new()), 20).unwrap_err(),
        lib_progress_confirm_many_undo(&f.vault, undo, 20).unwrap_err(),
    ] {
        assert_eq!(error.code, "vault.read_only");
    }
    assert_eq!(page(&f).chapters[0].stage.as_deref(), Some("edited"));
}
