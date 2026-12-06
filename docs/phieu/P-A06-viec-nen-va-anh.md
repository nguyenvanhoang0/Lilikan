# P-A06 · Việc nền chạy lại được và kho byte ảnh theo hash

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) · **Mở khóa** —

## Mục tiêu

Khung `op_jobs`/`op_attempts` (job_id ổn định, thử lại, hủy ở biên lô) và lưu byte ảnh theo SHA-256 vào thư mục kho.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.4, §6.4
- `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` (op_*, asset_objects)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`

## Hợp đồng

Sự kiện tiến độ `job://<id>` do adapter phát; lõi chỉ ghi trạng thái.

## Dữ liệu

Ảnh ghi tệp tạm rồi đổi tên; hash trùng dùng lại.

## Miền hỗ trợ
- Trong miền: việc chạy lại theo cùng `job_id`; hủy ở biên lô; tệp byte ảnh do Lilikan ghi vào thư mục kho, tên theo SHA-256; ngắt giữa lúc ghi tệp.
- Ngoài miền: tệp byte bị sửa hoặc xóa ngoài app được phát hiện khi đọc (hash không khớp, thiếu tệp) và báo `io.unreadable`, không tự sửa.
- Đã chốt 05/12: ghi tệp byte vào tệp tạm rồi đổi tên sang tên hash, để ngắt giữa chừng không để lại tệp dở mang tên hash; thời gian theo MHT-04.

## Tiến độ

- [x] `op_jobs`, `op_attempts` và chạy lại theo `job_id`
- [x] Hủy ở biên lô
- [x] Kho byte ảnh theo SHA-256, ghi tạm rồi đổi tên

## Nghiệm thu

- [x] Ngắt giữa việc: chạy lại cùng job_id tiếp từ lô còn dở
- [x] Hủy dừng ở biên lô, trạng thái `op.cancelled`
- [x] Cùng ảnh nhập hai lần chỉ một tệp byte
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm gói sao lưu (bước 5).

## Bàn giao

- Commit nhận phiếu `9ffff07`. Commit triển khai `86bed75`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đạt trên Linux. Rust có 126 ca đạt, 1 ca P-C03 đã có từ trước được đánh dấu bỏ qua.
- `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` và mọi `tools/check_*.py` đạt. `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/` đều đạt.
- Miền áp dụng: MHT-02, MHT-04, MHT-05. Có ca tự động ngắt tiến trình giữa lô và trước/sau khi công bố byte ảnh.
- Phiếu kế gợi ý: P-A03 đang `san_sang`. P-A06 không có phiếu phụ thuộc trực tiếp.

### Câu hỏi cho chủ dự án

- DDL dùng `cancelled` cho pha, còn phiếu gọi trạng thái `op.cancelled`. Lõi lưu pha `cancelled` và trả mã lỗi có thể thử lại `op.cancelled` theo danh mục. Yêu cầu hủy đến trong lô cuối có nên thắng kết quả của lô đó? Hiện lô cuối thành công chốt `done`.
- `item_count` là số mục đã commit và là vị trí tiếp tục trong nguồn có thứ tự ổn định. Khi nối các luồng bước 5, loại việc nào cần mốc tiếp tục khác, kết quả riêng hoặc mốc `usable_utc_ms`? Hiện biên nhận giữ kết quả chi tiết khi hoàn tất, còn lần thử bị ngắt giữ các mốc đã quan sát.
- Ca dùng cấp `job_kind`, `format_code` và bộ xác thực nội dung ảnh theo MIME. Danh mục mã việc, định dạng và MIME nào sẽ dùng khi nối các ca nhập/xuất?
- Tệp tạm do tiến trình bị ngắt và tệp hash hợp lệ đã công bố nhưng chưa được tham chiếu có thể còn trên đĩa. Ca nhập lại dùng được tệp hash hợp lệ. Phiếu nào sẽ chốt vòng đời dọn các tệp này?
