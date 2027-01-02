//! M4 · báo điểm nối khi thao tác trên cảnh làm mạch kể khác đi.
use super::{AppError, ContextId, parts::atomic, reader::narrative_rows};
use crate::{
    common::{UtcMs, id::ChapterId},
    contracts::{
        scene_change::{SceneChange, SceneChangeHook},
        timeline::v1::{NarrativeUnit, NarrativeUnitsRequest},
    },
};
use rusqlite::Transaction;
use uuid::Uuid;

/// Gọi `before` của mỗi điểm nối với `known`, các cảnh biết trước khi ghi, rồi chạy `body`, rồi báo mỗi điểm nối đúng một lần nếu mạch kể của
/// ngữ cảnh đổi. `body` tự nhận ra lần gửi lại, nên lần đó vẫn gọi `before` rồi bỏ thứ đã giữ.
/// `scenes` trả các cảnh `body` trực tiếp đụng tới, chỉ được gọi khi cần báo và
/// đọc được kho sau ghi: sau `parts::split`, cảnh mới lấy từ khóa phần trả về;
/// với `parts::remove`, bên gọi giữ sẵn ID cảnh trước khi xóa.
///
/// Mọi lỗi được trả nguyên và quay lui cả `body` lẫn phần các điểm nối đã ghi.
/// Không có điểm nối thì chỉ chạy `body`, không đọc mạch kể.
pub fn with_scene_hooks<T>(
    tx: &Transaction<'_>,
    context_id: ContextId,
    now: UtcMs,
    hooks: &[&dyn SceneChangeHook],
    known: Option<&[Uuid]>,
    body: impl FnOnce(&Transaction<'_>) -> Result<T, AppError>,
    scenes: impl FnOnce(&Transaction<'_>, &T) -> Result<Vec<Uuid>, AppError>,
) -> Result<T, AppError> {
    if hooks.is_empty() {
        return body(tx);
    }
    // Đọc thẳng mạch kể, không qua phép kiểm `tl.lin`: bên nhận tự xét công tắc.
    let read = || {
        narrative_rows(
            tx,
            NarrativeUnitsRequest {
                context_id,
                from_chapter_id: None,
                to_chapter_id: None,
            },
        )
    };
    atomic(tx, || {
        let held = hooks
            .iter()
            .map(|hook| hook.before(tx, context_id, known))
            .collect::<Result<Vec<_>, _>>()?;
        let old = read()?;
        let value = body(tx)?;
        let new = read()?;
        let mut groups = old.changed(&new);
        if groups.is_empty() {
            return Ok(value);
        }
        // Thân không sửa bản văn nên cả hai ảnh và phần bổ sung dùng chung thứ tự đoạn.
        let mut orders = Default::default();
        let mut project = |selected: &_| {
            Ok::<_, AppError>((
                old.units(tx, context_id, Some(selected), &mut orders)?,
                new.units(tx, context_id, Some(selected), &mut orders)?,
            ))
        };
        let (mut before, mut after) = project(&groups)?;
        if places(&before).eq(places(&after)) {
            return Ok(value);
        }
        let scenes = scenes(tx, &value)?;
        let count = groups.len();
        old.include_scenes(&scenes, &mut groups);
        new.include_scenes(&scenes, &mut groups);
        if groups.len() != count {
            (before, after) = project(&groups)?;
        }
        let change = SceneChange {
            context_id,
            scenes: &scenes,
            before: &before,
            after: &after,
            now,
        };
        for (hook, held) in hooks.iter().zip(held) {
            hook.apply_after(tx, &change, held)?;
        }
        Ok(value)
    })
}

/// Bỏ `index`: chỉ số đổi theo khi có đơn vị thêm hoặc bớt ở phía trước.
fn places(units: &[NarrativeUnit]) -> impl Iterator<Item = (Option<ChapterId>, Option<Uuid>)> + '_ {
    units.iter().map(|unit| (unit.chapter_id, unit.scene_id))
}
