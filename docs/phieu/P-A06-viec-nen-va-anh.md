# P-A06 · Việc nền chạy lại được và kho byte ảnh theo hash

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** cho · **Nhận** —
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

## Tiến độ

- [ ] `op_jobs`, `op_attempts` và chạy lại theo `job_id`
- [ ] Hủy ở biên lô
- [ ] Kho byte ảnh theo SHA-256, ghi tạm rồi đổi tên

## Nghiệm thu

- [ ] Ngắt giữa việc: chạy lại cùng job_id tiếp từ lô còn dở
- [ ] Hủy dừng ở biên lô, trạng thái `op.cancelled`
- [ ] Cùng ảnh nhập hai lần chỉ một tệp byte
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm gói sao lưu (bước 5).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
