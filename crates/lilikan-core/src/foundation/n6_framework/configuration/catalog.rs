//! Đọc trực tiếp các mục cấu hình của danh_muc_ma.toml.

use std::{collections::BTreeMap, sync::OnceLock};

use serde::Deserialize;
use serde_json::Value;

use super::{ModuleLevel, RuleLevel, library_tools::JOURNEY};
use crate::common::error::{AppError, FieldError};

#[derive(Deserialize)]
pub(super) struct Catalog {
    #[serde(rename = "phan")]
    parts: BTreeMap<String, String>,
    #[serde(rename = "mo_dun_can")]
    pub(super) dependencies: BTreeMap<String, Vec<String>>,
    #[serde(rename = "feature")]
    pub(super) features: BTreeMap<String, Feature>,
    #[serde(rename = "setting")]
    pub(super) settings: Settings,
    #[serde(rename = "rule")]
    pub(super) rules: BTreeMap<String, Rule>,
    #[serde(rename = "kit_base")]
    pub(super) kit_bases: BTreeMap<String, KitLayer>,
    #[serde(rename = "kit_pack")]
    pub(super) kit_packs: BTreeMap<String, KitLayer>,
    #[serde(rename = "kit_new_story")]
    pub(super) new_story_kit: NewStoryKit,
}

/// Công cụ chỉ chạy theo cả Truyện: mã của chúng xét công tắc ở Truyện, nên Quyển không có giá trị riêng (P-F62).
pub(super) const STORY_WIDE: [&str; 4] = ["m03_rel", "m05_cal", "m06_prop", "m07_moc"];

impl Catalog {
    /// Mô-đun có lựa chọn riêng ở loại phạm vi này. Hành trình viết chỉ có ở Thư viện.
    pub(super) fn is_chosen_at(module: &str, target_kind: &str) -> bool {
        match target_kind {
            "library" => true,
            "volume" => module != JOURNEY && !STORY_WIDE.contains(&module),
            _ => module != JOURNEY,
        }
    }

    pub(super) fn is_feature_chosen_at(&self, key: &str, target_kind: &str) -> bool {
        self.features
            .get(key)
            .is_none_or(|feature| Self::is_chosen_at(&feature.owner, target_kind))
    }

    pub(super) fn modules(&self) -> impl Iterator<Item = &String> {
        self.parts.keys().filter(|code| code.starts_with('m'))
    }

    pub(super) fn contains_module(&self, code: &str) -> bool {
        code.starts_with('m') && self.parts.contains_key(code)
    }
}

#[derive(Deserialize)]
pub(super) struct Feature {
    #[serde(rename = "chu")]
    pub(super) owner: String,
    #[serde(rename = "muc")]
    pub(super) tier: FeatureTier,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum FeatureTier {
    Core,
    Basic,
    Adv,
}

impl FeatureTier {
    pub(super) fn minimum_level(self) -> ModuleLevel {
        match self {
            Self::Core => ModuleLevel::Off,
            Self::Basic => ModuleLevel::Basic,
            Self::Adv => ModuleLevel::Adv,
        }
    }
}

#[derive(Deserialize)]
pub(super) struct Settings {
    pub(super) scope: BTreeMap<String, Setting>,
    pub(super) local: BTreeMap<String, Setting>,
}

#[derive(Deserialize)]
pub(super) struct Setting {
    #[serde(rename = "kieu")]
    pub(super) kind: SettingKind,
    #[serde(rename = "mac_dinh")]
    pub(super) default: Value,
    #[serde(rename = "chon", default)]
    pub(super) choices: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SettingKind {
    Bool,
    Enum,
    String,
    Uuid,
    Int,
}

#[derive(Deserialize)]
pub(super) struct Rule {
    #[serde(rename = "muc")]
    pub(super) default: RuleLevel,
    #[serde(rename = "phien_ban")]
    pub(super) version: i64,
}

#[derive(Deserialize)]
pub(super) struct KitLayer {
    #[serde(rename = "tinh_nang")]
    pub(super) features: Vec<String>,
    #[serde(rename = "kiem_tra")]
    pub(super) policy: RuleLevel,
}

/// Bộ mà Thư viện dùng khi tác giả chưa áp bộ nào, nên Truyện mới nhận theo.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct NewStoryKit {
    pub(super) base: String,
}

pub(super) fn catalog() -> Result<&'static Catalog, AppError> {
    static CATALOG: OnceLock<Result<Catalog, AppError>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            toml::from_str(include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../docs/phat-trien/sqlite/danh_muc_ma.toml"
            )))
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub(super) fn invalid(field: &str, detail: impl Into<String>) -> AppError {
    let mut error = AppError::new("input.invalid").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}
