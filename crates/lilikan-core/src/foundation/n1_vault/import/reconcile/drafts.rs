//! Bản thảo ở kho đã thành nội dung Chương ở máy kia (P-C46 phần 2). Chương đó là một mục để chọn: không được
//! Nhận hay Sao chép thì không vào kho, vì vào một mình sẽ thành Chương không có bài.

use super::{
    AcceptedItems, AppError, BTreeMap, BTreeSet, CompareRows, Connection, ImportDecision,
    ImportLocalState, Match, OBJECTS, Reconciliation, RecordKey, Reference, RestoreCodec,
    is_translation,
    metadata::{DOC_MOVED, FIELD_CONFLICT, MetadataAction, is_present},
    read_object, record_key, require_uuid, uuid,
};
use rusqlite::OptionalExtension;
use serde_json::Value;
use uuid::Uuid;

#[derive(Default)]
pub(super) struct ChapterDrafts<'a> {
    /// Chương chưa có ở kho, rồi các Doc của nó đang ở kho.
    docs: BTreeMap<Uuid, BTreeSet<Uuid>>,
    /// Chương mà lượt trước của đúng gói này đã giữ như kho.
    settled: BTreeSet<Uuid>,
    /// Chương không vào kho ở lượt này và những gì chỉ có nghĩa khi có nó, kèm Chương đó.
    withheld: BTreeMap<RecordKey<'a>, Uuid>,
}

impl<'a> Reconciliation<'a> {
    /// Gọi sau khi đã đóng tập bản sao và biết mục nào bị khóa.
    pub(super) fn find_chapter_drafts(
        &mut self,
        db: &Connection,
        probe: &mut CompareRows,
        records: &'a [Value],
        decisions: &BTreeMap<Uuid, ImportDecision>,
        accepted: &AcceptedItems,
    ) -> Result<(), AppError> {
        // Bản dịch là một mục riêng (P-G90): nó không tự biến Chương thành câu hỏi, chỉ đi cùng khi bài chính của
        // Chương cũng là bản thảo ở đây. Xét sau để biết điều đó.
        let (translations, texts): (Vec<_>, Vec<_>) = records
            .iter()
            .filter(|row| row["kind"] == "chapter_doc")
            .partition(|row| is_translation(row));
        for record in texts.into_iter().chain(translations) {
            let doc = require_uuid(record, "doc_id")?;
            let chapter = require_uuid(record, "chapter_id")?;
            if is_translation(record)
                && (!self.is_chapter_draft(chapter) || has_chapter(db, record)?)
            {
                continue;
            }
            if self.copies_object(doc) || !is_present(db, doc)? || !is_absent(db, chapter)? {
                continue;
            }
            self.drafts.docs.entry(chapter).or_default().insert(doc);
            self.metadata.offer(chapter);
            if has_chapter(db, record)? {
                self.metadata.lock(chapter, DOC_MOVED);
            }
            // Nhập gói không đưa mục ra khỏi Lưu trữ, mà Chương đang dùng với bài ở Lưu trữ thì như Chương rỗng.
            if read_object(db, doc)?.is_some_and(|local| local.lifecycle != "active") {
                self.metadata.lock(chapter, FIELD_CONFLICT);
            }
        }
        if self.drafts.docs.is_empty() {
            return Ok(());
        }
        // Dòng giữ chỗ bỏ qua lựa chọn trực tiếp vì thường không có gì để chọn. Ở đây thì có.
        for &chapter in self.drafts.docs.keys() {
            if let Some(&decision) = decisions
                .get(&chapter)
                .filter(|decision| **decision != ImportDecision::Copy)
            {
                self.decisions.insert((OBJECTS, chapter), decision);
            }
        }
        for record in records {
            if record["kind"] == OBJECTS
                && let Some(doc) = uuid(record, "object_id")
                && let Some(&chapter) = self.chapters.get(&doc)
                && self.is_draft_of(chapter, doc)
                && probe.compare(db, record)?.state == Match::Different
            {
                // Gói để bài ở Lưu trữ còn kho đang dùng: kho giữ trạng thái của mình (P-A68 Bất biến 5).
                self.metadata.lock(chapter, FIELD_CONFLICT);
            }
            if record["kind"] == "chapter_placement"
                && let Some(chapter) = uuid(record, "chapter_id")
                && self.is_chapter_draft(chapter)
                && !self.asks_for_text(chapter)
                && accepted.kept.contains(&probe.compare(db, record)?.key)
            {
                self.drafts.settled.insert(chapter);
            }
        }
        let withheld = self
            .drafts
            .docs
            .keys()
            .copied()
            .filter(|&chapter| {
                self.decision_for_object(chapter) != Some(ImportDecision::TakeIncoming)
                    || self.lock_reason(chapter).is_some()
            })
            .collect::<BTreeSet<_>>();
        for &chapter in &withheld {
            self.drafts.withheld.insert((OBJECTS, chapter), chapter);
        }
        // Bản dịch hay bài phụ chỉ có trong gói sẽ thành bản thảo lạ nếu vào mà không có Chương.
        for (&doc, chapter) in self.chapters.iter().chain(&self.translations) {
            if withheld.contains(chapter) && !is_present(db, doc)? {
                self.drafts.withheld.insert((OBJECTS, doc), *chapter);
            }
        }
        // Một bản ghi bị giữ lại kéo theo bản ghi trỏ tới nó, nếu không lô sẽ có tham chiếu treo.
        loop {
            let mut found = Vec::new();
            for record in records {
                if let Some(chapter) = self.withheld_by(record)
                    && let Some(key) = record_key(record, &self.ledger_kinds, &self.child_parents)
                    && !self.drafts.withheld.contains_key(&key)
                    && !(key.0 == OBJECTS && is_present(db, key.1)?)
                {
                    found.push((key, chapter));
                }
            }
            if found.is_empty() {
                return Ok(());
            }
            self.drafts.withheld.extend(found);
        }
    }

    /// Chương của gói mà kho đang giữ bài ở dạng bản thảo.
    pub(in crate::foundation::n1_vault::import) fn is_chapter_draft(&self, chapter: Uuid) -> bool {
        self.drafts.docs.contains_key(&chapter)
    }

    fn is_draft_of(&self, chapter: Uuid, doc: Uuid) -> bool {
        self.drafts
            .docs
            .get(&chapter)
            .is_some_and(|docs| docs.contains(&doc))
    }

    /// Giữ bản máy mà chữ còn khác thì lượt sau vẫn hỏi, như mọi Chương.
    fn asks_for_text(&self, chapter: Uuid) -> bool {
        self.drafts.docs.get(&chapter).is_some_and(|docs| {
            docs.iter()
                .any(|doc| self.changed_heads.contains_key(doc) && !self.is_settled_document(*doc))
        })
    }

    /// Các Chương như trên, kèm đã quyết ở lượt trước của đúng gói này chưa.
    pub(in crate::foundation::n1_vault::import) fn chapter_drafts(
        &self,
    ) -> impl Iterator<Item = (Uuid, bool)> {
        self.drafts
            .docs
            .keys()
            .map(|&chapter| (chapter, self.drafts.settled.contains(&chapter)))
    }

    /// Dòng nối Chương sắp nhận với bài đang là bản thảo ở kho.
    pub(in crate::foundation::n1_vault::import) fn takes_draft(&self, record: &Value) -> bool {
        record["kind"] == "chapter_doc"
            && uuid(record, "chapter_id")
                .zip(uuid(record, "doc_id"))
                .is_some_and(|(chapter, doc)| {
                    self.is_draft_of(chapter, doc)
                        && !self.copies_object(chapter)
                        && !self.withholds(chapter)
                })
    }

    /// Đối tượng của gói không vào kho vì Chương của nó không được nhận.
    pub(in crate::foundation::n1_vault::import) fn withholds(&self, id: Uuid) -> bool {
        self.drafts.withheld.contains_key(&(OBJECTS, id))
    }

    /// Chương không được nhận mà bản ghi này phải ở ngoài cùng.
    pub(in crate::foundation::n1_vault::import) fn withheld_by(
        &self,
        record: &Value,
    ) -> Option<Uuid> {
        if self.drafts.withheld.is_empty() {
            return None;
        }
        record.as_object()?.keys().find_map(|field| {
            let key = self.field_key(record, field, None, &[])?;
            self.drafts.withheld.get(&key).copied()
        })
    }

    /// Kết quả của bản ghi nền phải ở ngoài cùng Chương của nó. Trống khi bản ghi đi đường chung.
    pub(in crate::foundation::n1_vault::import) fn withheld_action(
        &self,
        record: &Value,
    ) -> Option<MetadataAction> {
        let chapter = self.withheld_by(record)?;
        let kept = match self.decision_for_object(chapter) {
            Some(decision) => decision == ImportDecision::KeepLocal,
            None => self.drafts.settled.contains(&chapter),
        };
        Some(if kept {
            MetadataAction::KeepLocal
        } else {
            MetadataAction::Unresolved
        })
    }

    /// Chương bị giữ lại mà bản ghi mô-đun này buộc phải có.
    pub(in crate::foundation::n1_vault::import) fn withheld_target(
        &self,
        record: &Value,
        codec: &dyn RestoreCodec,
    ) -> Option<Uuid> {
        if self.drafts.withheld.is_empty() {
            return None;
        }
        // Dòng của mô-đun dùng chung ID với một dòng nền thì dựa vào dòng đó, như `pub_readiness` với nhãn.
        let id = uuid(record, "id");
        let mut found = self
            .drafts
            .withheld
            .iter()
            .find_map(|((_, key), &chapter)| (Some(*key) == id).then_some(chapter));
        self.map_module(record, codec, &mut |key, reference| {
            if reference == Reference::Required && found.is_none() {
                found = self.drafts.withheld.get(&key).copied();
            }
            None
        });
        found
    }
}

/// Chưa có thân ở kho. Chương đã xóa vĩnh viễn thì theo luật riêng của nó.
pub(super) fn is_absent(db: &Connection, id: Uuid) -> Result<bool, AppError> {
    Ok(matches!(
        read_object(db, id)?.and_then(|object| object.import_state()),
        None | Some(ImportLocalState::Placeholder)
    ))
}

fn has_chapter(db: &Connection, record: &Value) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached("SELECT 1 FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2")?
        .query_row(
            [
                require_uuid(record, "context_id")?,
                require_uuid(record, "doc_id")?,
            ]
            .map(Uuid::into_bytes),
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}
