# Đối chiếu giao diện · Soạn thảo: vùng viết, thanh công cụ, menu (lượt ba) · 01/01/2027 13:13 (UTC+07:00)

- **Main** 1abae5b0aa63166cc19ab191440204667bf2ccaa
- **Chuẩn dùng** theo bản sao: A0 (vùng viết, menu «Thêm»), T2, Hệ thiết kế, Trạng thái §2, A19 (Tập trung), A11. Canvas gốc không mở được nội dung ở phiên chạy tự động.
- **Vì sao soát lại** từ lượt 31/12 06:13, màn có thêm tờ giấy và bấm chỗ trống để viết (P-F01), gạch chân, gạch ngang, liên kết và menu «Thêm» (P-F07), Tập trung (P-E87), phông và cỡ chữ (P-E57), tự đóng ngoặc (P-F75).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ: 1440 × 900, 1100 × 900; thêm 1920 × 1000 cho câu báo, và 900, 760, 640, 560 px cho thanh định dạng.
  - Chủ đề: Sáng, Tối; Tương phản cao giả lập; Ngà, Đồng cỏ, Giấy ấm chỉ đo giấy, viền, bóng.
  - Tình huống: Chương 1, 2, 3, 12 và 30 đoạn, kho chỉ đọc, đang tải, lỗi mở, lưu lỗi vì ổ đầy khi Tập trung, bài có nội dung của bản mới hơn.
  - Đã mở: «Chèn», «Thêm», ⋯ khi hẹp, ⋯ của tài liệu, menu chuột phải trên chữ thường, liên kết và giấy trống; thanh nổi; hộp Liên kết (thêm, sửa, lỗi, không bôi chữ); thanh Tìm và hàng Thay; cột Phiên bản, Ý tưởng ở 1100 và 1440 px.
  - Tập trung: vào bằng F11, ⋯, Bảng lệnh; ra bằng Esc; dải khung ở mép trên.
  - Bàn phím: F6, mũi tên và Esc ở menu, Enter ở mục menu, Ctrl+K, F, H, A, End.
- **Chưa xem** Windows/WebView2; Tương phản cao thật; Telex, VNI; mở liên kết bằng trình duyệt của máy; cỡ chữ và phông đổi từ Cài đặt (chỉ đổi biến CSS); Tập trung khi có hai khung; kiểu rỗng của kho (Soạn thảo không có Chương thuộc màn tab).
- **Tóm tắt** Lệch đáng sửa nhất: câu báo «Chương này được viết bằng bản Lilikan mới hơn» rơi ra ngoài tờ giấy, mép giấy cắt ngang chữ. 🔴 0 · 🟠 2 · 🟡 3. Sáu mục cũ đã sửa, một mục sửa một phần.

## Sai lệch

Số dòng HTML là của `bang/A0-Trang-tong.dc.html`. Mục nào cũng thấy ở ít nhất hai lần mở màn khác nhau.

### HD-465 · 🟠 · Câu báo bài của bản mới hơn nằm ngoài tờ giấy; nút mờ không nói lý do

- **Thiết kế** Bản sao không vẽ câu này; P-F07 Bất biến 4 đòi mở chỉ đọc «kèm câu». T2 §4 (dòng 57–66): khung khóa thì nút «hiện, mờ… nêu lý do». T2 §2 (dòng 36): khung khóa thì «Tìm được».
- **App** Câu báo đứng ở mép trái vùng khung, mép giấy chạy ngang qua chữ:

| Cửa sổ | Câu báo (x) | Tờ giấy (x) | Cột chữ bắt đầu |
|---|---|---|---|
| 1100 | 160 đến 444 | 184,5 đến 1.011,5 | 255,5 |
| 1440 | 160 đến 444 | 354,5 đến 1.181,5 | 425,5 |
| 1920 | 160 đến 444 | 594,5 đến 1.421,5 | 665,5 |

  Ở 1920 px câu nằm hẳn trên nền bàn, chữ xám 12,5 px, dễ bỏ qua. P-F01 chuyển lề giấy vào đệm của `.ProseMirror`, còn `.foreign` (`DocEditor.svelte:126, 137`) đứng ngoài nên không còn lề.
- **Kèm theo** Cả chín nút của thanh định dạng mờ mà chú giải chỉ ghi như thường, ví dụ «Đậm (Ctrl+B)»: `formatLock` (`StudioPage.svelte:418`) chỉ biết kho chỉ đọc và khung khác. «Tìm» cũng mờ, trong khi Ctrl+F vẫn mở được thanh Tìm.
- **Cách thấy lại** Dữ liệu mẫu có một khối kiểu lạ trong bài, mở Chương.
- **Đề xuất** Cho câu báo cùng lề với cột chữ, hoặc dùng dải báo như kho chỉ đọc. Thêm lý do thứ ba cho nút mờ. Nên vào P-F88 hàng 14: #1706 đang sửa đúng đoạn này nhưng mới chỉ đổi chữ. Phần «Tìm» đi cùng P-F91 Phần 2 ca 6.
- **Phiếu đã dựng** P-F07, P-F01.

### HD-466 · 🟠 · Bôi chữ rồi Ctrl+K: phải bấm Esc hai lần mới đóng được hộp Liên kết

- **Thiết kế** A11 (bản chữ dòng 84, 98): Esc đóng cửa sổ. T2 §3 (dòng 54): Esc đóng thanh nổi khi đang ở bài.
- **App** Thanh nổi không tắt khi hộp mở, còn thấy mờ dưới lớp phủ. Esc đầu tiên tắt thanh đó, hộp đứng yên; Esc thứ hai mới đóng hộp. Nguyên nhân: `SelectionLayer.svelte:170` nghe Esc ở cửa sổ và nhận phím trước hộp.

| Cách mở hộp | Thanh nổi lúc hộp mở | Số lần Esc |
|---|---|---|
| Bấm đúp một chữ, Ctrl+K | còn | 2 |
| Kéo chuột bôi, Ctrl+K | còn | 2 |
| Bôi chữ, Thêm › Liên kết… | đã tắt | 1 |
| Chỉ đặt con trỏ, Ctrl+K | không có | 1 |

  Mở nhanh, Bảng lệnh, ô Ghi ý và hộp Tạo cảnh mở lúc đang bôi chữ thì chỉ cần một Esc.
- **Cách thấy lại** Bấm đúp một chữ, Ctrl+K, Esc.
- **Đề xuất** Ẩn thanh nổi khi hộp Liên kết mở, như đã làm với thanh Tìm (HD-43). Nên vào P-F91 Phần 2 ca 5: ca này mới kể thanh Tìm và menu.
- **Phiếu đã dựng** P-F07, P-F03.

### HD-467 · 🟡 · Tập trung ở đầu Chương: dải lỗi lưu và thanh Tìm đứng giữa khoảng trống

- **Thiết kế** Trạng thái §2 (dòng 14–20) và P-E87 Bất biến 2: lỗi hiện ở đầu vùng viết. A0 (HTML dòng 1944): thanh Tìm ngay dưới thanh định dạng.
- **App** Khoảng trống tạm giữ dòng chữ đứng yên (`--focus-lead`, `DocFrame.svelte:429`) nằm trên hai dải này. Thanh định dạng hết ở y 49, dải lỗi và thanh Tìm bắt đầu ở y 153, cách 104 px; bình thường cách 24 px. Cuộn 400 px, hoặc vào Tập trung ở đoạn 21, thì thanh Tìm về y 49.
- **Cách thấy lại** Con trỏ ở đoạn 1 hoặc 5, F11, Ctrl+F.
- **Đề xuất** Đặt khoảng trống tạm dưới hai dải, hoặc bớt nó đi đúng bằng chiều cao dải vừa hiện; cách sau còn giúp bài ít bị đẩy xuống.
- **Phiếu đã dựng** P-E87.

### HD-468 · 🟡 · Tương phản cao: viền focus chạy ra nền bàn, cắt ngang tờ giấy

- **Thiết kế** T2 §7 đòi thấy được focus; P-F01 ca 8 giữ viền ở Tương phản cao. Bản sao không vẽ viền này.
- **App** Viền 2 px bám `.ProseMirror`, nay rộng hết khung (`DocPane.svelte:999`): 160 đến 1.368 px, trong khi giấy từ 354,5 đến 1.181,5 px. Cạnh trên của viền cắt giấy giữa tên bài và đoạn đầu, hai cạnh bên nằm trên nền bàn. Ở 1100 px cũng vậy (160 đến 1.028; giấy 184,5 đến 1.011,5).
- **Cách thấy lại** Playwright `forcedColors: "active"`, bấm vào bài.
- **Đề xuất** Vẽ viền ở tờ giấy (`[data-sheet]`) khi bài bên trong có focus. Nên vào P-F91 ca 7, ca này đang giữ viền ở Tương phản cao.
- **Phiếu đã dựng** P-F01.

### HD-469 · 🟡 · Menu «Thêm»: bốn mục không thẳng hàng

- **Thiết kế** A0 (HTML dòng 1939): mục nào cũng có biểu tượng 17 px đứng trước, nên chữ thẳng một cột.
- **App** «Gạch chân», «Gạch ngang» bắt đầu ở x 644, «Liên kết…», «Xóa định dạng» ở x 620, lệch 24 px. Chỗ của dấu ✓ chỉ chừa cho mục bật, tắt được (`FormatMenu.svelte:163`). Menu chuột phải cùng màn thì thẳng hàng.
- **Cách thấy lại** Bấm «Thêm» trên thanh định dạng.
- **Đề xuất** Nhóm nào có mục ✓ thì mọi mục đều chừa chỗ, hoặc thêm bốn biểu tượng của A0 (`EP.underline`, `strike`, `link`, `clear`). Nên vào P-F94 hàng 13, hàng này cũng chạm menu «Thêm».
- **Phiếu đã dựng** P-F07.

## Đã khớp

- **Tờ giấy:** 827 px, đứng giữa ở 1100 và 1440 px, chữ 685 px, viền 1 px, không bóng ở năm chủ đề. Mở cột ở 1100 px thì giấy chiếm hết 596 px.
- **Bấm để viết:** bấm giấy trống hay nền bàn rồi gõ, chữ vào bài. Gõ cuối Chương 30 đoạn: đáy dòng ở y 596, khung hết ở 829.
- **Tiêu đề:** trong bài đậm 600; tên bài 35 px đậm 500; dòng nhỏ 11 px.
- **Gạch chân, gạch ngang, liên kết:** hiện đúng ở Sáng, Tối, Tương phản cao; menu «Thêm» có ✓ đúng chỗ con trỏ.
- **Hộp Liên kết:** con trỏ vào ô Địa chỉ; có ô «Chữ hiện ra» khi chưa bôi; sửa thì có «Gỡ liên kết»; địa chỉ sai báo ngay dưới ô. Lưu, Hủy xong về bài, gõ tiếp không dính vào liên kết.
- **Tập trung:** dòng con trỏ đứng yên khi vào và ra (y 555); ba lối vào, gõ được ngay; mép trên 4 px làm dải khung hiện; Esc đóng thanh Tìm trước rồi mới thoát; kho chỉ đọc vào được.
- **Lưu lỗi khi Tập trung:** hàng chân nêu giờ và «Thử lại», dải nêu nguyên nhân; thử lại xong focus về bài.
- **Ngoặc:** gõ «(» có sẵn «)»; bôi một chữ rồi gõ dấu kép thì bọc chữ đó.
- **F6** đi đủ sáu vùng. Thanh định dạng còn đủ nút ở 900 và 760 px, và khi mở cột ở 1100 px. Không cuộn ngang ở 1100 px.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-F01: giấy một khung, đầu giấy, thanh trạng thái sát mép khớp; viền ở Tương phản cao lệch (HD-468). Chưa xem hai khung.
- P-F07: màu liên kết, gạch chân, gạch ngang trong bài khớp; câu báo lệch (HD-465), menu «Thêm» lệch (HD-469). Chưa xem ở So sánh.
- P-E87: hàng chân, dải khung trượt khớp; dòng lỗi và khoảng trống tạm lệch (HD-467).
- P-F75: thanh nổi ôm sát nút, khớp.

**Thấy nhưng không ghi thành mục:**

- Cỡ «Rất lớn» (26 px) chữ rộng 963 px, tràn ngoài giấy 827 px: P-F91 ca 8b.
- «Thêm» đứng cạnh «Chèn»; A0 đặt sau «Tìm» ở mép phải, T2 §1 xếp như app. Nên sửa A0.
- Dưới 560 px vùng viết, «Thêm» dồn vào ⋯, trong khi T2 §5 ghi không bao giờ thu. Cửa sổ từ 1100 px với cột Phiên bản, Ý tưởng mở chưa tới mức đó.
- Không chỗ nào nói Ctrl+bấm để mở liên kết: không chú giải, menu chuột phải không có lệnh. Thiết kế cũng chưa vẽ; nên hỏi ở lượt đối chiếu mục đích.
- Gõ «lilikan.vn» bị từ chối: P-F88 hàng 15. Bốn lệnh của «Thêm» không có ở Bảng lệnh: P-F94 hàng 13.

## Mục cũ của màn này

| Mã | Nay | Ghi chú |
|---|---|---|
| HD-34, HD-35, HD-36, HD-37, HD-44 | đã sửa (P-F01) | số đo ở mục «Đã khớp» |
| HD-39 | sửa một phần (P-F07) | còn danh sách, đánh số, trích dẫn. P-F07 để «phiếu sau», nay vẫn chỉ có issue #383; ED-02 xếp P0. Cần TL viết phiếu hoặc ghi là để sau V1 |
| HD-41 | còn | ⋯ của tài liệu có thêm «Tập trung»; P-F05 |
| HD-311 | còn | cuộn 600 px: thanh ở y 8; Ctrl+A từ giữa bài: y 842. P-F81 đã gộp vào P-F91 Phần 2 |
| HD-312 | còn | Esc ở bài, thanh vẫn ở chỗ cũ; P-F91 |
| HD-313 | còn | nút «Tìm» mờ và tên «Kiểu đoạn: Kiểu đoạn»; P-F91 |
| HD-314 | chưa đo lại | P-F42 (#1667) đang mở |
| HD-315 | đã sửa (P-F75) | thanh một nút «Chép» nay rộng 57,5 px |
