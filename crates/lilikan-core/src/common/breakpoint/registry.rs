use std::{cell::RefCell, collections::BTreeMap, num::NonZeroUsize};

use crate::common::error::AppError;

type HitCounts = BTreeMap<&'static str, usize>;

struct Registry {
    schedule: BTreeMap<&'static str, NonZeroUsize>,
    visits: HitCounts,
}

thread_local! {
    // Mỗi ca giữ bộ điểm trên luồng chạy thao tác đồng bộ của ca đó.
    static BREAKPOINT_REGISTRY: RefCell<Option<Registry>> = const { RefCell::new(None) };
}

struct RestoreRegistry<'a> {
    active: &'a RefCell<Option<Registry>>,
    previous: Option<Registry>,
}

impl Drop for RestoreRegistry<'_> {
    fn drop(&mut self) {
        self.active.replace(self.previous.take());
    }
}

/// Chạy thao tác cùng bộ điểm riêng và tự kiểm mọi lần hẹn trước khi trả kết quả.
/// Trả `internal.bug` nếu hẹn trùng tên hoặc thao tác kết thúc trước lần hẹn.
pub(crate) fn with_breakpoints<T>(
    schedule: &[(&'static str, NonZeroUsize)],
    operation: impl FnOnce() -> T,
) -> Result<(T, HitCounts), AppError> {
    let registry = Registry {
        schedule: schedule.iter().copied().collect(),
        visits: BTreeMap::new(),
    };
    if registry.schedule.len() != schedule.len() {
        return Err(AppError::new("internal.bug").with_detail("Duplicate breakpoint schedule"));
    }
    BREAKPOINT_REGISTRY.with(|active| {
        let _restore = RestoreRegistry {
            active,
            previous: active.replace(Some(registry)),
        };
        let result = operation();
        let registry = active.take().expect("breakpoint registry missing");
        for (name, at) in registry.schedule {
            let actual = registry.visits.get(name).copied().unwrap_or_default();
            if actual < at.get() {
                return Err(AppError::new("internal.bug").with_detail(format!(
                    "Breakpoint not reached: {name} expected {at}, observed {actual}"
                )));
            }
        }
        Ok((result, registry.visits))
    })
}

/// Đếm lượt chạm trong ca đang chạy và trả `internal.bug` đúng ở lần đã hẹn.
pub(crate) fn hit(name: &'static str) -> Result<(), AppError> {
    BREAKPOINT_REGISTRY.with_borrow_mut(|active| {
        let Some(registry) = active else {
            return Ok(());
        };
        let visits = registry.visits.entry(name).or_default();
        *visits += 1;
        if registry
            .schedule
            .get(name)
            .is_some_and(|at| at.get() == *visits)
        {
            return Err(AppError::new("internal.bug").with_detail(detail(name)));
        }
        Ok(())
    })
}

/// Nhận diện lỗi mô phỏng ngắt của đúng điểm theo quyết định P-A14.
pub(crate) fn is_breakpoint(error: &AppError, name: &str) -> bool {
    error.code == "internal.bug" && error.detail.as_deref() == Some(&detail(name))
}

fn detail(name: &str) -> String {
    format!("breakpoint {name}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::breakpoint::breakpoint;

    // Nghiệm thu P-A14: lần hẹn được đếm riêng theo tên và chỉ ngắt đúng một lần.
    #[test]
    fn interrupts_only_the_scheduled_visit_of_that_name() {
        const POINT: &str = "scheduled";
        const OTHER: &str = "other";

        fn visit(name: &'static str) -> Result<(), AppError> {
            breakpoint!(name);
            Ok(())
        }

        let (_, visits) = with_breakpoints(&[(POINT, NonZeroUsize::new(2).unwrap())], || {
            visit(OTHER).unwrap();
            visit(POINT).unwrap();
            visit(OTHER).unwrap();
            assert!(is_breakpoint(&visit(POINT).unwrap_err(), POINT));
            visit(POINT).unwrap();
        })
        .unwrap();
        assert_eq!(visits[POINT], 3);
        assert_eq!(visits[OTHER], 2);
    }
}
