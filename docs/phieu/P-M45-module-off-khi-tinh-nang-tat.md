# P-M45 · Tính năng tắt trả `module.off` ở Ý tưởng, Wiki, Timeline, Hành trình viết

- **Tạo lúc** 2026-12-21 14:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-B41](P-B41-lenh-tauri-y-tuong.md), [P-B42](P-B42-lenh-tauri-wiki.md), [P-B43](P-B43-lenh-tauri-timeline.md), [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md), [P-M26](P-M26-y-tuong-duyet-the.md) (ca 7, 7b), giao diện các mô-đun.
- **Bản sửa của** Không có. Lựa chọn C do chủ dự án chốt 21/12 13:54 (cách C1), theo báo cáo định kì 00:30 (🟠 6) và 01:30 (🟠 2) ngày 21/12: `loi.toml` có `module.off` («Mô-đun hoặc tính năng đang tắt ở phạm vi này; detail ghi feature_key»), nhưng M1, M2 (hồ sơ), M4, M8 trả `conflict.state` kèm khóa tính năng, còn M6, M9, M10 và phần tham chiếu của M2 trả `module.off`. Cùng một tình huống, giao diện phải xử lý hai mã.

- **Làn** D · **Bước** Đợt 3 · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** không; **Mở khóa** [P-B41](P-B41-lenh-tauri-y-tuong.md), [P-B42](P-B42-lenh-tauri-wiki.md), [P-B43](P-B43-lenh-tauri-timeline.md)

## Mục lục đọc

**4 mục · khoảng 200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M45`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/mod.rs` | dòng 90–105 | 90–105 | 50 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 213–220 | 213–220 | 24 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/mod.rs` | dòng 98–115 | 98–115 | 37 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/mod.rs` | dòng 40–60 | 40–60 | 60 |

## Mục tiêu

Tác giả tắt Ghi nhanh ý tưởng ở Truyện A rồi bấm thêm ý: giao diện hiện câu «tính năng đang tắt» tại chỗ, giống hệt khi thêm lần đăng lúc Tiến độ tắt. Cùng như vậy với hồ sơ Wiki, Timeline tuyến tính và mục tiêu Hành trình viết.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/`, `m02_wiki/`, `m04_tl/`, `m08_journey/`: bốn hàm kiểm tính năng (`require_feature` của M1, `require_profile_enabled` của M2, hàm kiểm `tl.lin` của M4, kiểm `jour.goal` của M8) và các bộ thử khẳng định `conflict.state` cho tính năng tắt. Nếu P-M26 (#515) hay P-B44 (#519) gộp trước phiếu này thì sửa luôn các ca tính năng tắt của chúng. Phiếu chạm bốn mô-đun cùng làn D, cùng một quy tắc.

## Hợp đồng

- Tính năng tắt trả `module.off` với `detail` là khóa tính năng (`idea.quick`, `idea.review`, `wiki.prof`, `tl.lin`, `jour.goal`…), đúng `loi.toml`. M2 trả nguyên `module.off` của `require_wiki_enabled` với `detail = "wiki.prof"` thay vì đổi thành `conflict.state`.
- Các `conflict.state` khác giữ nguyên (đã dùng `op_id`, hết khe chèn, sai lượt Lưu trữ, ý đã Lưu trữ, thẻ trùng…). Lệnh đọc giữ cách hiện có.
- Bên đọc hợp đồng (`contract.provider_off`) không đổi.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [x] Ca đỏ: bộ thử đổi sang `module.off`
- [x] Sửa bốn hàm kiểm
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mỗi mô-đun M1, M2, M4, M8 có ít nhất một ca ghi khi tính năng tắt trả `module.off` với đúng `detail`.
- [x] Không còn chỗ nào trong bốn mô-đun trả `conflict.state` vì tính năng tắt (`grep` ghi trong Bàn giao).
- [x] Các `conflict.state` khác vẫn đạt (hồi quy).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #529, Hà Đạt vòng 1, CI 5/5, gộp `a8f2364` 21/12).

## Không làm

Đổi mã lỗi của mô-đun khác; đổi `loi.toml`; giao diện.

## Bàn giao

- **Đã đọc 12/12 mục bước + 4/4 mục phiếu**, Rust 1/1. Đọc thêm quyết định C1 và phạm vi phiếu, làn D trong `SO_HUU.toml`, mục mã và lệnh liên quan trong danh mục, `loi.toml` và `lenh_nen_v0.toml` để đối chiếu hợp đồng. Tra `m02_wiki/mod.rs` để xác minh khóa gốc, các chú thích API và bộ thử bốn mô-đun cùng `src-tauri/src/tests/journey.rs` để phân biệt tắt tính năng với xung đột thật. Dùng mẫu PR để bàn giao.
- **Đã xong** · M1, M2, M4, M8 trả `module.off` kèm đúng khóa. Hồ sơ dùng thẳng `require_wiki_enabled`. Giữ nguyên lệnh đọc, `contract.provider_off` và thứ tự kiểm sau khi vào hàng ghi journal. Cập nhật ca IPC theo điều khoản P-B44 đã gộp. P-M26 chưa gộp.
- **Kiểm** · Trên mã cũ, 15/327 ca lõi đỏ do nhận `conflict.state`, 312 ca xanh. Ca IPC đỏ tại `jour_note_add`. Sau sửa, cả bộ Rust đạt, gồm 10 lệnh IPC khi tắt. Tại `crates/lilikan-core/src/modules`, rà `git grep -n 'AppError::new("conflict.state")' -- m0{1,2,4,8}_*` không còn lỗi do tắt tính năng. Hồi quy dùng lại mã thao tác, hết khe chèn, trùng tên và ngày lùi đều đạt. Đạt fmt, Clippy, cargo test, hai bộ kiểm SQLite và hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check.
- **Còn mở** · Theo dõi CI trên PR #529.
- **Tiêu hao** · Hạn mức 5 giờ không hiển thị trước → không hiển thị sau. Một phiên. Không có số đo đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** · Không có.
