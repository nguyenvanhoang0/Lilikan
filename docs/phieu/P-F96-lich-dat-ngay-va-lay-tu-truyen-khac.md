# P-F96 · Lịch: «Đặt ngày cho lúc này…», và lấy lịch đã chỉnh từ Truyện khác

- **Tạo lúc** 2027-01-01 04:55 (UTC+07:00)
- **Ảnh hưởng đến** Bộ lịch, hộp chọn mẫu.
- **Bản sửa của** Không có. MD-326, MD-327 ở [đối chiếu mục đích 1/1 4:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0417-lich.md); gom một phiếu vì cùng Bộ lịch. TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md).

- **Làn** B · **Bước** Đợt 5 · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E40](P-E40-noi-man-lich.md), [P-F31](P-F31-doi-ten-thang-them-bot-thang.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F96`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/calendar/AnchorField.svelte` | dòng 85–169 | 85–169 | 177 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/commands/calendars.rs` | dòng 120–175 | 120–175 | 180 |

## Mục tiêu

Đã ghi giờ cho 40 cảnh theo Thời gian thế giới, rồi mới dựng lịch. Truyện diễn ra năm 812: đứng ở cảnh đầu, bấm «Đặt ngày cho lúc này…», ghi 15 tháng 3 năm 812 là xong. Nay phải tự tính «296010 ngày trước mốc 0». Viết tiền truyện ở cùng thế giới: lấy lịch 13 trăng đã chỉnh ở Truyện kia, không gõ lại 13 độ dài và 13 tên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca đầu ở Mục tiêu | 40 cảnh đọc theo năm 812; giờ đã ghi của cảnh không đổi; có Hoàn tác |
| 2 | Vừa chọn mẫu mà Truyện đã có cảnh ghi giờ | một bước trong chính lượt tạo lịch: «Cảnh đầu tiên là ngày nào?», bỏ qua được; tạo xong thì không hỏi nữa, nên không cần nhớ gì |
| 3 | Đã có cảnh ghi **theo lịch** này, đổi neo | luôn **giữ thời điểm**: hộp nêu «10 cảnh ghi theo lịch sẽ đổi ngày hiện», không có lựa chọn «Giữ ngày đã ghi», vì chọn vậy thì ngày vừa đặt không có tác dụng. Là ngoại lệ của P-F31 ca 9 |
| 4 | Ngày không có trong lịch (30 tháng 2), năm trước năm 1 | báo ngay ở ô; nhận năm âm |
| 5 | Ô neo bằng số ngày | còn, ở dưới cùng |
| 6 | «Lấy từ Truyện khác…» ở chỗ chọn mẫu | liệt kê Truyện có lịch: tên Truyện, tên lịch, ngày mẫu; chọn thì **chép** bậc, tên gọi, mẫu hiển thị, neo, luật nhuận và mã mẫu gốc («Dựng lại từ mẫu» vẫn chạy) thành lịch riêng |
| 7 | Sửa lịch ở Truyện này sau khi chép | Truyện kia không đổi, và ngược lại |
| 8 | Không Truyện nào có lịch; Truyện kia ở Lưu trữ | không hiện mục; có trong danh sách, ghi «Lưu trữ». Lịch đã bỏ thì không liệt kê; Truyện đang tắt Lịch thì vẫn chép được |
| 9 | Kho chỉ đọc; gửi lại cùng `op_id` | mờ kèm lý do; một lịch |

## Phạm vi sửa

`app/src/lib/features/calendar/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `crates/lilikan-core/src/modules/m05_cal/commands/` và bộ thử, `src-tauri/src/` (đăng ký), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); tệp sinh. Không migration.

## Hợp đồng

- Ca 1: đổi ngày ra phút bằng `cal_convert` rồi đặt neo bằng lệnh sẵn có; không lệnh mới.
- Ca 6: lệnh tạo lịch nhận thêm nguồn { `context_id`, `calendar_id` } thay cho mã mẫu; một lệnh đọc liệt kê lịch của các Truyện. Chép một lần, không nối hai bên.
- Chưa có trong bản thiết kế A16: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 1.100 và 1.440 px; sáu chủ đề; Telex, VNI; chuột, bàn phím.
- **Ngoài miền:** sự kiện dùng chung giữa các Truyện (Kế hoạch đợt 6); lịch ở Thư viện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tính của lịch.

## Bàn giao

Điền trước khi mở PR.
