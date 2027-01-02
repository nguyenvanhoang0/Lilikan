# Đối chiếu giao diện · Bảng lệnh và Mở nhanh · 30/12/2026 23:12 (UTC+07:00)

- **Main** a03b62a476489a6724125b55bef775bdad0357d7
- **Chuẩn dùng** theo bản sao: A24 mục 1, 6 đến 10 (bản chữ; HTML dòng 249–264, 500–512, 634–664), A11 mục 1, 3, 4, A1.2 #57, #83, #105. Canvas gốc nay ở bản `1798646454-75b0`, mới hơn bản sao (`1798614438-7b78`); phiên này không có công cụ đọc nội dung nên chưa biết A24, A11 có đổi không.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium cài sẵn, bộ lệnh mẫu.
  - Màn mẫu `#/p/command-palette`: bình thường, lần đầu, đang tải, chỉ đọc, tính năng tắt, nhiều mục (500 Chương, 300 hồ sơ), không khớp; cả hai lối và ba tiền tố.
  - Soạn thảo thật, Truyện 14 Chương: hai khung lúc trống, sau khi gõ, sau khi đổi Chương và chạy lệnh; hơn 40 từ tìm; đang tải; đọc lỗi rồi Thử lại bằng phím; kho chỉ đọc; tắt hết công cụ của Truyện; focus ở khung phụ chỉ xem; Ctrl+Enter mở khung phụ. Mở từng menu của Soạn thảo để so với menu nguồn ghi trong dòng.
  - Cỡ 1.440, 1.100, 840 px. Năm chủ đề (Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối) và Tương phản cao; không phải mọi tình huống ở mọi chủ đề. Phím: mũi tên, Enter, Ctrl+Enter, Tab, Esc, chỗ focus về.
- **Chưa xem** Windows/WebView2 (cả hộp In của Ctrl+P); kho thật; Telex, VNI (chỉ có ca thử của P-B83, P-B96); tên có trong nhiều Quyển, bản thảo.
- **Tóm tắt** Lệch đáng sửa nhất: gõ «ghi» rồi Enter thì bật chữ nghiêng, không mở Ghi ý nhanh, vì dòng đầu là lệnh có chữ khớp ở giữa từ. 🔴 0 · 🟠 3 · 🟡 3.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/command-palette/`, trừ khi ghi khác. «A24» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html`. Phiếu đã dựng: P-B83 (hình), P-B96 (nối lệnh), P-E84 (Ctrl+Enter).

### HD-273 · 🟠 · Dòng chọn sẵn là lệnh khớp giữa từ, nên Enter chạy nhầm lệnh

- **Thiết kế** A24 dòng 222: «Mở, gõ lọc, Enter», ba thao tác. Vậy dòng đầu phải là lệnh vừa gõ tên. Bản thử (HTML dòng 642, 647) cũng chỉ so chuỗi con theo thứ tự danh mục nên mắc cùng lỗi: **nên sửa cả thiết kế**.
- **App** `palette.ts:171` đến `:177`: lệnh khớp tên xếp theo thứ tự danh mục, không ưu tiên khớp từ đầu từ. Đo ở Soạn thảo thật:

| Gõ | Dòng chọn sẵn | Lệnh đúng nằm ở |
|---|---|---|
| «ghi» | Nghiêng («n**ghi**êng») | dòng 2, Ghi ý nhanh |
| «tên» | Mũi tên → | dòng 2, Đổi tên |
| «>mở» | Một khung («**mo**t khung») | dòng 7, Mở nhanh; cả bảy lệnh «Mở <màn>» nằm trong «Còn 7 kết quả» |

- **Cách thấy lại** Trong Soạn thảo: Ctrl+Shift+P, gõ «ghi», Enter. Khung đóng, nút Nghiêng bật, hộp Ghi ý nhanh không mở.
- **Đề xuất** Xếp ba bậc: khớp từ đầu tên, khớp từ đầu một từ, khớp giữa từ. Trong mỗi bậc giữ thứ tự danh mục. Khớp đúng dấu đứng trước khớp bỏ dấu thì «mở» không còn ra «Một». Làm cùng P-F70 vì phiếu đó sửa đúng tệp này; ca thử lấy ba dòng ở bảng trên.

### HD-274 · 🟠 · Tìm không ra việc của cột Phiên bản, cột Timeline; chưa phiếu nào nhận

- **Thiết kế** A24 dòng 188: «Một chỗ tìm mọi lệnh và tài liệu». Danh mục lệnh dòng 157, 159 có «Thêm cảnh dự kiến», «Gắn cảnh», «Phiên bản…».
- **App** Gõ «phiên bản», «so sánh», «cảnh dự kiến», «gắn cảnh»: «Không có kết quả khớp. Thử sửa chữ tìm.» Hai cột này nay chạy thật: cột Phiên bản có «Tạo phiên bản…», «So sánh»; cột Timeline có nút «Cảnh dự kiến». Mã lệnh đã có ở `commands.ts:106`, `:125` nhưng chưa có trong bảng nối `studio-commands.ts`. P-B96 làm trước khi hai cột chạy thật nên lúc đó bỏ là đúng.
- **Phiếu** P-E25 ghi lệnh «Phiên bản» là «ngoài phạm vi». P-F70 nhận bảy từ khác. P-F05 thêm Phiên bản…, Tiến độ Chương…, Lưu trữ, Chuyển sang Quyển khác… vào ⋯ nhưng chỉ nói «Chia Chương» có trong Bảng lệnh.
- **Đề xuất** Thêm vào P-F70 ca 1: «phiên bản» mở cột Phiên bản, «cảnh dự kiến» mở form ở cột Timeline, theo luật ẩn khi công cụ tắt. P-F05 thêm một câu: mục nào có ở ⋯ tài liệu thì cũng có ở Bảng lệnh.

### HD-275 · 🟠 · Dòng «Đổi tên» ghi F2, nhưng đang viết mà bấm F2 thì không có gì

- **Thiết kế** A24 dòng 159, 198: F2 là phím của Đổi tên tài liệu, cùng hàng với Ctrl+P. A24 dòng 202: dòng kết quả ghi «phím đã có».
- **App** `commands.ts:124` ghi «F2», mà F2 chỉ chạy khi focus đang ở nút tên (`app/src/lib/ui/basic/EditableTitle.svelte:168`). Ba phím khác đã thử trong danh sách (Ctrl+Shift+I, Ctrl+H, Ctrl+P) đều chạy từ vùng viết.
- **Cách thấy lại** Con trỏ trong bản văn, bấm F2: focus vẫn ở vùng viết, ô tên không mở. Đưa focus tới nút tên rồi bấm F2: mở ô tên.
- **Phiếu** P-F63 ca 6 ghi «F2 … dùng được» nhưng không nói bấm từ đâu.
- **Đề xuất** P-F63 ca 6 thêm: F2 khi con trỏ ở vùng viết cũng mở ô tên. Nếu không muốn vậy thì bỏ chữ «F2» khỏi dòng này.

### HD-276 · 🟡 · Menu nguồn của dòng chỉ tới menu không có

- **Thiết kế** A24 dòng 202: «Kết quả ghi nguồn menu». Mục đích là để lần sau tác giả tự tìm được.
- **App** «Tìm và thay · Thêm» (`commands.ts:68`, `vi.json:88`): Soạn thảo không có menu «Thêm»; lối thật là nút «Tìm» ở cuối thanh định dạng. «Mở nhanh · ⋯ tài liệu», «Đổi tên · ⋯ tài liệu»: menu ⋯ nay chỉ có ba mục mang ra ngoài và Ghi ý nhanh.
- **Đề xuất** P-F05 sẽ đưa cả ba mục vào ⋯ tài liệu, nên khi làm chỉ còn phải đổi nguồn của «Tìm và thay» thành «⋯ tài liệu». Thêm việc đó vào P-F05.

### HD-277 · 🟡 · Con chuột đứng yên làm sáng thêm một dòng, không phân biệt được dòng nào sẽ chạy

- **Thiết kế** HTML dòng 258 dùng chung một nền cho dòng rê chuột và dòng đang chọn: **nên sửa thiết kế**.
- **App** Làm đúng như vậy (`CommandPalette.svelte:527`). Khung mở ở giữa phía trên nên hay nằm dưới con chuột. Gõ «lá», bấm ↓, chuột để yên: «Chương 3» và «Chương 6» cùng nền `rgb(227, 234, 228)`, Enter mở Chương 6. Ở chủ đề Tối cũng vậy.
- **Trong app đã có cách đúng** `Dropdown.svelte:224` và `MenuList.svelte:121` cho chuột **di chuyển** thì dời luôn dòng đang chọn, nên không bao giờ có hai dòng sáng.
- **Đề xuất** Làm như hai chỗ đó và bỏ nền rê chuột riêng. Chỉ nghe chuột di chuyển, không nghe chuột đứng yên.

### HD-278 · 🟡 · Tên «Mở <tên màn>» khó tìm và có cặp gần trùng nhau

- **Thiết kế** A24 dòng 158: lệnh tên «Tạo hồ sơ Wiki».
- **App** Màn tạo hồ sơ thành «Mở Hồ sơ mới · Các màn»: gõ «tạo hồ sơ» hay «wiki mới» không ra, gõ «wiki» chỉ ra «Mở Wiki». Gõ «xuất» ra hai dòng «Xuất Markdown…» (Chương đang mở) và «Mở Xuất Markdown» (trang xuất cả Truyện), chữ không nói khác nhau ở đâu.
- **Phiếu** Khuôn «Mở <tên màn>» là Hợp đồng của P-B83, nên chỉ xin ngoại lệ cho hai màn này.
- **Đề xuất** Dùng «Tạo hồ sơ Wiki» và «Xuất cả Truyện ra Markdown…». Làm cùng P-F70.

## Đã khớp

- **Khung:** rộng 620 px, bo 14 px, cách đỉnh vùng app 72 px, canh giữa vùng giữa ở 1.440 và 1.100 px; ở 840 px co còn 586 px, mỗi bên cách mép vùng giữa 48 px; không cuộn ngang. Nền mờ 18 %. Mỗi dòng 40 px.
- **Phần tử, thứ tự:** ô tìm, phạm vi bên phải, nhóm kèm số đếm, tên kèm nguồn, phím bên phải, dòng gợi ý. Năm câu phạm vi và hai câu gợi ý trong ô đúng A24.
- **Mở nhanh:** gõ xong ở một Chương thì dòng đầu là «Viết tiếp · Chương 12 · Cầu Bến Gió»; gõ «12» ra đúng Chương 12.
- **Bảng lệnh:** tiền tố «>» lọc đúng; «>tập» ra Tập trung 1 kèm F11 ở màn mẫu; tối đa 8 dòng mỗi nhóm kèm «Còn n kết quả».
- **Tình huống:** đang tải, không khớp, chưa có Chương, kho chỉ đọc («Kho chỉ đọc»), khung chỉ xem («Khung chỉ xem», chỉ Tìm và thay mờ). Đọc lỗi thì phần đọc được vẫn hiện; Thử lại bằng phím xong focus về ô tìm. Tắt Ý tưởng thì «Ghi ý nhanh» biến mất.
- **Phím, focus:** Esc và chạy lệnh đều trả focus về vùng viết; Tab đi giữa ô tìm và Thử lại; Ctrl+P ở Thư viện, Tìm kiếm, Cài đặt không mở khung, đúng phiếu.
- **Màu:** chữ phụ trên dòng đang chọn 4,53 đến 5,36 : 1 ở năm chủ đề. Tương phản cao có viền ở dòng đang chọn.
- **Nợ hình đã xem:** P-B96: khung trong Soạn thảo thật, lệnh mờ «Khung chỉ xem», khối lỗi kèm Thử lại, chủ đề Tối, 840 px: khớp, trừ HD-275 đến HD-277. Còn Windows/WebView2.

**Thấy nhưng không ghi thành mục:**

- Đã có phiếu nhận: không có nút hay dòng nào mở Bảng lệnh bằng chuột (P-F05); «thư viện», «cài đặt», «sao lưu» không ra, «>» chỉ thấy 8 lệnh (P-F70); «mục lục» (P-F72); «tập trung» (P-E87); «công cụ» (P-E99); «@» hồ sơ (P-F15); mở khung làm vùng viết thấp đi 16 px, đo lại vẫn còn: 643 còn 627 px (P-F01); bóng của khối lỗi trong khung (HD-265, P-E28).
- Dòng «Viết tiếp» và dòng đầu «Gần đây» thường cùng là Chương đang mở, nên về Chương trước phải bấm ↓ hai lần. P-B96 đã ghi là chọn cách hẹp nhất. TL có thể cân nhắc bỏ Chương đang mở khỏi «Gần đây».
- A24 mục 9 muốn «thông báo ngắn» sau mỗi lệnh. App không báo sau lệnh bố cục hay định dạng vì kết quả thấy ngay trên màn: app hợp lý hơn.
- Khi tắt Timeline, Wiki, Ý tưởng ở Truyện, ba lệnh «Mở …» vẫn còn vì chúng mở trang chung của cả Thư viện.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
