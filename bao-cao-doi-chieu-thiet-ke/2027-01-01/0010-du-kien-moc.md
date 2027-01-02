# Đối chiếu giao diện · Wiki × Timeline (mẫu) · 01/01/2027 00:10 (UTC+07:00)

- **Main** 94ce9acbcfc4433940f13e08175c1c81aef38dfa
- **Chuẩn dùng** theo bản sao: A5 mục 1 đến 6 và phần Trạng thái, trục Được kể, góc nhìn Sự thật; A1.2 #54, #71, #112, #119. Canvas gốc không đọc được ở phiên này: canvas thuộc tổ chức khác, công cụ đọc nó không có sẵn. Canvas đang ở bản `1798709977-b9b2`, mới hơn lần chép gần nhất ghi ở `docs/thiet-ke/README.md` (`1798614438-7b78`), nên phần đổi sau đó chưa được đối chiếu.
- **Vì sao soát lại** P-F68 đã gộp, sửa HD-206 đến HD-214.
- **Đã xem** màn mẫu `#/p/facts-timeline` chạy bằng `pnpm run dev` trên Chromium.
  - Cỡ 1.440 × 900 và 1.100 × 900 ở Sáng và Tối; thêm 1.366 × 768, 1.100 × 700, 1.920 × 1.080, 2.560 × 1.440. Đo tương phản ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối. Tương phản cao nền sáng (Chromium giả lập), lần trước chưa xem.
  - Tình huống: thường, lần đầu, đang tải, không khớp, chỉ đọc, Timeline tắt, dữ kiện theo mốc tắt, nhiều mục (100 hồ sơ, 300 Chương).
  - Khung Tại mốc, menu ⋯, hộp Ghi, hộp Sửa, danh sách Chương trong hộp, bộ chọn Hồ sơ, ô Phạm vi, ô Tới Chương; ghi, gỡ rồi Hoàn tác; giá trị dài.
  - Phím: Tab, mũi tên, Home, End, Enter, Esc. Chuột: kéo lưới, con lăn, Shift + con lăn.
- **Chưa xem** Windows/WebView2; lệnh thật của lõi và lỗi đọc (chờ P-E44, màn mẫu chưa có tình huống này); gõ Telex thật; Tương phản cao nền tối chỉ mở, không đối chiếu từng phần.
- **Tóm tắt** Lệch đáng sửa nhất: vùng lưới dừng ở 60% chiều cao cửa sổ và cao thấp theo khung Tại mốc. Mới: 🔴 0 · 🟠 1 · 🟡 3. Chín mục cũ đã sửa, riêng cột Gọn để đợt 6.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/facts-timeline/`. «A5», «A1.2» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A5-Wiki-x-Timeline.dc.html`. Mỗi mục đều thấy ở ít nhất hai lần mở màn. P-E44 (đang `cho`) ghi «Giữ cách hiện», nên các lệch này sẽ theo lên app thật nếu không ghi vào đó.

### HD-407 · 🟠 · Vùng lưới dừng ở 60% cửa sổ, và cao thấp theo khung Tại mốc

- **Thiết kế** HTML dòng 900: hàng của lưới và khung là `minmax(0,1fr)`, chiếm hết phần còn lại của trang; khung tự cuộn (dòng 912). A1.2 #54 (dòng 64): thanh công cụ đứng yên, bảng là vùng cuộn duy nhất. #119 (dòng 129): «bảng rộng theo cửa sổ».
- **App** `FactsTimeline.svelte:542` đặt `max-block-size: 60vh`, không có mức cao tối thiểu theo trang.
  - 100 hồ sơ: lưới cao 540 px ở 1.440 × 900, dưới cùng trống 90 px. Ở 1.920 × 1.080 lưới 648 px, trống 162 px, tức hơn bốn hàng. Ở 2.560 × 1.440 trống 306 px.
  - Ba hồ sơ: chiều cao vùng lưới chạy theo nội dung khung. Mở khung thì nút «Xem tại mốc» rơi từ y = 600 xuống 706, khỏi chỗ con trỏ. Đi qua các ô khi khung đang mở thì hàng nút «Xem tại mốc», «Ghi từ Chương này» nhảy giữa y = 600 và y = 760.
  - Cửa sổ 1.100 px: câu «Đã sang Quyển 3» xuống dòng riêng, đẩy cả lưới xuống 26 px; thêm câu «Không có Chương nào khớp» thì thành 40 px.
- **Hại** Màn cần thấy nhiều hàng nhất lại bỏ trống phần dưới. Chọn ô rồi bấm «Ghi từ Chương này» phải tìm lại nút sau mỗi ô.
- **Cách thấy lại** `?state=many` ở 1.920 × 1.080. Rồi mở tình huống thường, bấm «Xem tại mốc», bấm lần lượt các ô.
- **Đề xuất** Vùng lưới chiếm hết phần còn lại (`flex: 1`, bỏ `60vh`), khung tự cuộn trong đó; chú giải và dòng đọc đứng yên ở đáy. Hai câu báo của thanh công cụ có chỗ dành sẵn. Ghi vào P-E44 hoặc phiếu sửa hình riêng.
- **Phiếu đã dựng** P-E24, P-F68.

### HD-408 · 🟡 · Mọi giá trị cùng một màu băng

- **Thiết kế** HTML dòng 1220, 1232: mỗi giá trị khác nhau trong một hàng lấy một màu của bảng sáu màu, giá trị lặp lại thì về đúng màu cũ.
- **App** Mọi băng giá trị cùng nền và cùng vạch trái (`FactsGrid.svelte:595`). Ở `?state=many` 13 băng đang vẽ, 10 chữ khác nhau, một màu. Nền băng chỉ 1,29 đến 1,52 : 1 so với nền lưới, nên chỗ đổi giá trị chỉ còn nhận ra nhờ vạch 3 px và chữ.
- **Hại** Nhỏ, vì chữ vẫn đủ nghĩa. Lướt 300 Chương thì khó thấy giá trị nào quay lại. P-E24 không ghi khác biệt này ở «Chỗ lệch bản sao».
- **Đề xuất** TL chọn: tô theo giá trị như A5, vẫn giữ chữ và vạch; hoặc chốt một màu và sửa thiết kế. Sáu màu của A5 là mã cứng, cần cặp màu cho đủ sáu chủ đề nếu chọn cách đầu.
- **Phiếu đã dựng** P-E24.

### HD-409 · 🟡 · Cửa sổ 1.100 px: khung Tại mốc phủ luôn thanh cuộn dọc của lưới

- **Thiết kế** HTML dòng 910, 911: khung đứng ở cột riêng, lưới giữ thanh cuộn của nó. P-F68 ca 2 chốt cho khung phủ mép phải ở chỗ hẹp, không nhắc thanh cuộn; phiếu có ca kéo thanh cuộn.
- **App** Lưới và khung cùng kết thúc ở x = 1.076, khung nằm trên (`AtPanel.svelte:235`). Bật thanh cuộn thật của Chromium (10 px): điểm ở chỗ thanh cuộn dọc thuộc về khung, không bấm được. Thanh ngang bị che 370 px bên phải, nên ở Chương 300 cả con trượt nằm dưới khung.
- **Hại** Đang mở khung thì không thấy mình ở đâu trong 100 hồ sơ, 300 Chương. Con lăn, kéo nền và phím vẫn chạy.
- **Cách thấy lại** Cửa sổ 1.100 px, `?state=many`, tới Chương 300, «Xem tại mốc». Chromium không giao diện giấu thanh cuộn; phải bỏ cờ `--hide-scrollbars`.
- **Đề xuất** Khung lùi vào bằng bề dày thanh cuộn dọc và dừng trên thanh cuộn ngang; hoặc khi khung phủ thì thu vùng cuộn lại bằng đúng phần đang thấy, bỏ khoảng trống thêm bên phải.
- **Phiếu đã dựng** P-F68.

### HD-410 · 🟡 · Tương phản cao: không thấy giá trị kéo tới đâu, không thấy ô đang chọn

- **Thiết kế** A5 dòng 88: «không thành phần nào chỉ dựa vào màu». Bảng không vẽ Tương phản cao; các màn khác đã nhận sửa cùng loại (P-F42, HD-402). P-F68 ghi phần này trong nợ hình.
- **App** Thư mục này chưa có luật `forced-colors` nào.
  - Băng mất nền, không có viền phải (`FactsGrid.svelte:591`). Gỡ «lái đò» của Ông Sáu: «chài lưới» hết ở Bên kia mùa nước lớn, ô Chương 1 chưa có bản ghi, nhưng nhìn như giá trị kéo tiếp.
  - Gạch chéo của «Chưa xác định» mất; ở chú giải, ô «Giá trị có hiệu lực» và ô «Chưa xác định» giống hệt nhau, chỉ còn một vạch.
  - Ô, hàng và số Chương đang chọn mất nền và viền; chỉ còn hai vạch dọc của cột. Không biết đang ở hàng nào khi focus đã ra khỏi lưới.
- **Đề xuất** Băng có viền `CanvasText` 1 px đủ bốn cạnh, «Chưa xác định» viền chấm; ô đang chọn có `outline` 2 px `Highlight`, số Chương đang chọn có gạch dưới. Nên vào P-E44, hoặc thêm một hàng ở P-F42.
- **Phiếu đã dựng** P-E24.

## Đã khớp

- **Bố cục sau P-F68:** khung Tại mốc rộng 370 px, cạnh lưới ở 1.440 và 1.366 px, tự cuộn; trang không cuộn khi mở khung. «Biến chuyển sau» đưa ô và số Chương vào phần đang thấy ở cả ba cỡ.
- **Kéo lưới** cả hai chiều, không bôi đen chữ; con lăn và Shift + con lăn đúng.
- **Phạm vi:** Cả Truyện và từng Quyển; dấu ◂ khi giá trị có từ trước; vượt Quyển thì phạm vi đi theo và báo «Đã sang Quyển 3».
- **Tới Chương:** «150», «300» tới đúng ô; «999» báo không có và giữ chữ đã gõ.
- **Hộp:** mở ra con trỏ ở ô Giá trị; Enter là ghi; bỏ trống thì báo dưới ô; Esc trả focus về nút đã mở. Danh sách 300 Chương có ô lọc.
- **Gỡ, Hoàn tác:** câu báo nêu hiệu lực và giá trị còn lại; focus về tiêu đề khung.
- **Rê băng** đọc giá trị, hiệu lực, căn cứ; Cần đối chiếu nêu cả hai bản ghi.
- **Phím:** mũi tên qua ô, tên hồ sơ, đầu cột; Home, End; Enter vào khung, Esc về đúng ô; Tab đi hết khung rồi ra dòng đọc.
- **Tình huống:** lần đầu, đang tải, không khớp, chỉ đọc đúng câu; hai ca tắt có tiêu đề, lý do và nút «Công cụ và kiểm tra».
- **Tương phản chữ** ở băng và số Chương đang chọn, năm chủ đề, từ 4,81 : 1. Không cuộn ngang trang ở 1.440 px khi giá trị dài 118 ký tự.
- **Nợ hình P-F68:** đã xem hàng Phạm vi, Hồ sơ, Tới Chương; khung ở hai cỡ; dấu ◂ và chú giải; bản ghi duy nhất với hai nút; màn công cụ tắt. Lệch ở HD-407, HD-409, HD-410, còn lại khớp. Windows/WebView2 chưa xem.

## Đã có phiếu hoặc đã chốt, không ghi

- Khung phủ lên lưới ở chỗ hẹp, dropdown Phạm vi, ô Tới Chương, chỉ hiện Chương của phạm vi: P-F68, bảng «Chỗ lệch bản sao».
- Trục Xảy ra, lớp Quan hệ, Người biết, Một chủ thể, góc nhìn khác, hàng Sự kiện, biểu tượng loại: P-E24.
- Ô giá trị theo kiểu trường, giá trị nền, lịch sử của trường, lỗi đọc: P-E44. Sở hữu và đang giữ: P-F37. Nguồn: P-K23.
- Tương phản cao của `Dropdown`, nút tới giới hạn, dấu × của hộp: P-F42.

## Mục cũ của màn này

- **Đã sửa (P-F68, thấy trên màn):** HD-206, 207, 208, 210, 211, 212, 213, 214.
- **HD-209** đã sửa phần phạm vi Quyển và nhảy tới Chương. Cột Gọn P-F68 để đợt 6; chưa có phiếu nào mang mã nhận phần đó.
- TL chưa trả lời HD-404 đến HD-406.
