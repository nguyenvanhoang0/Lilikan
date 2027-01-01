//! Chốt lô của việc nền. SQLite chỉ đối chiếu khóa ngoại của các dòng lô đã chạm; cả kho chỉ bị quét khi lô đã
//! bị từ chối, để nêu được bảng (P-C46).

use std::collections::BTreeSet;

use rusqlite::{Connection, Transaction, ffi};

use crate::common::error::AppError;

/// Một dòng treo: bảng chứa, bảng được trỏ tới, khóa ngoại nào của bảng, hàng nào.
type Dangling = (String, String, i64, Option<i64>);

/// Chốt giao dịch. Tham chiếu treo trả `io.unreadable` kèm tên bảng và bỏ cả lô.
///
/// SQLite chỉ giữ một số đếm cho cả giao dịch. Kho đã hỏng sẵn mà lô lại đem đúng hàng cha của dòng treo cũ vào thì
/// số đếm giảm thêm một, nên một dòng treo mới trong cùng lô đó có thể lọt.
pub(super) fn commit_batch(tx: Transaction<'_>) -> Result<(), AppError> {
    // `Transaction::commit` bỏ luôn giao dịch khi bị từ chối, nên không còn gì để quét.
    let Err(error) = tx.execute_batch("COMMIT") else {
        return Ok(());
    };
    let rejected = error
        .sqlite_error()
        .is_some_and(|error| error.extended_code == ffi::SQLITE_CONSTRAINT_FOREIGNKEY);
    if !rejected {
        return Err(error.into());
    }
    let with_batch = dangling(&tx)?;
    tx.execute_batch("ROLLBACK")?;
    // Kho có thể đã treo sẵn ở chỗ không liên quan. Dòng của lô là dòng mất đi cùng lô.
    let before = dangling(&tx)?;
    let detail = match with_batch.difference(&before).next() {
        Some((table, parent, ..)) => format!("Invalid reference from {table} to {parent}"),
        None => "Invalid reference in the job batch".to_owned(),
    };
    Err(AppError::new("io.unreadable").with_detail(detail))
}

fn dangling(db: &Connection) -> Result<BTreeSet<Dangling>, AppError> {
    let mut query =
        db.prepare(r#"SELECT "table", parent, fkid, "rowid" FROM pragma_foreign_key_check"#)?;
    Ok(query
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<Result<_, _>>()?)
}
