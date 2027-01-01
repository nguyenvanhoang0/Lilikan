# Đối chiếu mục đích · Từ lúc mở app tới khi gõ được chữ đầu tiên, kể cả lần đầu dùng · 2027-01-01 21:13

- **Tạo lúc** 2027-01-01 21:13 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [31/12 19:17](../2026-12-31/1917-bat-dau-viet.md).
- **Main** 342640750113227330ff74c3c0bd586d5166ad58 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: đang viết Chương 2, mở Chương 1 để tra rồi đóng app; mở lại thì app vào Chương 1, con trỏ sẵn sàng, không nói gì, nên chữ gõ ngay đi vào nhầm Chương. 0 🔴, 1 🟠, 1 🟡, 1 câu hỏi cho chủ dự án.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900 và 1100x900, bộ lệnh mẫu: lần đầu mở app (`?vault=first-run&sample=empty`), kho trống (`?sample=empty`), kho 25 Truyện. Đóng rồi mở lại app bằng cách rời trang rồi nạp lại. Chạy năm tệp thử của giao diện cho lần đầu mở app, Viết tiếp, mở lại app, bố cục đã nhớ và mốc cũ bị hỏng (P-G40): đạt cả 108 ca.

**Chưa kiểm:** bộ thử của lõi cho Viết tiếp (chưa biên dịch xong trong lượt này), app đóng gói trên Windows, Telex và VNI thật, thời gian mở nguội, chép kho giữa hai máy thật. Các PR chưa gộp (#1706, #1698, #1797, #1876) không chạy, chỉ xem phiếu.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không lập dàn ý, và người dựng thế giới trước khi viết (Hồ sơ `:94`, `:97`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Lần đầu mở app → «Tạo nháp» → gõ | 1 lần bấm, không hộp thoại | Dòng đang gõ tụt xuống hai lần ở câu đầu (MD-382) |
| Viết dở nháp, mở lại app → gõ | 0 lần bấm, chữ nối đúng cuối câu | Không |
| Kho trống → «+ Tạo Truyện» → «Chương mới» → gõ | 2 lần bấm, không hỏi gì | Không |
| Đang viết, ra Thư viện rồi mới đóng app, mở lại | 0 lần bấm, về đúng Chương đang viết | Không |
| Viết Chương 2 → mở Chương 1 đọc lại → đóng app → mở lại → gõ | 0 lần bấm, nhưng chữ vào **Chương 1** | Có (MD-381) |
| Kho trống → «+ Tạo hồ sơ» → tên → Enter → mở lại app | 1 lần bấm; mở lại vào Thư viện, tab «Wiki 1» chọn sẵn | Không |
| Kho trống → Timeline → tạo → gõ luôn tên | Không tạo được, hộp đổi sang «Thuộc Truyện» | Có (MD-293, đang sửa ở #1706) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «00», «03», «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần về đúng bản thảo và đoạn đang dở để viết tiếp ngay | 00 `:9`; 16 `:53`; 09 `:268` | **Đạt một phần** | Đóng lúc đang ở bài đang viết: đạt. Đóng lúc đang đọc bài khác: MD-381 |
| 2 | Tác giả gặp tài liệu đang mở lỗi cần thử lại hoặc chọn tài liệu khác, để buổi viết không mất | 16 `:53` | **Đạt** | Các ca của P-G40, P-F20 |
| 3 | Tác giả vừa có ý cần gõ được dòng đầu trước khi đặt tên, rồi đặt tên hoặc đưa vào Truyện sau | 00 `:9`; 03 `:70` | **Đạt một phần** | Gõ ngay: đạt, trừ MD-382. Đưa vào Truyện: MD-294, chờ P-F08 |
| 4 | Tác giả viết tự do tạo Truyện trống cần vào viết ngay, không bị bắt lập Timeline, Wiki | Hồ sơ `:303` | **Đạt** | Hai lần bấm |
| 5 | Tác giả dựng thế giới trước cần bắt đầu khi chưa có Chương nào | Hồ sơ `:94` | **Đạt một phần** | Wiki: đạt. Timeline đầu tiên: MD-293 |
| 6 | Tác giả có truyện sẵn cần đưa từng phần vào ngay từ Thư viện trống rồi viết tiếp | 16 `:53`; LD `06:44`, `06:50` | **Chưa tới** | Gói Truyện: P-F88 hàng 21, P-A90. Word, `.md`, `.txt`: P-G35 rồi P-F66 |
| 7 | Tác giả quay lại sau khi nghỉ cần thấy đoạn dở kèm ghi chú đã để lại, để lấy lại mạch | 09 `:1093`, `:1106`; LD `01:32`, `01:69` | **Chưa tới** | Đoạn dở: đạt. Ghi chú ở Thư viện: P-F49 (#1876) |

## Phát hiện

### MD-381 · 🟠 · Tra một Chương rồi đóng app: lần sau app vào Chương vừa tra, và coi đó là chỗ đang viết

- **Tài liệu muốn:** «Khi tác giả trở lại truyện đang viết, Lilikan đưa họ về bản thảo và đoạn đang dở» (00 `:9`). «Khi khởi động, dùng đích Viết tiếp hợp lệ» (16 `:53`), là «lần sửa đã ghi bền gần nhất» (09 `:268`).
- **Hiện đang:**
  - Viết Chương 2, chữ đã lưu. Mở Chương 1 từ trang Truyện hoặc bằng Mở nhanh: Chương 1 thay chỗ Chương 2 trong tab. Đóng app, mở lại: vào Chương 1, con trỏ ở vùng viết, không có câu nào nói Chương 2 mới là bài đang dở. Gõ «chen» thì Chương 1 thành «Chữ của Chương một.chen».
  - Nút «Trở lại vùng viết» cũng ghi «Chương 1»: lúc mở app, nơi đang viết được đặt theo khung mở lại (`App.svelte:1636`), không theo điểm Viết tiếp.
  - Chưa gõ thì dòng «Viết tiếp» ở Thư viện vẫn đúng. Gõ một chữ ở bài vừa tra là dòng đó đổi sang bài ấy, và không còn chỗ nào chỉ về bài đang dở.
  - Việc này mới có từ khi P-E68 gộp. Trước đó app vào bài đang viết. Người làm đã hỏi ở Bàn giao (P-E68 `:119`); lượt duyệt trả lời là đúng Bất biến 1 của phiếu (`:37`), câu đóng phiếu không nhắc tới.
- **Tác giả gặp gì:** tối qua viết dở Chương 80, trước khi tắt máy mở Chương 12 xem lại một chi tiết. Sáng nay mở app, con trỏ nhấp nháy, gõ luôn như mọi hôm: câu mới nằm trong Chương 12, có thể là Chương đã đăng.
- **Phiếu đang chờ không phủ:** P-F39 hàng 11b (`:77`) thêm «← Về Chương 80 đang viết» khi mở Chương khác, nhưng chỉ nói trong một lần mở app. Mở lại app thì nơi đang viết đã thành Chương 12, nên dòng đó không có gì để trỏ về.
- **Đề xuất nhỏ nhất:** thêm một ca vào P-F39 cạnh 11b: mở lại app vào một bài khác với điểm Viết tiếp thì dòng «← Về Chương 80 đang viết» hiện ngay từ đầu, và «Trở lại vùng viết» trỏ về Chương 80, tới khi tác giả gõ ở Chương 12. Ca này cần có dù câu hỏi bên dưới được trả lời thế nào: bài đang viết vẫn có thể nằm ở một tab khác.
- **Phiếu hoặc bảng phải đổi:** P-F39, đang `san_sang`, chưa ai nhận.
- **Ai quyết:** TL thêm ca; mở thẳng vào đâu thì chủ dự án (câu hỏi bên dưới).

### MD-382 · 🟡 · Nháp mới: câu đầu hiện thêm bằng chữ lớn phía trên và đẩy dòng đang gõ xuống hai lần

- **Tài liệu muốn:** với ý tưởng mới, «vào vùng viết và nhập được dòng đầu» (03 `:70`); người viết rồi sửa cần «Không làm phiền khi viết» (Hồ sơ `:97`).
- **Hiện đang:** nháp chưa đặt tên lấy câu đầu làm tên mờ, đúng thiết kế (A3 `:182`). Nhưng tên lấy tới 80 ký tự (`draft-text.ts:6`), vẽ bằng cỡ tiêu đề và được xuống dòng, lại đổi theo từng phím. Gõ một câu mở đầu dài bình thường: ở ký tự 39 dòng đang gõ tụt 42 px, ở ký tự 78 tụt thêm 42 px. Gõ xong, ba dòng chữ lớn lặp lại câu vừa viết, hết giữa câu «…và Hạnh ngồi». Ở 1100 px cũng tụt tổng cộng 84 px. Chương thì không bị: dòng gõ đứng yên.
- **Tác giả gặp gì:** đúng ở câu đầu tiên của bản thảo đầu tiên, mắt đang theo con trỏ thì dòng chữ nhảy đi, hai lần. Mẫu ở thiết kế là «Chiều nay nước lên…», ngắn nên không lộ ra.
- **Đề xuất nhỏ nhất:** tên mờ luôn nằm trên một dòng, dài thì cắt bằng «…»; tên tác giả tự đặt thì vẫn xuống dòng như nay. Thêm ca: gõ câu đầu 120 ký tự, vị trí của đoạn đầu không đổi.
- **Phiếu hoặc bảng phải đổi:** P-F94 cạnh hàng 26, cùng chuyện dòng đầu thay tên và cùng thư mục `app/src/app/`.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Đang viết Chương 80, mở Chương 12 chỉ để xem rồi đóng app. Lần sau mở app thì vào đâu?** Nay vào Chương 12 (P-E68, «mở lại đúng như lúc đóng»); 16 `:53` và 00 `:9` nói vào bài đang viết. **Đề xuất:** vào Chương 80, và vẫn giữ tab Chương 12 bên cạnh. Ai muốn tự chọn thì đã có công tắc «Khôi phục tab khi mở lại»: tắt thì app vào bài đang viết, nhưng mất các tab.

## Mục cũ của việc này

- **MD-01**, **MD-02**, **MD-03**, **MD-185**, **MD-186**: vẫn đạt trong phần thử được trên bộ lệnh mẫu.
- **MD-292** 🟠: còn trên `main`. P-F88 hàng 21 ở #1706; phần chọn thư mục gói ở P-A90 (#1698).
- **MD-293** 🟠: còn trên `main`, thử lại ra đúng như lượt trước. P-F88 hàng 22 ở #1706.
- **MD-294** 🟡: còn trên `main` (`draft-moves.ts:64`). P-F08 ca 5g, phiếu đang chờ P-G44 và P-T25.

Dòng «Viết tiếp» ở Thư viện không nói Chương thuộc Truyện nào: đã có HD-453, P-F97 hàng 9, nên không ghi lại.

Cập nhật ở sổ: MD-379 ghi `TL nhận` theo P-F94 hàng 31; ba câu hỏi 01/01 0817, 0914, 1115 ghi trả lời của chủ dự án lúc 20:08 (#1884).
