# P-E52 · Lệnh Tauri của Duyệt nhanh ý tưởng

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Duyệt nhanh ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)).
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 2 (TL 29/12): lõi có từ P-M26, chưa có lệnh. 

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M26](P-M26-y-tuong-duyet-the.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp); **Mở khóa** [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md)

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E52`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 20–214 | 20–214 | 670 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 255–417 | 255–417 | 589 |
| 3 | `src-tauri/src/idea.rs` | dòng 1–60 | 1–60 | 148 |

## Mục tiêu

Cửa sổ thật mở lượt duyệt 12 ý «Mới» của «Mùa gió chướng», giữ hai ý, lưu trữ một ý, hoàn tác bước cuối. Dừng ở thẻ 4, đóng app, mở lại: tiếp từ thẻ 4.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/commands.rs` (kiểu `Req`, `Res`) và bộ thử; `src-tauri/src/idea.rs`, `main.rs`, bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. Không đổi luật ở `review.rs`, không migration.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở kho, đổi kiểu, gọi hàm lõi.
- Đọc: `idea_review_open` (lượt đang dở của phạm vi, trống được). Ghi: `idea_review_begin`, `idea_review_next`, `idea_review_rate`, `idea_review_undo` (có `force`), `idea_review_close`; mỗi lệnh ghi có `op_id`, gửi lại theo luật của P-M26.
- Kết quả phân biệt ba trường hợp: có thẻ; hết thẻ; chỉ mục đang cập nhật (gọi lại cùng `op_id`). Không gộp «đang cập nhật» với «hết thẻ».
- Hoàn tác bị từ chối vì ý đã đổi: `conflict.state` kèm vòng đời sẽ trả về, đủ cho câu ở P-B69.
- Ý tưởng tắt: `module.off`. Kho chỉ đọc: `vault.read_only`, `idea_review_open` vẫn đọc được.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.000 ý mỗi lượt.
- **Ngoài miền:** gắn thẻ trong lượt duyệt; hai lượt cùng phạm vi.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu qua IPC thật, gồm đóng và mở lại kho.
- [ ] Mỗi lệnh một ca; gửi lại `op_id`; hoàn tác thường và `force`; ý bị xóa giữa lượt; tính năng tắt.
- [ ] Các ca của P-M26 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; đổi cách chốt danh sách.

## Bàn giao

Điền trước khi mở PR.
