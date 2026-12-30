# P-F22 · Thanh điều hướng: thấy rõ đang ở đâu, focus nhìn được, nút chưa dùng được nói vì sao

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** thanh điều hướng ở mọi trang.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 0:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0010-khung-app.md), HD-77, HD-79, HD-80, HD-82, HD-83, HD-84. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 11. TL sửa 30/12 theo mô phỏng [#1360](https://github.com/nguyenvanhoang0/Lilikan/pull/1360).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1360 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F22`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/Navbar.svelte` | dòng 1–150 | 1–150 | 422 |
| 2 | `app/src/app/App.svelte` | dòng 395–438 | 395–438 | 238 |
| 3 | `app/src/lib/ui/token/tokens.css` | dòng 305–325 | 305–325 | 77 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 10–40 | 10–40 | 438 |
| 5 | `app/src/app/Navbar.svelte` | dòng 186–307 | 186–307 | 304 |
| 6 | `app/tests/vault-gate.spec.js` | dòng 407–464 | 407–464 | 234 |
| 7 | `app/tests/rail-theme.spec.js` | dòng 177–273 | 177–273 | 315 |
| 8 | `app/src/app/App.svelte` | dòng 1525–1530 | 1525–1530 | 6 |

## Mục tiêu

Mỗi hàng dưới đây hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Chủ đề Sáng: vòng focus của mục trên thanh tương phản 1,61 | trên 3 : 1 ở sáu chủ đề, có ca đo **cả ở nút mờ lúc chưa mở kho**: chỉ làm mờ biểu tượng và nhãn, không đặt `opacity` lên cả nút; `--color-focus` chung không đổi |
| 2 | Mở hồ sơ Wiki, Lưu trữ, Cần xử lý, Tiến độ, Timeline, Hành trình viết từ Thư viện: không mục nào là mục đang ở | «Thư viện» là mục đang ở; màn có `place: "settings"` (Xuất Markdown) thì «Cài đặt» là mục đang ở; tiêu đề dải khung giữ «Lilikan» như nay |
| 3 | Chưa mở kho, không thấy thư mục kho: Cài đặt và Trợ giúp mờ, chú giải chỉ lặp tên, ô 22 px | chú giải ghi «Cài đặt. Mở kho trước», không ghi phím vì Ctrl+, lúc đó chưa chạy; tên cho trình đọc màn hình giữ «Cài đặt», lý do ở `aria-description`; ô 40 px |
| 4 | Biểu tượng 15 px cạnh logo 28 px | 20 px cho cả biểu tượng lẫn logo, ô bấm 40 px, cột nhãn vẫn thẳng ([P-B92](P-B92-thay-logo-va-nut-thu-vien.md)) |
| 5 | Cỡ Gọn (cửa sổ dưới 840 px): đi bằng Tab không hiện tên mục | nhãn nổi hiện khi rê và khi focus, ở phía trang, không bị cắt; **cả thanh lúc chưa mở kho, ở mọi cỡ cửa sổ**. Nơi có nhãn nổi thì bỏ `title`, nhãn nổi ghi đúng câu của chú giải |
| 6 | Chú giải «Cài đặt» | «Cài đặt (Ctrl+,)»; tên cho trình đọc màn hình không kèm phím |

## Phạm vi sửa

`app/src/app/Navbar.svelte`, `App.svelte` (chỉ mục đang ở), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Vòng focus trên thanh dùng màu chữ của thanh (`--color-rail-text`, `--color-rail-active-text`).
- Hàng 2 dùng một biến riêng cho mục đang ở, không mở rộng `inLibrary`: `place` còn dùng nó cho tiêu đề «Lilikan».
- Tám ca ở `vault-gate.spec.js` giữ kỳ vọng về tên nút; chỉ được đổi chiều cao nút.
- Hàng 2 tính theo loại địa chỉ, không liệt kê từng màn: mọi màn mô-đun mở trong app thuộc Thư viện, trừ Tìm kiếm, Cài đặt và Soạn thảo.
- Nút «Trở lại vùng viết» do [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md) sửa: không chạm. Bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Thêm cửa sổ 820 px.
- **Ngoài miền:** đổi vị trí và cỡ thanh trong Cài đặt (chờ chủ dự án, cùng câu về thanh trạng thái); mở Cài đặt khi chưa có kho.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Sáu hàng đạt, hàng nào cũng có ca đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thứ tự hay thêm mục trên thanh.

## Bàn giao

Điền trước khi mở PR.
