//! Nghiệm thu P-C25 qua API công khai: bật Quan hệ kéo Wiki thì dùng được cả hai ngay.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

use lilikan_core::{
    common::{error::AppError, id::*},
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n2_library::*,
        n6_framework::configuration::*,
    },
    modules::{
        m02_wiki::{WikiReadProvider, profile::*},
        m03_rel::*,
    },
};
use uuid::Uuid;

struct Dir(std::path::PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Story {
    vault: Vault,
    _dir: Dir,
    id: StoryId,
}

impl Story {
    fn new() -> Self {
        let dir = Dir(std::env::temp_dir().join(format!("lilikan-{}", Uuid::new_v4())));
        template::seed(&dir.0);
        let vault = Vault::open(&dir.0).unwrap();
        let id = lib_story_create(&vault, LibStoryCreateReq { op_id: OpId::new() }, 1)
            .unwrap()
            .story_id;
        Self {
            vault,
            _dir: dir,
            id,
        }
    }

    fn change(&self, edit: ToolsEdit) {
        let target = ToolsTarget::Story(self.id);
        let stamp = read_tools(&self.vault, target).unwrap().stamp;
        let req = ChangeToolsReq {
            op_id: OpId::new(),
            target,
            stamp: Some(stamp),
            action: ToolsAction::Apply { edit },
        };
        change_tools(&self.vault, req, 2).unwrap();
    }

    fn profile(&self, title: &str) -> Result<Uuid, AppError> {
        let req = NewProfile {
            op_id: OpId::new(),
            scope_id: self.id.0,
            title,
            type_codes: &["character"],
        };
        create_profile(&self.vault, &req, 3)
    }

    /// Tạo hai hồ sơ rồi nối bằng một quan hệ.
    fn relate(&self) -> Result<(), AppError> {
        let source = self.profile("Sáu")?;
        let target = self.profile("Hạnh")?;
        seed_types(&self.vault, self.id.0, 3)?;
        let context = lib_story_get(&self.vault, LibStoryGetReq { story_id: self.id })?.context_id;
        let type_id = self.vault.read(DbFile::Workspace, |conn| {
            Ok(conn.query_row(
                "SELECT type_id FROM rel_types
                 WHERE from_types LIKE '%character%' AND to_types LIKE '%character%'
                 ORDER BY family_no, name LIMIT 1",
                [],
                |row| row.get(0).map(Uuid::from_bytes),
            )?)
        })?;
        create_relation(
            &self.vault,
            &WikiReadProvider,
            &Relation {
                id: Uuid::new_v4(),
                context: context.0,
                type_id,
                source,
                target,
                note: None,
                variant: None,
                important: None,
                spans: vec![],
            },
            4,
        )?;
        Ok(())
    }
}

fn style(base: &str) -> ToolsEdit {
    ToolsEdit::Kit {
        base: base.into(),
        packs: vec![],
        keep_received: false,
        library_journey: false,
    }
}

#[test]
fn case_2_relations_turned_on_in_a_free_story_work_with_wiki() {
    let story = Story::new();
    story.change(style("free"));
    assert_eq!(story.profile("Sáu").unwrap_err().code, "module.off");
    story.change(ToolsEdit::Switch {
        module: "m03_rel".into(),
        on: true,
    });
    story.relate().unwrap();
}

#[test]
fn case_16_own_relations_keep_wiki_usable_after_a_style_change() {
    let story = Story::new();
    story.change(ToolsEdit::Level {
        module: "m03_rel".into(),
        level: ModuleLevel::Adv,
    });
    story.change(style("free"));
    story.relate().unwrap();
}
