# Đối chiếu giao diện · Bộ công cụ · 30/12/2026 22:10 (UTC+07:00)

- **Main** e393d06985c360026908de1b9e8882332ac05990
- **Chuẩn dùng** theo bản sao: A22 mục 1, 4, 6, 7 (HTML và bản chữ), A10 mục 1 đến 4, A1.1 mục 6, A1.2 #51, #88, #92, #109. T2 chỉ đọc bản chữ: bảng nói về thanh soạn thảo, và lối «Công cụ nâng cao» của nó đã thua A22. Canvas gốc (bản `1798632243-36ae`) không đọc được ở phiên này: không có công cụ đọc tương ứng.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Màn thật `#/p/toolset?story=…` ở phạm vi Truyện, Quyển, Mặc định cho Truyện mới; `?scope=new-story` mở từ Thư viện; `&focus=m04_tl`. Màn mẫu `#/p/toolset-sample`: chọn gói, chỉ đọc, cấu hình đã đổi.
  - Hộp xem trước: tắt Wiki, bật Mệnh đề, đổi mức Timeline hai chiều, đổi cách viết, thêm gói Tiên hiệp, cấu hình đã đổi, áp lỗi. Áp rồi Hoàn tác bằng chuột và phím. Hai danh sách Cách viết, Gói.
  - Đang tải (giữ lệnh đọc), đọc lỗi (Truyện; cấu hình; khi đổi phạm vi), kho chỉ đọc, Truyện không tồn tại, Truyện hai Quyển có tên dài.
  - Cỡ 1.440, 1.100, 840 px. Năm chủ đề (Sáng, Tối, Ngà, Đồng cỏ, Giấy ấm) và Tương phản cao, không phải mọi tình huống ở mọi chủ đề. Phím: Tab hết trang, mũi tên ở Phạm vi và mức, Enter, Esc, chỗ focus về.
- **Chưa xem** Windows/WebView2; kho thật; Telex ở ô lọc gói (chỉ có ca thử của P-B84); Truyện rất nhiều Quyển.
- **Tóm tắt** Lệch đáng sửa nhất: khi đang tải hoặc đọc lỗi, đầu trang nói Truyện «Theo mặc định lúc tạo Truyện» dù tác giả đã chọn cách viết khác. 🔴 0 · 🟠 2 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/toolset/`, trừ khi ghi khác. «A22», «A1.1» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html`. Phiếu đã dựng: P-B84 (hình), P-E04 (nối lệnh). Phiếu tiếp theo của màn: P-F62 (sẵn sàng, chưa ai nhận).

### HD-266 · 🟠 · Chưa đọc được cấu hình mà vẫn nói «Theo mặc định lúc tạo Truyện»

- **Thiết kế** A22 HTML dòng 563: dòng dưới tiêu đề nêu cách viết và gói đang áp của Truyện. A1.1 dòng 167, 171: đang tải thì giữ tiêu đề và khung; kho bận thì nói chưa có gì bị đổi.
- **App** Dòng dưới tiêu đề dựng từ `tools?.kit ?? null` (`ToolsetPage.svelte:111`, `:142`), mà `null` lại có nghĩa «Theo mặc định lúc tạo Truyện» (`labels.ts:35`). Vì vậy «chưa đọc» và «chưa chọn» ra cùng một câu.
- **Cách thấy lại** Áp «Lập kế hoạch»: đầu trang ghi «Truyện Mùa gió chướng · Lập kế hoạch». Ra Thư viện, cho lần đọc cấu hình kế tiếp trả `db.busy`, mở lại: đầu trang ghi «… · Theo mặc định lúc tạo Truyện», dưới là «Kho đang bận.». Giữ lệnh đọc (đã áp «Viết tự do»): cũng câu đó, trên chữ «Đang tải…».
- **Hại** Kho bận đúng lúc mở màn thì tác giả tưởng bộ công cụ mình chọn đã mất.
- **Đề xuất** Chưa có cấu hình thì chỉ ghi tên Truyện, không ghi cách viết. Lúc lỗi thêm «Chưa có gì bị đổi.».

### HD-267 · 🟠 · Quay lại không về liên kết đã mở; Esc không làm gì

- **Thiết kế** A22 dòng 331: «Quay lại hoặc Esc trả về chỗ mở (… chip Bộ công cụ)».
- **App** Từ trang Truyện mở bằng Enter, bấm Quay lại: đúng trang, nhưng focus ở khung cuộn của trang, phải Tab 7 lần mới tới lại liên kết «Bộ công cụ». Từ nút «Bộ công cụ cho Truyện mới» ở Thư viện cũng về khung trang. Esc khi không có hộp nào mở: đứng yên.
- **Phiếu** P-F62 hàng 10 làm Quay lại và Esc cho lối từ Soạn thảo, hàng 11 làm Quay lại cho lối từ Cài đặt; hai lối đang có thật ở trang Truyện và Thư viện thì chưa ai nhận.
- **Đề xuất** P-F62 thêm một dòng: mọi lối mở đều về đúng nút đã mở, bằng Quay lại hoặc Esc. Esc theo quy tắc của P-F33 hàng 6 (không hộp, menu nào mở, không đang ghép chữ).

### HD-268 · 🟡 · Tiêu đề cửa sổ chỉ là «Lilikan»

- **Thiết kế** A22 HTML dòng 574: «Công cụ và kiểm tra · Mùa gió chướng — Lilikan», ở Quyển thì ghi tên Quyển.
- **App** «Lilikan» ở cả ba phạm vi (`app/src/app/App.svelte:479` đến `:494`, màn mô-đun rơi vào nhánh cuối). P-F33 hàng 10 chỉ sửa cho hai màn nhập, xuất (HD-261).
- **Đề xuất** Sửa một lần cho mọi màn mô-đun: lấy tên màn đã đăng ký, thêm tên Truyện khi có. Màn này thành «Bộ công cụ · Mùa gió chướng».

### HD-269 · 🟡 · Ở Quyển: ghi «1 mục đổi riêng» mà hai hàng mang nhãn «Khác Truyện»

- **Thiết kế** A22 dòng 37: «Mục đổi riêng ở Quyển ghi «Khác Truyện»». Ở bản thử, số ở đầu trang (HTML dòng 563) luôn bằng số hàng có nhãn, kể cả mô-đun tắt theo.
- **App** Số đếm chỉ tính mục tác giả bấm (`ToolsetPage.svelte:150`), nhãn thì tính cả mục khác do kéo theo (`:175`).
- **Cách thấy lại** Truyện đang bật bốn công cụ, chọn Quyển, tắt Wiki, Áp: đầu trang «1 mục đổi riêng»; Wiki và Quan hệ đều «Khác Truyện»; chỉ Wiki có nút «Theo Truyện».
- **Đề xuất** Giữ cách đếm, đổi nhãn hàng kéo theo: chỉ còn câu «Cần Wiki, bạn đã tắt.» đã có sẵn, không ghi «Khác Truyện». Hoặc đếm theo nhãn. TL chọn; làm cùng P-F62 hàng 9 vì cùng chỗ.

### HD-270 · 🟡 · Ô «Gói» khi khóa vẫn giữ viền như bấm được

- **Thiết kế** Điều khiển khóa phải trông khác điều khiển dùng được; A22 HTML làm mờ nút khóa. Ô Cách viết ngay cạnh đã làm đúng.
- **App** Chỉ đọc, hoặc đang xem Quyển, hai ô cùng khóa: viền Cách viết nhạt đi `rgba(32,48,42,.16)`, viền Gói vẫn `rgb(119,133,125)` y như lúc bấm được. Truyện mới nào cũng gặp, vì Gói khóa tới khi chọn cách viết. Chỗ sửa ở thành phần chung `app/src/lib/ui/overlay/Picker.svelte:423`; `Dropdown.svelte:272` có thêm một dòng `border-color`.
- **Đề xuất** Thêm dòng đó vào `Picker`. P-F42 đang sửa `Picker` (HD-203), thêm một ca là đủ.

### HD-271 · 🟡 · Đọc Truyện lỗi thì mất khung; «Thử lại» xong focus về `body`

- **Thiết kế** A1.1 dòng 167, 171: giữ tiêu đề, thử lại tại chỗ.
- **App** Lỗi ở lần đọc Truyện: không còn nút về, tiêu đề, chỉ có khối lỗi (`StoryToolset.svelte:68` đến `:71`); đang đọc Truyện thì chỉ có «Đang tải…»; Truyện đã mất thì chỉ có một câu, không có nút nào. Lỗi ở lần đọc cấu hình thì khung còn. Bấm «Thử lại» ở cả hai chỗ: đọc được, nhưng focus về `body`.
- **Phiếu** P-E79 đã nhận cùng loại cho năm màn, chưa kể `toolset/`.
- **Đề xuất** Thêm `toolset/` vào P-E79; «Thử lại» xong focus về tiêu đề hoặc hàng đang đánh dấu.

### HD-272 · 🟡 · Chữ «Phạm vi» chỉ hiện khi có từ hai Quyển

- **Thiết kế** A22 HTML dòng 435: chữ «Phạm vi» đứng trước nút đoạn.
- **App** Truyện một Quyển: nút đoạn «Truyện | Quyển 1 · … | Mặc định cho Truyện mới» không có chữ nào dẫn, tên chỉ có cho trình đọc màn hình. Truyện hai Quyển thì đổi sang danh sách và có «Phạm vi:».
- **Đề xuất** Thêm chữ «Phạm vi» trước nút đoạn, trong màn này; không cần đổi `SegmentedControl`.

## Đã khớp

- **Danh sách:** mười công cụ đúng thứ tự, biểu tượng, tên, câu mô tả của A22; số «4 / 10 đang bật» đúng theo từng phạm vi; nút mức chỉ hiện khi đang bật.
- **Xem trước:** mọi công tắc, mức, cách viết, gói đều mở hộp; tắt Wiki nêu Quan hệ tắt theo và dòng Giữ; Hủy, Esc giữ nguyên giá trị và về đúng điều khiển.
- **Áp, hoàn tác:** thông báo có Hoàn tác; hoàn tác bằng chuột hay phím xong focus về đúng công tắc. Áp lỗi thì hộp còn, câu lỗi ở trong hộp, bấm Áp lại được.
- **Cấu hình đã đổi:** dải báo, «Tải lại», nút Áp mờ.
- **Lối gắn cảnh:** dải nhắc, hàng Timeline được đánh dấu và nhận focus, nút về ghi «Cột Timeline».
- **Chỉ đọc:** có dải báo, công tắc và mức mờ, vẫn đổi được phạm vi để xem.
- **Bố cục:** rộng tối đa 1.000 px; không cuộn ngang ở 1.440, 1.100, 840 px, kể cả tên Quyển 80 chữ; tiêu đề 30 px, ô biểu tượng 30 px, nút về cao 28 px.
- **Nợ hình đã xem:** P-B84: ba phạm vi, hộp xem trước, dải cấu hình đã đổi, bộ chọn gói, hàng tự chỉnh, hàng bị chặn, hàng đánh dấu, dải nhắc, nút về, chỉ đọc, năm chủ đề: khớp, trừ HD-268 đến HD-270, HD-272. P-E04: trang thật, hộp lỗi, nút ở Thư viện: khớp, trừ HD-266, HD-267, HD-271. Còn Windows/WebView2.

**Thấy nhưng không ghi thành mục:**

- Hàng cao 49 px, A22 vẽ tối thiểu 56 px. Mười hàng vẫn dễ đọc và dễ bấm; TL đã bỏ các lệch số đo cùng loại ở HD-121.
- Lên Nâng cao không có dòng «Giữ», A22 có. Lượt đó không ẩn gì nên không cần.
- Tương phản cao: công tắc bật và tắt giống hệt nhau. Đã có HD-125, P-F42 nhận. Màn này có mười công tắc và không có chữ «Bật», «Tắt», nên là nơi hại nhất.
- Đã có P-F62 nhận: phần chưa có mà vẫn sáng «Nâng cao», câu mô tả không theo mức, gói không nói thêm gì, chọn gói ngay ở Truyện mới, lối vào từ Soạn thảo và Cài đặt.
- Đã chốt ngoài bản đầu hoặc ghi Chỗ lệch: tên «Bộ công cụ», chip Bộ công cụ, «Xem tất cả chức năng», mức kiểm tra, Bộ của tôi.

## Mục cũ của màn này

Chưa có, đây là lượt đầu. HD-171 (Timeline tắt không có lối bật lại) thuộc màn Timeline, P-F62 đã nhận, chưa làm.
