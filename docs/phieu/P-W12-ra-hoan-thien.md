# P-W12 · Rà toàn trang: điện thoại, trợ năng, tốc độ, chia sẻ

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web.

- **Làn** W · **Bước** Web đợt 1 (1c) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W07](P-W07-trang-chu.md), [P-W08](P-W08-doi-chu-de-va-o-go-thu.md), [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md), [P-W10](P-W10-trang-tai-va-huong-dan.md), [P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md); **Mở khóa** [P-W13](P-W13-dua-len-mang.md)

## Mục lục đọc

**3 mục · khoảng 300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W12`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 37–41 | 37–41 | 106 |
| 2 | `docs/web/README.md` | dòng 53–56 | 53–56 | 84 |
| 3 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |

## Mục tiêu

Dán liên kết vào Zalo hay Facebook hiện đúng ảnh, tên, mô tả. Người dùng trình đọc màn hình, bàn phím hay điện thoại cũ đi hết trang mà không kẹt.

## Phạm vi sửa

Kho web `lilikan-`. Không sửa kho `Lilikan`.

## Hợp đồng

- Thẻ chia sẻ, ảnh chia sẻ 1.200 × 630 cho từng trang, sơ đồ trang, đường dẫn chuẩn, biểu tượng web.
- Kiểm trợ năng tự động ở mọi trang và năm chủ đề, cộng lượt đi bằng bàn phím và một trình đọc màn hình.
- Đo Lighthouse di động, ghi số trước và sau; sửa cho đạt quy tắc web §7.
- Thống nhất chữ, khoảng cách, tên nút giữa các trang; liên kết chết bằng 0.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề; điện thoại tầm thấp giả lập.
- **Ngoài miền:** máy tìm kiếm trả phí; phân tích truy cập.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Mọi trang đạt §7, số đo ở thân PR.
- [ ] Không lỗi trợ năng mức nặng ở năm chủ đề.
- [ ] Không trang nào hiện chữ tạm, ảnh tạm.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.
- [ ] **Người kiểm:** xem trên một điện thoại Android và một iPhone.

## Không làm

Tính năng mới.

## Bàn giao

Điền trước khi mở PR.
