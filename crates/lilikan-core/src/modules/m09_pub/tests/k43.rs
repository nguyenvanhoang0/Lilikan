//! Nghiệm thu P-K43: trang Tiến độ và nhãn dùng chung mốc của bản chính.
use super::{
    super::snapshot::EditedSince,
    g22::{page, record, setup},
    *,
};
use crate::foundation::{
    n2_library::{LibProgressConfirmManyReq, lib_progress_confirm_many},
    n4_versions::{VerSetMainReq, ver_set_main},
};

fn working(f: &Fixture, doc_id: DocId) -> Uuid {
    let req = VerListReq {
        context_id: f.context_id,
        doc_id,
    };
    ver_list(&f.vault, req).unwrap().working_revision_id
}

/// Đặt phiên bản chứa `revision` làm bản chính.
fn set_main(f: &Fixture, rev: PublishedRevision, now: i64) {
    let version: Uuid = f
        .vault
        .read(DbFile::Workspace, |conn| {
            let sql = "SELECT version_id FROM doc_revisions WHERE revision_id = ?1";
            Ok(conn.query_row(sql, [rev.revision_id.as_bytes()], |r| {
                r.get(0).map(Uuid::from_bytes)
            })?)
        })
        .unwrap();
    let req = VerSetMainReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        doc_id: rev.doc_id,
        expected_rev: working(f, rev.doc_id),
        version_id: Some(version),
    };
    ver_set_main(&f.vault, req, now).unwrap();
}

/// Tạo phiên bản mới từ `source`, chưa viết gì.
fn split(f: &Fixture, source: PublishedRevision, now: i64) -> PublishedRevision {
    let req = VerCreateReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        doc_id: source.doc_id,
        expected_rev: working(f, source.doc_id),
        source_revision_id: Some(source.revision_id),
        label: None,
    };
    PublishedRevision {
        doc_id: source.doc_id,
        revision_id: ver_create(&f.vault, req, now).unwrap().revision_id,
    }
}

fn restore(f: &Fixture, source: PublishedRevision, now: i64) -> PublishedRevision {
    let req = VerRestoreReq {
        op_id: OpId::new(),
        context_id: f.context_id,
        doc_id: source.doc_id,
        expected_rev: working(f, source.doc_id),
        source_revision_id: source.revision_id,
    };
    PublishedRevision {
        doc_id: source.doc_id,
        revision_id: ver_restore(&f.editor, req, now).unwrap().revision_id,
    }
}

/// Mốc mà lượt đặt nhãn gắn vào.
fn labelled(f: &Fixture, chapter_id: ChapterId, now: i64) -> Uuid {
    let op_id = OpId::new();
    let req = LibProgressConfirmManyReq {
        op_id,
        context_id: f.context_id,
        chapter_ids: vec![chapter_id],
        stage_code: "edited".into(),
    };
    lib_progress_confirm_many(&f.vault, req, now).unwrap();
    f.vault
        .read(DbFile::Workspace, |conn| {
            let sql = "SELECT revision_id FROM work_progress WHERE batch_id = ?1";
            Ok(conn.query_row(sql, [op_id.0.as_bytes()], |r| {
                r.get(0).map(Uuid::from_bytes)
            })?)
        })
        .unwrap()
}

/// Các bản của Chương ở Tiến độ: mã, số phiên bản, chọn đăng được.
fn listed(f: &Fixture) -> Vec<(Uuid, i64, bool)> {
    let revisions = page(f).chapters.remove(0).revisions;
    revisions
        .into_iter()
        .map(|r| (r.revision_id, r.version_no, r.pickable))
        .collect()
}

/// Hai cờ của Chương ở nơi đăng của `scope`.
fn flags(f: &Fixture, scope: PublicationScope<'_>) -> (EditedSince, EditedSince) {
    let pairs = page(f).chapter_targets;
    let pair = pairs
        .iter()
        .find(|p| p.target_id == Some(scope.target_id))
        .unwrap();
    (pair.edited_after_published, pair.edited_after_ready)
}

#[test]
fn case_6_the_page_and_the_label_agree_after_cleanup() {
    let (f, scope, _) = setup();
    let doc_id = f.save(working_doc(&f), "Bản A").doc_id;
    let b = f.save_as(doc_id, "Bản B", SaveKind::Auto);
    let saved = SystemClock::default().utc_now_ms().unwrap();
    let tip = restore(&f, b, saved + 1);
    set_main(&f, tip, saved + 2);
    split(&f, tip, saved + 3);
    let other = f.save_as(doc_id, "Chữ của v2", SaveKind::Auto);
    assert_eq!(listed(&f).last(), Some(&(b.revision_id, 1, true)));
    // Lượt dọn bỏ lần ghi B: bản chọn đăng là đầu mang đúng chữ B, không lùi về A.
    prune_history(&f.vault, saved + 25 * 60 * 60 * 1_000).unwrap();
    let list = listed(&f);
    assert!(list.iter().all(|row| row.0 != b.revision_id));
    assert_eq!(
        list,
        [(other.revision_id, 2, true), (tip.revision_id, 1, true)]
    );
    assert_eq!(
        labelled(&f, scope.chapter_id, saved + 4),
        tip.revision_id,
        "the label and the page share one save"
    );
}

fn working_doc(f: &Fixture) -> DocId {
    page(f).chapters[0].doc_id.unwrap()
}

#[test]
fn case_3_an_unwritten_main_version_offers_the_save_it_was_split_from() {
    let (f, scope, old) = setup();
    let newer = f.save(old.doc_id, "v1 viết tiếp");
    let v2 = split(&f, old, 20);
    set_main(&f, v2, 21);
    // Bản chính đứng cuối vì hộp ghi lần đăng chọn sẵn bản cuối.
    let expected = [(newer.revision_id, 1, true), (old.revision_id, 1, true)];
    assert_eq!(listed(&f), expected);
    assert_eq!(labelled(&f, scope.chapter_id, 30), old.revision_id);
    assert_eq!(listed(&f), expected);
}

// Hồi quy, xanh trên mã cũ: mốc nguồn cũng là đầu của v1 thì chỉ kê một lần; phiên bản phụ chưa viết không
// thêm dòng nào.
#[test]
fn case_3_one_save_is_listed_once() {
    let (f, _, v1) = setup();
    let v2 = split(&f, v1, 20);
    split(&f, v1, 21);
    assert_eq!(listed(&f), [(v1.revision_id, 1, true)]);
    set_main(&f, v2, 22);
    assert_eq!(listed(&f), [(v1.revision_id, 1, true)]);
}

// Hồi quy, xanh trên mã cũ: ô chọn bản khi ghi lần đăng không thu về một mình bản chính.
#[test]
fn case_7_the_picker_keeps_every_version_and_every_referenced_save() {
    let (f, scope, first) = setup();
    record(&f, scope, Some(first), 10, 10);
    let second = f.save(first.doc_id, "v1 lần hai");
    f.confirm(scope, "draft_done", second);
    let third = f.save(first.doc_id, "v1 lần ba");
    set_main(&f, third, 20);
    split(&f, third, 21);
    let v2 = f.save(first.doc_id, "Viết ở v2");
    assert_eq!(
        listed(&f),
        [
            (first.revision_id, 1, false),
            (second.revision_id, 1, false),
            (v2.revision_id, 2, true),
            (third.revision_id, 1, true),
        ]
    );
}

#[test]
fn case_8_the_ready_flag_follows_the_main_version() {
    use EditedSince::{No, Yes};
    let (f, scope, published) = setup();
    record(&f, scope, Some(published), 10, 10);
    let v1 = f.save(published.doc_id, "Bản sẽ đăng");
    set_main(&f, v1, 20);
    split(&f, v1, 21);
    let v2 = f.save(v1.doc_id, "Viết ở v2");
    confirm_readiness(&f.vault, scope, v1, 30).unwrap();
    assert_eq!(flags(&f, scope), (Yes, No));
    // Sang v2 làm bản chính thì bản đã xác nhận không còn là bản sẽ đăng; về v1 thì hết.
    set_main(&f, v2, 31);
    assert_eq!(flags(&f, scope), (Yes, Yes));
    set_main(&f, v1, 32);
    assert_eq!(flags(&f, scope), (Yes, No));
    // Bản chính vừa tạo từ đúng bản đã xác nhận thì chưa sửa gì.
    let v3 = split(&f, v1, 33);
    set_main(&f, v3, 34);
    assert_eq!(flags(&f, scope), (Yes, No));
    f.save(v1.doc_id, "Viết ở v3, là bản chính");
    assert_eq!(flags(&f, scope), (Yes, Yes));
    // Cờ «sửa sau khi đăng» vẫn so với bản đang viết: v1 là bản chính, v3 về đúng chữ đã đăng.
    set_main(&f, v1, 35);
    f.save(v1.doc_id, "Bản v2");
    assert_eq!(flags(&f, scope), (No, No));
}
