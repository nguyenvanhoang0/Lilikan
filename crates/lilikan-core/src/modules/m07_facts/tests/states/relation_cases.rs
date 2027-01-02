//! Đọc quan hệ khi bên cung cấp `rel.v1` trả dữ liệu trái hợp đồng.
use super::*;
use crate::contracts::rel::v1::{self as rel, BoundMode, RelationProvider};

/// Trả một quan hệ có đúng một khoảng. M3 thật không ghi được khoảng thiếu ID.
struct OneSpan(rel::Span);

impl RelationProvider<Transaction<'_>> for OneSpan {
    fn relations_of(
        &self,
        _: &Transaction,
        _: rel::RelationsOfRequest,
    ) -> Result<Vec<rel::RelationItem>, AppError> {
        Ok(vec![rel::RelationItem {
            relation_id: Uuid::from_u128(1),
            type_id: Uuid::from_u128(2),
            type_code: None,
            family_no: 1,
            label: "đang giữ".into(),
            direction: rel::Direction::Out,
            other_id: Uuid::from_u128(3),
            half_edge: false,
            important: false,
            variant: None,
            note: None,
            spans: vec![self.0.clone()],
        }])
    }
    fn relation_get(
        &self,
        _: &Transaction,
        _: rel::RelationGetRequest,
    ) -> Result<rel::RelationGetResult, AppError> {
        unreachable!()
    }
    fn types_list(
        &self,
        _: &Transaction,
        _: rel::TypesListRequest,
    ) -> Result<Vec<rel::RelationType>, AppError> {
        Ok(vec![])
    }
}

// Nghiệm thu P-C33 dòng 21 (P-M68, Hợp đồng `rel.v1`): biên theo Chương, cảnh mà thiếu ID là lỗi
// của bên cung cấp. Coi như chưa rõ thì tác giả thấy «chưa xác định» và lỗi bị giấu.
#[test]
fn span_bound_without_its_id_is_a_bug() {
    check(|tx, f| {
        let bound = |mode| rel::Bound {
            mode,
            chapter_id: None,
            scene_id: None,
            world_min: None,
        };
        let read = |start, end| {
            let provider = OneSpan(rel::Span {
                id: Uuid::from_u128(4),
                start: bound(start),
                end: bound(end),
                note: None,
                before_story: false,
                end_reason: None,
            });
            relations_at(
                tx,
                f,
                &provider,
                f.context,
                f.profile,
                f.c(3),
                Phase::During,
                None,
            )
        };
        assert_eq!(
            read(BoundMode::Unknown, BoundMode::Ongoing).unwrap().len(),
            1
        );
        for (start, end) in [
            (BoundMode::Chapter, BoundMode::Ongoing),
            (BoundMode::Scene, BoundMode::Ongoing),
            (BoundMode::Unknown, BoundMode::Chapter),
            (BoundMode::Unknown, BoundMode::Scene),
        ] {
            assert_eq!(read(start, end).unwrap_err().code, "internal.bug");
        }
    })
}
