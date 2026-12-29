# P-W11 · Trang Dữ liệu của bạn, Liên hệ và Giấy phép

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. **Bản đầu:** chờ địa chỉ liên hệ. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 14.

- **Làn** W · **Bước** Web đợt 1 (1b) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W01](P-W01-khung-web.md), [P-W05](P-W05-noi-dung-tieng-viet.md); **Mở khóa** [P-W12](P-W12-ra-hoan-thien.md)

## Mục lục đọc

**3 mục · khoảng 300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W11`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 29–33 | 29–33 | 133 |
| 2 | `docs/web/README.md` | dòng 37–41 | 37–41 | 106 |
| 3 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |

## Mục tiêu

Tác giả lo mất bản thảo đọc một trang là biết: truyện nằm ở đâu, app có gửi gì đi không, web này có theo dõi không, và hỏi ai khi cần.

## Phạm vi sửa

Kho web `lilikan-`. Không sửa kho `Lilikan`.

## Hợp đồng

- `/du-lieu-cua-ban`, `/lien-he`, `/giay-phep`.
- Phần về app chỉ nêu điều đã kiểm trong mã, dẫn từ `doi-chieu.md`. Phần về web: không cookie theo dõi, không biểu mẫu; nơi đặt web có thể ghi nhật ký truy cập ở mức máy chủ.
- Địa chỉ liên hệ do chủ dự án cho. **Ghi địa chỉ vào đây trước khi mở phiếu**; chưa có thì trang ghi «Sẽ có cùng bản thử».
- Trang Liên hệ có mục «Báo lỗi»: cần gửi gì, và lưu ý **không gửi bản thảo**.
- Giấy phép: phông, biểu tượng, thư viện của web, sinh từ danh sách phụ thuộc.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề.
- **Ngoài miền:** điều khoản bán; biểu mẫu.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Bộ thử mở mọi trang: không yêu cầu nào ra ngoài tên miền, không đặt cookie.
- [ ] Mỗi câu về dữ liệu có nguồn trong `doi-chieu.md`.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.
- [ ] **Người kiểm:** chủ dự án đọc duyệt trang Dữ liệu của bạn.

## Không làm

Tư vấn pháp lý.

## Bàn giao

Điền trước khi mở PR.
