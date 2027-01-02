//! Bài luôn đi cùng bài khác khi dời hay vào Lưu trữ, theo lời của mô-đun (P-G90). N2 không biết vì sao chúng đi
//! cùng, chỉ giữ cho cả nhóm ở một nơi.

use std::collections::{HashMap, HashSet, VecDeque};

use rusqlite::{Connection, params};

use super::{DraftMove, DraftMoveHook, translation_places::chapter_of_doc};
use crate::{
    common::{
        error::AppError,
        id::{ContextId, DocId, OpId},
    },
    foundation::{
        n1_vault::storage::{DbFile, Vault},
        n3_editor::DocTarget,
    },
};

/// Một Bản thảo tác giả dời, chỗ đứng của nó và các bài đi theo, bài gần đứng trước.
pub(super) struct DraftGroup {
    pub root: DocId,
    pub before: Option<DocId>,
    pub companions: Vec<DocId>,
}

impl DraftGroup {
    pub(super) fn docs(&self) -> impl Iterator<Item = DocId> + '_ {
        std::iter::once(self.root).chain(self.companions.iter().copied())
    }
}

/// Mọi bài đi theo `doc`, kể cả qua bài khác và kể cả bài ở Lưu trữ, không gồm `doc`. Bài thuộc một Chương
/// đã có chỗ theo Chương nên không tính.
pub(super) fn companions(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    hooks: &[&dyn DraftMoveHook],
) -> Result<Vec<DocId>, AppError> {
    // Hai bài có thể đi theo lẫn nhau, nên mỗi bài chỉ xét một lần.
    let mut seen = HashSet::from([doc]);
    let mut queue = VecDeque::from([doc]);
    let mut found = Vec::new();
    while let Some(current) = queue.pop_front() {
        for hook in hooks {
            for follower in hook.followers(conn, context, current)? {
                if seen.insert(follower) && chapter_of_doc(conn, context, follower)?.is_none() {
                    found.push(follower);
                    queue.push_back(follower);
                }
            }
        }
    }
    Ok(found)
}

/// Bài mà `doc` đi theo, trống khi nó tự đứng được.
pub(super) fn leader(
    conn: &Connection,
    context: ContextId,
    doc: DocId,
    hooks: &[&dyn DraftMoveHook],
) -> Result<Option<DocId>, AppError> {
    for hook in hooks {
        if let Some(leader) = hook.leader(conn, context, doc)? {
            return Ok(Some(leader));
        }
    }
    Ok(None)
}

/// Gom các bước dời thành nhóm theo thứ tự đã gửi. Bài được chọn cùng bài nó đi theo thì nhập vào nhóm đó,
/// bước riêng của nó chỉ còn để tìm chỗ. Vế sau là các bài được chọn riêng, không có bài nó đi theo.
pub(super) fn group_moves(
    conn: &Connection,
    context: ContextId,
    moves: &[DraftMove],
    hooks: &[&dyn DraftMoveHook],
) -> Result<(Vec<DraftGroup>, Vec<DocId>), AppError> {
    let chosen: HashMap<_, _> = moves
        .iter()
        .map(|step| (step.doc_id, step.before_doc_id))
        .collect();
    let mut followed = HashMap::new();
    let mut leaders = HashMap::new();
    for step in moves {
        let doc = step.doc_id;
        followed.insert(doc, companions(conn, context, doc, hooks)?);
        leaders.insert(doc, leader(conn, context, doc, hooks)?);
    }
    let is_moving = |doc: &DocId| {
        chosen.contains_key(doc) || followed.values().any(|group| group.contains(doc))
    };
    let alone: Vec<_> = moves
        .iter()
        .map(|step| step.doc_id)
        .filter(|doc| leaders[doc].is_some_and(|leader| !is_moving(&leader)))
        .collect();
    // Bài không đi theo bài nào làm đầu nhóm trước. Vòng đi theo lẫn nhau không có đầu nhóm nào như vậy, nên
    // lượt sau lấy bài được chọn đầu tiên còn lại.
    let mut taken = HashSet::new();
    let mut roots = HashSet::new();
    for only_free in [true, false] {
        for step in moves {
            let doc = step.doc_id;
            if (!only_free || leaders[&doc].is_none()) && !taken.contains(&doc) {
                roots.insert(doc);
                taken.insert(doc);
                taken.extend(&followed[&doc]);
            }
        }
    }
    let mut placed = roots.clone();
    let groups = moves
        .iter()
        .filter(|step| roots.contains(&step.doc_id))
        .map(|step| {
            // Bài đứng sau đã nhập vào nhóm khác thì lấy chỗ mà bước riêng của nó nhắm tới.
            let mut before = step.before_doc_id;
            let mut passed = HashSet::new();
            while let Some(anchor) = before
                && !roots.contains(&anchor)
                && let Some(&next) = chosen.get(&anchor)
                && passed.insert(anchor)
            {
                before = next;
            }
            DraftGroup {
                root: step.doc_id,
                before: before.filter(|anchor| *anchor != step.doc_id),
                companions: followed[&step.doc_id]
                    .iter()
                    .copied()
                    .filter(|doc| placed.insert(*doc))
                    .collect(),
            }
        })
        .collect();
    Ok((groups, alone))
}

/// Bản thảo và mọi bài sẽ đi cùng khi dời hay lưu trữ nó, để adapter trả quyền sửa trước. Lỗi đọc theo kho.
pub fn draft_with_companions(
    vault: &Vault,
    target: DocTarget,
    hooks: &[&dyn DraftMoveHook],
) -> Result<Vec<DocTarget>, AppError> {
    vault.read(DbFile::Workspace, |conn| {
        let found = companions(conn, target.context_id, target.doc_id, hooks)?;
        Ok(std::iter::once(target.doc_id)
            .chain(found)
            .map(|doc_id| DocTarget { doc_id, ..target })
            .collect())
    })
}

/// Số bài đã đi cùng ở một lượt dời đã ghi.
pub(super) fn recorded_companions(conn: &Connection, op_id: OpId) -> Result<u32, AppError> {
    Ok(conn.query_row(
        "SELECT count(*) FROM structure_op_items
         WHERE op_id = ?1 AND json_extract(after, '$.carried')",
        params![op_id.to_bytes()],
        |row| row.get(0),
    )?)
}
