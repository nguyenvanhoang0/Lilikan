//! Lịch sử từng lượt đổi công cụ trong nhật ký sự kiện: gửi lại, hoàn tác và dò lượt sau đã chạm.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    Kit, ScopeTarget,
    catalog::Catalog,
    library_tools::{journey_after, write_library_changes},
    module::{LEVEL_CHANGED, append_level_change},
    received::bump_defaults_version,
    scope::ScopePath,
    tool_edit::{OpenRoots, ToolScope},
    tool_rows::{RowChange, ToolRows, kit_by_id, write_changes},
    tools::{ChangeToolsRes, result},
};
use crate::common::{UtcMs, error::AppError, id::OpId};

/// Lượt áp bộ trước và sau, theo mã ở `kit_applies`.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct KitStep {
    pub(super) old: Option<OpId>,
    pub(super) new: Option<OpId>,
}

impl KitStep {
    pub(super) fn load_new(&self, conn: &Connection) -> Result<Option<Kit>, AppError> {
        load_kit(conn, self.new)
    }

    /// Mô-đun có khóa tự chỉnh khác nhau giữa bộ trước và bộ sau.
    fn manual_owners(
        &self,
        conn: &Connection,
        catalog: &Catalog,
    ) -> Result<BTreeSet<String>, AppError> {
        let manual = |id| {
            Ok::<_, AppError>(load_kit(conn, id)?.map_or_else(BTreeMap::new, |kit| kit.manual))
        };
        let (old, new) = (manual(self.old)?, manual(self.new)?);
        Ok(old
            .keys()
            .chain(new.keys())
            .filter(|key| old.get(*key) != new.get(*key))
            .filter_map(|key| catalog.features.get(key))
            .map(|feature| feature.owner.clone())
            .collect())
    }
}

fn load_kit(conn: &Connection, apply_id: Option<OpId>) -> Result<Option<Kit>, AppError> {
    apply_id
        .map(|id| kit_by_id(conn, id.to_bytes()))
        .transpose()
}

/// Một lượt của `change_tools`, lưu nguyên ở payload của sự kiện để hoàn tác và biết dòng đã chạm.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Turn {
    pub(super) op_id: OpId,
    pub(super) items: Vec<RowChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) kit: Option<KitStep>,
    /// Dòng Hành trình viết của Thư viện đổi cùng lượt áp ở Truyện.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) library: Vec<RowChange>,
    /// Mô-đun gốc đã thiếu sẵn trước lượt này.
    #[serde(default, skip_serializing_if = "OpenRoots::is_empty")]
    pub(super) open_roots: OpenRoots,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) undo_of: Option<OpId>,
}

impl Turn {
    /// Lượt đã ghi với mã này. Mã đã dùng cho việc khác hoặc đích khác trả `conflict.state`.
    pub(super) fn find(
        conn: &Connection,
        target: ScopeTarget,
        op_id: OpId,
    ) -> Result<Option<Self>, AppError> {
        if let Some((_, turn)) = Self::find_event(conn, target, op_id)? {
            return Ok(Some(turn));
        }
        // Sự kiện đã dọn nhưng lịch sử áp bộ còn: chỉ phần bộ được dựng lại.
        Ok(kit_row(conn, target, op_id)?.map(|row| Self::of_kit(op_id, row.previous)))
    }

    pub(super) fn find_event(
        conn: &Connection,
        target: ScopeTarget,
        op_id: OpId,
    ) -> Result<Option<(i64, Self)>, AppError> {
        let row = kit_row(conn, target, op_id)?;
        let event: Option<(i64, Option<[u8; 16]>, String)> = conn
            .query_row(
                "SELECT seq, object_id, payload FROM core_events
                 WHERE event_kind = ?1 AND json_extract(payload, '$.op_id') = ?2",
                params![LEVEL_CHANGED, op_id.0.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        let Some((seq, object_id, payload)) = event else {
            return Ok(None);
        };
        if object_id != Some(*target.id().as_bytes()) {
            return Err(state_conflict("Operation targets another scope"));
        }
        let turn = match (Recorded::parse(&payload)?, row) {
            (Recorded::Turn(turn), _) => turn,
            (_, Some(row)) => Self::of_kit(op_id, row.previous),
            _ => return Err(state_conflict("Operation has no recorded tool rows")),
        };
        Ok(Some((seq, turn)))
    }

    fn of_kit(op_id: OpId, previous: Option<OpId>) -> Self {
        Self {
            op_id,
            items: Vec::new(),
            library: Vec::new(),
            kit: Some(KitStep {
                old: previous,
                new: Some(op_id),
            }),
            open_roots: OpenRoots::new(),
            undo_of: None,
        }
    }

    pub(super) fn reversed(&self, op_id: OpId, undone: OpId) -> Self {
        Self {
            op_id,
            items: self
                .items
                .iter()
                .cloned()
                .map(RowChange::reversed)
                .collect(),
            library: self
                .library
                .iter()
                .cloned()
                .map(RowChange::reversed)
                .collect(),
            kit: self.kit.as_ref().map(|step| KitStep {
                old: step.new,
                new: step.old,
            }),
            open_roots: OpenRoots::new(),
            undo_of: Some(undone),
        }
    }

    /// Ghi các dòng, bộ đếm Thư viện và đúng một sự kiện. Không dòng nào khác thì không ghi gì.
    pub(super) fn commit(
        &self,
        tx: &Transaction<'_>,
        scope: &ToolScope<'_>,
        now: UtcMs,
    ) -> Result<(), AppError> {
        if self.items.is_empty() && self.library.is_empty() && self.kit.is_none() {
            return Ok(());
        }
        // Sự kiện của Thư viện đứng trước sự kiện của lượt, để lúc hoàn tác biết lượt nào đến sau.
        if !self.library.is_empty() {
            write_library_changes(tx, scope.path, &self.library, now)?;
        }
        write_changes(tx, scope.target, &self.items, now)?;
        if let ScopeTarget::Library(library) = scope.target {
            bump_defaults_version(tx, library, now)?;
        }
        let payload = serde_json::to_value(self)
            .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
        append_level_change(tx, scope.path, scope.target, &payload, now)?;
        Ok(())
    }

    /// Gửi lại yêu cầu đã ghi: trước dựng từ dòng cũ của lượt, phần còn lại đọc hiện tại.
    pub(super) fn replay(
        self,
        scope: &ToolScope<'_>,
        undo_of: Option<OpId>,
    ) -> Result<ChangeToolsRes, AppError> {
        if self.undo_of != undo_of {
            return Err(state_conflict("Operation ID was used for another change"));
        }
        let rows = ToolRows::load(scope.conn, scope.target)?;
        let mut before = rows.clone();
        let back = self.reversed(self.op_id, self.op_id);
        before.apply(&back.items);
        if let Some(step) = &back.kit {
            before.kit = step.load_new(scope.conn)?;
        }
        if !back.library.is_empty() {
            before.journey = Some(journey_after(scope, &back.library)?);
        }
        result(scope, &before, &rows)
    }
}

/// Dạng payload của `scope.level_changed`, theo ca dùng đã ghi nó.
enum Recorded {
    Turn(Turn),
    /// `cfg_module_set`: chỉ biết mô-đun.
    Module(String),
    /// `cfg_kit_apply`: không biết dòng nào.
    Unknown,
}

impl Recorded {
    fn parse(payload: &str) -> Result<Self, AppError> {
        let broken =
            |error: serde_json::Error| AppError::new("db.integrity").with_detail(error.to_string());
        let value: Value = serde_json::from_str(payload).map_err(broken)?;
        if value.get("items").is_some() {
            return serde_json::from_value(value)
                .map(Self::Turn)
                .map_err(broken);
        }
        Ok(match value.get("module").and_then(Value::as_str) {
            Some(module) => Self::Module(module.to_owned()),
            None => Self::Unknown,
        })
    }
}

struct KitRow {
    previous: Option<OpId>,
    undone: bool,
}

fn kit_row(
    conn: &Connection,
    target: ScopeTarget,
    apply_id: OpId,
) -> Result<Option<KitRow>, AppError> {
    let row: Option<([u8; 16], Option<[u8; 16]>, bool)> = conn
        .query_row(
            "SELECT target_id, prev_apply_id, undone_utc_ms IS NOT NULL
             FROM kit_applies WHERE apply_id = ?1",
            [apply_id.to_bytes()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    match row {
        Some((id, ..)) if id != *target.id().as_bytes() => {
            Err(state_conflict("Kit operation targets another scope"))
        }
        row => Ok(row.map(|(_, previous, undone)| KitRow {
            previous: previous.map(OpId::from_bytes),
            undone,
        })),
    }
}

/// Lượt đã được hoàn tác, dù yêu cầu này mang op_id mới. Đọc lịch sử áp bộ trước, rồi sự kiện.
pub(super) fn is_undone(
    conn: &Connection,
    target: ScopeTarget,
    op_id: OpId,
) -> Result<bool, AppError> {
    if kit_row(conn, target, op_id)?.is_some_and(|row| row.undone) {
        return Ok(true);
    }
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM core_events
             WHERE event_kind = ?1 AND object_id = ?2 AND json_extract(payload, '$.undo_of') = ?3)",
        params![LEVEL_CHANGED, target.id().as_bytes(), op_id.0.to_string()],
        |row| row.get(0),
    )?)
}

/// Có lượt sau còn hiệu lực đã chạm một dòng của `turn`, dù giá trị nay giống nhau.
/// Khóa tự chỉnh nằm trong bộ, không ở `items`: lượt sau chạm mô-đun của khóa đó cũng tính.
pub(super) fn touched_later(
    conn: &Connection,
    catalog: &Catalog,
    target: ScopeTarget,
    seq: i64,
    turn: &Turn,
) -> Result<bool, AppError> {
    let manual_owners = match &turn.kit {
        Some(step) => step.manual_owners(conn, catalog)?,
        None => BTreeSet::new(),
    };
    let mut stmt = conn.prepare(
        "SELECT payload FROM core_events
         WHERE event_kind = ?1 AND object_id = ?2 AND seq > ?3 ORDER BY seq",
    )?;
    let mut rows = stmt.query(params![LEVEL_CHANGED, target.id().as_bytes(), seq])?;
    let mut later = Vec::new();
    while let Some(row) = rows.next()? {
        match Recorded::parse(&row.get::<_, String>(0)?)? {
            Recorded::Turn(turn) => later.push(turn),
            Recorded::Module(module) => {
                if manual_owners.contains(&module)
                    || turn
                        .items
                        .iter()
                        .any(|item| item.owner(catalog) == Some(&module))
                {
                    return Ok(true);
                }
            }
            Recorded::Unknown => return Ok(true),
        }
    }
    // Lượt sau đã hoàn tác xong thì cả nó lẫn lượt hoàn tác nó không còn để lại thay đổi nào.
    let ops: BTreeSet<OpId> = later.iter().map(|turn| turn.op_id).collect();
    let undone: BTreeSet<OpId> = later
        .iter()
        .filter_map(|turn| turn.undo_of)
        .filter(|op_id| ops.contains(op_id))
        .collect();
    Ok(later
        .iter()
        .filter(|other| {
            !undone.contains(&other.op_id) && other.undo_of.is_none_or(|id| !undone.contains(&id))
        })
        .any(|other| {
            (turn.kit.is_some() && other.kit.is_some())
                || turn
                    .items
                    .iter()
                    .any(|item| other.items.iter().any(|entry| item.same_row(entry)))
                || other.items.iter().any(|entry| {
                    entry
                        .owner(catalog)
                        .is_some_and(|owner| manual_owners.contains(owner))
                })
        }))
}

/// Như [`touched_later`] cho dòng Hành trình viết của Thư viện mà lượt ở Truyện đã đổi.
pub(super) fn library_touched_later(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    seq: i64,
    turn: &Turn,
) -> Result<bool, AppError> {
    if turn.library.is_empty() {
        return Ok(false);
    }
    let of_library = Turn {
        items: turn.library.clone(),
        library: Vec::new(),
        kit: None,
        ..turn.clone()
    };
    touched_later(
        conn,
        catalog,
        ScopeTarget::Library(path.library),
        seq,
        &of_library,
    )
}

pub(super) fn state_conflict(detail: &str) -> AppError {
    AppError::new("conflict.state").with_detail(detail)
}
