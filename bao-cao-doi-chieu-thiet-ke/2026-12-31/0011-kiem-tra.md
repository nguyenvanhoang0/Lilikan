# Đối chiếu giao diện · Kiểm tra trong lúc viết (mẫu) · 31/12/2026 00:11 (UTC+07:00)

- **Main** a404b4724a423e1ddc23b87b081ffdc7ef10c252
- **Chuẩn dùng** theo bản sao: A0 (`.ck`, `ckBody`, `ckSecs`), A1.2 #115 và #118, A1.1 mục 6. Canvas gốc không đọc được ở phiên này: phiên không có công cụ đọc trang của artifact thuộc tổ chức khác. Canvas ở bản `1798646454-75b0`, mới hơn bản sao (`1798614438-7b78`).
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium.
  - `#/p/writing-checks-page`: 1.440 px Sáng và Tối, 1.100 px Sáng và Tối; cột 240, 280, 320, 420 và 640 px (hai cột); Chương, bản thảo độc lập, bài tiếng Anh.
  - Tình huống: bình thường, chưa có chữ, đang tải, chỉ đọc, kho bận, kho khóa, tắt Wiki, 21.060 tiếng.
  - `#/p/writing-checks` và bảng Kiểm tra trên ray của `#/p/tool-rail`.
  - Hộp hỏi phạm vi, «Đã bỏ qua», Báo lại, Gắn và Hoàn tác, Sắp xếp và ẩn (kể cả ẩn hết), Xem thêm, lối sang Cần xử lý.
  - Phím: Tab hết cột, Enter, Esc, chỗ focus về. Tương phản ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối. Tương phản cao giả lập của Chromium.
- **Bản nối thật** #1497 (P-E27) đang chờ duyệt, chưa ở `main`. Tôi đọc mã commit `91e3b266`, và chạy màn mẫu của nhánh đó để kiểm riêng HD-279 và HD-282. Chưa chạy cột thật của #1497 trong Soạn thảo.
- **Chưa xem** Windows/WebView2; gõ Telex thật; tình huống lỗi đọc (màn mẫu không có).
- **Tóm tắt** Lệch đáng sửa nhất: bấm một dòng chỉ tới chỗ đầu tiên, không có cách sang chỗ kế. 🔴 0 · 🟠 3 · 🟡 4.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/writing-checks/`. «HTML» là `docs/thiet-ke/bang/A0-Trang-tong.dc.html`. Phiếu đã dựng: P-B98 (màn mẫu), P-E27 (bản nối, #1497).

### HD-279 · 🟠 · Bấm dòng chỉ tới chỗ đầu, không sang được chỗ kế

- **Thiết kế** HTML dòng 4232: bấm dòng thì mở thanh tìm với từ đó, có ‹ › và số thứ tự (dòng 1955, 4451, 4452).
- **App** Tô mọi chỗ rồi cuộn tới chỗ đầu (`live-text.ts:119`). «Hạnh × 8»: tám chỗ ở y từ 146 đến 1.434; cửa sổ 1.440 × 900 thấy bốn, 1.100 × 900 thấy ba. Bấm lại, ↓ hay F3 đều đứng yên. Ở #1497 bấm lại là hết tô, nên vẫn không có cách.
- **Hại** Chương dài thì phải tự cuộn tìm từng chỗ tô. Nặng nhất ở Từ khóa Wiki, vì tên rải khắp Chương; từ lặp thì các chỗ nằm trong 100 tiếng nên thường thấy cùng lúc.
- **Cách thấy lại** `#/p/writing-checks-page`, bấm «Hạnh × 8».
- **Đề xuất** Giữ chốt 25/12 (tô, focus ở lại dòng). Dòng đang tô có thêm «1 / 8» và ‹ ›. Sửa A0 theo, vì A0 còn vẽ thanh tìm.

### HD-280 · 🟠 · Cột thật bỏ «Dự kiến … tiếng» và lối sang Cần xử lý, chưa phiếu nào nhận

- **Thiết kế** HTML dòng 4243 (thanh và câu «Dự kiến 2.000 tiếng · 27 %»), 4463 («N việc của Chương này ở Cần xử lý»). A1.2 #118: cuối Kiểm tra có một dòng dẫn sang việc của Chương.
- **App** Màn mẫu có cả hai. #1497 bỏ cả hai, Bàn giao ghi «vì phiếu không nêu nguồn»; `onreview` ở đó là hàm rỗng (`LiveWritingChecks.svelte:162`).
- **Đề xuất**
  - Độ dài dự kiến: nguồn đã có, khóa `ed.chapter_length`, thanh trạng thái đang đọc (`StudioStatus.svelte:166`). Thêm vào #1497 hoặc một phiếu sau.
  - Số việc của Chương: `lib_review_list` chưa lọc theo Chương. P-G37 sẽ trả Chương ở mỗi hàng; TL ghi phiếu nào nối tiếp.

### HD-281 · 🟠 · «Mở thành khung phụ» chưa phiếu nào nhận

- **Thiết kế** A1.2 #115 (yêu cầu của chủ sản phẩm 24/12): đưa cả mục sang một khung theo bản đang sửa và thu cột; lần mở nhanh không thay mất khung này. HTML dòng 4268 đến 4272, và «Đưa về cột».
- **App** Chưa có. P-B98 để ngoài, chờ P-B99; P-B99 đã xong và để cho «phiếu nối». P-E27 không nhắc. P-E49 chỉ mở Wiki, Ý tưởng, Timeline ở khung. Bố cục hai cột từ 460 px đã dựng cho khung này nhưng cột công cụ tối đa 420 px, nên chưa chỗ nào trong app dùng tới.
- **Đề xuất** Thêm Kiểm tra vào P-E49. Cùng lúc quyết hai ý nhỏ của HTML dòng 4243 cũng chưa ai nhận: «đọc khoảng N phút» và «đang chọn N tiếng».

### HD-282 · 🟡 · Không thấy dòng nào đang được tô trên trang

- **Thiết kế** Thanh tìm mở ra ghi rõ từ đang xem; mỗi dòng có chú giải «Tới chỗ lặp và tô các chỗ trùng» (HTML dòng 4249).
- **App** Rời chuột và focus khỏi dòng thì dòng đó trông như mọi dòng khác, trong khi trang vẫn tô; không có chú giải. #1497 thêm `aria-pressed` nhưng không có kiểu hiện: đo trên nhánh đó, dòng đang tô nền trong suốt, giống dòng bên cạnh. Ảnh `marked-repeat-1440.png` của PR có nền; tôi chỉ thấy nền ấy khi để chuột trên dòng.
- **Đề xuất** Thêm nền `--color-selected` cho `.go[aria-pressed="true"]` ở #1497, và chú giải.

### HD-283 · 🟡 · Hàng hồ sơ: chấm một màu, không nói đoạn nào

- **Thiết kế** HTML dòng 4089, 4258: chấm theo màu thẻ; dòng phụ «Nhân vật · có mặt · đoạn 1–4».
- **App** Mọi chấm màu nhấn, dòng phụ chỉ có loại (`WritingChecks.svelte:255`). P-B98 ghi lệch vì dữ liệu mẫu chưa có; P-E27 và #1497 giữ nguyên, không phiếu nào nhận lại.
- **Đề xuất** Thêm «đoạn …»: kết quả tính đã có vị trí từng chỗ. Màu chấm theo loại sau khi P-F42 thêm token màu thẻ. «Có mặt», «được nhắc» để sau, vì chưa có nguồn.

### HD-284 · 🟡 · Viền nút mờ; Tương phản cao mất thanh tiến độ và chấm

- **Thiết kế** «Sắp xếp và ẩn», ↑ ↓, ba nút phạm vi và số đếm Wiki dùng màu viền điều khiển `--ctl` (HTML dòng 62, 242, 256, 413).
- **App** Đều dùng `--color-line`. Đo «Sắp xếp và ẩn» và nút phạm vi: 1,27 đến 1,61 : 1 ở năm chủ đề. Ở Tương phản cao giả lập, thanh «Dự kiến» và chấm hồ sơ biến mất vì chỉ có màu nền; câu phần trăm vẫn còn.
- **Đề xuất** Đổi sang `--color-control-line`. Thanh và chấm thêm viền hoặc màu hệ thống khi `forced-colors`. P-F42 chỉ sửa ô nhập, chưa kể các nút này.

### HD-285 · 🟡 · Chữ nhỏ hơn thiết kế, tên và dòng phụ gần bằng nhau

| Chỗ | Thiết kế (HTML dòng 398 đến 431) | App |
|---|---|---|
| Tên dòng | 13,5 px | 12,5 px (dòng phụ 12 px) |
| Số ở Lượng chữ và Độ dài | 17 px | 15 px |
| Cách giữa các mục | 18 px | 16 px |
| Thanh dự kiến | cao 5 px | cao 4 px |

- **Đề xuất** Chỉ đáng sửa tên dòng. App chưa có token 13,5 px; dùng 14 px (`--font-size-body`) hoặc sửa thiết kế theo bộ cỡ chữ của app.

## Đã khớp

- **Bốn mục** Đúng tên, thứ tự, số đếm, năm dòng (Wiki sáu) rồi «Xem thêm N»; tắt Wiki thì ẩn mục.
- **Câu chữ** Dòng báo, câu trống, câu ngưỡng, thông báo Bỏ qua và Báo lại đúng chữ A0; bài tiếng Anh dùng «từ» và ngưỡng 80, 30, 150.
- **Bỏ qua** Ba phạm vi, bản thảo độc lập có hai; câu và đoạn bỏ qua tại chỗ; danh sách cuối cột có Báo lại.
- **Focus** Bỏ qua, Gắn, Báo lại, đổi thứ tự, Xem thêm đều giữ focus trong cột; Esc ở hộp hỏi về nút «Bỏ qua».
- **Cỡ** Không cuộn ngang ở mọi bề rộng đã xem; không nút nào dưới 24 px; 640 px thành hai cột.
- **Tương phản chữ** Từ 4,60 : 1 trở lên ở năm chủ đề.
- **Nợ hình P-B98 đã xem trên Chromium** Cột 240 đến 420 px, khung hai cột, hộp hỏi, Sắp xếp và ẩn, Đã bỏ qua, chỗ tô ở Sáng: khớp, trừ các mục trên. Chưa xem trên WebView2.

## Không ghi là lệch

- Các lệnh «Bỏ qua», «Mở», «Báo lại» màu nhấn, không gạch chân; A0 vẽ màu chữ phụ, gạch chân. App đạt từ 5,37 : 1 và dễ nhận là nút hơn: nên sửa thiết kế.
- A0 còn vẽ số trên nút Kiểm tra của ray (HTML dòng 4055) và «cân nhắc tách đôi» (dòng 4041), trái chốt ở P-E27: nên sửa thiết kế.
- Nhãn «Hiện <tên mục>» xuống dòng ở 280 px với hai trong bốn mục: P-B98 đã ghi ở Chỗ lệch.
- Kho chỉ đọc vẫn bấm được «Bỏ qua», «Gắn» mờ mà không nói lý do; «× 8» thay bằng «8 chỗ khớp tên»; điều bỏ qua mất khi tải lại; tắt từng loại báo: P-E27.
- «Mở» rời vùng viết sang trang hồ sơ, A0 mở ở khung phụ: P-E27 đã chốt; đọc hồ sơ cạnh bản văn là P-F15.
- «Đổi ngưỡng…»: Kế hoạch đợt 6 (MD-169). «Thành phần văn bản»: MD-170.
- Dải chỉ đọc nền hồng: HD-127, P-F42.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
