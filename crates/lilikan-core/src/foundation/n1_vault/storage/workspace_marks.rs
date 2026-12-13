//! Phân loại lượt ghi dữ liệu thuộc mốc Workspace (P-A22).

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

use rusqlite::{
    Connection, MAIN_DB,
    hooks::{Action, AuthAction, AuthContext, Authorization},
};

use crate::common::error::AppError;

#[derive(Default)]
struct Observations {
    operational_rows: AtomicU64,
    data_row: AtomicBool,
    may_delete_data: AtomicBool,
}

pub(super) struct WorkspaceChanges<'a> {
    connection: &'a Connection,
    before: u64,
    observed: Arc<Observations>,
}

impl<'a> WorkspaceChanges<'a> {
    pub(super) fn start(connection: &'a Connection) -> Result<Self, AppError> {
        let changes = Self {
            connection,
            before: connection.total_changes(),
            observed: Arc::new(Observations::default()),
        };
        let update = Arc::clone(&changes.observed);
        connection.update_hook(Some(move |_, database: &str, table: &str, _| {
            if database.as_bytes() != MAIN_DB.to_bytes() {
                return;
            }
            if is_operational(table) {
                update.operational_rows.fetch_add(1, Ordering::Relaxed);
            } else {
                update.data_row.store(true, Ordering::Relaxed);
            }
        }))?;

        // SQLite có thể dùng Clear cho DELETE mà không gọi update_hook.
        // Hook của câu vận hành bị ABORT có thể che đúng số hàng vừa xóa.
        // Authorizer nhận diện câu xóa và cho SQLite giữ tối ưu cắt bảng.
        let authorizer = Arc::clone(&changes.observed);
        connection.authorizer(Some(move |context: AuthContext<'_>| {
            if let AuthAction::Delete { table_name } = context.action
                && context.database_name.map(str::as_bytes) == Some(MAIN_DB.to_bytes())
                && !is_operational(table_name)
            {
                authorizer.may_delete_data.store(true, Ordering::Relaxed);
            }
            Authorization::Allow
        }))?;
        Ok(changes)
    }

    pub(super) fn changed(self) -> bool {
        let total = self.connection.total_changes() - self.before;
        self.observed.data_row.load(Ordering::Relaxed)
            || total > self.observed.operational_rows.load(Ordering::Relaxed)
            || (total > 0 && self.observed.may_delete_data.load(Ordering::Relaxed))
    }
}

impl Drop for WorkspaceChanges<'_> {
    fn drop(&mut self) {
        // Kết nối do Vault sở hữu. Gỡ cả hai hook trước khi trả kết nối cho
        // hàng ghi, kể cả khi closure lỗi hoặc panic.
        let _ = self
            .connection
            .authorizer(None::<fn(AuthContext<'_>) -> Authorization>);
        let _ = self
            .connection
            .update_hook(None::<fn(Action, &str, &str, i64)>);
    }
}

fn is_operational(table: &str) -> bool {
    matches!(
        table,
        "workspace_marks"
            | "schema_migrations"
            | "scope_heads"
            | "backup_publications"
            | "op_jobs"
            | "op_attempts"
            | "op_item_results"
            | "import_receipts"
            | "event_consumers"
            | "core_events"
    )
}
