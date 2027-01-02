//! Nghiệm thu P-M85: dữ kiện theo mốc đi qua sao lưu, dựng kho và nhập gói thật của N1, cùng
//! codec Wiki, Quan hệ và Timeline. Ở ngoài `src` vì bộ thử cần cả bốn mô-đun.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

#[path = "fact_package/archived.rs"]
mod archived;
#[path = "fact_package/copy.rs"]
mod copy;
#[path = "fact_package/definitions.rs"]
mod definitions;
#[path = "fact_package/fixture.rs"]
mod fixture;
#[path = "fact_package/import.rs"]
mod import;
#[path = "fact_package/invalid.rs"]
mod invalid;
#[path = "fact_package/measure.rs"]
mod measure;
#[path = "fact_package/restore.rs"]
mod restore;
