//! Nghiệm thu P-K07: bài viết của mục, mỗi mục một Doc.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use rusqlite::{
    Connection,
    hooks::{AuthAction, AuthContext, Authorization},
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{HANH, OTHER_PROFILE, STORY, TestDirectory, sample_vault, set_wiki_level};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId, OpId, StoryId},
    },
    foundation::{
        n1_vault::{
            archive::ArchiveOperation,
            storage::{DbFile, Vault},
        },
        n2_library::{
            LibStoryCreateReq, VaultArchiveListReq, lib_story_create, vault_archive_list,
        },
        n3_editor::{DocTarget, EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
        n6_framework::configuration::{ModuleLevel, ScopeTarget},
    },
    modules::m02_wiki::{
        WikiReviewNames,
        catalog::initialize_scope,
        commands::{WikiSectionMoveReq, wiki_section_move},
        copy::copy_profile,
        lifecycle::{merge_profiles, purge_profile, undo_merge},
        profile::{NewProfile, archive_profile, create_profile, get_profile, restore_profile},
        scope::reference_profile,
        section::{
            Change, ProfileSection, add_catalog_section, change, create_section_body,
            create_subsection, list_sections, read_sections, set_subsection_hidden,
        },
    },
};

const LIBRARY: Uuid = Uuid::from_u128(1);
const PANE: &str = "main";

fn vault() -> (TestDirectory, Vault) {
    let (directory, vault) = sample_vault();
    for scope in [STORY, LIBRARY] {
        initialize_scope(&vault, scope, 2).unwrap();
    }
    (directory, vault)
}

fn body(vault: &Vault, profile: Uuid, code: &str) -> DocId {
    create_section_body(vault, OpId::new(), profile, code, 3)
        .unwrap()
        .doc_id
}

fn code_of<T>(result: Result<T, AppError>) -> String {
    result.err().expect("call should fail").code
}

fn sections(vault: &Vault, profile: Uuid) -> Vec<ProfileSection> {
    list_sections(vault, profile, true).unwrap()
}

fn section(vault: &Vault, profile: Uuid, code: &str) -> ProfileSection {
    sections(vault, profile)
        .into_iter()
        .find(|item| item.code == code)
        .unwrap()
}

/// Thứ tự các mục cùng cha, kể cả mục ẩn.
fn order(vault: &Vault, profile: Uuid, parent: Option<&str>) -> Vec<String> {
    sections(vault, profile)
        .into_iter()
        .filter(|item| item.parent_code.as_deref() == parent)
        .map(|item| item.code)
        .collect()
}

fn shown(vault: &Vault, profile: Uuid) -> Vec<String> {
    list_sections(vault, profile, false)
        .unwrap()
        .into_iter()
        .map(|item| item.code)
        .collect()
}

fn move_section(
    vault: &Vault,
    code: &str,
    parent: Option<&str>,
    position: i64,
) -> Result<(), AppError> {
    let req = WikiSectionMoveReq {
        op_id: OpId::new(),
        profile_id: HANH,
        section_code: code.into(),
        parent_code: parent.map(str::to_owned),
        position: Some(position),
    };
    wiki_section_move(vault, req, 4).map(drop)
}

fn target(vault: &Vault, doc: DocId) -> DocTarget {
    let context_id = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id FROM doc_heads WHERE doc_id = ?1",
                [doc.to_bytes()],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap();
    DocTarget {
        context_id,
        doc_id: doc,
    }
}

fn paragraph(text: &str) -> Value {
    json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "attrs": {"id": "p1"},
            "content": [{"type": "text", "text": text}],
        }],
    })
}

fn open(editor: &Editor, target: DocTarget) -> Result<(Uuid, String), AppError> {
    let doc = editor.ed_doc_open(EdDocOpenReq {
        target,
        pane_id: PANE.into(),
        is_main_pane: true,
        workspace_key: Some("writing".into()),
        continue_writing: false,
    })?;
    let text = doc.content["content"][0]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    Ok((doc.revision_id, text))
}

/// Mở rồi lưu qua đúng đường của editor.
fn write_text(editor: &Editor, target: DocTarget, text: &str) -> Result<(), AppError> {
    let (expected_rev, _) = open(editor, target)?;
    let edit_token = editor.acquire_edit_rights(target, PANE)?;
    save_text(editor, target, edit_token, expected_rev, text)?;
    editor.release_edit_rights(edit_token)
}

fn save_text(
    editor: &Editor,
    target: DocTarget,
    edit_token: Uuid,
    expected_rev: Uuid,
    text: &str,
) -> Result<(), AppError> {
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: PANE.into(),
            edit_token,
            expected_rev,
            save_kind: SaveKind::Auto,
            content: paragraph(text),
        })
        .map(drop)
}

fn operation(root: Uuid) -> ArchiveOperation<'static> {
    ArchiveOperation {
        op_id: OpId::new(),
        root_object_id: root,
        reason: None,
        now: 9,
    }
}

fn doc_count(directory: &TestDirectory) -> i64 {
    directory
        .workspace()
        .query_row("SELECT count(*) FROM docs", [], |row| row.get(0))
        .unwrap()
}

fn add_story(vault: &Vault) -> Uuid {
    let story = lib_story_create(vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    set_wiki_level(vault, ScopeTarget::Story(story), ModuleLevel::Basic);
    story.0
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
fn each_section_keeps_its_own_body_after_reopening() {
    // Nghiệm thu P-K07 ca 1.
    let (directory, vault) = vault();
    add_catalog_section(&vault, HANH, "personality", 1).unwrap();
    let secret = create_subsection(&vault, HANH, "overview", "Bí mật", 0).unwrap();
    let codes = ["overview", "personality", &secret];
    let docs = codes.map(|code| body(&vault, HANH, code));
    let editor = Editor::new(vault.clone());
    for (doc, text) in docs.iter().zip(["Tổng quan", "Ít nói", "Giữ thư"]) {
        write_text(&editor, target(&vault, *doc), text).unwrap();
    }
    set_subsection_hidden(&vault, HANH, "personality", true).unwrap();
    add_catalog_section(&vault, HANH, "personality", 0).unwrap();
    drop((editor, vault));

    let vault = directory.open();
    let editor = Editor::new(vault.clone());
    for ((code, doc), text) in codes
        .iter()
        .zip(docs)
        .zip(["Tổng quan", "Ít nói", "Giữ thư"])
    {
        let saved = section(&vault, HANH, code);
        assert_eq!(saved.body_doc_id, Some(doc), "{code}");
        assert!(!saved.hidden, "{code}");
        assert_eq!(open(&editor, target(&vault, doc)).unwrap().1, text);
    }
    let conn = directory.workspace();
    let legacy: i64 = conn
        .query_row(
            "SELECT count(*) FROM wiki_profiles WHERE body_doc_id IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(legacy, 0);
}

#[test]
fn rejects_sections_that_are_not_on_the_profile() {
    // Nghiệm thu P-K07 ca 2.
    let (directory, vault) = vault();
    let before = doc_count(&directory);
    for code in ["personality", "no_such_section"] {
        let error = create_section_body(&vault, OpId::new(), HANH, code, 3).unwrap_err();
        assert_eq!(error.code, "input.invalid");
        assert_eq!(error.fields.unwrap()[0].field, "section_code");
    }
    assert_eq!(doc_count(&directory), before);
}

#[test]
fn creating_twice_returns_the_same_body() {
    // Nghiệm thu P-K07 ca 3.
    let (directory, vault) = vault();
    let before = doc_count(&directory);
    let op = OpId::new();
    let first = create_section_body(&vault, op, HANH, "overview", 3).unwrap();
    assert_eq!(body(&vault, HANH, "overview"), first.doc_id);
    assert_eq!(
        create_section_body(&vault, op, HANH, "overview", 5).unwrap(),
        first
    );
    assert_eq!(doc_count(&directory), before + 1);
}

#[test]
fn an_operation_cannot_serve_two_sections() {
    // Nghiệm thu P-K07 ca 12, kể cả khi mục kia đã có bài và khi mã là ID của đối tượng khác.
    let (directory, vault) = vault();
    add_catalog_section(&vault, HANH, "personality", 1).unwrap();
    let op = OpId::new();
    create_section_body(&vault, op, HANH, "overview", 3).unwrap();
    let before = doc_count(&directory);
    let create = |op, profile, code| code_of(create_section_body(&vault, op, profile, code, 3));
    assert_eq!(create(op, HANH, "personality"), "conflict.state");
    assert_eq!(create(op, OTHER_PROFILE, "overview"), "conflict.state");
    assert_eq!(create(OpId(HANH), HANH, "personality"), "conflict.state");
    assert_eq!(doc_count(&directory), before);
    assert_eq!(section(&vault, HANH, "personality").body_doc_id, None);
    body(&vault, HANH, "personality");
    assert_eq!(create(op, HANH, "personality"), "conflict.state");
}

#[test]
fn removing_and_moving_sections_keeps_each_body() {
    // Nghiệm thu P-K07 ca 4.
    let (_directory, vault) = vault();
    for (position, code) in ["personality", "abilities"].into_iter().enumerate() {
        add_catalog_section(&vault, HANH, code, position as i64 + 1).unwrap();
    }
    let children = ["Bí mật", "Nỗi sợ"]
        .map(|name| create_subsection(&vault, HANH, "personality", name, 0).unwrap());
    move_section(&vault, &children[1], None, 1).unwrap();
    let codes = ["overview", "personality", "abilities", &children[0]];
    let docs = codes.map(|code| body(&vault, HANH, code));
    let assert_bodies = || {
        for (code, doc) in codes.iter().zip(docs) {
            assert_eq!(section(&vault, HANH, code).body_doc_id, Some(doc));
        }
    };

    set_subsection_hidden(&vault, HANH, "personality", true).unwrap();
    assert!(!shown(&vault, HANH).contains(&"personality".to_owned()));
    assert_bodies();
    add_catalog_section(&vault, HANH, "personality", 0).unwrap();
    assert!(shown(&vault, HANH).contains(&"personality".to_owned()));
    // Về đúng chỗ cũ, không theo vị trí gửi lên.
    assert_eq!(
        order(&vault, HANH, None),
        ["overview", "personality", "abilities"]
    );

    let inner = order(&vault, HANH, Some("personality"));
    move_section(&vault, "personality", None, 0).unwrap();
    assert_eq!(
        order(&vault, HANH, None),
        ["personality", "overview", "abilities"]
    );
    assert_eq!(order(&vault, HANH, Some("personality")), inner);
    move_section(&vault, "personality", None, 9).unwrap();
    assert_eq!(
        order(&vault, HANH, None),
        ["overview", "abilities", "personality"]
    );
    move_section(&vault, &children[1], None, 0).unwrap();
    assert_eq!(
        order(&vault, HANH, Some("personality")),
        [children[1].clone(), children[0].clone()]
    );
    let error = move_section(&vault, "personality", Some("overview"), 0).unwrap_err();
    assert_eq!(error.code, "input.invalid");
    assert_eq!(
        code_of(move_section(&vault, "habitat", None, 0)),
        "notfound.object"
    );
    assert_bodies();
}

#[test]
fn a_late_retry_of_adding_does_not_show_a_removed_section() {
    // Nghiệm thu P-K07 ca 4, ca kề: MHT-06, lượt gửi lại đến sau khi tác giả bỏ mục.
    let (_directory, vault) = vault();
    let op = OpId::new();
    let add = |op| change(&vault, op, HANH, 3, "personality", Some(1), Change::Add);
    add(op).unwrap();
    set_subsection_hidden(&vault, HANH, "personality", true).unwrap();
    add(op).unwrap();
    assert!(section(&vault, HANH, "personality").hidden);
    add(OpId::new()).unwrap();
    assert!(!section(&vault, HANH, "personality").hidden);
}

#[test]
fn hiding_a_root_section_keeps_the_flags_inside() {
    // Nghiệm thu P-K07 ca 16.
    let (_directory, vault) = vault();
    let [kept, removed] = ["Bí mật", "Nỗi sợ"]
        .map(|name| create_subsection(&vault, HANH, "overview", name, 0).unwrap());
    set_subsection_hidden(&vault, HANH, &removed, true).unwrap();
    set_subsection_hidden(&vault, HANH, "overview", true).unwrap();
    assert!(shown(&vault, HANH).is_empty());
    assert!(!section(&vault, HANH, &kept).hidden);
    set_subsection_hidden(&vault, HANH, "overview", false).unwrap();
    assert_eq!(shown(&vault, HANH), ["overview".to_owned(), kept]);
    assert!(section(&vault, HANH, &removed).hidden);
}

fn archived(vault: &Vault) -> Value {
    let req: VaultArchiveListReq = serde_json::from_value(json!({"limit": 20})).unwrap();
    json!(vault_archive_list(vault, req, &[&WikiReviewNames]).unwrap())
}

#[test]
fn archiving_a_profile_carries_every_body() {
    // Nghiệm thu P-K07 ca 5.
    let (_directory, vault) = vault();
    add_catalog_section(&vault, HANH, "personality", 1).unwrap();
    let secret = create_subsection(&vault, HANH, "overview", "Bí mật", 0).unwrap();
    let docs = ["overview", "personality", &secret].map(|code| body(&vault, HANH, code));
    set_subsection_hidden(&vault, HANH, "personality", true).unwrap();
    let editor = Editor::new(vault.clone());
    let opened = target(&vault, docs[0]);
    let (revision, _) = open(&editor, opened).unwrap();
    let token = editor.acquire_edit_rights(opened, PANE).unwrap();

    archive_profile(&vault, &operation(HANH)).unwrap();
    assert_eq!(
        code_of(save_text(&editor, opened, token, revision, "Muộn")),
        "notfound.archived"
    );
    assert_eq!(
        code_of(create_section_body(
            &vault,
            OpId::new(),
            HANH,
            "overview",
            3
        )),
        "notfound.archived"
    );
    for doc in docs {
        assert_eq!(
            vault.read_object(doc.0).unwrap().unwrap().lifecycle,
            "archived"
        );
    }
    let page = archived(&vault);
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["items"][0]["object_id"], json!(HANH));
    assert_eq!(
        page["counts"],
        json!([{"item_kind": "wiki_profile", "count": 1}])
    );

    restore_profile(&vault, &operation(HANH)).unwrap();
    drop(editor);
    let editor = Editor::new(vault.clone());
    for doc in docs {
        write_text(&editor, target(&vault, doc), "Sau khôi phục").unwrap();
    }
    assert!(section(&vault, HANH, "personality").hidden);
}

#[test]
fn a_shared_profile_has_one_body_for_every_story() {
    // Nghiệm thu P-K07 ca 6.
    let (directory, vault) = vault();
    let shared = add_profile(&vault, LIBRARY);
    let stories = [STORY, add_story(&vault)];
    for story in stories {
        reference_profile(&vault, story, shared, 3).unwrap();
    }
    let before = doc_count(&directory);
    let docs = stories.map(|_| body(&vault, shared, "overview"));
    assert_eq!(docs[0], docs[1]);
    assert_eq!(doc_count(&directory), before + 1);
    let kind_of = |doc| -> String {
        directory
            .workspace()
            .query_row(
                "SELECT context_kind FROM contexts WHERE context_id = ?1",
                [target(&vault, doc).context_id.to_bytes()],
                |row| row.get(0),
            )
            .unwrap()
    };
    assert_eq!(kind_of(docs[0]), "library");
    assert_eq!(kind_of(body(&vault, HANH, "overview")), "main");
}

#[test]
fn wiki_off_blocks_creation_but_not_reading() {
    // Nghiệm thu P-K07 ca 8.
    let (directory, vault) = vault();
    add_catalog_section(&vault, HANH, "personality", 1).unwrap();
    let doc = body(&vault, HANH, "overview");
    set_wiki_level(&vault, ScopeTarget::Story(StoryId(STORY)), ModuleLevel::Off);
    let before = doc_count(&directory);
    for code in ["overview", "personality"] {
        assert_eq!(
            code_of(create_section_body(&vault, OpId::new(), HANH, code, 3)),
            "module.off"
        );
    }
    assert_eq!(doc_count(&directory), before);
    assert_eq!(section(&vault, HANH, "overview").body_doc_id, Some(doc));
}

fn count_selects(conn: &Connection, profile: Uuid) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&count);
    conn.authorizer(Some(move |context: AuthContext<'_>| {
        if matches!(context.action, AuthAction::Select) {
            seen.fetch_add(1, Ordering::Relaxed);
        }
        Authorization::Allow
    }))
    .unwrap();
    let rows = read_sections(conn, STORY, profile, true).unwrap();
    conn.authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
        .unwrap();
    assert!(rows.iter().all(|row| row.body_doc_id.is_some()));
    count.load(Ordering::Relaxed)
}

#[test]
fn reading_sections_does_not_query_per_section() {
    // Nghiệm thu P-K07 ca 11: 18 mục, mục nào cũng có bài.
    let (directory, vault) = vault();
    let conn = directory.workspace();
    let codes: Vec<String> = conn
        .prepare("SELECT section_code FROM wiki_section_catalog WHERE scope_id = ?1")
        .unwrap()
        .query_map([STORY.as_bytes()], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(codes.len(), 18);
    for code in &codes {
        add_catalog_section(&vault, HANH, code, 0).unwrap();
        body(&vault, HANH, code);
    }
    body(&vault, OTHER_PROFILE, "overview");
    assert_eq!(
        count_selects(&conn, HANH),
        count_selects(&conn, OTHER_PROFILE)
    );
}

#[test]
fn copying_one_profile_gives_the_copy_its_own_bodies() {
    // Nghiệm thu P-K08 ca 9: nguồn ở Thư viện và ở Truyện khác, một bài của mục đang ẩn.
    let (directory, vault) = vault();
    let editor = Editor::new(vault.clone());
    let destination = add_story(&vault);
    for scope in [LIBRARY, STORY] {
        let source = add_profile(&vault, scope);
        add_catalog_section(&vault, source, "personality", 1).unwrap();
        add_catalog_section(&vault, source, "status", 2).unwrap();
        for (code, text) in [("overview", "Lái đò"), ("personality", "Ít nói")] {
            write_text(&editor, target(&vault, body(&vault, source, code)), text).unwrap();
        }
        set_subsection_hidden(&vault, source, "personality", true).unwrap();
        let before = doc_count(&directory);
        let op = OpId::new();
        copy_profile(&vault, op, source, destination, 5).unwrap();
        // Gửi lại không chép bài lần hai.
        copy_profile(&vault, op, source, destination, 6).unwrap();
        assert_eq!(doc_count(&directory), before + 2);
        assert_eq!(section(&vault, op.0, "status").body_doc_id, None);
        assert!(section(&vault, op.0, "personality").hidden);

        let text = |profile, code| {
            let doc = section(&vault, profile, code).body_doc_id.unwrap();
            open(&editor, target(&vault, doc)).unwrap().1
        };
        assert_eq!(text(op.0, "overview"), "Lái đò");
        assert_eq!(text(op.0, "personality"), "Ít nói");
        let copied = target(
            &vault,
            section(&vault, op.0, "overview").body_doc_id.unwrap(),
        );
        let owner = vault.read_object(copied.doc_id.0).unwrap().unwrap();
        assert_eq!(owner.owner_scope_id, Some(destination));
        write_text(&editor, copied, "Sửa ở bản sao").unwrap();
        assert_eq!(text(source, "overview"), "Lái đò");
    }
}

#[test]
fn merging_a_profile_with_a_body_is_refused() {
    // Nghiệm thu P-K07 ca 13, phần gộp, tới khi có P-K09.
    let (directory, vault) = vault();
    let elsewhere = add_profile(&vault, STORY);
    body(&vault, elsewhere, "overview");
    set_subsection_hidden(&vault, elsewhere, "overview", true).unwrap();
    assert_eq!(
        code_of(merge_profiles(&vault, OpId::new(), elsewhere, HANH, 5)),
        "conflict.state"
    );
    assert_eq!(get_profile(&vault, elsewhere).unwrap().id, elsewhere);

    // Bài ở đích giữ nguyên qua gộp và hoàn tác, vì gộp không đụng mục của đích.
    let doc = section(&vault, elsewhere, "overview").body_doc_id;
    let merge = merge_profiles(&vault, OpId::new(), OTHER_PROFILE, elsewhere, 6).unwrap();
    undo_merge(&vault, merge, 7).unwrap();
    assert_eq!(section(&vault, elsewhere, "overview").body_doc_id, doc);
    let orphan: i64 = directory
        .workspace()
        .query_row(
            "SELECT count(*) FROM docs d WHERE d.doc_kind = 'body'
               AND NOT EXISTS (SELECT 1 FROM wiki_sections s WHERE s.body_doc_id = d.doc_id)",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(orphan, 0);
}

#[test]
fn purging_a_profile_leaves_no_usable_body() {
    // Nghiệm thu P-K07 ca 14.
    let (_directory, vault) = vault();
    add_catalog_section(&vault, HANH, "personality", 1).unwrap();
    let docs = ["overview", "personality"].map(|code| body(&vault, HANH, code));
    set_subsection_hidden(&vault, HANH, "personality", true).unwrap();
    let editor = Editor::new(vault.clone());
    let opened = target(&vault, docs[0]);
    let (revision, _) = open(&editor, opened).unwrap();
    let token = editor.acquire_edit_rights(opened, PANE).unwrap();
    archive_profile(&vault, &operation(HANH)).unwrap();
    purge_profile(&vault, &operation(HANH)).unwrap();
    for doc in docs {
        assert_eq!(
            vault.read_object(doc.0).unwrap().unwrap().lifecycle,
            "purged_stub"
        );
        let error = code_of(open(&editor, target(&vault, doc)));
        assert!(error.starts_with("notfound."), "{error}");
    }
    let error = code_of(save_text(&editor, opened, token, revision, "Muộn"));
    assert!(error.starts_with("notfound."), "{error}");
}
