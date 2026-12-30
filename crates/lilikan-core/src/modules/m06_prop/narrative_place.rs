//! Chỗ của mệnh đề và của lượt trong truyện (P-K03).
use super::*;

/// Ba chỗ mà điểm bắt đầu và lượt đứng được. Nền là một dạng riêng, không suy từ Chương trống,
/// để bên gọi quên gửi Chương bị từ chối thay vì lặng lẽ thành Nền.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NarrativePlace {
    /// «Nền», đứng trước mọi Chương kể cả Chương thêm lên đầu sau này.
    BeforeStory,
    /// Cả Chương.
    Chapter(ChapterId),
    Scene {
        /// Bắt buộc khi ghi. Chỉ trống ở hàng cũ chỉ lưu cảnh.
        chapter_id: Option<ChapterId>,
        scene_id: Uuid,
    },
}

impl NarrativePlace {
    pub(super) fn chapter(self) -> Option<ChapterId> {
        match self {
            Self::BeforeStory => None,
            Self::Chapter(id) => Some(id),
            Self::Scene { chapter_id, .. } => chapter_id,
        }
    }

    pub(super) fn scene(self) -> Option<Uuid> {
        match self {
            Self::Scene { scene_id, .. } => Some(scene_id),
            _ => None,
        }
    }

    pub(super) fn is_before_story(self) -> bool {
        self == Self::BeforeStory
    }

    /// Đọc ba cột liền nhau: cờ Nền, Chương, cảnh. CHECK của bảng bảo đảm có đúng một dạng.
    pub(super) fn read(r: &rusqlite::Row<'_>, index: usize) -> Result<Self, AppError> {
        let id = |i| {
            r.get::<_, Option<[u8; 16]>>(i)
                .map(|id| id.map(Uuid::from_bytes))
        };
        let chapter = id(index + 1)?.map(ChapterId);
        match (r.get::<_, bool>(index)?, chapter, id(index + 2)?) {
            (true, None, None) => Ok(Self::BeforeStory),
            (false, Some(chapter), None) => Ok(Self::Chapter(chapter)),
            (false, chapter_id, Some(scene_id)) => Ok(Self::Scene {
                chapter_id,
                scene_id,
            }),
            _ => Err(AppError::new("db.integrity")),
        }
    }

    /// Cùng chỗ hay không. Còn cảnh thì Chương chỉ là giá trị suy ra, dời cảnh không đổi chỗ.
    pub(super) fn same(self, other: Self) -> bool {
        self == other || (self.scene().is_some() && self.scene() == other.scene())
    }
}
