# P-A78 · Lưu điều tác giả đã bỏ qua ở cột Kiểm tra

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** cột Kiểm tra của Soạn thảo; sao lưu.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15.

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** Schema · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B98](P-B98-kiem-tra-trong-luc-viet.md) đã gộp); **Mở khóa** [P-E27](P-E27-noi-kiem-tra-khi-viet.md)

## Mục lục đọc

**4 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A78`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/writing-checks/check-book.ts` | dòng 1–60 | 1–60 | 225 |
| 2 | `app/src/lib/features/writing-checks/checks.ts` | dòng 1–60 | 1–60 | 261 |
| 3 | `docs/phieu/P-B98-kiem-tra-trong-luc-viet.md` | dòng 30–60 | 30–60 | 743 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 1–60 | 1–60 | 191 |

## Mục tiêu

Tác giả bỏ qua «bỗng» ở Chương 12 với phạm vi «Chương này» và một câu dài «Chỗ này». Đóng app, mở lại, sao lưu rồi phục hồi: hai điều đó vẫn được bỏ qua, và báo lại được từng điều.

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/nen/` (một migration mới, chủ `n3`), `crates/lilikan-core/src/foundation/n3_editor/` và phần gói của bản văn, `src-tauri/src/editor.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Bảng mới một dòng mỗi điều bỏ qua: ngữ cảnh, phạm vi (chỗ, Chương hoặc bản thảo, Truyện), Doc khi có, mã quy tắc, khóa so (từ hoặc năm tiếng đầu của câu), các ID đoạn, chữ để hiện lại, giờ. Lõi giữ khóa do giao diện đưa, không tính lại luật kiểm tra.
- Bỏ qua cùng một điều hai lần là một dòng. Cỡ khóa và số ID đoạn có giới hạn, quá thì `input.invalid`.
- Lệnh `ed_check_dismissal_list`, `ed_check_dismissal_add`, `ed_check_dismissal_remove`; add và remove có `op_id`.
- Doc hoặc Truyện bị Lưu trữ thì dòng còn; xóa vĩnh viễn thì đi theo. Gói sao lưu mang theo; Sao chép cả Truyện đổi ID như các tham chiếu khác.
- Phiên bản dịch và phiên bản khác của cùng Chương: «Chương này» chỉ áp cho Doc đang xem.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 dòng mỗi Truyện.
- **Ngoài miền:** đồng bộ giữa máy; tự dọn điều không còn chỗ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu qua lệnh thật, gồm vòng sao lưu và phục hồi.
- [ ] Gửi lại `op_id`; gỡ điều đã gỡ; kho chỉ đọc `vault.read_only`.
- [ ] Hai Truyện không thấy điều bỏ qua của nhau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Luật kiểm tra; giao diện ([P-E27](P-E27-noi-kiem-tra-khi-viet.md)).

## Bàn giao

Điền trước khi mở PR.
