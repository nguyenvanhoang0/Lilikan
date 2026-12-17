# Bảng lệnh và các lối mở trong Soạn thảo

[Bảng mẫu và danh mục lệnh](../mau/P-T16/bang-lenh-va-cua-so.html). Các lát cắt minh họa điểm nối, lựa chọn đổi trạng thái và phần thay ở A0/A5; đích đầy đủ dùng các bảng nguồn.

## 1 · Màn

Bảng lệnh và Mở nhanh dùng **cùng khung A11**, với hai chế độ vào khác nhau, từ vùng viết và từ các điểm mở có sẵn trong kho. Ngữ cảnh là Thư viện, Truyện, Quyển hoặc Chương đang hoạt động. Bốn lối bộ duyệt dùng A11 §5. Cửa sổ đọc tách từ khung Phụ dùng A19. Tab đổi tên ở hàng tab Soạn thảo.

## 2 · Lối vào và lối ra

| Đích | Đường vào | Thao tác | Rời đích |
|---|---|---:|---|
| Bảng lệnh | Vùng viết → Ctrl+Shift+P | 1 mở, 2 tới lệnh gồm Enter | Esc về đúng điểm viết, vùng chọn và cuộn. |
| Mở nhanh | Vùng viết → Ctrl+P | 1 mở, 2 mở kết quả gồm Enter | Esc về điểm viết. Sau khi mở đích, Quay lại khôi phục đúng nguồn. |
| Hai chế độ tìm | ⋯ tài liệu → Bảng lệnh hoặc Mở nhanh | 2 mở | Rời menu trước khi mở khung tìm. Esc ở menu trả về ⋯; Esc ở khung tìm trả về điểm viết đã lưu lúc mở menu. Nếu nguồn nằm ngoài vùng viết, trả focus về điểm gọi. |
| Bộ duyệt | A0/A5 → Chủ thể; A8 → Gắn với; Tài liệu → Wiki → Xem tất cả | 1 từ nút gọi, 3 nếu mở Tài liệu và Wiki trước | Esc/Hủy trả focus về nút gọi, giữ các giá trị cũ. Chọn xong điền lại Chủ thể/Gắn với hoặc mở hồ sơ đọc trong khung Tài liệu. |
| Bảng công cụ lớn | Bảng đang mở → ⋯ → Mở cửa sổ lớn; từ ray thêm 1 | 2 hoặc 3 | Đóng/Esc trả về bảng cũ và đúng mục, bộ lọc, cuộn. |
| Tách khung Phụ | ⋯ khung Phụ → Tách cửa sổ | 2 tách, 1 ghép | Focus vào khung đọc ở cửa sổ riêng. «Ghép về tab» trả focus về khung Phụ và đúng điểm đọc. |
| Đổi tên tab | Bấm đúp nhãn hoặc ⋯ tab → Đổi tên | 1 cử chỉ hoặc 2 kích hoạt để vào ô sửa | Enter chốt, Esc hủy, focus về tab. |
| Thư viện chức năng | Ctrl+Shift+P → gõ tên → Enter; hoặc «Xem tất cả chức năng» cuối Công cụ nâng cao | 2 kích hoạt + gõ; 1 từ hộp đang mở | Cài đặt › Trợ giúp › Thư viện chức năng. Quay lại về điểm viết hoặc về liên kết trong hộp. |

Cách đếm F2 tách nhập truy vấn khỏi bấm/phím tắt. Nếu đếm cả gõ là một bước thì lệnh chưa có trong Gần đây mất 3 bước. Nhiều mục trùng chữ có thể cần thêm ↑↓; nhập thêm tên đích/phạm vi để lọc chính xác. Số đến lệnh dừng ở lúc chạy hoặc mở đích của lệnh. Xác nhận dữ liệu, chọn tệp và các bước nghiệp vụ ở đích được tính riêng.

## 3 · Bố cục

- Khung tìm A11 rộng 640 px, giữa phía trên. Đọc theo tên chế độ, ô tìm, nhóm kết quả cuộn, chú thích phím. Tóm lược mỗi kết quả bằng tên và ngữ cảnh ngắn, phím đã gán ở mép phải. Tên dài hiện đủ khi rê hoặc khi được chọn bằng phím. Giữ chân khung trong tầm nhìn. Dạng khung và hàng đến từ A11 §1, §3 và A3 F19.
- **Ctrl+P → Mở nhanh** ưu tiên mở Chương/bản thảo, phiên bản và nguồn đọc đang khả dụng. **Ctrl+Shift+P → Bảng lệnh** khởi đầu trong nhóm lệnh. Gõ `>` giới hạn lệnh, `@` tìm hồ sơ Wiki theo tên/bí danh, `#` tìm thẻ ở cả hai chế độ. Chương tìm bằng tên hoặc số ngay trong Mở nhanh. Chọn thẻ áp bộ lọc của nguồn đang khả dụng và giữ phạm vi; nếu thiếu hợp đồng lọc tương ứng, giữ truy vấn để sửa, theo mục 9. A11 §3 và A1.2 #57 còn ghi # Chương; thay đúng chữ theo quyết định 17/12. F19 bản chữ đã ghi # thẻ.
- Gần đây nằm trước các nhóm khác. Mở nhanh dùng lượt mở thành công ở khung Chính. Bảng lệnh dùng lệnh chạy thành công trong phiên hiện tại, theo ngữ cảnh và khả dụng hiện tại. Khi gõ tên lệnh chính xác, hàng khớp nhất lên đầu để Enter chạy ngay; cùng độ khớp thì ưu tiên dùng gần đây. Lệnh trùng nhiều phạm vi có tên phạm vi ngay trên hàng. Cột phím để trống với lệnh chưa gán.
- Cửa sổ lớn A11 1080 × 680 px giữ ô tìm, phạm vi, bộ lọc, danh sách và xem trước; khay chỉ hiện khi nhiều lựa chọn. Ở 1100 px, dùng khung nội dung, xem trước ngay dưới hàng đang chọn. Bảng công cụ mở lớn giữ cùng nội dung và lựa chọn đang có. Khung Phụ tách là cửa sổ riêng A19, chỉ áp dụng cho khung đọc có tài liệu. Giữ vị trí đọc và lịch sử, giữ quyền sửa của khung còn lại. Khi tách thành công mới rời khung nguồn. Đóng cửa sổ tách khi tab nguồn còn thì ghép về; nếu tab nguồn đã đóng, giữ lịch sử đọc trong phiên và đóng theo A19. Chính sách mở lại là Cần chốt.
- Gắn với dùng bộ duyệt trong cùng lớp với form A8, giữ bản nháp form trong lúc chọn; quay về form để gửi. Với Chủ thể, lựa chọn đổi chủ thể đang xem. Với Xem tất cả, lựa chọn mở hồ sơ chỉ đọc; danh sách «Chương này» trước đó vẫn ở Tài liệu. A8 Người nói/Người nhận giữ dạng sẵn có theo số mục A11, tối đa 150 cho cửa sổ vừa.
- Tab dùng sửa tại chỗ F13. Mặc định lấy tên tài liệu ở khung Chính; tab có tên riêng giữ tên khi đổi tài liệu. Bỏ trắng hoặc chọn tên mặc định quay về tên tự động. Không áp quy tắc trùng tên của tài liệu lên tab. Đổi tên chỉ là bố cục cục bộ cùng tab theo L3 §6; viền cắt giữa tên dài, chú giải hiện đủ tên.

## 4 · Thành phần tái dùng

| Có trong app (§A) | Phần sử dụng |
|---|---|
| `Navbar`, `Button`, `TextField`, `SelectableList`, `Tabs`; token nền và thanh cuộn | Điểm gọi từ vùng viết, ô gõ và hàng kết quả, nhãn tab, chủ đề và focus. |
| `MenuButton`, `MenuList`, `ContextMenu`, `Dropdown`, `Picker`, `Dialog`, `Floating`, quy tắc `overlay/keyboard.ts` | Các menu, bảng lớn, giữ focus và trả focus. |
| `EmptyState`, `LoadingState`, `ErrorState`, `Switch`, `Checkbox` | Trạng thái, các lớp Timeline. |
| Mẫu chưa có phần tương ứng trong app | A11 và A3 F19 cho khung tìm; A3 F13 cho sửa tại chỗ; L3 cho khung Phụ/Tài liệu; A19 cho cửa sổ Windows; A12 P2/P6/P8/P9/F5 và icon A4 cho các lát cắt bộ chọn. |

**Thành phần mới** — Không có. Thêm đường vào và nhãn, tái dùng các dạng và điều khiển đã có.

## 5 · Bảng tương tác

Trong cột Chuột, thứ tự là bấm · nhấp đôi · chuột phải · kéo. Dấu «—» dùng cho cử chỉ không áp dụng.

| Phần tử | Chuột | Rê và focus | Phím | Phản hồi | Hoàn tác |
|---|---|---|---|---|---|
| ⋯ tài liệu, ⋯ bảng, ⋯ tab | Mở · — · cùng menu và thứ tự ở vùng gốc · — | Tên nút, vòng focus và phím mục nếu có | Enter/Space mở; Shift+F10 cùng menu; ↑↓, Enter; Esc về nút | Menu neo tại nơi gọi; mục đầu nhận focus | — |
| Bảng lệnh, Mở nhanh | Mở chế độ · — · — · — | Hiện tên và phím cạnh nhãn | Ctrl+Shift+P / Ctrl+P từ vùng viết; Enter trong menu | Lưu nguồn, focus ô gõ, đọc tên chế độ | Esc về nguồn |
| Ô tìm, tiền tố, Đóng | Đặt điểm nhập hoặc đóng · chọn từ trong ô · menu nhập chuẩn · chọn chữ | Vòng focus; chú thích `>` `@` `#` bằng chữ | ↑↓ chuyển kết quả, Enter chạy, Esc đóng, Tab vòng trong khung. Telex/VNI ưu tiên khi đang ghép | Giữ truy vấn khi rỗng/lỗi; đổi nhóm tại chỗ | Ctrl+Z sửa chữ trong ô; đóng không đổi dữ liệu |
| Hàng kết quả | Chạy · — · — · — | Nền chọn, tên đầy đủ nếu cắt, shortcut bên phải | ↑↓ chọn; Enter chạy một đích; Ctrl+Enter mở khung nhận nếu đủ điều kiện F19/L3 | Đích tại chỗ thì giữ vùng chọn để áp; đích khác thì đóng khung tìm rồi chuyển focus. Kết quả hết hiệu lực giữ truy vấn để chọn lại | Theo lệnh gốc; định dạng dùng Ctrl+Z, xóa mềm có Hoàn tác, nhiều mục có xem trước, không hoàn tác được phải xác nhận ở đích |
| Mở cửa sổ lớn | Mở từ ⋯ · — · — · — | Hiện tên trên rê/focus | Enter mở, Esc quay về bảng | Cùng dữ liệu bảng, giữ bộ lọc và vị trí; mỗi lúc một lớp | — |
| Chủ thể, Gắn với, Xem tất cả | Mở bộ duyệt · — · — · — | Nhãn rõ và tên lựa chọn hiện tại | Enter/Space mở, focus ô tìm; Ctrl+F trong bộ duyệt | Bộ lọc nhớ riêng theo nơi mở; xem trước không tạo lớp lồng | Hủy về lựa chọn cũ |
| Bộ lọc, hàng, xem trước, khay và Chọn/Hủy | Lọc/chọn/bỏ/áp · — · — · — | Nút phụ hiện cả khi rê lẫn focus; tên đầy đủ và số chọn | ↑↓ hàng; Space chọn; Enter xác nhận; Esc/Hủy theo A11; Tab vòng; nhường IME | Thay xem trước, số đếm thật; kiểm lại quyền khi chọn, hỏi bỏ chọn tạm ngay trong cửa sổ nếu cần | Bỏ chip trước khi xác nhận; sau đó theo đích |
| Tách cửa sổ, Ghép về tab, dải A19 | Tách/ghép như mục 3 · đổi cỡ trên dải · menu Windows trên dải · kéo dải để dời | Tên đầy đủ và tên nút A19 | Alt+Space → Di chuyển thay kéo, Alt+F4 đóng, Enter chạy mục Ghép | Lỗi tách giữ khung tại tab, lỗi ghép giữ khung ở cửa sổ; thử lại ngay tại lối gọi | Ghép hoặc tách lại, giữ điểm đọc |
| Nhãn tab, Đổi tên, ô sửa | Kích hoạt tab/đổi tên từ ⋯ · đổi tên trên nhãn · cùng menu ⋯ · — | Nhãn đầy đủ khi cắt; vòng focus; gạch dưới khi sửa | Shift+F10 → Đổi tên, Enter chốt, Esc hủy; nhường IME | Không gửi giá trị khi chuyển focus; hiện ngay tên mới trên tab khi chốt | Esc trước khi chốt; đổi lại hoặc bỏ trắng để về mặc định. Không đưa vào Ctrl+Z của bản văn |
| Ma trận, Chủ đề, lớp xem, mắt | Chọn ô/màu/lớp hoặc bật/tắt · — · — · — | Nhãn chữ và trạng thái chọn; ô không hợp lệ giải thích khi rê/focus | Tab đến nhóm, mũi tên giữa lựa chọn, Space/Enter chọn; dropdown xử lý như A12 | Hiện giá trị/hệ quả tại chỗ. Mắt đổi riêng lớp. Chỉ thay hiển thị hoặc cấu hình bản thử | Chọn lại giá trị, hoặc đảo mắt |
| Thư viện chức năng và liên kết hộp | Mở trang · — · — · — | Tên rõ, liên kết có focus | Enter mở; Quay lại theo 16 | Nằm trong Trợ giúp; không bật mô-đun khi vào, không huy hiệu | — |

## 6 · Phím mới

Không đề xuất phím mới. Đã đối chiếu §A6, L3 §10, T4 §4, P10b §3, A11 §3 và A1.2 #83. Ctrl+K là Liên kết; Ctrl+Enter của F19 có hiệu lực riêng trong khung tìm và chỉ khi đích mở hỗ trợ khung nhận. Shift+F10 là đường bàn phím của menu chung. F2 nếu có ở menu tài liệu vẫn là đổi tên tài liệu. Esc, Enter và mũi tên nhường cho Telex/VNI khi IME đang ghép. Không lấy phím thử Ctrl+Shift+W trong mẫu A11 cho «Tạo hồ sơ Wiki» trước khi chốt.

## 7 · Trạng thái

| Trạng thái | Khung tìm | Bộ duyệt / tách / tab |
|---|---|---|
| Bình thường | «Gần đây», «Lệnh» hoặc «Mở»; lệnh có shortcut ở mép phải | «Chủ thể», «Gắn với», «Xem tất cả»; «Tách cửa sổ» và «Ghép về tab» theo trạng thái. |
| Lần đầu / hết kết quả | Bỏ nhóm Gần đây khi rỗng; «Gõ tên lệnh để tìm» hoặc «Chưa có tài liệu để mở». Sau khi lọc, «Không có kết quả khớp. Thử sửa chữ tìm.» | «Chưa có hồ sơ» khi lần đầu; «Không có hồ sơ khớp. Bỏ bớt bộ lọc.» khi tìm rỗng. Khung Phụ chưa có tài liệu ẩn chỗ tách. Tab mới dùng nhãn mặc định của tài liệu khi đã mở. |
| Đang tải / việc nền | «Đang tìm…»; giữ ô gõ, bỏ chọn hàng cũ trong lúc cập nhật | «Đang tải hồ sơ…»; giữ bộ lọc đã nhập. Trong khi mở/ghép cửa sổ, báo «Đang mở cửa sổ…» và chặn kích hoạt lặp. |
| Lỗi | `notfound.object`: «Mục này không còn. Chọn kết quả khác.» Giữ truy vấn và cập nhật hàng. Mã và nơi báo theo lỗi gốc của đích. | «Chưa mở được cửa sổ. Thử lại.» ngay ở nơi gọi; vị trí và quyền của khung giữ nguyên. Khi kho bị giữ, dùng A19 «Kho đang bị một chương trình khác giữ». Ánh xạ lỗi Windows còn Cần chốt. |
| Chỉ đọc / kho khóa | `vault.read_only`: «Kho chỉ đọc». Lệnh ghi hiện mờ có lý do, nhóm đọc còn đi được. Kho khóa dùng A19 trước, không mở danh mục trên kho chưa mở. | Xem hồ sơ được; Gắn với chỉ hiện ở form có quyền ghi. Tách chỉ dùng cho khung đọc đang có tài liệu. Tên tab là bố cục máy. |
| Mô-đun / mức tắt | Ẩn nhóm, hàng lệnh và kết quả phụ thuộc; giữ truy vấn, dùng trạng thái rỗng nếu cần. Khi Wiki tắt, «@» không dẫn tới bộ duyệt. | Ẩn lối vào tương ứng. Ô tổ hợp không hợp lệ ở ma trận minh họa vẫn đọc được lý do theo A12. |
| Nhiều dữ liệu và chủ đề | 500 Chương, 300 hồ sơ, tên dài hoặc trùng tên có ngữ cảnh và cuộn trong kết quả. | Năm chủ đề dùng token A1.1; Tương phản cao dùng màu hệ thống, tên chữ đi kèm icon/mắt, viền và focus bằng màu hệ thống. |

## 8 · Chỉ số

| Đích | Trước → sau ở 1440 × 900 | Ghi chú |
|---|---|---|
| Khung tìm | Chưa ghép A0 → đích ≤14 điều khiển và ≤1.200 ký tự trong khung đang hoạt động | Nhóm cuộn, tối đa 4 cỡ chữ; nền bị che và bất hoạt trong lúc mở. Một phím mở, một Enter chạy; gõ lọc tính riêng. |
| Menu Thêm | 78 / 1.637 → tối đa 70 điều khiển / 1.339 ký tự dự kiến | Nền F4 cột Tài liệu 65 / 1.257. Lát cắt giữ 4 lệnh + 1 nút ghim khi rê/focus hàng Gạch chân. Đóng cột dự kiến 49 / 939. |
| Menu ⋯ tài liệu | 76 / 1.802 → 70 điều khiển / 1.325 ký tự dự kiến | Nền F4 cột Tài liệu 65 / 1.257 + tối đa 5 mục. Hai lối mới thay phần lệnh ít dùng. Đóng cột dự kiến 49 / 925. |
| Cửa sổ lớn, bộ duyệt, tách, đổi tên | Chưa có lối tách/đổi tên → thêm 1 mục ở mỗi menu hiện hữu; A0/A5/A8 giữ nút gọi; Wiki +1 nút «Xem tất cả»; cột công cụ +1 mục trên mỗi menu | Modal A11 và khung A19 giữ ngân sách theo nguồn. Đích bấm lát cắt ≥24 px; kiểm mật độ toàn màn sau khi ghép. |
| A12 và F9 | Hàng Cấu hình → ma trận P8; 5 nút Chủ đề → 1 nút P6 khi đóng, 5 ô P9 khi mở; lớp 4 lựa chọn → 1 nút P6 có icon; lớp Timeline → 1 mắt cho mỗi lớp; hộp Công cụ nâng cao → +1 liên kết | P2 chỉ với nhóm 2–3. Các nút phụ không làm tăng mật độ trạng thái đóng ngoài mắt/lối mới. |

Số menu mới cộng nền F4 với 82 và 68 ký tự đo ở hai lát cắt Chromium, gồm nhãn và phím. Mỗi lát cắt có 5 đích, nhỏ nhất 34 px. Cả hai màn đầy đủ còn Dày do nền 65 điều khiển; lệnh ít dùng rời menu để hai trạng thái xuống dưới ngưỡng Ngợp. Nếu lối Xem tất cả đã hiện trong cùng trạng thái nền sau khi ghép, phải giữ trần 70 bằng cách chỉ hiện nó ở tab Wiki, giữ phép đo chuẩn ở tab danh sách Chương và đo một hàng F4 riêng cho tab Wiki. Mọi cỡ chữ của lát cắt theo token; F4 đo 12 cỡ cho toàn nền A0, vượt 4 ngoài phạm vi chỉnh menu. Hộp Công cụ nâng cao vốn 79 / 2.158; thêm liên kết duy nhất theo F9, bố cục và mật độ hộp nằm ngoài sửa nhỏ menu của phiếu. Đích lối vào cụt là 0 với danh mục/đích đã ghép. Màn tích hợp và Telex/VNI trên Windows cần đo ở phiếu dựng.

## 9 · Bảng đối chiếu dữ liệu

| Chữ, số hoặc trạng thái | Nguồn hiện có | Cần chốt |
|---|---|---|
| Tên lệnh, phím, điều kiện | 09 KHUNG-05, A0, T2/T4, §A6 và đích gốc. `cfg_scope_get` đọc khả dụng theo phạm vi; quyền Doc qua `ed_doc_open`. | Danh mục đọc chung, ánh xạ lệnh ngữ cảnh từ các menu động và giữ đường Ghim/Bỏ ghim cho lệnh đã chuyển. |
| Gần đây | `ed_resume_get` có Mở gần nhất; 16 § Quy tắc mở và quay lại phân biệt lịch sử viết/đọc. F9 đếm lượt dùng, là dữ liệu của trang Trợ giúp. | Cách lưu danh sách lệnh Gần đây qua phiên; mặc định hẹp là trạng thái phiên hiện tại, chỉ ghi nhận thành công. |
| Chương, hồ sơ và thẻ | `lib_chapter_list`, `lib_story_get`, `ver_list` và `search_query`; hồ sơ đọc theo 09 WIKI, tên, loại, bí danh. A3 F19, T4 Wiki có thẻ ở Truyện. | Đích dùng thẻ để lọc theo ngữ cảnh và hợp đồng đọc tên/phạm vi thẻ. Dùng Mở nhanh tên/số cho Chương. |
| Điểm viết và trạng thái cửa sổ | `ed_doc_open`, `ed_resume_get`, `ed_resume_set`, quy tắc Doc/revision/neo ở 16 và bố cục cục bộ tại L3. | Lưu tên tab tùy chỉnh và khôi phục khung Phụ tách qua phiên; chưa có hợp đồng riêng. |
| Trạng thái và khay | `search_status`, `vault_status`, `loi.toml`; số đã chọn tính từ tập chọn tại chỗ theo A11, tên bộ lọc đi cùng nguồn. | Số đếm từng chiều bộ duyệt, câu chữ cuối trong `vi.json` và ánh xạ lỗi Windows khi tách/ghép. |
| Chủ đề, ma trận, lớp | A1.1 và A12 P2/P6/P8/P9/F5; A1.2 §4 hàng 10, 16; `cfg_scope_get` cho giá trị khả dụng. | Chủ đề và lớp là trạng thái hiển thị theo nguồn; cách giữ lựa chọn lớp Timeline qua phiên chưa có trong nguồn đã tra. |

## Hàng cập nhật cho F1, F2, F4 và F5

Các hàng dưới đây dùng khi ghép vào canvas. Chúng ghi rõ phần đã có mẫu và phần còn chờ ghép.

| Bảng · neo | Hàng cập nhật |
|---|---|
| F1 §2, Soạn thảo → vùng viết | Thêm nhánh ⋯ tài liệu và hai phím Ctrl+P/Ctrl+Shift+P tới hai chế độ A11; Ctrl+K giữ nhánh Liên kết. Từ A11 và hộp Công cụ nâng cao nối Cài đặt › Trợ giúp › Thư viện chức năng. Từ Chủ thể A0/A5, Gắn với A8, Tài liệu › Wiki › Xem tất cả vào A11 §5. Từ ⋯ bảng vào dạng lớn, từ ⋯ Phụ vào A19 và Ghép về tab. Từ nhãn tab/⋯ tab vào Đổi tên. Giữ nét dự kiến tới lúc tích hợp. |
| F2 k5, k6, r6, s6; thêm hàng Đổi tên tab và Thư viện chức năng | k5 dùng 1 mở bằng phím, 2 qua ⋯, 2 kích hoạt chạy lệnh từ vùng viết. k6 tới dạng lớn 2 từ bảng, 3 từ ray, 1 từ nút gọi bộ duyệt; tách/ghép 2/1. r6 thêm đường Thư viện chức năng từ hộp (thêm 1), s6 giữ đích A10 theo phạm vi. Đổi tên tab 1 cử chỉ hoặc 2 qua ⋯; Thư viện chức năng 2 kích hoạt + gõ hoặc theo F9. |
| F4 write-tbmore, write-doc; thêm trạng thái khung tìm | Đánh dấu đích Dày 78 → ≤70, 76 → ≤70; ký tự mục 8, tách dự kiến và kết quả đo sau khi ghép. Khung tìm đích Thoáng. Giữ 65 / 1.257 làm nền chính của phép cộng. |
| F5 N7 và N8 | N7 chỉ tới «Tập trung 1» qua F11/Chế độ viết, «Hai cột» qua Bố cục; giữ «Hai trang giấy» là từ khóa cũ tìm thấy «Hai cột». N8 ghi 8 việc theo nhãn của phiếu: [Luồng] Bảng lệnh (§1), [Đặc tả] danh mục (§2), [Luồng] cửa sổ lớn/tách (§3), [Luồng] bộ duyệt (§4), [Sửa nhỏ] A12 (§5), [Luồng] đặt tên tab (§6), [Đặc tả] Thư viện chức năng (§7), [Sửa nhỏ] rút menu (§8). Các luồng giữ trạng thái Bảng riêng đến khi A0 ghép. Chốt # thẻ; bỏ câu hỏi # Chương và giữ Cỡ S, các chỉ số mục 8. |
