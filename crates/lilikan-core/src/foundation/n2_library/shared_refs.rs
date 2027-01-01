//! Quan hệ tham chiếu Dùng chung do N2 sở hữu.

use rusqlite::{OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::common::{
    UtcMs,
    error::{AppError, FieldError},
};

/// Một phạm vi sử dụng cùng tình trạng hiện tại của bản gốc.
#[derive(Debug, PartialEq, Eq)]
pub struct SharedRef {
    pub using_scope_id: Uuid,
    pub object_id: Uuid,
    pub object_kind: String,
    pub lifecycle: String,
    pub presence: String,
    pub added_utc_ms: UtcMs,
}

/// Thêm quan hệ từ một Truyện đến bản gốc cùng loại ở Thư viện trong giao dịch của bên gọi.
/// Sai phạm vi, ID hoặc loại trả `input.invalid`. Bản gốc không khả dụng trả
/// `conflict.state` khi thêm quan hệ mới. Gửi lại cặp hợp lệ giữ nguyên hàng cũ.
pub fn add_shared_ref(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    object_id: Uuid,
    object_kind: &str,
    now: UtcMs,
) -> Result<(), AppError> {
    let is_available = library_source(tx, using_scope_id, object_id, object_kind)?;
    if !is_available {
        let exists: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM scope_shared_refs
             WHERE using_scope_id = ?1 AND object_id = ?2)",
            params![using_scope_id.as_bytes(), object_id.as_bytes()],
            |row| row.get(0),
        )?;
        return if exists {
            Ok(())
        } else {
            Err(AppError::new("conflict.state").with_detail("Shared source is unavailable"))
        };
    }

    insert_ref(tx, using_scope_id, object_id, object_kind, now)?;
    Ok(())
}

/// Kiểm phạm vi dùng là Truyện và nguồn thuộc Thư viện. Trả nguồn có đang hoạt động không.
fn library_source(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    object_id: Uuid,
    object_kind: &str,
) -> Result<bool, AppError> {
    let is_story: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM scopes WHERE scope_id = ?1 AND scope_kind = 'story')",
        [using_scope_id.as_bytes()],
        |row| row.get(0),
    )?;
    if !is_story {
        return Err(invalid("using_scope_id", "Using scope must be a story"));
    }

    let (lifecycle, presence): (String, String) = tx
        .query_row(
            "SELECT source.lifecycle, source.presence FROM objects AS source
             JOIN scopes AS owner ON owner.scope_id = source.owner_scope_id
             WHERE source.object_id = ?1 AND source.kind = ?2 AND owner.scope_kind = 'library'",
            params![object_id.as_bytes(), object_kind],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| {
            invalid(
                "object_id",
                "Source must be a library object of the given kind",
            )
        })?;
    Ok(lifecycle == "active" && presence == "present")
}

/// Cho Truyện dùng chung một nguồn vì Bản thảo đang gắn nó vừa dời vào (P-G75), kể cả nguồn ở Lưu trữ
/// để khi lấy ra thì Truyện thấy. Trả `true` khi chính lượt này thêm, `false` khi đã dùng chung sẵn.
/// Sai phạm vi hoặc loại trả `input.invalid`. Bên gọi đã kiểm nguồn còn tồn tại.
pub fn carry_shared_ref(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    object_id: Uuid,
    object_kind: &str,
    now: UtcMs,
) -> Result<bool, AppError> {
    library_source(tx, using_scope_id, object_id, object_kind)?;
    insert_ref(tx, using_scope_id, object_id, object_kind, now)
}

/// Gỡ đúng tham chiếu đã thêm lúc `added_utc_ms`. Tác giả đã tự thôi rồi dùng chung lại thì mốc khác,
/// tham chiếu của họ được giữ.
pub fn take_back_shared_ref(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    object_id: Uuid,
    added_utc_ms: UtcMs,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM scope_shared_refs
         WHERE using_scope_id = ?1 AND object_id = ?2 AND added_utc_ms = ?3",
        params![
            using_scope_id.as_bytes(),
            object_id.as_bytes(),
            added_utc_ms
        ],
    )?;
    Ok(())
}

fn insert_ref(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    object_id: Uuid,
    object_kind: &str,
    now: UtcMs,
) -> Result<bool, AppError> {
    let added = tx.execute(
        "INSERT INTO scope_shared_refs (using_scope_id, object_id, object_kind, added_utc_ms)
         VALUES (?1, ?2, ?3, ?4) ON CONFLICT (using_scope_id, object_id) DO NOTHING",
        params![
            using_scope_id.as_bytes(),
            object_id.as_bytes(),
            object_kind,
            now
        ],
    )?;
    Ok(added != 0)
}

/// Gỡ đúng cặp trong giao dịch của bên gọi, kể cả khi bản gốc đã Lưu trữ.
/// Cặp đã vắng mặt được bỏ qua. Lỗi SQLite đi qua `AppError`.
pub fn remove_shared_ref(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
    object_id: Uuid,
) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM scope_shared_refs WHERE using_scope_id = ?1 AND object_id = ?2",
        params![using_scope_id.as_bytes(), object_id.as_bytes()],
    )?;
    Ok(())
}

/// Gỡ mọi tham chiếu Dùng chung trỏ tới đối tượng vừa chuyển sang `purged_stub`.
/// Trả về các cặp `(using_scope_id, object_kind)` đã gỡ để đồng bộ việc Cần xử lý.
pub(in crate::foundation) fn remove_shared_refs_for_object(
    tx: &Transaction<'_>,
    object_id: Uuid,
) -> Result<Vec<(Uuid, String)>, AppError> {
    // Đọc trực tiếp từ scope_shared_refs để không bỏ sót dòng giữ chỗ có owner_scope_id trống.
    let pairs = {
        let mut stmt = tx.prepare(
            "SELECT using_scope_id, object_kind
             FROM scope_shared_refs
             WHERE object_id = ?1
             ORDER BY using_scope_id",
        )?;
        stmt.query_map([object_id.as_bytes()], |row| {
            Ok((Uuid::from_bytes(row.get(0)?), row.get(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
    };
    tx.execute(
        "DELETE FROM scope_shared_refs WHERE object_id = ?1",
        [object_id.as_bytes()],
    )?;
    Ok(pairs)
}

/// Liệt kê bản gốc Dùng chung trong một Truyện và tình trạng hiện tại của chúng.
/// Giữ bản gốc đã Lưu trữ trong kết quả. Lỗi SQLite đi qua `AppError`.
pub fn list_shared_refs(
    tx: &Transaction<'_>,
    using_scope_id: Uuid,
) -> Result<Vec<SharedRef>, AppError> {
    list_refs(tx, "ref.using_scope_id", using_scope_id)
}

/// Liệt kê các Truyện dùng bản gốc cùng tình trạng hiện tại của bản gốc.
/// Giữ bản gốc đã Lưu trữ trong kết quả. Lỗi SQLite đi qua `AppError`.
pub fn list_using_scopes(
    tx: &Transaction<'_>,
    object_id: Uuid,
) -> Result<Vec<SharedRef>, AppError> {
    list_refs(tx, "ref.object_id", object_id)
}

fn list_refs(tx: &Transaction<'_>, column: &str, id: Uuid) -> Result<Vec<SharedRef>, AppError> {
    // Hai lối liệt kê cùng kiểm phạm vi hiện hành. Tên cột chỉ lấy từ hai lối gọi ở trên.
    let mut stmt = tx.prepare(&format!(
        "SELECT ref.using_scope_id, ref.object_id, ref.object_kind,
                source.lifecycle, source.presence, ref.added_utc_ms
         FROM scope_shared_refs AS ref
         JOIN scopes AS consumer ON consumer.scope_id = ref.using_scope_id
         JOIN objects AS source ON source.object_id = ref.object_id AND source.kind = ref.object_kind
         JOIN scopes AS owner ON owner.scope_id = source.owner_scope_id
         WHERE {column} = ?1 AND consumer.scope_kind = 'story' AND owner.scope_kind = 'library'
         ORDER BY ref.using_scope_id, ref.object_id"
    ))?;
    let refs = stmt
        .query_map([id.as_bytes()], |row| {
            Ok(SharedRef {
                using_scope_id: Uuid::from_bytes(row.get(0)?),
                object_id: Uuid::from_bytes(row.get(1)?),
                object_kind: row.get(2)?,
                lifecycle: row.get(3)?,
                presence: row.get(4)?,
                added_utc_ms: row.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(refs)
}

fn invalid(field: &str, detail: &str) -> AppError {
    let mut error = AppError::new("input.invalid").with_detail(detail);
    error.fields = Some(vec![FieldError {
        field: field.into(),
        reason_key: "invalid".into(),
    }]);
    error
}
