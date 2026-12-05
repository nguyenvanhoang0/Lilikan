# P-C03 · Bộ ghi phiên ở journal.sqlite3 chạy cả khi tắt Hành trình viết

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A01](P-A01-khung-luu-tru.md) · **Mở khóa** —

## Mục tiêu

Ghi phiên, quãng viết, số thêm/bỏ theo `tham_so [phien]`; tổng hợp ngày có `hour_hist`; giữ quãng theo `journal.span_retention`.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6
- `docs/phat-trien/sqlite/journal/nen/0001_n6_bo_ghi_phien.sql`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/` (mô-đun con `bo_ghi_phien`)

## Hợp đồng

Không đổi.

## Dữ liệu

Tích lũy trong bộ nhớ, ghi theo lô; khóa lô ổn định khi ghi lại.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Tích lũy trong bộ nhớ, ghi theo lô có khóa ổn định
- [x] Quy tắc phiên: rảnh, qua nửa đêm, dán và undo
- [x] Tổng hợp ngày có `hour_hist`
- [x] Giữ quãng theo `journal.span_retention`

## Nghiệm thu

- [x] Phiên qua nửa đêm tính đúng ngày bắt đầu
- [x] Rảnh quá 15 phút khép phiên
- [x] Dán và undo không tính là gõ
- [x] Tắt ghi: khoảng tắt là chưa đo
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm màn hình Hành trình viết.

## Bàn giao

- Commit triển khai `0a254cc`.
- Kiểm cục bộ đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (55 bài thử).
- Kiểm dữ liệu và mã sinh đạt `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_boundaries.py` và `tools/check_generated_ts.py`.
- Kiểm giao diện đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và `pnpm run build`.
- Miền hỗ trợ áp dụng **MHT-02**. Bộ ghi truy cập tệp SQLite của Lilikan qua `Vault` của P-A01.
- Phiếu kế có thể nhận là **P-C05**, đang `san_sang` độc lập với P-C03.

### Câu hỏi cho chủ dự án

1. Danh mục nào chốt `source_code`, `area_code`, `activity_code`, `end_reason` và phiên bản quy tắc? API lõi nhận chúng từ nơi nối tín hiệu. Tên bảng theo DDL `act_*` tương ứng các bảng `local_*` ở 17 §6.6.
2. Những giao dịch nào được tính vào thời gian viết tích cực? Bản này tính cặp gõ hoặc xóa đã chốt trong cùng Doc, phạm vi và độ lệch múi giờ. Dán, nhập và hoàn tác có bộ đếm riêng. Cụm gõ chỉ lấy cặp gõ liên tiếp có thời lượng dương.
3. Cấu hình theo phạm vi sẽ truyền trạng thái ghi hiệu lực như thế nào? Bản này dùng `act_prefs.recording_enabled` của kho. Cần chốt điểm nối tín hiệu biên tập, thời điểm ghi lô và lịch dọn quãng khi tích hợp với ứng dụng.
4. Tổng lịch sử có cần giữ phần lẻ của phút hoặc tách phiên bản quy tắc? Bản này gộp thời lượng gốc của quãng hết hạn theo ngày và giờ địa phương, lấy phần nguyên phút sau khi cộng. DDL có một `rule_version` cho mỗi dòng tổng ngày, nên bản này giữ phiên bản của dòng khi đã có.
