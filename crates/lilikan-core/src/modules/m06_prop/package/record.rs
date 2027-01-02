//! Bản ghi `prop_proposition` v1: một mệnh đề tự đủ, kèm phép đổi ID con khi Sao chép.
use super::*;
use crate::foundation::n1_vault::import::ImportLoadContext;
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) const KIND: &str = "prop_proposition";
const VERSION: u32 = 1;

pub(super) fn unreadable(detail: impl Into<String>) -> AppError {
    AppError::new("io.unreadable").with_detail(detail)
}

fn bad(field: &str) -> AppError {
    unreadable(format!("Invalid proposition field: {field}"))
}

/// Trường trống được vẫn phải có mặt, để gói thiếu trường không bị đọc thành «trống».
fn nullable<'de, D: Deserializer<'de>, T: DeserializeOwned>(d: D) -> Result<Option<T>, D::Error> {
    Option::<T>::deserialize(d)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum External {
    OutsidePackage,
    PurgedStub,
}

/// Cờ «Nền» chỉ ghi khi bật: gói không có Nền giữ nguyên dạng cũ, app cũ vẫn đọc được.
fn is_off(value: &bool) -> bool {
    !value
}

/// Cảnh hoặc hồ sơ. Đầu ngoài gói dùng tên trường khác vì N1 kiểm chặt mọi lá được khai.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub(super) enum Endpoint {
    Inside {
        id: Uuid,
    },
    Outside {
        outside_id: Uuid,
        external: External,
    },
}

impl Endpoint {
    pub fn id(self) -> Uuid {
        match self {
            Self::Inside { id } => id,
            Self::Outside { outside_id, .. } => outside_id,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AnswerRow {
    pub answer_id: Uuid,
    pub answer_version: i64,
    pub answer_text: String,
    #[serde(deserialize_with = "nullable")]
    pub group_key: Option<String>,
    pub is_final: bool,
    pub created_utc_ms: i64,
    #[serde(deserialize_with = "nullable")]
    pub profile: Option<Endpoint>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ParticipantRow {
    pub profile: Endpoint,
    pub role_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PinRow {
    pub profile: Endpoint,
    pub sort: i64,
}

/// `profile` trống khi và chỉ khi là Độc giả.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PersonRow {
    #[serde(deserialize_with = "nullable")]
    pub profile: Option<Endpoint>,
    pub is_reader: bool,
    pub role_code: String,
    #[serde(deserialize_with = "nullable")]
    pub reaction_code: Option<String>,
}

/// Một đáp án đã thấy ở lượt Chứng kiến, Bằng chứng.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SeenRow {
    pub answer_id: Uuid,
    pub answer_version: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TurnRow {
    pub turn_id: Uuid,
    #[serde(deserialize_with = "nullable")]
    pub chapter_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    pub scene: Option<Endpoint>,
    #[serde(default, skip_serializing_if = "is_off")]
    pub before_story: bool,
    pub sort: i64,
    #[serde(deserialize_with = "nullable")]
    pub implication: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub leans_answer_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    pub leans_version: Option<i64>,
    pub hidden: bool,
    pub orphan_code: String,
    pub orphan_hidden: bool,
    pub turn_kind: String,
    pub answer_negated: bool,
    #[serde(deserialize_with = "nullable")]
    pub implied_proposition_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    pub implied_answer_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    pub implied_answer_version: Option<i64>,
    /// Chỉ ghi khi có chữ, như ghi chú của mệnh đề. Thiếu trường là không có câu.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quote: String,
    /// Chỉ ghi khi tác giả chọn riêng, như `quote`. Thiếu trường là thấy đủ mọi đáp án cuối.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seen_answers: Vec<SeenRow>,
    pub people: Vec<PersonRow>,
}

impl TurnRow {
    /// Đáp án mà lượt ngụ ý. Bản ghi đã kiểm nên ba trường cùng có hoặc cùng trống.
    pub fn implied(&self) -> Option<(Uuid, Uuid, i64)> {
        Some((
            self.implied_proposition_id?,
            self.implied_answer_id?,
            self.implied_answer_version?,
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ClosingRow {
    #[serde(deserialize_with = "nullable")]
    pub chapter_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    pub scene: Option<Endpoint>,
    pub kind_code: String,
    pub final_answers: BTreeSet<Uuid>,
    pub closed_utc_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    pub kind: String,
    pub codec_version: u32,
    pub id: Uuid,
    pub owner_scope_id: Uuid,
    pub context_id: Uuid,
    /// Chỉ để biết có mở việc Cần xử lý không: lúc nhập, N1 ghi lượt Lưu trữ sau codec.
    pub archived: bool,
    pub question: String,
    /// Chỉ ghi khi có chữ, cùng lý do với cờ «Nền». Thiếu trường là không có ghi chú.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(deserialize_with = "nullable")]
    pub start_chapter_id: Option<Uuid>,
    #[serde(deserialize_with = "nullable")]
    pub start_scene: Option<Endpoint>,
    #[serde(default, skip_serializing_if = "is_off")]
    pub start_before_story: bool,
    pub status: String,
    #[serde(deserialize_with = "nullable")]
    pub closed_reason: Option<String>,
    pub created_utc_ms: i64,
    pub answers: Vec<AnswerRow>,
    pub participants: Vec<ParticipantRow>,
    pub pins: Vec<PinRow>,
    /// Theo thứ tự tạo, vì `automatic_sort` suy số từ thứ tự này.
    pub turns: Vec<TurnRow>,
    #[serde(deserialize_with = "nullable")]
    pub closing: Option<ClosingRow>,
}

pub(super) const REFERENCES: &[(&str, &str)] = &[
    ("owner_scope_id", "scope"),
    ("context_id", "context"),
    ("start_chapter_id", "chapter"),
    ("start_scene.id", "tl_scene"),
    ("answers[].profile.id", "wiki_profile"),
    ("participants[].profile.id", "wiki_profile"),
    ("pins[].profile.id", "wiki_profile"),
    ("turns[].chapter_id", "chapter"),
    ("turns[].scene.id", "tl_scene"),
    ("turns[].implied_proposition_id", KIND),
    ("turns[].people[].profile.id", "wiki_profile"),
    ("closing.chapter_id", "chapter"),
    ("closing.scene.id", "tl_scene"),
];

/// ID lượt là khóa toàn kho nên bản sao phải có ID riêng, suy lại được ở lượt hậu kiểm.
pub(in crate::modules::m06_prop) fn copied_turn(proposition: Uuid, turn: Uuid) -> Uuid {
    Uuid::new_v5(&proposition, format!("turn_id:{turn}").as_bytes())
}

impl Record {
    pub fn new(id: Uuid, scope: Uuid, context: Uuid) -> Self {
        Self {
            kind: KIND.to_owned(),
            codec_version: VERSION,
            id,
            owner_scope_id: scope,
            context_id: context,
            archived: false,
            question: String::new(),
            note: String::new(),
            start_chapter_id: None,
            start_scene: None,
            start_before_story: false,
            status: String::new(),
            closed_reason: None,
            created_utc_ms: 0,
            answers: vec![],
            participants: vec![],
            pins: vec![],
            turns: vec![],
            closing: None,
        }
    }

    /// Đọc và kiểm hình dạng. Sai trả `io.unreadable`. Luật trùng câu hỏi không
    /// kiểm ở đây: hai máy có thể cùng tạo, nhập vẫn giữ cả hai.
    pub fn parse(value: &Value) -> Result<Self, AppError> {
        let record = Self::deserialize(value)
            .map_err(|e| unreadable(format!("Invalid proposition record: {e}")))?;
        record.check()?;
        Ok(record)
    }

    /// Bản ghi như sẽ nằm trong kho. Nạp và hậu kiểm dùng chung nên cùng một phép đổi ID.
    pub fn expected(value: &Value, context: Option<&ImportLoadContext>) -> Result<Self, AppError> {
        let mut record = Self::parse(value)?;
        if context.is_some_and(|c| c.copy_origin(record.id).is_some()) {
            for turn in &mut record.turns {
                turn.turn_id = copied_turn(record.id, turn.turn_id);
            }
        }
        Ok(record)
    }

    pub fn check(&self) -> Result<(), AppError> {
        if self.kind != KIND {
            return Err(bad("kind"));
        }
        if self.codec_version != VERSION {
            return Err(bad("codec_version"));
        }
        if self.start_before_story
            != (self.start_chapter_id.is_none() && self.start_scene.is_none())
        {
            return Err(bad("start_chapter_id"));
        }
        let closed = match self.status.as_str() {
            "open" => false,
            "closed" => true,
            _ => return Err(bad("status")),
        };
        if !matches!(
            self.closed_reason.as_deref(),
            None | Some("author" | "endpoint")
        ) {
            return Err(bad("closed_reason"));
        }
        let mut answers = BTreeSet::new();
        for a in &self.answers {
            if a.answer_version < 1 || !answers.insert((a.answer_id, a.answer_version)) {
                return Err(bad("answers"));
            }
        }
        let mut roles = BTreeSet::new();
        for p in &self.participants {
            if check_role(&p.role_code).is_err() || !roles.insert((p.profile.id(), &p.role_code)) {
                return Err(bad("participants"));
            }
        }
        let mut pinned = BTreeSet::new();
        if !self.pins.iter().all(|p| pinned.insert(p.profile.id())) {
            return Err(bad("pins"));
        }
        let mut turns = BTreeSet::new();
        for t in &self.turns {
            if !turns.insert(t.turn_id) {
                return Err(bad("turn_id"));
            }
            self.check_turn(t, &answers)?;
        }
        if let Some(c) = &self.closing {
            if !closed {
                return Err(bad("closing"));
            }
            if c.chapter_id.is_none() && c.scene.is_none() {
                return Err(bad("closing.chapter_id"));
            }
            ClosingKind::from_code(&c.kind_code).map_err(|_| bad("closing.kind_code"))?;
        }
        Ok(())
    }

    fn check_turn(&self, t: &TurnRow, answers: &BTreeSet<(Uuid, i64)>) -> Result<(), AppError> {
        if t.before_story != (t.chapter_id.is_none() && t.scene.is_none()) {
            return Err(bad("turns[].chapter_id"));
        }
        // Kho không bao giờ có lượt Nền đứng trước điểm bắt đầu.
        if t.before_story && !self.start_before_story {
            return Err(bad("turns[].before_story"));
        }
        let kind = TurnKind::from_code(&t.turn_kind).map_err(|_| bad("turns[].turn_kind"))?;
        let mut seen = BTreeSet::new();
        if !t.seen_answers.is_empty() && kind.rules().answer
            || !t.seen_answers.iter().all(|a| {
                seen.insert(a.answer_id) && answers.contains(&(a.answer_id, a.answer_version))
            })
        {
            return Err(bad("turns[].seen_answers"));
        }
        if !ORPHAN_CODES.contains(&t.orphan_code.as_str())
            || (t.before_story && t.orphan_code != "none")
        {
            return Err(bad("turns[].orphan_code"));
        }
        let leans = match (t.leans_answer_id, t.leans_version) {
            (None, None) => false,
            (Some(id), Some(version)) if answers.contains(&(id, version)) => true,
            _ => return Err(bad("turns[].leans_answer_id")),
        };
        if t.answer_negated && !leans {
            return Err(bad("turns[].answer_negated"));
        }
        let given = [
            t.implied_proposition_id.is_some(),
            t.implied_answer_id.is_some(),
            t.implied_answer_version.is_some(),
        ];
        // Đáp án của mệnh đề khác chỉ kiểm được khi có cả lô, ở `storage::write`.
        if given.iter().any(|g| *g != given[0])
            || t.implied()
                .is_some_and(|(p, a, v)| p == self.id && !answers.contains(&(a, v)))
        {
            return Err(bad("turns[].implied_answer_id"));
        }
        let mut people = BTreeSet::new();
        for p in &t.people {
            if p.is_reader != p.profile.is_none()
                || !matches!(p.role_code.as_str(), "from" | "to")
                || !people.insert((p.profile.map(Endpoint::id), &p.role_code))
            {
                return Err(bad("turns[].people"));
            }
            if let Some(code) = &p.reaction_code {
                Reaction::from_code(code).map_err(|_| bad("turns[].people[].reaction_code"))?;
            }
        }
        Ok(())
    }

    /// Mọi đầu mút là cảnh, rồi mọi đầu mút là hồ sơ.
    pub fn endpoints(&mut self) -> (Vec<&mut Endpoint>, Vec<&mut Endpoint>) {
        let mut scenes: Vec<&mut Endpoint> = self.start_scene.iter_mut().collect();
        scenes.extend(self.closing.iter_mut().filter_map(|c| c.scene.as_mut()));
        let mut profiles: Vec<&mut Endpoint> = self
            .answers
            .iter_mut()
            .filter_map(|a| a.profile.as_mut())
            .collect();
        profiles.extend(self.participants.iter_mut().map(|p| &mut p.profile));
        profiles.extend(self.pins.iter_mut().map(|p| &mut p.profile));
        for turn in &mut self.turns {
            scenes.extend(turn.scene.as_mut());
            profiles.extend(turn.people.iter_mut().filter_map(|p| p.profile.as_mut()));
        }
        (scenes, profiles)
    }

    /// Dạng để so: bỏ trạng thái đầu mút và cờ Lưu trữ (N1 so vòng đời), xếp mảng không có thứ tự.
    pub fn comparable(mut self) -> Self {
        let (scenes, profiles) = self.endpoints();
        for end in scenes.into_iter().chain(profiles) {
            *end = Endpoint::Inside { id: end.id() };
        }
        self.archived = false;
        self.answers
            .sort_by_key(|a| (a.answer_id, a.answer_version));
        self.participants.sort();
        self.pins.sort();
        for turn in &mut self.turns {
            turn.people.sort();
            turn.seen_answers.sort();
        }
        self
    }
}
