# Đối chiếu giao diện · Ray và cột công cụ, cột Timeline (lượt bốn) · 02/01/2027 20:11 (UTC+07:00)

- **Main** 2748e1c1d71400678ea103bacbe51d038439004e
- **Chuẩn dùng** theo bản sao: A0 (ray, cột, bảng Timeline), T4, A25 mục 2, A1.1. Canvas gốc không đọc được ở phiên chạy tự động.
- **Vì sao soát lại** từ lượt 01/01 15:11, P-F79 Phần 2 đổi cột Timeline (thẻ lỗi dưới đầu cột, thanh «Đang tô…» ở đáy, viền cảnh dự kiến), P-F88 đổi chú giải của nút sang nhãn nổi.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ và chủ đề: 1440 × 900 Sáng, 1100 × 900 Tối; thêm 1000 và 900 px (cột nằm đè); Ngà, Đồng cỏ, Giấy ấm đo màu. Tương phản cao giả lập bằng `forced-colors` ở cả hai cỡ. Cột 240 đến 420 px.
  - Tình huống: 1, 11 và 12 cảnh; truyện 12 Chương; tên cảnh 122 ký tự; cảnh mất chỗ gắn; Chương trong Quyển; Chương kề đang tải, đọc lỗi, ở Lưu trữ; đọc lại lỗi sau khi thêm và xóa cảnh; kho chỉ đọc; bản thảo độc lập.
  - Đã mở: ⋯ của bảng và của cảnh, cửa sổ lớn, «Sắp xếp và ẩn», hộp xóa cảnh, Bảng lệnh, Tập trung.
  - Bàn phím: Tab hết cột và hết cửa sổ lớn; ↑ ↓ Home End Esc trên ray; Home, End, ← ở tay kéo; Ctrl+Shift+L; F11.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; Telex, VNI; cột bên trái (app thật chưa đổi được); bố cục Hai cột; bảng Ghi chú ở màn mẫu; Chương từ 100 trở lên (chỉ đo bề rộng chữ). Bên trong cột Kiểm tra, Ý tưởng, Phiên bản có lượt soát riêng.
- **Tóm tắt** Lệch đáng sửa nhất: ở Tương phản cao, bấm một cảnh thì trang viết không đổi một điểm ảnh nào, không biết cảnh nằm ở đâu. 🔴 0 · 🟠 1 · 🟡 4. Sáu mục cũ đã sửa, chín mục còn chờ phiếu.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`. Tệp mã không ghi thư mục thì ở `app/src/lib/features/scene-forms/`. Mỗi mục đều thấy ở 1440 Sáng và 1100 Tối, mỗi cỡ một lần mở app riêng.

### HD-585 · 🟠 · Tương phản cao: bấm cảnh mà đoạn trên trang không được tô

- **Thiết kế** T4 §2, §3: «Bấm khối: tô đoạn trên trang». A25 (HTML dòng 327) tô bằng nền 22% màu nhấn, chưa vẽ Tương phản cao.
- **App** Cảnh «Hiên nhà» ở đoạn 2–3, bấm thẻ: cột ghi «Đang tô đoạn 2–3 · Hiên nhà», hai đoạn đã mang dấu `data-scene-passage`, nhưng ảnh chụp vùng viết trước và sau khi bấm giống hệt nhau. `.scene-passage` chỉ có nền (`app/src/app/DocPane.svelte:1006`), Tương phản cao bỏ nền đó; khối `forced-colors` của tệp (dòng 1076) không kể tới. Dải «Chưa gắn cảnh» dùng chung dấu này nên cũng vậy.
- **Cách thấy lại** Bật `forced-colors`, tạo cảnh từ đoạn 2–3, bấm cảnh đó ở cột.
- **Đề xuất** Thêm `outline` hoặc vạch bên `Highlight` cho đoạn đang tô. Chỗ tìm thấy đã có cách riêng ở `app/src/lib/editor/DocEditor.svelte:221`. Nên vào P-C53 cạnh hàng 10 (HD-554, dòng đang tô của cột Kiểm tra).
- **Phiếu đã dựng** P-B48, P-F14.

### HD-586 · 🟡 · Cửa sổ lớn: chỗ chừa cho thanh «Đang tô…» thành một dải xám trống, che thẻ cảnh

- **Thiết kế** HTML dòng 2193: thanh «Đang tô…» chỉ hiện khi đang tô. P-F79 Phần 2 hàng 2 chọn chừa sẵn chỗ ở đáy **cột**, chưa tô thì để trống; không nói tới cửa sổ lớn.
- **App** Trong cửa sổ lớn, chỗ chừa cao 40 px, dính ở đáy hộp và mang màu nền của cột (`ScenePanel.svelte:536` đến `543`):
  - Chưa tô gì vẫn thấy một dải khác màu: #F3F5F2 trên hộp trắng ở Sáng, #19231F trên #232F28 ở Tối.
  - Danh sách dài hơn hộp thì dải đó che ngang một thẻ: thấy mất tên cảnh, dòng phụ lại lòi ra bên dưới.
  - Đi bằng Tab ở cửa sổ cao 700 px: thẻ cảnh 8, cảnh 9 và nút ⋯ của chúng nhận focus khi bị che 29 đến 40 px trong 32 đến 52 px.
- **Cách thấy lại** Chương có 12 cảnh, ⋯ của bảng › Mở cửa sổ lớn, nhìn đáy danh sách; rồi bấm Tab tới cảnh 8.
- **Đề xuất** Trong cửa sổ lớn bấm cảnh là hộp đóng, nên chỉ vẽ thanh khi đang tô, nền theo hộp, và cho vùng cuộn `scroll-padding` bằng chiều cao thanh. Nên vào P-F94 hàng 19, phần đang sửa đáy cửa sổ lớn.
- **Phiếu đã dựng** P-F79.

### HD-587 · 🟡 · Thêm hay xóa cảnh xong mà đọc lại lỗi: mất cả danh sách đã đọc, con trỏ về `body`

- **Thiết kế** Bản sao chưa vẽ ca này. P-F27 (dòng 102) đã chốt cho Timeline của Truyện: lưu xong mà đọc lại lỗi thì thông báo nổi có «Thử lại», focus không về `body`. P-F14 hàng 4: thêm cảnh thì «tên mở sẵn để gõ».
- **App** Bấm «Cảnh dự kiến», cảnh đã ghi, chỉ lượt đọc lại lỗi: thông báo «Đã thêm cảnh dự kiến.» hiện, còn cả danh sách bị thay bằng «Chưa đọc được cảnh của Chương 2…», ô tên không mở, focus về `body` nên tên gõ tiếp không vào đâu. Xóa cảnh cũng mất danh sách, focus thì về cột. «Thử lại» được thì danh sách trở lại và ô tên mở. `scene-book.svelte.ts` vẫn giữ bản đọc trước, nhưng `problem` (`ChapterScenes.svelte:235`) che đi.
- **Cách thấy lại** Đặt lỗi `db.busy` cho lượt `tlChapterScenesGet` kế tiếp rồi bấm «Cảnh dự kiến».
- **Đề xuất** Làm như P-F27: giữ danh sách cũ, «Thử lại» nằm ở thông báo; focus không về `body`. Nên vào P-F94 cạnh hàng 20 (HD-475, cùng chỗ mã).
- **Phiếu đã dựng** P-F14, P-F79.

### HD-588 · 🟡 · Cột hẹp hơn 280 px: đầu cột mất số Chương

- **Thiết kế** HTML dòng 2185: tên Chương chiếm phần giữa của cả hàng, hai bên chỉ có ‹ ›. Số Chương là thứ để biết đang xem cột nào.
- **App** «+ Cảnh dự kiến» đứng cùng hàng nên phần cho tên chỉ còn 45 px ở cột 240 px, 51 ở 250, 57 ở 260, 62 ở 270; «Chương 2» cần 58 px, «Chương 12» cần 64 px. Kết quả là «Chư…» ở 240 px; dòng dưới chỉ có tên Chương, không có số. Từ 280 px thì đủ (đo tới «Chương 120»).
- **Cách thấy lại** Mở cột, focus tay kéo, bấm Home.
- **Đề xuất** Dưới 280 px thì nút «Cảnh dự kiến» chỉ còn dấu +, hoặc chữ rút còn «Ch. 12». Lượt 31/12 ghi «đầu cột một hàng ở cả 240 px» là đã khớp vì chỉ xét số hàng.
- **Phiếu đã dựng** P-F14 (hàng 9).

### HD-589 · 🟡 · Nhãn nổi của ⋯ dài gần hết màn, che chính cảnh đang chọn

- **Thiết kế** Bản sao chưa vẽ nhãn này. P-F88 hàng 18 thêm nhãn nổi để biết **tên nút**.
- **App** Tên cảnh 122 ký tự, rê chuột lên ⋯ của cảnh: nhãn «Lệnh cho cảnh …» một dòng dài 861 px, che ngang bài viết từ x 153 đến 1.015 (cửa sổ 1.100 px) và che ba dòng tên trên thẻ. `IconTipLayer.svelte:52` chỉ giới hạn bằng bề ngang cửa sổ.
- **Cách thấy lại** Tạo cảnh tên dài, rê chuột lên ⋯ của cảnh.
- **Đề xuất** Nhãn nổi của nút ⋯ chỉ cần «Lệnh cho cảnh này», tên đủ vẫn để ở `aria-label`; hoặc đặt bề rộng tối đa chừng 280 px cho mọi nhãn nổi. Nên vào P-F54 hàng 20c, 20d, nơi đang sửa nhãn nổi.
- **Phiếu đã dựng** P-F88 (hàng 18).

## Đã khớp

- **Chương kề đọc lỗi, ở Lưu trữ:** còn ‹ ›, «Đang xem cột…», nút về; câu lỗi nêu đúng tên Chương; focus ở nút còn lại của hàng.
- **Tô ở cột:** thẻ không xê dịch, bấm đúp thì bật rồi tắt đúng chỗ, «Bỏ tô» luôn thấy ở đáy, focus về thẻ. Tên 122 ký tự cắt ở hai dòng, chú giải đủ.
- **Cửa sổ lớn:** chọn cảnh xong focus về đúng thẻ ở cột; Esc về nút ⋯.
- **Đang tải:** chỉ có tên Chương. Chương trống: «Chương này chưa có cảnh.»
- **Kho chỉ đọc:** một câu báo duy nhất ở cả bốn cột; cột Timeline không có nút ghi.
- **Ray:** ↑ ↓ đi vòng, Home, End, Esc về vùng viết; nhãn nổi của nút đóng có phím tắt.
- **Cột nằm đè:** ở 1.000 và 900 px cột nằm đè từ y 80. Ở 1.100 px cột 280 px đứng cạnh, vùng viết 588 px, đúng P-F63.
- **Cột dài:** không cuộn ngang ở 240 đến 420 px; thêm cảnh thì cuộn tới ô tên.

**Nợ hình P-F79 nay đã xem** (Chromium; chưa thay lượt duyệt trên Windows), chỉ phần cột Timeline: thẻ lỗi dưới đầu cột khớp; thanh «Đang tô…» ở đáy cột khớp, ở cửa sổ lớn lệch HD-586; viền đứt đạt 3,42 : 1 trở lên ở năm chủ đề, khớp. P-F88: nhãn nổi của nút đóng khớp, của ⋯ lệch HD-589.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** danh sách gọn thay khối theo độ dài, không có chú giải màu loại cảnh (P-F14, A0 chờ P-T25); bảng Ghi chú (P-G01), bảng Tài liệu (P-T25); giờ của cảnh (P-E40); ở 900 px thông báo đè lên câu «Đang tô…» (dưới 1.100 px, tự tắt).

## Mục cũ của màn này

- **Đã sửa 02/01 (P-F79), đã thử lại:** HD-323, HD-324, HD-325, HD-326, HD-328, HD-330.
- **Còn, đã thử lại:** HD-472 chờ P-F91; HD-473, HD-474, HD-475 chờ P-F94; HD-327 chờ P-F67; HD-329 chờ P-F05.
- **Còn, chờ phiếu, không thử lại:** HD-57 (P-G01, P-T25); HD-61 phần nhớ qua lần mở app và HD-67 (P-E49).
