# Đối chiếu giao diện · Lưu trữ · 01/01/2027 05:10 (UTC+07:00)

- **Main** 0f62e0534dc11b80b9dc13e840f712ac5e07d9a4
- **Chuẩn dùng** theo bản sao: A20 mục 1, 7, 9, 11; F7 không đổi từ lượt trước. Canvas ở bản `1798709977-b9b2`, mới hơn bản sao (`1798614438-7b78`); lượt này không đọc nội dung canvas.
- **Đã xem** lượt hai, chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Trang `#/p/archive`: 10 mục đủ loại, có Arc và mục chưa tên; 1.440 và 1.100 px, Sáng và Tối; 60 mục ba trang; tới từ «Xem trong Lưu trữ» với mục ở trang 1, trang 3, mục không còn; chỉ đọc, lỗi đọc, lỗi ghi, công cụ tắt, không khớp; năm chủ đề và Tương phản cao.
  - Tab Lưu trữ trong Thư viện: số trên tab, khôi phục, tìm, chuyển tab, chỉ đọc, kho không còn Truyện nào.
  - Hộp hỏi nơi khôi phục, bằng bàn phím. Bộ công cụ cho Truyện mới, đổi cách viết rồi quay lại Lưu trữ.
  - Màn mẫu `archive-sample`, `archive-actions`: cả chín tình huống, xem chữ.
  - Hàng trong Lưu trữ và lỗi là dữ liệu đặt vào bộ lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật (chỉ đọc mã); gõ Telex thật; bấm «Xem trong Lưu trữ» từ chính trang hồ sơ (bộ mẫu không đưa hồ sơ vừa cất vào danh sách, nên mở bằng địa chỉ mà nút đó dùng); bốn hộp của màn mẫu (mã không đổi từ lượt trước).
- **Tóm tắt** Lệch đáng sửa nhất: đổi bộ công cụ cho Truyện mới sang «Viết tự do» thì hồ sơ, cảnh đã cất của mọi Truyện cũ biến khỏi Lưu trữ, và «Xem trong Lưu trữ» báo «Mục này đã được lấy lại.» dù mục còn nguyên ở đó. 🔴 1 · 🟠 1 · 🟡 2.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/archive/`, trừ khi ghi khác. «A20» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html`. Phiếu đã dựng: P-E20 (trang thật), P-F20 (tới đúng hàng), P-E73 (tab, số trên tab). Phiếu tiếp theo: P-F65, trạng thái «cho».

### HD-431 · 🔴 · Bộ công cụ cho Truyện mới giấu mục đã cất của Truyện cũ, rồi báo «đã được lấy lại»

- **Thiết kế** A20 dòng 314: công cụ tắt thì bỏ loại khỏi danh sách, «mục vẫn còn trong kho». Dòng 354 và ca kiểm «Từ thông báo sang Lưu trữ»: mục vừa cất đứng đầu và được chọn. Trang Bộ công cụ ghi «Chỉ áp cho Truyện tạo sau này».
- **App**
  - Khi xem mọi Truyện, trang hỏi công cụ bật hay tắt ở mức Thư viện (`vault-list.ts:87-91`). Mức đó chính là «Mặc định cho Truyện mới» (`features/toolset/toolset.ts:52`). Truyện cũ đã chụp mặc định lúc tạo (`lib_story_create`, `story.rs`) nên vẫn bật Wiki.
  - Đổi sang «Viết tự do» rồi áp: từ 10 hàng còn 7, mất «Ông Sáu», «Đêm thứ nhất» và Arc. Dải ghi «Đang tắt: Wiki, Timeline.» Lọc đúng Truyện «Mùa gió chướng» thì đủ 9 hàng, không có dải: Truyện đó vẫn bật.
  - Mở bằng địa chỉ của «Xem trong Lưu trữ» (`?focus=` hồ sơ, hoặc cảnh): thông báo «Mục này đã được lấy lại.» Không thấy hàng thì trang luôn kết luận như vậy, không xét loại đang bị giấu (`VaultArchive.svelte:183`).
  - Lưu trữ chỉ có một hồ sơ và một cảnh: tab ghi «Lưu trữ 0», trang ghi «Chưa có mục nào trong Lưu trữ.»
- **Hại** Tác giả cất nhầm «Ông Sáu», bấm «Xem trong Lưu trữ», đọc «đã được lấy lại», về Wiki không thấy: tin là mất hồ sơ.
- **Cách thấy lại** Thư viện › ⋯ › Bộ công cụ cho Truyện mới › Viết tự do › Áp thay đổi, rồi mở `#/p/archive?focus=<ID hồ sơ đã cất>`. Đã thấy hai lần: hồ sơ ở 1.440 px, cảnh ở 1.100 px Tối.
- **Đề xuất** P-F65 bỏ ô lọc Truyện, tức là bỏ luôn lối duy nhất còn thấy các mục này, nên cần sửa cùng phiếu.
  1. Xem mọi Truyện thì hiện mọi loại; hàng của Truyện đang tắt công cụ thì Khôi phục mờ kèm lý do, như P-F65 đã định cho Arc. Câu ở P-E20 dòng 41 («mọi Truyện thì theo mức Thư viện») cần TL đổi.
  2. Mục có trong Lưu trữ mà không hiện thì nói vì công cụ nào đang tắt; chỉ nói «đã được lấy lại» khi mục thật sự không còn ở đó.
- **Phiếu đã dựng** P-E20, P-F20.

### HD-432 · 🟠 · «Xem trong Lưu trữ» mở một trang không tên, không tab, không lối về

- **Thiết kế** HTML dòng 574: tiêu đề lớn «Thư viện», hàng tab của Thư viện với Lưu trữ đang chọn. HTML dòng 591, đi từ hồ sơ: «Thư viện», tiêu đề «Lưu trữ», nút «Về hồ sơ».
- **App** Lưu trữ có hai nơi. Tab trong Thư viện thì đủ tiêu đề và tab. Còn mọi nút «Xem trong Lưu trữ» và lệnh «Mở Lưu trữ» mở `#/p/archive`: không có tiêu đề nào trong khung (đếm được 0), không liên kết, không tab; thanh tiêu đề cửa sổ chỉ «Lilikan». Dòng đầu của trang là câu «Mục đã xóa hoặc đã lưu trữ của mọi Truyện…». Trong bản cài không có thanh «Danh mục màn», nên chữ «Lưu trữ» chỉ còn ở câu đó và nhãn ô tìm. Trang cũng hẹp hơn tab: 1.116 so với 1.218 px ở cửa sổ 1.440 px.
- **Cách thấy lại** Mở `#/p/archive?focus=<ID>`, ẩn thanh «Danh mục màn». Đã đo ở 1.440 và 1.100 px.
- **Đề xuất** Mở Thư viện ở đúng tab Lưu trữ với mục được chọn, để chỉ còn một nơi. Nếu giữ trang riêng thì thêm tiêu đề «Lưu trữ» và nút về nơi vừa đứng. Thêm một ca vào P-F65, vì phiếu này đang vẽ lại cả trang và chưa nói chỗ này. Riêng chữ ở thanh tiêu đề cửa sổ đã có HD-268.
- **Phiếu đã dựng** P-E20, P-F20.

### HD-433 · 🟡 · Có công cụ tắt thì Arc được đếm mà không hiện

- **Thiết kế** A20 dòng 309: «50 mục» là số hàng đang có. P-G30 ca 7: Timeline tắt thì Arc vẫn hiện.
- **App** Khi có công cụ tắt, trang chỉ xin các loại nó biết (`vault-list.ts:108-109`), nhưng tổng vẫn cộng loại lạ, tức Arc (`isOff`, dòng 99).
  - 24 bản thảo và một Arc, Wiki tắt: «25 mục», trang 1 có 24 hàng, trang 2 trống, không câu nào.
  - Chỉ có một Arc: «1 mục», chỉ còn hàng tên cột.
- **Cách thấy lại** Như trên. Số trên tab cũng lệch: «Lưu trữ 8» khi chỉ có 7 hàng.
- **Đề xuất** P-F65 ca 6 thêm hàng Arc: ghi rõ Arc phải có trong danh sách xin và trong phép đếm khi công cụ **khác** đang tắt, kèm ca «chỉ có một Arc, Wiki tắt».
- **Phiếu đã dựng** P-E20; P-G30 đã báo Arc không hiện ở mục Bàn giao, chưa nói số đếm lệch.

### HD-434 · 🟡 · Kho chỉ đọc: hai dải giống hệt nhau ở tab Lưu trữ, Wiki, Timeline của Thư viện

- **Thiết kế** A20 dòng 312: một dải cảnh báo.
- **App** Thư viện nay có dải ở đầu trang (`features/library/LibraryPage.svelte:494`, từ P-E73), còn tab vẫn vẽ dải của mình (`VaultArchive.svelte:456`). Ở 1.100 px: hai câu «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» ở y = 147 và 733. Tab Wiki, Timeline cũng vậy; tab Bản thảo, Ý tưởng chỉ có một.
- **Cách thấy lại** `?vault=read-only#/`, bấm từng tab.
- **Đề xuất** Tab trong Thư viện không vẽ dải riêng; mở thành trang riêng thì vẫn vẽ. Cùng loại với HD-422 (tab trong Soạn thảo), nên gộp một chỗ sửa.
- **Phiếu đã dựng** P-E20, P-E73.

## Đã khớp

- **Tab trong Thư viện** Lưu trữ đứng cuối, sau vạch ngăn, có số (HD-06 hết). Khôi phục thì số trên tab và số mục cùng giảm; dải tab dính đầu khi cuộn; lùi về thì vẫn ở tab Lưu trữ.
- **Tới đúng hàng** Mục ở trang 3 thì mở đúng trang 3, hàng ở giữa khung nhìn, có viền và nền; đổi sang mục khác cũng đúng. Mục đã rời Lưu trữ thì báo đúng.
- **Hộp hỏi** Rộng 560 px, focus ở «Hủy», Esc về đúng nút; khôi phục cả Quyển rồi Chương thì hàng đi cùng cũng rời danh sách, focus sang hàng kế.
- **Câu chữ** Rỗng, không khớp, đọc lỗi, chỉ đọc, câu hộp hỏi: đúng A20 hoặc chỗ lệch phiếu đã ghi. Bảng lệnh trong Soạn thảo gõ «lưu trữ» ra «Mở Lưu trữ».
- **Tương phản** Thấp nhất 4,53 : 1 (Ngà) ở năm chủ đề. Tương phản cao: hàng được chỉ ra vẫn có viền.
- **Bố cục** Không cuộn ngang ở 1.440 và 1.100 px.
- **Nợ hình đã xem trên Chromium** P-E20: thêm 1.100 px, năm chủ đề, Tương phản cao: khớp phiếu, trừ các mục ở trên. P-B80: chín tình huống của hai màn mẫu có đủ câu; bốn hộp ở Tương phản cao chưa xem. P-E33 không xem lại. Cả ba chưa xem trên WebView2.

## Không ghi là lệch

- Danh sách và trang đọc, dòng đầu của mục chưa tên, Arc («Loại khác», không nút), bỏ cột, bỏ phân trang: P-F65, nay chờ P-G31.
- Chuyển tab rồi về thì mất chữ đang tìm: khung của P-F73 (ca 10) nhớ theo màn, P-F65 dùng khung đó.
- Hồ sơ, cảnh đi theo Quyển: P-A95 ca 6c. Cảnh thuộc Chương đang cất: P-F65 ca 6c.
- Khôi phục hồ sơ khi Truyện tắt Wiki: «Tính năng này đang tắt ở đây.», chưa có nút bật; xem đề xuất 1 của HD-431.

## Mục cũ của màn này

Trang chỉ đổi phần tới đúng hàng và số trên tab, nên các mục TL đã nhận còn nguyên:

- **Còn, đã thấy lại** HD-247 (dải lỗi ở y = −675, hàng bấm ở y = 383, trong tab), HD-248 (Quyển không có Hoàn tác), HD-249 (Ctrl+Z không làm gì, chờ P-F74), HD-251 («và 1 mục đi kèm» cho Chương chỉ có bài chính), HD-252 (nay 14 lần Tab khi mục ở trang 3), HD-253 (gõ «Quyển 4», «hồ sơ», «Mùa gió» không ra), HD-254, HD-255 (ba chỗ thử lại đều về `body`).
- **Không thử lại** HD-250 (chờ P-A95).
- **Đã sửa** HD-06 (P-E73).
