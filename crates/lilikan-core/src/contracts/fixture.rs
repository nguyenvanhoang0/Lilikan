//! Bên cung cấp mẫu dùng đúng các ca JSON của Hợp đồng giao tiếp §6.

use super::{ATTRIBUTE_CODE_BATCH_SIZE, invalid_field, validate_batch, validate_id_batch};

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use super::{
    calendar::v1 as calendar, facts::v1 as facts, prop::v1 as prop, rel::v1 as rel,
    timeline::v1 as timeline, wiki::v1 as wiki,
};
use crate::common::error::AppError;

const WIKI_FIXTURES: &str = include_str!("../../../../docs/phat-trien/hop-dong/gia/wiki.v1.json");
const TIMELINE_FIXTURES: &str =
    include_str!("../../../../docs/phat-trien/hop-dong/gia/timeline.v1.json");
const CALENDAR_FIXTURES: &str =
    include_str!("../../../../docs/phat-trien/hop-dong/gia/lich.v1.json");
const FACTS_FIXTURES: &str = include_str!("../../../../docs/phat-trien/hop-dong/gia/moc.v1.json");
const PROPOSITION_FIXTURES: &str =
    include_str!("../../../../docs/phat-trien/hop-dong/gia/prop.v1.json");

// Các cận lô và giới hạn trang được bộ thử đối chiếu với TOML của từng hợp đồng.
const DEFAULT_FIND_BY_NAME_LIMIT: u32 = 20;
const DEFAULT_PROFILES_LIST_LIMIT: u32 = 50;
const MAX_PROFILES_LIST_LIMIT: u32 = 500;

#[derive(Deserialize)]
struct Cases {
    #[serde(rename = "ca")]
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    #[serde(rename = "phuong_thuc")]
    method: String,
    #[serde(rename = "tham_so")]
    parameters: Value,
    #[serde(rename = "ket_qua")]
    result: Value,
}

impl Cases {
    fn read(json: &str) -> Result<Self, FixtureJsonError> {
        Ok(serde_json::from_str(json)?)
    }

    fn find<Request, Response>(&self, method: &str, request: &Request) -> Result<Response, AppError>
    where
        Request: DeserializeOwned + PartialEq,
        Response: DeserializeOwned,
    {
        for case in self.cases.iter().filter(|case| case.method == method) {
            let parameters: Request = decode(&case.parameters)?;
            if &parameters == request {
                return Ok(decode(&case.result)?);
            }
        }

        Err(AppError::new("internal.bug")
            .with_detail(format!("No read contract fixture matches {method}")))
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Invalid read contract fixture: {0}")]
struct FixtureJsonError(#[from] serde_json::Error);

impl From<FixtureJsonError> for AppError {
    fn from(error: FixtureJsonError) -> Self {
        AppError::new("internal.bug").with_detail(error.to_string())
    }
}

fn decode<T: DeserializeOwned>(value: &Value) -> Result<T, FixtureJsonError> {
    Ok(T::deserialize(value)?)
}

/// Bản giả cho mọi hợp đồng đọc, phục vụ các bộ tham số có ca trong `gia/`.
/// Cận lô và trang sai trả `input.invalid`. Ca thiếu hoặc dữ liệu ca lỗi trả `internal.bug`.
pub struct FixtureProvider {
    wiki: Cases,
    rel: Cases,
    timeline: Cases,
    calendar: Cases,
    facts: Cases,
    propositions: Cases,
}

impl FixtureProvider {
    /// Đọc các ca JSON đóng gói sẵn, không cần tệp lúc chạy; lỗi cú pháp trả `internal.bug`.
    pub fn new() -> Result<Self, AppError> {
        Ok(Self {
            rel: Cases::read(include_str!(
                "../../../../docs/phat-trien/hop-dong/gia/rel.v1.json"
            ))?,
            wiki: Cases::read(WIKI_FIXTURES)?,
            timeline: Cases::read(TIMELINE_FIXTURES)?,
            calendar: Cases::read(CALENDAR_FIXTURES)?,
            facts: Cases::read(FACTS_FIXTURES)?,
            propositions: Cases::read(PROPOSITION_FIXTURES)?,
        })
    }
}

impl<Tx: ?Sized> rel::RelationProvider<Tx> for FixtureProvider {
    fn relations_of(
        &self,
        _: &Tx,
        req: rel::RelationsOfRequest,
    ) -> Result<Vec<rel::RelationItem>, AppError> {
        self.rel.find("relations_of", &req)
    }
    fn relation_get(
        &self,
        _: &Tx,
        req: rel::RelationGetRequest,
    ) -> Result<rel::RelationGetResult, AppError> {
        validate_id_batch("ids", req.ids.len())?;
        self.rel.find("relation_get", &req)
    }
    fn types_list(
        &self,
        _: &Tx,
        req: rel::TypesListRequest,
    ) -> Result<Vec<rel::RelationType>, AppError> {
        self.rel.find("types_list", &req)
    }
}
impl<Tx: ?Sized> wiki::WikiProvider<Tx> for FixtureProvider {
    fn profile_get(
        &self,
        _tx: &Tx,
        request: wiki::ProfileGetRequest,
    ) -> Result<wiki::ProfileGetResult, AppError> {
        validate_id_batch("ids", request.ids.len())?;
        self.wiki.find("profile_get", &request)
    }

    fn find_by_name(
        &self,
        _tx: &Tx,
        mut request: wiki::FindByNameRequest,
    ) -> Result<Vec<wiki::NameMatch>, AppError> {
        request.limit.get_or_insert(DEFAULT_FIND_BY_NAME_LIMIT);
        self.wiki.find("find_by_name", &request)
    }

    fn profiles_list(
        &self,
        _tx: &Tx,
        mut request: wiki::ProfilesListRequest,
    ) -> Result<wiki::ProfilePage, AppError> {
        let limit = *request.limit.get_or_insert(DEFAULT_PROFILES_LIST_LIMIT);
        if limit > MAX_PROFILES_LIST_LIMIT {
            return Err(invalid_field(
                "limit",
                "too_large",
                format!("limit must be at most {MAX_PROFILES_LIST_LIMIT}"),
            ));
        }
        self.wiki.find("profiles_list", &request)
    }

    fn resolve(&self, _tx: &Tx, request: wiki::ResolveRequest) -> Result<Uuid, AppError> {
        self.wiki.find("resolve", &request)
    }

    fn linked_profiles(
        &self,
        _tx: &Tx,
        request: wiki::LinkedProfilesRequest,
    ) -> Result<Vec<wiki::LinkedProfile>, AppError> {
        self.wiki.find("linked_profiles", &request)
    }

    fn idea_adoptions(
        &self,
        _tx: &Tx,
        request: wiki::IdeaAdoptionsRequest,
    ) -> Result<Vec<wiki::IdeaAdoption>, AppError> {
        validate_id_batch("idea_ids", request.idea_ids.len())?;
        self.wiki.find("idea_adoptions", &request)
    }

    fn attribute_definitions(
        &self,
        _tx: &Tx,
        request: wiki::AttributeDefinitionsRequest,
    ) -> Result<wiki::AttributeDefinitionsResult, AppError> {
        validate_batch("codes", request.codes.len(), &ATTRIBUTE_CODE_BATCH_SIZE)?;
        self.wiki.find("attribute_definitions", &request)
    }

    fn many_value_codes(
        &self,
        _tx: &Tx,
        request: wiki::ManyValueCodesRequest,
    ) -> Result<Vec<String>, AppError> {
        validate_batch("codes", request.codes.len(), &ATTRIBUTE_CODE_BATCH_SIZE)?;
        self.wiki.find("many_value_codes", &request)
    }

    fn base_values(
        &self,
        _tx: &Tx,
        request: wiki::BaseValuesRequest,
    ) -> Result<Vec<wiki::BaseValue>, AppError> {
        validate_id_batch("profile_ids", request.profile_ids.len())?;
        validate_batch("codes", request.codes.len(), &ATTRIBUTE_CODE_BATCH_SIZE)?;
        self.wiki.find("base_values", &request)
    }
}

impl<Tx: ?Sized> timeline::TimelineProvider<Tx> for FixtureProvider {
    fn narrative_units(
        &self,
        _tx: &Tx,
        request: timeline::NarrativeUnitsRequest,
    ) -> Result<Vec<timeline::NarrativeUnit>, AppError> {
        self.timeline.find("narrative_units", &request)
    }

    fn scene_get(
        &self,
        _tx: &Tx,
        request: timeline::SceneGetRequest,
    ) -> Result<timeline::SceneGetResult, AppError> {
        validate_id_batch("ids", request.ids.len())?;
        self.timeline.find("scene_get", &request)
    }

    fn presence(
        &self,
        _tx: &Tx,
        request: timeline::PresenceRequest,
    ) -> Result<Vec<timeline::Presence>, AppError> {
        self.timeline.find("presence", &request)
    }
}

impl<Tx: ?Sized> calendar::CalendarProvider<Tx> for FixtureProvider {
    fn lines(
        &self,
        _tx: &Tx,
        request: calendar::LinesRequest,
    ) -> Result<Vec<calendar::WorldLine>, AppError> {
        self.calendar.find("lines", &request)
    }

    fn scene_times(
        &self,
        _tx: &Tx,
        request: calendar::SceneTimesRequest,
    ) -> Result<Vec<calendar::SceneTime>, AppError> {
        validate_id_batch("scene_ids", request.scene_ids.len())?;
        self.calendar.find("scene_times", &request)
    }

    fn events_in_range(
        &self,
        _tx: &Tx,
        request: calendar::EventsInRangeRequest,
    ) -> Result<Vec<calendar::WorldEvent>, AppError> {
        self.calendar.find("events_in_range", &request)
    }

    fn events_get(
        &self,
        _tx: &Tx,
        request: calendar::EventsGetRequest,
    ) -> Result<calendar::EventsGetResult, AppError> {
        validate_id_batch("event_ids", request.event_ids.len())?;
        self.calendar.find("events_get", &request)
    }

    fn format(
        &self,
        _tx: &Tx,
        request: calendar::FormatRequest,
    ) -> Result<calendar::Label, AppError> {
        self.calendar.find("format", &request)
    }
}

impl<Tx: ?Sized> facts::FactsProvider<Tx> for FixtureProvider {
    fn state_at(
        &self,
        _tx: &Tx,
        request: facts::StateAtRequest,
    ) -> Result<facts::StateAt, AppError> {
        self.facts.find("state_at", &request)
    }

    fn fact_history(
        &self,
        _tx: &Tx,
        request: facts::FactHistoryRequest,
    ) -> Result<Vec<facts::FactItem>, AppError> {
        self.facts.find("fact_history", &request)
    }

    fn states_query(
        &self,
        _tx: &Tx,
        request: facts::StatesQueryRequest,
    ) -> Result<facts::StatesQueryResult, AppError> {
        self.facts.find("states_query", &request)
    }
}

impl<Tx: ?Sized> prop::PropositionProvider<Tx> for FixtureProvider {
    fn propositions_get(
        &self,
        _tx: &Tx,
        request: prop::PropositionsGetRequest,
    ) -> Result<prop::PropositionsGetResult, AppError> {
        validate_id_batch("ids", request.ids.len())?;
        self.propositions.find("propositions_get", &request)
    }

    fn propositions_query(
        &self,
        _tx: &Tx,
        request: prop::PropositionsQueryRequest,
    ) -> Result<prop::PropositionPage, AppError> {
        prop::validate_page_limit(request.limit)?;
        self.propositions.find("propositions_query", &request)
    }

    fn answers_at(
        &self,
        _tx: &Tx,
        request: prop::AnswersAtRequest,
    ) -> Result<Vec<prop::AnswerAt>, AppError> {
        self.propositions.find("answers_at", &request)
    }
}

#[cfg(test)]
mod tests;
