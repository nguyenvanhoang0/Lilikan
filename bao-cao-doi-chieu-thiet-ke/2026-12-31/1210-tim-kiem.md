# Đối chiếu giao diện · Màn Tìm kiếm · 31/12/2026 12:10 (UTC+07:00)

- **Main** 44fa5c76fbd2298a85e828c42677eb14d114bdd7
- **Chuẩn dùng** theo bản sao B5 (`1798520565-0dc5`), kèm A1.1 §2 và mục 16/12 của `docs/thiet-ke/README.md`. Canvas gốc nay là `1798684671-ae2a`; phiên này không đọc được nội dung canvas. M06 là bảng cũ, không dùng.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium. Lượt hai của màn này.
  - 1440 × 900 và 1100 × 900, Sáng và Tối; Ngà, Giấy ấm, Đồng cỏ ở 1440, mức Nâng cao; Tương phản cao mô phỏng bằng `forced-colors`.
  - Cơ bản và Nâng cao; kết quả theo Đoạn, Chương, Quyển; 361 đoạn trong 96 Chương; chạm trần đếm; tìm có dấu, không dấu, tên và bí danh; câu tìm 41 đến 124 ký tự.
  - Chưa gõ, đang tìm lần đầu, không có kết quả, tìm lỗi, đang dựng chỉ mục lần đầu, chưa có chỉ mục; kho chỉ đọc (`?vault=read-only`).
  - Menu «Trong», «Thêm điều kiện», bảng Loại bản thảo và Nguồn (cả khi bỏ chọn hết); bốn tình huống đích khác thường, mỗi tình huống hai nút mở.
  - Bàn phím: Tab, mũi tên, Enter, Esc, Ctrl+Shift+F, chỗ con trỏ về.
- **Cách dựng tình huống** đều là bộ mẫu (`search_size`, `search_index`, `search_target`, móc `lilikanSample`). Trần đếm hạ từ 1.000 xuống 300 trong trình duyệt để thấy câu «hơn … đoạn». Không phải lõi thật.
- **Chưa xem** Windows/WebView2; lõi thật với kho lớn; Tìm kiếm nằm trong tab Soạn thảo (P-F19 chưa làm); bảng Nhãn hồ sơ và trạng thái đang cập nhật, đang dựng lại không mở lại bằng tay ở lượt này.
- **Tóm tắt** Lệch đáng sửa nhất: ← → ↑ ↓ ngừng chạy ngay khi con trỏ rời dòng kết quả, kể cả khi vừa bấm một đoạn trích. 🔴 0 · 🟠 2 · 🟡 5. Mười mục cũ đều đã sửa.

## Sai lệch

«HTML» là `docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html`, «B5» là bản chữ. Tệp app nằm ở `app/src/lib/features/search/` nếu không ghi khác. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-343 · 🟠 · ← → ↑ ↓ chỉ chạy khi con trỏ ở dòng kết quả

- **Thiết kế** B5 dòng 81: «‹ Đoạn k / N › đi qua các đoạn khớp trong Chương (← →); ↑ ↓ sang kết quả khác». HTML dòng 545 và 552 ghi phím ngay ở chú giải nút: «Đoạn trước · ←», «Kết quả sau · ↓». Bảng không vẽ phần xử lý phím, nên không nói rõ con trỏ phải ở đâu.
- **App** `SearchPage.svelte:736` bỏ qua phím nếu con trỏ không ở dòng `[data-search-result]`:
  - Bấm đoạn trích «Đoạn 2» dưới Cầu Bến Gió rồi →: vẫn «Đoạn 2 / 14». ↓: vẫn Cầu Bến Gió. Tab tới đoạn trích cũng vậy, cả bốn phím.
  - Bấm «Đoạn khớp sau» rồi →: vẫn «Đoạn 3 / 14». Con trỏ ở «Kết quả sau» rồi ↓: không đổi.
  - Con trỏ ở dòng kết quả thì cả hai chiều đều chạy.
  - Chú giải của bốn nút chỉ có tên, không ghi phím.
- **Tác giả gặp** đọc lần lượt các chỗ khớp: bấm một đoạn trích rồi định đi tiếp bằng phím thì phím không có tác dụng, và không chỗ nào nói phải quay lại dòng Chương.
- **Đề xuất** Bốn phím chạy khi con trỏ ở danh sách (dòng, đoạn trích) hoặc trong Xem nhanh, trừ ô nhập, nút đoạn và dải mật độ. Con trỏ ở đoạn trích thì → đưa nó sang đoạn trích kế. Thêm phím vào chú giải bốn nút.
- **Phiếu đã dựng** P-B27, P-F32. Chưa thấy phiếu nào nhận.

### HD-344 · 🟠 · «← Trở lại vùng viết» ở đầu trang vẫn sáng khi chưa viết gì, và đưa về trang khác

- **Thiết kế** HTML dòng 502: nút ghi tên nơi sẽ về, «Trở lại vùng viết · Chương 12», chú giải «Esc · truy vấn vẫn được giữ». A1.1 dòng 62: «Nhãn ghi tài liệu đang mở; tắt khi chưa mở gì, bấm thì báo cách mở».
- **App** `SearchPage.svelte:797` và `App.svelte:2150`:
  - Vừa mở app, chưa mở tài liệu nào: mục cùng tên ở thanh điều hướng mờ, chú giải «Chưa mở tài liệu nào»; nút ở đầu trang vẫn sáng. Bấm thì về Thư viện nếu đến từ Thư viện, về Cài đặt nếu đến từ Cài đặt. Nút cùng tên trong khung «Đang dựng chỉ mục lần đầu» cũng về Thư viện.
  - Đã có nơi đang viết: nút về đúng chỗ (P-E81), nhưng không ghi tên và không có chú giải; thanh điều hướng thì có, «Trở lại vùng viết · Bản thảo chưa đặt tên».
- **Cách thấy lại** Mở app, sang Tìm kiếm, bấm nút ở góc phải trên.
- **Đề xuất** Có nơi đang viết: ghi tên như B5, cắt bằng «…» khi dài. Chưa có: ghi đúng nơi sẽ về, ví dụ «← Thư viện»; Esc giữ như nay. Hai nút trong trang dùng chung một câu.
- **Phiếu đã dựng** P-B27; P-E81 ca 1 lo nơi về, ca 5 chỉ thấy áp cho thanh điều hướng. HD-337 (P-F86) là mục ở thanh. Chưa thấy phiếu nào nhận nút này.

### HD-345 · 🟡 · Không có kết quả với câu dài: nút và câu báo tràn khỏi khung, bị cắt ở mép

- **Thiết kế** HTML dòng 431–433, 532: chữ xuống dòng trong khung nét đứt, nút nằm trong khung.
- **App** `.no-hits` (`SearchPage.svelte:1723`) là lưới một cột giãn theo nút «Tìm không dấu «…»», mà nút không xuống dòng. P-F32 đưa cả câu tìm vào nút nên chỗ này mới lộ ra.

  | Cửa sổ | Câu tìm | Mép khung | Mép nút |
  |---|---|---|---|
  | 1100 | 41 ký tự | 625 px | 652 px |
  | 1100 | 66 ký tự | 625 px | 833 px |
  | 1440 | 66 ký tự | 801 px | 833 px |
  | 1440 | 100 ký tự | 801 px | 1.087 px |

  - Vùng danh sách cắt ở 637 px (1100) và 813 px (1440), nên mất cả đuôi nút lẫn chữ cuối dòng đầu của câu báo; phải cuộn ngang mới đọc hết.
  - Đường «Tìm không dấu «…»» ở hàng trên thì xuống dòng được, nhưng đẩy ô chỉ mục xuống hàng riêng.
- **Cách thấy lại** Dán «Đêm ấy ông Sáu ngồi một mình trên mui ghe, nghe nước vỗ mạn thuyền».
- **Đề xuất** Cột `minmax(0, 1fr)`; ở nút và ở đường trên, câu tìm dài thì cắt bằng «…», đủ câu ở chú giải.
- **Phiếu đã dựng** P-F32.

### HD-346 · 🟡 · Hai chỗ chữ dễ hiểu sai

- **Băng điều kiện ở Cơ bản:** app chỉ ghi «Đang có 1 điều kiện Nâng cao» (`vi.json:690`). HTML dòng 886 có thêm «Điều kiện vẫn giữ nhưng chỉ áp khi ở mức Nâng cao.». Thử bỏ Bản thảo khỏi Nguồn rồi về Cơ bản: vẫn đủ 53 đoạn Bản thảo ngay dưới băng, dễ tưởng bộ lọc hỏng. B5 bản chữ dòng 67 chỉ trích phần đầu, nên thiếu từ lúc chép.
- **Chưa gõ gì:** nhãn vẫn ghi «Khớp không dấu · vì truy vấn không dấu». HTML dòng 882 cũng chỉ ẩn đường đổi, không ẩn nhãn: **nên sửa cả thiết kế**, ô trống thì ẩn nhãn. Câu «Gõ tên một hồ sơ Wiki thì hồ sơ hiện ở đầu kết quả» của B5 (dòng 116) chưa có; hợp lý khi app thật chưa tìm hồ sơ, nên ghi vào P-K19.
- **Phiếu đã dựng** P-B27, P-E13.

### HD-347 · 🟡 · Dải mật độ: không có lời chỉ cách dùng, rê chuột không hiện tên ngay

- **Thiết kế** README 16/12: «rê hiện tên Chương». HTML dòng 765: rê thì dòng chữ của dải đổi ngay thành tên và số đoạn của Chương đó; chưa chọn Chương nào thì ghi «Bấm vào cột để mở Chương · ←/→ đi qua các Chương có khớp».
- **App** Tên Chương khi rê chỉ nằm ở `title` của từng vạch, nên phải giữ chuột yên trên vạch rộng 5 px (85 vạch, cửa sổ 1100) mới có. Dòng dưới dải không đổi. Đang xem hồ sơ Wiki hoặc một Quyển thì dòng đó để trống (`SearchPage.svelte:1188`). Dải không còn là hàng nút nên nhìn không biết là bấm được.
- **Đề xuất** Dùng chính dòng «Đang xem» cho cả ba việc: rê thì hiện tên và số đoạn của vạch gần nhất, đang xem Chương thì như nay, còn lại thì hiện lời chỉ dẫn.
- **Phiếu đã dựng** P-E13 (chốt «Đang xem» là tên Chương), P-F32.

### HD-348 · 🟡 · Tương phản cao: khó thấy dòng nào đang chọn

- **Thiết kế** HTML dòng 408: dòng đang chọn có nền và viền riêng. B5 không vẽ Tương phản cao.
- **App** `SearchResults.svelte:408, 423`: viền trong suốt của mọi dòng hiện thành viền 1 px, nền của dòng đang chọn thì mất. Dòng đang chọn chỉ khác màu viền 1 px. Chấm chỉ mục cũng rỗng như nhau dù «đã cập nhật» hay «chưa có»; chữ bên cạnh vẫn đúng.
- **Đề xuất** Dòng đang chọn có `outline` 2 px màu `Highlight`; dòng thường bỏ viền; chấm đầy dùng `CanvasText`. Nên vào P-F42, cạnh hàng 2e, 2f.
- **Phiếu đã dựng** P-B27, P-E13.

### HD-349 · 🟡 · Tìm lỗi: nút «Thử lại» dính vào khối lỗi

- **Thiết kế** B5 không vẽ trạng thái này. Các khung khác của B5 cách nút 10 px (HTML dòng 433).
- **App** `SearchPage.svelte:1005`: khối lỗi kết thúc ở 327 px, nút bắt đầu ở 327 px, cách 0 px. Cùng loại với HD-91 đã sửa ở màn Chưa mở kho.
- **Đề xuất** Cách `--space-3`, như khung không có kết quả.
- **Phiếu đã dựng** P-B27.

## Đã khớp

- **Khung và số đo:** ô tìm 46 px, bo 12 px; nhãn khớp 28 px; đầu Xem nhanh 44 px; dải trạng thái 30 px; phân trang một hàng 41 px ở 1100.
- **Đọc một phần:** «Đang hiện 100 trên 361 đoạn…», không còn số tính từ phần đã đọc; chạm trần ghi «hơn 300 đoạn (trong 110 Chương của phạm vi)».
- **Điều kiện:** menu hai nhóm có dòng mô tả; bảng mở với con trỏ ở ô đầu, Esc về đúng chip; bỏ chọn hết ghi «Chưa chọn» và không tìm Bản thảo; chỉ Nháp thì bỏ mẫu số Chương.
- **Đích khi mở:** bốn tình huống × hai nút đúng bảng B5 mục 4.
- **Chủ đề:** năm chủ đề giữ đủ màu tô, vạch, nền chọn. Kho chỉ đọc vẫn tìm và xem được.
- **Nợ hình đã xem trên Chromium:** P-F32 khớp phần đã chốt, trừ HD-345 (nút dài) và HD-347; chưa xem Windows. P-C35 khớp ở 1100 Sáng. P-E13 xem thêm ba chủ đề, khớp.
- **Đã có phiếu, không ghi:** số đoạn đủ từng Chương, k / N hai cấp cùng thứ tự, con trỏ sau «Mở bản chính hiện tại» (P-G08); chọn Truyện, «bản chính hiện tại» ở dòng phạm vi, dấu ngăn đoạn cách nhau, câu khi chỉ mục kẹt (P-F43); Hồ sơ Wiki trên kho thật (P-K19); mở thành tab (P-F19); F6 (P-F33); nút tới giới hạn ở Tương phản cao, mép dải mở lại (P-F42).
- **Đã chốt khác thiết kế, không ghi:** không có Toàn kho, giờ chỉ mục, «2 chỗ khớp», đường về «Tìm có dấu»; ↓ mờ ở cuối trang dù còn trang sau (B5 cũng vậy).

## Mục cũ của màn này

- **Đã sửa (P-F32, #1333):** HD-92 đến HD-101. Đã thấy lại trên app HD-92, HD-94, HD-95, HD-96, HD-99, HD-100, HD-101; các mục còn lại, và cả mười mục, xác nhận bằng `search-partial.spec.js`: 23/23 ca đạt trên `main` này.
- **Còn lại của HD-92:** đếm đủ và tải trang kế, TL đã giao P-G08.
