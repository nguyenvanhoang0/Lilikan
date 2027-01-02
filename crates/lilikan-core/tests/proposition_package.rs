//! Nghiệm thu P-M86: mệnh đề đi qua sao lưu, dựng kho và nhập gói thật của N1, cùng codec Wiki
//! và Timeline. Ở ngoài `src` vì bộ thử cần cả ba mô-đun.
#![cfg(test)]

#[path = "proposition_package/closing.rs"]
mod closing;
#[path = "proposition_package/copy.rs"]
mod copy;
#[path = "proposition_package/fixture.rs"]
mod fixture;
#[path = "proposition_package/import.rs"]
mod import;
#[path = "proposition_package/invalid.rs"]
mod invalid;
#[path = "proposition_package/measure.rs"]
mod measure;
#[path = "proposition_package/merge.rs"]
mod merge;
#[path = "proposition_package/note.rs"]
mod note;
#[path = "proposition_package/quote.rs"]
mod quote;
#[path = "proposition_package/restore.rs"]
mod restore;
#[path = "proposition_package/seen.rs"]
mod seen;
