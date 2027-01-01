# Đối chiếu giao diện · Cài đặt soạn thảo (lượt ba) · 01/01/2027 23:09 (UTC+07:00)

- **Main** 5acb1b0f8f81e64e2e6435e88b69d44fd866f9d5
- **Chuẩn dùng** theo bản sao: A22 mục 2, 3; A0, nhóm Cài đặt › Soạn thảo; P10b mục 2. Canvas gốc nay là `1798811808-2416`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, bộ dữ liệu mẫu. Từ lượt 31/12, mã của màn chỉ thêm bản thật (`LiveWritingSettings.svelte`, P-E57) và lựa chọn «Trừ bản tiếng Việt» (P-F79), nên trọng tâm là hai phần đó.
  - Bản thật `#/settings` › Soạn thảo: 1440 × 900 ở năm chủ đề Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối; 1100 × 900 và 820 × 900. Kho chỉ đọc, đang đọc, đọc lỗi, ghi lỗi. Tab hết một vòng, mũi tên, Enter, Esc. Cỡ «Rất lớn» ở 1440 và 1100.
  - Nơi nhận thiết lập: vùng viết của một Chương mới, hộp «Ghi ý», ô «Nội dung» của ý, ô ghi ý ở cột Ý tưởng.
  - Màn mẫu `#/p/settings-writing`: bình thường, lần đầu, không khớp, 200 thẻ, chỉ đọc, kho khóa, kho bận; hộp Thêm mục, Đổi tên, Ẩn và bước xem trước; 1440, 1100; ô màu ở năm chủ đề; Tương phản cao mô phỏng bằng `forced-colors`. Màn mẫu `#/p/story-settings`: hai hộp của nó, ở Sáng.
- **Chưa xem** Windows/WebView2, nên chưa thấy vạch gạch chân chính tả thật, chỉ đọc thuộc tính `spellcheck`; bản dịch tiếng Anh với «Trừ bản tiếng Việt» (có bộ thử của P-F79, lượt này không chạy); gộp mục và áp bộ tới cuối (mã không đổi). Năm chủ đề đặt bằng thuộc tính của trang, không qua ô Chủ đề. Màn mẫu không dựng riêng «đang tải», «lỗi».
- **Tóm tắt** Bản thật khớp phiếu; chỉ thêm một lệch nhỏ: hộp «Ghi ý» không theo phông, cỡ chữ đã chọn. 🔴 0 · 🟠 0 · 🟡 1. Mười mục cũ vẫn còn, tám mục đã có phiếu nhận.

## Sai lệch

### HD-510 · 🟡 · Hộp «Ghi ý» không theo phông và cỡ chữ của vùng viết

- **Thiết kế** P10b mục 2 có «Phông vùng viết», «Cỡ chữ» cho cả máy, nhưng không bảng nào nói hộp ghi ý có theo hay không. Căn cứ chính là P-E57, Bất biến 2: «Mọi vùng viết cùng một phông, cỡ: … nội dung ý tưởng»; phiếu chỉ kể ô ở `VaultIdeas.svelte`. Dòng mô tả trên màn cũng hứa «Dùng cho trang giấy, khung so sánh phiên bản và nội dung ý tưởng.»
- **App** Chọn cỡ «Rất lớn», phông Source Serif 4, rồi ghi một ý:

  | Cùng một nội dung | Phông | Cỡ / dòng |
  |---|---|---|
  | Ô «Nội dung» trong hộp «Ghi ý» (`app/src/lib/features/ideas/CaptureDialog.svelte:197`) | phông giao diện | 14 / 22 px |
  | Ô «Nội dung» sau khi lưu (`VaultIdeas.svelte:1012`) | Source Serif 4 | 26 / 45 px |

- **Tác giả gặp** người chọn chữ to cho dễ đọc vẫn phải gõ ý ở cỡ 14 px; lưu xong chữ mới to lên.
- **Cách thấy lại** Cài đặt › Soạn thảo, chọn «Rất lớn». Mở `#/p/ideas`, bấm «Ghi ý», gõ vài chữ rồi lưu; so hai ô.
- **Đề xuất** Ô «Nội dung» của hộp dùng cùng ba biến `--editor-font`, `--editor-font-size`, `--editor-line-height`. Nên vào P-F94 hàng 1b, vì hàng đó đã sửa đúng «hai ô nội dung ý tưởng» này cho gạch chân chính tả. Ô ghi ý một dòng ở con trỏ và ở cột thì giữ 14 px. Nếu TL muốn hộp giữ chữ giao diện thì sửa câu mô tả.
- **Phiếu đã dựng** P-E57.

## Đã khớp

- **Bố cục:** không cuộn ngang ở 1440, 1100, 820 px. Các dòng cao 63 px; dòng Phông cao 81 px ở 1100 vì mô tả xuống hai dòng; dòng độ dài cao 77 px (HD-504).
- **Màu:** ở năm chủ đề, chữ mô tả 12,5 px từ 5,02 đến 7,80 : 1 so với nền; chữ mẫu dùng đúng màu giấy, màu chữ của chủ đề.
- **Chữ mẫu:** đổi theo phông, cỡ ngay. «Rất lớn» ở 1100 px xuống bốn dòng, không tràn, dấu chồng không bị cắt.
- **Bàn phím:** Tab qua bảy điều khiển theo đúng thứ tự trên màn; mũi tên đổi phông và quay vòng; Esc đóng danh sách Cỡ chữ, giữ giá trị, con trỏ ở lại ô.
- **Ô độ dài:** đang gõ dở mà bấm «Trở lại» hay Ctrl+Shift+F thì số vẫn được lưu.
- **Gạch chân chính tả:** ba lựa chọn đúng P-F79, mặc định «Tắt»; vùng viết nhận `false` khi «Tắt», `true` khi «Mọi bản».
- **Tình huống:** đang đọc thì cả app ghi «Đang tải…», chưa cho đổi gì; đọc lỗi có câu báo; ghi lỗi thì về giá trị cũ, có «Thử lại», con trỏ ở lại công tắc; kho chỉ đọc khóa cả bảy dòng.
- **Màn mẫu:** hộp Thêm mục, Đổi tên, Ẩn, Áp bộ, Chuyển bản riêng, dải trùng tên và thông báo Hoàn tác như lượt trước; đóng hộp thì con trỏ về đúng nút.
- **Nợ hình P-E57:** nay đã xem nhóm Soạn thảo ở năm chủ đề và hai cỡ cửa sổ. Lệch ở HD-360, HD-501, HD-504, HD-510. Còn Windows, và vùng viết ở đủ bốn cỡ, ba phông. **P-B78, P-F75:** như lượt trước.
- **Đã có phiếu, không ghi:** báo lỗi của ô độ dài còn lại sau khi đổi phông (P-F94 hàng 1); ô ý tưởng vẫn để trình duyệt kiểm chính tả khi «Tắt» (MD-361, P-F94 hàng 1b); không nói mục độ dài đang ẩn (hàng 1c); kiểu ngoặc theo từng Truyện (P-G69); mô tả chưa giới hạn 540 px (P-F33 hàng 16).
- **Đã chốt khác thiết kế, không ghi:** cỡ chữ là danh sách bốn nấc, có chữ mẫu, chưa hiện Bộ danh sách và vai trò (P-E57).

## Mục cũ của màn này

Chưa mục nào sửa trên `main`.

- **Còn, chờ P-F42** (PR #1667 đang mở), đã chạy lại:
  - HD-122: Tím vẫn `rgb(224, 174, 138)` ở cả năm chủ đề; Xanh lam vẫn `rgb(35, 61, 50)` ở Sáng, `rgb(18, 35, 28)` ở Tối.
  - HD-124: kho chỉ đọc, công tắc khóa vẫn độ mờ 1. Nay thấy ở cả bản thật: «Tự đóng ngoặc», «Khôi phục tab khi mở lại» vẫn xanh đậm trong khi ba nhóm nút đoạn cạnh đó mờ 0,45.
  - HD-125: Tương phản cao, công tắc bật và tắt vẫn giống nhau từng byte ảnh.
  - HD-126: chữ gợi ý của ô tìm trong danh sách vẫn `rgb(117, 117, 117)`.
  - HD-127: dải kho chỉ đọc vẫn nền hồng, cả ở bản thật.
  - HD-128: mục đã ẩn vẫn mờ 0,5.
  - HD-359: công tắc vẫn không có chữ «Bật», «Tắt», cả ở bản thật.
- **Còn, chờ P-F94:** HD-360. Bản thật cũng xếp «Tự đóng ngoặc» trước «Kiểu ngoặc kép», và cả hai nằm trong khối Chữ.
- **Còn, làm khi nối Bộ danh sách:** HD-129, tiêu đề màn mẫu vẫn 34 px có chân.
- **Còn, chờ chủ dự án:** HD-123 (Kế hoạch đợt 5, 6). P-G69 nay nhận hộp «Cài đặt của Truyện» với hai mục kiểu ngoặc và số Chương đầu; Bộ danh sách và bộ định dạng vai trò vẫn chưa có phiếu.
