# Đối chiếu giao diện · Timeline của Truyện và Arc · 30/12/2026 11:11 (UTC+07:00)

- **Main** 587d62ec40262520e22ce11d2557b983ae873bae
- **Chuẩn dùng** theo bản sao: A25 mục 1, 3, 6, 8, 9 và A1.1. Canvas gốc nay ở `1798600087-a83d`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu của cầu mẫu: `#/p/timelines`, `#/p/timeline` của «Mùa gió chướng» (14, 60, 100, 300 Chương) và một Timeline độc lập vừa tạo; lối vào từ trang Truyện, Thư viện › Timeline.
  - Ảnh ở 1440 × 900 chủ đề Sáng, 1100 × 900 chủ đề Tối và Sáng; thêm Ngà. Tương phản viền đo ở năm chủ đề Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: thường, chưa có cảnh, đang tải, chỉ đọc, Timeline tắt, lỗi đọc lần đầu, lỗi đọc lại sau khi lưu, ID lạ, kho rỗng.
  - Menu ⋯ của Timeline, cảnh, Arc; hộp cảnh, Arc mới, Sửa Arc, xóa cảnh, xóa Arc, Timeline mới; cột Arc; Bản đồ Chương; Tab, Enter, Esc, chuột phải, Shift+F10, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; kho thật; gõ Telex thật; Tương phản cao; 3.000 Chương. Bộ lịch, Gắn thời gian, trục thế giới là màn khác trong danh mục.
- **Tóm tắt** Lệch đáng sửa nhất: lưu xong mà đọc lại lỗi thì danh sách vẫn hiện tên cũ, còn câu báo nằm ngoài khung nhìn. 🔴 0 · 🟠 2 · 🟡 7.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/timeline/`. «A25» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là tệp ở `docs/thiet-ke/bang/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-170 · 🟠 · Lưu xong mà đọc lại lỗi: danh sách hiện tên cũ, câu báo nằm ngoài khung nhìn

- **Thiết kế** A1.1 dòng 170: kho bận thì có câu và «Thử lại» **tại chỗ**. P-E19 cũng ghi lượt lỗi giữ bảng cũ kèm Thử lại.
- **App** Câu báo vẽ trên đầu trang (`LiveTimeline.svelte:269–277`). Sửa tên một cảnh ở cuối danh sách, lượt đọc lại gặp kho bận: hộp đóng, thông báo nói «Đã lưu cảnh «Tên mới»», nhưng dòng cảnh vẫn ghi «Chuyện cũ trong quán». Câu báo ở y = −324 px với 14 Chương, −3.076 px với 100 Chương. Tạo Arc «Bờ xa» cũng vậy: thông báo nói đã tạo, cột Arc không có Arc đó.
- **Hại** Tác giả thấy hai điều trái nhau, dễ sửa hoặc tạo lại lần nữa.
- **Cách thấy lại** `lilikanSample.faults = [{command: "tlViewGet", callNumber: 2, code: "db.busy"}]`, cuộn xuống, sửa tên một cảnh rồi Lưu.
- **Đề xuất** Thông báo nổi có «Thử lại», như P-F54 hàng 6 đã chốt cho Wiki. Nên vào P-E59, phiếu đang sửa cùng thư mục và chưa ai nhận.
- **Phiếu đã dựng** P-E19.

### HD-171 · 🟠 · Timeline tắt: không nói tắt ở đâu, không có lối bật lại

- **Thiết kế** A25 dòng 17–19, 202: «Timeline đang tắt ở Truyện này», «Bật lại trong Công cụ và kiểm tra» kèm nút mở. A25 dòng 25, 256, 268: ⋯ của Timeline có «Bộ công cụ của Truyện…».
- **App** Trang Truyện ẩn liên kết Timeline, nhưng Thư viện › Timeline vẫn liệt kê và mở được. Trong màn chỉ có dải «Tính năng này đang tắt ở đây.», «+ Cảnh dự kiến» mờ (`TimelineTab.svelte:329–331`). ⋯ chỉ có «Arc…», «Mở Bản đồ Chương».
- **Không ai nhận** P-B70 bỏ mục này vì «chưa có màn để mở»; P-E19 hoãn nút «cho tới khi P-E04 gộp». P-E04 nay đã xong, nhưng để lời nhắc ở các màn ngoài miền. P-F62 không nhắc.
- **Cách giữ lại** Vẫn cho xem bảng khi tắt là chốt của P-E19, không ghi là lệch.
- **Đề xuất** Dải ghi «Timeline đang tắt ở Truyện này.» kèm nút mở `#/p/toolset?story=<ID>&focus=m04_tl`; thêm «Bộ công cụ của Truyện…» vào ⋯. Nên vào P-F62, phiếu này đã sửa `live.ts`.
- **Phiếu đã dựng** P-B70, P-E19.

### HD-172 · 🟡 · Đang tải: mất thanh công cụ, không có hàng chờ

- **Thiết kế** A25 dòng 198: hàng chờ ở danh sách cảnh, giữ thanh công cụ; HTML dòng 431 có `aria-busy` và ba hàng chờ.
- **App** Chỉ có «Quay lại» và chữ «Đang tải…»; không `aria-busy`, không nút nào của Timeline (`TimelineTab.svelte:294–295`). Mã đã có phần hàng chờ ở dòng 341–347, nhưng trên kho thật lần tải đầu chưa có `board` nên không bao giờ tới đó.
- **Đề xuất** Vẽ thanh công cụ mờ và ba hàng chờ ngay cả khi chưa có `board`. P-E79 chỉ kể tab Timeline của Thư viện (`scene-forms/`), không kể thư mục này: thêm vào Phạm vi sửa của phiếu đó.
- **Phiếu đã dựng** P-E19.

### HD-173 · 🟡 · Bấm ô ở Bản đồ Chương bằng chuột: tới nơi mà không thấy Chương nào vừa được chọn

- **Thiết kế** P-B70 (Hợp đồng): bấm một ô thì cuộn tới Chương đó và đưa focus theo. A25 không vẽ gì sau khi bấm.
- **App** Cuộn đúng, focus vào đúng dòng, nhưng dòng chỉ có viền khi `:focus-visible` (`TimelineTab.svelte`, kiểu `.chapter:focus-visible`). Bấm bằng chuột thì không viền, không nền: Chương 30 nằm giữa 27 dòng giống hệt nhau. Bấm bằng Enter thì có viền 2 px.
- **Đề xuất** Tô nền dòng vừa tới tới lần bấm hay cuộn kế tiếp, dùng màu tô sẵn có. Nên vào P-F26, phiếu đang làm «bấm thì mở đúng chỗ».
- **Phiếu đã dựng** P-B70.

### HD-174 · 🟡 · «Hoàn tác», «Thử lại» xong focus về đầu trang

- **Thiết kế** A25 mục 6, Focus: về Timeline giữ Quyển, trục, vị trí cuộn. Các hộp và menu đã trả focus đúng.
- **App** Focus về `body` sau: Hoàn tác tạo Arc, xóa Arc, xóa cảnh; «Thử lại» khi lỗi đọc lần đầu, ở cả Timeline lẫn danh sách Timeline (`Timelines.svelte:71`). Người dùng bàn phím phải Tab lại từ đầu.
- **Đề xuất** Hoàn tác xóa thì về nút ⋯ của mục vừa trả lại; hoàn tác tạo thì về nút tạo; Thử lại xong thì về tiêu đề. P-F45, P-F54 đã nhận cùng lỗi này ở Ý tưởng, Wiki.
- **Phiếu đã dựng** P-E19, P-E01.

### HD-175 · 🟡 · Quyển có tên thì không ghi số Quyển

- **Thiết kế** A25 dòng 48: «Quyển 2 · Gió chướng».
- **App** Cùng một Quyển, trang Truyện ghi «Quyển 1 · Quyển 2» (tên tác giả đặt là «Quyển 2»), Timeline và ô «Phạm vi xem» chỉ ghi «Quyển 2». Quyển chưa đặt tên thì theo mã lại có số, «Quyển 1 · chưa đặt tên» (`live.ts`, dòng 86; chưa chạy thử).
- **Đề xuất** Dùng khóa sẵn có `library.story.volume_full` khi Quyển có tên.
- **Phiếu đã dựng** P-E19.

### HD-176 · 🟡 · Hai câu ở cột Arc không khớp tình huống

- **Thiết kế** Hộp xóa chỉ nêu số khác 0: HTML dòng 581 lọc bỏ nhóm bằng 0.
- **App** Xóa «Lá thư cha để lại», Arc có ba cảnh và không Chương nào: hộp ghi «Chương thuộc Arc: 0», không nhắc ba cảnh (`TimelineTab.svelte:473–475`, `ArchiveDialog.svelte:45–46`). Khi chưa có Arc nào, dưới câu «Chưa có Arc nào.» vẫn là «Chọn một Arc để xem các Chương thuộc chặng.»
- **Đề xuất** Ghi «Thuộc Arc: 9 Chương, 3 cảnh», bỏ phần bằng 0. Chưa có Arc thì bỏ câu mời chọn.
- **Phiếu đã dựng** P-B70.

### HD-177 · 🟡 · Viền nút Bản đồ Chương và các ô quá nhạt · nên sửa thiết kế trước

- **Thiết kế** A1.1 dòng 8, 23: viền điều khiển từ 3 : 1. Nhưng A25 (HTML, `.mapbar`, `.mc`) vẽ hai loại nút này bằng màu đường kẻ, app làm đúng theo bảng.
- **App** Viền so với nền: Sáng 1,35; Ngà 1,28; Đồng cỏ 1,32; Giấy ấm 1,35; Tối 1,60 (`ChapterMap.svelte:116–117`). Ô tìm Arc, ô Phạm vi và nút «Cảnh dự kiến» đều đạt, từ 3,4 : 1.
- **Đề xuất** Đổi hai chỗ đó ở A25 sang màu viền điều khiển rồi sửa app theo. P-E55 đã đóng và để nút tự vẽ cho lượt sau.
- **Phiếu đã dựng** P-B70.

### HD-178 · 🟡 · Tên Arc dài lặp đủ ở mọi Chương thuộc Arc

- **Thiết kế** A25 không vẽ chữ ở từng dòng; P-B70 thêm chữ để không chỉ dựa vào màu.
- **App** Tên Arc 100 ký tự, cửa sổ 1.100 px, cột Arc mở: mỗi Chương thuộc Arc cao 62 px thay vì 26 px, chữ của Arc chiếm hai dòng dưới tên Chương. Ở 1.440 px vẫn một dòng.
- **Đề xuất** Giữ chữ trên một dòng, cắt bằng dấu ba chấm kèm chú giải; tên đủ đã có ở cột Arc.
- **Phiếu đã dựng** P-B70.

## Đã khớp

- **Thanh đầu:** thứ tự «Cảnh dự kiến» rồi ⋯; Bản đồ Chương thu sẵn, cao 36 px, có số Chương; ô 32 × 28 px.
- **Dòng cảnh:** chấm 10 px, tên đậm, dòng phụ 12 px, ⋯ 32 px; menu «Sửa cảnh…», «Xóa cảnh…» có vạch ngăn, mở được bằng chuột phải và Shift+F10.
- **Cột Arc:** 300 px, đứng yên khi cuộn; thứ tự đầu cột, phạm vi, tìm, danh sách, «Arc»; dòng phụ «Chương 120–160 · Quyển 2»; Arc đang chọn được tô; tìm không ra có đúng câu của bảng.
- **Hộp Arc:** chọn Chương lọc được theo tên; gõ «Chương 250» trong 300 Chương ra đúng dòng; 200 thành viên thì chỉ danh sách cuộn, nút vẫn thấy.
- **Hộp xóa:** nút đỏ, focus ở «Hủy»; xóa xong focus sang mục kế, hết mục thì về nút tạo.
- **Hộp Timeline mới:** Phạm vi, câu giải thích đổi theo Thuộc Truyện hay Độc lập; chọn Độc lập thì ẩn ô Truyện; tạo xong mở đúng Timeline đó, không có Bản đồ Chương.
- **Tình huống:** chưa có cảnh, chỉ đọc, ID lạ, kho rỗng có câu và nút đúng. Không cuộn ngang ở 1.100 px.
- **Nợ hình** P-B70 (#796), P-E19 (#1041), P-E01: đã xem danh sách, bản đồ, cột Arc, các hộp, Timeline độc lập, dải báo ở Sáng và Tối trên Chromium; ngoài các mục trên thì khớp. Đồng cỏ, Giấy ấm chỉ đo viền; Tương phản cao và WebView2 chưa xem.

## Đã có phiếu hoặc đã chốt, không ghi

- Hộp cảnh, Arc, Timeline mới mở vào nút ×: gõ tên có dấu cách thì hộp đóng, mất chữ. P-F11 ca 9 nhận cho mọi hộp; lượt này thấy lại ở hộp cảnh và hộp Arc.
- Cảnh đã viết nằm sai chỗ, bấm Chương không mở: P-F26. Dời cảnh, cuộn tới Arc vừa chọn, câu mời bôi đoạn văn ở Timeline độc lập: P-F27.
- Timeline là trang riêng, có «Quay lại», tiêu đề lớn và đường dẫn «Soạn thảo › …», trong khi A1.2 #119 đặt làm tab của Soạn thảo: P-F18 ghi chờ chủ dự án.
- Kiểu danh sách: chờ P-T25. Lịch, Gắn thời gian, Thiếu giờ, «Xem»: P-E40. Viền `TextField`, dải báo nền hồng: P-F42.

## Mục cũ của màn này

Không có, đây là lần soát đầu.
