# Đối chiếu mục đích · Cần xử lý: nhắc đúng việc, không thành danh sách nợ · 2027-01-01 21:31 (bổ sung)

- **Tạo lúc** 2027-01-01 21:31 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Bổ sung cho [1/1 17:15](1715-can-xu-ly.md), sửa lại kết quả của mong muốn 5 ở đó.
- **Main** 342640750113227330ff74c3c0bd586d5166ad58 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Đã bỏ qua một mâu thuẫn của một dữ kiện thì mâu thuẫn khác của chính dữ kiện đó không được báo nữa. 0 🔴, 1 🟠, 0 🟡, không có câu hỏi mới.

**Vì sao có hai bản trong ngày.** Phiên này bắt đầu lúc 16:03, được giao đúng việc này, rồi máy chạy bị khởi động lại và dừng hơn năm giờ. Trong lúc đó lượt 17:15 đã soát xong. Bản này chỉ ghi một ca lượt đó chưa thử, không chép lại phần còn lại.

**Cách kiểm.** Lõi thật trên Linux, ba ca viết thêm trong một bản sao tạm ngoài repo, gọi đúng hàm dời và cất Chương của app; bước «Bỏ qua» đặt thẳng trạng thái trong kho như bộ thử sẵn có. 26 ca sẵn có của phần này vẫn đạt (chạy ở `7d35f5ad5`; mã của phần này không đổi từ đó).

**Chưa kiểm:** không mở màn, vì hàng việc không hiện lại thì màn không có gì để xem. Mệnh đề dùng cùng cách so lý do, chỉ đọc mã, chưa thử.

## Mong muốn và hiện trạng

Chỉ ghi lại mong muốn có kết quả đổi. «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn; «Hướng xử lý» là tệp cùng tên đề ngày 20/11.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 5 | Tác giả cố ý làm khác cần bỏ qua một lần, và được nhắc lại khi căn cứ đã đổi | Hồ sơ `:256`; Hướng xử lý `:118` | **Đạt một phần** (bản 17:15 ghi «Đạt» về luật) | Căn cứ như cũ thì yên, đúng. Căn cứ đổi mà loại lý do như cũ thì cũng yên: MD-383 |

## Phát hiện

### MD-383 · 🟠 · Bỏ qua một mâu thuẫn thì mâu thuẫn mới của cùng dữ kiện cũng bị im

- **Tài liệu muốn:** «Ngoại lệ lưu lý do **và tập căn cứ** đã được tác giả xác nhận» (Hồ sơ `:256`); «Phiếu chấp nhận ghi lý do và dấu căn cứ» (Hướng xử lý `:118`).
- **Hiện đang:** lõi chỉ nhớ loại lý do, không nhớ dữ kiện mâu thuẫn với cái gì hay mất mốc nào (`n2_library/review.rs:313`). Loại lý do như cũ thì việc giữ nguyên «Đã bỏ qua». Đã thử trên lõi:

  | Thao tác | Mâu thuẫn hay mốc mất | Việc |
  |---|---|---|
  | Dời Chương 5, khoảng «chèo đò» chồng lên «buôn ghe» ở Chương 2 | Chương 2, 5 | Mở |
  | Bỏ qua, rồi dời Chương 7 ra sau Chương 10 | Thêm Chương 9, 10, với một dữ kiện khác | **Vẫn «Đã bỏ qua»** |
  | Cất Chương mở đầu của một khoảng, bỏ qua, rồi cất cả Chương kết thúc | Mất cả hai mốc | **Vẫn «Đã bỏ qua»** |
  | Lấy lại Chương mở đầu, Chương kết thúc còn cất | Mốc mất nay là mốc khác | **Vẫn «Đã bỏ qua»** |
  | Đối chứng: dời Chương 5 về chỗ cũ trước, rồi mới dời Chương 7 | Chương 9, 10 | Mở, đúng |

  P-F67 ca 7 và 14 sẽ hứa «chỉ nhắc lại khi lý do khác đi», «Chỉ báo lại khi nguồn đổi». Ở ba hàng đậm, nguồn đã đổi mà app không báo. P-G13 ca 7, 7b, 8 dùng lại hàm này cho quan hệ «đang giữ», nên sẽ có cùng lỗ hổng.
- **Tác giả gặp gì:** cố ý để Hạnh vừa chèo đò vừa buôn ghe ở Chương 2, nên bỏ qua. Tháng sau dời Chương 7 xuống, hai nghề lại chồng nhau ở Chương 9 và 10, lần này là nhầm. Cần xử lý không có gì, nên tin là lượt dời sạch. Chỉ thấy khi tình cờ mở hồ sơ Hạnh.
- **Đề xuất nhỏ nhất:** khi mở việc, lưu thêm căn cứ: mã các dữ kiện đang mâu thuẫn cùng, hoặc mốc nào đang mất. Căn cứ có **thêm** phần tử so với lúc tác giả đóng thì mở lại; bớt đi hay như cũ thì để yên. Không tính số Chương chồng nhau, để dời thêm một chỗ vẫn im như P-M69 ca 7.
  - Việc đóng trước khi có dấu này: coi như căn cứ hôm nay, để không mở lại hàng loạt.
- **Phiếu hoặc bảng phải đổi:** hợp nhất là P-G13 (`san_sang`), vì phiếu đó đang đổi `ShiftReview` thành hàm chung cho dữ kiện và quan hệ: thêm một ca cạnh ca 8. Dấu nằm trong phần kèm của việc, không cần migration. Phép so nguyên phần kèm sau khi nhập gói (P-G37, Hợp đồng) cần đọc lại khi thêm trường.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

Như bảng ở bản 17:15. Từ đó tới nay TL đã nhận MD-368, MD-369 vào P-E48 (ca 14, 14b) và MD-370 vào P-F67 (ca 14b).
