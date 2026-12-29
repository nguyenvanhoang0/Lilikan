# P-W03 · Mẫu trang chủ · Trang viết

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 9, 12.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md)

## Mục lục đọc

**7 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W03`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 81 |
| 2 | `docs/web/README.md` | dòng 37–41 | 37–41 | 106 |
| 3 | `docs/web/README.md` | dòng 45–49 | 45–49 | 163 |
| 4 | `docs/web/README.md` | dòng 53–56 | 53–56 | 84 |
| 5 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |
| 6 | `docs/thiet-ke/van-ban/A29-Logo-Lilikan.md` | dòng 9–28 | 9–28 | 238 |
| 7 | `app/src/lib/ui/token/tokens.css` | dòng 97–245 | 97–245 | 380 |

## Mục tiêu

Chủ dự án mở một tệp trên máy và điện thoại, thấy trọn một trang chủ theo ý «Trang viết», đủ để chọn hoặc loại. Đây là một trong ba mẫu [P-W02](P-W02-mau-trang-chu-ke-sach.md), [P-W03](P-W03-mau-trang-chu-trang-viet.md), [P-W04](P-W04-mau-trang-chu-mot-buoi-toi.md); ba mẫu phải khác nhau rõ.

## Phạm vi sửa

`docs/web/mau/P-W03/` ở kho `Lilikan`: một tệp `index.html` tự chứa, ảnh kèm nếu có, và `ghi-chu.md`. Không sửa gì khác.

## Hợp đồng

- **Ý chính:** trang chủ chính là một trang bản thảo. Lời giới thiệu trình bày như một chương truyện, tính năng hiện ở lề như ghi chú của biên tập viên.
- **Chuyển động duy nhất đáng nhớ:** một câu của «Mùa gió chướng» được gõ ra, đủ dấu, một lần, rồi con trỏ dừng.
- **Đủ các phần:** đầu trang; lời hứa và nút tải (ghi «Sắp có bản thử»); phần cho thấy app làm được gì với ít nhất ba tính năng; phần đổi chủ đề; một ô gõ thử, vẽ tĩnh (phần chạy ở [P-W08](P-W08-doi-chu-de-va-o-go-thu.md)); phần «Truyện nằm trên máy bạn»; hỏi nhanh; chân trang.
- HTML, CSS và rất ít JavaScript viết tay; không thư viện, không gọi mạng. Màu và phông lấy từ `docs/web/tai-nguyen/`: dán nguyên `mau-sac.css`, `phong-nhung.css` vào tệp.
- Chữ viết tạm nhưng đúng quy tắc nội dung: đoạn truyện lấy từ `tai-nguyen/truyen-mau.md`, điều nói về app chỉ lấy ở `tai-nguyen/tinh-nang.md`. Hình app vẽ bằng HTML và CSS theo giao diện thật hoặc để khung có ghi chú, không bịa màn không có.
- `ghi-chu.md` dưới 300 chữ: ý, bảng màu và cỡ chữ, vì sao xếp thứ tự như vậy, chỗ khó khi dựng thật. **Không xem hai mẫu kia trước khi nộp.**

## Miền hỗ trợ

- Trong miền: 1.440 và 390 px; năm chủ đề; giảm chuyển động; tắt JavaScript.
- **Ngoài miền:** các trang khác; dịch sang tiếng Anh.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Mở bằng một tệp, không cần máy chủ, không lỗi ở bảng điều khiển trình duyệt.
  PR #1099 đã duyệt Đạt, vào `main` qua PR ghép #1185.
- [ ] Ở 390 px không cuộn ngang; lời hứa và nút tải thấy ngay không cần cuộn.
  PR #1099 đã duyệt Đạt, vào `main` qua PR ghép #1185.
- [ ] Năm chủ đề đều đủ tương phản 4,5:1; giảm chuyển động thì đứng yên.
  PR #1099 đã duyệt Đạt, vào `main` qua PR ghép #1185.
- [ ] PR có ảnh chụp 1.440 và 390 px ở chủ đề Sáng, Giấy ấm và Tối.
  PR #1099 đã duyệt Đạt, vào `main` qua PR ghép #1185.
- [ ] Kho `Lilikan`: mọi `tools/check_*.py` đạt; PR chỉ chạm `docs/web/`.
  PR #1099 đã duyệt Đạt, vào `main` qua PR ghép #1185.
- [ ] **Người kiểm:** chọn một mẫu, hoặc nêu phần muốn ghép từ mẫu khác.
  Chủ dự án chọn mẫu sau, trước P-W07.

## Không làm

Mã cho kho web; so sánh ba mẫu.

## Bàn giao

Điền trước khi mở PR.

**Đóng phiếu (TL, 29/12):** mẫu đã vào `main` ở PR #1099, qua PR ghép #1185. Hai mục Nên sửa (câu gõ chạy trước khi khách cuộn tới; tiêu đề «Chọn màu giấy» khi tắt JavaScript) để P-W07 nhận nếu chọn mẫu này.
