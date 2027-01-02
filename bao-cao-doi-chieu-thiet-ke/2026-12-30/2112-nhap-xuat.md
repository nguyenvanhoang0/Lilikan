# Đối chiếu giao diện · Nhập gói, Xuất Markdown · 30/12/2026 21:12 (UTC+07:00)

- **Main** 2ee5105146ed12745214d87100eb43cceacf7e01
- **Chuẩn dùng** theo bản sao: B4 mục 4 đến 10 (HTML và bản chữ), A1.1 mục 6, A1.2 #120. A11 chỉ đọc các dòng nói về nhập, xuất. Canvas gốc không đọc được ở phiên này (không có công cụ đọc tương ứng). Canvas ở bản `1798632243-36ae`.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu.
  - Xuất Markdown thật `#/p/export-markdown`, mở từ Cài đặt › Dữ liệu và mở thẳng: ba phạm vi, 33 Chương, Truyện và Quyển không có Chương, kho trống, chỉ đọc, đang tải, đọc lỗi (Truyện; Quyển và Chương), tám mã lỗi khi xuất, thẻ đang chạy, thu gọn, xong, hỏng, hộp «Thay tệp cũ?», rời màn khi đang chạy.
  - Nhập gói mẫu `#/p/import-package`: xem trước, năm mục, 501 mục, «Áp cho tất cả», chạy, dừng, chạy lại, xong; trùng hết, chỉ có mục mới, có phần chưa hiểu; đang tải, chỉ đọc, bận, bị khóa.
  - Cỡ 1.440, 1.100, 840 px (nhập gói thêm 800 px); Sáng, Tối, Tương phản cao, không phải mọi tình huống ở mọi cỡ. Phím: Tab, Enter, Esc, mũi tên, chỗ focus về.
  - Hai ý chạm lõi (HD-256, HD-257) chạy thêm trên lõi thật ở Linux bằng chương trình tạm ngoài repo. Truyện, lỗi và gói năm trước là dữ liệu tôi đặt vào bộ mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; hộp chọn thư mục thật; Telex thật; các chủ đề Ngà, Đồng cỏ, Giấy ấm; màn mẫu `#/p/export-markdown-sample`; xuất một Chương từ ⋯ của Soạn thảo (thuộc màn Soạn thảo). Nhập gói chưa có trong app thật (P-E28).
- **Tóm tắt** Lệch đáng sửa nhất: Truyện hay Quyển chưa có Chương vẫn xuất được, app báo «Đã xuất 0 tệp» như đã xong. 🔴 0 · 🟠 4 · 🟡 6.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/transfer/`, trừ khi ghi khác. «B4», «A1.1», «A1.2» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/B4-Cai-dat.dc.html`. Phiếu đã dựng: P-B85 (hai màn mẫu), P-B97 (xuất thật), P-E56 (hỏi tiến độ, hủy). Phiếu tiếp theo: P-E28 (nhập thật), P-G29 (tên tệp), P-A90 (gói một Truyện, xuất khi chỉ đọc).

### HD-256 · 🟠 · Không có Chương nào vẫn báo «Đã xuất 0 tệp»

- **Thiết kế** B4 mục 6 chỉ vẽ «Đã xuất 25 tệp», chưa nói ca 0 Chương. A1.1 dòng 166: chỗ trống thì có câu nói chưa có gì.
- **App** Chọn Truyện chưa có Chương, phạm vi Truyện: nút Xuất sáng, chạy, rồi khung «Đã xuất 0 tệp» kèm thư mục, thẻ «Xong · 0 tệp». Phạm vi Quyển với «Quyển 3 · 0 Chương» cũng vậy. Điều kiện của nút chỉ hỏi đã có mục hay chưa (`ExportMarkdown.svelte:108`). Phạm vi Chương thì đúng: «Truyện này chưa có Chương.», nút mờ. Lõi thật trả `Done`, 0 mục; thư mục đích không có tệp nào.
- **Cách thấy lại** Tạo Truyện mới, vào Xuất Markdown, chọn Truyện đó, chọn thư mục, bấm Xuất.
- **Đề xuất** Truyện hoặc Quyển không có Chương thì hiện câu trống sẵn có và mờ nút. Nếu mọi Chương đang ở Lưu trữ thì nói đánh dấu ô «Gồm cả Chương đang ở Lưu trữ». P-G29 đang sửa câu báo của màn này, có thể thêm một ca.

### HD-257 · 🟠 · Thư mục đích mất: app nói tệp hỏng «hoặc không phải của Lilikan» và mời chọn tệp

- **Thiết kế** B4 dòng 262: «Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.», nút «Chọn lại nơi lưu…». Dòng 263 có câu riêng cho đường dẫn Windows không nhận, nút «Chọn thư mục khác…». Mục 10 còn ghi rõ câu chung của `io.unreadable` báo sai khi ổ bị rút.
- **App** Thẻ ghi «Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.», nút «Chọn tệp khác…», bấm vào thì mở hộp chọn **thư mục**. Với `input.invalid` không kèm lý do: «Có thông tin chưa hợp lệ. Xem lại các trường được đánh dấu.», không trường nào được đánh dấu, chỉ có «Đóng».
- **Vì sao** Lõi xuất không gắn lý do: `export_io` (`crates/lilikan-core/src/foundation/n1_vault/export/files.rs`) đi qua phép đổi lỗi chung, không qua `file_errors.rs` là nơi có `target_lost`, `path_rejected`. Chạy lõi thật với thư mục không còn: `io.unreadable`, không lý do. Bộ thử của màn đặt sẵn lý do nên không thấy.
- **Hại** App nhớ thư mục trong lần chạy. Rút USB rồi xuất lại thì tác giả đọc thấy như truyện bị hỏng.
- **Đề xuất** Đường xuất dùng cách phân loại của `file_errors.rs`. Ở màn xuất, câu dự phòng của `io.unreadable` nói về thư mục đích, nút «Chọn thư mục khác…». Nên thêm vào P-G29 vì phiếu đang sửa `n1_vault/export/`.

### HD-258 · 🟠 · Rời màn khi đang xuất: không nơi nào báo xong hay hỏng

- **Thiết kế** B4 dòng 232 và 250–254: một kiểu thẻ cho sao lưu, phục hồi, nhập, xuất, ở góc dưới phải vùng làm việc, thu gọn được vào thanh trạng thái.
- **App** Thẻ ghi «Bạn vẫn viết được trong lúc chạy.», nhưng sang Thư viện hay Cài đặt › Dữ liệu thì thẻ mất. Xuất xong lúc ở Thư viện: không có thông báo. Hỏng vì ổ đầy cũng không có gì, kể cả ở Cài đặt. Chỉ khi tự mở lại màn Xuất mới thấy «Lỗi».
- **Phiếu** P-B97 để thẻ dùng chung ở «Ngoài miền», chưa phiếu nào nhận sau đó. P-F42 Phần 2, hàng 2 làm ô ở góc dưới cho mọi màn, nhưng chỉ cho sao lưu.
- **Đề xuất** Ô của P-F42 nhận cả việc xuất. Bản nhỏ nhất: xong hoặc hỏng khi vắng mặt thì hiện thông báo nổi có nút mở lại màn. P-E28 sẽ cần cùng thứ này.

### HD-259 · 🟠 · Nhập gói: ngày không có năm nên gói năm ngoái trông như mới · nên sửa thiết kế

- **Thiết kế** B4 dòng 167–168 «355 · tạo 05/12 18:02» và dòng 193 «trong gói sửa 05/12» đều không có năm.
- **App** Đúng thiết kế (`labels.ts:11`). Đặt gói mẫu về 05/12/**2025**: màn vẫn ghi «tạo 05/12 18:02», «trong gói sửa 05/12», giống hệt gói năm nay.
- **Hại** Hai mốc sửa là căn cứ để chọn «Giữ trong kho» hay «Nhận từ gói». Hai ngày nữa là sang năm, mọi gói tháng 12 đều gặp. Bản cũ còn trong lịch sử nên chữ không mất.
- **Đề xuất** Khác năm hiện tại thì ghi đủ `05/12/2025`. Sửa B4, thêm một ca vào P-E28 trước khi có người nhận.

### HD-260 · 🟡 · «Mở thư mục» sau khi xuất: chưa phiếu nào nhận

- **Thiết kế** B4 dòng 228 và 240: là nút chính ở khung kết quả và ở thẻ.
- **App** Cả hai chỗ chỉ có «Đóng», đường dẫn là chữ thường. P-B51, P-B85, P-B97 đều hoãn vì chưa có lệnh; P-F42 chỉ gạt «Mở thư mục kho». Nay lõi Tauri đã có `vault_folder_show`, mở Explorer cho thư mục kho (`src-tauri/src/vault/desktop.rs`), nên phần còn thiếu nhỏ: một lệnh cho thư mục của lượt xuất.
- **Đề xuất** TL giao cho P-A90 (cùng khối Nhập và xuất) hoặc ghi rõ không thuộc bản đầu.

### HD-261 · 🟡 · Hủy hoặc Đóng thì về đầu trang Dữ liệu, mất chỗ đứng

- **Thiết kế** B4 mục 10: lối vào nằm ở khối «Nhập và xuất», cuối trang Dữ liệu. Tiêu đề khung nêu nơi đang đứng.
- **App** 18 Truyện: nút «Xuất Markdown…» ở chỗ cuộn 1.001 px. Bấm Hủy: trang về 0, nút ở y = 1.685, focus ở tiêu đề «Dữ liệu». Tiêu đề cửa sổ của màn xuất chỉ là «Lilikan», trong khi trang trước là «Cài đặt · Dữ liệu · Kho và sao lưu» (`app/src/app/App.svelte:479`). Esc không làm gì, chưa nằm trong HD-108.
- **Đề xuất** Trở lại đúng nút đã mở. Tiêu đề «Cài đặt · Dữ liệu · Xuất Markdown». Esc như Hủy khi không có việc đang chạy; làm cùng P-F33.

### HD-262 · 🟡 · Đang tải và đọc lỗi: màn mất khung, khối lỗi dính sát

- **Thiết kế** A1.1 dòng 167: đang tải vẫn giữ tiêu đề và khung. Dòng 171: Thử lại tại chỗ.
- **App** Đang đọc danh sách Truyện: chỉ một dòng «Đang tải…», không tiêu đề, không nút Hủy. Đọc lỗi: hộp lỗi và nút «Hủy» cách nhau 0 px, không tiêu đề (`ExportMarkdownView.svelte:137`). Đọc Quyển và Chương lỗi: hộp lỗi nổi, có bóng, dính 0 px dưới nút đoạn Phạm vi (`ExportMarkdown.svelte:234`). Cả hai nút «Thử lại» bấm xong thì focus về `body`.
- **Đề xuất** Giữ khung «Xuất Markdown» ở cả ba tình huống, hộp lỗi vào cột phải và cách 12 px như các hàng, đọc xong thì focus về ô Truyện. Thêm `transfer/` vào câu về đang tải của P-E79.

### HD-263 · 🟡 · Mở màn là nút Xuất mờ mà không nói thiếu gì

- **Thiết kế** B4 vẽ thư mục đã có sẵn, chưa vẽ lúc chưa chọn; nên bổ sung thiết kế.
- **App** «Chưa chọn» nằm trong khung như một giá trị, cùng màu chữ thường `rgb(32, 48, 42)`; nút Xuất mờ, không chú giải, không `aria-describedby`.
- **Đề xuất** «Chưa chọn» dùng màu chữ phụ; nút mờ có chú giải «Chọn thư mục đích trước».

### HD-264 · 🟡 · Nhập xong, khung vẫn ghi «5 mục cần bạn chọn»

- **Thiết kế** B4 mục 7 chỉ vẽ thẻ khi chạy và khi dừng, chưa có hình khi nhập xong.
- **App** Thẻ ghi «Xong · 15 mục», còn khung lớn vẫn là «Nhập gói · 5 mục cần bạn chọn» với bảng và nút Nhập mờ. Màn xuất thì đổi khung thành «Đã xuất 33 tệp». TL đã duyệt cách đếm và cách đóng thẻ (24/12), chưa nói tới khung.
- **Đề xuất** Xong thì khung thành «Đã nhập {n} mục», cũng là chỗ nêu các mục chưa xử lý mà P-E28 đòi. Thêm vào P-E28.

### HD-265 · 🟡 · Khung nằm trong trang mà có bóng

- **Thiết kế** A1.2 #120 (chốt 29/12): thẻ và khung trong bố cục chỉ có viền 1 px, bóng dành cho lớp nổi; bảng B4 có trong danh sách. HTML dòng 284: `.pane` chỉ có viền.
- **App** `Pane.svelte:44` dùng `--shadow-overlay`, đo được `0 18px 50px` và `0 2px 6px`, ở cả hai màn. Không thấy phiếu nào nhắc tệp này.
- **Đề xuất** Bỏ dòng `box-shadow`. P-E28 sửa cùng thư mục.

## Đã khớp

- **Xuất Markdown** Thứ tự và chữ của các hàng, tên phạm vi, dropdown có ô lọc từ 8 mục và gõ không dấu vẫn ra, câu trống của kho và của phạm vi Chương, danh sách tên trong hộp «Thay tệp cũ?» cùng «và 25 tệp nữa», Esc ở hộp về nút Xuất.
- **Nhập gói** Bốn số đếm, mặc định Giữ và Bỏ, «Áp cho tất cả» không đụng dòng xung đột, dòng không chép riêng được có lý do, Quay lại giữ khung và focus vào tiêu đề, «Không có gì mới», câu phần chưa hiểu, câu khi dừng.
- **Bảng lỗi** Ổ đầy, không có quyền, hết hạn chờ, chỉ đọc: đúng câu và nút theo phiếu.
- **Số đo** Khung 640 px, đệm 24 px (bảng 20 × 22, theo token), bo 14 px, viền 1 px; cột nhãn 128 px (bảng 130); cột chọn 330 px, ba lựa chọn một hàng ở mọi cỡ; thẻ 340 px. Không cuộn ngang trang ở 840 và 1.100 px. 501 mục: bảng cuộn riêng, hàng nút luôn thấy.
- **Bàn phím** Hai màn đi hết được bằng Tab; mũi tên trong nhóm bỏ qua lựa chọn bị chặn; focus ở lại thẻ khi việc đổi trạng thái, khi thu gọn và mở lại.
- **Tối và Tương phản cao** Lựa chọn đang chọn, khung và vòng focus đều phân biệt được.
- **Nợ hình đã xem trên Chromium** P-B97: biểu mẫu, kho trống, đang chạy, xong, hộp danh sách tên, thêm chủ đề Tối: khớp phiếu; đang tải và lỗi lệch ở HD-262, HD-257. Chưa xem trên WebView2 và ba chủ đề còn lại.

## Không ghi là lệch

- Số đầu tên tệp, Chương chưa tên: P-G29. Kho chỉ đọc không xuất được và câu «chưa sửa được»: P-A90, ca 13. Vào thẳng từ trang Truyện, Quyển: P-E82, P-E91.
- «Nhập gói…» chưa có ở Cài đặt, hai nút chọn gói: P-E28. «Nhập tệp…»: P-F66.
- Tên Truyện dài làm danh sách rộng hơn ô, lấn sang trái: HD-239, P-F42. Dải «Kho đang bận» nền hồng: HD-127, P-F42. Viền nút đoạn nhạt: HD-105, P-F33.
- Cỡ tiêu đề, cỡ số đếm, nút phụ có viền, thu gọn tại góc thẻ, phạm vi ban đầu là Truyện: «Chỗ lệch bản sao» của P-B85, P-B97.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
