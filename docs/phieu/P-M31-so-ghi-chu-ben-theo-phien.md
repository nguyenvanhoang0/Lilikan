# P-M31 · Hành trình viết: số ghi chú không bị cấp lại sau khi xóa

- **Tạo lúc** 2026-12-17 18:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md), lệnh Tauri Hành trình (P-B44, dự kiến) dùng `(session_id, note_no)` làm khóa sửa và xóa.
- **Bản sửa của** Không có. Tách từ PR #323 theo quyết định TL trên #323 (issuecomment-7798862002).

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md); **Mở khóa** P-B44 (dự kiến)

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M31`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/journal/m08_journey/0001_khoi_tao.sql` | toàn tệp | 1–68 | 375 |
| 2 | `docs/phieu/P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md` | Hợp đồng | 32–41 | 258 |

## Mục tiêu

Số ghi chú của một phiên không bao giờ cấp lại: cấp 1, 2, xóa cả hai, mở lại kho rồi thêm → 3.

## Phạm vi sửa

`modules/m08_journey/` và migration mới số kế tiếp ở `docs/phat-trien/sqlite/journal/m08_journey/`. Kèm theo migration (quyết định TL 18/12, PR #389): mục sinh bằng `kiem_tra.py --tao-so` trong `docs/phat-trien/sqlite/so_chu_so_huu.toml`, và hai số kỳ vọng Journal (16 bảng, 5 migration) ở `foundation/n1_vault/storage/tests.rs`; không đổi gì khác ở N1.

## Hợp đồng

- Bảng mới của M8 (tên người làm chọn, tiền tố `journey_`): số cuối đã cấp theo `session_id`, cập nhật cùng giao dịch thêm ghi chú.
- Migration khởi tạo bộ đếm theo số lớn nhất còn lưu của mỗi phiên.
- Lỗi hoặc hủy giao dịch thêm: bộ đếm và ghi chú giữ nguyên.

- **Điểm nối (18/12, P-M23 đã gộp `819cd45`):** cấp số hiện ở `modules/m08_journey/sessions.rs` `add_session_note` (dòng 198–220, `SELECT COALESCE(MAX(note_no), 0)`); thay bằng bộ đếm bền trong cùng giao dịch.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-05).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Migration và cấp số
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Cấp 1, 2; xóa cả hai; mở lại kho; thêm → 3.
- [ ] Kho có sẵn ghi chú 1, 3 trước migration: ghi chú mới là 4.
- [ ] Giao dịch thêm bị hủy: lần thêm sau vẫn nhận số kế tiếp đúng, không nhảy.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tổng thời gian phiên (P-C17); lệnh Tauri.

## Bàn giao

