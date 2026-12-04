# P-A01 · Lõi mở được năm tệp SQLite và chạy đủ dãy migration v0

- **Làn** A · **Bước** S0 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-C03](P-C03-bo-ghi-phien.md), [P-C05](P-C05-bo-ghi-chan-doan.md)

## Mục tiêu

`lilikan-core` có lớp lưu trữ mở `workspace`, `journal`, `index`, `usage`, `diagnostics` đúng PRAGMA, chạy migration theo chủ và ghi `schema_migrations` kèm checksum; bộ thử Rust dựng đủ 193 bảng như `kiem_tra.py`. Lớp này đưa ra API giao dịch mà mọi phiếu sau dùng.

## Đọc

- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §2 tệp và dãy migration, §3 kết nối, §11.3
- `docs/phat-trien/sqlite/README.md`, `docs/phat-trien/sqlite/kiem_tra.py` (hàm `dung`, thứ tự dãy `TEP`)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (mô-đun con `storage`), `Cargo.toml` của crate (thêm `rusqlite` có `bundled`, FTS5; `sha2`). Không chạm `docs/phat-trien/sqlite/`.

## Hợp đồng

Không đổi hợp đồng ngoài. API trong lõi do phiếu này đặt và **P-A07 giữ nguyên chữ ký**:

- `Vault::write(file, |tx| -> Result<T, AppError>)`: một giao dịch ghi, commit khi `Ok`, rollback khi `Err` hoặc panic.
- `Vault::read(file, |conn| -> Result<T, AppError>)`: đọc.

Ở phiếu này cài đơn giản (mỗi tệp một kết nối sau `Mutex`). Phiếu sau chỉ đọc và ghi qua hai hàm giao dịch, không cầm `Connection` trực tiếp.

Migration nhúng từ `docs/phat-trien/sqlite/` (ví dụ `include_dir`), không chép sang chỗ khác để chỉ có một nguồn.

## Dữ liệu

Chạy dãy `nen` rồi các mô-đun theo `kiem_tra.py::TEP`. Mỗi tệp migration đã chạy ghi một dòng `schema_migrations` có `checksum` SHA-256.

## Tiến độ

- [x] Mở năm tệp, đặt PRAGMA và `application_id`
- [x] Bộ chạy migration theo thứ tự, ghi `schema_migrations`
- [x] `Vault::write`, `Vault::read` và bộ thử rollback
- [x] Bộ thử dựng đủ bảng và nạp dữ liệu mẫu

## Nghiệm thu

- [x] Kết nối: `journal_mode=WAL`, `foreign_keys=ON`, `synchronous` theo Thiết kế SQLite §3 (FULL cho workspace, NORMAL cho bốn tệp còn lại), `application_id` đúng từng tệp
- [x] Dựng mới: số bảng 168/14/3/5/3; nạp `du_lieu_mau/*.sql` không vi phạm FK
- [x] Mở lại kho đã dựng: không chạy lại migration đã có
- [x] Lỗi migration ở tệp thứ ba: giữ nguyên hai tệp đầu, lần mở kế tiếp sau khi xử lý lỗi dựng đủ năm tệp
- [x] `Vault::write` trả `Err` hoặc panic trong closure: không dòng nào được ghi
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm hàng ghi một luồng, kiểm checksum khi mở (P-A07). Không viết ca dùng nghiệp vụ, không lệnh Tauri.

## Bàn giao

- Commit mã: `d9db15c61087775fe6b9d21b9f475d80fab6d802`.
- Đã chạy lại bốn lệnh kiểm trên commit `6143bb1c1ea7f06a757dd34b8fc55238fc712150` của PR #9.
- `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`: đạt, 18 bài kiểm thử Rust.
- `python3 docs/phat-trien/sqlite/kiem_tra.py`: đạt 1858 ca, dựng 193 bảng.
- `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py`: đạt 200 ca.
- `python3 tools/kiem_ranh_gioi.py`: đạt 96 ca.
- PR #9 đang chờ góp ý duyệt.
- P-A01 — Cần chốt mức `synchronous` cho bốn tệp phụ. Mã dùng `FULL` theo nghiệm thu P-A01. Thiết kế SQLite §3 ghi `NORMAL` cho bốn tệp đó.
- P-A01 — `Kho::mo` nhận thư mục kho đã tồn tại. Cần xác nhận lớp gọi nào sẽ tạo thư mục khi lập kho mới. Cargo sinh lại `Cargo.lock` khi chạy kiểm. Việc đưa tệp khóa vào repo cần được duyệt vì nằm ngoài phạm vi phiếu.
- Phiếu kế: P-A02, P-A07, P-C03 và P-C05. P-A07 đảm nhiệm kiểm checksum lúc mở và hàng ghi.
