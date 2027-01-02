# Đối chiếu giao diện · Trang Truyện (lượt hai) · 31/12/2026 04:11 (UTC+07:00)

- **Main** 04cb06c57b1abeebdaa73395074fdcf7dd5b1333
- **Chuẩn dùng** theo bản sao: A21 mục 2 và A26 (bản `1798614438-7b78`, 30/12), B2, A0 (trang Truyện), A1.2 #119, #121. Lượt này không mở canvas gốc.
- **Vì sao soát lại** từ lượt 29/12 18:10, trang có thêm hàng tab (P-F18), Lưu trữ (P-E33), xếp Chương ngoài Quyển (P-F06), hình Quyển mới (P-E15), liên kết Bộ công cụ (P-E04).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu do phiên tự đặt (2 Quyển gồm 6 và 25 Chương, 3 Chương ngoài Quyển, 3 bản thảo):
  - Sáng ở 1440 × 900, 1100 × 900, 1440 × 620; Tối ở 1440 × 900, tab Tiến độ ở 1100 × 900. Ngà, Đồng cỏ, Giấy ấm chỉ chụp, không soi.
  - Tình huống: đủ dữ liệu, Truyện trống, tên và mô tả dài, Chương và Quyển chưa đặt tên, đang tải, lỗi đọc, không tìm thấy, chỉ đọc.
  - Đã mở: ba tab; ⋯ và nhãn của Chương ngoài Quyển; hộp Dời (cả hai bước, đã dời thử), Lên, Xuống; bước 1 của hộp Gom; Lưu trữ Chương và bản thảo; Hoàn tác lưu trữ Chương; kiểu Cột và Lưới.
  - Bàn phím: 26 lần Tab đầu, mũi tên ở hàng tab, Esc ở menu và hộp.
- **Chưa xem** Windows/WebView2; Tương phản cao; bìa có ảnh thật; kéo thả Chương; hộp Lưu trữ của Chương có mục đi kèm; Cần xử lý khi có việc và các hộp của Tiến độ (hai màn đó có lượt riêng); Thuật ngữ bản dịch.
- **Tóm tắt** Lệch đáng sửa nhất: đầu trang có bìa lớn nay đứng trên cả Cần xử lý và Tiến độ, nên nội dung tab bắt đầu ở y 502. 🔴 0 · 🟠 2 · 🟡 2.

## Sai lệch

### HD-303 · 🟠 · Đầu trang bìa lớn đứng trên mọi tab, đẩy nội dung xuống nửa dưới cửa sổ

- **Thiết kế** A26 (HTML dòng 600) và A21 mục 2 (HTML dòng 471, CSS dòng 368–373): trên hàng tab chỉ có «Thư viện», tên Truyện 26 px kèm một dòng số liệu. Dựng riêng khối này bằng CSS của A21 ở 1440 px: cao 118 px, tính cả hàng tab. A1.2 #119: trang ở A20–A28 cao hết vùng.
- **App** `StoryPage.svelte:466–532` vẽ cùng một đầu trang cho cả ba tab. Hàng tab ở y 457, nội dung tab bắt đầu ở y 502, tức 466 px dưới dải khung. Ở cửa sổ cao 620 px, tab Tiến độ chỉ còn 118 px: thấy hàng tab con và ô «Truyện chưa có nơi đăng», không thấy Chương nào.
- **Cách thấy lại** Trang Truyện mẫu, 1440 × 620, bấm «Tiến độ».
- **Phiếu** P-F18 chủ ý không đổi đầu trang, để P-E82. P-E82 lại ghi bìa 184 × 276 px, nên nội dung tab vẫn ở khoảng y 454. P-T25 có hỏi đầu trang ở cửa sổ cao 620 px, nhưng chỉ cho khung danh sách của tab đầu, và chưa vẽ.
- **Đề xuất** P-E82 thêm một ca: ở Cần xử lý, Tiến độ (sau này cả Wiki, Ý tưởng) đầu trang gọn như A26. Tab đầu có giữ bìa hay không thì chờ P-T25. Phần gọn này không cần chờ kiểu danh sách mới, có thể tách ra làm trước.

### HD-304 · 🟠 · Hàng tab trôi mất khi cuộn; đổi tab thì trang nhảy về đầu

- **Thiết kế** A21 mục 2 và A26: chỉ danh sách và trang đọc cuộn (`.ls-b`, `.ls-pb`), hàng tab luôn ở trên.
- **App** Cả trang cuộn (`.scroll-pane`, cao 2.248 px với dữ liệu mẫu). Cuộn 700 px thì hàng tab ở y −243, muốn đổi tab phải cuộn ngược lên. Cuộn 400 px rồi bấm «Tiến độ»: hàng tab nhảy từ y 57 xuống y 457, tab vừa bấm rời khỏi chỗ con trỏ 400 px. Bấm Lùi thì về đúng chỗ cuộn cũ, đúng ý.
- **Cách thấy lại** Trang Truyện mẫu có 34 Chương, 1440 × 900, cuộn tới khi hàng tab sát dải khung rồi bấm tab khác. Đo hai lần, ở 900 và 620 px, kết quả như nhau.
- **Phiếu** P-E73 chỉ làm hàng tab dính ở Thư viện (HD-07). Chưa thấy phiếu nào nhận trang Truyện.
- **Đề xuất** Dùng lại cách dính của P-E73 cho `.page-tabs`, và khi đổi tab lúc hàng tab đang dính thì giữ nguyên chỗ của nó. Làm cùng HD-303.

### HD-305 · 🟡 · Tên hay mô tả dài làm bìa bị kéo cao, mất tỉ lệ 2:3

- **Thiết kế** B2 (CSS dòng 99–100): `align-items:start`, bìa luôn 2:3.
- **App** `.head` (`StoryPage.svelte:853`) không đặt `align-items`, nên bìa giãn theo cột chữ dù `CoverField.svelte:131` có `aspect-ratio: 2 / 3`. Bìa thường 216 × 324 px. Tên 150 chữ cái kèm mô tả ngắn ở 1100 px: 216 × 399. Mô tả bốn đoạn ở 1440 px: 216 × 339.
- **Cách thấy lại** Đặt tên Truyện dài khoảng 150 chữ cái, cửa sổ 1100 px, đo `header.head .cover`.
- **Phiếu** P-E82 (bìa 184 × 276 px) chưa nêu ca này. Khi mô tả sửa được tại chỗ thì sẽ gặp thường hơn.
- **Đề xuất** Thêm `align-items: start` cho `.head` và một ca mô tả dài vào P-E82.

### HD-306 · 🟡 · ⋯ của Chương không có «Mở ở khung Phụ»

- **Thiết kế** A21 (bản chữ dòng 27) có «Mở ở khung Phụ» trong menu Chương; mục 2 (dòng 100) có nút «Mở cạnh» ở trang đọc của Chương.
- **App** Menu chỉ có Mở, Dời…, Lên, Xuống, Lưu trữ. Thành phần đã có sẵn mục này (`ChapterRows.svelte:131`) nhưng `LiveChapters.svelte:484` không truyền hàm.
- **Cách thấy lại** Trang Truyện mẫu, bấm ⋯ của một Chương ngoài Quyển.
- **Phiếu** P-E02 để lại vì chờ P-B95. P-B95 và P-E84 (Ctrl+Enter mở khung phụ từ Mở nhanh) nay đã xong. P-E82, P-E91 không nhắc tới mục này.
- **Đề xuất** P-E82 và P-E91 nhận «Mở cạnh» khi dựng trang đọc, dùng lối mở khung phụ của P-E84.

## Đã khớp

- **Hàng tab:** cao 44 px, chữ 14 px, tab đang mở gạch màu nhấn, đúng A1.1. Mũi tên đổi tab, focus ở lại tab; Quyển đang gập và kiểu Lưới còn nguyên khi quay lại.
- **Dời, thứ tự kể:** hộp rộng 560 px; ô Vị trí có «Đầu Truyện» và mọi Chương kèm Quyển; bước 2 ghi «34 → 4» và «30 Chương khác đổi số»; dời xong focus theo Chương tới chỗ mới. Xuống mờ ở Chương cuối Truyện. Esc trả focus về ⋯.
- **Lưu trữ:** Chương và bản thảo không có mục đi kèm thì cất ngay, thông báo có Hoàn tác và «Xem trong Lưu trữ», focus sang dòng kế. Hoàn tác xong focus về đúng Chương.
- **Quyển:** hai lệnh ngay dưới tên, mũi tên gập, bóng bìa; Quyển chưa đặt tên vẫn ghi «Quyển 2 · chưa đặt tên».
- **Chỉ đọc:** mọi lệnh ghi trong ⋯ mờ, «Mở» vẫn bấm được. 1100 px không cuộn ngang ở cả ba tab.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-F18: hàng tab khớp A1.1 về cỡ; đầu trang phía trên lệch (HD-303, HD-304). Không có biểu tượng và số đếm: đã ghi Chỗ lệch, P-F41 cũng chốt không ghi số.
- P-F06: dòng «Sau Chương 6 · … (Quyển 1)» đọc rõ ở Sáng và Tối; hộp Dời khớp. Chưa xem dòng mờ ở trang Quyển.
- P-E33: nút Lưu trữ ở dòng bản thảo và thông báo đã xem. Chưa xem các hộp.
- P-E15: kiểu Cột và Lưới ở trạng thái thường khớp. Chưa xem lúc rê chuột.
- P-E04: chỉ xem liên kết «Bộ công cụ» ở trang này.

**Thấy nhưng không ghi thành mục:**

- Dòng bản thảo cao 34 px mà nút 32 px, nút ở hai dòng liền nhau gần chạm nhau. A1.2 #121 dời nút sang trang đọc và P-F08 dựng lại danh sách này.
- Dải «Kho đang mở chỉ đọc» ở tab Cần xử lý nền hồng: HD-127, P-F42.
- Timeline còn là liên kết: P-F18 ghi chờ chủ dự án. Wiki, Ý tưởng: P-F41. Hành trình viết, Thuật ngữ: P-E99, P-F61.
- Hết việc ở Cần xử lý vẫn có «Về Thư viện»: HD-245, P-F67.

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-13 | còn | «Chương mới» vẫn là nút chính. P-E82 đang chờ P-T25 |
| HD-14 | sửa một phần | có tab Cần xử lý, Tiến độ (P-F18); Wiki, Ý tưởng chờ P-F41 |
| HD-15 | còn | không có ⋯ của Truyện; thêm liên kết «Bộ công cụ» vào hàng nút |
| HD-16 | còn | «Chưa chọn», «Chưa có số chữ»; mô tả không sửa được |
| HD-17 | còn | Quyển 25 Chương hiện hết; P-E82 đổi sang cuộn liền theo P-T25 |
| HD-18, HD-19, HD-20 | còn | P-E82 |
| HD-21 | còn | có `role="status"`, chưa có `aria-busy`; P-E79 |
| HD-22, HD-23 | còn | bìa 216 px; «24 chữ» |
| HD-33 | còn, cả ở trang này | bấm «Thử lại» xong focus về `body`; P-E91 ca 6 |
