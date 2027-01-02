# Đối chiếu mục đích · Từ lúc mở app tới khi gõ được chữ đầu tiên, kể cả lần đầu dùng · 2027-01-02 22:22

- **Tạo lúc** 2027-01-02 22:22 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ năm của việc này; lượt trước là [01/01 21:13](../2027-01-01/2113-bat-dau-viet.md).
- **Main** 5c05bedb8857864978034f7b8ae13d0778e9b2bb · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất, chưa vào `main`: ở #1924 (P-F39), bản thảo mở bằng «Viết từ ý này» bị coi là mở để xem; đóng app rồi mở lại thì vào Chương cũ, chữ gõ ngay nằm trong Chương cũ. #1924 đang ở đợt gộp #2042, nên xem trước khi gộp. 0 🔴, 1 🟠, 1 🟡, không có câu hỏi mới.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900, bộ lệnh mẫu: lần đầu mở app, kho trống, kho 25 Truyện. Chạy thêm nhánh #1924 (`4b6c37acd`) cạnh `main` để so cách mở lại app. Đóng rồi mở lại app bằng cách nạp lại trang không kèm địa chỉ bài. Bảy tệp thử của giao diện cho lần đầu mở app, mở lại app, Viết tiếp, bố cục đã nhớ, bản thảo và «Viết từ ý này»: đạt cả 161 ca. Bộ thử của lõi lọc theo `resume`, `draft`, `first_line`, `continue`: đạt 377 ca, 1 ca bỏ qua sẵn. Lượt trước chưa chạy được phần lõi này.

**Chưa kiểm:** app đóng gói trên Windows, Telex và VNI thật, thời gian mở nguội, chép kho giữa hai máy thật. #2042 mới đọc mã, chưa chạy. #2017 (P-F66), #1876 (P-F49) chỉ xem phiếu.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không lập dàn ý, và người dựng thế giới trước khi viết (Hồ sơ `:94`, `:97`).

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Lần đầu mở app → «Tạo nháp» → gõ → mở lại app → gõ tiếp | 1 lần bấm; mở lại thì chữ nối đúng cuối câu | Dòng đang gõ vẫn tụt 84 px ở câu đầu dài (MD-382) |
| Kho trống → «+ Tạo Truyện» → «Chương mới» → gõ | 2 lần bấm, không hỏi gì | Không |
| Chương 25 đoạn, sửa ở đoạn 10 → mở lại app → gõ | 0 lần bấm, chữ vào đúng chỗ con trỏ cũ | Không |
| Kho trống → Ý tưởng → ghi ý → «Viết từ ý này» → gõ | 4 lần bấm, tính cả Ctrl+Enter | Không, trên `main`. Ở #1924: MD-460 |
| Kho trống → Timeline → «+ Timeline» → gõ luôn tên → Enter | 2 lần bấm rồi Enter | Không. MD-293 đã hết |
| Kho trống → «Đã có Truyện ở máy khác?» → «Nhập gói của một Truyện…» | 2 lần bấm tới màn Nhập gói | Không. MD-292 đã hết |
| Đang viết Chương → Ctrl+N → gõ liền | 1 phím tắt | Có khi mất chữ đầu (MD-461) |
| Bấm Ctrl+N ba lần không gõ gì | vẫn một bản thảo trống | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «00», «03», «05», «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần về đúng bản thảo và đoạn đang dở để viết tiếp ngay | 00 `:9`; 16 `:53`; 05 `:71` | **Đạt một phần** | Đóng lúc đang ở bài đang viết: đạt. Đóng lúc đang xem bài khác: MD-381, đã hết ở #1924 |
| 2 | Tác giả gặp tài liệu đang mở lỗi cần thử lại hoặc chọn tài liệu khác, để buổi viết không mất | 16 `:53` | **Đạt** | `startup`, `resume`, `resume-reopen` |
| 3 | Tác giả vừa có ý cần gõ được dòng đầu trước khi đặt tên, rồi đưa vào Truyện sau | 00 `:9`; 03 `:70`; LD `01:157` | **Đạt một phần** | MD-460, MD-461, MD-382; gọi tên lúc dời: MD-294 |
| 4 | Tác giả viết tự do tạo Truyện trống cần vào viết ngay, không bị bắt lập Timeline, Wiki | Hồ sơ `:303` | **Đạt** | Hai lần bấm |
| 5 | Tác giả dựng thế giới trước cần bắt đầu khi chưa có Chương nào | Hồ sơ `:94`; 16 `:70` | **Đạt một phần** | Từ Thư viện: hồ sơ, Timeline đều được. Trang Truyện chưa có lối tới Wiki: P-F41, P-K55 hàng 3. Truyện chưa đặt tên thì ô «Thuộc về» trống: P-K42 hàng 6 |
| 6 | Tác giả có truyện sẵn cần đưa từng phần vào ngay từ Thư viện trống rồi viết tiếp | 16 `:53`; LD `06:44`, `06:50` | **Đạt một phần** | Gói Truyện: có lối vào. Word, `.md`, `.txt`: P-F66 (#2017) |
| 7 | Tác giả quay lại sau khi nghỉ cần thấy đoạn dở kèm ghi chú đã để lại, để lấy lại mạch | LD `01:32`, `01:69` | **Chưa tới** | Đoạn dở: đạt. Ghi chú: P-F49 (#1876) |

## Phát hiện

### MD-460 · 🟠 · #1924: «Viết từ ý này» rồi đóng app, lần sau app vào Chương cũ

- **Tài liệu muốn:** «Khi ý tưởng vừa xuất hiện, tác giả có thể bắt đầu một bản thảo mới» (00 `:9`). P-F38 `:30`: nút này mở một bản thảo mới, con trỏ ở cuối, sẵn sàng viết.
- **Hiện đang, ở nhánh #1924:**
  - Viết Chương 1, về Thư viện, mở một ý, bấm «Viết từ ý này». Bản thảo mới mở ra, trên đầu có «← Về Chương 1 đang viết», như khi mở một Chương chỉ để xem.
  - Đóng app lúc chưa gõ thêm, mở lại: vào **Chương 1**, không nhắc tới bản thảo mới. Gõ « GÕ NGAY.» thì Chương 1 thành «Chữ của Chương một. GÕ NGAY.». Thử hai lần đều vậy.
  - «Chương mới» và Ctrl+N thì đúng: mở lại vẫn vào bài vừa tạo. Trên `main` hôm nay, «Viết từ ý này» cũng đúng. Đã gõ thêm và đã lưu thì #1924 cũng vào đúng bản thảo mới.
- **Nguyên nhân:** `App.svelte` đánh dấu bài vừa tạo bằng `freshDoc` ở hai lối, tạo Chương (`:264`) và tạo nháp (`:1141`). «Viết từ ý này» đổi thẳng địa chỉ (`IdeaDraft.svelte`, hàm `open`), không qua hai lối đó, nên `keepSpace` (`:446–455`) ghi nó là bài thay chỗ tạm. Nhánh #2042 (`a92eb1dc7`) có cùng đoạn mã, `:461–466`.
- **Tác giả gặp gì:** tối viết xong Chương 80, mở ý về một cảnh mới, bấm «Viết từ ý này», đọc lại rồi tắt máy. Sáng mở app, con trỏ nhấp nháy ở cuối Chương 80, câu đầu của cảnh mới được gõ vào đó. Đây đúng là lỗi mà ca 11d sinh ra để chặn (MD-381), ở chiều ngược lại.
- **Không trái chốt:** chủ dự án chốt 1/1 22:39 cho bài mở **chỉ để xem**. Người làm đã tách «Chương mới» ra (P-F39 trên nhánh, `:183`), chưa kể lối này.
- **Đề xuất nhỏ nhất:** «Viết từ ý này» cũng đánh dấu bài vừa tạo trước khi mở. Thêm một ca thử cạnh ca 11d: viết Chương 1, «Viết từ ý này», không gõ, mở lại app thì vào bản thảo đó và không có «← Về Chương 1 đang viết».
- **Phiếu hoặc bảng phải đổi:** P-F39 ca 11d; sửa trong #1924 hoặc #2042 trước khi gộp, không kịp thì P-F94.
- **Ai quyết:** TL.

### MD-461 · 🟡 · Ctrl+N rồi gõ liền: chữ đầu của ý mới mất, không báo

- **Tài liệu muốn:** với ý tưởng mới, «vào vùng viết và nhập được dòng đầu», và «ghi số thao tác và thời điểm gõ đầu tiên» (03 `:70`). P-F38 ca 8 và P-F11 ca 1 đã đòi điều này cho «Viết từ ý này» và ô ghi ý («không mất từ đầu»); Ctrl+N chưa có ca nào.
- **Hiện đang:** đang viết Chương, bấm Ctrl+N. Sau 5 đến 10 ms vùng viết cũ mất con trỏ; tới khi bản thảo mới nhận được chữ thì phím gõ rơi vào chỗ trống. Chữ không lọt vào Chương cũ. Ở giữa, app lưu, khép phiên, tạo bài, rồi đọc và mở bài lần lượt (`App.svelte`, `newDraft`).

| Mỗi lệnh của lõi mất | Gõ được sau | Phím đầu sau 60 ms | Sau 120 ms | Sau 200 ms |
|---|---|---|---|---|
| gần 0 ms (bộ mẫu) | 81 ms | đủ chữ | đủ chữ | đủ chữ |
| 10 ms | 122 ms | «ạnh giấu lá thư.» | đủ chữ | đủ chữ |
| 30 ms | chưa đo | «ạnh giấu lá thư.» | «ạnh giấu…» | «ạnh giấu…» |
| 40 ms | 296 ms | chưa thử | chưa thử | chưa thử |

- **Giới hạn của số đo:** độ trễ của lệnh là giả lập, giao diện chạy bản phát triển. Chưa biết lệnh thật mất bao lâu trên Windows; máy nhanh có thể không gặp.
- **Tác giả gặp gì:** đang viết thì nảy ra một ý, Ctrl+N rồi gõ liền «Hạnh giấu lá thư». Máy chậm hay ổ bận thì bản thảo bắt đầu bằng «ạnh». Tác giả thấy ngay, nhưng phải quay lại sửa đúng lúc cần giữ mạch.
- **Đề xuất nhỏ nhất:** thêm một dòng cho Người kiểm ở P-C30: trên Windows, kho lớn, đang viết bấm Ctrl+N rồi gõ liền bằng Telex, mười lần. Có lần mất chữ thì mới viết phiếu giữ phím gõ trong lúc chờ.
- **Phiếu hoặc bảng phải đổi:** P-C30.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

- **MD-292** 🟠: đã sửa. «Đã có Truyện ở máy khác?» có «Nhập gói của một Truyện…» (P-F88 hàng 21, P-A90). Chọn gói thật từ USB chưa thử.
- **MD-293** 🟠: đã sửa (P-F88 hàng 22). Mở hộp là con trỏ ở ô Tên, chọn sẵn «Độc lập».
- **MD-294** 🟡: còn trên `main`, hộp vẫn ghi «Dời «Chưa đặt tên» vào Truyện». P-F08 ca 5g.
- **MD-381** 🟠: còn trên `main`. Ở #1924 thì đúng: mở Chương 1 để xem rồi đóng app, mở lại vào Chương 2.
- **MD-382** 🟡: còn trên `main`, đoạn đầu dời từ y 232 xuống 316. P-F94 hàng 34.
- **MD-01**, **MD-02**, **MD-03**, **MD-04**, **MD-185**, **MD-186**: không thấy quay lại trong phần thử được trên bộ lệnh mẫu.

Cập nhật ở sổ: MD-292, MD-293 ghi đã sửa; MD-381 ghi P-F39 ca 11d đến 11g ở #1924; MD-458, MD-459 ghi nơi TL đã nhận (#2043).
