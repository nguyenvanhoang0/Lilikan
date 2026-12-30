# Đối chiếu giao diện · Lưu trữ · 30/12/2026 20:13 (UTC+07:00)

- **Main** b7f677cf99aed8b561b095fe629ed2007aa9e32c
- **Chuẩn dùng** theo bản sao: A20 mục 1, 5, 7 đến 11; A1.1 mục 6; A1.2 #101, #119. F7 mục 1, 2 đọc bản chữ. Canvas gốc không đọc được ở phiên này: công cụ đọc có thể đòi hỏi người dùng trước, mà lượt này không có người ngồi máy. Canvas ở bản `1798632243-36ae`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Trang Lưu trữ thật `#/p/archive`: 12 mục đủ loại ở 1.440 px Sáng, 1.100 px Tối, 840 px Sáng; 60 mục ba trang; rỗng; không khớp; đang tải; lỗi đọc; chỉ đọc từ đầu và giữa chừng; Wiki, Timeline tắt; lỗi ghi; mục đã đổi ở nơi khác; Quyển chưa đặt tên. Tab Lưu trữ trong Thư viện: ca rỗng.
  - Hộp hỏi nơi khôi phục: hai lựa chọn, kho bận, hỏng ở bước hai.
  - Trang Quyển thật: ⋯ của Chương và Quyển, hai hộp Lưu trữ, khối «Quyển đang ở Lưu trữ», «Xem trong Lưu trữ», khôi phục.
  - Màn mẫu `archive-actions` (Quyển 2, Quyển 3) và `archive-sample`: hộp xem trước, Xóa Quyển, Lưu trữ cả Quyển, Xóa vĩnh viễn Truyện.
  - Phím: Tab, Enter, Esc, Shift+F10, Delete, Ctrl+Z, chỗ focus về. Tương phản chữ của trang ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Danh sách mục, lỗi và công cụ tắt là dữ liệu tôi đặt vào bộ lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật (chỉ đọc mã); gõ Telex thật; Tương phản cao; ô «Tình huống» của hai màn mẫu; hộp Lưu trữ từ trang Truyện (chỉ xem ở trang Quyển).
- **Tóm tắt** Lệch đáng sửa nhất: khôi phục bị lỗi khi đã cuộn xuống thì câu báo nằm ngoài khung nhìn, bấm nút mà như không có gì xảy ra. 🔴 0 · 🟠 3 · 🟡 6.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/archive/`, trừ khi ghi khác. «A20», «A1.1», «A1.2» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html`. Phiếu đã dựng: P-B80 (màn mẫu), P-E20 (trang thật), P-E33 (lưu trữ từ trang Quyển). Phiếu tiếp theo: P-F65 (đổi trang sang danh sách và trang đọc), P-A95 (Xóa Quyển).

### HD-247 · 🟠 · Khôi phục lỗi: câu báo ngoài khung nhìn

- **Thiết kế** A20 dòng 313: dải lỗi nêu mục chưa khôi phục được và «Thử lại» **tại chỗ**; A1.1 dòng 171 cũng vậy.
- **App** Dải «Chưa khôi phục được «Nháp 22». Kho đang bận…» đặt ở đầu trang (`VaultArchive.svelte:426`), không có thông báo nổi. Bấm Khôi phục ở hàng 22: dải nằm ở y = −760. Focus ở nguyên nút, hàng ở nguyên chỗ, nên tác giả thấy như nút không chạy. Ở 1.100 px chủ đề Tối, hàng 18: y = −723.
- **Cách thấy lại** 60 bản thảo ở Lưu trữ, đặt lỗi `db.busy` cho `vaultRestore`, cuộn xuống, bấm Khôi phục ở một hàng gần cuối trang.
- **Đề xuất** Như HD-241: báo ở thông báo nổi, kèm tên mục và «Thử lại». Bảng ca của P-F65 chỉ nói đọc lỗi, chưa có ghi lỗi; nên thêm một ca.

### HD-248 · 🟠 · Khôi phục cả Quyển không có Hoàn tác, dù lõi đã làm xong

- **Thiết kế** HTML dòng 800 và 878: khôi phục Quyển, và «Khôi phục cả Quyển 4 trước», đều có Hoàn tác. A20 dòng 303: Hoàn tác hiện khi lượt đó đảo được.
- **App** Cả ba đường (nút ở hàng Quyển, nút ở hàng đi cùng, hộp hỏi) chỉ báo «Đã khôi phục Quyển 4 · Nước rong về Mùa gió chướng.», không nút nào. `undoStep` chặn mọi lệnh có Quyển (`vault-restore.ts:110`), chú thích ghi là chờ P-A81.
- **Vì sao còn** P-A81 đã xong: lõi nhận `vault_archive` với Quyển kèm `undo_of_op_id` (`archive_commands.rs:111`). P-A81 dòng 88 ghi «gộp sau thì TL mở phiếu nhỏ» và P-E20 cũng để ở «Còn mở», nhưng tôi không thấy phiếu nào nhận.
- **Hại** Bấm nhầm Khôi phục ở Quyển 12 Chương: cả 12 Chương vào lại mạch truyện, số Chương phía sau đổi. Muốn trả lại phải sang trang Quyển lưu trữ lần nữa.
- **Đề xuất** Thêm vào P-F65. Đường hai bước (Quyển rồi Chương) phải đảo cả hai; chưa làm được thì giữ không có Hoàn tác riêng ở đường này.

### HD-249 · 🟠 · Hết thông báo là hết đường hoàn tác: Ctrl+Z và Lịch sử cấu trúc chưa phiếu nào nhận

- **Thiết kế** A1.2 #101 (chốt 22/12) và A20 mục 5: ngoài vùng gõ, Ctrl+Z hoàn tác lượt cấu trúc gần nhất của phạm vi đang đứng; qua phiên thì dùng bảng Lịch sử cấu trúc ở ⋯ của Truyện. #119 (29/12) vẫn giữ bảng này.
- **App** Ở trang Quyển, lưu trữ Chương 4 rồi bấm Ctrl+Z ngay khi thông báo còn hiện: không có gì xảy ra. Ở trang Lưu trữ, khôi phục rồi Ctrl+Z cũng vậy. Thông báo tắt sau khoảng 8 giây. Tìm trong `docs/phieu/`: chỉ các phiếu thiết kế (P-T13, P-T25) nhắc Lịch sử cấu trúc; P-B80 để ở «Không làm»; không phiếu nào làm.
- **Hại** Với lưu trữ thì còn trang Lưu trữ để lấy lại. Với dời Chương thì qua 8 giây là phải tự dời về.
- **Đề xuất** TL chọn: mở phiếu cho Ctrl+Z trong phiên trước, hoặc ghi rõ cả hai để sau bản đầu.

### HD-250 · 🟡 · «Xóa» và phím Delete của Chương bị bỏ rơi giữa hai phiếu

- **Thiết kế** A20 dòng 275 và 350, HTML dòng 571: ⋯ của Chương có «Xóa» đứng cuối sau vạch ngăn, phím Delete trên hàng cũng xóa. Xóa và Lưu trữ cùng đưa Chương vào Lưu trữ.
- **App** Trang Quyển thật: ⋯ có Mở, Dời…, Lên, Xuống, Lưu trữ; bấm Delete ở hàng không có gì. P-E33 dòng 55 giao Xóa Chương cho P-A95, nhưng P-A95 chỉ nói Xóa Quyển.
- **Đề xuất** Nên sửa thiết kế: hai lệnh cho cùng một kết quả, app chỉ có «Lưu trữ» rõ hơn. Bỏ «Xóa» ở ⋯ của Chương, và quyết định Delete có gọi Lưu trữ không. Nếu giữ thiết kế thì thêm một ca vào P-A95.

### HD-251 · 🟡 · Lưu trữ không nói gì đi kèm, khôi phục lại báo «và 2 mục đi kèm»

- **Thiết kế** HTML dòng 801 và 826: số mục đi kèm chỉ nêu khi có, và là cùng một con số ở cả hai đầu.
- **App** Chương 4 chỉ có bài chính và một phiên bản. Lưu trữ: «Đã lưu trữ Chương 4 · Lá thư.» Khôi phục: «Đã khôi phục Chương 4 · Lá thư **và 2 mục đi kèm** về Quyển 2, vị trí 4.» Hai «mục» đó là chính chữ của Chương. Lúc lưu trữ, số là 0 khi không có gì đáng kể (`live-archive.ts:161`); lúc khôi phục thì cộng cả bài chính và mọi phiên bản (`labels.ts:75`). Theo câu SQL của lõi (`archive_list.rs`, `ATTACHED`), số này tính cả bài chính, nên Chương có bài nào cũng bị.
- **Đề xuất** Dùng chung một phép đếm: chỉ nêu số khi Chương có ghi chú hoặc hơn một bản thảo.

### HD-252 · 🟡 · «Xem trong Lưu trữ» tô hàng nhưng focus ở khung trang

- **Thiết kế** A20 dòng 354 và 398: mục vừa thêm được chọn sẵn, bấm Khôi phục ngay, tổng hai thao tác.
- **App** Hàng được tô và đứng đầu, nhưng focus ở khung bao cả trang. Phải Tab qua ô tìm, hai ô lọc rồi mới tới nút Khôi phục: 4 lần Tab, chưa kể hai điều khiển của Danh mục màn.
- **Đề xuất** Đưa focus vào mục được tô. Thêm vào P-F65, hoặc P-F40 vì phiếu này đang sửa việc cuộn tới đúng hàng.

### HD-253 · 🟡 · Gõ đúng tên đang hiện mà không ra; P-F65 sẽ bỏ ô lọc

- **Thiết kế** A20 dòng 56: «Tìm theo tên, loại, Truyện». HTML dòng 794 so cả ba.
- **App** Chỉ so tên đã lưu (`archive.ts:530`). Hàng hiện «Quyển 4 · Nước rong» nhưng gõ «Quyển 4» thì «Không có mục khớp bộ lọc.», vì số Quyển không nằm trong tên; «Chương 35» thì ra. «Hồ sơ Wiki» và «Chợ nổi» (tên Truyện) cũng không ra.
- **Hại** Nay còn hai ô lọc Loại, Truyện để thay. P-F65 dòng 51 bỏ ô lọc, còn dòng 52 chỉ nói ô tìm khớp tên và dòng đầu: làm đúng phiếu thì mất cách tìm theo loại và Truyện.
- **Đề xuất** Ghi vào P-F65: ô tìm khớp tên như đang hiện, loại và Truyện.

### HD-254 · 🟡 · Công cụ tắt: «vẫn còn trong kho» đứng ngay trên «Chưa có mục nào»

- **Thiết kế** A1.1 dòng 173: một dòng chỉ chỗ bật lại ở Công cụ và kiểm tra.
- **App** Lưu trữ chỉ có hồ sơ, Wiki tắt: dải ghi «Đang tắt: Wiki. Mục của công cụ này không hiện ở đây nhưng vẫn còn trong kho.», ngay dưới là «Chưa có mục nào trong Lưu trữ.» (`VaultArchive.svelte:441`). Dải không có nút hay lời chỉ chỗ bật.
- **Đề xuất** Như HD-243: thêm nút mở Bộ công cụ; khi chỉ còn mục bị ẩn thì đổi câu, ví dụ «Không có mục nào đang hiện.» P-F65 mới nhận nút này cho Arc.

### HD-255 · 🟡 · Bốn chỗ bấm xong focus về `body`

- **Thiết kế** A20 mục 10 (dòng 380 đến 389): mỗi thao tác đều có chỗ focus tới.
- **App** «Thử lại» khi đọc lỗi; «Bỏ lọc» ở thanh lọc; «Bỏ lọc» ở khối không khớp; khôi phục mà lõi báo kho chỉ đọc giữa chừng (nút vừa bấm bị mờ, chỉ có dải ở đầu trang).
- **Đề xuất** Đọc lại hoặc bỏ lọc xong thì về ô tìm; chỉ đọc thì về dải báo. Thêm vào P-F65.

## Đã khớp

- **Câu chữ** Lần đầu, không khớp lọc, số mục «0 / 12 mục», hộp «Khôi phục … về đâu?», hộp Xóa Quyển, tên các nút chính («Lưu trữ 10 mục», «Xóa vĩnh viễn 26 mục»): đúng A20, trừ chỗ lệch phiếu đã ghi.
- **Khôi phục** Mục về chỗ cũ, focus sang hàng kế, giữ ô tìm; Hoàn tác thì hàng và focus về đúng chỗ. Mục đã đổi ở nơi khác: báo và đọc lại.
- **Hộp hỏi** Hỏng ở bước hai thì báo đúng Quyển đã về, Chương còn ở Lưu trữ. Kho bận thì báo ngay trong hộp, có «Thử lại».
- **Phím và focus của hộp** Hộp mở vào «Hủy», Esc về nút đã mở, Tab đi vòng trong hộp. Shift+F10, chuột phải và ⋯ mở cùng menu ở màn mẫu.
- **Xóa vĩnh viễn Truyện (mẫu)** Gõ tên không dấu thì nút mở khóa.
- **Số đo** Hộp rộng 560 px như phiếu; nút 30 px; ô tìm 280 px; không cuộn ngang trang ở 1.440 và 840 px.
- **Tương phản** Không chữ nào của trang dưới 4,5 : 1 ở năm chủ đề (không tính nút mờ).
- **Nợ hình đã xem trên Chromium** P-E20: thường, rỗng, chỉ đọc, đang tìm, hộp hỏi, thanh trang, 1.100 px, năm chủ đề: khớp phiếu; lỗi ghi lệch ở HD-247. P-B80: trang Lưu trữ, trang Quyển, các hộp ở Sáng và một phần ở Tối: khớp phiếu; các tình huống của màn mẫu chưa xem. P-E33: ⋯ trang Quyển, nút ở dòng bản thảo, hộp Chương, hộp Quyển, khối «Quyển đang ở Lưu trữ»: khớp; Quyển trống, đang tải, lỗi trong hộp chưa xem. Cả ba chưa xem trên WebView2.

## Không ghi là lệch

- Danh sách và trang đọc, nhóm theo ngày, loại, Truyện, bỏ phân trang, bỏ cột, đọc chữ, dòng đầu của mục chưa tên, Arc (nay là «Loại khác», không có nút): P-F65, P-G30. Cột tên chỉ còn 28 px ở 840 px và hàng đầu không về đỉnh khi sang trang sẽ hết theo P-F65.
- Không có Xóa vĩnh viễn trên kho thật: chờ chủ dự án (Kế hoạch đợt 5 và 6). Hàng Truyện: P-G31.
- Tab Lưu trữ đứng trước Timeline, số đếm trên tab: HD-06, P-E73.
- Câu «chuyển sang Neo cần gắn lại» ở hai hộp: P-A95. «Hoàn tác không đưa chúng về lại Quyển»: P-G33.
- Đang tải chỉ có một dòng chữ, không `aria-busy`: cùng loại HD-235, HD-244. P-E79 có `archive/` trong phạm vi nhưng chưa kể màn này ở câu về `aria-busy`; TL thêm một chữ là đủ.
- Kho bận trong hộp: «Thử lại» và «Khôi phục» làm cùng một việc. Không gây hại.
- Câu của dải chỉ đọc là câu dùng chung; màu dải: P-F42.

## Mục cũ của màn này

Chưa có, đây là lượt đầu. Liên quan: HD-06 (P-E73) còn, xem ở trên; HD-69 (P-F20, P-F40) không thử lại ở lượt này.
