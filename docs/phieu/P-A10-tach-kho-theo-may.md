# P-A10 · Kho chẩn đoán và thống kê mở theo máy, lỗi không chặn mở kho

- **Làn** A · **Bước** S0 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-C05](P-C05-bo-ghi-chan-doan.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

`Vault::open` chỉ mở các tệp của bản làm việc (`workspace`, `journal`, `index`). `diagnostics.sqlite3` và `usage.sqlite3` mở ở vùng dữ liệu ứng dụng theo máy, qua một hàm mở tệp dùng chung của N1 (kiểm `application_id`, chạy migration, MHT-02), để N6 không chép lại quy trình mở tệp. Tệp theo máy hỏng hoặc không mở được thì kho vẫn mở, ghi và lưu bình thường.

## Đọc

- [17 · Thiết kế hợp nhất](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.4 (bảng và **Quyết định 05/12**)
- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3 kết nối
- [Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) C05-1, N1
- Mục Hợp đồng của [P-A01](P-A01-khung-luu-tru.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md); mã `n6_framework/diagnostics` của P-C05

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (mô-đun con `storage`); chỗ gọi mở tệp trong `n6_framework/diagnostics` (ghi lý do ở PR: đổi sang hàm dùng chung).

## Hợp đồng

`Vault::open` giữ chữ ký. `DbFile` vẫn có năm giá trị; `Vault::write`/`read` với `DbFile::Diagnostics` hoặc `DbFile::Usage` trả `internal.bug`. Thêm hàm mở một tệp theo máy (tên do người làm đặt theo bảng từ), trả đối tượng ghi riêng của tệp đó.

## Dữ liệu

Không có migration mới. Migration của `diagnostics` và `usage` chạy khi mở tệp theo máy.

## Miền hỗ trợ

- Trong miền: MHT-02 cho cả tệp của bản làm việc và tệp theo máy; MHT-05; tệp theo máy thiếu, rỗng, hỏng hoặc bị khóa.
- Ngoài miền: không có gì thêm.

## Tiến độ

- [x] Hàm mở tệp dùng chung (kiểm ID, migration, PRAGMA theo Thiết kế SQLite §3)
- [x] `Vault::open` chỉ mở ba tệp của bản làm việc
- [x] N6 chẩn đoán dùng hàm dùng chung, bỏ phần chép lại
- [x] Bộ thử

## Nghiệm thu

- [x] Ghi `b"corrupt"` vào `diagnostics.sqlite3` theo máy: `Vault::open`, ghi và đọc bản làm việc đều đạt; bộ ghi chẩn đoán báo thiếu, không báo lỗi lên kho
- [x] Bản làm việc không còn tạo `diagnostics.sqlite3`, `usage.sqlite3`
- [x] Các ca của P-A01, P-A07, P-C05 vẫn đạt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không chuyển dữ liệu từ tệp cũ trong bản làm việc (chưa có người dùng). Không làm thống kê dùng chức năng.

## Bàn giao

- Commit mã và bộ thử `768959a`.
- Kiểm đã chạy và đạt gồm `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`, `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py`, `python3 tools/check_boundaries.py`, `python3 tools/check_generated_ts.py`, và `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/`.
- Phiếu kế là [P-B05](P-B05-dau-luong-viet.md) khi đủ các phiếu phụ thuộc. P-A11 cũng nêu phần kiểm WAL đã thực hiện trong hàm mở chung theo MHT-02.
- Hạn mức đã dùng chưa có số liệu.

**Câu hỏi cho chủ dự án:**

- Thiết kế SQLite §3 ấn định `busy_timeout` cho `workspace` và `journal`. P-A10 giữ mức 0 ms của bộ ghi P-C05 cho chẩn đoán. Có nên chốt mức này trong đặc tả?
- P-C05 từng kiểm riêng `user_version`. Đường mở chung dùng sổ migration theo Thiết kế SQLite §3 và hợp đồng P-A07, đồng thời giữ khóa `diagnostics` mà P-C05 đã ghi. Có cần quy định cách xử lý khi chỉ `user_version` vượt bản hiện tại mà sổ vẫn khớp?
- **Đã tra** Thiết kế SQLite §3, 17 §6.4, hợp đồng P-A07, mã bộ ghi P-C05 và `loi.toml`.
