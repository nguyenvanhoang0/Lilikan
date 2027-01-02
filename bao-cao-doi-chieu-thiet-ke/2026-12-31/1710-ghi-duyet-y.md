# Đối chiếu giao diện · Ghi ý nhanh, Duyệt nhanh (lượt hai) · 31/12/2026 17:10 (UTC+07:00)

- **Main** b6b044612d9dcb398339df8b83a66ba2401ddb02
- **Chuẩn dùng** theo bản sao: A26 mục 2, 4, 5, 7 (bản `1798614438-7b78`), A1.1 mục 6, A1.2 #121. Phiên này không mở canvas gốc. M03b là bảng nguồn cũ, và A26 nay bỏ hẳn màn Duyệt nhanh.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Trọng tâm là phần mới từ lượt trước: ô ghi ý và cột Ý tưởng trong Soạn thảo thật (P-E29), hộp «Ghi ý» ngoài Soạn thảo (P-F11).
  - 1440 × 900 Sáng và 1100 × 900 Tối; thêm 1440 × 560 ở Sáng; đo màu ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối; Tương phản cao giả lập.
  - Tình huống: đang đọc, trống, Truyện chưa có ý, lỗi đọc, ghi lỗi `db.busy`, đang ghi, ghi được mà gắn lỗi, kho chỉ đọc, Ý tưởng tắt, bản thảo độc lập, 31 ý.
  - Đã mở: ô ở con trỏ (bằng phím), ô ở đầu cột, ⋯ tài liệu, ⋯ của ý, dropdown Phạm vi, hộp Gắn nơi dùng (từ cột và từ trang Ý tưởng), cửa sổ lớn. Hộp «Ghi ý» bằng phím ở Thư viện, trang Truyện, Ý tưởng, Wiki, Timeline, Lưu trữ, Cài đặt, Tìm kiếm.
  - Bàn phím: Tab, Shift+Tab, Enter, Esc, Ctrl+Enter, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; Telex thật; lõi thật; hai khung cạnh nhau; Bảng lệnh; hộp Gắn nơi dùng khi ý của Thư viện có nhiều Truyện để chọn. Màn mẫu Duyệt nhanh chỉ mở lại để kiểm mục cũ, vì P-E61 sẽ bỏ màn này.
- **Tóm tắt** Đáng sửa nhất: ở trang Tìm kiếm, Esc để đóng hộp «Ghi ý» thì rời luôn trang, con trỏ rơi vào bài và chữ gõ tiếp vào bản thảo (HD-368). 🔴 0 · 🟠 3 · 🟡 4.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/` nếu không ghi khác. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-368 · 🟠 · Trang Tìm kiếm: Esc đóng hộp «Ghi ý» thì rời luôn trang, chữ gõ tiếp vào bản thảo

- **Thiết kế** A26 không vẽ hộp này ngoài trang Ý tưởng. P-F11 ca 6 chốt: «ở nguyên trang, focus về chỗ cũ».
- **App** Đang viết một Chương, Ctrl+Shift+F, Ctrl+Shift+I, Esc: hộp đóng, trang Tìm kiếm cũng đóng, app về Soạn thảo và con trỏ nằm trong bài. Gõ «lá thư» thì bài thành «Chữ đầu.lá thư» và được lưu. Đóng bằng «Hủy», «×», hay lưu bằng Ctrl+Enter thì đúng: vẫn ở Tìm kiếm, con trỏ về ô truy vấn. Thư viện, Ý tưởng, Wiki, Cài đặt, Lưu trữ không bị.
- **Nguyên nhân** `search/SearchPage.svelte:729` nhận mọi Esc và gọi `onback()`, không xét đang có hộp mở.
- **Cách thấy lại** Như trên. Đã thấy ở Sáng 1440 (bấm nút Tìm kiếm) và Tối 1100 (phím).
- **Đề xuất** `searchKeys` bỏ qua phím khi có `dialog[open]`. Thêm Tìm kiếm vào ca thử của ca 6. Chưa có phiếu.
- **Phiếu đã dựng** P-F11.

### HD-369 · 🟠 · Hộp «Gắn nơi dùng» mở ra với con trỏ ở ×: Enter là đóng hộp, chưa gắn gì

- **Thiết kế** P-F11 ca 9: hộp có ô nhập thì con trỏ vào trường đầu. Bàn giao của phiếu ghi hộp «gắn ý» đã đổi.
- **App** Mở từ ⋯ của ý ở cột: Chương 2 đang mở được chọn sẵn, nút «Gắn» sáng, nhưng vòng focus ở ×. Enter thì hộp đóng, ý vẫn chưa gắn, không có câu báo. Mở từ trang Ý tưởng cũng vào ×.
- **Nguyên nhân** Đọc mã: ô tìm chỉ được vẽ khi có `storyId`, mà `storyId` đặt sau khi hộp mở (`ideas/AttachDialog.svelte:97`), nên lúc đặt focus trong hộp mới chỉ có nút.
- **Cách thấy lại** Bỏ dòng «Gắn vào Chương», ghi một ý ở cột, Phạm vi «Trong Truyện này», ⋯ › «Gắn vào Chương…», Enter. Đã thấy ở Sáng 1440 và Tối 1100.
- **Đề xuất** Có đích chọn sẵn thì con trỏ vào dòng đó, không thì vào ô tìm. Làm cùng hàng 9c của P-F45, vì hàng đó giả định con trỏ đã ở ô tìm.
- **Phiếu đã dựng** P-E06, P-F11.

### HD-370 · 🟠 · Tab ra khỏi ô ghi ý thì con trỏ sang thanh trạng thái; hàng 10 của P-F45 cần sửa

- **Thiết kế** A26 dòng 378: xong thì «trả caret, vùng chọn».
- **App** Khác màn mẫu ở HD-140: ô không còn kẹt. Tab lần đầu vào ô đánh dấu «Gắn vào Chương 1», đúng. Tab lần hai thì ô đóng, chữ được giữ, nhưng con trỏ sang nút số tiếng ở thanh trạng thái; gõ tiếp thì chữ mất. Shift+Tab từ ô chữ thì con trỏ sang «Sắp xếp và ẩn» trên ray, cũng không về bài.
- **Vướng ở phiếu** Hàng 10 của P-F45 ghi «Tab đóng ô, giữ chữ, con trỏ về bài, như Shift+Tab». Làm đúng câu đó thì bàn phím không tới được dòng «Gắn vào» và nút «Thử lại», trong khi chủ dự án chốt 29/12 là bỏ gắn được trước khi lưu. Vế «như Shift+Tab» cũng chỉ đúng ở màn mẫu.
- **Cách thấy lại** Ctrl+Shift+I, gõ vài chữ, Tab hai lần, hoặc Shift+Tab một lần. Đã thấy ở Sáng 1440 và Tối 1100.
- **Đề xuất** Sửa hàng 10: Tab đi hết các điều khiển trong ô; ra khỏi điều khiển cuối, hoặc Shift+Tab ở ô chữ, thì ô đóng, giữ chữ, con trỏ về bài.
- **Phiếu đã dựng** P-E29.

### HD-371 · 🟡 · Kho chỉ đọc: Ctrl+Shift+I trong Soạn thảo im lặng, ⋯ tài liệu mất lệnh «Ghi ý nhanh»

- **Thiết kế** A26 HTML dòng 638: lệnh vẫn có, mờ đi (`aria-disabled`). A1.1 dòng 170: nút ghi mờ, vẫn mở menu. P-B69: «Ctrl+Shift+I đều mờ, có lý do».
- **App** Phím không mở gì, không báo gì. ⋯ tài liệu không còn dòng «Ghi ý nhanh». Cùng phím đó ở Thư viện thì có câu «Kho đang mở chỉ đọc…». Ở ⋯ của ý trong cột, «Gắn vào Chương…» mờ mà không có lý do; lúc Ý tưởng tắt thì có. (`idea-capture/LiveQuickIdea.svelte:36`, `LiveIdeaPanel.svelte:396`)
- **Cách thấy lại** `?vault=read-only`, mở một Chương. Đã thấy ở Sáng 1440 và Tối 1100.
- **Đề xuất** Giữ lệnh trong ⋯, mờ kèm lý do; phím thì hiện cùng câu như ở Thư viện. Lúc Ý tưởng tắt thì ẩn như P-E29 đã chốt. Nên vào Phần 2 của P-F45.
- **Phiếu đã dựng** P-E29.

### HD-372 · 🟡 · Đang ghi ý: ô trông y như thường mà không nhận chữ

- **Thiết kế** A26 không vẽ trạng thái này. Hộp «Ghi ý» của P-F11 cùng việc thì nút có trạng thái đang chạy (đọc mã).
- **App** Giữ lượt `ideaCreate` rồi Enter: màu, viền, chữ của ô không đổi, không có `aria-busy`. Gõ thêm «abc» thì không vào ô và cũng không vào bài. Ô ở đầu cột cũng không có dấu gì. Thường chỉ thoáng qua, nhưng kho chậm thì tưởng app treo.
- **Cách thấy lại** Thêm `{command:"ideaCreate", hold:true}` vào `lilikanSample.faults`, gõ một ý, Enter, gõ tiếp. Đã thấy ở cả năm chủ đề.
- **Đề xuất** Quá khoảng nửa giây thì dòng «Enter lưu · Esc bỏ» đổi thành «Đang ghi…», kèm `aria-busy`. Nên vào Phần 2 của P-F45.
- **Phiếu đã dựng** P-E29.

### HD-373 · 🟡 · Bản thảo chưa đặt tên: ô ghi ý gọi khác tên đang hiện trên tab

- **Thiết kế** A26 không có ca này. So với chính app: tab, thanh tiêu đề và đầu trang lấy dòng đầu của nháp.
- **App** Nháp có chữ «Nháp rời.»: tab và tiêu đề đều ghi «Nháp rời.», còn ô ghi ý, đầu cột, dropdown Phạm vi và thông báo ghi «Bản thảo chưa đặt tên». Có nhiều nháp thì câu «Đã ghi ý, gắn vào Bản thảo chưa đặt tên.» không cho biết là nháp nào. Trong cột 280 px tên này còn đẩy «Tham khảo» xuống dòng riêng. (`idea-capture/place.ts:34`)
- **Cách thấy lại** Ctrl+N, gõ vài chữ, chờ lưu, Ctrl+Shift+I. Đã thấy ở Sáng và ở Tương phản cao.
- **Đề xuất** Dùng tên đang hiện trên tab, cắt một dòng bằng «…». Nên vào Phần 2 của P-F45.
- **Phiếu đã dựng** P-E29.

### HD-374 · 🟡 · «Xem ý của cả Truyện» ở Truyện chưa có ý: báo «Không có mục khớp bộ lọc.», không nút nào

- **Thiết kế** A1.1 dòng 166 và 168: chưa có gì thì một câu, một câu giải thích, một nút; không khớp lọc thì kèm «Bỏ lọc».
- **App** Truyện mới, mở cột, bấm «Xem ý của cả Truyện»: chỉ còn dòng «Không có mục khớp bộ lọc.» trong khung đứt. Tác giả vừa bấm để xem rộng hơn nên câu này dễ hiểu sai. (`idea-capture/LiveIdeaPanel.svelte:425–441`)
- **Cách thấy lại** Như trên. Đã thấy ở Sáng 1440, Tối 1100, Giấy ấm 1100.
- **Đề xuất** Phạm vi Truyện: «Truyện này chưa có ý nào.» kèm «Xem tất cả»; phạm vi Độc lập tương tự. Nên vào Phần 2 của P-F45.
- **Phiếu đã dựng** P-B69, P-E29.

## Đã khớp

- **Ô ghi ý:** rộng 322 px (thiết kế 320), ô nhập cao 32 px viền màu nhấn, «Enter lưu · Esc bỏ», «Nhập ít nhất một chữ.» ngay tại ô. Ở dưới dòng có con trỏ, lật lên ở cửa sổ cao 560 px, không che dòng đang gõ, kể cả khi có thêm dòng lỗi. Lưu, Esc, gắn lại xong thì con trỏ về bài. Dòng «Gắn vào Chương 1 · Tham khảo» bật sẵn, như chủ dự án chốt.
- **Ghi lỗi:** chữ còn nguyên, con trỏ ở lại ô, «Thử lại» ngay tại chỗ; gắn lỗi thì ghi rõ «Đã ghi ý, chưa gắn được.».
- **Cột Ý tưởng:** đúng thứ tự A26 (Phạm vi, thẻ, «Mở trong Thư viện» sát phải ở đáy); bốn phạm vi đúng chữ, bản thảo độc lập còn ba; ghi xong con trỏ ở lại ô để ghi tiếp; 31 ý thì có «Xem thêm»; đóng hộp thì con trỏ về ⋯ của ý.
- **Cửa sổ lớn:** kết quả ghi ý hiện ngay trong cửa sổ; Esc trả con trỏ về ⋯ của bảng.
- **Tắt, chỉ đọc:** câu tắt đúng chữ, thẻ vẫn xem được; chỉ đọc thì ô ghi mờ, thẻ vẫn mở được.
- **Hộp «Ghi ý» ngoài Soạn thảo:** mở ra là con trỏ ở ô nội dung, tại cả tám màn đã thử; trang Truyện chọn sẵn đúng Truyện đó.
- **Chữ phụ** đạt từ 5,02 : 1 ở cả năm chủ đề. Tương phản cao: thẻ, ô, nút đều còn viền.
- **Nợ hình** P-E29: dòng «Gắn vào …», dòng lỗi, đang đọc, tắt, chỉ đọc đã xem trên Chromium; lệch ở HD-370 đến HD-374, còn lại khớp. P-F11: đã xem hộp ở Thư viện, trang Truyện, Timeline, Wiki, Cài đặt, Tìm kiếm; lệch ở HD-368, HD-369. Cả hai còn Windows.

**Không ghi là lệch:** ô nằm trong lớp nổi dùng chung nên viền là màu đường kẻ, A26 vẽ `--ctl`; ô nhập bên trong đã rõ viền. «Ghi ý nhanh» nằm ở ⋯ tài liệu thay vì «Thêm công cụ», dòng phụ ghi tổng số nơi dùng (P-E29 đã ghi). Dải chỉ đọc lặp ở cột (HD-328). Khung viền quanh vùng viết (HD-35). Vừa sang trang Truyện, Wiki, Timeline hay Cài đặt, chưa bấm vào đâu, thì đóng hộp «Ghi ý» xong focus về `body` thay vì vùng cuộn.

**Cho người giữ công cụ:** `ra_soat.toml` dòng 105–108 còn ghi địa chỉ cũ. `#/p/idea-triage`, `#/p/idea-quick`, `#/p/idea-panel` nay ra «Không có trang này»; màn mẫu có đuôi `-sample`, còn bản thật mở từ Soạn thảo. Bảng M03b và chữ «(mẫu)» nên bỏ.

## Mục cũ của màn này

P-F45 `san_sang`, chưa ai nhận; P-E61 còn `cho`. Đã chạy lại:

- **Đổi:** HD-140 hết kẹt ở app thật, phần còn lại ghi lại ở HD-370. HD-146 có một nửa: ghi xong hiện «Đã ghi ý, gắn vào Chương 1.», chưa có «Xem ý vừa ghi».
- **Còn:**
  - HD-141: chỉ còn ở màn mẫu Duyệt nhanh, kho bận bấm Giữ không có phản ứng.
  - HD-142: ý đã gắn mở ra hộp có nút «Gắn» mờ.
  - HD-143: khung «Chưa có ý» và nút chấm vẫn dùng màu đường kẻ.
  - HD-144: «Thử lại» lượt đọc lỗi ở cột xong, con trỏ về `body`.
  - HD-145: chỉ còn ở màn mẫu; hết khi P-E61 bỏ màn.
