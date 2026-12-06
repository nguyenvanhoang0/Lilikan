# P-A11 · Dọn dẹp làn A: mở tệp theo MHT-02, đọc TOML bằng thư viện, mục Nên sửa đợt đầu

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md) · **Mở khóa** [P-A09](P-A09-mo-kho-va-viet-tiep.md)

## Mục tiêu

1. Tệp có `application_id` đúng nhưng không ở chế độ WAL (ví dụ `DELETE` còn giao dịch dở) trả `io.unreadable` và không bị ghi gì: kiểm trước bước đổi `journal_mode` (MHT-02).
2. Mọi chỗ đọc `tham_so_mac_dinh.toml` và danh mục trong N1 dùng crate `toml` đã có trong workspace, không phụ thuộc khoảng trắng hay thứ tự khóa.
3. Các mục **Nên sửa** làn A ghi trên PR #9 (P-A01), #24 (P-A02), #25 (P-A07) mà PR đó chưa làm.

## Đọc

- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3 (MHT-02)
- [Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) A02-Q5, A07-Q6, N12
- Các báo cáo duyệt của PR #9, #24, #25 (mục Nên sửa)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không có migration mới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05.
- Ngoài miền: tệp không do Lilikan tạo, đúng như MHT-02.

## Tiến độ

- [x] Kiểm chế độ journal trước khi đổi (ca đỏ trước khi sửa)
- [x] Đọc TOML bằng crate `toml`
- [x] Giới hạn chờ khởi tạo kho theo từng đường dẫn để lượt mở kho khác vẫn tra được đối tượng đã mở ([PR #25, duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/25#pullrequestreview-6201716163))
- [ ] Liệt kê các mục Nên sửa đã nhận và đã bỏ (kèm lý do) ở Bàn giao

## Nghiệm thu

- [x] Tệp `usage` hoặc `workspace` có ID đúng ở chế độ `DELETE` có giao dịch dở: `io.unreadable`, SHA-256 tệp và tệp `-journal` không đổi
- [x] Đổi thứ tự khóa `gia_tri`/`don_vi` trong một mục TOML: kết quả không đổi
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi chữ ký API; không thêm phụ thuộc mới.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
**Câu hỏi cho chủ dự án:**
