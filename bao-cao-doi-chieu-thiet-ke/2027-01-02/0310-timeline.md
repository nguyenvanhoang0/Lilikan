# Đối chiếu giao diện · Timeline của Truyện và Arc · 02/01/2027 03:10 (UTC+07:00)

- **Main** ce083df1855f59604723022cf27f6cb3c6ae5dce
- **Chuẩn dùng** theo bản sao: canvas gốc cần người dùng bấm cho phép mới đọc được, lượt chạy tự động không mở được. Đã đọc A25 mục 1, 3, 6, 8, 9; A1.1 mục 6.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu, dữ liệu đặt thêm: 5 Quyển (ba Quyển chưa có Chương), 14 Chương, 7 cảnh dự kiến, 4 đến 12 Arc. Lượt ba, xem kỹ phần đổi từ lượt 31/12 (P-F78, P-G74, P-E79, P-F25) và phần lượt trước chưa xem.
  - 1440 × 900, 1100 × 900, danh sách ở 900 × 900; Sáng, Tối, Tương phản cao (Chromium giả lập).
  - Tình huống: thường, đang tải, kho bận, kho bị khóa, chỉ đọc, Timeline tắt, ID lạ, chưa có Timeline, đọc lại lỗi khi danh sách đã có.
  - Cột Arc, chọn Arc, «Chỉ hiện Arc này», hộp cảnh mới, Arc mới, Timeline mới; rời màn khi hộp đang gõ dở; mở Chương rồi Lùi về, cả khi đọc chậm; 3.000 Chương.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật của Windows; kho thật; gõ Telex thật; chủ đề Ngà, Đồng cỏ, Giấy ấm. Không thử lại các menu, hộp chuyển, xóa và chuỗi Hoàn tác đã khớp ở lượt trước. Lịch, Gắn thời gian là màn khác.
- **Tóm tắt** Lệch đáng sửa nhất trong các mục mới: ở Tương phản cao, mọi dòng Chương đều có vạch như thuộc Arc đang chọn. 🔴 0 · 🟠 0 · 🟡 3. Năm mục của lượt trước còn nguyên, trong đó hai mục 🟠 chờ P-F82.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/`. Mỗi mục đều thấy ở hai lần mở màn.

### HD-522 · 🟡 · Tương phản cao: không thấy Arc nào đang chọn, dòng Chương nào cũng có vạch

- **Thiết kế** A25 HTML, kiểu `.cd[data-st=true]`: Arc đang chọn có viền và nền riêng. A1.2 dòng 243 và L3 dòng 106: Tương phản cao dùng màu hệ thống (Canvas, ButtonText, Highlight); nợ hình của P-B70 và P-F73 có ghi chế độ này là chưa đối chiếu.
- **App** Chọn Arc «Chờ con nước» (Chương 3, 4), đo viền trái và nền:

  | Phần tử | Sáng | Tương phản cao |
  |---|---|---|
  | Dòng Chương thuộc Arc | vạch 2 px xanh, nền xanh nhạt | vạch 2 px đen, nền trắng |
  | Dòng Chương không thuộc | không vạch | vạch 2 px đen, nền trắng |
  | Thẻ Arc đang chọn | viền xanh, nền xanh nhạt | viền 1 px đen, như mọi thẻ khác |

  - Vạch trong suốt ở `timeline/TimelineTab.svelte:1006` bị chế độ này tô thành đen. Chỉ còn chữ «Thuộc Arc …» ở cuối dòng để phân biệt.
  - Thẻ đang chọn (`timeline/ArcColumn.svelte:285`) chỉ khác màu, nên mất dấu.
  - Cùng nguyên nhân: bấm một ô ở Bản đồ Chương thì Chương vừa tới không có dấu nào; chấm đầu dòng cảnh và ba hàng chờ lúc tải biến mất.
- **Cách thấy lại** Bật Tương phản cao (Playwright: `forcedColors: "active"`), ⋯ › «Arc…», bấm một Arc.
- **Đề xuất** Khi `forced-colors`: vạch của dòng thường dùng màu `Canvas`; dòng thuộc Arc, Chương vừa tới và thẻ đang chọn dùng `Highlight`; chấm dùng `CanvasText`; hàng chờ có viền. Nên vào P-F82 vì cùng ba tệp; P-F42 chưa kể màn này.
- **Phiếu đã dựng** P-B70, P-F27, P-F78.

### HD-523 · 🟡 · Kho bị khóa: chỉ có «Thử lại», không có «Mở lại kho»

- **Thiết kế** A1.1 dòng 172: thay nội dung bằng «Kho đang bị một chương trình khác giữ.» và «Mở lại kho».
- **App** Timeline và danh sách Timeline đều có đúng câu đó, nhưng nút duy nhất là «Thử lại». Timeline dùng dải lỗi riêng (`timeline/LiveTimeline.svelte:714`) cho mọi mã lỗi. Kệ Truyện đã có nút này (`library/LoadError.svelte:77`).
- **Cách thấy lại** Cho `tlViewGet` hoặc `tlTimelineAllList` trả `vault.locked`, mở `#/p/timeline?story=…` hoặc `#/p/timelines`.
- **Đề xuất** Dùng lại khối lỗi của Kệ Truyện ở hai màn này. Cùng loại với HD-462, nhưng P-E82 hàng 18 chỉ nhận trang Truyện; nên vào P-G68, vì phiếu đó sửa cả hai thư mục.
- **Phiếu đã dựng** P-F78, P-F73.

### HD-524 · 🟡 · Danh sách Timeline đọc lại lỗi: thẻ báo chạm tiêu đề và đẩy cả danh sách xuống 92 px

- **Thiết kế** A25 không vẽ ca này. So với dải «Kho đang mở chỉ đọc» ở cùng chỗ trong app: dải đó cách tiêu đề khoảng 12 px (tiêu đề ở y = 165).
- **App** Về lại danh sách đã xem trong phiên mà lượt đọc ngầm lỗi: danh sách cũ còn đó, đúng như P-E79 muốn. Nhưng thẻ báo ở y = 117, cao 92 px, còn tiêu đề «Timeline» bắt đầu đúng ở y = 209, cách 0 px; bóng của thẻ phủ lên tiêu đề. Tiêu đề và danh sách tụt từ 117 xuống 209. Thấy cả ở tab Timeline của Thư viện. Thẻ nằm ngoài khung danh sách, không có khoảng cách (`scene-forms/Timelines.svelte:120–123`).
- **Cách thấy lại** Mở `#/p/timelines`, sang Thư viện, cho `tlTimelineAllList` trả `db.busy`, mở lại `#/p/timelines`.
- **Đề xuất** Đặt câu báo vào chỗ của dải chỉ đọc, cùng khoảng cách, thành một hàng như dải đó. Nên vào P-G68.
- **Phiếu đã dựng** P-E79.

## Đã khớp

- **Thứ tự Quyển (P-G74):** Quyển 1, 3, 5 chưa có Chương đứng đúng chỗ giữa Quyển 2 và 4. Quyển không tên ghi «Quyển 5 · chưa đặt tên».
- **Đang tải (P-F78):** tiêu đề, «+ Cảnh dự kiến» và ⋯ còn đó và mờ; ba hàng chờ 44 px, `aria-busy`, thấy rõ ở Sáng và Tối.
- **Đọc lỗi lần đầu:** khung giữ nguyên, «Thử lại» ở chỗ danh sách, xong thì con trỏ vào tiêu đề.
- **Về từ Soạn thảo:** Chương vừa mở nằm đúng y = 499 như trước khi đi, còn focus; lúc đọc chậm vẫn giữ sẵn 84 px cho Bản đồ Chương.
- **Rời màn khi hộp đang gõ dở (P-F25):** hỏi «Rời màn khi chưa lưu?», con trỏ ở «Ở lại»; Esc trả về hộp, con trỏ về ô đang gõ.
- **Danh sách:** về lại là hiện ngay, số cảnh cập nhật sau khi thêm; 900 px còn một cột, có «Danh sách» để về; không cuộn ngang ở 900 và 1100 px.
- **Chưa có Timeline:** có câu, câu giải thích và nút «+ Timeline».
- **3.000 Chương:** mở Bản đồ Chương 0,3 giây, mở cột Arc rồi chọn Arc 0,6 giây. Lần mở màn mất 4,8 giây ở bản dev, gồm cả thời gian chờ của kịch bản đo, nên chưa kết luận.
- **Nợ hình đã xem**, trên Chromium:
  - P-F78, phần Timeline: khớp ở Sáng, Tối; Tương phản cao lệch (HD-522).
  - P-G74, phần thứ tự nhóm ở Timeline: khớp. Hộp «Dời» thuộc màn khác.
  - P-F25, phần hộp ở Timeline: khớp ở Sáng 1440 và Tối 1100.
  - P-F73, phần lượt trước chưa xem (vùng hẹp, Tương phản cao): khớp.

## Mục cũ của màn này

- **HD-171** còn, chờ P-F62.
- **HD-172** đã sửa (P-F78).
- **HD-178** sửa một phần; phần còn lại là HD-395.
- **HD-395** còn, chờ P-F82: tên Arc 64 ký tự, 1.100 px, dòng cảnh cao 714 px, tên cảnh rộng 3 px.
- **HD-396** còn, chờ P-F82: tạo Arc «Bờ xa» khi đang lọc, từ 4 dòng về 0.
- **HD-397** còn, chờ P-F82: 12 Arc thì «Loại cảnh» ở y = 1.061, «+ Arc» ở y = 1.093, hai ô chọn cao 24 px.
- **HD-398** còn, chờ P-G68.
- **HD-399** còn, chờ P-G68.
