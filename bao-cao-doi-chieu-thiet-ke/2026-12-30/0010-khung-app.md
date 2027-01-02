# Đối chiếu giao diện · Thanh điều hướng, dải tiêu đề, khung cửa sổ · 30/12/2026 00:10 (UTC+07:00)

- **Main** 0c0e6cdf61ef872535b9cc12ae7067a4f4c579e9
- **Chuẩn dùng** theo bản sao (`1798520565-0dc5`): A1.1 mục 1, 2; A19 mục 1, 4; A29 mục 1; A0 (thanh, dải khung); L3 mục 1, 2; A1.2 #54, #87, #113, #114, #119. Phiên này không mở canvas gốc.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu:
  - Cỡ: 1440 × 900 và 1100 × 900; thêm 840, 820, 800 × 600, 760, 600 × 500 và 1440 × 420.
  - Chủ đề: Sáng và Tối cả màn; Ngà, Đồng cỏ, Giấy ấm và Theo hệ thống (Sáng) đo ở Thư viện; Tương phản cao mô phỏng bằng `forced-colors`.
  - Trang: Thư viện và các tab, Truyện, Quyển, Soạn thảo, Tìm kiếm, Cài đặt, hồ sơ Wiki, Lưu trữ, Cần xử lý, địa chỉ không có trang.
  - Tình huống: đủ, rỗng, lỗi, chỉ đọc, đang mở kho, chưa mở kho, không thấy thư mục kho, kho bị khóa, đóng khi lưu chậm.
  - Nút: thường, rê, nhấn, focus, tắt; cửa sổ mất focus; Phóng to rồi Thu gọn. Bàn phím: Tab, ↓, F6, Enter, Ctrl+,.
- **Cách dựng tình huống** các ca mở kho và lưu chậm dùng móc của bộ lệnh mẫu (`lilikanSample.faults`), không phải lõi thật.
- **Chưa xem** Windows/WebView2: kéo cửa sổ, nhấp đúp, bố cục ghép, Alt+Space, bóng và bo góc, icon thanh tác vụ, tỉ lệ 125, 150%. Thanh ở phải, trên, dưới (app chưa cho đổi). Cửa sổ Sự cố và phần thân màn Chưa mở kho để lượt «su-co».
- **Tóm tắt** Lệch đáng sửa nhất: ở chủ đề Sáng, đi bằng Tab trên thanh điều hướng gần như không thấy đang đứng ở nút nào. 🔴 0 · 🟠 4 · 🟡 4.

## Sai lệch

Đường dẫn HTML ở `docs/thiet-ke/bang/`, bản chữ ở `docs/thiet-ke/van-ban/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-77 · 🟠 · Vòng focus trên thanh điều hướng gần như không thấy ở chủ đề Sáng

- **Thiết kế** A1.1 dòng 8: vòng focus ≥ 3 : 1 ở cả 5 chủ đề.
- **App** Vòng 2 px nằm trong nút (`Navbar.svelte`, `.item:focus-visible`), màu `--color-focus` là màu nhấn của trang (`tokens.css:316`), trong khi nền thanh Sáng cũng xanh đậm. Mục đang ở đã đổi sang màu chữ trắng nên không bị.

  | Chủ đề | Vòng focus | Nền thanh | Tương phản |
  |---|---|---|---|
  | Sáng, Theo hệ thống khi Windows Sáng (mặc định) | `#325F4B` | `#233D32` | **1,61** |
  | Đồng cỏ · Ngà · Giấy ấm | | | 4,83 · 5,07 · 5,29 |
  | Tối | `#ABD2B8` | `#12231C` | 9,85 |

- **Cách thấy lại** `#/library`, chủ đề Sáng, đặt focus vào «Thư viện» rồi bấm Tab.
- **Đề xuất** Trên thanh dùng `--color-rail-active-text` hoặc `--color-rail-text` cho vòng focus của mọi nút, thêm ca đo tương phản. Không phải đổi `--color-focus` chung (P-E13 đã chốt giữ).
- **Phiếu đã dựng** P-B03, P-B40. Chưa thấy phiếu nào nhận.

### HD-78 · 🟠 · Đang viết mà nút «Trở lại vùng viết» mờ, ghi «Chưa mở tài liệu nào»

- **Thiết kế** A1.1 dòng 61–62 và A0 dòng 3428: ở vùng viết, mục này là mục đang ở (`aria-current="page"`, nền `railOn`), nhãn ghi tài liệu đang mở.
- **App** Đang gõ trong «Cầu Bến Gió»: nút mờ 45%, `aria-disabled="true"`, chú giải «Chưa mở tài liệu nào», không mục nào trên thanh được đánh dấu. Bấm vào thì nút giành focus, chữ gõ tiếp không vào bài. `writeHref` chỉ có ở trang Tìm kiếm (`App.svelte:362`), và `navItem` bỏ qua `active` khi không có địa chỉ (`Navbar.svelte`).
- **Cách thấy lại** Mở một Chương từ trang Truyện, gõ vài chữ, rê rồi bấm nút.
- **Đề xuất** Thêm một ca vào P-E81: ở Soạn thảo thì mục này là đang ở. Bảng ca của phiếu (hàng 4) kể Thư viện, Truyện, Quyển, Cài đặt, màn mô-đun, không kể chính Soạn thảo.
- **Phiếu đã dựng** P-B10, P-B27. P-E81 nhận các trang khác.

### HD-79 · 🟠 · Hồ sơ Wiki, Lưu trữ: thanh không báo đang ở đâu

- **Thiết kế** A0: hồ sơ Wiki và Lưu trữ thuộc trang Thư viện (`page: 'lib'`, dòng 3240, 4326), nên «Thư viện» vẫn là mục đang ở. A1.2 #119: hai màn này giữ trang riêng.
- **App** Mở hồ sơ «Bến Gió» từ tab Wiki của Thư viện: không mục nào có `aria-current`, nền đang ở biến mất. `#/p/archive` cũng vậy. `inLibrary` chỉ tính Thư viện, Truyện, Quyển (`App.svelte`).
- **Cách thấy lại** Thư viện › tab Wiki › bấm một hồ sơ.
- **Đề xuất** Tính cả các màn `feature` của Thư viện vào `inLibrary`. Cần xử lý, Tiến độ, Timeline, Hành trình viết hiện cũng vậy nhưng sẽ thành tab theo A1.2 #119, không ghi ở đây. Dải khung các màn này ghi «Lilikan» là đúng chốt 11/12 (PR #128), không ghi là lệch; nếu `inLibrary` đổi thì dải khung đổi theo thành «Thư viện», TL xem có muốn vậy không.
- **Phiếu đã dựng** P-B03, P-B62. Chưa thấy phiếu nào nhận.

### HD-80 · 🟠 · Chưa mở kho: hai nút còn lại trên thanh đều mờ, không nói vì sao

- **Thiết kế** A19 mục 4 (dòng 149): thanh chỉ còn Cài đặt và Trợ giúp. A1.1 dòng 60: vùng bấm tối thiểu 38 px.
- **App** Ở «Chưa mở kho nào» và «Không thấy thư mục kho», cả hai nút mờ 45%, `aria-disabled`. Chú giải chỉ lặp tên nút, bấm hay Ctrl+, đều không có gì. Mỗi nút 22 × 22 px; bất biến của vỏ là 40 × 40 (P-B03, B03-R5). Lúc P-B22 làm thì chưa có trang Cài đặt; nay Cài đặt đã có nhóm Trợ giúp. Ca `vault-gate.spec.js:394` chỉ kiểm tên nút.
- **Cách thấy lại** `vaultOpen` trả `cancelled`, hoặc trả lỗi `vault.not_found`.
- **Đề xuất** Cho mở phần không cần kho (chủ đề, phím tắt, Trợ giúp), hoặc bỏ hai nút tới khi làm được. Tối thiểu: chú giải ghi «Mở kho trước» và nút 40 px. P-E78 làm màn này hiếm gặp hơn, nên không gấp.
- **Phiếu đã dựng** P-B22. Chưa thấy phiếu nào nhận.

### HD-81 · 🟡 · Không đổi được vị trí và cỡ thanh; chưa phiếu nào nhận

- **Thiết kế** A0 dòng 4588–4589, L3 mục 1–2, P10b dòng 29: chọn Trái, Phải, Trên; cỡ Gọn 56, Vừa 72 (mặc định, chỉ biểu tượng), Lớn 84, Rộng 200 px có nhãn.
- **App** Thanh luôn ở trái, có nhãn bên cạnh, rộng 153 px theo phông của máy; dưới 840 px là 56 px. Giữ kiểu có nhãn là chốt của P-B40, không ghi là lệch. Phần thiếu là chỗ đổi: Cài đặt › Giao diện không có dòng nào về thanh điều hướng. `ui.nav_position`, `ui.navbar_size` nay đã có trong danh mục; điều khiển vị trí đã dựng ở P-B77 nhưng bị ẩn (`App.svelte`, `visibleRows`).
- **Cách thấy lại** Mở `#/settings`.
- **Đề xuất** Quyết cùng HD-76, đang chờ chủ dự án. Để sau V0 thì ghi rõ; P10b ghi mốc V1.
- **Phiếu đã dựng** P-B03, P-B40 (TL giao ba vị trí còn lại cho «phiếu tiếp nối», chưa có), P-B77, P-E03.

### HD-82 · 🟡 · Biểu tượng trên thanh 15 px, thiết kế 20–22 px

- **Thiết kế** A0 dòng 33: 20 px. L3 dòng 26: cỡ Vừa 22 px. Logo 28 px.
- **App** Tìm kiếm, Viết, Cài đặt là 15 × 15 px (`1.25em` của chữ 12 px), logo vẫn 28 px, nên logo to gần gấp đôi. Rõ nhất ở cỡ Gọn, khi chỉ còn biểu tượng trong ô 40 px.
- **Cách thấy lại** Thư viện ở 800 px; đo `nav.rail .icon`.
- **Đề xuất** `.icon` 20 px, giữ ô bấm 40 px và cột nhãn thẳng hàng như P-B92 đã chốt.
- **Phiếu đã dựng** P-B03, P-B92.

### HD-83 · 🟡 · Cỡ Gọn: đi bằng Tab không hiện chú giải

- **Thiết kế** L3 dòng 19: chú giải hiện khi rê chuột **và** khi focus bằng phím, ở phía vùng làm việc.
- **App** Chỉ dùng thuộc tính `title`, trình duyệt không hiện nó khi focus bằng phím. Dưới 840 px thanh không có nhãn, nên người dùng bàn phím chỉ thấy biểu tượng. Trình đọc màn hình vẫn đọc đúng tên.
- **Cách thấy lại** Cửa sổ 820 px, Tab qua thanh.
- **Đề xuất** Ở cỡ Gọn, hiện nhãn nổi khi rê và khi focus.
- **Phiếu đã dựng** P-B03.

### HD-84 · 🟡 · Chú giải nút Cài đặt không ghi Ctrl+,

- **Thiết kế** A0 dòng 3425: «Cài đặt (Ctrl+,)».
- **App** Chú giải là «Cài đặt». Ctrl+, chạy đúng.
- **Cách thấy lại** Rê nút Cài đặt.
- **Đề xuất** Ghi như P-F10 hàng 10 làm cho dải tab: phím ở chú giải, tên cho trình đọc màn hình giữ nguyên.
- **Phiếu đã dựng** P-E03.

## Đã khớp

- **Thứ tự và phần tử:** Thư viện (logo) · Tìm kiếm · Trở lại vùng viết · khoảng trống · Cài đặt sát đáy, ở mọi trang trong vỏ; thanh đứng yên khi trang cuộn và khi cửa sổ chỉ cao 420 px.
- **Màu thanh năm chủ đề:** nền, chữ, nền và chữ mục đang ở, nền khi rê, hai chấm logo đúng bảng P-B40, P-B92; dải khung luôn cùng màu thanh; vạch ngăn có ở chủ đề thanh sáng.
- **Dải khung:** cao 36 px; ba nút 46 × 36 px, Đóng chạm góc trên phải; rê, nhấn cả ô; Đóng `#B13A2B`, nhấn `#962F22`; mất focus còn 55%; tên nút đổi Phóng to, Thu gọn; ba nút không vào vòng Tab; tiêu đề cách mép thanh 16 px, chữ 12,5 px.
- **Đóng khi lưu chậm:** hiện «Đang lưu trước khi đóng…» trên dải.
- **Chưa vào vỏ:** logo 16 px trong ô 22 px, tiêu đề «Lilikan», ba nút ở mép phải.
- **Tương phản cao (mô phỏng):** màu hệ thống, viền 1 px trong ô khi rê, không còn đỏ đất.
- **Đã chốt khác thiết kế, không ghi:** tiêu đề chỉ ghi «Thư viện» hoặc «Lilikan», không có menu cửa sổ và bố cục ghép (PR #128); nhãn mục cạnh biểu tượng (P-B40); bấm nút Viết đang mờ không báo gì (P-E81 hàng 5: «câu như nay»).
- **Đã có phiếu, không ghi:** nút Viết mờ ở Thư viện, Truyện, Cài đặt (P-E81); F6 bỏ qua thanh (P-F03, HD-42); Tập trung (P-E87).
- **Nợ hình đã xem:** P-E18: ô 46 × 36 px khi rê và nhấn (đo ở Sáng), Tương phản cao mô phỏng, tiêu đề «Cài đặt · Giao diện»: khớp. P-B92: logo ở thanh rộng và 760 px, năm chủ đề, dải ngoài vỏ, Tương phản cao mô phỏng: khớp. Còn chưa xem: bốn vị trí thanh, cửa sổ Sự cố, màn mở lại, mọi phần cần Windows.

## Cần xem trên Windows

- **Cỡ cửa sổ lúc mở.** Không đánh số vì chưa thấy trên cửa sổ thật. `src-tauri/tauri.conf.json` không đặt cỡ, không đặt cỡ nhỏ nhất, và không thấy chỗ nào nhớ cỡ cũ. Mặc định của `tauri-utils` 2.9.3 (`default_width`, `default_height`) là 800 × 600. Nếu đúng vậy thì mỗi lần mở app cửa sổ chỉ 800 × 600, thanh điều hướng vào cỡ Gọn, và bố cục nhiều khung ở Soạn thảo không đủ chỗ. A1.2 #54 đặt vỏ cao tối thiểu 620 px. Người kiểm mở app trên Windows hai lần, đổi cỡ ở lần đầu, là biết.

## Mục cũ của màn này

Không có. Đây là lần soát đầu. HD-42 (F6 bỏ qua thanh điều hướng) đã ghi ở lượt Soạn thảo, vẫn còn, P-F03 nhận.
