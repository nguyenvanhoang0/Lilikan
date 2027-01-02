# Đối chiếu giao diện · Wiki: tạo và soạn hồ sơ · 31/12/2026 19:11 (UTC+07:00)

- **Main** 91b6ed97ceb2fea99ae902827dd27da34689c766
- **Chuẩn dùng** theo bản sao: A15 mục 1 đến 3, A23 mục 3, 5. Canvas gốc nay ở `1798709977-b9b2`; lượt này không đọc nội dung canvas.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Lượt hai; trọng tâm là trang soạn thật `#/p/wiki-edit?id=…` của P-E31, xem thêm `#/p/wiki-new` và một hộp ở `#/p/wiki-edit-sample`.
  - 1440 × 900 (Sáng), 1100 × 900 (Tối); màu chữ đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối; ảnh Tương phản cao.
  - Hồ sơ có đủ năm kiểu trường, mục nhỏ, mục đã bỏ. Tình huống: trang trống, chỉ đọc, Wiki tắt, Lưu trữ, đọc lỗi, ghi lỗi, ghi chậm, tên dài 95 ký tự.
  - Menu «+ Trường», ⋯ của mục và mục nhỏ, ô lựa chọn; hộp Tạo trường, Chọn hồ sơ, Mục nhỏ, Đổi tên, Nhãn, Thêm hoặc bỏ mục, Rời trang. Tab, Enter, Esc, chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ Telex thật; lõi thật; hồ sơ 18 mục, 40 trường; mục đã có bài (P-E53); hồ sơ Dùng chung; màn «Đang mở hồ sơ…»; hai màn mẫu ngoài hộp Trích dẫn.
- **Tóm tắt** Lệch đáng sửa nhất: trường chữ dài chỉ thấy chưa tới một nửa, kể cả khi kho chỉ đọc. 🔴 0 · 🟠 4 · 🟡 4.

## Sai lệch

Số dòng của A15, A23 là bản chữ ở `docs/thiet-ke/van-ban/`; ghi «HTML» là tệp ở `docs/thiet-ke/bang/`. Tệp app nằm ở `app/src/lib/features/wiki-edit/`. HD-383 đến HD-388 thấy ở ít nhất hai lần mở màn. Phiếu đã dựng của cả tám mục: P-E31 (xong).

### HD-383 · 🟠 · Trường chữ dài bị cắt, không có cách xem đủ

- **Thiết kế** A15 HTML dòng 972, 977: danh sách trường một cột, nhãn 160 px, ô giá trị chiếm hết phần còn lại. A23 mục 3: giá trị là chữ tự xuống dòng.
- **App** Hai cột (`LiveFields.svelte:151`), mỗi ô một dòng (`LiveField.svelte:138`). Ô chữ rộng 329 px ở cả hai cỡ cửa sổ.
  - «Ngoại hình» 106 ký tự cần 712 px: thấy «Gầy, da sạm nắng gió, bàn tay chai vì cầm chèo h», mất hơn nửa câu.
  - «Mô tả» 49 ký tự đã bị cắt. Không có chú giải. Mục chỉ có một trường thì nửa phải vẫn bỏ trống.
  - Kho chỉ đọc và hồ sơ ở Lưu trữ: ô bị khóa, vẫn cắt như vậy.
- **Hại** Ngoại hình, Tính cách, Giọng nói thường dài hơn một dòng; muốn đọc lại phải sang Bản thảo hoặc về trang hồ sơ.
- **Cách thấy lại** Điền câu trên 50 ký tự vào một trường kiểu Chữ.
- **Đề xuất** Trường kiểu Chữ là ô tự cao, chiếm cả hàng; số, ngày, lựa chọn giữ hai cột. Chưa có phiếu: P-F42 hàng 4b chỉ sửa viền, HD-159 chỉ nói mục viết tại chỗ.

### HD-384 · 🟠 · «Xuống dưới» làm mất con trỏ, «Lên trên» thì không

- **Thiết kế** A15 dòng 136: đổi chỗ bằng ⋯ hoặc Alt+↑ ↓, tức là làm liền nhiều lần được.
- **App** «Tổng quan», «Tình trạng» › Xuống dưới: con trỏ về `body`. Mục nhỏ «Chèo đò ngược con nước» cũng vậy. «Lên trên» thì con trỏ ở lại ⋯ của mục. Nơi gọi: `ProfileEditor.svelte:493`, `LiveSection.svelte:65`.
- **Hại** Đưa một mục xuống ba bậc bằng bàn phím phải tìm lại nút ⋯ ba lần; lượt đo mất 9 lần Tab mới tới ⋯ đầu tiên. Kéo ⠿ và Alt+↑ ↓ chưa có nên ⋯ là đường duy nhất.
- **Đề xuất** Dời xong thì trả con trỏ về ⋯ của đúng mục đó, ở cả mục lớn và mục nhỏ.

### HD-385 · 🟠 · Hộp chọn hồ sơ cho trường: hai hồ sơ cùng tên giống hệt nhau

- **Thiết kế** A23 dòng 198, 240: bộ chọn cho phân biệt hồ sơ trùng tên, có xem trước loại. A23 dòng 172: không khớp thì kèm «Xem cả Truyện» và «Tạo hồ sơ».
- **App** Hai hồ sơ «Bến Cầu Gió», một Địa điểm, một Tổ chức: hộp hiện hai dòng y hệt; chọn cả hai thì trường có hai thẻ y hệt. Hộp Trích dẫn ở màn mẫu dùng cùng thành phần và có loại («Hạnh · Nhân vật»), vì trang thật không truyền `typeNames` (`LiveField.svelte:174`, `ProfilePicker.svelte:26`).
  - Không khớp thì chỉ có «Không có hồ sơ khớp.».
  - Ở ô tìm, ↓ không vào danh sách; phải Tab.
- **Hại** Gắn nhầm người mà không biết.
- **Đề xuất** Hiện loại, thêm tóm tắt khi vẫn trùng; danh sách hồ sơ của lõi đã trả cả hai. ↓ làm như hàng 9c của P-F45. «Tạo hồ sơ» để TL quyết.

### HD-386 · 🟠 · Gõ sai tên trường hay lựa chọn thì không sửa được

- **Thiết kế** A23 dòng 84, 244: ⋯ của trường có «Đổi tên trường…» và «Ẩn trường».
- **App** Trường không có ⋯. Trường «Tên con đò» gõ sai thì tên sai ở lại «+ Trường» của mọi hồ sơ trong Truyện; lựa chọn thêm bằng «+ Thêm lựa chọn…» cũng vậy.
- **Phiếu** Ẩn trường đã có chỗ ở Kế hoạch đợt 6, M2 bước 3. Đổi tên thì chưa thấy: P-B66 bỏ vì «chưa có màn đích», P-E31 không nhắc, `lenh_nen_v0.toml` dòng 138 đến 141 chỉ có lệnh liệt kê, tạo và thêm. P-M02 đã chốt đổi tên giữ nguyên giá trị.
- **Đề xuất** Thêm đổi tên trường, đổi tên lựa chọn vào M2 bước 3, làm cùng ⋯ của trường.

### HD-387 · 🟡 · «+ thêm» ở mục trống chưa cho gõ

- **Thiết kế** A15 dòng 133: bấm «+ thêm» mở mục đầy đủ để viết.
- **App** «Tính cách và động cơ» › «+ thêm»: mục mở ra không có ô nào, con trỏ vào tiêu đề; Tab hai lần mới tới «+ Trường». Địa chỉ có `section=personality` cũng dừng ở tiêu đề. `SectionCard.svelte:139` chỉ tìm ô gõ. Ở bản mẫu lượt 30/12 thì gõ được ngay.
- **Đề xuất** Ở Điền trường, không có ô nào thì con trỏ vào «+ Trường». P-E53 lo Bản thảo, nên thêm một dòng ở đó.

### HD-388 · 🟡 · «Thử lại» xong thì con trỏ về `body`

- **App** Ba chỗ: dưới ô trường (`LiveField.svelte:151`), dưới Tóm tắt (`LiveEditor.svelte:106`), màn đọc lỗi. Hai chỗ đầu nút biến mất khi đã lưu.
- **Đề xuất** Về đúng ô vừa lưu; màn đọc lỗi thì về tên hồ sơ, như trang đọc đã làm (HD-152).

### HD-389 · 🟡 · Bấm «Soạn» thì cả trang nhảy chỗ

| Phần | Trang đọc | Trang soạn |
|---|---|---|
| Thẻ mục, cửa sổ 1440 px | x 190, rộng 1.116 px | x 419, rộng 760 px |
| Tên hồ sơ | có chân, 18,5 px | không chân, 15 px đậm |
| Nút về | «← Quay lại», chữ trơn | «Về trang hồ sơ», nút có viền, không mũi tên |

- **Thiết kế** A23 mục 3 vẽ hồ sơ và lệnh sửa trên cùng một trang; tên ở thanh dính 16 px (HTML dòng 360).
- **Đề xuất** Dùng chung bề rộng, mép trái, kiểu tên và nút về. Nên làm cùng HD-383, vì trang rộng hơn thì ô cũng rộng hơn. Nếu P-E49 sắp đưa trang này vào tab Soạn thảo thì để tới đó.

### HD-390 · 🟡 · «+ Mục nhỏ» là nút nổi nhất ở mọi mục

- **Thiết kế** A23 dòng 133: trang soạn còn 10 điều khiển trong khung 1440 × 900. A15 đặt «+ Mục nhỏ» trong menu Mục Wiki.
- **App** 21 điều khiển ở cùng khung, kể cả ô nhập. Mục nào mở ra cũng có hai hàng nút: «+ Trường» 12,5 px không viền, chữ thụt vào 13 px; dưới nó «+ Mục nhỏ» 14 px có viền đậm, tuy ít dùng hơn. Bản thảo cũng có nút viền này.
- **Không ghi là lệch** P-E31 đã chốt hai nút nằm ở cuối mục; mục này chỉ nói về hình.
- **Đề xuất** Hai nút cùng một hàng, cùng kiểu không viền, thẳng mép trái với ô.

## Đã khớp

- **Năm kiểu trường, «+ Trường», Tạo trường:** con trỏ vào ô tên khi mở hộp. «1.500» và «khoảng 60» được báo dưới ô, chữ còn nguyên; «1500», «1,5» nhận.
- **Bỏ mục, Hiện lại, Hoàn tác:** con trỏ sang «Hiện lại», rồi về tiêu đề mục. Mục nhỏ thêm xong thì vào tiêu đề, đổi tên xong thì về ⋯.
- **Rời trang khi lưu lỗi:** hộp nêu đúng tên ô; Esc ở lại, chữ còn nguyên.
- **Trang trống, tên trùng ở `#/p/wiki-new`:** đúng câu của A15; gõ «ong sau» ra «Ông Sáu».
- **Chỉ đọc, Wiki tắt, Lưu trữ:** xem được, mọi lệnh ghi mờ hoặc ẩn. Không cuộn ngang ở 1.100 px. Tương phản cao thấy rõ thẻ, ô và cách soạn đang chọn.
- **Màu chữ** tiêu đề mục, loại, liên kết, dòng đã bỏ, nhãn trường: từ 5,02 : 1 ở năm chủ đề đã đo.
- **Nợ hình P-E31** đã xem trên Chromium: năm kiểu ô, «+ Trường», mục nhỏ và ⋯, dòng gộp mục đã bỏ, Tóm tắt, hộp tạo trường, hộp rời trang. Lệch ở tám mục trên; chưa xem WebView2.
- **Đã có mã, không ghi mới:**
  - Hồ sơ ở Lưu trữ ghi «Khôi phục để sửa tiếp.» mà không có nút nào dẫn tới Lưu trữ: cùng loại với HD-381; P-F54 hàng 17 mới nói trang đọc, nên kể thêm trang soạn.
  - Wiki tắt không có «Mở Bộ công cụ»: HD-378, P-F62 hàng 12c kể trang tạo và trang hồ sơ, nên kể thêm trang soạn.
  - Lưu xong hay đang lưu đều không có dấu nào trên trang, còn A1.1 dòng 74 ghi «Mọi thay đổi đã lưu»: thuộc HD-71, đang chờ chủ dự án. Đây là màn ngoài Soạn thảo có tự lưu, nên tính vào khi chốt.
  - Hộp rời trang mở với con trỏ ở nút ×: P-F42.

## Mục cũ của màn này

- **HD-161 đã sửa:** tên 95 ký tự vẫn cắt ở 419 px nhưng có chú giải đủ tên.
- **HD-162 sửa phần mục đã bỏ:** «2 mục đã bỏ · Tình trạng · Hành trình và dấu vết» trên một dòng, mỗi tên một nút. Ẩn trường còn ở đợt 6.
- **HD-163 sửa phần tiêu đề:** 12 px đậm 600, chữ hoa, giãn 0,48 px. Phần bài chờ P-E53.
- **HD-157, HD-158 còn chờ P-E53.** Trang thật hiện «Chưa viết bài ở đây.»; chưa thử mục đã có bài.
- **HD-159, HD-160 không gặp ở trang thật** vì P-E31 ẩn mục viết tại chỗ và Trích dẫn; còn ở Kế hoạch đợt 6. Chưa đo lại ở màn mẫu.

**Danh mục soát cần sửa:** `ra_soat.toml` còn ghi màn này là mẫu, mở bằng `#/p/wiki-new, #/p/wiki-edit`. Nay hai địa chỉ đó là màn thật, `wiki-edit` cần `?id=`; bản mẫu là `wiki-new-sample`, `wiki-edit-sample`. Trang tạo thật nằm ở `features/wiki-browse/`.
