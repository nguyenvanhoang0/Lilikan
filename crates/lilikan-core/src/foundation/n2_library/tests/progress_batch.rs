//! Nghiệm thu P-G61: đặt nhãn nhiều Chương một lượt. Tên bộ thử theo số ô của Bảng ca.
use super::{chapter_stages::Fixture, empty_items::archive_item, *};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId},
    },
    foundation::n2_library::progress_batch::CHAPTERS_PER_BATCH,
};

fn request(f: &Fixture, chapters: &[ChapterId], stage: &str) -> LibProgressConfirmManyReq {
    LibProgressConfirmManyReq {
        op_id: OpId::new(),
        context_id: f.context,
        chapter_ids: chapters.to_vec(),
        stage_code: stage.into(),
    }
}

fn undo(f: &Fixture, op_id: OpId, now: i64) -> Result<LibProgressConfirmManyUndoRes, AppError> {
    let req = LibProgressConfirmManyUndoReq {
        target_op_id: op_id,
    };
    lib_progress_confirm_many_undo(f.v(), req, now)
}

fn blocked(f: &Fixture, chapters: &[ChapterId], stage: &str) -> Vec<(ChapterId, String)> {
    let req = LibProgressConfirmManyPreviewReq {
        context_id: f.context,
        chapter_ids: chapters.to_vec(),
        stage_code: stage.into(),
    };
    let blocked = lib_progress_confirm_many_preview(f.v(), req)
        .unwrap()
        .blocked;
    blocked
        .into_iter()
        .map(|chapter| {
            assert_eq!(chapter.title.is_none(), chapter.reason == "missing");
            (chapter.chapter_id, chapter.reason)
        })
        .collect()
}

fn fields(error: AppError) -> Vec<(String, String)> {
    assert_eq!(error.code, "conflict.state");
    let fields = error.fields.unwrap_or_default();
    fields
        .into_iter()
        .map(|field| (field.field, field.reason_key))
        .collect()
}

fn mark_count(f: &Fixture) -> i64 {
    f.v()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row("SELECT count(*) FROM work_progress", [], |r| r.get(0))?)
        })
        .unwrap()
}

/// Nhãn đặt gần nhất, như trang Quyển chọn.
fn current(f: &Fixture, chapter: ChapterId) -> Option<String> {
    let stages = f.row(chapter).stages;
    let latest = stages.into_iter().max_by_key(|row| row.confirmed_utc_ms);
    latest.map(|row| row.stage_code)
}

fn written(f: &Fixture, count: usize) -> Vec<(ChapterId, DocId, Uuid)> {
    (0..count)
        .map(|n| {
            let (chapter, doc) = f.chapter();
            (chapter, doc, f.save(doc, &format!("Chương {n}")))
        })
        .collect()
}

#[test]
fn case_1_labels_sixteen_chapters_and_undo_returns_every_old_label() {
    let f = Fixture::new();
    let chapters = written(&f, 16);
    let ids: Vec<_> = chapters.iter().map(|c| c.0).collect();
    // Nhãn cũ khác nhau: chưa đặt, mức khác, và chính mức này ở bản cũ hơn.
    for (n, (chapter, doc, rev)) in chapters.iter().enumerate() {
        match n % 3 {
            1 => drop(f.confirm(*chapter, "draft_done", "vi", Some((*doc, *rev)), 20)),
            2 => {
                f.confirm(*chapter, "edited", "vi", Some((*doc, *rev)), 20);
                f.save(*doc, "Viết tiếp");
            }
            _ => {}
        }
    }
    let before = f.read();
    let req = request(&f, &ids, "edited");
    let done = lib_progress_confirm_many(f.v(), req.clone(), 30).unwrap();
    assert_eq!(done.batch_id, req.op_id.0);
    for (chapter, ..) in &chapters {
        assert_eq!(current(&f, *chapter).as_deref(), Some("edited"));
        let row = f.row(*chapter);
        let edited = row.stages.iter().find(|s| s.stage_code == "edited");
        assert_eq!(edited.unwrap().revision_id, row.latest_revision_id);
    }
    undo(&f, req.op_id, 40).unwrap();
    assert_eq!(f.read(), before);
    // Hoàn tác lần hai và gửi lại lượt đã hoàn tác: không ghi gì thêm.
    let count = mark_count(&f);
    undo(&f, req.op_id, 50).unwrap();
    assert_eq!(
        lib_progress_confirm_many(f.v(), req.clone(), 60).unwrap(),
        done
    );
    assert_eq!((f.read(), mark_count(&f)), (before, count));
    // Lượt đã hoàn tác không dựng lại nhãn nào, kể cả khi sau đó đã có nhãn mới.
    f.confirm(ids[0], "writing", "vi", None, 70);
    undo(&f, req.op_id, 80).unwrap();
    assert_eq!(current(&f, ids[0]).as_deref(), Some("writing"));
}

fn version_of(f: &Fixture, revision: Uuid) -> Uuid {
    f.v()
        .read(DbFile::Workspace, |conn| {
            let sql = "SELECT version_id FROM doc_revisions WHERE revision_id = ?1";
            Ok(conn.query_row(sql, [revision.as_bytes()], |r| {
                r.get(0).map(Uuid::from_bytes)
            })?)
        })
        .unwrap()
}

/// Bản mà lượt đặt nhãn gắn vào, và nó phải là bản mà lệnh đặt từng Chương nhận từ lượt đọc.
fn batch_target(f: &Fixture, chapter: ChapterId, now: i64) -> Option<Uuid> {
    lib_progress_confirm_many(f.v(), request(f, &[chapter], "edited"), now).unwrap();
    let row = f.row(chapter);
    let mark = row.stages.iter().find(|s| s.stage_code == "edited");
    let attached = mark.unwrap().revision_id;
    assert_eq!(attached, row.latest_revision_id, "both ways share one save");
    attached
}

// Nghiệm thu P-K43 ca 1, 2: v1 là bản chính, viết tiếp ở v2, đặt «Đã biên tập» cho 16 Chương.
#[test]
fn labels_attach_to_the_main_version_not_the_one_being_written() {
    let f = Fixture::new();
    let chapters = written(&f, 16);
    // Chương cuối chỉ có một phiên bản.
    for (_, doc, v1) in &chapters[..15] {
        f.set_main(*doc, version_of(&f, *v1));
        f.new_version(*doc);
        f.save(*doc, "Viết lại ở v2");
    }
    let ids: Vec<_> = chapters.iter().map(|c| c.0).collect();
    assert_eq!(blocked(&f, &ids, "edited"), []);
    lib_progress_confirm_many(f.v(), request(&f, &ids, "edited"), 90).unwrap();
    for (chapter, doc, v1) in &chapters {
        let row = f.row(*chapter);
        assert_eq!(row.latest_revision_id, Some(*v1));
        assert_eq!(row.stages[0].revision_id, Some(*v1));
        assert_eq!(row.stages[0].doc_id, Some(*doc));
    }
}

// Nghiệm thu P-K43 ca 3: bản chính vừa tạo, chưa viết gì.
#[test]
fn an_unwritten_main_version_is_labelled_at_the_save_it_was_split_from() {
    let f = Fixture::new();
    let (chapter, doc, v1) = written(&f, 1)[0];
    let (empty, empty_doc) = f.chapter();
    for doc in [doc, empty_doc] {
        let v2 = f.new_version(doc);
        f.set_main(doc, v2);
    }
    assert_eq!(batch_target(&f, chapter, 90), Some(v1));
    // Tách từ Chương trắng thì vẫn là Chương trống.
    assert_eq!(f.latest(empty), None);
    let named = vec![(empty, "empty".to_owned())];
    assert_eq!(blocked(&f, &[chapter, empty], "edited"), named);
}

// Nghiệm thu P-K43 ca 5: đổi bản chính sang v2 khác chữ thì nhãn cũ thành nhãn của bản khác.
#[test]
fn changing_the_main_version_leaves_the_old_label_behind() {
    let f = Fixture::new();
    let (chapter, doc, v1) = written(&f, 1)[0];
    f.set_main(doc, version_of(&f, v1));
    let v2 = f.new_version(doc);
    let rewritten = f.save(doc, "Viết lại ở v2");
    assert_eq!(batch_target(&f, chapter, 90), Some(v1));
    f.set_main(doc, v2);
    let row = f.row(chapter);
    assert_eq!(row.stages[0].revision_id, Some(v1));
    assert_eq!(row.latest_revision_id, Some(rewritten));
    assert_eq!(batch_target(&f, chapter, 91), Some(rewritten));
}

#[test]
fn case_7_names_every_chapter_that_cannot_take_the_label() {
    let f = Fixture::new();
    let (good, ..) = written(&f, 1)[0];
    let (empty, _) = f.chapter();
    let (archived, ..) = written(&f, 1)[0];
    let shelf = volume(f.v(), f.story);
    let in_volume = chapter(f.v(), f.story, Some(shelf));
    let other_story = story(f.v());
    let foreign = chapter(f.v(), other_story, None);
    f.v()
        .write(DbFile::Workspace, |tx| {
            archive_item(tx, archived.0)?;
            archive_item(tx, shelf.0)
        })
        .unwrap();
    let all = [good, empty, archived, in_volume, foreign];
    let gone = [
        (archived, "archived".to_owned()),
        (in_volume, "archived".to_owned()),
        (foreign, "missing".to_owned()),
    ];
    for stage in ["draft_done", "edited"] {
        let mut expected = vec![(empty, "empty".to_owned())];
        expected.extend(gone.clone());
        assert_eq!(blocked(&f, &all, stage), expected, "{stage}");
        let error = lib_progress_confirm_many(f.v(), request(&f, &all, stage), 30).unwrap_err();
        let named: Vec<_> = expected
            .iter()
            .map(|(id, reason)| (id.0.to_string(), reason.clone()))
            .collect();
        assert_eq!(fields(error), named);
    }
    assert_eq!(mark_count(&f), 0);
    for stage in ["planned", "writing"] {
        assert_eq!(blocked(&f, &all, stage), gone, "{stage}");
        // Bên gọi bỏ các Chương vướng thì phần còn lại ghi được, Chương trống không gắn bản nào.
        lib_progress_confirm_many(f.v(), request(&f, &[good, empty], stage), 40).unwrap();
        let row = f.row(empty);
        let mark = row.stages.iter().find(|s| s.stage_code == stage).unwrap();
        assert_eq!((mark.doc_id, mark.revision_id), (None, None));
    }
}

#[test]
fn the_language_follows_the_main_document_then_the_story() {
    let f = Fixture::new();
    let chapters = written(&f, 2);
    let (bare, _) = f.chapter();
    f.v()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "UPDATE docs SET language_tag = 'en' WHERE doc_id = ?1",
                [chapters[1].1.to_bytes()],
            )?;
            tx.execute(
                "DELETE FROM chapter_docs WHERE chapter_id = ?1",
                [bare.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();
    let ids = [chapters[0].0, chapters[1].0, bare];
    lib_progress_confirm_many(f.v(), request(&f, &ids, "writing"), 30).unwrap();
    let tags: Vec<String> = f
        .v()
        .read(DbFile::Workspace, |conn| {
            let sql = "SELECT language_tag FROM work_progress ORDER BY rowid";
            Ok(conn
                .prepare(sql)?
                .query_map([], |r| r.get(0))?
                .collect::<Result<_, _>>()?)
        })
        .unwrap();
    assert_eq!(tags, ["vi", "en", "vi"]);
}

#[test]
fn case_8_a_newer_label_keeps_the_whole_batch() {
    let f = Fixture::new();
    let chapters = written(&f, 10);
    let ids: Vec<_> = chapters.iter().map(|c| c.0).collect();
    let (seventh, doc, rev) = chapters[6];
    let named = vec![(seventh.0.to_string(), "newer_stage".to_owned())];
    for stage in ["writing", "edited"] {
        let req = request(&f, &ids, "edited");
        lib_progress_confirm_many(f.v(), req.clone(), 30).unwrap();
        let later = f.confirm(seventh, stage, "vi", Some((doc, rev)), 31);
        let before = (f.read(), mark_count(&f));
        assert_eq!(fields(undo(&f, req.op_id, 40).unwrap_err()), named);
        assert_eq!((f.read(), mark_count(&f)), before, "{stage}");
        // Hoàn tác chính nhãn đó thì lượt hoàn tác được.
        f.v()
            .write(DbFile::Workspace, |tx| undo_progress(tx, later, 41))
            .unwrap();
        undo(&f, req.op_id, 42).unwrap();
        assert!(f.read().chapters.iter().all(|row| row.stages.is_empty()));
    }
}

#[test]
fn case_8_a_chapter_undone_alone_does_not_block_the_rest() {
    let f = Fixture::new();
    let chapters = written(&f, 3);
    let ids: Vec<_> = chapters.iter().map(|c| c.0).collect();
    let req = request(&f, &ids, "draft_done");
    lib_progress_confirm_many(f.v(), req.clone(), 30).unwrap();
    let alone = f.row(ids[1]).stages[0].progress_id;
    f.v()
        .write(DbFile::Workspace, |tx| undo_progress(tx, alone, 31))
        .unwrap();
    f.confirm(ids[1], "planned", "vi", None, 32);
    undo(&f, req.op_id, 40).unwrap();
    assert!(f.row(ids[0]).stages.is_empty() && f.row(ids[2]).stages.is_empty());
    assert_eq!(current(&f, ids[1]).as_deref(), Some("planned"));
}

#[test]
fn case_9_one_operation_gives_one_result() {
    let f = Fixture::new();
    let chapters = written(&f, 4);
    let ids: Vec<_> = chapters.iter().map(|c| c.0).collect();
    let req = request(&f, &ids[..3], "edited");
    let done = lib_progress_confirm_many(f.v(), req.clone(), 30).unwrap();
    let before = (f.read(), mark_count(&f));
    let mut again = req.clone();
    again.chapter_ids.reverse();
    assert_eq!(lib_progress_confirm_many(f.v(), again, 31).unwrap(), done);
    let conflicts = [
        LibProgressConfirmManyReq {
            chapter_ids: ids[..2].to_vec(),
            ..req.clone()
        },
        LibProgressConfirmManyReq {
            chapter_ids: ids.clone(),
            ..req.clone()
        },
        LibProgressConfirmManyReq {
            stage_code: "writing".into(),
            ..req.clone()
        },
    ];
    for other in conflicts {
        let error = lib_progress_confirm_many(f.v(), other, 32).unwrap_err();
        assert_eq!(error.code, "conflict.state");
    }
    // Mã lượt và mã nhãn lẻ không dùng chung được, theo cả hai chiều.
    let (chapter_id, doc_id, revision_id) = chapters[0];
    let single = |op_id| LibProgressConfirmReq {
        op_id,
        context_id: f.context,
        chapter_id,
        language_tag: "vi".into(),
        stage_code: "edited".into(),
        doc_id: Some(doc_id),
        revision_id: Some(revision_id),
    };
    let error = lib_progress_confirm(f.v(), single(req.op_id), 33).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    assert_eq!((f.read(), mark_count(&f)), before);
    let used = OpId::new();
    lib_progress_confirm(f.v(), single(used), 34).unwrap();
    let reused = LibProgressConfirmManyReq {
        op_id: used,
        chapter_ids: vec![chapter_id],
        ..req
    };
    let error = lib_progress_confirm_many(f.v(), reused, 35).unwrap_err();
    assert_eq!(error.code, "conflict.state");
    for op_id in [OpId::new(), used] {
        assert_eq!(undo(&f, op_id, 36).unwrap_err().code, "notfound.object");
    }
}

#[test]
fn a_failure_in_the_middle_writes_nothing() {
    let f = Fixture::new();
    let ids: Vec<_> = written(&f, 5).iter().map(|c| c.0).collect();
    let result = f.v().write(DbFile::Workspace, |tx| {
        tx.execute_batch(
            "CREATE TRIGGER stop_third BEFORE INSERT ON work_progress
             WHEN (SELECT count(*) FROM work_progress) = 2
             BEGIN SELECT RAISE(ABORT, 'stop'); END;",
        )?;
        Ok(())
    });
    result.unwrap();
    assert!(lib_progress_confirm_many(f.v(), request(&f, &ids, "edited"), 30).is_err());
    assert_eq!(mark_count(&f), 0);
}

#[test]
fn rejects_lists_and_labels_outside_the_contract() {
    let f = Fixture::new();
    let id = f.chapter().0;
    let many: Vec<_> = (0..=CHAPTERS_PER_BATCH).map(|_| ChapterId::new()).collect();
    for (chapters, stage) in [
        (vec![], "planned"),
        (vec![id, id], "planned"),
        (many.clone(), "planned"),
        (vec![id], "ready"),
        (vec![id], "published"),
        (vec![id], "unknown"),
    ] {
        let error =
            lib_progress_confirm_many(f.v(), request(&f, &chapters, stage), 30).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{stage}");
        let preview = LibProgressConfirmManyPreviewReq {
            context_id: f.context,
            chapter_ids: chapters,
            stage_code: stage.into(),
        };
        let error = lib_progress_confirm_many_preview(f.v(), preview).unwrap_err();
        assert_eq!(error.code, "input.invalid", "{stage}");
    }
    // Đúng trần thì được xét từng Chương.
    assert_eq!(blocked(&f, &many[1..], "planned").len(), CHAPTERS_PER_BATCH);
    let mut lost = request(&f, &[id], "planned");
    lost.context_id = ContextId::new();
    let error = lib_progress_confirm_many(f.v(), lost, 30).unwrap_err();
    assert_eq!(error.code, "notfound.object");

    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
    ));
    let parameters: toml::Table = source.parse().unwrap();
    let limit = parameters["thu_vien"]["nhan_chuong_moi_luot"]["gia_tri"].as_integer();
    assert_eq!(limit, Some(CHAPTERS_PER_BATCH as i64));
}

#[test]
#[ignore = "timing only"]
fn labels_a_full_batch_in_a_long_story() {
    let f = Fixture::new();
    let ids: Vec<_> = written(&f, 1_000).iter().map(|c| c.0).collect();
    let req = request(&f, &ids[..CHAPTERS_PER_BATCH], "edited");
    let start = std::time::Instant::now();
    lib_progress_confirm_many(f.v(), req.clone(), 30).unwrap();
    eprintln!("confirm {CHAPTERS_PER_BATCH}: {:?}", start.elapsed());
    let start = std::time::Instant::now();
    undo(&f, req.op_id, 40).unwrap();
    eprintln!("undo {CHAPTERS_PER_BATCH}: {:?}", start.elapsed());
}
