# Đối chiếu giao diện · Wiki × Timeline (mẫu) · 30/12/2026 15:09 (UTC+07:00)

- **Main** 72794bdb0842a4553d5da616b6f60dd61698ffcc
- **Chuẩn dùng** theo bản sao: A5 mục 1 đến 7, phần Trạng thái, trục Được kể, góc nhìn Sự thật; A25 mục 4; A1.2 #47, #54, #71, #109, #119. Canvas gốc không đọc được ở phiên này: công cụ từ chối và đòi người dùng cho phép.
- **Đã xem** màn mẫu `#/p/facts-timeline` chạy bằng `pnpm run dev` trên Chromium.
  - Cỡ 1.440 × 900 và 1.100 × 900, Sáng và Tối; thêm 1.366 × 768 với nhiều mục. Tương phản đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: thường, lần đầu, đang tải, không khớp, chỉ đọc, Timeline tắt, dữ kiện theo mốc tắt (`?case=facts`), nhiều mục (100 hồ sơ, 300 Chương).
  - Khung Tại mốc, menu ⋯, hộp Ghi, hộp Sửa, danh sách Chương trong hộp, bộ chọn Hồ sơ; gỡ, sửa, ghi rồi Hoàn tác; Biến chuyển sau.
  - Phím: Tab, mũi tên, End, Enter, Esc ở lưới, khung và hộp. Chuột: kéo lưới, con lăn, Shift + con lăn.
- **Chưa xem** Windows/WebView2; lệnh thật của lõi và lỗi đọc (chờ P-E44, màn mẫu chưa có tình huống này); gõ Telex thật; Tương phản cao.
- **Tóm tắt** Lệch đáng sửa nhất: khung Tại mốc nằm dưới lưới, mở ra thì hàng số Chương trôi khỏi màn hình. 🔴 0 · 🟠 5 · 🟡 4.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/facts-timeline/`. «A5», «A1.2» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là `docs/thiet-ke/bang/A5-Wiki-x-Timeline.dc.html`. Phiếu đã dựng của mọi mục là P-E24. Phiếu nối màn là P-E44, đang `cho`, và ghi «Giữ cách hiện», nên các lệch dưới đây sẽ theo lên app thật nếu không sửa.

### HD-206 · 🟠 · Khung Tại mốc nằm dưới lưới, xem khung thì mất lưới

- **Thiết kế** HTML dòng 910, 1118: khung là cột bên phải, rộng 370 px, tự cuộn, nằm cạnh lưới. A1.2 #54 (dòng 64): «bảng là vùng cuộn duy nhất, hàng Chương và khung Tại mốc dính trên».
- **App** Khung là khối cuối trang, sau chú giải và dòng đọc (`FactsTimeline.svelte:332`).
  - Ba hồ sơ, 1.440 × 900: khung từ y = 708 đến 1.034, chỉ thấy 192 trong 326 px. Ở 1.100 px, hai nút Biến chuyển nằm ở y = 929, dưới mép màn hình.
  - Nhiều hồ sơ: mở khung thì trang tự cuộn 338 px, đỉnh lưới lên y = −76. Bấm «Biến chuyển sau» thì đầu cột của Chương vừa tới ở y = −39, ô đang chọn ở y = 33, khuất một phần sau thanh tiêu đề cửa sổ.
  - Ở 1.366 × 768 đỉnh lưới lên y = −128.
- **Hại** Bấm «Biến chuyển sau» là để thấy giá trị đổi ở Chương nào, nhưng số Chương lại không còn trên màn hình. Muốn chọn Chương khác phải cuộn lên rồi cuộn xuống.
- **Cách thấy lại** Mở `#/p/facts-timeline?state=many`, bấm «Xem tại mốc», rồi «Biến chuyển sau ›».
- **Đề xuất** Đặt khung ở cột phải 370 px, tự cuộn; lưới co phần còn lại. Ở 1.100 px lưới còn khoảng 517 px, tức cột tên và hai Chương, nên TL chọn: thu hẹp cột tên, hoặc cho khung phủ lên mép phải.

### HD-207 · 🟠 · Hộp Ghi: Enter ở ô Giá trị không làm gì

- **Thiết kế** A3 dòng 27: nút chính ghi kèm phím Enter. Mã của hộp cũng ghi «Enter ở ô Giá trị gửi hộp» (`FactDialog.svelte:152`).
- **App** Mở «Ghi từ Chương này» hoặc «Ghi bản ghi đầu tiên», gõ giá trị, bấm Enter: hộp đứng yên, không lưu, không báo gì. Bấm nút «Ghi» thì lưu. Hộp Sửa thì Enter lưu được.
- **Vì sao** Hộp Ghi có thêm `Picker` Hồ sơ, trong đó có một ô lọc. Biểu mẫu có từ hai ô chữ mà không có nút gửi bên trong thì trình duyệt không gửi khi bấm Enter; nút «Ghi» nằm ngoài `form`, ở chân hộp. Ca thử hiện có chỉ kiểm Enter khi đang ghép chữ, nên không bắt được.
- **Hại** Gõ xong bấm Enter, tưởng đã ghi; Esc là mất chữ vừa gõ.
- **Cách thấy lại** `#/p/facts-timeline`, «Ghi từ Chương này», gõ «thủ kho», Enter.
- **Đề xuất** Nối nút «Ghi» với biểu mẫu (`type="submit"` và `form`), hoặc bắt Enter ở ô Giá trị có xét ghép chữ. Thêm một ca thử Enter thường. `features/relations/AddRelationDialog.svelte` cũng đặt `Picker` trong `form`; tôi chưa thử hộp đó.

### HD-208 · 🟠 · Không kéo được lưới, kéo thì bôi đen chữ

- **Thiết kế** A1.2 #71 (dòng 81) nêu đích danh Wiki × Timeline: cuộn được hai chiều và «kéo được để di chuyển: giữ chuột trên nền trống rồi kéo».
- **App** Kéo ở ô trống, ở băng và ở hàng đầu, lưới đều đứng yên (cuộn ngang và dọc vẫn là 0); chữ «Quyển 1» và chữ ở ô Hồ sơ bị bôi đen. Con lăn và Shift + con lăn chạy đúng. Mỗi ô là một nút phủ kín lưới (`FactsGrid.svelte:281`) nên không còn nền trống để kéo. Bảng Mệnh đề và trục thế giới đã kéo được.
- **Hại** Lưới 300 Chương rộng 43.424 px, kéo là cách đi nhanh nhất bằng chuột.
- **Đề xuất** Coi ô trống và nền băng là nền: kéo quá vài px thì dời lưới, bấm tại chỗ thì vẫn chọn ô. Tắt bôi chữ trong lưới.

### HD-209 · 🟠 · Không chọn được phạm vi Quyển, không có cột Gọn; chưa phiếu nào nhận

- **Thiết kế** HTML dòng 1084, 1450: «Phạm vi xem» có Cả Truyện và từng Quyển, cột ngoài phạm vi thu thành dải 12 px. HTML dòng 1091, 1452: «Độ rộng cột» có Gọn (chia đều theo khung) và Chi tiết. A1.2 #47 (dòng 58) có lối mở Wiki × Timeline theo Quyển; bảng lộ trình dòng 187 ghi «cột Gọn / Chi tiết», «phạm vi Cả Truyện / Quyển».
- **App** Cột hẹp nhất 144 px (`FactsGrid.svelte:31`), không có ô phạm vi, không có chỗ nhảy tới một Chương. Ở 1.440 px chỉ thấy 7 trong 300 Chương; ở 1.100 px chưa tới 5. Bàn phím chỉ có từng bước mũi tên, Home, End: tới Chương 150 phải bấm 149 lần.
- **Chưa ai nhận** P-E24 kê các phần không vẽ nhưng không kê hai phần này, P-E44 và P-F37 cũng không nhắc.
- **Đề xuất** Làm phạm vi Quyển trước, vì nhóm cột theo Quyển đã có sẵn. Cột Gọn có thể để sau bản đầu cùng A1.2 #112. TL ghi vào P-E44 hoặc mở phiếu riêng.

### HD-210 · 🟠 · Tính năng tắt: chỉ còn một câu, không có lối bật

- **Thiết kế** A5 mục 5: «Trang luôn mở được; phần thiếu nguồn nói rõ lý do ngay trên trang». `docs/thiet-ke/README.md` dòng 97 (A0 ghép A22): dải báo Wiki × Timeline mở trang Công cụ và kiểm tra.
- **App** Timeline tắt hay dữ kiện theo mốc tắt thì cả trang chỉ còn một câu, mất cả tiêu đề (`FactsTimeline.svelte:224`). Câu nói đúng lý do và nói dữ kiện còn giữ, nhưng không nói bật ở đâu và không có nút.
- **Đề xuất** Thêm nút mở Công cụ và kiểm tra, như HD-180, HD-189 mà P-E40 đã nhận. Ghi vào P-E44, nay mới có chữ «công cụ tắt».

### HD-211 · 🟡 · Focus khi mở hộp và sau Hoàn tác gỡ

- **Thiết kế** A3 dòng 12: con trỏ đặt sẵn ở phần phải điền.
- **App** Hộp Ghi và hộp Sửa mở ra với focus ở nút ×: bấm Enter là hộp đóng, phải Tab ba lần mới tới ô Giá trị ở hộp Ghi. Gỡ bản ghi từ khung Tại mốc rồi bấm «Hoàn tác»: focus về `body`. Hoàn tác sau khi ghi hoặc sửa thì focus ở đúng nút.
- **Đề xuất** Đặt focus ở ô Giá trị; Hoàn tác gỡ thì về tiêu đề khung. Cùng loại với HD-204.

### HD-212 · 🟡 · Khung Tại mốc ghi giá trị hai lần, lệnh nằm trong ⋯

- **Thiết kế** HTML dòng 1126: mỗi trường một dòng giá trị kèm căn cứ, dưới là hai nút «Sửa bản ghi…», «Gỡ bản ghi».
- **App** Trường chỉ có một bản ghi vẫn in giá trị hai lần: «chài lưới», rồi lại «chài lưới» kèm hiệu lực (`AtPanel.svelte:120`, `:133`). Nút ⋯ ở mép phải, cách chữ hơn 600 px ở 1.440 px.
- **Đề xuất** Một bản ghi thì gộp thành một dòng; chỉ liệt kê bản ghi khi Cần đối chiếu hoặc Chưa xác định. Khi khung đã hẹp như HD-206, đặt hai nút chữ như bảng vẽ.

### HD-213 · 🟡 · Rê băng không thấy hiệu lực và căn cứ

- **Thiết kế** A5 mục 4, hàng «Bản ghi trạng thái»: «rê để xem căn cứ». HTML dòng 1232: chú thích gồm giá trị, căn cứ, từ đâu đến đâu.
- **App** Chú thích lặp lại câu của ô, «Nghề của Ông Sáu ở … là «chài lưới».» (`FactsGrid.svelte:286`). Muốn biết giá trị kéo tới Chương nào phải mở khung, vì băng dài hơn khung nhìn.
- **Đề xuất** Dùng câu hiệu lực đã có ở khung: «chài lưới · từ Chương 1 đến trước Chương 18 · Tác giả xác lập».

### HD-214 · 🟡 · Tab Soạn thảo vẫn có đường dẫn và tiêu đề lớn

- **Thiết kế** `docs/thiet-ke/README.md` dòng 109: tab mở trong Soạn thảo, nêu đích danh Wiki × Timeline, «bỏ đường dẫn và tiêu đề lớn, chỉ giữ dòng phạm vi». A1.2 #119 (dòng 129) giữ hướng đó cho các tab khác.
- **App** Trong tab «Wiki × Timeline» có thêm đường dẫn «Soạn thảo › Mùa gió chướng › Wiki × Timeline» và tiêu đề 28 px (`FactsTimeline.svelte:228`). Tên màn hiện hai lần, lưới bắt đầu ở y = 262 dù tab kết thúc ở y = 130.
- **Đề xuất** Bỏ hai dòng này, đưa «Lớp Trạng thái» lên cạnh ô Hồ sơ; giữ một `h1` ẩn cho trình đọc màn hình. P-E24 đã theo khung trang của A25, nên TL chốt một chuẩn.

## Đã khớp

- **Bốn cách hiện** của A5 mục 4, phân biệt được khi bỏ màu: băng giá trị, gạch xám chữ nghiêng «Chưa xác định» kèm lý do, viền đứt đỏ «Cần đối chiếu» kèm các giá trị, ô trống. Còn tiếp diễn có ▸; chú giải đủ năm mục.
- **Lưới:** cột gom theo Quyển, «Chương ngoài Quyển» đứng riêng đúng chỗ; hàng đầu và cột tên đứng yên khi cuộn hai chiều; tên Quyển và chữ của băng dính mép trái; vạch dọc ở Chương đang xem.
- **Đặt mốc:** bấm số Chương, tên hồ sơ hoặc ô; ← → ↑ ↓, Home, End; Enter mở khung, Esc trả focus về đúng ô.
- **Khung Tại mốc:** giá trị, hiệu lực, căn cứ, «Đổi ở Chương này», biến chuyển trước và sau; Cần đối chiếu nêu cả hai bản ghi.
- **Hộp:** Esc và Hủy trả focus về nút đã mở; danh sách Chương xếp theo thứ tự kể, có ô lọc.
- **Gỡ bản ghi:** không kéo dài bản ghi trước, câu báo nêu giá trị còn lại, có Hoàn tác (chốt P-M63).
- **Tình huống:** câu của lần đầu, không khớp, chỉ đọc đúng P-E24; chỉ đọc thì lệnh ghi mờ mà vẫn mở được khung.
- **Tương phản chữ** ở các cặp đã đo, năm chủ đề, từ 4,81 : 1; vạch đầu băng từ 5,41 : 1. Không cuộn ngang trang ở 1.100 px.
- **Nợ hình P-E24** (#1140): đã xem đầu trang, bộ lọc, lưới, chú giải, dòng đọc, khung Tại mốc, hai hộp và sáu tình huống ở Sáng và Tối trên Chromium. Lệch ở HD-206 đến HD-214, còn lại khớp. Ngà, Đồng cỏ, Giấy ấm chỉ đo tương phản.

## Đã có phiếu hoặc đã chốt, không ghi

- Không có trục Xảy ra, lớp Quan hệ, Người biết, Một chủ thể, góc nhìn khác, hàng Sự kiện, thử dời, biểu tượng loại, gập nhóm; ô lưới không dùng chấm ● ○; khung giữ mở khi đổi ô: phiếu P-E24 và bảng «Chỗ lệch bản sao».
- Ô giá trị theo kiểu trường, giá trị nền, «Trước truyện», «Chỉ trong Chương này», «Thêm hồ sơ vào lưới», mở Chương từ khung, lỗi đọc: P-E44. Sở hữu và đang giữ: P-F37. Nguồn của bản ghi: P-K21. Việc trong Cần xử lý: P-F67.
- Căn cứ chỉ có «Tác giả xác lập»: P-E24 chốt.

## Mục cũ của màn này

Không có, đây là lần soát đầu. Sổ đã chép câu trả lời của TL 30/12 14:39: HD-196 đến HD-202, HD-204, HD-205 vào P-E42; HD-203 vào P-F42.
