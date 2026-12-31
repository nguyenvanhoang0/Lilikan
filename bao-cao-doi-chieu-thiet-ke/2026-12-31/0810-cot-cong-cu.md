# Đối chiếu giao diện · Ray và cột công cụ, cột Timeline · 31/12/2026 08:10 (UTC+07:00)

- **Main** 33650712e77834a1f73b71bb2f851eb12f57ce51
- **Chuẩn dùng** theo bản sao: A0 (ray, cột, bảng Timeline), T4, A25 mục 2 và các bảng trạng thái, A1.2 #29, #33, #95, #116. Phiên này không mở canvas gốc. T3 chỉ để tra vì A0 đã ghép. Hình của khối cảnh theo A25 (TL chốt ở P-F14).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 và 1100 × 900, Sáng và Tối; thêm 1440 × 560 ở Sáng; Ngà, Đồng cỏ, Giấy ấm ở 1440 px (đo màu). Tương phản cao giả lập bằng `forced-colors`. Cột 240, 280, 420 px, cả kéo bằng chuột.
  - Tình huống: 1, 2, 3 và 20 cảnh, chưa có cảnh, cảnh dự kiến, cảnh mất chỗ gắn, đang tải, lỗi có và không có «Thử lại», kho chỉ đọc, Timeline tắt, bản thảo độc lập, Chương kề, bố cục Hai cột.
  - Đã mở: ⋯ của bảng và của cảnh, cửa sổ lớn, «Sắp xếp và ẩn», hộp tạo, sửa, xóa cảnh, ô tên cảnh mới. Bảng Ghi chú ở màn mẫu `#/p/tool-rail`.
  - Bàn phím: Tab, ↑ ↓ Home End Enter Esc trên ray; Home, End trên tay kéo; Esc khi cột nằm đè; Ctrl+Shift+L; F6.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật của Windows; Telex, VNI; cảnh nhiều phần; Chương ở Lưu trữ; nhóm «Dự kiến của <Quyển>»; cột bên trái (app thật chưa đổi được vị trí thanh điều hướng). Nội dung bảng Kiểm tra, Ý tưởng, Phiên bản có lượt soát riêng.
- **Tóm tắt** Lệch đáng sửa nhất: xem cột của Chương khác mà lượt đọc lỗi thì không còn nút nào để về. 🔴 0 · 🟠 2 · 🟡 6. Mười một mục cũ: tám đã sửa, ba còn chờ phiếu.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; T4, A25 là bản chữ. Tệp mã không ghi thư mục thì ở `app/src/lib/features/scene-forms/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-323 · 🟠 · Cột của Chương khác đọc lỗi: mất ‹ ›, mất «Về chương đang viết»

- **Thiết kế** HTML dòng 2185, 2186: hàng ‹ › và nút «Về chương đang viết» là phần đầu cột, đứng ngoài danh sách cảnh. A25 (dòng 204) giữ thanh công cụ cả khi đang tải.
- **App** Đang viết Chương 2, bấm ‹, lượt đọc Chương 1 lỗi: cả đầu cột bị thay bằng thẻ lỗi (`ChapterScenes.svelte:454`), focus về `body`. Kho bận thì chỉ còn «Thử lại»; lỗi không thử lại được thì cột không còn nút nào. Câu lỗi không nói là của Chương 1. Đóng rồi mở lại cột vẫn thế, vì cột nhớ Chương đang xem. Chương 2 vẫn đọc được mà không có lối về.
- **Cách thấy lại** Hai Chương, mở cột ở Chương 2, đặt lỗi `db.busy` cho mọi lượt `tlChapterScenesGet` của Chương 1, bấm ‹. Đã thấy ở 1440 px Sáng và 1100 px Tối.
- **Đề xuất** Giữ hàng ‹ ›, câu «Đang xem cột…» và nút về ở trên thẻ lỗi; focus ở lại nút vừa bấm. Làm luôn cho câu «Chương này đang ở Lưu trữ…» (dòng 443, đọc từ mã, chưa chạy thử).
- **Phiếu đã dựng** P-F14 (hàng 6, 8), P-B48.

### HD-324 · 🟠 · Bấm lại cảnh ngay tại chỗ thì trúng nút khác, có khi mở hộp tạo cảnh

- **Thiết kế** HTML dòng 4073: bấm lần hai là bỏ tô. Dòng 2193: thanh «Đang tô…» đứng dưới danh sách nên danh sách không xê dịch.
- **App** Thanh «Đang tô…» chen vào trên danh sách (`ScenePanel.svelte:223`), đẩy mọi hàng xuống 40 px (44 px khi câu dài hai dòng), trong khi thẻ cảnh chỉ cao 52 px. Để yên chuột ở nửa trên thẻ mà bấm lần hai, hay bấm đúp: ở cảnh đầu thì trúng «Tạo cảnh từ các đoạn này» của dải phía trên, hộp «Cảnh mới từ vùng chọn» mở ra; ở cảnh sau thì tô sang cảnh khác. Khi danh sách đã cuộn thì không bị, vì trình duyệt giữ chỗ; lúc đó thanh và «Bỏ tô» nằm ngoài khung nhìn.
- **Cách thấy lại** Chương có đoạn 1 chưa gắn, cảnh ở đoạn 2–3; bấm đúp nửa trên thẻ cảnh đó. Đã thấy ở 1440 px Sáng và 1100 px Tối.
- **Đề xuất** P-F14 hàng 10 chọn đặt thanh ở trên để khỏi phải cuộn, nên giữ ở trên nhưng không đẩy danh sách: chừa sẵn chỗ, hoặc đưa thanh ra khỏi vùng cuộn, dính ở đáy cột.
- **Phiếu đã dựng** P-F14 (hàng 10).

### HD-325 · 🟡 · Bấm cảnh trong cửa sổ lớn: cửa sổ đóng, focus về `body`

- **Thiết kế** Bảng không ghi riêng ca này. Cùng loại với HD-64: đóng xong thì focus phải có chỗ đứng.
- **App** Mở cửa sổ lớn, bấm hoặc Enter ở một cảnh: đoạn được tô đúng, cửa sổ đóng, focus ở `body`; Tab kế tiếp tới tay kéo của cột. Bấm cùng cảnh ở cột thì focus ở lại thẻ. Nguyên nhân (đọc mã): `leaveWindow` gỡ hẳn hộp cùng đường trả focus (`tool-rail/ToolRail.svelte:107`).
- **Cách thấy lại** ⋯ › Mở cửa sổ lớn, Enter ở một cảnh.
- **Đề xuất** Focus về thẻ của cảnh đó ở cột.
- **Phiếu đã dựng** P-F14, P-B64.

### HD-326 · 🟡 · Cột nói sai số cảnh: «0 cảnh» lúc đang tải, «Timeline này chưa có cảnh» khi chỉ Chương này chưa có

- **Thiết kế** A25 (dòng 203): câu «Timeline này chưa có cảnh.» là của Timeline lúc lần đầu. HTML dòng 4078: số cảnh ở đầu cột là số của Chương.
- **App** Chương có một cảnh, lượt đọc chưa về: «Lá thư · 0 cảnh · 6 đoạn» ngay trên «Đang tải…» (`ScenePanel.svelte:95`). Truyện có cảnh ở Chương 2, xem cột Chương 1: vẫn ghi «Timeline này chưa có cảnh» (`ScenePanel.svelte:221`).
- **Cách thấy lại** Giữ lượt `tlChapterScenesGet` rồi mở cột; tạo một cảnh ở Chương 2 rồi bấm ‹.
- **Đề xuất** Đang tải thì chỉ hiện tên Chương và số đoạn. Câu trống đổi thành «Chương này chưa có cảnh. …». P-E79 chỉ lo dòng «Đang tải…».
- **Phiếu đã dựng** P-B71, P-F14 (hàng 6).

### HD-327 · 🟡 · Cảnh «Cần gắn lại» trông như mọi cảnh khác

- **Thiết kế** HTML dòng 2190, 4072: dòng riêng có dấu ⚠, lớp chữ cảnh báo: «⚠ Phần cảnh cần gắn lại · đoạn đã đổi sau lần neo».
- **App** Xóa đoạn 2–3 của cảnh «Hiên nhà»: cảnh xuống cuối danh sách, viền liền, dòng phụ «Cần gắn lại» cùng màu xám với «Đoạn 4 · Hành động» của cảnh thường. Đầu cột vẫn đếm «2 cảnh». Chương nhiều cảnh thì khó nhận ra có việc phải làm.
- **Cách thấy lại** Tạo cảnh ở đoạn 2–3, chọn hai đoạn đó, Delete, chờ lưu. Đã thấy ở Sáng và Tối.
- **Đề xuất** Dấu ⚠ và màu cảnh báo cho dòng «Cần gắn lại». Nên vào P-F67: phiếu này đã nhận «Gắn lại…» và lối vào ở cảnh, chưa nói hình.
- **Phiếu đã dựng** P-B48.

### HD-328 · 🟡 · Kho chỉ đọc: cùng một câu hiện hai lần cách nhau 112 px

- **Thiết kế** A25 (dòng 28) có một câu báo cho cả màn.
- **App** Đầu trang có dải «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.»; cột Timeline lặp lại nguyên câu, cao 72 px, đẩy danh sách xuống. Cột Ý tưởng, Phiên bản cũng lặp; cột Kiểm tra thì không. `ScenePanel` đã có `showNotice` cho đúng ca này (dòng 161) nhưng `ChapterScenes` không dùng.
- **Cách thấy lại** `?vault=read-only`, mở một Chương, bấm từng nút trên ray.
- **Đề xuất** Tắt dải trong cột khi trang đã có dải. Cửa sổ lớn cũng không cần.
- **Phiếu đã dựng** P-B48, P-F03 (thêm dải ở đầu trang).

### HD-329 · 🟡 · Bản thảo độc lập: cột nói thiếu Truyện mà không có lối đưa vào

- **Thiết kế** HTML dòng 2183: dưới câu «Chưa có Timeline.» có nút «Dời vào Truyện / Quyển…».
- **App** Chỉ có «Bản thảo độc lập không thuộc Truyện nào nên chưa có Timeline.» Lệnh «Đưa vào Truyện…» đã có ở Thư viện, phải rời bài để tìm.
- **Cách thấy lại** Thư viện › «+ Tạo nháp», mở cột Timeline. Đã thấy ở Sáng 1440 và Tối 1100 px.
- **Đề xuất** Thêm nút vào P-F05, phiếu đang đưa hộp Dời vào Soạn thảo.
- **Phiếu đã dựng** P-B71 (chỉ chốt câu, chưa nói nút), P-B48.

### HD-330 · 🟡 · Viền đứt của cảnh dự kiến gần như không thấy

- **Thiết kế** T4 §3 (dòng 31): cảnh dự kiến viền đứt; HTML dòng 4071 cũng vậy. A0 dùng `--line` nên bản vẽ cũng nhạt.
- **App** Viền đứt đạt 1,28 đến 1,35 : 1 ở bốn chủ đề sáng, 1,60 : 1 ở Tối (`SceneEntry.svelte:210`), bằng viền liền của cảnh đã viết. Cạnh đó viền dải «Chưa gắn cảnh» đạt 5,32 : 1 trở lên. Cảnh dự kiến có tóm tắt thì bỏ câu «Chưa có văn bản» (P-F14 hàng 11), nên dấu trên thẻ chỉ còn viền này.
- **Cách thấy lại** Bấm «Cảnh dự kiến», nhìn thẻ mới cạnh một cảnh đã viết ở Ngà.
- **Đề xuất** Nên sửa thiết kế trước: viền đứt dùng `--color-control-line` (nút «Cảnh dự kiến» đang dùng, 3,42 : 1 trở lên). Có thể đi cùng phần sửa A0 của P-T25.
- **Phiếu đã dựng** P-B71, P-F14.

## Đã khớp

- Ray 64 px, nút 52 × 50 px; Timeline, Kiểm tra, Ý tưởng, Phiên bản đúng thứ tự A1.2 #95; chữ nhãn đạt 4,62 : 1 trở lên ở năm chủ đề. Cửa sổ thấp 560 px vẫn đủ nút.
- Phím trên ray: ↑ ↓ đi vòng, Home, End; Esc về vùng viết, khi cột nằm đè thì đóng cột trước. F6 qua đủ vùng.
- Cột 280 px mặc định, 240 đến 420 px bằng phím và chuột, lề 16 px, đầu cột một hàng ở cả 240 px.
- 1.100 px: cột nằm đè, vùng viết giữ 685 px ở mọi bề rộng cột; Esc trong bài đóng cột, focus về nút. Esc ở ô tên, menu, hộp không đóng nhầm cột.
- Dải «Chưa gắn cảnh» đúng chỗ, tô được, tạo được cảnh; ở Chương khác thì ẩn nút tạo.
- ⋯, sửa, xóa cảnh; đóng hộp thì focus về ⋯, xóa xong về đầu cột. Cảnh mới mở sẵn tên.
- «Đang xem cột Chương 1 · khung viết vẫn ở Chương 2.» và nút về đúng chữ A0.
- «Sắp xếp và ẩn» đúng A0; Truyện tắt Timeline thì nút biến khỏi ray và khỏi lớp này.

**Nợ hình P-F14 nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows): cột nằm đè 280 px ở 1.100 px (Sáng, Tối), đầu cột, dòng «Đang xem cột…», dải «Chưa gắn cảnh», ⋯ và menu, ô tên, ô «Loại cảnh» khớp. Thanh «Đang tô…» lệch HD-324. Chưa xem: thanh điều hướng bên phải, tóm tắt ba dòng.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** không có khối theo độ dài, màu loại cảnh, dấu + giữa hai khối (TL chốt ở P-F14, P-T25 sửa A0); lối «Bộ công cụ…» ở ray (P-F62 ca 10); giờ của cảnh (P-E40); cảnh «Chưa phân bổ» cạnh cảnh của Quyển (P-F27); lệnh «Gắn lại…» (P-F67); Timeline toàn không gian (P-E49); nhớ qua lần mở app (P-E49 Phần 2); bảng Ghi chú (P-G01); bảng Tài liệu (P-T25); mở cột thì Hai cột về một khung ở 1440 px (#116); dải chỉ đọc nền hồng (P-F42); bóng ở thẻ lỗi (P-F01, từ P-E98 cũ); kéo thả trên ray (P-B64).

## Mục cũ của màn này

- **Đã sửa 30/12, đã thử lại:** HD-58 (P-F03); HD-59 (P-F14: có «Chưa gắn cảnh»; TL chọn danh sách gọn, A0 chờ P-T25), HD-60, HD-62, HD-63, HD-64, HD-65, HD-66 (P-F14; HD-66 còn vướng HD-324 khi bấm tại chỗ).
- **Còn:** HD-57 (ray đã thêm Kiểm tra, Ý tưởng, Phiên bản; Ghi chú chờ P-G01, Tài liệu chờ P-T25), HD-61 (trong một lần mở app đã nhớ bảng, bề rộng, nút ẩn; qua lần mở app chờ P-E49), HD-67 (chờ P-E49).
