//! Nghiệm thu P-C24 qua API công khai: kho mới dùng được Timeline mà không bật gì.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::id::*,
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
    },
    modules::m04_tl::*,
};
use uuid::Uuid;

struct Dir(std::path::PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn new_vault() -> (Dir, Vault, StoryId) {
    let dir = Dir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
    template::seed(&dir.0);
    let vault = Vault::open(&dir.0).unwrap();
    // Truyện đầu tạo cả phạm vi Thư viện.
    let story = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
        .unwrap()
        .story_id;
    (dir, vault, story)
}

#[test]
fn case_1_new_story_creates_a_scene_right_away() {
    let (dir, vault, story_id) = new_vault();
    drop(vault);
    let vault = Vault::open(&dir.0).unwrap();
    let context = lib_story_get(&vault, LibStoryGetReq { story_id })
        .unwrap()
        .context_id;
    let timeline = create_timeline(&vault, context, OpId::new(), "Mùa gió chướng").unwrap();
    assert_eq!(timeline.kind, TimelineKind::Story);
    let fields = SceneFields {
        title: "Bến Gió",
        summary: None,
        type_code: None,
    };
    create_scene(
        &vault,
        timeline.key,
        OpId::new(),
        fields,
        ScenePosition {
            volume_id: None,
            before_scene_id: None,
        },
        2,
    )
    .unwrap();
}

#[test]
fn case_7_new_library_creates_a_standalone_timeline() {
    let (_dir, vault, _) = new_vault();
    let context = vault
        .read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT context_id FROM contexts WHERE context_kind = 'library'",
                [],
                |row| row.get(0).map(ContextId::from_bytes),
            )?)
        })
        .unwrap();
    let timeline = create_timeline(&vault, context, OpId::new(), "Dòng sông").unwrap();
    assert_eq!(timeline.kind, TimelineKind::Standalone);
}
