<!-- Sinh từ bang/A1-1-Nen-tang-chung.dc.html bằng tools/design_to_text.py; không sửa tay -->

Lilikan · A1.1 Nền tảng chung
A1.1 · Trang tổng · nền chung
## Một khung, một bộ token, một bộ điều khiển.
Đặc tả nền dùng cho mọi bảng: token màu theo chủ đề, navbar, thanh trạng thái, điều khiển trong Cài đặt và quy tắc thu gọn khối, thẻ. Artboard A0 bên cạnh là khung chuẩn chạy được; các mục khác ghép dần vào khung này và chỉ dùng token, lớp CSS ở đây. Quyết định đã chốt và thứ tự ghép nằm ở A1.2. Bản chữ kèm ví dụ: docs/phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md.
### 1 · Token màu theo chủ đề
Theo hệ thống lấy Sáng hoặc Tối theo Windows. Màu ở mọi màn phải đi qua token; cặp chữ / nền đã kiểm ≥ 4,5:1, viền điều khiển và vòng focus ≥ 3:1 ở cả 5 chủ đề.
TokenSángGiấy ấmNgàĐồng cỏTối
--bg
Nền app#F3F5F2#F4EFE3#FAF8F0#EEF2E8#19231F
--bg2
Nền phụ · thanh trạng thái, cột Cài đặt#E9EEE9#EFE9DB#F2F4EC#E4EEE3#141C18
--surface
Bề mặt điều khiển, thẻ#FFFFFF#FFFAEE#FFFCF4#FCFAF4#232F28
--paper
Giấy viết#FFFFFF#FFFAEE#FFFCF4#FCFAF4#232F28
--ink
Chữ chính#20302A#2C332A#26382C#24312B#E7EFE8
--muted
Chữ phụ ≥ 4,5:1#58655E#5C6558#5F6F62#56655C#A9B8AD
--ctl
Viền điều khiển ≥ 3:1#77857D#7A8274#7A887D#76857B#8C9C92
--accent
Nhấn, đang chọn#325F4B#3C624F#3E6B56#3E6B56#ABD2B8
--sel
Nền đang chọn#E3EAE4#E6E2D0#E9EEE5#DAE8DD#2D4034
--btn
Nút chính#233D32#233D32#233D32#24312B#ABD2B8
--rail
Navbar#233D32#233D32#233D32#F7F5EE#12231C
--railOn
Navbar · đang ởrgbargbargba#3E6B56rgba
--warn
Cảnh báo#8F5409#8F5409#8F5409#8F5409#E8C27A
--err
Lỗi (viền, biểu tượng)#A83A2A#A83A2A#A83A2A#A83A2A#F09A8A
--errText
Chữ lỗi#8A2A1D#8A2A1D#8A2A1D#8A2A1D#F4B3A6
--focus
Vòng focus + quầng halo#1D5FD0#1D5FD0#1D5FD0#1D5FD0#8DB8FF
### 2 · Navbar điều hướng
Cùng cấu trúc ở mọi chủ đề; Đồng cỏ dùng navbar sáng.
(logo)
(logo)Thư viện
Tìm
Viết
Cài đặt
(logo)
(logo)Thư viện
Tìm
Viết
Cài đặt
Từ trái: Gọn (Sáng) · Vừa (Giấy ấm) · Vừa (Đồng cỏ) · Lớn có nhãn (Tối). Mẫu nào cũng có Thư viện đang ở, Viết bị tắt vì chưa mở tài liệu.

| Thuộc tính | Quy tắc | Ghi chú |
|---|---|---|
| Thứ tự | Thư viện (icon là logo) · Tìm kiếm · Trở lại vùng viết · (khoảng trống) · Cài đặt | Từ 23/12 logo là nút Thư viện, không còn ô logo riêng: 28 px, ăn màu chữ của thanh như icon khác, hai chấm #C4764C, khi đang ở là #E0AE8A. Ý tưởng, Wiki, Timeline thêm sau Tìm kiếm khi mô-đun được giao; không thêm mục nào dưới Cài đặt. |
| Vị trí | Trái (mặc định), Phải, Trên, Dưới | Ngang: Thư viện (logo) ở đầu bên trái, Cài đặt sát mép phải. Thanh trạng thái giữ vị trí riêng. |
| Cỡ | Gọn 52 / nút 38 px · Vừa 64 / 44 px · Lớn 84 / 60 px có nhãn | Ngang cao bằng 86 % bề rộng dọc. Vùng bấm tối thiểu 38 px. |
| Trạng thái | Thường · Rê chuột (railHover) · Đang ở (railOn, aria-current="page") · Tắt (45 %, aria-disabled) | Không dùng gạch dưới hay chấm màu riêng; trạng thái đi theo thuộc tính ARIA. |
| Trở lại vùng viết | Nhãn ghi tài liệu đang mở; tắt khi chưa mở gì, bấm thì báo cách mở | Không phải nút “Soạn thảo” mở trang trống. |
| Phím | Ctrl+, mở Cài đặt; F6 đi qua navbar → nội dung → thanh trạng thái | Phím đổi được ở Cài đặt › Phím tắt. |

### 3 · Thanh trạng thái
Cao 30 px. Thứ tự cố định: Lưu → ngữ cảnh trang → (khoảng trống) → Sao lưu. Mỗi ô là nút dẫn tới nơi xử lý.
Đã lưu trên máy · 20:341.284 tiếngVI v2 · bản chínhSao lưu hôm nay 11:44
Đang lưu…1.284 tiếngVI v2 · bản chínhSao lưu hôm nay 11:44
Chưa lưu được · Thử lại1.284 tiếngSao lưu lỗi · ổ đích đầy
Mọi thay đổi đã lưu7 Truyện · 7 bản thảo độc lậpSao lưu hôm nay 11:44

| Ô | Hiện khi | Bấm vào |
|---|---|---|
| Lưu (luôn có, đầu thanh) | Vùng viết: Đã lưu · giờ / Đang lưu… / Chưa lưu được · Thử lại. Trang khác: Mọi thay đổi đã lưu | Lỗi: thử lại ngay. Còn lại: giải thích cách lưu |
| Số tiếng | Đang viết và bật trong Cài đặt (mặc định bật). Đơn vị theo Cài đặt › Soạn thảo | Cột công cụ › Kiểm tra |
| Phiên bản | Đang viết, mặc định bật | Cột công cụ › Phiên bản |
| Ngôn ngữ · Thời gian phiên | Đang viết, mặc định tắt | Phiên bản / Hoạt động |
| Ngữ cảnh trang | Thư viện: số Truyện và bản thảo · Tìm kiếm: giờ cập nhật chỉ mục · Cài đặt: số mục khác mặc định | Không bấm được |
| Sao lưu (cuối thanh) | Lần sao lưu gần nhất nếu bật; lỗi sao lưu luôn hiện dù tắt | Cài đặt › Dữ liệu › Kho và sao lưu |

Ba sắc thái không chỉ khác màu mà khác hình: chấm tròn đặc = ổn, vòng rỗng = đang chờ, ô vuông + chữ đậm = lỗi. Thanh ở Trên thì đổi viền xuống dưới; Ẩn thì trạng thái lưu vẫn ở đầu khung viết và lỗi sao lưu báo bằng thông báo.
### 4 · Điều khiển trong Cài đặt
Sáu loại điều khiển, không thêm loại mới. Danh sách thả xuống chỉ dùng khi quá 6 lựa chọn.
Chọn một trong 2–3 · seg
Trái
Phải
Trên
Chỉ cho 2–3 lựa chọn. Một khung viền ctl, các ô ngăn bằng vạch line; ô chọn tô kín accent, chữ onaccent, không đổi độ đậm, không viền riêng. Mục tắt mờ 45 % kèm lý do ở title.
Chọn một từ 4 lựa chọn · dd
Trên
Trái
Phải
Trên
Dưới
Quy tắc 01/12: mọi bộ chọn một từ 4 lựa chọn (hàng nút, hàng tab, thẻ có mô tả) dùng menu đổ xuống. Nút ghi giá trị hiện tại + dấu ⌄; menu neo dưới nút, mục đang chọn có ✓ và nền sel; chọn là đóng, Esc hoặc bấm ngoài cũng đóng. Trên 7 lựa chọn có ô lọc ở đầu menu. Số lựa chọn đổi theo dữ liệu thì tự đổi giữa seg và dd. Ngoại lệ 08/12: hàng mục lớn (nhóm Thư viện, mục của Truyện, Quyển) là điều hướng giữa các phần nên giữ hàng tab, cuộn ngang khi hẹp. 22/12 áp thêm cho mục con của một nhóm Cài đặt (Giao diện, Dữ liệu) và các mục của Tiến độ, Hành trình viết: hàng tab cao 44 px, chữ 14 px, mục đang mở gạch accent, không đổi sang dropdown dù có từ 4 mục. Kiểu xem của cùng một nội dung (Kiểu xem Timeline, Lưới hay Danh sách) vẫn là bộ chọn.
Bật / tắt · switch
Bật
Tắt
Ghi
Luôn có chữ Bật / Tắt bên cạnh, không chỉ dựa vào màu.
Số · stepper
−
18 px
+
Giá trị kèm đơn vị; chạm biên thì nút tắt.
Nhiều lựa chọn · checks
✓Số tiếng
Ngôn ngữ
Dùng khi các mục độc lập, ví dụ mục trên thanh trạng thái.
Nút
Lưu gói…
Mở thư mục
Xóa lịch sử…
Hủy
Mỗi vùng tối đa một nút chính. Nút xóa luôn qua hộp xác nhận.
Nhãn phạm vi và mốc
Cả ứng dụngCho Truyện mớiCần Timeline
“Trên máy này” là mặc định nên không gắn nhãn. Nhãn “Cần …” chỉ hiện ở mục phụ thuộc một mô-đun đang tắt (09, nguyên tắc 2, 4).
Giải phẫu một hàng cài đặt
Vị trí thanh điều hướngCả ứng dụng
Mô tả một câu: làm gì, áp ở đâu, có ngoại lệ gì.
Trên
↺
Vạch accent bên trái + nút ↺ chỉ khi khác mặc định; ↺ ghi giá trị mặc định ở title. Nhóm có thay đổi hiện số ở danh sách nhóm và nút “Đặt lại N mục” ở đầu nhóm.
### 5 · Khối, thẻ thu gọn được
Mọi khối có tiêu đề và mọi hàng thẻ đều tắt mở được để giải phóng không gian cho chủ thể chính của trang. Thu gọn không mất thông tin quan trọng: dòng còn lại vẫn báo số mục, thay đổi, lỗi.

| Quy tắc | Nội dung |
|---|---|
| Mọi khối có tiêu đề | Có nút ▾ ở đầu khối (bấm cả tiêu đề cũng được). Thu gọn chỉ còn một dòng: tên khối, số mục, dấu hiệu quan trọng (◆ có thay đổi, ! lỗi, số chưa xử lý). Không có khối nào chỉ đóng được bằng cách xóa. |
| Mọi hàng thẻ, chip | Hàng Arc, thẻ Wiki, chú giải màu, bộ lọc nhanh, gợi ý: ẩn được cả hàng; khi ẩn để lại một nút nhỏ “Thẻ · 3 đang lọc” để mở lại. Bộ lọc đang bật vẫn chạy khi hàng bị ẩn. |
| Khung bên | Khung chi tiết, Tại mốc, xem trước, cột lọc: đóng hoặc gập thành dải 36 px có icon; vùng chính giãn ra chiếm chỗ. |
| Đầu trang lớn | Đầu trang Truyện, Wiki, Hồ sơ (bìa, mô tả, số liệu): thu gọn thành một thanh tên + nút chính khi cuộn xuống, hoặc bằng nút; giữ chỗ cho chủ thể chính. |
| Bóng đổ | Thẻ, trang giấy và khung nằm trong bố cục chỉ có viền 1 px, không đổ bóng. Bóng dành cho lớp nổi (menu, dropdown, thông báo, thanh nổi, hộp thoại, cửa sổ tách), bìa Truyện, bìa Quyển, ảnh và kiểu trình bày Bàn nổi (A1.2 #120). |
| Danh sách | Danh sách có nội dung để đọc dùng khung «Danh sách và trang đọc»: cột 380–520 px bên trái, trang giấy bên phải. Dòng chỉ có số, tên, một dữ kiện và chấm trạng thái; nút và ⋯ chỉ ở trang đọc. Nhóm gập được thay cho nhiều ô lọc, cuộn liền, không phân trang. Bấm để xem, bấm đúp hoặc Enter để mở, ↑ ↓ chuyển mục. Dưới 860 px chỉ còn danh sách, chọn mục thì trang đọc thay chỗ (A1.2 #121). |
| Thu gọn tất cả | Trang có từ 4 khối trở lên có “Thu gọn tất cả / Mở tất cả”. Phím: Ctrl+Shift+[ thu gọn khối đang focus, Ctrl+Shift+] mở. |
| Nhớ trạng thái | Nhớ theo máy và theo nơi (trang Truyện khác trang Wiki); mỗi Truyện nhớ riêng. Đặt lại ở Cài đặt › Giao diện. Khối có lỗi mới hoặc dữ liệu cần xử lý tự mở lại một lần. |
| Mặc định theo chủ thể | Khối gần chủ thể chính mở sẵn; khối phụ (giải thích, số liệu tổng, gợi ý, ca kiểm) thu gọn sẵn khi màn thấp hơn 900 px hoặc khi đã mở trang trên 3 lần. |

#### Rà các bảng hiện có

| Bảng | Khối, thẻ | Đề xuất khi thu gọn · chủ thể chính được giữ | Hiện có |
|---|---|---|---|
| A0 · Thư viện Kệ | Các mục Truyện, Bản thảo, Wiki… | Đã có ▾ ở đầu mục. Thêm: nhớ theo máy, Thu gọn tất cả | Một phần |
| A0 · Trang Truyện | Đầu trang: bìa, thẻ, số liệu, mô tả | Gập thành thanh tên + Viết tiếp khi cuộn; danh sách Quyển, Chương là chủ thể chính | Chưa |
| A0 · Trang Truyện | Các Quyển | Mỗi Quyển gập được (đã có); mặc định chỉ mở Quyển đang viết | Một phần |
| A0 · Soạn thảo | Thanh định dạng, cột công cụ, khung phụ | Đã ẩn được (tập trung, đóng cột, đổi bố cục). Thêm: gập cột công cụ còn ray icon | Một phần |
| A0 · Tài liệu | Nhóm Quyển, nhóm loại Wiki, khối “Mở thành tab” | Mỗi nhóm gập được; khối Mở thành tab gập thành một nút ⇱ | Chưa |
| A0 · Thư viện › Wiki | Hàng thẻ, khu Quản lý thẻ, Gợi ý | Hàng thẻ ẩn được (để lại nút Thẻ · n); Gợi ý gập sẵn | Chưa |
| A0 · Timeline | Hàng Arc, chú giải màu, ghi chú dưới Chữ T, khung chi tiết | Hàng Arc, chú giải ẩn được; ghi chú gập sẵn; khung chi tiết gập thành dải | Chưa |
| A0 · Wiki × Timeline | Thanh công cụ 2 dòng, khung Tại Ch.N, 8 mục Một chủ thể | 8 mục đã gập được. Thêm: thanh công cụ còn một dòng, khung Tại Ch.N gập thành dải | Một phần |
| A0 · Chi tiết Wiki | Đầu trang, mốc, ghim, thẻ, các mục hồ sơ | Đầu trang gập khi cuộn; mỗi mục hồ sơ gập được như A9 | Chưa |
| A5 | Băng thông báo, khung Tại mốc, nhóm chủ thể ở lớp Trạng thái | Băng thông báo gập còn một dòng; mỗi chủ thể (các thuộc tính) gập được; khung Tại mốc gập thành dải | Một phần |
| A7 | Các bước, mục hồ sơ (Thông tin, Sở hữu, Mệnh đề, Xuất hiện) | Mỗi mục hồ sơ gập được; bước đã xong gập còn tóm tắt | Chưa |
| A8 | Làn mệnh đề, Lượt, Thêm lượt, Kiểm lỗi, thẻ trường hợp | Làn gập còn mệnh đề đang chọn; Lượt tắt gom thành một dòng; Thêm lượt, Kiểm lỗi gập được; khung lọc đã ẩn được | Một phần |
| A9 | Thẻ mục hồ sơ, thanh mốc, gợi ý | Đã có ẩn, sắp xếp, hiện thêm; thanh công cụ dính trên | Có |
| A10 | Bước 3 Tinh chỉnh, nhóm gói | Bước 3 đã gập khi tạo Truyện. Thêm: nhóm gói, mô-đun gập được | Một phần |
| A11 | Cột lọc, khung xem trước trong cửa sổ lớn | Cột lọc gập thành dải icon, xem trước ẩn được để danh sách rộng hơn | Chưa |
| A6 | Gợi ý theo Chương | Mỗi Chương gập còn số gợi ý; gợi ý đã xử lý gom một dòng | Chưa |

### 6 · Tình huống chung
Cách hiện dùng cho mọi màn. Các bảng A20–A28 chỉ ghi thêm phần khác hoặc rõ hơn cho màn của mình.

| Tình huống | Hiện thế nào | Mã |
|---|---|---|
| Trống lần đầu | Một câu nói chưa có gì, một câu giải thích, một nút làm tiếp. Không hiện bộ lọc. | — |
| Đang tải | 3–5 hàng chờ; giữ tiêu đề cột và thanh công cụ; có aria-busy. | — |
| Không khớp lọc | «Không có mục khớp bộ lọc.» và nút Bỏ lọc. Trong danh sách chọn: «Không có lựa chọn khớp». | — |
| Nhiều dữ liệu | 24 mục mỗi trang (12, 24, 48). Danh sách chọn từ 8 mục có ô lọc. | — |
| Kho chỉ đọc | Dải «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.» Nút ghi, sửa, xóa mờ đi; vẫn mở menu và đọc. | vault.read_only |
| Kho đang bận | «Kho đang bận. Thử lại sau giây lát.» và Thử lại tại chỗ. Chưa có gì bị đổi. | db.busy |
| Kho bị khóa | Thay nội dung bằng «Kho đang bị một chương trình khác giữ.» và Mở lại kho. | vault.locked |
| Công cụ đang tắt | Ẩn lệnh của công cụ, giữ dữ liệu trong kho; một dòng chỉ chỗ bật lại ở Công cụ và kiểm tra. | module.off |
| Dữ liệu đổi khi hộp đang mở | Dải «… đã đổi» và Xem trước lại; nút chính mờ tới khi xem lại; không ghi dở. | conflict.stale |

