# Đối chiếu giao diện · Cài đặt soạn thảo, mẫu (lượt hai) · 31/12/2026 15:09 (UTC+07:00)

- **Main** 6cc2cc3b3fbfbe4ebcff20a95cf44fca1ac7485f
- **Chuẩn dùng** theo bản sao: A22 mục 2 (nhóm Soạn thảo), mục 3; A0, nhóm Cài đặt › Soạn thảo (HTML dòng 4632–4664); A1.1 mục 4; P10b dòng 40. Phiên này không mở canvas gốc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium. Trọng tâm là phần mới từ lượt trước: hai dòng «Tự đóng ngoặc», «Kiểu ngoặc kép» (P-F75) và chỗ con trỏ khi mở hộp (P-F11).
  - `#/p/settings-writing`: 1440 × 900 và 1100 × 900, ở Sáng và Tối; 820 × 900 ở Sáng. Màu thẻ đo thêm ở Ngà. Tương phản cao giả lập.
  - Tình huống: bình thường, lần đầu, không khớp lọc, 200 thẻ, kho chỉ đọc, kho khóa.
  - Hộp: Thêm mục (để trống, trùng tên, tên 89 ký tự), Đổi tên hoặc màu, Xem trước khi đổi tên và khi ẩn, thông báo có Hoàn tác. Đủ ba danh sách.
  - `#/p/story-settings`: màn chính ở Sáng và Tối, hộp «Chọn cách nhận bộ của Thư viện», «Chuyển thành bản riêng?».
  - Tab hết một vòng; Space, Enter ở công tắc; mũi tên ở nhóm nút; Esc và chỗ con trỏ về.
- **Chưa xem** Windows/WebView2; gõ ngoặc thật trong vùng viết (màn này không nối với trình soạn, thuộc lượt soát Soạn thảo); Giấy ấm, Đồng cỏ; gộp mục và áp bộ tới cuối (lượt trước đã xem, mã phần đó không đổi). Màn mẫu không dựng riêng «đang tải» và «lỗi». App thật chưa có nhóm Soạn thảo (P-E57).
- **Tóm tắt** Phần mới chỉ lệch nhỏ. Đáng làm trước là HD-360: P-E57 sắp có người nhận mà chưa nói hai dòng ngoặc nằm ở khối nào. 🔴 0 · 🟠 0 · 🟡 2. Tám mục cũ còn nguyên.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/settings-writing/` nếu không ghi khác. Cả hai mục đều thấy ở hai lần mở màn.

### HD-359 · 🟡 · Công tắc không có chữ «Bật», «Tắt»; mới chỉ nhóm Dữ liệu có phiếu sửa

- **Thiết kế** A1.1 mục 4, dòng 100: «Luôn có chữ Bật / Tắt bên cạnh, không chỉ dựa vào màu». A22 HTML dòng 464 vẽ chữ «Tắt» cạnh công tắc Tô vai trò.
- **App** Hai công tắc của màn, «Tô vai trò trong vùng viết» và «Tự đóng ngoặc», rộng 48 px và không có chữ nào (`WritingSettings.svelte`, `hideLabel`).
- **Vì sao ghi lúc này** Bảng «Chỗ lệch» của P-B78 để dòng Tô vai trò cho lô duyệt hình quyết, chưa chốt. P-F42 Phần 2 hàng 10 đã nhận thêm chữ, nhưng chỉ cho Cài đặt › Dữ liệu. P-E57 sắp đưa thêm hai công tắc ra app thật (Tự đóng ngoặc, Gạch chân lỗi chính tả). Làm đúng từng phiếu thì hai nhóm cạnh nhau trong Cài đặt có hai kiểu công tắc.
- **Cách thấy lại** Mở `#/p/settings-writing`, nhìn khối Quy ước biên tập.
- **Đề xuất** Cho `Switch` tự hiện «Bật», «Tắt» khi nhãn ẩn, sửa một lần ở P-F42 cạnh hàng 1 và 2. Chữ này cũng giúp ở Tương phản cao (HD-125).
- **Phiếu đã dựng** P-B78, P-F75.

### HD-360 · 🟡 · Hai dòng ngoặc: thứ tự khác A0, và P-E57 chưa nói đặt ở khối nào

- **Thiết kế** A0 HTML dòng 4645–4652, khối Quy ước biên tập: «Kiểu ngoặc kép» đứng đầu, kế tới dòng tự đổi ngoặc, rồi mới tới Bộ định dạng vai trò và Tô vai trò. A22 không vẽ các dòng ngoặc.
- **App** Cùng khối nhưng ngược thứ tự: Bộ định dạng vai trò (y 206), Tô vai trò (271), Tự đóng ngoặc (336), Kiểu ngoặc kép (401).
- **Hại** Ở màn mẫu thì nhỏ. Khi nối thật thì dễ làm sai: Hợp đồng của P-E57 ghi bản thật «chỉ hiện khối Chữ và ô độ dài», «Quy ước biên tập… không hiện», rồi ở dòng cuối lại thêm hai dòng ngoặc mà không nói nằm ở đâu. Người làm có thể xếp chúng vào khối Chữ.
- **Cách thấy lại** Mở `#/p/settings-writing`, đọc bốn dòng đầu; so với A0.
- **Đề xuất** P-E57 thêm một câu: hiện khối Quy ước biên tập với đúng hai dòng, Kiểu ngoặc kép rồi Tự đóng ngoặc. Màn mẫu đổi thứ tự cùng lúc.
- **Phiếu đã dựng** P-F75; P-E57 đang `san_sang`, chưa ai nhận.

## Đã khớp

- **Hai dòng mới:** cùng cỡ với các dòng cạnh nó (cao 65 px, tên 14 px, mô tả 12,5 px), không tràn ở 1.100 và 820 px. Space và Enter đổi công tắc; Tab vào nút đang chọn, mũi tên đổi kiểu và quay vòng. Kho chỉ đọc thì cả hai khóa.
- **Chỗ con trỏ khi mở hộp (P-F11):** Thêm mục và Đổi tên vào ô Tên, «Chọn cách nhận bộ» vào lựa chọn đang chọn. Esc thì về đúng nút đã mở. Ẩn xong thì về «Hiện lại» của hàng đó.
- **Hộp và thông báo:** để trống hoặc trùng tên thì «Áp dụng» mờ; «ben song» trùng «Bến sông», đủ ba lựa chọn và Hủy. Xem trước nêu số Truyện tham chiếu, số hồ sơ hoặc cảnh. Tên 89 ký tự xuống dòng, không đẩy nút.
- **Tình huống:** câu danh sách trống, không khớp, kho chỉ đọc, kho khóa như lượt trước; lệnh ghi trong danh sách mờ, vẫn đổi danh sách được.
- **Nợ hình:** P-F75, hai dòng ở Cài đặt nay đã xem trên Chromium: lệch ở HD-359, HD-360. Hai phần còn lại của nợ hình đó (thanh nổi, màn «Cảnh ở nơi đang viết») không thuộc màn này. P-B78: phần công tắc nay ghi ở HD-359. Còn Windows.
- **Đã chốt khác thiết kế, không ghi:** chỉ có «Cong», «Thẳng», không có « … »; «Tự đóng ngoặc» thay «Tự đổi ngoặc thẳng»; không tự đổi «...» (P-F75).
- **Các dòng khác A0 vẽ ở nhóm này, đã có nơi nhận, không ghi:** cỡ chữ lớn, chữ mẫu, chính tả, độ dài Chương (P-E57); giãn dòng, chiều rộng dòng (Kế hoạch đợt 6, MD-141); tắt từng loại báo của Kiểm tra (P-E27), ngưỡng riêng (đợt 6, MD-169); nút ↺ (P-F33); kiểu ngoặc theo Truyện hay theo máy (chờ chủ dự án, MD-265).

## Mục cũ của màn này

Không mục nào đã sửa. P-F42 đang `san_sang`, mô phỏng cần vòng 2, chưa ai nhận.

- **Còn, đã chạy lại:**
  - HD-122: Tím vẫn `rgb(224, 174, 138)`; Xanh lam vẫn `rgb(35, 61, 50)` ở Sáng, `rgb(239, 234, 218)` ở Ngà, `rgb(18, 35, 28)` ở Tối.
  - HD-124: kho chỉ đọc, công tắc khóa vẫn độ mờ 1. Nay dễ nhầm hơn, vì «Tự đóng ngoặc» bật sẵn nên khóa rồi vẫn xanh đậm.
  - HD-125: Tương phản cao, «Tự đóng ngoặc» lúc bật và lúc tắt giống nhau từng byte ảnh; năm ô màu trắng, ô Tím đen.
  - HD-126: ô tìm vẫn viền 1 px màu đường kẻ; chữ gợi ý vẫn xám của trình duyệt, `rgb(117, 117, 117)`.
  - HD-127: dải kho chỉ đọc vẫn nền hồng, khoảng `rgb(246, 238, 234)`; token là `#fbf1dc`.
  - HD-128: mục đã ẩn vẫn mờ.
  - HD-129: tiêu đề vẫn 34 px, tên dòng 500, ô tìm cao 32 px. TL đã xếp làm khi nối Bộ danh sách.
- **Còn, chờ chủ dự án:** HD-123, Kế hoạch đợt 5 và 6, câu 6 (TL đề xuất để đợt 6). Cài đặt của Truyện vẫn là trang riêng, chưa là hộp.
