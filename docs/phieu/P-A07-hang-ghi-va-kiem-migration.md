# P-A07 · Một luồng ghi, đọc song song và từ chối migration bị sửa

- **Làn** A · **Bước** S0 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A01](P-A01-khung-luu-tru.md) · **Mở khóa** [P-A09](P-A09-mo-kho-va-viet-tiep.md), [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Thay phần cài đặt của `Vault::write`/`Vault::read` (P-A01) bằng hàng ghi tuần tự một luồng mỗi tệp và các kết nối đọc song song, **không đổi chữ ký**; khi mở kho, kiểm checksum migration đã chạy và từ chối kho có migration lạ.

## Đọc

- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3 kết nối, §6 bất biến
- Mục Hợp đồng của [P-A01](P-A01-khung-luu-tru.md)
- `docs/phat-trien/hop-dong/loi.toml` các mã `vault.*`, `internal.bug`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (mô-đun con `storage`)

## Hợp đồng

Không đổi. Chữ ký `Vault::write`, `Vault::read` giữ như P-A01; phiếu khác đang dùng chúng không phải sửa.

Lỗi khi mở:

- Tệp migration đã chạy mà checksum khác bản nhúng: `internal.bug` (bản dựng hỏng, không phải lỗi kho).
- `schema_migrations` có migration mà bản app không biết: `vault.format_newer`.

## Dữ liệu

Số kết nối đọc không phải tham số sản phẩm. Cần cấu hình thì ghi câu hỏi ở Bàn giao để thêm vào `tham_so_mac_dinh.toml`; không tự đặt hằng có ý nghĩa sản phẩm.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Luồng ghi riêng mỗi tệp, nhận việc qua kênh, trả kết quả cho bên gọi
- [x] Kết nối đọc song song, không chặn khi đang ghi (WAL)
- [x] Kiểm checksum và migration lạ khi mở

## Nghiệm thu

- [x] Nhiều luồng cùng gọi `Vault::write`: các giao dịch chạy tuần tự, không `SQLITE_BUSY`
- [x] Đọc trong lúc một giao dịch ghi dài đang chạy trả ngay dữ liệu đã commit trước đó
- [x] Sửa một tệp migration giả lập rồi mở kho: `internal.bug`
- [x] Thêm dòng `schema_migrations` lạ rồi mở kho: `vault.format_newer`
- [x] Bộ thử của P-A01 (và phiếu A khác đã gộp) vẫn đạt không sửa
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi chữ ký API; không viết ca dùng nghiệp vụ.

## Bàn giao

- Commit mã `99196bb`. Commit nhận phiếu `a71f481`.
- Kiểm trên Linux đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (51 bài thử).
- DDL và hợp đồng đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1858 ca) và `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 ca).
- Mọi `tools/check_*.py` đạt, gồm `check_boundaries.py` và `check_generated_ts.py`.
- Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
- Áp dụng MHT-02. Phiếu kế là P-A09 khi đủ P-A04 và P-A07, sau đó P-B05 khi đủ các phiếu phụ thuộc.

### Câu hỏi cho chủ dự án

- Có chấp nhận luồng riêng cấp lượt ghi qua kênh cho từng tệp không? Closure và kết quả của `Vault::write` có thể không `Send`, nên giao dịch dùng kết nối được cấp ngay trên luồng gọi. Hàng ghi thuộc một `Vault`. Nếu P-A09 cần mở cùng thư mục qua nhiều đối tượng `Vault`, cần chốt nơi giữ duy nhất quyền ghi.
- Có tách phiếu để từ chối tệp có `application_id` đúng nhưng ở chế độ `DELETE` không? Ca lỗi migration của P-A01 dựng tệp như vậy, nằm ngoài MHT-02. P-A07 giữ hành vi mở hiện có của P-A01 cho ca này.
- Có bổ sung trường hợp migration lạ vào mô tả `vault.format_newer` trong `loi.toml` không? Phiếu yêu cầu mã này khi sổ có cặp `(owner, seq)` ngoài bản nhúng, còn danh mục hiện nêu khóa `need_to_open` lạ.
- Có nâng SQLite nhúng bằng phiếu TL trước khi P-A09 dùng hàng ghi không? Bản khóa hiện là 3.51.1, trong khi §5.2 yêu cầu bản đã sửa WAL-reset. Việc đổi bản phụ thuộc nằm ngoài phạm vi P-A07. [SQLite WAL-reset](https://sqlite.org/wal.html#walresetbug)
