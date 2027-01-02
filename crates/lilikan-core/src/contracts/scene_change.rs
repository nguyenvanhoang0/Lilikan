//! Timeline báo mô-đun khác khi cảnh đổi chỗ trong mạch kể, trong cùng giao dịch ghi.
use crate::{
    common::{
        UtcMs,
        error::AppError,
        id::{ChapterId, ContextId},
    },
    contracts::timeline::v1::NarrativeUnit,
};
use rusqlite::Transaction;
use std::{
    any::Any,
    collections::{HashMap, HashSet},
};
use uuid::Uuid;

/// Một thao tác đã làm mạch kể của ngữ cảnh khác đi.
pub struct SceneChange<'a> {
    pub context_id: ContextId,
    /// Cảnh thao tác trực tiếp đụng tới, không gồm cảnh bị đẩy chỗ theo.
    pub scenes: &'a [Uuid],
    /// Trước thao tác, chỉ gồm các Chương đổi hoặc chứa cảnh trực tiếp ở một trong
    /// hai phía. Nhóm chưa có vị trí theo cùng quy tắc. Chương vắng cả hai phía
    /// không đổi. Thứ tự và chỉ số theo toàn mạch, cần đủ mạch thì đọc Timeline.
    pub before: &'a [NarrativeUnit],
    /// Sau ghi, cùng phạm vi nhóm với `before`, giữ chỉ số toàn mạch sau thao tác.
    pub after: &'a [NarrativeUnit],
    pub now: UtcMs,
}

/// Cảnh đổi Chương. Trống là chưa có vị trí hoặc không có trong mạch kể.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelocatedScene {
    pub scene_id: Uuid,
    pub from: Option<ChapterId>,
    pub to: Option<ChapterId>,
}

/// Mô-đun nghe mạch kể trước và sau khi ghi. Lỗi ở lần nào cũng quay lui toàn bộ thao tác.
/// Timeline không xét công tắc `tl.lin` trước khi báo, bên nhận tự quyết định bỏ qua.
pub trait SceneChangeHook {
    /// Đọc phần mô-đun cần giữ khi kho còn ở trạng thái cũ, trong cùng giao dịch. Không được ghi.
    /// `scenes` là các cảnh thao tác sắp đụng tới, trống khi chưa có ID, như lúc tạo hay tách
    /// cảnh. Thao tác không đổi mạch kể, kể cả lần gửi lại, thì thứ trả về bị bỏ.
    fn before(
        &self,
        _tx: &Transaction<'_>,
        _context_id: ContextId,
        _scenes: Option<&[Uuid]>,
    ) -> Result<Option<Box<dyn Any>>, AppError> {
        Ok(None)
    }
    /// Ghi phần thuộc mô-đun trong giao dịch của Timeline. Lỗi trả nguyên cho bên gọi.
    fn apply(&self, tx: &Transaction<'_>, change: &SceneChange<'_>) -> Result<(), AppError>;
    /// Timeline gọi sau khi ghi, `held` là đúng thứ [`Self::before`] trả về ở lượt này.
    fn apply_after(
        &self,
        tx: &Transaction<'_>,
        change: &SceneChange<'_>,
        _held: Option<Box<dyn Any>>,
    ) -> Result<(), AppError> {
        self.apply(tx, change)
    }
}

impl SceneChange<'_> {
    /// Các cảnh trong `scenes` đổi Chương, theo thứ tự `scenes`, bỏ ID lặp.
    /// Cảnh trống ở cả hai phía không có trong danh sách. Lưu trữ và gỡ neo đều
    /// cho `to` trống: cần phân biệt thì đọc `before`, `after`.
    pub fn relocated(&self) -> Vec<RelocatedScene> {
        let [before, after] = [self.before, self.after].map(|units| {
            units
                .iter()
                .filter_map(|unit| Some((unit.scene_id?, unit.chapter_id?)))
                .collect::<HashMap<_, _>>()
        });
        let mut seen = HashSet::new();
        self.scenes
            .iter()
            .filter(|&&scene_id| seen.insert(scene_id))
            .map(|&scene_id| RelocatedScene {
                scene_id,
                from: before.get(&scene_id).copied(),
                to: after.get(&scene_id).copied(),
            })
            .filter(|scene| scene.from != scene.to)
            .collect()
    }
}
