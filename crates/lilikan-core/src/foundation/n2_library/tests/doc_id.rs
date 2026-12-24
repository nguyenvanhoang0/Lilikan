use rusqlite::params;

use super::{TestVault, chapters, story};
use crate::{
    common::id::OpId,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::{
            LibChapterCreateReq, LibStoryGetReq, create_chapter_fixture, lib_chapter_create,
            lib_story_get,
        },
        n3_editor::{DocTarget, EdDocOpenReq, Editor},
    },
};

// Nghiệm thu P-A13: danh sách trả đúng Doc chính của từng Chương, mở được Doc trắng.
#[test]
fn lists_main_doc_of_each_chapter_and_opens_it() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let context_id = lib_story_get(vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let created: Vec<_> = (0..2)
        .map(|_| {
            create_chapter_fixture(
                vault,
                LibChapterCreateReq {
                    op_id: OpId::new(),
                    story_id,
                    context_id: None,
                    volume_id: None,
                },
                2,
            )
            .unwrap()
        })
        .collect();

    let listed: Vec<_> = chapters(vault, story_id, None)
        .into_iter()
        .map(|chapter| (chapter.chapter_id, chapter.doc_id))
        .collect();
    assert_eq!(
        listed,
        created
            .iter()
            .map(|c| (c.chapter_id, Some(c.doc_id)))
            .collect::<Vec<_>>()
    );

    let editor = Editor::new(Vault::open(&test.1).unwrap());
    for (_, doc_id) in listed {
        let opened = editor
            .ed_doc_open(EdDocOpenReq {
                continue_writing: false,
                target: DocTarget {
                    context_id,
                    doc_id: doc_id.unwrap(),
                },
                pane_id: "list".to_owned(),
                is_main_pane: false,
                workspace_key: None,
            })
            .unwrap();
        let nodes = opened.content["content"].as_array().unwrap();
        assert_eq!(nodes.len(), 1);
        assert!(nodes[0].get("content").is_none());
    }
}

// Miền P-A13: Chương chưa có Doc chính (dữ liệu trước P-A12) vẫn có trong danh sách, `doc_id` rỗng.
#[test]
fn chapter_without_main_doc_is_listed_with_null_doc_id() {
    let test = TestVault::new();
    let vault = test.vault();
    let story_id = story(vault);
    let created = lib_chapter_create(
        vault,
        LibChapterCreateReq {
            op_id: OpId::new(),
            story_id,
            context_id: None,
            volume_id: None,
        },
        2,
    )
    .unwrap();
    vault
        .write(DbFile::Workspace, |tx| {
            tx.execute(
                "DELETE FROM chapter_docs WHERE chapter_id = ?1",
                params![created.chapter_id.to_bytes()],
            )?;
            Ok(())
        })
        .unwrap();

    let listed = chapters(vault, story_id, None);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].chapter_id, created.chapter_id);
    assert_eq!(listed[0].doc_id, None);
    assert_eq!(listed[0].chapter_no, Some(1));
}
