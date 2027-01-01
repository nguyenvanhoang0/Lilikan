use std::{fmt::Write as _, num::NonZeroU32, sync::Arc};

use serde::Deserialize;
use serde_json::json;

use crate::{
    common::id::OpId,
    foundation::{
        n1_vault::storage::DbFile,
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, SaveKind},
    },
};

use super::super::{SearchHit, run_search_index};
use super::{
    BATCH_LIMIT, NOW, PANE, SearchQueryReq, SearchScope, Workspace, save, save_content,
    search_query,
};

#[derive(Deserialize)]
struct Fixtures<T> {
    #[serde(rename = "ca")]
    cases: Vec<T>,
}

#[derive(Deserialize)]
struct AccentFixture {
    #[serde(rename = "vao")]
    input: String,
    #[serde(rename = "giu_dau")]
    nfc: String,
    #[serde(rename = "bo_dau")]
    folded: String,
}

#[derive(Deserialize)]
struct UnicodeFixture {
    #[serde(rename = "ma")]
    id: String,
    #[serde(rename = "nhom")]
    group: String,
    #[serde(rename = "vao")]
    input: Option<String>,
    nfc: Option<String>,
    nfd: Option<String>,
    #[serde(rename = "utf16_don_vi")]
    utf16_units: Option<usize>,
    #[serde(rename = "utf8_byte")]
    utf8_bytes: Option<usize>,
    #[serde(rename = "vao_utf16")]
    input_utf16: Option<Vec<u16>>,
}

fn unicode_fixtures() -> Vec<UnicodeFixture> {
    serde_json::from_str::<Fixtures<_>>(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/unicode_mau.json"
    )))
    .unwrap()
    .cases
}

fn query_doc(workspace: &Workspace, target: DocTarget, text: &str) -> Vec<SearchHit> {
    search_query(
        workspace.vault(),
        SearchQueryReq {
            query: text,
            scope: SearchScope::Doc(target.context_id, target.doc_id),
            limit: BATCH_LIMIT,
            doc_kinds: None,
            sources: None,
        },
    )
    .unwrap()
    .hits
}

fn check_hit(hits: &[SearchHit], target: DocTarget, revision: uuid::Uuid) -> &SearchHit {
    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    assert_eq!(hit.source_id, target.doc_id.0);
    assert_eq!(hit.revision_id, Some(revision));
    assert_eq!(hit.segment_key, "/content/0");
    hit
}

// Nghiệm thu P-C12 ca 1: hồi quy, xanh trên mã cũ.
#[test]
fn p_c12_queries_every_accent_fixture_on_v1() {
    let fixtures: Fixtures<AccentFixture> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/sqlite/bo_dau_mau.json"
    )))
    .unwrap();
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let mut saved = Vec::new();
    for case in fixtures.cases {
        if case.input.is_empty() {
            assert!(workspace.query(&case.input).is_empty());
            continue;
        }
        let doc = workspace.create_doc(&editor, "Bản thảo");
        let revision = save(&workspace.editor(), doc, &case.input);
        saved.push((doc, revision, case));
    }
    run_search_index(workspace.search(), BATCH_LIMIT, NOW, &Arc::default()).unwrap();
    for (doc, revision, case) in saved {
        let keys = workspace
            .vault()
            .read(DbFile::Index, |index| {
                Ok(index.query_row(
                    "SELECT body, body_folded FROM search_sources
                     JOIN search_postings ON search_postings.rowid = fts_rowid
                     WHERE source_id = ?1 AND segment_key = '/content/0'",
                    [doc.doc_id.to_bytes()],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )?)
            })
            .unwrap();
        for query in [&case.input, &case.nfc, &case.folded] {
            check_hit(&query_doc(&workspace, doc, query), doc, revision);
        }
        assert_eq!(keys, (case.nfc, case.folded));
    }
}

// Nghiệm thu P-C12 ca 1: hồi quy ưu tiên khớp đúng dấu khi điểm khác ngang nhau.
#[test]
fn p_c12_prefers_original_spelling_before_applying_limit() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let accented = workspace.create_doc(&editor, "Bản thảo");
    save(&editor, accented, "đường");
    let exact = workspace.create_doc(&editor, "Bản thảo");
    save(&workspace.editor(), exact, "duong");
    workspace.update();

    let hits = workspace.query("duong");
    assert_eq!(
        hits.iter().map(|hit| hit.source_id).collect::<Vec<_>>(),
        [exact.doc_id.0, accented.doc_id.0]
    );
    assert_eq!(
        workspace.query_with_limit("duong", NonZeroU32::MIN)[0].source_id,
        exact.doc_id.0
    );
    assert_eq!(workspace.query("đường")[0].source_id, accented.doc_id.0);
}

// Nghiệm thu P-C12 ca 2: v1 trả đoạn NFC 4 byte cho bản gốc NFD 6 byte.
#[test]
fn p_c12_recovers_nfd_source_bytes_and_offsets() {
    let case = unicode_fixtures()
        .into_iter()
        .find(|case| case.id == "chong_nfd_1ea5")
        .unwrap();
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let input = case.input.unwrap();
    let revision = save(&workspace.editor(), doc, &input);
    workspace.update();
    let hits = query_doc(&workspace, doc, &case.nfc.unwrap());
    let hit = check_hit(&hits, doc, revision);
    assert_eq!(hit.excerpt.len(), case.utf8_bytes.unwrap());
    assert_eq!(hit.excerpt.as_bytes(), input.as_bytes());
    assert_eq!(hit.match_utf16, Some(0..4));
    assert_eq!(hit.match_utf16, Some(0..case.utf16_units.unwrap()));
}

// Nghiệm thu P-C12 ca 2: kiểm mẫu của từng nhóm, kể cả biên không có token.
#[test]
fn p_c12_searches_all_unicode_fixture_groups() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let mut saved = Vec::new();
    for case in unicode_fixtures() {
        let doc = workspace.create_doc(&editor, "Bản thảo");
        let (input, query) = match case.id.as_str() {
            "bien_surrogate_cao_le" | "bien_rong" => continue,
            "emoji_gia_dinh" | "emoji_co_viet_nam" => {
                (format!("{}X", case.input.as_deref().unwrap()), "X".into())
            }
            "zwj_laptop" => (case.input.clone().unwrap(), "X".into()),
            _ if case.nfc.as_deref() == Some("") => continue,
            _ => (case.input.clone().unwrap(), case.nfc.clone().unwrap()),
        };
        let revision = save(&workspace.editor(), doc, &input);
        saved.push((doc, revision, case, input, query));
    }
    run_search_index(workspace.search(), BATCH_LIMIT, NOW, &Arc::default()).unwrap();
    assert!(workspace.query("").is_empty());
    for (doc, revision, case, input, query) in saved {
        let hits = query_doc(&workspace, doc, &query);
        if case.id == "bien_dau_sac_roi" {
            assert!(hits.is_empty(), "{}", case.id);
            continue;
        }
        let hit = check_hit(&hits, doc, revision);
        assert_eq!(
            hit.excerpt.as_bytes(),
            input.as_bytes(),
            "{} ({})",
            case.id,
            case.group
        );
        let units = case.utf16_units.unwrap();
        let expected = match case.id.as_str() {
            "emoji_gia_dinh" | "emoji_co_viet_nam" => units..units + 1,
            "zwj_laptop" => 5..6,
            "ngoai_bmp_chu_a" => 0..2,
            _ => 0..units,
        };
        assert_eq!(hit.match_utf16, Some(expected), "{}", case.id);
    }
}

// P-C12 vòng 1: yêu cầu lưu chứa surrogate lẻ bị chặn ở bước đọc JSON.
#[test]
fn p_c12_rejected_surrogate_save_keeps_revision_searchable() {
    let case = unicode_fixtures()
        .into_iter()
        .find(|case| case.id == "bien_surrogate_cao_le")
        .unwrap();
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let saved = save(&editor, doc, "X");
    workspace.update();

    let request = EdDocSaveReq {
        op_id: OpId::new(),
        target: doc,
        pane_id: PANE.into(),
        edit_token: editor.acquire_edit_rights(doc, PANE).unwrap(),
        expected_rev: saved,
        save_kind: SaveKind::Manual,
        content: json!({"type": "doc", "content": [
            {"type": "paragraph", "attrs": {"id": "p1"}, "content": [
                {"type": "text", "text": "pending-text"}
            ]}
        ]}),
    };
    let valid_wire = serde_json::to_string(&request).unwrap();
    assert!(serde_json::from_str::<EdDocSaveReq>(&valid_wire).is_ok());

    let mut invalid_text = '"'.to_string();
    for unit in case.input_utf16.unwrap() {
        write!(invalid_text, "\\u{unit:04x}").unwrap();
    }
    invalid_text.push('"');
    let wire = valid_wire.replace(r#""pending-text""#, &invalid_text);
    let attempted_save =
        serde_json::from_str::<EdDocSaveReq>(&wire).map(|request| editor.ed_doc_save(request));
    assert!(attempted_save.is_err());

    let reopened = editor
        .ed_doc_open(EdDocOpenReq {
            continue_writing: false,
            target: doc,
            pane_id: PANE.into(),
            is_main_pane: false,
            workspace_key: None,
        })
        .unwrap();
    assert_eq!(reopened.revision_id, saved);
    assert_eq!(
        reopened
            .content
            .pointer("/content/0/content/0/text")
            .unwrap(),
        "X"
    );
    workspace.update();
    let hits = query_doc(&workspace, doc, "X");
    assert_eq!(check_hit(&hits, doc, saved).excerpt, "X");
    assert!(query_doc(&workspace, doc, "Y").is_empty());
}

// Nghiệm thu P-C12 ca 3: cùng neo và revision khi đổi dạng truy vấn NFC ↔ NFD.
#[test]
fn p_c12_canonical_queries_keep_both_original_forms() {
    let case = unicode_fixtures()
        .into_iter()
        .find(|case| case.id == "chong_nfd_1ebf")
        .unwrap();
    let nfc = case.nfc.unwrap();
    let nfd = case.nfd.unwrap();
    let workspace = Workspace::new();
    let editor = workspace.editor();
    for original in [&nfc, &nfd] {
        let doc = workspace.create_doc(&editor, "Bản thảo");
        let revision = save(&workspace.editor(), doc, original);
        workspace.update();
        let nfc_hits = query_doc(&workspace, doc, &nfc);
        let nfd_hits = query_doc(&workspace, doc, &nfd);
        assert_eq!(nfc_hits, nfd_hits);
        let hit = check_hit(&nfc_hits, doc, revision);
        assert_eq!(hit.excerpt.as_bytes(), original.as_bytes());
        assert!(query_doc(&workspace, doc, "ềX").is_empty());
        assert_eq!(query_doc(&workspace, doc, "ex"), nfc_hits);
    }
}

// Nghiệm thu P-C12 ca 4: hồi quy, xanh trên mã cũ.
#[test]
fn p_c12_space_variants_have_the_same_phrase_boundaries() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let mut variants: Vec<_> = unicode_fixtures()
        .into_iter()
        .filter(|case| case.group == "trang_khong_ngat")
        .map(|case| case.input.unwrap())
        .collect();
    variants.extend(["Bến Gió".into(), "Bến   Gió".into()]);
    for original in &variants {
        let doc = workspace.create_doc(&editor, "Bản thảo");
        let revision = save(&workspace.editor(), doc, original);
        workspace.update();
        for query in &variants {
            check_hit(&query_doc(&workspace, doc, query), doc, revision);
        }
        assert!(query_doc(&workspace, doc, "BếnGió").is_empty());
    }
}

// Nghiệm thu P-C12 ca 2 kề: dấu chồng và ZWJ đứng trước từ khớp đầu tiên.
#[test]
fn p_c12_maps_first_hit_after_combining_marks_and_emoji() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let input = "a\u{302}\u{301} 👩‍💻 Đường đường";
    let revision = save(&editor, doc, input);
    workspace.update();
    for query in ["duong", "đường"] {
        let hits = query_doc(&workspace, doc, query);
        let hit = check_hit(&hits, doc, revision);
        assert_eq!(hit.excerpt, input);
        assert_eq!(hit.match_utf16, Some(10..15));
    }
}

// Nghiệm thu P-C12 ca 5: hồi quy về trích đoạn, xanh trên mã cũ.
#[test]
fn p_c12_preserves_whole_zwj_emoji_next_to_match() {
    let case = unicode_fixtures()
        .into_iter()
        .find(|case| case.id == "zwj_laptop")
        .unwrap();
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let input = case.input.unwrap();
    let revision = save(&workspace.editor(), doc, &input);
    workspace.update();
    let hits = query_doc(&workspace, doc, "X");
    let hit = check_hit(&hits, doc, revision);
    assert_eq!(hit.excerpt.len(), case.utf8_bytes.unwrap());
    assert_eq!(hit.excerpt, input);
    assert_eq!(hit.match_utf16, Some(5..6));
}

// P-C12 vòng 1 B1: dùng đúng nút nội tuyến do Shift+Enter tạo ra trong editor.
#[test]
fn p_c12_leading_hard_breaks_preserve_source_and_v1_key() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let mut observed = Vec::new();
    for breaks in 0..=2 {
        let mut inline = vec![json!({"type": "hardBreak"}); breaks];
        inline.push(json!({"type": "text", "text": "👩‍💻X"}));
        let revision = save_content(
            &editor,
            doc,
            json!([
                {"type": "paragraph", "attrs": {"id": "p1"}, "content": inline}
            ]),
        );
        workspace.update();

        let keys = workspace
            .vault()
            .read(DbFile::Index, |index| {
                Ok(index.query_row(
                    "SELECT body, body_folded FROM search_sources
                 JOIN search_postings ON search_postings.rowid = fts_rowid
                 WHERE source_id = ?1 AND segment_key = '/content/0'",
                    [doc.doc_id.to_bytes()],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )?)
            })
            .unwrap();
        assert_eq!(keys, ("👩‍💻X".into(), "👩‍💻x".into()));
        let hits = query_doc(&workspace, doc, "X");
        let hit = check_hit(&hits, doc, revision);
        observed.push((hit.match_utf16.clone(), hit.excerpt.clone()));
    }

    assert_eq!(
        observed,
        [
            (Some(5..6), "👩‍💻X".into()),
            (Some(6..7), "\n👩‍💻X".into()),
            (Some(7..8), "\n\n👩‍💻X".into()),
        ]
    );

    let revision = save_content(
        &editor,
        doc,
        json!([
            {"type": "paragraph", "attrs": {"id": "p1"}, "content": [
                {"type": "hardBreak"}, {"type": "text", "text": "a\u{302}\u{301}"},
                {"type": "hardBreak"}, {"type": "text", "text": "X"}, {"type": "hardBreak"}
            ]}
        ]),
    );
    workspace.update();
    let hits = query_doc(&workspace, doc, "ấ X");
    let hit = check_hit(&hits, doc, revision);
    assert_eq!(hit.excerpt, "\na\u{302}\u{301}\nX\n");
    assert_eq!(hit.match_utf16, Some(1..6));
}

// P-C12 vòng 1: vùng đầu tiên gồm cả các lượt khớp chồng nhau do FTS5 gộp.
#[test]
fn p_c12_returns_first_highlight_with_overlapping_matches_merged() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    for (source, expected) in [("a a a", 0..5), ("a a b a a", 0..3)] {
        let revision = save(&editor, doc, source);
        workspace.update();
        let hits = query_doc(&workspace, doc, "a a");
        let hit = check_hit(&hits, doc, revision);
        assert_eq!(hit.excerpt, source);
        assert_eq!(hit.match_utf16, Some(expected));
    }
}

// P-C12 vòng 1: hai kết quả từ cùng blob vẫn đọc đúng từng đoạn.
#[test]
fn p_c12_reads_matching_paragraphs_from_the_same_revision() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let revision = save_content(
        &editor,
        doc,
        json!([
            {"type": "paragraph", "attrs": {"id": "p1"}, "content": [{"type": "text", "text": "X trước"}]},
            {"type": "paragraph", "attrs": {"id": "p2"}, "content": [{"type": "text", "text": "sau X"}]}
        ]),
    );
    workspace.update();

    let mut hits = query_doc(&workspace, doc, "X");
    hits.sort_by(|a, b| a.segment_key.cmp(&b.segment_key));
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|hit| hit.revision_id == Some(revision)));
    assert_eq!(
        (&*hits[0].excerpt, hits[0].match_utf16.clone()),
        ("X trước", Some(0..1))
    );
    assert_eq!(
        (&*hits[1].excerpt, hits[1].match_utf16.clone()),
        ("sau X", Some(4..5))
    );
}

// Nghiệm thu P-C12 ca 6: hồi quy, xanh trên mã cũ.
#[test]
fn p_c12_phrase_spans_inline_marks_but_not_paragraphs() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let para = |id, text| json!({"type": "paragraph", "attrs": {"id": id}, "content": text});
    let plain = |text| json!({"type": "text", "text": text});
    let bold = |text| json!({"type": "text", "text": text, "marks": [{"type": "bold"}]});
    save_content(
        &editor,
        doc,
        json!([
            para("p1", json!([plain("Ren")])),
            para("p2", json!([bold("Nam")])),
        ]),
    );
    workspace.update();
    assert!(query_doc(&workspace, doc, "Ren Nam").is_empty());
    assert_eq!(
        query_doc(&workspace, doc, "Ren")[0].segment_key,
        "/content/0"
    );
    assert_eq!(
        query_doc(&workspace, doc, "Nam")[0].segment_key,
        "/content/1"
    );

    let revision = save_content(
        &editor,
        doc,
        json!([para("p1", json!([plain("Ren "), bold("Nam")]))]),
    );
    workspace.update();
    check_hit(&query_doc(&workspace, doc, "Ren Nam"), doc, revision);

    let revision = save_content(
        &editor,
        doc,
        json!([para("p1", json!([plain("Ren"), bold("Nam")]))]),
    );
    workspace.update();
    assert!(query_doc(&workspace, doc, "Ren Nam").is_empty());
    check_hit(&query_doc(&workspace, doc, "RenNam"), doc, revision);
}

// Nghiệm thu P-C12 ca 9: hồi quy, xanh trên mã cũ.
#[test]
fn p_c12_indexes_only_committed_ime_text() {
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    let pending = "toa";
    let committed = save(&editor, doc, "to");
    workspace.update();
    check_hit(&query_doc(&workspace, doc, "to"), doc, committed);
    assert!(query_doc(&workspace, doc, pending).is_empty());

    let committed = save(&editor, doc, pending);
    workspace.update();
    assert!(query_doc(&workspace, doc, "to").is_empty());
    check_hit(&query_doc(&workspace, doc, pending), doc, committed);
}

#[derive(Deserialize)]
struct SegmentKeyFixture {
    #[serde(rename = "noi_dung")]
    blocks: serde_json::Value,
    #[serde(rename = "doan")]
    segments: Vec<SegmentFixture>,
}

#[derive(Deserialize)]
struct SegmentFixture {
    #[serde(rename = "khoa")]
    key: String,
    #[serde(rename = "chu")]
    text: String,
}

// Phiếu P-F43: Xem nhanh tự tính khóa đoạn để tìm đoạn kề, nên phải khớp khóa lõi trả về. Màn chạy
// cùng tệp mẫu ở `app/tests/search-lines-keys.spec.js`. Hồi quy, xanh trên mã cũ.
#[test]
fn p_f43_segment_keys_match_the_shared_fixture() {
    let fixture: SegmentKeyFixture = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/phat-trien/hop-dong/mau-tim/khoa_doan.json"
    )))
    .unwrap();
    let workspace = Workspace::new();
    let editor = workspace.editor();
    let doc = workspace.create_doc(&editor, "Bản thảo");
    save_content(&editor, doc, fixture.blocks);
    workspace.update();
    for SegmentFixture { key, text } in fixture.segments {
        let hits = query_doc(&workspace, doc, &text);
        assert_eq!(hits.len(), 1, "{text}");
        assert_eq!(hits[0].segment_key, key, "{text}");
        // Lõi giữ các lần xuống dòng ở đầu đoạn; Xem nhanh bỏ chúng.
        assert_eq!(hits[0].excerpt.trim_start_matches('\n'), text);
    }
}
