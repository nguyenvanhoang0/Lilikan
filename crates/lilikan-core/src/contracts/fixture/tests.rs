//! Nghiệm thu đầu ra của ba hợp đồng đọc trên các ca JSON đã công bố.

use serde::Serialize;
use serde_json::json;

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
fn read_limits_match_the_contract_definitions() {
    // Nghiệm thu P-D02: bắt lệch nếu cận hoặc mặc định đổi trong TOML.
    let wiki = include_str!("../../../../../docs/phat-trien/hop-dong/doc/wiki.v1.toml");
    let timeline = include_str!("../../../../../docs/phat-trien/hop-dong/doc/timeline.v1.toml");
    let calendar = include_str!("../../../../../docs/phat-trien/hop-dong/doc/lich.v1.toml");
    let batch_type = format!("Id[] ({}–{})", ID_BATCH_SIZE.start(), ID_BATCH_SIZE.end());
    for (contract, method, field) in [
        (wiki, "profile_get", "ids"),
        (timeline, "scene_get", "ids"),
        (calendar, "scene_times", "scene_ids"),
    ] {
        assert_parameter_type(contract, method, field, &batch_type);
    }
    assert_parameter_type(
        wiki,
        "find_by_name",
        "limit",
        &format!("int (mặc định {DEFAULT_FIND_BY_NAME_LIMIT})"),
    );
    assert_parameter_type(
        wiki,
        "profiles_list",
        "limit",
        &format!("int (mặc định {DEFAULT_PROFILES_LIST_LIMIT}, tối đa {MAX_PROFILES_LIST_LIMIT})"),
    );
}

fn assert_parameter_type(contract: &str, method: &str, field: &str, expected: &str) {
    let heading = format!("[phuong_thuc.{method}]");
    let parameters = contract
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key.trim() == "tham_so").then_some(value)
        })
        .expect("method must declare parameters");
    // `tham_so` là bảng nội tuyến với mô tả từng tham số trong chuỗi.
    let quoted_parts: Vec<_> = parameters.split('"').collect();
    let (pairs, _) = quoted_parts.as_chunks::<2>();
    let actual = pairs.iter().find_map(|[prefix, value]| {
        let (key, _) = prefix.rsplit(['{', ',']).next()?.split_once('=')?;
        (key.trim() == field).then_some(*value)
    });
    assert_eq!(actual, Some(expected), "{method}.{field}");
}

#[test]
fn checks_three_id_batch_boundaries_before_looking_up_fixtures() {
    // Nghiệm thu P-D02: lô 0 hoặc 501 ID sai, lô 1 hoặc 500 ID được tra mẫu.
    let fixtures = FixtureProvider::new().unwrap();
    let context_id = crate::common::id::ContextId(Uuid::nil());
    for (count, expected_code) in [
        (0, "input.invalid"),
        (1, "internal.bug"),
        (500, "internal.bug"),
        (501, "input.invalid"),
    ] {
        let ids = vec![Uuid::nil(); count];
        let wiki = fixtures.profile_get(&(), wiki::ProfileGetRequest { ids: ids.clone() });
        let timeline = fixtures.scene_get(
            &(),
            timeline::SceneGetRequest {
                context_id,
                ids: ids.clone(),
            },
        );
        let calendar = fixtures.scene_times(
            &(),
            calendar::SceneTimesRequest {
                context_id,
                scene_ids: ids,
            },
        );
        for (field, error) in [
            ("ids", wiki.unwrap_err()),
            ("ids", timeline.unwrap_err()),
            ("scene_ids", calendar.unwrap_err()),
        ] {
            assert_eq!(error.code, expected_code, "{field}: {count} IDs");
            if expected_code == "input.invalid" {
                assert_eq!(error.fields.unwrap()[0].field, field);
            }
        }
    }
}

#[test]
fn checks_the_profile_page_limit_before_looking_up_fixtures() {
    // Nghiệm thu P-D02: giới hạn 501 sai, giá trị tối đa 500 được tra mẫu.
    let fixtures = FixtureProvider::new().unwrap();
    for (limit, expected_code) in [
        (0, "internal.bug"),
        (1, "internal.bug"),
        (500, "internal.bug"),
        (501, "input.invalid"),
    ] {
        let request = wiki::ProfilesListRequest {
            scope_id: Uuid::nil(),
            types: None,
            after: None,
            limit: Some(limit),
        };
        let error = fixtures.profiles_list(&(), request).unwrap_err();
        assert_eq!(error.code, expected_code, "page size {limit}");
        if limit == 501 {
            assert_eq!(error.fields.unwrap()[0].field, "limit");
        }
    }
}

#[test]
fn timeline_round_trips_integral_float_indices_through_the_fixture() {
    // Nghiệm thu P-D02: index 1.0 đọc được và tuần tự hóa về 1.
    let mut fixtures = FixtureProvider::new().unwrap();
    let case = fixtures
        .timeline
        .cases
        .iter_mut()
        .find(|case| case.method == "narrative_units")
        .unwrap();
    let request: timeline::NarrativeUnitsRequest = case.request();
    let expected = case.result.clone();
    case.result[0]["index"] = json!(1.0);
    let result = fixtures.narrative_units(&(), request).unwrap();
    assert_eq!(serde_json::to_value(result).unwrap(), expected);
}

#[test]
fn calendar_round_trips_integral_float_label_parts_through_the_fixture() {
    // Nghiệm thu P-D02: parts.ngay 4.0 đọc được và tuần tự hóa về 4.
    let mut fixtures = FixtureProvider::new().unwrap();
    let case = fixtures
        .calendar
        .cases
        .iter_mut()
        .find(|case| case.method == "format")
        .unwrap();
    let request: calendar::FormatRequest = case.request();
    let expected = case.result.clone();
    case.result["parts"]["ngay"] = json!(4.0);
    let result = fixtures.format(&(), request).unwrap();
    assert_eq!(serde_json::to_value(result).unwrap(), expected);
}

#[test]
fn invalid_fixture_output_keeps_its_json_diagnostic() {
    // Nghiệm thu P-D02: lỗi đọc JSON của ca mẫu vẫn dùng mã chẩn đoán nội bộ.
    let mut fixtures = FixtureProvider::new().unwrap();
    let case = fixtures
        .calendar
        .cases
        .iter_mut()
        .find(|case| case.method == "format")
        .unwrap();
    let request: calendar::FormatRequest = case.request();
    case.result["parts"]["ngay"] = json!(4.5);
    let error = fixtures.format(&(), request).unwrap_err();
    assert_eq!(error.code, "internal.bug");
    let detail = error.detail.unwrap();
    assert!(detail.starts_with("Invalid read contract fixture:"));
    assert!(detail.contains("expected an integer in the i64 range"));
}

#[test]
fn contract_integer_fields_reject_fractions_and_out_of_range_values() {
    // Nghiệm thu P-D02: chuẩn hóa biểu diễn số không làm lỏng miền của kiểu số nguyên.
    for index in [
        json!(0.0),
        json!(-1.0),
        json!(1.5),
        json!(u64::MAX as f64),
        json!("1"),
    ] {
        let unit = json!({"index": index, "kind": "chapter", "chapter_id": null});
        assert!(serde_json::from_value::<timeline::NarrativeUnit>(unit).is_err());
    }
    for part in [json!(4.5), json!(-(i64::MIN as f64)), json!("4")] {
        let label = json!({"text": "", "parts": {"day": part}});
        assert!(serde_json::from_value::<calendar::Label>(label).is_err());
    }

    let unit = json!({"index": u64::MAX, "kind": "chapter", "chapter_id": null, "scene_id": null});
    let decoded: timeline::NarrativeUnit = serde_json::from_value(unit.clone()).unwrap();
    assert_eq!(serde_json::to_value(decoded).unwrap(), unit);
    let label = json!({"text": "", "parts": {"min": i64::MIN, "max": i64::MAX, "negative": -4.0}});
    let decoded: calendar::Label = serde_json::from_value(label).unwrap();
    assert_eq!(
        serde_json::to_value(decoded).unwrap(),
        json!({"text": "", "parts": {"min": i64::MIN, "max": i64::MAX, "negative": -4}})
    );
}

#[test]
fn wiki_and_timeline_normalize_omitted_optional_fields_to_null() {
    // Nghiệm thu P-D02: trường vắng và null cùng biểu diễn một giá trị tùy chọn.
    let fixtures = FixtureProvider::new().unwrap();
    let profiles = &fixtures
        .wiki
        .cases
        .iter()
        .find(|case| case.method == "profile_get")
        .unwrap()
        .result["profiles"];
    let scenes = &fixtures
        .timeline
        .cases
        .iter()
        .find(|case| case.method == "scene_get")
        .unwrap()
        .result["scenes"];
    assert_omitted_fields_become_null::<wiki::ProfileCard>(
        profiles[0].clone(),
        &["summary", "redirected_from"],
    );
    assert_omitted_fields_become_null::<timeline::Scene>(
        scenes[0].clone(),
        &["summary", "lane_id"],
    );
    assert_omitted_fields_become_null::<timeline::NarrativeUnit>(
        json!({"index": 1, "kind": "chapter", "chapter_id": Uuid::nil(), "scene_id": null}),
        &["scene_id"],
    );
}

fn assert_omitted_fields_become_null<T: DeserializeOwned + Serialize>(
    with_nulls: Value,
    fields: &[&str],
) {
    let mut omitted = with_nulls.clone();
    let object = omitted.as_object_mut().unwrap();
    for field in fields {
        assert_eq!(object.remove(*field), Some(Value::Null));
    }
    for input in [omitted, with_nulls.clone()] {
        let decoded: T = serde_json::from_value(input).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), with_nulls);
    }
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
