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

- Commit triển khai sau rebase `f263300`. Commit sửa sau duyệt vòng 1 `a2d1819`. Nền `main` tại `23a562d` đã có phần kiểm WAL của P-A11 và bộ thử workspace với 17 migration, 169 bảng.
- Kiểm đạt gồm `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (133 đạt, một ca phụ trợ bỏ qua), `python3 docs/phat-trien/sqlite/kiem_tra.py` (1.864 ca), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 ca), mọi `tools/check_*.py`, `python3 -m unittest tools/test_generated_ts.py` (9 ca) và `git diff --check`. Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
- Phiếu kế là [P-B05](P-B05-dau-luong-viet.md) khi đủ các phiếu phụ thuộc.
- Hạn mức đã dùng chưa có số liệu.

**Câu hỏi cho chủ dự án:**

- A10-Q1 đã chốt 0 ms cho cả kiểm chỉ đọc và mở ghi chẩn đoán. A10-Q2 đã chốt trả `vault.format_newer` khi phiên bản định dạng mới hơn dù sổ khớp. [Xử lý duyệt đợt 3 §3.4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md#34-việc-nền-ảnh-kho-theo-máy-p-a06-p-a10)

### Bất biến khi sửa A10-1

- Tệp mới, tệp rỗng và tệp WAL đang dựng dở vẫn chạy migration đầu. Ca `machine_files_migrate_with_the_required_pragmas`.
- Tệp chẩn đoán tương thích mở lại và giữ nguyên sổ migration. Ca `accepts_existing_diagnostics_ledger`.
- Tệp theo máy có ID 0 nhưng đã mang phiên bản định dạng riêng bị từ chối với `io.unreadable` trước khi ghi, kể cả schema trống. Ca `rejects_unrecognized_machine_metadata_without_writing`.
- Tệp WAL đúng ID có định dạng mới hơn bị từ chối với `vault.format_newer` dù sổ khớp. Ca `rejects_newer_machine_format_with_matching_ledger`.
- Chẩn đoán hỏng hoặc bị từ chối làm bộ ghi báo thiếu. Bản làm việc vẫn ghi và đọc được. Ca `rejected_diagnostics_does_not_block_workspace_transactions`.

### Kiểm trước và sau bản sửa

Trên mã trước sửa tại `823d488` cùng các bộ thử hồi quy, cả ba lệnh sau đều đỏ (mã thoát 101).

- `cargo test -q -p lilikan-core rejects_unrecognized_machine_metadata_without_writing` thấy byte gốc của tệp chẩn đoán DELETE có `user_version=7` bị đổi.
- `cargo test -q -p lilikan-core rejects_newer_machine_format_with_matching_ledger` thấy hàm mở trả `Ok` với tệp WAL có `user_version=2` dù sổ khớp.
- `cargo test -q -p lilikan-core rejected_diagnostics_does_not_block_workspace_transactions` thấy bộ ghi không báo thiếu cho tệp có siêu dữ liệu lạ.

Sau sửa tại `a2d1819`, cả ba ca đạt qua `cargo test -q`. Ca `diagnostics_checks_use_zero_busy_timeout` xác nhận hai chế độ mở đều dùng 0 ms cho chẩn đoán. Ca dựng tệp theo máy kiểm lại số bảng và nội dung sổ migration. Ca `first_migration_fits_budget_before_checkpoint` đo tệp chính và WAL sau migration đầu, trước checkpoint của bộ ghi.
