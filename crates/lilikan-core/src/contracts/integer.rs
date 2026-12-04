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
            let decimal = Decimal::from_number(&number)?;
            if decimal.negative {
                return None;
            }
            decimal.integer_magnitude()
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
                        let decimal = Decimal::from_number(&number)?;
                        let magnitude = i128::from(decimal.integer_magnitude()?);
                        let signed = if decimal.negative {
                            -magnitude
                        } else {
                            magnitude
                        };
                        i64::try_from(signed).ok()
                    });
                    integer.map(|value| (key, value)).ok_or_else(|| {
                        D::Error::custom("expected an integer in the i64 range for a label part")
                    })
                })
                .collect()
        })
        .transpose()
}

// Giá trị là các chữ số có dấu nhân với 10 lũy thừa exponent.
// Bỏ các số 0 ở hai đầu để hai cách viết cùng giá trị có cùng dạng.
#[derive(PartialEq, Eq)]
struct Decimal {
    negative: bool,
    digits: String,
    exponent: i64,
}

impl Decimal {
    fn from_number(number: &Number) -> Option<Self> {
        let literal = number.as_str();
        let (negative, unsigned) = literal
            .strip_prefix('-')
            .map_or((false, literal), |rest| (true, rest));
        let (coefficient, exponent) = unsigned.split_once(['e', 'E']).unwrap_or((unsigned, "0"));
        let (whole, fraction) = coefficient.split_once('.').unwrap_or((coefficient, ""));
        let coefficient = [whole, fraction].concat();
        let significant = coefficient.trim_start_matches('0');
        let digits = significant.trim_end_matches('0');
        if digits.is_empty() {
            return Some(Self {
                negative: false,
                digits: "0".into(),
                exponent: 0,
            });
        }

        let trailing_zeros = i64::try_from(significant.len() - digits.len()).ok()?;
        let fraction_len = i64::try_from(fraction.len()).ok()?;
        let exponent = exponent
            .parse::<i64>()
            .ok()?
            .checked_add(trailing_zeros - fraction_len)?;
        Some(Self {
            negative,
            digits: digits.into(),
            exponent,
        })
    }

    fn integer_magnitude(&self) -> Option<u64> {
        let exponent = u32::try_from(self.exponent).ok()?;
        let digits = self.digits.parse::<u64>().ok()?;
        digits.checked_mul(10_u64.checked_pow(exponent)?)
    }
}

/// So giá trị thập phân trong bộ thử, giữ chính xác cả phần lẻ và chữ số lớn.
#[cfg(test)]
pub(super) fn same_number_value(left: &Number, right: &Number) -> bool {
    left == right
        || matches!(
            (Decimal::from_number(left), Decimal::from_number(right)),
            (Some(left), Some(right)) if left == right
        )
}

#[cfg(test)]
mod tests;
