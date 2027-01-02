# Đối chiếu giao diện · Ý tưởng (lượt ba) · 02/01/2027 00:12 (UTC+07:00)

- **Main** eda8587eefcb495a2e4be1d69d0134a346076a8d
- **Chuẩn dùng** theo bản sao: A26 mục 1, 4, 6, 7 (bản `1798614438-7b78`), B5 bảng «Trạng thái», A1.1 dòng 167, 170. Canvas gốc nay ở `1798811808-2416`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu, 121 ý. Trọng tâm là phần mới từ lượt trước: tìm bằng vài từ rời (P-G02), nhớ danh sách và bộ lọc (P-E79), «Mở Timeline» (P-F27), hỏi trước khi bỏ tên tag đang gõ (P-F25), chữ của ô «Nội dung» (P-E57).
  - `#/p/ideas` ở 1440 × 900 và 1100 × 900; tab Ý tưởng của Thư viện ở 1440 × 900. Sáng và Tối có xem ảnh; Ngà, Đồng cỏ, Giấy ấm chỉ chụp, không đo.
  - Hộp và menu: Ghi ý, Gắn nơi dùng, Dùng trong Truyện, Sao chép, Tạo tag, Quản lý tag, ⋯ của nơi dùng, ô «Nơi dùng».
  - Tình huống: kho rỗng, kho chỉ đọc có ý đang mở (lượt trước chưa xem được), đọc lỗi, đang đọc, chỉ mục đang cập nhật khi có và khi không có kết quả, quay lại sau khi rời trang, lỗi đọc lúc quay lại.
- **Chưa xem** Windows/WebView2; Telex thật; lõi thật, nên nhịp chỉ mục là giả lập ở cầu mẫu; Ý tưởng tắt; Tương phản cao (không đổi mã hai hộp chọn từ lượt trước).
- **Tóm tắt** Đáng sửa nhất: chỉ mục đang cập nhật mà vẫn có kết quả thì câu báo nằm dưới cả danh sách, ngoài khung nhìn (HD-511). 🔴 0 · 🟠 1 · 🟡 1. Mục cũ gần như còn nguyên, kể cả HD-130 (đỏ): P-F45 `san_sang`, chưa ai nhận.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/ideas/` nếu không ghi khác. Mỗi mục thấy ở ít nhất hai lần mở màn.

### HD-511 · 🟠 · Chỉ mục đang cập nhật: câu báo nằm dưới danh sách, ngoài khung nhìn

- **Thiết kế** A26 không vẽ tình huống này (P-G02 đã ghi ở Chỗ lệch). B5, bảng «Trạng thái» dòng 95, và HTML dòng 800: băng **trên** kết quả, «Kết quả có thể chưa có thay đổi vừa lưu; danh sách tự làm mới khi xong.» Trang Tìm kiếm đã làm đúng vậy (`app/src/lib/features/search/SearchPage.svelte:1058`). Nợ hình P-G02 cũng ghi dòng này ở «trên danh sách».
- **App** Gõ «sông», có 24 hàng đầu: «Đang cập nhật tìm kiếm…» ở y = 1.576 trong cửa sổ cao 900 px, cả ở 1440 và 1100. Ở tab của Thư viện, câu báo cách ô tìm 1.399 px. Trên khung nhìn không có dấu gì: danh sách còn thiếu trông như đã đủ. Không có kết quả nào thì câu báo ở đúng chỗ. (`VaultIdeas.svelte`, khối `reading()` đặt sau danh sách.) P-E79 dời khối này xuống dưới để danh sách không nhảy; lý do đó đúng cho «Đang đọc…», còn câu này nói về độ tin của kết quả.
- **Tác giả gặp** vừa sửa một ý rồi tìm nó, không thấy trong các hàng đầu, dễ tin là ý đã mất.
- **Cách thấy lại** Trong cầu mẫu, đặt lỗi giả `ideaList` với `patch: { index_updating: true }` như `app/tests/ideas-live.spec.js:553` nhưng giữ nguyên `items`, rồi gõ tìm.
- **Đề xuất** Đặt câu báo ngay trên danh sách, ở chỗ đã chừa sẵn để hàng không nhảy, ví dụ cùng dòng với ô tìm hoặc dòng tiêu đề cột; dùng cùng ý với băng của Tìm kiếm. Nên vào P-F94 hàng 9, vì hàng đó đang sửa nhịp đọc lại của đúng tình huống này.
- **Phiếu đã dựng** P-G02, P-E79.

### HD-512 · 🟡 · Kho chỉ đọc: trang Ý tưởng không có dải báo, «Ghi ý» mờ không lý do

- **Thiết kế** A26 HTML dòng 601: kho chỉ đọc thì dải «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» đứng đầu tab Ý tưởng, trên cả ô tìm. A1.1 dòng 170 cũng vậy.
- **App** `#/p/ideas` với `?vault=read-only`, chưa mở ý nào: không có câu nào về chỉ đọc; «Ghi ý» mờ, không `title`. Mở một ý thì mới có câu đó, là chữ trần trong cột, không phải dải. Ở Thư viện thì có dải đầu trang, nhưng cuộn tới tab thì dải nằm phía trên 858 px ngoài khung nhìn, và mở ý ra lại có câu thứ hai. Ctrl+Shift+I thì báo đúng câu. (`VaultIdeas.svelte`, `captureButton` và `{#if readonly}<p>`)
- **Cách thấy lại** Mở `/?vault=read-only#/p/ideas`; trang này mở từ «Tìm trong Ý tưởng» ở Tìm kiếm.
- **Đề xuất** Trang riêng: một dải `ViewStateNotice` ở đầu, bỏ câu trong cột. Trong tab của Thư viện: theo một dải như P-F97 hàng 8, hàng đó mới kể Lưu trữ, Wiki, Timeline, nên thêm Ý tưởng. Phần trang riêng nên vào P-F45 hàng 7.
- **Phiếu đã dựng** P-B46.

## Đã khớp

- **Tìm bằng vài từ rời (P-G02):** «thư ông Sáu» ra đúng ý; không có kết quả mà chỉ mục đang cập nhật thì không nói «Không có mục khớp».
- **Ô «Nơi dùng»:** «Chưa sử dụng» đứng ngay sau «Mọi nơi dùng», có ✓ ở mục đang chọn, đọc rõ ở chủ đề Tối.
- **Quay lại trang (P-E79, A26 dòng 376):** giữ ô tìm, bốn bộ lọc, 48 hàng đã tải, ý đang mở và chỗ cuộn. Đổi tab trong Thư viện cũng giữ bộ lọc. Lỗi đọc lúc quay lại thì danh sách cũ còn nguyên.
- **Nơi dùng (P-F27):** ⋯ của cảnh có «Mở Timeline», mở đúng Truyện; ⋯ của Chương có «Mở nơi dùng»; vạch ngăn trước «Gỡ nơi dùng này». Chưa cuộn tới cảnh là chỗ lệch phiếu đã ghi.
- **Tên tag đang gõ (P-F25):** đổi màn thì hỏi, con trỏ ở «Ở lại».
- **Số ở tab:** ghi ý 121 → 122, lưu trữ thì trừ một, khớp với «122 ý» dưới danh sách.
- **Nợ hình P-G02:** lựa chọn «Chưa sử dụng» đã xem ở 1440 × 900, Sáng và Tối, khớp kiểu ô chọn chung; dòng «Đang cập nhật tìm kiếm…» lệch chỗ (HD-511). Còn 1.100 px của ô chọn, các chủ đề khác và Windows.
- **Có phiếu nhận, không ghi:** danh sách và trang đọc, «Nhóm theo», G, S, A (P-T25, P-E61); tab Ý tưởng ở trang Truyện (P-F41); nhịp đọc lại khi chỉ mục đang dựng (P-F94 hàng 9).
- **Nhắc cho P-E82:** khi Truyện đang chọn ở «Phạm vi» không còn trong Thư viện, quay lại trang thì ô ghi «Phạm vi: Chưa chọn» và danh sách báo không khớp. Hôm nay app chưa có lệnh lưu trữ Truyện nên tác giả chưa gặp; có ⋯ của Truyện thì sẽ gặp.

## Mục cũ của màn này

- **Còn, đã chạy lại:**
  - HD-130 (đỏ): đổi vòng đời lỗi, ô hiện «Để sau» còn hàng vẫn «Mới»; «Gắn nơi dùng…» mờ; trong cột không có câu báo.
  - HD-131: Lưu trữ lỗi vẫn báo ở đầu danh sách, không báo trong cột. Lỗi đọc lúc quay lại trang đã cuộn cũng nằm ngoài khung nhìn.
  - HD-132: **phần nhảy 66 px đã sửa** (P-E79), hàng đầu đứng yên ở y 210. Hàng cũ vẫn rõ, vẫn bấm được, không `aria-busy`; «Đang đọc ý tưởng…» nay ở dưới danh sách (y 2.817 khi có 48 hàng), nên trên khung nhìn không có dấu đang đọc. P-F45 hàng 3 nên bỏ vế «chèn dòng», giữ phần còn lại.
  - HD-133 (nút bỏ tag 184 px), HD-134 (một câu in hai lần), HD-135 (Lưu trữ xong con trỏ về `body`), HD-136 (trống lần đầu còn bốn bộ lọc, hai nút «Ghi ý»), HD-137 (viền và nền ô), HD-138 («Đóng chi tiết» 118 px, «Lưu trữ» 335 px).
  - HD-361 (↓ và Enter ở hộp «Dùng trong Truyện»), HD-363 (nút 191 px), HD-364 (ô «Vòng đời» 24 px), HD-365 (nơi chứa dính «Sao chép từ…»), HD-367 (hai nút mờ không lý do).
- **Chưa chạy lại đủ:** HD-362, HD-366. Mã của hai hộp chọn không đổi từ lượt trước.
- **Bỏ:** HD-139, để sau bản đầu (TL).
- HD-510 (màn Cài đặt soạn thảo): TL đã nhận ở P-F94 hàng 1b, đã chép vào sổ.
