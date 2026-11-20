# Lilikan — Đặc tả mô-đun Thư viện

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Thư viện là nơi mở tác phẩm, tìm lại bản thảo, quản lý nội dung còn ở ngoài truyện và xem quá trình viết của mình. Mức cơ bản tập trung vào câu hỏi “Mình muốn mở gì hoặc viết tiếp ở đâu?”. Mức nâng cao trả lời thêm “Mình đã viết thế nào trong thời gian qua?” và “Văn bản hiện có cấu trúc ra sao?”.

## 1. Phạm vi và vị trí trên giao diện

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

## 2. Dữ liệu nằm ngoài truyện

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

## 3. Dữ liệu và trạng thái chia sẻ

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

### Hợp đồng lịch sử Thư viện ↔ Soạn thảo

1. Thư viện yêu cầu mở tài liệu bằng định danh. Vỏ điều hướng sang Soạn thảo.
2. Soạn thảo báo mở thành công khi tài liệu đã sẵn sàng. Kho hoạt động ghi một lần mở cho yêu cầu đó. Khi chỉ tải trước hoặc mở thất bại, mục Gần đây giữ dữ liệu cũ.
3. Soạn thảo cập nhật điểm viết tiếp theo nhịp phù hợp và khi rời tài liệu. Hai nơi đọc cùng trạng thái phục hồi.
4. Khi nội dung thay đổi và bản ghi mới được lưu thành công, kho hoạt động cập nhật thời điểm sửa nội dung. Tự lưu phiên bản giống hệt, mở bản chỉ đọc hay đổi vị trí chương được xử lý theo nghiệp vụ riêng.
5. Đổi tên hoặc xếp lại tài liệu giữ lịch sử theo định danh. Nếu tệp tạm thời không truy cập được, Thư viện hiển thị trạng thái tương ứng và giữ mục Gần đây để thử lại.

Tập sự kiện tối thiểu gồm `document_opened`, `document_content_saved` và `document_location_changed`. Mỗi sự kiện tham chiếu tài liệu, có thời điểm và khóa chống ghi trùng. Sự kiện lưu có thêm phiên bản nội dung. Lịch sử hoạt động của người viết được lưu cục bộ, tách khỏi lịch sử khôi phục phiên bản và nhật ký đo hiệu năng. Dữ liệu truyện và quan hệ đi theo dự án. Chỉ mục và số tổng hợp có thể dựng lại từ các bản ghi gốc tương ứng.

## 4. Bộ đếm và bảng chỉ số nâng cao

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

## 5. Thứ tự làm và nghiệm thu

| Đợt | Việc làm | Điều kiện đạt |
|---|---|---|
| 1 | Chốt phạm vi sở hữu, định danh và quan hệ truyện → quyển → tài liệu. Dựng truyện mẫu có chương trong quyển, chương ngoài quyển và bản thảo độc lập | Ba loại tài liệu xuất hiện đúng vị trí sau khi lưu và mở lại |
| 2 | Dựng Thư viện, chi tiết truyện, chi tiết quyển và nối Soạn thảo. Đặt điểm ghi mở, lưu và phục hồi | Bản thảo mở được từ hai phía. Mở thất bại hoặc lưu lặp không tạo lịch sử sai. Viết tiếp trở về đúng tài liệu và vị trí hợp lệ |
| 3 | Nối mục Dùng chung với Ý tưởng, Wiki và Timeline khi mỗi mô-đun có thao tác tạo bản ghi tối thiểu | Tạo mục ngoài truyện, mở từ Thư viện, tham chiếu cùng một mục từ hai truyện và đưa mục vào truyện mà giữ lịch sử hợp lệ |
| 4 | Gắn bộ đếm vào Soạn thảo và đưa số liệu phiên, chữ, thời lượng lên bảng nâng cao | Tập thử bao gồm gõ tiếng Việt, dán văn bản, hoàn tác, chuyển chương, để máy chờ và chuyển bản thảo vào truyện. Số liệu khớp định nghĩa |
| 5 | Thử tỷ lệ thành phần văn bản với đoạn thuần và đoạn trộn, rồi đưa kết quả vào bảng nâng cao | Bảng thể hiện đúng phạm vi đã phân loại, phiên bản đang đọc và trạng thái cần cập nhật sau lần sửa mới |

Ba việc có thể tiến hành đồng thời sau khi chốt định danh và phạm vi: dựng các màn hình duyệt, nối sự kiện mở/lưu vào Soạn thảo và chuẩn bị dữ liệu kiểm thử. Bảng nâng cao có thể dựng bằng dữ liệu mẫu trong lúc làm bộ đếm.

**Mốc đầu tiên** · Mở một bản thảo độc lập từ Thư viện, viết và lưu, đóng app, mở lại từ Viết tiếp rồi đưa bản thảo vào một truyện dưới dạng chương ngoài quyển. Chương phải giữ vị trí viết tiếp và lịch sử của cùng một tài liệu. Luồng đó kiểm tra được cả lưu trữ, điều hướng và trạng thái chia sẻ trước khi nối Wiki, Timeline và bảng nâng cao.
