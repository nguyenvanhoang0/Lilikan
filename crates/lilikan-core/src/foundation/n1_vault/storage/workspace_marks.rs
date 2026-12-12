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
    may_write_data: AtomicBool,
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
            if database.as_bytes() == MAIN_DB.to_bytes() && is_operational(table) {
                update.operational_rows.fetch_add(1, Ordering::Relaxed);
            }
        }))?;

        // Hook đếm hàng trước khi biết câu lệnh ABORT hay thành công. Dấu từ
        // lúc chuẩn bị câu lệnh giữ lại khả năng có ghi nghiệp vụ dù phép
        // trừ về 0. SQLite đánh dấu câu đã chuẩn bị để xét lại khi gắn authorizer.
        let authorizer = Arc::clone(&changes.observed);
        connection.authorizer(Some(move |context: AuthContext<'_>| {
            match context.action {
                AuthAction::Insert { table_name }
                | AuthAction::Delete { table_name }
                | AuthAction::Update { table_name, .. }
                    if context.database_name.map(str::as_bytes) == Some(MAIN_DB.to_bytes())
                        && !is_operational(table_name) =>
                {
                    authorizer.may_write_data.store(true, Ordering::Relaxed);
                }
                _ => {}
            }
            Authorization::Allow
        }))?;
        Ok(changes)
    }

    pub(super) fn changed(self) -> bool {
        let total = self.connection.total_changes() - self.before;
        total > 0
            && (total > self.observed.operational_rows.load(Ordering::Relaxed)
                || self.observed.may_write_data.load(Ordering::Relaxed))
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
            | "event_consumers"
            | "core_events"
    )
}
