# Đối chiếu giao diện · Ý tưởng (lượt hai) · 31/12/2026 16:11 (UTC+07:00)

- **Main** aa2b45b9271fa4777ba7bf26264be2695e4aa507
- **Chuẩn dùng** theo bản sao: A26 mục 1, 4, 7 (bản `1798614438-7b78`), A11 bảng «Cửa sổ vừa» (dòng 84), A1.1 dòng 95. Canvas gốc nay ở `1798684671-ae2a`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Trọng tâm là phần mới từ lượt trước: Dùng chung và sao chép (P-F12), hộp «Ghi ý» (P-F11).
  - `#/p/ideas` ở 1440 × 900, 1100 × 900, 1440 × 700, 1100 × 700; tab Ý tưởng của Thư viện ở 1440 × 900. Sáng và Tối; đo màu mục chọn ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối. Tương phản cao giả lập.
  - Hộp Dùng trong Truyện, Sao chép để dùng riêng, Gắn nơi dùng (Truyện và Bản thảo ở Thư viện), Thôi dùng, Ghi ý; Ctrl+Shift+I từ Thư viện.
  - Tình huống: ý dùng chung ở 1 đến 3 Truyện, tên Truyện 100 ký tự, ý một dòng 600 ký tự, bản sao, kho rỗng, kho chỉ đọc nhưng rỗng, đọc danh sách lỗi, đang đọc, ghi lỗi `db.busy` rồi thử lại.
- **Chưa xem** Windows/WebView2; Telex thật; lõi thật; kho chỉ đọc khi có ý đang mở (cầu mẫu không giữ ý qua lần tải lại); Ý tưởng tắt; hộp chọn Truyện mở từ Wiki (cùng tệp).
- **Tóm tắt** Đáng sửa nhất: ở các hộp chọn Truyện và chọn đích, gõ tìm xong thì ↓ và Enter không làm gì (HD-361). 🔴 0 · 🟠 1 · 🟡 6. Chín mục cũ HD-130 đến HD-138 đang chờ P-F45, chưa ai nhận.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/ideas/` nếu không ghi khác. Mỗi mục đều thấy ở ít nhất hai lần mở màn. HD-363 đến HD-367 cùng cột và hộp mà P-F45 sắp sửa; HD-361, HD-362 nằm ở `StoryDialog`, Wiki cũng dùng.

### HD-361 · 🟠 · Hộp chọn Truyện, chọn đích: gõ tìm xong, ↓ và Enter không làm gì

- **Thiết kế** A11 dòng 84, «Cửa sổ vừa»: «Gõ để lọc, ↑↓, Space, Enter = Xong». A26 HTML dòng 621 vẽ Đích là danh sách có ô lọc.
- **App** Mở «Dùng trong Truyện…», gõ «mùa gió»: còn đúng một Truyện. ↓ và Enter đều để con trỏ nguyên ở ô tìm, không chọn gì. Muốn xong phải Tab vào danh sách, Enter để chọn, Tab, Tab tới «Dùng», rồi Enter. «Gắn nơi dùng»: đã thử ↓, cũng vậy; Enter chưa thử, mã không bắt phím nào ở ô tìm. Phím mũi tên chỉ gắn vào từng dòng (`app/src/lib/ui/overlay/StoryDialog.svelte:107`, `AttachDialog.svelte:140`).
- **Cách thấy lại** Mở một ý ở Thư viện, «Dùng trong Truyện…», gõ, bấm ↓ hoặc Enter.
- **Đề xuất** Ở ô tìm: ↓ vào dòng đầu chọn được; Enter chọn dòng đầu, Enter lần nữa thì làm nút chính. Đang ghép Telex thì Enter thuộc bộ gõ. Sửa cùng cách ở hai tệp.
- **Phiếu đã dựng** P-F12, P-E06, P-F16.

### HD-362 · 🟡 · Mục đang chọn trong hai hộp chỉ khác nền rất nhạt; Tương phản cao thì mất hẳn

- **Thiết kế** A1.1 dòng 95: mục đang chọn «có ✓ và nền sel».
- **App** Không có ✓. Nền chọn so với nền hộp: 1,22 (Sáng), 1,15 (Ngà), 1,21 (Đồng cỏ), 1,25 (Giấy ấm), 1,26 (Tối). Tương phản cao: dòng đã chọn và dòng thường cùng nền trắng, không viền; chỉ nút «Dùng» sáng lên cho biết đã chọn thứ gì đó. (`StoryDialog.svelte:237`, `AttachDialog.svelte:322`)
- **Đề xuất** Thêm ✓ như `Dropdown`; Tương phản cao dùng viền `Highlight`. Hàng 2e của P-F42 mới nói tới `Dropdown`, nên thêm hai hộp này vào đó.
- **Phiếu đã dựng** P-F12, P-E06.

### HD-363 · 🟡 · «Dùng chung trong Truyện»: mỗi Truyện kèm một nút dài giống hệt nhau

- **Thiết kế** A26 không vẽ mục này (P-F12 đã ghi). Mục «Nơi dùng» ngay trên để lệnh gỡ trong ⋯.
- **App** Nút «Thôi dùng trong Truyện» rộng 191 px trong cột 335 px, tên Truyện chỉ còn 136 px: tên 100 ký tự xuống sáu dòng, cao 132 px. Dùng ở ba Truyện, một Truyện tên dài, thì ở 1100 × 900 «Gắn nơi dùng…» bị cắt ở mép dưới, «Lưu trữ» ra ngoài khung nhìn. Các nút không có tên riêng, trình đọc màn hình đọc y như nhau. (`VaultSharing.svelte:160`)
- **Đề xuất** Dùng ⋯ như thẻ nơi dùng, hoặc «×» với nhãn «Thôi dùng trong Mùa gió chướng». Làm cùng hàng 4 của P-F45, vì là cùng một lỗi với thẻ (HD-133).
- **Phiếu đã dựng** P-F12.

### HD-364 · 🟡 · Cột dài phải cuộn thì ô «Vòng đời» bị ép còn 24 px

- **Thiết kế** A26 không vẽ ô này trong cột. So với chính app: mọi ô chọn cao 32 px (`--control-height`).
- **App** Cột vừa khung thì ô cao 32 px. Cột phải cuộn thì còn 24 px, thấp hơn mọi ô khác: 1440 × 700 với một Truyện dùng chung, 1100 × 900 với ba Truyện khi tên ý dài hai dòng. Luật `aside > * { flex-shrink: 0 }` (`VaultIdeas.svelte:859`) không tới được nút nằm trong `Dropdown`, vì Svelte giới hạn kiểu theo tệp.
- **Đề xuất** Bọc `Dropdown` trong một `div`, hoặc đặt `flex-shrink: 0` cho nút của `Dropdown`. Khi P-E61 bỏ ô này thì hết, nhưng `Dropdown` ở cột cuộn khác vẫn có thể gặp.
- **Phiếu đã dựng** P-B46.

### HD-365 · 🟡 · Nơi chứa và «Sao chép từ…» dính thành một câu

- **Thiết kế** A26 HTML dòng 859: các phần của dòng dưới tên cách nhau bằng « · ».
- **App** Mở một bản sao, dưới tên ý là «Mùa gió chướng Sao chép từ «Ý chung»»: hai thẻ `small` nằm liền nhau, không dấu ngăn, không xuống dòng. (`VaultIdeas.svelte:603–605`)
- **Đề xuất** «Sao chép từ…» thành dòng riêng. Hàng 9 của P-F45 đang sửa đúng dòng này.
- **Phiếu đã dựng** P-F12.

### HD-366 · 🟡 · Ý chưa đặt tên: đầu hộp in lại cả ý

- **Thiết kế** A26 HTML dòng 620: «Ý tưởng › » rồi tên ý, một dòng.
- **App** Ý không có tên thì hộp lấy trọn dòng đầu của nội dung. Ý một đoạn 600 ký tự chiếm chín dòng, 162 px, ở cả ba hộp Dùng trong Truyện, Sao chép, Gắn nơi dùng. Ở 1100 × 700 hộp gần chạm hai mép cửa sổ. Tiêu đề cột đã cắt ở hai dòng.
- **Đề xuất** Cắt một dòng bằng «…», đủ chữ ở `title`. Đặt tên ý (hàng 9b của P-F45) chỉ đỡ khi tác giả chịu đặt.
- **Phiếu đã dựng** P-F12, P-E06.

### HD-367 · 🟡 · Kho chưa có Truyện: hai nút mờ mà không nói vì sao

- **Thiết kế** A1.1 dòng 88 (nút đoạn): mục tắt «mờ kèm lý do». P-F12 ca 4 và 8 cũng theo luật đó.
- **App** Kho rỗng, ghi ý đầu tiên: «Sao chép để dùng riêng…» và «Dùng trong Truyện…» mờ, không `title`, không câu nào cạnh nút. Hộp đã có sẵn câu «Chưa có Truyện nào.» nhưng không mở được để thấy. (`VaultSharing.svelte`, `disabled={!writable || !stories.length}`)
- **Đề xuất** Ẩn hai nút khi chưa có Truyện, hoặc cho mở hộp để hiện câu sẵn có.
- **Phiếu đã dựng** P-F12.

## Đã khớp

- **Hộp «Ghi ý» (P-F11):** con trỏ vào ô nội dung; Esc rồi mở lại còn chữ và có dòng «Đoạn ghi dở lúc trước»; Ctrl+Shift+I ở Thư viện mở đúng hộp, Ctrl+Enter lưu, ở nguyên trang và báo «Đã ghi ý vào Thư viện.».
- **Dùng chung (P-F12):** câu báo và Hoàn tác; hộp Thôi dùng nêu số chỗ còn gắn; ghi lỗi thì báo ngay trong hộp hoặc ngay dưới danh sách, kèm Thử lại; thôi dùng xong con trỏ về tiêu đề mục. Xem theo Truyện thì hàng ghi «Dùng chung».
- **Ba hộp chọn:** rộng 480 px, chỉ danh sách cuộn, nút chính luôn thấy ở cửa sổ cao 700 px; Esc trả con trỏ về nút đã mở. «Bản thảo ở Thư viện» đứng đầu, có dòng đầu của nháp.
- **Nợ hình** P-F12: mục Dùng chung, «Sao chép từ…», hàng ba nút, hộp chọn Truyện, hộp thôi dùng, dòng đầu của nháp đã xem trên Chromium; lệch ở HD-361 đến HD-367, còn lại khớp với hộp gắn có sẵn. P-F11: đã xem hộp ở Thư viện và trang Ý tưởng; chưa xem ở Timeline, Wiki, Cài đặt, Tìm kiếm. Cả hai còn Windows.
- **Có phiếu nhận, không ghi:** A26 nay là danh sách và trang đọc, «Nhóm theo», ba nút G, S, A (P-T25, P-E61); sao chép ý của Truyện (P-F38); tab Ý tưởng ở trang Truyện (P-F41); dấu × của hộp mất ở Tương phản cao (P-F42 hàng 2d).

## Mục cũ của màn này

Không mục nào đã sửa. P-F45 đang `san_sang`, chưa ai nhận.

- **Còn, đã chạy lại:**
  - HD-130 (đỏ): đổi vòng đời lỗi, ô hiện «Để sau» còn hàng vẫn «Mới»; «Gắn nơi dùng…» mờ, trong cột không có câu báo.
  - HD-131: Lưu trữ lỗi vẫn báo ở đầu danh sách, không báo trong cột.
  - HD-132: đổi bộ lọc, hàng đầu vẫn nhảy từ y 210 xuống 276.
  - HD-133: nút «Bỏ tag Nhân vật khỏi ý» vẫn rộng 184 px.
  - HD-134: ý một dòng vẫn in hai lần.
  - HD-135: Lưu trữ, Hoàn tác xong con trỏ vẫn về `body`.
  - HD-136: trống lần đầu vẫn hiện bộ lọc và hai nút «Ghi ý»; lỗi đọc vẫn là chữ trần. Phần «Ý tưởng tắt» chưa chạy lại.
  - HD-137: viền `textarea` vẫn là màu đường kẻ, nền ô vẫn xám trong hộp trắng.
  - HD-138: «Đóng chi tiết» vẫn 118 px, «Lưu trữ» vẫn 335 px.
- **Bỏ:** HD-139, để sau bản đầu (TL).
