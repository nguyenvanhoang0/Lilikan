# Đối chiếu giao diện · Thành phần chung: nút, ô, menu, hộp, bộ chọn · 31/12/2026 02:11 (UTC+07:00)

- **Main** e3fdc46291be62343f4af84c714510533f0213a5
- **Chuẩn dùng** theo bản sao: Hệ thiết kế, A12, A11, Trạng thái, kiểu chung ở A0, thêm B4, A20 và F8 cho thẻ chọn và nút nguy hiểm. Chưa mở canvas gốc.
- **Đã xem** `#/catalog` (24 mục), chạy bằng `pnpm run dev` trên Chromium. Mỗi mục lệch dưới đây còn được mở lại ở ít nhất một màn khác, trừ chỗ ghi rõ.
  - Cỡ và chủ đề: ảnh ở 1.440 px Sáng, Tối; 1.100 px Sáng. Đo màu `SelectionCards` và `Pagination` ở sáu chủ đề. Tương phản cao giả lập của Chromium.
  - Trạng thái: thường, rê, focus, đang chạy, khóa, tới giới hạn, lỗi, rỗng, đang tải, lọc không ra gì.
  - Đã mở: `Dropdown` (thường, có ô lọc, có mô tả), `Picker` (chọn một, chọn nhiều, rỗng, 40 mục), menu nút, menu chuột phải, hai hộp mẫu, khung xem ảnh.
  - Phím: Tab, Shift+F10, ↑ ↓, Home, End, Enter, Space, Esc, gõ chữ đầu, chỗ focus về.
  - Màn khác: Thư viện, trang Truyện, tab Soạn thảo, Cài đặt, hộp Phục hồi, và các màn mẫu Lưu trữ, Wiki, Ý tưởng, Timeline, Quan hệ.
- **Chưa xem** Windows/WebView2 và chủ đề Tương phản cao thật của Windows; gõ Telex thật; A3 (form) chỉ đối chiếu phần ô nhập chung; `?sample=…`, `?vault=read-only` không áp cho bảng mẫu, nên trạng thái lấy từ ví dụ có sẵn.
- **Tóm tắt** Lệch đáng sửa nhất: ở Tương phản cao, mọi danh sách chọn đánh dấu ✓ ở tất cả các mục và không cho biết phím đang ở mục nào. 🔴 0 · 🟠 2 · 🟡 5.

## Sai lệch

Tệp app nằm ở `app/src/lib/ui/`. «HTML» là tệp `.dc.html` trong `docs/thiet-ke/bang/`.

### HD-292 · 🟠 · Tương phản cao: danh sách chọn đánh ✓ mọi mục, không thấy đang ở mục nào

- **Thiết kế** A12 (HTML dòng 13): chỉ mục đang chọn có ✓ (`.dd-list>button[aria-selected=true]::before`). A12 mục 4: «Luôn hiện giá trị đang chọn».
- **App** `overlay/Dropdown.svelte`:
  - Dấu ✓ vẽ bằng hai viền, mục chưa chọn để viền `transparent` (dòng 339 đến 347). Tương phản cao tô lại cả viền trong suốt, nên mục nào cũng có ✓. Mục đang chọn chỉ còn khác ở chữ đậm.
  - Mục đang trỏ chỉ khác ở màu nền (dòng 335). Nền bị thay bằng màu hệ thống, không có viền, nên bấm ↑ ↓ mà màn không đổi gì.
- **Hại** Người dùng Tương phản cao phải nhớ mình đã bấm mũi tên mấy lần, và dễ tưởng cả sáu chủ đề đang bật.
- **Cách thấy lại** Bật `forced-colors: active`, mở Cài đặt › Chủ đề, bấm ↓. Bảng mẫu cho cùng kết quả.
- **Không bị** `Picker` (ô ✓ là chữ, chỉ hiện khi chọn) và menu (✓ là chữ, có vòng focus).
- **Đề xuất** Thêm vào P-F42, vì phiếu đã sửa `Dropdown` (hàng 6c) và Tương phản cao của công tắc, ô màu, dấu × (hàng 2, 2d, 3). Khi `forced-colors`: ẩn ✓ ở mục chưa chọn, mục đang trỏ có `outline` màu `Highlight`.
- **Phiếu đã dựng** P-B07.

### HD-293 · 🟡 · Tương phản cao: tab nào cũng gạch chân, nút đã tới giới hạn trông như bấm được

- **Thiết kế** A0 (HTML dòng 109 đến 111): chỉ tab đang chọn có gạch chân. Hệ thiết kế: trạng thái không dựa vào mình màu.
- **App**
  - `basic/Tabs.svelte:146` để gạch chân `transparent` 2 px ở tab chưa chọn. Ở Tương phản cao, cả năm tab Thư viện và ba tab trang Truyện đều có gạch đen 2 px; tab đang chọn chỉ còn chữ đậm.
  - Nút ở giới hạn (`Button` với `atLimit`, `basic/Button.svelte:128`) giữ chữ và viền đen như nút thường, vì `aria-disabled` không được hệ thống tô xám. Thấy ở nút ‹ của `Pagination` trong bảng mẫu; phần này chỉ xem ở bảng mẫu.
- **Đề xuất** Cùng P-F42 với HD-292: khi `forced-colors`, tab chưa chọn không gạch chân, `.at-limit` dùng `GrayText`.
- **Phiếu đã dựng** P-B06.

### HD-294 · 🟠 · Rê chuột lên nút, danh sách, tab không có gì đổi

- **Thiết kế** Nút phụ khi rê có nền `--sel`, nút chính sáng thêm 10 %, nút danh sách, nút đoạn có nền `--line2`, tab có nền và chữ đậm màu hơn (A0, HTML dòng 63 đến 68, 110, 130; A12, HTML dòng 13, 59 đến 64). Nút danh sách đang mở thì viền đổi sang màu nhấn.
- **App** Đo nền, chữ, viền trước và sau khi rê ở chủ đề Sáng:

| Thành phần | Khi rê |
|---|---|
| `Button` chính, phụ, chỉ biểu tượng | không đổi |
| `MenuButton` có viền, `Dropdown` | không đổi |
| `Tabs`, `SegmentedControl` (ô chưa chọn), số trang của `Pagination` | không đổi |
| `SelectableList`, `SelectionCards`, thu gọn ở `BackgroundJob` | không đổi |
| `Picker`, nút × của `Dialog` | nền `--color-selected`, đúng thiết kế |

- **Ở màn thật** Thư viện: đo mười một nút và tab đang bấm được, đều không đổi. Cài đặt: các nút tự vẽ (nhóm bên trái, «?», «Trở lại Thư viện») có đổi, còn «Chủ đề» ngay cạnh thì không.
- **Khi đang mở** Mở bằng chuột: `Dropdown` và `MenuButton` giữ viền cũ; `Picker` đổi sang màu nhấn. Hai nút trông giống nhau lại phản hồi khác nhau.
- **Đã có ghi** P-T22 (Bàn giao, «Điểm đối chiếu catalog») có nêu nút phụ không đổi khi rê, nhưng chưa ai quyết và chưa phiếu nào nhận.
- **Đề xuất** Một phiếu nhỏ, chỉ sửa kiểu ở `basic/` và `overlay/`: rê dùng `--color-selected` như `Picker`; đang mở dùng viền `--color-accent`; nút mờ và nút tới giới hạn không đổi. Phần `SegmentedControl` nên theo P-F33, vì phiếu đó đang sửa tệp này.
- **Phiếu đã dựng** P-B06, P-B07.

### HD-295 · 🟡 · Thẻ lựa chọn: vòng tròn và viền của thẻ chưa chọn gần như không thấy

- **Thiết kế** Vòng tròn 16 px viền 1,5 px màu viền điều khiển (`.rad`, B4 và A20). Khung thẻ thì B4 cũng vẽ bằng đường kẻ nhạt.
- **App** `basic/SelectionCards.svelte:42` và `:69`: cả hai dùng `--color-line`, 1 px. So với nền trang:

| Ngà | Đồng cỏ | Giấy ấm | Sáng, Theo hệ thống | Tối |
|---|---|---|---|---|
| 1,28 : 1 | 1,32 : 1 | 1,33 : 1 | 1,35 : 1 | 1,61 : 1 |

- **Nơi gặp** Hộp Phục hồi ở Cài đặt › Dữ liệu (đã mở, ba thẻ). Hộp Khôi phục của Lưu trữ và hộp áp thiết lập soạn thảo dùng cùng thành phần.
- **Đề xuất** Vòng tròn dùng `--color-control-line`, 1,5 px. Thêm vào P-F42 hàng 4, vì phiếu mới kể `TextField`.

### HD-296 · 🟡 · Menu: gõ «d» không tới được mục bắt đầu bằng «Đ»

- **Thiết kế** A11 mục 3: «chữ cái đầu nhảy tới mục».
- **App** Danh sách chọn đã bỏ dấu khi so (P-B09), menu thì chưa: `overlay/MenuList.svelte:85` đưa nguyên nhãn vào `nextByInitial`. Ở tab Soạn thảo, đang ở «Đóng tab», bấm «d» không về «Đổi tên». Menu của hồ sơ Wiki cũng vậy với «Đổi tên…», «Đổi biểu tượng…». Theo mã, phím đang do bộ gõ giữ thì menu bỏ qua, nên gõ «dd» bằng Telex nhiều khả năng cũng không tới được; chưa thử với bộ gõ thật.
- **Đã hỏi** P-B09, câu hỏi 1 ở Bàn giao: có bỏ dấu cho menu không. Chưa thấy câu trả lời.
- **Đề xuất** Dùng `foldVi` trong `MenuList` như `Dropdown`. Có thể vào cùng phiếu nhỏ của HD-294.
- **Phiếu đã dựng** P-B07, P-B09.

### HD-297 · 🟡 · «Gỡ quan hệ» là nút xanh, thiết kế là nút nguy hiểm

- **Thiết kế** F8 (HTML dòng 1074): `btn danger` cho «Gỡ quan hệ». Hệ kiểu chung có sẵn `.btn.danger` (A0, HTML dòng 66).
- **App** `app/src/lib/features/relations/RemoveDialog.svelte:59` dùng nút chính, nền xanh `rgb(50, 95, 75)`, giống nút «Lưu». «Xóa cảnh» ở Timeline là nút đỏ `rgb(168, 58, 42)`.
- **Vì sao lệch** `Button` không có kiểu nguy hiểm, nên mỗi hộp tự tô: `timeline/ArchiveDialog.svelte`, `archive/PreviewDialog.svelte`, và P-F28 sẽ thêm một chỗ nữa.
- **Đề xuất** Tô đỏ nút này như hai hộp kia. TL đã chốt ở P-F28 là không thêm kiểu cho `Button`; đây là chỗ thứ tư, nên cân nhắc lại.
- **Cho TL quyết** «Bỏ tag» (hộp «Bỏ tag «…»?») cũng là nút xanh, nhưng tôi không tìm thấy thiết kế cho nút đó nên không tính là lệch.
- **Phiếu đã dựng** P-E37.

### HD-298 · 🟡 · Số trang dùng vòng focus của trình duyệt

- **Thiết kế** Một vòng focus 2 px, cách 2 px, cho mọi điều khiển (A11, HTML dòng 19: `.app :focus-visible`).
- **App** `basic/Pagination.svelte:77` không khai vòng focus cho nút số. Đo được `auto 1px`, màu `rgb(16, 16, 16)` ở năm chủ đề sáng, `rgb(238, 238, 238)` ở Tối. Nút ‹ › ngay cạnh là 2 px màu nhấn. Vòng vẫn thấy được, chỉ mảnh và khác kiểu. Xem lại ở màn mẫu Lưu trữ: như vậy.
- **Đề xuất** Dùng cùng kiểu với `Button`. P-F54 đang sửa chỗ mất focus của `Pagination` (HD-151), nên vào đó.

## Đã khớp

- **Nút** Chính, phụ, biểu tượng, đang chạy, khóa: cao 32 px, bo 8 px, viền nút phụ dùng màu viền điều khiển như A0 (P-E55). Vòng focus 2 px màu nhấn ở `Button`, `Tabs`, `SelectableList`, `Switch`, `Checkbox`, `Dropdown`, `Picker`.
- **Danh sách chọn** Từ 8 mục có ô lọc, focus vào ô lọc khi mở; dưới 8 thì không. Lọc không ra gì ghi «Không có lựa chọn khớp», Enter lúc đó không chọn bừa. Esc giữ giá trị cũ, về đúng nút. Hết chỗ phía dưới thì mở lên trên.
- **Picker** Rộng 340 px, cao tối đa 380 px, nhóm có số đếm, xếp theo số lượt rồi theo tên, «Đã chọn 2» và «Bỏ chọn»: đúng A12 F9.
- **Menu** Shift+F10 và chuột phải mở đúng menu; Esc về đúng hàng; mục khóa bị bỏ qua.
- **Hộp** 420 và 480 px đúng A11. Tab quay vòng trong hộp, Esc về nút đã mở. Hộp có ô nhập thì focus vào ô. «Xóa cảnh» mở với focus ở «Hủy».
- **Trạng thái** Rỗng có việc làm tiếp; dải lỗi có biểu tượng, chữ và nút; «Thử lại» là nút chính như Hệ thiết kế.
- **1.100 px** Không thành phần nào tràn ngang.
- **Nợ hình** P-E55: viền nút phụ khớp ở Sáng, Tối và Tương phản cao giả lập; chưa xem 360 px. P-E17: viền `Picker` khớp; các phần khác không xem trong lượt này.

## Không ghi là lệch

- Đã có phiếu: công tắc khóa, viền `TextField`, dấu × ở Tương phản cao, danh sách quá rộng, nhãn `Picker` bị cắt (P-F42); vòng focus và viền nút đoạn (P-F33); dải chỉ đọc màu đỏ (P-F42 hàng 5); hộp xác nhận mở với focus ở × (HD-222, HD-289).
- Số đo khác Hệ thiết kế: ô nhập 32 thay vì 40 px, nút 32 thay vì 44 px, nhãn trường 12 thay vì 13 px, mục menu 30 thay vì 32 px. A0 vẽ nút 32 px; TL đã chọn giữ thành phần chung (HD-121).
- Menu rộng tối thiểu 216 px thay vì 220 px: P-B07 đã nêu.
- Khung menu của `Dropdown` dùng đường kẻ nhạt, A12 vẽ màu viền điều khiển: mã ghi là cố ý, chỉ `Picker` đổi.

## Mục cũ của màn này

Chưa có, đây là lượt đầu.
