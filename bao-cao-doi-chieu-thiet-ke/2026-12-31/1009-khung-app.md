# Đối chiếu giao diện · Thanh điều hướng, dải tiêu đề, khung cửa sổ · 31/12/2026 10:09 (UTC+07:00)

- **Main** ef195736c72a858152d88a6bfd29d16c2bcff0d9
- **Chuẩn dùng** theo bản sao (`1798614438-7b78`): A1.1 mục 2; A19 mục 1, 4; A29 mục 1; A0 (thanh, dải khung); L3 mục 1, 2, 10. Canvas gốc nay là `1798684671-ae2a`, mới hơn bản sao; phiên này không đọc được nội dung canvas.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu. Lượt hai của màn này.
  - Cỡ: 1440 × 900 và 1100 × 900; thêm 839, 820, 700, 600, 480 px và cao 420 px.
  - Chủ đề: Sáng, Tối, Giấy ấm, Ngà, Đồng cỏ; Tương phản cao mô phỏng bằng `forced-colors`, nền sáng và nền tối.
  - Trang: Thư viện, Truyện, Soạn thảo, Tìm kiếm, Cài đặt, Wiki, Lưu trữ, danh sách Timeline, Hành trình viết, Bộ công cụ, Xuất Markdown, địa chỉ không có trang.
  - Tình huống: đủ, rỗng, lỗi, chỉ đọc, đang mở kho, chưa mở kho, kho bị giữ, không thấy thư mục kho, đóng khi lưu chậm, cửa sổ mất focus.
  - Nút: thường, rê, nhấn, focus, tắt; Phóng to rồi Thu gọn. Bàn phím: Tab, Shift+Tab, F6, Shift+F6, Enter, Ctrl+,. Gõ tiếp sau khi bấm «Trở lại vùng viết».
- **Cách dựng tình huống** các ca mở kho và lưu chậm dùng móc của bộ lệnh mẫu (`lilikanSample.faults`), không phải lõi thật.
- **Chưa xem** Windows/WebView2: kéo cửa sổ, nhấp đúp, bố cục ghép, Alt+Space, bóng, bo góc, nhớ cỡ cửa sổ (P-F23), tỉ lệ 125, 150%. Thanh ở phải, trên, dưới (app chưa cho đổi). Màn này không có menu hay hộp riêng; hộp của màn Chưa mở kho để lượt «su-co».
- **Tóm tắt** Lệch đáng sửa nhất: F6 chỉ chạy ở Soạn thảo; ở mọi trang khác bấm F6 không có gì xảy ra. 🔴 0 · 🟠 2 · 🟡 3.

## Sai lệch

Bản chữ ở `docs/thiet-ke/van-ban/`, HTML ở `docs/thiet-ke/bang/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-334 · 🟠 · F6 không chạy ngoài Soạn thảo

- **Thiết kế** A1.1 dòng 63: F6 đi qua navbar → nội dung → thanh trạng thái. L3 dòng 94: vùng đầu tiên là điều hướng. Navbar có ở mọi trang.
- **App** Ở Thư viện, Truyện, Tìm kiếm, Cài đặt, Lưu trữ: F6 và Shift+F6 không dời focus. Chỉ `StudioTabs.svelte:513` nhận phím này (màn đối chiếu bản dịch tự nhận riêng). Đang ở thẻ Truyện thứ 21 của Thư viện thì phải Shift+Tab 24 lần mới tới thanh.
- **Cách thấy lại** `#/library`, focus vào một thẻ, bấm F6.
- **Đề xuất** Vỏ nhận F6 ở các trang ngoài Soạn thảo: thanh điều hướng (mục đang ở) ↔ nội dung (chỗ vừa đứng). Nên vào P-F33: hàng 3 của phiếu sẽ đưa F6 («Đi qua các vùng») vào danh sách Phím tắt, lúc đó tác giả sẽ bấm nó ở mọi trang.
- **Phiếu đã dựng** P-B03, P-F03 (chỉ Soạn thảo, HD-42). Chưa thấy phiếu nào nhận các trang khác.

### HD-335 · 🟠 · Cửa sổ hẹp, tên Chương dài: cả app cuộn ngang được, nút Đóng trôi khỏi mép

- **Thiết kế** L3 dòng 19: chú giải hiện ở phía vùng làm việc. A1.2 #54: thanh đứng yên, không có lớp cuộn bên ngoài. A19 mục 1: nút Đóng chạm góc trên phải.
- **App** Dưới 840 px, nhãn nổi của «Trở lại vùng viết» ghi trọn tên Chương trên một dòng (`Navbar.svelte:332`, `white-space: nowrap`), không giới hạn bề rộng. Lúc không rê, nhãn chỉ ẩn bằng `visibility: hidden` (dòng 324) nên vẫn chiếm chỗ và đẩy trang rộng ra.

  | Tên Chương | Cửa sổ | Bề rộng trang | Cuộn ngang được |
  |---|---|---|---|
  | 154 ký tự | 820 px | 1.144 px | 332 px; nút Đóng còn ở x 480 |
  | 101 ký tự | 820 px | 836 px | 24 px |
  | 62 ký tự | 600 px | 611 px | 19 px |
  | 62 ký tự | 700 px trở lên | bằng cửa sổ | không |

  Bị ở mọi trang, không riêng Soạn thảo, vì thanh luôn nhớ Chương đang viết (đã thấy ở Cài đặt). Có thêm hai thanh cuộn quanh cửa sổ, và rê chuột thì nhãn bị cắt ở mép phải.
- **Khi nào gặp** Cửa sổ nhỏ nhất là 800 × 620 (P-F23), nên trên màn hình thường chỉ gặp ở 800 đến 839 px với tên từ khoảng 95 ký tự. Màn hình nhỏ hoặc tỉ lệ lớn thì cửa sổ còn hẹp hơn 800 px và gặp ở tên ngắn hơn.
- **Cách thấy lại** Mở một Chương, đổi tên thành câu dài, thu cửa sổ còn 820 px, lăn ngang.
- **Đề xuất** Giới hạn bề rộng nhãn theo cửa sổ và cắt bằng «…»; lúc ẩn dùng `display: none`. Thêm ca đo `scrollWidth` với tên dài.
- **Phiếu đã dựng** P-F22 (nhãn nổi), P-E81 (đưa tên Chương vào). Ca của P-F22 chỉ thử các nhãn ngắn.

### HD-336 · 🟡 · Vào Soạn thảo thì thanh rộng thêm 2 px, cả trang nhích sang phải

- **Thiết kế** A0 dòng 25: bề rộng thanh cố định theo cỡ (`--navW`), không đổi theo mục đang ở.
- **App** Thanh rộng theo chữ dài nhất, «Trở lại vùng viết». Mục đang ở có chữ đậm 600 (`Navbar.svelte:285`), nên thanh là 158,1 px ở mọi trang nhưng 160,0 px ở Soạn thảo; trang và tiêu đề dải khung nhích theo. Đo ở Sáng, Đồng cỏ, Tối; 1440 và 1100 px. Trước P-E81 mục này chưa bao giờ là mục đang ở nên chưa lộ.
- **Cách thấy lại** Trang Truyện › bấm một Chương, nhìn mép phải của thanh.
- **Đề xuất** Giữ sẵn chỗ cho chữ đậm, hoặc đặt bề rộng cố định cho thanh có nhãn.
- **Phiếu đã dựng** P-B40, P-F22, P-E81.

### HD-337 · 🟡 · Cỡ Gọn: trình đọc màn hình không biết «Trở lại vùng viết» dẫn về Chương nào

- **Thiết kế** A1.1 dòng 62: nhãn ghi tài liệu đang mở. A0 dòng 3423: tên của nút là «Trở lại vùng viết · Chương 12».
- **App** Tên luôn là «Trở lại vùng viết». Khi thanh có nhãn, tên Chương còn đọc được nhờ `title`. Dưới 840 px thì `title` bị bỏ (`Navbar.svelte:102`) và nhãn nổi là `aria-hidden` (dòng 81), nên phần mô tả trống. Đo bằng cây trợ năng của Chromium: 1100 px có «Trở lại vùng viết · Chương 1 · Cầu Bến Gió», 820 px trống.
- **Cách thấy lại** Viết ở một Chương, về Thư viện, thu cửa sổ còn 820 px, đọc cây trợ năng.
- **Đề xuất** Đưa câu của chú giải vào `aria-description` khi thanh chỉ còn biểu tượng, như mục chưa dùng được đang làm.
- **Phiếu đã dựng** P-F22, P-E81.

### HD-338 · 🟡 · Tương phản cao: rê chuột lên thanh điều hướng không thấy gì đổi

- **Thiết kế** A1.1 dòng 61: trạng thái Rê chuột có nền riêng. A19 dòng 53, cho ba nút khung: Tương phản cao thì viền 1 px quanh ô khi trỏ.
- **App** `--color-rail-hover` là `transparent` khi `forced-colors` (`tokens.css:425`) và không có viền thay. Nền, chữ, viền của «Tìm kiếm» lúc rê và lúc thường giống hệt nhau, ở cả nền sáng lẫn nền tối. Ba nút khung ngay cạnh thì có viền.
- **Cách thấy lại** Bật mô phỏng `forced-colors`, rê «Tìm kiếm».
- **Đề xuất** Viền `Highlight` 1 px trong ô như ba nút khung. Nên vào P-F42 cùng các hàng Tương phản cao.
- **Phiếu đã dựng** P-B40, P-F22.

## Đã khớp

- **Thứ tự và phần tử:** Thư viện (logo) · Tìm kiếm · Trở lại vùng viết · khoảng trống · Cài đặt sát đáy, kể cả khi cửa sổ cao 420 px.
- **Mục đang ở:** đúng ở mọi trang đã mở; màn mô-đun tính vào Thư viện, Xuất Markdown tính vào Cài đặt.
- **Trở lại vùng viết:** ở Soạn thảo là mục đang ở, bấm chuột rồi gõ tiếp thì chữ vào đúng chỗ; ở Cài đặt, Tìm kiếm, Thư viện nút đều bật; bấm từ Thư viện thì về đúng Chương, con trỏ ở vùng viết; chú giải ghi tên Chương.
- **Vòng focus** (tính từ màu đo được): Sáng 7,5 : 1 · Giấy ấm 4,7 · Ngà 4,6 · Đồng cỏ 4,9 · Tối 10,2.
- **Dải khung:** cao 36 px; ba nút 46 × 36 px, Đóng chạm góc phải; Đóng khi rê `#B13A2B`, khi nhấn `#962F22`; mất focus còn 55%; tiêu đề cách mép thanh 16 px, 12,5 px; Phóng to đổi tên thành Thu gọn.
- **Đóng khi lưu chậm:** hiện «Đang lưu trước khi đóng…».
- **Chưa vào vỏ:** đang mở kho, kho bị giữ, không thấy thư mục đều có dải khung đủ ba nút; hai mục còn lại ghi lý do «Mở kho trước».
- **Nợ hình đã xem** (Chromium, chưa thay lượt duyệt trên Windows):
  - P-F22: logo 20 px cạnh biểu tượng 20 px, thẳng cột; nhãn nổi màu Toast, cách thanh 4 px ở cỡ Gọn và 6 px lúc chưa mở kho; ô 40 px không mờ nền: khớp phiếu. Lệch: HD-335, HD-338. Chưa xem Tương phản cao thật của Windows.
  - P-E81: mục đang ở ở Sáng, Tối, Đồng cỏ, Giấy ấm và chú giải có tên Chương: khớp, trừ HD-336, HD-337. Chưa xem lối «← Về Chương N đang viết».

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** nhãn cạnh biểu tượng (P-B40); logo 20 px thay 28 px (P-F22, TL chốt 30/12); thanh lúc chưa mở kho 52 px và hai mục chưa bấm được (P-F22); nút Viết mờ bấm không báo gì (P-E81 hàng 5); tiêu đề màn mô-đun chỉ là «Lilikan» (P-F33 hàng 11).

**Để TL cân nhắc, không đánh số:** tiêu đề cửa sổ ở Soạn thảo vẫn là «Lilikan», ở Truyện và Quyển vẫn là «Thư viện», trong khi A19 dòng 24 muốn «Truyện · Quyển · Chương». Lúc P-B23 làm thì vỏ chưa có tên nào để ghi. Nay vỏ đã đọc tên Chương cho «Trở lại vùng viết» (`App.svelte`, `writeName`), và P-F33 hàng 11 chỉ kể màn mô-đun.

## Mục cũ của màn này

- **Đã sửa:** HD-77, HD-79, HD-80, HD-82, HD-83, HD-84 (P-F22); HD-78 (P-E81). Thấy trên app chạy thật ở lượt này; HD-79 xem ở danh sách Wiki và Lưu trữ, chưa mở lại từng hồ sơ. HD-80 sửa theo hướng tối thiểu: có lý do, ô 40 px, vẫn chưa mở được Cài đặt khi chưa có kho.
- **Còn, chờ chủ dự án:** HD-81. Cài đặt › Giao diện vẫn không có dòng nào về vị trí và cỡ thanh.
- **Câu về cỡ cửa sổ lúc mở** ở báo cáo trước: P-F23 đã làm (1.280 × 800, nhỏ nhất 800 × 620, nhớ cỡ cũ). Chưa thấy trên Windows.
