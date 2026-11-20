# Lilikan — Đặc tả mô-đun Hành trình viết

**Trạng thái** · Đề xuất thiết kế

Hành trình viết giúp tác giả nhớ mình đang làm gì, thấy những cột mốc đã đi qua và theo dõi mục tiêu tự chọn. Thư viện cho thấy thông tin đủ để **viết tiếp**. Hành trình viết mở phần chi tiết về phiên, cột mốc và xu hướng.

## 1. Tác giả quan tâm đến điều gì?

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

## 2. Mục hiển thị trong Thư viện

| Vị trí | Hiển thị đề xuất |
|---|---|
| **Trang Thư viện · cơ bản** | **Viết tiếp** ở trên cùng. Hiện tên truyện/bản thảo, chương hoặc vị trí gần nhất và một ghi chú dở dang nếu tác giả đã ghim. Dưới đó có thể hiện một mục tiêu hoặc cột mốc do tác giả chọn |
| **Chi tiết truyện · cơ bản** | Trạng thái tác phẩm do tác giả đặt, chương đang làm và lối xem tiến độ. Khi chương có trạng thái, hiện riêng **Xong bản nháp**, **Đã biên tập**, **Đã đăng** |
| **Thư viện nâng cao** | Một thẻ tóm tắt tùy chọn, ví dụ **3 phiên · 95 phút trong 7 ngày** hoặc **Đã biên tập 2/4 chương tuần này**. Bấm mở Hành trình viết với đúng phạm vi và kỳ xem |
| **Chi tiết truyện đăng kỳ** | Nếu tác giả theo dõi, hiện **chương sẵn sàng chưa đăng**, đích đăng và lịch gần nhất. Trạng thái đăng theo nền tảng nếu cùng một chương được đăng nhiều nơi |
| **Hành trình viết** | Chi tiết các phiên, ghi chú, cột mốc, mục tiêu và xu hướng. Có phạm vi **Tất cả**, **Theo truyện** và **Bản thảo độc lập** khi có dữ liệu |

Ưu tiên thứ tự **Viết tiếp → tiến độ có thể hành động → thông tin nhìn lại**. Khối số liệu có thể thu gọn hoặc ẩn. Tốc độ gõ, thời lượng trung bình và phân bố khung giờ hợp với màn hình chi tiết. Tỷ lệ hội thoại, suy nghĩ, thông tin và khác có thể xem ở chi tiết bản thảo hoặc bảng phân tích mà Thư viện đã đặc tả.

**Ba tiến độ của cùng một tác phẩm.** Ví dụ, **60 chương xong bản nháp**, **48 đã biên tập**, **32 đã đăng** là ba mốc khác nhau. Nếu 32 chương đã đăng đều nằm trong 48 chương đã biên tập và 16 chương còn lại được đánh dấu sẵn sàng, kho dự trữ ở đích đăng đó là **16 chương**. Tính số chương dự trữ từ tập chương được đánh dấu sẵn sàng và chưa đăng tại đích đã chọn. Các tổng tiến độ đếm chương theo định danh và theo mốc công việc đã xác nhận. Chúng có thể chồng lên nhau và được hiển thị với nhãn riêng. Một chương đã đăng vẫn có thể đang sửa phiên bản mới. Việc xuất tệp là một hoạt động riêng, có thể ghi vào lịch sử. Trạng thái đã đăng cần xác nhận và có thể gắn ngày, đích đăng và phiên bản.

## 3. Chức năng và mức triển khai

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

## 4. Nguồn dữ liệu và cách đọc số

| Nguồn | Dữ liệu | Hành trình viết và Thư viện dùng thế nào |
|---|---|---|
| **Soạn thảo / bộ đếm** | Phiên, phạm vi tại lúc viết, ID bản thảo/phiên bản, thời gian viết tích cực và lượng nhập | Xem từng phiên, tổng hợp và mở lại bản. Cùng một bộ đếm cung cấp số cho hai màn hình |
| **Thư viện / lõi dự án** | Quan hệ truyện–quyển–chương, trạng thái công việc đã xác nhận, điểm Viết tiếp | Cho biết tác phẩm đang ở đâu và mở đúng phần đang làm |
| **Hành trình viết** | Mục tiêu, cột mốc, bản ghi thủ công, ghi chú phiên và tùy chọn ghim | Thư viện đọc bản tóm tắt. Hành trình viết giữ lịch sử chi tiết |
| **Ngôn ngữ & đối chiếu / kho tài liệu** | Vai trò bản dịch, ID và phiên bản của bản gốc và bản dịch | Thống kê có thể xem riêng từng bản. Một chương có nhiều bản hoặc bản dịch vẫn là một chương trong số đếm tiến độ theo cấu trúc |

- **Lượng chữ đã viết** là lượng nhập trong kỳ. **Độ dài hiện tại** là dung lượng của phiên bản đang xem. Hiện đơn vị, như tiếng, từ hoặc ký tự. Dùng đơn vị tương thích khi cộng gộp nhiều ngôn ngữ. Chuyển bản thảo độc lập vào truyện cập nhật phạm vi bản thảo hiện tại, còn số liệu của phiên cũ giữ phạm vi tại lúc viết.
- **Hoạt động và kết quả công việc.** Một phiên sửa nhiều đoạn có thể thêm ít chữ. Số phiên, cột mốc và tiến độ biên tập giúp tác giả nhìn thấy phần việc đó. Các giá trị chỉ mô tả dữ liệu ghi nhận được. Khi có ít phiên, ghi số phiên quan sát được. Phân biệt **Chưa có dữ liệu**, **Tạm dừng** và giá trị **0** đã đo.
- **Dữ liệu cá nhân.** Phiên và ghi chú riêng mặc định lưu cục bộ. Gói chia sẻ chương chỉ lấy dữ liệu hành trình khi tác giả chủ động chọn. Nhật ký kỹ thuật dùng cho phép đo sản phẩm có cấu trúc riêng với các cột mốc và mục tiêu của tác giả.

## 5. Triển khai và kiểm chứng

| Đợt | Việc làm | Ca đạt |
|---|---|---|
| **1 · Viết tiếp và xem phiên** | Nối điểm Viết tiếp, danh sách phiên, ghi chú và cột mốc thủ công | Mở lại truyện sau gián đoạn về đúng phiên bản và vị trí. Mở tham chiếu và đọc lại giữ đúng đích Viết tiếp. Tác giả tìm được ghi chú mình đã ghim |
| **2 · Tiến độ tác phẩm** | Dùng các mốc viết, biên tập và đăng có nguồn rõ. Dựng phần tóm tắt chi tiết truyện | Hiện đúng ca 60/48/32. Thử một chương vừa đã đăng vừa có bản sửa mới. Xuất tệp giữ nguyên trạng thái đăng |
| **3 · Mục tiêu và xu hướng** | Thiết lập mục tiêu, xem theo kỳ và bật/tắt bản tóm tắt Thư viện | Thử mục tiêu theo số phiên, số chữ và số chương. Tạm dừng, đổi chỉ tiêu và xem hai kỳ có đơn vị khác nhau hiển thị rõ |
| **4 · Nhu cầu chuyên biệt** | Kho chương theo đích đăng, nhật ký thủ công và phân tích nhịp viết | Thử người viết ngắt quãng, người sửa bản thảo dài và người đăng kỳ. Kiểm tra có tìm được thông tin cần dùng trong Thư viện hay phải mở nhiều màn hình |

Ưu tiên quan sát ba tình huống: quay lại sau gián đoạn, biên tập nhiều với ít chữ mới, và kiểm tra kho chương trước lần đăng kế tiếp. Đo thời gian vào viết tiếp, số thao tác để thấy trạng thái cần thiết và mức độ tác giả hiểu cách tính. Ngưỡng độ dài phiên, số chỉ số ghim và kỳ xem mặc định có thể chỉnh sau thử nghiệm.

## Tài liệu đối chiếu

- [Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md](https://chatgpt.com/library?file_id=libfile_0e7e7e49847c8191a4f44a46be293108&account_id=personal) · trọng tâm mục 1–4, 6–7
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [Lilikan-07-Dac-ta-mo-dun-Ngon-ngu-va-doi-chieu.md](https://chatgpt.com/library?file_id=libfile_711313786244819192c23380a851e138&account_id=personal)
