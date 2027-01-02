//! Kiểu của lượt mệnh đề và bảng trường theo loại lượt (phiếu P-M41 Bất biến 2).
use super::*;

/// Loại lượt theo `[m06.prop] turn_kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnKind {
    Witness,
    Say,
    Rebut,
    Reveal,
    Pretend,
    Evidence,
    Propaganda,
    Unmask,
}

/// Mức đòi hỏi phản ứng của người nhận.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ReactionRule {
    Required,
    Optional,
    Forbidden,
}

/// Một hàng của bảng trường. `from`, `answer` đúng thì bắt buộc, sai thì không nhận.
/// `to` luôn bắt buộc. `implication` đúng thì tùy chọn, sai thì không nhận.
pub(super) struct FieldRules {
    pub from: bool,
    pub reaction: ReactionRule,
    pub answer: bool,
    pub implication: bool,
}

impl TurnKind {
    /// Mọi loại theo thứ tự danh mục.
    pub const ALL: [Self; 8] = [
        Self::Witness,
        Self::Say,
        Self::Rebut,
        Self::Reveal,
        Self::Pretend,
        Self::Evidence,
        Self::Propaganda,
        Self::Unmask,
    ];

    /// Mã trong danh mục.
    pub fn code(self) -> &'static str {
        match self {
            Self::Witness => "witness",
            Self::Say => "say",
            Self::Rebut => "rebut",
            Self::Reveal => "reveal",
            Self::Pretend => "pretend",
            Self::Evidence => "evidence",
            Self::Propaganda => "propaganda",
            Self::Unmask => "unmask",
        }
    }

    pub(super) fn from_code(code: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
            .ok_or_else(|| AppError::new("db.integrity"))
    }

    pub(super) fn rules(self) -> FieldRules {
        use ReactionRule::*;
        let (from, reaction, answer, implication) = match self {
            Self::Say | Self::Rebut => (true, Required, true, true),
            Self::Reveal => (true, Required, true, false),
            Self::Propaganda => (true, Optional, true, true),
            Self::Pretend => (true, Forbidden, true, false),
            Self::Unmask => (false, Forbidden, true, true),
            // Hai loại này luôn theo sự thật của mệnh đề, 8C-3 tính, nên không giữ đáp án.
            Self::Evidence => (false, Forbidden, false, true),
            Self::Witness => (false, Forbidden, false, false),
        };
        FieldRules {
            from,
            reaction,
            answer,
            implication,
        }
    }
}

/// Phản ứng của người nhận theo `[m06.prop] reaction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reaction {
    Believe,
    Doubt,
    Disbelieve,
}

impl Reaction {
    /// Mọi phản ứng theo thứ tự danh mục.
    pub const ALL: [Self; 3] = [Self::Believe, Self::Doubt, Self::Disbelieve];

    /// Mã trong danh mục.
    pub fn code(self) -> &'static str {
        match self {
            Self::Believe => "believe",
            Self::Doubt => "doubt",
            Self::Disbelieve => "disbelieve",
        }
    }

    pub(super) fn from_code(code: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|reaction| reaction.code() == code)
            .ok_or_else(|| AppError::new("db.integrity"))
    }
}

/// Người trong lượt. Độc giả không có hồ sơ (A8 §3–4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TurnSubject {
    Profile(Uuid),
    Reader,
}

/// Người nhận kèm phản ứng khi loại lượt có ghi phản ứng.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Recipient {
    pub subject: TurnSubject,
    pub reaction: Option<Reaction>,
}

/// Đáp án mà lượt nói ra. `negated` là «Không phải X».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpokenAnswer {
    pub answer_id: Uuid,
    pub negated: bool,
}

/// Mệnh đề khác và đáp án của nó mà người nghe sẽ hiểu ra (R16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Implication {
    pub proposition_id: Uuid,
    pub answer_id: Uuid,
}

/// Bộ trường tác giả gửi khi tạo và khi sửa lượt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnContent {
    pub kind: TurnKind,
    /// Chỗ ở cảnh luôn kèm Chương.
    pub place: NarrativePlace,
    /// Trống khi tạo thì đứng cuối mệnh đề. Trống khi sửa thì giữ số cũ, đổi chỗ thì đứng cuối
    /// chỗ mới.
    pub sort: Option<i64>,
    pub from: Vec<TurnSubject>,
    pub to: Vec<Recipient>,
    pub answer: Option<SpokenAnswer>,
    pub implication: Option<Implication>,
    /// Các đáp án đã thấy, chỉ ở Chứng kiến và Bằng chứng. Trống là thấy đủ mọi đáp án cuối.
    pub seen: Vec<Uuid>,
    /// Câu đã nói, giữ đúng chữ đã gõ. Không vào bảng câu trả lời.
    pub quote: String,
}

/// Đáp án ở đúng phiên bản lượt đã ghi, không phải phiên bản mới nhất.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedAnswer {
    pub id: Uuid,
    pub version: i64,
    pub text: String,
}

/// Lượt đã lưu, gồm cả lượt đang tắt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub id: Uuid,
    pub kind: TurnKind,
    /// Trống ở lượt «Nền» và ở hàng có trước migration 0002.
    pub chapter: Option<ChapterId>,
    /// Trống khi Timeline tắt dù kho vẫn giữ cảnh.
    pub scene: Option<Uuid>,
    /// Cảnh như đã lưu, có cả khi Timeline tắt. Chỉ để gửi lại đúng chỗ, không để hiện.
    pub stored_scene: Option<Uuid>,
    /// Lượt ở «Nền». Phân biệt với lượt chỉ lưu cảnh khi Timeline tắt.
    pub before_story: bool,
    pub sort: i64,
    pub from: Vec<TurnSubject>,
    pub to: Vec<Recipient>,
    pub answer: Option<RecordedAnswer>,
    pub answer_negated: bool,
    /// ID mệnh đề được ngụ ý và đáp án của nó.
    pub implication: Option<(Uuid, RecordedAnswer)>,
    /// Các đáp án đã thấy, xếp theo ID. Trống là thấy đủ mọi đáp án cuối.
    pub seen: Vec<RecordedAnswer>,
    pub quote: String,
    pub hidden: bool,
    pub orphan: String,
    pub orphan_hidden: bool,
}

impl Turn {
    /// Chỗ đang lưu theo ba cột của lượt, không phụ thuộc Timeline. Trống là dữ liệu sai.
    pub(super) fn place(&self) -> Option<NarrativePlace> {
        match (self.before_story, self.chapter, self.stored_scene) {
            (true, _, _) => Some(NarrativePlace::BeforeStory),
            (false, chapter_id, Some(scene_id)) => Some(NarrativePlace::Scene {
                chapter_id,
                scene_id,
            }),
            (false, Some(chapter), None) => Some(NarrativePlace::Chapter(chapter)),
            (false, None, None) => None,
        }
    }

    /// Đang đứng đúng chỗ này. Còn cảnh thì chỉ so cảnh, như [`NarrativePlace::same`].
    pub(super) fn stands_at(&self, place: NarrativePlace) -> bool {
        self.scene == place.scene() && (self.scene.is_some() || self.chapter == place.chapter())
    }
}
