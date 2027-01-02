# Đối chiếu giao diện · Mệnh đề (mẫu) · 30/12/2026 14:10 (UTC+07:00)

- **Main** 9627829862cce954ffe84f049d043e4c50685d50
- **Chuẩn dùng** theo bản sao: A8 mục 1 đến 5; A23 mục 4; phần tab Mệnh đề của A0 (dòng 189–202); A1.2 #49, #50, #66, #69, #71. Canvas gốc không đọc được ở phiên này: phiên không có công cụ đọc nội dung của nó.
- **Đã xem** màn mẫu `#/p/propositions` chạy bằng `pnpm run dev` trên Chromium.
  - Cỡ 1.440 × 900 và 1.100 × 900; Sáng và Tối. Riêng lịch sử đo thêm ở 1.366 × 768. Tương phản đo ở Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối.
  - Tình huống: thường, lần đầu, đang tải, không khớp, chỉ đọc, tắt, nhiều mục (300 mệnh đề; 40 người × 60 lượt), Timeline tắt (`?case=no_timeline`), điểm kết thúc (`?case=closing`).
  - Danh sách: câu lọc, Xóa lọc, hai cách xếp, ba cách nhóm, dải xung đột. Trang mệnh đề: Gọn và Chi tiết, đổi cột, lịch sử theo người, tắt lượt, đổi đáp án cuối, đóng, mở lại, cần mở lại. Hộp: Thêm mệnh đề (trống, trùng câu, đủ, tạo xong), Thêm lượt.
  - Phím: Tab ở danh sách, trang mệnh đề và hai hộp; ← → ở đầu cột; Enter, Esc ở lịch sử; Hoàn tác bằng chuột và bằng Enter.
- **Chưa xem** Windows/WebView2; lệnh thật của lõi (chờ P-E42); lỗi đọc (màn mẫu chưa có tình huống này); gõ Telex thật; Tương phản cao; đi hết từng mẫu câu hỏi; lưu xong «Chọn chỗ đóng khác».
- **Tóm tắt** Lệch đáng sửa nhất: mệnh đề cần mở lại vẫn ghi «Đã đóng» như thường ở danh sách và đầu trang. 🔴 0 · 🟠 3 · 🟡 7.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/propositions/`. «A8», «A23», «A0», «A1.2» kèm số dòng là bản chữ ở `docs/thiet-ke/van-ban/`; «HTML» là tệp ở `docs/thiet-ke/bang/`. Phiếu đã dựng của mọi mục là P-E21, riêng HD-196 và phần đóng, mở lại của HD-204 là P-E50. Phiếu nối màn là P-E42, đang `cho`, và ghi «Giữ cách hiện», nên các lệch dưới đây sẽ theo lên app thật nếu không sửa.

### HD-196 · 🟠 · «Cần mở lại» không thấy ở danh sách, câu lọc và đầu trang

- **Thiết kế** A1.2 #50 (dòng 60): danh sách có trạng thái «Gợi ý đóng», «Cần xem». A8 HTML dòng 1787: nhãn của hàng là «Cần mở lại», «Gợi ý đóng · Sáng tỏ», «Đã đóng»; dòng 1940: «Cần xem» gồm «Cần mở lại, lượt sau điểm kết thúc». Ở trang mệnh đề, thanh điểm kết thúc đứng trên bảng (HTML dòng 1361, bảng từ dòng 1365).
- **App** Ở `?case=closing`, «Ai giấu quả bóng?» (đáp án cuối đã đổi) và «Ai tưới cây giúp ông lão?» (chỗ đóng đã mất) đều cần mở lại. Danh sách ghi «Đã đóng», y như mệnh đề đóng bình thường (`PropositionRow.svelte:123`); nhãn đầu trang cũng vậy (`PropositionDetail.svelte:176`). Câu lọc chỉ có «mọi mệnh đề», «đang mở», «đã đóng» (`PropositionList.svelte:73`). Dải «Cần mở lại» nằm trong khung Điểm kết thúc ở cuối trang: y = 737 px với bảng chỉ ba người; bảng bảy người đẩy cả khung ra ngoài màn hình.
- **Hại** Chỗ đóng mất thì mọi lượt lại được tính. Tác giả nhìn danh sách vẫn tin câu hỏi đã khép, và phải mở từng mệnh đề đã đóng mới biết.
- **Cách thấy lại** Mở `#/p/propositions?case=closing`, so hai hàng trên với «Ai gõ cửa nhà ông lão đêm qua?».
- **Đề xuất** Nhãn «Cần mở lại» ở hàng và ở đầu trang, bấm thì tới khung Điểm kết thúc; thêm «cần mở lại» vào ô Trạng thái và nhóm Trạng thái. «Gợi ý đóng» phải tính cho từng mệnh đề nên có thể để sau. Vào P-E42; TL xem `prop_list` có trả lý do cần mở lại không.

### HD-197 · 🟠 · Mở mệnh đề hay thêm lượt: cột đang xem nằm ngoài khung

- **Thiết kế** A8 HTML dòng 1840: chế độ mặc định chia cột vừa khung, nên cột đang xem và cột «Tại cảnh …» luôn thấy. P-E21 đã chốt mở ở Chi tiết, nhưng chưa nói tới chỗ cuộn.
- **App** Mở «Ai làm vỡ chậu cây?» ở 1.440 px: khung rộng 803 px, nội dung 1.230 px, cuộn ở 0. Cột đang xem (Lượt 7) bắt đầu ở x = 1.113, cột «Tại 22.2» ở x = 1.233, mép khung ở 999. Mở ra chỉ thấy năm lượt đầu, không cột nào được tô. Mệnh đề 60 lượt thì cột đang xem ở x = 7.443.
- **Thêm lượt cũng vậy** Mã ghi «Xem ngay cột vừa thêm» (`PropositionDetail.svelte:147`) nhưng khung không cuộn theo: báo «Đã thêm lượt ở 22.3» mà bảng trông y như cũ.
- **Hại** Câu trả lời tác giả tìm, «bây giờ ai biết gì», là phần duy nhất không thấy. Ông lão đang «Biết» mà phần thấy được chỉ có «Tin sai».
- **Cách thấy lại** Mở mệnh đề đầu danh sách; bấm Thêm lượt, Thêm lượt.
- **Đề xuất** Cuộn tới cột đang xem khi mở và sau khi thêm, tắt lượt, như đã làm khi mở từ dải xung đột (`PropositionDetail.svelte:114`). Chắc hơn: giữ cột «Tại …» đứng yên bên phải như cột tên. Ở 1.100 px chế độ Gọn cũng tràn 47 px.

### HD-198 · 🟠 · Lịch sử theo người mở ở dưới bảng, ngoài màn hình; bấm ô không có gì

- **Thiết kế** A0 dòng 193: «Bấm một hàng để xem lịch sử ở cột bên». F5 dòng 64: «Ô không còn là nút; bấm cả hàng chọn người, cột bên hiện lịch sử của người đó».
- **App** Lịch sử nằm dưới bảng (`PropositionDetail.svelte:262`). Bấm «Ông lão» ở 900 px chiều cao, cả hai bề rộng: khung bắt đầu ở y = 860, dòng đầu ở 913, tức là chỉ thấy tiêu đề, không thấy dòng nào trong ba dòng. Trang chỉ tự cuộn 19 px. Chỉ tên người bấm được (`AnswerBoard.svelte:264`); bấm vào ô «Tin sai» không xảy ra gì.
- **Hại** «Vì sao ông lão tin sai» là câu hỏi chính của bảng. Bấm đúng chỗ thì tưởng không có gì, bấm vào ô thì đúng là không có gì.
- **Cách thấy lại** Mở mệnh đề đầu danh sách ở 1.440 × 900, bấm «Ông lão», rồi đóng lịch sử và bấm một ô ở hàng đó.
- **Đề xuất** Hiện lịch sử ở đầu cột bên, trên khung Lượt; bấm chỗ nào của hàng cũng mở. Enter và Esc giữ như nay. P-E21 không đưa đoạn A0 này vào mục lục đọc.

### HD-199 · 🟡 · Khung Lượt cao hơn bảng, để trống một khoảng rồi mới tới Điểm kết thúc

- **Thiết kế** A1.2 #66 (dòng 76): «Lượt đứng cạnh bảng, cao bằng bảng và tự cuộn». HTML `.md-lgw>.md-lgp`: khung Lượt lấp đúng chiều cao của bảng, ít nhất 420 px.
- **App** Danh sách lượt cao tới 65vh, không theo bảng (`TurnList.svelte:175`). Bảng 459 px, khung Lượt 665 px ở 1.440 × 900 và 681 px ở 1.100 × 900. Dưới bảng trống khoảng 206 đến 222 px, đẩy Điểm kết thúc xuống.
- **Đề xuất** Cho khung Lượt cao theo bảng, tối thiểu 420 px, như bảng vẽ.

### HD-200 · 🟡 · Câu lọc không đọc thành câu

- **Thiết kế** A23 mục 4 (dòng 107–113): bộ lọc «rút thành một câu «Hiện … mà …»». A8 HTML dòng 1430: ô chỉ hiện giá trị, tên ô nằm ở nhãn trợ năng.
- **App** «Hiện [Trạng thái: mọi mệnh đề] mà [Người: bất kỳ ai] [Vai: có tham gia] [Từ Chương: không giới hạn] [Đến Chương: không giới hạn]». Ở 1.100 px xuống hai hàng.
- **Đề xuất** Ba ô đầu bỏ tên ô: «Hiện mọi mệnh đề mà bất kỳ ai có tham gia, từ … đến …». `Dropdown` đã có kiểu `field` không in tên ô. P-E42 sắp thêm ô «Tính tới» nên hàng này còn dài thêm.

### HD-201 · 🟡 · Chấm ở hàng danh sách không khớp số lượt, không có dấu đóng

- **Thiết kế** A8 HTML dòng 1488: «Làn theo cảnh · ● có lượt · ■ điểm kết thúc», mỗi cảnh một ô nên thấy lượt nằm đâu trong truyện.
- **App** Mỗi chấm là một cảnh có lượt, xếp sát nhau (`PropositionRow.svelte:131`): «7 lượt · 20.3 đến 22.2» đi với 6 chấm, vì 22.2 có hai lượt. Mệnh đề đã đóng không có ■, lượt sau chỗ đóng trông như lượt thường. Chấm không thêm gì cho dòng chữ ở trên.
- **Đề xuất** Vẽ làn theo cảnh hoặc theo Chương, có ■; chưa làm thì bỏ hàng chấm.

### HD-202 · 🟡 · Bộ lọc, cách xếp, cách nhóm không nhớ theo Truyện, chưa phiếu nào nhận

- **Thiết kế** A8 dòng 73: «Bộ lọc, cách xếp, nhóm và ẩn/hiện khung lọc nhớ theo Truyện.»
- **App** Chọn «Lượt gần nhất», tải lại: về «Mới tạo». Ba giá trị là biến của màn (`PropositionsTab.svelte:85–89`). Màn mẫu không nhớ là đúng P-E21, nhưng P-E42 lấy nguyên «Ngoài miền» của P-E21, nên không phiếu nào làm phần này.
- **Đề xuất** Thêm một dòng vào P-E42, hoặc ghi rõ là để sau bản đầu.

### HD-203 · 🟡 · Hộp Thêm lượt cắt nhãn «Người nói»

- **Thiết kế** A8 HTML mục «Thêm lượt»: tên ô đứng riêng, hiện đủ.
- **App** Nút ghi «Người … Lan», ngay trên «Người nhận: Mẹ Dũng». Chữ cần 60 px mà ô nhãn có 52 px, dù hộp còn thừa chỗ; thấy ở cả Sáng 1.440 px và Tối 1.100 px. `Picker` cho nhãn co lại và cắt bằng dấu ba chấm (`app/src/lib/ui/overlay/Picker.svelte:436`).
- **Chưa ai nhận** Bàn giao P-E21 đã nêu là ngoài phạm vi sửa.
- **Đề xuất** Trong `Picker`, chỉ cho phần giá trị co, nhãn giữ đủ chữ. Sửa một chỗ, mọi màn dùng `Picker` đều được.

### HD-204 · 🟡 · Chỗ của focus sau Hoàn tác và khi mở hộp Thêm lượt

- **Thiết kế** A8 không nói riêng về Hoàn tác; dòng 74 đòi trả về đúng chỗ khi quay lại. A3 dòng 12: con trỏ đặt sẵn ở phần phải điền.
- **App** Đóng mệnh đề, mở lại, hoặc tạo mệnh đề rồi bấm «Hoàn tác»: focus về `body` (`PropositionsSample.svelte:29`). Hoàn tác thêm lượt và đổi đáp án cuối thì focus ở lại đúng chỗ. Hộp Thêm lượt mở ra với focus ở nút ×, nên bấm Enter là hộp đóng ngay; hộp Thêm mệnh đề đã tự đưa con trỏ vào câu hỏi (`NewPropositionDialog.svelte:139`).
- **Đề xuất** Sau Hoàn tác, về khung Điểm kết thúc hoặc tiêu đề trang. Hộp Thêm lượt đặt focus ở «Loại». Phần Hoàn tác cùng lỗi với HD-174, HD-187, HD-195.

### HD-205 · 🟡 · Viền nút «Mở» nhạt hơn mức chung

- **Thiết kế** A1.1 dòng 8: viền điều khiển từ 3 : 1 ở cả năm chủ đề.
- **App** Dùng `--color-line` (`PropositionRow.svelte:288`): Sáng 1,35; Ngà 1,28; Đồng cỏ 1,32; Giấy ấm 1,35; Tối 1,62. Các dropdown cùng màn đạt 3,63 đến 4,83.
- **Đề xuất** Đổi sang `--color-control-line`, như HD-184, HD-194.

## Đã khớp

- **Danh sách:** câu hỏi, chỗ bắt đầu, người kèm dấu ✓ ½ ✗ ?, số người tin sai, nút Mở; nhóm có số đếm; câu báo và Xóa lọc khi không khớp.
- **Bảng người × lượt:** mỗi lượt một cột, cảnh xen giữa không hiện, hai lượt ở 22.2 nằm dưới một ô cảnh; Gọn và Chi tiết; cột «Tại …» kèm «từ …»; «Ngoài mặt: Minh» ở lượt giả vờ.
- **Vùng cuộn (A1.2 #71):** kéo nền dời bảng cả hai chiều, Shift + con lăn cuộn ngang, hàng đầu và cột tên đứng yên ở 40 người × 60 lượt.
- **Dải xung đột:** chữ đúng A8, mở đúng cột và tô đúng ô; Quay lại trả focus về đúng dải đã bấm.
- **Khung Lượt:** công tắc, câu đã nói, phản ứng, nói thật hay nói dối; lượt sau điểm kết thúc mờ và nói lý do.
- **Hộp Thêm mệnh đề:** ba tầng, dải lượt viền liền và viền đứt, «Chưa rõ» có sẵn, trùng câu thì chặn và cho mở cái đã có; tạo xong mở đúng mệnh đề. Esc trả focus về nút đã mở.
- **Điểm kết thúc:** hai tùy chọn, bốn kiểu đóng, người còn thiếu, hai lý do cần mở lại với đúng nút.
- **Tương phản chữ** ở các cặp đã đo, năm chủ đề, từ 5,06 : 1. Không cuộn ngang trang ở 1.100 px, không nút nào dưới 24 px.
- **Nợ hình P-E21** (#1050) và **P-E50** (#1149): đã xem danh sách, bảng, Lượt, lịch sử, hai hộp, khung Điểm kết thúc, Mẫu câu hỏi khi còn mờ, ở Sáng và Tối trên Chromium. Lệch ở HD-196 đến HD-205, còn lại khớp. Ngà, Đồng cỏ, Giấy ấm chỉ đo tương phản.

## Đã có phiếu hoặc đã chốt, không ghi

- Không có trục mốc, làn mệnh đề × cảnh, Mật độ, Bộ lọc nâng cao, loại câu hỏi; mệnh đề không khớp thì ẩn; mặc định Chi tiết; tắt lượt chỉ mờ một cột; hình người; khung «Kiểm lỗi bằng luật»; thẻ «Đang lọc»: bảng «Chỗ lệch bản sao» của P-E21, P-E50.
- Chỉ ba loại lượt; «+ Ai biết điều này?»; thêm đáp án, sửa câu hỏi; mở cảnh từ lượt; Độc giả chọn sẵn: P-F34. Bắt đầu «Trước truyện»: P-E51.
- Tắt được mọi lượt, Hoàn tác khi tắt lượt, dấu tính tới một chỗ, lỗi đọc: P-E42.
- Mệnh đề tắt: màn chỉ còn câu báo, P-E42 đổi thành dải trên cùng và chỉ đọc. Phiếu chưa nhắc nút bật lại; thành phần đã có sẵn chỗ cho nút «Công cụ và kiểm tra» (`onopentools`), nhớ truyền vào, như HD-180, HD-189.
- Danh sách trong Truyện đổi kiểu theo P-T25: chưa ghi lệch về kiểu hàng.

## Mục cũ của màn này

Không có, đây là lần soát đầu. TL đã nhận HD-179 đến HD-195 vào P-E40 (bình luận 30/12 13:39); sổ đã ghi theo.
