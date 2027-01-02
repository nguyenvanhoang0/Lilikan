# Đối chiếu giao diện · Hành trình viết và Mục tiêu · 01/01/2027 02:11 (UTC+07:00) · lượt hai

- **Main** dfad980aa738e6f06c7875e0ed263f6fa42657e9
- **Chuẩn dùng** theo bản sao `1798614438-7b78`: A26 mục 2, 4, 6, 7; A27. Canvas gốc không đọc được nội dung ở phiên này (công cụ đòi người dùng cho phép); canvas nay ở bản `1798709977-b9b2`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu. Lượt này xem màn trong **tab Soạn thảo** (P-E99, mới từ lượt trước).
  - Phiên, Cột mốc, Sản lượng ở 1.440 và 1.100 px, Sáng và Tối; Tương phản cao (giả lập `forced-colors`) ở Phiên, Sản lượng; cột Kiểm tra mở cạnh ở 1.100 và 900 px.
  - Rỗng, đang tải lần đầu, lỗi khi đổi kỳ, lỗi tạo cột mốc, lỗi đọc mục tiêu, kho chỉ đọc, tính năng tắt ở Thư viện; ngày «Chưa đo», «Đo một phần»; ngày 01, 03 và 08/01/2027; Quyển chưa đặt tên.
  - Ô Phạm vi, Kỳ; ô Tạo cột mốc, menu ⋯, hộp Đổi tên, «Đã ẩn» mở ra; hộp Mục tiêu viết (đặt, số 0, Esc); menu ⋯ của tài liệu, Bảng lệnh, menu mục trên thanh trạng thái.
  - Phím: Tab, →, End, Enter, Esc, chỗ focus về. Ngày «Chưa đo», phiên 0 phút, phiên năm cũ là dữ liệu thay vào lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; ba chủ đề Ngà, Đồng cỏ, Giấy ấm (lượt trước đã đo tương phản); hộp «đang có hai mục tiêu ngày»; chín tình huống của màn mẫu (chỉ mở «Bình thường»).
- **Tóm tắt** Lệch đáng sửa nhất: Quyển chưa đặt tên thành một dòng trắng ở ô Phạm vi, chọn rồi không biết đang xem số của đâu. 🔴 0 · 🟠 3 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/journey/` nếu không ghi khác. «A26», «A27» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`. Phiếu đã dựng: P-B72, P-B49, P-E07, P-E34, P-E99. Phiếu tiếp theo: P-F49, P-F51, P-F78 (đều sẵn sàng, chưa ai nhận).

### HD-416 · 🟠 · Quyển chưa đặt tên là một dòng trắng ở ô Phạm vi

- **Thiết kế** A26 dòng 306: Phạm vi là danh sách chọn, mỗi lựa chọn có tên. Trang Truyện đã gọi Quyển này là «Quyển 2 · chưa đặt tên».
- **App** Danh sách có «Tất cả», «Mùa gió chướng», «Quyển 2», **một dòng trống cao 22 px**, «Bản thảo độc lập». Chọn dòng trống: ô chỉ còn «Phạm vi:», Sản lượng ghi «· tiếng viết thêm từ các lượt gõ đã ghi». Trình đọc màn hình cũng không có tên để đọc.
  - Quyển có tên thì thiếu số: trang Truyện ghi «Quyển 1 · Quyển 2», ở đây chỉ «Quyển 2», trong khi Quyển số 2 thật là dòng trống. Cùng loại với HD-175 (Timeline, đã sửa) và HD-234 (Tiến độ, P-F57).
- **Vì sao** `JourneyPage.svelte:114` lấy thẳng `volume.title`; `scopeName` ở `labels.ts` cũng vậy.
- **Cách thấy lại** Trang Truyện › «Quyển mới», không đặt tên; Soạn thảo › ＋ › Hành trình viết › Phạm vi.
- **Đề xuất** Dùng cùng cách gọi với trang Truyện: «Quyển 2 · chưa đặt tên», «Quyển 1 · tên». Nên vào P-F49, cạnh ca 17.

### HD-417 · 🟠 · Gõ số mục tiêu thì nối vào sau số có sẵn: 800 thành 8.001.000

- **Thiết kế** A27 dòng 158 và 164: hộp mở là đặt được chỉ tiêu mới, Đổi chỉ tiêu có focus ở ô «Chỉ tiêu mới».
- **App** Lần đầu mở «Mục tiêu viết…», ô có sẵn «800», con trỏ ở cuối, chữ không được bôi. Gõ 1000 rồi Enter: hộp đóng, thông báo «Đã đặt mục tiêu 8.001.000 tiếng mỗi ngày.», dòng hôm nay «0 trên 8.001.000 tiếng». Gõ 900 thì thành 800.900.
- **Vì sao** HD-230 đã sửa phần focus (P-F11: vào ô nhập, con trỏ ở cuối). P-F42 hàng 6b chỉ bật bôi sẵn ở các hộp **đổi tên**, nên hộp này sẽ còn. App nhận mọi số, không hỏi lại.
- **Hại** Tác giả đặt nhầm mà hộp đã đóng; chỉ thấy nếu đọc thông báo. Có Hoàn tác.
- **Cách thấy lại** Truyện chưa có mục tiêu, Hành trình viết › «Mục tiêu viết…», gõ 1000, Enter.
- **Đề xuất** Bật `selectOnOpen` ở cả `GoalDialog`: thêm một chữ vào P-F42 hàng 6b, hoặc làm ở P-F51 ca 7.

### HD-418 · 🟠 · Từ vùng viết không có lối tới Mục tiêu viết

- **Thiết kế** A26 dòng 386: ⋯ tài liệu › «Mục tiêu viết…», 2 thao tác. A27 dòng 135: Ctrl+Shift+P › «Mục tiêu», 2 thao tác; dòng 138: ⋯ tài liệu.
- **App** ⋯ của Chương có sáu mục: hai lệnh Sao chép, Xuất Markdown, Đổi tên, Đóng tab, Ghi ý nhanh. Bảng lệnh gõ «muc tieu», «mục tiêu», «cot moc», «san luong» đều không ra gì; chỉ «hanh trinh» có. Đường duy nhất là ＋ › Hành trình viết › «Mục tiêu viết…», 3 thao tác, và phải biết trước mục tiêu nằm trong Hành trình viết.
- **Phiếu** P-F05 kể các mục thêm vào ⋯ nhưng không có mục này. P-F61 ca 10 có chữ «muc tieu» ở Bảng lệnh, nhưng ca đó nói về lúc chỉ có nháp rời. P-F51 không nhắc lối mở.
- **Cách thấy lại** Mở một Chương, bấm ⋯ ở góc phải dải tab; Ctrl+Shift+P, gõ «>muc tieu».
- **Đề xuất** Thêm vào P-F51: «Mục tiêu viết…» ở ⋯ của Chương và ở Bảng lệnh, mở thẳng hộp. P-F05 chừa chỗ cho mục này.

### HD-419 · 🟡 · Đọc mục tiêu lỗi: ở hai mục khác, nút «Mục tiêu viết…» mờ mà không nói vì sao

- **Thiết kế** HTML dòng 671: lỗi đọc có câu báo và «Thử lại».
- **App** Lượt đọc mục tiêu lỗi: câu «Không đọc được mục tiêu viết.» kèm «Thử lại» chỉ có ở mục Phiên khi Phạm vi là cả Truyện. Sang Cột mốc, Sản lượng, hoặc chọn «Tất cả» thì câu mất, nút ở đầu tab vẫn mờ, không chú giải. Kho chỉ đọc cũng không có chú giải ở nút.
- **Vì sao** `JourneyPage.svelte` chỉ vẽ `goalLine` khi `filter.scope === "story"` ở mục Phiên; `DailyGoal.svelte:233` làm mờ nút theo `!goals`.
- **Cách thấy lại** Cho `jourGoalList` lỗi `db.busy`, mở tab, bấm Cột mốc.
- **Đề xuất** Để câu lỗi và «Thử lại» cạnh nút, không theo mục đang mở; nút mờ có chú giải lý do. Nên vào P-F51.

### HD-420 · 🟡 · Sang năm mới, mọi phiên của tháng 12 xuống hai dòng

- **Thiết kế** HTML dòng 412: cột ngày 120 px, một dòng.
- **App** Từ 01/01/2027, ngày của năm cũ thêm năm: «30/12/2026 · 19:10–19:40» gãy sau dấu gạch, ô cao 36 thay vì 18 px, cả ở 1.440 lẫn 1.100 px. Nút Kỳ ghi «26/12/2026–01/01» và «19–25/12/2026», một đầu có năm, một đầu không.
- **Phạm vi** Gặp mỗi năm trong khoảng hai tuần đầu tháng 1, tức là từ hôm nay. P-F49 ca 17 chỉ kể phiên qua nửa đêm. Khi có nút lùi kỳ (ca 2) thì lùi về năm trước lúc nào cũng gặp.
- **Cách thấy lại** Đặt giờ máy 01/01/2027, có một phiên ngày 30/12/2026.
- **Đề xuất** Hàng phiên không cần năm, vì kỳ đã ghi ngay trên danh sách; nút Kỳ ghi năm ở cả hai đầu, hoặc bỏ cả hai khi kỳ dài bảy ngày. Thêm vào ca 17 của P-F49. Cột ngày của Sản lượng vẫn vừa.

### HD-421 · 🟡 · Hàng mục bắt đầu ở 68 px, vì nút Mục tiêu chiếm riêng một hàng

- **Thiết kế** A26 dòng 306: hàng Phiên, Cột mốc, … ở **đầu tab**; HTML dòng 461 và 492: lề trên 12 px cộng 2 px, tức 14 px từ mép.
- **App** Trong tab, nút «Mục tiêu viết…» đứng một mình ở hàng trên (y = 104 px), hàng mục ở y = 148 px, cách mép trên của tab 68 px.
- **Ghi chú** P-E99 đã chốt nút nằm ở đầu tab Hành trình viết; mục này chỉ nói chỗ đặt.
- **Đề xuất** Đặt nút cùng hàng với các mục, sát mép phải, lề trên 12 px: danh sách lên cao hơn 54 px. Nên vào P-F51, phiếu đó sửa đúng chỗ này.

### HD-422 · 🟡 · Kho chỉ đọc: hai dải giống hệt nhau trong một tab

- **Thiết kế** HTML dòng 668: một dải.
- **App** Trong tab Soạn thảo, «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» hiện ở y = 96 px (của Soạn thảo) và lần nữa ở y = 311 px (của màn). Mở thành trang riêng thì chỉ có một.
- **Phiếu** P-F79 Phần nói về HD-328 bỏ câu lặp ở cột và cửa sổ lớn, chưa kể tab, thư mục `journey/` cũng không có trong phạm vi.
- **Cách thấy lại** `?vault=read-only`, mở một Chương, ＋ › Hành trình viết.
- **Đề xuất** `JourneyPage` bỏ dải `read_only` khi `embedded`. Màn khác mở trong tab nên theo cùng cách; tôi chưa xem các màn đó.

### HD-423 · 🟡 · Cỡ chữ 16 px ở tên phiên, cột mốc; lúc tính năng tắt, nút dính ô Phạm vi

- **Thiết kế** HTML dòng 412: hàng 13,5 px; dòng 436: «Chi tiết cách đọc» 13 px.
- **App** Tên Chương ở hàng phiên, tên cột mốc, «Chi tiết cách đọc», «Hôm nay … tiếng» đều 16 px, to hơn tab đang chọn (14 px) và số phút cùng hàng (12,5 px). Nguyên nhân như HD-11, HD-110: trang không đặt cỡ chữ thân.
  - Tính năng tắt: nút «Mở Bộ công cụ của Truyện này» hết ở y = 263 px, ô Phạm vi bắt đầu ở y = 264 px, hai viền chạm nhau. A26 vẽ một khối riêng, tách khỏi bộ lọc.
- **Cách thấy lại** Đo `li b` ở mục Phiên. Tắt tính năng ở «Mặc định cho Truyện mới» rồi về tab.
- **Đề xuất** `.page` đặt `font-size: var(--font-size-body)`; chỗ tắt thêm khoảng cách dưới nút. Nên vào P-F51, phiếu đó cũng đổi nút này (ca 8b).

## Đã khớp

- **Tab Soạn thảo (P-E99):** không tiêu đề lớn, không nút quay lại; Esc ở gốc màn về tab trên dải; sang tab Chương rồi quay lại thì giữ chỗ cuộn và số hàng đã nạp.
- **Bề hẹp:** mở cột Kiểm tra ở 1.100 px thì ô «Cách xem» xuống hàng, thanh ngày co lại, không cuộn ngang.
- **Sản lượng:** 0, «Chưa đo», «Đo một phần» khác nhau ở Sáng, Tối và cả Tương phản cao (thanh đặc, khung nét đứt).
- **Cột mốc:** ẩn, «Đã ẩn 1 cột mốc» mở ra có «Hiện lại»; đổi tên, ẩn, Esc đều trả focus đúng chỗ.
- **Mục tiêu viết:** số 0 báo tại ô; đặt xong focus về nút; Esc về nút.
- **Nợ hình đã xem:** P-E99: tab Hành trình viết ở 1.100 và 1.440 px, Sáng, Tối, Tương phản cao, và câu «đang tắt»; lệch ở HD-421 đến HD-423, còn lại khớp. P-E34: «Đo một phần» nay đã xem ở Tối, khớp. P-B49, P-E07: như lượt trước, thêm HD-417, HD-419, HD-420.

## Đã có phiếu, không ghi

- Cột công cụ của Chương vẫn đứng cạnh tab này: P-F91 (HD-316). Tương phản cao gạch chân mọi mục: P-F42 hàng 2f.
- Nút «Mở Bộ công cụ của Truyện này» dẫn sai phạm vi khi tắt ở Thư viện: P-F51 ca 8b.
- Mục Mục tiêu theo kỳ của A27, số ở thanh trạng thái: P-F51. Lùi nhiều kỳ, phiên đang mở, nhiều bài: P-F49.

## Mục cũ của màn này

- **Còn, đã mở lại xem, chờ P-F49:** HD-225 (bấm 26/11 «Chưa đo» vẫn ghi «Ngày này không có phiên viết.»), HD-226 (đổi kỳ lỗi mất cả tab và bộ lọc), HD-227 (lưu cột mốc lỗi, tên không còn trên màn), HD-228 (phiên 0 phút không nói vì sao), HD-231 (focus về `body` khi đổi kỳ lỗi và khi lưu cột mốc lỗi), HD-233 (ô Phạm vi dài theo tên Truyện).
- **Còn, chờ phiếu khác:** HD-232, nay ở P-F78 (tách từ P-E79). HD-229: P-T25 chưa xong, A26, A27 của bản sao vẫn có mục Tiến độ.
- **Đã sửa một phần:** HD-230, focus nay vào ô nhập (P-F11); bôi sẵn chữ cũ ở hộp Đổi tên chờ P-F42 hàng 6b, hộp Mục tiêu viết ghi tiếp ở HD-417.
- **Sổ:** HD-411 đến HD-415 chưa có trả lời của TL, vẫn mở.
