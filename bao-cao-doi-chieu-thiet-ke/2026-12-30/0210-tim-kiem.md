# Đối chiếu giao diện · Màn Tìm kiếm · 30/12/2026 02:10 (UTC+07:00)

- **Main** ceaeb03baff4ddc9f5920bd543e5be6077e6fdf5
- **Chuẩn dùng** theo bản sao B5 (`1798520565-0dc5`), kèm A1.2 và A26 «Lối vào». Canvas gốc nay ở `1798562687-fc68`, mới hơn bản sao, nhưng phiên này không đọc được nội dung. M06 là bảng cũ, không dùng.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium:
  - Cỡ 1440 × 900 chủ đề Sáng; 1100 × 900 chủ đề Tối, một phần ở Sáng. Riêng hai chỗ gãy hàng đo thêm ở các cỡ giữa.
  - Cơ bản và Nâng cao; kết quả theo Đoạn, Chương, Quyển; chưa gõ, không có kết quả, đang tìm, tìm lỗi, bốn trạng thái chỉ mục, kho chỉ đọc.
  - Menu «Trong», «Thêm điều kiện», bảng Nhãn hồ sơ; xem nhanh hồ sơ Wiki, Quyển, nháp; tìm theo tên và bí danh; đích «Bản chính đã đổi».
  - Bàn phím: Tab qua 26 điểm đầu, mũi tên, Enter, Esc, chỗ con trỏ về sau khi bấm.
- **Cách dựng tình huống** phần lớn là bộ mẫu. HD-92 đến HD-95 dùng cầu Tauri giả như `search-b29.spec.js`; không phải lõi thật.
- **Chưa xem** Windows/WebView2; lõi thật với kho lớn; bốn tình huống đích còn lại (chỉ xem một); bốn chủ đề còn lại và Tương phản cao. `?sample=error`, `?sample=empty` không đổi gì ở màn này.
- **Tóm tắt** Lệch đáng sửa nhất: quá 100 đoạn khớp thì danh sách thiếu Chương và ghi sai số đoạn, mà không báo. 🔴 1 · 🟠 4 · 🟡 5.

## Sai lệch

Dòng B5 dưới đây là của `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md`; «HTML» là `docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html`. Tệp app nằm ở `app/src/lib/features/search/` nếu không ghi khác. Mọi mục đều thấy ở hai lần mở màn.

### HD-92 · 🔴 · Quá 100 đoạn khớp: danh sách thiếu Chương, số đoạn từng Chương sai, không báo gì

- **Thiết kế** B5 mục 3 «Kết quả và số đếm»: ví dụ chính là 348 đoạn trong 96 Chương, mỗi Chương một dòng ghi «N đoạn», «200 Chương có ông Sáu vẫn đọc được».
- **App** `SearchPage.svelte:66` xin tối đa 100 đoạn, rồi gom và phân trang trên phần đó. Thử 361 đoạn trong 96 Chương, thứ tự trả về xáo đều:

  | Chỗ | Màn ghi | Thật |
  |---|---|---|
  | Dòng đếm | 361 đoạn trong 96 Chương | đúng |
  | Danh sách, đi hết bốn trang | 85 Chương («1–25 trên 85») | 96 Chương |
  | Dòng Chương 1 | «1 đoạn» | 5 đoạn |
  | Dòng Quyển 1 | «11 đoạn · 8 / 10 Chương có khớp» | 39 đoạn · 8 / 10 Chương |

  - Không câu nào nói danh sách mới có một phần. Tác giả rà chỗ nhắc một nhân vật sẽ tin Chương 1 chỉ có một chỗ và bỏ sót 11 Chương. Tên nhân vật chính ở truyện dài thường quá 100 đoạn.
  - Số Chương bị thiếu tùy cách lõi xếp hạng (`query.rs`, `ORDER BY … p.rank`); lõi thật có thể thiếu nhiều hay ít hơn.
- **Cách thấy lại** Cho `search_query` trả `counts.segments` lớn hơn 100 và 100 `hits` rải nhiều Chương.
- **Đề xuất** Trước mắt: khi `complete` là sai thì có một dòng «Đang hiện 100 trên 361 đoạn, thu hẹp phạm vi để xem hết» và bỏ số «N đoạn» ở từng dòng, như P-E13 đã bỏ «nhiều nhất». Về sau: lõi trả số đoạn theo Chương và tải được trang kế.
- **Phiếu đã dựng** P-B27, P-B29, P-E13. P-E13 có ghi dòng Quyển đếm thiếu, «để phiếu dọn sau». P-C35 ghi tải quá 100 kết quả là ngoài miền. Chưa thấy phiếu nào nhận.

### HD-93 · 🟠 · Đang tìm: kết quả của câu cũ nằm dưới câu mới, không có dấu đang tìm

- **Thiết kế** B5 mục 1: dòng bốn cấp mô tả đúng danh sách bên dưới. B5 chưa vẽ lúc đang tìm, nên một phần là **nên bổ sung thiết kế**.
- **App** `SearchPage.svelte:341–412`: đổi câu tìm thì `data` cũ còn nguyên tới khi có kết quả mới.
  - Từ «ông Sáu» sang «Bến Gió»: dòng trên ghi «Bến Gió», bên dưới vẫn là 120 đoạn «ông Sáu», «Mở ở đoạn này» vẫn bấm được. Không `aria-busy`, không thanh chạy.
  - Lần tìm đầu: chỉ có dòng bốn cấp và «Chọn một kết quả để xem nhanh.», dễ hiểu là không có kết quả.
  - P-C35 đo từ hay gặp ở kho lớn mất khoảng 7,5 giây, nên trạng thái này có thể thấy rõ.
- **Cách thấy lại** Giữ `search_query` không trả lời rồi đổi câu tìm.
- **Đề xuất** Hiện «Đang tìm «Bến Gió»…» sau một nhịp ngắn, làm mờ danh sách cũ và khóa nút mở tới khi có kết quả.
- **Phiếu đã dựng** P-B27, P-B29. P-C35 chỉ làm nhanh hơn, ghi không đổi giao diện ngoài câu số đếm. Chưa thấy phiếu nào nhận.

### HD-94 · 🟠 · Lần dựng chỉ mục đầu: báo «Chưa có chỉ mục» và bảo «Dựng chỉ mục», nhưng không có nút

- **Thiết kế** B5 mục 4: đang dựng lại sau phục hồi thì có khung chờ kèm thanh chạy; chưa có chỉ mục thì có nút «Dựng chỉ mục». HTML dòng 802 có thêm «Cài đặt › Chỉ mục tìm kiếm».
- **App** Cầu thật luôn trả `rebuilding: false` (`app/src/lib/bridge/tauri-search.ts:186`) và không có lệnh dựng.
  - Với `updating: true, generation: null`, màn hiện «Chưa có chỉ mục tìm kiếm · Dựng chỉ mục để tìm bản thảo…»: 0 nút, 0 thanh chạy. Màn xét `generation` trước `updating` (`SearchPage.svelte:219`).
  - Theo mã, lõi trả đúng cặp này khi đang dựng mà chưa có chỉ mục nào (`query.rs`, `search_status`). Tác giả được bảo làm một việc không có chỗ làm, trong khi app đang tự làm.
- **Cách thấy lại** Cho `search_status` trả `{updating: true, generation: null}`.
- **Đề xuất** `updating` mà `generation` rỗng thì hiện khung chờ có thanh chạy, câu «Đang dựng chỉ mục lần đầu». Không có lệnh dựng thì đổi câu, không bảo tác giả dựng.
- **Phiếu đã dựng** P-B27, P-B29. P-B54 lo bộ nhận nền, không sửa màn; P-B87 ghi nút dựng lại là ngoài miền. Chưa thấy phiếu nào nhận.

### HD-95 · 🟠 · Dải mật độ: mỗi Chương một nút rộng 4 đến 6 px, thiếu Chương không khớp

- **Thiết kế** `docs/thiet-ke/README.md`, mục 16/12: cả dải là **một** nút, bấm thì chọn Chương có khớp gần nhất, để đích nhỏ từ 120 còn 1. HTML dòng 530 và 757 vẽ cả Chương không khớp bằng vạch thấp, nên thấy được đoạn truyện vắng tên.
- **App** `SearchPage.svelte:932–968`:
  - 85 nút: rộng 6,1 px ở cửa sổ 1440, 4 px ở 1100. 95 nút: 5,3 px ở 1440. Dễ bấm nhầm Chương bên cạnh.
  - Dải chỉ có Chương khớp: đầu dải ghi «96 / 119 Chương có khớp» nhưng không thấy 23 Chương kia ở đâu. Bộ mẫu cũng vậy: 20 vạch cho 21 Chương.
- **Cách thấy lại** Nâng cao, tìm một tên có ở khoảng 90 Chương, đo `.density-bar`.
- **Đề xuất** Theo mục 16/12: một vùng bấm, chọn Chương gần nhất. Thêm vạch thấp cho Chương không khớp khi đã đọc đủ kết quả; cầu đã có danh sách Chương.
- **Phiếu đã dựng** P-B27 (dặn P-B29 chỉ hiện số 0 khi đủ dữ kiện), P-B29, P-E13. Chưa thấy phiếu nào nhận.

### HD-96 · 🟠 · Ctrl+Shift+F không mở Tìm kiếm; mở màn rồi vẫn phải bấm vào ô tìm

- **Thiết kế** A26 «Lối vào», dòng 400: Tìm toàn kho mở từ thanh điều hướng và Ctrl+Shift+F. A1.2 #17 đưa phím này vào danh mục.
- **App**
  - Nhấn Ctrl+Shift+F ở Thư viện và khi con trỏ đang trong bài: không có gì xảy ra. Phím có trong bảng của bộ mẫu (`app/src/lib/features/settings-general/shortcuts.ts:36`).
  - Vào bằng thanh điều hướng thì con trỏ ở vùng trang; gõ «abc» ngay thì ô tìm vẫn trống. B5 không ghi con trỏ ở đâu: **nên bổ sung thiết kế**.
- **Đề xuất** Nối phím qua cùng đường với thanh điều hướng (cổng kết phiên), và đưa con trỏ vào ô tìm, chọn sẵn câu cũ. Làm cùng P-E81 hoặc P-F19 thì gọn.
- **Phiếu đã dựng** P-B27, P-B77. P-E03 chỉ ẩn phím chưa chạy khỏi app thật. Chưa thấy phiếu nào nhận.

### HD-97 · 🟡 · Mười nút làm mất chỗ con trỏ

- **Thiết kế** B5 không ghi chỗ con trỏ về. Lấy cùng yêu cầu TL đã nhận ở HD-09, HD-64, HD-75: bấm xong thì con trỏ còn ở chỗ dùng tiếp được.
- **App** Bấm bằng Enter xong, con trỏ về `body`, phải Tab lại từ đầu trang: «Tìm không dấu», ✕ của điều kiện, «Bỏ hết điều kiện», «Về Nâng cao», «Hiện thêm N đoạn» (khi hết phần còn lại), «Ở lại kết quả», «Dựng chỉ mục», «Thử lại», «Đoạn khớp sau» ở đoạn cuối, «Trang sau» ở trang cuối.
- **Đề xuất** Nút biến mất thì đưa con trỏ tới phần vừa đổi: ô tìm, «Thêm điều kiện», đoạn mới hiện, dòng đang chọn. Nút tới giới hạn thì dùng `aria-disabled` như B5 (HTML dòng 545), không dùng `disabled`.
- **Phiếu đã dựng** P-B27, P-E13. Chưa thấy phiếu nào nhận.

### HD-98 · 🟡 · Kết quả theo Đoạn: xem nhanh luôn ghi «Đoạn 1 / 1», ← → không chạy

- **Thiết kế** B5 mục 3 «Xem nhanh»: ‹ Đoạn k / N › đi qua các đoạn khớp **trong Chương**. HTML dòng 876: Chương chỉ có một đoạn thì ẩn cụm này.
- **App** `results.ts:139` cho mỗi dòng cấp Đoạn đúng một chỗ khớp. Cầu Bến Gió có 14 đoạn, chọn dòng nào cũng ghi «Đoạn 1 / 1», hai nút mờ, → không đổi gì. Đoạn khớp liền kề cũng không hiện như ở cấp Chương.
- **Đề xuất** Ghi k / N theo Chương, ← → chuyển sang dòng đoạn kế trong Chương; N = 1 thì ẩn.
- **Phiếu đã dựng** P-B27.

### HD-99 · 🟡 · Nút ↑ ↓ ở đầu và cuối danh sách vẫn sáng nhưng bấm không có gì

- **Thiết kế** HTML dòng 552: «Kết quả trước», «Kết quả sau» mờ khi hết.
- **App** `SearchPreview.svelte`, chân khung: hai nút không có trạng thái mờ. Đang ở dòng đầu bấm ↑, ở dòng cuối bấm ↓: vẫn mục cũ, không báo.
- **Đề xuất** Mờ bằng `aria-disabled` ở hai đầu.
- **Phiếu đã dựng** P-B27.

### HD-100 · 🟡 · Cửa sổ 1100 px: nút › rơi xuống hàng riêng ở hai chỗ

- **Thiết kế** B5 vẽ ‹ Đoạn k / N › và ‹ 1 2 3 › liền một hàng; đầu Xem nhanh cao 44 px.
- **App** Đầu Xem nhanh từ 1100 px trở xuống, khi N có hai chữ số: cao 83 px, «Đoạn khớp sau» nằm một mình bên trái ở hàng hai, cách «Đoạn khớp trước» gần 290 px. Phân trang ở Nâng cao: cao 77 px thay cho 41, «Trang sau» xuống hàng hai. Từ 1160 px (đầu Xem nhanh) và 1200 px (phân trang) thì đúng.
- **Đề xuất** Gói cụm nút và số thành một nhóm không gãy; chỗ hẹp thì «Mốc trong kết quả», «Mỗi trang» xuống hàng trước.
- **Phiếu đã dựng** P-B27, P-E13 (mới đo 1.440, 840, 360 px).

### HD-101 · 🟡 · Ba chỗ chữ

- **Không có kết quả:** B5 (HTML dòng 898) viết thành câu «Không có đoạn hay hồ sơ nào khớp «…» trong …», chỉ nhắc điều kiện khi có. App ghi «‹câu› · Truyện · Mùa gió chướng · 0 điều kiện», cả ở Cơ bản, nơi không có điều kiện nào.
- **Đường đổi cách khớp:** B5 mục 4 ghi kèm chữ sẽ tìm, «Tìm không dấu «ong Sau»». App chỉ ghi «Tìm không dấu».
- **Dòng Chương nằm dưới tiêu đề Quyển:** app lặp «Quyển 2» ở từng dòng, tốn một hàng mỗi Chương. B5 để trạng thái Chương ở đó; v0 chưa có dữ liệu thì nên bỏ hàng.
- **Phiếu đã dựng** P-B27, P-E13.

## Đã khớp

- **Khung:** lề 20/28 px, ô tìm cao 46 px, chữ 16 px, bo 12 px; nhãn khớp cao 28 px nền `#DCE8DF`; dải trạng thái 30 px nền `#E9EEE9`.
- **Thứ tự:** ô tìm, «Trong», cách khớp, chỉ mục, điều kiện, cấp kết quả, bốn cấp, dòng đếm, dải, danh sách, xem nhanh. «Sắp xếp» ẩn mục không hợp với cấp.
- **Kết quả:** Hồ sơ Wiki trước, gộp theo ID, «khớp tên»; Quyển thu gọn được; 5 đoạn đầu rồi «Hiện thêm»; nháp đếm riêng.
- **Menu:** «Trong» có dòng phụ; «Thêm điều kiện» hai nhóm, không có mục chưa dùng được; Nhãn hồ sơ có ô lọc và nhãn tự tạo. Esc đóng menu, con trỏ về nút.
- **Trạng thái:** đang cập nhật, đang dựng lại, chưa có chỉ mục (bộ mẫu), «Đang mở mốc cũ» có hai nút; tìm lỗi có «Thử lại».
- **Nợ hình P-E13:** đã xem trên Chromium ở Sáng và Tối; dòng 19, 20, 22, 24, 25, 26, 27, 28 khớp phần đã xem. Dòng 21 (dải) lệch ở HD-95. Dòng 18 và 23 không đo lại riêng. WebView2 chưa xem.
- **Đã chốt khác thiết kế, không ghi:** không có Toàn kho, giờ chỉ mục, «2 chỗ khớp», câu «Mọi thay đổi đã lưu»; tiêu đề 40 px; «Đang xem» dưới dải. «Tìm có dấu» ẩn theo TL 18/12: đã bấm «Tìm không dấu» thì muốn quay lại phải gõ lại câu, TL có thể xem lại riêng ca này.
- **Đã có phiếu, không ghi:** Hồ sơ Wiki trên kho thật (P-K19); «Trở lại vùng viết», Esc và mở kết quả ở khung phụ (P-E81); mở thành tab (P-F19); câu số đếm khi quá 1.000 đoạn (P-C35); chỉ mục bắt kịp sau khi lưu (P-B54).

## Mục cũ của màn này

Không có. Đây là lần soát đầu.
