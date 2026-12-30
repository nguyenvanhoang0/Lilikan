# P-W06 · Ảnh màn hình thật của app ở năm chủ đề

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 3, 4, 13. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 10.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md), [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md)

## Mục lục đọc

**4 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W06`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 37–41 | 37–41 | 172 |
| 2 | `docs/web/README.md` | dòng 45–49 | 45–49 | 163 |
| 3 | `docs/phieu/README.md` | dòng 1–12 | 1–12 | 99 |
| 4 | `app/playwright.config.js` | dòng 1–12 | 1–12 | 30 |

## Mục tiêu

Chạy một lệnh là có bộ ảnh app mới nhất, cùng một truyện mẫu, cùng cỡ, ở năm chủ đề. App đổi giao diện thì chạy lại, không chụp tay.

## Phạm vi sửa

`docs/web/anh/` ở kho `Lilikan` (ảnh, `danh-sach.md`, tập lệnh chụp). Không sửa `app/`.

## Hợp đồng

- Tập lệnh Playwright chạy app ở chế độ phát triển với «Mùa gió chướng», chụp 1.440 × 900, độ nét gấp đôi, xuất WebP; thêm một cỡ cho điện thoại. Cố định đồng hồ như `app/tests/live-journey.spec.js`.
- Bộ mẫu chỉ có hai Chương, 24 tiếng: dùng bốn Chương ở `docs/web/tai-nguyen/truyen-mau.md`, cho tập lệnh gõ vào qua giao diện trước khi chụp.
- **Số Chương phải là 11 đến 14** như truyện mẫu. App tự đánh số, nên tập lệnh dựng một Truyện mới «Mùa gió chướng»: Quyển 1 có mười Chương tên đặt sẵn, rồi Quyển 2 «Gió chướng» có bốn Chương trên. Không thêm vào Truyện có sẵn của bộ mẫu. Mười Chương đầu gần như trống thì không chụp phần đó ở trang Truyện.
- Phông giao diện của app là Segoe UI: chụp trên Windows; chụp trên Linux thì ghi rõ phông thay thế ở `danh-sach.md`.
- Màn: Thư viện, trang Truyện, Soạn thảo, Tìm kiếm, Ý tưởng, Hành trình viết, Cài đặt chủ đề, Sao lưu (Cài đặt › Dữ liệu). Wiki, Timeline chưa chạy trên kho thật nên chưa chụp; xong [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md), [P-E19](P-E19-timeline-va-arc-that.md) thì chạy lại tập lệnh. **Chỉ màn đã chạy trên kho thật**; màn chỉ có dữ liệu mẫu thì không chụp.
- `danh-sach.md`: tệp, màn, chủ đề, commit của app, mô tả bằng lời cho người không xem được ảnh.
- Không để lộ đường dẫn máy, tên tài khoản hay chữ phục vụ thử nghiệm.

## Miền hỗ trợ

- Trong miền: Windows, Linux; năm chủ đề.
- **Ngoài miền:** video; ảnh trong khung cửa sổ Windows; chụp trên máy thật.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Chạy hai lần liên tiếp ra ảnh giống nhau.
- [ ] Mỗi ảnh dưới 250 KB, bản điện thoại dưới 80 KB, chữ đọc rõ ở nửa cỡ.
- [ ] Mỗi màn có dòng trong `danh-sach.md` kèm phiếu đã gộp chứng minh màn chạy thật.
- [ ] Kho `Lilikan`: mọi `tools/check_*.py` đạt; PR chỉ chạm `docs/web/`.

## Không làm

Chỉnh sửa ảnh cho đẹp hơn app thật.

## Bàn giao

Điền trước khi mở PR.
