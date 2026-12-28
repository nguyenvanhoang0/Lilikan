# P-W04 · Mẫu trang chủ · Một buổi tối viết truyện

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md)

## Mục lục đọc

**6 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W04`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 81 |
| 2 | `docs/web/README.md` | dòng 36–40 | 36–40 | 106 |
| 3 | `docs/web/README.md` | dòng 44–48 | 44–48 | 119 |
| 4 | `docs/web/README.md` | dòng 52–55 | 52–55 | 84 |
| 5 | `docs/web/README.md` | dòng 59–67 | 59–67 | 104 |
| 6 | `docs/thiet-ke/van-ban/A29-Logo-Lilikan.md` | dòng 9–28 | 9–28 | 238 |

## Mục tiêu

Chủ dự án mở một tệp trên máy và điện thoại, thấy trọn một trang chủ theo ý «Một buổi tối viết truyện», đủ để chọn hoặc loại. Đây là một trong ba mẫu [P-W02](P-W02-mau-trang-chu-ke-sach.md), [P-W03](P-W03-mau-trang-chu-trang-viet.md), [P-W04](P-W04-mau-trang-chu-mot-buoi-toi.md); ba mẫu phải khác nhau rõ.

## Phạm vi sửa

`docs/web/mau/P-W04/` ở kho `Lilikan`: một tệp `index.html` tự chứa, ảnh kèm nếu có, và `ghi-chu.md`. Không sửa gì khác.

## Hợp đồng

- **Ý chính:** đi theo một tác giả từ lúc mở app tới lúc đóng máy: vào thẳng chỗ đang dở, quên tên một nhân vật, tra ra, viết tiếp, tắt máy mà chữ còn nguyên. Mỗi bước là một cảnh kèm phần app tương ứng.
- **Chuyển động duy nhất đáng nhớ:** màu nền chuyển rất chậm từ chiều sang tối khi cuộn, giữ đủ tương phản ở mọi chỗ.
- **Đủ các phần:** đầu trang; lời hứa và nút tải (ghi «Sắp có bản thử»); phần cho thấy app làm được gì với ít nhất ba tính năng; phần đổi chủ đề; phần «Truyện nằm trên máy bạn»; hỏi nhanh; chân trang.
- HTML, CSS và rất ít JavaScript viết tay; không thư viện, không gọi mạng. Phông được nhúng, hoặc dùng phông thay thế và ghi rõ.
- Chữ viết tạm nhưng đúng quy tắc nội dung. Hình app vẽ bằng HTML và CSS theo giao diện thật hoặc để khung có ghi chú, không bịa màn không có.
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
- [ ] Ở 390 px không cuộn ngang; lời hứa và nút tải thấy ngay không cần cuộn.
- [ ] Năm chủ đề đều đủ tương phản 4,5:1; giảm chuyển động thì đứng yên.
- [ ] PR có ảnh chụp 1.440 và 390 px ở chủ đề Sáng, Giấy ấm và Tối.
- [ ] Kho `Lilikan`: mọi `tools/check_*.py` đạt; PR chỉ chạm `docs/web/`.
- [ ] **Người kiểm:** chọn một mẫu, hoặc nêu phần muốn ghép từ mẫu khác.

## Không làm

Mã cho kho web; so sánh ba mẫu.

## Bàn giao

Điền trước khi mở PR.
