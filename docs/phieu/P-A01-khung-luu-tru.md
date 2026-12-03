# P-A01 · Lõi mở được năm tệp SQLite và chạy đủ dãy migration v0

- **Làn** A · **Bước** S0 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — · **Mở khóa** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md), [P-C03](P-C03-bo-ghi-phien.md)

## Mục tiêu

`lilikan-core` có lớp lưu trữ mở `workspace`, `journal`, `index`, `usage`, `diagnostics` đúng PRAGMA, chạy migration theo chủ và ghi `schema_migrations`; bộ thử Rust dựng đủ 193 bảng như `kiem_tra.py`.

## Đọc

- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §2 tệp và dãy migration, §3 kết nối, §6 bất biến, §11.3
- `docs/phat-trien/sqlite/README.md`, `docs/phat-trien/sqlite/kiem_tra.py` (hàm `dung`, thứ tự dãy)
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml`

## Phạm vi sửa

`crates/lilikan-core/src/nen/n1_kho/` (mô-đun con `luu_tru`), `Cargo.toml` của crate (thêm `rusqlite` có `bundled`, FTS5). Không chạm `docs/phat-trien/sqlite/`.

## Hợp đồng

Không đổi. Migration nhúng từ `docs/phat-trien/sqlite/` (ví dụ `include_dir`), không chép sang chỗ khác để chỉ có một nguồn.

## Dữ liệu

Chạy toàn bộ dãy `nen` rồi các mô-đun theo `kiem_tra.py::TEP`. Ghi `checksum` SHA-256 từng tệp; tệp đã chạy mà checksum khác thì từ chối mở (`vault.format_newer` hoặc `internal.bug`).

## Nghiệm thu

- [ ] Kết nối: `journal_mode=WAL`, `synchronous=FULL`, `foreign_keys=ON`, `application_id` đúng từng tệp
- [ ] Một luồng ghi duy nhất (hàng ghi tuần tự); đọc song song được
- [ ] Dựng mới: số bảng 168/14/3/5/3; nạp `du_lieu_mau/*.sql` không vi phạm FK
- [ ] Mở lại kho đã dựng: không chạy lại migration; sửa một tệp migration giả lập → mở bị từ chối
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết ca dùng nghiệp vụ, không lệnh Tauri.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
