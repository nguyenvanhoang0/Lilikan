use std::{num::NonZeroU32, sync::atomic::AtomicBool};

use serde::Deserialize;
use serde_json::json;

use crate::foundation::{n1_vault::storage::DbFile, n3_editor::DocTarget};

use super::super::{SearchHit, run_search_index};
use super::{
    BATCH_LIMIT, NOW, SearchQueryReq, SearchScope, Workspace, save, save_content, search_query,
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
        },
    )
    .unwrap()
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
    run_search_index(
        workspace.search(),
        BATCH_LIMIT,
        NOW,
        &AtomicBool::new(false),
    )
    .unwrap();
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
            "bien_surrogate_cao_le" => {
                let units = case.input_utf16.as_ref().unwrap();
                let mut wire = '"'.to_string();
                for unit in units {
                    use std::fmt::Write as _;
                    write!(wire, "\\u{unit:04x}").unwrap();
                }
                wire.push('"');
                assert!(serde_json::from_str::<String>(&wire).is_err());
                ("X".into(), "Y".into())
            }
            "bien_rong" => continue,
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
    run_search_index(
        workspace.search(),
        BATCH_LIMIT,
        NOW,
        &AtomicBool::new(false),
    )
    .unwrap();
    assert!(workspace.query("").is_empty());
    for (doc, revision, case, input, query) in saved {
        let hits = query_doc(&workspace, doc, &query);
        if matches!(
            case.id.as_str(),
            "bien_surrogate_cao_le" | "bien_dau_sac_roi"
        ) {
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
