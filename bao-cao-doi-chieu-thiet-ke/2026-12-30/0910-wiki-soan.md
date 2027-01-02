# Đối chiếu giao diện · Wiki: tạo và soạn hồ sơ (mẫu) · 30/12/2026 09:10 (UTC+07:00)

- **Main** f24cfbfc19b7ad30ae3f236d6f19f2f5b3f0248c
- **Chuẩn dùng** theo bản sao: A23 mục 3 (mật độ, ⋯, trùng tên, tách), A15 mục 1 đến 3 (Mục Wiki, hai cách soạn). Hai bảng khác nhau về mật độ thì theo A23, như P-B66 đã chốt. Canvas gốc vẫn ở `1798562687-fc68`; phiên này chỉ đọc được số phiên bản, không đọc được nội dung.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium: `#/p/wiki-new`, `#/p/wiki-edit`.
  - Ảnh ở 1440 × 900 và 1100 × 900, Sáng và Tối; đo màu chữ ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối; ảnh Tương phản cao của trang soạn.
  - Tình huống: thường, lần đầu, chỉ đọc, kho bận, kho khóa, Quan hệ tắt, bộ chọn không khớp, đủ mọi mục, tên dài.
  - Menu Mục Wiki, ⋯ của mục và trường; hộp Gắn nhãn, Thêm hoặc bỏ mục, Tách, Trích dẫn, Bỏ trang mới. Tab, Enter, Esc, Delete, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ Telex thật; kho thật (đây là màn mẫu, P-E31 và P-E53 mới nối). «Đang tải» và «Nhiều mục» của ô Tình huống không đổi gì ở màn này; P-E31 nhận phần đang tải.
- **Tóm tắt** Lệch đáng sửa nhất: chuyển sang Điền trường thì bài đã viết biến mất, không có câu nào nói bài vẫn còn. 🔴 0 · 🟠 4 · 🟡 3.

## Sai lệch

«A15», «A23» kèm số dòng HTML là tệp ở `docs/thiet-ke/bang/`. Tệp app nằm ở `app/src/lib/features/wiki-edit/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

Màn này là bản mẫu, nên đề xuất ghi vào P-E31, P-E53 (cả hai còn «cho») là đủ, không cần phiếu mới.

### HD-157 · 🟠 · Sang Điền trường thì bài đã viết biến mất, không có lời nào

- **Thiết kế** A15 HTML dòng 1267: ở Điền trường, mục có bài hiện «Bài của mục · 6 chữ, vẫn giữ nguyên · chuyển về Bản thảo để xem và sửa».
- **App** Hồ sơ Ông Sáu, Tổng quan có câu «Người giữ chuyến đò cuối ngày.». Bấm Điền trường: mục chỉ còn ô «Vai trong dàn» trống. Hồ sơ con đò cũng mất câu «Thuyền gỗ dùng để đưa người…». `SectionCard.svelte:163` chỉ vẽ bài ở Bản thảo; nhánh Điền trường không có dòng nhắc. Đổi về Bản thảo thì bài còn đủ.
- **Hại** Trông như vừa mất chữ. Sẽ gặp ngay ở app thật: P-E31 mở trang ở Điền trường, P-E53 thêm bài mà không nói Điền trường hiện bài thế nào.
- **Đề xuất** Thêm dòng của A15 vào Bảng ca của P-E53, kèm nút «Mở ở Bản thảo».
- **Phiếu đã dựng** P-B66.

### HD-158 · 🟠 · Bản thảo: mục chưa có bài chỉ là khoảng trắng

- **Thiết kế** A15 HTML dòng 1266, 1267: «Chưa có bài. Gõ để viết về tình trạng, hoặc chuyển sang Điền trường.», rồi các trường còn trống và nút «Điền ở chế độ Điền trường».
- **App** Mục Tình trạng, Đặc tính và công dụng, Chủ sở hữu: giữa tiêu đề và dòng chữ đầu là 53 px trắng, trong đó có ô viết cao 32 px không chữ gợi ý, không viền. Bản thảo cũng không cho biết mục còn trường nào chưa điền. Kho chỉ đọc vẫn chừa khoảng trắng đó.
- **Hại** Không biết bấm vào đâu để viết. Nay còn vòng focus 2 px khi đã bấm vào; P-F01 sẽ bỏ vòng này ở `DocEditor` dùng chung, lúc đó ô trống chỉ còn con trỏ nháy.
- **Đề xuất** Chữ gợi ý mờ trong ô trống; kho chỉ đọc thì bỏ ô. Dòng trường trống: một dòng «Còn 3 trường trống» kèm nút. Ghi vào P-E53, và nhắc P-F01 thử cả ô này.
- **Phiếu đã dựng** P-B66.

### HD-159 · 🟠 · Bản thảo: mục nhỏ viết tại chỗ nhìn như bài nhưng không sửa được

- **Thiết kế** A15 HTML dòng 1243, 1244: mục nhỏ sửa được tên và mô tả ở cả hai cách soạn; mô tả là ô hai dòng. Có «Xóa» (dòng 1239).
- **App**
  - Bản thảo: «Chèo đò ngược con nước» là chữ tĩnh (`SectionCard.svelte:234–235`). Bấm vào không có gì xảy ra, con trỏ ra khung cuộn của trang. Ô viết trống lại nằm ngay phía trên.
  - Điền trường: mô tả là ô một dòng. Câu 120 ký tự rộng 834 px trong ô 700 px, phần cuối bị khuất.
  - Tên mục nhỏ không sửa được, mục nhỏ không xóa được, ở cả hai cách soạn.
- **Đề xuất** Ở Bản thảo, bấm vào mục nhỏ thì sửa tại chỗ; mô tả là ô nhiều dòng tự cao. P-E31 đang ẩn mục viết tại chỗ vì lõi chưa ghi được, nên ghi cho phiếu mở lại phần này.
- **Phiếu đã dựng** P-B66.

### HD-160 · 🟠 · Trích dẫn đã thêm thì không gỡ được

- **Thiết kế** A15 HTML dòng 1234 đến 1237: mỗi trích dẫn có «Mở ở khung phụ», «Chép vào hồ sơ», «Bỏ trích dẫn». Gỡ thì hồ sơ gốc không đổi (dòng 1237).
- **App** Dòng trích dẫn chỉ mở ra xem và «Mở hồ sơ» (`QuoteLine.svelte`). ⋯ của mục không có lệnh gỡ, phím Delete không có tác dụng. Đường duy nhất là Hoàn tác trên thông báo; sau 8 giây thông báo đã tắt. Chọn lại cùng một hồ sơ thì thành hai dòng trích giống nhau.
- **Hại** Chọn nhầm người thì phải bỏ cả mục.
- **Đề xuất** Thêm «Bỏ trích dẫn» có Hoàn tác; hồ sơ đã trích ở mục đó thì không thêm lần hai. P-E31 ẩn Trích dẫn, nên ghi cho phiếu mở lại phần này.
- **Phiếu đã dựng** P-B66 (không ghi ở Chỗ lệch).

### HD-161 · 🟡 · Tên hồ sơ dài bị cắt, không có chỗ nào xem đủ

- **Thiết kế** A15 HTML dòng 946: tên đứng thành dòng riêng 30 px trên trang. A23 chỉ còn tên trên thanh dính, 16 px, không vẽ ca tên dài.
- **App** Tên 87 ký tự cần 662 px, thanh dính chỉ có 419 px ở cả hai cỡ cửa sổ, cắt bằng «…», không có chú giải khi rê (`ProfileEditor.svelte:364`, `675`). Hồ sơ đã có thì không còn chỗ nào khác ghi tên.
- **Đề xuất** Thêm chú giải tên đầy đủ, hoặc cho thanh xuống hai dòng.
- **Phiếu đã dựng** P-B66.

### HD-162 · 🟡 · Mỗi trường ẩn, mỗi mục đã bỏ là một dòng «1 … · »

- **Thiết kế** A23 mục 3: «1 trường ẩn · Neo đậu…», «1 mục đã bỏ · …» là dòng đếm; bảng chỉ vẽ ca một mục.
- **App** Ẩn ba trường thì có ba dòng, dòng nào cũng ghi «1 trường ẩn ở mọi hồ sơ của Truyện» (`SectionCard.svelte:255`); bỏ hai mục thì hai dòng «1 mục đã bỏ». Ẩn trường áp cho cả Truyện, nên hồ sơ nào có mục đó cũng mang ba dòng này.
- **Đề xuất** Gộp mỗi loại một dòng: «3 trường ẩn · Ngoại hình, Sức khỏe, Đang ở», mỗi tên một nút Hiện lại. P-E31 ẩn «Ẩn trường», nên trước mắt chỉ cần cho mục đã bỏ.
- **Phiếu đã dựng** P-B66.

### HD-163 · 🟡 · Chữ của bài và tiêu đề mục

| Chỗ | Thiết kế | App |
|---|---|---|
| Bài của mục | A15 HTML dòng 962: 17 px, không thụt đầu dòng | 18,5 px, dòng 32 px, thụt 26 px, nên chữ lệch khỏi mép trái của trường và trích dẫn ngay dưới |
| Tiêu đề mục | A23 HTML dòng 370: 12 px đậm 600, chữ hoa, giãn 0,04 em | 12,5 px đậm 600, chữ thường. Trang đọc hồ sơ dùng đúng kiểu chữ hoa 12 px, nên bấm «Soạn» là tiêu đề đổi kiểu |

- **Đề xuất** Bỏ thụt đầu dòng ở `BodyEditor.svelte` (tệp này đã muốn bài thẳng mép trái); dùng chung kiểu tiêu đề với trang đọc.
- **Phiếu đã dựng** P-B66.

## Đã khớp

- **Tạo hồ sơ:** trang trống có đúng câu của A15; tạo khi Enter hoặc rời ô; tên trùng thì báo ngay kể cả gõ không dấu («ong sau» ra «Ông Sáu»), Enter chưa tạo, Tab tới hai nút.
- **Bỏ trang mới:** trang đã có nhãn thì hỏi; «Ở lại» trả con trỏ về nút vừa bấm.
- **Mục Wiki:** gắn nhiều nhãn; mục chia Dùng chung, Theo nhãn, Nhãn khác (ẩn sẵn); tên và thứ tự đúng bảng mục của A15, trừ «Ai biết gì» đang tắt ở Truyện mẫu.
- **Mục trống** thu thành một dòng có «+ thêm»; bấm vào là gõ được ngay.
- **Bỏ mục, Ẩn trường, Tách:** đúng lệnh, đúng thứ tự, giữ nội dung, có Hiện lại và Hoàn tác; con trỏ về chỗ làm tiếp được.
- **Trích dẫn** một dòng, bấm mới mở, đọc Tổng quan của hồ sơ gốc.
- **Thanh dính, «Đi tới»:** mục đích dừng dưới thanh, không bị che. Không cuộn ngang ở 1.100 px.
- **Tình huống:** Quan hệ tắt thì trường «từ Quan hệ» ẩn; chỉ đọc thì mọi lệnh ghi mờ, vẫn đổi cách soạn và mở menu; «Thử lại» xong con trỏ về Mục Wiki; `section=status` đặt con trỏ vào mục.
- **Màu:** chữ phụ, liên kết, dòng đã bỏ từ 5,02 : 1 ở năm chủ đề đã đo. Tương phản cao thấy rõ thẻ, nút, cách soạn đang chọn.
- **Nợ hình** P-B66: đã xem trang trống, dải trùng tên, hai cách soạn, các hộp, dòng mục đã bỏ và trường ẩn trên Chromium; lệch ở các mục trên, còn lại khớp. Chưa xem trên WebView2.
- **Đã chốt khác thiết kế, không ghi** (P-B66, Chỗ lệch và Không làm): không ô Loại, không «Tạo hồ sơ», không «Thêm làm bí danh», không số chỗ dùng; không Mốc xem, Gõ nhanh, Tùy chọn; không Thẻ, nhãn nguồn, «Thêm bộ gợi ý», «Toàn hồ sơ»; không gán chữ, chia khung, biểu tượng hồ sơ.
- **Đã có phiếu, không ghi:**
  - Mở trang tạo thì con trỏ chưa ở ô tên: màn thật ở #1249 (P-E05) đã đặt con trỏ vào ô.
  - Hộp mở ra con trỏ ở nút ×: P-F11 hàng 9. Phiếu chỉ kể «hộp có ô nhập»; hộp Gắn nhãn và Thêm hoặc bỏ mục chỉ có ô đánh dấu, hộp Tách chỉ có dropdown, Enter ngay thì hộp Tách đóng mà chưa tách. Nên ghi rõ cả ba vào ca đó.
  - Dải báo nền hồng, viền ô nhập nhạt: P-F42. Vòng focus 2 px quanh bài: P-F01. Dời mục lên xuống, «+ Trường», «+ Mục nhỏ»: P-E31.

## Mục cũ của màn này

Không có, đây là lần soát đầu.
