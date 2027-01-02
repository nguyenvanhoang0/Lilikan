//! Nghiệm thu P-K18 ca 1, 2, 3, 8: dòng tóm tắt của hồ sơ và dòng đầu của bài Tổng quan.

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Instant,
};

use rusqlite::{
    Connection,
    hooks::{AuthAction, AuthContext, Authorization},
    params,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, PLACE, STORY, TestDirectory, sample_vault, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, OpId, StoryId},
    },
    contracts::wiki::v1::{ProfileGetRequest, WikiProvider},
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n3_editor::{DocKind, DocTarget, EdDocCreateReq, body, create_doc},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        WikiReadProvider,
        catalog::initialize_scope,
        commands::{
            WikiProfileGetReq, WikiProfileListReq, WikiProfileSummarySetReq, read_profile_list,
            wiki_profile_get, wiki_profile_summary_set,
        },
        profile::{NewProfile, archive_profile, create_profile, insert_profile},
        section::{add_catalog_section, create_section_body, set_subsection_hidden},
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);

fn vault() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    for scope in [STORY, LIBRARY] {
        initialize_scope(&vault, scope, 2).unwrap();
    }
    (directory, vault)
}

fn request(summary: Option<&str>, expected: Option<&str>) -> WikiProfileSummarySetReq {
    WikiProfileSummarySetReq {
        op_id: OpId::new(),
        profile_id: HANH,
        summary: summary.map(str::to_owned),
        expected_summary: expected.map(str::to_owned),
    }
}

fn set(vault: &Vault, summary: Option<&str>, expected: Option<&str>) -> Result<(), AppError> {
    wiki_profile_summary_set(vault, request(summary, expected), 20).map(drop)
}

fn refused(vault: &Vault, summary: Option<&str>, expected: Option<&str>) -> AppError {
    set(vault, summary, expected).unwrap_err()
}

fn list_request(scope_id: Uuid) -> WikiProfileListReq {
    WikiProfileListReq {
        scope_id: Some(scope_id),
        volume_id: None,
        types: None,
        after: None,
        limit: Some(200),
    }
}

/// Tóm tắt và dòng thay thế, đọc như nhau ở danh sách và trang hồ sơ.
fn shown(vault: &Vault, scope: Uuid, id: Uuid) -> (Value, Value) {
    let list = json!(
        vault
            .read(DbFile::Workspace, |conn| read_profile_list(
                conn,
                list_request(scope)
            ))
            .unwrap()
    );
    let row = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == json!(id))
        .unwrap();
    let page = json!(wiki_profile_get(vault, WikiProfileGetReq { profile_id: id }).unwrap());
    for key in ["summary", "body_line"] {
        assert_eq!(row.get(key), page.get(key), "{key}");
    }
    (row["summary"].clone(), row["body_line"].clone())
}

/// Tóm tắt qua hợp đồng đọc `wiki.v1`.
fn card_summary(vault: &Vault, id: Uuid) -> Option<String> {
    let request = ProfileGetRequest { ids: vec![id] };
    let card = vault
        .read(DbFile::Workspace, |conn| {
            WikiReadProvider.profile_get(conn, request)
        })
        .unwrap();
    card.profiles[0].summary.clone()
}

fn events(directory: &TestDirectory) -> i64 {
    directory
        .workspace()
        .query_row("SELECT count(*) FROM core_events", [], |row| row.get(0))
        .unwrap()
}

/// Viết bài cho mục Tổng quan của hồ sơ và trả đích của bài.
fn write_body(vault: &Vault, profile: Uuid, blocks: Value) -> DocTarget {
    let target = create_section_body(vault, OpId::new(), profile, "overview", 3).unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            let empty = body::read(tx, target)?.revision_id;
            let content = json!({"type": "doc", "content": blocks});
            body::save(tx, target, OpId::new(), empty, content, &[], 4)?;
            Ok(target)
        })
        .unwrap()
}

fn paragraph(id: &str, text: &str) -> Value {
    let content = if text.is_empty() {
        json!([])
    } else {
        json!([{"type": "text", "text": text}])
    };
    json!({"type": "paragraph", "attrs": {"id": id}, "content": content})
}

fn add_profile(vault: &Vault, scope_id: Uuid) -> Uuid {
    let request = NewProfile {
        op_id: OpId::new(),
        scope_id,
        title: "Ông Sáu",
        type_codes: &[],
    };
    let id = create_profile(vault, &request, 2).unwrap();
    add_catalog_section(vault, id, "overview", 0).unwrap();
    id
}

#[test]
fn a_summary_is_written_changed_and_cleared() {
    // Nghiệm thu P-K18 ca 1.
    let (directory, vault) = vault();
    set(&vault, Some("Người lái đò"), None).unwrap();
    assert_eq!(shown(&vault, STORY, HANH).0, "Người lái đò");
    assert_eq!(card_summary(&vault, HANH).as_deref(), Some("Người lái đò"));

    set(&vault, Some("Bác của Hạnh"), Some("Người lái đò")).unwrap();
    assert_eq!(shown(&vault, STORY, HANH).0, "Bác của Hạnh");

    // Chỉ có khoảng trắng là xóa, lưu trống chứ không lưu khoảng trắng.
    set(&vault, Some(" \n "), Some("Bác của Hạnh")).unwrap();
    let stored: Option<String> = directory
        .workspace()
        .query_row(
            "SELECT summary FROM wiki_profiles WHERE profile_id = ?1",
            [HANH.as_bytes()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored, None);
    assert_eq!(shown(&vault, STORY, HANH), (Value::Null, Value::Null));
    assert_eq!(card_summary(&vault, HANH), None);
}

#[test]
fn a_summary_is_one_line_of_at_most_200_visible_characters() {
    // Nghiệm thu P-K18 ca 1: «ế» gõ rời ba mã vẫn là một ký tự nhìn thấy.
    let (directory, vault) = vault();
    let longest = "e\u{302}\u{301}".repeat(200);
    set(&vault, Some(&longest), None).unwrap();
    assert_eq!(shown(&vault, STORY, HANH).0, longest);
    let before = events(&directory);
    for text in [
        "a".repeat(201),
        "Dòng một\nDòng hai".into(),
        "Dòng một\r\n".into(),
        "Dòng một\u{2028}Dòng hai".into(),
    ] {
        let error = refused(&vault, Some(&text), Some(&longest));
        assert_eq!(error.code, "input.invalid", "{text:?}");
        assert_eq!(error.fields.unwrap()[0].field, "summary");
    }
    assert_eq!(shown(&vault, STORY, HANH).0, longest);
    assert_eq!(events(&directory), before);
}

#[test]
fn a_long_summary_from_elsewhere_stays_readable() {
    // Nghiệm thu P-K18, Hợp đồng: tóm tắt dài đã có thì vẫn đọc, gửi lại nguyên văn không báo lỗi.
    let (directory, vault) = vault();
    let long = "Người giấu thư. ".repeat(40);
    directory
        .workspace()
        .execute(
            "UPDATE wiki_profiles SET summary = ?2 WHERE profile_id = ?1",
            params![HANH.as_bytes(), long],
        )
        .unwrap();
    assert_eq!(shown(&vault, STORY, HANH).0, long);
    set(&vault, Some(&long), Some(&long)).unwrap();
    set(&vault, Some("Người giấu thư"), Some(&long)).unwrap();
    assert_eq!(shown(&vault, STORY, HANH).0, "Người giấu thư");
}

#[test]
fn a_stale_summary_is_not_overwritten() {
    // Nghiệm thu P-K18 ca 3.
    let (directory, vault) = vault();
    set(&vault, Some("Người lái đò"), None).unwrap();
    let before = events(&directory);
    for expected in [None, Some("Bản cũ")] {
        for summary in [None, Some("Bác của Hạnh")] {
            assert_eq!(refused(&vault, summary, expected).code, "conflict.stale");
        }
    }
    // Nơi khác đã ghi đúng nội dung này rồi thì coi như xong, dù bản đang thấy đã cũ.
    set(&vault, Some("Người lái đò"), Some("Bản cũ")).unwrap();
    assert_eq!(shown(&vault, STORY, HANH).0, "Người lái đò");
    assert_eq!(events(&directory), before);
}

#[test]
fn a_retry_never_writes_the_summary_twice() {
    // Nghiệm thu P-K18 ca 8, kể cả khi tóm tắt đã về đúng nội dung lượt đầu trông đợi.
    let (directory, vault) = vault();
    let retry = || WikiProfileSummarySetReq {
        op_id: OpId(Uuid::from_u128(0x900)),
        ..request(Some("Người lái đò"), None)
    };
    wiki_profile_summary_set(&vault, retry(), 20).unwrap();
    let before = events(&directory);
    wiki_profile_summary_set(&vault, retry(), 21).unwrap();
    assert_eq!(events(&directory), before);

    set(&vault, None, Some("Người lái đò")).unwrap();
    let error = wiki_profile_summary_set(&vault, retry(), 22).err().unwrap();
    assert_eq!(error.code, "conflict.stale");
    assert_eq!(shown(&vault, STORY, HANH).0, Value::Null);
}

#[test]
fn a_summary_needs_an_editable_profile() {
    // Nghiệm thu P-K18 ca 8: Wiki tắt, hồ sơ ở Lưu trữ, kho chỉ đọc.
    let (directory, vault) = vault();
    let story = ScopeTarget::Story(StoryId(STORY));
    set_wiki_level(&vault, story, ModuleLevel::Off);
    assert_eq!(refused(&vault, Some("Tắt"), None).code, "module.off");
    set_wiki_level(&vault, story, ModuleLevel::Basic);
    archive_profile(
        &vault,
        &ArchiveOperation {
            op_id: OpId::new(),
            root_object_id: HANH,
            reason: None,
            now: 9,
        },
    )
    .unwrap();
    assert_eq!(refused(&vault, Some("Cất"), None).code, "notfound.archived");
    drop(vault);
    let vault = open_read_only(&directory);
    assert_eq!(
        refused(&vault, Some("Chỉ đọc"), None).code,
        "vault.read_only"
    );
}

/// Kho cần khả năng ghi mà bản app này không biết thì mở chỉ đọc.
pub(super) fn open_read_only(directory: &TestDirectory) -> Vault {
    directory
        .workspace()
        .execute(
            "INSERT INTO vault_capabilities
             (capability_key, owner_part, format_version, need_to_write, first_app_version, added_utc_ms)
             VALUES ('test.unknown', 'test', 1, 1, '9.0.0', 1)",
            [],
        )
        .unwrap();
    let vault = directory.open();
    assert!(vault.is_read_only());
    vault
}

#[test]
fn the_overview_body_stands_in_for_a_missing_summary() {
    // Nghiệm thu P-K18 ca 2: hồ sơ của Truyện và hồ sơ Dùng chung, khối và dòng trống ở đầu bài.
    let (_directory, vault) = vault();
    let shared = add_profile(&vault, LIBRARY);
    write_body(
        &vault,
        HANH,
        json!([
            paragraph("a", ""),
            paragraph("b", "  "),
            {"type": "paragraph", "attrs": {"id": "c"}, "content": [
                {"type": "hardBreak"},
                {"type": "text", "text": "Con gái "},
                {"type": "text", "text": "ông Sáu", "marks": [{"type": "bold"}]},
                {"type": "hardBreak"},
                {"type": "text", "text": "Dòng sau"},
            ]},
            paragraph("d", "Đoạn sau"),
        ]),
    );
    write_body(&vault, shared, json!([paragraph("a", "Người giữ bến")]));
    write_body(&vault, OTHER_PROFILE, json!([paragraph("a", " ")]));
    write_body(
        &vault,
        PLACE,
        json!([
            {"type": "heading", "attrs": {"id": "a", "level": 2}},
            {"type": "blockquote", "attrs": {"id": "b"}, "content": [paragraph("c", &"bến ".repeat(30))]},
        ]),
    );
    let line = "Con gái ông Sáu";
    assert_eq!(shown(&vault, STORY, HANH), (Value::Null, json!(line)));
    assert_eq!(card_summary(&vault, HANH), None);
    for (scope, id, expected) in [
        (LIBRARY, shared, json!("Người giữ bến")),
        (STORY, OTHER_PROFILE, Value::Null),
        (STORY, PLACE, json!("bến ".repeat(20))),
    ] {
        assert_eq!(shown(&vault, scope, id), (Value::Null, expected));
    }

    // Có tóm tắt thì dòng của bài nhường chỗ; xóa tóm tắt thì hiện lại.
    set(&vault, Some("Hạnh"), None).unwrap();
    assert_eq!(shown(&vault, STORY, HANH), (json!("Hạnh"), Value::Null));
    set(&vault, None, Some("Hạnh")).unwrap();
    assert_eq!(shown(&vault, STORY, HANH), (Value::Null, json!(line)));

    // Mục Tổng quan đã bỏ khỏi trang thì bài của nó không hiện ở danh sách.
    set_subsection_hidden(&vault, HANH, "overview", true).unwrap();
    assert_eq!(shown(&vault, STORY, HANH), (Value::Null, Value::Null));
}

#[test]
fn a_broken_body_only_loses_its_own_line() {
    // Nghiệm thu P-K18 ca 2: một bài hỏng ở giữa các hồ sơ lành.
    let (directory, vault) = vault();
    for (id, text) in [
        (HANH, "Lành một"),
        (OTHER_PROFILE, "Hỏng"),
        (PLACE, "Lành hai"),
    ] {
        write_body(&vault, id, json!([paragraph("a", text)]));
    }
    let changed = directory
        .workspace()
        .execute(
            "UPDATE content_blobs SET payload = X'00', stored_bytes = 1
             WHERE content_key IN (
               SELECT r.content_key FROM wiki_sections s
               JOIN doc_heads h ON h.doc_id = s.body_doc_id
               JOIN doc_revisions r ON r.revision_id = h.working_revision_id
               WHERE s.profile_id = ?1)",
            [OTHER_PROFILE.as_bytes()],
        )
        .unwrap();
    assert_eq!(changed, 1);
    for (id, expected) in [
        (HANH, json!("Lành một")),
        (OTHER_PROFILE, Value::Null),
        (PLACE, json!("Lành hai")),
    ] {
        assert_eq!(shown(&vault, STORY, id), (Value::Null, expected));
    }
}

/// Số lần chuẩn bị đọc nội dung bài khi mở danh sách của Truyện.
fn body_reads(conn: &Connection) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    conn.authorizer(Some(move |context: AuthContext<'_>| {
        if matches!(
            context.action,
            AuthAction::Read {
                table_name: "content_blobs",
                column_name: "payload"
            }
        ) {
            seen.fetch_add(1, Ordering::Relaxed);
        }
        Authorization::Allow
    }))
    .unwrap();
    read_profile_list(conn, list_request(STORY)).unwrap();
    conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
        .unwrap();
    count.load(Ordering::Relaxed)
}

#[test]
fn a_written_summary_skips_reading_the_body() {
    // Nghiệm thu P-K18 ca 2: chỉ hồ sơ trống tóm tắt mới đọc bài.
    let (directory, vault) = vault();
    for id in [HANH, OTHER_PROFILE] {
        write_body(&vault, id, json!([paragraph("a", "Bài")]));
    }
    assert_eq!(body_reads(&directory.workspace()), 2);
    set(&vault, Some("Hạnh"), None).unwrap();
    assert_eq!(body_reads(&directory.workspace()), 1);
}

/// Số đo của phiếu, chạy tay: `cargo test --release -p lilikan-core --lib -- --ignored --nocapture
/// measures_a_list_of_5000`.
#[test]
#[ignore = "số đo, chạy tay"]
fn measures_a_list_of_5000_profiles_without_summaries() {
    let (_directory, vault) = vault();
    // Mỗi bài 40 đoạn, khoảng 1.500 tiếng.
    let text = "Ông Sáu chèo đò qua bến Gió mỗi sớm. ".repeat(4);
    let blocks: Vec<_> = (0..40)
        .map(|index| paragraph(&format!("p{index}"), &format!("{index} {text}")))
        .collect();
    // Dựng thẳng trong một giao dịch để ca đo chỉ mất thời gian ở phần đọc.
    vault
        .write(DbFile::Workspace, |tx| {
            let context_id = tx.query_row(
                "SELECT context_id FROM contexts WHERE scope_id = ?1 AND context_kind = 'main'",
                [STORY.as_bytes()],
                |row| row.get(0).map(ContextId::from_bytes),
            )?;
            for _ in 0..5_000 {
                let profile = NewProfile {
                    op_id: OpId::new(),
                    scope_id: STORY,
                    title: "Ông Sáu",
                    type_codes: &[],
                };
                insert_profile(&vault, tx, &profile, None, 2)?;
                let doc = EdDocCreateReq {
                    op_id: OpId::new(),
                    context_id,
                    volume_id: None,
                    title: String::new(),
                    doc_kind: DocKind::Body,
                    language_tag: "vi".into(),
                };
                let doc_id = create_doc(tx, doc)?.doc_id;
                tx.execute(
                    "INSERT INTO wiki_sections (profile_id, section_code, body_doc_id)
                     VALUES (?1, 'overview', ?2)",
                    params![profile.op_id.0.as_bytes(), doc_id.to_bytes()],
                )?;
                let target = DocTarget { context_id, doc_id };
                let empty = body::read(tx, target)?.revision_id;
                let mut blocks = blocks.clone();
                blocks[0] = paragraph("p0", &doc_id.0.to_string());
                let content = json!({"type": "doc", "content": blocks});
                body::save(tx, target, OpId::new(), empty, content, &[], 4)?;
            }
            Ok(())
        })
        .unwrap();
    let walk = || {
        let started = Instant::now();
        let mut slowest = 0;
        let mut count = 0;
        let mut after = None;
        loop {
            let page_started = Instant::now();
            let request = WikiProfileListReq {
                after,
                ..list_request(STORY)
            };
            let page = vault
                .read(DbFile::Workspace, |conn| read_profile_list(conn, request))
                .unwrap();
            slowest = slowest.max(page_started.elapsed().as_millis());
            count += page.items.len();
            after = page.next;
            if after.is_none() {
                break;
            }
        }
        (count, started.elapsed().as_millis(), slowest)
    };
    let (count, total, slowest) = walk();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute("UPDATE wiki_profiles SET summary = 'x'", [])?;
            Ok(())
        })
        .unwrap();
    let (_, written, written_slowest) = walk();
    eprintln!(
        "{count} profiles: no summary {total} ms (slowest page {slowest} ms), \
         with summary {written} ms (slowest page {written_slowest} ms)"
    );
}

// Nghiệm thu P-F77 ca 8d: cầu mẫu đọc cùng tệp ở `sample-wiki-fields.test.js`.
#[test]
fn the_shared_summary_lengths_match_the_sample_bridge() {
    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        unit: String,
        repeat: usize,
        fits: bool,
    }
    let cases: Vec<Case> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../app/tests/fixtures/p-f77/summary-lengths.json"
    )))
    .unwrap();
    for case in cases {
        let (_directory, vault) = vault();
        let summary = case.unit.repeat(case.repeat);
        let sent = set(&vault, Some(&summary), None);
        assert_eq!(sent.is_ok(), case.fits, "{}: {sent:?}", case.name);
        let kept = card_summary(&vault, HANH);
        assert_eq!(kept, case.fits.then_some(summary), "{}", case.name);
    }
}
