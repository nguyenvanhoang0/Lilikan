# Đối chiếu giao diện · Soạn thảo: tab và khung (lượt ba) · 01/01/2027 14:12 (UTC+07:00)

- **Main** 35bc264f29b36363d8cfdbc40786519b2434557d
- **Chuẩn dùng** theo bản sao: L3, A0 (dải tab, khung, hộp đóng tab), A24 mục 3, A1.2 #98, #116, #119. L2 là bảng cũ, thua A0. Canvas gốc chỉ xem được số phiên bản (`1798709977-b9b2`, khác bản sao `1798614438-7b78`), không đọc được nội dung ở phiên chạy tự động.
- **Vì sao soát lại** từ lượt 31/12 07:11, màn có thêm: nhớ tab và khung khi mở lại app (P-E68), đầu trang gộp vào hàng tab (P-F63), tờ giấy (P-F01), Tập trung (P-E87), đầu khung bản cũ (P-F69).
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - Cỡ và chủ đề: 1440 × 900 Sáng và 1100 × 900 Tối; thêm 1100 Sáng, 840, 760 và 1600 px Tối. Tương phản cao giả lập ở 1440 và 1100 px.
  - Tình huống: một tới ba Chương, 12 và 13 tab, hai Truyện, tên Chương 76 ký tự, ô trống, đóng khung Chính, kho chỉ đọc.
  - Đã mở: menu ＋, Bố cục, ⋯ của hàng tab ở Chương và ở tab màn, danh sách tab thừa, Mở nhanh, hộp «Đóng tab…», «Không đủ chỗ…», tab Hành trình viết, khung bản cũ, Cài đặt › Soạn thảo.
  - Mở lại app: ba tab hai khung, 12 tab, tab trống, tab màn, bản cũ, kho chỉ đọc, Liền khung, tỷ lệ khung đã kéo, tab đã đổi tên, tài liệu không còn.
  - Tập trung: với ba khung, và khi khung phụ đang sửa.
  - Bàn phím: F6, Tab, Ctrl+T, Ctrl+W, Ctrl+1, Ctrl+P, Ctrl+Enter, Ctrl+Shift+E, F11, mũi tên ở khe và tab con, Enter và Esc.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; Telex, VNI; thu phóng 125–200 %; Ngà, Đồng cỏ, Giấy ấm; khung bên đang tải và lỗi mở (khớp ở lượt 31/12, lượt này không thử lại); So sánh; tab Thuật ngữ; hồ sơ Wiki ở khung bên; hộp «Chuyển khung Chính…».
- **Tóm tắt** Lệch đáng sửa nhất: hộp đóng tab hứa «Viết tiếp vẫn mở lại đúng bản và vị trí này», nhưng Viết tiếp có thể mở Chương khác. 🔴 0 · 🟠 1 · 🟡 1. Tám mục cũ đều còn, đã có phiếu nhận.

## Sai lệch

Số dòng HTML là của `docs/thiet-ke/bang/A0-Trang-tong.dc.html`; L3 là bản chữ. Cả hai mục đều thấy ở hai cỡ cửa sổ, mỗi cỡ một lần mở app riêng.

### HD-470 · 🟠 · Hộp đóng tab hứa Viết tiếp mở lại bài này, nhưng Viết tiếp mở Chương khác

- **Thiết kế** L3 §5 (dòng 70): đóng khung Chính thì «Viết tiếp mở lại đúng bản và vị trí đã lưu»; L3 §4 (dòng 58): khung Chính là đích của Viết tiếp. Hộp ở A0 cũng ghi câu này (HTML dòng 4288).
- **App** Câu trong hộp luôn như nhau (`studio_tabs.close_tab.after`, `StudioTabs.svelte:685`), còn Viết tiếp đi theo lần sửa đã lưu gần nhất. Viết ở «Mười ba», mở «Cầu Bến Gió» đọc lại mà không gõ, rồi đóng tab:

| Bước | Màn hiện |
|---|---|
| Hộp hỏi | Tab «Cầu Bến Gió»… «Viết tiếp vẫn mở lại đúng bản và vị trí này.» |
| Ô trống sau khi đóng | nút «Viết tiếp · Mười ba» |
| Bấm nút đó | mở «Mười ba» |

  Chữ không mất. Tác giả tin câu trong hộp thì phải tự tìm lại Chương vừa đóng.
- **Cách thấy lại** Viết ở Chương 2, mở Chương 1, bấm vào bài, Ctrl+W, «Lưu và đóng tab».
- **Đề xuất** Chỉ giữ câu hứa khi điểm Viết tiếp đang ở đúng bài này. Khác bài thì ghi tên: «Viết tiếp sẽ mở “Mười ba”, bài sửa gần nhất.» Nên sửa cả câu ở A0. Có thể vào P-F91 Phần 3 ca 6, ca này đang sửa đúng hộp đó cho kho chỉ đọc.
- **Phiếu đã dựng** P-B63, P-F10.

### HD-471 · 🟡 · Mở lại app vào tab không sửa được thì con trỏ không ở đâu cả

- **Thiết kế** L3 §6 (dòng 79): mở lại thì «khôi phục đúng». L3 §8 (dòng 106): viền focus luôn hiện. Bản sao không nói riêng con trỏ đứng ở đâu lúc mở lại.
- **App** Bốn lối dưới đây để focus ở `body`. Bấm Tab thì tới «Thư viện» trên thanh điều hướng, phải đi hết thanh mới tới bài:

| Lối vào | Focus | Khi làm việc đó lúc app đang chạy |
|---|---|---|
| Mở lại app, tab đang mở là tab trống | `body` | Ctrl+T: nút đầu của ô trống |
| Mở lại app, tab đang mở là Hành trình viết | `body` | mở từ ＋: vùng nội dung của màn |
| Mở lại app, kho chỉ đọc | `body` | Ctrl+1: vùng nội dung của khung |
| Kho chỉ đọc, mở một Chương từ ngoài Soạn thảo | `body` | như trên |

  Kho thường mở lại vào Chương thì con trỏ ở vùng viết, đúng. Nguyên nhân (đọc mã): Soạn thảo tự lo focus (`App.svelte:2062`), nhưng lúc mở chỉ trình soạn **sửa được** mới nhận (`DocPane.svelte:736, 762`); `focusContent` của `StudioTabs.svelte:257` không chạy ở các lối này. F6 và PageDown vẫn dùng được.
- **Cách thấy lại** Ctrl+T, đóng app, mở lại, bấm Tab. Hoặc `?vault=read-only` rồi mở một Chương.
- **Đề xuất** Dựng xong Soạn thảo mà focus còn ở `body` thì gọi `focusContent`. Nên vào P-F94 hàng 2 (khung khi mở lại app) hoặc P-F91 Phần 3.
- **Phiếu đã dựng** P-E68, P-B95.

## Đã khớp

- **Mở lại app:** đủ tab, khung, vai trò, quyền sửa; đúng tab đang mở, kể cả tab thứ 12; tỷ lệ khung 851 : 364 px, Liền khung và tên tab tự đặt còn nguyên.
- **Tài liệu không còn:** chỉ khung đó bị bỏ, câu «Không mở lại 2 khung vì tài liệu đã vào Lưu trữ hoặc đã xóa.» hiện ở đáy rồi tự tắt, con trỏ vẫn ở bài.
- **Hàng tab:** vùng tab bắt đầu ở y 36, cao 44 px; «←», ＋, Bố cục, ⋯ còn đủ ở 760 px với tên 76 ký tự, không cuộn ngang ở 1100 px. ⋯ có hai nhóm, nêu tên tài liệu; ở tab màn chỉ còn nhóm Tab.
- **Bố cục:** Hai cột 720 : 480 px, khe 16 px chỉ ở giữa; Một lớn, hai chồng 360 : 361 px. Thu còn 1100, 840 px thì thành tab con, mũi tên chuyển được.
- **Vai trò:** «Sửa ở đây», «Đưa vào khung Chính» đưa con trỏ vào bài; ⇆ giữ vai trò và focus. Đóng khung Chính thì còn lại các khung Phụ chỉ đọc, ô trống có «Viết tiếp», bấm vào thì khung đang mở sẵn bài đó thành Chính, không mở trùng.
- **Tập trung:** còn đúng khung đang sửa, kể cả khung Phụ; Esc thì đủ khung, đúng tỷ lệ. Ctrl+T thoát Tập trung như P-E87 ghi.
- **Khung bản cũ:** đầu khung một hàng 42 px, đứng riêng một tab thì không ghi vai trò.
- **Đang sửa ở tab 2,** sang Thư viện rồi «Trở lại vùng viết»: về đúng tab 2, đúng bài.
- **F6** ở hai cột và ở một khung có tab con: thanh điều hướng, tab, thanh định dạng, từng khung đang thấy, cột công cụ, thanh trạng thái.

**Nợ hình nay đã xem** (Chromium, chưa thay cho lượt duyệt trên Windows):

- P-E68: dòng «Khôi phục tab khi mở lại» khớp chữ với A0 (HTML dòng 4606), câu báo khớp; mới xem Sáng và Tối. Lệch HD-471.
- P-F63: hàng tab có «←» và ⋯, dải báo chỉ đọc dưới thanh định dạng, dải khung ghi đường dẫn khớp ở Sáng 1440, Tối 1100; thêm 840 và 760 px. Chưa xem 125, 150 %.
- P-F01: tờ giấy khi có tab con khớp; nhiều khung thì mỗi khung là một tờ.
- P-E87: Tập trung khi có hai và ba khung khớp (lượt 13:13 chưa xem).

**Thấy nhưng không ghi thành mục:**

- Mở lại app thì khung bản cũ ghi «Tài liệu» thay vì «Phụ»: P-F94 hàng 2.
- Đầu khung Phụ thành hai hàng khi khung rộng 480 px: P-F91 ca 1, 1b.
- Cột bên phải còn thẻ lồng trong khung bản cũ: HD-412.
- Hộp mở với focus ở nút ×; hộp mất dấu × ở Tương phản cao: HD-230, HD-291.
- Tên dài ở tab con cắt cuối, còn tab cắt giữa. «Chương N» đứng đầu và chú giải đủ tên nên vẫn phân biệt được.

## Mục cũ của màn này

P-F83 đã gộp vào P-F91 (Phần 3), nên sổ đổi theo.

| Mã | Nay | Thấy gì ở lượt này |
|---|---|---|
| HD-316 | còn, P-F91 | tab Hành trình viết vẫn có cột công cụ |
| HD-317 | còn, P-F91 | nhãn và chú giải chỉ là «Cầu Bến Gió · Ctrl+2» |
| HD-318 | còn, P-F91 | «Tab mới 10, 11, 3, 4…»; nút ghi «Chưa chọn» |
| HD-319 | còn, P-F91 | tiêu đề in hoa nay xuống hai dòng, menu rộng 328 px; chưa đo lại chỗ lệch ở lần mở đầu |
| HD-320 | còn, P-F91 | focus ở «Chọn Chương…» |
| HD-321 | còn, P-F91 | hai khung: vẫn ghi «✎ Quyền sửa»; hộp vẫn ghi «Lưu và đóng tab» |
| HD-322 | còn, P-F42 | ba tab con cùng gạch chân, mất chấm |
| HD-51 | còn, P-F19 | ＋ chỉ có «Tab soạn thảo mới», «Hành trình viết» |
