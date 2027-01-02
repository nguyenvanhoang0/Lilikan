//! Đổi từng công cụ: xem trước, áp và hoàn tác một lượt (17 §4.1, LT-02, P-C25).

use std::collections::BTreeMap;

use rusqlite::{Connection, Transaction};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use super::{
    ModuleLevel, ScopeTarget,
    catalog::{Catalog, FeatureTier, catalog, invalid},
    kit::{current_kit, insert_kit, mark_kit_undone},
    library_tools::{
        journey_after, journey_changes, journey_on, keep_library_tools, with_journey_pinned,
    },
    received::received_kit,
    scope::{CfgScopeGetRes, ScopePath, library_id, received_at, scope_configuration, scope_path},
    tool_edit::{ToolScope, open_roots, own_modules, validate},
    tool_history::{
        KitStep, Turn, is_undone, library_touched_later, state_conflict, touched_later,
    },
    tool_rows::{RowChange, ToolRows},
};
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{OpId, StoryId, VolumeId},
    },
    foundation::n1_vault::storage::{DbFile, Vault},
};

/// Phạm vi đổi công cụ. Thư viện không cần ID vì mỗi kho chỉ có một.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
#[ts(export)]
pub enum ToolsTarget {
    Library,
    Story(StoryId),
    Volume(VolumeId),
}

/// Một lần bấm của tác giả ở màn Bộ công cụ.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ToolsEdit {
    /// Bật mọi tính năng Cơ bản của mô-đun đang tắt, hoặc tắt mô-đun cùng các mô-đun cần nó.
    Switch { module: String, on: bool },
    /// Lên Nâng cao hoặc về Cơ bản. Tắt đi qua `Switch`.
    Level { module: String, level: ModuleLevel },
    /// Bỏ mọi lựa chọn riêng của mô-đun tại phạm vi.
    Reset { module: String },
    /// Đổi cách viết và gói, giữ mục tự chỉnh. Không dùng ở Quyển.
    Kit {
        base: String,
        packs: Vec<String>,
        /// Truyện chưa áp bộ nào: giữ phần đang có từ mặc định lúc tạo, chỉ thêm phần của bộ này.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(as = "Option<bool>", optional)]
        keep_received: bool,
        /// Bật luôn Hành trình viết cho cả Thư viện, trong cùng một giao dịch và một Hoàn tác.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        #[ts(as = "Option<bool>", optional)]
        library_journey: bool,
    },
}

/// Xem trước không ghi; áp cần dấu đã xem; hoàn tác trả đúng các dòng của lượt `op_id`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ToolsAction {
    Preview { edit: ToolsEdit },
    Apply { edit: ToolsEdit },
    Undo { op_id: OpId },
}

/// Yêu cầu đổi công cụ. Giữ op_id khi gửi lại cùng yêu cầu.
/// Ba kiểu vỏ của ca dùng không xuất TS: tên `*Req`, `*Res` ở giao diện đi theo lệnh Tauri (P-E04).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ChangeToolsReq {
    pub op_id: OpId,
    pub target: ToolsTarget,
    /// Dấu cấu hình lần xem gần nhất. Chỉ `apply` cần.
    pub stamp: Option<String>,
    pub action: ToolsAction,
}

/// Công cụ tại một phạm vi. Mô-đun không có tính năng nào bật thì mức là tắt.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct ToolsState {
    pub modules: BTreeMap<String, ModuleLevel>,
    /// Tính năng của các mô-đun tùy chọn, không gồm phần nền.
    pub features: BTreeMap<String, bool>,
    /// Mô-đun gốc còn thiếu, theo mô-đun đã được chọn bật.
    pub missing_dependencies: BTreeMap<String, Vec<String>>,
}

/// Quyển có lựa chọn riêng khi đổi ở Truyện.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct VolumeTools {
    pub volume_id: VolumeId,
    pub before: ToolsState,
    pub after: ToolsState,
}

/// Kết quả trước và sau của lượt, cùng dấu cấu hình hiện tại.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChangeToolsRes {
    pub before: ToolsState,
    pub after: ToolsState,
    pub volumes: Vec<VolumeTools>,
    pub stamp: String,
}

/// Cách viết và gói đang áp tại đúng phạm vi hỏi.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct AppliedKit {
    pub apply_id: OpId,
    pub base: String,
    pub packs: Vec<String>,
    /// Tính năng của bộ lúc áp. Rỗng ở lượt áp trước P-F62: bộ đó đọc theo danh mục.
    pub features: Option<Vec<String>>,
}

/// Cách viết và gói Truyện nhận từ mặc định lúc tạo. `base` rỗng khi không khớp cách viết nào.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export)]
pub struct ReceivedKit {
    pub base: Option<String>,
    pub packs: Vec<String>,
}

/// Cấu hình hiệu lực kèm bộ đang áp và các mô-đun có lựa chọn riêng tại phạm vi.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ReadToolsRes {
    pub configuration: CfgScopeGetRes,
    pub kit: Option<AppliedKit>,
    /// Có ở Truyện chưa áp bộ nào.
    pub received: Option<ReceivedKit>,
    pub own_modules: Vec<String>,
    pub stamp: String,
}

/// Đọc công cụ tại một phạm vi. Thiếu hoặc ở Lưu trữ trả `notfound.*`.
pub fn read_tools(vault: &Vault, target: ToolsTarget) -> Result<ReadToolsRes, AppError> {
    let catalog = catalog()?;
    vault.read(DbFile::Workspace, |conn| {
        let target = target.resolve(conn)?;
        let path = scope_path(conn, target)?;
        let rows = ToolRows::load(conn, target)?;
        let received = match target {
            ScopeTarget::Story(story) if rows.kit.is_none() => {
                let received = received_at(conn, catalog, path.library, story, None)?;
                let kit = received_kit(conn, story, &received)?;
                let (base, packs) =
                    kit.map_or((None, Vec::new()), |kit| (Some(kit.base), kit.packs));
                Some(ReceivedKit { base, packs })
            }
            _ => None,
        };
        Ok(ReadToolsRes {
            configuration: scope_configuration(conn, catalog, &path, target, None)?,
            kit: current_kit(conn, target)?.map(|(apply_id, kit)| AppliedKit {
                apply_id: OpId::from_bytes(apply_id),
                base: kit.base,
                packs: kit.packs,
                features: kit.features,
            }),
            received,
            own_modules: own_modules(catalog, &rows),
            stamp: stamp(conn, catalog, &path, target)?,
        })
    })
}

/// Xem trước, áp hoặc hoàn tác một lần đổi công cụ. Mỗi lượt áp là một giao dịch và một sự kiện.
/// Mã, mức sai trả `input.invalid`; dấu cũ trả `conflict.stale`; lượt sau đã chạm cùng dòng, hoặc
/// hoàn tác làm mô-đun gốc hết tính năng, trả `conflict.state`; sự kiện đã dọn trả `notfound.object`.
pub fn change_tools(
    vault: &Vault,
    req: ChangeToolsReq,
    now: UtcMs,
) -> Result<ChangeToolsRes, AppError> {
    let catalog = catalog()?;
    let ChangeToolsReq {
        op_id,
        target,
        stamp: seen,
        action,
    } = req;
    match action {
        ToolsAction::Preview { edit } => {
            validate(catalog, target, &edit)?;
            vault.read(DbFile::Workspace, |conn| {
                let target = target.resolve(conn)?;
                let path = scope_path(conn, target)?;
                let scope = ToolScope {
                    conn,
                    catalog,
                    path: &path,
                    target,
                };
                let rows = scope.rows()?;
                let next = scope.edited(&rows, &edit)?;
                result(&scope, &rows, &next)
            })
        }
        ToolsAction::Apply { edit } => {
            validate(catalog, target, &edit)?;
            let seen = seen.ok_or_else(|| invalid("stamp", "Missing configuration stamp"))?;
            vault.write(DbFile::Workspace, |tx| {
                let target = target.resolve(tx)?;
                let path = scope_path(tx, target)?;
                let scope = ToolScope {
                    conn: tx,
                    catalog,
                    path: &path,
                    target,
                };
                if let Some(turn) = Turn::find(tx, target, op_id)? {
                    return turn.replay(&scope, None);
                }
                if seen != stamp(tx, catalog, &path, target)? {
                    return Err(AppError::new("conflict.stale")
                        .with_detail("Tool configuration changed after the preview"));
                }
                let rows = scope.rows()?;
                let next = scope.edited(&rows, &edit)?;
                let items = rows.changes_to(&next);
                let library = match next.journey {
                    Some(enabled) => {
                        let library = ScopeTarget::Library(path.library);
                        journey_changes(&ToolRows::load(tx, library)?, enabled)
                    }
                    None => Vec::new(),
                };
                let same_kit = rows.same_kit(&next, catalog)?;
                if !same_kit || !items.is_empty() {
                    scope.keep_library_tools(tx, now)?;
                }
                let before = scope.rows_before(&rows, &library)?;
                let mut kit = None;
                if let Some(chosen) = next.kit.as_ref().filter(|_| !same_kit) {
                    let previous = current_kit(tx, target)?.map(|(id, _)| id);
                    insert_kit(tx, target, op_id, chosen, previous, now)?;
                    kit = Some(KitStep {
                        old: previous.map(OpId::from_bytes),
                        new: Some(op_id),
                    });
                }
                let turn = Turn {
                    op_id,
                    open_roots: open_roots(catalog, target, &scope.state(&rows)?),
                    items,
                    library,
                    kit,
                    undo_of: None,
                };
                turn.commit(tx, &scope, now)?;
                result(&scope, &before, &ToolRows::load(tx, target)?)
            })
        }
        ToolsAction::Undo { op_id: undone } => vault.write(DbFile::Workspace, |tx| {
            let target = target.resolve(tx)?;
            let path = scope_path(tx, target)?;
            let scope = ToolScope {
                conn: tx,
                catalog,
                path: &path,
                target,
            };
            if let Some(turn) = Turn::find(tx, target, op_id)? {
                return turn.replay(&scope, Some(undone));
            }
            let rows = ToolRows::load(tx, target)?;
            if is_undone(tx, target, undone)? {
                return result(&scope, &rows, &rows);
            }
            let (seq, turn) = Turn::find_event(tx, target, undone)?
                .ok_or_else(|| AppError::new("notfound.object"))?;
            if turn.undo_of.is_some()
                || touched_later(tx, catalog, target, seq, &turn)?
                || library_touched_later(tx, catalog, &path, seq, &turn)?
            {
                return Err(state_conflict("Later changes touch the same tool rows"));
            }
            let back = turn.reversed(op_id, undone);
            let current = current_kit(tx, target)?.map(|(id, _)| OpId::from_bytes(id));
            let library = ToolRows::load(tx, ScopeTarget::Library(path.library))?;
            if !rows.matches(&turn.items)
                || !library.matches(&turn.library)
                || back.kit.as_ref().is_some_and(|step| step.old != current)
            {
                return Err(state_conflict(
                    "Tool rows no longer match the applied change",
                ));
            }
            let mut next = rows.clone();
            next.apply(&back.items);
            if let Some(step) = &back.kit {
                next.kit = step.load_new(tx)?;
            }
            if !back.library.is_empty() {
                next.journey = Some(journey_after(&scope, &back.library)?);
            }
            // Mô-đun gốc đã thiếu trước lượt cũ, hoặc đang thiếu sẵn, thì không do lượt hoàn tác này.
            let known = [
                &turn.open_roots,
                &open_roots(catalog, target, &scope.state(&rows)?),
            ];
            let open = open_roots(catalog, target, &scope.state(&next)?);
            if open.iter().any(|(code, roots)| {
                roots.iter().any(|root| {
                    !known
                        .iter()
                        .any(|open| open.get(code).is_some_and(|roots| roots.contains(root)))
                })
            }) {
                return Err(state_conflict("Undo would leave a module without its root"));
            }
            scope.keep_library_tools(tx, now)?;
            let before = scope.rows_before(&rows, &back.library)?;
            if back.kit.is_some() {
                mark_kit_undone(tx, undone, now)?;
            }
            back.commit(tx, &scope, now)?;
            result(&scope, &before, &ToolRows::load(tx, target)?)
        }),
    }
}

impl ToolScope<'_> {
    /// Các dòng trước lượt đổi. Ở Thư viện, Hành trình viết đã ghim nên đổi bộ không kéo theo nó.
    fn rows(&self) -> Result<ToolRows, AppError> {
        let rows = ToolRows::load(self.conn, self.target)?;
        match self.target {
            ScopeTarget::Library(_) => with_journey_pinned(self.catalog, &rows),
            _ => Ok(rows),
        }
    }

    /// Ghim hai công tắc của Thư viện trước khi mặc định cho Truyện mới đổi. Gọi trước mọi lượt ghi bộ.
    fn keep_library_tools(&self, tx: &Transaction<'_>, now: UtcMs) -> Result<(), AppError> {
        match self.target {
            ScopeTarget::Library(library) => keep_library_tools(tx, self.catalog, library, now),
            _ => Ok(()),
        }
    }

    /// `rows` để tính kết quả trước lượt sau khi đã ghi: giữ Hành trình viết cũ của Thư viện nếu lượt đổi nó.
    fn rows_before(&self, rows: &ToolRows, library: &[RowChange]) -> Result<ToolRows, AppError> {
        let mut before = rows.clone();
        if !library.is_empty() {
            before.journey = Some(journey_on(self.conn, self.catalog, self.path.library)?);
        }
        Ok(before)
    }
}

impl ToolsTarget {
    pub(super) fn kind(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Story(_) => "story",
            Self::Volume(_) => "volume",
        }
    }

    fn resolve(self, conn: &Connection) -> Result<ScopeTarget, AppError> {
        Ok(match self {
            Self::Library => ScopeTarget::Library(library_id(conn)?),
            Self::Story(id) => ScopeTarget::Story(id),
            Self::Volume(id) => ScopeTarget::Volume(id),
        })
    }
}

/// Kết quả trước và sau của các dòng tại đích, kèm dấu của kho lúc gọi.
pub(super) fn result(
    scope: &ToolScope<'_>,
    before: &ToolRows,
    after: &ToolRows,
) -> Result<ChangeToolsRes, AppError> {
    let volumes = own_volumes(scope.conn, scope.target)?
        .into_keys()
        .map(|volume_id| {
            let volume = ScopeTarget::Volume(volume_id);
            Ok(VolumeTools {
                volume_id,
                before: scope.state_at(volume, before)?,
                after: scope.state_at(volume, after)?,
            })
        })
        .collect::<Result<_, AppError>>()?;
    Ok(ChangeToolsRes {
        before: scope.state(before)?,
        after: scope.state(after)?,
        volumes,
        stamp: stamp(scope.conn, scope.catalog, scope.path, scope.target)?,
    })
}

/// Quyển đang dùng của Truyện có lựa chọn riêng. Đích khác Truyện không có Quyển nào.
fn own_volumes(
    conn: &Connection,
    target: ScopeTarget,
) -> Result<BTreeMap<VolumeId, ToolRows>, AppError> {
    let ScopeTarget::Story(story) = target else {
        return Ok(BTreeMap::new());
    };
    let mut stmt = conn.prepare(
        "SELECT v.volume_id FROM volumes v JOIN objects o ON o.object_id = v.volume_id
         WHERE v.story_id = ?1 AND o.lifecycle = 'active'",
    )?;
    let ids = stmt
        .query_map([story.to_bytes()], |row| {
            row.get(0).map(VolumeId::from_bytes)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut volumes = BTreeMap::new();
    for id in ids {
        let rows = ToolRows::load(conn, ScopeTarget::Volume(id))?;
        if rows.has_own_choice() {
            volumes.insert(id, rows);
        }
    }
    Ok(volumes)
}

/// Các dòng quyết định kết quả của một đích, không gồm giờ, mã lượt và bộ đếm mặc định.
#[derive(Serialize)]
struct StampSource {
    target: ToolRows,
    story: Option<ToolRows>,
    library: Option<ToolRows>,
    received: BTreeMap<String, String>,
    volumes: BTreeMap<VolumeId, ToolRows>,
}

/// Dấu SHA-256 của cấu hình tại đích, cấp trên của nó và các Quyển có lựa chọn riêng.
fn stamp(
    conn: &Connection,
    catalog: &Catalog,
    path: &ScopePath,
    target: ScopeTarget,
) -> Result<String, AppError> {
    let mut source = StampSource {
        target: ToolRows::load(conn, target)?,
        story: None,
        library: None,
        received: BTreeMap::new(),
        volumes: own_volumes(conn, target)?,
    };
    if let Some(story) = path.story {
        if matches!(target, ScopeTarget::Volume(_)) {
            source.story = Some(ToolRows::load(conn, ScopeTarget::Story(story))?);
        }
        let mut stmt = conn.prepare(
            "SELECT setting_key, value FROM story_received_defaults WHERE story_id = ?1",
        )?;
        let mut rows = stmt.query([story.to_bytes()])?;
        let mut has_snapshot = false;
        while let Some(row) = rows.next()? {
            has_snapshot = true;
            let key: String = row.get(0)?;
            let is_feature = catalog
                .features
                .get(&key)
                .is_some_and(|feature| feature.tier != FeatureTier::Core);
            if is_feature || catalog.contains_module(&key) {
                source.received.insert(key, row.get(1)?);
            }
        }
        // Truyện đã có bản chụp không đọc Thư viện, nên đổi mặc định không làm dấu của nó cũ đi.
        if !has_snapshot {
            source.library = Some(ToolRows::load(conn, ScopeTarget::Library(path.library))?);
        }
    }
    let encoded = serde_json::to_vec(&source)
        .map_err(|error| AppError::new("internal.bug").with_detail(error.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(encoded)))
}
