//! Đọc số nguyên theo giá trị như JSON Schema, trong miền của kiểu Rust.

use std::{collections::BTreeMap, num::NonZeroU64};

use serde::{Deserialize, Deserializer, de::Error};
use serde_json::Number;

/// Đọc số nguyên dương trong miền `u64`, kể cả dạng thực có giá trị nguyên.
pub(super) fn deserialize_positive_u64<'de, D>(deserializer: D) -> Result<NonZeroU64, D::Error>
where
    D: Deserializer<'de>,
{
    let number = Number::deserialize(deserializer)?;
    number
        .as_u64()
        .or_else(|| {
            integral_float(&number)
                .filter(|value| (0.0..u64::MAX as f64).contains(value))
                .map(|value| value as u64)
        })
        .and_then(NonZeroU64::new)
        .ok_or_else(|| D::Error::custom("expected a positive integer in the u64 range"))
}

/// Đọc các thành phần nhãn nếu có, với từng giá trị nguyên trong miền `i64`.
pub(super) fn deserialize_optional_i64_map<'de, D>(
    deserializer: D,
) -> Result<Option<BTreeMap<String, i64>>, D::Error>
where
    D: Deserializer<'de>,
{
    let parts = Option::<BTreeMap<String, Number>>::deserialize(deserializer)?;
    parts
        .map(|parts| {
            parts
                .into_iter()
                .map(|(key, number)| {
                    let integer = number.as_i64().or_else(|| {
                        integral_float(&number)
                            .filter(|value| (i64::MIN as f64..-(i64::MIN as f64)).contains(value))
                            .map(|value| value as i64)
                    });
                    integer.map(|value| (key, value)).ok_or_else(|| {
                        D::Error::custom("expected an integer in the i64 range for a label part")
                    })
                })
                .collect()
        })
        .transpose()
}

// Chỉ xét dạng thực sau khi thử đọc số nguyên chính xác. Cận trên loại trừ
// lũy thừa hai kế tiếp để phép ép kiểu không bão hòa thành giá trị lớn nhất.
fn integral_float(number: &Number) -> Option<f64> {
    number
        .as_f64()
        .filter(|value| number.is_f64() && value.fract() == 0.0)
}
