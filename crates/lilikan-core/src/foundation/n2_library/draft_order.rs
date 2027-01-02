//! Thứ tự tác giả tự xếp của Bản thảo trong một chỗ chứa, và việc cấp khóa cho chỗ chứa đó (P-A97).
//!
//! Cấp khóa không phải là dời: thứ tự đang thấy giữ nguyên, và khóa đã ghi ở các lượt còn hoàn tác
//! được đổi theo trong cùng giao dịch.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Transaction, params};

use super::storage::sort_key_between;
use crate::common::{
    error::{AppError, FieldError},
    id::{ContextId, DocId, OpId, StoryId, VolumeId},
};

/// Đứng sau `ORDER BY`, trên `doc_placements p` và `docs d`. Bản chưa có khóa đứng sau, theo giờ tạo.
/// Hai bản trùng khóa xếp theo `doc_id`, như ảnh các mục của lượt khôi phục Quyển.
pub(super) const MANUAL_ORDER: &str = "p.sort_key IS NULL, p.sort_key,
    CASE WHEN p.sort_key IS NULL THEN d.created_utc_ms END, d.doc_id";

/// Một chỗ chứa Bản thảo trong Truyện. Không có Quyển là đặt trực tiếp ở Truyện.
#[derive(Clone, Copy)]
pub(super) struct Shelf {
    pub context: ContextId,
    pub story: StoryId,
    pub volume: Option<VolumeId>,
}

struct Slot {
    doc: DocId,
    key: String,
    is_active: bool,
}

impl Slot {
    fn active(doc: DocId, key: &str) -> Self {
        Self {
            doc,
            key: key.to_owned(),
            is_active: true,
        }
    }
}

/// Dãy Bản thảo của một chỗ chứa, mọi bản đều có khóa riêng.
pub(super) struct DraftOrder(Vec<Slot>);

impl DraftOrder {
    /// Chọn khóa cho `doc` ngay trước `anchor`, trống thì ở cuối. `anchor` không còn ở chỗ chứa
    /// này trả `conflict.stale`.
    pub(super) fn insert(&mut self, doc: DocId, anchor: Option<DocId>) -> Result<String, AppError> {
        self.0.retain(|slot| slot.doc != doc);
        let at = match anchor {
            None => self.0.len(),
            Some(anchor) => self
                .0
                .iter()
                .position(|slot| slot.doc == anchor && slot.is_active)
                .ok_or_else(|| {
                    let mut error = AppError::new("conflict.stale")
                        .with_detail("The next draft is no longer in this place");
                    error.fields = Some(vec![FieldError {
                        field: anchor.0.to_string(),
                        reason_key: "moved".into(),
                    }]);
                    error
                })?,
        };
        self.insert_at(at, doc, true)
    }

    /// Chọn khóa để `doc` đứng trước mọi bản đang dùng. Chưa có bản nào đang dùng thì ở đầu dãy.
    pub(super) fn insert_first(&mut self, doc: DocId) -> Result<String, AppError> {
        let at = self.0.iter().position(|slot| slot.is_active).unwrap_or(0);
        self.insert_at(at, doc, true)
    }

    /// Chỗ của một bản trở về với khóa cũ `key`. Khóa đó đã có bản khác giữ thì đứng ngay trước bản đó.
    pub(super) fn put_back(&mut self, doc: DocId, key: &str) -> Result<String, AppError> {
        if let Some(at) = self.0.iter().position(|slot| slot.key == key) {
            return self.insert_at(at, doc, true);
        }
        let at = self.0.partition_point(|slot| slot.key.as_str() < key);
        self.0.insert(at, Slot::active(doc, key));
        Ok(key.to_owned())
    }

    pub(super) fn holds(&self, key: &str) -> bool {
        self.0.iter().any(|slot| slot.key == key)
    }

    /// Chọn khóa cho `doc` ngay sau `previous`, không còn `previous` thì ở cuối. Bài ở Lưu trữ giữ chỗ nhưng
    /// không làm mốc cho bài khác.
    pub(super) fn insert_after(
        &mut self,
        doc: DocId,
        previous: DocId,
        is_active: bool,
    ) -> Result<String, AppError> {
        self.0.retain(|slot| slot.doc != doc);
        let at = self.0.iter().position(|slot| slot.doc == previous);
        self.insert_at(at.map_or(self.0.len(), |at| at + 1), doc, is_active)
    }

    fn insert_at(&mut self, at: usize, doc: DocId, is_active: bool) -> Result<String, AppError> {
        let previous = at.checked_sub(1).map(|index| self.0[index].key.as_str());
        let key = sort_key_between(previous, self.0.get(at).map(|slot| slot.key.as_str()))?;
        self.0.insert(
            at,
            Slot {
                doc,
                key: key.clone(),
                is_active,
            },
        );
        Ok(key)
    }
}

/// Đọc dãy của chỗ chứa để xếp. Bản chưa có khóa được cấp khóa ở sau, hai bản trùng khóa thì cấp
/// lại cho cả chỗ chứa. Tính cả bản ở Lưu trữ để khôi phục thì nó vẫn ở chỗ cũ.
pub(super) fn prepare_order(tx: &Transaction<'_>, shelf: Shelf) -> Result<DraftOrder, AppError> {
    let mut stmt = tx.prepare(&format!(
        "SELECT d.doc_id, p.sort_key, o.lifecycle = 'active' AND o.presence = 'present'
         FROM doc_heads h JOIN docs d USING (doc_id) JOIN objects o ON o.object_id = d.doc_id
         LEFT JOIN doc_placements p USING (context_id, doc_id)
         WHERE h.context_id = ?1 AND p.volume_id IS ?2 AND d.doc_kind = 'prose'
           AND o.lifecycle <> 'purged_stub'
           AND NOT EXISTS (SELECT 1 FROM chapter_docs c
                           WHERE c.context_id = h.context_id AND c.doc_id = h.doc_id)
         ORDER BY {MANUAL_ORDER}"
    ))?;
    let rows = stmt
        .query_map(
            params![
                shelf.context.to_bytes(),
                shelf.volume.map(|id| id.to_bytes())
            ],
            |row| {
                Ok((
                    DocId::from_bytes(row.get(0)?),
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, bool>(2)?,
                ))
            },
        )?
        .collect::<Result<Vec<_>, _>>()?;

    let mut slots = Vec::with_capacity(rows.len());
    let mut unplaced = Vec::new();
    for (doc, key, is_active) in rows {
        match key {
            Some(key) => slots.push(Slot {
                doc,
                key,
                is_active,
            }),
            None => unplaced.push((doc, is_active)),
        }
    }
    if !unplaced.is_empty() {
        // Đứng sau cả chỗ cũ của bản vừa dời đi, để lượt dời đó hoàn tác về đúng trước các bản này.
        let last = recorded_keys(tx, shelf)?
            .into_iter()
            .map(|recorded| recorded.key)
            .chain(slots.last().map(|slot| slot.key.clone()))
            .max();
        let keys = spread_keys(last.as_deref(), None, unplaced.len())?;
        for ((doc, is_active), key) in unplaced.into_iter().zip(keys) {
            place(tx, shelf, doc, &key)?;
            slots.push(Slot {
                doc,
                key,
                is_active,
            });
        }
    }
    if slots.windows(2).any(|pair| pair[0].key == pair[1].key) {
        renew_keys(tx, shelf, &mut slots)?;
    }
    Ok(DraftOrder(slots))
}

/// Ghi chỗ xếp của Doc, thay chỗ đang có trong cùng ngữ cảnh.
pub(super) fn place(
    tx: &Transaction<'_>,
    shelf: Shelf,
    doc: DocId,
    key: &str,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO doc_placements (context_id, doc_id, scope_id, volume_id, sort_key)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (context_id, doc_id) DO UPDATE
         SET volume_id = excluded.volume_id, sort_key = excluded.sort_key",
        params![
            shelf.context.to_bytes(),
            doc.to_bytes(),
            shelf.story.to_bytes(),
            shelf.volume.map(|id| id.to_bytes()),
            key
        ],
    )?;
    Ok(())
}

/// Cấp khóa mới cho cả chỗ chứa. Mỗi cặp khóa cũ và Doc, đang ở đây hay chỉ còn trong lịch sử, nhận
/// đúng một khóa mới theo thứ tự cũ, nên lượt hoàn tác sau đó vẫn thấy khóa khớp và trả đúng chỗ.
fn renew_keys(tx: &Transaction<'_>, shelf: Shelf, slots: &mut [Slot]) -> Result<(), AppError> {
    let recorded = recorded_keys(tx, shelf)?;
    let pairs: BTreeSet<_> = slots
        .iter()
        .map(|slot| (slot.key.clone(), slot.doc.to_bytes()))
        .chain(
            recorded
                .iter()
                .map(|item| (item.key.clone(), item.doc.to_bytes())),
        )
        .collect();
    let keys = spread_keys(None, None, pairs.len())?;
    let renewed: BTreeMap<_, _> = pairs.into_iter().zip(keys).collect();
    let renew = |doc: DocId, key: &str| {
        renewed
            .get(&(key.to_owned(), doc.to_bytes()))
            .cloned()
            .ok_or_else(|| AppError::new("internal.bug").with_detail("Draft key was not renewed"))
    };
    for slot in slots {
        slot.key = renew(slot.doc, &slot.key)?;
        place(tx, shelf, slot.doc, &slot.key)?;
    }
    for item in recorded {
        let side = item.side;
        tx.execute(
            &format!(
                "UPDATE structure_op_items SET {side} = json_set({side}, '$.sort_key', ?3)
                 WHERE op_id = ?1 AND item_no = ?2"
            ),
            params![
                item.op_id.to_bytes(),
                item.item_no,
                renew(item.doc, &item.key)?
            ],
        )?;
    }
    Ok(())
}

/// Khóa của chỗ chứa này còn ghi ở lịch sử một lượt.
struct RecordedKey {
    op_id: OpId,
    item_no: i64,
    side: &'static str,
    doc: DocId,
    key: String,
}

/// Khóa trước và sau của Bản thảo ở mọi lượt chưa hoàn tác. Lượt tạo Chương từ bản thảo chỉ tính khóa
/// trước, khóa sau của nó thuộc dãy Chương.
fn recorded_keys(tx: &Transaction<'_>, shelf: Shelf) -> Result<Vec<RecordedKey>, AppError> {
    let mut found = Vec::new();
    for side in ["before", "after"] {
        let mut stmt = tx.prepare(&format!(
            "SELECT i.op_id, i.item_no, i.object_id, json_extract(i.{side}, '$.sort_key')
             FROM structure_op_items i JOIN structure_ops s USING (op_id)
             WHERE i.object_kind = 'doc'
               AND (s.op_kind <> 'chapter_from_doc' OR '{side}' = 'before')
               AND s.undo_of_op_id IS NULL
               AND NOT EXISTS (SELECT 1 FROM structure_ops undo WHERE undo.undo_of_op_id = s.op_id)
               AND json_extract(i.{side}, '$.context_id') = ?1
               AND json_extract(i.{side}, '$.volume_id') IS ?2
               AND json_type(i.{side}, '$.sort_key') = 'text'"
        ))?;
        let rows = stmt.query_map(
            params![
                shelf.context.0.to_string(),
                shelf.volume.map(|id| id.0.to_string())
            ],
            |row| {
                Ok(RecordedKey {
                    op_id: OpId::from_bytes(row.get(0)?),
                    item_no: row.get(1)?,
                    side,
                    doc: DocId::from_bytes(row.get(2)?),
                    key: row.get(3)?,
                })
            },
        )?;
        for row in rows {
            found.push(row?);
        }
    }
    Ok(found)
}

/// `count` khóa tăng dần nằm giữa hai đầu, chia đôi dần để khóa ngắn.
fn spread_keys(
    lower: Option<&str>,
    upper: Option<&str>,
    count: usize,
) -> Result<Vec<String>, AppError> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let middle = sort_key_between(lower, upper)?;
    let left = count / 2;
    let mut keys = spread_keys(lower, Some(&middle), left)?;
    let right = spread_keys(Some(&middle), upper, count - left - 1)?;
    keys.push(middle);
    keys.extend(right);
    Ok(keys)
}
