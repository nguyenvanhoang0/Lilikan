# P-W04 · Mẫu trang chủ · Một buổi tối viết truyện

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 4, 6, 9, 12.

- **Làn** W · **Bước** Web đợt 1 (1a) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-W07](P-W07-trang-chu.md)

## Mục lục đọc

**7 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W04`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 9–11 | 9–11 | 81 |
| 2 | `docs/web/README.md` | dòng 37–41 | 37–41 | 106 |
| 3 | `docs/web/README.md` | dòng 45–49 | 45–49 | 163 |
| 4 | `docs/web/README.md` | dòng 53–56 | 53–56 | 84 |
| 5 | `docs/web/README.md` | dòng 60–68 | 60–68 | 105 |
| 6 | `docs/thiet-ke/van-ban/A29-Logo-Lilikan.md` | dòng 9–28 | 9–28 | 238 |
| 7 | `app/src/lib/ui/token/tokens.css` | dòng 82–230 | 82–230 | 425 |

## Mục tiêu

Chủ dự án mở một tệp trên máy và điện thoại, thấy trọn một trang chủ theo ý «Một buổi tối viết truyện», đủ để chọn hoặc loại. Đây là một trong ba mẫu [P-W02](P-W02-mau-trang-chu-ke-sach.md), [P-W03](P-W03-mau-trang-chu-trang-viet.md), [P-W04](P-W04-mau-trang-chu-mot-buoi-toi.md); ba mẫu phải khác nhau rõ.

## Phạm vi sửa

`docs/web/mau/P-W04/` ở kho `Lilikan`: một tệp `index.html` tự chứa, ảnh kèm nếu có, và `ghi-chu.md`. Không sửa gì khác.

## Hợp đồng

- **Ý chính:** đi theo một tác giả từ lúc mở app tới lúc đóng máy: vào thẳng chỗ đang dở, quên tên một nhân vật, tra ra, viết tiếp, tắt máy mà chữ còn nguyên. Mỗi bước là một cảnh kèm phần app tương ứng; cảnh tra tên dùng Tìm kiếm trong bản văn, không vẽ Wiki như phần đã có.
- **Chuyển động duy nhất đáng nhớ:** màu nền đi từ chiều sang tối khi cuộn. Mỗi cảnh có nền riêng, đục, với màu chữ riêng; chỉ dải **không có chữ** giữa hai cảnh mới chuyển màu, vì ở khoảng giữa cả chữ sáng lẫn chữ tối đều dưới 4,5:1. Khách đang ở Tối thì chỉ đổi nhẹ trong tông tối.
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
  PR #1102 đã duyệt Đạt, chủ dự án chốt gộp 29/12 14:26.
- [ ] Ở 390 px không cuộn ngang; lời hứa và nút tải thấy ngay không cần cuộn.
  PR #1102 đã duyệt Đạt, chủ dự án chốt gộp 29/12 14:26.
- [ ] Năm chủ đề đều đủ tương phản 4,5:1; giảm chuyển động thì đứng yên.
  PR #1102 đã duyệt Đạt, chủ dự án chốt gộp 29/12 14:26.
- [ ] PR có ảnh chụp 1.440 và 390 px ở chủ đề Sáng, Giấy ấm và Tối.
  PR #1102 đã duyệt Đạt, chủ dự án chốt gộp 29/12 14:26.
- [ ] Kho `Lilikan`: mọi `tools/check_*.py` đạt; PR chỉ chạm `docs/web/`.
  PR #1102 đã duyệt Đạt, chủ dự án chốt gộp 29/12 14:26.
- [ ] **Người kiểm:** chọn một mẫu, hoặc nêu phần muốn ghép từ mẫu khác.
  Chủ dự án chọn mẫu sau, trước P-W07.

## Không làm

Mã cho kho web; so sánh ba mẫu.

## Bàn giao

Điền trước khi mở PR.

**Đóng phiếu (TL, 29/12):** mẫu đã gộp vào `main` ở PR #1102. Chọn mẫu nào là việc của chủ dự án, ghi ở P-W07.
