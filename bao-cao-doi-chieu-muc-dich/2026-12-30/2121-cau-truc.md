# Đối chiếu mục đích · Truyện, Quyển, Chương, bản thảo: tạo, dời, gom, đánh số · 2026-12-30 21:21

- **Tạo lúc** 2026-12-30 21:21 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [29/12 20:12](../2026-12-29/2012-cau-truc.md).
- **Main** 2ee5105146ed12745214d87100eb43cceacf7e01 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Truyện chưa chia Quyển nay xếp lại được thứ tự Chương (MD-17 đã sửa). Chỗ lệch nặng nhất còn chưa ai nhận: Truyện đã chia Quyển mà bấm «Chương mới» ở trang Truyện thì Chương nằm ngoài mọi Quyển, không báo gì. 0 🔴, 3 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Màn chạy trên `main`, Chromium 1440x900, bộ lệnh mẫu. Ca cắt cảnh của MD-194 chạy trên lõi thật (Linux) bằng hai ca thử tạm ngoài repo. `main` sau đó lên c24fe5ae, chỉ đổi phiếu và kế hoạch.

**Chưa kiểm:** app đóng gói trên Windows; dời Chương đã đăng trên màn thật; kho lớn; các PR chưa gộp (#1296 của P-A96, #1387 của P-F18).

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS») và người dựng thế giới trước, có Quyển trước khi có Chương (HS `:94`).

| Đường đi | Số lần bấm | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Truyện 12 Chương, chưa có Quyển: đưa Chương 9 lên sau Chương 3 | 6, hoặc kéo | Không; lượt trước không làm được |
| Đã có Quyển 1, Quyển 2: viết thêm ba Chương từ nút «Chương mới» của trang Truyện | 1 mỗi Chương | Có: cả ba nằm ngoài Quyển (MD-192); gom lại mất thêm 3 |
| Có Quyển «Thời loạn», chưa có Chương: viết Chương đầu từ trang Truyện | 1 | Có: trang Quyển vẫn ghi «0 Chương» (MD-192) |
| Lập trước ba Chương có tên trong Quyển 1 | 9 | Không |
| Đưa một bản thảo hay một Chương sang Truyện khác | không làm được | Có: hộp Dời chỉ sang một lệnh không có (MD-193) |
| Chuyển một cảnh đã viết sang Chương khác | cắt, dán | Có: cảnh thành «Cần gắn lại» (MD-194) |
| Lưu trữ một Chương từ trang Quyển | 2 | Không; có Hoàn tác, số phía sau tính lại |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «TH» là Tổng hợp quyết định đã chốt; «LD» là Lilikan-doc `nghien-cuu/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả viết theo mạch, lúc bắt đầu, cần gõ ngay vào một nháp hay Chương mà không phải dựng cấu trúc, để không đứt mạch | HS `:303` (CFG-01); TH `:87` | **Đạt** | Một lần bấm |
| 2 | Tác giả có hàng chục nháp cần đưa cả loạt vào Truyện và xếp theo ý mình, để nháp rời thành truyện | HS `:264` (Ca B), `:306` | **Chưa tới** ở màn | Lõi xong (P-A97, #1353). Màn: P-F08, chờ P-T25 |
| 3 | Tác giả sửa bản thảo cần đổi chỗ Chương, xem trước số đổi và hoàn tác, để thử trật tự khác | LD `06:56`; HS `:138-140`; 16 `:123` | **Đạt một phần** | Đổi chỗ một Chương: đạt (P-F06). Nhiều Chương: P-E91. Hoàn tác sau 8 giây: P-F74. Chương mới cuối Quyển: P-A96 |
| 4 | Tác giả sửa bản thảo cần chuyển một cảnh đã viết sang Chương khác mà cảnh và liên kết đi theo, để đổi nhịp và góc nhìn | HS `:142`, `:164` | **Thiếu** | MD-194 |
| 5 | Tác giả chia truyện thành nhiều Quyển cần Chương viết thêm nằm đúng Quyển đang viết, để Quyển là một đơn vị trọn | TH `:115`; `docs/phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md:71` («đích rõ ràng») | **Sai** ở trang Truyện | MD-192 |
| 6 | Tác giả có nhiều Truyện cần sao một bản thảo sang nơi khác mà bản gốc còn nguyên, để dùng lại phần đã viết | 09 `:216` (LIB-07, Cơ bản), `:238`; TH `:205` (AC-03) | **Thiếu** | MD-193 |
| 7 | Tác giả đăng kỳ cần thêm ngoại truyện mà số Chương chính không nhảy, và biết Chương đã đăng với số mấy | TH `:310`; đặc tả 02/12 `:77-78` | **Chưa tới** | P-F13. Số lúc đăng: xem «Đã có nơi ghi» |

## Phát hiện

### MD-192 · 🟠 · «Chương mới» ở trang Truyện đặt Chương ra ngoài mọi Quyển mà không báo

- **Tài liệu muốn:** «Tạo Chương là lệnh riêng với đích rõ ràng» (đặc tả màn đã chốt `:71`). Thiết kế nói cụ thể hơn: «+ Chương» ở đầu trang Truyện đặt Chương vào **cuối Quyển cuối cùng**, chưa có Quyển thì mới để trong mạch, và báo «Đã tạo Chương N cuối Quyển 2» (`docs/thiet-ke/bang/A0-Trang-tong.dc.html:5319`, `:5327`, nút ở `:5461`).
- **Hiện đang:**
  - Nút luôn gửi «không Quyển» (`app/src/lib/features/library/StoryPage.svelte:479`), dù Truyện đã chia Quyển.
  - Đi thử: Quyển 1 có Chương 1–3, Quyển 2 có 4–5. Bấm «Chương mới» ba lần, mỗi lần gõ một câu. Chương 6, 7, 8 đều ở khối «Chương ngoài Quyển»; trang Quyển 2 vẫn ghi «2 Chương».
  - Lúc tạo không có thông báo. Trang viết ghi «Mùa gió chướng · Chương 6», không nói Chương ở ngoài Quyển.
- **Phiếu đang chờ không phủ:** P-A96 ca 4 giữ nguyên chỗ đặt ở lõi khi không chọn Quyển, và chỉ báo khi có Chương khác đổi số. P-E82 `:55` chỉ đổi nút này thành nút phụ. P-E85 đặt đúng Quyển, nhưng chỉ khi tạo từ cuối một Chương.
- **Tác giả gặp gì:** đang viết Quyển 2, sáng nào cũng mở Truyện từ Kệ rồi bấm nút to nhất ở đầu trang. Sau hai tuần, Quyển 2 có 2 Chương còn mười Chương mới nằm ngoài. Xuất Quyển 2 gửi người đọc thử thì thiếu cả mười; cất Quyển 2 thì mười Chương ấy ở lại mạch truyện. Người dựng thế giới trước cũng gặp ngay ở Chương đầu tiên.
- **Đề xuất nhỏ nhất:** Truyện có Quyển thì nút này gửi Quyển cuối trong danh sách, và nhãn nói rõ nơi đến: «Chương mới · Quyển 2». Chưa có Quyển thì như nay. Vẫn cần tạo Chương ngoài Quyển thì có nút «+ Chương ngoài Quyển» ở chính khối đó. Không sửa lõi.
- **Phiếu hoặc bảng phải đổi:** một phiếu giao diện cỡ S, làm được ngay sau #1296 mà không chờ P-T25; hoặc thêm một ca vào P-E82, nhưng phiếu đó đang tạm giữ. A21 mục 2 chưa vẽ nút này.
- **Ai quyết:** TL, vì thiết kế đã có.

### MD-193 · 🟠 · Hộp Dời chỉ sang «Sao chép ở bản thảo», nhưng app không có lệnh đó

- **Tài liệu muốn:** «Dời hoặc sao Doc» là Cơ bản (09 `:216`); Sao chép «tạo Doc mới với ID và dấu nguồn» ở đích được chọn (09 `:238`); ca nghiệm thu «Sao chép Doc vào Story khác» (TH `:205`). Thiết kế có ba cách: Dời, Sao chép, Liên kết trích dẫn (`docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md:153`).
- **Hiện đang:**
  - Hộp «Dời Chương» ghi: «Dời sang Truyện khác dùng Sao chép ở bản thảo.» (`app/src/lib/features/structure/vi.json:107`).
  - Mở ⋯ của bản thảo trong Soạn thảo chỉ có «Sao chép Markdown», «Sao chép văn bản thuần», «Tạo Chương từ bản thảo…». Dòng bản thảo ở trang Truyện, trang Quyển chỉ có «Tạo Chương…», «Lưu trữ». Lõi cũng không có lệnh sao Doc (`docs/phat-trien/hop-dong/lenh_nen_v0.toml`).
  - P-B60 `:42` để Sao chép lại vì «lõi chưa có», «không để nút chết». Từ đó chưa phiếu nào nhận, kế hoạch đợt 5 và 6 cũng không có. P-A97 `:80` để «dời sang Truyện khác» ngoài miền.
- **Tác giả gặp gì:** viết một ngoại truyện trong «Mùa gió chướng», giờ muốn tách thành Truyện riêng. Mở «Dời…», đọc câu trên, đi tìm «Sao chép» ở bản thảo. Thấy «Sao chép văn bản thuần», bấm, dán sang Truyện kia, và mất chữ nghiêng, lịch sử, dấu nguồn. Người dùng khác thì tìm mãi không ra. Người muốn viết thử một hướng khác cho một nháp mà giữ bản cũ cũng chỉ có lối này.
- **Đề xuất nhỏ nhất:** sửa câu ngay: «Chương chỉ dời trong Truyện này.» Sau đó một lệnh lõi «Sao chép bản thảo» sang Thư viện, Truyện hay Quyển: Doc mới, chữ của bản đang xem, dấu nguồn, không mang liên kết của Truyện cũ. Màn thêm một lựa chọn vào hộp của P-B60. Liên kết trích dẫn để sau.
- **Phiếu hoặc bảng phải đổi:** câu chữ vào P-A96 (đang mở, cùng thư mục `structure/`) hoặc P-F74; phiếu lõi cỡ S đến M; màn ở P-F08.
- **Ai quyết:** TL.

### MD-194 · 🟠 · Chuyển một cảnh đã viết sang Chương khác thì cảnh và liên kết tên trong đó đứt, chưa phiếu nào nhận

- **Tài liệu muốn:** «Chuyển cảnh giữa chương» là việc «Thường trong biên tập cấu trúc» (HS `:142`). «Lệnh chuyển phần đã neo cùng văn bản có xem trước» (HS `:164`; `docs/hien-hanh/Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md:38`, `:159`).
- **Hiện đang:**
  - Không có lệnh nào; lối duy nhất là cắt rồi dán.
  - Chạy trên lõi thật: một cảnh gắn vào đoạn văn, cắt đoạn đó khỏi Chương này, dán nguyên chữ (giữ cả ID đoạn) vào Chương kia. Cảnh thành «Cần gắn lại», thêm một việc trong Cần xử lý. Đoạn có hai tên đã xác nhận: Chương nhận có 0 liên kết, Chương cũ cũng 0.
  - Neo của lõi gắn chặt với một Doc; P-A99 đã nêu đúng cái hại này cho việc chia Chương («mọi thứ gắn vào nửa sau thành "mất neo"», `:31`) và làm cách chuyển neo sang Doc mới, nhưng chỉ cho chia.
  - Chưa thử với ý tưởng và ghi chú gắn đoạn; chúng dùng cùng loại neo.
- **Phiếu đang chờ không phủ:** P-F27 `:59` để «dời cảnh đã viết» ngoài miền. P-G36 chỉ theo đoạn dán trong **cùng** Chương. P-F67 ca 6 cho gắn lại bằng tay sang Chương khác, từng cảnh một, không trả lại tên, ý hay ghi chú. Liên kết tên chưa lên app thật (P-E45, #1475), nên hại nay mới ở cảnh; khi phiếu đó gộp thì thêm cả tên.
- **Tác giả gặp gì:** viết xong nháp 40 Chương, sửa nhịp Quyển 2 và chuyển tám cảnh sang Chương khác. Tám việc «Cần gắn lại» hiện ra, mỗi việc phải chọn lại đoạn đầu, đoạn cuối; các tên trong tám cảnh phải xác nhận lại. Càng chăm ghi Wiki và Timeline thì sửa cấu trúc càng tốn công, nên dễ ngại sửa hoặc bỏ luôn công cụ.
- **Đề xuất nhỏ nhất:** «Chuyển đoạn đã chọn sang Chương…» trong menu của vùng chọn: chọn Chương và chỗ đặt, xem trước số mục đi theo, một Hoàn tác. Dùng lại phần chuyển neo và các điểm nối của P-A99, nên phiếu P-A99 cần viết phần đó thành hàm dùng chung ngay từ đầu (đích là một Doc bất kỳ của Truyện, không chỉ Doc mới).
- **Phiếu hoặc bảng phải đổi:** một dòng ở Hợp đồng của P-A99 trước khi có người nhận; một phiếu lõi và một phiếu màn sau P-A99. Thiết kế chưa vẽ.
- **Ai quyết:** TL với dòng ở P-A99; chủ dự án với Câu hỏi 1.

## Câu hỏi cho chủ dự án

1. **Bản đầu có lệnh «Chuyển đoạn đã chọn sang Chương khác» không?** Nay cắt rồi dán thì cảnh và tên đã liên kết trong đoạn đều mất chỗ. **Đề xuất:** có, làm sau bản beta và trước bản bán đầu, ngay sau việc chia Chương (P-A99) vì dùng chung phần khó. Bản beta giữ cắt dán, gắn lại cảnh bằng tay ở Cần xử lý (P-F67).

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-16 | Còn. Đi thử lại: «+ Chương cuối Quyển 1» vẫn ra Chương 6, sau cả Quyển 2. P-A96, #1296 đang mở |
| MD-17 | **Đã sửa** (P-F06, #1285): Lên, Xuống, kéo, hộp Dời chọn được mọi chỗ; trang Quyển hiện Chương «Ngoài Quyển» xen đúng chỗ |
| MD-18, MD-19 | Lõi xong (P-A97, #1353). Trên màn vẫn như cũ: P-F08, chờ P-T25 |
| MD-20 | Còn. P-A96 (#1296), mục ở ⋯ của Quyển chờ P-E91 |
| MD-21 | Còn. P-F13 sẵn sàng, chưa ai nhận |
| MD-22 | Còn. Dời nhiều Chương: P-E91, chờ P-T25. Chia Chương: P-A99, chờ P-A96 và P-G36 |

**Đã có nơi ghi, chỉ dẫn mã:** số Chương lúc đăng không được lưu (#409 · 29/12 23:30 mục 7, chưa thấy phiếu nhận). Lượt này kiểm lại: `pub_records` vẫn không có cột số, trong khi hộp Dời có sẵn câu «Chương 5 đã đăng vẫn theo số của bản đã đăng» (`structure/vi.json:99`). Mỗi lần đăng ghi từ nay tới lúc sửa đều thiếu số này, vì vậy nên làm trước P-F13.

Đã có nơi nhận nên không ghi lại: «Viết tiếp», ⋯ và thứ tự khối ở trang Truyện, trang Quyển (P-E82, P-E91), hoàn tác bằng Ctrl+Z (P-F74), Chương trước, Chương kế trong Soạn thảo (P-E85), hồ sơ và ý tưởng khi lấy lại Quyển (P-G33), đọc chữ của Chương đã cất (P-G30, P-F65).
