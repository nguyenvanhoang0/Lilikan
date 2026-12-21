//! Duyệt các lá được codec khai báo theo cùng quy tắc khi kiểm gói và đổi ID.

use serde_json::Value;

/// Cùng cách đi qua trường và mảng cho lá chỉ đọc và lá được đổi ID.
pub(in crate::foundation::n1_vault) trait ReferenceValue:
    Sized
{
    type Elements: Iterator<Item = Self>;

    fn field(self, name: &str) -> Option<Self>;
    fn elements(self) -> Option<Self::Elements>;
}

impl<'a> ReferenceValue for &'a Value {
    type Elements = std::slice::Iter<'a, Value>;

    fn field(self, name: &str) -> Option<Self> {
        self.get(name)
    }

    fn elements(self) -> Option<Self::Elements> {
        self.as_array().map(|items| items.iter())
    }
}

impl<'a> ReferenceValue for &'a mut Value {
    type Elements = std::slice::IterMut<'a, Value>;

    fn field(self, name: &str) -> Option<Self> {
        self.get_mut(name)
    }

    fn elements(self) -> Option<Self::Elements> {
        self.as_array_mut().map(|items| items.iter_mut())
    }
}

/// Gọi hàm cho từng lá có mặt tại đường dẫn do codec khai.
pub(in crate::foundation::n1_vault) fn visit<V, E>(
    value: V,
    path: &str,
    leaf: &mut impl FnMut(V) -> Result<(), E>,
) -> Result<(), E>
where
    V: ReferenceValue,
{
    let (segment, rest) = path.split_once('.').unwrap_or((path, ""));
    if let Some(name) = segment.strip_suffix("[]") {
        if let Some(items) = value.field(name).and_then(ReferenceValue::elements) {
            for item in items {
                descend(item, rest, leaf)?;
            }
        }
    } else if let Some(field) = value.field(segment) {
        descend(field, rest, leaf)?;
    }
    Ok(())
}

fn descend<V, E>(value: V, rest: &str, leaf: &mut impl FnMut(V) -> Result<(), E>) -> Result<(), E>
where
    V: ReferenceValue,
{
    if rest.is_empty() {
        leaf(value)
    } else {
        visit(value, rest, leaf)
    }
}
