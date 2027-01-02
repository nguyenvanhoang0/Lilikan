# Đối chiếu giao diện · Soạn thảo: tab và khung (lượt bốn) · 02/01/2027 19:12 (UTC+07:00)

- **Main** be3d3a2348edaccec2da8d9d7b3fe27a413550ea
- **Chuẩn dùng** theo bản sao: L3, A0 (dải tab, đầu khung, hộp đóng tab), A24 mục 3. L2 là bảng cũ, thua A0. Phiên này không đọc được nội dung canvas gốc; canvas đang ở bản `1798853037-479c`, mới hơn bản sao, nên bảng có thể đã khác.
- **Vì sao soát lại** từ lượt 01/01 14:12, màn có thêm: khung chỉ đọc khi bản chính không phải bản đang viết và bản cũ mở ở tab mới khi thiếu chỗ (P-F46), nhãn nổi của nút (P-F88), tab Mệnh đề (P-E42), và lượt sửa chữ 01/01.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ và chủ đề: 1440 × 900 Sáng, 1100 × 900 Tối; thêm 1440 Tối, 1900 Sáng và Tối, 1600 Tương phản cao giả lập, thu cửa sổ còn 1100 và 1000 px.
  - Tình huống: một tới ba khung, ô trống, 13 tab, v1 là bản chính khi đang viết v2 (ở khung Chính, khung Phụ, tab riêng), bản cũ và So sánh, tên Chương 67 ký tự, kho chỉ đọc, mở lại app.
  - Đã mở: menu ＋, Bố cục, ⋯ của tài liệu, của khung Phụ và của tab màn, danh sách tab thừa, Mở nhanh, hộp «Không đủ chỗ…», «Chuyển khung Chính…», «Đóng tab…», đổi tên tab, tab Mệnh đề, tab Hành trình viết.
  - Bàn phím: F6, Ctrl+T, Ctrl+W, Ctrl+1, Ctrl+P, Ctrl+Enter, Ctrl+Shift+E, Ctrl+Shift+M, ← và Home ở khe, Esc, Enter.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; Telex, VNI; thu phóng 125–200 %; Ngà, Đồng cỏ, Giấy ấm; khung bên đang tải và lỗi mở; Tập trung (khớp ở lượt 01/01); tab Thuật ngữ; Chương của Truyện khác (HD-317).
- **Tóm tắt** Lệch đáng sửa nhất: Chương có bản chính v1 và đang viết v2 nằm ở khung Phụ, bấm «Sửa ở đây» thì không đổi khung, không báo gì, con trỏ nhảy về khung Chính và chữ gõ tiếp vào Chương khác. 🔴 1 · 🟠 2 · 🟡 1. Mục cũ chưa mục nào xong, tất cả đã có phiếu nhận.

## Sai lệch

Mục nào cũng thấy ở hai cỡ cửa sổ, mỗi cỡ một lần mở app riêng. Ba mục HD-581, 582, 584 cần cùng một thế: Chương có v1 đặt làm bản chính, còn chữ đang viết ở v2. HD-577 đã nói khung này không nêu lý do chỉ đọc khi đứng **một mình**; ở đây là lúc có khung thứ hai.

### HD-581 · 🔴 · «Sửa ở đây» bị từ chối mà không báo, chữ gõ tiếp rơi vào Chương khác

- **Thiết kế** L3 §5 (bản chữ dòng 66): «Chốt IME, lưu khung đang sửa thành công rồi mới chuyển. Lỗi lưu thì giữ nguyên và **báo** ở khung cũ.» P-F46 chọn cách không cho sửa ở khung này mà chọn bản ở dải báo; cách đó chỉ đứng được khi dải báo có hiện.
- **App** «Mười một» ở khung Chính, đang sửa. «Cầu Bến Gió» (v1 là bản chính, đang viết v2) ở khung Phụ, có nút «Sửa ở đây»:

| Bước, 1440 px hai cột | Màn hiện |
|---|---|
| Bấm «Sửa ở đây», hoặc Ctrl+Shift+E | nút «Sửa ở đây» biến mất; khung vẫn «Chỉ đọc»; không dải báo, không thông báo |
| Con trỏ | ở vùng viết của «Mười một» |
| Gõ « LẠC» | «Mười một» thành «Chữ của Mười một. LẠC», rồi tự lưu |

  Dải «Bạn đang viết v2…» chỉ hiện khi bấm thêm vào giấy của khung Phụ. Ở 1100 px khung nằm ở tab riêng: dải có hiện, con trỏ ở khung, gõ không ra chữ.
- **Kèm theo** «Đưa vào khung Chính» ở 1100 px: hộp hỏi ghi «đưa «Chương 2 · Cầu Bến Gió» vào khung Chính để bạn sửa», xong thì khung vẫn chỉ đọc, quyền sửa vẫn ở «Mười một».
- **Nguyên nhân** (đọc mã) nút hiện vì `behind` chỉ được biết sau lượt nhận quyền (`claim()`, `DocPane.svelte:506`); dải báo chỉ xét khung đang có focus (`behindFrame(near)`, `StudioPage.svelte:1586`), mà focus đã về khung cũ.
- **Cách thấy lại** Ở «Cầu Bến Gió» tạo v2, gõ vài chữ, đặt v1 làm bản chính. Mở «Mười một», Hai cột, mở «Cầu Bến Gió» ở ô bên, bấm «Sửa ở đây», gõ.
- **Đề xuất** Bị từ chối thì con trỏ không về khung cũ: hiện dải báo của đúng khung vừa bấm, con trỏ ở «Mở v2». Nên vào P-F91 Phần 2 ca 12, ca này đang sửa đúng dải đó; nên nâng mức gấp vì chữ vào sai bài.
- **Phiếu đã dựng** P-F46 (ca 12c), P-B63.

### HD-582 · 🟠 · Dải «Bạn đang viết v2…» hiện và ẩn theo focus, khung nhảy 64 px nên cú bấm bị mất

- **Thiết kế** Bản sao chưa vẽ dải này. L3 §5 (dòng 64, 66): «Sửa ở đây», «Đặt làm chính» là một lần bấm.
- **App** Hai cột, khung Chính mở v1, khung Phụ là bài khác. Dải nằm trên cả hai khung và chỉ có khi focus ở khung v1:

| Lúc | y của hai khung |
|---|---|
| Vừa bấm vào giấy v1 | 193 |
| Đang nhấn chuột ở «Sửa ở đây» của khung kia | 129 |
| Nhả chuột | không có gì xảy ra, khung vẫn chỉ đọc |
| Bấm lần thứ hai | nhận quyền sửa |

  Nút chạy khỏi con trỏ giữa lúc nhấn và nhả nên trình duyệt không tính là bấm. Ngược lại cũng vậy: đang ở bài kia, bấm «Đưa vào khung Chính» trên khung v1 thì dải hiện ra và cú bấm mất. Thấy ở 1440 và 1900 px, lần nào cũng vậy.
- **Cách thấy lại** Mở Chương ở thế trên, Hai cột, mở Chương khác ở ô bên, bấm vào giấy v1, rồi bấm «Sửa ở đây» ở ô bên.
- **Đề xuất** Đặt dải vào trong khung nó nói tới, dưới đầu khung, và luôn hiện khi khung đó đang mở bản khác. Cách này sửa luôn phần không báo của HD-581, và câu «Khung này đang mở v1» mới chỉ đúng khung. Nên vào P-F91 Phần 2 ca 12.
- **Phiếu đã dựng** P-F46.

### HD-583 · 🟠 · Mở lại app: khung bản cũ mất «So sánh với bản đang viết» và «Viết bản mới từ đây…»

- **Thiết kế** L3 §6 (dòng 79): «mở lại khôi phục đúng». P-F46 ca 4, 5: đang đọc v1 hay một mốc thì có hai lệnh này.
- **App** Cùng một khung v1:

| Lúc | Lệnh trong khung |
|---|---|
| Mở từ cột Phiên bản | «Khôi phục…», «So sánh với bản đang viết», «Viết bản mới từ đây…» |
| Đóng app, mở lại | chỉ còn «Khôi phục…» |
| Mở cột Phiên bản sau đó | vẫn chỉ còn «Khôi phục…» |

  Thấy ở 1440 px (khung bên) và 1100 px (tab riêng). Phải đóng khung rồi mở lại từ cột mới có lại.
- **Nguyên nhân** (đọc mã) lúc đọc lại bố cục, `readFrame` (`saved-layout.ts:138`) bỏ `opener`, còn `RevisionFrame.svelte:148` đòi có `opener` mới vẽ hai lệnh.
- **Cách thấy lại** Tạo v2, «Mở ở khung Phụ» ở v1, đóng app, mở lại.
- **Đề xuất** Vào P-F94 hàng 2, hàng này đang sửa đúng chỗ đọc lại đó (nhãn «Tài liệu», ghi chú của mốc) nhưng chưa kể hai lệnh.
- **Phiếu đã dựng** P-E68, P-F46.

### HD-584 · 🟡 · Thanh trạng thái ghi «Quyền sửa: Cầu Bến Gió» khi không khung nào giữ quyền sửa

- **Thiết kế** L3 §3 (dòng 37): mục này nói «Khung nào **đang giữ** quyền sửa, ở tab nào».
- **App** Hai cột, khung Chính mở v1 (đang viết v2), khung Phụ chỉ đọc: cả hai đầu khung ghi «Chỉ đọc», tab không có chấm xanh, nhưng thanh trạng thái ghi «✎ Quyền sửa: Cầu Bến Gió». Thấy ở 1440 và 1900 px.
- **Nguyên nhân** (đọc mã) `statusFrame` lấy khung Chính khi không có khung sửa (`StudioPage.svelte:460`); mục Quyền sửa dùng lại tên đó.
- **Cách thấy lại** Như HD-582, dừng trước khi bấm «Sửa ở đây».
- **Đề xuất** Ẩn mục khi `editFrameId` trống. Nên vào P-F91 Phần 3 ca 6: cùng mục, ca đó mới kể kho chỉ đọc.
- **Phiếu đã dựng** P-F46, P-B63.

## Đã khớp

- **Hàng tab và khung:** vùng tab y 36, cao 44 px; Hai cột 720 : 480 px, khe 16 px; Một lớn, hai chồng 360 : 361 px. Liền khung: các khung chồng mép 1 px, khung đang sửa có chấm.
- **Khe:** ← bớt 5 % (60 → 55), Home về 60.
- **Bản cũ:** đủ chỗ thì vào khung Phụ, thiếu chỗ thì sang tab mới, không hỏi. So sánh ở 1440 và 1100 px sang tab mới. Ctrl+W hay × thì về Chương, focus ở đúng nút vừa bấm trong cột.
- **Nhãn tab bản cũ:** tên 67 ký tự vẫn thấy «· v1» ở cuối.
- **Thu cửa sổ còn 1000 px rồi rộng lại:** khung bản cũ vào tab con rồi trở ra, đúng chỗ.
- **Nhãn nổi của ⇆ và ×:** hiện đủ câu, đọc được ở Sáng và Tương phản cao.
- **Hộp và Esc:** «Không đủ chỗ…», «Chuyển khung Chính…», «Đóng tab…» đóng bằng Esc thì focus về đúng khung. Menu ＋, Bố cục, ⋯ về đúng nút.
- **«Mở v2» khi khung ở bên Phụ:** nhận quyền sửa, hiện chữ v2, con trỏ cuối bài, gõ được.
- **Tab màn:** Mệnh đề, Hành trình viết không có thanh định dạng; ⋯ chỉ còn nhóm Tab; Esc về tab.
- **Mở lại app:** đủ tab, đúng tab đang mở, thứ tự giữ nguyên.
- **F6** ở ba khung đi đủ: thanh điều hướng, tab, thanh định dạng, từng khung, cột công cụ, thanh trạng thái.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-F46: nhãn tab của bản cũ khớp; hàng lệnh dưới đầu khung khớp lúc mới mở, mất khi mở lại app (HD-583); dải «Bạn đang viết v2…» lệch khi có hai khung (HD-581, 582). Xem ở Sáng, Tối.
- P-F88: nhãn nổi ở đầu khung khớp.
- P-E42: lối mở tab Mệnh đề từ ＋ khớp; nội dung tab không xem ở lượt này.

**Thấy nhưng không ghi thành mục:**

- «Đổi chỗ … với khung đứng trước; khung đầu đổi với khung cuối» dài 518 px, che nút của khung bên khi rê. Câu đúng; hai khung thì «Đổi chỗ hai khung» là đủ.
- Chân Mở nhanh ghi «khung phụ», chỗ khác đã đổi thành «khung Phụ».
- Mở lại app, khung bản cũ ghi «Tài liệu»: P-F94 hàng 2. Đầu khung Phụ hai hàng ở 480 px: P-F91 ca 1.
- Bấm vào giấy v1 thì focus về `body`: HD-577.

## Mục cũ của màn này

| Mã | Nay | Thấy gì ở lượt này |
|---|---|---|
| HD-316 | còn, P-F91 | tab Hành trình viết và cả tab Mệnh đề vẫn có cột công cụ |
| HD-317 | không thử lại, P-F91 | Mở nhanh chỉ tìm trong Truyện đang mở nên chưa dựng được thế này |
| HD-318 | còn, P-F91 | «Tab mới 10, 11, 3, 4…»; nút ghi «Chưa chọn» |
| HD-319 | còn, P-F91 | 1100 px: menu Bố cục rộng 479 px, tiêu đề in hoa một dòng |
| HD-320 | còn khi đọc chậm, P-F91 | bốn lần thường: focus ở «Viết tiếp»; giữ `edResumeGet` 0,5 giây thì focus ở «Chọn Chương…» |
| HD-321 | còn, P-F91 | hai khung: «✎ Quyền sửa: Cầu Bến Gió»; hộp vẫn ghi «Lưu và đóng tab» |
| HD-322 | còn, P-F42 | cả hai tab con cùng gạch chân trắng, mất chấm |
| HD-51 | còn phần Tìm kiếm, Cài đặt, P-F19 | ＋ có «Tab soạn thảo mới», «Mệnh đề», «Hành trình viết» |
| HD-470 | còn, P-F91 | hộp hứa mở lại «Cầu Bến Gió», Viết tiếp mở «Mười ba» |
| HD-471 | còn, P-F91 | mở lại vào tab Hành trình viết, kho chỉ đọc: focus ở `body` |
