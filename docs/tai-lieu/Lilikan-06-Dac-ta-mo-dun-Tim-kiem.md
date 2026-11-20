# Lilikan — Đặc tả mô-đun Tìm kiếm

**Trạng thái** · Đề xuất thiết kế

Tìm kiếm giúp tác giả mở lại đúng đoạn đã viết, tra hồ sơ đang cần và tìm các chi tiết đã được ghi nhận trong Wiki hoặc Timeline. Mô-đun dùng chỉ mục cục bộ và mở kết quả ở nơi sở hữu dữ liệu.

## 1. Ba mức tìm kiếm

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

## 2. Mức chuyên sâu · Tìm cảnh

Một kết quả cảnh cần mở được **đúng cảnh**. Tìm theo tiêu đề hoặc tóm tắt có thể trả về cảnh dự kiến dù bản thảo chưa được viết. Tìm theo nội dung dùng văn bản nằm trong phạm vi đoạn của cảnh. Tìm theo người, vật, POV hoặc địa điểm dùng liên kết được ghi ở cảnh hoặc ở sự kiện mà cảnh đã được gắn, với nguồn hiển thị rõ.

Ví dụ, truy vấn **cảnh Hope có mặt, có POV của Ren, trong Arc Cây Thông Thiên** kết hợp ba điều kiện. Nếu Hope chỉ được gắn vào cả chương, kết quả có thể ghi **Có liên kết ở cấp chương** trong phần cần đối chiếu. Chỉ những cảnh đủ dữ kiện mới xuất hiện trong nhóm khớp. Bộ lọc có thể đổi sang **Được nhắc** nếu tác giả đang tìm đoạn người khác nói về Hope.

Một sự kiện có thể được kể qua nhiều cảnh. Khi tìm cảnh, có thể trả nhiều lần kể, mỗi kết quả mở đúng chương và POV. Khi tìm sự kiện, hiện một sự kiện và danh sách cảnh thuật lại. Cảnh có nhiều mốc hoặc chưa gắn mốc vẫn có thể tìm theo văn bản và các liên kết đã ghi. Tìm theo chương dựa trên thứ tự kể. Tìm theo thời gian thế giới dựa trên mốc Timeline.

## 3. Mức chuyên sâu · Tìm trạng thái Wiki theo mốc hoặc khoảng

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

## 4. Dữ liệu chia sẻ và cách giữ kết quả đúng

| Nguồn | Dữ liệu Tìm kiếm đọc | Đích mở kết quả |
|---|---|---|
| **Thư viện / lõi dự án** | Phạm vi, quyền tham chiếu, vị trí và thứ tự chương | Truyện, quyển hoặc bản thảo |
| **Soạn thảo / kho tài liệu** | Văn bản đã lưu, ID tài liệu, phiên bản và vị trí đoạn. Bản đang sửa có thể có kết quả riêng được ghi rõ | Đúng đoạn trong tài liệu |
| **Ý tưởng** | Tiêu đề, nội dung, tag, phạm vi và liên kết sử dụng | Ý tưởng hoặc bản thảo sử dụng |
| **Wiki** | Hồ sơ, tên và bí danh, quan hệ, lịch sử trạng thái, căn cứ và giới hạn tiết lộ | Hồ sơ hoặc trạng thái tại mốc |
| **Timeline** | Cảnh, neo văn bản, POV, Arc, sự kiện, thứ tự kể, mốc và dòng thế giới | Cảnh hoặc sự kiện tương ứng |

Chỉ mục là dữ liệu phục vụ tra cứu. Khi nội dung đổi, cập nhật theo ID và phiên bản đã lưu. Khi bản thảo được chuyển truyện hoặc hồ sơ đổi phạm vi, áp dụng phạm vi mới trước khi hiện đoạn trích. Khi chỉ mục đang cập nhật, hiển thị trạng thái kiểm tra. Nếu tài liệu đã đổi khi người dùng mở kết quả, thử đối chiếu lại neo với phiên bản hiện tại và báo khi không xác định được đúng đoạn.

Tìm kiếm cơ bản dùng được với dữ liệu đang có. Tìm cảnh cần cảnh hoặc liên kết đã ghi. Tìm trạng thái theo khoảng cần Wiki theo thời gian và các dữ kiện Timeline đủ để xác định hiệu lực. Khi chưa đủ, giao diện chỉ ra điều kiện thông tin còn thiếu. Chỉ mục và bộ lọc có thể lưu cục bộ. Truy vấn chỉ đọc dữ liệu sáng tác.

## 5. Thứ tự triển khai và nghiệm thu

| Đợt | Việc làm | Ca đạt |
|---|---|---|
| **1 · Từ khóa trong truyện** | Lập chỉ mục văn bản và Wiki, nhóm kết quả, tô đoạn và mở đúng vị trí | Cụm từ có dấu tìm được trong chương ngoài quyển. Bí danh mở đúng hồ sơ. Sau khi sửa đoạn, kết quả mở đúng neo mới hoặc báo cần tìm lại |
| **2 · Nhiều loại và nhiều truyện** | Bộ lọc, quan hệ có kiểu, nhóm hồ sơ dùng chung | Hai hồ sơ trùng tên ở hai truyện hiện riêng. Một hồ sơ chung tham chiếu từ hai truyện chỉ có một bản ghi trong danh sách |
| **3 · Tìm cảnh** | Chỉ mục cảnh, truy vấn nhiều điều kiện, đích mở Soạn thảo | Một trận chiến được kể hai lần cho hai kết quả cảnh và một kết quả sự kiện. Liên kết chỉ có ở cấp chương được ghi đúng mức |
| **4 · Trạng thái theo thời gian** | Tra tại mốc, giao khoảng, suốt khoảng và trạng thái thiếu dữ kiện | Ca mượn kiếm trả đúng phạm vi hiệu lực. Mốc thiếu, nhánh khác và dữ kiện chưa tiết lộ không bị trộn vào kết quả xác nhận |

Đo thời gian đến kết quả đầu tiên, tỷ lệ mở đúng vị trí, thời gian cập nhật sau khi lưu và thời gian trả truy vấn cảnh hoặc trạng thái. Chạy trên truyện ngắn và truyện nhiều chương. Gác tìm theo ngữ nghĩa, hỏi đáp tự do và tự suy luận từ các đoạn chưa có liên kết cho tới khi luồng tra theo dữ liệu đã ghi hoạt động ổn định.

## Tài liệu liên quan

- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](https://chatgpt.com/library?file_id=libfile_d2911c61e01c81918362c3712c2fe8ac&account_id=personal)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](https://chatgpt.com/library?file_id=libfile_2935b42d4910819181fb751d54882a92&account_id=personal)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](https://chatgpt.com/library?file_id=libfile_905ca5d545dc8191896efe2529fae5ca&account_id=personal)
