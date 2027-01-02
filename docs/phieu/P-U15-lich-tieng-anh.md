# P-U15 · Lịch ở Truyện tiếng Anh: tên bậc, thứ, tháng và cả nhãn ngày đều là tiếng Anh

- **Tạo lúc** 2027-01-02 14:35 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, giao diện tiếng Anh.
- **Bản sửa của** Không có. TL sửa 2/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1330.md). Mục 5. Câu cho TL ở [#1983](https://github.com/nguyenvanhoang0/Lilikan/pull/1983). TL sửa 2/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1530.md), mục 4, 8, 9.

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-U06](P-U06-chu-do-loi-sinh-theo-ngon-ngu.md); **Mở khóa** [P-U10](P-U10-soat-giao-dien-tieng-anh.md)

## Mục lục đọc

**2 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U15`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m05_cal/label.rs` | dòng 1–140 | 1–140 | 611 |
| 2 | `docs/phieu/P-G10-nhan-lich-dung-nam-dung-ten-bac.md` | dòng 24–50 | 24–50 | 319 |

## Mục tiêu

Truyện viết bằng tiếng Anh, tạo lịch từ mẫu: ô ngày ghi «Monday, 5 March 812». Nay tên là tiếng Việt; chỉ dịch tên thì ra «January year 812» và «Monday, 05/03/0812», người đọc kiểu Mỹ hiểu là 3 tháng 5.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo lịch từ mẫu ở Truyện tiếng Anh | tên bậc, thứ, tháng tiếng Anh |
| 2 | Nhãn ngày, tháng, năm ở mọi nơi đọc nhãn | «Monday, 5 March 812», «March 812», «812»; không dạng số có gạch chéo |
| 3 | «trước mốc», «nhuận», khoảng thời gian | theo **ngôn ngữ của lịch** như cả nhãn; một nhãn không lẫn hai thứ tiếng. Chữ của màn quanh nhãn vẫn theo giao diện |
| 4 | Lịch đã có từ trước; đổi ngôn ngữ của Truyện sau khi có lịch | giữ nguyên chữ; lịch cũ là tiếng Việt |
| 5 | «Dựng lại từ mẫu» | giữ ngôn ngữ của lịch |
| 6 | Mẫu Âm dương tiếng Anh, đổi «month» thành «moon» | tên tháng đổi theo như [P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) ca 4: phép so tên của mẫu nhận cả hai bộ |
| 7 | Tác giả tự đặt tên bậc, tên tháng | giữ đúng chữ tác giả |
| 8 | Sao lưu, phục hồi, nhập gói; gói từ bản trước | lịch giữ ngôn ngữ; gói cũ vắng trường thì là tiếng Việt |
| 9 | Lịch ở Truyện tiếng Việt | y như nay |
| 10 | Truyện tiếng Nhật, tiếng Pháp | bản Anh, như P-U06 ca 1 |
| 11 | Can chi ở lịch Âm dương tiếng Anh | phiên âm quen dùng: «Jiazi», không «Giáp Tý» |
| 12 | Mẫu «Không năm» quá một nghìn ngày; tháng nhuận; khoảng thời gian | «Day 1,234»; «Leap Month Three»; «1 hour», «4 hours» |
| 13 | Giao diện tiếng Anh, Truyện tiếng Việt (P-U06 đã ghép «trước mốc», «nhuận» theo ngôn ngữ **giao diện**) | nhãn trọn tiếng Việt: bỏ tham số ngôn ngữ giao diện mà P-U06 thêm ở lệnh đọc nhãn, đọc ngôn ngữ của lịch |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (`label.rs`, mẫu `templates.json`) và bộ thử; `docs/phat-trien/hop-dong/` (hợp đồng đọc Lịch, phiếu cho phép); `app/src/lib/features/calendar/`, `app/src/lib/features/world-time/`, `app/tests/`; tệp sinh.

## Hợp đồng

- Thứ tự chữ nay nằm cứng ở `DATES` (`label.rs`): thêm một cột tiếng Anh, chọn theo ngôn ngữ của lịch.
- Ngôn ngữ của lịch lấy từ Truyện **lúc tạo lịch** và lưu cùng lịch. Lưu ở **một cột mới của `cal_calendars`**, một migration ở thư mục của Lịch (phiếu cho phép), vắng thì là tiếng Việt. Không để trong `display`: lược đồ không cho khóa thêm, và lõi nhận ra lịch mẫu bằng cách so nguyên cả `display`. Phần gói của Lịch mang theo cột này.
- Dùng tệp chữ hai cột Việt, Anh của P-U06, không mở tệp thứ hai.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** ngôn ngữ thứ ba; cách ghi ngày do tác giả tự đặt (đợt 6).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Soát bố cục màn Lịch ở tiếng Anh ([P-U10](P-U10-soat-giao-dien-tieng-anh.md)).

## Bàn giao

Điền trước khi mở PR.
