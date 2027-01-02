# Đối chiếu giao diện · Viết tiếp và thanh trạng thái (lượt ba) · 01/01/2027 16:11 (UTC+07:00)

- **Main** 7d35f5ad5c78612c7534a0aa790af4805b252e3d
- **Chuẩn dùng** theo bản sao: A24 mục 5, 6; A0 thanh trạng thái; A1.1 mục 3 và bảng câu lỗi; B1; A1.2 #54, #96 và hàng «Khối Viết tiếp». Canvas gốc không đọc ở phiên chạy tự động này.
- **Vì sao soát lại** từ lượt 31/12 09:11, P-F20 (dải báo, thanh, thẻ), P-E73 (thẻ thành một dòng ở đầu Thư viện), P-F01, P-F63 (thanh sát mép) đã gộp.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ và chủ đề: 1440 × 900 Sáng, 1100 × 900 Tối; thanh thêm ở 840 px và ở Ngà, Đồng cỏ, Giấy ấm 1100 px; Tương phản cao giả lập (`forced-colors`) nền sáng và nền tối.
  - Đầu Thư viện: có điểm, đang đọc, đọc lỗi rồi «Thử lại», bấm «Viết tiếp» gặp lỗi, điểm lấy từ khung chính, bản thảo chưa đặt tên, tên 118 ký tự, Chương đã vào Lưu trữ, máy chưa có điểm, kho chỉ đọc.
  - Dải báo: đủ bảy ca; hai ca có gõ thêm rồi lưu.
  - Thanh: đang sửa, đã lưu, đang thử lại, sao lưu lỗi, sao lưu tạm dừng, hai khung tên dài, tab trống, tab Hành trình viết, kho chỉ đọc. Đã mở menu chọn mục, ⋯, hộp «Không thấy thư mục kho».
  - Bàn phím: F6 đủ vòng, Tab trong thanh, Enter và Esc ở các menu và hộp trên.
- **Cách dựng tình huống** lưu lỗi, sao lưu lỗi, mất điểm dùng móc lỗi của bộ lệnh mẫu; sao lưu tạm dừng dùng `?backup-missing=workspace`. Không phải lõi thật.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; Telex, VNI; câu lưu lỗi khi đã thôi thử; mục Cần xử lý và Mục tiêu hôm nay khi có số; Cài đặt › Giao diện không mở lại.
- **Tóm tắt** Lệch đáng sửa nhất: bấm «Viết tiếp» ở Thư viện lúc kho bận thì mất focus, Tab bỏ qua «Thử lại», mà «Thử lại» cũng không mở bài. 🔴 0 · 🟠 0 · 🟡 3. Sáu mục cũ đã sửa xong, sáu mục còn, trong đó hai mục chờ chủ dự án.

## Sai lệch

Mục nào cũng thấy ở hai lần mở app riêng.

### HD-476 · 🟡 · Bấm «Viết tiếp» gặp lỗi: mất focus, «Thử lại» không mở bài

- **Thiết kế** A1.1 bản chữ dòng 171: «Kho đang bận. Thử lại sau giây lát.» và Thử lại tại chỗ. A24 dòng 261: bấm Viết tiếp thì con trỏ ở đoạn đang viết. A1.2 dòng 138, B1 dòng 6: chỗ này là một dòng dưới tiêu đề. Bản sao chưa vẽ ca lỗi của dòng đó.
- **App** Đang đứng ở nút «Viết tiếp», Enter, lượt đọc điểm trả `db.busy`:
  - Nút «Viết tiếp» biến mất, focus về `body`. Tab kế tiếp tới «+ Tạo nháp», bỏ qua «Thử lại» ở phía trên.
  - Bấm «Thử lại» thì chỉ đọc lại điểm: vẫn ở Thư viện, phải bấm «Viết tiếp» lần nữa.
  - Thẻ lỗi cao 92 px đẩy tiêu đề khu Truyện từ y 190 xuống 260; cùng loại HD-455.
- **Vì sao** (đọc mã) `open()` ở `app/src/app/LiveResumeCard.svelte:158` gán thẳng `error` (dòng 164). P-F20 hàng 6 chỉ giữ focus trong `show()`, tức khi đọc xong.
- **Cách thấy lại** Ở Thư viện có điểm viết tiếp, đặt lỗi `db.busy` cho lượt `edResumeGet` kế tiếp, Tab tới «Viết tiếp», Enter, rồi Tab.
- **Đề xuất** Mở lỗi thì focus sang «Thử lại»; «Thử lại» đó gọi lại việc mở. Lỗi đứng cùng dòng với «Viết tiếp» thì Kệ không nhảy. Nên vào P-F94 hàng 6: hàng đó mới kể ca chỗ viết vừa vào Lưu trữ.
- **Phiếu đã dựng** P-E26, P-E73, P-F20.

### HD-477 · 🟡 · Tương phản cao: chấm «đã lưu» và ô vuông báo lỗi mất hẳn

- **Thiết kế** A1.1 mục 3: ba sắc thái khác nhau bằng hình: chấm đặc là ổn, vòng rỗng là chờ, ô vuông và chữ đậm là lỗi. A1.2 dòng 243: Tương phản cao của Windows thì thanh dùng màu hệ thống.
- **App** Dấu vẽ bằng nền nên nhận đúng màu nền thanh: trắng trên trắng, hoặc đen trên đen ở nền tối. Còn lại khoảng trống 8 px. Mất ở «Đã lưu trên máy», «Chưa lưu được…» và «Sao lưu lỗi». Vòng rỗng của «Đang sửa» vẽ bằng viền nên vẫn thấy. Lỗi còn nhận ra nhờ chữ đậm (`StatusItem.svelte` phần `i`, `StatusBar.svelte` phần `.save i`).
- **Cách thấy lại** Bật `forced-colors: active`, mở một Chương, nhìn đầu thanh; cho một lượt sao lưu lỗi, nhìn cuối thanh.
- **Đề xuất** Khi `forced-colors` thì dấu dùng `CanvasText`. Nên vào P-F42, cạnh hàng 2i và 2l: hai hàng đó sửa cùng lỗi ở tab và ở thẻ sao lưu nhưng chưa kể thanh trạng thái.
- **Phiếu đã dựng** P-B76, P-F20.

### HD-478 · 🟡 · Tên Chương dài thì mất câu «chỗ viết trước không còn mở được»

- **Thiết kế** A24 mục 5: điểm hỏng thì nêu lối dự phòng. B1 chỉ vẽ dòng ngắn. P-E70 và P-E73 đã thêm câu ghi chú vào dòng này.
- **App** Câu ghi chú đứng cuối dòng và bị cắt trước tiên. Tên 118 ký tự: cả dòng cần 1.165 px, có 887 px (cửa sổ 1440) và 547 px (cửa sổ 1100), không còn chữ nào của câu ghi chú. Chú giải chỉ ghi «v1 · sửa 09:05 1/1/27». Tác giả không biết nút «Viết tiếp» sắp mở bài khác chỗ viết lần trước, tới khi dải ở Soạn thảo nói.
- **Sắp gặp nhiều hơn** P-F97 hàng 9 thêm tên Truyện vào dòng. Thử chèn «Mùa gió chướng» trước «Chương 1 · Cầu Bến Gió» ở cửa sổ 1100: dòng cần 601 đến 630 px trên 547 px, nên tên thường cũng mất phần cuối câu.
- **Cách thấy lại** Cho `edResumeGet` trả `point_source: "main_pane"`, mở Thư viện ở 1100 px với một tên Chương dài.
- **Đề xuất** Câu ghi chú giữ đủ chữ, tên Chương co trước; hoặc câu ghi chú xuống dòng riêng. Nên ghi thêm vào P-F97 hàng 9.
- **Phiếu đã dựng** P-E70, P-E73.

## Đã khớp

- **Dải báo:** đủ bảy ca đúng câu ở `vi.json`; ca Chương đã vào Lưu trữ có «Xem trong Lưu trữ». Mở lại app thì con trỏ ở vùng viết. Lưu xong thì dải hết.
- **Đầu Thư viện:** một dòng dưới tiêu đề, «Viết tiếp» là nút chính, cùng hàng với «Tạo nháp» như B1. Enter mở đúng bài, con trỏ ở vùng viết. Lúc vào trang dòng hiện cùng lúc với Kệ, không thấy nhảy (đo từng khung hình, hai cỡ); chỉ khi lượt đọc điểm chậm thì Kệ mới dời 22 px.
- **Chương đã vào Lưu trữ:** «Chương 1 · Bến đợi đã vào Lưu trữ» kèm nút; «Tạo nháp» thành nút chính. Nút mở trang Lưu trữ riêng, không phải tab của Thư viện: đã có P-F97 hàng 7.
- **Thanh:** cao 34 px, sát mép trái, phải và đáy ở cả hai cỡ. Thứ tự mục đúng A0. Đang chờ là vòng rỗng, lỗi là ô vuông và chữ đậm 600, ổn là chấm đặc.
- **Hai khung tên dài:** tên ghi một lần, cắt bằng «…», chú giải đủ tên. 1440 đủ tám mục; 1100 chỉ «Lần sao lưu» vào ⋯; 840 còn Quyền sửa, Số tiếng, Phiên bản. Dòng không có việc trong ⋯ thì mờ; Esc trả focus về ⋯.
- **Bàn phím:** F6 đi cột công cụ, thanh, thanh điều hướng, tab, thanh định dạng, vùng viết. «Thử lại» khi lưu lỗi xong thì con trỏ về vùng viết.
- **Kho chỉ đọc:** «Viết tiếp» vẫn bấm được, «Tạo nháp» mờ, menu chọn mục mờ cả mười dòng.
- **Nợ hình đã xem** (Chromium, chưa thay lượt duyệt trên Windows): P-F20: ba hình dấu, tên bị cắt, dòng mờ trong ⋯, nút ở dải, dòng đã vào Lưu trữ đều khớp phiếu ở Sáng và Tối; cỡ Gọn chưa xem; Tương phản cao lệch HD-477. P-E73: hàng tiêu đề khớp B1, phần Kệ thuộc lượt Thư viện.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** phiên bản đã cất không có nút ở dải, khác A24 (P-F20 ca 10); thứ tự gấp mục (TL chốt khi đóng P-F20); dòng «Viết tiếp» thiếu tên Truyện (HD-453, P-F97); focus ở `body` khi mở lại ở kho chỉ đọc (HD-471, P-F91).

## Mục cũ của màn này

- **Đã sửa:** HD-68, HD-69, HD-70, HD-73, HD-75 (P-F20); HD-74 (P-F01, P-F63): thanh từ x 160 tới mép phải cửa sổ.
- **Sửa thêm một phần, HD-72:** dòng không có việc trong ⋯ nay mờ. Còn «Đoạn 1 / 1» chưa mở Mục lục như A0 dòng 4484. P-F72 đã gộp vào P-E85 Phần 2, phần đó chưa nhắc nối từ thanh.
- **Còn, đã có phiếu:** HD-331 (P-F91 hàng 7), HD-332 (P-F79 hàng 4b, #1724 đang mở), HD-333 (P-F42 hàng 6e). Với HD-331: tab trống cũng vậy, thanh ghi «Khung Chính ở: Bến đợi · 3 tiếng · Đoạn 1 / 1 · v1 · bản chính» trong khi trước mắt là hai khung trống. Hàng 7 mới kể tab là một màn, nên kể thêm tab trống.
- **Còn, chờ chủ dự án:** HD-71: Thư viện và Tìm kiếm vẫn không có thanh; kho mất thư mục, bấm «Để sau, vẫn viết» rồi thì Thư viện không có chữ nào nói sao lưu đang tạm dừng. HD-76: đọc mã, khóa của thanh vẫn chỉ có `ui.status_items`.
