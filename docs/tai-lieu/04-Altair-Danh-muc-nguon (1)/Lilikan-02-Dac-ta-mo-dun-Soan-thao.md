# Lilikan — Đặc tả mô-đun Soạn thảo

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Soạn thảo mở được một bản thảo độc lập hoặc một chương, lưu cục bộ, và đưa tác giả trở lại đúng chỗ đang viết. Mức cơ bản đủ để viết và tự rà một bản thảo. Mức nâng cao thêm **một khung chính và tối đa hai khung phụ**, chỉnh bố cục và khóa sửa từng khung. Mức sử dụng mô tả cách tác giả dùng app. Thứ tự triển khai bên dưới xác định phần nào cần làm trước.

## 1. Mức cơ bản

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

### Bảng kiểm tra trong lúc viết

| Nhóm | Mức cơ bản | Mở rộng khi cần |
|---|---|---|
| **Lượng chữ, câu, đoạn** | Đếm tài liệu hiện tại. Ghi rõ đơn vị **tiếng**, **từ** hoặc **ký tự** theo tài liệu. Đoạn theo cấu trúc tác giả tạo. Số câu là ước tính nếu dùng bộ tách tự động. | Xem theo cảnh, vùng chọn hoặc phiên bản. |
| **Độ dài câu và đoạn** | Hiện độ dài, trung bình và các câu/đoạn dài để tác giả bấm xem. Có thể ẩn gợi ý trong lúc viết. | Ngưỡng riêng theo tác phẩm hoặc kiểu đoạn. Kiểm thử chữ viết tắt như **TS.** và **Dr.** trước khi dùng kết quả để cảnh báo. |
| **Từ lặp** | Phát hiện từ hoặc cụm lặp gần nhau trong tài liệu, theo ngôn ngữ hỗ trợ. Cho bỏ qua trường hợp chủ ý hoặc từ riêng của truyện. | Nhận diện biến thể từ và các kiểu lặp phụ thuộc ngôn ngữ. |
| **Từ khóa Wiki** | Hiện ứng viên theo tên và bí danh đã duyệt trong phạm vi truyện, gồm mục dùng chung mà truyện đã tham chiếu. Bấm để xem; tác giả xác nhận trước khi lưu liên kết. Với bản thảo độc lập, tra trong mục dùng chung phù hợp. | Neo theo đoạn, tìm gần đúng, đọc tên theo ngôn ngữ và cảnh báo **Cần gắn lại** khi có nhiều đích hợp lý. |
| **Thành phần văn bản** | Hiện **hội thoại, suy nghĩ, thông tin, khác** và phần **chưa phân loại**. Bản đầu có thể cho tác giả gán nhãn theo đoạn hoặc đoạn con và tính tỷ lệ từ phần đã gán. | Gợi ý tự động theo ngôn ngữ sau khi đo sai số trên chương thật. Tác giả có thể xác nhận hoặc sửa gợi ý. |

Gợi ý dùng đúng phiên bản tài liệu và có trạng thái đang cập nhật. Phần phân loại có hai mẫu số riêng. **Tỷ lệ từng nhãn** tính trên lượng văn bản đã phân loại. **Độ phủ** tính phần đã phân loại trên văn bản thuộc phạm vi phân tích. Một đoạn có lời thoại xen suy nghĩ có thể tách thành hai vùng. Bản thảo chưa có nhãn hiển thị **Chưa có kết quả**. Soạn thảo đọc chi tiết của tài liệu, Thư viện đọc số tổng hợp trên bản đã lưu từ cùng một bộ phân tích. Chỉ cộng gộp kết quả dùng đơn vị tương thích.

## 2. Mức nâng cao · Khung phụ và khóa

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

## 3. Dữ liệu, trạng thái và chỉ số dùng chung

| Bên ghi | Dữ liệu hoặc trạng thái | Bên đọc |
|---|---|---|
| Thư viện qua dịch vụ dự án | Phạm vi truyện, vị trí chương và thứ tự | Soạn thảo dựng đường dẫn và lối chuyển chương |
| Vỏ và Soạn thảo | Tài liệu chính, khung đang thao tác, neo viết tiếp, bố cục và khóa | Vỏ điều phối phím và điều hướng. Thư viện dùng neo của bản thảo chính cho **Viết tiếp** |
| Kho hoạt động | `document_opened` sau mở thành công, `document_content_saved` sau lưu nội dung thay đổi | Thư viện dùng cho Gần đây và lịch sử sửa. Sự kiện mở nên kèm vai trò khung chính hoặc tham chiếu để khung phụ không giành vị trí Viết tiếp |
| Kho tài liệu | ID, nội dung có phiên bản, ngôn ngữ, cấu trúc đoạn và tài nguyên | Soạn thảo, Tìm kiếm, bộ phân tích và các mô-đun cần tra ngữ cảnh |
| Wiki, Timeline, Ý tưởng, Ngôn ngữ & đối chiếu | Bản ghi gốc, trạng thái nghiệp vụ, liên kết và phạm vi truy cập | Soạn thảo đọc và gửi lệnh chỉnh sửa qua mô-đun sở hữu |
| Soạn thảo, bộ đếm và bộ phân tích | Số chữ hiện tại, tín hiệu viết, phiên, nhãn phân tích và độ phủ | Soạn thảo hiện kết quả theo tài liệu. Thư viện và Hành trình viết đọc tổng hợp |

Việc mở xem hoặc cuộn khung tham chiếu có thể ghi lịch sử mở với đúng vai trò, nhưng không phát sinh phiên viết. Đếm thao tác viết trên tài liệu thực sự nhận đầu vào, kể cả bản thảo phụ. Loại thao tác dán, tải trước, làm lại và xác nhận tự lưu khỏi phép đếm lượng gõ mới. Điểm viết tiếp theo bản thảo được giữ riêng với vị trí đọc ở khung tham chiếu. Mục tiêu kỹ thuật đo cục bộ gồm thời gian sẵn sàng nhận phím, độ trễ gõ, lưu và phục hồi, kết quả tìm đầu tiên, tài nguyên và độ trễ khi mở thêm hai khung. Đo riêng tác động của lập chỉ mục, quét Wiki và phân tích nền.

## 4. Chưa quá cần thiết

- **Định dạng và dàn trang** · Bảng gộp ô, dàn trang A4 chính xác, bộ mẫu bố cục phức tạp, font hoặc bảng ký tự tự tạo. DOCX, HTML, EPUB và PDF đi theo nhu cầu trao đổi với đích cụ thể.
- **Biên tập tự động** · Nhận diện thể loại đoạn bằng mô hình phức tạp, sửa văn phong, tìm–thay hàng loạt toàn truyện theo khớp gần đúng, OCR cho PDF và nhập bảng mã cũ.
- **Theo đợt ngôn ngữ** · Ruby, viết dọc, tra theo cách đọc, chuyển đổi giản–phồn, gợi ý hình thái, kiểu đánh số bản địa và đọc thành tiếng.
- **Phạm vi sản phẩm khác** · Đồng biên tập thời gian thực, nhiều con trỏ, phân quyền từng đoạn. Phục hồi toàn dự án thuộc luồng kho dữ liệu, còn Soạn thảo chịu nghiệm thu phục hồi nháp.

## 5. Thứ tự làm và nghiệm thu

| Đợt | Làm trước | Điều kiện đạt |
|---|---|---|
| 1 · Luồng viết | Chốt mô hình tài liệu, thao tác bàn phím, định dạng, clipboard, lưu/phục hồi, find–replace và xuất. Dựng giao diện song song với hợp đồng lưu | Chương thật có Telex/VNI, dấu tổ hợp, bảng, ảnh, liên kết, thơ và dấu cảnh đi qua gõ, dán, tìm–thay, hoàn tác, lưu, ngắt lúc ghi và mở bản xuất. Áp dụng KT-ED-01–03, 05 và KT-NN-01, 04, 05. |
| 2 · Kiểm tra cơ bản | Đếm chữ/câu/đoạn, từ lặp, độ dài, từ khóa Wiki và tỷ lệ với nhãn tác giả. Gắn điểm đo từ đầu | Thử tên **Hope** dùng theo hai nghĩa, **Cây Thông Thiên**, chữ viết tắt và đoạn xen ngôn ngữ. Kiểm đếm không đổi khi thu hẹp khung. Tỷ lệ có mẫu số và độ phủ rõ. |
| 3 · Khung phụ | Làm một khung phụ cho bản thảo, khóa/sửa/lưu, sau đó mở rộng tối đa hai khung và gắn Wiki, Timeline, Ý tưởng, Ghi chú | Hai khung phụ gồm một bản thảo và một Wiki dùng chung. Thử phím tắt khi khóa, tìm và cuộn, đổi bố cục, đổi đích hoàn tác, lỗi lưu khi đóng, hai khung cùng tài liệu và sửa từ mô-đun nguồn. Mọi thao tác đến đúng đích. |
| 4 · Đối chiếu chuyên sâu | Nối neo Wiki, đối chiếu bản dịch và phân tích tự động theo nhu cầu | Dời hoặc nhân đôi cảnh giữ đúng neo hoặc yêu cầu gắn lại. Sửa nguồn đưa đúng cảnh dịch vào **Cần rà**. Mở tối đa ba khung trên dữ liệu dài, đo cùng cấu hình một khung. Áp dụng KT-ED-04, 07 và KT-NN-02, 03, 06. |

**Cách dùng cùng hồ sơ trước** · Các mã ED, NN, KT-ED và KT-NN tiếp tục dẫn về hai tài liệu nguồn. ST-01–04 là yêu cầu bổ sung của đặc tả mô-đun. Các điểm làm rõ so với hồ sơ trước gồm bảng và ảnh cơ bản, kiểm tra văn bản trong editor, số khung tối đa và hành vi khóa. Bảng trên là kế hoạch nghiệm thu. Các luồng mới còn cần chạy trên Writing Studio.

## Tài liệu đối chiếu

- [Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md](https://chatgpt.com/library?file_id=libfile_ce2e40e962748191a5c7e688a27ffe10&account_id=personal)
- [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal)
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
