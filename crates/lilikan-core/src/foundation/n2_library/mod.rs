//! N2 · Tạo tức thì và sắp xếp Truyện, Quyển, Chương trong kho.

mod chapter;
mod storage;
mod story;
mod structure;
mod volume;

pub use chapter::*;
pub use story::*;
pub use volume::*;

#[cfg(test)]
mod tests;
