# Lilikan · Đặc tả các màn đã chốt và ma trận thiết kế các mục lớn

- **Tạo lúc** 2026-11-23 21:10 (UTC+07:00)
- **Ảnh hưởng đến** [Bản đồ trang 16](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) về P01–P10 và đường mở theo phạm vi. [Đặc tả 8 mô-đun 09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) về Soạn thảo, Wiki, Timeline, Kiểm tra và Tiến độ. [Yêu cầu soạn thảo 03](../hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md) về các chế độ viết, thanh định dạng và ca nghiệm thu. [Kế hoạch 15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), [Dữ liệu 10](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) và [Lưu trữ 17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) là nguồn đối chiếu phạm vi giao và hợp đồng dữ liệu.
- **Bản sửa của** [Đặc tả các màn đã chốt và ma trận mục lớn, bản 23/11](https://chatgpt.com/library?file_id=libfile_55da6e78a76881918815d9cd7912d6fd&account_id=personal).

**Cập nhật đối chiếu** 2026-11-23 22:07 (UTC+07:00).

**Trạng thái:** đặc tả phát triển, lần đối chiếu đầu tại commit [`1b3f341`](https://github.com/nguyenvanhoang0/Lilikan/commit/1b3f341a43836b461a1323272ba7dd8d0be688ae). **Đã chốt trên canvas** ghi nhận một quyết định thiết kế. **Trong A0** ghi nhận vị trí ghép theo bản nguồn. **Phạm vi giao** lấy từ kế hoạch/mô-đun hiện hành. Các điểm cần quyết định nằm ở §6.

## 1. Phạm vi giao và khung chung

### 1.1. Mốc giao

| Mốc | Nội dung liên quan đến đặc tả màn |
|---|---|
| **Windows V1 · Bước 0–6** | P01 Thư viện, P02 Truyện, P03 Quyển, P04 một khung, P08 tìm văn bản ngoại tuyến, P10 cài đặt nền. Viết tiếp, tổ chức Doc/Chapter, lưu/phục hồi, xuất Markdown và sao lưu theo phạm vi Truyện hoặc mục Thư viện |
| **Bước 7A–7C** | Ý tưởng, Wiki nền và Timeline theo thứ tự kể |
| **Bước 8–10** | Khung phụ và liên kết, Hành trình viết/Tiến độ, Ngôn ngữ & đối chiếu |
| **Bước 11–12** | Mốc thế giới, Wiki theo hiệu lực, tiết lộ, nhánh và tiện ích mở rộng như AI. Gói Toàn Thư viện và danh mục Ảnh theo mốc khả dụng riêng |

Căn cứ [kế hoạch mô-đun 15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md#4-thứ-tự-phát-triển-thành-các-bước-có-thể-nghiệm-thu) và [bản đồ 16](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md#6-phạm-vi-vỏ-và-ca-kiểm-điều-hướng).

### 1.2. Thành phần chung

[A1](Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md) mô tả các thành phần dùng chung. Bảng dưới ghi phần cần dùng để đọc đặc tả màn.

| Thành phần | Quy tắc đã chốt |
|---|---|
| Vỏ app | Cao bằng khung nhìn, tối thiểu 620 px. Navbar và thanh trạng thái đứng yên. Mỗi trang có một vùng cuộn chính, cuối vùng chừa khoảng trắng chừng 1/3 màn. Riêng Soạn thảo có hai vùng cuộn song song: trang viết và cột công cụ |
| Navbar | 4 mục: Thư viện · Tìm kiếm · Trở lại vùng viết · Cài đặt. Vị trí trái (mặc định), phải, trên hoặc dưới. Cỡ Gọn · Vừa · Lớn · Rộng. “Trở lại vùng viết” ghi tên tài liệu đang mở · chưa mở gì thì tắt và báo cách mở |
| Thanh trạng thái | Ô Lưu luôn ở đầu, ô Sao lưu ở cuối · lỗi sao lưu luôn hiện. Các ô Số tiếng, Phiên bản, Ngôn ngữ, Thời gian phiên bật tắt được. Ba sắc thái khác cả hình lẫn màu: chấm đặc = ổn, vòng rỗng = đang chờ, ô vuông + chữ đậm = lỗi |
| Chủ đề | Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối, hoặc Theo hệ thống (lấy Sáng/Tối của Windows). Màu chỉ đi qua token |
| Trạng thái chọn | Dùng thuộc tính ARIA theo loại điều khiển, xem A1.1. Chọn không đổi độ đậm chữ. Ô đang chọn tô màu nhấn, không lồng viền trong viền |
| Thu gọn | Khối có tiêu đề hoặc hàng thẻ dùng dạng thu gọn một dòng, có số mục và dấu hiệu ◆ có đổi, ! lỗi. Trang có từ 4 khối có Thu gọn tất cả. Mục tiêu là nhớ theo máy và theo nơi. F-01 ghi nhận phần còn thiếu ở Thư viện. |
| Sửa tại chỗ | Bấm vào tên hoặc mô tả để sửa. Enter lưu, Esc bỏ. Mô tả xuống dòng bằng Shift+Enter. Trường trống hiện chữ gợi ý, không viền đôi |
| Thông báo | Hiện ở chân màn, có Hoàn tác khi lệnh hoàn tác được |
| Bộ chọn | Hàng nhanh có tối đa 4 mục dùng nhiều và nút “+ n … khác”. Ô lọc hỗ trợ khớp không dấu. Dùng menu cho danh sách ngắn, cửa sổ lọc cho danh sách lớn hoặc cần xem trước. Ngưỡng số lượng thử ở A11 (§4). |

## 2. Các màn thuộc nền Windows V1 và phần mở rộng của từng màn

### 2.1. P01 · Thư viện

| Phần | Đặc tả |
|---|---|
| Mục đích | Viết tiếp, tạo mới, duyệt mọi mục theo Truyện hoặc độc lập |
| Vào từ | Navbar › Thư viện. Lối quay lại từ mọi trang |
| Bố cục Kệ (mặc định) | Đầu trang có **Tạo Truyện**, **Tạo nháp** (Ctrl+N) và menu ⋯ cho nhập, phục hồi và sao lưu theo phạm vi. Tiếp theo là **Viết tiếp**, kệ Truyện và hàng tab ngang dính đầu vùng cuộn. Kệ có lối nhanh **Bản thảo độc lập** trong thiết kế A0. Mỗi nhóm có “Xem tất cả ›”. Lệnh **Sao lưu/Phục hồi Toàn Thư viện** hiện khi bản giao hỗ trợ gói này. |
| Hai phạm vi | Bốn nhóm **Truyện · Wiki · Timeline · Ý tưởng** và chế độ **Tất cả** dùng hai phạm vi **Theo truyện / Độc lập**. Theo truyện bắt đầu bằng chọn Truyện và giữ Truyện khi chuyển nhóm. Bản thảo độc lập là mục trong nhóm Truyện. Timeline dùng chung xuất hiện ở Độc lập và vẫn giữ nguồn/quyền. **Ảnh** thuộc Tư liệu, có thể có lối tắt riêng trên Kệ khi giao danh mục ảnh. Tất cả tổng hợp loại được phép xem theo phạm vi. |
| Danh sách đầy đủ | Mở từ “Xem tất cả ›”. Gồm ô tìm, Sắp xếp, kiểu xem Danh sách/Lưới, chip lọc nhanh, **Bộ lọc nâng cao** gập sẵn, phân trang 10/20/50 mục, “← Tất cả truyện” |
| Sắp xếp theo mục | **Mở gần nhất** chỉ có ở danh sách bản thảo, tính lần mở ở khung chính; mở lại bản thảo thì mở lại các khung phụ đã mở cùng nó, đúng bố cục, và hàng ghi “mở lại kèm n khung phụ” (chốt 24/11). **Truyện:** Sửa gần nhất · Tên A–Z · Tạo mới nhất · **Chương:** thêm Mở gần nhất, Thứ tự kể, Số tiếng · **Wiki:** Tên · Sửa gần nhất · Số nơi dùng · **Timeline:** Thứ tự kể · Tên · Sửa gần nhất · **Ý tưởng:** Mới nhất · Tên · **Ảnh:** Mới nhất · Tên · Dung lượng · **Tất cả:** thêm Loại |
| Lọc nhanh theo mục | **Truyện:** Trạng thái (Đang viết, Hoàn thành, Tạm dừng, Nháp), Ngôn ngữ · **Chương:** Trạng thái theo các nhãn Truyện đang dùng (xem dòng Nhãn trạng thái Chương ở §2.2) và Bản thảo, Quyển, Bản dịch · **Wiki:** Loại hồ sơ, Nguồn (Riêng / Dùng chung) · **Timeline:** Cảnh / Sự kiện, Đã có mốc / Chưa phân bổ · **Ý tưởng:** Chưa sử dụng / Đã dùng, Nhãn · **Ảnh:** Loại ảnh, Định dạng, Đã gắn / Chưa gắn |
| Kiểu xem | Tự động: Lưới cho chọn Truyện và Ảnh, Danh sách cho mục khác. Người dùng đổi được |
| Bấm mục | Truyện mở P02. Bản thảo và Chương mở Soạn thảo. Ý tưởng mở trong Studio khi đã hỗ trợ. Hồ sơ Wiki mở P06 từ Kệ, Truyện/Quyển hoặc danh sách. Trong Studio, cột Wiki mở hồ sơ ở khung tham chiếu theo khả năng bản giao. Timeline mở tại chỗ, có **Mở thành tab Soạn thảo** khi khả dụng. Menu chuột phải chứa các lệnh phụ. |
| Duyệt nhanh | A0 hiện mới có cho Chương; Wiki ở P06 và Ý tưởng còn ở V-23. Duyệt trước/sau cùng loại **Chương, Wiki hoặc Ý tưởng** theo phạm vi, truy vấn, bộ lọc và thứ tự của danh sách nguồn, kể cả qua trang. Chương và Ý tưởng duyệt ở Studio khi hỗ trợ. Hồ sơ mở từ danh sách ngoài Studio duyệt ở P06 theo cùng ngữ cảnh. **Về danh sách** (Alt+← theo thiết kế) khôi phục trang, mục và bộ lọc. Tắt lệnh ở biên. Đọc tham chiếu giữ điểm Viết tiếp. Thẻ duyệt Ý tưởng (Giữ, Để sau, Bỏ qua) dùng hàng đợi riêng. Chuyển mục khi đang sửa cần chốt IME và lưu thành công. |
| Thể loại, bộ công cụ | Popover thể loại gợi ý gói với **Thêm vào bộ công cụ** hoặc **Để sau**. Áp dụng qua xác nhận. Trước khi giao, chốt với chính sách lời nhắc trong hồ sơ cấu hình, xem BS-07 (§6). Chip Bộ công cụ hiện Cách viết + gói. |
| Trạng thái | Kho trống: hướng dẫn Tạo Truyện, Tạo nháp, Nhập. Nhóm chưa giao ở nền V1 thì ẩn khỏi hàng tab |
| Cài đặt | **Cài đặt › Giao diện › Thư viện:** Bố cục (Kệ / Nhóm theo tab) · Biểu tượng mục (Icon / Chữ cái đầu) · Mục bên dưới Kệ (Tab ngang / Xếp dọc) · Khối Viết tiếp (Gọn / Nổi bật) · Bìa (Băng ngang / Gáy sách) · Chọn Truyện (Thẻ / Dải chip) · Bảng chi tiết (Tắt / Bên phải) · Nhãn nhóm · Kiểu xem mặc định · Số mục mỗi trang. Ô “Bộ trình bày” đặt nhanh cả nhóm theo Gọn hoặc Tủ sách |
| Nguồn | P01, Main, M01, M01n, M03b · A1.2 quyết định 12–16, 31, 64 |

### 2.2. P02 · Trang Truyện

| Phần | Đặc tả |
|---|---|
| Mục đích | Một chỗ cho mọi thứ thuộc một Truyện |
| Vào từ | Bấm Truyện ở Thư viện, đường dẫn từ Soạn thảo hoặc luồng **Tạo Truyện** của A0 dự kiến mở ngay vào ô tên. |
| Đầu trang | Bìa mặc định theo màu, lệnh đổi ảnh khi đã giao · tên (sửa tại chỗ, trống thì ghi “Đặt tên truyện”) · thẻ thể loại + nút thêm · chip Bộ công cụ · số Quyển · Chương · tiếng · Wiki · mô tả (sửa tại chỗ, “Thêm mô tả”) · giới thiệu có Xem thêm · nút **Viết tiếp truyện này**, **Tạo nháp trong Truyện**, ⋯ |
| Menu ⋯ | Sửa tên · Sửa mô tả · Đổi ảnh bìa… · **Thêm Quyển (trống)** · **Gom Chương vào Quyển…** (khi có Chương ngoài Quyển) · **Nhãn trạng thái Chương…** · Xuất gói Truyện… · Phục hồi Truyện… · Bộ công cụ… |
| Thân trang | Hàng tab Quyển (mở sẵn · Quyển quá 10 Chương thì có “Hiện thêm n chương”) · mỗi Quyển có “Mở trang Quyển ›”, “+ Chương cuối Quyển” · Chương ngoài Quyển · **Bản thảo · chưa thành Chương** (có Tạo Chương…) · Wiki · Timeline · Ý tưởng · Tư liệu/Ảnh khi đã giao |
| Truyện mới | “Truyện mới, chưa có Chương…”, kèm nút **+ Chương 1** và **+ Quyển**. Chưa chia Quyển thì Chương hiện thành danh sách phẳng |
| Tạo tức thì | Thiết kế A0 đề xuất mở ngay Truyện/Quyển vừa tạo và cho sửa tên. Tạo Chương là lệnh riêng với đích rõ ràng. Nếu tạo Chương trống và mở ngay Studio, ghi Chapter, vị trí và Doc rỗng trong cùng lệnh. Tạo Chương từ Bản thảo dùng lại Doc và lịch sử. Số hiện hành lấy từ thứ tự kể và phạm vi đánh số. Số/tựa lúc đăng giữ theo lần đăng. Quy tắc đánh số liên tục/theo Quyển và ngoại lệ còn ở BS-04. |
| Quyển đầu | Đã chốt 24/11. Truyện gồm Chương trong Quyển, Chương ngoài Quyển và Bản thảo chưa thành Chương. **Thêm Quyển** luôn tạo Quyển trống và không dời Chương nào; khi đó các Chương đã có nằm ở Chương ngoài Quyển. **Gom Chương vào Quyển…** là lệnh riêng: tác giả chọn từng Chương (ngoại truyện bỏ chọn sẵn, Bản thảo không có trong danh sách), chọn Quyển đích hoặc Quyển mới, xem trước và đánh số lại theo thứ tự kể. Bản đầy đủ dùng giao dịch dời nhóm, có neo chịu ảnh hưởng và hoàn tác cả lượt. |
| Nhãn trạng thái Chương | Đã chốt 24/11. Một bộ 6 nhãn trên hai trục. **Đang viết:** Dự kiến (có trong kế hoạch hoặc Timeline, chưa có chữ), Đang viết. **Tác giả xác nhận:** Xong nháp, Đã biên tập, Sẵn sàng đăng (theo đích), Đã đăng (ghi từ lần đăng, không đặt tay). Tác giả bật nhãn dùng theo Truyện ở ⋯ › Nhãn trạng thái Chương, thường chỉ 2–3 nhãn; mặc định Dự kiến · Đang viết · Xong nháp. Quyển dùng bộ nhãn của Truyện. Chương ở trạng thái của nhãn đang tắt hiện theo nhãn bật gần nhất phía trước trên trục xác nhận; dữ kiện xác nhận vẫn giữ nguyên. Bộ lọc Trạng thái chỉ hiện nhãn đang dùng và thêm Bản thảo. |
| Dời Chương | Nền hỗ trợ dời từng mục theo hợp đồng repo. Lối thao tác giữa Quyển và dời nhóm cần ghép và nghiệm thu theo phạm vi giao. |
| Cài đặt | Mục bên dưới: Tab ngang / Xếp dọc |
| Còn | Đầu trang gập khi cuộn (F-02), chọn ảnh bìa, Tạo Chương từ bản thảo, hộp Chuyển Chương sang Quyển khác (đã có lối ở menu P03), mặc định nhãn trạng thái cho Truyện mới trong Cài đặt › Dữ liệu |
| Nguồn | A0 · A1.2 quyết định 32, 61–62 · yêu cầu 22–24/11 |

### 2.3. P03 · Trang Quyển

| Phần | Đặc tả |
|---|---|
| Mục đích | Như trang Truyện, thu hẹp trong một Quyển |
| Vào từ | “Mở trang Quyển ›” · Thêm Quyển (mở ngay, ô tên đang sửa) |
| Bố cục | Đầu trang theo P02. A0 đề xuất bìa và thẻ thể loại mặc định kế thừa Truyện, có giá trị riêng khi tác giả sửa. Tên gợi ý “Quyển N”, mô tả và chip Bộ công cụ (“Kế thừa Truyện · …” hoặc “Khác Truyện · …”). Thân trang có danh sách Chương, Bản thảo trong Quyển, **Viết tiếp Quyển này** và **+ Chương**. Khi đã giao, thêm Dàn ý/Tư liệu, Wiki, Ý tưởng, Timeline, Wiki × Timeline và Tiến độ theo phạm vi Quyển. |
| Phạm vi | Quyển thuộc Truyện cha và có thể bắt đầu bằng nháp hoặc dàn ý mà chưa có Chương. Công cụ và trạng thái của Quyển có phạm vi riêng. Đọc nguồn dùng chung của Truyện cha theo quyền và chính sách hiệu lực. |
| Menu ⋯ | Sửa tên Quyển · Sửa mô tả · Đổi ảnh bìa Quyển… · ← Quyển trước / Quyển sau → (hoặc Thêm Quyển sau) · Chuyển Chương sang Quyển khác… · Xuất gói Quyển… · Bộ công cụ của Quyển… · Nhãn trạng thái Chương… (dùng chung với Truyện) |
| Quay lại | “← tên Truyện” |
| Nguồn | A0 · yêu cầu 23–24/11 |

### 2.4. P04 · Soạn thảo

**Phạm vi.** V1 có một khung viết, giữ luồng viết/đọc, tìm–thay trong Doc, lưu, phục hồi và xuất Markdown. Khung phụ từ Bước 8, đối chiếu bản dịch từ Bước 10. Các bố cục nhiều khung và tab toàn không gian là phần thiết kế theo khả năng được giao.

#### Thanh tab và bố cục

| Phần | Đặc tả |
|---|---|
| Tab | Nhiều tab. Tab viết có ★ cho tài liệu chính. Menu **+** gồm Tab soạn thảo mới và nhóm “Toàn không gian · ” với 5 lối tắt khi đủ điều kiện: Timeline Quyển / cả Truyện, Wiki × Timeline Quyển / cả Truyện, Mệnh đề. Tab đã mở thì ghi “Đã mở · bấm để chuyển tới” và chuyển sang đó, không mở trùng |
| 5 bố cục | Một khung · Hai cột · Ba cột · Một lớn, hai chồng · Hai trên, một dưới. Đổi bằng ô bố cục trên thanh tab hoặc Ctrl+\\ |
| Khung | Tối đa 3 khung mỗi tab (1 chính + 2 phụ) khi đã giao, thêm một khung phụ trước. Thu cửa sổ hoặc đổi bố cục có thể chuyển khung thừa vào tab con, giữ đích đọc. **Cả không gian sáng tác có tối đa một quyền sửa qua mọi tab và cửa sổ**. Khung phụ mặc định chỉ đọc. **Nhận quyền sửa** (Ctrl+Shift+E) kiểm quyền ghi, chốt IME và lưu thành công ở khung đang sửa trước khi chuyển. Khi ẩn khung đang sửa, lưu rồi trả quyền cho khung hợp lệ đã sửa ngay trước đó nếu còn hiển thị. Nếu lưu lỗi, giữ khung và nội dung. **Đặt làm chính** (Ctrl+Shift+M) đổi vai trò khung. Đặt **bản chính** của Doc là lệnh riêng. |
| Tab toàn không gian | Che thanh định dạng, khung và ray, giữ thanh tab, đầu trang và thanh trạng thái. Với Timeline/Wiki × Timeline, dùng lại tab của cùng công cụ và cùng phạm vi Truyện/Quyển. Mở Chương từ đó vào tab viết, giữ kiểu xem và Chương đã chọn ở tab nguồn. |
| Cài đặt | **Cài đặt › Giao diện › Soạn thảo: tab, khung, cột** gồm: bố cục cho tab mới · nơi mở bản thảo phụ · nơi mở Timeline (tab toàn không gian / khung phụ) · thao tác đầu khung (luôn hiện / khi rê hoặc focus) · khôi phục tab · tỷ lệ khung · bố cục đã lưu · số khung và bản chính |

#### Đầu khung viết

Đầu khung viết gồm:

- Đường dẫn Truyện › Quyển › Chương.
- Tên tài liệu, sửa tại chỗ.
- Nhãn phiên bản, có menu “Viết bản này” và “Đặt làm bản chính”.
- Trạng thái lưu.
- **Chế độ viết**:
  - Bình thường: đủ navbar, thanh định dạng, cột công cụ, thanh trạng thái.
  - Đơn giản: thanh định dạng gọn, thu cột công cụ nhưng giữ ray.
  - Tập trung 1 (F11): ẩn navbar và đầu trang.
  - Tập trung 2: chỉ còn vùng chữ, thanh trạng thái và nút Thoát.
  - Esc thoát hai chế độ Tập trung.

Vùng viết hiện đúng Doc, nhánh và phiên bản đang thao tác. Khi đổi chế độ, giữ revision, con trỏ/vùng chọn và vị trí cuộn. Lối thoát và trạng thái lưu/lỗi vẫn truy cập được. **Xuất Markdown** mở từ lệnh ngữ cảnh của Doc trong Studio.

#### Thanh định dạng, thanh nổi, tìm–thay

| Phần | Đặc tả |
|---|---|
| Thanh định dạng | Hoàn tác · Làm lại · Kiểu đoạn · Đậm · Nghiêng · tối đa 4 lệnh ghim (đứng sau Nghiêng) · Chèn (ký hiệu, gõ `:sao:`) · Thêm › Định dạng (có Liên kết) · Đặt lại ghim. Không có Xuất ở thanh này |
| Thanh nổi (khi chọn chữ) | Đậm · Nghiêng · Ngoặc \| Ghi chú · Wiki · Cảnh. Cảnh chỉ có ở mức Nâng cao |
| Tìm–thay | Ctrl+F tìm, Ctrl+H thay trong Doc đang thao tác. Có Phân biệt hoa thường, Cả từ, kết quả trước/sau (Shift+Enter / Enter), Thay, Thay tất cả (hoàn tác cả lượt), Esc đóng |
| Cài đặt | **Cài đặt › Soạn thảo › Vùng viết:** kiểu trình bày, phông, cỡ chữ 14–26 px (mặc định 18), giãn dòng, chiều rộng dòng, giấy kẻ, lề sổ, chế độ viết khi mở, mặt giấy (Theo chủ đề / Luôn giấy ấm) · **Quy ước biên tập:** kiểu ngoặc kép, tự đổi ngoặc thẳng, tự đổi “...” thành “…”, kiểm chính tả, đơn vị đếm, mục tiêu mỗi chương |

#### Cột công cụ (ray)

Ray đứng phía đối diện navbar dọc. Thu hoặc giãn bằng Ctrl+Shift+L. Độ rộng 240 / 280 / 360 px. Thứ tự và mục ẩn trên ray lưu trên máy · kéo trên ray cũng đổi được thứ tự.

| Mục ray | Nội dung |
|---|---|
| **Tài liệu** | 3 thẻ: **Truyện** (Quyển → Chương, Chương ngoài Quyển, Nháp · ⊟ mở ở khung phụ) · **Wiki** (nhóm theo loại · bấm thì mở hồ sơ ở khung phụ) · **Timeline** (cảnh của Chương đang viết). Khối “Mở thành tab toàn không gian” có 5 lối tắt như menu + |
| **Cảnh** (Timeline cột) | Khối cao theo số đoạn của cảnh. Dấu + giữa hai khối tạo cảnh dự kiến. Bấm khối thì tô các đoạn trên trang. ‹ › đổi Chương mà không đổi khung viết. “+ Tạo cảnh từ các đoạn này”. Mở được Timeline toàn không gian |
| **Wiki** theo thẻ | Chương này / Toàn truyện · lọc theo thẻ · ứng viên trong chương chờ xác nhận · Quản lý thẻ (Nhân vật, Địa điểm, Vật phẩm, Thuật ngữ, Sự kiện, Tổ chức, Bí mật · thẻ mặc định chỉ ẩn hoặc đổi màu được) · “Xem theo mốc ⇱” mở Wiki × Timeline |
| **Phiên bản** | Danh sách phiên bản · Tạo phiên bản… · Đặt làm bản chính · Viết bản này |
| **Kiểm tra** | Tiếng, câu, đoạn, từ lặp, câu dài, **Thành phần văn bản** (tỷ lệ hội thoại, suy nghĩ, thông tin, khác và độ phủ). Người dùng tự xếp thứ tự các mục kiểm tra. Thống kê gộp vào đây |
| **Ghi chú** | Ghi chú theo đoạn, gắn vào vùng chọn, Cần xử lý / Đã xong |
| **Thêm công cụ** | Thứ tự và ẩn mục trên ray, Đặt lại thứ tự, danh sách công cụ có ở đợt sau: Ý tưởng cạnh bản văn (Bước 8), Hành trình viết (Bước 9), Ngôn ngữ và đối chiếu (Bước 10), Tiện ích AI |

#### Công cụ nâng cao (Ctrl+Shift+P)

Hộp lớn gồm 9 thẻ. Mỗi thẻ ghi mức đang dùng và việc có thêm ở mức Nâng cao. Hộp có nút đoạn Cơ bản / Nâng cao để **xem trước** mà không đổi gì · muốn bật thật thì đi qua **Công cụ và kiểm tra** của Truyện hoặc Quyển đang làm.

| Thẻ | Cơ bản | Nâng cao |
|---|---|---|
| Dàn ý và cảnh | Cột cảnh, cảnh dự kiến | Gắn đoạn vào cảnh, tách cảnh từ vùng chọn, mốc Timeline |
| Wiki tham chiếu | Hồ sơ theo thẻ, ứng viên | Neo theo đoạn, khớp gần đúng, Cần gắn lại |
| Bản thảo phụ | Mở thay khung chính, giữ đường quay lại | Tối đa 2 khung phụ khi đã giao, mặc định chỉ đọc. Có thể xin quyền sửa. Tối đa một khung phụ nhận mở nhanh và mỗi khung có lịch sử đọc riêng |
| Ghi chú | Theo đoạn, cần xử lý/đã xong | Lọc theo Quyển, cả Truyện · chuyển thành ý tưởng |
| Kiểm tra và thống kê | Tiếng, câu, đoạn, từ lặp, câu dài. Tỷ lệ thành phần văn bản và độ phủ theo nhãn gán tay và bộ ký hiệu A14 (chốt 24/11: chức năng Cơ bản) | Gợi ý vai trò tự động theo ngôn ngữ, rà theo Wiki và Timeline |
| Phiên bản | Phiên bản lớn, bản chính, khôi phục sau xem trước | Mốc theo phiên và các bước còn lưu |
| Tìm–thay | Trong Doc đang thao tác, hoàn tác cả lượt | Khớp gần đúng, không dấu và d/đ trong tìm–thay khi đã giao, có xem trước khi thay hàng loạt. Tìm không dấu ở P08 thuộc luồng riêng của V1 |
| Đối chiếu bản dịch | Mở hai bản từ Bước 10 | Liên kết cảnh, Cần rà, gói bối cảnh theo dữ liệu và khả năng đã giao |
| Tiện ích AI | Tắt | Chat ở khung phụ, đề xuất có xem trước |

**Trạng thái của Soạn thảo:**

- Chưa mở tài liệu: “Chưa có tài liệu đang mở”, kèm lối về Thư viện hoặc Tạo nháp.
- Khung trống: “mở một tài liệu vào đây”.
- Bản thảo độc lập chưa có Timeline liên quan: báo thiếu ngữ cảnh, kèm lối mở Timeline độc lập nếu khả năng này đã có.

**Nguồn:** M02, T1–T4, L2, L3, A0 · A1.2 quyết định 20–22, 27–30, 33, 47–48, 54, 60, 63.

### 2.5. P08 · Tìm kiếm

**Phạm vi giao:** Windows V1, Bước 6. **Tình trạng thiết kế:** A0 mới có khung chờ và trạng thái chỉ mục, màn đầy đủ thuộc M06 (V-19).

| Phần | Yêu cầu của bản giao |
|---|---|
| Vào từ | Navbar › Tìm kiếm hoặc Ctrl+Shift+F. Chọn phạm vi toàn kho hoặc ngữ cảnh Truyện/Quyển/Doc theo lối vào được hỗ trợ |
| Tìm | Tìm tiêu đề và nội dung đã lưu ngoại tuyến, mặc định có dấu, có tùy chọn không dấu |
| Kết quả | Hiện phạm vi, nhóm nguồn, đoạn trích và đích đứng sau kết quả. Mở đúng bản và đoạn. Khi quay lại giữ truy vấn, bộ lọc và vị trí danh sách |
| Trạng thái | Chưa tìm, không có kết quả, chỉ mục đang cập nhật, nguồn đã đổi hoặc neo mất hiệu lực. Khi neo cũ không còn hợp lệ, báo và mở đích an toàn theo hợp đồng điều hướng |
| Sau nền | Thêm kết quả Wiki, Ý tưởng hoặc Timeline khi đủ nguồn. Lọc sâu theo mô-đun, quan hệ, mốc hoặc khoảng sau khi có hợp đồng ngữ cảnh. Tìm–thay trong Doc tiếp tục ở P04 |

Căn cứ [bản đồ 16 · P08](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md#p07--timeline-và-p08--tìm-kiếm), [kế hoạch 15 · Bước 6](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md#4-thứ-tự-phát-triển-thành-các-bước-có-thể-nghiệm-thu) và [dữ liệu 10 · DLK-22](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md#4-vận-hành-tìm-kiếm-và-dữ-liệu-đo).

### 2.6. P10 · Cài đặt

| Nhóm | Tab con hoặc khối |
|---|---|
| Giao diện | Chung (ngôn ngữ và vùng, chủ đề, chuyển động) · Thanh điều hướng và trạng thái · Soạn thảo: tab, khung, cột · Thư viện (gồm Timeline của một Truyện) |
| Soạn thảo | Xem trước · Vùng viết · Lưu · Quy ước biên tập |
| Phím tắt | Danh mục, lọc, đổi phím, cảnh báo phím dễ trùng. Phím do bộ gõ (Telex, VNI, IME Đông Á) đang dùng luôn được ưu tiên |
| Dữ liệu | Mặc định cho Truyện mới · Kho và sao lưu · Hoạt động trên máy · Chỉ mục tìm kiếm |
| Trợ giúp | Phiên bản, chẩn đoán. Lilikan chạy ngoại tuyến |
| Chung | Ô tìm trong Cài đặt. Nhãn phạm vi chỉ hiện khi khác mặc định. Trong bản thiết kế, mục của đợt sau ghi “Có từ Bước …”. Tùy chọn cục bộ và cấu hình Truyện/Quyển theo đúng phạm vi hiệu lực |

**Danh mục phím:**

| Nhóm | Phím |
|---|---|
| Viết | Ctrl+N tạo nháp · Ctrl+S lưu · Ctrl+Z hoàn tác · F11 tập trung |
| Định dạng | Ctrl+B · Ctrl+I · Xóa định dạng |
| Điều hướng | Ctrl+F · Ctrl+H · Ctrl+P mở nhanh · F6 / Shift+F6 qua các vùng · Ctrl+, Cài đặt · Ctrl+Shift+F tìm toàn kho |
| Công cụ | Ctrl+Shift+P Công cụ nâng cao · Ctrl+Shift+L thu/giãn cột · Ghi ý nhanh · Ghi chú cho vùng chọn |
| Tab và khung | Ctrl+T · Ctrl+W · Ctrl+Tab · Ctrl+1…9 · Ctrl+\\ · Ctrl+Shift+M · Ctrl+Shift+E · Mở Timeline toàn không gian |
| Thu gọn | Ctrl+Shift+[ thu khối đang focus · Ctrl+Shift+] mở |

Cài đặt **Hoạt động trên máy** cho bật/tắt ghi hoạt động theo phạm vi và đọc lịch sử theo quyền. Tắt theo dõi khép phiên ghi cá nhân. Tiến độ Chương và sao lưu vẫn đi qua lõi dự án và lưu trữ.

## 3. Các màn sau nền Windows V1

### 3.1. P05 · Ý tưởng và Tư liệu/Ảnh

- **Ý tưởng:** danh sách ở Kệ, Truyện và Quyển. Bước 7A giao tạo, sửa, tag, vòng đời và liên kết theo đích. Bước 8 thêm lối mở cạnh bản văn và liên kết liên mô-đun. Duyệt ý sang Wiki đi qua xác nhận. M03 còn phần thiết kế và ghép V-03, V-18.
- **Tư liệu/Ảnh:** ảnh nhúng trong editor theo phạm vi của yêu cầu soạn thảo. Danh mục Ảnh của A0 là luồng riêng, có lưới, bộ lọc định dạng và nơi gắn. Chọn ảnh, lưu quan hệ và sửa trong danh mục còn cần chốt theo BS-23.

### 3.2. P06 · Chi tiết Wiki

| Phần | Đặc tả |
|---|---|
| Vào từ | Bấm hồ sơ trong Kệ, Truyện/Quyển hoặc danh sách mở trang P06, giữ ngữ cảnh để Duyệt nhanh và quay lại. Từ Studio, lối tham chiếu mở ở khung nhận khi đã giao khung phụ, hoặc mở đọc trong khung chính và giữ đường quay lại. |
| Trang | Thanh công cụ dính trên cùng, thu còn một dòng khi cuộn: tên, thanh mốc (đánh dấu mốc có thay đổi), gõ nhanh `/ tên trường + giá trị`, bố cục, màu, số dòng, Sắp xếp. Phím / J K E P V Esc |
| 8 mục lớn | Tổng quan · Tình trạng tại mốc · Chỉ số và năng lực · Tính cách và động cơ · Quan hệ · Ai biết gì · Hành trình và dấu vết · Nguồn và ghi chú. Mục không áp dụng thì mờ, mục trống thì ẩn |
| Thẻ | Lưới đều (mặc định), Cột so le, Pinterest, Danh sách. Mỗi thẻ hiện 5 / 8 dòng / tất cả, có “Hiện thêm”. Màu theo mục lớn, một màu hoặc tắt. Sắp xếp: ‹ › đổi chỗ, rộng 1/2/3, đổi màu, ẩn (có danh sách “Đang ẩn”). Mẫu: Viết truyện · Chỉ số LitRPG · Tối giản · Đầy đủ. Lưu cho mọi hồ sơ cùng loại hoặc riêng một hồ sơ |
| Sửa | Bấm giá trị để sửa bằng gợi ý của Wiki. Khi ghi theo thời gian, hiện mốc đích và kiểm đủ dữ liệu trước khi áp dụng. Nhận đề xuất Duyệt Wiki trong hồ sơ và hoàn tác từng thay đổi. Chế độ tác giả xem trước có thể làm mờ thông tin chưa tiết lộ. Chế độ Độc giả và luồng chia sẻ phải lọc dữ kiện theo phạm vi. |
| Khung phụ | Dạng phẳng, bố trí Ở cảnh này → Đã ghim → mục lớn có icon. Hồ sơ dài có thể tách Hồ sơ / Ai biết gì và dòng thay đổi qua hai khung phụ khi bố cục và số khung cho phép. Nếu thiếu chỗ, dùng tab con hoặc Trang hồ sơ ↗. Giữ quy tắc một quyền sửa. |
| Cài đặt | Kiểu hồ sơ Hiện đại (mặc định) / Cổ điển |
| Còn | Sửa tại chỗ và sắp xếp thẻ ở A0 (V-14) · đầu trang và mục gập (F-09) |
| Nguồn | A9 · A1.2 quyết định 40, 42–46 |

### 3.3. P07 · Timeline

| Phần | Đặc tả |
|---|---|
| Vào từ | Thư viện › Timeline (mục dùng chung ở Độc lập), Truyện/Quyển hoặc ray Cảnh. Lối tab hoặc khung phụ hoạt động khi khả năng tương ứng đã giao. |
| Thanh kiểu xem | Danh sách mục · **Cây** (B, mở từng cấp, mặc định) · **Chữ T** (C, trục ngang, thả cảnh xuống) · **Lưới** (E, Chương × nhân vật/địa điểm) · **Ngang** (A) · **Làn** (D, theo nhân vật). Ngang và Làn cần Timeline Nâng cao: vẫn hiện nhưng tắt kèm lý do. Tab toàn không gian không có Danh sách mục |
| Trục | Thứ tự kể ở Bước 7C. Có thể lập cảnh khi chưa có Chương và phân bổ từng phần. Cảnh qua hai Chương giữ một Scene ID với các phần/neo riêng. Thời gian thế giới ở Bước 11, dời theo lệnh riêng. |
| Tô màu theo | Loại cảnh · Tiến độ · Phiên bản chính · Cần xử lý · Nhân vật · Địa điểm · Bản dịch (từ Bước 10) · POV (Nâng cao). Chú giải bấm vào để lọc |
| Lọc | Arc · Chỉ Chương quan trọng · Cảnh dự kiến và Chưa phân bổ |
| Khung chi tiết | Dính phía trên, cuộn cùng danh sách. Gồm Loại cảnh, Địa điểm (có icon), Wiki trong cảnh (chip người), Cảnh trong Chương, Bản chính, Ghi chú chưa xử lý · “Mở ở khung phụ” |
| Icon | Cảnh mang icon theo loại · Chương có sự kiện quan trọng có ★. Tắt icon thì về chữ cái đầu hoặc chấm |
| Cài đặt | **Cài đặt › Giao diện › Thư viện › Timeline của một Truyện:** kiểu xem khi mở, tô màu mặc định, nút to cho Chương quan trọng, Arc chồng lấn, cảnh dự kiến và Chưa phân bổ |
| Nguồn | M05, M05b, M05c · A1.2 quyết định 23–25, 29–30, 55 |

Khi dời cảnh có ràng buộc, hiển thị phần bị chạm và đích trước khi áp dụng. Dời vị trí kể có thể thay thời điểm độc giả biết. Mốc xảy ra trong thế giới dùng dữ liệu Timeline riêng. Phân biệt **Có mặt**, **Được nhắc** và **Tham gia sự kiện**.

### 3.4. Wiki × Timeline

| Phần | Đặc tả |
|---|---|
| Vào từ | Cột Wiki “Xem theo mốc ⇱”, trang Chi tiết Wiki, menu +, ray Tài liệu. Có bản cả Truyện và bản theo Quyển |
| Bảng | Hàng là chủ thể Wiki, cột là Chương trong thứ tự kể (↺ cho hồi tưởng). Thanh công cụ đứng yên, hàng Chương và khung **Tại Ch.N** dính phía trên. Dải hiệu lực dùng mốc thế giới đã chốt khi tra theo thời gian. Nếu Chương có nhiều phần cảnh/mốc, chọn phần và mốc cần tra. Khi thiếu hoặc mơ hồ, hiện **Chưa xác định**. |
| Lớp | **Trạng thái** (góc nhìn Sự thật / Độc giả, có “Xem toàn bộ theo mốc”) · **Quan hệ** · **Người biết** (theo mệnh đề) · **Một chủ thể** (8 mục gập được: Chỉ số, Trạng thái, Tài sản, Quan hệ, Mệnh đề, Điều … tin, Người khác tin về …, Xuất hiện · ◆ ở mốc có đổi khi thu gọn) |
| Thao tác | Bấm tên chủ thể thì mở hồ sơ ở khung phụ của tab viết. Bấm dòng mệnh đề thì sang lớp Người biết. Bấm tài sản hay niềm tin thì chuyển sang chủ thể đó |
| Ba cấu hình | **Đủ** khi đã giao hiệu lực theo thời gian. **Timeline Cơ bản:** duyệt căn cứ theo Chương, neo tạm thuộc thứ tự kể. **Wiki Cơ bản:** Có mặt / Được nhắc. Cấu hình rút gọn chưa đủ dữ liệu thời gian chỉ hiển thị căn cứ hoặc phần đã xác nhận. |
| Còn | Lọc cột theo Quyển, nối mức Wiki/Timeline trong Cài đặt (V-10) |
| Nguồn | A5 · A1.2 quyết định 35, 46, 52–53 |

**Góc nhìn Độc giả.** Lớp tiết lộ xét vị trí kể đến đoạn/phần cảnh đã xác nhận. Lệnh **Xem toàn bộ theo mốc** thuộc chế độ tác giả. Tìm kiếm và gói xuất giới hạn lọc trước khi tạo dữ kiện hiển thị, nhãn, bí danh, đoạn trích, gợi ý và số kết quả. Dùng duyệt đích danh nếu thiếu mốc cho gói giới hạn.

### 3.5. P09 · Hành trình viết và lối vào Tiến độ

Theo Bước 9, mở từ Thư viện hoặc tóm tắt Truyện/Quyển khi đã bật theo dõi. P09 đọc phiên, cột mốc và tiến độ để tổng hợp. Tác giả sửa tiến độ và ghi lần đăng ở **Tiến độ** của P02/P03 hoặc **Phiên bản và tiến độ** trong P04. Mỗi lần ghi giữ đúng Chương, nhánh, ngôn ngữ, mốc và đích khi áp dụng. Trạng thái công việc gồm **Xong nháp**, **Đã biên tập**, **Sẵn sàng đăng**. **Đã đăng** đọc từ lần đăng đã xác nhận. Tắt P09 vẫn mở được lệnh tiến độ đã giao.

## 4. Bảng thiết kế riêng và lộ trình ghép

Tình trạng dưới đây theo bản canvas nguồn. Một số bảng đã có quyết định riêng, một số đã hiện một phần ở A0. Các mã V theo dõi phần cần ghép hoặc hoàn thiện.

| Bảng | Màn | Đặc tả chính | Ghép vào A0 ở |
|---|---|---|---|
| **A13** · Phiên bản và nhánh | Bản đồ phiên bản của một Chương | Mỗi hàng là một phiên bản, chấm là mốc. Nhãn “chính” / “chính · tự động”, lý do giữ mốc, Ghim mốc. Thao tác: Tạo v6, Đặt làm bản chính, Viết ở bản này, Rẽ nhánh từ mốc này. Gọi tên thống nhất: [nhánh ·] ngôn ngữ + số + tên | Ray Phiên bản dạng bản đồ, nhãn đầu trang (V-01) |
| | Đã đăng ở đâu | Mỗi đích một hàng: bản đã đăng, Có bản cập nhật chờ đăng (bản mới đã xác nhận Sẵn sàng đăng ở cùng đích), Chưa gắn bản · Gắn bản… | Ray Phiên bản, trang Truyện |
| | Cập nhật bản dịch | Hai cách: từ bản dịch cũ (so nguồn theo đoạn) hoặc dịch lại từ bản gốc mới nhất | Bước 10 |
| | Nhánh truyện | Trục dọc theo Chương. Hộp Tạo nhánh: điểm rẽ (cuối Chương / trong Chương tại mốc), phạm vi, phần sau điểm rẽ (kế hoạch / chép / không mang). Đổi Chính thống ↔ Giả định. Không gộp tự động | Ray Phiên bản, Timeline |
| | Luồng mở | 6 lối mở. Kiểm lần lượt nhánh → điểm cục bộ → đích → vị trí · bước nào không qua thì rơi về lối dự phòng | Viết tiếp, Thư viện |
| | Cốt truyện lựa chọn | Cấp cảnh (visual novel, cờ, đoạn có điều kiện, chơi thử, Kiểm tra). Cấp Chương có hai dạng: Dạng 1 (đường vòng, chọn thứ tự, nhắc lại) và Dạng 2 (tuyến, kết thúc, gộp khi hồ sơ hai bên khớp; yếu tố đã biến mất tính là khớp; mọi dòng khác nhau, trạng thái hồ sơ hay mệnh đề, do tác giả sửa hoặc cho qua nếu không ảnh hưởng cốt truyện; lịch sử giữ riêng theo tuyến; chốt 24/11, xem BS-19) | Timeline, Kiểm tra (V-08) |
| **A14** · Bộ định dạng vai trò | Bộ ký hiệu → vai trò | 11 ký hiệu, 4 bộ có sẵn. Ngoặc kép chấm điểm (câu thoại / trong câu / chưa chắc, có **Ghi nhớ**). Vai trò tự đặt. Xem trước tỉ lệ và độ phủ | Cài đặt › Soạn thảo · Kiểm tra (V-06) |
| **A10** · Bộ công cụ | Trang chọn bộ | Cách viết + gói + tự chỉnh + mức kiểm tra. Bên phải là tóm tắt. Truyện đã có dữ liệu thì xem trước Bật/Tắt | Một phần trong A0 (V-05) |
| **A8** · Mệnh đề | Danh sách mệnh đề, làn, lượt | Thẻ trạng thái (Tất cả, Đang hoạt động, Gợi ý đóng, Cần xem, Đã đóng, Chưa bắt đầu). Lọc theo yếu tố tham gia. Lượt có Ngụ ý. Điểm kết thúc theo R21–R25 | Trang Wiki, ray Tài liệu (V-13) |
| **A7** · Duyệt Wiki sau Chương | Luồng 6 bước | Xuất hiện theo cảnh → Hồ sơ mới → Cập nhật → Mệnh đề dùng chung → Điều giấu, manh mối → Ghi một lượt | Ray Wiki (V-12) |
| **A6** · Gợi ý Wiki tự động | Mô phỏng | 4 mức gợi ý (A–D), theo lô, có căn cứ, không tự ghi | A5, ray Wiki (V-11) |
| **A11** · Cửa sổ | Bộ dạng cửa sổ, Bảng lệnh | Ngưỡng đề xuất để thử: Menu đổ xuống (≤ 7 mục ổn định) · Popover có lọc (8–29) · Cửa sổ vừa 480 px (30–150) · Cửa sổ lớn 1080 × 680 (Wiki, ảnh). Bảng lệnh Ctrl+K (`>` lệnh, `@` hồ sơ) | Bộ chọn A0/A5/A8 (V-15) |
| **A12** · Bộ chọn, bộ lọc | 19 mẫu | Nút đoạn có icon, thẻ lựa chọn có mô tả, “Nhãn: giá trị ▾”, câu hệ quả, thanh nấc, ma trận hai chiều, ô màu, bậc thang phạm vi, công tắc có mô tả | V-16 |
| **A4** · Icon gắn mục | 106 icon, 9 nhóm | Gán theo từ khóa đầu tiên trong tên rồi theo thẻ · đổi ở bảng chọn F24 | Một phần (V-17) |
| **A3** · Biểu mẫu | Quy tắc biểu mẫu còn dùng | F01/F02 (tạo Truyện, Quyển) được thay bằng mẫu tạo tức thì trên A0 (C-01 của canvas). Việc đổi nhãn trên canvas theo C-01. Hợp đồng tạo nghiệp vụ cần chốt theo BS-01 | — |

## 5. Ma trận thiết kế các mục lớn

Ba bảng dùng cùng 15 mục giao diện. Kiểm tra nằm trong Soạn thảo. Chức năng theo giai đoạn đọc cùng bảng phạm vi ở §1.

### 5.1. Mục lớn × nơi hiện

**●** là nơi chính · **○** là lối phụ hoặc dạng rút gọn · trống là không hiện · *sau* là đợt sau.

| Mục lớn | Navbar | Kệ / danh sách | Trang Truyện/Quyển | Trang riêng | Ray | Khung phụ | Tab toàn không gian | Cài đặt |
|---|---|---|---|---|---|---|---|---|
| Thư viện | ● | ● | | | | | | ○ Giao diện › Thư viện |
| Truyện và Quyển | | ● kệ Truyện | ● P02, P03 | | ○ Tài liệu › Truyện | ○ ⊟ | | ○ Mặc định cho Truyện mới |
| Soạn thảo | ● Trở lại vùng viết | ○ mở Chương | ○ Viết tiếp | ● P04 | | ● | | ○ Soạn thảo |
| Phiên bản và nhánh | | | ○ (A13: đã đăng) | | ● Phiên bản | ○ mốc chỉ đọc | | |
| Wiki | | ● tab Wiki | ● mục Wiki | ● Chi tiết Wiki | ● Wiki theo thẻ, Tài liệu › Wiki | ● hồ sơ phẳng | | |
| Mệnh đề | | | | ○ mục trong trang Wiki (*sau*) | ○ Tài liệu › Mở thành tab | | ● Mệnh đề và lối sang Người biết | |
| Timeline | | ● tab Timeline (mở tại chỗ) | ● mục Timeline, của Quyển | | ● Cảnh, Tài liệu › Timeline | ○ (tùy chọn) | ● theo phạm vi Truyện/Quyển | ○ Timeline của một Truyện |
| Wiki × Timeline | | | ○ của Quyển | | ○ Xem theo mốc ⇱ | | ● | |
| Ý tưởng | | ● tab Ý tưởng | ● mục Ý tưởng | *sau* (M03) | *sau* Bước 8 | *sau* | | |
| Tư liệu/Ảnh | | ○ lối tắt Tư liệu/Ảnh (Lưới) | ● mục Ảnh | | | | | |
| Tìm kiếm | ● | | | ● P08 (A0 mới có khung chờ) | ○ lối tra theo ngữ cảnh | | | ○ Chỉ mục tìm kiếm |
| Hành trình viết | | ○ tóm tắt khi theo dõi bật | ○ tóm tắt | ● P09 | ○ từ Bước 9 | | | ○ Hoạt động trên máy |
| Ngôn ngữ & đối chiếu | | | ○ Phiên bản & bản dịch | ○ rà nhiều chương | ○ Phiên bản | ● từ Bước 10 | | |
| Bộ công cụ | | ○ popover thể loại | ● chip, ⋯ › Bộ công cụ… | ○ A10 (chưa ghép) | ○ Thêm công cụ | | | ○ Mặc định cho Truyện mới |
| Cài đặt | ● | | | ● P10 | | | | ● |

### 5.2. Mục lớn × thao tác

| Mục lớn | Tạo | Mở | Kiểu xem | Sửa | Tìm, lọc, sắp xếp | Thu gọn |
|---|---|---|---|---|---|---|
| Thư viện | Tạo Truyện, Tạo nháp (Ctrl+N), ⋯ Nhập | Bấm là mở theo loại · Duyệt nhanh | Kệ / Nhóm theo tab · Danh sách / Lưới | — | Ô tìm, sắp xếp theo mục, chip lọc, lọc nâng cao, phân trang | ▾ mỗi mục · *còn* nhớ theo máy (F-01) |
| Truyện và Quyển | Tức thì: Truyện, Quyển, Chương ở đích đã chọn, Nháp | P02, P03, “Mở trang Quyển ›” | Tab ngang / Xếp dọc | Tên, mô tả tại chỗ · thể loại · bìa (*còn*) | Thứ tự kể | Quyển gập · Hiện thêm sau 10 Chương · *còn* đầu trang (F-02) |
| Soạn thảo | Tab mới, Tạo nháp, Tạo phiên bản… | Tab, khung, khung phụ | 5 bố cục, 4 chế độ viết | Một quyền sửa mỗi không gian | Tìm–thay | Thu cột, Tập trung · *còn* ray icon (F-04) |
| Phiên bản và nhánh | Tạo phiên bản, rẽ nhánh (A13) | Viết bản này · mốc chỉ đọc | Danh sách (A0), bản đồ (A13) | Đặt bản chính, ghim mốc | Hiện bản dịch, hiện nhánh | — |
| Wiki | Tạo hồ sơ (*còn* tức thì, V-03) · nhận ứng viên | Trang hoặc khung phụ theo nơi bấm | Lưới đều, Cột so le, Pinterest, Danh sách · Hiện đại / Cổ điển | Bấm giá trị, gõ nhanh `/`, đề xuất | Loại, Nguồn, thẻ · Chương này / Toàn truyện | Mục hồ sơ · *còn* đầu trang (F-09) |
| Mệnh đề | Từ Duyệt Wiki, “+ Cách hiểu” (*còn*) | Lớp Người biết | Làn, danh sách (A8) | Lượt, ngụ ý, điểm kết thúc | Thẻ trạng thái, lọc theo yếu tố | Làn, lượt (F-12) |
| Timeline | Cảnh dự kiến (+), Tạo cảnh từ các đoạn | Thư viện, tab, ray | Danh sách, Cây, Chữ T, Lưới, Ngang*, Làn* | Thả cảnh, dời (*còn* V-07) | Arc, Chương quan trọng, chưa phân bổ · tô màu 8 lớp | *còn* (F-07) |
| Wiki × Timeline | — | Tab toàn không gian | 4 lớp. Sự thật / Độc giả, POV khi có nguồn | Ghi trạng thái bằng lệnh Wiki, thử/chốt mốc bằng lệnh Timeline | Chủ thể, góc nhìn | 8 mục Một chủ thể · *còn* thanh công cụ (F-08) |
| Ý tưởng | *còn* tức thì (V-03) | Kệ, trang Truyện | Danh sách | *sau* | Trạng thái, Nhãn | ▾ mục |
| Tư liệu/Ảnh | Chọn ảnh cho danh mục (*còn*) | Kệ, trang Truyện | Lưới | *sau* | Loại, Định dạng, Gắn với · Dung lượng | ▾ mục |
| Tìm kiếm | — | P08, Ctrl+Shift+F | Kết quả nhóm theo nguồn. Bố cục M06 còn mở | — | Phạm vi, có dấu/không dấu ở V1 | — |
| Hành trình viết | Cột mốc, ghi chú | Thư viện, Truyện/Quyển | P09 tổng hợp | Nhật ký và mục tiêu khi hỗ trợ | Phạm vi, kỳ xem | Thẻ tóm tắt |
| Ngôn ngữ & đối chiếu | Phiên bản, liên kết bản dịch | Doc, Studio, Truyện/Quyển | Hai bản, ba khi hỗ trợ | Lượt rà, xác nhận nguồn | Ngôn ngữ, mốc, trạng thái rà | Khung hoặc tab con |
| Bộ công cụ | Chọn khi thêm thể loại | Chip, ⋯ | Cách viết + gói | Kế thừa / Khác Truyện | Theo nhóm gói | *còn* (F-13) |
| Cài đặt | — | Ctrl+, | 6 nhóm, tab con | Điều khiển A1.1 | Ô tìm trong Cài đặt | — |

\* cần Timeline Nâng cao.

### 5.3. Mức sử dụng và điều kiện hiện

| Chức năng | Cơ bản hoặc giới hạn nền | Nâng cao và điều kiện |
|---|---|---|
| Thư viện | Luôn mở. Truyện, Quyển, Bản thảo độc lập, Viết tiếp và nhập/phục hồi theo phạm vi bản giao | Tóm tắt sản lượng, phiên hoặc thành phần qua nguồn đã giao. Gói Toàn Thư viện ở đợt sau |
| Soạn thảo | Một khung ở V1. Tìm–thay trong Doc. Kiểm tra tiếng/câu/đoạn, từ lặp, câu dài. Tỷ lệ và độ phủ khi có nhãn tác giả đã gán | Khung phụ từ Bước 8, A14 và rà liên mô-đun khi có nguồn. Khớp gần đúng trong tìm–thay có xem trước |
| Wiki | Hồ sơ, tên/bí danh và quan hệ nền ở 7B. Có mặt/Được nhắc khi có liên kết | Neo theo đoạn, Cần gắn lại, trạng thái tại mốc và lớp mệnh đề khi khả dụng |
| Timeline | Danh sách, Cây, Chữ T, Lưới theo thứ tự kể và nguồn phù hợp ở 7C | Ngang, Làn, POV theo cấu hình. Mốc thế giới ở 11. Nhánh, lượt lặp và tầng ở 12 |
| Wiki × Timeline | Cần cả hai mô-đun. Rút gọn theo bằng chứng đã có ở Chương/cảnh | Đủ bốn lớp khi có nguồn phù hợp. Tra hiệu lực theo thế giới cần mốc đã chốt |
| Mệnh đề | Có thể xác lập trong Wiki khi khả năng mệnh đề được bật và chưa có Timeline | Lớp Người biết, lượt kể và mốc tiết lộ cần nguồn đã khai báo |
| Phiên bản và nhánh | Phiên bản lớn, bản chính, khôi phục theo phạm vi giao | Mốc theo phiên ở A13. Nhánh và tuyến ở phần mở rộng |
| Ý tưởng | Danh sách và lọc ở 7A | Cạnh bản văn ở 8. Gieo–thu hoạch hoặc neo cảnh theo khả năng đã giao |
| Tư liệu/Ảnh | Ảnh nhúng theo bản giao của editor | Danh mục, thẻ, nơi gắn theo quyết định BS-23 và mốc giao riêng |
| Tìm kiếm | Từ khóa ngoại tuyến, có dấu/không dấu ở V1 | Nhiều nguồn và tra mốc theo mô-đun. Khi P08 tắt, lối tìm nội bộ của Doc/Wiki/Ý tưởng vẫn theo khả năng của từng công cụ |

Cấu hình nghiệp vụ đặt ở **Công cụ và kiểm tra** của Truyện/Quyển. Bố cục, kiểu xem và phím lưu theo tùy chọn máy. Khi mô-đun tắt, ẩn điểm vào trực tiếp và giữ dữ liệu/căn cứ theo quyền. Có thể hiện tùy chọn của một công cụ đang mở nhưng chưa đủ điều kiện với lý do cụ thể. Xem [thiết kế lưu trữ 17 · Cấu hình và chuyển mức](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi).

### 5.4. Mục lớn × tình trạng thiết kế

| Mục lớn | Bảng nguồn | Trong A0 | Tài liệu hiện hành | Dữ liệu | Còn (mã) |
|---|---|---|---|---|---|
| Thư viện | P01, Main, M01, M01n, M03b | Có theo bản nguồn | 16 P01, 09 · 01 · đã đồng bộ cách mở và sắp xếp (D-06) | DLK-01, DLK-17 | F-01 |
| Truyện và Quyển | A0 | Có | 16 P02/P03 (D-06) | DLK-01 (BS-01–06) | V-02, V-04, F-02, F-03 |
| Soạn thảo | M02, T1–T4, L2, L3 | Có | 09 · 02, 03 ED-06 (D-10) | DLK-02, DLK-17 | V-09, F-04, F-05 |
| Phiên bản và nhánh | A13 | Một phần (ray danh sách) | 09 §01.3, §07.2 · 17 §5 (D-04, D-07, D-09) | DLK-03, DLK-13, DLK-15 (BS-09–19) | V-01, V-07, V-08 |
| Wiki | A9, A7, A6, M04 | Có (trang, khung phụ, ray) | 09 · 04 (D-15) | DLK-07 (BS-24) | V-11, V-12, V-14, F-06, F-09 |
| Mệnh đề | A8 | Một phần (lớp Người biết) | 09 WIKI-09, 10 DLK-12, 11 dòng 04 · đã đồng bộ (D-02) | DLK-12 (BS-22) | V-13, F-12 |
| Timeline | M05, M05b, M05c | Có | 09 · 05 §2 · đã dẫn kiểu trình bày P07 (D-13) | DLK-09, DLK-10 | F-07 |
| Wiki × Timeline | A5 | Có | 09 WIKI-07–09, TL-08 | DLK-11, DLK-12 | V-10, F-08, F-10 |
| Ý tưởng | M03 | Kệ, trang Truyện | 09 · 03 | DLK-05 | V-03, V-18 |
| Tư liệu/Ảnh | A0 | Kệ, trang Truyện | Nền dữ liệu ảnh ở 09/17. Danh mục UI còn mở (D-12) | BS-23 | V-03 |
| Tìm kiếm | M06 | Khung chờ | 09 · 06 | DLK-22 | V-19 |
| Hành trình viết | M08, căn cứ 09/16 | Lối ray dự kiến | 09 · 08, 16 P09 | DLK-15, DLK-19 | Thiết kế chi tiết P09 theo Bước 9 |
| Ngôn ngữ & đối chiếu | M07, A13, 09/16 | Lối ray dự kiến | 09 · 07, 16 · Ngôn ngữ & đối chiếu | DLK-03, DLK-14, DLK-16 | Thiết kế chi tiết Bước 10 |
| Bộ công cụ | A10 | Một phần | Hồ sơ sáng tác §3.1 (D-05) | DLK-18 (BS-07–08) | V-05, F-13 |
| Cài đặt | P10, P10b, A1.1 | Có | 16 P10 | DLK-18 | C-05 |

## 6. Các điểm cần xác nhận trước khi triển khai

| Điểm mở | Cách đưa vào giao diện và ca kiểm |
|---|---|
| **BS-01/04/05 · Tạo tức thì, Quyển đầu và đánh số** | Đã chốt 24/11: Thêm Quyển tạo Quyển trống; Gom Chương vào Quyển là lệnh riêng có chọn từng Chương. Thử Chương ngoài Quyển, cảnh qua hai Chương, Quyển ngoại truyện và hoàn tác sau dời. Kiểm số hiện hành theo chính sách được chọn và bản đã đăng theo mốc đã ghim. |
| **P08/V-19 · Tìm kiếm V1** | Thử có dấu và không dấu, chỉ mục chậm, nguồn đã đổi, mở đúng revision/đoạn và quay về giữ truy vấn. Kiểm riêng tìm–thay trong Doc. |
| **ST-02/03 · Khung và quyền sửa** | Mở hai tab và hai cửa sổ của một không gian. Thử nhận quyền khi bộ gõ đang tổ hợp, khi lưu lỗi và khi khung đang sửa bị ẩn. Kiểm lệnh tìm–thay/lưu/hoàn tác đi đúng đích. |
| **V-10 · Wiki × Timeline** | Dùng chương hồi tưởng có hai phần cảnh, một cảnh trải qua hai Chương và một mốc còn thiếu. Kiểm vị trí kể, mốc hiệu lực, người biết và phần độc giả được biết. Thử trường hợp giới hạn tiết lộ làm thay đổi cả đoạn trích, bí danh hoặc số kết quả. |
| **BS-07/08 · Gói và tùy chọn** | Chốt vòng đời **Để sau** theo chính sách hiện hành hoặc mô tả ngoại lệ. Thử kế thừa Truyện → Quyển, hai gói đặt cùng một khóa và gỡ gói khi tác giả đã có lựa chọn riêng. |
| **BS-09–19/21/23–24 · Bảng riêng** | Chốt bản chính tự động, mốc phát hành, dữ liệu nhánh, gộp tuyến, bộ ký hiệu, danh mục Ảnh và hồ sơ Wiki tùy chỉnh theo các điểm còn mở của báo cáo dữ liệu. |
| **A11/F-01/C-05 · Thành phần chung** | Thử bộ chọn ở 5, 7, 8, 29, 30 và 150 mục. Kiểm nhớ trạng thái thu gọn, phím tắt với IME, ngưỡng chiều cao cửa sổ, vị trí menu và các lệnh trong chế độ tập trung. |

Căn cứ [báo cáo đối chiếu dữ liệu 23/11](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md) và [hồ sơ giao diện, ma trận điều hướng](ma-tran/Lilikan-Ho-so-giao-dien-va-ma-tran-dieu-huong-2026-11-20.md).

## 7. Nguồn canvas và mã theo dõi

Bản gốc dẫn canvas *Lilikan · Thiết kế UI/UX*, A0 (`gen_master.py`), A1/A1.2 và các bảng A3–A14. Tình trạng ghép và số quyết định được ghi theo bản gốc. Lần đối chiếu này kiểm tra tài liệu, chưa chạy canvas hoặc xác nhận hành vi thực tế của A0.

[Đặc tả thành phần chung A1](Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md) và [Danh sách việc chưa làm](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) có trong mục phát triển. Mã BS và TT tra ở [đặc tả dữ liệu nguồn](Lilikan-Dac-ta-du-lieu-va-trang-thai-con-thieu-2026-11-23.md) và [báo cáo đối chiếu](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md). Mã D/F/V/C/R liên kết tới công việc tương ứng trong danh sách.
