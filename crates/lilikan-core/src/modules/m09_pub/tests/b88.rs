//! Ca P-B88 dùng kho và các lượt lưu thật của M9.
use super::*;
use crate::foundation::n2_library::{
    LibProgressConfirmReq, LibProgressGetReq, LibProgressRevokeReq, LibProgressUndoReq,
    ProgressRow, lib_progress_confirm, lib_progress_get,
};

fn put(
    f: &Fixture,
    c: ChapterId,
    s: &str,
    r: PublishedRevision,
    id: OpId,
    t: i64,
) -> Result<Uuid, AppError> {
    let req = LibProgressConfirmReq {
        op_id: id,
        context_id: f.context_id,
        chapter_id: c,
        language_tag: "vi".into(),
        stage_code: s.into(),
        doc_id: Some(r.doc_id),
        revision_id: Some(r.revision_id),
    };
    let confirm = if matches!(s, "ready" | "published") {
        confirm_untargeted
    } else {
        lib_progress_confirm
    };
    Ok(confirm(&f.vault, req, t)?.progress_id)
}
fn remove(f: &Fixture, id: Uuid) -> Result<(), AppError> {
    lib_progress_revoke(
        &f.vault,
        LibProgressRevokeReq {
            op_id: OpId::new(),
            progress_id: id,
        },
        30,
    )
    .map(|_| ())
}
fn get(f: &Fixture, c: ChapterId) -> Vec<ProgressRow> {
    lib_progress_get(
        &f.vault,
        LibProgressGetReq {
            context_id: f.context_id,
            chapter_id: c,
            language_tag: "vi".into(),
        },
    )
    .unwrap()
    .stages
}

// Nghiệm thu P-B88: gửi lại sau khi thay mốc, kể cả yêu cầu khác revision.
#[test]
fn replay_preserves_replacement() {
    let f = Fixture::new();
    let (c, r) = f.chapter();
    let next = f.save(r.doc_id, "Bản sau");
    let op = OpId::new();
    let first = put(&f, c, "draft_done", r, op, 10).unwrap();
    let last = put(&f, c, "draft_done", next, OpId::new(), 20).unwrap();
    let replay = put(&f, c, "draft_done", r, op, 25).unwrap();
    let conflict = put(&f, c, "draft_done", next, op, 26);
    assert_eq!(replay, first);
    assert_eq!(first, Uuid::from_bytes(op.to_bytes()));
    assert_eq!(conflict.unwrap_err().code, "conflict.state");
    let rows = get(&f, c);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].progress_id, last);
    assert_eq!(rows[0].revision_id, Some(next.revision_id));
    f.vault
        .read(DbFile::Workspace, |conn| {
            let values: (i64, i64) = conn.query_row(
                "SELECT count(*),max(revoked_utc_ms) FROM work_progress WHERE chapter_id=?1",
                [c.to_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            assert_eq!(values, (2, rows[0].confirmed_utc_ms));
            Ok(())
        })
        .unwrap();
}

// Nghiệm thu P-B88: hai mốc có đích không được ghi đè khi bật lẫn tắt.
#[test]
fn protects_targeted_history() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    let (c, r) = f.chapter();
    let scope = f.scope(c, target, "vi");
    confirm_readiness(&f.vault, scope, r, 10).unwrap();
    record_publication(&f.vault, scope, &[r], 11).unwrap();
    let before = get(&f, c);
    assert_eq!(before.len(), 2);
    let mut results = Vec::new();
    for enabled in [true, false] {
        if !enabled {
            f.set_enabled(ScopeTarget::Story(f.story_id), false);
        }
        for row in &before {
            results.push((
                enabled,
                "stage_code",
                put(&f, c, &row.stage_code, r, OpId::new(), 20).map(|_| ()),
            ));
            results.push((enabled, "progress_id", remove(&f, row.progress_id)));
        }
    }
    for (enabled, field, result) in results {
        let e = result.unwrap_err();
        if enabled {
            assert_eq!(e.code, "input.invalid");
            assert_eq!(e.fields.unwrap()[0].field, field);
        } else {
            assert_eq!(e.code, "conflict.state");
        }
    }
    assert_eq!(get(&f, c), before);
}

// Nghiệm thu P-B88: công tắc Quyển ưu tiên hơn Truyện, không tạo kho Chương giả.
#[test]
fn untargeted_stages_follow_volume() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    let v = f.volume();
    let (c, r) = f.chapter_in(Some(v));
    f.set_enabled(ScopeTarget::Volume(v), false);
    for s in ["ready", "published", "edited", "draft_done"] {
        put(&f, c, s, r, OpId::new(), 10).unwrap();
    }
    let rows = get(&f, c);
    let id = rows
        .iter()
        .find(|x| x.stage_code == "published")
        .unwrap()
        .progress_id;
    remove(&f, id).unwrap();
    assert_eq!(remove(&f, id).unwrap_err().code, "conflict.state");
    f.set_enabled(ScopeTarget::Volume(v), true);
    assert!(f.summary(target, "vi").backlog.is_empty());
    assert_eq!(
        get(&f, c)
            .iter()
            .map(|x| x.stage_code.as_str())
            .collect::<Vec<_>>(),
        ["draft_done", "edited", "ready"]
    );
    // Nghiệm thu P-M62: bật lại Quyển vẫn gỡ được nhãn không đích.
    let ready = rows.iter().find(|x| x.stage_code == "ready").unwrap();
    remove(&f, ready.progress_id).unwrap();
    assert_eq!(get(&f, c).len(), 2);
}

// Nghiệm thu P-M62: tổng ở đích mặc định giảm một và giữ nguyên sau khi mở lại.
#[test]
fn revokes_published_after_reenabling() {
    let mut f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    assert_eq!(f.default_target(), Some(target));
    let (c, r) = f.chapter();
    let story = ScopeTarget::Story(f.story_id);
    f.set_enabled(story, false);
    let id = put(&f, c, "published", r, OpId::new(), 10).unwrap();
    f.set_enabled(story, true);
    assert_eq!(f.summary(target, "vi").published, 1);
    remove(&f, id).unwrap();
    assert_eq!(remove(&f, id).unwrap_err().code, "conflict.state");
    drop(f.vault);
    f.vault = Vault::open(&f._dir.0).unwrap();
    assert_eq!(f.summary(target, "vi").published, 0);
    assert!(get(&f, c).is_empty());
}

// Nghiệm thu P-M62: hồi quy, xanh trên mã cũ. Lần đăng thật bảo vệ cả ID nhãn cũ.
#[test]
fn protects_publication_recorded_after_reenabling() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    let (c, r) = f.chapter();
    let scope = f.scope(c, target, "vi");
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    let id = put(&f, c, "published", r, OpId::new(), 10).unwrap();
    f.set_enabled(ScopeTarget::Story(f.story_id), true);
    let publication = record_publication(&f.vault, scope, &[r], 20).unwrap();
    let before = get(&f, c);
    let error = remove(&f, id).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, "progress_id");
    assert_eq!(f.publication_ids(scope), [publication]);
    assert_eq!(get(&f, c), before);
}

// Nghiệm thu P-M62: hồi quy, xanh trên mã cũ. Tắt thì gỡ được, bật thì không đặt mới.
#[test]
fn only_confirms_untargeted_when_disabled() {
    let f = Fixture::new();
    let (c, r) = f.chapter();
    for stage in ["ready", "published"] {
        f.set_enabled(ScopeTarget::Story(f.story_id), false);
        let id = put(&f, c, stage, r, OpId::new(), 10).unwrap();
        remove(&f, id).unwrap();
        f.set_enabled(ScopeTarget::Story(f.story_id), true);
        let error = put(&f, c, stage, r, OpId::new(), 40).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "stage_code");
        assert!(get(&f, c).is_empty());
    }
}

fn undo(f: &Fixture, id: Uuid) -> Result<(), AppError> {
    lib_progress_undo(&f.vault, LibProgressUndoReq { progress_id: id }, 40).map(|_| ())
}

// Nghiệm thu P-E11: hoàn tác trả đúng hàng cũ, đúng ngày cũ; lần xác nhận cũ hơn thì không.
#[test]
fn undo_restores_the_replaced_stage() {
    let f = Fixture::new();
    let (c, old) = f.chapter();
    let new = f.save(old.doc_id, "Bản sau");
    put(&f, c, "draft_done", old, OpId::new(), 10).unwrap();
    let before = get(&f, c);
    let last = put(&f, c, "draft_done", new, OpId::new(), 20).unwrap();
    undo(&f, last).unwrap();
    assert_eq!(get(&f, c), before);
    assert_eq!(undo(&f, last).unwrap_err().code, "conflict.state");
    assert_eq!(
        undo(&f, Uuid::new_v4()).unwrap_err().code,
        "notfound.object"
    );
}

// Nghiệm thu P-E11: Đã đăng không đích hoàn tác được; đã có lần đăng thật thì chặn cùng lỗi với
// thu hồi, kể cả khi mốc đã bị thay.
#[test]
fn undo_checks_publishing_like_revoke() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Đích", 4).unwrap();
    let (c, r) = f.chapter();
    let story = ScopeTarget::Story(f.story_id);
    f.set_enabled(story, false);
    let free = put(&f, c, "published", r, OpId::new(), 10).unwrap();
    undo(&f, free).unwrap();
    assert!(get(&f, c).is_empty());

    let id = put(&f, c, "published", r, OpId::new(), 20).unwrap();
    f.set_enabled(story, true);
    record_publication(&f.vault, f.scope(c, target, "vi"), &[r], 30).unwrap();
    let before = get(&f, c);
    for enabled in [true, false] {
        f.set_enabled(story, enabled);
        let (undone, revoked) = (undo(&f, id).unwrap_err(), remove(&f, id).unwrap_err());
        assert_eq!(undone.code, revoked.code);
        assert_eq!(
            undone.code,
            if enabled {
                "input.invalid"
            } else {
                "conflict.state"
            }
        );
        assert_eq!(undone.fields.is_some(), enabled);
    }
    assert_eq!(get(&f, c), before);
}
