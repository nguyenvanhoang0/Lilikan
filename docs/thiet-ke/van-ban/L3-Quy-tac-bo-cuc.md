<!-- Sinh từ bang/L3-Quy-tac-bo-cuc.dc.html bằng tools/thiet_ke_sang_van_ban.py; không sửa tay -->

Lilikan · Quy tắc bố cục
Bố cục và thiết lập · đề xuất
## Người viết sắp xếp không gian.
## Lilikan giữ một bản chính, một quyền sửa.
Thanh điều hướng và thanh trạng thái đặt được ở bất kỳ cạnh nào và đổi cỡ. Soạn thảo mở nhiều tab như IDE, mỗi tab tối đa ba khung với bố cục riêng. Dù có bao nhiêu tab, cả không gian sáng tác chỉ có một bản thảo chính và một khung giữ quyền sửa, đúng hợp đồng “một quyền sửa” của đặc tả 09.
### 1 · Vị trí thanh
Bốn vị trí điều hướng, ba lựa chọn cho thanh trạng thái. Năm tổ hợp hay gặp:
Mặc định · điều hướng trái, trạng thái dưới
Điều hướng phải (người thuận tay trái, màn rộng)
Điều hướng trên, kiểu thanh menu
Điều hướng dưới, trạng thái trên
Trạng thái ẩn, chỉ hiện khi có lỗi
Điều hướng chiếm cạnh ngoài cùng; thanh trạng thái nằm sát vùng làm việc. Khi cùng ở một cạnh, điều hướng ở ngoài, trạng thái ở trong.
Cột công cụ Studio luôn ở phía đối diện điều hướng dọc. Điều hướng phải thì cột công cụ sang trái.
Chế độ Tập trung ẩn điều hướng ở mọi vị trí; trạng thái lưu và lỗi vẫn hiện như đã quy định.
Dưới 840 px: điều hướng dọc tự chuyển Gọn, điều hướng ngang gộp mục ít dùng vào nút “Thêm”. Lựa chọn của người dùng được giữ để dùng lại khi cửa sổ rộng ra.
Nhãn chú giải hiện khi rê chuột và khi focus bằng phím, ở phía hướng vào vùng làm việc.
Mọi thay đổi áp dụng ngay, lưu theo máy (P10.1), có nút Khôi phục mặc định.
### 2 · Kích thước
Nút bấm không nhỏ hơn 40 px ở mọi cỡ.

| Thanh | Gọn | Vừa (mặc định) | Rộng |
|---|---|---|---|
| Điều hướng dọc (trái/phải) | 56 px · chỉ biểu tượng, nút 40 px | 72 px · biểu tượng 22 px, nút 48 px | 200 px · biểu tượng + nhãn |
| Điều hướng ngang (trên/dưới) | 44 px · chỉ biểu tượng | 52 px · biểu tượng | 56 px · biểu tượng + nhãn |
| Trạng thái | 26 px · chữ 11,5 px | 34 px · chữ 12,5 px | — |
| Cột công cụ Studio | 240 px | 280 px | 360 px · kéo tự do 240–420 px |

### 3 · Thanh trạng thái
Người dùng chọn mục; trạng thái lưu không tắt được.

| Mục | Nội dung | Bật / tắt |
|---|---|---|
| Trạng thái lưu | Đang sửa · Đang lưu · Đã lưu trên máy · Chưa lưu được, kèm Thử lại | Luôn hiện, kể cả khi ẩn thanh |
| Quyền sửa | Khung nào đang giữ quyền sửa, ở tab nào | Mặc định bật khi có nhiều khung |
| Số tiếng / số từ | Theo ngôn ngữ của Doc đang focus | Mặc định bật |
| Số ký tự | Doc đang focus | Mặc định tắt |
| Vị trí đoạn | Đoạn n / tổng, hoặc tên cảnh khi có | Mặc định bật |
| Ngôn ngữ tài liệu | BCP 47 của Doc hoặc đoạn đang focus; bấm để đổi | Mặc định bật |
| Bản chính | Doc đang là bản thảo chính và tab chứa nó | Mặc định bật khi có hơn một tab |
| Sao lưu, chỉ mục | Chỉ hiện khi đang chạy hoặc lỗi | Tự động |

### 4 · Vai trò khung
Chính, Phụ và Tài liệu là vai trò của khung; quyền sửa là thuộc tính riêng và chỉ một khung giữ ở mỗi thời điểm. Mặc định quyền sửa đi cùng bản chính.

| Năng lực | Chính | Phụ | Tài liệu |
|---|---|---|---|
| Nội dung được mở | Bản thảo (Doc, Chương, phiên bản) | Bản thảo khác, phiên bản cũ, bản dịch | Wiki, Timeline, Ý tưởng, ghi chú, tư liệu, kết quả tìm |
| Số lượng | Tối đa 1 trong cả không gian sáng tác, qua mọi tab và cửa sổ | Không giới hạn, mỗi tab tối đa 3 khung | Không giới hạn |
| Quyền sửa mặc định | Có | Không · nhận được bằng “Sửa ở đây” | Không · sửa ở trang của mô-đun sở hữu |
| Đích Viết tiếp | Có | Chỉ khi lần sửa đã lưu gần nhất ở đây | Không |
| Đếm cho Hành trình viết | Có | Có, khi đang giữ quyền sửa | Không |
| Tìm–thay, hoàn tác | Áp lên khung đang focus và có quyền sửa | Như Chính khi giữ quyền sửa; tìm chỉ đọc khi không | Tìm chỉ đọc |
| Nhận mở nhanh (⇥) | Không | Có thể · tối đa 1 khung mỗi tab | Có thể · tối đa 1 khung mỗi tab |
| Đổi vai trò | “Đặt làm chính” ở khung khác sẽ đổi khung này thành Phụ | “Đặt làm chính” | Không đổi được · mở bản thảo nếu cần sửa |

### 5 · Đổi vai trò, đổi chỗ, đóng
Mọi thao tác đổi quyền sửa đều chốt bộ gõ và lưu thành công trước; lỗi thì không chuyển.

| Thao tác | Điều kiện | Hệ quả |
|---|---|---|
| Đặt làm chính · cùng tab | Khung là bản thảo | Lưu bản chính cũ → đổi thành Phụ → khung này thành Chính và nhận quyền sửa. Không cần hộp thoại. |
| Đặt làm chính · khác tab | Bản chính đang ở tab khác | Hộp thoại nêu tên bản và tab hiện tại. Lưu và chuyển; tab cũ giữ bản đó ở vai trò Phụ. |
| Sửa ở đây | Khung bản thảo không giữ quyền sửa | Chốt IME, lưu khung đang sửa thành công rồi mới chuyển. Lỗi lưu thì giữ nguyên và báo ở khung cũ. Vai trò không đổi. |
| Đổi chỗ (⇆) | Có từ 2 khung | Đổi vị trí trong bố cục. Không đổi vai trò, quyền sửa hay lịch sử khung. |
| Đổi bố cục | Bất kỳ | Giữ thứ tự khung. Bố cục ít ô hơn thì khung thừa thu vào tab con của ô cuối, không đóng. |
| Kéo khung sang tab khác | Tab đích còn ô trống hoặc nhận thêm tab con | Khung mang theo vai trò, vị trí đọc và lịch sử; bản chính vẫn là duy nhất. |
| Đóng khung Chính | Bất kỳ | Lưu rồi đóng. Không còn bản chính; Viết tiếp mở lại đúng bản và vị trí đã lưu. |
| Đóng tab có bản chính | Bất kỳ | Hộp thoại xác nhận, lưu rồi đóng; như đóng khung Chính. |

### 6 · Tab soạn thảo
Giống tab của IDE, nhưng tôn trọng bản chính duy nhất.
Tab viết chứa bản chính (★). Tab tra cứu / đối chiếu chỉ có Phụ và Tài liệu, ví dụ VI v1 + EN v1 + Wiki thuật ngữ, hoặc Timeline + Ý tưởng.
Mỗi tab có bố cục, tỷ lệ khung, khung nhận mở nhanh và lịch sử riêng. Tab giữ quyền sửa có chấm xanh.
Tab thuộc một không gian sáng tác (một Truyện hoặc Thư viện). Tab của Truyện khác ghi tên Truyện trên nhãn và có quyền sửa riêng của Truyện đó.
Ctrl+T tab mới · Ctrl+W đóng tab · Ctrl+Tab / Ctrl+Shift+Tab chuyển tab · Ctrl+1…9 tới tab thứ n · Ctrl+\ đổi bố cục kế tiếp.
Đóng app lưu các tab, bố cục và vị trí theo máy; mở lại khôi phục đúng. Gói phục hồi không mang tab, vì đây là trạng thái máy.
Nhiều tab hơn chỗ: các tab cuối gộp vào nút ⌄ có tìm nhanh. Nhãn tab dài cắt giữa, chú giải hiện đủ tên.
### 7 · Bố cục trong tab
Năm bố cục; ngưỡng theo hồ sơ giao diện §6, cần thử ở DPI 100–200 %.

| Bố cục | Tỷ lệ đầu | ≥ 1.180 px | 840–1.179 px · < 840 px |
|---|---|---|---|
| Một khung | 1 | Văn bản canh giữa, rộng 620–740 px | Như nhau |
| Hai cột | 60 : 40 | Khung chính ≥ 560 px, khung phụ ≥ 320 px | Còn đủ thì giữ; thiếu thì khung phụ thành tab con · một khung |
| Ba cột | 2 : 1 : 1 | Chỉ khi mỗi khung phụ ≥ 320 px | Hai khung hiện, khung thứ ba thành tab con · một khung |
| Một lớn, hai chồng | 60 : 40, phải chia đôi dọc | Dùng cho viết + tra cứu | Hai khung phụ gộp thành tab con · một khung |
| Hai trên, một dưới | Trên 1 : 1, dưới 40 % | Dùng cho đối chiếu + ghi chú | Như Hai cột · một khung |

Kéo khe giữa các khung để đổi tỷ lệ; giới hạn bởi độ rộng tối thiểu. Khe nhận focus, dùng ← → (↑ ↓ khi chia dọc) bước 5 %, Home khôi phục tỷ lệ đầu.
Nhấp đúp vào khe đưa về tỷ lệ mặc định của bố cục.
F6 đi qua các vùng: điều hướng → tab → khung 1 → khung 2 → khung 3 → cột công cụ → thanh trạng thái.
### 8 · Chủ đề
Màu kiểm tương phản 4,5 : 1 cho chữ, 3 : 1 cho viền điều khiển.

| Chủ đề | Dùng khi | Ghi chú |
|---|---|---|
| Theo hệ thống | Mặc định (§8) | Theo Sáng/Tối của Windows, đổi ngay khi hệ thống đổi. Ngà, Đồng cỏ, Giấy ấm là lựa chọn của tác giả |
| Sáng | Danh sách, thiết lập, ban ngày | Nền trung tính #F3F5F2 |
| Ngà · Altair 2.4 | Tùy chọn · viết lâu | Nền #faf8f0, giấy #fffcf4, ray #233d32. Chữ phụ sẫm lại #5f6f62 (mẫu #7b897c chỉ 3,6 : 1) |
| Đồng cỏ · Altair Soạn thảo | Hợp kiểu Bàn nổi | Nền chuyển #E4EEE3 → #F2EFE0, nhấn #3E6B56 (chữ trắng 6,1 : 1). Chữ phụ #56655C; #7C8A81 chỉ để trang trí |
| Giấy ấm | Viết lâu, bản Lilikan cũ | Không họa tiết sau chữ; giấy kẻ chỉ khi chọn |
| Tối | Viết đêm | Giữ phân cấp nền, chọn và focus; không dùng màu trạng thái đơn độc |
| Tương phản Windows | Người cần tương phản cao | Dùng màu hệ thống cho mọi điều khiển; viền focus luôn hiện |
| Mặt giấy riêng | Muốn giao diện tối nhưng giấy sáng | “Theo chủ đề” hoặc “Luôn giấy ấm” cho vùng viết |

### 9 · Ngôn ngữ app
Ba thiết lập độc lập, như hồ sơ giao diện §8.

| Thiết lập | Phạm vi | Hành vi khi đổi |
|---|---|---|
| Ngôn ngữ giao diện | Menu, nút, thông báo, trợ giúp, nhãn phím · V1: Tiếng Việt, English, Theo hệ thống | Áp dụng ngay, giữ Doc, con trỏ, vùng chọn, vị trí cuộn và các tab |
| Ngôn ngữ tài liệu | Từng Doc, từng đoạn khi có · BCP 47 | Không đổi khi đổi giao diện. Bộ đếm và kiểm tra theo ngôn ngữ của khung đang focus |
| Vùng và định dạng | Ngày, số, giờ, đơn vị | Không sửa chữ hay ngày tác giả nhập |
| Phông | Giao diện / vùng viết / dự phòng theo hệ chữ | Khai báo lang ở giao diện và ở từng khung |

### 8b · Kiểu trình bày
Lấy bố cục tờ giấy của hai mẫu Altair làm tùy chọn. Chủ đề quyết định màu, kiểu quyết định hình khối; mọi tổ hợp đều dùng được.

| Kiểu | Lấy từ | Đặc điểm |
|---|---|---|
| Trang giấy | Altair 2.4.1 | Mỗi khung là một tờ giấy bo 3 px trên bàn, bóng rất nhẹ. Dòng meta in hoa giãn .21em có gạch nhấn ấm 23 px; tiêu đề serif 35/32 px; phụ đề nghiêng ghi vai trò và quyền sửa; chân trang Georgia nghiêng “Lilikan · Chương” và số trang. Khe kéo là viên 5 × 44 px giữa các tờ, màu đạt 3 : 1. Đề xuất làm kiểu mặc định của vùng viết; vẫn cuộn dọc như mẫu V1 |
| Bàn nổi | Altair Soạn thảo | Điều hướng, đầu trang, tab và công cụ là các thẻ nổi bo 12–16 px, nền mờ 88 %; giấy bo 6 px; trạng thái thành viên ở giữa đáy. Cần 1.280 px trở lên |
| Phẳng | Lilikan hiện hành | Thanh liền, khung có dải đầu chứa vai trò và thao tác. Gọn nhất; tự áp dụng ở chế độ Tương phản Windows và dưới 1.024 px |

### 8c · Tùy chọn giấy
Cài đặt › Giao diện và thanh công cụ của tab.
Giấy kẻ dòng · thử · preset còn chờ khóa mốc (hồ sơ giao diện §1, §6). Đường kẻ khớp line-height của khung, tắt mặc định, chỉ trên bản thảo.
Đường lề sổ · một vạch dọc màu ấm 30 % ở mép trái tờ giấy; thuần trang trí, không chiếm chỗ chữ.
Vị trí chương · “12 / 31 chương” ở chân trang. Không hiện số trang vì V1 chưa phân trang (§6: số trang chỉ khi có cách phân trang).
Ba tùy chọn và Kiểu trình bày là dữ liệu máy, giống vị trí thanh. Không đổi nội dung, không vào bản xuất. Tương phản Windows tắt giấy kẻ, lề sổ, bóng.
Thao tác khung ở kiểu Trang giấy/Bàn nổi nằm góc phải trên tờ giấy (liên kết gạch chân, nút ⇥ ⇆ ×); khung giữ quyền sửa có viền nhấn 2 px quanh tờ.
### 10 · Phím tắt
Đề xuất thử; kiểm xung đột với bộ gõ Telex/VNI.

| Phím | Lệnh |
|---|---|
| Ctrl+T · Ctrl+W | Tab mới · đóng tab (lưu trước) |
| Ctrl+Tab · Ctrl+1…9 | Chuyển tab · tới tab thứ n |
| Ctrl+\ | Bố cục kế tiếp của tab |
| Ctrl+Shift+M | Đặt khung đang focus làm chính |
| Ctrl+Shift+E | Sửa ở khung đang focus (chuyển quyền sửa) |
| F6 · Shift+F6 | Vùng kế · vùng trước |
| Ctrl+, | Mở Cài đặt › Giao diện |

### 11 · Cần cập nhật tài liệu
Tab và bố cục là phần mới so với hồ sơ hiện hành.

| Tài liệu | Cần cập nhật |
|---|---|
| Hồ sơ giao diện §5–6 | Thêm tab soạn thảo, 5 bố cục, vai trò Tài liệu, bản chính duy nhất qua tab, vị trí và cỡ thanh do người dùng chọn |
| 16 · Bản đồ trang §4 | “Khung phụ trong Studio” và “Cửa sổ phụ”: tab là cách thứ ba chia sẻ một quyền sửa của cùng không gian |
| 09 · Soạn thảo §2 | Quy tắc nhận mở nhanh: tối đa 1 khung mỗi tab (thay cho mỗi không gian) |
| 10 · Dữ liệu cần lưu | Trạng thái tab, bố cục, tỷ lệ, vị trí thanh, kiểu trình bày, tùy chọn giấy: dữ liệu máy, không vào gói phục hồi |
| Hồ sơ giao diện §7 (chủ đề) | Thêm hai chủ đề Ngà và Đồng cỏ với mã màu đã sẫm lại cho chữ và viền điều khiển; giữ Theo hệ thống làm mặc định, đề xuất Trang giấy làm kiểu trình bày mặc định |

