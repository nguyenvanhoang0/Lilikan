//! Nghiệm thu P-C35, bảng ca 3: tìm từ hay gặp ở trang Ý tưởng khi Truyện có nhiều bản văn.

use serde_json::json;

use super::*;
use crate::foundation::{
    n2_library::{LibChapterCreateReq, lib_chapter_create},
    n3_editor::{EdDocOpenReq, EdDocSaveReq, Editor, SaveKind},
};

/// Một Chương mà đoạn nào cũng khớp, để kết quả bản văn lấn át ý nếu không lọc đúng nguồn.
fn write_chapter(vault: &Vault, story: StoryId, text: &str) {
    let request = LibChapterCreateReq {
        op_id: OpId::new(),
        story_id: story,
        context_id: None,
        volume_id: None,
    };
    let doc_id = lib_chapter_create(vault, request, NOW).unwrap().doc_id;
    let context_id = vault
        .read(DbFile::Workspace, |conn| root_context(conn, story.0))
        .unwrap()
        .unwrap();
    let target = DocTarget { context_id, doc_id };
    let editor = Editor::new(vault.clone());
    let opened = editor
        .ed_doc_open(EdDocOpenReq {
            target,
            pane_id: "chapter".into(),
            is_main_pane: false,
            workspace_key: None,
            continue_writing: false,
        })
        .unwrap();
    let mut content = opened.content;
    content["content"] = (0..120)
        .map(|index| {
            json!({
                "type": "paragraph",
                "attrs": { "id": format!("p{index}") },
                "content": [{ "type": "text", "text": text }],
            })
        })
        .collect();
    editor
        .ed_doc_save(EdDocSaveReq {
            op_id: OpId::new(),
            target,
            pane_id: "chapter".into(),
            edit_token: editor.acquire_edit_rights(target, "chapter").unwrap(),
            expected_rev: opened.revision_id,
            save_kind: SaveKind::Auto,
            content,
        })
        .unwrap();
}

// Ý khớp ở thân, tiêu đề hay thẻ đều ra dù Chương có hơn nghìn đoạn khớp; ý của nơi khác thì không.
// Sửa thân mà chỉ mục chưa kịp thì ý đó chưa ra theo cả chữ cũ lẫn chữ mới, như trước P-C35.
#[test]
fn common_word_finds_ideas_by_body_title_and_tag_only() {
    let (_dir, vault, library, story) = fixture();
    let index = bind(&vault);
    for _ in 0..10 {
        write_chapter(&vault, story, "và rồi mưa");
    }
    let by_body = create(&vault, story.0, Some("Chìa khóa"), "Ông Bảy và chậu mai");
    let by_title = create(&vault, story.0, Some("Gió và cát"), "Dòng khác");
    let by_tag = create(&vault, story.0, Some("Thẻ"), "Dòng khác");
    let tag = create_tag(&vault, OpId::new(), story.0, "bến và đò").unwrap();
    link_tag(&vault, OpId::new(), by_tag, tag.id, true, NOW).unwrap();
    create(&vault, story.0, Some("Không khớp"), "Dòng khác");
    create(&vault, library, Some("Thư viện"), "và ở nơi khác");
    catch_up(&index);

    let found = |term: &str| {
        let ideas = search_ideas(&vault, page(story.0), term).unwrap();
        let mut ids: Vec<_> = ideas.into_iter().map(|idea| idea.id).collect();
        ids.sort();
        ids
    };
    let sorted = |mut ids: Vec<Uuid>| {
        ids.sort();
        ids
    };
    for term in ["và", "va"] {
        assert_eq!(found(term), sorted(vec![by_body, by_title, by_tag]));
    }

    let record = read_idea(&vault, by_body).unwrap();
    let change = EditIdea {
        op_id: OpId::new(),
        id: by_body,
        expected_rev: record.revision_id.unwrap(),
        expected_title: &record.title,
        title: Some(&record.title),
        body: "Ông Bảy với chậu quỳnh",
    };
    edit_idea(&vault, change, &[], NOW + 1).unwrap();
    assert_eq!(found("và"), sorted(vec![by_title, by_tag]));
    assert!(found("quỳnh").is_empty());
    catch_up(&index);
    assert_eq!(found("và"), sorted(vec![by_title, by_tag]));
    assert_eq!(found("quỳnh"), [by_body]);
}
