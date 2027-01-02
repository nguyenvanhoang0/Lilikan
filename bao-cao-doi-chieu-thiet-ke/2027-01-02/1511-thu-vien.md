# Đối chiếu giao diện · Thư viện: kệ Truyện · 02/01/2027 15:11 (UTC+07:00)

- **Main** 3078060a703156d30b59e110bc1a018e35bf644a
- **Chuẩn dùng** theo bản sao: B1, A0, A1.1 §6, A26. Phiên này không đọc được nội dung canvas gốc; canvas đang ở bản `1798853037-479c`, nên bảng có thể đã đổi. Bảng B1 được dựng bằng Chromium ở 1440 × 900 để đo cạnh app.
- **Lượt thứ tư của màn này.** Từ lượt 01/01 10:10, phần đổi nhiều nhất là P-E79 (nhịp hiện đầu, giữ dữ liệu trong phiên), P-F88 (dòng kho bản sao), P-G75, P-C43 và lượt rà chữ 01/01. Lượt này xem phần mới và các dòng nhắc mà lượt trước chưa thấy.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium với dữ liệu mẫu:
  - Cỡ và chủ đề: 1440 × 900 Sáng, 1100 × 900 Tối; thêm 1100 × 600 và Tương phản cao. Không phải tình huống nào cũng xem ở cả hai cỡ.
  - Tình huống: 25 Truyện, kho rỗng, chỉ đọc; lệnh đọc Kệ trễ 25 ms, 400 ms, 3 giây; lỗi khi sang trang, tìm, sắp xếp; đọc lại ngầm lỗi; đọc lại hoặc mở chỗ Viết tiếp lỗi; có chữ mới ở kho bản sao; dòng chỗ đặt kho; dòng sao lưu cùng ổ (ngày thứ ba).
  - Đã mở: menu ⋯, «Sắp xếp», «Đã có Truyện ở máy khác?», hộp «Dời vào Truyện» đủ hai bước, năm tab dưới Kệ.
  - Bàn phím: Tab từ tiêu đề tới Kệ, Esc ở menu, ô chọn và hộp, Ctrl+N khi Kệ đọc lỗi.
- **Chưa xem** Windows/WebView2, lõi thật, bìa có ảnh thật, bốn chủ đề còn lại, bộ gõ thật, dòng «Chưa có bản sao lưu», dải «Sao lưu lỗi» cùng lúc với dòng kho bản sao. Nội dung tab Wiki, Ý tưởng, Timeline, Lưu trữ là màn khác.
- **Tóm tắt** Lệch đáng sửa nhất: một lượt đọc Kệ lỗi làm mất cả «Viết tiếp», «Tạo nháp», ⋯ và dải tab. 🔴 0 · 🟠 1 · 🟡 2.

## Sai lệch

### HD-568 · 🟠 · Sang trang, tìm hay sắp xếp gặp lỗi: mất cả nút đầu trang và dải tab

- **Thiết kế**
  - A1.1 §6 (bản chữ dòng 171), «Kho đang bận»: câu báo «và Thử lại tại chỗ. Chưa có gì bị đổi.»
  - B1 (HTML dòng 156–163): «Viết tiếp», «Tạo nháp», ⋯ thuộc đầu trang, không thuộc Kệ; dải tab (dòng 174) cũng là khu riêng.
  - P-E79, Bảng ca Phần 2, ca 5: «báo lỗi riêng phần đó, có Thử lại, không mất phần đang hiện».
- **App** `LibraryPage.svelte:876`: `ready` đòi `error === null`, nên cả dòng Viết tiếp và khối nút (`:905`) biến mất khi Kệ lỗi. Dải tab cũng theo điều kiện đó (ngay trên `:850`). Đo ở kho 26 Truyện, có chỗ viết tiếp:

| | Nút đầu trang | Dòng Viết tiếp | Thẻ | Tab |
|---|---|---|---|---|
| Trước khi bấm | 3 | 1 | 24 | 5 |
| «Trang sau» lỗi, 1440 và 1100 px | 0 | 0 | 0 | 0 |
| Tìm «bến» lỗi, 1440 px | 0 | 0 | 0 | 0 |
| Đổi «Sắp xếp» lỗi, 1440 và 1100 px (chưa có chỗ viết tiếp) | 0 | – | 0 | 0 |

  Tiêu đề vẫn ghi «Truyện · 26» trên khoảng trống. Ctrl+N vẫn tạo được bản thảo, nên việc ẩn nút không phải vì lệnh bị khóa. Đọc lần đầu chậm cũng vậy: tới khi Kệ về (thử 3 giây), đầu trang không có nút nào, trong khi A1.1 §6 (dòng 167) ghi «giữ tiêu đề cột và thanh công cụ».
- **Cách thấy lại** `#/library`, thêm `{ command: "libShelfList", code: "db.busy" }` vào `lilikanSample.faults`, bấm «Trang sau».
- **Đề xuất** Nút đầu trang chỉ theo điều kiện của chính nó (chỗ viết tiếp, mã Thư viện), không theo lỗi của Kệ. Đã có Kệ trước đó thì giữ dải tab, và giữ thẻ cũ cùng nhãn trang cũ, đặt câu lỗi trong khu Truyện. Lần đọc đầu thì giữ chỗ cho khối nút.
- **Phiếu đã dựng** P-E73, P-E79. P-F97 (#1875) không sửa chỗ này; nên vào P-F94.

### HD-569 · 🟡 · Dòng kho bản sao và dòng chỗ đặt kho hiện cùng lúc, đẩy Kệ xuống 138 px

- **Thiết kế** Chưa bảng nào vẽ hai dòng này (nợ hình P-E78, P-F88). Luật gần nhất là P-E78, Bảng ca, ca 11: «Mỗi lúc một dòng»; ca đó viết cho dòng cùng ổ, chưa nhắc dòng kho bản sao có sau.
- **App** `LibraryPage.svelte:597–646`: dòng kho bản sao đứng ngoài chuỗi chọn một dòng. Ở 1440 và 1100 px: dòng thứ nhất y 160, cao 58 px; dòng thứ hai y 242, cao 32 px; thẻ đầu ở y 362. Chỉ có dòng Viết tiếp thì thẻ đầu ở y 224. Hai nút cạnh nhau cùng tên «Ẩn dòng nhắc», trình đọc màn hình không phân biệt được. Ở 1100 × 600, ngay khi về kho chính, Kệ chỉ thấy một hàng và bị cắt ở phần chữ.
- **Cách thấy lại** Cài đặt › Dữ liệu › «Phục hồi toàn Thư viện…», mở kho mới, tạo Chương và gõ một câu, về Thư viện, bấm «Về kho chính».
- **Đề xuất** Cho dòng kho bản sao vào cùng chuỗi: có nó thì tạm không hiện dòng chỗ đặt kho; «Sao lưu lỗi» vẫn luôn hiện. **Nên vẽ thêm vào thiết kế** thứ tự ưu tiên của các dòng nhắc ở đầu Thư viện.
- **Phiếu đã dựng** P-E78, P-F88. Nên vào P-F94.

### HD-570 · 🟡 · Chỗ Viết tiếp đọc lỗi: nút «Viết tiếp» tụt 92 px ngay sau khi bấm

- **Thiết kế** B1 (HTML dòng 156–163): các nút ngang hàng với tiêu đề. A1.1 §6: Thử lại tại chỗ.
- **App** Khối lỗi nằm trong cột tiêu đề (`:867`, `:889`) và đầu trang canh đáy (`:1023`), nên khối nút bị kéo xuống theo. Ở 1440 và 1100 px: «Viết tiếp» từ y 104 xuống 196, thẻ đầu từ y 224 xuống 316. Khối lỗi dính sát dòng Viết tiếp, khoảng hở 0 px, và có thêm một nút chính «Thử lại» cạnh «Viết tiếp». Bấm «Viết tiếp» mà gặp lỗi thì khối lỗi hiện ra ở cùng chỗ. Thử lại xong thì nút về y 104 và giữ focus, đúng.
- **Cách thấy lại** Có chỗ viết tiếp, đặt lỗi `edResumeGet`, `db.busy`, bấm «Viết tiếp».
- **Đề xuất** Đặt khối lỗi thành một hàng dưới cả đầu trang, cách 12 px; «Thử lại» là nút phụ khi «Viết tiếp» vẫn dùng được. Cùng cách với hàng 11 của P-F97.
- **Phiếu đã dựng** P-E79. Nên vào P-F94.

## Đã khớp

- Đầu trang: tiêu đề, dòng Viết tiếp, «Viết tiếp», «Tạo nháp», ⋯, đúng thứ tự B1; chưa có chỗ viết thì «Tạo nháp» là nút chính.
- Nhịp hiện đầu (P-E79): lệnh trễ 25 ms thì cả màn hiện một lần, không thấy «Đang tải…». Trễ 400 ms thì năm thẻ chờ hiện trước, rồi thẻ thật.
- Đọc lại ngầm lỗi khi về Thư viện: Kệ cũ còn đó, lỗi có «Thử lại»; đổi chữ tìm thì lỗi mất.
- Dòng kho bản sao: đúng câu, «Mở kho đó» vào đúng bản sao và dải «Bạn đang viết trong bản sao…» hiện; tên kho dài không tràn ở 1440 px; Tương phản cao có viền.
- Dòng chỗ đặt kho, dòng sao lưu cùng ổ: hiện đúng lúc; ẩn dòng chỗ đặt kho xong thì focus về tiêu đề.
- Kho rỗng: đúng câu và nút; «Đã có Truyện ở máy khác?» có ba mục, gồm «Nhập gói của một Truyện…».
- Hộp «Dời vào Truyện»: Esc trả focus về nút; bước xem trước nêu nơi đến; dời xong tab ghi «Bản thảo 0».
- Dải tab đứng yên một chỗ (y 717,7) khi đổi qua Wiki, Ý tưởng, Timeline, Lưu trữ.

**Nợ hình nay đã xem** (Chromium; chưa thay cho lượt duyệt trên Windows):

- P-E78: dòng «Kho của bạn ở…» ở kho trống và ở Kệ, dòng cùng ổ, menu ba mục: chạy đúng phiếu, bản sao không có hình để so. Khi đứng cùng dòng kho bản sao: HD-569.
- P-F88: dòng «… bạn viết ở kho …» và dải kho bản sao đã có chữ mới: đúng phiếu, lệch ở HD-569.
- P-E79: nhịp hiện đầu của Kệ khớp; lỗi đứng dưới dòng Viết tiếp: lệch (HD-570).

**Ghi thêm, không thành mục:**

- B1 ghi «Đưa vào Truyện»; app nay ghi «Dời vào Truyện…» theo lượt rà chữ 01/01, cùng chữ với A0 và A24. Nên sửa chữ ở B1.
- Ngày «1/1/1970» trên thẻ là của dữ liệu mẫu.

## Mục cũ của màn này

- **HD-302** còn: khối «Kho đang bận» vẫn có bóng. Chờ P-F42 hàng 5b (#1667).
- **HD-453, HD-456, HD-457, HD-458** còn, thấy lại ở lượt này.
- **HD-454, HD-455** chưa đo lại; phiếu chưa vào `main`.
- Sáu mục HD-453 đến HD-458 ở P-F97 (#1875), đang chờ trong đợt gộp #2011. Lượt sau soát lại.
