use serde_json::{Value, json};

use crate::foundation::n4_versions::prune_history;

use super::super::{
    SearchHit, SearchQueryReq, SearchScope, SearchTargetPosition, SearchTargetStatus,
    SearchTargetVersion, resolve_search_target, resolve_search_target_for_open, search_query,
    start_search_rebuild,
};
use super::{
    ArchiveOperation, BATCH_LIMIT, DbFile, NOW, OpId, SaveKind, Workspace, archive,
    rebuild_jobs::wait_until_idle, save, save_content, save_content_as, scopes::StoryContext,
};

mod samples;

fn paragraph(id: &str, text: &str) -> Value {
    json!({"type": "paragraph", "attrs": {"id": id},
        "content": [{"type": "text", "text": text}]})
}

fn position(segment_key: &str, offset_utf16: usize) -> Option<SearchTargetPosition> {
    Some(SearchTargetPosition::Segment {
        segment_key: segment_key.into(),
        offset_utf16,
    })
}

fn exact(workspace: &Workspace, hit: &SearchHit) -> super::super::ResolvedSearchTarget {
    resolve_search_target(workspace.vault(), hit, SearchTargetVersion::default()).unwrap()
}

// Nghiệm thu P-C15: giữ hit đã chụp qua lần lưu, mở đúng mốc dù chỉ mục còn chậm.
#[test]
fn opens_captured_revision_after_a_new_save() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let old = save(&editor, doc, "👩‍💻X");
    workspace.update();
    let hit = workspace.query("X").remove(0);
    // Hồi quy P-C12, xanh trên mã cũ: UTF-16 của cụm ZWJ là 5 đơn vị.
    assert_eq!(hit.match_utf16, Some(5..6));
    // Nghiệm thu P-B29: mốc chính đi theo đường mở thường, mốc cũ mang blob chỉ đọc.
    let (_, snapshot) =
        resolve_search_target_for_open(workspace.vault(), &hit, SearchTargetVersion::HitRevision)
            .unwrap();
    assert!(snapshot.is_none());
    let tip = save(&editor, doc, "Mốc mới");
    assert_ne!(old, tip);
    assert!(workspace.query("X").is_empty());
    let opened = exact(&workspace, &hit);
    assert_eq!(opened.doc_id, doc.doc_id);
    assert_eq!(opened.revision_id, Some(old));
    assert_eq!(opened.status, SearchTargetStatus::Matched);
    assert_eq!(opened.position, position("/content/0", 5));

    let (target, snapshot) =
        resolve_search_target_for_open(workspace.vault(), &hit, SearchTargetVersion::HitRevision)
            .unwrap();
    assert_eq!(target, opened);
    let snapshot = snapshot.unwrap();
    assert_eq!(snapshot.revision_id, old);
    assert!(!snapshot.can_edit);
    assert!(snapshot.resume.is_none());
    assert_eq!(
        snapshot.content.pointer("/content/0/content/0/text"),
        Some(&json!("👩‍💻X"))
    );
}

// Nghiệm thu P-C15: hit của đích nhận còn đúng mốc sau các lần lưu ở ngữ cảnh mới.
#[test]
fn opens_a_moved_tip_after_it_becomes_history_in_the_destination() {
    let workspace = Workspace::new();
    let from = StoryContext::new(&workspace);
    let to = StoryContext::new(&workspace);
    let mut doc = from.doc(&workspace.editor(), "Bản thảo");
    let old = save(&workspace.editor(), doc, "vệt chuyển");
    workspace.update();
    from.move_doc_to(&workspace, doc, &to);
    doc.context_id = to.context;
    start_search_rebuild(workspace.search(), BATCH_LIMIT, NOW).unwrap();
    wait_until_idle(workspace.search());
    let hit = search_query(
        workspace.vault(),
        SearchQueryReq {
            query: "vệt chuyển",
            scope: SearchScope::Doc(doc.context_id, doc.doc_id),
            limit: BATCH_LIMIT,
            doc_kinds: None,
            sources: None,
        },
    )
    .unwrap()
    .hits
    .remove(0);
    assert_eq!(hit.revision_id, Some(old));
    let editor = workspace.editor();
    save(&editor, doc, "Vệt chuyển đã dời");
    let tip = save(&editor, doc, "Giữ lại vệt chuyển");

    let opened = exact(&workspace, &hit);
    assert_eq!(opened.status, SearchTargetStatus::Matched);
    assert_eq!(opened.revision_id, Some(old));
    assert_eq!(opened.position, position("/content/0", 0));
    let opened =
        resolve_search_target(workspace.vault(), &hit, SearchTargetVersion::MainTip).unwrap();
    assert_eq!(opened.status, SearchTargetStatus::Changed);
    assert_eq!(opened.revision_id, Some(tip));
    assert_eq!(opened.position, position("/content/0", 8));
}

// P-B29 vòng 1: mốc cũ mất đường nối, bản chính ở ngữ cảnh nhận vẫn đọc được.
#[test]
fn opens_current_tip_when_moved_revisions_lost_their_lineage() {
    let workspace = Workspace::new();
    let from = StoryContext::new(&workspace);
    let to = StoryContext::new(&workspace);
    let editor = workspace.editor();
    let mut doc = from.doc(&editor, "Bản thảo");
    let old = save(&editor, doc, "Vệt cũ");
    let intermediate = save(&editor, doc, "Vệt trung gian");
    from.move_doc_to(&workspace, doc, &to);
    doc.context_id = to.context;
    let tip = save(&workspace.editor(), doc, "Bản hiện tại");
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM doc_revisions WHERE revision_id = ?1",
                [intermediate.as_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let hit = SearchHit {
        source_part: "n3".into(),
        source_kind: "doc".into(),
        source_id: doc.doc_id.0,
        context_id: to.context,
        revision_id: Some(old),
        segment_key: "/content/0".into(),
        excerpt: "Vệt cũ".into(),
        match_utf16: Some(0..3),
        title: None,
        volume_title: None,
        chapter_title: None,
        language_tag: None,
    };
    assert_eq!(
        resolve_search_target_for_open(workspace.vault(), &hit, SearchTargetVersion::HitRevision)
            .unwrap_err()
            .code,
        "notfound.object"
    );
    let (opened, snapshot) =
        resolve_search_target_for_open(workspace.vault(), &hit, SearchTargetVersion::MainTip)
            .unwrap();
    assert_eq!(opened.revision_id, Some(tip));
    assert_eq!(opened.status, SearchTargetStatus::Changed);
    assert_eq!(opened.position, Some(SearchTargetPosition::Start));
    assert!(snapshot.is_none());
}

// Nghiệm thu P-C15: đoạn cùng ID đã đổi chỗ, chữ NFD hòa khoảng cách hai phía.
#[test]
fn relocates_into_the_stable_paragraph_and_breaks_ties_to_the_left() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, doc, "👩‍💻ấ");
    workspace.update();
    let hit = workspace.query("ấ").remove(0);
    assert_eq!(hit.match_utf16, Some(5..6));
    let tip = save_content(
        &editor,
        doc,
        json!([
            paragraph("p2", ".....ấ"),
            paragraph("p1", "---a\u{302}\u{301}-a\u{302}\u{301}")
        ]),
    );
    let opened =
        resolve_search_target(workspace.vault(), &hit, SearchTargetVersion::MainTip).unwrap();
    assert_eq!(opened.revision_id, Some(tip));
    assert_eq!(opened.status, SearchTargetStatus::Changed);
    assert_eq!(opened.position, position("/content/1", 3));

    // Chữ khác hoa hoặc dấu và chữ ở đoạn khác đều không phải căn cứ dời.
    let tip = save_content(
        &editor,
        doc,
        json!([paragraph("p2", "ấ"), paragraph("p1", "Ấ â a")]),
    );
    let opened =
        resolve_search_target(workspace.vault(), &hit, SearchTargetVersion::MainTip).unwrap();
    assert_eq!(opened.revision_id, Some(tip));
    assert_eq!(opened.status, SearchTargetStatus::Changed);
    assert_eq!(opened.position, Some(SearchTargetPosition::Start));
}

// Nghiệm thu P-C15: giữ hit qua xóa mềm, trả trạng thái với đích rỗng.
#[test]
fn archived_doc_has_no_open_destination() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, doc, "Mốc cũ");
    workspace.update();
    let hit = workspace.query("cũ").remove(0);
    workspace
        .vault()
        .write(DbFile::Workspace, |tx| {
            archive(
                tx,
                &ArchiveOperation {
                    op_id: OpId::new(),
                    root_object_id: doc.doc_id.0,
                    reason: None,
                    now: NOW,
                },
                &[],
            )
        })
        .unwrap();
    for version in [
        SearchTargetVersion::HitRevision,
        SearchTargetVersion::MainTip,
    ] {
        let opened = resolve_search_target(workspace.vault(), &hit, version).unwrap();
        assert_eq!(opened.doc_id, doc.doc_id);
        assert_eq!(opened.status, SearchTargetStatus::Deleted);
        assert_eq!(opened.revision_id, None);
        assert_eq!(opened.position, None);
    }
}

// Nghiệm thu P-C15: kho dọn đúng mốc đã chụp, bản chính vẫn mở được.
#[test]
fn pruned_hit_has_no_destination_but_the_new_tip_can_open() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    save_content_as(
        &editor,
        doc,
        json!([paragraph("p1", "Mốc cũ")]),
        SaveKind::Auto,
    );
    workspace.update();
    let hit = workspace.query("cũ").remove(0);
    let tip = save(&editor, doc, "Mốc cũ còn chữ này");
    let saved: i64 = workspace
        .vault()
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT saved_utc_ms FROM doc_revisions WHERE revision_id = ?1",
                [hit.revision_id.unwrap().as_bytes()],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert!(
        prune_history(workspace.vault(), saved + 25 * 60 * 60 * 1_000)
            .unwrap()
            .revisions_deleted
            > 0
    );
    assert!(
        workspace
            .vault()
            .read(DbFile::Workspace, |conn| {
                crate::foundation::n4_versions::find_revision(conn, hit.revision_id.unwrap())
            })
            .unwrap()
            .is_none()
    );

    let opened = exact(&workspace, &hit);
    assert_eq!(opened.status, SearchTargetStatus::RevisionPruned);
    assert_eq!(opened.revision_id, None);
    assert_eq!(opened.position, None);

    let opened =
        resolve_search_target(workspace.vault(), &hit, SearchTargetVersion::MainTip).unwrap();
    assert_eq!(opened.status, SearchTargetStatus::Changed);
    assert_eq!(opened.revision_id, Some(tip));
    assert_eq!(opened.position, Some(SearchTargetPosition::Start));

    let mut invalid = hit;
    invalid.match_utf16 = Some(0..0);
    assert_eq!(
        resolve_search_target(workspace.vault(), &invalid, SearchTargetVersion::MainTip)
            .unwrap_err()
            .code,
        "input.invalid"
    );
}

// Nghiệm thu P-C15: biên giữa surrogate, ZWJ hoặc dấu chồng đều không hợp lệ.
#[test]
fn validates_both_utf16_boundaries() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, doc, "👩‍💻a\u{302}\u{301}");
    workspace.update();
    let mut hit = workspace.query("ấ").remove(0);
    assert_eq!(hit.match_utf16, Some(5..8));
    for (start, end) in [(1, 8), (2, 8), (5, 6), (5, 7), (5, 9), (5, 5), (8, 5)] {
        hit.match_utf16 = Some(start..end);
        assert_eq!(
            resolve_search_target(workspace.vault(), &hit, SearchTargetVersion::HitRevision)
                .unwrap_err()
                .code,
            "input.invalid"
        );
    }
}

// Nghiệm thu P-C15: revision còn sống nhưng thuộc Doc khác trả lỗi.
#[test]
fn rejects_revision_of_another_doc_in_both_modes() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let other = workspace.create_doc(&editor, "Bản khác");
    save(&editor, doc, "Mốc cũ");
    let wrong = save(&workspace.editor(), other, "Bản khác");
    workspace.update();
    let mut hit = workspace.query("cũ").remove(0);
    hit.revision_id = Some(wrong);
    for version in [
        SearchTargetVersion::HitRevision,
        SearchTargetVersion::MainTip,
    ] {
        assert_eq!(
            resolve_search_target(workspace.vault(), &hit, version)
                .unwrap_err()
                .code,
            "notfound.object"
        );
        assert_eq!(
            resolve_search_target_for_open(workspace.vault(), &hit, version)
                .unwrap_err()
                .code,
            "notfound.object"
        );
    }
}

// Nghiệm thu P-C15: khớp tiêu đề mở đầu Doc, hồi quy xanh trên đường đọc tip cũ.
#[test]
fn title_match_opens_the_start_of_the_doc() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Tiêu đề");
    let revision = save(&editor, doc, "Nội dung");
    workspace.update();
    let hit = workspace.query("Tiêu đề").remove(0);
    assert!(hit.segment_key.is_empty());
    let opened = exact(&workspace, &hit);
    assert_eq!(opened.revision_id, Some(revision));
    assert_eq!(opened.position, Some(SearchTargetPosition::Start));
}

#[test]
fn target_status_codes_match_the_catalog() {
    let catalog: toml::Table = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
    )))
    .unwrap();
    let expected = catalog["n5"]["search"]["target_status"].as_array().unwrap();
    let statuses = [
        SearchTargetStatus::Matched,
        SearchTargetStatus::Changed,
        SearchTargetStatus::Deleted,
        SearchTargetStatus::RevisionPruned,
    ];
    assert_eq!(
        statuses.map(SearchTargetStatus::code).as_slice(),
        expected
            .iter()
            .map(|code| code.as_str().unwrap())
            .collect::<Vec<_>>()
    );
}
