# Đối chiếu giao diện · Cần xử lý · 01/01/2027 04:09 (UTC+07:00) · lượt hai

- **Main** e6964c3da6f2843b8e7d664b239d456b92baf5f9
- **Chuẩn dùng** theo bản sao: A26 mục 1, 3, 4, 6, 7; A1.2 #118, #119, #121. A26 và A20 trong repo không đổi từ lượt trước. Không đọc được nội dung canvas gốc ở phiên này (công cụ đòi người dùng cho phép); canvas ở bản `1798709977-b9b2`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu. Lượt này xem màn khi là **tab của trang Truyện** (P-F18, mới từ lượt trước).
  - 24 và 60 việc đủ loại ở 1.440 px Sáng và 1.100 px Tối; tên đích dài ở 1.100 px; Tương phản cao (giả lập `forced-colors`) ở 1.440 px.
  - Đã xong, Đã bỏ qua, Nguồn đã đổi; hết việc; lọc không khớp; một phần công cụ tắt; kho chỉ đọc; đang tải; đọc lỗi; ghi lỗi `db.busy`, `conflict.stale`, `notfound.archived`.
  - Đổi tab, Lùi, Tiến, tải lại; đổi trang danh sách; Mở Chương rồi Lùi; Hoàn tác; menu ⋯; hai ô lọc; mũi tên ở hàng tab, Tab, Enter, Esc.
  - Lối vào từ thanh trạng thái Soạn thảo (lượt trước chưa xem). Màn mẫu và hộp Gắn lại ở 1.100 px Tối. Tương phản chữ ở năm chủ đề.
  - Danh sách việc, công cụ bật tắt và lỗi là dữ liệu đặt vào lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; 840 px; các tình huống khác của màn mẫu và ca mọi việc đều bị ẩn (lượt trước đã xem, phần mã này không đổi).
- **Tóm tắt** Lệch đáng sửa nhất: thanh trạng thái ghi «Cần xử lý 24», bấm vào lại ra danh sách trống vì còn bộ lọc cũ. 🔴 0 · 🟠 1 · 🟡 1.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/review-queue/` nếu không ghi khác. «A26» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. Phiếu đã dựng: P-B81, P-E10, P-F18; thanh trạng thái: P-E26. Phiếu tiếp theo: P-F67 (sẵn sàng, chưa ai nhận), nhận cả phần đổi sang danh sách và trang đọc.

### HD-429 · 🟠 · Bấm «Cần xử lý 24» ở thanh trạng thái thì ra danh sách theo bộ lọc cũ, có khi trống

- **Thiết kế** A26 dòng 394: «Cần xử lý N mở tab Cần xử lý của Truyện đang viết». Dòng 143: thanh trạng thái mở «theo đúng phạm vi». Dòng 374: từ thanh trạng thái, ba thao tác là tới việc.
- **App**
  - Để «Tình trạng: Đã bỏ qua», về viết Chương 1. Thanh ghi «Cần xử lý 24»; bấm vào thì thấy «0 việc», «Không có mục khớp bộ lọc.»
  - Để «Nguồn: Ghi chú», thanh ghi 60, bấm vào còn 5 việc. Đang ở trang 3 thì mở lại đúng trang 3, việc mới nhất ở trang 1 không thấy.
  - Focus đứng ở khung cuộn của trang: phải bấm Tab 14 lần mới tới việc đầu.
- **Hại** Số ở thanh đếm mọi việc đang mở, danh sách mở ra lại là một phần khác. Tác giả dễ tưởng số sai hoặc hết việc.
- **Vì sao** `LiveQueue.svelte:63` luôn lấy lại bộ lọc và trang đã nhớ, dù vào từ đâu. `app/src/app/App.svelte:1621` chỉ gửi tên tab.
- **Cách thấy lại** Trang Truyện › Cần xử lý, chọn «Đã bỏ qua». Mở Chương, bấm «Cần xử lý N» ở thanh dưới. Thử hai lần: 1.440 px Sáng với «Đã bỏ qua», 1.100 px Tối với «Ghi chú» và trang 3.
- **Phiếu** P-F67 ca 8 giữ bộ lọc khi **quay lại**, ca 16 lọc theo Chương khi vào từ cột Kiểm tra; chưa nói vào từ thanh trạng thái.
- **Đề xuất** Thêm một ca vào P-F67: vào từ thanh trạng thái thì về «Đang mở», «Mọi nguồn», đầu danh sách, focus ở việc đầu. Lùi, Tiến và đổi tab vẫn giữ bộ lọc như nay.

### HD-430 · 🟡 · «Hai hồ sơ có thể trùng nhau» ghi nguồn «Kiểm tra», thiết kế ghi «Wiki»

- **Thiết kế** A26 dòng 274: nguồn «Wiki · Có thể trùng». A1.2 #118 (24/12): Kiểm tra chỉ xem câu chữ, hồ sơ có thể trùng vào Cần xử lý.
- **App** Hàng ghi «Kiểm tra · 30/12/2026», ô lọc Nguồn cũng là «Kiểm tra» (`kinds.ts:4`, `live-row.ts` đổi `kt` sang chữ «Kiểm tra»).
- **Hại** Tác giả tìm việc của Wiki thì không thấy «Wiki» trong ô lọc; mở cột Kiểm tra cũng không có việc này.
- **Vì sao ghi lúc này** Bảng nguồn của P-E10 đặt như vậy nên lượt trước chỉ nhắc TL ở phần «Không ghi là lệch». Nay P-F67 đã sẵn sàng làm mà chưa nói tới; nhóm theo nguồn sẽ đưa chữ này lên tiêu đề nhóm.
- **Đề xuất** Ở P-F67, `wiki_duplicate` thuộc nguồn «Wiki». `rule_hit` giữ «Kiểm tra» hay không thì TL chọn.

## Đã khớp

- **Tab của trang Truyện (P-F18)** Một hàng tab, không còn tiêu đề lớn hay nút «Về …». Mũi tên trái phải đổi tab, focus ở lại tab; Lùi, Tiến ra đúng địa chỉ và giữ bộ lọc.
- **Thanh trạng thái** Số bằng tổng việc đang mở; bỏ qua một việc rồi về viết thì 24 thành 23; Lùi thì focus về vùng viết.
- **Mở Chương rồi Lùi** Về đúng chỗ cuộn (1.037 px trước và sau). Focus về hàng thì chưa, đã có P-F67 ca 8.
- **Lệnh theo tình trạng** Đang mở có Bỏ qua, Đánh dấu xong; Đã xong và Đã bỏ qua có Mở lại; Nguồn đã đổi có Đóng việc. Kho chỉ đọc thì lệnh mờ.
- **Ghi và Hoàn tác** Hàng rời danh sách, focus sang việc kế; thông báo Hoàn tác vẫn còn khi sang tab khác.
- **Hộp Gắn lại (mẫu)** Rộng 760 px ở 1.100 px Tối; Esc về nút «Gắn lại đoạn».
- **Bề hẹp, tên dài** Không cuộn ngang ở 1.100 px; tên dài cắt bằng «…».
- **Tương phản** Từ 4,60 : 1 trở lên ở năm chủ đề, trừ nhãn tình trạng ở Giấy ấm 4,45 : 1 như lượt trước; cột này sẽ bỏ theo A26.
- **Nợ hình đã xem trên Chromium** P-F18: Cần xử lý dưới hàng tab ở 1.100 px Tối, 1.440 px Sáng và Tương phản cao; lệch đầu trang ở HD-303, còn lại khớp. P-E10: lỗi và nguồn ẩn vẫn lệch ở HD-241, HD-243, HD-244. Chưa xem trên WebView2.

## Không ghi là lệch

- Bảng có nút ở mỗi hàng, phân trang (sang trang sau thì vẫn đứng cuối trang), tiêu đề việc chung chung, ba dòng «Hạnh» giống nhau, việc không có nút mở: P-F67.
- Đầu trang có bìa lớn, danh sách bắt đầu ở y 595, ở 900 px chỉ thấy năm việc trọn hàng: HD-303, P-E82. Tab chưa có số việc: P-E82 ca 14b. Hàng tab trôi khi cuộn: HD-304.
- Bỏ lọc, Thử lại hay xong việc cuối thì focus về tiêu đề ẩn 1 × 1 px, người dùng phím không thấy focus ở đâu. P-F18 đã chốt cách này nên không ghi mã. Khi làm P-F67 nên đưa focus về việc đầu hoặc nút ở khung trống.
- Bảng lệnh gõ «can xu ly» không ra gì: HD-427. Tương phản cao gạch chân mọi tab: P-F42 hàng 2f. Dải chỉ đọc nền hồng: P-F42 hàng 5.
- Ctrl+Z không hoàn tác lượt «Đánh dấu xong»: P-F74 chỉ nhận thao tác cấu trúc, màn khác có luật riêng.

## Mục cũ của màn này

Mã của màn từ lượt trước chỉ đổi để thành tab (P-F18), nên sáu mục còn cả.

- **HD-241** còn. `db.busy` ở việc thứ 20 trong 24: dải lỗi ở y −522, focus sang việc kế. Truyện vào Lưu trữ thì focus về `body`. Chờ P-F67 ca 10, 11.
- **HD-242** TL đã chọn: tìm và nhóm vào P-F67; hai điều đang lệch và «Câu liên quan» để ngoài.
- **HD-243** còn: dải không nêu tên công cụ, không có nút. Chờ P-F67 ca 12.
- **HD-244** còn: đang tải và đọc lỗi không có ô lọc, không `aria-busy`. Nay ở P-F78 ca 4, đang có PR #1716.
- **HD-245** còn: nút vẫn là «Về Thư viện». Chờ P-F67 ca 13.
- **HD-246** còn: thông báo vẫn là «Đã đóng việc.», «Đã bỏ qua việc.» Chờ P-F67 ca 14.
