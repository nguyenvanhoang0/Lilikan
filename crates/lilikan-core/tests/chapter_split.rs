//! Nghiệm thu P-A99: chia một Chương thành hai cùng mọi thứ gắn vào chữ, rồi hoàn tác.
//! Ở ngoài `src` vì bộ thử cần điểm nối thật của cả bảy mô-đun trên một kho.
#![cfg(test)]

#[path = "common/template.rs"]
mod template;

#[path = "chapter_split/fixture.rs"]
mod fixture;
#[path = "chapter_split/package.rs"]
mod package;
#[path = "chapter_split/rows.rs"]
mod rows;
#[path = "chapter_split/speed.rs"]
mod speed;
#[path = "chapter_split/undo.rs"]
mod undo;
