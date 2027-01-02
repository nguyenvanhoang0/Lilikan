//! Kết quả đã áp dụng của cha điều khiển lô bản ghi con.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Reconciliation,
    receipts::{IDENTITY_CONFLICT, UNRESOLVED},
};
use crate::{
    common::error::AppError,
    foundation::n1_vault::import::{ImportDecision, parents::Parent},
};

#[derive(Clone, Copy)]
pub(super) enum Action {
    Add,
    Replace,
    Copy,
    KeepLocal,
    Reuse,
    Unresolved,
}

impl Action {
    pub(super) fn result(self) -> &'static str {
        match self {
            Self::Add | Self::Replace => "take_incoming",
            Self::Copy => "copy",
            Self::KeepLocal => "keep_local",
            Self::Reuse => "reuse",
            Self::Unresolved => UNRESOLVED,
        }
    }

    pub(super) fn loads(self) -> bool {
        matches!(self, Self::Add | Self::Replace | Self::Copy)
    }
}

#[derive(Default)]
struct ParentEffect {
    created: bool,
    body_accepted: bool,
    kept_local: bool,
    blocked: bool,
    unresolved_keys: BTreeSet<String>,
}

#[derive(Default)]
pub(super) struct ParentEffects(BTreeMap<Parent, ParentEffect>);

impl ParentEffects {
    pub(super) fn observe(
        &mut self,
        plan: &Reconciliation<'_>,
        record: &Value,
        key: &str,
        result: &str,
    ) {
        let Some(parent) = plan.parent_row(record) else {
            return;
        };
        let effect = self.0.entry(parent).or_default();
        let kind = record["kind"].as_str().unwrap_or_default();
        if kind == parent.0 || (kind == "scope" && parent.0 == "library") {
            effect.body_accepted |= matches!(result, "take_incoming" | "copy" | "reuse");
        }
        match result {
            "take_incoming" if kind != "doc_head" => effect.created = true,
            "keep_local" => effect.kept_local = true,
            UNRESOLVED => {
                effect.blocked = true;
                effect.unresolved_keys.insert(key.to_owned());
            }
            IDENTITY_CONFLICT => effect.blocked = true,
            _ => {}
        }
    }

    pub(super) fn action(
        &self,
        tx: &Transaction<'_>,
        plan: &Reconciliation<'_>,
        parent: Parent,
        reusable_children: bool,
    ) -> Result<Action, AppError> {
        let (kind, id) = parent;
        let effect = self.0.get(&parent);
        let target = plan.remap_object(id);
        let copied = plan.copies_object(id);
        let present: bool = tx
            .prepare_cached(
                "SELECT EXISTS(SELECT 1 FROM objects WHERE object_id=?1 AND kind=?2
                            AND presence='present' AND lifecycle<>'purged_stub')",
            )?
            .query_row(params![target.as_bytes(), kind], |row| row.get(0))?;
        let accepted = effect
            .is_some_and(|effect| effect.body_accepted && !effect.blocked && !effect.kept_local);
        if copied && present && accepted {
            return Ok(Action::Copy);
        }
        if present && accepted && effect.is_some_and(|effect| effect.created) {
            return Ok(Action::Add);
        }
        let choice = plan.parent_decision(parent);
        if choice == Some(ImportDecision::KeepLocal)
            || effect.is_some_and(|effect| effect.kept_local)
        {
            return Ok(Action::KeepLocal);
        }
        if effect.is_some_and(|effect| effect.blocked) {
            return Ok(Action::Unresolved);
        }
        match (present, accepted, choice) {
            (false, _, _) => Ok(Action::KeepLocal),
            (true, true, Some(ImportDecision::TakeIncoming)) => Ok(Action::Replace),
            (true, true, None) if reusable_children => Ok(Action::Reuse),
            (true, _, _) => Ok(Action::Unresolved),
        }
    }

    /// Việc này đã tạo cha ở kho, kể cả ở lượt bị ngắt trước đó.
    pub(super) fn is_new(&self, parent: Parent) -> bool {
        self.0.get(&parent).is_some_and(|effect| effect.created)
    }

    pub(super) fn grouped_unresolved(&self, parent: Parent) -> impl Iterator<Item = &str> {
        self.0
            .get(&parent)
            .into_iter()
            .flat_map(|effect| effect.unresolved_keys.iter().map(String::as_str))
    }
}

pub(super) struct ChildResult {
    pub parent: Parent,
    pub key: String,
    pub module: String,
    pub kind: String,
    pub id: Uuid,
    pub result: String,
    pub target: Option<Uuid>,
}

#[derive(Default)]
pub(super) struct ChildResults(BTreeMap<Parent, Vec<ChildResult>>);

impl ChildResults {
    pub(super) fn push(&mut self, child: ChildResult) {
        self.0.entry(child.parent).or_default().push(child);
    }

    /// Codec không nạp con này dù cha được Lấy.
    pub(super) fn keep_local(&mut self, parent: Parent, key: &str) {
        let children = self.0.get_mut(&parent).into_iter().flatten();
        for child in children.filter(|child| child.key == key) {
            child.result = "keep_local".to_owned();
            child.target = None;
        }
    }

    /// Bản ghi con này không được nạp và kho giữ như cũ.
    pub(super) fn is_kept(&self, parent: Parent, module: &str, id: Uuid) -> bool {
        let children = self.0.get(&parent).into_iter().flatten();
        children
            .filter(|child| child.module == module && child.id == id)
            .any(|child| child.result == "keep_local")
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn report(&self) -> Vec<Value> {
        self.0
            .iter()
            .map(|(&(kind, id), children)| {
                let children: Vec<_> = children
                    .iter()
                    .map(|child| {
                        json!({
                            "module": child.module, "kind": child.kind, "id": child.id,
                            "result": child.result, "target_id": child.target,
                        })
                    })
                    .collect();
                json!({ "kind": kind, "id": id, "children": children })
            })
            .collect()
    }

    pub(super) fn grouped_choices<'a>(
        &'a self,
        effects: &'a ParentEffects,
    ) -> (BTreeSet<&'a str>, Vec<Value>) {
        let mut replaced = BTreeSet::new();
        let mut choices = Vec::new();
        for (&parent, children) in &self.0 {
            let mut unresolved = children
                .iter()
                .filter(|child| child.result == UNRESOLVED)
                .peekable();
            if unresolved.peek().is_none() {
                continue;
            }
            replaced.extend(unresolved.map(|child| child.key.as_str()));
            replaced.extend(effects.grouped_unresolved(parent));
            let (kind, id) = parent;
            choices.push(json!({
                "item_key": format!("{kind}:{id}"),
                "outcome": { "code": UNRESOLVED },
            }));
        }
        (replaced, choices)
    }
}

#[cfg(test)]
mod tests;
