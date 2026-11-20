# Lilikan — Bộ đặc tả tám mô-đun

Bản gộp toàn văn tám đặc tả, theo thứ tự 01–08. Nội dung yêu cầu, mã, bảng và ca nghiệm thu giữ theo tài liệu nguồn. Các liên kết giữa tám mô-đun trỏ tới mục tương ứng trong file này.

## Mục lục

1. [Thư viện](#mo-dun-01)
2. [Soạn thảo](#mo-dun-02)
3. [Ý tưởng](#mo-dun-03)
4. [Wiki](#mo-dun-04)
5. [Timeline](#mo-dun-05)
6. [Tìm kiếm](#mo-dun-06)
7. [Ngôn ngữ & đối chiếu](#mo-dun-07)
8. [Hành trình viết](#mo-dun-08)

---

<a id="mo-dun-01"></a>

## 01. Thư viện

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Thư viện là nơi mở tác phẩm, tìm lại bản thảo, quản lý nội dung còn ở ngoài truyện và xem quá trình viết của mình. Mức cơ bản tập trung vào câu hỏi “Mình muốn mở gì hoặc viết tiếp ở đâu?”. Mức nâng cao trả lời thêm “Mình đã viết thế nào trong thời gian qua?” và “Văn bản hiện có cấu trúc ra sao?”.

### 1. Phạm vi và vị trí trên giao diện

| Mã đề xuất | Chức năng | Mức | Vị trí |
|---|---|---|---|
| LIB-01 | Xem và mở truyện, có bìa hoặc bìa mặc định | Cơ bản | Trang Thư viện |
| LIB-02 | Xem các quyển và chương trực thuộc truyện, kể cả chương ngoài quyển | Cơ bản | Chi tiết truyện |
| LIB-03 | Xem các chương của một quyển | Cơ bản | Chi tiết quyển |
| LIB-04 | Xem và mở bản thảo độc lập | Cơ bản | Bản thảo độc lập |
| LIB-05 | Mở lại hoặc viết tiếp bản thảo gần đây | Cơ bản | Trang Thư viện, chi tiết truyện |
| LIB-06 | Xem và mở ý tưởng, hồ sơ Wiki, dòng thời gian ngoài truyện | Cơ bản | Mục Dùng chung trong Thư viện |
| LIB-07 | Đưa một mục vào truyện hoặc dùng lại mục dùng chung bằng tham chiếu | Cơ bản | Lệnh theo ngữ cảnh |
| LIB-08 | Xem lịch sử mở và lịch sử chỉnh sửa đã lưu | Cơ bản | Gần đây, chi tiết tài liệu nếu cần |
| LIB-09 | Xem tổng quan sản lượng, phiên viết, tốc độ và thói quen | Nâng cao | Bảng tổng quan Thư viện và chi tiết truyện |
| LIB-10 | Xem thành phần văn bản và phạm vi đã phân tích | Nâng cao | Chi tiết truyện, quyển hoặc tài liệu |

Trang Thư viện ưu tiên **Viết tiếp**, **Truyện** và **Bản thảo độc lập**. Mục **Dùng chung** mở Ý tưởng, Wiki và Timeline trong phạm vi toàn thư viện. Chi tiết truyện hiển thị bìa, tên, mô tả, thể loại, danh sách quyển và chương ngoài quyển. Chi tiết quyển hiển thị các chương của quyển đó. Khi bật nâng cao, bảng tổng quan có thể thu gọn để lối vào bản thảo vẫn ở ngay trước mắt.

Giữ lối duyệt cơ bản gọn, với thứ tự truyện và các danh sách gần đây. Tra cứu sâu có thể mở qua mô-đun Tìm kiếm. Bảng nâng cao có thể lọc theo khoảng thời gian và theo tác phẩm vì phạm vi này thay đổi ý nghĩa của số liệu.

### 2. Dữ liệu nằm ngoài truyện

Một **chương ngoài quyển** đã thuộc truyện. Một **bản thảo độc lập** chưa thuộc truyện. Hai loại này cần xuất hiện đúng nơi ngay cả khi chúng cùng dùng cấu trúc Document dưới tầng lưu trữ.

| Loại | Khi ở phạm vi toàn thư viện | Khi dùng cho một truyện |
|---|---|---|
| Bản thảo | Viết, lưu và mở như một tài liệu độc lập | Xếp vào truyện, có thể để ngoài quyển hoặc chọn quyển |
| Ý tưởng | Ghi ý thoáng qua hoặc giữ ý có thể dùng cho nhiều dự án | Đưa hẳn vào truyện hoặc liên kết đến ý tưởng chung |
| Wiki | Giữ hồ sơ dùng chung, ví dụ một thế giới xuất hiện trong nhiều truyện | Tham chiếu hồ sơ chung hoặc đưa hồ sơ vào một truyện |
| Timeline | Lập dòng thời gian cho một thế giới hoặc dự án chưa thành truyện | Tham chiếu dòng thời gian chung hoặc đưa nó vào một truyện |

Đề xuất cho phép hai thao tác rõ nghĩa:

- **Đưa vào truyện** thay đổi phạm vi và vị trí của bản ghi, giữ định danh, lịch sử và các liên kết còn hợp lệ. Nếu mục đang được truyện khác tham chiếu, ứng dụng nêu cụ thể các liên kết bị ảnh hưởng trước khi tác giả xác nhận. Thao tác có thể dời cả dòng thời gian cùng các sự kiện của nó.
- **Dùng mục chung trong truyện** tạo một tham chiếu. Mục gốc vẫn ở phạm vi toàn thư viện. Hai truyện có thể dùng cùng một hồ sơ hoặc dòng thời gian. Khi sửa mục gốc, các nơi tham chiếu thấy bản cập nhật. Lệnh này hữu ích cho Ý tưởng, Wiki và Timeline. Với bản thảo, ưu tiên xếp tài liệu vào một vị trí chính trong cấu trúc tác phẩm.

Mỗi bản ghi có phạm vi sở hữu rõ ràng và có thể có nhiều tham chiếu hợp lệ. Bản ghi mô tả một phiên bản riêng của nhân vật trong một truyện được lưu như hồ sơ riêng và có thể liên kết về hồ sơ gốc khi Wiki hỗ trợ quan hệ này. Thư viện quản lý vị trí và lối vào. Wiki, Timeline và Ý tưởng tiếp tục quản lý nội dung của chúng.

### 3. Dữ liệu và trạng thái chia sẻ

| Bên ghi | Dữ liệu hoặc sự kiện | Bên đọc và cách dùng |
|---|---|---|
| Thư viện, qua dịch vụ dự án | Truyện, quyển, vị trí và thứ tự của tài liệu | Soạn thảo hiển thị đường dẫn tới chương. Wiki và Timeline tra vị trí hiện tại của tài liệu đã liên kết |
| Kho tài liệu | Định danh tài liệu, tiêu đề, phiên bản đã lưu | Thư viện hiển thị danh sách và thời điểm sửa thật. Tìm kiếm cập nhật chỉ mục theo phiên bản |
| Vỏ và Soạn thảo | Yêu cầu mở tài liệu, trạng thái tài liệu đã mở thành công, vị trí viết tiếp | Thư viện cập nhật Gần đây và cung cấp hành động Viết tiếp |
| Soạn thảo | Nội dung bản thảo và tín hiệu đếm phát sinh khi viết | Kho hoạt động ghi lịch sử. Bộ đếm phiên viết nhận dữ kiện để tổng hợp |
| Wiki, Timeline, Ý tưởng | Định danh, nhãn hiển thị, phạm vi sở hữu và tham chiếu | Thư viện liệt kê mục dùng chung và điều hướng đến màn hình tương ứng |
| Bộ đếm phiên viết | Phiên, quãng viết thực, lượng chữ và sản lượng tổng hợp | Hành trình viết đọc chi tiết. Thư viện nâng cao đọc số tổng hợp |
| Bộ phân tích văn bản | Kết quả phân loại gắn với phiên bản tài liệu và phiên bản bộ phân tích | Thư viện nâng cao hiển thị tỷ lệ và độ phủ. Soạn thảo có thể mở đúng đoạn để xem |

**Trạng thái hiện hành** gồm truyện, tài liệu và vị trí đang được chọn trong vỏ. Nó phục vụ điều hướng và có thể thay đổi khi tác giả đổi cửa sổ hoặc đổi tài liệu. **Điểm viết tiếp** là trạng thái cục bộ đã lưu, gồm định danh tài liệu và vị trí con trỏ hoặc cuộn. Khi đoạn cũ đã thay đổi, mở tại điểm hợp lệ gần nhất. **Lịch sử hoạt động** là các sự kiện đã xảy ra, có thời điểm và định danh đích. Mỗi loại có mục đích riêng.

#### Hợp đồng lịch sử Thư viện ↔ Soạn thảo

1. Thư viện yêu cầu mở tài liệu bằng định danh. Vỏ điều hướng sang Soạn thảo.
2. Soạn thảo báo mở thành công khi tài liệu đã sẵn sàng. Kho hoạt động ghi một lần mở cho yêu cầu đó. Khi chỉ tải trước hoặc mở thất bại, mục Gần đây giữ dữ liệu cũ.
3. Soạn thảo cập nhật điểm viết tiếp theo nhịp phù hợp và khi rời tài liệu. Hai nơi đọc cùng trạng thái phục hồi.
4. Khi nội dung thay đổi và bản ghi mới được lưu thành công, kho hoạt động cập nhật thời điểm sửa nội dung. Tự lưu phiên bản giống hệt, mở bản chỉ đọc hay đổi vị trí chương được xử lý theo nghiệp vụ riêng.
5. Đổi tên hoặc xếp lại tài liệu giữ lịch sử theo định danh. Nếu tệp tạm thời không truy cập được, Thư viện hiển thị trạng thái tương ứng và giữ mục Gần đây để thử lại.

Tập sự kiện tối thiểu gồm `document_opened`, `document_content_saved` và `document_location_changed`. Mỗi sự kiện tham chiếu tài liệu, có thời điểm và khóa chống ghi trùng. Sự kiện lưu có thêm phiên bản nội dung. Lịch sử hoạt động của người viết được lưu cục bộ, tách khỏi lịch sử khôi phục phiên bản và nhật ký đo hiệu năng. Dữ liệu truyện và quan hệ đi theo dự án. Chỉ mục và số tổng hợp có thể dựng lại từ các bản ghi gốc tương ứng.

### 4. Bộ đếm và bảng chỉ số nâng cao

Làm trước các chỉ số thu được trực tiếp từ thao tác viết. Phân tích thành phần văn bản là đợt riêng vì cần bộ phân loại, xử lý theo ngôn ngữ và kiểm tra chất lượng.

| Chỉ số | Định nghĩa đề xuất | Bên tính |
|---|---|---|
| **Tốc độ gõ trung bình** | Số ký tự người dùng nhập đã được chốt vào văn bản chia cho tổng phút gõ thực. Loại các khoảng nghỉ, đọc, thao tác dán, nhập tệp và nội dung sinh tự động. Tính trên tổng thời lượng gõ của kỳ đo | Bộ đếm thao tác Soạn thảo |
| **Tổng lượng chữ đã viết** | Tổng lượng chữ người dùng nhập trong kỳ, kể cả phần về sau bị xóa. Dừng đếm lặp khi hoàn tác hoặc làm lại. Hiển thị riêng độ dài hiện tại của bản thảo | Bộ đếm Soạn thảo và chỉ mục tài liệu |
| **Số phiên viết** | Một phiên bắt đầu khi có thao tác viết hợp lệ. Trong cùng phạm vi, chuyển chương vẫn có thể tiếp tục phiên. Kết thúc khi qua ngưỡng không hoạt động, chuyển sang phạm vi khác hoặc đóng ứng dụng | Bộ đếm phiên |
| **Thời gian trung bình mỗi phiên** | Tổng thời gian viết tích cực chia cho số phiên đã kết thúc. Dùng một quy tắc loại thời gian chờ cho toàn bộ tập số liệu | Bộ đếm phiên |
| **Thói quen viết** | Phân bố theo ngày, khung giờ và thời lượng phiên. Hiển thị theo múi giờ dùng để tổng hợp. Dữ liệu ít thì hiển thị số phiên quan sát được | Hành trình viết |
| **Tỷ lệ hội thoại, suy nghĩ, thông tin, khác** | Phân loại theo đoạn hoặc đoạn con. Tính bằng lượng văn bản theo nhãn trên tổng lượng văn bản đã phân loại, dùng cùng một đơn vị đếm trong kỳ so sánh | Bộ phân tích văn bản |

Quy tắc đo cần nhất quán ngay từ đầu:

- Gõ tiếng Việt và các bộ gõ theo cơ chế tổ hợp chỉ được tính sau khi chữ đã được chốt. Tốc độ nên hiển thị bằng **ký tự/phút**. Với lượng chữ, ghi rõ đơn vị và quy tắc tách từ áp dụng theo ngôn ngữ.
- Phiên viết có thể còn mở sau khi người dùng ngừng gõ một lúc, nhưng khoảng nghỉ dài không cộng vào thời gian viết tích cực. Ngưỡng ngắt phiên và ngưỡng loại khoảng nghỉ cần thử với thói quen viết thực tế trước khi chốt.
- Chỉ số sản lượng theo truyện dùng phạm vi tại thời điểm viết. Khi bản thảo độc lập được đưa vào truyện, độ dài hiện tại cộng vào quy mô truyện. Phiên viết cũ vẫn thuộc hoạt động đã ghi ở phạm vi độc lập. Lịch sử riêng của bản thảo vẫn đi theo định danh tài liệu.
- Phân tích thành phần hiển thị **phiên bản đã phân tích** và **độ phủ**. Đoạn còn mơ hồ có thể để ở trạng thái **chưa phân loại**. Nhãn **khác** dành cho đoạn đã xét và thuộc loại khác. Tỷ lệ toàn truyện tính trên tổng lượng văn bản theo nhãn, vì vậy một chương hai trang có trọng số khác một chương hai mươi trang.
- Phân tích chạy nền theo tài liệu được chọn hoặc theo tài liệu vừa thay đổi. Bảng Thư viện mở ngay bằng dữ liệu sẵn có và ghi rõ khi kết quả đang cập nhật. Hiển thị “chưa có dữ liệu” khi chưa đo được, và hiển thị 0 khi phép đo thực sự trả về 0.

### 5. Thứ tự làm và nghiệm thu

| Đợt | Việc làm | Điều kiện đạt |
|---|---|---|
| 1 | Chốt phạm vi sở hữu, định danh và quan hệ truyện → quyển → tài liệu. Dựng truyện mẫu có chương trong quyển, chương ngoài quyển và bản thảo độc lập | Ba loại tài liệu xuất hiện đúng vị trí sau khi lưu và mở lại |
| 2 | Dựng Thư viện, chi tiết truyện, chi tiết quyển và nối Soạn thảo. Đặt điểm ghi mở, lưu và phục hồi | Bản thảo mở được từ hai phía. Mở thất bại hoặc lưu lặp không tạo lịch sử sai. Viết tiếp trở về đúng tài liệu và vị trí hợp lệ |
| 3 | Nối mục Dùng chung với Ý tưởng, Wiki và Timeline khi mỗi mô-đun có thao tác tạo bản ghi tối thiểu | Tạo mục ngoài truyện, mở từ Thư viện, tham chiếu cùng một mục từ hai truyện và đưa mục vào truyện mà giữ lịch sử hợp lệ |
| 4 | Gắn bộ đếm vào Soạn thảo và đưa số liệu phiên, chữ, thời lượng lên bảng nâng cao | Tập thử bao gồm gõ tiếng Việt, dán văn bản, hoàn tác, chuyển chương, để máy chờ và chuyển bản thảo vào truyện. Số liệu khớp định nghĩa |
| 5 | Thử tỷ lệ thành phần văn bản với đoạn thuần và đoạn trộn, rồi đưa kết quả vào bảng nâng cao | Bảng thể hiện đúng phạm vi đã phân loại, phiên bản đang đọc và trạng thái cần cập nhật sau lần sửa mới |

Ba việc có thể tiến hành đồng thời sau khi chốt định danh và phạm vi: dựng các màn hình duyệt, nối sự kiện mở/lưu vào Soạn thảo và chuẩn bị dữ liệu kiểm thử. Bảng nâng cao có thể dựng bằng dữ liệu mẫu trong lúc làm bộ đếm.

**Mốc đầu tiên** · Mở một bản thảo độc lập từ Thư viện, viết và lưu, đóng app, mở lại từ Viết tiếp rồi đưa bản thảo vào một truyện dưới dạng chương ngoài quyển. Chương phải giữ vị trí viết tiếp và lịch sử của cùng một tài liệu. Luồng đó kiểm tra được cả lưu trữ, điều hướng và trạng thái chia sẻ trước khi nối Wiki, Timeline và bảng nâng cao.

---

<a id="mo-dun-02"></a>

## 02. Soạn thảo

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Soạn thảo mở được một bản thảo độc lập hoặc một chương, lưu cục bộ, và đưa tác giả trở lại đúng chỗ đang viết. Mức cơ bản đủ để viết và tự rà một bản thảo. Mức nâng cao thêm **một khung chính và tối đa hai khung phụ**, chỉnh bố cục và khóa sửa từng khung. Mức sử dụng mô tả cách tác giả dùng app. Thứ tự triển khai bên dưới xác định phần nào cần làm trước.

### 1. Mức cơ bản

| Mã nguồn | Phạm vi đề xuất |
|---|---|
| ED-01, ED-03 · Nhập và sửa | Gõ, chọn, xóa, cắt, sao chép, dán thuần hoặc giữ định dạng được hỗ trợ, hoàn tác và làm lại. Bàn phím và thanh định dạng tác động đúng vùng chọn. |
| ED-02 · Định dạng | Đậm, nghiêng, gạch chân, gạch ngang, xóa định dạng, tiêu đề, danh sách, trích dẫn, dấu phân cảnh, liên kết. Giữ ranh giới đoạn, xuống dòng chủ ý và cấu trúc lời thoại, thư, thơ khi đổi chiều rộng khung. |
| ED-02 · Bảng và ảnh | Bảng hàng/cột đơn giản với thao tác thêm, xóa hàng hoặc cột. Chèn ảnh từ tệp cục bộ, giữ tài nguyên trong dự án, có mô tả thay thế và kích thước hiển thị. |
| ED-04 · Tìm và thay | Tìm, chuyển giữa kết quả, thay một hoặc tất cả trong tài liệu đang thao tác. Hiện tên đích và số kết quả, hoàn tác cả lượt thay hàng loạt. |
| ED-05, ED-08 · Lưu và viết tiếp | Tự lưu ngoại tuyến, báo đang lưu, đã lưu hoặc lỗi. Lưu máy và đồng bộ có trạng thái riêng. Khôi phục bản hoàn chỉnh gần nhất theo hợp đồng lưu, mở lại tại vị trí hợp lệ. |
| ED-06, ED-14 · Không gian viết | Một khung chính, chỉnh cỡ chữ, giãn dòng, chiều rộng, chế độ tập trung và điều hướng theo tiêu đề hoặc cảnh. Chèn ký hiệu Unicode thường dùng. |
| ED-07 · Trao đổi bản thảo | Sao chép toàn chương và xuất Markdown UTF-8. Đặc tả cách xuất bảng, ảnh, liên kết, dấu phân cảnh và định dạng như gạch chân. Nếu công cụ đích cần dạng biểu diễn thay thế, báo trước khi xuất. |
| ED-10, NN-01–06, NN-09 · Đa ngôn ngữ | Tách ngôn ngữ giao diện, tài liệu và thiết lập vùng. Mỗi khung đọc đúng ngôn ngữ của tài liệu đang mở. Ưu tiên luồng Việt–Anh, dùng bộ mẫu 10 ngôn ngữ để kiểm tra toàn vẹn trong phạm vi hỗ trợ. Thử Telex/VNI và IME thật, dấu tổ hợp, emoji ghép, ký tự trộn hướng và đoạn xen ngôn ngữ. |

#### Bảng kiểm tra trong lúc viết

| Nhóm | Mức cơ bản | Mở rộng khi cần |
|---|---|---|
| **Lượng chữ, câu, đoạn** | Đếm tài liệu hiện tại. Ghi rõ đơn vị **tiếng**, **từ** hoặc **ký tự** theo tài liệu. Đoạn theo cấu trúc tác giả tạo. Số câu là ước tính nếu dùng bộ tách tự động. | Xem theo cảnh, vùng chọn hoặc phiên bản. |
| **Độ dài câu và đoạn** | Hiện độ dài, trung bình và các câu/đoạn dài để tác giả bấm xem. Có thể ẩn gợi ý trong lúc viết. | Ngưỡng riêng theo tác phẩm hoặc kiểu đoạn. Kiểm thử chữ viết tắt như **TS.** và **Dr.** trước khi dùng kết quả để cảnh báo. |
| **Từ lặp** | Phát hiện từ hoặc cụm lặp gần nhau trong tài liệu, theo ngôn ngữ hỗ trợ. Cho bỏ qua trường hợp chủ ý hoặc từ riêng của truyện. | Nhận diện biến thể từ và các kiểu lặp phụ thuộc ngôn ngữ. |
| **Từ khóa Wiki** | Hiện ứng viên theo tên và bí danh đã duyệt trong phạm vi truyện, gồm mục dùng chung mà truyện đã tham chiếu. Bấm để xem; tác giả xác nhận trước khi lưu liên kết. Với bản thảo độc lập, tra trong mục dùng chung phù hợp. | Neo theo đoạn, tìm gần đúng, đọc tên theo ngôn ngữ và cảnh báo **Cần gắn lại** khi có nhiều đích hợp lý. |
| **Thành phần văn bản** | Hiện **hội thoại, suy nghĩ, thông tin, khác** và phần **chưa phân loại**. Bản đầu có thể cho tác giả gán nhãn theo đoạn hoặc đoạn con và tính tỷ lệ từ phần đã gán. | Gợi ý tự động theo ngôn ngữ sau khi đo sai số trên chương thật. Tác giả có thể xác nhận hoặc sửa gợi ý. |

Gợi ý dùng đúng phiên bản tài liệu và có trạng thái đang cập nhật. Phần phân loại có hai mẫu số riêng. **Tỷ lệ từng nhãn** tính trên lượng văn bản đã phân loại. **Độ phủ** tính phần đã phân loại trên văn bản thuộc phạm vi phân tích. Một đoạn có lời thoại xen suy nghĩ có thể tách thành hai vùng. Bản thảo chưa có nhãn hiển thị **Chưa có kết quả**. Soạn thảo đọc chi tiết của tài liệu, Thư viện đọc số tổng hợp trên bản đã lưu từ cùng một bộ phân tích. Chỉ cộng gộp kết quả dùng đơn vị tương thích.

### 2. Mức nâng cao · Khung phụ và khóa

**ST-01 · Bố cục.** Tổng cộng tối đa ba khung. Có thể dùng một khung, hai khung cạnh nhau hoặc ba khung trên màn hình đủ rộng. Cho kéo chỉnh tỷ lệ, thu gọn khung phụ và lưu cấu hình cục bộ theo truyện. Màn hình hẹp có thể chuyển các khung phụ thành tab hoặc vùng thu gọn, giữ tài liệu và vị trí cuộn. Bố cục hai trang giấy nằm trong một khung và thuộc phần tùy biến hiển thị. Bố cục hiển thị không tạo thêm ngắt đoạn trong nội dung.

| Nội dung khung phụ | Sửa trực tiếp khi mở khóa | Nơi sở hữu và ghi dữ liệu |
|---|---|---|
| **Bản thảo khác**, kể cả bản dịch | Gõ, định dạng, tìm–thay và lưu trong chính bản thảo đó | Kho tài liệu qua Soạn thảo |
| **Wiki** | Sửa hồ sơ hoặc trường được mô-đun Wiki cho phép chỉnh trong khung | Wiki |
| **Timeline** | Sửa sự kiện hoặc trường được Timeline hỗ trợ. Thao tác có nhiều phụ thuộc đi qua bước xem tác động của Timeline | Timeline |
| **Ý tưởng** | Sửa nội dung và trạng thái ý tưởng | Ý tưởng |
| **Ghi chú** | Sửa nội dung. Ghi chú dựa trên Document cho phép dùng luồng lưu chung | Kho tài liệu hoặc mô-đun sở hữu ghi chú |

Một khung phụ mở dữ liệu gốc qua định danh. Ví dụ, sửa một hồ sơ Wiki dùng chung trong khung phụ sẽ cập nhật hồ sơ đó ở những truyện đang tham chiếu. Khung cần hiển thị phạm vi **Dùng chung** và quyền sửa trước khi ghi. Khi mô-đun sở hữu bị ẩn, tắt hoặc chưa có khung nhúng, cho thấy trạng thái khả dụng và lối mở phù hợp khi có. Khung chính vẫn viết và lưu được.

**ST-02 · Khóa sửa theo khung.** Đề xuất mở khung phụ ở trạng thái khóa mặc định. Nút **Mở khóa để sửa** hiện rõ trên đầu khung. Tác giả cũng có thể khóa khung chính khi đọc rà. Khóa chặn nhập, dán, xóa, kéo thả ghi dữ liệu, thay thế và phím sửa tại khung đó. Vẫn cuộn, chọn để sao chép, tìm và mở liên kết. Nhấp để đọc hoặc cuộn trong khung khóa giữ đích soạn thảo gần nhất. Nếu người dùng đang ở ô tìm, vùng chọn văn bản hoặc điều khiển của khung khóa, sự kiện phím xử lý tại đó hoặc được chặn. App không tự chuyển phím gõ sang bản thảo chính.

- Trạng thái khóa lưu theo khung hoặc bố cục ở máy. Nó bảo vệ thao tác tại chỗ. Quyền ghi hoặc trạng thái chỉ đọc của tài liệu do nguồn dữ liệu quyết định. Mở khóa khung chỉ cho sửa khi nguồn cho phép.
- Khi bật khóa giữa lúc sửa, xử lý vùng nhập liệu đang tổ hợp theo bước chốt hoặc hủy rõ ràng, rồi đi qua luồng lưu bình thường. Nếu lưu lỗi, giữ bản đang sửa và cho thử lại. Khi đóng hoặc thay khung có dữ liệu chưa lưu, giữ editor hiện hành cho đến khi lưu thành công hoặc tác giả chọn cách xử lý.
- **ST-03 · Đích thao tác.** Đầu mỗi khung hiển thị tài liệu, trạng thái khóa và trạng thái lưu. Định dạng, tìm–thay và hoàn tác chạy trên đúng tài liệu đang được thao tác. Với cùng một định danh mở ở hai khung, chỉ một khung được sửa tại một thời điểm. Khung còn lại theo cùng trạng thái tài liệu, có vị trí đọc riêng. Nếu dữ liệu gốc đổi trong khi một khung có bản sửa chưa lưu, báo xung đột hoặc mở bản đối chiếu trước khi ghi đè.

**ST-04 · Đối chiếu bản dịch.** Một bản dịch có định danh, ngôn ngữ, phiên bản và bộ đếm riêng. Mở cạnh bản gốc là khả năng chung của khung phụ. Mô-đun Ngôn ngữ & đối chiếu bổ sung liên kết chương/cảnh, lần rà theo phiên bản nguồn, trạng thái **Cần rà** và gói bối cảnh. Khi nguồn đổi, mở vùng thay đổi để người dùng kiểm tra. Ánh xạ cho phép tách/gộp đoạn giữa hai bản. Phạm vi xuất bối cảnh và tiết lộ do tác giả chọn.

### 3. Dữ liệu, trạng thái và chỉ số dùng chung

| Bên ghi | Dữ liệu hoặc trạng thái | Bên đọc |
|---|---|---|
| Thư viện qua dịch vụ dự án | Phạm vi truyện, vị trí chương và thứ tự | Soạn thảo dựng đường dẫn và lối chuyển chương |
| Vỏ và Soạn thảo | Tài liệu chính, khung đang thao tác, neo viết tiếp, bố cục và khóa | Vỏ điều phối phím và điều hướng. Thư viện dùng neo của bản thảo chính cho **Viết tiếp** |
| Kho hoạt động | `document_opened` sau mở thành công, `document_content_saved` sau lưu nội dung thay đổi | Thư viện dùng cho Gần đây và lịch sử sửa. Sự kiện mở nên kèm vai trò khung chính hoặc tham chiếu để khung phụ không giành vị trí Viết tiếp |
| Kho tài liệu | ID, nội dung có phiên bản, ngôn ngữ, cấu trúc đoạn và tài nguyên | Soạn thảo, Tìm kiếm, bộ phân tích và các mô-đun cần tra ngữ cảnh |
| Wiki, Timeline, Ý tưởng, Ngôn ngữ & đối chiếu | Bản ghi gốc, trạng thái nghiệp vụ, liên kết và phạm vi truy cập | Soạn thảo đọc và gửi lệnh chỉnh sửa qua mô-đun sở hữu |
| Soạn thảo, bộ đếm và bộ phân tích | Số chữ hiện tại, tín hiệu viết, phiên, nhãn phân tích và độ phủ | Soạn thảo hiện kết quả theo tài liệu. Thư viện và Hành trình viết đọc tổng hợp |

Việc mở xem hoặc cuộn khung tham chiếu có thể ghi lịch sử mở với đúng vai trò, nhưng không phát sinh phiên viết. Đếm thao tác viết trên tài liệu thực sự nhận đầu vào, kể cả bản thảo phụ. Loại thao tác dán, tải trước, làm lại và xác nhận tự lưu khỏi phép đếm lượng gõ mới. Điểm viết tiếp theo bản thảo được giữ riêng với vị trí đọc ở khung tham chiếu. Mục tiêu kỹ thuật đo cục bộ gồm thời gian sẵn sàng nhận phím, độ trễ gõ, lưu và phục hồi, kết quả tìm đầu tiên, tài nguyên và độ trễ khi mở thêm hai khung. Đo riêng tác động của lập chỉ mục, quét Wiki và phân tích nền.

### 4. Chưa quá cần thiết

- **Định dạng và dàn trang** · Bảng gộp ô, dàn trang A4 chính xác, bộ mẫu bố cục phức tạp, font hoặc bảng ký tự tự tạo. DOCX, HTML, EPUB và PDF đi theo nhu cầu trao đổi với đích cụ thể.
- **Biên tập tự động** · Nhận diện thể loại đoạn bằng mô hình phức tạp, sửa văn phong, tìm–thay hàng loạt toàn truyện theo khớp gần đúng, OCR cho PDF và nhập bảng mã cũ.
- **Theo đợt ngôn ngữ** · Ruby, viết dọc, tra theo cách đọc, chuyển đổi giản–phồn, gợi ý hình thái, kiểu đánh số bản địa và đọc thành tiếng.
- **Phạm vi sản phẩm khác** · Đồng biên tập thời gian thực, nhiều con trỏ, phân quyền từng đoạn. Phục hồi toàn dự án thuộc luồng kho dữ liệu, còn Soạn thảo chịu nghiệm thu phục hồi nháp.

### 5. Thứ tự làm và nghiệm thu

| Đợt | Làm trước | Điều kiện đạt |
|---|---|---|
| 1 · Luồng viết | Chốt mô hình tài liệu, thao tác bàn phím, định dạng, clipboard, lưu/phục hồi, find–replace và xuất. Dựng giao diện song song với hợp đồng lưu | Chương thật có Telex/VNI, dấu tổ hợp, bảng, ảnh, liên kết, thơ và dấu cảnh đi qua gõ, dán, tìm–thay, hoàn tác, lưu, ngắt lúc ghi và mở bản xuất. Áp dụng KT-ED-01–03, 05 và KT-NN-01, 04, 05. |
| 2 · Kiểm tra cơ bản | Đếm chữ/câu/đoạn, từ lặp, độ dài, từ khóa Wiki và tỷ lệ với nhãn tác giả. Gắn điểm đo từ đầu | Thử tên **Hope** dùng theo hai nghĩa, **Cây Thông Thiên**, chữ viết tắt và đoạn xen ngôn ngữ. Kiểm đếm không đổi khi thu hẹp khung. Tỷ lệ có mẫu số và độ phủ rõ. |
| 3 · Khung phụ | Làm một khung phụ cho bản thảo, khóa/sửa/lưu, sau đó mở rộng tối đa hai khung và gắn Wiki, Timeline, Ý tưởng, Ghi chú | Hai khung phụ gồm một bản thảo và một Wiki dùng chung. Thử phím tắt khi khóa, tìm và cuộn, đổi bố cục, đổi đích hoàn tác, lỗi lưu khi đóng, hai khung cùng tài liệu và sửa từ mô-đun nguồn. Mọi thao tác đến đúng đích. |
| 4 · Đối chiếu chuyên sâu | Nối neo Wiki, đối chiếu bản dịch và phân tích tự động theo nhu cầu | Dời hoặc nhân đôi cảnh giữ đúng neo hoặc yêu cầu gắn lại. Sửa nguồn đưa đúng cảnh dịch vào **Cần rà**. Mở tối đa ba khung trên dữ liệu dài, đo cùng cấu hình một khung. Áp dụng KT-ED-04, 07 và KT-NN-02, 03, 06. |

**Cách dùng cùng hồ sơ trước** · Các mã ED, NN, KT-ED và KT-NN tiếp tục dẫn về hai tài liệu nguồn. ST-01–04 là yêu cầu bổ sung của đặc tả mô-đun. Các điểm làm rõ so với hồ sơ trước gồm bảng và ảnh cơ bản, kiểm tra văn bản trong editor, số khung tối đa và hành vi khóa. Bảng trên là kế hoạch nghiệm thu. Các luồng mới còn cần chạy trên Writing Studio.

### Tài liệu đối chiếu

- [Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md](https://chatgpt.com/library?file_id=libfile_ce2e40e962748191a5c7e688a27ffe10&account_id=personal)
- [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal)
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)

---

<a id="mo-dun-03"></a>

## 03. Ý tưởng

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_d2911c61e01c81918362c3712c2fe8ac&account_id=personal)

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Ý tưởng cho phép tác giả ghi nhanh một mẩu hội thoại, nhân vật, cảnh hoặc chi tiết thế giới mà chưa cần biết sẽ dùng ở đâu. Về sau, tác giả có thể đưa ý vào một truyện, gắn cùng ý vào nhiều bản thảo, đặt dành cho một cảnh hoặc tạo một biến thể riêng.

### 1. Phạm vi và mức sử dụng

| Mã | Chức năng | Mức đề xuất |
|---|---|---|
| IDEA-01 | Ghi nhanh, mở và sửa ý tưởng. Nội dung có thể là một dòng hoặc nhiều đoạn. Tiêu đề tùy chọn, danh sách có thể dùng dòng đầu để hiển thị | Cơ bản |
| IDEA-02 | Danh sách toàn thư viện, ý tưởng độc lập, ý tưởng thuộc truyện và ý tưởng gắn với bản thảo hiện tại | Cơ bản |
| IDEA-03 | Tìm theo tiêu đề, nội dung hoặc tag. Lọc theo truyện, bản thảo, trạng thái và tag | Cơ bản |
| IDEA-04 | Tạo tag riêng, gắn nhiều tag vào một ý tưởng, đổi tên và gỡ tag | Cơ bản |
| IDEA-05 | Đưa vào truyện, tham chiếu ý tưởng chung và gắn hoặc gỡ ở một hay nhiều bản thảo | Cơ bản |
| IDEA-06 | Đánh dấu vòng đời của ý tưởng và trạng thái sử dụng ở từng đích | Cơ bản |
| IDEA-07 | Dùng lại bản gốc qua liên kết hoặc tạo bản sao độc lập để phát triển biến thể | Cơ bản |
| IDEA-08 | Duyệt nhanh từng thẻ. Đánh dấu Giữ, Để sau hoặc Lưu trữ, tạm bỏ qua và hoàn tác lượt vừa chấm | Cơ bản, làm sau luồng danh sách |
| IDEA-09 | Chấm mức ưu tiên, lưu bộ lọc hoặc hàng đợi duyệt, xử lý nhiều ý cùng lúc | Nâng cao |
| IDEA-10 | Gắn vào cảnh/đoạn, theo dõi đã gieo và đã thu hoạch trong truyện, xem lịch sử tái sử dụng | Nâng cao theo khả năng của các mô-đun liên quan |

Một ý tưởng mới chỉ cần nội dung. Khi tạo từ Soạn thảo, có thể đề xuất gắn vào bản thảo hiện tại và cho tác giả chọn lưu tự do. Trên desktop, ghi nhanh có thể mở từ thanh lệnh của vỏ. Quy trình tương tự phù hợp cho ứng dụng đồng hành trên điện thoại khi có.

**Chưa cần làm sớm** · Xếp hạng tự động, gom ý gần giống bằng mô hình ngữ nghĩa, sơ đồ phát triển ý phức tạp và đồng biên tập. Có thể kiểm chứng chế độ thẻ bằng các thao tác thủ công trước khi mở rộng.

### 2. Phạm vi sở hữu và các nơi sử dụng

Mỗi ý tưởng có một định danh và một phạm vi sở hữu, là **toàn thư viện** hoặc **một truyện**. Quan hệ với bản thảo được lưu riêng và có thể có nhiều đích. Bản thảo rời vẫn giữ định danh khi được xếp vào truyện hoặc quyển.

| Tình huống | Cách ghi và cách hiện |
|---|---|
| Chợt nghĩ ra một câu thoại | Lưu ở toàn thư viện. Xuất hiện trong **Độc lập** và **Chưa sử dụng** |
| Gắn câu thoại vào hai bản thảo rời để thử | Một ý tưởng, hai liên kết. Xuất hiện trong danh sách của cả hai bản thảo và vẫn thuộc phạm vi toàn thư viện |
| Đưa ý tưởng vào một truyện | Chuyển phạm vi sở hữu, giữ định danh và lịch sử. Nếu liên kết hiện có bị ảnh hưởng, liệt kê từng đích để tác giả xử lý trước khi chuyển |
| Dùng một ý tưởng chung trong hai truyện | Giữ ý tưởng ở toàn thư viện, tạo tham chiếu trong từng truyện. Nhãn **Dùng chung** xuất hiện ở nơi có thể sửa bản gốc |
| Bản thảo rời được chuyển vào truyện | Liên kết theo định danh vẫn trỏ tới cùng bản thảo. Danh sách Ý tưởng của truyện có thể hiện ý gắn qua bản thảo, với nguồn **Dùng chung** nếu phù hợp |
| Bản thảo bị lưu trữ, xóa hoặc khôi phục | Giữ ý tưởng gốc. Liên kết có thể hiện bản thảo đang lưu trữ hoặc không còn khả dụng. Nếu khôi phục đúng định danh, liên kết hoạt động lại |

**Độc lập** là một bộ lọc về nơi ý tưởng thuộc về. **Chưa sử dụng** là bộ lọc về tiến độ. Một ý tưởng thuộc truyện có thể chưa sử dụng. Một ý tưởng độc lập có thể đã dùng trong một bản thảo rời và được để dành cho bản thảo khác. Khi đề xuất gắn mục thuộc truyện A sang truyện B, ưu tiên cho tác giả chọn **Sao chép** hoặc chủ động chuyển mục về **Dùng chung** sau khi xem ảnh hưởng.

### 3. Vòng đời và trạng thái sử dụng

| Loại trạng thái | Giá trị đề xuất | Phạm vi thay đổi |
|---|---|---|
| **Vòng đời ý tưởng** | **Mới** → **Giữ** hoặc **Để sau**. Có thể **Lưu trữ** rồi khôi phục | Toàn ý tưởng |
| **Trạng thái sử dụng** | **Tham khảo** → **Dự định dùng** → **Đã dùng**. Có thể đổi lại khi sửa hoặc cắt cảnh | Từng liên kết với bản thảo, truyện hoặc cảnh |
| **Tình trạng đích** | Có thể mở, đang lưu trữ, thiếu đích hoặc cần gắn lại | Từng liên kết, xác định theo dữ liệu đích |

Gắn ý tưởng mặc định tạo liên kết **Tham khảo**. **Đã dùng** được đánh dấu theo xác nhận của tác giả hoặc qua một thao tác có xác nhận như **Chèn và đánh dấu đã dùng** nếu sau này bổ sung. Nếu một bản thảo đã dùng và bản kia còn dự định, giao diện có thể hiện **Đã dùng ở 1 nơi · Dự định dùng ở 1 nơi**. Trạng thái tổng được tính từ liên kết thay vì ghi thêm một công tắc chung. Bộ lọc **Chưa sử dụng** lấy những ý chưa có lượt đánh dấu **Đã dùng**. Bộ lọc **Chưa gắn** lấy những ý chưa có đích hiện hành.

**Lưu trữ** đưa ý ra khỏi hàng đợi duyệt mặc định. Ý tưởng, liên kết và trạng thái sử dụng vẫn tra được. Nếu đã dùng ở một cảnh rồi cảnh bị cắt, tác giả có thể đổi lượt đó về **Dự định dùng**, gỡ liên kết hoặc giữ lại thông tin sử dụng trong lịch sử. Khi một đích biến mất, giao diện vẫn cho thấy lần sử dụng đã ghi nhận cùng tình trạng của đích. Các lệnh đổi vòng đời, gỡ liên kết và cập nhật sử dụng nên có hoàn tác phù hợp.

### 4. Danh sách, tìm kiếm và duyệt nhanh

**Danh sách.** Các lối vào chính gồm **Tất cả**, **Độc lập**, **Trong truyện** và **Gắn với bản thảo này**. Bổ sung bộ lọc **Chưa gắn**, **Chưa sử dụng**, vòng đời, trạng thái sử dụng và tag. Tìm kiếm chạy trong phạm vi đang chọn. Cùng một ý tưởng xuất hiện một lần trong danh sách kết quả dù khớp qua nhiều liên kết. Hiện số nơi gắn và mở được từng đích.

**Tag tự tạo.** Một ý tưởng có thể mang nhiều tag như **Hội thoại**, **Nhân vật**, **Thế giới**, **Cảnh**. Tác giả tự đặt tên theo cách mình làm việc. Đề xuất dùng chung danh mục tag trong thư viện để lọc xuyên truyện. Đổi tên tag cập nhật theo định danh. Gỡ tag khỏi một ý khác với bỏ tag khỏi danh mục. Đề xuất phát hiện tên trùng khi chỉ khác hoa/thường hoặc có khoảng trắng thừa. Giữ cách viết có dấu do tác giả chọn.

**Duyệt nhanh.** Khởi động từ danh sách đã lọc, mặc định ưu tiên ý **Mới**. Mỗi thẻ hiện nội dung, tag, phạm vi và các nơi sử dụng. Có thể đọc hết nội dung trước khi chọn. Thao tác chính dùng nút hoặc phím tắt.

| Hành động | Thay đổi |
|---|---|
| **Giữ** | Đổi vòng đời sang Giữ và sang thẻ tiếp theo |
| **Để sau** | Đổi vòng đời sang Để sau, có thể duyệt lại qua bộ lọc |
| **Bỏ qua** | Sang thẻ khác trong lượt hiện tại, giữ nguyên trạng thái của thẻ |
| **Lưu trữ** | Đưa ý ra khỏi hàng đợi mặc định, có thể mở lại từ mục Lưu trữ |
| **Hoàn tác** | Khôi phục trạng thái vừa đổi và quay về đúng thẻ |

Hàng đợi giữ bộ lọc và thứ tự tại lúc bắt đầu. Trước khi hiện mỗi thẻ, đọc trạng thái mới nhất và bỏ qua thẻ đã mất hoặc đã ra khỏi phạm vi do chỉnh sửa ở nơi khác. Đóng phiên lưu vị trí để có thể tiếp tục. Khi hoàn tác một ý đã được chỉnh ở nơi khác sau lần duyệt, hiện thay đổi để tác giả quyết định trước khi ghi. Duyệt thẻ cập nhật vòng đời, còn lệnh **Đã dùng** nằm ở nơi có đích cụ thể. Chấm điểm hoặc mức ưu tiên là lựa chọn nâng cao nếu người dùng cần phân hạng bên trong nhóm **Giữ**.

### 5. Tái sử dụng và sao chép

| Lệnh | Kết quả |
|---|---|
| **Gắn / Dùng lại** | Tạo liên kết đến bản gốc, giữ một nội dung. Mỗi nơi tự có trạng thái sử dụng. Gắn lại cùng một đích ở cùng vị trí mở liên kết hiện có |
| **Sao chép thành ý tưởng mới** | Tạo ID mới, sao chép nội dung và các tag còn dùng được, lưu dấu nguồn để tra lại. Bản mới có vòng đời **Mới**, các liên kết sử dụng được tạo theo lựa chọn của tác giả |
| **Đưa vào truyện** | Thay phạm vi sở hữu của bản gốc. Xem ảnh hưởng lên liên kết trước khi áp dụng |
| **Đánh dấu đã dùng** | Xác nhận một lượt sử dụng tại đích cụ thể. Có thể bổ sung đoạn/cảnh làm bằng chứng khi chức năng neo đã có |

Ví dụ, một câu thoại được thử cho hai bản thảo. Ở bản A, tác giả giữ nguyên và đánh dấu đã dùng. Ở bản B, tác giả muốn đổi giọng nhân vật nên sao chép thành biến thể và gắn bản sao vào B. Bản A vẫn trỏ đến ý tưởng gốc và giữ lịch sử sử dụng của nó.

### 6. Dữ liệu và trạng thái chia sẻ giữa các mô-đun

| Bên ghi | Dữ liệu hoặc thao tác | Bên đọc và sử dụng |
|---|---|---|
| Ý tưởng | ID, tiêu đề, nội dung, phạm vi, vòng đời, tag và dấu nguồn khi sao chép | Thư viện hiển thị mục Dùng chung và chi tiết truyện. Soạn thảo đọc bản ghi để mở khung tham chiếu |
| Ý tưởng qua dịch vụ liên kết | Quan hệ ý tưởng ↔ truyện, bản thảo, đoạn hoặc cảnh, cùng trạng thái sử dụng | Soạn thảo hiển thị ý đã gắn. Timeline tra ý dự định, đã gieo hoặc đã thu hoạch khi có dữ liệu tương ứng |
| Thư viện qua dịch vụ dự án | Vị trí hiện tại và tình trạng của truyện, quyển và bản thảo | Ý tưởng dựng đúng danh sách theo phạm vi và đường dẫn đến đích |
| Soạn thảo và vỏ | ID của bản thảo/cảnh đang mở, khung đang thao tác, trạng thái khóa khung | Ý tưởng đề xuất đúng đích khi ghi nhanh. Mở khóa khung rồi sửa sẽ ghi về bản ghi Ý tưởng qua mô-đun sở hữu |
| Wiki và Timeline | Định danh hồ sơ hoặc sự kiện khi liên kết nâng cao | Ý tưởng liên kết đến nhân vật hoặc sự kiện. Tác giả xác nhận riêng nếu muốn đưa ý nháp thành dữ kiện trong Wiki hoặc Timeline |
| Tìm kiếm và chỉ mục | Kết quả tra cứu theo nội dung, tag và phạm vi | Danh sách và khung chọn. Kết quả có thể dựng lại từ kho dữ liệu gốc |

Tập bản ghi tối thiểu gồm **Ý tưởng**, **Tag** và **Liên kết sử dụng**. Liên kết dùng ID đích, có thể thêm neo hoặc ID cảnh, ghi thời điểm và trạng thái sử dụng. Lệnh gắn cần kiểm tra liên kết đã tồn tại để việc bấm lại hoặc thử lưu lại vẫn cho một liên kết. Tiến độ duyệt, bộ lọc và bố cục có thể lưu cục bộ. Nội dung, tag và các quan hệ đã xác nhận đi cùng dữ liệu sáng tác theo hợp đồng lưu chung.

Ở giai đoạn nâng cao, một ý tưởng đã dùng có thể có **cảnh gieo** và **cảnh thu hoạch** riêng. Thứ tự và vị trí cảnh được lấy theo mô-đun sở hữu. Khi cảnh bị dời, thông báo dựa trên các đích liên kết. Khi vị trí mơ hồ, lưu ý tưởng và hiện **Cần gắn lại** để tác giả chọn lại mốc.

### 7. Thứ tự làm và nghiệm thu

| Đợt | Công việc | Điều kiện đạt |
|---|---|---|
| 1 · Ghi và tìm lại | Ghi nhanh, lưu cục bộ, danh sách, tag và tìm kiếm | Ghi một ý từ một dòng, mở lại sau khi đóng app, tìm bằng nội dung và tag |
| 2 · Nối dự án và bản thảo | Phạm vi sở hữu, nhiều liên kết, vòng đời, trạng thái sử dụng, sao chép và khung phụ Soạn thảo | Gắn cùng ý vào hai bản thảo rời, đánh dấu đã dùng ở A, để dự định ở B. Bản sao sửa độc lập. Chuyển A vào truyện vẫn giữ ID và lịch sử sử dụng |
| 3 · Duyệt thẻ | Hàng đợi, phím tắt, lưu vị trí và hoàn tác | Duyệt qua Giữ, Để sau, Bỏ qua và Lưu trữ, hoàn tác một lượt rồi đóng và mở lại đúng vị trí. Lịch sử sử dụng vẫn khớp theo từng đích |
| 4 · Nối theo cảnh | Neo đoạn/cảnh, chứng cứ sử dụng, gieo–thu hoạch, bộ lọc hoặc xử lý hàng loạt | Dời hoặc xóa cảnh trả đúng vị trí mới hoặc trạng thái cần gắn lại. Trang Ý tưởng vẫn mở khi Wiki hoặc Timeline bị ẩn |

**Đo từ bản thử** · Thời gian từ mở lệnh ghi nhanh đến lưu thành công, thời gian tìm đến kết quả đầu tiên và tỷ lệ lượt gắn lưu thành công. Với chế độ thẻ, thử một hàng đợi thực tế rồi quan sát thời gian duyệt, tần suất Bỏ qua và Hoàn tác để chỉnh thao tác. Nhật ký kỹ thuật ghi kết quả và thời lượng, dùng dữ liệu riêng cho nội dung sáng tác.

### Tài liệu liên quan

- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)

---

<a id="mo-dun-04"></a>

## 04. Wiki

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_2935b42d4910819181fb751d54882a92&account_id=personal)

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Wiki lưu những gì tác giả đã ghi nhận về nhân vật, vật phẩm, thuật ngữ, địa điểm và các quy tắc của thế giới. Mức cơ bản hoạt động ngay cả khi chưa có Timeline hoặc chương nào. Khi nối Timeline, Wiki trả lời thêm câu hỏi “Chi tiết này đúng ở mốc nào, và điều gì đã làm nó thay đổi?”.

### 1. Mức cơ bản · Hồ sơ, tra cứu và nguồn

| Mã | Chức năng | Mức |
|---|---|---|
| WIKI-01 | Tạo, sửa, lưu trữ và khôi phục hồ sơ | Cơ bản |
| WIKI-02 | Tìm và lọc theo tên, bí danh, loại hồ sơ, tag và phạm vi | Cơ bản |
| WIKI-03 | Quản lý Wiki thuộc truyện và Wiki dùng chung ngoài truyện | Cơ bản |
| WIKI-04 | Gắn liên kết giữa hồ sơ và đính kèm nguồn từ ý tưởng, chương hoặc đoạn | Cơ bản |
| WIKI-05 | Duyệt toàn bộ hoặc một phần ý tưởng để tạo hồ sơ chính thức hoặc bổ sung hồ sơ đã có | Cơ bản khi mô-đun Ý tưởng khả dụng |
| WIKI-06 | Tra hồ sơ và gắn từ khóa Wiki trong Soạn thảo, mở hồ sơ ở khung phụ | Tra và xác nhận liên kết ở mức cơ bản. Khung phụ theo mức nâng cao của Soạn thảo |
| WIKI-07 | Ghi và tra trạng thái, thuộc tính hoặc quan hệ tại mốc/khoảng thời gian | Nâng cao cùng Timeline |
| WIKI-08 | Xem lịch sử thay đổi, căn cứ và cảnh báo tác động khi dời mốc | Nâng cao cùng Timeline |
| WIKI-09 | Ghi bản chất, vỏ bọc và thời điểm tiết lộ cho nhân vật hoặc độc giả | Nâng cao theo nhu cầu kể chuyện |

#### Loại hồ sơ ban đầu

| Loại | Trường gợi ý |
|---|---|
| **Nhân vật / sinh vật** | Danh tính, ngoại hình, xuất thân, năng lực, giới hạn, giọng nói và quan hệ |
| **Vật phẩm** | Hình dạng, công dụng, điều kiện kích hoạt, người tạo, người sở hữu, người giữ và người dùng |
| **Thuật ngữ** | Định nghĩa, cách viết, biến thể, cách đọc, bản dịch đã duyệt và ví dụ |
| **Địa điểm** | Mô tả, vị trí tương đối, nơi chứa hoặc thuộc về, khả năng tiếp cận |
| **Tổ chức / cộng đồng / giống loài** | Mô tả, vai trò, thành viên, phạm vi, đặc điểm hoặc mục đích |
| **Luật / quy tắc / hệ thống** | Điều kiện, phạm vi áp dụng, hệ quả, ngoại lệ và hệ thống liên quan |

Khi tạo hồ sơ, tác giả nhập tên làm việc và chọn loại hoặc để **Khác**. Các trường còn lại là tùy chọn. Một thanh kiếm có ý thức có thể mang cả loại **Vật phẩm** và **Nhân vật** dưới cùng một định danh. Bắt đầu với một tập quan hệ ngắn như **thuộc về**, **nằm trong**, **sở hữu**, **giữ hộ**, **là thành viên** và **liên quan đến**. Cho thấy hai đầu của quan hệ và vai trò của mỗi đầu khi mở hồ sơ. Các quan hệ khác trong tài liệu thuộc tính là danh mục tham khảo để mở rộng theo nhu cầu.

Hồ sơ có thể thuộc một truyện hoặc thuộc mục **Dùng chung** trong Thư viện. Một truyện có thể tham chiếu hồ sơ chung. Tên và bí danh là dữ liệu tra cứu, còn liên kết dùng ID ổn định. Đổi tên hồ sơ giữ các liên kết đang có. Tên trùng trả về các ứng viên để tác giả chọn. Khi sửa hồ sơ dùng chung, hiển thị phạm vi và các truyện đang tham chiếu trước những thay đổi có ảnh hưởng. Hồ sơ riêng có thể dùng khi một truyện cần phát triển dị bản riêng.

### 2. Duyệt ý tưởng thành hồ sơ Wiki chính thức

1. Từ ý tưởng hoặc thẻ duyệt, chọn **Đưa vào Wiki**. Tác giả có thể lấy toàn bộ ý hoặc chỉ phần được chọn.
2. Chọn phạm vi **Dùng chung** hoặc một truyện, rồi chọn **Tạo hồ sơ mới** hay **Bổ sung hồ sơ có sẵn**. Gợi ý hồ sơ trùng tên hoặc bí danh để đối chiếu. Tác giả chọn đích.
3. Xem trước tên, loại hồ sơ và thông tin sẽ bổ sung. Khi trường đã có giá trị khác, hiện cả hai để tác giả chọn giữ, thay hoặc bổ sung tùy loại trường. Nếu còn chi tiết bỏ ngỏ, có thể ghi là **Chưa xác định**.
4. Khi xác nhận và lưu thành công, Wiki lưu dữ kiện đã duyệt và một liên kết về ý tưởng nguồn. Ý tưởng giữ nội dung và vòng đời. Giao diện Ý tưởng hiển thị phần nào đã đưa vào Wiki và mở được hồ sơ đích.

**Chính thức** nghĩa là tác giả duyệt nội dung vào hồ sơ ở phạm vi đã chọn. Việc đó có thể xác lập thông tin nền từ trước khi viết chương. Ý tưởng đã đưa vào Wiki có thể vẫn **Chưa sử dụng** trong bản thảo. Trạng thái sử dụng theo bản thảo hoặc cảnh chỉ đổi khi có thao tác xác nhận ở đích tương ứng. Dữ kiện đã đưa vào Wiki có thể được biên tập độc lập. Sửa ý tưởng nguồn về sau giữ đường dẫn nguồn và cho tác giả chủ động mở một lượt duyệt mới.

Ghi hồ sơ và liên kết nguồn thành một thao tác có thể khôi phục. Nếu lưu bị ngắt, khôi phục về trạng thái nhất quán. Thử lại cùng lượt duyệt dùng cùng mã thao tác để tránh nhân đôi hồ sơ hoặc dữ kiện.

### 3. Mức nâng cao · Wiki theo mốc Timeline

**Timeline ghi quá trình. Wiki ghi trạng thái và quan hệ có hiệu lực tại mốc đang xét.** Ví dụ, Timeline ghi sự kiện chuyển giao một thanh kiếm. Wiki ghi ai sở hữu, ai giữ và tình trạng của kiếm trước và sau sự kiện. Nếu nhân vật cho mượn, quan hệ cầm giữ có thể đổi trong khi chủ sở hữu vẫn giữ nguyên.

| Thành phần | Cách ghi đề xuất |
|---|---|
| **Hồ sơ nền** | ID, tên, loại, mô tả và những thông tin nền do tác giả ghi. Có thể đánh dấu giá trị nền áp dụng từ mốc nào nếu đã biết |
| **Bản ghi trạng thái** | Hồ sơ, thuộc tính, giá trị, mốc bắt đầu, mốc kết thúc nếu có, phạm vi dòng thời gian và nguồn hoặc căn cứ nếu có |
| **Biến chuyển** | Liên kết từ trạng thái đến sự kiện có liên quan. Chọn rõ hiệu lực **trước**, **sau** hoặc **trong khoảng** nếu cùng một sự kiện cần xem nhiều giá trị |
| **Quan hệ có hiệu lực** | Hai đầu mối, loại quan hệ, chiều, khoảng hiệu lực, điều kiện và căn cứ nếu có |
| **Mốc chưa rõ** | Cho ghi quan hệ như **sau trận chiến** hoặc **trước khi nhân vật rời thành**. Hiện **Chưa xác định** khi dữ liệu chưa đủ để biết giá trị tại mốc đang xem |

Từ Wiki chọn **Tại mốc…** hoặc mở đúng ngữ cảnh từ Timeline. Bản cơ bản hiển thị hồ sơ tổng quan. Nếu tác giả đã ghi trạng thái theo thời gian, Wiki ghi rõ mốc và dòng đang xem. Chọn mốc trong Soạn thảo có thể lấy từ cảnh đang mở khi cảnh đã gắn sự kiện. Nếu cảnh có nhiều mốc hoặc chưa có mốc, cho tác giả chọn hoặc mở tổng quan.

- **Áp dụng theo hiệu lực.** Giá trị bắt đầu có hiệu lực tại mốc đã chọn và kết thúc ở mốc được ghi. Thuộc tính thay thế nhau có thể kết thúc tại lần thay đổi tiếp theo đã xác lập. Thuộc tính có thể cùng tồn tại, như nhiều kỹ năng, được tra theo từng mục. Khi hai giá trị loại trừ nhau chồng mốc hoặc thứ tự còn mơ hồ, hiện các bản ghi liên quan để tác giả xác nhận.
- **Dời sự kiện.** Các giá trị được neo theo sự kiện có thể kéo theo vị trí mới. Hiện trước các trạng thái, quan hệ và cảnh bị ảnh hưởng khi thay đổi có nhiều phụ thuộc. Mốc được ghi độc lập giữ hiệu lực đã khai báo. Nếu xóa sự kiện, giữ bản ghi Wiki và báo **Cần gắn lại**.
- **Tách dòng khi cần.** Tra trong dòng, nhánh hoặc lượt đang xét. Làm một dòng và mốc tương đối trước. Khi hỗ trợ vòng lặp hoặc tầng mộng, trạng thái thuộc lượt hay tầng đó cần quy chiếu rõ. Sự kiện một nhân vật chết trong mơ có thể ảnh hưởng đến ký ức của người mơ mà tình trạng sống của nhân vật trong dòng chính vẫn theo hồ sơ dòng chính.
- **Giữ nguồn.** Trạng thái có thể do tác giả xác lập trực tiếp, có căn cứ từ sự kiện, hoặc được ghi theo một đoạn. Di chuyển đoạn trong thứ tự kể cập nhật vị trí dẫn nguồn. Hiệu lực trong thế giới theo mốc mà tác giả đã chọn.

#### Ba mốc cần tra riêng

| Câu hỏi | Ví dụ về một tổ chức bị coi là phản diện |
|---|---|
| **Chuyện gì thật sự xảy ra, và khi nào?** | Tổ chức âm thầm bảo vệ vùng đất từ trước khi truyện bắt đầu |
| **Chuyện đó được kể hoặc hé lộ ở đâu?** | Độc giả thấy một manh mối ở chương 12 và được biết sự thật ở chương 40 |
| **Ai biết hoặc tin điều gì tại mốc đó?** | Một nhân vật biết từ sớm, nhân vật khác vẫn tin vào vỏ bọc tới sau chương 40 |

Mức mở rộng đầu tiên có thể lưu **Bản chất thật**, **Vỏ bọc** và liên kết đến cảnh tiết lộ. Theo dõi mức biết hoặc tin của từng nhân vật là đợt sau. Khi tra Wiki hoặc xuất gói bối cảnh theo chương, tác giả chọn chế độ xem đầy đủ hoặc giới hạn theo những gì đã tiết lộ tới chương đó. Mốc tiết lộ chưa có cần hiện **Chưa xác định** trong chế độ tác giả. Thông tin chưa được duyệt để lộ được giữ ngoài bản xuất giới hạn.

### 4. Dữ liệu và trạng thái dùng chung

| Bên ghi | Dữ liệu hoặc thao tác | Bên đọc và sử dụng |
|---|---|---|
| **Wiki** | Hồ sơ, loại, tên/bí danh, thuộc tính, quan hệ, bản ghi trạng thái và nguồn | Thư viện liệt kê đúng phạm vi. Soạn thảo tra tên, mở hồ sơ và gắn ID. Timeline hiển thị các biến chuyển đã nối |
| **Thư viện / lõi dự án** | Phạm vi truyện, mục dùng chung và quan hệ tham chiếu | Wiki giới hạn danh sách, tìm đúng truyện và cho biết bản ghi đang được dùng ở đâu |
| **Timeline** | Sự kiện, mốc, thứ tự thế giới, dòng thời gian và tình trạng mốc | Wiki tính giá trị tại mốc đang xem. Nếu Timeline bị ẩn, hồ sơ cơ bản vẫn mở và các liên kết đã ghi vẫn còn |
| **Soạn thảo / lõi tài liệu** | ID bản thảo, đoạn/cảnh, phiên bản và ngữ cảnh đang mở | Wiki đối chiếu nguồn và mở đúng đoạn. Soạn thảo gửi yêu cầu sửa hồ sơ qua Wiki và áp dụng khóa của khung |
| **Ý tưởng** | ID và nội dung được tác giả chọn để duyệt | Wiki lưu bản đã duyệt và liên kết nguồn. Ý tưởng hiển thị kết quả duyệt sau khi lưu thành công |
| **Ngôn ngữ & đối chiếu / Tìm kiếm** | Quy tắc tra tên, cấu hình ngôn ngữ và chỉ mục | Wiki giữ tên và thuật ngữ đã duyệt. Tìm kiếm nhận dữ liệu cho chỉ mục theo phạm vi và giới hạn tiết lộ khi có |

**Trạng thái xem** gồm hồ sơ đang mở, mốc đang chọn, góc nhìn và phạm vi hiển thị. Có thể lưu cục bộ. **Trạng thái trong truyện** gồm nội dung hồ sơ, mốc hiệu lực đã ghi, nguồn và liên kết. Dữ liệu này đi cùng dự án. Chỉ mục và kết quả tra theo mốc có thể dựng lại. Khi Wiki mở bên cạnh chương, đổi mốc chỉ thay ngữ cảnh hiển thị. Thay đổi dữ kiện cần một thao tác sửa rõ ràng.

### 5. Triển khai và nghiệm thu

| Đợt | Làm gì | Kiểm tra đạt |
|---|---|---|
| **1 · Wiki độc lập** | Kho hồ sơ, danh sách loại, phạm vi, quan hệ cơ bản và tìm kiếm | Tạo hồ sơ ngay khi chưa có chương và Timeline. Mở lại, tìm qua bí danh, đổi tên và kiểm tra liên kết giữ đúng ID |
| **2 · Nối Ý tưởng và Soạn thảo** | Duyệt một phần ý tưởng, bổ sung hồ sơ, tra và xác nhận từ khóa Wiki | Chọn một đoạn của ý tưởng, duyệt vào hồ sơ có sẵn, thử lưu lỗi và thử lại. Kiểm tra ý tưởng gốc còn nguyên, hồ sơ ghi đúng một lượt và trạng thái dùng trong bản thảo giữ theo đích |
| **3 · Trạng thái theo mốc** | Nối Wiki với một dòng Timeline, ghi trạng thái trước/sau và cảnh báo tác động | Thử thanh kiếm được cho mượn rồi trả. Tra trước, trong và sau khoảng mượn. Dời mốc trả và xem đúng quan hệ cầm giữ thay đổi. Thử mốc không rõ và mốc bị xóa |
| **4 · Tiết lộ và mở rộng** | Bản chất/vỏ bọc, cảnh tiết lộ, truy vấn theo chương. Mở rộng nhánh, tầng và người biết khi có nhu cầu | Dời cảnh tiết lộ sang chương khác, kiểm tra chế độ tra theo chương đổi tương ứng. Tra trạng thái trong thế giới vẫn theo mốc hiệu lực. Thử gói bối cảnh giới hạn tiết lộ |

Có thể gác lại sơ đồ quan hệ tương tác, hệ luật tự suy diễn, cảnh báo nhất quán toàn truyện, phân tích tự động toàn bộ bản thảo và mô hình nhận thức chi tiết cho mọi nhân vật. Trước mắt đo thời gian mở hồ sơ, tìm kết quả đầu tiên, tra trạng thái tại mốc và lưu lượt duyệt. Dùng bộ truyện mẫu có bí danh trùng, nhiều loại hồ sơ và mốc thiếu dữ kiện.

### Tài liệu đối chiếu

- [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · trọng tâm các nhóm 2, 5–9, 12 và ba trục của một chi tiết
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](#mo-dun-03)

---

<a id="mo-dun-05"></a>

## 05. Timeline

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_905ca5d545dc8191896efe2529fae5ca&account_id=personal)

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Timeline cơ bản cho tác giả xem truyện **theo thứ tự chương và cảnh**. Khi nối Wiki cơ bản, tác giả biết chương nào có nhân vật hoặc vật phẩm nào. Mức nâng cao bổ sung hai cách xem: **các tuyến góc nhìn song song** và **thời gian trong thế giới truyện**, từ lịch sử trước truyện đến các nhánh, vòng lặp hoặc hành trình xuyên thời gian.

### 1. Mức cơ bản · Tuyến tính theo chương

| Mã | Yêu cầu | Phạm vi |
|---|---|---|
| TL-01 | Xem và thu gọn/mở rộng Timeline theo truyện, quyển, chương và cảnh | Cơ bản |
| TL-02 | Gắn Arc theo phạm vi chương hoặc cảnh, xem và lọc theo Arc | Cơ bản |
| TL-03 | Ghi cảnh dự kiến, gắn cảnh đã viết vào tài liệu và mở đúng vị trí trong Soạn thảo | Cơ bản |
| TL-04 | Xem nhân vật, vật phẩm có mặt hoặc được nhắc trong chương/cảnh qua Wiki | Cơ bản khi có Wiki |
| TL-05 | Dời mục còn ít phụ thuộc, xem tác động trước khi dời mục đã có ràng buộc | Cơ bản cho thứ tự kể, mở rộng theo thời gian |
| TL-06 | Xem các tuyến góc nhìn song song, căn theo chương/cảnh hoặc thời gian thế giới | Nâng cao |
| TL-07 | Ghi sự kiện, lịch sử trước truyện, mốc bắt đầu và thứ tự/thời lượng trong thế giới | Nâng cao |
| TL-08 | Tạo dòng theo nhân vật, địa điểm hoặc tuyến, kết hợp Wiki để tra trạng thái ở mốc đã chọn | Nâng cao |
| TL-09 | Ghi nhánh, lượt lặp, tầng thực tại và điểm đi/đến khi du hành | Nâng cao, triển khai sau |

#### Cách tổ chức màn hình

| Cấp xem | Nội dung chính |
|---|---|
| **Truyện** | Các quyển và chương theo thứ tự kể, gồm cả chương ngoài quyển. Có thể thu gọn từng quyển |
| **Quyển** | Danh sách chương và các Arc có phần diễn ra trong quyển |
| **Arc** | Tên chặng, mốc mở/khép nếu có, danh sách chương hoặc cảnh thuộc chặng |
| **Chương** | Thứ tự cảnh, tóm tắt ngắn và các mục Wiki đã gắn |
| **Cảnh** | Tiêu đề/tóm tắt, phạm vi trong bản thảo nếu đã có, lối mở Soạn thảo và mục Wiki liên quan |

Cấu trúc chính là **Truyện → Quyển nếu có → Chương → Cảnh**. Mình đề xuất hiển thị **Arc như một lớp phủ** lên cấu trúc này. Tác giả vẫn có thể bấm vào Arc để xem các chương/cảnh của chặng. Một chương có thể đứng ngoài mọi Arc, và một cảnh có thể góp vào hai Arc. Arc được phép trải qua nhiều quyển. Đổi bộ lọc Arc giữ thứ tự kể của các mục còn hiển thị.

Tác giả có thể lập cảnh dự kiến bằng tên hoặc tóm tắt trước khi có đoạn văn, rồi gắn vào tài liệu khi đã viết. Cảnh dùng định danh ổn định. Đổi chương, quyển hoặc tiêu đề giữ các liên kết còn hợp lệ. Một bản thảo độc lập có thể mở danh sách cảnh của riêng nó. Timeline dùng chung trong Thư viện có thể tồn tại ở phạm vi độc lập và được mở hoặc tham chiếu khi tác giả tổ chức dự án.

#### Wiki cơ bản · Chương nào có ai và có gì

- Tác giả gắn nhân vật hoặc vật phẩm trực tiếp ở cấp chương, hoặc gắn ở một cảnh cụ thể. Chương tổng hợp các mục từ cảnh bên trong cùng những mục đã gắn ở cấp chương.
- Hai nhãn đề xuất là **Có mặt** và **Được nhắc**. Cùng một nhân vật có thể có mặt ở cảnh A và chỉ được nhắc ở cảnh B. Tổng hợp chương hiển thị một hồ sơ kèm các cảnh liên quan. Liên kết cấp chương chỉ xác định thông tin ở cấp chương.
- Soạn thảo có thể gợi ý tên và bí danh khớp từ Wiki. Tác giả xác nhận đúng hồ sơ và loại liên kết. Ví dụ, một tên xuất hiện trong lời kể có thể chỉ là lời nhắc đến. Nếu Wiki đang ẩn, Timeline cơ bản vẫn sắp xếp chương và cảnh.

Phần này chỉ hiển thị **sự xuất hiện hoặc được nhắc**. Khi bật kết hợp nâng cao với Wiki, tác giả có thể tra thêm sức khỏe, kỹ năng, quyền sở hữu hoặc các trạng thái khác tại một mốc xác định.

### 2. Mức nâng cao · Các cách xem song song

| Cách xem | Trục sắp xếp | Điều tác giả có thể làm |
|---|---|---|
| **Theo thứ tự kể** | Quyển, chương và cảnh | Kiểm tra người đọc gặp chi tiết lúc nào, tìm hồi tưởng hoặc lần thuật lại |
| **Các làn góc nhìn (POV)** | Chương/cảnh hoặc cùng một trục thời gian thế giới | Đặt các cảnh của nhiều người kể cạnh nhau, theo dõi đổi góc nhìn và các cảnh đồng thời |
| **Theo thời gian thế giới** | Mốc, khoảng và thứ tự tương đối | Ghi lịch sử trước truyện, điểm bắt đầu câu chuyện trong thế giới, sự kiện trong truyện và hệ quả về sau |
| **Theo đối tượng hoặc tuyến** | Dùng chung trục đang xem | Lọc theo nhân vật, vật phẩm, địa điểm, Arc hoặc tuyến truyện, ví dụ theo dõi một vật phẩm qua nhiều người giữ |

Một sự kiện có thể được kể qua nhiều cảnh. Ví dụ, một trận chiến xảy ra một lần trong thế giới, hiện qua góc nhìn A ở chương 3 và góc nhìn B ở chương 15. Hai cảnh có hai vị trí kể và cùng tham chiếu một sự kiện. Khi mở trên trục thế giới, hai cảnh có thể căn theo cùng mốc. Nếu chưa có mốc, giữ cảnh trong nhóm **Chưa định thời gian**. Trong một cảnh có nhiều góc nhìn, có thể hiện cảnh ở nhiều làn và truy về cùng định danh cảnh.

**Mốc bắt đầu câu chuyện trong thế giới** do tác giả đặt và có thể dùng làm mốc 0. Chương đầu vẫn có thể kể một biến cố xảy ra trước hoặc sau mốc đó. Lịch sử có thể ghi bằng ngày, khoảng, niên đại hư cấu hoặc quan hệ **trước**, **sau**, **đồng thời**. Tác giả có thể ghi hai sự kiện cùng xảy ra ở hai nơi, sự kiện kéo dài hoặc bước nhảy thời gian. Khi chỉ biết A xảy ra trước B, giao diện giữ thứ tự tương đối và thể hiện phần khoảng cách chưa biết. Mốc dự kiến và mốc đã xác lập được đánh dấu riêng khi cần.

#### Du hành thời gian, nhánh và vòng lặp

| Tình huống | Dữ liệu cần giữ |
|---|---|
| **Nhân vật đi từ năm 220 về năm 160** | Mốc đi, mốc đến và quan hệ du hành. Theo lịch thế giới, năm 160 được xếp trước năm 220. Trong trải nghiệm của nhân vật, mốc đi được theo sau bởi mốc đến |
| **Một ngày lặp lại** | Dòng, lượt lặp, mốc đặt lại và sự kiện thuộc từng lượt. Liên kết các lần lặp tương ứng để so sánh |
| **Một lựa chọn tạo nhánh khác** | Điểm rẽ, nhánh gốc và nhánh mới. Ghi rõ phạm vi chính thống hoặc giả định. Hai nhánh có thể tham chiếu lịch sử chung trước điểm rẽ |
| **Giấc mơ, mô phỏng hoặc thế giới lồng** | Tầng thực tại của sự kiện, quan hệ với cảnh đang kể và các hệ quả đã xác nhận đi qua tầng |

Các khả năng này dùng sau khi dòng thế giới đơn và liên kết cảnh–sự kiện đã ổn. Mô hình giữ chỗ cho định danh dòng, lượt và tầng từ đầu. Tác giả có thể mở từng phần theo nhu cầu của truyện.

### 3. Chỉnh sửa, phụ thuộc và quyền quyết định

- **Đổi thứ tự kể** dùng lệnh của nơi sở hữu cấu trúc chương hoặc cảnh. **Dời mốc thế giới** dùng lệnh riêng của Timeline. Giao diện ghi rõ trục đang chỉnh. Dời một cảnh hồi tưởng sang chương khác có thể đổi mốc tiết lộ cho độc giả. Mốc của sự kiện mà cảnh thuật lại vẫn theo dữ liệu thế giới đã xác lập.
- Với mục ít ràng buộc, cho kéo thả và hoàn tác. Khi có phụ thuộc, hiện vùng ảnh hưởng trước khi lưu, chẳng hạn cảnh liên quan, dữ kiện Wiki neo theo sự kiện, quan hệ trước/sau hoặc mốc tiết lộ. Phân biệt tác động đã biết, khả năng mâu thuẫn và dữ liệu còn thiếu. Cho chọn áp dụng, sửa điều kiện hoặc hủy. Những chỉnh sửa khác như sửa nội dung chương và xác nhận lại dữ kiện Wiki cần thao tác rõ ràng.
- Tác giả có thể ẩn cảnh báo trong lúc viết và mở lại khi rà soát. Khi neo cảnh hoặc sự kiện mất đích, giữ dữ liệu và hiện **Cần gắn lại**. Cảnh báo dựa theo phạm vi thay đổi, có đường mở về mục liên quan.

### 4. Hợp đồng giữa các mô-đun

| Bên sở hữu | Dữ liệu chia sẻ | Cách dùng |
|---|---|---|
| **Thư viện / lõi dự án** | Truyện, quyển, tài liệu và thứ tự chương | Timeline dựng trục kể. Lệnh đổi thứ tự đi qua cùng dịch vụ dự án |
| **Soạn thảo / lõi tài liệu** | ID tài liệu, nội dung, phiên bản và vị trí đoạn được neo | Timeline mở cảnh đúng chỗ. Trạng thái khung phụ và khóa sửa do Soạn thảo điều phối |
| **Timeline** | Cảnh đã đăng ký, Arc và quan hệ thành viên, sự kiện, mốc, POV và quan hệ giữa lần kể với sự kiện | Soạn thảo mở cảnh. Wiki dùng mốc để tra hiệu lực. Thư viện có thể mở Timeline trong truyện hoặc phạm vi dùng chung |
| **Wiki** | Hồ sơ, định danh, bí danh, thuộc tính và quan hệ theo mốc | Timeline gắn ID của mục có mặt/được nhắc vào cảnh, chương hoặc sự kiện. Khi tác giả yêu cầu, mở Wiki tại mốc tương ứng |
| **Ý tưởng** | ID ý tưởng và quan hệ sử dụng đã xác nhận | Timeline tham chiếu ý tưởng dự kiến hoặc hiển thị nơi gieo/thu hoạch. Khi phát triển thành cảnh, giữ liên kết về ý tưởng nguồn |

Quan hệ **có mặt/được nhắc** ghi theo đích chương hoặc cảnh và ID hồ sơ. Kết quả tổng hợp có thể dựng lại. Trạng thái hiệu lực thuộc Wiki, còn diễn biến thuộc Timeline. Dữ liệu về điều được tiết lộ theo từng chương có thể liên kết cảnh với dữ kiện Wiki. Trạng thái xem như mốc đang chọn, làn đang mở và bộ lọc có thể lưu ở máy.

### 5. Thứ tự triển khai và nghiệm thu

| Đợt | Việc làm | Ca đạt |
|---|---|---|
| **1 · Tuyến kể** | Truyện, quyển, chương ngoài quyển, cảnh dự kiến và Arc | Hai Arc chồng lấn và một chương ngoài quyển đều hiển thị đúng thứ tự. Có thể mở cảnh từ Timeline khi đã gắn bản thảo |
| **2 · Wiki cơ bản** | Gắn và tổng hợp nhân vật/vật phẩm theo chương và cảnh | Một nhân vật có mặt ở một cảnh và được nhắc ở cảnh khác. Chương hiện một hồ sơ, truy được cả hai cảnh. Một vật phẩm chỉ gắn ở cấp chương giữ đúng phạm vi |
| **3 · Một dòng thế giới và POV** | Lịch sử trước truyện, mốc bắt đầu, sự kiện tương đối, các làn POV và nối Wiki tại mốc | Một trận chiến được kể hai lần, vẫn là một sự kiện. Dời cảnh kể sau sang chương khác giữ đúng mốc thế giới. Dời mốc thế giới hiện cảnh báo cho các dữ kiện neo theo sự kiện |
| **4 · Thời gian phức tạp** | Nhánh, du hành, lượt lặp và tầng thực tại | Lịch thế giới và thứ tự trải nghiệm cho kết quả riêng trong ca 220 → 160. Hai lượt lặp và hai nhánh giữ đúng phạm vi sự kiện và trạng thái |

Có thể gác lại lịch hư cấu có quy tắc quy đổi phức tạp, tự dựng Timeline từ toàn bộ bản thảo và suy diễn nghịch lý tự động. Đo từ bản thử thời gian mở truyện nhiều chương, đổi bộ lọc/làn, chọn sự kiện và lập danh sách tác động. Bắt đầu với một truyện mẫu nhỏ có chương ngoài quyển, Arc chồng lấn và một sự kiện được kể hai lần. Sau đó đo thêm trên tập có hàng trăm chương.

### Tài liệu đối chiếu

- [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · trọng tâm các nhóm 2–4, 7–9 và ba trục của một chi tiết
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](#mo-dun-04)
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](#mo-dun-03)

---

<a id="mo-dun-06"></a>

## 06. Tìm kiếm

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_3a7eae74f4cc8191a5bc2fb86e8a57ca&account_id=personal)

**Trạng thái** · Đề xuất thiết kế

Tìm kiếm giúp tác giả mở lại đúng đoạn đã viết, tra hồ sơ đang cần và tìm các chi tiết đã được ghi nhận trong Wiki hoặc Timeline. Mô-đun dùng chỉ mục cục bộ và mở kết quả ở nơi sở hữu dữ liệu.

### 1. Ba mức tìm kiếm

| Mã | Mức | Yêu cầu |
|---|---|---|
| TK-01 | Cơ bản | Tìm trong tiêu đề và nội dung bản thảo thuộc một truyện, kể cả chương ngoài quyển |
| TK-02 | Cơ bản | Tìm hồ sơ Wiki theo tên, bí danh và nội dung trong phạm vi truyện, gồm hồ sơ dùng chung mà truyện đã tham chiếu |
| TK-03 | Cơ bản | Xem đoạn trích, vị trí, loại kết quả và mở đúng bản thảo hoặc hồ sơ |
| TK-04 | Nâng cao | Lọc theo loại dữ liệu, truyện, quyển hoặc tag khi nguồn có tag. Có thể chọn nhiều truyện, mục Dùng chung hoặc bản thảo độc lập |
| TK-05 | Nâng cao | Tìm theo quan hệ đã ghi, chẳng hạn nhân vật được nhắc ở chương nào, vật phẩm thuộc về ai, ý tưởng đã được dùng ở đâu |
| TK-06 | Chuyên sâu | Tìm cảnh theo tiêu đề, tóm tắt, nội dung đã neo, Arc, POV, nhân vật, vật phẩm, địa điểm hoặc sự kiện liên quan |
| TK-07 | Chuyên sâu | Tìm trạng thái Wiki theo thuộc tính, giá trị, mốc hoặc khoảng thời gian, trong dòng thời gian đã chọn |
| TK-08 | Xuyên suốt | Giữ chỉ mục khớp theo phiên bản nguồn, hiển thị phạm vi thật của kết quả và xử lý khi kết quả đã thay đổi |

**Mức cơ bản.** Ô tìm kiếm mặc định ở truyện đang mở. Nhập tên nhân vật, một câu thoại hoặc một cụm từ và nhận hai nhóm **Bản thảo** và **Wiki**. Kết quả bản thảo có tiêu đề, đường dẫn quyển/chương và đoạn trích khớp. Kết quả Wiki hiện tên hồ sơ, loại và bí danh nếu khớp qua bí danh. Ưu tiên tên hoặc tiêu đề khớp chính xác. Tìm–thay trong tài liệu đang mở vẫn thuộc Soạn thảo.

Khi mở tìm kiếm từ bản thảo độc lập, dùng phạm vi bản thảo hiện tại và Wiki dùng chung phù hợp. Khi chưa mở truyện, cho chọn phạm vi trước khi chạy. Tìm có dấu là chế độ mặc định. Tìm không dấu là lựa chọn riêng. Kết quả tô đúng đoạn nguồn kể cả khi chuỗi dùng để so khớp khác cách mã hóa của văn bản gốc. Để mở đúng đoạn, lưu định danh tài liệu, vị trí hoặc neo và phiên bản tại lúc lập chỉ mục.

**Mức nâng cao.** Hiện bộ lọc trước khi cần một cú pháp truy vấn riêng. Tác giả có thể chọn **Truyện A + Truyện B**, loại **Vật phẩm**, rồi tìm theo quan hệ **Được giữ bởi → Ren**. Hồ sơ dùng chung có thể khớp ở nhiều truyện. Hiện một hồ sơ cùng các phạm vi khớp và các quan hệ tương ứng. Hai hồ sơ khác ID vẫn hiện riêng dù trùng tên.

Quan hệ có hướng và loại rõ ràng, ví dụ **Có mặt** khác **Được nhắc**, **Sở hữu** khác **Giữ hộ**. Ở mức này, tìm kiếm trả về các quan hệ đã ghi trong dữ liệu, kèm nguồn xác nhận. Truy vấn về quan hệ đang có hiệu lực tại một mốc thuộc mức chuyên sâu. Có thể đưa **Ý tưởng**, **Cảnh** hoặc **Sự kiện** vào bộ lọc khi mô-đun tương ứng cung cấp dữ liệu phù hợp. Tìm theo nhiều chặng quan hệ hoặc tự suy diễn quan hệ có thể triển khai sau.

### 2. Mức chuyên sâu · Tìm cảnh

Một kết quả cảnh cần mở được **đúng cảnh**. Tìm theo tiêu đề hoặc tóm tắt có thể trả về cảnh dự kiến dù bản thảo chưa được viết. Tìm theo nội dung dùng văn bản nằm trong phạm vi đoạn của cảnh. Tìm theo người, vật, POV hoặc địa điểm dùng liên kết được ghi ở cảnh hoặc ở sự kiện mà cảnh đã được gắn, với nguồn hiển thị rõ.

Ví dụ, truy vấn **cảnh Hope có mặt, có POV của Ren, trong Arc Cây Thông Thiên** kết hợp ba điều kiện. Nếu Hope chỉ được gắn vào cả chương, kết quả có thể ghi **Có liên kết ở cấp chương** trong phần cần đối chiếu. Chỉ những cảnh đủ dữ kiện mới xuất hiện trong nhóm khớp. Bộ lọc có thể đổi sang **Được nhắc** nếu tác giả đang tìm đoạn người khác nói về Hope.

Một sự kiện có thể được kể qua nhiều cảnh. Khi tìm cảnh, có thể trả nhiều lần kể, mỗi kết quả mở đúng chương và POV. Khi tìm sự kiện, hiện một sự kiện và danh sách cảnh thuật lại. Cảnh có nhiều mốc hoặc chưa gắn mốc vẫn có thể tìm theo văn bản và các liên kết đã ghi. Tìm theo chương dựa trên thứ tự kể. Tìm theo thời gian thế giới dựa trên mốc Timeline.

### 3. Mức chuyên sâu · Tìm trạng thái Wiki theo mốc hoặc khoảng

Tác giả chọn **hồ sơ hoặc loại hồ sơ**, **thuộc tính**, **giá trị** và **mốc/khoảng**. Truy vấn dùng dòng thế giới hiện hành, với lựa chọn nhánh, lượt hoặc tầng khi truyện có dữ liệu tương ứng. Ví dụ, tìm **vật phẩm do Ren giữ trong khoảng từ khi mượn kiếm đến khi rời thành**.

| Cách hỏi | Cách khớp |
|---|---|
| **Tại một mốc** | Trạng thái có hiệu lực tại mốc đã chọn. Nếu sự kiện tạo biến chuyển, cho chọn trước hoặc sau sự kiện khi có dữ liệu |
| **Có lúc trong khoảng** | Trạng thái có ít nhất một phần thời gian hiệu lực giao với khoảng tìm |
| **Suốt khoảng** | Giá trị được xác lập xuyên suốt khoảng tìm. Nếu có đoạn thiếu dữ liệu, hiển thị chưa đủ căn cứ |
| **Thay đổi trong khoảng** | Có biến chuyển được ghi nhận trong khoảng, kèm giá trị trước/sau và sự kiện nếu có. Có thể bổ sung sau ba phép tra đầu |

Ví dụ, Ren giữ kiếm từ ngày 12 đến lúc trả vào ngày 15. Truy vấn **Có lúc trong khoảng ngày 10–20** trả về kiếm và khoảng giữ. Truy vấn **Suốt khoảng ngày 10–20** không khớp. Khi tra đúng mốc trả kiếm, kết quả tùy vào phía **trước** hay **sau** mốc. Dùng quy ước chung của Wiki cho đầu và cuối hiệu lực. Bộ chọn khoảng theo ngày hiển thị rõ các ngày được tính.

Khi dữ liệu chỉ ghi **sau trận chiến**, dùng quan hệ tương đối nếu đủ để kết luận. Khoảng thiếu mốc hoặc trạng thái có xung đột hiện **Cần đối chiếu** riêng với kết quả xác nhận. Không tự lấy trạng thái mới nhất hoặc dùng thứ tự chương để lấp khoảng trống. Dữ kiện ở một nhánh hoặc tầng chỉ khớp trong phạm vi phù hợp.

Mỗi kết quả cho biết **hồ sơ**, **thuộc tính và giá trị**, **phần khoảng khớp**, **dòng thời gian** và **căn cứ nếu có**. Từ đây, tác giả có thể mở Wiki tại đúng mốc hoặc mở sự kiện trong Timeline. Khi dùng chế độ giới hạn tiết lộ, áp dụng giới hạn từ Wiki cho cả đoạn trích, bí danh, gợi ý và số lượng kết quả.

### 4. Dữ liệu chia sẻ và cách giữ kết quả đúng

| Nguồn | Dữ liệu Tìm kiếm đọc | Đích mở kết quả |
|---|---|---|
| **Thư viện / lõi dự án** | Phạm vi, quyền tham chiếu, vị trí và thứ tự chương | Truyện, quyển hoặc bản thảo |
| **Soạn thảo / kho tài liệu** | Văn bản đã lưu, ID tài liệu, phiên bản và vị trí đoạn. Bản đang sửa có thể có kết quả riêng được ghi rõ | Đúng đoạn trong tài liệu |
| **Ý tưởng** | Tiêu đề, nội dung, tag, phạm vi và liên kết sử dụng | Ý tưởng hoặc bản thảo sử dụng |
| **Wiki** | Hồ sơ, tên và bí danh, quan hệ, lịch sử trạng thái, căn cứ và giới hạn tiết lộ | Hồ sơ hoặc trạng thái tại mốc |
| **Timeline** | Cảnh, neo văn bản, POV, Arc, sự kiện, thứ tự kể, mốc và dòng thế giới | Cảnh hoặc sự kiện tương ứng |

Chỉ mục là dữ liệu phục vụ tra cứu. Khi nội dung đổi, cập nhật theo ID và phiên bản đã lưu. Khi bản thảo được chuyển truyện hoặc hồ sơ đổi phạm vi, áp dụng phạm vi mới trước khi hiện đoạn trích. Khi chỉ mục đang cập nhật, hiển thị trạng thái kiểm tra. Nếu tài liệu đã đổi khi người dùng mở kết quả, thử đối chiếu lại neo với phiên bản hiện tại và báo khi không xác định được đúng đoạn.

Tìm kiếm cơ bản dùng được với dữ liệu đang có. Tìm cảnh cần cảnh hoặc liên kết đã ghi. Tìm trạng thái theo khoảng cần Wiki theo thời gian và các dữ kiện Timeline đủ để xác định hiệu lực. Khi chưa đủ, giao diện chỉ ra điều kiện thông tin còn thiếu. Chỉ mục và bộ lọc có thể lưu cục bộ. Truy vấn chỉ đọc dữ liệu sáng tác.

### 5. Thứ tự triển khai và nghiệm thu

| Đợt | Việc làm | Ca đạt |
|---|---|---|
| **1 · Từ khóa trong truyện** | Lập chỉ mục văn bản và Wiki, nhóm kết quả, tô đoạn và mở đúng vị trí | Cụm từ có dấu tìm được trong chương ngoài quyển. Bí danh mở đúng hồ sơ. Sau khi sửa đoạn, kết quả mở đúng neo mới hoặc báo cần tìm lại |
| **2 · Nhiều loại và nhiều truyện** | Bộ lọc, quan hệ có kiểu, nhóm hồ sơ dùng chung | Hai hồ sơ trùng tên ở hai truyện hiện riêng. Một hồ sơ chung tham chiếu từ hai truyện chỉ có một bản ghi trong danh sách |
| **3 · Tìm cảnh** | Chỉ mục cảnh, truy vấn nhiều điều kiện, đích mở Soạn thảo | Một trận chiến được kể hai lần cho hai kết quả cảnh và một kết quả sự kiện. Liên kết chỉ có ở cấp chương được ghi đúng mức |
| **4 · Trạng thái theo thời gian** | Tra tại mốc, giao khoảng, suốt khoảng và trạng thái thiếu dữ kiện | Ca mượn kiếm trả đúng phạm vi hiệu lực. Mốc thiếu, nhánh khác và dữ kiện chưa tiết lộ không bị trộn vào kết quả xác nhận |

Đo thời gian đến kết quả đầu tiên, tỷ lệ mở đúng vị trí, thời gian cập nhật sau khi lưu và thời gian trả truy vấn cảnh hoặc trạng thái. Chạy trên truyện ngắn và truyện nhiều chương. Gác tìm theo ngữ nghĩa, hỏi đáp tự do và tự suy luận từ các đoạn chưa có liên kết cho tới khi luồng tra theo dữ liệu đã ghi hoạt động ổn định.

### Tài liệu liên quan

- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](#mo-dun-03)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](#mo-dun-04)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](#mo-dun-05)

---

<a id="mo-dun-07"></a>

## 07. Ngôn ngữ & đối chiếu

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_711313786244819192c23380a851e138&account_id=personal)

**Trạng thái** · Đề xuất thiết kế

Mô-đun quản lý ngôn ngữ và quan hệ giữa các bản văn của cùng một nội dung. Tác giả có thể mở hai hoặc ba bản để so sánh, theo dõi bản dịch dựa trên phiên bản gốc nào, và chuẩn bị một chương kèm thuật ngữ cùng ngữ cảnh để chuyển cho người dịch hoặc biên tập viên.

### 1. Phạm vi

| Mã | Yêu cầu | Mức |
|---|---|---|
| NDO-01 | Ghi ngôn ngữ ở cấp bản thảo, cho đổi ngôn ngữ của đoạn khi cần | Cơ bản cho bản thảo, mở rộng theo đoạn |
| NDO-02 | Quản lý v1, v2, v3… của từng bản thảo, đặt tên riêng và chọn bản chính đang dùng | Cơ bản |
| NDO-03 | Đánh dấu một bản thảo là bản dịch, ghi ngôn ngữ đích và liên kết về bản nguồn | Cơ bản |
| NDO-04 | Mở hai hoặc ba bản song song trong Soạn thảo, chọn đúng ngôn ngữ và phiên bản và trạng thái khóa của từng khung | Cơ bản của luồng đối chiếu, dùng khả năng khung phụ của Soạn thảo |
| NDO-05 | Đối chiếu theo cảnh hoặc đoạn, ghi lần rà, chỉ ra phần nguồn đã thay đổi | Nâng cao |
| NDO-06 | Tra tên và thuật ngữ Wiki đa ngôn ngữ, hiển thị biến thể đã duyệt và chỗ còn thiếu | Cơ bản cho tên và thuật ngữ, nâng cao theo ngữ cảnh |
| NDO-07 | Chuẩn bị chương kèm ngữ cảnh, chọn phạm vi tiết lộ và xem trước khi xuất | Nâng cao |

Ngôn ngữ bản thảo, ngôn ngữ giao diện và thiết lập vùng có giá trị riêng. Lưu mã ngôn ngữ theo BCP 47, ví dụ `vi`, `en`, `en-US` hoặc `en-GB`. Từng khung áp dụng ngôn ngữ bản đang mở cho bộ đếm và công cụ ngôn ngữ phù hợp. Có thể khai báo một lá thư tiếng Anh bên trong bản thảo tiếng Việt. Văn bản tác giả nhập giữ nguyên qua đổi ngôn ngữ giao diện, lưu và xuất.

### 2. Bản thảo, phiên bản và bản dịch

| Cấp dữ liệu | Vai trò |
|---|---|
| **Bản thảo / Document** | ID ổn định, ngôn ngữ chính, vai trò bản gốc, bản dịch hoặc bản văn độc lập. Liên kết với mục chương hoặc nội dung chung khi phù hợp |
| **Phiên bản do tác giả quản lý** | Thuộc một Doc, có ID riêng, số thứ tự mặc định v1, v2, v3… và tên tự đặt. Có thể tạo từ bản đang viết hoặc một bản cũ |
| **Lần lưu nội dung** | Mốc kỹ thuật bên trong một phiên bản, dùng để phục hồi và xác định chính xác văn bản đã rà hoặc đã xuất |

Đề xuất tổ chức một chương như sau:

| Bản thảo | Phiên bản hiển thị | Nguồn ghi nhận |
|---|---|---|
| **Bản gốc · vi** | **VI v1 · Bản đầu**, **VI v2 · Sửa đoạn kết** | Cùng một Doc tiếng Việt |
| **Bản dịch · en** | **EN v1 · Dịch thô**, **EN v2 · Rà giọng thoại** | Một Doc tiếng Anh liên kết với Doc nguồn. Mỗi phiên bản dịch ghi mốc nguồn đã dùng |

Số phiên bản chạy riêng trong mỗi Doc. **EN v2** có thể dịch từ **VI v1**. Quan hệ nguồn lưu theo ID Doc, ID phiên bản và mốc nội dung của bản đã dùng khi dịch hoặc rà. Điều này cho phép phát hiện cả trường hợp tác giả sửa **VI v1** mà chưa tạo **VI v2**. Tên phiên bản dùng để đọc và đổi được. Định danh và liên kết vẫn theo cùng bản.

Nút **Tạo phiên bản mới** sao chép nội dung từ phiên bản được chọn để tác giả sửa riêng. **Đặt làm bản chính** chọn phiên bản đại diện của Doc khi mở từ Thư viện hoặc khi tìm kiếm mặc định. Đổi bản chính của nguồn đưa các bản dịch liên quan vào diện kiểm tra theo mốc đã rà. Một bản lưu tự động ghi vào phiên bản đang sửa. Lượt lưu kỹ thuật đi theo cơ chế phục hồi của Soạn thảo. Khi một lượt rà tham chiếu đến nội dung đã lưu, cần giữ mốc đó hoặc một bản chụp tương đương để vẫn so sánh được sau khi dọn lịch sử tự lưu.

Nếu một chương hoặc bản thảo được chuyển quyển hay chuyển vị trí, bản dịch vẫn liên kết theo định danh. Khi phiên bản nguồn tạm thời không mở được, giữ bản dịch và báo **Thiếu bản nguồn**. Nếu bản chính mới có nội dung khác, giữ cả hai mốc để tác giả quyết định cập nhật bản dịch sang bản nào.

### 3. Quan hệ với Soạn thảo

Soạn thảo cung cấp giao diện **một khung chính và tối đa hai khung phụ**. Mỗi khung hiện tên bản, ngôn ngữ, số/tên phiên bản, trạng thái lưu và khóa sửa. Ví dụ:

- **VI v1 + VI v2** để rà hai lần viết.
- **VI v2 + EN v1** để dịch hoặc biên tập.
- **VI v2 + EN v1 + EN v2** để rà hai biến thể dịch cùng nguồn.

Khung phụ tuân theo khóa của Soạn thảo. Với hai khung trỏ cùng cặp Doc–phiên bản, chỉ một khung được ghi tại một thời điểm. Hai phiên bản khác nhau có thể mở để sửa riêng nếu được mở khóa. Mỗi thao tác lưu, tìm–thay, hoàn tác và đếm chữ dùng đúng cặp Doc–phiên bản. Điểm **Viết tiếp** giữ bản đang làm việc ở khung chính. Mở một phiên bản chỉ để tham chiếu ghi đúng vai trò khi có lịch sử mở.

Đợt đầu cho mở song song và điều hướng thủ công. Sau đó cho liên kết chương/cảnh, bấm sang đoạn tương ứng và tùy chọn cuộn đồng bộ theo phần đã liên kết. Một đoạn nguồn có thể ứng với nhiều đoạn dịch, hoặc nhiều đoạn nguồn được gộp thành một đoạn dịch. Khi chưa có ánh xạ, mỗi khung cuộn độc lập.

**Trạng thái rà bản dịch** có thể gồm **Chưa rà**, **Đã rà** và **Cần rà**. Lượt rà lưu phiên bản và mốc nội dung của cả hai phía. Khi nguồn đổi, Lilikan chỉ ra cảnh hoặc đoạn bị ảnh hưởng nếu có neo. Khi bản dịch đã rà bị sửa, ghi rõ phần dịch nào đã thay đổi sau lượt rà. So sánh phiên bản nguồn dựa trên chênh lệch của nguồn. Tác giả xác nhận việc chỉnh dịch hoặc giữ bản hiện tại sau khi xem.

### 4. Wiki đa ngôn ngữ và gói ngữ cảnh

**Wiki giữ một hồ sơ cho cùng một thực thể**, với tên gốc, tên hiển thị, bí danh và thuật ngữ theo ngôn ngữ. Một mục có thể ghi cách viết, cách đọc, nghĩa, ví dụ và trạng thái **Đề xuất** hoặc **Đã duyệt**. Nếu có nhiều tên cùng ngôn ngữ, có thể chỉ định tên ưu tiên theo truyện hoặc bản dịch và ghi ngữ cảnh dùng. Tra cứu có thể hiển thị tên gốc khi thiếu tên đã duyệt ở ngôn ngữ đích, với nhãn **Chưa có tên đích**. Các biến thể chưa duyệt có thể hiện riêng để tác giả chọn.

Ví dụ, một chức danh có bản dịch mặc định và một cách gọi khác dùng khi người nói cố ý giễu cợt. Hồ sơ Wiki giữ hai cách gọi cùng ghi chú. Khi một thuật ngữ được duyệt hoặc đổi trong Wiki, Soạn thảo có thể hiển thị gợi ý rà lại ở bản dịch liên quan. Tác giả quyết định chấp nhận hoặc sửa cách dùng tại từng chỗ.

#### Chuẩn bị chương kèm ngữ cảnh

1. Từ Thư viện hoặc Soạn thảo, chọn **Chuẩn bị chương**, xác định đúng Doc, phiên bản đã lưu, người nhận và ngôn ngữ đích.
2. Chọn phạm vi toàn chương, một số cảnh hoặc vùng văn bản. Chọn phần đi kèm như bản gốc/bản dịch, bảng tên và thuật ngữ, tóm tắt cảnh trước, người nói/người nghe, xưng hô, hoặc trạng thái Wiki theo mốc có dữ liệu.
3. Dùng mặc định **Đã tiết lộ đến chương này** cho gói chia sẻ. Tác giả có thể chọn phạm vi khác. Ở từng mục, phần xem trước cho biết dữ kiện nào được đưa vào và nguồn của nó. Nếu mốc kể hoặc trạng thái còn mơ hồ, để tác giả duyệt nội dung cụ thể trước khi thêm.
4. Xuất một gói đọc được ngoại tuyến. Bản đầu có thể dùng **Markdown UTF-8** với nội dung chương và bảng ngữ cảnh. Ghi kèm ID hoặc tên bản và ngày xuất để tra lại bản nguồn đã dùng.

Bảng thuật ngữ đề xuất bắt đầu với các hồ sơ đã được gắn vào chương/cảnh. Tác giả có thể thêm hoặc bỏ mục ngay ở bước xem trước. Tên thật, bí danh, tóm tắt, ghi chú và siêu dữ liệu đính kèm đều theo cùng giới hạn tiết lộ. Khi Timeline hoặc Wiki nâng cao chưa có đủ mốc, gói vẫn có thể dùng phần ngữ cảnh tác giả chọn thủ công. Gói xuất là bản cố định của nội dung đã xem trước.

### 5. Dữ liệu chia sẻ

| Bên sở hữu | Dữ liệu dùng chung |
|---|---|
| **Kho tài liệu / Soạn thảo** | Doc, phiên bản, nội dung đã lưu và neo đoạn. Soạn thảo quản lý khung, khóa, sửa và phục hồi |
| **Ngôn ngữ & đối chiếu** | Quan hệ nguồn–dịch, mốc đã rà, ánh xạ đoạn/cảnh và cấu hình gói ngữ cảnh |
| **Wiki** | Tên, thuật ngữ đã duyệt, biến thể, căn cứ, giới hạn tiết lộ và trạng thái tại mốc |
| **Timeline** | Cảnh, sự kiện, thứ tự kể và mốc thế giới để xác định phạm vi ngữ cảnh |
| **Thư viện / Tìm kiếm** | Thư viện mở bản chính hoặc bản được ghi ở điểm viết tiếp. Tìm kiếm có thể lọc ngôn ngữ và phiên bản khi nâng cao |

Thiết lập bố cục và trạng thái khóa lưu theo workspace. Nội dung, phiếu rà và quan hệ bản dịch đi cùng dữ liệu dự án. Tìm kiếm mặc định dùng bản chính. Khi cho tìm cả phiên bản cũ, kết quả hiện rõ ngôn ngữ, số phiên bản và bản chứa đoạn khớp.

### 6. Thứ tự làm và nghiệm thu

| Đợt | Việc chính | Ca đạt |
|---|---|---|
| **1 · Doc và phiên bản** | Ngôn ngữ, tạo/đặt tên phiên bản, bản chính, liên kết nguồn–dịch | Tạo VI v1/v2 và EN v1/v2, gắn EN v2 với VI v1. Đổi tên và chuyển chương vẫn giữ quan hệ |
| **2 · Hai rồi ba khung** | Nối bộ chọn bản với Soạn thảo, lưu và khóa đúng đích | Mở VI v2 + EN v1 + EN v2. Sửa EN v2, hoàn tác và đóng/mở lại. Hai khung còn lại hiển thị đúng phiên bản của chúng |
| **3 · Wiki và gói chương** | Tên đa ngôn ngữ, thuật ngữ đã duyệt, xem trước và xuất | Xuất một chương Việt cho người dịch Anh. Gói có đúng phiên bản, xưng hô và thuật ngữ. Tên bí mật chưa lộ không xuất hiện trong phần nội dung, đoạn trích hoặc siêu dữ liệu |
| **4 · Rà theo cảnh** | Ánh xạ tách/gộp, so sánh nguồn, Cần rà | Sửa một cảnh trong VI v1 sau khi EN v2 đã được rà. Chỉ đúng phần liên quan cần rà và giữ bản dịch để tác giả quyết định |

Ưu tiên luồng Việt–Anh. Mở rộng quy tắc đặc thù theo từng ngôn ngữ dựa trên các ca kiểm thử của tài liệu đa ngôn ngữ. Có thể gác căn đoạn tự động, bộ nhớ dịch sâu và dịch máy tới khi luồng phiên bản, tra thuật ngữ và rà thủ công hoạt động ổn định.

### Tài liệu đối chiếu

- [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](#mo-dun-04)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](#mo-dun-05)

---

<a id="mo-dun-08"></a>

## 08. Hành trình viết

[Bản đặc tả nguồn](https://chatgpt.com/library?file_id=libfile_e2a05a8838cc8191998ca8ae4f814579&account_id=personal)

**Trạng thái** · Đề xuất thiết kế

Hành trình viết giúp tác giả nhớ mình đang làm gì, thấy những cột mốc đã đi qua và theo dõi mục tiêu tự chọn. Thư viện cho thấy thông tin đủ để **viết tiếp**. Hành trình viết mở phần chi tiết về phiên, cột mốc và xu hướng.

### 1. Tác giả quan tâm đến điều gì?

Tài liệu quy trình mô tả người viết theo lịch, chỉ tiêu chữ, đợt cảm hứng hoặc thời gian rảnh. Một phiên thực tế có thể gồm viết, đọc lại, tra Wiki và sửa câu. Tác giả đăng kỳ còn theo dõi bản đã công bố và chương dự trữ. Các lựa chọn hiển thị dưới đây là đề xuất thiết kế cần thử với từng cách viết.

| Nhu cầu | Thông tin tác giả có thể cần | Đặt ở đâu |
|---|---|---|
| **Quay lại sau khi nghỉ** · WF-08, WF-10, WF-17 | Bản thảo dở, đúng chỗ viết, ghi chú tự để lại hoặc quyết định gần nhất đã ghim | **Viết tiếp** ở Thư viện, dẫn thẳng về Soạn thảo. Chi tiết phiên mở từ Hành trình viết |
| **Thấy chặng mình đã qua** · WF-03, WF-08, WF-11 | Cảnh khó đã hoàn thành, chương đầu, kết thúc bản thô, viết lại một đoạn quan trọng, lần quay lại sau gián đoạn | Một cột mốc ghim có thể hiện ở Thư viện. Lịch đầy đủ nằm trong Hành trình viết |
| **Biết tác phẩm đang ở đâu** · WF-08, WF-11, WF-15 | Số chương xong bản nháp, số đã biên tập, số đã đăng, phần đang sửa tiếp | Chi tiết truyện. Chương dự trữ và lịch đăng xuất hiện khi tác giả theo dõi đăng kỳ |
| **Theo mục tiêu phù hợp với mình** · mục 2–3 | Số phiên, thời lượng, lượng chữ mới, số cảnh/chương cần xong hoặc một mốc theo ngày | Mục tiêu được ghim có thể hiện ở Thư viện. Thiết lập và xem lịch sử mục tiêu trong Hành trình viết |
| **Nhìn lại nhịp làm việc** · mục 2 | Nhịp tuần/tháng, thời lượng phiên, khung giờ thường viết và cách công việc thay đổi theo giai đoạn | Hành trình viết nâng cao. Thư viện nâng cao có thể hiện bản tóm tắt do tác giả chọn |
| **Viết để học hoặc phát triển thế giới** · WF-03, WF-06, WF-07, WF-12 | Việc đã thử, điều đã học, một quyết định về thế giới hoặc phần dự án đã gỡ vướng | Cột mốc và ghi chú phiên do tác giả tự ghi. Có thể gắn Wiki, Ý tưởng hoặc bản thảo |

Báo cáo doanh thu, phản hồi và chỉ số độc giả thuộc nhu cầu của một số người đăng. Để sau phần theo dõi tiến độ sáng tác và đăng thủ công.

### 2. Mục hiển thị trong Thư viện

| Vị trí | Hiển thị đề xuất |
|---|---|
| **Trang Thư viện · cơ bản** | **Viết tiếp** ở trên cùng. Hiện tên truyện/bản thảo, chương hoặc vị trí gần nhất và một ghi chú dở dang nếu tác giả đã ghim. Dưới đó có thể hiện một mục tiêu hoặc cột mốc do tác giả chọn |
| **Chi tiết truyện · cơ bản** | Trạng thái tác phẩm do tác giả đặt, chương đang làm và lối xem tiến độ. Khi chương có trạng thái, hiện riêng **Xong bản nháp**, **Đã biên tập**, **Đã đăng** |
| **Thư viện nâng cao** | Một thẻ tóm tắt tùy chọn, ví dụ **3 phiên · 95 phút trong 7 ngày** hoặc **Đã biên tập 2/4 chương tuần này**. Bấm mở Hành trình viết với đúng phạm vi và kỳ xem |
| **Chi tiết truyện đăng kỳ** | Nếu tác giả theo dõi, hiện **chương sẵn sàng chưa đăng**, đích đăng và lịch gần nhất. Trạng thái đăng theo nền tảng nếu cùng một chương được đăng nhiều nơi |
| **Hành trình viết** | Chi tiết các phiên, ghi chú, cột mốc, mục tiêu và xu hướng. Có phạm vi **Tất cả**, **Theo truyện** và **Bản thảo độc lập** khi có dữ liệu |

Ưu tiên thứ tự **Viết tiếp → tiến độ có thể hành động → thông tin nhìn lại**. Khối số liệu có thể thu gọn hoặc ẩn. Tốc độ gõ, thời lượng trung bình và phân bố khung giờ hợp với màn hình chi tiết. Tỷ lệ hội thoại, suy nghĩ, thông tin và khác có thể xem ở chi tiết bản thảo hoặc bảng phân tích mà Thư viện đã đặc tả.

**Ba tiến độ của cùng một tác phẩm.** Ví dụ, **60 chương xong bản nháp**, **48 đã biên tập**, **32 đã đăng** là ba mốc khác nhau. Nếu 32 chương đã đăng đều nằm trong 48 chương đã biên tập và 16 chương còn lại được đánh dấu sẵn sàng, kho dự trữ ở đích đăng đó là **16 chương**. Tính số chương dự trữ từ tập chương được đánh dấu sẵn sàng và chưa đăng tại đích đã chọn. Các tổng tiến độ đếm chương theo định danh và theo mốc công việc đã xác nhận. Chúng có thể chồng lên nhau và được hiển thị với nhãn riêng. Một chương đã đăng vẫn có thể đang sửa phiên bản mới. Việc xuất tệp là một hoạt động riêng, có thể ghi vào lịch sử. Trạng thái đã đăng cần xác nhận và có thể gắn ngày, đích đăng và phiên bản.

### 3. Chức năng và mức triển khai

| Mã | Chức năng | Mức |
|---|---|---|
| HTV-01 | Xem danh sách phiên, ngày, thời gian viết tích cực, tài liệu đã làm và mở lại đúng bản | Cơ bản |
| HTV-02 | Ghi chú kết phiên hoặc ghi riêng một việc đã làm ngoài Soạn thảo, như lập dàn ý, tra tư liệu, sửa trên giấy | Cơ bản với ghi chú, mở rộng bằng bản ghi thủ công |
| HTV-03 | Tạo, đặt tên, ghim hoặc ẩn cột mốc cá nhân hoặc của truyện | Cơ bản |
| HTV-04 | Ghi và xem tiến độ viết, biên tập và đăng theo truyện khi dữ liệu chương có trạng thái | Cơ bản theo dữ liệu hiện có |
| HTV-05 | Đặt mục tiêu tuần/tháng hoặc mốc theo ngày, chọn phạm vi và cách đo, tạm dừng hoặc đổi mục tiêu | Nâng cao |
| HTV-06 | Xem xu hướng lượng viết, thời lượng, số phiên hoặc số chương hoàn thành, theo phạm vi và thời gian | Nâng cao |
| HTV-07 | Ghim một mục tiêu, cột mốc hoặc tóm tắt ngắn lên Thư viện | Nâng cao với chỉ số, cột mốc ghim có thể làm sớm |
| HTV-08 | Ghi phiên bản đã đăng, đích đăng và kho chương dự trữ | Mở rộng cho tác giả đăng kỳ |

**Phiên và cột mốc.** Một phiên ghi kỹ thuật cần có thao tác viết hoặc sửa hợp lệ. Đọc lại và tra Wiki trong cùng phiên có thể là phần quan trọng của công việc. Bộ đếm thời gian viết tích cực giữ định nghĩa đã dùng trong Thư viện. Tác giả có thể tự ghi công việc ngoài phiên đo và chọn đưa nó vào mục tiêu phù hợp. Ví dụ cột mốc gồm **Hoàn thành chương đầu**, **Xong bản thô Quyển 1**, **Quay lại bản thảo** hoặc một thành tựu tác giả tự đặt tên. Hệ thống có thể đề cử mốc từ dữ liệu đã xác nhận. Tác giả quyết định ghim và đặt lời ghi nhận.

**Mục tiêu.** Bắt đầu với một mục tiêu theo số phiên, thời lượng, lượng chữ hoặc số cảnh/chương ở trạng thái đã chọn. Cho tác giả tự đặt kỳ, tạm dừng hoặc đổi chỉ tiêu. Mục tiêu đếm chương hoàn thành trong kỳ dùng thời điểm xác nhận mốc, đếm một lần mỗi chương cho mốc đó trong cùng kỳ. Thay đổi mục tiêu có hiệu lực từ kỳ hoặc mốc được chọn và giữ lịch sử của kỳ trước. Trên kỳ đã tạm dừng, hiển thị **Tạm dừng**. Mặc định dùng tiến độ theo kỳ do tác giả chọn. Chuỗi ngày viết, nếu có, là lựa chọn hiển thị riêng.

### 4. Nguồn dữ liệu và cách đọc số

| Nguồn | Dữ liệu | Hành trình viết và Thư viện dùng thế nào |
|---|---|---|
| **Soạn thảo / bộ đếm** | Phiên, phạm vi tại lúc viết, ID bản thảo/phiên bản, thời gian viết tích cực và lượng nhập | Xem từng phiên, tổng hợp và mở lại bản. Cùng một bộ đếm cung cấp số cho hai màn hình |
| **Thư viện / lõi dự án** | Quan hệ truyện–quyển–chương, trạng thái công việc đã xác nhận, điểm Viết tiếp | Cho biết tác phẩm đang ở đâu và mở đúng phần đang làm |
| **Hành trình viết** | Mục tiêu, cột mốc, bản ghi thủ công, ghi chú phiên và tùy chọn ghim | Thư viện đọc bản tóm tắt. Hành trình viết giữ lịch sử chi tiết |
| **Ngôn ngữ & đối chiếu / kho tài liệu** | Vai trò bản dịch, ID và phiên bản của bản gốc và bản dịch | Thống kê có thể xem riêng từng bản. Một chương có nhiều bản hoặc bản dịch vẫn là một chương trong số đếm tiến độ theo cấu trúc |

- **Lượng chữ đã viết** là lượng nhập trong kỳ. **Độ dài hiện tại** là dung lượng của phiên bản đang xem. Hiện đơn vị, như tiếng, từ hoặc ký tự. Dùng đơn vị tương thích khi cộng gộp nhiều ngôn ngữ. Chuyển bản thảo độc lập vào truyện cập nhật phạm vi bản thảo hiện tại, còn số liệu của phiên cũ giữ phạm vi tại lúc viết.
- **Hoạt động và kết quả công việc.** Một phiên sửa nhiều đoạn có thể thêm ít chữ. Số phiên, cột mốc và tiến độ biên tập giúp tác giả nhìn thấy phần việc đó. Các giá trị chỉ mô tả dữ liệu ghi nhận được. Khi có ít phiên, ghi số phiên quan sát được. Phân biệt **Chưa có dữ liệu**, **Tạm dừng** và giá trị **0** đã đo.
- **Dữ liệu cá nhân.** Phiên và ghi chú riêng mặc định lưu cục bộ. Gói chia sẻ chương chỉ lấy dữ liệu hành trình khi tác giả chủ động chọn. Nhật ký kỹ thuật dùng cho phép đo sản phẩm có cấu trúc riêng với các cột mốc và mục tiêu của tác giả.

### 5. Triển khai và kiểm chứng

| Đợt | Việc làm | Ca đạt |
|---|---|---|
| **1 · Viết tiếp và xem phiên** | Nối điểm Viết tiếp, danh sách phiên, ghi chú và cột mốc thủ công | Mở lại truyện sau gián đoạn về đúng phiên bản và vị trí. Mở tham chiếu và đọc lại giữ đúng đích Viết tiếp. Tác giả tìm được ghi chú mình đã ghim |
| **2 · Tiến độ tác phẩm** | Dùng các mốc viết, biên tập và đăng có nguồn rõ. Dựng phần tóm tắt chi tiết truyện | Hiện đúng ca 60/48/32. Thử một chương vừa đã đăng vừa có bản sửa mới. Xuất tệp giữ nguyên trạng thái đăng |
| **3 · Mục tiêu và xu hướng** | Thiết lập mục tiêu, xem theo kỳ và bật/tắt bản tóm tắt Thư viện | Thử mục tiêu theo số phiên, số chữ và số chương. Tạm dừng, đổi chỉ tiêu và xem hai kỳ có đơn vị khác nhau hiển thị rõ |
| **4 · Nhu cầu chuyên biệt** | Kho chương theo đích đăng, nhật ký thủ công và phân tích nhịp viết | Thử người viết ngắt quãng, người sửa bản thảo dài và người đăng kỳ. Kiểm tra có tìm được thông tin cần dùng trong Thư viện hay phải mở nhiều màn hình |

Ưu tiên quan sát ba tình huống: quay lại sau gián đoạn, biên tập nhiều với ít chữ mới, và kiểm tra kho chương trước lần đăng kế tiếp. Đo thời gian vào viết tiếp, số thao tác để thấy trạng thái cần thiết và mức độ tác giả hiểu cách tính. Ngưỡng độ dài phiên, số chỉ số ghim và kỳ xem mặc định có thể chỉnh sau thử nghiệm.

### Tài liệu đối chiếu

- [Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md](https://chatgpt.com/library?file_id=libfile_0e7e7e49847c8191a4f44a46be293108&account_id=personal) · trọng tâm mục 1–4, 6–7
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-07-Dac-ta-mo-dun-Ngon-ngu-va-doi-chieu.md](#mo-dun-07)
