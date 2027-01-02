# Đối chiếu giao diện · Mệnh đề · 02/01/2027 14:13 (UTC+07:00)

- **Main** baa880ece4bbe50beaf8ff3197136da5b04e4b85
- **Chuẩn dùng** theo bản sao, chưa mở canvas gốc: A8 mục 1 đến 4; A23 mục 4; A1.2 #50, #66, #69, #71, #77; A3 và A11 cho hộp.
- **Đã xem** Lượt hai. Màn nay chạy trên lệnh của app (P-E42), nên xem chính ở tab Mệnh đề trong Soạn thảo, qua cầu mẫu, `pnpm run dev`, Chromium. Dữ liệu tự gieo: 14 Chương, năm mệnh đề, một mệnh đề bảy người bảy lượt.
  - Cỡ 1.440 và 1.100 × 900 (riêng bảng đo thêm 1.366); Sáng và Tối. Tương phản chữ đo ở năm chủ đề.
  - Tình huống: đủ, rỗng, đang tải, đọc lỗi rồi Thử lại, chỉ đọc, Mệnh đề tắt, Wiki tắt, Chương bị Lưu trữ, đã đóng, cần mở lại, không còn đáp án.
  - Danh sách: các ô của câu lọc (Người, Vai, Tính tới), ba cách nhóm, nhớ bộ lọc sau khi tải lại. Trang mệnh đề: Gọn, Chi tiết, lịch sử, tắt và xóa lượt, đổi đáp án cuối, ghi chú, đóng, mở lại, giữ đóng. Hộp: Thêm mệnh đề, Thêm lượt, Đổi chỗ. Cột Ý tưởng mở cạnh.
  - Phím: Tab, mũi tên trong bảng, Enter, Esc, chỗ con trỏ về sau mỗi việc.
  - Màn mẫu `#/p/propositions-sample`: xem lại các mục cũ.
- **Chưa xem** Windows/WebView2; lõi Rust thật (cầu mẫu không tính loại lời nói, nhãn bảng chỉ gần đúng, nên không đối chiếu kết quả luật); gõ Telex thật; Tương phản cao; hồ sơ Dùng chung; bản thảo không thuộc Truyện nào khi ở trong Soạn thảo; mở từ Cần xử lý; Timeline tắt.
- **Tóm tắt** Lệch đáng sửa nhất: mở cột công cụ cạnh bảng thì hai cột ghim che hết các lượt. 🔴 0 · 🟠 4 · 🟡 4.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/propositions/`. Dòng của A1.2, A3 theo bản chữ `docs/thiet-ke/van-ban/`; «A8 HTML» là `docs/thiet-ke/bang/A8-Menh-de.dc.html`. Phiếu đã dựng của mọi mục là P-E42 nếu không ghi khác.

### HD-560 · 🟠 · Mở cột công cụ thì bảng không còn thấy lượt nào

- **Thiết kế** A1.2 #69 (dòng 79): có bao nhiêu lượt có bấy nhiêu cột, bấm cột để xem tại cảnh đó; #71 (dòng 81): bảng rộng cuộn được để xem hết. A8 HTML dòng 943 đến 972: chế độ Chi tiết cuộn ngang, chỉ vẽ ở bảng rộng.
- **App** Cột tên (168 px) và cột «Tại …» (192 px) cùng ghim (`AnswerBoard.svelte:430`), cộng lại 360 px. Khung Lượt vẫn đứng cạnh bảng. Bảy lượt, chế độ Chi tiết:

| Cửa sổ | Cột Ý tưởng | Bảng rộng | Còn giữa hai cột ghim | Cột lượt thấy trọn |
|---|---|---|---|---|
| 1.440 | đóng | 732 | 372 | 3 |
| 1.440 | mở | 452 | 92 | 0 |
| 1.366 | mở | 378 | 18 | 0 |
| 1.100 | đóng | 488 | 128 | 1 |
| 1.100 | mở | 208 | −152 | 0 |

  Cuộn tới đâu cũng vậy. Ở 1.100 px cột tên còn đè lên cột «Tại …», nên cả câu trả lời hiện tại cũng không đọc được. Đổi sang Gọn: 1.366 px thấy một cột, 1.100 px vẫn không thấy cột nào.
- **Hại** Mở Ý tưởng để ghi trong lúc xem «ai biết gì» thì bảng chỉ còn tên người.
- **Cách thấy lại** Mở một mệnh đề có vài lượt, cửa sổ 1.100 px, bấm «Ý tưởng» ở cột công cụ.
- **Đề xuất** Xét theo bề rộng của khung, không theo cửa sổ: hẹp thì đưa khung Lượt xuống dưới bảng; vẫn hẹp thì thôi ghim cột «Tại …». Ghim cột này là đề xuất của HD-197, lượt trước chưa đo khi cột công cụ mở. Nên vào P-F34.

### HD-561 · 🟠 · Cất Chương bắt đầu thì mệnh đề ghi «Bắt đầu ở Ngụ ý từ mệnh đề khác»

- **Thiết kế** A1.2 #77 (dòng 87): Chương bị cất thì nói rõ cái gì bị ảnh hưởng ở trang Mệnh đề. Cột «Ngụ ý từ mệnh đề khác» chỉ dành cho lượt suy ra từ mệnh đề khác.
- **App** «Lá thư giấu ở đâu?» bắt đầu ở Chương 3. Lưu trữ Chương 3: hàng ở danh sách và đầu trang chi tiết đều ghi «Bắt đầu ở Ngụ ý từ mệnh đề khác». `placeLabel` (`labels.ts:44`) dùng câu đó cho mọi chỗ không tra được; `PropositionRow.svelte:84` và `PropositionDetail.svelte:239` gọi nó cho chỗ bắt đầu.
- **Hại** Câu sai nghĩa: tác giả tưởng câu hỏi này sinh ra từ một mệnh đề khác, và không biết chỗ bắt đầu đang ở Lưu trữ.
- **Cách thấy lại** Tạo mệnh đề ở Chương 3, Lưu trữ Chương 3, mở lại danh sách.
- **Đề xuất** Chỗ bắt đầu không tra được thì ghi «Chương bắt đầu đang ở Lưu trữ». Nên vào P-F34.

### HD-562 · 🟠 · Hộp Thêm mệnh đề: Esc hoặc × là mất hết chữ đã gõ

- **Thiết kế** A3 dòng 612: «Esc giữ nháp».
- **App** Gõ câu hỏi, thêm đáp án «Dì Tư», bấm Esc hoặc ×: hộp đóng ngay, không hỏi; mở lại thì ô trống. `NewPropositionDialog.svelte:158` chỉ hỏi khi đổi màn hay đóng app. Hộp Thêm lượt cũng vậy với người đã chọn.
- **Chưa ai nhận** P-F95 lo lúc gửi lỗi, đổi màn, đóng cửa sổ; không có ca Esc cho hộp này. Cùng loại HD-376 (hộp «Tên khác», P-F54).
- **Cách thấy lại** Thêm mệnh đề, gõ câu hỏi, Esc, mở lại.
- **Đề xuất** Giữ nháp tới khi tạo xong hoặc rời tab. Nên vào P-F34.

### HD-563 · 🟠 · Mệnh đề tắt: dải báo không có nút bật lại, lý do có khi sai

- **Thiết kế** A8 «Khi tắt»: Wiki tắt thì Mệnh đề tắt theo, dữ liệu giữ. Các màn khác đã chốt phải có lối bật lại (HD-171, HD-180, HD-210).
- **App** Chỉ tắt Mệnh đề, Wiki vẫn bật: dải ghi «Mệnh đề cần Wiki. Các mệnh đề đã ghi vẫn xem được, bật lại rồi mới sửa.», giống hệt lúc Wiki tắt. Không có nút: `PropositionsTab.svelte:229` đã chừa chỗ cho «Công cụ và kiểm tra» nhưng `LivePropositions.svelte` không truyền `onopentools`. Lượt trước đã nhắc điều này ở phần không ghi.
- **Hại** Tác giả đi bật Wiki đang bật sẵn, và không biết chỗ để bật đúng công cụ.
- **Cách thấy lại** Có sẵn mệnh đề, mở lại với `?propositions=off`, vào tab Mệnh đề.
- **Đề xuất** Hai câu cho hai trường hợp; nút mở Bộ công cụ của Truyện ở dòng Mệnh đề, cùng đường với P-F62 hàng 7. Nên vào P-F62 hoặc P-F34.

### HD-564 · 🟡 · Trạng thái ở danh sách không theo «Tính tới»

- **Thiết kế** A1.2 #50 (dòng 60): trạng thái «tính tại cảnh đang xem», có «Chưa bắt đầu». A8 HTML dòng 1940: «Đã đóng» là có điểm kết thúc tại hoặc trước cảnh này.
- **App** «Tính tới» chọn sẵn Chương đang viết (Chương 1). Dấu ✓ ✗ đã theo, trạng thái thì không: mệnh đề đóng ở Chương 4 vẫn ghi «Đã đóng»; cả ba mệnh đề đang mở, bắt đầu ở Chương 2, 3, 6, đều ghi «Đang mở», tên người không có dấu nào mà không nói vì sao. `statusOf` (`propositions.ts:255`) không nhận chỗ tính tới.
- **Cách thấy lại** Đang viết Chương 1, mở tab Mệnh đề có các mệnh đề bắt đầu sau đó.
- **Đề xuất** Chỗ bắt đầu đứng sau «Tính tới» thì ghi «Chưa bắt đầu»; đóng ở sau thì ghi «Đang mở · đóng ở Chương 4». Nên vào P-F34.

### HD-565 · 🟡 · Danh sách không cho biết mệnh đề nào có lượt mất cảnh

- **Thiết kế** A1.2 #77 (dòng 87): lượt ở cảnh bị xóa «được làm nổi ở trang Mệnh đề».
- **App** Dải «1 lượt mất cảnh, chưa tính vào bảng» chỉ có trong trang chi tiết. Ở danh sách, «Ai giấu quả bóng?» có đúng một lượt, Chương của lượt bị cất, thì ghi «Chưa có lượt», như mệnh đề mới tạo. Cần xử lý vẫn có việc này, nên không mất lối.
- **Cách thấy lại** Như HD-561, xem mệnh đề có lượt ở Chương vừa cất.
- **Đề xuất** Thêm «1 lượt mất cảnh» ở hàng. `prop_list` chưa trả số này, cần thêm trường ở lõi; để sau được.

### HD-566 · 🟡 · Nhiều việc làm xong thì con trỏ về `body`

- **Thiết kế** A8 dòng 74: quay lại trả về đúng nút. P-E42 (HD-204): Hoàn tác trả focus về khung Điểm kết thúc hay tiêu đề.
- **App** Dùng phím, sau mỗi việc dưới đây focus ở `body`: «Thử lại» khi đọc lỗi; đóng mệnh đề; «Mở lại»; bỏ một đáp án; lưu đáp án mới; «Ẩn» lượt mất cảnh; Hoàn tác tạo mệnh đề. Đúng chỗ: xóa lượt, Giữ đóng, lưu ghi chú, Hoàn tác đóng, tắt lượt, mọi hộp khi Esc.
- **Cách thấy lại** Ở Điểm kết thúc, Tab tới «Mở lại», Enter, rồi Tab.
- **Đề xuất** Dùng lại `returnFocus` (`PropositionsTab.svelte:142`): đóng, mở lại về khung Điểm kết thúc; đáp án về hàng đáp án; Thử lại, Hoàn tác tạo về danh sách. Nên vào P-F34.

### HD-567 · 🟡 · Esc trong ô ghi chú, ô đáp án mới: con trỏ nhảy lên tab, ô vẫn mở

- **Thiết kế** P-E99: Esc ở gốc màn mới về tab; hộp và form tự nhận Esc trước.
- **App** Gõ dở ghi chú hoặc «Thêm đáp án…», bấm Esc: focus lên tab «Mệnh đề» trên dải, ô còn nguyên chữ. Chữ gõ tiếp không vào ô. `NoteEditor.svelte` và ô đáp án ở `PropositionDetail.svelte` không nhận phím này.
- **Cách thấy lại** «Thêm ghi chú», gõ, Esc, gõ tiếp.
- **Đề xuất** Ô trống thì Esc đóng ô, về nút đã mở; có chữ thì ở lại ô. Nên vào P-F34.

## Đã khớp

- **Danh sách:** câu lọc đọc thành câu; nhãn «Cần mở lại» ở hàng, ở ô Trạng thái và ở nhóm; số đếm mỗi nhóm; Xóa lọc; vai «biết đúng», «tin sai» có câu giải thích theo «Tính tới».
- **Trang mệnh đề, cột công cụ đóng, 1.440 px:** mở ra thấy ngay cột đang xem; khung Lượt cao bằng bảng (459 px); lịch sử ở đầu cột bên, bấm ô nào của hàng cũng mở; ↑ ↓ ← → Enter Esc trong bảng đúng.
- **Lượt mất cảnh** trong trang chi tiết: dải riêng, lý do, Gắn lại, Ẩn, Hoàn tác.
- **Hộp:** Thêm mệnh đề mở với con trỏ ở Câu hỏi, chặn trùng câu và cho mở cái đã có; Thêm lượt mở với focus ở «Loại»; đóng hộp thì về nút đã mở.
- **Rỗng, đang tải, chỉ đọc, đọc lỗi:** đủ câu, nút ghi mờ khi chỉ đọc; rỗng thì «Thêm mệnh đề» thành nút chính.
- **Tương phản chữ** từ 4,53 : 1 ở năm chủ đề; không nút nào dưới 24 px; không cuộn ngang trang ở 1.100 px.
- **Nợ hình P-E42** (#1878): đã xem câu lọc có «Tính tới», nhãn «Cần mở lại», dải lượt mất cảnh, hộp chọn lại chỗ, ô ghi chú, hàng đáp án, lịch sử, cột «Tại …», dải khi công cụ tắt. Lệch ở HD-560 đến HD-567. Chưa xem: hồ sơ Dùng chung, lỗi gợi ý ở Điểm kết thúc, ô «Ẩn luôn các lượt này» ở hộp cất Chương và cất Quyển; ba chủ đề Ngà, Đồng cỏ, Giấy ấm chỉ đo tương phản.

## Đã có phiếu hoặc đã chốt, không ghi

- Mệnh đề mở ở cột cuối dù «Tính tới» là Chương 1; cất mệnh đề; thêm đáp án khi đã có đáp án; «+ Ai biết điều này?»; sửa câu hỏi; đủ tám loại lượt; mở cảnh từ lượt: P-F34.
- Cột «Nền»: P-E51. Không có dải xung đột trên kho thật: «Còn mở» của P-E42.
- `ra_soat.toml` còn ghi «Mệnh đề (mẫu)» và mở `#/p/propositions`, nay là màn thật nên trống khi không có `?story=`. Lượt sau nên mở từ tab trong Soạn thảo, hoặc `#/p/propositions-sample`.

## Mục cũ của màn này

- **Đã sửa 02/01 (P-E42):** HD-196, HD-197 (cột công cụ đóng; phần còn lại ở HD-560), HD-198, HD-199, HD-200, HD-201 (bỏ hàng chấm), HD-202, HD-205, HD-204 (phần còn lại ở HD-566).
- **Còn:** HD-203, nhãn «Người nói» vẫn cần 60 px mà có 52; chờ P-F42 (#1667).
