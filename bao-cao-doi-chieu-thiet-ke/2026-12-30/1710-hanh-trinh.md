# Đối chiếu giao diện · Hành trình viết và Mục tiêu · 30/12/2026 17:10 (UTC+07:00)

- **Main** 402d7dd8ab2ccda778fec34fbbcdbf6ed16fd1a1
- **Chuẩn dùng** theo bản sao: A26 mục 2, 4, 6, 7; A27; M08 chỉ để tra. Canvas gốc không đọc được ở phiên này: công cụ đòi người dùng cho phép. Canvas ở bản `1798614438-7b78`, mới hơn bản sao (`1798520565-0dc5`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Màn thật `#/p/journey?story=…`: Phiên, Cột mốc, Sản lượng ở 1.440 và 1.100 px, Sáng và Tối. Kho chỉ đọc, tính năng tắt, đang tải, Truyện không có, lỗi đọc nhật ký, đổi kỳ, sản lượng, mục tiêu; lỗi tạo và ẩn cột mốc.
  - Màn mẫu `#/p/journey-sample` ở 1.440 px Sáng: bốn mục và chín tình huống của ô «Tình huống».
  - Ô Phạm vi, Kỳ, Cách xem; bấm một ngày rồi «Xem cả kỳ»; ô Tạo cột mốc, menu ⋯, hộp Đổi tên, Ẩn; hộp Mục tiêu viết (đặt, hẹn, bỏ, Hoàn tác, số sai).
  - Phím: Tab, → và End ở hàng tab, Enter, Esc, chỗ focus về. Tương phản chữ và thanh ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Để có phiên 0 phút, phiên chưa đo, phiên của Truyện khác và ngày «Chưa đo» ở màn thật, tôi thay dữ liệu mẫu và câu trả lời của lệnh trong trình duyệt lúc chạy, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; Tương phản cao; hộp «đang có hai mục tiêu ngày»; hàng «Đã ẩn» khi mở ra; màn mẫu riêng của hộp Mục tiêu.
- **Tóm tắt** Lệch đáng sửa nhất: ngày tắt ghi hiện «Chưa đo» ở Sản lượng, bấm vào lại đọc «Ngày này không có phiên viết.» 🔴 0 · 🟠 4 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/journey/` nếu không ghi khác. «A26», «A27» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`. Phiếu đã dựng: P-B72 (màn mẫu), P-B49 (Phiên, Cột mốc thật), P-E07 (mục tiêu ngày), P-E34 (Sản lượng). Phiếu tiếp theo: P-E99 (đang có PR #1413), P-F49, P-F51.

### HD-225 · 🟠 · Ngày «Chưa đo» bấm vào lại nói «không có phiên viết»

- **Thiết kế** A26 dòng 325 đến 331 tách ba nghĩa: 0, «Chưa đo», «Chưa có dữ liệu»; dòng 380 nhắc lại. HTML dòng 888: danh sách Phiên có hàng «19–20/11 · Chưa đo · Đã tắt ghi · —».
- **App** Màn thật, Sản lượng ghi 30/11 «Chưa đo», gạch chéo. Bấm hàng đó: «Đang xem 30/11 · Ngày này không có phiên viết.» Danh sách Phiên của cả kỳ cũng không có hàng nào cho ngày đó. Màn mẫu làm đúng: bấm 19/11 ra hàng «Chưa đo · Đã tắt ghi».
- **Vì sao** `Journal.svelte:107` luôn đưa `gaps: []`; `emptyDayText` (`labels.ts:47`) chỉ nhận số, không nhận trạng thái của ngày.
- **Hại** Hai mục nói hai điều về cùng một ngày; ở Phiên, ngày tắt ghi trông như ngày bỏ viết.
- **Cách thấy lại** Cho `jourOutputGet` trả một ngày `unmeasured`, vào Sản lượng, bấm ngày đó.
- **Đề xuất** Ngày `unmeasured`: câu «Ngày này chưa đo vì đã tắt ghi.» Hàng «Chưa đo» ở Phiên: P-B49 bỏ vì khi đó chưa có lệnh đọc khoảng tắt; nay `jour_output_get` đã trả trạng thái từng ngày. Nên vào P-F49, hoặc Phần 2 của P-F51. P-E34 có ghi câu «Ngày này không có phiên viết.» cho mọi ca còn lại, nên cần TL sửa cả câu đó.

### HD-226 · 🟠 · Đọc lỗi thì mất cả màn, kể cả khi chỉ đổi kỳ

- **Thiết kế** HTML dòng 617 đến 622: hàng tab và thanh Phạm vi, Kỳ vẫn đứng; câu lỗi và «Thử lại» nằm dưới chúng. P-E34: lỗi của một mục không ảnh hưởng mục khác.
- **App** Đang ở Sản lượng, đổi sang 22–28/11 mà lượt đọc phiên lỗi: tiêu đề, tab, bộ lọc, nút về đều biến mất, chỉ còn «Không đọc được nhật ký viết.» và «Thử lại», sát mép trái vùng nội dung (x = 153 px, lề 0; nội dung màn này ở 185 px). Lần đọc đầu lỗi cũng vậy: không tiêu đề, không lối về Truyện.
- **Vì sao** `change()` đặt `failed = true` (`Journal.svelte:140`), và nhánh `failed` thay cả trang (dòng 248). Lỗi đọc ghi chú của một phiên cũng đi đường này (dòng 173, đọc mã, chưa thử).
- **Cách thấy lại** Cho lượt `jourSessionList` thứ hai lỗi `db.busy`, vào Sản lượng, đổi kỳ.
- **Đề xuất** Giữ đầu trang, tab và bộ lọc; câu lỗi nằm trong mục Phiên, Sản lượng và Cột mốc vẫn dùng được. PR #1413 không đổi phần này, nên trong tab Soạn thảo cũng sẽ như vậy.

### HD-227 · 🟠 · Lưu cột mốc lỗi: ô nhập đã đóng, câu báo nằm ngoài khung nhìn

- **Thiết kế** A26 dòng 321 và HTML dòng 629: ô tạo có chỗ báo lỗi ngay dưới tên. Bảng mới vẽ lỗi tên trống, chưa vẽ lỗi lúc ghi: nên bổ sung thiết kế.
- **App** Bấm «Lưu cột mốc» là ô đóng ngay, trước khi ghi (`MilestoneList.svelte:151`).
  - Lỗi tạm thời: tên không còn trên màn, vẫn ghi «Chưa có cột mốc trong phạm vi này.»; câu báo và «Thử lại» đứng trên đầu trang, lề 0. Trong lúc đó mọi nút ghi cột mốc bị khóa, không có nút bỏ.
  - Lỗi dứt khoát (`input.invalid`): câu «Xem lại các trường được đánh dấu» mà không còn trường nào; phải mở ô và gõ lại tên.
  - Danh sách dài: 16 cột mốc, cửa sổ cao 700 px, ẩn hàng cuối mà lỗi thì câu báo ở y = −587 px, tác giả không thấy gì xảy ra.
- **Cách thấy lại** Cho `jourMilestoneCreate` hoặc `jourMilestoneHiddenSet` lỗi `db.busy` rồi làm như trên.
- **Đề xuất** Chỉ đóng ô khi ghi xong; lỗi báo dưới ô. Ẩn, ghim, đổi tên lỗi thì báo ở hàng đó hoặc bằng thông báo nổi, có «Thử lại» và «Bỏ».

### HD-228 · 🟠 · Hàng phiên ở màn thật thiếu dòng phụ

- **Thiết kế** HTML dòng 888 trở đi: mỗi phiên có dòng phụ, ví dụ «Đã ghi nhận thao tác, không đủ khoảng tính phút» ở phiên 0 phút, «Bản thảo độc lập» ở bản thảo.
- **App** Dòng phụ chỉ có ở màn mẫu (`SessionList.svelte:87`). Màn thật:
  - Phiên 20:30–20:34 ghi «0 phút», không nói vì sao.
  - Phạm vi «Tất cả»: phiên ở Truyện khác chỉ có tên Chương «Người đưa thư», không tên Truyện, không số Chương, lẫn với phiên của Mùa gió chướng.
- **Hại** Viết hai Truyện cùng tuần thì không biết buổi nào thuộc Truyện nào.
- **Đề xuất** 0 phút dùng lại câu có sẵn (`journey.sessions.zero`); ở «Tất cả» thêm tên Truyện vào dòng phụ. Nên vào P-F49, phiếu đó đang sửa đúng hàng này mà chưa kể hai việc trên.

### HD-229 · 🟡 · Mục Tiến độ không có ở màn thật, chưa phiếu nào nhận

- **Thiết kế** A26 dòng 319, 322; A27 dòng 88: hàng mục lớn gồm Tiến độ.
- **App** Màn thật chỉ có Phiên, Cột mốc, Sản lượng (`JourneyPage.svelte`, chỗ lọc `TABS`). P-B49 chờ P-B55, P-B55 nay đã xong; P-E34 ghi không làm; P-F49, P-F51, P-E99 không nhắc.
- **Đề xuất** Nên sửa thiết kế: Tiến độ đã là tab của trang Truyện (A1.2 #119, P-F18), nên bỏ mục này ở A26, A27, hoặc chỉ để một dòng dẫn sang đó. Giữ thì cần phiếu.

### HD-230 · 🟡 · Hộp mở ra với focus ở nút ×

- **Thiết kế** A27 dòng 158, 164: mở hộp thì focus ở ô đầu tiên hoặc ô Chỉ tiêu.
- **App** «Mục tiêu viết…» và «Đổi tên…» đều mở với focus ở nút «Đóng». Mở Mục tiêu viết rồi gõ 900: ô vẫn 800. Ô Tạo cột mốc thì đúng, focus vào tên.
- **Vì sao** `Dialog` dùng chung chọn phần tử Tab tới được đầu tiên. Cùng gốc với HD-204, HD-211, HD-222.
- **Đề xuất** Sửa một lần ở `Dialog`: có ô nhập thì focus vào ô nhập và bôi sẵn chữ cũ.

### HD-231 · 🟡 · Focus về `body` sau vài thao tác

- **Thiết kế** A27 dòng 86: hộp đóng trả focus về nút đã mở; A26 dòng 318: ra khỏi màn thì về nút gọi.
- **App** Focus rơi về `body` sau: Hoàn tác mục tiêu; «Thử lại» khi đọc mục tiêu lỗi; lưu cột mốc lỗi tạm thời; đổi kỳ lỗi. Các chỗ khác đúng: đóng hộp, đổi tên, ghim, ẩn, Hoàn tác cột mốc, «Thử lại» của Sản lượng, «Xem cả kỳ».
- **Vì sao** Với Hoàn tác, nút «Mục tiêu viết…» bị khóa trong lúc ghi nên không giữ được focus (`DailyGoal.svelte:191`).
- **Đề xuất** Ghi xong thì trả focus về «Mục tiêu viết…»; hai chỗ lỗi thì về nút «Thử lại».

### HD-232 · 🟡 · Đang tải lần đầu chỉ có «Đang tải…»

- **Thiết kế** HTML dòng 621: tab và bộ lọc đứng sẵn, ba hàng chờ, `aria-busy`.
- **App** Màn thật chỉ có dòng «Đang tải…», không tiêu đề, không tab, không `aria-busy` (`Journal.svelte:293`). Màn mẫu có đủ khung và `aria-busy`.
- **Đề xuất** Vào P-E79, như HD-172 của Timeline; phiếu đó chưa kể thư mục `journey/`.

### HD-233 · 🟡 · Giờ phiên qua nửa đêm và tên Truyện dài

- **Thiết kế** A26 `.jr` chừa cột ngày 120 px cho riêng giờ bắt đầu; app có thêm giờ kết thúc theo P-B49.
- **App**
  - Phiên qua nửa đêm: «03/12 · 23:48–04/12» rồi xuống dòng «· 00:13»; ô cao 36 px thay vì 18 px.
  - Truyện tên dài (101 ký tự): ô Phạm vi rộng 722 px ở cửa sổ 1.440 px; ô chọn trong Tạo cột mốc thành ba dòng.
- **Đề xuất** Ghi «03/12 · 23:48–00:13 hôm sau» hoặc nới cột; ô Phạm vi có bề rộng tối đa, cắt bằng «…» và có chú thích đủ tên. Nên bổ sung thiết kế hai ca này.

## Đã khớp

- **Bố cục** Hàng tab, Phạm vi, Kỳ, hàng ba cột, ô số, thanh ngày theo A26. Cột ngày 120 px, ô tạo cột mốc 464 px (P-B49 đã ghi), không cuộn ngang ở 1.100 và 1.440 px.
- **Sản lượng** 0, «Chưa đo», «Đo một phần» hiện khác nhau; câu «Số tổng chỉ gồm phần đã đo»; lỗi riêng của mục và «Thử lại» đúng.
- **Cột mốc** Tên trống báo tại ô; menu ⋯ đủ ba lệnh đúng thứ tự; đổi tên, ghim, ẩn có Hoàn tác.
- **Mục tiêu viết** Đặt 800, hẹn 1.000 thì hôm nay vẫn 800; bỏ, Hoàn tác về đúng số; số 0 báo tại ô.
- **Kho chỉ đọc, tính năng tắt** Vẫn xem được; nút tạo cột mốc và nút mục tiêu mờ khi kho chỉ đọc.
- **Tương phản** Chữ phụ 5,02 đến 7,80 : 1, số 11,34 : 1 trở lên, thanh ngày 5,37 : 1 trở lên ở năm chủ đề.
- **Nợ hình đã xem** P-E34: hàng ngày bấm được, nút «Cách xem» khớp ở Sáng và Tối; «Đo một phần», dòng «Đang xem …» khớp ở Sáng; lệch ở HD-225. P-E07: nút đầu trang, dòng hôm nay, hộp có lần hẹn khớp; lệch ở HD-230, HD-231. P-B49: hàng và ô tạo khớp; lệch ở HD-226, HD-227, HD-228, HD-233. P-B72: các tình huống của màn mẫu hiện đúng câu ghi ở phiếu.

## Không ghi là lệch

- Tiêu đề lớn, nút quay lại, mở thành trang riêng, lối bật lại khi tính năng tắt: P-E99 (#1413).
- Lùi nhiều kỳ, lọc theo Quyển, nhiều bài trong một phiên, bấm tên bài, ghi chú, cột mốc ghim ở Thư viện: P-F49.
- Mục Mục tiêu theo kỳ của A27, số ở thanh trạng thái, tắt ghi hoạt động: P-F51.
- Viền ô nhập và nút đoạn nhạt: đã có ở HD-126, HD-105.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
