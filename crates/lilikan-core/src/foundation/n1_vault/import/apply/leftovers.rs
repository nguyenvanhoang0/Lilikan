//! Các mục lượt nhập chưa xử lý, gom theo mục và kèm tên ở máy để màn chỉ việc hiện.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;

use super::{
    super::{ImportLeftover, items::chapter_order, parents::Parent, records::uuid},
    ImportDecision, ImportRun, Reconciliation, conflict,
    receipts::{IDENTITY_CONFLICT, UNRESOLVED},
};
use crate::{common::error::AppError, foundation::n1_vault::package::RestoreCodecRegistry};

struct Left {
    kind: String,
    identity: bool,
}

/// Mục còn lại theo ID nguồn. Dựng lại được khi chạy tiếp, vì mọi bản ghi đều được duyệt lại.
#[derive(Default)]
pub(super) struct Leftovers(BTreeMap<Uuid, Left>);

impl Leftovers {
    pub(super) fn core(&mut self, plan: &Reconciliation<'_>, row: &Value, result: &str) {
        if plan.record_decision(row) == Some(ImportDecision::KeepLocal) {
            return;
        }
        // Bản thảo đã thành Chương ở máy kia: mọi thứ bị giữ lại cùng Chương đó là một mục.
        if let Some(chapter) = plan.withheld_by(row) {
            return self.add(plan, chapter, "chapter", result);
        }
        // Dòng sổ của một phiên bản thuộc về Doc của nó.
        let doc = plan.document(row).map(|doc| plan.item_of(doc));
        let id = doc.or_else(|| plan.row_item(row)).or_else(|| {
            let own = ["id", "scope_id", "context_id", "target_id"];
            own.iter().find_map(|field| uuid(row, field))
        });
        let kind = row["kind"].as_str().unwrap_or_default();
        // Hàng không nêu mục nào vẫn phải được đếm, chung một mục theo loại.
        self.add(plan, id.unwrap_or_default(), kind, result);
    }

    /// Bản ghi con thuộc về cha của nó.
    pub(super) fn module(
        &mut self,
        plan: &Reconciliation<'_>,
        parent: Option<Parent>,
        id: Uuid,
        kind: &str,
        result: &str,
    ) {
        let (kind, id) = parent.map_or((kind, id), |(kind, id)| (kind, plan.item_of(id)));
        self.add(plan, id, kind, result);
    }

    pub(super) fn add(&mut self, plan: &Reconciliation<'_>, id: Uuid, kind: &str, result: &str) {
        // Mục tác giả chọn giữ thì không còn gì để kể.
        if !matches!(result, UNRESOLVED | IDENTITY_CONFLICT)
            || plan.decision_for_object(id) == Some(ImportDecision::KeepLocal)
        {
            return;
        }
        let left = self.0.entry(id).or_insert_with(|| Left {
            kind: plan.source_kind(id).unwrap_or(kind).to_owned(),
            identity: false,
        });
        left.identity |= result == IDENTITY_CONFLICT;
    }
}

impl ImportRun<'_> {
    pub(super) fn leftover_items(
        &self,
        db: &Connection,
        codecs: &RestoreCodecRegistry<'_>,
    ) -> Result<Vec<ImportLeftover>, AppError> {
        let plan = self
            .reconciliation
            .as_ref()
            .ok_or_else(|| conflict("Missing import reconciliation"))?;
        let mut numbers = ChapterNumbers::default();
        let mut items = Vec::with_capacity(self.leftovers.0.len());
        for (&id, left) in &self.leftovers.0 {
            let local = plan.remap_object(id);
            let (title, story_title) = names(db, &left.kind, local, codecs)?;
            items.push(ImportLeftover {
                kind: left.kind.clone(),
                id,
                title: title.filter(|title| !title.is_empty()),
                chapter_no: if left.kind == "chapter" {
                    numbers.find(db, local)?
                } else {
                    None
                },
                story_title: story_title.filter(|title| !title.is_empty()),
                reason: if left.identity {
                    "identity"
                } else {
                    UNRESOLVED
                }
                .to_owned(),
            });
        }
        // Theo mạch đọc; mục không có số chương đứng sau.
        items.sort_by(|a, b| {
            let key = |item: &ImportLeftover| {
                (
                    item.chapter_no.is_none(),
                    item.story_title.clone(),
                    item.chapter_no,
                    item.kind.clone(),
                    item.title.clone(),
                )
            };
            key(a).cmp(&key(b))
        });
        Ok(items)
    }
}

/// Tên của mục và của Truyện chứa nó, đọc ở máy kể cả khi mục đã cất vào Lưu trữ.
fn names(
    db: &Connection,
    kind: &str,
    id: Uuid,
    codecs: &RestoreCodecRegistry<'_>,
) -> Result<(Option<String>, Option<String>), AppError> {
    let sql = match kind {
        "story" => "SELECT title FROM stories WHERE story_id=?1",
        "volume" => "SELECT title FROM volumes WHERE volume_id=?1",
        "chapter" => "SELECT title FROM chapters WHERE chapter_id=?1",
        "doc" => "SELECT title FROM docs WHERE doc_id=?1",
        _ => "",
    };
    let read = |sql: &str| -> Result<Option<String>, AppError> {
        Ok(db
            .prepare_cached(sql)?
            .query_row([id.as_bytes()], |row| row.get(0))
            .optional()?)
    };
    let mut title = None;
    if sql.is_empty() {
        for codec in codecs.iter() {
            title = codec.item_title(db, kind, id)?;
            if title.is_some() {
                break;
            }
        }
    } else {
        title = read(sql)?;
    }
    let story = if kind == "story" {
        None
    } else {
        read(
            "SELECT s.title FROM objects o JOIN stories s ON s.story_id=o.owner_scope_id
             WHERE o.object_id=?1",
        )?
    };
    Ok((title, story))
}

/// Số chương đang hiện, tính một lần cho mỗi ngữ cảnh.
#[derive(Default)]
struct ChapterNumbers(BTreeMap<Uuid, BTreeMap<Uuid, Option<i64>>>);

impl ChapterNumbers {
    fn find(&mut self, db: &Connection, chapter: Uuid) -> Result<Option<i64>, AppError> {
        let context = db
            .prepare_cached(
                "SELECT context_id FROM chapter_placements JOIN contexts USING(context_id)
                 WHERE chapter_id=?1 ORDER BY context_kind='main' DESC, context_id LIMIT 1",
            )?
            .query_row([chapter.as_bytes()], |row| row.get(0).map(Uuid::from_bytes))
            .optional()?;
        let Some(context) = context else {
            return Ok(None);
        };
        if let std::collections::btree_map::Entry::Vacant(entry) = self.0.entry(context) {
            entry.insert(chapter_order(db, context, None)?.into_iter().collect());
        }
        if let Some(&number) = self.0.get(&context).and_then(|all| all.get(&chapter)) {
            return Ok(number);
        }
        // Chương ở Lưu trữ không còn trong mạch: lấy số như lúc nó chưa cất.
        Ok(chapter_order(db, context, Some(chapter))?
            .into_iter()
            .find_map(|(id, number)| (id == chapter).then_some(number))
            .flatten())
    }
}
