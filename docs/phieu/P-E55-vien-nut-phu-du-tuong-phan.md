# P-E55 · Viền nút phụ đủ tương phản ở sáu chủ đề

- **Tạo lúc** 2026-12-29 07:20 (UTC+07:00)
- **Ảnh hưởng đến** mọi màn dùng `Button`.
- **Bản sửa của** Không có. Tách từ lượt duyệt [P-E14](P-E14-sua-hinh-su-co-va-chua-mo-kho.md) (https://github.com/nguyenvanhoang0/Lilikan/pull/1009), câu 2; chủ dự án chốt 29/12 07:07. TL sửa theo mô phỏng [#1159](https://github.com/nguyenvanhoang0/Lilikan/pull/1159) 29/12.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1159 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-E14](P-E14-sua-hinh-su-co-va-chua-mo-kho.md) đã gộp #1009); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E55`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/basic/Button.svelte` | dòng 60–120 | 60–120 | 104 |
| 2 | `app/src/lib/ui/token/tokens.css` | dòng 97–272 | 97–272 | 479 |
| 3 | `app/src/app/IncidentWindow.svelte` | dòng 104–266 | 104–266 | 283 |
| 4 | `app/src/app/IncidentBanner.svelte` | dòng 98–128 | 98–128 | 74 |
| 5 | `app/tests/incident.spec.js` | dòng 451–489 | 451–489 | 167 |
| 6 | `app/tests/incident.spec.js` | dòng 507–585 | 507–585 | 246 |
| 7 | `app/tests/incident.spec.js` | dòng 675–725 | 675–725 | 157 |
| 8 | `app/tests/basic.spec.js` | dòng 170–183 | 170–183 | 87 |

## Mục tiêu

Ở cả sáu chủ đề, tác giả nhìn thấy rõ mép của các nút phụ như «Xem chi tiết», «Hủy», «Mở lại một lần nữa». Hôm nay viền chỉ đạt khoảng 1,3:1 trên nền trắng, chuẩn của app là 3:1.

## Phạm vi sửa

`app/src/lib/ui/basic/Button.svelte`, `MenuButton`, `Dropdown` (viền nút), `app/src/app/IncidentBanner.svelte`, `IncidentWindow.svelte` (nút riêng), `app/tests/incident.spec.js` (ba ca đang đòi màu cũ, sửa kỳ vọng, nêu ở PR), bộ thử tương phản. Chỉ đổi màu viền.

## Hợp đồng

- Nút phụ dùng `--color-control-line`, token đã có trên `main` ở đủ sáu chủ đề; không sửa `tokens.css`.
- Đổi **cùng lúc** ở `Button` và nút riêng của màn Sự cố, Chưa mở kho, để hai loại không lệch nhau.
- Khác canvas có chủ ý: ghi Chỗ lệch, để lượt chỉnh hợp canvas sửa theo.
- Nút của `MenuButton` và `Dropdown` hay đứng cạnh `Button` cũng đổi theo cùng cách, chỉ màu viền của nút.
- Nút chính, nút mờ (giữ `--color-line`), vòng focus, bề dày viền không đổi.

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; 1.440 và 360 px.
- **Ngoài miền:** ô nhập, khung menu; nút tự vẽ ở màn khác (hàng Lưu trữ, `StageButton`, `TimelineList`, `ArrangeTools`…, khoảng 20 chỗ): gom ở lượt chỉnh hợp sau; đường kẻ trang trí.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca tương phản: viền nút phụ so với nền liền kề đạt 3:1 ở sáu chủ đề, trên cả nền trang, nền hộp và nền dải cảnh báo (đo cặp token, vì chưa màn nào có nút phụ trên nền này); ca này đỏ trước khi sửa. **Viền cũ trong suốt 15–16 %: phải trộn với nền trước khi đo;** `contrastOf`, `measureColorPair` nay bỏ phần trong suốt nên ra 9:1, ca sẽ xanh giả.
- [ ] Nút mờ vẫn phân biệt được với nút thường.
- [ ] Không đổi kích thước nút nào (`getBoundingClientRect` trước và sau).
- [ ] Ảnh trước, sau ở thân PR: một hộp, màn Sự cố, màn Chưa mở kho; Sáng và Tối. Không commit ảnh.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.

## Không làm

Đổi cỡ, chữ, thứ tự nút.

## Bàn giao

Điền trước khi mở PR.
