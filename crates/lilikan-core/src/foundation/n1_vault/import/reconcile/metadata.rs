//! Phần ngoài chữ của Chương và bản thảo (P-G28): nhận được tên; vị trí, nhãn, ngôn ngữ giữ như kho.
//! Tính một lần trước khi ghi, để xem trước và nhập cùng theo một kết quả.

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;

use super::{
    AcceptedItems, AppError, BTreeMap, BTreeSet, CompareRows, ImportDecision, ImportLocalState,
    Match, Reconciliation, read_object, require_uuid, uuid,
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
}

/// Việc của lượt nhập với một hàng khác nhau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::foundation::n1_vault::import) enum MetadataAction {
    TakeTitle,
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
    pub(super) fn keep_main(&mut self, doc: Uuid, context: Uuid) {
        self.rows.insert(
            ("doc_head", doc, Some(context)),
            Metadata {
                change: MetadataChange::MainVersion,
                settled: false,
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
        "doc_placement" | "doc_head" => ("doc_id", Some("context_id")),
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
    /// Mục mà tác giả thấy: Chương chứa Doc, hoặc chính bản thảo.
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
        // Bản ghi mô-đun đi theo Doc được thay cùng lượt Lấy, nên Doc có con luôn có thứ để nhận.
        let with_children = self
            .child_parents
            .values()
            .filter(|(kind, _)| matches!(*kind, "doc" | "chapter"))
            .map(|&(_, id)| self.item_of(id))
            .collect::<Vec<_>>();
        self.metadata.offers.extend(with_children);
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
                // Kho không cho một Doc vừa là bản thảo vừa là nội dung Chương.
                ("doc_placement", Match::New) if is_chapter_text(db, address.1)? => {
                    MetadataChange::Placement
                }
                (_, Match::New) => continue,
                ("work_progress", _) => MetadataChange::Label,
                ("chapter", _) => own_change(db, probe, &mapped, false)?,
                ("doc", _) => {
                    let placement =
                        !self.chapters.contains_key(&address.1) && is_chapter_text(db, address.1)?;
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
                MetadataChange::Own { title: true, .. } | MetadataChange::Fixed(_) => false,
                _ => accepted.kept.contains(&key),
            };
            self.metadata
                .rows
                .insert(address, Metadata { change, settled });
        }
        Ok(())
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

    /// Trống khi hàng đi theo đường chung: giống nhau, hàng mới, bản sao.
    pub(in crate::foundation::n1_vault::import) fn metadata_action(
        &self,
        record: &Value,
    ) -> Option<MetadataAction> {
        let Metadata { change, settled } = self.metadata(record)?;
        let item = match change {
            MetadataChange::Label | MetadataChange::NewLabel => uuid(record, "chapter_id")?,
            _ => self.item_of(address(record)?.1),
        };
        let decision = self.record_decision(record);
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

/// Doc của một Chương trong gói nay ở Chương khác, vai khác, hay là bản thảo trong cùng ngữ cảnh.
/// Chương chỉ có trong gói thì chưa xét ở đây: Doc của nó đi cùng Chương mới.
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
    if !is_present(db, chapter)? {
        return Ok(false);
    }
    if let Some((local_chapter, role)) = local {
        return Ok(local_chapter != *chapter.as_bytes() || record["role"] != role.as_str());
    }
    Ok(db
        .prepare_cached(
            "SELECT EXISTS(SELECT 1 FROM doc_placements WHERE context_id = ?1 AND doc_id = ?2)",
        )?
        .query_row([context.as_bytes(), doc.as_bytes()], |row| row.get(0))?)
}
