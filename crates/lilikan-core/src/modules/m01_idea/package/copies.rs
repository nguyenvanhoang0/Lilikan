//! ID con của ý được Sao chép. Nạp và hậu kiểm cùng dùng phép đổi này.

use rusqlite::Connection;
use uuid::Uuid;

use super::{records::IdeaRecord, storage::is_library_scope};
use crate::{common::error::AppError, foundation::n1_vault::import::ImportLoadContext};

// Suy từ ID mới của bản ghi chứa nó để lượt chạy tiếp ra cùng ID, lượt chép khác ra ID khác.
fn child(parent: Uuid, field: &str, id: Uuid) -> Uuid {
    Uuid::new_v5(&parent, format!("{field}:{id}").as_bytes())
}

/// Đổi khóa toàn kho và tham chiếu lồng của ý đã được cấp ID mới. Ý khác giữ nguyên,
/// kể cả khi đích lượt dùng của nó được chép: lượt đó vẫn thuộc nơi cũ.
pub(super) fn remap(
    db: &Connection,
    idea: &mut IdeaRecord,
    context: &ImportLoadContext,
) -> Result<(), AppError> {
    if context.copy_origin(idea.id).is_none() {
        return Ok(());
    }
    let moved = |kind: &str, id: Uuid| context.remapped_id(kind, id).unwrap_or(id);
    // Thẻ thuộc phạm vi, nên mọi ý sang cùng Truyện mới phải ra cùng một thẻ. Thư viện
    // không có bản sao: đổi ID ở đây sẽ tạo thẻ thứ hai trùng tên.
    if context.copy_origin(idea.owner_scope_id).is_some()
        && !is_library_scope(db, idea.owner_scope_id)?
    {
        for tag in &mut idea.tags {
            tag.tag_id = child(idea.owner_scope_id, "tag_id", tag.tag_id);
        }
    }
    for placement in &mut idea.placements {
        placement.context_id = moved("context", placement.context_id);
        placement.volume_id = moved("volume", placement.volume_id);
    }
    for usage in &mut idea.usages {
        usage.use_id = child(idea.id, "use_id", usage.use_id);
        usage.operation_id = child(idea.id, "operation_id", usage.operation_id);
        usage.context_id = moved("context", usage.context_id);
        usage.target_id = moved(&usage.target_kind, usage.target_id);
        usage.anchor_id = usage.anchor_id.map(|id| moved("text_anchor", id));
    }
    idea.sort();
    Ok(())
}
