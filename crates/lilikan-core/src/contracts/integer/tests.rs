//! Nghiệm thu số nguyên từ văn bản JSON qua cùng kiểu Value của bản giả.

use crate::contracts::{calendar::v1::Label, timeline::v1::NarrativeUnit};

fn narrative_index(number: &str) -> Result<u64, serde_json::Error> {
    let json = format!(r#"{{"index":{number},"kind":"chapter","chapter_id":null}}"#);
    let unit: NarrativeUnit = serde_json::from_value(serde_json::from_str(&json)?)?;
    Ok(unit.index.get())
}

fn label_day(number: &str) -> Result<i64, serde_json::Error> {
    let json = format!(r#"{{"text":"","parts":{{"ngay":{number}}}}}"#);
    let label: Label = serde_json::from_value(serde_json::from_str(&json)?)?;
    Ok(label.parts.unwrap()["ngay"])
}

#[test]
fn narrative_index_from_raw_json_preserves_large_integers() {
    // Nghiệm thu P-D02: giữ chính xác giá trị và cận trên của chỉ số.
    for (literal, expected) in [
        ("9007199254740993.0", 9_007_199_254_740_993),
        ("9.007199254740993e15", 9_007_199_254_740_993),
        ("18446744073709551615.0", u64::MAX),
        ("1000e-3", 1),
    ] {
        assert_eq!(narrative_index(literal).unwrap(), expected, "{literal}");
    }
    for literal in [
        "18446744073709551616.0",
        "0e999999999999999999999",
        "1001e-3",
    ] {
        assert!(narrative_index(literal).is_err(), "{literal}");
    }
}

#[test]
fn label_day_from_raw_json_preserves_large_integers() {
    // Nghiệm thu P-D02: giữ chính xác giá trị lớn và hai cận của nhãn.
    for (literal, expected) in [
        ("9007199254740993.0", 9_007_199_254_740_993),
        ("9223372036854775807.0", i64::MAX),
        ("-9223372036854775808.0", i64::MIN),
        ("-0e999999999999999999999", 0),
    ] {
        assert_eq!(label_day(literal).unwrap(), expected, "{literal}");
    }
}

#[test]
fn label_day_from_raw_json_rejects_a_fraction_beyond_f64_precision() {
    // Nghiệm thu P-D02: phần lẻ rất nhỏ vẫn là phần lẻ.
    assert!(label_day("4.0000000000000001").is_err());
}

#[test]
fn label_day_from_raw_json_rejects_values_outside_signed_range() {
    // Nghiệm thu P-D02: từ chối giá trị vượt hai cận của i64.
    for literal in ["-9223372036854775809.0", "9223372036854775808.0"] {
        assert!(label_day(literal).is_err(), "{literal}");
    }
}
