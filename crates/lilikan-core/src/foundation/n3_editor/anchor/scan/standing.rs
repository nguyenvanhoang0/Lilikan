//! Neo so với bản đang viết, để nơi đọc nói đúng chỗ còn khớp hay không (P-G01). Không dò và không ghi.

use rusqlite::Connection;

use super::{Text, paragraph_start::is_paragraph_start};
use crate::{
    common::error::AppError,
    foundation::{
        n3_editor::{
            DocTarget,
            anchor::{AnchorBinding, Attachment},
        },
        n4_versions,
    },
};

/// Chỗ của neo ở bản đang viết.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::foundation::n3_editor) enum Standing {
    /// Chữ trong vùng đúng nguyên văn, hoặc đoạn của neo đầu đoạn còn đó.
    Exact,
    /// Hai đoạn biên còn mà chữ đã khác.
    Changed,
    /// Mất một trong hai đoạn biên.
    Gone,
}

/// Nội dung đang viết của một Doc, đọc một lần cho mọi neo.
pub(in crate::foundation::n3_editor) struct WorkingText(Text);

impl WorkingText {
    pub(in crate::foundation::n3_editor) fn read(
        conn: &Connection,
        target: DocTarget,
    ) -> Result<Self, AppError> {
        let revision = n4_versions::read_working_revision(conn, target.context_id, target.doc_id)?;
        let content = n4_versions::read_content(conn, &revision.content_key)?;
        Ok(Self(Text::new(&content)))
    }

    /// Lần gắn `lost` không bao giờ là `Exact`: chữ giống hệt tình cờ có lại chưa phải là chỗ của neo.
    pub(in crate::foundation::n3_editor) fn standing(&self, binding: &AnchorBinding) -> Standing {
        let Self(text) = self;
        let range = &binding.range;
        let has = |id: &str| text.paragraphs.contains_key(id);
        let is_lost = binding.attachment == Attachment::Lost;
        if !has(&range.start.paragraph_id)
            || !has(&range.end.paragraph_id)
            || (is_lost && is_paragraph_start(binding))
        {
            return Standing::Gone;
        }
        let now = text.between(range).and_then(|passage| passage.at(range));
        if !is_lost && now.is_some() && now == binding.boundary_excerpt.as_deref() {
            Standing::Exact
        } else {
            Standing::Changed
        }
    }
}
