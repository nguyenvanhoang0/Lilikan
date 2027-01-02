//! Ca dùng cấu hình N6 trên dữ liệu của kho và danh mục đã chốt.

mod catalog;
mod kit;
mod language;
mod local;
mod machine;
mod module;
pub(in crate::foundation) mod rebuild_rows;
mod received;
mod scope;
mod setting;
mod tool_edit;
mod tool_history;
mod tool_rows;
mod tools;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::common::id::{LibraryId, StoryId, VolumeId};

pub use kit::{CfgKitApplyReq, CfgKitApplyRes, Kit, KitAction, cfg_kit_apply};
pub use language::interface_language;
pub(crate) use language::scope_text_language;
pub(in crate::foundation) use language::translate_templates;
pub(in crate::foundation) use local::turn_recording_off;
pub use local::{
    CfgLocalGetReq, CfgLocalGetRes, CfgLocalSetReq, CfgLocalSetRes, LocalSettingSource,
    cfg_local_get, cfg_local_set, cfg_local_set_with_hooks,
};
pub use machine::{
    MachineSettings, cfg_machine_settings, cfg_machine_settings_apply, cfg_machine_settings_closed,
    cfg_machine_settings_restore,
};
pub use module::{
    CfgModuleSetReq, CfgModuleSetRes, InheritedChoice, ModuleChange, Selection, cfg_module_set,
};
pub use received::receive_story_defaults;
pub(in crate::foundation) use received::refresh_story_defaults;
pub(in crate::foundation) use scope::has_story_overrides;
pub(crate) use scope::read_scope_features;
pub(crate) use scope::read_scope_setting;
pub(in crate::foundation) use scope::read_scope_setting_including_archived;
pub use scope::{
    CfgScopeGetReq, CfgScopeGetRes, Effective, RulePreference, ScopeSource, cfg_scope_get,
};
pub(in crate::foundation) use setting::set_scope_setting;
pub use setting::{CfgScopeSetReq, CfgScopeSetRes, cfg_scope_set, cfg_scope_set_with_hooks};

pub use tools::{
    AppliedKit, ChangeToolsReq, ChangeToolsRes, ReadToolsRes, ToolsAction, ToolsEdit, ToolsState,
    ToolsTarget, VolumeTools, change_tools, read_tools,
};

/// Đích thiết lập được xác định bằng ID của đối tượng trong kho.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
#[ts(export)]
pub enum ScopeTarget {
    Library(LibraryId),
    Story(StoryId),
    Volume(VolumeId),
}

impl ScopeTarget {
    fn id(self) -> Uuid {
        match self {
            Self::Library(id) => id.0,
            Self::Story(id) => id.0,
            Self::Volume(id) => id.0,
        }
    }

    fn kind(self) -> &'static str {
        match self {
            Self::Library(_) => "library",
            Self::Story(_) => "story",
            Self::Volume(_) => "volume",
        }
    }
}

/// Mức của mô-đun tùy chọn theo DDL N6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ModuleLevel {
    Off,
    Basic,
    Adv,
}

impl ModuleLevel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Basic => "basic",
            Self::Adv => "adv",
        }
    }
}

/// Mức can thiệp kiểm tra theo danh mục và DDL N6.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RuleLevel {
    Off,
    Record,
    Warn,
    Confirm,
}

#[cfg(test)]
mod tests;
