//! Điểm ngắt do bộ thử chọn theo tên và lần chạm (P-A14).

#[cfg(test)]
mod registry;
#[cfg(test)]
pub(crate) use registry::{hit, is_breakpoint, with_breakpoints};

#[cfg(test)]
macro_rules! breakpoint {
    ($name:expr, $preserve:block $(,)?) => {
        if let Err(error) = $crate::common::breakpoint::hit($name) {
            $preserve
            return Err(error);
        }
    };
    ($name:expr $(,)?) => {
        $crate::common::breakpoint::hit($name)?;
    };
}

// Bản thường bỏ cả biểu thức tên và phần giữ trạng thái đĩa của bộ thử.
#[cfg(not(test))]
macro_rules! breakpoint {
    ($name:expr $(, $preserve:block)? $(,)?) => {};
}

pub(crate) use breakpoint;
