# Đối chiếu giao diện · Tiến độ và Ghi lần đăng · 30/12/2026 18:12 (UTC+07:00)

- **Main** e7e763ec033c7c0e7b8be16718a40b8242bc081b
- **Chuẩn dùng** theo bản sao: A26 mục 1 (màn Tiến độ, hộp Ghi lần đăng), mục 4 đến 8; A13 mục 3. Canvas gốc không đọc được ở phiên này: công cụ đòi người dùng cho phép. Canvas ở bản `1798628371-7f0f`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Màn thật `#/p/progress?story=…`: Theo Chương, Kho sẵn sàng, Lần đăng ở 1.440 px Sáng, thêm Theo Chương ở 1.440 px Tối, 1.100 px và 840 px Sáng. Chưa có nơi đăng, chưa có Chương, kho trống, lọc không khớp, Đăng kỳ tắt, kho chỉ đọc, đang tải, lỗi đọc, lỗi ghi.
  - Màn mẫu `#/p/progress-sample`: 1.440 px Sáng, 1.100 px Tối; tám tình huống của ô «Tình huống».
  - Hộp Ghi lần đăng (mở từ đầu trang, từ hàng), Bổ sung bản, Xác nhận sẵn sàng đăng, Thêm nơi đăng; menu ⋯; các ô lọc; ngày ở tương lai; ghi rồi Hoàn tác.
  - Phím: Tab, → ở hàng tab, Enter, Esc, chỗ focus về. Tương phản chữ ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Để có Truyện tám Chương, 300 Chương, tên dài, lần đăng và lỗi ở màn thật, tôi thay câu trả lời của lệnh trong trình duyệt lúc chạy, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; Tương phản cao; đóng cửa sổ khi còn việc chờ; các hộp và trạng thái lỗi ở chủ đề Tối. Hộp Ghi lần đăng ở 1.100 px chỉ xem ở Sáng.
- **Tóm tắt** Lệch đáng sửa nhất: Quyển và Chương chưa đặt tên hiện thành chỗ trống, kể cả trong ô chọn. 🔴 0 · 🟠 1 · 🟡 6.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/progress/` nếu không ghi khác. «HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`; «A26» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`. Phiếu đã dựng: P-B73 (màn mẫu, hộp), P-E09 (kho thật). Phiếu tiếp theo: P-F18 (đang có PR #1387), P-F46, P-F57.

### HD-234 · 🟠 · Quyển và Chương chưa đặt tên hiện thành chỗ trống

- **Thiết kế** HTML dòng 870 đến 873: hàng Theo Chương ghi «Quyển 2 · Tiếng Việt»; dòng 889 nhóm theo «Quyển 2». Chưa vẽ ca chưa đặt tên. Nơi khác trong app đã có cách ghi: «Quyển 2 · chưa đặt tên» (`library/StoryPage.svelte:371`).
- **App** Bấm «Quyển mới», «+ Chương cuối Quyển 2» ở trang Truyện rồi mở Tiến độ:
  - Cột Quyển ghi «· Tiếng Việt», ở Kho sẵn sàng là «· Trang tác giả».
  - Ô lọc Quyển có một dòng trắng, chọn được mà không biết là gì.
  - Tên Chương là «Chương 3 ·», cả ở hàng, hộp Ghi lần đăng và ô chọn Chương.
  - Quyển có tên chỉ ghi tên, không có số.
- **Vì sao** `ProgressPage.svelte:124` và `:168` lấy thẳng `title`; `labels.ts:11` luôn ghép dấu «·».
- **Hại** Quyển và Chương mới tạo đều chưa có tên, nên gặp ngay từ đầu. Hai Quyển chưa đặt tên thì không phân biệt được.
- **Cách thấy lại** Như ở mục App, không cần thay dữ liệu.
- **Đề xuất** Ghi «Quyển 2 · Gió chướng», «Quyển 2 · chưa đặt tên», «Chương 3 · chưa đặt tên». Số Quyển tính được từ thứ tự của `volumes`, không cần đổi lõi. Nên vào P-F57, phiếu đó đang sửa đúng thư mục này mà chưa kể ca này.

### HD-235 · 🟡 · Đang tải và đọc lỗi thì mất cả màn

- **Thiết kế** HTML dòng 609: hàng tab và ô tìm vẫn đứng khi tải hay lỗi; đang tải có bốn hàng chờ và `aria-busy`; lỗi ghi «Kho đang bận. Thử lại sau giây lát.» kèm «Danh sách chưa đọc xong; chưa có gì bị đổi.»
- **App** Màn thật chỉ còn dòng «Đang tải…», không `aria-busy`; lỗi thì chỉ còn một dải đỏ và «Thử lại», thiếu câu thứ hai (`StoryProgress.svelte:268`). Màn mẫu giữ đủ tiêu đề, tab và `aria-busy` khi tải.
- **Cách thấy lại** Cho `pubStoryProgressGet` chờ, hoặc lỗi `db.busy` hai lượt.
- **Đề xuất** Giữ hàng tab của màn; thêm câu «chưa có gì bị đổi». PR #1387 đưa màn vào tab của Truyện nên có lại lối về, nhưng nhánh tải và lỗi vẫn thế. P-E79 đã nhận việc này cho Timeline và Hành trình viết, chưa kể `progress/`.

### HD-236 · 🟡 · Focus về `body` sau năm thao tác

- **Thiết kế** A26 dòng 402 trở đi: xong việc thì focus về nút đã mở; P-B73 và P-F18 giữ tiêu đề làm chỗ về khi nút không còn.
- **App** Focus rơi về `body` sau: thêm nơi đăng đầu tiên; «Bỏ lọc»; «Thử lại» khi đọc lỗi; «Thử lại» và «Tiếp tục» ở dải lỗi ghi. Nút vừa bấm biến mất mà không chuyển focus đi đâu. Các chỗ khác đúng: đóng hộp bằng Esc, ghi, Hoàn tác, ⋯.
- **Đề xuất** Dùng lại cách `restoreFocus` ở `ProgressPage.svelte`: nút không còn thì về tiêu đề; thêm nơi đăng xong thì về «Ghi lần đăng…».

### HD-237 · 🟡 · Hộp «Thêm nơi đăng» khác các hộp cùng màn, thiết kế chưa vẽ

- **Thiết kế** Không bảng nào vẽ dải «Truyện chưa có nơi đăng» và hộp này; P-E09 đã ghi ở Chỗ lệch. Hộp Ghi lần đăng (HTML dòng 614 đến 620) có nút chính màu nhấn.
- **App**
  - Gõ tên rồi Enter: không có gì xảy ra. Ở hộp Ghi lần đăng, Enter thì ghi.
  - Lỗi khi lưu là chữ đen 14 px như chữ thường, không màu lỗi, không gắn với ô (`StoryProgress.svelte:276`).
  - Nút «Thêm» là nút phụ, cạnh «Hủy» cùng kiểu.
- **Đề xuất** Enter thì thêm, trừ lúc đang ghép chữ; lỗi dùng kiểu lỗi của ô; «Thêm» là nút chính. Nên bổ sung thiết kế cùng «Nơi đăng…» của P-F57.

### HD-238 · 🟡 · Chỉ có một nơi đăng mà vẫn vẽ thành lựa chọn

- **Thiết kế** HTML dòng 616: ô Đích có hai lựa chọn. Chưa vẽ ca một nơi, là ca thường gặp ở mức Cơ bản (A26 dòng 456, «một đích mặc định»).
- **App** Hộp Ghi lần đăng: Đích là nút đoạn một ô, nền xanh đậm, rộng 97 px, nhìn như nút bấm cạnh «Ghi lần đăng». Ở trang, Truyện chưa có nơi đăng vẫn hiện một ô «Tất cả» đứng riêng. Hộp Bổ sung bản thì đúng: ghi chữ «Trang tác giả».
- **Đề xuất** Một nơi thì ghi chữ như hộp Bổ sung bản; ẩn bộ lọc Đích khi chưa có hoặc chỉ có một nơi. Nên bổ sung thiết kế ca này.

### HD-239 · 🟡 · Danh sách chọn Chương tràn khỏi hộp khi có tên dài

- **Thiết kế** HTML dòng 31: danh sách rộng tối đa 420 px.
- **App** Một Chương tên 93 ký tự làm danh sách rộng 765 px, trong khi hộp rộng 560 px; danh sách đè ra ngoài hộp ở cả 1.440 và 1.100 px.
- **Cách thấy lại** Đặt tên Chương dài, mở «Ghi lần đăng…», bấm ô Chương.
- **Đề xuất** Giới hạn bề rộng ở `Dropdown` dùng chung, tên dài thì cắt và có chú thích đủ tên. Nên vào P-F42.

### HD-240 · 🟡 · «Đã đăng · chưa gắn bản» thiếu tương phản ở Giấy ấm

- **Thiết kế** A1.1 dòng 8: cặp chữ và nền ít nhất 4,5 : 1 ở cả năm chủ đề.
- **App** Ở Giấy ấm nhãn này đạt 4,45 : 1 (chữ 12 px, `ProgressRow.svelte`, `.warm`). Bốn chủ đề kia từ 4,60 đến 5,73.
- **Đề xuất** Giảm phần màu ấm ở nền nhãn từ 10% xuống, hoặc sửa token ở Giấy ấm.

## Đã khớp

- **Hộp Ghi lần đăng** Thứ tự ô, chữ, ngày mặc định hôm nay, đích và bản điền sẵn; ngày ở tương lai báo tại ô và focus vào ô; rộng 560 px như P-B73 ghi. Ô chọn Chương lọc được theo số.
- **Ghi và Hoàn tác** Hàng đổi ngay kèm «Đang ghi», thông báo có Hoàn tác, focus về nút của hàng.
- **Bổ sung bản, Xác nhận sẵn sàng** Ô đã có thì khóa; bản đang đăng không xác nhận lại được.
- **Tình huống** Câu của chưa có Chương, lọc không khớp, chỉ đọc, Đăng kỳ tắt, kho bận, kho bị giữ ở màn mẫu đúng chữ thiết kế (trừ câu phụ ở HD-235).
- **Phím** → ở hàng tab đổi mục; Esc trong ô chọn không đóng hộp; ở kho chỉ đọc ⋯ mở được và Esc đóng được (lỗi P-B73 đã nêu, nay hết).
- **Cỡ cửa sổ** Không cuộn ngang ở 1.440, 1.100 và 840 px.
- **Tương phản** Các chữ còn lại từ 4,81 : 1 trở lên ở năm chủ đề.
- **Nợ hình P-E09 đã xem** Dải chưa có nơi đăng, hộp thêm nơi đăng: lệch ở HD-237, HD-238. Dải lỗi ghi: hiện đúng câu và nút. Liên kết từ Truyện: có, sẽ thành tab ở P-F18. 840 px: không cuộn ngang, nhưng tên Chương còn khoảng 80 px, «Chương 12» đến «Chương 15» đều thành «Chương 1…»; kiểu danh sách mới (A1.2 #121) sẽ thay hàng này nên không ghi riêng.

## Không ghi là lệch

- Danh sách và trang đọc, ô «Tìm Chương», bỏ phân trang, bỏ ô lọc Quyển và Nhãn: TL dặn chưa ghi tới khi P-T25 xong. P-T25 chưa mở phiếu sửa hình cho Tiến độ.
- Tiêu đề lớn, nút «Về Mùa gió chướng», mở thành trang riêng: P-F18 (#1387).
- «Mở bản v1», «Mở bản đã lưu» chỉ bung ra câu chữ: P-F46.
- Dòng tổng ghi «0 Đã biên tập», bản cập nhật chờ đăng, sửa và bỏ lần ghi nhầm, thêm nơi đăng thứ hai, câu «Ngày lịch đến hạn…», giữ lựa chọn khi ghi lỗi, lý do ở nút mờ: P-F57.
- Hộp mở với focus ở nút ×: P-F42 hàng 6b. Dải chỉ đọc nền hồng: HD-127, P-F42.
- Lịch đăng, gỡ và đăng lại, sáu nhãn, hộp 560 px, chọn Chương để trống: đã chốt ở P-B73, P-E09.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
