# P-W09 · Trang Tính năng và trang Hỏi đáp

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 4.

- **Làn** W · **Bước** Web đợt 1 (1b) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W01](P-W01-khung-web.md), [P-W05](P-W05-noi-dung-tieng-viet.md), [P-W06](P-W06-anh-man-hinh-that.md), [P-W07](P-W07-trang-chu.md); **Mở khóa** [P-W12](P-W12-ra-hoan-thien.md)

## Mục lục đọc

**3 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W09`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 37–41 | 37–41 | 172 |
| 2 | `docs/web/README.md` | dòng 53–56 | 53–56 | 84 |
| 3 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |

## Mục tiêu

Người đã thích trang chủ xem kỹ từng phần: viết, nhớ (Wiki, Timeline), tìm, sao lưu. Người còn nghi ngại tìm được câu trả lời trong Hỏi đáp mà không phải hỏi ai.

## Phạm vi sửa

Kho web `lilikan-`. Không sửa kho `Lilikan`.

## Hợp đồng

- `/tinh-nang` và `/hoi-dap`, dùng lại thành phần của [P-W07](P-W07-trang-chu.md). Tính năng «Đang làm» có nhãn riêng, không lẫn với phần đã có.
- Mỗi tính năng: một việc tác giả làm được, một ảnh thật, tối đa ba câu. Tính năng «Đang làm» (nay là Wiki, Timeline) không có ảnh, chỉ một câu.
- Hỏi đáp mở từng câu bằng `<details>`; mỗi câu có đường dẫn riêng; mở theo đường dẫn thì câu đó mở sẵn.

## Miền hỗ trợ

- Trong miền: Chrome, Edge, Firefox, Safari bản hiện hành; 360–1.920 px; chuột, chạm, bàn phím; năm chủ đề.
- **Ngoài miền:** ô tìm trong Hỏi đáp.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Mọi câu khớp [P-W05](P-W05-noi-dung-tieng-viet.md); nhãn «Đang làm» khớp `doi-chieu.md`.
- [ ] Tìm bằng Ctrl+F của trình duyệt thấy được chữ trong câu đang đóng, ở trình duyệt có hỗ trợ.
- [ ] Đạt quy tắc web §7 cho trang khác.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.

## Không làm

Viết thêm nội dung.

## Bàn giao

Điền trước khi mở PR.
