# Đối chiếu giao diện · Lưu trữ · 02/01/2027 09:12 (UTC+07:00) · lượt ba

- **Main** a2e3d5c52de137613eecac88d1b4fc0ae4d1bab9
- **Chuẩn dùng** theo bản sao: A20 mục 1, 7 đến 11. A20, F7 trong repo không đổi từ lượt trước. Không đọc được nội dung canvas gốc ở phiên này (công cụ đòi người dùng cho phép); canvas ở bản `1798853037-479c`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu. Lượt này xem phần mã đã đổi, tức bộ nhớ của trang (P-E79), và phần lượt trước chưa xem.
  - Trang riêng và tab trong Thư viện; 12 mục đủ loại, 60 mục ba trang, rỗng; 1.440 × 900 Sáng, 1.100 × 900 Tối và Sáng.
  - Rời màn rồi về: chữ tìm, bộ lọc Truyện, số trang, chỗ cuộn; về lại mà lượt đọc treo hoặc lỗi; khôi phục trong lúc lượt đọc treo; gõ tìm lúc đang sang trang; đang tải lần đầu.
  - Cất một Chương ở trang Quyển, «Xem trong Lưu trữ», Khôi phục, Lùi: đi bằng chính nút của app.
  - Bấm đúp và giữ Enter ở «Khôi phục»; hộp «về đâu?» bằng bàn phím.
  - Màn mẫu `archive-sample`, `archive-actions`: bốn hộp và hai menu ⋯, ở Giấy ấm và Tương phản cao (giả lập `forced-colors`).
  - Tương phản chữ ở năm chủ đề, hai cỡ.
  - Hàng trong Lưu trữ, công cụ tắt và lỗi là dữ liệu đặt vào bộ lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật, nên chưa đo bấm đúp khi lệnh chạy qua lõi; gõ Telex thật; các tình huống khác của hai màn mẫu (lượt trước đã xem chữ).
- **Tóm tắt** Lệch đáng sửa nhất: bấm đúp «Khôi phục» thì mục ngay dưới cũng bị lấy lại, có thể là cả một Quyển không có Hoàn tác. 🔴 0 · 🟠 1 · 🟡 0.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/archive/`. «A20» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`.

### HD-543 · 🟠 · Bấm đúp «Khôi phục» lấy lại luôn mục ngay dưới

- **Thiết kế** A20 mục 10, hàng «Khôi phục ở trang đọc»: một lần bấm đưa **một** mục về chỗ cũ, mục kế chỉ **được chọn**. Câu đầu bảng: «Không mất gì vì một lần bấm».
- **App** Khôi phục xong, hàng biến mất ngay, hàng dưới trượt vào đúng chỗ con trỏ và nhận focus (`VaultArchive.svelte`, `dropRows`, `focusAt`). Trang chỉ chặn bấm trong lúc lệnh đang chạy (`running`), nên lần bấm thứ hai của cú bấm đúp rơi vào «Khôi phục» của mục khác.
  - 1.440 px Sáng, bấm đúp ở «Chương 9», hai lần bấm cách 60, 120, 250 và 400 ms: cả bốn lượt đều lấy lại thêm hồ sơ «Ông Sáu».
  - Tab trong Thư viện, 1.100 px Tối, bấm đúp ở «Nháp bến sông», cách 120 và 250 ms: lấy lại thêm **Quyển 4** cùng ba Chương. 12 mục còn 7.
  - Giữ Enter khoảng một giây: 16 bản thảo về Truyện.
  - Thông báo chỉ nêu mục cuối, và chỉ hoàn tác được mục đó. Ca Quyển 4 thì không có nút Hoàn tác (HD-248).
- **Hại** Tác giả tưởng chỉ lấy lại một nháp, mà ba Chương đã cất cũng vào lại mạch truyện; không có dòng nào nhắc tới cái nháp nữa. Số Chương phía sau có thể đổi theo.
- **Cách thấy lại** Lưu trữ có vài mục, bấm đúp «Khôi phục» ở một hàng không phải hàng cuối. Bộ lệnh mẫu trả lời gần như ngay; lõi thật chậm hơn khoảng cách hai lần bấm thì lần sau bị bỏ.
- **Đề xuất** Bỏ lần bấm thứ hai của cú bấm đúp và lượt lặp khi giữ phím. App đã có cách này: `guardRepeatedPress` ở `features/review-queue/ReviewQueue.svelte:120` (từ P-B81), và `event.detail <= 1` ở `PreviewDialog.svelte`. Hai lần Enter rời nhau vẫn phải chạy, vì đó là cách lấy lại nhiều mục liền. PR #1875 (P-F97) đang mở chưa có điều này. Nên thêm một ca vào P-F65: trang đọc mới giữ nút «Khôi phục» đứng yên trong khi mục kế tự được chọn, nên sẽ gặp lại đúng lỗi này.
- **Phiếu đã dựng** P-E20.

## Đã khớp

- **Bộ nhớ của trang (P-E79)** Về lại thì danh sách, chữ tìm, bộ lọc, số trang hiện ngay; Lùi thì về đúng chỗ cuộn, ở cả trang riêng và tab. Mở bằng «Xem trong Lưu trữ» thì bỏ ô tìm và bộ lọc, như A20.
- **Đọc lại lỗi** Danh sách cũ ở lại, câu lỗi và «Thử lại» đứng trên, trong khung nhìn.
- **Đang đọc lại** Khôi phục vẫn chạy trong lúc lượt đọc treo; lượt đọc về sau không đưa mục đó trở lại.
- **Cất rồi lấy lại** Thông báo, hàng được tô, nơi về, khối rỗng, Lùi về trang Quyển: đúng A20, trừ các mục cũ dưới đây.
- **Hộp «về đâu?»** 560 px, focus ở «Hủy», Tab đi vòng, Esc về đúng nút.
- **Bốn hộp của màn mẫu** Rộng 560 px, mở vào «Hủy», chữ đúng A20 hoặc chỗ phiếu đã chốt; ba hộp đã thử Esc về đúng nút.
- **Tương phản chữ** Thấp nhất 5,02 : 1 (Ngà), ở hàng thường. Không cuộn ngang ở hai cỡ.
- **Nợ hình đã xem trên Chromium** P-B80: bốn hộp ở Tương phản cao nay đã xem; viền, chữ, lựa chọn đang chọn rõ, chỉ còn hai điều đã có mục: mất dấu × (HD-291), nút «Xóa vĩnh viễn» đang khóa trông như bấm được (cùng loại HD-293). P-E79: tab Lưu trữ khớp phiếu. Chưa phần nào xem trên WebView2.

## Không ghi là lệch

- Danh sách và trang đọc, hàng chờ lúc tải, bỏ cột, bỏ phân trang, Arc, dòng đầu của mục chưa tên: P-F65.
- Hàng của Truyện ở Lưu trữ: lõi đã có (P-G31), nút cất do P-E82, hàng do P-F65 ca 11.
- Khôi phục Chương ở bộ lệnh mẫu xong thì Chương 1 thành Chương 2: cách xếp của cầu mẫu, không phải của màn.
- Cho người sửa mã, tác giả không thấy gì: sang trang lúc lượt đọc chậm, rồi gõ tìm hoặc rời màn, thì `PageStepper.svelte` báo lỗi trong bảng điều khiển (`nav` đã mất, `reading 'ownerDocument'`). P-F65 bỏ thanh trang nên sẽ hết.

## Mục cũ của màn này

- **Còn, đã thấy lại trên `main`**
  - Chờ P-F65: HD-247 (câu lỗi ở y = −776, nút ở y = 636), HD-248, HD-251 («và 2 mục đi kèm» cho Chương chỉ có bài chính), HD-252 (focus ở khung trang, 16 lần Tab khi mục ở gần cuối), HD-253 («Quyển 4», «hồ sơ», «Mùa gió» không ra), HD-254, HD-255.
  - Chờ P-F97, đang ở PR #1875: HD-431, HD-432, HD-433 (chỉ có một Arc: «1 mục», 0 hàng), HD-434.
- **Không thử lại** HD-249 (chờ P-F74), HD-250 (chờ P-A95).
