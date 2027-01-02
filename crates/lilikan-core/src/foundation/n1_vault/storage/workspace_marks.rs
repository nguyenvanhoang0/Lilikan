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
    /// Hàng của bảng `local_*`: vẫn tính vào mốc Workspace nhưng không phải nội dung để sao lưu (P-C47).
    local_rows: AtomicU64,
    content_rows: AtomicU64,
    may_delete_content: AtomicBool,
    may_put_content: AtomicBool,
}

/// Một giao dịch đã đổi những gì.
#[derive(Clone, Copy, Default)]
pub(super) struct Changed {
    /// Có dữ liệu thuộc mốc Workspace.
    pub(super) data: bool,
    /// Có dữ liệu ngoài các bảng `local_*`.
    pub(super) content: bool,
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
                return;
            }
            update.data_row.store(true, Ordering::Relaxed);
            let rows = if is_local(table) {
                &update.local_rows
            } else {
                &update.content_rows
            };
            rows.fetch_add(1, Ordering::Relaxed);
        }))?;

        // SQLite có thể dùng Clear cho DELETE mà không gọi update_hook.
        // Hook của câu vận hành bị ABORT có thể che đúng số hàng vừa xóa.
        // Authorizer nhận diện câu xóa và cho SQLite giữ tối ưu cắt bảng.
        let authorizer = Arc::clone(&changes.observed);
        connection.authorizer(Some(move |context: AuthContext<'_>| {
            if context.database_name.map(str::as_bytes) == Some(MAIN_DB.to_bytes()) {
                match context.action {
                    AuthAction::Delete { table_name } if !is_operational(table_name) => {
                        authorizer.may_delete_data.store(true, Ordering::Relaxed);
                        if !is_local(table_name) {
                            authorizer.may_delete_content.store(true, Ordering::Relaxed);
                        }
                    }
                    AuthAction::Insert { table_name } | AuthAction::Update { table_name, .. }
                        if !is_operational(table_name) && !is_local(table_name) =>
                    {
                        authorizer.may_put_content.store(true, Ordering::Relaxed);
                    }
                    _ => {}
                }
            }
            Authorization::Allow
        }))?;
        Ok(changes)
    }

    pub(super) fn changed(self) -> Changed {
        let total = self.connection.total_changes() - self.before;
        let seen = &self.observed;
        let operational = seen.operational_rows.load(Ordering::Relaxed);
        let content = seen.content_rows.load(Ordering::Relaxed);
        // Hàng của bảng WITHOUT ROWID và câu xóa cả bảng không gọi update_hook.
        let unseen =
            total.saturating_sub(operational + content + seen.local_rows.load(Ordering::Relaxed));
        Changed {
            data: seen.data_row.load(Ordering::Relaxed)
                || total > operational
                || (total > 0 && seen.may_delete_data.load(Ordering::Relaxed)),
            content: content > 0
                || (total > 0 && seen.may_delete_content.load(Ordering::Relaxed))
                || (unseen > 0 && seen.may_put_content.load(Ordering::Relaxed)),
        }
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

/// Trạng thái của máy: điểm Viết tiếp, tab, khung, cài đặt. Chỉ mở xem cũng ghi các bảng này.
fn is_local(table: &str) -> bool {
    table.starts_with("local_")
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
