# P-G37 · Cần xử lý: việc đã xong không tự mở lại, biết việc thuộc Chương nào và vì sao (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:55 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý, Timeline, Dữ kiện, Lịch.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 14:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1416-can-xu-ly.md), MD-158 (phần lệnh), MD-159, MD-161, MD-162 (phần lõi).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md), [P-M69](P-M69-doi-moc-anh-huong-du-kien.md), [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp); **Mở khóa** [P-F67](P-F67-can-xu-ly-mo-dung-cho.md)

## Mục lục đọc

**4 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G37`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 395–544 | 395–544 | 589 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 1–348 | 1–348 | 1.247 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 55–113 | 55–113 | 176 |
| 4 | `docs/phieu/P-M69-doi-moc-anh-huong-du-kien.md` | dòng 30–55 | 30–55 | 548 |

## Mục tiêu

Đánh dấu xong 29 cảnh không cần giờ, hôm sau đổi chỗ hai Chương: không việc nào trong số đó hiện lại. Dọn việc của Quyển 2 thì lọc được đúng Quyển 2, và mỗi dòng nói rõ là chuyện gì ở Chương nào.

## Bất biến

1. Tác giả đã «Đánh dấu xong» mà **lý do như cũ** thì không mở lại, giống «Bỏ qua». Lý do đổi thì mở lại, ngày là ngày mở lại.
2. Việc do **app tự đóng** vì hết nguyên nhân thì vẫn mở lại khi nguyên nhân trở lại, như nay.
3. Đóng việc không sửa dữ liệu; sửa dữ liệu xong thì việc tự đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: giờ của cảnh, mệnh đề, dữ kiện | theo Bất biến 1 ở cả ba |
| 2 | Dữ kiện đã đánh dấu xong vì «mất Chương», nay thành «khoảng trống» | mở lại, lý do mới, lên đầu danh sách |
| 3 | App tự đóng rồi nguyên nhân trở lại | mở lại |
| 4 | Việc đóng trước phiếu này, không biết ai đóng | coi như tác giả đóng |
| 5 | Danh sách | mỗi hàng có Chương (số, tên) và Quyển của đích khi có; bản ghi nào (tên thuộc tính, tên cảnh) và mã lý do |
| 6 | Lọc theo một Quyển; «ngoài Quyển» | đúng, số đếm theo loại cũng theo bộ lọc |
| 7 | Cảnh dự kiến, hồ sơ của cả Truyện | không có Chương; thuộc Quyển nếu đặt ở Quyển |
| 8 | Gắn lại cảnh «Cần gắn lại» vào vùng đang chọn; bỏ gắn | gắn, việc tự đóng, tóm tắt, Arc, giờ của cảnh còn nguyên; Hoàn tác được |
| 9 | 2.000 việc | số câu SQL không theo số việc |
| 10 | Gửi lại `op_id`; kho chỉ đọc; Timeline tắt | theo luật sẵn có |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/review.rs`, `review_commands.rs`; chỗ mở, đóng việc ở `m04_tl/`, `m05_cal/`, `m06_prop/`, `m07_facts/` (chỉ phần kèm và cờ ai đóng); bộ thử; `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `lib_review_list`; hai lệnh `tl_scene_relink`, `tl_scene_unlink`, phiếu cho phép); tệp sinh; Bất biến 4 của P-M69 (ghi một dòng trỏ sang phiếu này). Không migration: ai đóng ghi trong phần kèm.

## Hợp đồng

- Trường mới là không bắt buộc ở kiểu sinh. Lõi trả mã lý do và tên bản ghi, câu chữ do màn ghép.
- Mô-đun đưa tên bản ghi qua trait đọc tên sẵn có (`ReviewTargetNames`); N2 không đọc bảng của mô-đun.
- Gắn lại dùng `parts::issues::relink`, `unlink` đã có.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xử lý nhiều việc một lượt; ghi lý do khi bỏ qua.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ ở cả ba mô-đun trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.
