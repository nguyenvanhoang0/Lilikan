# P-A01 · Lõi mở được năm tệp SQLite và chạy đủ dãy migration v0

- **Làn** A · **Bước** S0 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

Ở phiếu này cài đơn giản (mỗi tệp một kết nối sau `Mutex`). Phiếu sau chỉ gọi hai hàm trên, không cầm `Connection` trực tiếp.

Migration nhúng từ `docs/phat-trien/sqlite/` (ví dụ `include_dir`), không chép sang chỗ khác để chỉ có một nguồn.

## Dữ liệu

Chạy dãy `nen` rồi các mô-đun theo `kiem_tra.py::TEP`. Mỗi tệp migration đã chạy ghi một dòng `schema_migrations` có `checksum` SHA-256.

## Tiến độ

- [ ] Mở năm tệp, đặt PRAGMA và `application_id`
- [ ] Bộ chạy migration theo thứ tự, ghi `schema_migrations`
- [ ] `Kho::ghi`, `Kho::doc` và bộ thử rollback
- [ ] Bộ thử dựng đủ bảng và nạp dữ liệu mẫu

## Nghiệm thu

- [ ] Kết nối: `journal_mode=WAL`, `synchronous=FULL`, `foreign_keys=ON`, `application_id` đúng từng tệp
- [ ] Dựng mới: số bảng 168/14/3/5/3; nạp `du_lieu_mau/*.sql` không vi phạm FK
- [ ] Mở lại kho đã dựng: không chạy lại migration đã có
- [ ] `Kho::ghi` trả `Err` hoặc panic trong closure: không dòng nào được ghi
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm hàng ghi một luồng, kiểm checksum khi mở (P-A07). Không viết ca dùng nghiệp vụ, không lệnh Tauri.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
