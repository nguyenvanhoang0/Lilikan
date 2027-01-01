# Đối chiếu giao diện · Thanh điều hướng, dải tiêu đề, khung cửa sổ · 01/01/2027 18:13 (UTC+07:00)

- **Main** 697db7486435f1e70b776cf6273c5384ba14c65e
- **Chuẩn dùng** theo bản sao (`1798614438-7b78`): A1.1 mục 2; A19 mục 1, 4; A29 mục 1; A0 (dải khung, Tập trung); L3 mục 1, 2; A3 mục tạo nháp. Canvas gốc nay là `1798789218-99a6`, mới hơn bản sao; phiên này không đọc được nội dung canvas.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium, dữ liệu mẫu. Lượt ba của màn này.
  - Cỡ: 1440 × 900, 1100 × 900; thêm 1920 × 1080, 840, 839, 820 px, 800 × 620 và cao 420 px.
  - Chủ đề: Sáng, Tối, Giấy ấm, Ngà, Đồng cỏ; Tương phản cao mô phỏng bằng `forced-colors`, nền sáng và nền tối.
  - Trang: Soạn thảo (Chương, bản thảo, tab trống), Thư viện, Truyện và các tab, Tìm kiếm, các nhóm Cài đặt, các màn mô-đun, địa chỉ không có trang.
  - Tình huống: đủ, rỗng, lỗi, chỉ đọc, chưa mở kho, Trợ giúp khi chưa mở kho, kho bản sao, đóng khi lưu chậm và khi lưu lỗi, cửa sổ mất focus, Tập trung (mép trên, Alt, Esc).
  - Nút: thường, rê, nhấn, focus, đang ở, đang mở. Tên Chương 62 và 154 ký tự. Bàn phím: Tab, Shift+Tab, Enter, F6, F11, F2, Alt, Esc, Ctrl+, · Ctrl+N · Ctrl+T.
- **Chưa xem** Windows/WebView2: kéo cửa sổ, nhấp đúp, bố cục ghép, Alt+Space, bóng, bo góc, tỉ lệ 125 và 150%, dải trượt khi đang kéo. Thanh ở phải, trên, dưới (app chưa cho đổi). Màn đang mở kho không xem lại ở lượt này. Hộp và chữ của màn Chưa mở kho để lượt «su-co».
- **Tóm tắt** Lệch đáng sửa nhất: bản thảo chưa đặt tên thì thanh điều hướng và Tìm kiếm ghi «Bản thảo chưa đặt tên», trong khi Thư viện và Soạn thảo gọi nó bằng dòng đầu. 🔴 0 · 🟠 1 · 🟡 2.

## Sai lệch

Bản chữ ở `docs/thiet-ke/van-ban/`, HTML ở `docs/thiet-ke/bang/`. Mục nào cũng đã thấy ở hai lần mở màn.

### HD-482 · 🟠 · Rời Soạn thảo thì bản thảo mất tên: «Bản thảo chưa đặt tên» thay cho dòng đầu

- **Thiết kế** A1.1 dòng 62: nhãn của «Trở lại vùng viết» ghi tài liệu đang mở. A3 dòng 178, 182: tên nháp mới tự lấy từ dòng đầu.
- **App** Ctrl+N, gõ «Mưa đầu mùa», chờ lưu xong. Cùng một bản thảo, mỗi nơi gọi một kiểu:

  | Nơi | Tên hiện |
  |---|---|
  | Tab, tên trên giấy, dải khung, chú giải của nút khi còn ở Soạn thảo | Mưa đầu mùa |
  | Thẻ Viết tiếp và danh sách bản thảo ở Thư viện | Mưa đầu mùa |
  | Chú giải của nút khi ở Thư viện, Cài đặt, Tìm kiếm, và sau khi tải lại trang | Bản thảo chưa đặt tên |
  | Nút quay lại ở Tìm kiếm | ← Bản thảo chưa đặt tên |

  `writing-place.svelte.ts:162` gọi `draftStandIn("")`, vì `LibDocPlaceGetRes` không trả dòng đầu. `command-palette/live.ts:175` cũng gọi như vậy; chỗ đó mới đọc mã, chưa mở xem.
- **Vì sao đáng sửa** «Mở là viết ngay» nên phần lớn bản thảo không có tên. Có hai bản thảo đang dở thì nút không cho biết sẽ về bài nào.
- **Cách thấy lại** Thư viện › Ctrl+N › gõ một dòng › bấm Tìm kiếm, nhìn nút ở góc phải và rê «Trở lại vùng viết».
- **Đề xuất** Cho `libDocPlaceGet` trả thêm dòng đầu của bản thảo (danh sách bản thảo đã có `first_line`) rồi dùng `draftStandIn(first_line)` ở cả hai chỗ. Chưa muốn đổi lõi thì nhớ tên mà Soạn thảo đã báo; cách này không cứu được lúc tải lại.
- **Phiếu đã dựng** P-E81 (chú giải), P-F43 (nút quay lại ở Tìm kiếm). Chưa thấy phiếu nào nhận.

### HD-483 · 🟡 · Chưa mở kho: đang ở Trợ giúp mà nút Trợ giúp trông như chưa bấm

- **Thiết kế** A1.1 dòng 61: bốn trạng thái Thường, Rê chuột, Đang ở, Tắt; mục đang ở có nền riêng (`railOn`).
- **App** Nút có `aria-pressed="true"` nhưng không có kiểu cho trạng thái này (`Navbar.svelte:186` và phần kiểu `.vault-closed .item`). Nền của nút lúc thường đã là màu rê chuột, nên:

  | Chủ đề | Thường | Rê | Đang mở |
  |---|---|---|---|
  | Sáng | `rgb(235 242 230 / .1)` | y hệt | y hệt |
  | Tối | `rgb(231 239 232 / .1)` | y hệt | y hệt |
  | Giấy ấm | `rgb(44 51 42 / .09)` | chỉ chữ đậm màu hơn | y hệt lúc thường |

  Tiêu đề cửa sổ lúc đó vẫn là «Lilikan», trong khi A19 dòng 24 muốn ghi chỗ đang ở.
- **Cách thấy lại** `?backup-found=library`, bấm «?» trên thanh, đưa chuột ra chỗ khác.
- **Đề xuất** `aria-pressed="true"` dùng `--color-rail-active` và `--color-rail-active-text` như mục đang ở. Bỏ nền sẵn có của hai nút lúc thường để rê chuột thấy đổi; A19 mục 4 chỉ vẽ ô giữ chỗ. Tiêu đề thành «Trợ giúp».
- **Phiếu đã dựng** P-F22 (thanh lúc chưa mở kho), P-F70 ca 7 (Trợ giúp mở được lúc này).

### HD-484 · 🟡 · Tập trung: dải khung trượt xuống không có bóng; Tối và Tương phản cao thì lẫn vào thanh định dạng

- **Thiết kế** A0 dòng 1200: khi Tập trung, dải trượt xuống đè lên giấy và có bóng `0 6px 18px`. A1.2 #120 giữ bóng cho lớp nổi.
- **App** Không có bóng ở chủ đề nào (`TitleBar.svelte`, `.frame.tucked`). Dải che 36 trên 48 px của thanh định dạng, nên 12 px cuối của ô «Đoạn thường» lòi ra ngay dưới dải. Màu hai bên mép, đo trên ảnh:

  | Chủ đề | Dải | Ngay dưới dải | Vạch ngăn |
  |---|---|---|---|
  | Sáng | `35 61 50` | `243 245 242` | không cần |
  | Giấy ấm, Ngà, Đồng cỏ | nhạt | nhạt | có, 1 px |
  | Tối | `18 35 28` | `25 35 31` | không |
  | Tương phản cao | trùng nền | trùng nền | không |

  Ở Tương phản cao, `--color-rail-line` là `transparent` (`tokens.css:464`). Vì vậy lúc thường, thanh điều hướng và dải khung cũng không có mép nào với vùng trang, còn cột công cụ bên phải thì có vạch.
- **Cách thấy lại** Mở một Chương, chủ đề Tối, F11, đưa chuột lên mép trên. Bật mô phỏng `forced-colors` rồi làm lại.
- **Đề xuất** Thêm bóng của lớp nổi cho `.frame.tucked`; ở Tương phản cao đặt `--color-rail-line` là `CanvasText`. Nên vào P-F91 cùng các hàng Tập trung, hoặc P-F42 cạnh các hàng Tương phản cao.
- **Phiếu đã dựng** P-E87 (dải trượt), P-B40 (màu thanh).

## Đã khớp

- **Thứ tự và phần tử:** Thư viện (logo) · Tìm kiếm · Trở lại vùng viết · khoảng trống · Cài đặt sát đáy, kể cả khi cửa sổ cao 420 px.
- **Mục đang ở:** đúng ở mọi trang đã mở; màn mô-đun tính vào Thư viện; Xuất Markdown, Nhập gói tính vào Cài đặt.
- **Tiêu đề:** Soạn thảo ghi «Mùa gió chướng · Quyển 2 · Chương 1 · Cầu Bến Gió», bản thảo «Bản thảo · tên», trang Truyện ghi tên Truyện; đổi tên bằng F2, đổi tab thì đổi theo; tên cửa sổ trùng với dải.
- **Tên dài:** 154 ký tự ở 820 và 1.100 px: phần đầu co trước, tên Chương cắt cuối, ba nút còn nguyên 138 px; đang hiện «Đang lưu trước khi đóng…» ở 820 px cũng không chồng.
- **Dải khung:** cao 36 px; ba nút 46 × 36 px, Đóng chạm góc phải; rê `#B13A2B`, nhấn `#962F22`; mất focus còn 55%; tiêu đề cách mép thanh 16 px, 12,5 px.
- **Tập trung:** dải ẩn; chuột lên mép trên 4 px hoặc nhấn Alt thì trượt xuống, có logo trong ô 22 px, tiêu đề ở x 44; rời chuột 1,2 giây thì ẩn; Esc thoát, con trỏ vẫn ở vùng viết.
- **Bàn phím:** Enter trên từng mục tới đúng trang; «Trở lại vùng viết» đưa con trỏ vào vùng viết từ Cài đặt, từ tab trống và khi đang ở Soạn thảo; F6 ở Soạn thảo đi qua cột công cụ, thanh trạng thái, thanh điều hướng.
- **Cỡ Gọn:** đổi đúng ở 840 px; thanh 56 px, nút 40 × 40 px; nhãn nổi màu Toast cách thanh 4 px.
- **Nợ hình đã xem** (Chromium, chưa thay lượt duyệt trên Windows):
  - P-F78, phần thanh điều hướng: nhãn nổi không đẩy trang, viền khi rê ở Tương phản cao: khớp. Phần sáu màn không thuộc lượt này.
  - P-E87, phần dải khung: khớp, trừ HD-484. Hàng chân và dòng lỗi lưu không thuộc lượt này.
  - P-F63, phần dải khung ghi đường dẫn: khớp; năm chủ đề mới xem màu, chưa xem từng cỡ.
  - P-F70, Trợ giúp khi chưa mở kho: mới xem nút trên thanh, lệch HD-483.

**Không ghi là lệch vì đã chốt hoặc đã có phiếu:** tiêu đề màn mô-đun chỉ là «Lilikan» (P-F33 hàng 11); menu cửa sổ khi nhấp logo và gợi ý phím khi nhấn Alt (P-B23 Bàn giao; P-F63 để ngoài miền); cắt phần đầu thay vì cắt giữa (P-F63); nhãn cạnh biểu tượng (P-B40); logo 20 px (P-F22); đóng khi lưu lỗi thì lần đầu báo ở vùng viết, lần sau mới hiện hộp (có ca thử ở `save-retry.spec.js`).

## Mục cũ của màn này

- **Đã sửa:** HD-335, HD-336, HD-337, HD-338 (Phần 2 của P-F78, gộp từ P-F86). Đo lại: tên 154 ký tự ở 820 px, trang rộng đúng 820 px; thanh 160 px ở mọi trang đã mở; cỡ Gọn có phần mô tả tên Chương; Tương phản cao rê chuột có viền 1 px.
- **Còn, đã có phiếu:** HD-334 (P-F33 hàng 12): ngoài Soạn thảo F6 vẫn không chạy.
- **Còn, chờ chủ dự án:** HD-81. Vẫn chưa đổi được vị trí và cỡ thanh.
- **Điều để TL cân nhắc ở lượt trước** (tiêu đề cửa sổ ở Soạn thảo): P-F63 đã làm.
