//! Phần ngoài chữ của Chương và bản thảo (P-G28): nhận được tên; vị trí, nhãn, ngôn ngữ giữ như kho.
//! Tính một lần trước khi ghi, để xem trước và nhập cùng theo một kết quả.

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;

use super::{
    AcceptedItems, AppError, BTreeMap, BTreeSet, CompareRows, ImportComparison, ImportDecision,
    ImportLocalState, ImportRows, Match, Reconciliation, RestoreCodecRegistry, drafts::is_absent,
    is_translation, read_object, require_uuid, text, uuid,
};
use crate::foundation::n2_library::update::checked_title;

/// `doc_moved`: Doc đã sang Chương khác, đổi vai hay đổi phạm vi.
pub(in crate::foundation::n1_vault::import) const DOC_MOVED: &str = "doc_moved";
/// `chapter_structure`: phần khác của Chương mà phép nhập không nhận.
pub(in crate::foundation::n1_vault::import) const CHAPTER_STRUCTURE: &str = "chapter_structure";
/// `identity_conflict`: cùng ID phiên bản mà khác nội dung.
pub(in crate::foundation::n1_vault::import) const IDENTITY: &str = "identity_conflict";
/// `field_conflict`: trường khác không nhận được.
pub(in crate::foundation::n1_vault::import) const FIELD_CONFLICT: &str = "field_conflict";

/// Hàng cùng khóa ở hai bên khác nhau ở đâu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::foundation::n1_vault::import) enum MetadataChange {
    /// Hàng của chính Chương hoặc Doc, chỉ khác các phần này. `placement`: bản thảo của gói nay là nội dung
    /// Chương ở kho, tên nằm ở Chương nên không nhận.
    Own {
        title: bool,
        language: bool,
        placement: bool,
    },
    /// Chỉ khác là gói chưa đặt tên. Tên trống không phải một lựa chọn, nên tên ở kho giữ nguyên và không
    /// có gì để hỏi.
    Untitled,
    Placement,
    /// Gói đánh dấu là bản dịch của một Chương, ở kho còn là bản thảo. Nhận được cả vai lẫn chỗ.
    Role,
    /// Cùng chữ, khác bản chính hay phiên bản đang viết.
    MainVersion,
    /// Mốc tiến độ có ở cả hai bên.
    Label,
    /// Mốc tiến độ chỉ có trong gói, của Chương đã có ở kho.
    NewLabel,
    /// Có trường không nhận được, kèm lý do.
    Fixed(&'static str),
}

#[derive(Clone, Copy)]
pub(in crate::foundation::n1_vault::import) struct Metadata {
    pub(in crate::foundation::n1_vault::import) change: MetadataChange,
    /// Không cần hỏi: gói chỉ thiếu tên, hoặc lượt nhập trước của đúng gói này đã giữ bản kho.
    pub(in crate::foundation::n1_vault::import) settled: bool,
    /// Mục mà tác giả thấy: Chương, bản thảo hoặc bản dịch.
    item: Uuid,
}

/// Việc của lượt nhập với một hàng khác nhau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::foundation::n1_vault::import) enum MetadataAction {
    TakeTitle,
    /// Rời Bản thảo để vào Chương với vai bản dịch.
    TakeRole,
    KeepLocal,
    Unresolved,
}

/// Loại, ID và ngữ cảnh khi khóa của hàng gồm cả ngữ cảnh.
type Address<'a> = (&'a str, Uuid, Option<Uuid>);

#[derive(Default)]
pub(super) struct ItemMetadata<'a> {
    rows: BTreeMap<Address<'a>, Metadata>,
    /// Chương hoặc bản thảo không nhận được, kèm lý do đầu tiên.
    locked: BTreeMap<Uuid, &'static str>,
    /// Chương hoặc bản thảo có chữ, tên hay phần khác để nhận.
    offers: BTreeSet<Uuid>,
}

impl ItemMetadata<'_> {
    pub(super) fn lock(&mut self, item: Uuid, reason: &'static str) {
        self.locked.entry(item).or_insert(reason);
    }

    /// Ghi đầu Doc cùng chữ mà khác bản chính.
    pub(super) fn keep_main(&mut self, doc: Uuid, context: Uuid, item: Uuid) {
        self.rows.insert(
            ("doc_head", doc, Some(context)),
            Metadata {
                change: MetadataChange::MainVersion,
                settled: false,
                item,
            },
        );
    }

    pub(super) fn offer(&mut self, item: Uuid) {
        self.offers.insert(item);
    }
}

fn address(record: &Value) -> Option<Address<'_>> {
    let kind = record["kind"].as_str()?;
    let (id, context) = match kind {
        "chapter" | "doc" => ("id", None),
        "chapter_placement" => ("chapter_id", Some("context_id")),
        "doc_placement" | "doc_head" | "chapter_doc" => ("doc_id", Some("context_id")),
        "work_progress" => ("progress_id", None),
        _ => return None,
    };
    Some((
        kind,
        uuid(record, id)?,
        context.and_then(|field| uuid(record, field)),
    ))
}

impl<'a> Reconciliation<'a> {
    /// Mục mà tác giả thấy: Chương chứa Doc, hoặc chính bản thảo, bản dịch.
    pub(in crate::foundation::n1_vault::import) fn item_of(&self, doc: Uuid) -> Uuid {
        self.chapters.get(&doc).copied().unwrap_or(doc)
    }

    pub(super) fn inspect_metadata(
        &mut self,
        db: &Connection,
        probe: &mut CompareRows,
        records: &'a [Value],
        accepted: &AcceptedItems,
    ) -> Result<(), AppError> {
        let blocked = self.blocked_docs.iter().map(|&doc| (doc, IDENTITY));
        let moved = self.moved_docs.iter().map(|&doc| (doc, DOC_MOVED));
        for (item, reason) in blocked
            .chain(moved)
            .map(|(doc, reason)| (self.item_of(doc), reason))
            .collect::<Vec<_>>()
        {
            self.metadata.lock(item, reason);
        }
        for record in records {
            if !self.is_copy(record) && self.is_removed_chapter(db, record)? {
                continue;
            }
            if record["kind"] == "doc_version" {
                let mapped = self.remap(record);
                if !self.is_copy(record) && self.has_other_label(db, record, &mapped)? {
                    let item = self.item_of(require_uuid(record, "doc_id")?);
                    self.metadata.offer(item);
                }
                continue;
            }
            // Đầu Doc đã được xét cùng nội dung của nó.
            let Some(address) =
                address(record).filter(|(kind, ..)| *kind != "doc_head" && !self.is_copy(record))
            else {
                continue;
            };
            let mapped = self.remap(record);
            let comparison = probe.compare(db, &mapped)?;
            let change = match (address.0, comparison.state) {
                (_, Match::Same) => continue,
                ("work_progress", Match::New) if self.is_new_label(db, record)? => {
                    MetadataChange::NewLabel
                }
                ("chapter_doc", _) if !is_translation(record) => continue,
                ("chapter_doc", Match::New) if self.can_take_role(db, record, &mapped)? => {
                    MetadataChange::Role
                }
                // Cùng Doc, cùng Chương, cùng vai: chỉ còn thứ tự là khác. Vai khác đi theo `moved_docs`.
                ("chapter_doc", Match::Different) if !has_other_place(db, &mapped)? => {
                    MetadataChange::Placement
                }
                ("chapter_doc", _) => continue,
                // Kho không cho một Doc vừa là bản thảo vừa là nội dung Chương.
                ("doc_placement", Match::New) if is_chapter_text(db, address.1)? => {
                    MetadataChange::Placement
                }
                (_, Match::New) => continue,
                ("work_progress", _) => MetadataChange::Label,
                ("chapter", _) => own_change(db, probe, &mapped, false)?,
                ("doc", _) => {
                    // Tên của bản dịch là của chính nó, chỉ Doc chính và các phần mang tên của Chương.
                    let placement = !self.chapters.contains_key(&address.1)
                        && !self.translations.contains_key(&address.1)
                        && is_named_by_chapter(db, address.1)?;
                    own_change(db, probe, &mapped, placement)?
                }
                _ => MetadataChange::Placement,
            };
            let item = match address.0 {
                "work_progress" => require_uuid(record, "chapter_id")?,
                _ => self.item_of(address.1),
            };
            match change {
                MetadataChange::Own {
                    title, language, ..
                } if title || language => self.metadata.offer(item),
                MetadataChange::Role => self.metadata.offer(item),
                MetadataChange::Fixed(reason) => self.metadata.lock(item, reason),
                _ => {}
            }
            let key = if mapped == *record {
                comparison.key
            } else {
                probe.compare(db, record)?.key
            };
            let settled = match change {
                MetadataChange::Untitled => true,
                // Thứ tự giữa các bản dịch của một Chương chỉ theo lúc thêm vào, không phải lựa chọn.
                _ if address.0 == "chapter_doc" && change == MetadataChange::Placement => true,
                MetadataChange::Own { title: true, .. } | MetadataChange::Fixed(_) => false,
                _ => accepted.kept.contains(&key),
            };
            self.metadata.rows.insert(
                address,
                Metadata {
                    change,
                    settled,
                    item,
                },
            );
        }
        Ok(())
    }

    /// Bản thảo ở kho mà gói ghi là bản dịch của một Chương đang có ở đây, hay sắp vào cùng lượt. Chương mà bài
    /// chính cũng còn là bản thảo ở đây thì là một câu hỏi riêng, bản dịch đi theo nó (`ChapterDrafts`). Bản thảo
    /// chưa từng xếp chỗ không có dòng `doc_placements`, nên xét theo đầu Doc.
    fn can_take_role(
        &self,
        db: &Connection,
        record: &Value,
        mapped: &Value,
    ) -> Result<bool, AppError> {
        let doc = require_uuid(mapped, "doc_id")?;
        let chapter = require_uuid(mapped, "chapter_id")?;
        if !is_present(db, doc)? || !is_draft(db, require_uuid(mapped, "context_id")?, doc)? {
            return Ok(false);
        }
        if is_present(db, chapter)? {
            return Ok(true);
        }
        let source = require_uuid(record, "chapter_id")?;
        for (&text, _) in self.chapters.iter().filter(|(_, held)| **held == source) {
            if is_present(db, text)? {
                return Ok(false);
            }
        }
        is_absent(db, chapter)
    }

    /// Mốc mới của Chương đã có ở kho. Mốc có bản ghi mô-đun dựa vào (`pub_readiness` dùng chung ID)
    /// thì vẫn nạp như cũ, vì bỏ nó là bản ghi kia mất chỗ trỏ.
    fn is_new_label(&self, db: &Connection, record: &Value) -> Result<bool, AppError> {
        let shared = self
            .namespaces
            .get(&require_uuid(record, "progress_id")?)
            .is_some_and(|kinds| kinds.len() > 1);
        Ok(!shared && is_present(db, require_uuid(record, "chapter_id")?)?)
    }

    pub(in crate::foundation::n1_vault::import) fn metadata(
        &self,
        record: &Value,
    ) -> Option<Metadata> {
        self.metadata.rows.get(&address(record)?).copied()
    }

    /// Vì sao Chương hoặc bản thảo này không nhận được. Trống khi nhận được.
    pub(in crate::foundation::n1_vault::import) fn lock_reason(
        &self,
        item: Uuid,
    ) -> Option<&'static str> {
        self.metadata.locked.get(&item).copied()
    }

    /// Doc được chọn Lấy bản gói và mục chứa nó không bị khóa.
    pub(in crate::foundation::n1_vault::import) fn takes_document(&self, doc: Uuid) -> bool {
        self.doc_decision(doc) == Some(ImportDecision::TakeIncoming)
            && self.lock_reason(self.item_of(doc)).is_none()
    }

    /// Mục có chữ, tên, vai hay bản ghi con khác để nhận, không chỉ khác chỗ đứng hay nhãn.
    pub(in crate::foundation::n1_vault::import) fn has_offer(&self, item: Uuid) -> bool {
        self.metadata.offers.contains(&item)
    }

    /// Mục chỉ khác chỗ đứng, bản chính hay nhãn thì Lấy bản gói vẫn có nghĩa khi bản ghi con của nó khác, vì
    /// chúng được thay cùng lượt. Xem trước và lượt ghi cùng đọc kết quả này (P-G90 ca 13).
    pub(super) fn offer_changed_children(
        &mut self,
        db: &Connection,
        source: ImportRows<'_>,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<(), AppError> {
        let wanted = self
            .metadata
            .rows
            .values()
            .filter(|row| {
                matches!(
                    row.change,
                    MetadataChange::Own { .. }
                        | MetadataChange::Placement
                        | MetadataChange::MainVersion
                        | MetadataChange::Label
                )
            })
            .map(|row| row.item)
            .filter(|item| !self.has_offer(*item) && !self.is_locked(*item))
            .collect::<BTreeSet<_>>();
        if wanted.is_empty() {
            return Ok(());
        }
        let context = self.compare_context();
        for (name, records) in source.modules {
            let Some(codec) = codecs.get(name) else {
                continue;
            };
            for record in records {
                let Some(parent) =
                    self.child_parent(text(record, "kind")?, require_uuid(record, "id")?)
                else {
                    continue;
                };
                let item = self.item_of(parent.1);
                if !matches!(parent.0, "doc" | "chapter")
                    || !wanted.contains(&item)
                    || self.has_offer(item)
                    || self.copies_object(parent.1)
                {
                    continue;
                }
                let mapped = self.mapped_child(parent, codec, record)?;
                if codec.matches_existing_import(db, &mapped, &context)? != ImportComparison::Same {
                    self.metadata.offer(item);
                }
            }
        }
        Ok(())
    }

    /// Trống khi hàng đi theo đường chung: giống nhau, hàng mới, bản sao.
    pub(in crate::foundation::n1_vault::import) fn metadata_action(
        &self,
        record: &Value,
    ) -> Option<MetadataAction> {
        let Metadata {
            change,
            settled,
            item,
        } = self.metadata(record)?;
        let decision = match record["kind"].as_str() {
            Some("chapter_doc") => self.doc_decision(item),
            _ => self.record_decision(record),
        };
        let takes = decision == Some(ImportDecision::TakeIncoming) && !self.is_locked(item);
        Some(match change {
            MetadataChange::NewLabel => {
                if !settled && !takes {
                    return None;
                }
                MetadataAction::KeepLocal
            }
            _ if settled || decision == Some(ImportDecision::KeepLocal) => {
                MetadataAction::KeepLocal
            }
            MetadataChange::Own { title: true, .. } if takes => MetadataAction::TakeTitle,
            MetadataChange::Role if takes => MetadataAction::TakeRole,
            MetadataChange::Own { language: true, .. } if takes => MetadataAction::KeepLocal,
            // Không có gì khác để nhận thì Lấy bản gói không làm được gì, nên vẫn kể lại.
            MetadataChange::Own { .. }
            | MetadataChange::Placement
            | MetadataChange::MainVersion
            | MetadataChange::Label
                if takes && self.metadata.offers.contains(&item) =>
            {
                MetadataAction::KeepLocal
            }
            _ => MetadataAction::Unresolved,
        })
    }

    fn is_locked(&self, item: Uuid) -> bool {
        self.metadata.locked.contains_key(&item)
    }
}

pub(super) fn is_present(db: &Connection, id: Uuid) -> Result<bool, AppError> {
    Ok(read_object(db, id)?
        .is_some_and(|local| local.import_state() == Some(ImportLocalState::Present)))
}

fn is_chapter_text(db: &Connection, doc: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached("SELECT EXISTS(SELECT 1 FROM chapter_docs WHERE doc_id = ?1)")?
        .query_row([doc.as_bytes()], |row| row.get(0))?)
}

/// Như trên, trừ bản dịch: nó giữ tên riêng dù đứng trong Chương.
fn is_named_by_chapter(db: &Connection, doc: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT EXISTS(SELECT 1 FROM chapter_docs WHERE doc_id = ?1 AND role_code <> 'translation')",
        )?
        .query_row([doc.as_bytes()], |row| row.get(0))?)
}

/// Doc có đầu ở ngữ cảnh này và không thuộc Chương nào.
fn is_draft(db: &Connection, context: Uuid, doc: Uuid) -> Result<bool, AppError> {
    Ok(db
        .prepare_cached(
            "SELECT 1 FROM doc_heads h WHERE h.context_id = ?1 AND h.doc_id = ?2
             AND NOT EXISTS (SELECT 1 FROM chapter_docs c
                             WHERE c.context_id = h.context_id AND c.doc_id = h.doc_id)",
        )?
        .exists([context.as_bytes(), doc.as_bytes()])?)
}

/// So lại hàng Chương hoặc Doc sau khi thay phần được phép khác bằng giá trị ở kho. `moved_to_chapter` khi
/// bản thảo của gói nay là nội dung Chương ở kho.
fn own_change(
    db: &Connection,
    probe: &mut CompareRows,
    record: &Value,
    moved_to_chapter: bool,
) -> Result<MetadataChange, AppError> {
    let id = require_uuid(record, "id")?;
    let is_doc = record["kind"] == "doc";
    let (query, fixed) = if is_doc {
        (
            "SELECT title, language_tag FROM docs WHERE doc_id = ?1",
            FIELD_CONFLICT,
        )
    } else {
        (
            "SELECT title, NULL FROM chapters WHERE chapter_id = ?1",
            CHAPTER_STRUCTURE,
        )
    };
    let Some((title, language)) = db
        .prepare_cached(query)?
        .query_row([id.as_bytes()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })
        .optional()?
    else {
        return Ok(MetadataChange::Fixed(fixed));
    };
    // Gói chưa đặt tên thì không có tên để nhận.
    let other_title = record["title"] != title.as_str() && record["title"] != "";
    // Tên mà lệnh đổi tên không nhận thì coi là trường không nhận được, để lượt nhập không gãy giữa chừng.
    if other_title
        && !moved_to_chapter
        && !record["title"]
            .as_str()
            .is_some_and(|raw| checked_title(raw).is_ok_and(|title| title == raw))
    {
        return Ok(MetadataChange::Fixed(fixed));
    }
    let mut same = record.clone();
    same["title"] = title.into();
    let other_language = language
        .as_ref()
        .is_some_and(|tag| record["language_tag"] != tag.as_str());
    if let Some(tag) = language {
        same["language_tag"] = tag.into();
    }
    Ok(if probe.compare(db, &same)?.state != Match::Same {
        MetadataChange::Fixed(fixed)
    } else if !other_title && !other_language {
        MetadataChange::Untitled
    } else {
        MetadataChange::Own {
            title: other_title && !moved_to_chapter,
            language: other_language,
            placement: other_title && moved_to_chapter,
        }
    })
}

/// Doc của một Chương trong gói nay ở Chương khác, vai khác, hay là bản thảo trong cùng ngữ cảnh. Bản dịch của
/// gói mà ở kho còn là bản thảo thì nhận được vai và chỗ, nên không tính.
/// Chương chỉ có trong gói thì chưa xét ở đây: Doc của nó đi cùng Chương mới. Trừ bản dịch ở kho đang thuộc
/// Chương khác: nó là một mục riêng, không giữ Chương mới lại.
pub(super) fn has_other_place(db: &Connection, record: &Value) -> Result<bool, AppError> {
    let context = require_uuid(record, "context_id")?;
    let doc = require_uuid(record, "doc_id")?;
    let local: Option<([u8; 16], String)> = db
        .prepare_cached(
            "SELECT chapter_id, role_code FROM chapter_docs WHERE context_id = ?1 AND doc_id = ?2",
        )?
        .query_row([context.as_bytes(), doc.as_bytes()], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;
    let chapter = require_uuid(record, "chapter_id")?;
    if !is_present(db, chapter)? && !(is_translation(record) && local.is_some()) {
        return Ok(false);
    }
    if let Some((local_chapter, role)) = local {
        return Ok(local_chapter != *chapter.as_bytes() || record["role"] != role.as_str());
    }
    if is_translation(record) {
        return Ok(false);
    }
    Ok(db
        .prepare_cached(
            "SELECT EXISTS(SELECT 1 FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2)",
        )?
        .query_row([context.as_bytes(), doc.as_bytes()], |row| row.get(0))?)
}
