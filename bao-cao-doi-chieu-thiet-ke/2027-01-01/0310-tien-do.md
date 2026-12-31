# Đối chiếu giao diện · Tiến độ và Ghi lần đăng · 01/01/2027 03:10 (UTC+07:00) · lượt hai

- **Main** 06653ba09e9b175ba970f2bf23ae93cfbc376a7f
- **Chuẩn dùng** theo bản sao `1798614438-7b78`: A26 mục 1, 4, 6, 7. Canvas gốc không đọc được nội dung ở phiên này (công cụ đòi người dùng cho phép); canvas nay ở bản `1798709977-b9b2`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu. Lượt này xem màn khi là **tab của trang Truyện** (P-F18, mới từ lượt trước).
  - Theo Chương, Kho sẵn sàng, Lần đăng ở 1.440 px Sáng, 1.100 px Tối và Tương phản cao (giả lập `forced-colors`); phần chi tiết của hàng ở Kho và Lần đăng; ba nơi đăng, tên nơi và tên Chương dài ở 1.100 px.
  - Chưa có, có một, hai, ba nơi đăng; chưa có Chương; đang tải; đọc lỗi; ghi lỗi; kho chỉ đọc; Đăng kỳ tắt; chín tình huống của màn mẫu ở Tối.
  - Hộp Ghi lần đăng (Sáng, Tối, Tương phản cao), Thêm nơi đăng, Xác nhận sẵn sàng đăng; menu ⋯; ô lọc; ngày thiếu năm; ghi hai lần liền; đổi tab lúc còn thông báo và lúc còn dải lỗi; Lùi, Tiến, tải lại.
  - Lối vào từ Soạn thảo: Bảng lệnh, Mở nhanh, menu «Tab mới». Tương phản chữ ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - 24 và 60 Chương, lần đăng, lỗi là dữ liệu thay vào lệnh mẫu trong trình duyệt, không sửa repo.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; hộp Bổ sung bản và Bỏ, Thu hồi sẵn sàng (lượt trước đã xem, mã không đổi); 840 px.
- **Tóm tắt** Lệch đáng sửa nhất: ghi lần đăng bị lỗi khi đã cuộn xuống thì hàng lặng lẽ trở lại như cũ, câu báo nằm ngoài khung nhìn. 🔴 0 · 🟠 2 · 🟡 3.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/progress/` nếu không ghi khác. «A26» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html`. Phiếu đã dựng: P-B73, P-E09, P-F18. Phiếu tiếp theo: P-F57 (sẵn sàng, chưa ai nhận), nhận cả phần đổi sang danh sách và trang đọc.

### HD-424 · 🟠 · Ghi lỗi khi đã cuộn xuống: hàng trở lại như cũ mà không thấy câu báo

- **Thiết kế** A26 dòng 416 (Ghi lần đăng: «Toast có Hoàn tác; hàng mới ở Lần đăng»). Chưa vẽ ca ghi lỗi của màn này; cùng loại với HD-131, HD-227, HD-241, HD-247 mà TL đã nhận ở các màn khác.
- **App** 24 Chương, 1.440 × 900, cuộn tới Chương 10, ghi lần đăng:
  - Thông báo ghi «Đã ghi lần đăng Chương 10…», hàng ghi «Đã đăng · Đang ghi».
  - Khoảng 8 giây sau lệnh mới gửi và bị từ chối. Hàng về «Sẵn sàng đăng», thông báo đã tắt. Dải lỗi nằm ở y từ −171 đến −117 px, trên khung nhìn 117 px. Trên màn không còn dấu gì.
  - Trong lúc dải còn, mọi lệnh ghi ở các hàng khác đều mờ, không nói vì sao.
- **Hại** Tác giả vừa đọc «Đã ghi», tưởng xong và rời đi. Chỉ trình đọc màn hình nghe được câu lỗi.
- **Vì sao** `ProgressPage.svelte:714` vẽ dải ở đầu danh sách; không có gì ở hàng hay ở thông báo.
- **Cách thấy lại** Cho `pubRecordAdd` lỗi `conflict.state`, ghi từ một hàng ở giữa danh sách, chờ thông báo tắt.
- **Đề xuất** Hàng bị lỗi giữ dấu «Chưa ghi được» kèm «Thử lại» hoặc «Tiếp tục», hoặc báo lỗi bằng thông báo nổi. P-F57 ca 6 chỉ nói «theo hàng gửi của P-E09»: thêm một câu về chỗ hiện. Khung danh sách mới cuộn riêng nên có thể đỡ, nhưng phiếu chưa nói dải đứng ngoài phần cuộn.

### HD-425 · 🟠 · Rời tab Tiến độ rồi về thì mất mục đang xem và bộ lọc

- **Thiết kế** A26 dòng 356: «Đổi tab giữ mục đang chọn và vị trí cuộn». Dòng 379, hàng Tiến độ: «Giữ cách xem và lọc».
- **App** Mở Lần đăng, lọc Quyển «Gió chướng», Đích «Trang tác giả». Bấm «Quyển và Chương» rồi bấm lại «Tiến độ»: về Theo Chương, mọi bộ lọc về đầu. Lùi rồi Tiến, tải lại trang cũng vậy. Thử lại ở 1.100 px với Kho sẵn sàng và Cần xử lý: như trên.
- **Hại** Đối chiếu Lần đăng với danh sách Chương là phải đổi tab qua lại, lần nào cũng chọn lại.
- **Vì sao** `ProgressPage.svelte:95` và `:96` giữ `tab`, `filter` trong màn; trang Truyện gỡ màn khi đổi tab. Địa chỉ chỉ có `?tab=progress`.
- **Phiếu** P-F57 không nhắc. Khung chung của P-F73 (`list-reader/view-memory.ts`) nhớ mục, chỗ cuộn, nhóm gập, chữ tìm; không nhớ mục Theo Chương, Kho, Lần đăng hay ô Đích. P-G64 ca 4 mới nhớ nơi đăng.
- **Đề xuất** Thêm một ca vào P-F57: nhớ mục và bộ lọc theo Truyện trong phiên.

### HD-426 · 🟡 · «Ghi lần đăng…» chiếm riêng một hàng trên các mục; P-F57 chưa nói ba lệnh đứng đâu

- **Thiết kế** HTML dòng 609, 610: hàng Theo Chương … Lần đăng ở ngay đầu cột danh sách; nút Ghi lần đăng nằm ở trang đọc. Không có hàng nút riêng.
- **App** Từ khi là tab, tiêu đề lớn đã bỏ, nút còn lại một mình bên trái, y = 518 đến 550. Hàng mục bắt đầu ở y = 558, cách vạch của hàng tab ngoài 57 px. Chưa có nơi đăng thì không có nút, hàng mục ở y = 526: thêm nơi đầu tiên xong thì cả danh sách tụt 32 px. Cùng kiểu với HD-421.
- **Đề xuất** Đặt cùng hàng với các mục, sát mép phải. P-F57 ghi «nút và ⋯ chỉ ở trang đọc», nhưng ca 4, 5 lại thêm «Ghi nhiều Chương đã đăng…» và «Nơi đăng…» ở đầu trang: nên chốt một chỗ cho cả ba, và vẽ ở P-T25 cùng lượt.

### HD-427 · 🟡 · Bảng lệnh không có Tiến độ và Cần xử lý

- **Thiết kế** A26 dòng 346: lối vào gồm tab của trang Truyện, thanh trạng thái, Thêm công cụ, ⋯ tài liệu và Ctrl+Shift+P.
- **App** Đang viết Chương 1, Ctrl+Shift+P: «>tien do», «>lan dang», «>can xu ly» đều không ra dòng nào. Phải về trang Truyện rồi bấm tab.
- **Vì sao** `command-palette/studio-commands.ts:147` bỏ mọi màn có `needsParams`; `register.ts` của Tiến độ có cờ này.
- **Phiếu** P-F70 ca 1, 1c, 1d kể các từ phải ra lệnh, không có hai từ này. P-F05 chỉ thêm vào ⋯ của Chương.
- **Cách thấy lại** Mở một Chương, Ctrl+Shift+P, gõ «>tien do».
- **Đề xuất** Thêm hai từ vào P-F70 ca 1c: mở đúng tab ở Truyện của khung vừa viết, công cụ tắt thì ẩn.

### HD-428 · 🟡 · Ô lọc Đích ghi «Tất cả», không nói của gì

- **Thiết kế** HTML dòng 931: lựa chọn đầu là «Mọi đích».
- **App** Dưới bốn lựa chọn thì ô này là nút đoạn, không hiện chữ «Đích». Cạnh «Quyển: Mọi Quyển», «Nhãn: Mọi nhãn» là một nút xanh «Tất cả» đứng trơ (`vi.json:59`).
- **Đề xuất** Đổi chữ thành «Mọi đích». Chữ này chỉ có trong mã của bảng, không có ở bản chữ mà P-F57 dặn đọc, nên cần ghi vào phiếu.

## Đã khớp

- **Tab của trang Truyện (P-F18)** Một hàng tab, không còn tiêu đề lớn hay nút «Về …»; bấm tab, Lùi, Tiến ra đúng địa chỉ; focus ở lại tab vừa bấm. Còn dải lỗi thì ở lại tab, địa chỉ không đổi.
- **Hộp Ghi lần đăng ở Tối và Tương phản cao** Đủ viền ô, lựa chọn đang chọn khác lựa chọn kia. Lọc «34» rồi Enter chọn đúng Chương 34, focus về ô Chương. Tab đi vòng trong hộp; Esc về nút đã mở.
- **Ngày đăng** Mặc định 01/01/2027, đúng giờ máy sau nửa đêm giao thừa. Gõ «31/12» thì báo tại ô.
- **Chương chưa có bản** Có câu «Chương này chưa có bản đã lưu.», nút ghi mờ.
- **Bề hẹp** 1.100 px không cuộn ngang, kể cả tên Chương và tên nơi đăng dài; từ ba nơi thì ô Đích thành danh sách chọn.
- **Tương phản** Mọi chữ từ 4,6 : 1 trở lên ở năm chủ đề, trừ HD-240.
- **Nợ hình đã xem** P-F18: Tiến độ dưới hàng tab ở 1.100 và 1.440 px, Sáng, Tối, Tương phản cao; lệch ở HD-425, HD-426, còn lại khớp. P-E09: như lượt trước.

## Đã có phiếu, không ghi

- Bảng có nút ở mỗi hàng, phân trang, ô «Tìm Chương», số đếm theo mục, nhóm theo Quyển: P-F57 (đổi hình), P-T25.
- Đầu trang có bìa lớn, nội dung tab bắt đầu ở y 502: HD-303, P-E82. Số đếm ở tab: Chỗ lệch của P-F18.
- Tương phản cao: mọi tab đều gạch chân, dấu × của hộp mất: P-F42 hàng 2f, 2d. Dải chỉ đọc nền hồng: P-F42 hàng 5.
- «Mở bản v1» chỉ bung ra câu chữ: P-F46 (đang có PR #1678). «Ghi lần đăng…» ở ⋯ của Chương: P-F05 ca 1b.
- Xác nhận sẵn sàng một Chương đã đăng thì hàng không đổi: P-F57 Phần 2 ca 3. Nút mờ không có lý do ở kho chỉ đọc: P-F57 ca 7.
- Nhãn bên trái ô Chương, để trống Chương, ghi xong không tự sang Lần đăng: Chỗ lệch của P-B73.

## Mục cũ của màn này

Cả bảy mục còn, vì thư mục `progress/` từ lượt trước chỉ đổi phần đầu trang (P-F18). Đã mở lại xem từng mục:

- **Chờ P-F57:** HD-234 (hàng và ô lọc trắng), HD-236 («Bỏ lọc», «Thử lại», «Tiếp tục», thêm nơi đầu tiên: đều về `body`), HD-237 (Enter không gửi, lỗi chữ thường, ô không có `aria-invalid`), HD-238, HD-240 (4,45 : 1).
- **Chờ P-F78:** HD-235, tách từ P-E79. Nay hàng tab của trang Truyện vẫn đứng khi tải và khi lỗi; còn mất hàng mục, bộ lọc, `aria-busy` và câu «chưa có gì bị đổi».
- **Chờ P-F42 hàng 6c:** HD-239, tên Chương 98 ký tự kể cả số làm danh sách rộng 708 px trong hộp 560 px.
- **Sổ:** HD-416, HD-420 TL đã nhận vào P-F49. HD-411 đến HD-415, HD-417 đến HD-419, HD-421 đến HD-423 chưa thấy trả lời, vẫn mở.
