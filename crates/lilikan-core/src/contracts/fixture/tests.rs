//! Nghiệm thu đầu ra của ba hợp đồng đọc trên các ca JSON đã công bố.

use serde::Serialize;
use serde_json::json;

use super::*;
use crate::contracts::{ATTRIBUTE_CODE_BATCH_SIZE, ID_BATCH_SIZE};
use calendar::CalendarProvider;
use facts::FactsProvider;
use prop::PropositionProvider;
use timeline::TimelineProvider;
use wiki::WikiProvider;

use crate::contracts::as_safe_integer;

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

// Trường `number` như phút thế giới có thể viết 4320 trong mẫu nhưng được f64
// tuần tự hóa thành 4320.0. Trường số nguyên phải giữ dạng nguyên theo MHT-01.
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
        (Value::Number(actual), Value::Number(expected)) if actual.is_f64() => {
            actual == expected
                || as_safe_integer(expected)
                    .is_some_and(|expected| actual.as_f64() == Some(expected as f64))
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
            "linked_profiles" => case.check_result(provider.linked_profiles(&(), case.request())),
            "idea_adoptions" => case.check_result(provider.idea_adoptions(&(), case.request())),
            "attribute_definitions" => {
                case.check_result(provider.attribute_definitions(&(), case.request()))
            }
            "many_value_codes" => case.check_result(provider.many_value_codes(&(), case.request())),
            "base_values" => case.check_result(provider.base_values(&(), case.request())),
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
            "unit_places" => case.check_result(provider.unit_places(&(), case.request())),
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
            "events_get" => case.check_result(provider.events_get(&(), case.request())),
            "format" => case.check_result(provider.format(&(), case.request())),
            method => panic!("Unknown Calendar fixture method: {method}"),
        }
    }
}

#[test]
fn facts_results_match_every_schema_checked_fixture() {
    // Nghiệm thu P-M59: kiểu Dữ kiện theo mốc giữ nguyên từng ca của bản giả.
    let fixtures = FixtureProvider::new().unwrap();
    let provider: &dyn FactsProvider<()> = &fixtures;
    for case in &fixtures.facts.cases {
        match case.method.as_str() {
            "state_at" => case.check_result(provider.state_at(&(), case.request())),
            "fact_history" => case.check_result(provider.fact_history(&(), case.request())),
            "states_query" => case.check_result(provider.states_query(&(), case.request())),
            method => panic!("Unknown Facts fixture method: {method}"),
        }
    }
}

#[test]
fn proposition_results_match_every_schema_checked_fixture() {
    // Nghiệm thu P-M92: kiểu Mệnh đề giữ nguyên từng ca của bản giả.
    let fixtures = FixtureProvider::new().unwrap();
    let provider: &dyn PropositionProvider<()> = &fixtures;
    for case in &fixtures.propositions.cases {
        match case.method.as_str() {
            "propositions_get" => case.check_result(provider.propositions_get(&(), case.request())),
            "propositions_query" => {
                case.check_result(provider.propositions_query(&(), case.request()))
            }
            "answers_at" => case.check_result(provider.answers_at(&(), case.request())),
            method => panic!("Unknown Proposition fixture method: {method}"),
        }
    }
}

#[test]
fn proposition_start_kind_accepts_codes_of_later_versions() {
    // Nghiệm thu P-M92: mã của phiên bản sau không làm hỏng bên đọc cũ.
    let kind: prop::StartKind = read_fixture_result(r#""after_story""#).unwrap();
    assert_eq!(kind, prop::StartKind::Other("after_story".into()));
    assert_eq!(serde_json::to_value(kind).unwrap(), "after_story");
    for (code, kind) in [
        (r#""unplaced""#, prop::StartKind::Unplaced),
        // P-K03 đã thêm.
        (r#""before_story""#, prop::StartKind::BeforeStory),
    ] {
        assert_eq!(read_fixture_result::<prop::StartKind>(code).unwrap(), kind);
    }
}

#[test]
fn proposition_limits_match_the_contract_and_guard_the_fixture() {
    // Nghiệm thu P-M92: cận lô và cỡ trang theo TOML, sai cận thì không tra mẫu.
    let contract: toml::Value = toml::from_str(include_str!(
        "../../../../../docs/phat-trien/hop-dong/doc/prop.v1.toml"
    ))
    .unwrap();
    let (ids, limit) = (ID_BATCH_SIZE, prop::PAGE_LIMIT);
    let ids = format!("Id[] ({}–{})", ids.start(), ids.end());
    let limit = format!("int ({}–{})", limit.start(), limit.end());
    assert_parameter_type(&contract, "propositions_get", "ids", &ids);
    assert_parameter_type(&contract, "propositions_query", "limit", &limit);

    let fixtures = FixtureProvider::new().unwrap();
    let context_id = crate::common::id::ContextId(Uuid::nil());
    for (count, code) in [
        (0, "input.invalid"),
        (1, "internal.bug"),
        (500, "internal.bug"),
        (501, "input.invalid"),
    ] {
        let ids = vec![Uuid::nil(); count as usize];
        let batch =
            fixtures.propositions_get(&(), prop::PropositionsGetRequest { context_id, ids });
        assert_eq!(batch.unwrap_err().code, code, "{count} IDs");
        let page = fixtures.propositions_query(
            &(),
            prop::PropositionsQueryRequest {
                context_id,
                text: None,
                profile_id: None,
                status: None,
                from_chapter_id: None,
                to_chapter_id: None,
                after: None,
                limit: count,
            },
        );
        assert_eq!(page.unwrap_err().code, code, "page size {count}");
    }
}

#[test]
fn facts_indices_reject_values_outside_mht_01() {
    // Nghiệm thu P-M59: chỉ số kể là số nguyên từ 1; biên không có vị trí là null.
    let hit = |index: &str| {
        read_fixture_result::<facts::StateHit>(&format!(
            r#"{{"profile_id":"{}","value":1,"from_index":{index},"to_index":1,"fact_ids":[]}}"#,
            Uuid::nil()
        ))
    };
    assert_eq!(
        hit("9007199254740991").unwrap().from_index,
        9007199254740991
    );
    for index in ["0", "-1", "1.0", "1e3", "9007199254740992", "null"] {
        assert_eq!(hit(index).unwrap_err().code, "internal.bug", "{index}");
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
    let wiki: toml::Value = toml::from_str(include_str!(
        "../../../../../docs/phat-trien/hop-dong/doc/wiki.v1.toml"
    ))
    .unwrap();
    let timeline: toml::Value = toml::from_str(include_str!(
        "../../../../../docs/phat-trien/hop-dong/doc/timeline.v1.toml"
    ))
    .unwrap();
    let calendar: toml::Value = toml::from_str(include_str!(
        "../../../../../docs/phat-trien/hop-dong/doc/lich.v1.toml"
    ))
    .unwrap();
    let rel: toml::Value = toml::from_str(include_str!(
        "../../../../../docs/phat-trien/hop-dong/doc/rel.v1.toml"
    ))
    .unwrap();
    let batch_type = format!("Id[] ({}–{})", ID_BATCH_SIZE.start(), ID_BATCH_SIZE.end());
    for (contract, method, field) in [
        (&wiki, "profile_get", "ids"),
        (&wiki, "base_values", "profile_ids"),
        (&rel, "relation_get", "ids"),
        (&timeline, "scene_get", "ids"),
        (&calendar, "scene_times", "scene_ids"),
        (&calendar, "events_get", "event_ids"),
    ] {
        assert_parameter_type(contract, method, field, &batch_type);
    }
    let codes = ATTRIBUTE_CODE_BATCH_SIZE;
    let codes = format!("string[] ({}–{})", codes.start(), codes.end());
    for method in ["attribute_definitions", "many_value_codes", "base_values"] {
        assert_parameter_type(&wiki, method, "codes", &codes);
    }
    assert_parameter_type(
        &wiki,
        "find_by_name",
        "limit",
        &format!("int (mặc định {DEFAULT_FIND_BY_NAME_LIMIT})"),
    );
    assert_parameter_type(
        &wiki,
        "profiles_list",
        "limit",
        &format!("int (mặc định {DEFAULT_PROFILES_LIST_LIMIT}, tối đa {MAX_PROFILES_LIST_LIMIT})"),
    );
}

fn assert_parameter_type(contract: &toml::Value, method: &str, field: &str, expected: &str) {
    let actual = contract["phuong_thuc"][method]["tham_so"][field].as_str();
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
                scene_ids: ids.clone(),
            },
        );
        let events = fixtures.events_get(
            &(),
            calendar::EventsGetRequest {
                context_id,
                event_ids: ids,
            },
        );
        for (field, error) in [
            ("ids", wiki.unwrap_err()),
            ("ids", timeline.unwrap_err()),
            ("scene_ids", calendar.unwrap_err()),
            ("event_ids", events.unwrap_err()),
        ] {
            assert_eq!(error.code, expected_code, "{field}: {count} IDs");
            if expected_code == "input.invalid" {
                assert_eq!(error.fields.unwrap()[0].field, field);
            }
        }
    }
}

#[test]
fn checks_the_attribute_code_batch_before_looking_up_fixtures() {
    // Nghiệm thu P-K13 ca 8: lô 0 hoặc 201 mã sai, lô 1 hoặc 200 mã được tra mẫu.
    let fixtures = FixtureProvider::new().unwrap();
    for (count, expected_code) in [
        (0, "input.invalid"),
        (1, "internal.bug"),
        (200, "internal.bug"),
        (201, "input.invalid"),
    ] {
        let request = wiki::AttributeDefinitionsRequest {
            scope_id: Uuid::nil(),
            codes: vec!["age".into(); count],
        };
        let error = fixtures.attribute_definitions(&(), request).unwrap_err();
        assert_eq!(error.code, expected_code, "{count} codes");
        if expected_code == "input.invalid" {
            assert_eq!(error.fields.unwrap()[0].field, "codes");
        }
    }
}

#[test]
fn checks_both_batches_of_the_fact_readers_before_looking_up_fixtures() {
    // Nghiệm thu P-G79 ca 8: cờ «nhiều điều» và giá trị chung dùng đúng hai cận sẵn có.
    let fixtures = FixtureProvider::new().unwrap();
    let ask = |ids: usize, codes: usize| {
        let codes = vec!["age".to_owned(); codes];
        let many = wiki::ManyValueCodesRequest {
            scope_id: Uuid::nil(),
            codes: codes.clone(),
        };
        let base = wiki::BaseValuesRequest {
            profile_ids: vec![Uuid::nil(); ids],
            codes,
        };
        [
            fixtures.many_value_codes(&(), many).unwrap_err(),
            fixtures.base_values(&(), base).unwrap_err(),
        ]
        .map(|error| {
            error
                .fields
                .map_or(error.code, |fields| fields[0].field.clone())
        })
    };
    for codes in [0, 201] {
        assert_eq!(ask(1, codes), ["codes", "codes"]);
    }
    for ids in [0, 501] {
        assert_eq!(ask(ids, 1), ["internal.bug", "profile_ids"]);
    }
    for (ids, codes) in [(1, 1), (500, 200)] {
        assert_eq!(ask(ids, codes), ["internal.bug", "internal.bug"]);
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
fn timeline_rejects_decimal_and_exponent_indices_through_the_fixture() {
    // Nghiệm thu P-D02: chỉ số kể phải viết dạng số nguyên theo MHT-01.
    let mut fixtures = FixtureProvider::new().unwrap();
    let case_index = fixtures
        .timeline
        .cases
        .iter()
        .position(|case| case.method == "narrative_units")
        .unwrap();
    let request: timeline::NarrativeUnitsRequest = fixtures.timeline.cases[case_index].request();
    for literal in ["1.0", "1e3"] {
        fixtures.timeline.cases[case_index].result[0]["index"] =
            serde_json::from_str(literal).unwrap();
        let error = fixtures.narrative_units(&(), request.clone()).unwrap_err();
        assert_eq!(error.code, "internal.bug", "{literal}");
    }
}

#[test]
fn calendar_rejects_decimal_and_exponent_label_parts_through_the_fixture() {
    // Nghiệm thu P-D02: thành phần nhãn phải viết dạng số nguyên theo MHT-01.
    let mut fixtures = FixtureProvider::new().unwrap();
    let case_index = fixtures
        .calendar
        .cases
        .iter()
        .position(|case| case.method == "format")
        .unwrap();
    let request: calendar::FormatRequest = fixtures.calendar.cases[case_index].request();
    for literal in ["4.0", "4e0"] {
        fixtures.calendar.cases[case_index].result["parts"]["ngay"] =
            serde_json::from_str(literal).unwrap();
        let error = fixtures.format(&(), request.clone()).unwrap_err();
        assert_eq!(error.code, "internal.bug", "{literal}");
    }
}

#[test]
fn fixture_comparison_preserves_integer_encoding_and_compares_real_values() {
    // Nghiệm thu P-D02: trường số nguyên so cả dạng số, trường số thực so giá trị.
    assert!(!same_json(&json!(1), &json!(1.0)));
    assert!(same_json(&json!(4320.0), &json!(4320)));
    assert!(!same_json(&json!(4320.5), &json!(4320)));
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
    assert!(detail.contains("expected a safe integer for a label part"));
}

#[test]
fn contract_integer_fields_reject_fractions_strings_and_nonpositive_indices() {
    // Nghiệm thu P-D02: chỉ số kể bắt đầu từ 1, các trường số nguyên từ chối phân số và chuỗi.
    for index in [json!(0), json!(-1), json!(1.5), json!("1")] {
        let unit = json!({"index": index, "kind": "chapter", "chapter_id": null});
        assert!(serde_json::from_value::<timeline::NarrativeUnit>(unit).is_err());
    }
    for part in [json!(4.5), json!("4")] {
        let label = json!({"text": "", "parts": {"day": part}});
        assert!(serde_json::from_value::<calendar::Label>(label).is_err());
    }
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

fn read_fixture_result<T: DeserializeOwned>(result: &str) -> Result<T, AppError> {
    let json = format!(r#"{{"ca":[{{"phuong_thuc":"test","tham_so":null,"ket_qua":{result}}}]}}"#);
    Cases::read(&json)?.find("test", &())
}

#[test]
fn preserves_label_part_keys_that_match_serde_json_internals() {
    // Nghiệm thu P-D02: tên khóa trong parts do hợp đồng cho phép phải giữ nguyên.
    let label: calendar::Label =
        read_fixture_result(r#"{"text":"","parts":{"$serde_json::private::Number":4}}"#).unwrap();
    assert_eq!(label.parts.unwrap()["$serde_json::private::Number"], 4);
}

#[test]
fn rejects_an_object_instead_of_a_narrative_index() {
    // Nghiệm thu P-D02: object không được diễn giải thành số.
    let error = read_fixture_result::<timeline::NarrativeUnit>(
        r#"{"index":{"$serde_json::private::Number":"1"},"kind":"chapter","chapter_id":null}"#,
    )
    .unwrap_err();
    assert_eq!(error.code, "internal.bug");
}

#[test]
fn rejects_integers_outside_mht_01_in_fixtures() {
    // Nghiệm thu P-D02: từ chối số vượt giới hạn TypeScript ở cả hai hợp đồng.
    for index in ["9007199254740992", "9007199254740992.0"] {
        let unit = format!(r#"{{"index":{index},"kind":"chapter","chapter_id":null}}"#);
        assert_eq!(
            read_fixture_result::<timeline::NarrativeUnit>(&unit)
                .unwrap_err()
                .code,
            "internal.bug",
            "{index}"
        );
    }
    for part in [
        "9007199254740992",
        "-9007199254740992",
        "9007199254740992.0",
        "-9007199254740992.0",
    ] {
        let label = format!(r#"{{"text":"","parts":{{"day":{part}}}}}"#);
        assert_eq!(
            read_fixture_result::<calendar::Label>(&label)
                .unwrap_err()
                .code,
            "internal.bug",
            "{part}"
        );
    }
}

#[test]
fn accepts_mht_01_boundaries_in_fixtures() {
    // Nghiệm thu P-D02: nhận đúng giá trị cận của chỉ số kể và thành phần nhãn.
    let unit: timeline::NarrativeUnit =
        read_fixture_result(r#"{"index":9007199254740991,"kind":"chapter","chapter_id":null}"#)
            .unwrap();
    assert_eq!(unit.index.get(), 9_007_199_254_740_991);

    let label: calendar::Label = read_fixture_result(
        r#"{"text":"","parts":{"min":-9007199254740991,"max":9007199254740991}}"#,
    )
    .unwrap();
    let parts = label.parts.unwrap();
    assert_eq!(parts["min"], -9_007_199_254_740_991);
    assert_eq!(parts["max"], 9_007_199_254_740_991);
}

#[test]
fn rejects_decimal_encoding_at_the_mht_01_boundary() {
    // Nghiệm thu P-D02: cận trên dạng .0 bị từ chối thay vì bị làm tròn.
    let error = read_fixture_result::<calendar::Label>(
        r#"{"text":"","parts":{"ngay":9007199254740991.0}}"#,
    )
    .unwrap_err();
    assert_eq!(error.code, "internal.bug");
}
