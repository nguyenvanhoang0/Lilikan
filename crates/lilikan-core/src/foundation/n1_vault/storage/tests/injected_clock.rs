use std::sync::Arc;

use super::{DbFile, TempDir};
use crate::common::{clock::TestClock, id::OpId};
use crate::foundation::n1_vault::opening::{VaultOpenReq, vault_open_with_clock};

// Nghiệm thu P-A14, ca 8: đường mở kho ghi mốc lịch đã truyền vào N1.
#[test]
fn opening_records_the_injected_utc() {
    let workspace = TempDir::new();
    let folder = TempDir::new();
    let clock = Arc::new(TestClock::new(1_000));
    let request = VaultOpenReq {
        op_id: OpId::new(),
        workspace_directory: workspace.0.to_str().unwrap().into(),
        vault_folder: Some(folder.0.to_str().unwrap().into()),
    };
    let (vault, _) = vault_open_with_clock(request, clock).unwrap();
    let recorded: i64 = vault
        .read(DbFile::Workspace, |conn| {
            Ok(
                conn.query_row("SELECT created_utc_ms FROM vault_info", [], |row| {
                    row.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(recorded, 1_000);
}
