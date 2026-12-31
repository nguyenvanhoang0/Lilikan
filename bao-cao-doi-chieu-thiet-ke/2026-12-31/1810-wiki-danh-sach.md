# Đối chiếu giao diện · Wiki: danh sách và trang hồ sơ · 31/12/2026 18:10 (UTC+07:00)

- **Main** 9f25533e18aaf4c01b846854226a730b29530190
- **Chuẩn dùng** theo bản sao, không mở canvas gốc: A15 mục 1, 2; A20 mục 2; A23 mục 3; F7 mục 3; A11; A0, A1.1 cho danh sách.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với bộ lệnh mẫu. Lượt hai; trọng tâm là phần mới từ 30/12: trang tạo, ⋯ của hồ sơ, gộp, Dùng chung (P-E05, P-E30, P-F16).
  - 1440 × 900, 1100 × 900, 1100 × 700; Sáng, Tối. Viền nút đo thêm ở Ngà, Đồng cỏ, Giấy ấm.
  - Hộp: Đổi tên, Nhãn, Tên khác, Gộp, Dùng trong Truyện, Sao chép, hộp sau khi sao chép, Thôi dùng, Lưu trữ, Bỏ trang mới. Gộp rồi Hoàn tác, gộp hai lượt liền, hỏi lần hai, khác nhãn, 300 hồ sơ để chọn.
  - Tình huống: chỉ đọc, Wiki tắt, kho bận ở lượt đọc, xem trước và Lưu trữ, danh sách đang tải, hồ sơ ở Lưu trữ, tên trùng ở Truyện và ở Dùng chung, tên dài.
  - Tab, Enter, Esc, mũi tên, chỗ con trỏ về khi đóng hộp.
- **Chưa xem** Windows/WebView2; gõ Telex thật; lõi thật (lỗi và số chỗ dùng được giả ở cầu mẫu); Tương phản cao; hồ sơ ở khung bên của Soạn thảo; hộp Gộp có bài rơi vào mục đang ẩn.
- **Tóm tắt** Lệch đáng sửa nhất: Lưu trữ hay đổi tên một hồ sơ Dùng chung mà hộp không nói hai Truyện đang dùng nó. 🔴 0 · 🟠 4 · 🟡 4.

## Sai lệch

Số dòng của A15, A20, F7, A11 là bản chữ ở `docs/thiet-ke/van-ban/`; ghi «HTML» là tệp ở `docs/thiet-ke/bang/`. Tệp app nằm ở `app/src/lib/features/wiki-browse/`. Mỗi mục đều thấy ở ít nhất hai lần mở màn.

### HD-375 · 🟠 · Sửa hồ sơ Dùng chung mà không được báo là đổi cho mọi Truyện

- **Thiết kế** A15 dòng 70: dải «Hồ sơ Dùng chung · dùng ở 2 Truyện. Sửa ở đây đổi cho cả Mùa gió chướng và Người bán xuồng. Muốn khác riêng cho Truyện này thì sao chép.», kèm nút «Sao chép để chỉnh riêng». A11 dòng 87: hộp xác nhận «nêu hậu quả cụ thể».
- **App** «Con đò của ông Sáu» đang dùng ở hai Truyện:
  - Hộp Lưu trữ chỉ ghi «Hồ sơ rời danh sách. Chỗ đang trỏ tới vẫn giữ và hiện tên cũ.» (`ArchiveDialog.svelte:28`), giống hệt hồ sơ riêng.
  - Hộp Đổi tên, Nhãn cũng không nói. Trang Soạn không có dải nào. Trang hồ sơ chỉ có dòng «Đang dùng ở 2 Truyện», phải bấm mới thấy tên Truyện.
- **Hại** Đang viết Truyện này, dọn một hồ sơ, thì Truyện kia cũng đổi theo mà không biết.
- **Đề xuất** Hộp Lưu trữ, Đổi tên, Nhãn và trang Soạn thêm một câu khi hồ sơ đang dùng ở từ một Truyện: «Đang dùng ở Mùa gió chướng và Bến cũ. Đổi ở đây là đổi cho cả hai.» Dữ liệu đã có (`used_in`). P-F16 ghi ở Chỗ lệch rằng dải thành dòng mở ra được, nhưng chưa nói tới câu cảnh báo. P-G50 chỉ đếm chỗ dùng, chưa nhận câu này.
- **Phiếu đã dựng** P-F16, P-E05, P-E31.

### HD-376 · 🟠 · Hộp «Tên khác»: bấm «Xong» hay Esc thì mất tên vừa gõ, không hỏi

- **Thiết kế** A11 dòng 85: Esc «hỏi lại nếu đã chọn» ở cửa sổ có phần chưa lưu. Không bảng nào vẽ riêng hộp này.
- **App** Cách thấy lại: ⋯ › Tên khác…, gõ «Hạnh Đò», bấm «Xong». Hộp đóng, hồ sơ vẫn chỉ có «Hạt», không câu báo nào. Đang sửa «Hạt» thành «Hạt Nhỏ» rồi bấm «Xong» cũng vậy. Esc khi đang sửa một dòng thì đóng cả hộp, không chỉ thôi sửa dòng đó.
- **Hại** «Xong» đọc như «đã ghi». Tên khác là thứ để tìm ra hồ sơ, thiếu mà không biết thì lần sau tìm không thấy.
- **Đề xuất** «Xong» khi còn chữ thì ghi luôn như Enter rồi mới đóng; trùng tên hay lỗi thì ở lại hộp. Esc lần đầu thôi sửa dòng đang mở. Hợp với hàng 12 của P-F54, nơi đã nhận ca mất tên ở trang tạo.
- **Phiếu đã dựng** P-E05 (`NamesDialog.svelte:170`).

### HD-377 · 🟠 · Tạo hồ sơ xong thì đứng ở trang đọc trống, không ở chỗ viết

- **Thiết kế** A15 dòng 10 và 73: tạo là có ngay một trang để viết, kèm câu «Trang trống. Mở Mục Wiki ▾ trên thanh công cụ để chọn mục cần dùng…».
- **App** Gõ «Chú Năm», Enter: mở trang đọc (`WikiNewView.svelte:252`), cả trang chỉ có một dòng «Nguồn: Mùa gió chướng». Không câu nào mời viết tiếp. Bấm «Soạn» mới tới đúng trang trống của A15.
- **Vì sao nay mới lệch** P-E05 chốt mở trang hồ sơ khi trang soạn chưa có kho thật. P-E31 đã nối trang soạn, nhưng đường này chưa đổi theo.
- **Đề xuất** Tạo xong mở thẳng trang soạn; «Về trang hồ sơ» rồi «Quay lại» vẫn về danh sách. Nếu TL muốn giữ trang đọc thì để câu trống của A15 và nút «Soạn» ngay trong thẻ. Chưa phiếu nào nhận.
- **Phiếu đã dựng** P-E05, P-E31.

### HD-378 · 🟠 · Wiki tắt: chỉ có «Tính năng này đang tắt ở đây.», không có lối bật lại

- **Thiết kế** A20 dòng 92 đến 94: «Wiki đang tắt ở Truyện này. Hồ sơ vẫn nằm trong kho. Bật Wiki ở Bộ công cụ của Truyện để xem và sửa.» và nút «Mở Bộ công cụ».
- **App** Trang tạo: gõ tên, Enter thì không tạo, dải báo không có nút, không nói tính năng nào (`WikiNewView.svelte:386`). Trang hồ sơ: cùng câu, chữ mờ 12,5 px dưới tên (`WikiProfileView.svelte:272`); nút «Soạn» biến mất, sáu lệnh trong ⋯ mờ, chỉ «Sao chép» có lý do.
- **Đề xuất** Dùng câu và nút của A20, mở Bộ công cụ của đúng Truyện. Vẫn cho đọc hồ sơ như nay (P-B47 đã chốt). Cùng loại với HD-171 của Timeline mà P-F62 đã nhận, nên vào chung phiếu đó. P-E05 chốt câu báo, không chốt bỏ nút.
- **Phiếu đã dựng** P-E05.

### HD-379 · 🟡 · Hộp Gộp mời chọn cả hồ sơ không gộp được, rồi vẫn bày như sắp gộp

- **Thiết kế** F7 dòng 89: «Không gộp được hai hồ sơ khác loại, ví dụ Nhân vật với Nơi chốn».
- **App** Từ «Hạnh» (Nhân vật), danh sách có «Bến Gió» (Địa điểm), không mờ, không ghi lý do. Chọn rồi mới có dải «Hai hồ sơ không có nhãn nào chung nên không gộp được.». Quanh dải đó vẫn còn «Giữ «Hạnh». «Bến Gió» thành bí danh.», nút «Đổi bên giữ lại» bấm được và năm nhóm số 0; hộp cao 561 px.
- **Đề xuất** Dòng không gộp được thì mờ kèm lý do, như hộp «Sao chép sang Truyện» đang làm; nhãn đã có trong danh sách. Khi bị chặn thì chỉ giữ ô chọn và dải lý do. Nên vào P-K22, vì phiếu đó sửa tiếp hộp này.
- **Phiếu đã dựng** P-E30 (`MergeDialog.svelte:58`, `:201`, `:218`).

### HD-380 · 🟡 · Hộp Gộp: «Thử lại» xong thì con trỏ về `body`

- **Thiết kế** A11 dòng 98: bàn phím đầy đủ, con trỏ không lọt ra ngoài cửa sổ.
- **App** Kho bận ở lượt xem trước, hoặc ở lượt đọc danh sách: bấm «Thử lại», đọc được, dải báo mất và con trỏ về `body` dù hộp còn mở. Phải Tab lại từ đầu hộp.
- **Đề xuất** Đọc xong đưa con trỏ về ô chọn hồ sơ. Cùng loại với HD-152 (hàng 6 của P-F54).
- **Phiếu đã dựng** P-E30 (`MergeDialog.svelte:270`).

### HD-381 · 🟡 · Hồ sơ ở Lưu trữ thiếu nút «Xem trong Lưu trữ»

- **Thiết kế** A20 dòng 96 và HTML dòng 584: dải «Hồ sơ đang ở Lưu trữ…» có nút «Xem trong Lưu trữ».
- **App** Chỉ có chữ «Đang ở Lưu trữ». Nút này có trong thông báo ngay sau khi lưu trữ, hết thông báo thì không còn. «Khôi phục» nằm trong ⋯.
- **Đề xuất** HD-156 đã đưa dải báo vào P-F54 hàng 10; thêm nút này vào cùng dải.
- **Phiếu đã dựng** P-E05 (`WikiProfile.svelte:265`).

### HD-382 · 🟡 · Ba chỗ nhỏ ở đầu trang và ⋯

| Chỗ | Nên | App |
|---|---|---|
| Viền nút «Soạn» | như nút ⋯ cạnh nó; P-E55 chốt viền nút từ 3 : 1 | 1,28 đến 1,35 : 1 ở bốn chủ đề sáng, 1,62 : 1 ở Tối; ⋯ là 3,63 đến 4,83 : 1. Lệnh chính lại mờ hơn lệnh phụ |
| Tên hồ sơ dài (96 ký tự, cửa sổ 1.100) | nhãn đọc liền một dòng | «Nhân vật» bị bóp thành hai dòng «Nhân / vật» |
| ⋯ khi kho chỉ đọc | một cách ghi lý do | hai lệnh «Dùng trong Truyện…», «Sao chép sang Truyện…» lặp «Kho đang mở chỉ đọc», năm lệnh kia mờ không lý do |

- **Đề xuất** «Soạn» dùng màu viền của `Button`. Nhãn không xuống dòng. Dải đầu trang đã nói lý do chỉ đọc, nên bỏ hai dòng lặp, hoặc ghi cho cả nhóm.
- **Phiếu đã dựng** P-E31 (nút «Soạn»), P-B65, P-F16.

## Đã khớp

- **⋯ của hồ sơ:** mở bằng chuột, Esc và đóng hộp thì con trỏ về ⋯; Lưu trữ đứng cuối, sau vạch ngăn như A20. Hồ sơ ở Lưu trữ chỉ còn «Khôi phục» bấm được.
- **Hộp:** con trỏ vào ô nhập, không có ô nhập thì vào «Hủy»; hộp Gộp rộng 560 px, bo 14 px, vừa cửa sổ 1100 × 700 khi mở ba nhóm. Lỗi lúc lưu trữ hiện trong hộp kèm «Thử lại».
- **Gộp:** nói rõ bên giữ và bên thành bí danh, chọn sẵn bên nhiều dữ liệu, đổi bên được, hỏi lần hai kèm lý do. Gộp xong con trỏ vào tên hồ sơ giữ lại, «Quay lại» về Thư viện. Hoàn tác có ở thông báo và ở dòng «Đã gộp …»; lượt cũ bị chặn thì nêu lượt cần hoàn tác trước.
- **Dùng chung:** dòng «Đang dùng ở 2 Truyện» mở ra danh sách; Thôi dùng có Hoàn tác; còn chỗ trỏ tới thì nêu số và khóa nút. Hộp sau khi sao chép liệt kê phần không chép được, chọn sẵn «Giữ bản cũ».
- **Trang tạo:** con trỏ vào ô tên, chọn sẵn Truyện, báo tên trùng ở Truyện và ở Dùng chung đúng thứ tự nút của A23; rời trang khi đã chọn nhãn thì hỏi.
- **Nợ hình** đã xem trên Chromium. P-E30: hộp Gộp, chiều gộp, danh sách nhóm, dòng «Đã gộp … · Hoàn tác» khớp, trừ HD-379, HD-380; chưa xem Tương phản cao. P-F16: dòng Truyện đang dùng, các hộp, dải trùng tên khớp, trừ HD-375, HD-382; «Sao chép từ…» chưa xem. P-B47: chỉ đọc, lỗi, Lưu trữ xem lại, lệch ở HD-378, HD-381. Cả ba chưa xem trên WebView2.
- **Đã chốt khác thiết kế, không ghi:** không có «Thêm làm bí danh» (P-B66); không có nút «Tạo hồ sơ» (P-B66); không có «Thay chữ trong bản văn», «Đổi tên từ mốc» (P-E05, P-B67); không có điểm độ khớp (P-E30).
- **Đã có phiếu, không ghi:** trường ở lại hồ sơ cũ khi gộp (P-K22); thẻ «Đang được dùng» và danh sách từng chỗ (P-G50); tên dài tràn khỏi ô chọn (P-F42 hàng 6c, 6d); ↓ và Enter trong hộp chọn Truyện (HD-361, P-F45); hộp «Bỏ trang mới» mở với con trỏ ở × (P-F42 hàng 6b).

## Mục cũ của màn này

P-F54 chưa làm nên HD-147 đến HD-156 còn nằm ở phiếu đó.

- **Đo lại, còn nguyên:** HD-147 (Hạnh, Bến Gió, «Quay lại» về Thư viện), HD-148, HD-150, HD-151 (hàng đầu của trang mới ở y −477), HD-153, HD-154, HD-155, ngày sửa hai dòng và dấu Lưu trữ của HD-156.
- **HD-152 sửa một phần:** ở trang hồ sơ, «Thử lại» xong con trỏ nay vào tên hồ sơ. Ở danh sách vẫn về `body`. Phần câu báo ngoài khung nhìn chưa đo lại.
- **Chưa đo lại:** HD-149; hàng khớp mười hai tên của HD-156. `WikiBrowse.svelte` chỉ đổi phần nút tạo nên nhiều khả năng còn.
