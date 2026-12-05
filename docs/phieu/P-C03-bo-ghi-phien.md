# P-C03 · Bộ ghi phiên ở journal.sqlite3 chạy cả khi tắt Hành trình viết

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm màn hình Hành trình viết.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
