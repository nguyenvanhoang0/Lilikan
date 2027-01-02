# Đối chiếu giao diện · Nhập gói, Xuất Markdown · 02/01/2027 10:13 (UTC+07:00) · lượt ba

- **Main** 2f4d6bbf001283d36f07f0e5f52345eb42f28d50
- **Chuẩn dùng** theo bản sao: B4 mục 2, 4 đến 8, A1.1 dòng 165–171. Không đọc được nội dung canvas gốc ở phiên này; canvas ở bản `1798853037-479c`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu. Lượt này xem phần mã đã đổi từ 01/01 (P-A90, P-F98, P-F78) và xem lại các mục cũ.
  - Xuất gói Truyện: khối mới, dòng mới ở Cài đặt › Dữ liệu, đang chạy, xong, mười mã lỗi, tệp trùng tên, «Mở thư mục» lỗi, tên Truyện 112 ký tự, bấm đúp, rời màn khi đang chạy.
  - Xuất Markdown: biểu mẫu, đang tải, đọc lỗi, «Thử lại», kho trống, Truyện không có Chương, chỉ đọc, kết quả.
  - Nhập gói: chọn gói, danh sách gói trong thư mục (2, 4, 30 gói), không có gói, bản của kho khác, gói hỏng, đang kiểm, xem trước, mục trùng (đủ 15 loại mục), «Tạo bản sao cả Truyện», kết quả có dòng «Giữ như máy này», chỉ đọc, «Chọn tệp khác…» ở hai nơi.
  - 1.440 × 900 Sáng và 1.100 × 900 Tối cho các ca chính; thêm 840, 1.920 px, Ngà, Giấy ấm, Đồng cỏ, Tương phản cao (giả lập `forced-colors`) ở biểu mẫu, bảng mục trùng, danh sách gói. Không phải mọi tình huống ở mọi cỡ và chủ đề. Phím: Tab, Shift+Tab, Enter, Esc, chỗ focus về.
  - Gói, lỗi, tiến độ là dữ liệu đặt vào bộ lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; hộp chọn và hộp lưu tệp thật; gói thật đi từ màn tới lõi; gõ Telex thật; hai màn mẫu `import-package-sample`, `export-markdown-sample`.
- **Tóm tắt** Lệch đáng sửa nhất: chọn nhầm gói trong danh sách thì không có đường quay lại, phải rời màn rồi chọn thư mục từ đầu. 🔴 0 · 🟠 1 · 🟡 3.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/transfer/`. «B4», «A1.1» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. B4 chưa vẽ khối «Xuất gói Truyện» và danh sách gói (P-A90 đã ghi Chỗ lệch); HD-544 đến HD-546 so với phần gần nhất của B4 và luật chung ở A1.1.

### HD-544 · 🟠 · Chọn nhầm gói trong danh sách: không quay lại được danh sách

- **Thiết kế** B4 mục 2, hộp phục hồi cũng là chọn một gói rồi xem lại: bước xem lại có «Quay lại» (dòng 109). Nhập gói mục 5 cũng có «Quay lại» (dòng 199).
- **App** Chọn thư mục có nhiều gói, bấm «Đồ ma lệnh», tới «Nhập gói · xem trước». Khung này chỉ có «Hủy» và «Tiếp: chọn cách xử lý». «Hủy» rời hẳn màn (`ImportPackage.svelte`, `onclick={onback}`). Mở lại Nhập gói thì danh sách đã mất, phải chọn lại thư mục.
- **Hại** Hai gói trùng tên hay gần ngày thì phải mở xem mới biết đúng gói nào. Mỗi lần nhầm là một vòng: Hủy, mở lại màn, hộp chọn thư mục, tìm lại dòng. Gói hỏng thì danh sách còn đó; gói đọc được mà không phải gói cần thì lại mất.
- **Cách thấy lại** «Chọn thư mục gói…» với thư mục có từ hai gói, chọn một gói, tìm đường về. Đã thấy hai lần: 1.440 px Sáng, 1.100 px Tối.
- **Đề xuất** Gói mở từ danh sách thì khung xem trước có thêm «Quay lại», về đúng danh sách, con trỏ ở gói vừa xem. `ImportSession` đang giữ `found` trong lúc kiểm gói nên có sẵn chỗ để làm.
- **Phiếu đã dựng** P-A90 ca 14. P-C50 (PR #1969) đang sửa cùng danh sách nhưng chưa có điều này.

### HD-545 · 🟡 · «Xuất gói Truyện»: muốn đổi Truyện phải lên biểu mẫu Xuất Markdown · nên sửa thiết kế

- **Thiết kế** B4 dòng 205: Truyện chọn bằng danh sách thả xuống. P-A90 Phần 2, Mục tiêu: tác giả **chọn** «Mùa gió chướng» rồi bấm «Xuất gói Truyện…».
- **App** Khối gói chỉ ghi chữ «Truyện · Mùa gió chướng» (`ExportPackage.svelte`, `.story`), không nói đổi ở đâu. Ô chọn nằm ở khối khác, tên «Xuất Markdown», ở phía trên khoảng 390 px. Từ Cài đặt bấm «Xuất gói Truyện…» thì tới màn có tiêu đề «Xuất Markdown», con trỏ đứng sẵn ở nút xuất của Truyện **đầu kệ**. Bằng bàn phím phải Shift+Tab năm lần mới tới ô Truyện.
- **Hại** nhỏ vì hộp lưu của Windows còn hiện tên tệp có tên Truyện; nhưng người có nhiều Truyện dễ bấm luôn.
- **Cách thấy lại** Kho có ba Truyện, Cài đặt › Dữ liệu › «Xuất gói Truyện…». Đã thấy hai lần: 1.440 px Sáng, 1.100 px Tối.
- **Đề xuất** Nhỏ nhất: trong khối gói, thay chữ tên Truyện bằng chính danh sách thả xuống đó, hai ô cùng một giá trị. Bổ sung khối này vào B4.
- **Phiếu đã dựng** P-A90 Phần 2.

### HD-546 · 🟡 · Danh sách gói: giờ viết khác các bước sau, chữ nhỏ, nhiều gói không có ô lọc

- **Thiết kế** B4 viết ngày trước giờ sau: «tạo 05/12 18:02» (mục 4), «hôm nay 11:42» (mục 5). A1.1 dòng 169: danh sách chọn từ 8 mục có ô lọc.
- **App** Cùng một gói, danh sách ghi «9:05 ngày 28/12/2026», bấm vào thì ghi «28/12/2026 09:05». Hôm nay thì danh sách ghi «0:05 hôm nay», bảng mục trùng ghi «hôm nay 00:05» (`labels.ts`, `publishedAt` và `editedAt`). Tên gói 12 px, trong khi câu dẫn ngay trên và nút là 14 px (`ImportStart.svelte`, `li button`). 30 gói thì khung cao 1.418 px, không lọc được.
- **Cách thấy lại** Chọn thư mục có gói của hôm nay và gói cũ, mở từng gói. Đã thấy hai lần: 1.440 px Sáng, 1.100 px Tối; 30 gói xem ở 1.100 px.
- **Đề xuất** `publishedAt` dùng cùng cách viết với `editedAt`; tên gói cỡ chữ thân; từ 8 gói có ô lọc theo tên Truyện. Ca ở `import-package.spec.js` đang giữ câu cũ, phải đổi theo.
- **Phiếu đã dựng** P-A90 ca 14.

### HD-547 · 🟡 · Cột «Khác nhau»: giờ của gói rớt xuống dòng riêng

- **Thiết kế** B4 mục 5: «Trong kho sửa hôm nay 11:42 · trong gói sửa 05/12» nằm một dòng, để so hai mốc.
- **App** Từ 01/01, mục sửa năm ngoái ghi đủ năm và giờ. Ở 1.440 và 1.920 px ô chữ rộng 352 px, câu gãy thành «Trong kho sửa 31/12/2026 08:15 · trong gói sửa 31/12/2026» rồi «22:40». Ở 1.100 px gãy giữa «trong» và «gói sửa…»; ở 840 px thành năm dòng. Giờ là thứ duy nhất khác nhau giữa hai mốc cùng ngày, mà lại bị tách ra.
- **Cách thấy lại** Gói có một Chương sửa 31/12/2026 ở cả hai bên, mở bước mục trùng. Đã thấy hai lần, ở bốn cỡ trên.
- **Đề xuất** Mỗi mốc một dòng: «Trong kho: 31/12/2026 08:15», «Trong gói: 31/12/2026 22:40»; ngày và giờ không tách nhau. Giữ năm (HD-259) và giờ (P-F98 ca 9) như nay.
- **Phiếu đã dựng** P-F98 ca 9.

## Đã khớp

- **Khối «Xuất gói Truyện»** Cùng khung với B4 `.pane`: 640 px, bo 14 px, viền 1 px, không bóng; cột nhãn 128 px (B4 130). Câu chữ đúng P-A90. Không cuộn ngang; ở 1.100 × 700 cả khối vẫn trong khung nhìn. Tên Truyện 112 ký tự xuống dòng gọn ở khối, kết quả và thẻ.
- **Việc xuất gói** Đang chạy, xong kèm cỡ tệp, ổ đầy, mất quyền ghi: chữ và nút đúng bảng lỗi B4. Kho chỉ đọc vẫn xuất được. Bấm đúp chỉ gửi một lượt. Hộp «Thay tệp cũ?» đóng bằng Esc thì focus về nút vừa bấm.
- **Từ Cài đặt** Dòng «Xuất gói Truyện…» mở đúng khối, focus ở nút của khối, có vòng focus.
- **Hai câu về bản cũ (P-F98)** Câu «sẽ thay hẳn» nằm ngay dưới «Áp cho tất cả», câu «vẫn còn trong lịch sử» chỉ nói Chương, bản thảo; đúng với cả 15 loại mục, kể cả bước «Tạo bản sao cả Truyện».
- **Kết quả nhập** «Giữ như máy này» kể năm tên rồi «và 2 mục khác»; mục «Bỏ» không bị kể vào.
- **Chỉ đọc, không có gói, gói hỏng, bản của kho khác** Có dải hoặc câu riêng, focus vào tiêu đề khi khung đổi.
- **Màu** Tương phản chữ thấp nhất ở năm chủ đề là 5,02 : 1 (chữ nút đang mờ, Ngà). Tương phản cao: lựa chọn đang chọn, dòng gói, khung đều có viền.
- **Nợ hình đã xem trên Chromium** P-A90: khối gói, dòng ở Cài đặt, kết quả, «Mở thư mục», danh sách gói, lệch ở HD-544 đến HD-546. P-F98: ba chỗ ghi nợ đều đúng phiếu. P-F78, phần Xuất Markdown: đúng phiếu. Chưa xem trên WebView2.

## Không ghi là lệch

- Câu lỗi riêng khi gói quá lớn hay thiếu phần đọc, hỏi lại khi «Thử lại», đóng app lúc đang xuất: P-C50 hàng 5, 6, 10.
- Tên cũ và tên mới của Chương trong bảng: P-F98 ca 1b, còn chờ lõi.
- Hộp lỗi trong biểu mẫu còn bóng (HD-302), con trỏ ở × khi hộp hỏi mở ra: P-F42.
- Xuất từ kho chỉ đọc không có dải báo: xuất không ghi gì vào kho.

## Mục cũ của màn này

- **Đã sửa** (thấy trên app): HD-435 (màn không còn hứa giữ bản cũ của hồ sơ; câu ở B4 dòng 198 vẫn sai, chờ sửa thiết kế; lõi giữ bản cũ là P-G85), HD-437 (dải chỉ đọc ngay bước chọn gói), HD-438 (mở lại đúng loại hộp; hủy hộp thì về bước đầu), HD-439 («12 hồ sơ»), HD-260 (có «Mở thư mục»), HD-262 (giữ khung khi tải và khi lỗi; «Thử lại» xong focus ở ô Truyện).
- **Còn** HD-258, HD-436 (rời màn là mất thẻ, xong cũng không báo; xuất gói cũng vậy): P-F42, PR #1667 đang mở có phần này cho cả xuất và nhập. HD-261 (tiêu đề cửa sổ «Lilikan», Esc không làm gì, Hủy về đầu trang Dữ liệu còn nút ở y = 1.104 đến 1.238): P-F33, nay gồm cả dòng «Xuất gói Truyện…».
- **Bỏ** không có.
