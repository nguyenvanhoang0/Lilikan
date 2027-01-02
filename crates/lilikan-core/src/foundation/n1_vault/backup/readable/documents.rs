//! Bản chính và bản đang viết của từng Doc trong gói.

use std::collections::HashMap;

use serde_json::Value;
use uuid::Uuid;

use super::{
    UNTITLED,
    content::{ARCHIVED_PREFIX, Page, Place, Records, id, text, unreadable},
};
use crate::common::error::AppError;

#[derive(Default)]
pub(super) struct Documents<'a> {
    docs: HashMap<Uuid, &'a Value>,
    main_versions: HashMap<Uuid, Uuid>,
    /// Đầu của từng phiên bản còn dùng, xếp theo thứ tự lượt lưu.
    tips: HashMap<Uuid, Vec<Tip<'a>>>,
}

struct Tip<'a> {
    /// Gói của bản app cũ thiếu `write_seq` ở mọi lượt lưu, khi đó so bằng giờ lưu.
    order: (i64, i64),
    version_id: Uuid,
    version_no: i64,
    content_key: &'a str,
}

impl Records {
    pub(super) fn documents(&self, context: Uuid) -> Result<Documents<'_>, AppError> {
        let mut documents = Documents::default();
        for record in self.of("doc") {
            if let Some(doc) = id(record, "id") {
                documents.docs.insert(doc, record);
            }
        }
        for record in self.of("doc_head") {
            if id(record, "context_id") == Some(context)
                && let (Some(doc), Some(version)) =
                    (id(record, "doc_id"), id(record, "main_version_id"))
            {
                documents.main_versions.insert(doc, version);
            }
        }
        // Phiên bản đã bỏ vẫn nằm trong gói cùng dấu đã bỏ.
        let dropped = self.archived();
        let numbers: HashMap<_, _> = self
            .of("doc_version")
            .iter()
            .filter_map(|record| Some((id(record, "id")?, record["version_no"].as_i64()?)))
            .collect();
        let revisions: HashMap<_, _> = self
            .of("doc_revision")
            .iter()
            .filter_map(|record| Some((id(record, "id")?, record)))
            .collect();
        for record in self.of("doc_version_tip") {
            if id(record, "context_id") != Some(context) {
                continue;
            }
            let (Some(doc), Some(version_id), Some(revision)) = (
                id(record, "doc_id"),
                id(record, "version_id"),
                id(record, "revision_id").and_then(|id| revisions.get(&id)),
            ) else {
                return Err(unreadable("Invalid version tip record"));
            };
            if dropped.contains(&version_id) {
                continue;
            }
            documents.tips.entry(doc).or_default().push(Tip {
                order: (
                    revision["write_seq"].as_i64().unwrap_or_default(),
                    revision["saved_utc_ms"].as_i64().unwrap_or_default(),
                ),
                version_id,
                version_no: numbers.get(&version_id).copied().unwrap_or_default(),
                content_key: text(revision, "content_key")?,
            });
        }
        for tips in documents.tips.values_mut() {
            tips.sort_unstable_by_key(|tip| (tip.order, tip.version_id));
        }
        Ok(documents)
    }
}

impl Documents<'_> {
    pub(super) fn get(&self, doc: Uuid) -> Result<&Value, AppError> {
        self.docs
            .get(&doc)
            .copied()
            .ok_or_else(|| unreadable("Package is missing a document record"))
    }

    pub(super) fn add_draft(
        &self,
        doc: Uuid,
        archived: bool,
        pages: &mut Vec<Page>,
    ) -> Result<(), AppError> {
        let title = text(self.get(doc)?, "title")?;
        let title = if title.trim().is_empty() {
            UNTITLED
        } else {
            title
        };
        let page = Page {
            place: Place::Drafts,
            prefix: if archived { ARCHIVED_PREFIX } else { "" }.to_owned(),
            name: title.to_owned(),
            suffix: String::new(),
            heading: title.to_owned(),
            content_key: String::new(),
            skip_blank: false,
            working: false,
            translation: false,
        };
        self.add_pages(doc, page, pages)
    }

    /// Bản chính, và bản được sửa sau cùng khi đó là một phiên bản khác với nội dung khác.
    pub(super) fn add_pages(
        &self,
        doc: Uuid,
        page: Page,
        pages: &mut Vec<Page>,
    ) -> Result<(), AppError> {
        let missing = || unreadable("Package is missing a main version");
        let main_version = self.main_versions.get(&doc).ok_or_else(missing)?;
        let tips = self.tips.get(&doc).ok_or_else(missing)?;
        let main = tips
            .iter()
            .find(|tip| tip.version_id == *main_version)
            .ok_or_else(missing)?;
        let working = tips
            .last()
            .filter(|tip| tip.version_id != *main_version && tip.content_key != main.content_key)
            .map(|tip| Page {
                suffix: format!("{} (đang viết v{})", page.suffix, tip.version_no),
                content_key: tip.content_key.to_owned(),
                skip_blank: true,
                working: true,
                ..page.clone()
            });
        pages.push(Page {
            content_key: main.content_key.to_owned(),
            ..page
        });
        pages.extend(working);
        Ok(())
    }
}
