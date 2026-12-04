//! Nghiệm thu đầu ra của ba hợp đồng đọc trên các ca JSON đã công bố.

use serde::Serialize;

use super::*;
use calendar::CalendarProvider;
use timeline::TimelineProvider;
use wiki::WikiProvider;

impl Case {
    fn request<T: DeserializeOwned>(&self) -> T {
        T::deserialize(&self.parameters).unwrap()
    }

    fn check_result(&self, result: Result<impl Serialize, AppError>) {
        let actual = serde_json::to_value(result.unwrap()).unwrap();
        assert!(
            same_json(&actual, &self.result),
            "{}({}): got {actual}, expected {}",
            self.method,
            self.parameters,
            self.result
        );
    }
}

// Bộ kiểm hợp đồng xác nhận JSON mẫu đạt schema; đầu ra Rust phải bằng chính JSON đó.
// Số phút `f64` có thể viết 4320.0, cùng giá trị JSON với 4320 trong bản mẫu.
fn same_json(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Array(actual), Value::Array(expected)) => {
            actual.len() == expected.len()
                && actual.iter().zip(expected).all(|(a, e)| same_json(a, e))
        }
        (Value::Object(actual), Value::Object(expected)) => {
            actual.len() == expected.len()
                && actual
                    .iter()
                    .all(|(key, a)| expected.get(key).is_some_and(|e| same_json(a, e)))
        }
        (Value::Number(actual), Value::Number(expected))
            if actual.is_f64() && !expected.is_f64() =>
        {
            actual.as_f64().is_some_and(|number| {
                number.fract() == 0.0 && format!("{number:.0}") == expected.to_string()
            })
        }
        _ => actual == expected,
    }
}

#[test]
fn wiki_results_match_every_schema_checked_fixture() {
    // Nghiệm thu P-D02: kiểu Wiki ra JSON đúng schema và bản giả trả đúng từng ca.
    let fixtures = FixtureProvider::new().unwrap();
    let provider: &dyn WikiProvider<()> = &fixtures;
    for case in &fixtures.wiki.cases {
        match case.method.as_str() {
            "profile_get" => case.check_result(provider.profile_get(&(), case.request())),
            "find_by_name" => {
                let mut request: wiki::FindByNameRequest = case.request();
                case.check_result(provider.find_by_name(&(), request.clone()));
                if request.limit == Some(DEFAULT_FIND_BY_NAME_LIMIT) {
                    request.limit = None;
                    case.check_result(provider.find_by_name(&(), request));
                }
            }
            "profiles_list" => {
                let mut request: wiki::ProfilesListRequest = case.request();
                case.check_result(provider.profiles_list(&(), request.clone()));
                if request.limit == Some(DEFAULT_PROFILES_LIST_LIMIT) {
                    request.limit = None;
                    case.check_result(provider.profiles_list(&(), request));
                }
            }
            "resolve" => case.check_result(provider.resolve(&(), case.request())),
            method => panic!("Unknown Wiki fixture method: {method}"),
        }
    }
}

#[test]
fn timeline_results_match_every_schema_checked_fixture() {
    // Nghiệm thu P-D02: kiểu Timeline ra JSON đúng schema và bản giả trả đúng từng ca.
    let fixtures = FixtureProvider::new().unwrap();
    let provider: &dyn TimelineProvider<()> = &fixtures;
    for case in &fixtures.timeline.cases {
        match case.method.as_str() {
            "narrative_units" => case.check_result(provider.narrative_units(&(), case.request())),
            "scene_get" => case.check_result(provider.scene_get(&(), case.request())),
            "presence" => case.check_result(provider.presence(&(), case.request())),
            method => panic!("Unknown Timeline fixture method: {method}"),
        }
    }
}

#[test]
fn calendar_results_match_every_schema_checked_fixture() {
    // Nghiệm thu P-D02: kiểu Lịch ra JSON đúng schema và bản giả trả đúng từng ca.
    let fixtures = FixtureProvider::new().unwrap();
    let provider: &dyn CalendarProvider<()> = &fixtures;
    for case in &fixtures.calendar.cases {
        match case.method.as_str() {
            "lines" => case.check_result(provider.lines(&(), case.request())),
            "scene_times" => case.check_result(provider.scene_times(&(), case.request())),
            "events_in_range" => case.check_result(provider.events_in_range(&(), case.request())),
            "format" => case.check_result(provider.format(&(), case.request())),
            method => panic!("Unknown Calendar fixture method: {method}"),
        }
    }
}

#[test]
fn rejects_parameters_without_a_fixture() {
    // Nghiệm thu P-D02: cùng tên phương thức nhưng khác tham số không khớp ca.
    let fixtures = FixtureProvider::new().unwrap();
    let result = fixtures.resolve(&(), wiki::ResolveRequest { id: Uuid::nil() });
    assert_eq!(result.unwrap_err().code, "internal.bug");
}

#[test]
fn calendar_label_omits_absent_parts() {
    // Nghiệm thu P-D02: schema cho phép bỏ parts và yêu cầu kiểu đối tượng nếu có.
    let label = calendar::Label {
        text: String::new(),
        parts: None,
    };
    assert_eq!(
        serde_json::to_value(label).unwrap(),
        serde_json::json!({"text": ""})
    );
}
