//! Ca P-B55: `op_id` là ID bền của đích, mốc sẵn sàng và lần đăng.
use super::*;
use crate::{foundation::n2_library::LibProgressConfirmReq, modules::m09_pub};

const VI: &str = "vi";

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code
}

// Đếm mọi hàng M9 và mốc N2, kể cả mốc đã thu hồi, để thấy lượt gửi lại có ghi hay không.
fn rows(f: &Fixture) -> [i64; 5] {
    f.vault
        .read(DbFile::Workspace, |conn| {
            let count = |sql: &str| conn.query_row(sql, [], |row| row.get(0));
            Ok([
                count("SELECT count(*) FROM pub_targets")?,
                count("SELECT count(*) FROM pub_readiness")?,
                count("SELECT count(*) FROM pub_records")?,
                count("SELECT count(*) FROM pub_record_revisions")?,
                count("SELECT count(*) FROM work_progress")?,
            ])
        })
        .unwrap()
}

fn current(f: &Fixture, chapter: ChapterId, stage: &str) -> Vec<(Uuid, i64)> {
    f.vault
        .read(DbFile::Workspace, |conn| {
            current_progress(conn, f.context_id, chapter, VI)
        })
        .unwrap()
        .into_iter()
        .filter(|row| row.stage_code == stage)
        .map(|row| (row.progress_id, row.confirmed_utc_ms))
        .collect()
}

// Nghiệm thu P-B55: xác nhận A, xác nhận B, gửi lại A trả ID của A và B vẫn hiện hành.
#[test]
fn readiness_replay_keeps_the_later_confirmation() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "Wattpad", 3).unwrap();
    let (chapter, a) = f.chapter();
    let b = f.save(a.doc_id, "Bản sau");
    let scope = f.scope(chapter, target, VI);
    let (op_a, op_b) = (OpId::new(), OpId::new());
    let confirm = |op, rev, now| m09_pub::confirm_readiness(&f.vault, op, scope, rev, now);
    assert_eq!(confirm(op_a, a, 10).unwrap(), op_a.0);
    assert_eq!(confirm(op_b, b, 20).unwrap(), op_b.0);
    let before = rows(&f);
    assert_eq!(confirm(op_a, a, 30).unwrap(), op_a.0);
    assert_eq!(code(confirm(op_a, b, 31)), "conflict.state");
    assert_eq!(current(&f, chapter, "ready"), [(op_b.0, 20)]);
    // Mốc đã thu hồi vẫn là đã có, gửi lại không làm sống lại.
    revoke_readiness(&f.vault, op_b.0, 40).unwrap();
    assert_eq!(confirm(op_b, b, 50).unwrap(), op_b.0);
    assert!(current(&f, chapter, "ready").is_empty());
    assert_eq!(rows(&f), before);
}

// Nghiệm thu P-B55: mốc không đích, hoặc đích khác, là khác nội dung.
#[test]
fn readiness_replay_compares_the_target() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let other = create_target(&f.vault, f.story_id, "B", 4).unwrap();
    let (chapter, rev) = f.chapter();
    let confirm = |op, target| {
        m09_pub::confirm_readiness(&f.vault, op, f.scope(chapter, target, VI), rev, 20)
    };
    let story = ScopeTarget::Story(f.story_id);
    f.set_enabled(story, false);
    let untargeted = OpId::new();
    confirm_untargeted(
        &f.vault,
        LibProgressConfirmReq {
            op_id: untargeted,
            context_id: f.context_id,
            chapter_id: chapter,
            language_tag: VI.into(),
            stage_code: "ready".into(),
            doc_id: Some(rev.doc_id),
            revision_id: Some(rev.revision_id),
        },
        10,
    )
    .unwrap();
    f.set_enabled(story, true);
    assert_eq!(code(confirm(untargeted, target)), "conflict.state");
    let op = OpId::new();
    confirm(op, target).unwrap();
    let before = rows(&f);
    set_default_target(&f.vault, other).unwrap();
    assert_eq!(code(confirm(op, other)), "conflict.state");
    // Tra `op_id` trước mọi phần kiểm: đích thôi mặc định và tính năng đã tắt vẫn trả ID cũ.
    f.set_enabled(story, false);
    assert_eq!(confirm(op, target).unwrap(), op.0);
    assert_eq!(rows(&f), before);
}

// Nghiệm thu P-B55: gửi lại đích so Truyện và tên đang lưu.
#[test]
fn target_replay_compares_the_stored_name() {
    let f = Fixture::new();
    let op = OpId::new();
    let create = |op, story, name: &str| m09_pub::create_target(&f.vault, op, story, name, 3);
    assert_eq!(create(op, f.story_id, "Wattpad").unwrap(), op.0);
    let before = rows(&f);
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    assert_eq!(create(op, f.story_id, "Wattpad").unwrap(), op.0);
    assert_eq!(code(create(op, f.story_id, "Khác")), "conflict.state");
    assert_eq!(
        code(create(op, StoryId(Uuid::new_v4()), "Wattpad")),
        "conflict.state"
    );
    // `op_id` đã là ID của một Truyện.
    let story_op = OpId(f.story_id.0);
    assert_eq!(
        code(create(story_op, f.story_id, "Wattpad")),
        "conflict.state"
    );
    f.set_enabled(ScopeTarget::Story(f.story_id), true);
    rename_target(&f.vault, op.0, "Đổi tên").unwrap();
    assert_eq!(code(create(op, f.story_id, "Wattpad")), "conflict.state");
    assert_eq!(rows(&f), before);
    assert_eq!(
        default_target(&f.vault, f.story_id).unwrap().unwrap().name,
        "Đổi tên"
    );
}

// Nghiệm thu P-B55: gửi lại lần đăng không sinh mốc Đã đăng thứ hai, khác một trường là xung đột.
#[test]
fn publication_replay_compares_every_field() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let other = create_target(&f.vault, f.story_id, "B", 4).unwrap();
    let (chapter, rev) = f.chapter();
    let (other_chapter, _) = f.chapter();
    let next = f.save(rev.doc_id, "Bản sau");
    let translation = f.save(f.attach_doc(chapter, VI), "Bản kèm");
    let scope = f.scope(chapter, target, VI);
    let revisions = [rev, translation];
    let original = NewPublication {
        scope,
        revisions: &revisions,
        published_utc_ms: 15,
        tz_offset_min: 0,
        published_link: Some("https://example.com/1"),
    };
    let op = OpId::new();
    let add = |publication: &NewPublication<'_>| {
        m09_pub::record_publication(&f.vault, op, publication, 20)
    };
    assert_eq!(add(&original).unwrap(), op.0);
    let before = rows(&f);
    assert_eq!(current(&f, chapter, "published").len(), 1);
    assert_eq!(add(&original).unwrap(), op.0);
    let changed = [
        NewPublication {
            scope: f.scope(other_chapter, target, VI),
            ..original
        },
        NewPublication {
            scope: f.scope(chapter, other, VI),
            ..original
        },
        NewPublication {
            scope: f.scope(chapter, target, "en"),
            ..original
        },
        NewPublication {
            published_utc_ms: 16,
            ..original
        },
        // Ngày tương lai cũng phải báo trùng trước khi kiểm.
        NewPublication {
            published_utc_ms: 99,
            ..original
        },
        NewPublication {
            published_link: None,
            ..original
        },
        NewPublication {
            revisions: &[],
            ..original
        },
        NewPublication {
            revisions: &[rev],
            ..original
        },
        NewPublication {
            revisions: &[translation, rev],
            ..original
        },
        NewPublication {
            revisions: &[next, translation],
            ..original
        },
    ];
    for (index, publication) in changed.iter().enumerate() {
        assert_eq!(code(add(publication)), "conflict.state", "case {index}");
    }
    f.set_enabled(ScopeTarget::Story(f.story_id), false);
    assert_eq!(add(&original).unwrap(), op.0);
    assert_eq!(rows(&f), before);
}

// Nghiệm thu P-B55: lần đăng gửi trống mà nay đã gắn bản thì gửi lại là xung đột.
#[test]
fn publication_replay_after_binding_conflicts() {
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let request = NewPublication {
        scope: f.scope(chapter, target, VI),
        revisions: &[],
        published_utc_ms: 15,
        tz_offset_min: 0,
        published_link: None,
    };
    let op = OpId::new();
    let add = || m09_pub::record_publication(&f.vault, op, &request, 20);
    add().unwrap();
    assert_eq!(add().unwrap(), op.0);
    bind_publication(&f.vault, op.0, &[rev], 30).unwrap();
    let before = rows(&f);
    assert_eq!(code(add()), "conflict.state");
    assert_eq!(rows(&f), before);
}

// Nghiệm thu P-B55: ngày và liên kết do tác giả nhập, mốc Đã đăng lấy giờ ghi, ngày mai bị từ chối.
#[test]
fn publication_keeps_the_entered_date_and_link() {
    const DAY: i64 = 86_400_000;
    let f = Fixture::new();
    let target = create_target(&f.vault, f.story_id, "A", 3).unwrap();
    let (chapter, rev) = f.chapter();
    let scope = f.scope(chapter, target, VI);
    let now = 10 * DAY;
    let add = |published_utc_ms, link| {
        m09_pub::record_publication(
            &f.vault,
            OpId::new(),
            &NewPublication {
                scope,
                revisions: &[rev],
                published_utc_ms,
                tz_offset_min: 0,
                published_link: link,
            },
            now,
        )
    };
    let link = "https://example.com/hom-qua";
    add(now - DAY, Some(link)).unwrap();
    let before = rows(&f);
    let error = add(now + 1, None).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(error.fields.unwrap()[0].field, "published_utc_ms");
    assert_eq!(rows(&f), before);
    let published = list_publications(&f.vault, scope).unwrap();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].published_utc_ms, now - DAY);
    assert_eq!(published[0].published_link.as_deref(), Some(link));
    assert_eq!(current(&f, chapter, "published")[0].1, now);
    // Đúng giờ ghi không phải tương lai.
    add(now, None).unwrap();
}
