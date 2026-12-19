//! Trường gói v1 và kiểm quan hệ lượt dùng của M1.

use std::collections::BTreeSet;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::common::{UtcMs, error::AppError};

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
    pub status_code: String,
    pub created_utc_ms: UtcMs,
    pub updated_utc_ms: UtcMs,
    pub tags: Vec<Tag>,
    pub usages: Vec<Usage>,
}

impl IdeaRecord {
    pub(super) fn parse(record: &Value) -> Result<Self, AppError> {
        let mut idea = Self::deserialize(record)
            .map_err(|error| unreadable(format!("Invalid Idea record: {error}")))?;
        idea.check_fields()?;
        idea.tags.sort_unstable_by_key(|tag| tag.tag_id);
        idea.usages.sort_unstable_by_key(|usage| usage.use_id);
        Ok(idea)
    }

    pub(super) fn check_fields(&self) -> Result<(), AppError> {
        if self.kind != IDEA_KIND || self.codec_version != VERSION {
            return Err(unreadable("Expected an Idea record with codec version 1"));
        }
        // Bản ghi v1 dùng miền SQLite M1 hiện hành.
        if !matches!(
            self.status_code.as_str(),
            "unused" | "planned" | "used" | "set_aside"
        ) {
            return Err(unreadable("Invalid Idea status_code"));
        }
        let mut tag_ids = BTreeSet::new();
        let mut tag_names = BTreeSet::new();
        if self
            .tags
            .iter()
            .any(|tag| !tag_ids.insert(tag.tag_id) || !tag_names.insert(tag.name.as_str()))
        {
            return Err(unreadable("Duplicate Idea tag"));
        }
        let mut use_ids = BTreeSet::new();
        let mut operation_ids = BTreeSet::new();
        for usage in &self.usages {
            if !use_ids.insert(usage.use_id) || !operation_ids.insert(usage.operation_id) {
                return Err(unreadable("Duplicate Idea usage"));
            }
            if usage.target_kind.is_empty()
                || !matches!(usage.use_code.as_str(), "planned" | "used")
                || usage.anchor_id.is_some() != usage.binding_no.is_some()
            {
                return Err(unreadable("Invalid Idea usage"));
            }
        }
        Ok(())
    }

    pub(super) fn resolve_usages(&mut self, workspace: &Connection) -> Result<(), AppError> {
        let mut present = Vec::with_capacity(self.usages.len());
        for mut usage in self.usages.drain(..) {
            if usage.has_dependencies(workspace)? {
                // Dấu ngoài phạm vi thuộc lượt chụp, không phải trường của bảng SQLite đích.
                usage.external_context = false;
                usage.external_target = false;
                present.push(usage);
            }
        }
        self.usages = present;
        Ok(())
    }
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
    pub external_context: bool,
    pub external_target: bool,
}

impl Usage {
    pub(super) fn check_source(&self, workspace: &Connection) -> Result<(), AppError> {
        self.has_dependencies(workspace).map(drop)
    }

    fn has_dependencies(&self, workspace: &Connection) -> Result<bool, AppError> {
        let has_context: bool = workspace.query_row(
            "SELECT EXISTS (SELECT 1 FROM contexts WHERE context_id = ?1)",
            [self.context_id.as_bytes()],
            |row| row.get(0),
        )?;
        let target: Option<(String, bool)> = workspace
            .query_row(
                "SELECT kind, presence = 'present' AND lifecycle <> 'purged_stub'
                 FROM objects WHERE object_id = ?1",
                [self.target_id.as_bytes()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let has_target = match target {
            Some((kind, present)) if kind == self.target_kind => present,
            Some(_) => return Err(unreadable("Idea usage target has a different kind")),
            None => false,
        };
        if (!has_context && !self.external_context) || (!has_target && !self.external_target) {
            return Err(unreadable("Missing required Idea usage context or target"));
        }
        if !has_context || !has_target {
            return Ok(false);
        }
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
        Ok(true)
    }
}

pub(super) fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}
