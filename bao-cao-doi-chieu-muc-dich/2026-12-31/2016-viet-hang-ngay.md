# Đối chiếu mục đích · Mở lại đúng chỗ, viết liền mạch, nhiều tab và khung · 2026-12-31 20:16

- **Tạo lúc** 2026-12-31 20:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [30/12 19:14](../2026-12-30/1914-viet-hang-ngay.md).
- **Main** 35d4586c802ab594d67c65b314b08b9c70f8753b · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Mở lại app, tra bằng Tìm kiếm rồi về, gọi hồ sơ «@» ra khung bên: nay đều đạt. Chỗ lệch nặng nhất: mở Chương khác bằng Mở nhanh hay từ trang Truyện để tra thì không có lối về, còn nút «Trở lại vùng viết» lại trỏ vào chính Chương vừa mở. 0 🔴, 3 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Đi thử app trên `main`, Chromium 1440x900, bộ lệnh mẫu, Truyện 8 Chương mỗi Chương 40 đoạn, hai hồ sơ nhân vật. MD-295 thử thêm ở 1100x900; MD-296 thử cả gõ và dán; MD-297 thử thêm ở 1280x640 và 1920x1080. Tìm kiếm chạy qua cầu Tauri giả của `writing-place.spec.js`, vì bộ mẫu không mở được kết quả.

**Chưa kiểm:** app đóng gói trên Windows (kể cả MD-297 trên WebView2), Telex/VNI thật, tốc độ gõ trên kho lớn. Các PR đang mở (#1435, #1587, #1594, #1605, #1606) không chạy; chỉ đọc mô tả của #1587.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch (Hồ sơ `:90`, `:97`) và người sửa trong lúc viết, cần tài liệu bên cạnh (Hồ sơ `:98`). Người dựng thế giới trước (Hồ sơ `:94`) mới xem việc đọc hồ sơ cạnh bản văn.

| Đường đi | Số bước | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Mở lại app → gõ tiếp | 0 | Không; dòng đang viết nằm giữa màn |
| Đang viết Chương 8 → xem mắt Ông Sáu → gõ tiếp | Ctrl+P, «@ông sáu», Ctrl+Enter | Không; con trỏ ở nguyên trong bài |
| Đang viết Chương 8 → Tìm kiếm → mở đoạn ở Chương 2 → về | 1 lần bấm «← Về Chương 8 đang viết» | Không |
| Đang viết Chương 8 → Mở nhanh Chương 3 để đọc → về | Ctrl+P, Enter, nếu biết; hoặc ra Thư viện rồi bấm nút | Có: không thấy lối về (MD-295) |
| Viết sang cảnh mới, gõ `***` | 1 dòng | Không lúc gõ; app không nhận đó là dấu phân cảnh (MD-296) |
| Đã có hai khung phụ → xem hồ sơ khác → gõ tiếp | Thêm một hộp hỏi mỗi lần | Có: bấm chuột xong thì chữ gõ mất (MD-297), và Câu hỏi 1 |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «09», «16» là tệp cùng số ở `docs/hien-hanh/`; «Hồ sơ» là Hồ sơ sáng tác và cấu hình chức năng theo giai đoạn.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang viết dở, khi mở lại app, cần vào đúng Chương, đúng con trỏ để gõ ngay | 16 `:53`, `:88`; LD `06:9`, `06:45` | **Đạt** | 0 lần bấm; dòng đang viết ở giữa màn (MD-10 đã sửa) |
| 2 | Tác giả truyện dài, giữa lúc viết, cần tra một chi tiết cũ rồi về đúng nơi đang viết để không mất mạch | LD `06:9`, `06:11`; 16 `:91` | **Đạt một phần** | Qua Tìm kiếm: đạt. Qua Mở nhanh, trang Truyện: MD-295. Tìm ngay trong Chương: chưa tới, P-F39 ca 12 |
| 3 | Tác giả sửa trong lúc viết cần đặt Chương khác, hồ sơ cạnh bản văn, khóa sửa, để đối chiếu | 09 `:368-384`; Hồ sơ `:98` | **Đạt** với Chương và hồ sơ, trừ một ca | Hồ sơ mở bên cạnh, con trỏ ở lại bài (P-F15). Khi phải thay khung: MD-297, Câu hỏi 1. Timeline và màn khác: chưa tới, P-E49 |
| 4 | Tác giả dùng khung bên cần khung đó giữ chỗ đang đọc và có lối quay lại riêng | 09 `:370`, `:388`; 16 `:92` | **Chưa tới** | Chỗ đọc: P-E68 ca 12. Quay lại trong khung: P-E49; nay từ Ông Sáu sang Hạnh thì không có nút về |
| 5 | Tác giả mở lại bản thảo cần có lại bố cục và khung đi cùng | 09 `:294` | **Chưa tới** | P-E68 (PR #1587) |
| 6 | Tác giả viết theo mạch cần chế độ tập trung, và sang Chương kế ngay trong Soạn thảo | 03 `:31`; Hồ sơ `:97` | **Chưa tới** | P-E87 (PR #1435); P-E85, nay hết chờ vì P-A96 đã gộp |
| 7 | Tác giả viết Chương nhiều cảnh cần chèn dấu phân cảnh ngay lúc gõ, rồi đi lại được giữa các cảnh | 03 `:31`, `:39`; 09 `:350` | **Thiếu** phần gõ; đi lại **chưa tới** | Gõ: MD-296. Mục lục: P-F72 |

## Phát hiện

### MD-295 · 🟠 · Mở Chương khác để tra mà không qua Tìm kiếm thì không có lối về Chương đang viết

- **Tài liệu muốn:** «tra văn bản ngoại tuyến và quay lại đúng nơi đang viết» (LD `06:11`). P-E81 ca 3 viết: «Chỉ mở để đọc nhiều Chương liên tiếp → vẫn về Chương 80».
- **Hiện đang:** «← Về Chương 8 đang viết» chỉ hiện khi Chương được mở từ kết quả Tìm kiếm (`app/src/app/App.svelte:674-687`, điều kiện `searchOpening`).
  - Đi thử: viết ở Chương 8, đoạn 20 → Ctrl+P, «3», Enter. Chương 3 thay chỗ, sửa được ngay, con trỏ ở đầu bài, không có lối về nào trên màn. Ở 1100 px, và khi mở từ trang Truyện, cũng vậy.
  - «Trở lại vùng viết» lúc đó sáng như mục đang ở, chú giải ghi «Chương 3 · Chương thử 3». Bấm vào thì vẫn ở Chương 3; gõ tiếp thì chữ vào đầu Chương 3 (`App.svelte:661-673`).
  - Cùng nút đó, bấm từ Thư viện thì ghi và về Chương 8. App có nhớ đúng, chỉ là ở Soạn thảo không nói ra.
  - Lối về nhanh có thật nhưng kín: Ctrl+P rồi Enter, vì dòng đầu của Mở nhanh là «Viết tiếp · Chương 8».
- **Tác giả gặp gì:** đang viết Chương 80, mở nhanh Chương 12 xem lại lời hứa của Hạnh. Đọc xong, bấm đúng nút tên là «Trở lại vùng viết»: màn không đổi. Tưởng đã về, gõ câu tiếp, câu đó nằm ở đầu Chương 12. Từ lượt lưu đó, Chương 12 thành nơi đang viết, nên nút ở Thư viện cũng dẫn về Chương 12.
- **Đề xuất nhỏ nhất:** hiện «← Về Chương 8 đang viết» mỗi khi khung Chính đang mở một tài liệu khác nơi đang viết, bất kể mở từ đâu; sửa ở đó thì dòng này mất, như nay. Nút ở thanh điều hướng giữ luật của P-E81 ca 11.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F39: phiếu đó đang sửa đúng `App.svelte`, `writing-place.svelte.ts` và lối về này. P-E85 (Chương sau, Chương trước) sẽ gặp ngay cảnh này, nên ca nên có trước hoặc cùng lúc.
- **Ai quyết:** TL.

### MD-296 · 🟠 · Gõ hay dán dòng `***` thì chỉ là chữ; nhập từ Word thì lại thành dấu phân cảnh

- **Tài liệu muốn:** «`:canh:` chèn phần tử dấu phân cảnh có thể điều hướng. Tác giả xác nhận và hoàn tác được» (03 `:39`, ED-14). Thiết kế ghi lối gõ này ở mức Cơ bản (`docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md:31`).
- **Hiện đang:** vùng viết tắt mọi luật đổi chữ lúc gõ (`app/src/lib/editor/create-editor.ts:241`; lý do ở P-B04 dòng 58: giữ nguyên chữ tác giả gõ).
  - Đi thử: gõ `***`, `:canh:` rồi Enter, đều còn nguyên là chữ. Dán hai cảnh ngăn bằng `***` cũng vậy.
  - Lối có thật: Chèn › Dấu phân cảnh, hoặc Ctrl+Shift+P, «phân cảnh», Enter.
  - Bộ đọc tệp Word thì coi đúng những dòng này là dấu phân cảnh (`crates/lilikan-core/src/foundation/n1_vault/manuscript/label.rs:22-35`, P-G34 ca 5: `***`, `* * *`, `---`, `#`). Cùng một bản thảo, nhập bằng tệp và dán vào cho hai kết quả.
  - Mục lục của P-F72 dựa vào dấu phân cảnh; ca 8 của phiếu sẽ báo «Chương này chưa có tiêu đề hay dấu phân cảnh.»
  - #521 từng đề xuất lối gõ tắt này (BS-17, 21/12). P-B75 làm phần ký hiệu, để `:sao:` ngoài miền và không nhắc `:canh:`; không phiếu nào khác nhận.
- **Tác giả gặp gì:** người viết theo mạch quen gõ `***` như ở Word, viết sáu cảnh liền trong Chương 40, nhìn trên giấy thấy sáu cảnh ngăn rõ. Có mục lục rồi, mở ra thì app nói Chương không có cảnh nào. Phải dò cả Chương, xóa từng dòng `***` rồi chèn lại.
- **Đề xuất nhỏ nhất:** mục lục coi đoạn chỉ có `***`, `* * *`, `---`, `#` là ranh giới cảnh, cùng luật với bộ đọc tệp Word. Không đổi chữ của tác giả nên không chạm lý do của P-B04. Thêm `:canh:` rồi Enter thành dấu phân cảnh, một Ctrl+Z trả lại chữ, là bước thứ hai.
- **Phiếu hoặc bảng phải đổi:** thêm một ca vào P-F72, trước khi có người nhận. `:canh:` có thể vào cùng phiếu hoặc để sau bản beta.
- **Ai quyết:** TL.

### MD-297 · 🟠 · Bấm chuột trong hộp «Không đủ chỗ để mở thêm khung» xong thì chữ gõ tiếp mất

- **Tài liệu muốn:** tra xong thì viết tiếp được ngay: mục tiêu của P-F15 là «đọc được ngay, con trỏ ở bài không đổi chỗ»; P-B99 viết «Thôi», Esc, × thì «không đổi gì, focus về chỗ gọi».
- **Hiện đang:** khung viết sáng viền như đang nhận chữ, nhưng chữ gõ không vào đâu cả, không có câu báo.
  - Đi thử ở 1440x900: Chương 2 và hồ sơ Hạnh ở hai khung phụ, con trỏ trong Chương 8 → Ctrl+P, «@ông sáu», Ctrl+Enter → hộp hỏi → bấm chuột «Thay khung phụ đang mở» → gõ «QQ3»: không có trong bài, chờ 3 giây rồi gõ cũng vậy. Bấm «Thôi» hay × cũng mất chữ.
  - Thay khung ở 1920x1080 cũng vậy. Ở cửa sổ thấp 1280x640 thì gặp ngay từ hồ sơ thứ hai.
  - Phím mũi tên không cứu được; bấm vào bài, hoặc Shift+F6 rồi F6, thì viết lại bình thường. Đi bằng Tab, Enter, hay Esc thì không bị.
  - Chỗ hỏng: hộp đóng thì focus về vùng viết nhưng vùng chọn của trình duyệt còn nằm ở chữ trên nút vừa bấm; `restore` (`app/src/lib/ui/overlay/modal.ts:47-55`) thấy focus đã về nên không làm gì thêm. Hộp Liên kết không bị. Hộp khác mở bằng phím từ vùng viết rồi đóng bằng chuột có thể bị, chưa thử hết.
- **Tác giả gặp gì:** xem xong hồ sơ, mắt còn ở khung bên, gõ tiếp câu đang dở. Nhìn lại thì cả câu không có trong bài. Chữ đã có trong bài không ảnh hưởng, nên xếp 🟠, không xếp 🔴.
- **Đề xuất nhỏ nhất:** đóng hộp mà focus về vùng viết thì đặt lại vùng chọn của trình soạn, làm ở chỗ dùng chung để mọi hộp cùng được. Một ca Playwright bấm chuột cả ba nút rồi gõ ngay.
- **Phiếu hoặc bảng phải đổi:** thêm một hàng vào P-F88 (dọn lỗi, đang chờ mô phỏng vòng 2). Cần thử lại trên Windows.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Tra hồ sơ liên tiếp thì app có tự thay khung hồ sơ mở gần nhất, thay vì hỏi mỗi lần không?** Chốt 24/12 (A1.2 #116) nói không đủ chỗ thì hỏi, kể cả với hồ sơ Wiki. Đi thử: đã có hai khung phụ thì mỗi hồ sơ tra thêm là một hộp hỏi. Đặc tả muốn một khung phụ linh hoạt «để nhận lần mở nhanh tiếp theo» (09 `:370`, `:380`), và P-F39 hàng 4 đã cho Tìm kiếm thay ngay khung của chính nó. **Đề xuất:** khung hồ sơ mở bằng «@» mà chỉ để đọc thì lần «@» sau thay ngay tại đó khi không còn chỗ; khung Chương vẫn hỏi như đã chốt.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-05, MD-06 | **Đã sửa** (P-E81, #1410): mở kết quả ở Chương 2 rồi bấm «← Về Chương 8 đang viết» thì về đúng đoạn 20; ở Cài đặt nút sáng và ghi «Chương 8» |
| MD-07 | Đã sửa 30/12 (P-E84) |
| MD-08 | Còn. P-E87 ở PR #1435, đang vướng xung đột với `main` |
| MD-09 | Nút quay lại **đã sửa** (P-E81): mở lại app thì là «Về Truyện». Chương trước, Chương sau còn: P-E85 |
| MD-10 | **Đã sửa** (P-E81): dòng đang viết nằm giữa màn |
| MD-187 | Còn. P-F72 chưa có người nhận |
| MD-188 | Còn trên `main`: Chương 2 đang đọc đoạn 13, ra Thư viện rồi về thì ở đoạn 1. P-E68 ca 12 ở PR #1587; PR này hỏi có nhớ chỗ đọc cho cả hồ sơ Wiki, bản cũ, So sánh không |
| MD-189 | Còn trên `main`: tab mới vẫn trống, Chương 8 bị thay. P-F39 ca 11, chưa có người nhận |
| Câu hỏi 30/12 | Đã trả lời 30/12 21:05: P-F39 ca 12, 13 |
