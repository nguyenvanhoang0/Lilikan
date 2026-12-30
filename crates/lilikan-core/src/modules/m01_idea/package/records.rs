//! Trường gói v1 và kiểm quan hệ lượt dùng của M1.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError};

use super::super::{IdeaCodes, validate_code};

pub(super) const IDEA_KIND: &str = "idea";
pub(super) const VERSION: u64 = 1;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct IdeaRecord {
    pub kind: String,
    pub codec_version: u64,
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub title: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub body_doc_id: Option<Uuid>,
    pub lifecycle_code: String,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
    pub tags: Vec<Tag>,
    pub placements: Vec<Placement>,
    pub usages: Vec<Usage>,
}

impl IdeaRecord {
    pub(super) fn parse(record: &Value) -> Result<Self, AppError> {
        let mut idea = Self::deserialize(record)
            .map_err(|error| unreadable(format!("Invalid Idea record: {error}")))?;
        idea.check_fields()?;
        idea.sort();
        Ok(idea)
    }

    /// Xếp như thứ tự đọc từ kho để so được hai bản ghi. Gọi lại sau khi đổi ID con.
    pub(super) fn sort(&mut self) {
        self.tags.sort_unstable_by_key(|tag| tag.tag_id);
        self.placements
            .sort_unstable_by_key(|placement| placement.context_id);
        self.usages.sort_unstable_by_key(|usage| usage.use_id);
    }

    /// Nơi dùng theo ID. Dựa vào thứ tự của `sort`, cũng là thứ tự đọc từ kho.
    pub(super) fn usage(&self, id: Uuid) -> Option<&Usage> {
        let found = self
            .usages
            .binary_search_by_key(&id, |usage| usage.use_id)
            .ok()?;
        self.usages.get(found)
    }

    pub(super) fn check_fields(&self) -> Result<(), AppError> {
        if self.kind != IDEA_KIND || self.codec_version != VERSION {
            return Err(unreadable("Expected an Idea record with codec version 1"));
        }
        check_code("lifecycle_code", &self.lifecycle_code, |codes| {
            &codes.lifecycle_code
        })?;
        let mut tag_ids = BTreeSet::new();
        let mut tag_names = BTreeSet::new();
        if self
            .tags
            .iter()
            .any(|tag| !tag_ids.insert(tag.tag_id) || !tag_names.insert(tag.name.as_str()))
        {
            return Err(unreadable("Duplicate Idea tag"));
        }
        let mut placement_contexts = BTreeSet::new();
        if self
            .placements
            .iter()
            .any(|placement| !placement_contexts.insert(placement.context_id))
        {
            return Err(unreadable("Duplicate Idea placement context"));
        }
        let mut use_ids = BTreeSet::new();
        let mut operation_ids = BTreeSet::new();
        for usage in &self.usages {
            if !use_ids.insert(usage.use_id) || !operation_ids.insert(usage.operation_id) {
                return Err(unreadable("Duplicate Idea usage"));
            }
            if usage.target_kind.is_empty()
                || usage.anchor_id.is_some() != usage.binding_no.is_some()
            {
                return Err(unreadable("Invalid Idea usage"));
            }
            check_code("use_code", &usage.use_code, |codes| &codes.use_code)?;
        }
        Ok(())
    }

    /// Bỏ lượt thuộc ngữ cảnh mà máy không có, như lúc nạp, nhưng không đòi đích.
    pub(super) fn keep_known_contexts(&mut self, workspace: &Connection) -> Result<(), AppError> {
        let mut kept = Vec::with_capacity(self.usages.len());
        for mut usage in self.usages.drain(..) {
            if !usage.has_context(workspace)? {
                continue;
            }
            usage.external_context = false;
            usage.external_target = None;
            kept.push(usage);
        }
        self.usages = kept;
        Ok(())
    }

    pub(super) fn resolve_usages(
        &mut self,
        workspace: &Connection,
        rule: UsageRule,
    ) -> Result<(), AppError> {
        let mut present = Vec::with_capacity(self.usages.len());
        for mut usage in self.usages.drain(..) {
            if usage.has_dependencies(workspace, rule)? {
                // Dấu ngoài phạm vi thuộc lượt chụp, không phải trường của bảng SQLite đích.
                usage.external_context = false;
                usage.external_target = None;
                present.push(usage);
            }
        }
        self.usages = present;
        Ok(())
    }
}

/// Cách xử lý nơi dùng thiếu ngữ cảnh hoặc đích ở kho.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum UsageRule {
    /// Phục hồi: kho dựng từ chính gói nên thiếu là gói hỏng.
    Restore,
    /// Nạp khi nhập: gói đã được kiểm đủ đích, nên nơi dùng thuộc nơi không có ở kho này
    /// (Truyện được Sao chép còn ý thì không) được bỏ.
    Import,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Tag {
    pub tag_id: Uuid,
    pub name: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub color: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Placement {
    pub context_id: Uuid,
    pub volume_id: Uuid,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExternalTarget {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub owner_scope_id: Option<Uuid>,
    pub purged: bool,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Usage {
    pub use_id: Uuid,
    pub context_id: Uuid,
    pub target_id: Uuid,
    pub target_kind: String,
    pub use_code: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub anchor_id: Option<Uuid>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub binding_no: Option<i64>,
    pub operation_id: Uuid,
    pub created_utc_ms: UtcMs,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub detached_utc_ms: Option<UtcMs>,
    pub was_used: bool,
    pub external_context: bool,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub external_target: Option<ExternalTarget>,
}

impl Usage {
    pub(super) fn capture_target(
        &mut self,
        workspace: &Connection,
        selected: bool,
    ) -> Result<(), AppError> {
        let target = self.read_target(workspace)?;
        if !selected || !target.available {
            self.external_target = Some(ExternalTarget {
                owner_scope_id: target.owner_scope_id,
                purged: target.purged,
            });
        }
        self.require_anchor(workspace)
    }

    /// Cùng ngữ cảnh và cùng đích, bỏ qua trạng thái dùng.
    pub(super) fn points_like(&self, other: &Self) -> bool {
        (self.context_id, self.target_id, &self.target_kind)
            == (other.context_id, other.target_id, &other.target_kind)
    }

    fn has_context(&self, workspace: &Connection) -> Result<bool, AppError> {
        Ok(workspace
            .prepare_cached("SELECT 1 FROM contexts WHERE context_id = ?1")?
            .exists([self.context_id.as_bytes()])?)
    }

    fn has_dependencies(&self, workspace: &Connection, rule: UsageRule) -> Result<bool, AppError> {
        if !self.has_context(workspace)? {
            return if self.external_context || rule == UsageRule::Import {
                Ok(false)
            } else {
                Err(unreadable("Missing required Idea usage context"))
            };
        }
        let Some(target) = self.find_target(workspace)? else {
            return if rule == UsageRule::Import {
                Ok(false)
            } else {
                Err(missing_target())
            };
        };
        // Đích có trong gói nhưng đã xóa vĩnh viễn ở máy: vẫn giữ nơi dùng, trỏ dòng đã xóa.
        if rule == UsageRule::Restore && !target.available && self.external_target.is_none() {
            return Err(unreadable("Missing required Idea usage target"));
        }
        self.require_anchor(workspace)?;
        Ok(true)
    }

    fn read_target(&self, workspace: &Connection) -> Result<UsageTarget, AppError> {
        self.find_target(workspace)?.ok_or_else(missing_target)
    }

    fn find_target(&self, workspace: &Connection) -> Result<Option<UsageTarget>, AppError> {
        let target = workspace
            .query_row(
                "SELECT kind, owner_scope_id, presence = 'present' AND lifecycle <> 'purged_stub',
                        lifecycle = 'purged_stub'
                 FROM objects WHERE object_id = ?1",
                [self.target_id.as_bytes()],
                |row| {
                    Ok(UsageTarget {
                        kind: row.get(0)?,
                        owner_scope_id: row.get::<_, Option<[u8; 16]>>(1)?.map(Uuid::from_bytes),
                        available: row.get(2)?,
                        purged: row.get(3)?,
                    })
                },
            )
            .optional()?;
        if target
            .as_ref()
            .is_some_and(|target| target.kind != self.target_kind)
        {
            return Err(unreadable("Idea usage target has a different kind"));
        }
        Ok(target)
    }

    fn require_anchor(&self, workspace: &Connection) -> Result<(), AppError> {
        if let (Some(anchor), Some(binding)) = (self.anchor_id, self.binding_no) {
            let exists: bool = workspace.query_row(
                "SELECT EXISTS (SELECT 1 FROM anchor_revisions
                 WHERE anchor_id = ?1 AND binding_no = ?2)",
                params![anchor.as_bytes(), binding],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(unreadable("Missing required Idea usage anchor binding"));
            }
        }
        Ok(())
    }
}

fn missing_target() -> AppError {
    unreadable("Missing Idea usage target in the object registry")
}

struct UsageTarget {
    kind: String,
    owner_scope_id: Option<Uuid>,
    available: bool,
    purged: bool,
}

fn check_code(
    field: &str,
    value: &str,
    allowed: impl FnOnce(&IdeaCodes) -> &[String],
) -> Result<(), AppError> {
    validate_code(field, value, allowed).map_err(|error| {
        if error.code == "input.invalid" {
            unreadable(format!("Invalid Idea {field}"))
        } else {
            error
        }
    })
}

pub(super) fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}
