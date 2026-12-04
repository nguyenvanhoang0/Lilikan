//! Bên cung cấp mẫu dùng đúng các ca JSON của Hợp đồng giao tiếp §6.

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use uuid::Uuid;

use super::{calendar::v1 as calendar, timeline::v1 as timeline, wiki::v1 as wiki};
use crate::common::error::AppError;

const WIKI_FIXTURES: &str = include_str!("../../../../docs/phat-trien/hop-dong/gia/wiki.v1.json");
const TIMELINE_FIXTURES: &str =
    include_str!("../../../../docs/phat-trien/hop-dong/gia/timeline.v1.json");
const CALENDAR_FIXTURES: &str =
    include_str!("../../../../docs/phat-trien/hop-dong/gia/lich.v1.json");

// Giới hạn mặc định do wiki.v1.toml quy định.
const DEFAULT_FIND_BY_NAME_LIMIT: u32 = 20;
const DEFAULT_PROFILES_LIST_LIMIT: u32 = 50;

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
    fn find<Request, Response>(&self, method: &str, request: &Request) -> Result<Response, AppError>
    where
        Request: DeserializeOwned + PartialEq,
        Response: DeserializeOwned,
    {
        for case in self.cases.iter().filter(|case| case.method == method) {
            let parameters = Request::deserialize(&case.parameters).map_err(fixture_error)?;
            if &parameters == request {
                return Response::deserialize(&case.result).map_err(fixture_error);
            }
        }

        Err(AppError::new("internal.bug")
            .with_detail(format!("No read contract fixture matches {method}")))
    }
}

fn fixture_error(error: serde_json::Error) -> AppError {
    AppError::new("internal.bug").with_detail(format!("Invalid read contract fixture: {error}"))
}

/// Bản giả cho Wiki, Timeline và Lịch. Chỉ phục vụ các bộ tham số có ca trong `gia/`;
/// nếu thiếu ca hoặc dữ liệu ca không đọc được, trả `internal.bug`.
pub struct FixtureProvider {
    wiki: Cases,
    timeline: Cases,
    calendar: Cases,
}

impl FixtureProvider {
    /// Đọc các ca JSON đóng gói sẵn, không cần tệp lúc chạy; lỗi cú pháp trả `internal.bug`.
    pub fn new() -> Result<Self, AppError> {
        Ok(Self {
            wiki: serde_json::from_str(WIKI_FIXTURES).map_err(fixture_error)?,
            timeline: serde_json::from_str(TIMELINE_FIXTURES).map_err(fixture_error)?,
            calendar: serde_json::from_str(CALENDAR_FIXTURES).map_err(fixture_error)?,
        })
    }
}

impl<Tx: ?Sized> wiki::WikiProvider<Tx> for FixtureProvider {
    fn profile_get(
        &self,
        _tx: &Tx,
        request: wiki::ProfileGetRequest,
    ) -> Result<wiki::ProfileGetResult, AppError> {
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
        request.limit.get_or_insert(DEFAULT_PROFILES_LIST_LIMIT);
        self.wiki.find("profiles_list", &request)
    }

    fn resolve(&self, _tx: &Tx, request: wiki::ResolveRequest) -> Result<Uuid, AppError> {
        self.wiki.find("resolve", &request)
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
        self.calendar.find("scene_times", &request)
    }

    fn events_in_range(
        &self,
        _tx: &Tx,
        request: calendar::EventsInRangeRequest,
    ) -> Result<Vec<calendar::WorldEvent>, AppError> {
        self.calendar.find("events_in_range", &request)
    }

    fn format(
        &self,
        _tx: &Tx,
        request: calendar::FormatRequest,
    ) -> Result<calendar::Label, AppError> {
        self.calendar.find("format", &request)
    }
}

#[cfg(test)]
mod tests;
