# Đối chiếu giao diện · Thư viện: kệ Truyện · 01/01/2027 10:10 (UTC+07:00)

- **Main** fa6f6e4de2223d6b28cad0ef6cb0095566b92fcc
- **Chuẩn dùng** theo bản sao: B1, A0, A1.1 §6, A1.2 (#120, #121), A26; đặc tả Lilikan-09. Phiên này không đọc được nội dung canvas gốc; canvas đang ở bản `1798709977-b9b2`, mới hơn bản sao (`1798614438-7b78`), nên bảng có thể đã đổi. Bảng B1 được dựng bằng Chromium ở 1440 × 900 để đo cạnh app.
- **Lượt thứ ba của màn này.** Từ lượt 31/12 03:09, P-E73 (đầu trang, tìm, sắp, thẻ đủ số liệu, #1564) và P-E78 (chỗ đặt kho, #1577) đã gộp. Lượt này xem phần mới và soát lại HD-01 đến HD-12, HD-299 đến HD-302.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với dữ liệu mẫu:
  - Cỡ: 1440 × 900, 1100 × 900; thêm 1100 × 600 (dải tab) và 1920 × 1080.
  - Chủ đề: Sáng, Tối; thêm Tương phản cao.
  - Tình huống: 25 Truyện, 60 Truyện (ba trang), kho rỗng, đang tải lần đầu, đang đọc trang 2, lỗi đọc Kệ, lỗi điểm Viết tiếp, lỗi đọc bản thảo, lỗi tạo Truyện, kho bị khóa, chỉ đọc, chỉ đọc và rỗng, sao lưu lỗi, có chỗ Viết tiếp.
  - Đã mở: menu ⋯, «Nhập gói…» khi chỉ đọc, «Sắp xếp», «Mỗi trang», hộp «Đưa vào Truyện», năm tab dưới Kệ, tìm có và không có kết quả.
  - Bàn phím: Tab từ tiêu đề tới Kệ; mũi tên, Home, End ở dải tab; Enter, Esc ở menu, ô chọn và hộp; Ctrl+N khi chỉ đọc.
- **Chưa xem** Windows/WebView2, lõi thật, bìa có ảnh thật, ba chủ đề còn lại, bộ gõ thật. Dòng «Kho của bạn ở…», dòng nhắc cùng ổ và dòng «Chưa có bản sao lưu» không hiện trong các tình huống đã dựng nên chưa xem hình. Nội dung tab Wiki, Ý tưởng, Timeline, Lưu trữ là màn khác.
- **Tóm tắt** Đầu trang mới khớp B1 về thứ tự và chỗ đặt. Lệch đáng sửa nhất: dòng Viết tiếp không còn nói Chương thuộc Truyện nào. 🔴 0 · 🟠 2 · 🟡 4.

## Sai lệch

### HD-453 · 🟠 · Dòng «Viết tiếp» không nói Chương thuộc Truyện nào

- **Thiết kế** Lilikan-09 dòng 1106: Viết tiếp ở trên cùng Thư viện «hiện tên truyện/bản thảo, chương hoặc vị trí gần nhất». B1 (HTML dòng 155) chỉ vẽ «Viết tiếp · Chương 12 · Cầu Bến Gió», cũng thiếu tên Truyện.
- **App** `LiveResumeCard.svelte:90–104` dựng dòng từ số và tên Chương, không lấy tên Truyện. Viết ở Chương 1 của «Mùa gió chướng» rồi về Thư viện: «Viết tiếp · Chương 1 · Cầu Bến Gió». Viết ở Truyện vừa tạo: «Viết tiếp · Chương 1 · Chương chưa đặt tên». Chú giải chỉ có «v1 · sửa 10:09 1/1/27»; nút không có chú giải. Thẻ trước P-E73 có tên Truyện (lượt 31/12).
- **Cách thấy lại** `#/library`, «+ Tạo Truyện», «Chương mới», gõ một câu, chờ lưu, bấm Thư viện.
- **Đề xuất** Thêm tên Truyện: «Viết tiếp · Mùa gió chướng · Chương 12 · Cầu Bến Gió»; hẹp thì cắt tên Chương, chú giải có đủ. **Nên sửa cả thiết kế** B1, A0: kho nhiều Truyện thì «Chương 1» không đủ để nhận ra.
- **Phiếu đã dựng** P-E73, P-E26.

### HD-454 · 🟠 · «Trang sau» đổi thẻ nhưng vẫn đứng ở cuối Kệ

- **Thiết kế** Không bảng nào ghi chỗ cuộn sau khi sang trang; B1 không có phân trang ở Kệ. Cùng loại với HD-151 (Wiki), TL đã nhận ở P-F54.
- **App** `LibraryPage.svelte:371–376` (`turn`) chỉ đổi số trang. Đo với 60 Truyện, 24 mỗi trang:

| Cửa sổ | Chỗ cuộn trước và sau | Thẻ đầu của trang mới | Thẻ thấy trọn |
|---|---|---|---|
| 1440 × 900 | 659 px, không đổi | y −457, ngoài khung nhìn | 10 trên 24 |
| 1100 × 900 | 1.004 px, không đổi | y −802, ngoài khung nhìn | 9 trên 24 |

- **Cách thấy lại** Kho từ 49 Truyện; hoặc dữ liệu mẫu, «Mỗi trang» 12 mục, cửa sổ 1100 × 600, bấm «Trang sau»: thẻ đầu ở y −674.
- **Đề xuất** Trang mới hiện xong thì đưa đầu khu Truyện về đỉnh khung nhìn, giữ focus ở nút như nay. Làm cùng P-F54 ca «sang trang thì về đầu».
- **Phiếu đã dựng** P-E73.

### HD-455 · 🟡 · Tạo Truyện lỗi: dải lỗi đẩy Kệ xuống, không có «Thử lại», không tự mất

- **Thiết kế** A1.1 §6, hàng «Kho đang bận»: câu báo «và Thử lại tại chỗ».
- **App** `LibraryPage.svelte:490–491`: khối lỗi chèn giữa đầu trang và khu Truyện, không truyền `onretry`. Nút «+ Tạo Truyện» vừa bấm từ y 158 xuống y 230, rời khỏi con trỏ. Tìm «bến» xong, khối lỗi vẫn còn.
- **Cách thấy lại** Đặt lỗi `libStoryCreate`, `db.busy` ở `lilikanSample.faults`, bấm «+ Tạo Truyện».
- **Đề xuất** Thêm «Thử lại» gọi lại `createStory`; đặt câu báo ngay dưới hàng nút của khu Truyện để nút không dời chỗ; đổi điều kiện Kệ thì bỏ câu báo.
- **Phiếu đã dựng** P-B03, P-E73.

### HD-456 · 🟡 · Bìa trên thẻ Kệ lùi vào 13 px; Tương phản cao mất hẳn khung bìa

- **Thiết kế** B1 (HTML dòng 71–73): bìa chạm ba mép thẻ, chỉ phần chữ có đệm 12 px. Ở 1440 × 900 thẻ 170 px, bìa 168 px.
- **App** `LibraryPage.svelte:1102`: đệm 12 px cho cả thẻ. Thẻ 158,5 px, bìa 132,5 px; chạm mép thì bìa là 156,5 px. Tương phản cao: `.cover` không viền, không nền, thẻ chỉ còn khoảng trống với tên ở cuối (lượt 31/12 đã ghi thêm cho P-E73, chưa làm).
- **Cách thấy lại** `#/library`; bật `forcedColors: "active"`.
- **Đề xuất** Bỏ đệm ở thẻ, để đệm ở phần chữ, `overflow: hidden`. Tương phản cao: viền 1 px cho bìa, thêm vào P-F42 hàng 2g (nay chỉ kể ô bìa ở HD-310). Tên ở dưới bìa và bìa mặc định một màu là chỗ đã chốt, không tính.
- **Phiếu đã dựng** P-B20, P-E73.

### HD-457 · 🟡 · Hàng đầu khu Truyện cao thêm 16 px; dòng giải thích bản thảo dính danh sách; tab chưa có biểu tượng

- **Thiết kế** B1: hàng đầu khu Truyện cao 36 px, mọi phần canh giữa (dòng 64); dưới câu giải thích có 10 px rồi mới tới danh sách (dòng 60); mỗi tab có biểu tượng 17 px, số đếm 12 px màu nhạt (dòng 57, 59).
- **App**
  - `LibraryPage.svelte:938`, `:946`: nhãn «Tìm Truyện» nằm trên ô nên hàng cao 52 px; lúc đang tải 32 px. Kho trên 12 Truyện: thẻ thật thấp hơn thẻ chờ 20 px (y 182, rồi 202).
  - `:839`, `:1015–1020`: `.about` đặt 12 px ở dưới, nhưng `.muted` viết sau có `margin: 0` nên xóa mất. Khoảng hở đo được 0 px.
  - `LibraryGroups.svelte:35–44`: số nằm chung trong nhãn, cùng cỡ 14 px và cùng màu; không tab nào có biểu tượng. P-B62, P-B59 đã ghi là chưa làm, chưa phiếu nào nhận tiếp.
- **Cách thấy lại** `#/library`, cuộn xuống tab Bản thảo.
- **Đề xuất** Nhãn ô tìm đưa vào trong ô (kính lúp, chữ gợi ý; giữ tên đọc), khung chờ giữ sẵn chiều cao này. Dời `.about` xuống sau `.muted`. Biểu tượng và cỡ số của tab: làm khi sửa `LibraryGroups` lần tới (P-F97 hoặc P-E79).
- **Phiếu đã dựng** P-E73, P-B59, P-B62.

### HD-458 · 🟡 · Tìm Truyện: số kết quả không được đọc lên, tiêu đề đọc như cả kho chỉ có 2 Truyện

- **Thiết kế** A0 (HTML dòng 1755), ô tìm ở Lưu trữ: số kết quả nằm trong `role="status"`.
- **App** `LibraryPage.svelte:569`, `:623`: gõ «bến» thì tiêu đề đổi «Truyện · 26» thành «Truyện · 2», không có chữ nào nói đang lọc. Câu «Không có Truyện nào tên có «zzzz».» và tiêu đề đều không thuộc vùng `role="status"`; vùng duy nhất được đọc là «Trang 1 / 1».
- **Cách thấy lại** `#/library`, gõ vào «Tìm Truyện».
- **Đề xuất** Lúc đang tìm, tiêu đề giữ «Truyện», cạnh đó ghi «2 Truyện khớp» có `role="status"`; không khớp thì đọc câu báo.
- **Phiếu đã dựng** P-E73.

## Đã khớp

- Đầu trang: tiêu đề, dòng Viết tiếp, rồi «Viết tiếp», «Tạo nháp», ⋯ ở bên phải, đúng thứ tự B1. Chưa có chỗ viết thì «Tạo nháp» là nút chính.
- Tab đi đúng thứ tự nhìn thấy: Viết tiếp, Tạo nháp, ⋯, ô tìm, Sắp xếp, «+ Tạo Truyện», thẻ.
- Menu ⋯, «Sắp xếp», hộp «Đưa vào Truyện»: Esc trả focus về đúng nút. «Xóa tìm» trả focus về ô tìm.
- Thẻ: tên tối đa hai dòng, số Quyển và Chương, lần sửa cuối; «Chưa chia Quyển · …» đúng chữ.
- Đổi trang: `aria-busy`, Kệ mờ 0,6, nhãn «Trang 1 / 2» giữ tới khi thẻ đổi.
- Dải tab dính ở 1100 × 600: đổi đủ năm tab mà tab vừa bấm đứng yên một chỗ; mũi tên, Home, End chạy đúng.
- Kho rỗng, lỗi đọc Kệ: đúng câu và nút, ở Sáng; kho rỗng còn khớp ở Tối 1100 px.
- Chỉ đọc: nút ghi mờ, Ctrl+N không tạo gì và có câu báo. Dải thứ hai ở tab Wiki là HD-434 (P-F97); «Nhập gói…» không có dải là HD-437 (P-F98).
- Không cuộn ngang ở 1440 và 1100 px. Lưới dùng hết bề ngang ở 1920 px.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E73: hàng tiêu đề, dải chỉ đọc, dải «Sao lưu lỗi», dải tab dính và vạch ngăn: khớp hoặc đúng chốt của TL. Đầu khu Truyện và hàng thẻ chờ: lệch (HD-457). Thẻ: lệch ở bìa (HD-456).
- P-E78: «Đã có truyện ở máy khác?» ở kho trống hiện đúng chỗ; bản sao không có hình để so. Bốn chỗ còn lại chưa xem.

**Ghi thêm, không thành mục:**

- P-F49 ca 9, 10 và P-F94 hàng 6 còn nói «thẻ Viết tiếp»; nay là một dòng dưới tiêu đề, người làm cần chỗ đặt mới.
- Điểm Viết tiếp về trễ hoặc ô tìm hiện ra thì Kệ tụt 20 đến 22 px mỗi lần: thuộc P-E79, bất biến 2.

## Mục cũ của màn này

- **Đã sửa** (P-E73), thấy trên app chạy: HD-01, HD-02, HD-03, HD-04, HD-05, HD-06, HD-07, HD-08, HD-09, HD-10, HD-11, HD-12. Thanh tiến độ của HD-01 và nút «Bố cục Thư viện» của HD-05 được phiếu chốt để ngoài.
- **HD-299** đã sửa: nút vào menu ⋯.
- **HD-300** đã sửa: thẻ thành một dòng và một nút; Kệ bắt đầu ở y 224 thay vì 342 (B1 là 187 nếu cộng dải khung 36 px). Tên Truyện mất theo thẻ: HD-453.
- **HD-301** đã sửa: viền, nền và biểu tượng lỗi, `role="status"`; «Xem» tới Cài đặt › Dữ liệu, focus ở tiêu đề.
- **HD-302** còn: khối «Kho đang bận» vẫn có bóng. Chờ P-F42 hàng 5b.
