//! Kiểu dùng chung của các lệnh Mệnh đề. Mã trùng danh mục và hợp đồng `prop.v1`.
use super::super as prop;
use crate::common::{error::AppError, id::ChapterId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

/// Tập mã qua IPC khớp một-một với kiểu của lõi. Thêm mã ở lõi mà quên ở đây thì không dịch được.
macro_rules! mirror {
    ($(#[$meta:meta])* $name:ident = $core:ident { $($(#[$doc:meta])* $code:ident,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[ts(export)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($(#[$doc])* $code,)* }
        impl From<prop::$core> for $name {
            fn from(value: prop::$core) -> Self {
                match value { $(prop::$core::$code => Self::$code,)* }
            }
        }
        impl From<$name> for prop::$core {
            fn from(value: $name) -> Self {
                match value { $($name::$code => Self::$code,)* }
            }
        }
    };
}

mirror! {
    /// Loại lượt.
    PropTurnKind = TurnKind {
        /// Chứng kiến.
        Witness,
        /// Nói.
        Say,
        /// Cãi lại.
        Rebut,
        /// Tiết lộ.
        Reveal,
        /// Giả vờ.
        Pretend,
        /// Bằng chứng.
        Evidence,
        /// Tuyên truyền.
        Propaganda,
        /// Để lộ.
        Unmask,
    }
}
mirror! {
    /// Phản ứng của người nhận.
    PropReaction = Reaction {
        /// Tin.
        Believe,
        /// Nghi.
        Doubt,
        /// Không tin.
        Disbelieve,
    }
}
mirror! {
    /// Kiểu đóng.
    PropClosingKind = ClosingKind {
        /// Sáng tỏ.
        Resolved,
        /// Sáng tỏ một phần.
        Partial,
        /// Bỏ ngỏ.
        LeftOpen,
        /// Hết liên quan.
        Irrelevant,
    }
}
mirror! {
    /// Lý do cần mở lại.
    PropReopenReason = ReopenReason {
        /// Đáp án cuối khác lúc đóng.
        FinalChanged,
        /// Chỗ đóng không còn vị trí kể.
        PlaceLost,
    }
}
mirror! {
    /// Mức so với đáp án cuối.
    PropGrade = Grade {
        /// Biết đủ.
        Full,
        /// Biết một phần.
        Partial,
        /// Tin sai.
        Wrong,
        /// Chưa biết.
        Unknown,
    }
}
mirror! {
    /// Nhóm người để lọc danh sách.
    PropStanding = Standing {
        /// Biết đủ mọi đáp án cuối.
        Correct,
        /// Biết một phần.
        Partial,
        /// Tin sai.
        Wrong,
    }
}
mirror! {
    /// Mức tin.
    PropLevel = Level {
        /// Biết.
        Know,
        /// Tin.
        Believe,
        /// Nghi.
        Doubt,
        /// Tin cứng.
        Hard,
    }
}
mirror! {
    /// Căn cứ của điều đang giữ.
    PropBasis = Basis {
        /// Chứng kiến.
        Witness,
        /// Nghe kể.
        Heard,
        /// Nghe lời nói dối.
        HeardLie,
        /// Tự nói ra.
        SelfReported,
    }
}
mirror! {
    /// Loại lời nói.
    PropStatementKind = StatementKind {
        /// Đoán đúng.
        GuessRight,
        /// Đoán sai.
        GuessWrong,
        /// Không căn cứ.
        Unfounded,
        /// Nói thật.
        Honest,
        /// Nhầm.
        Mistaken,
        /// Nói dối mà trúng.
        LuckyLie,
        /// Nói dối.
        Lie,
        /// Chưa phân loại được.
        Unclassified,
    }
}
mirror! {
    /// Chủ ý của lời có ngụ ý sai.
    PropImplied = Implied {
        /// Cố ý đánh lừa.
        Deceptive,
        /// Vô ý.
        Unintentional,
    }
}

/// Nhãn của một người.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PropVerdict {
    /// Chưa biết có câu hỏi.
    Unaware,
    /// Chưa giữ điều gì.
    Unknown,
    /// Nghi điều đúng.
    DoubtRight,
    /// Nghi điều sai.
    DoubtWrong,
    /// Nghi, chưa có đáp án cuối.
    DoubtUndetermined,
    /// Giữ một điều, chưa có đáp án cuối.
    Undetermined,
    /// Đúng nhờ căn cứ sai.
    RightForWrongReason,
    /// Chỉ biết đáp án nào không phải, hoặc mới biết một số trong nhiều đáp án cuối.
    Partial,
    /// Biết sự thật.
    Known,
    /// Tin sai cứng.
    HardWrong,
    /// Tin sai.
    Wrong,
}

impl From<prop::Verdict> for PropVerdict {
    fn from(value: prop::Verdict) -> Self {
        use prop::Verdict;
        match value {
            Verdict::Unaware => Self::Unaware,
            Verdict::Unknown => Self::Unknown,
            Verdict::Doubt(Some(true)) => Self::DoubtRight,
            Verdict::Doubt(Some(false)) => Self::DoubtWrong,
            Verdict::Doubt(None) => Self::DoubtUndetermined,
            Verdict::Undetermined => Self::Undetermined,
            Verdict::RightForWrongReason => Self::RightForWrongReason,
            Verdict::Partial => Self::Partial,
            Verdict::Known => Self::Known,
            Verdict::HardWrong => Self::HardWrong,
            Verdict::Wrong => Self::Wrong,
        }
    }
}

/// Người trong lượt: một hồ sơ, hoặc Độc giả khi `profile_id` trống.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropSubject {
    /// ID hồ sơ, trống là Độc giả.
    pub profile_id: Option<Uuid>,
}

impl From<prop::TurnSubject> for PropSubject {
    fn from(value: prop::TurnSubject) -> Self {
        Self {
            profile_id: match value {
                prop::TurnSubject::Profile(id) => Some(id),
                prop::TurnSubject::Reader => None,
            },
        }
    }
}
impl From<PropSubject> for prop::TurnSubject {
    fn from(value: PropSubject) -> Self {
        value.profile_id.map_or(Self::Reader, Self::Profile)
    }
}

/// Chỗ trong truyện: «Nền», cả Chương, hoặc một cảnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropPlace {
    /// Ở «Nền». Khi đó hai ID trống.
    pub before_story: bool,
    /// Chương. Bắt buộc khi ghi, kể cả khi có cảnh.
    pub chapter_id: Option<ChapterId>,
    /// Cảnh, trống là cả Chương. Bên đọc để trống khi Timeline tắt.
    pub scene_id: Option<Uuid>,
}

impl PropPlace {
    /// Không có gì, hoặc «Nền» kèm ID, trả `input.invalid` theo `field`.
    pub(super) fn parse(self, field: &str) -> Result<prop::NarrativePlace, AppError> {
        match (self.before_story, self.chapter_id, self.scene_id) {
            (true, None, None) => Ok(prop::NarrativePlace::BeforeStory),
            (false, Some(chapter), None) => Ok(prop::NarrativePlace::Chapter(chapter)),
            (false, chapter_id, Some(scene_id)) => Ok(prop::NarrativePlace::Scene {
                chapter_id,
                scene_id,
            }),
            _ => Err(prop::invalid(field)),
        }
    }
}

/// Vai của người tham gia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum PropParticipantRole {
    /// Người hỏi.
    Asker,
    /// Người biết.
    Knower,
    /// Người được nói tới.
    Subject,
    /// Người có mặt.
    Witness,
}

impl PropParticipantRole {
    pub(super) fn code(self) -> &'static str {
        match self {
            Self::Asker => "asker",
            Self::Knower => "knower",
            Self::Subject => "subject",
            Self::Witness => "witness",
        }
    }
    fn from_code(code: &str) -> Result<Self, AppError> {
        [Self::Asker, Self::Knower, Self::Subject, Self::Witness]
            .into_iter()
            .find(|role| role.code() == code)
            .ok_or_else(|| AppError::new("db.integrity"))
    }
}

/// Một người tham gia ở một vai.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropParticipant {
    /// ID hồ sơ.
    pub profile_id: Uuid,
    /// Vai.
    pub role: PropParticipantRole,
}

/// Phiên bản hiện hành của một đáp án.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropAnswer {
    /// ID đáp án.
    pub answer_id: Uuid,
    /// Chữ.
    pub text: String,
    /// Số phiên bản.
    pub version: i64,
    /// Là đáp án cuối.
    pub is_final: bool,
    /// Hồ sơ mà đáp án lấy tên, trống khi tác giả gõ chữ.
    pub profile_id: Option<Uuid>,
}

/// Nội dung một mệnh đề.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PropProposition {
    /// ID mệnh đề.
    pub proposition_id: Uuid,
    /// Câu hỏi.
    pub question: String,
    /// Ghi chú của tác giả, rỗng là không có.
    pub note: String,
    /// Điểm bắt đầu, Chương là Chương hiện hành của cảnh.
    pub start: PropPlace,
    /// Đang đóng.
    pub closed: bool,
    /// Đáp án theo lúc ghi phiên bản hiện hành: mới tạo thì đúng thứ tự tạo, sửa chữ thì xuống cuối.
    pub answers: Vec<PropAnswer>,
    /// Người tham gia.
    pub participants: Vec<PropParticipant>,
}

impl TryFrom<prop::Proposition> for PropProposition {
    type Error = AppError;
    fn try_from(p: prop::Proposition) -> Result<Self, AppError> {
        Ok(Self {
            proposition_id: p.id,
            question: p.question,
            note: p.note,
            start: PropPlace {
                before_story: p.before_story,
                chapter_id: p.chapter,
                scene_id: p.scene,
            },
            closed: p.closed,
            answers: p
                .answers
                .into_iter()
                .map(|a| PropAnswer {
                    answer_id: a.id,
                    text: a.text,
                    version: a.version,
                    is_final: a.is_final,
                    profile_id: a.profile,
                })
                .collect(),
            participants: p
                .participants
                .into_iter()
                .map(|(profile_id, role)| {
                    Ok(PropParticipant {
                        profile_id,
                        role: PropParticipantRole::from_code(&role)?,
                    })
                })
                .collect::<Result<_, AppError>>()?,
        })
    }
}
