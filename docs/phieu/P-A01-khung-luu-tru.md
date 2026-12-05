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

## Miền hỗ trợ

Áp dụng [MHT-02](../quy-trinh/mien-ho-tro.md#các-dòng-đã-chốt) theo [Thiết kế SQLite §3](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md#kết-nối).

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
- [x] Tệp đã có với `application_id = 0` được dựng như mới khi `sqlite_schema` rỗng. Tệp có schema lạ hoặc ID khác bị từ chối với `io.unreadable` và giữ nguyên nội dung.
- [x] Lỗi migration ở tệp thứ ba: giữ nguyên hai tệp đầu, lần mở kế tiếp sau khi xử lý lỗi dựng đủ năm tệp
- [x] `Vault::write` trả `Err` hoặc panic trong closure: không dòng nào được ghi
- [x] `Vault::read` báo `internal.bug` cho lệnh ghi SQLite bị `query_only` chặn và giữ nguyên lỗi nghiệp vụ từ closure.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm hàng ghi một luồng, kiểm checksum khi mở (P-A07). Không viết ca dùng nghiệp vụ, không lệnh Tauri.

## Bàn giao

- Commit bộ thử vòng 3 là `aff9fed6a671a1c6c39b04db1ad53161aed4586e`. Nhánh đã rebase lên `main` tại `8814cf8b1d39daaa2d19ba11c8eef9c1f0c53532` sau PR #16.
- Áp dụng [quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/9#issuecomment-7397949064), [quy ước mã bổ sung](https://github.com/nguyenvanhoang0/Lilikan/pull/9#issuecomment-7398221111) và [quyết định về application_id](https://github.com/nguyenvanhoang0/Lilikan/pull/9#issuecomment-7398872553) ở Thiết kế SQLite §3.
- `Vault::open` tạo thư mục bản làm việc khi cần. Migration của tệp lỗi rollback riêng, các tệp đã chốt được giữ và lần mở tiếp tục các migration còn thiếu. Ca lỗi ở tệp thứ ba kiểm cả rollback lẫn mở tiếp.
- Tệp chưa có được tạo mới. Tệp có sẵn với `application_id = 0` chỉ được dựng như tệp mới khi `sqlite_schema` rỗng, kể cả sau khi migration đầu rollback. Tệp có ID 0 kèm schema hoặc ID khác bị từ chối với `io.unreadable`, ghi tên tệp và ID đọc được. Tệp đã có được xác thực bằng kết nối chỉ đọc trước bước cấu hình. Ca tệp ID 0 có bảng lạ so SHA-256 trước và sau.
- MHT-02 hỗ trợ tệp rỗng và tệp do Lilikan tạo ở chế độ WAL với đúng `application_id`, kể cả khi việc khởi tạo bị gián đoạn. Bộ thử `reopens_after_interrupted_first_migration` để lại các trang chưa commit trong WAL rồi kiểm lần mở lại gắn đúng ID và ghi đủ 16 mục migration của `workspace`. [Quyết định vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/9#issuecomment-7428673711)
- Quy tắc MHT-02 yêu cầu từ chối tệp ngoài miền với `io.unreadable` và để nguyên tệp. Ca `usage.sqlite3` ở chế độ `DELETE` còn giao dịch dở bị từ chối trước bước cấu hình và hiện trả `vault.read_only`. Chênh lệch mã lỗi được ghi ở mức **Nên sửa** theo quyết định vòng 3. PR này không phục hồi giao dịch dở của tệp ngoài miền. [Góp ý vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/9#pullrequestreview-6182510615)
- Mỗi tệp vẫn dùng `BEGIN IMMEDIATE` trước khi đọc sổ migration, kể cả khi đã cập nhật. P-A07 cần xác nhận có yêu cầu mở kho đã cập nhật khi chưa lấy được khóa ghi hay không.
- `Vault::read` dùng `query_only`. Thao tác ghi bị SQLite chặn trả `internal.bug`, còn lỗi nghiệp vụ từ closure được trả nguyên vẹn. P-A07 chuyển sang kết nối `SQLITE_OPEN_READ_ONLY` và giữ chữ ký.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test` đạt trên Linux với 23 bài kiểm thử Rust. `cargo metadata --locked --offline --format-version 1` đạt và kiểu TypeScript sinh ra khớp bản đã commit.
- `python3 docs/phat-trien/sqlite/kiem_tra.py`: đạt 1858 ca, dựng 193 bảng.
- `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 206 ca.
- `python3 tools/check_boundaries.py`: đạt 96 ca.
- CI Linux, Windows và kiểm kiểu TypeScript theo dõi ở [Checks của PR #9](https://github.com/nguyenvanhoang0/Lilikan/pull/9/checks).
- Phiếu kế: P-A02, P-A07, P-C03 và P-C05. P-A07 phụ trách hàng ghi và kiểm checksum lúc mở. P-A09 phụ trách thư mục kho của tác giả và khóa tiến trình.
