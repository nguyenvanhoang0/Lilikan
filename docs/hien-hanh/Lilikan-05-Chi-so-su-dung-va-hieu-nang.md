# Lilikan · Danh mục chỉ số sử dụng, sáng tác và hiệu năng

[Mục lục và định hướng](Lilikan-00-Muc-luc-va-dinh-huong.md) · [Yêu cầu soạn thảo và nghiệm thu](Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md)

*17/11/2026 · Bản rà soát lần 2 · Đề xuất dựa trên tài liệu công khai và định hướng local-first của Lilikan*

Lilikan cần biết tác giả có thể **trở lại công việc đang dở, tìm lại điều đã ghi, và hoàn tất công việc mà dữ liệu vẫn an toàn**. Một lần tra Wiki, sửa Timeline hoặc ghi nhanh ý tưởng có giá trị ngay cả khi buổi đó không có thay đổi nào trong bản thảo.

Ba câu hỏi nên dẫn dắt đợt đo đầu tiên.

1. **Mở Lilikan xong, bao lâu tác giả đã có thể tiếp tục?** Tách thời gian máy khôi phục ngữ cảnh khỏi thời gian người dùng chọn việc tiếp theo.
2. **Tác giả có tìm và dùng lại được những gì từng ghi?** Theo dõi kết quả tra cứu, đối chiếu trong lúc viết, và ý tưởng được dùng lại.
3. **Lưu, nhập, xuất và phục hồi có hoàn tất an toàn trên thư viện thực tế?** Đo kết quả, thời gian chờ, mức ảnh hưởng và quy mô dữ liệu.

## 1. Đối chiếu với các ứng dụng và phương pháp đo

Bảng mô tả những gì tài liệu công khai của từng sản phẩm xác nhận. Cột cuối là cách áp dụng được đề xuất cho Lilikan. Các nguồn không công bố đầy đủ sự kiện nội bộ hoặc số liệu chuẩn của toàn ngành.

| Tham chiếu | Điều tài liệu xác nhận | Cách áp dụng vào Lilikan |
|---|---|---|
| **Scrivener, Novlr, Dabble** [01–03] | Scrivener có mục tiêu và lịch sử viết. Novlr tách lượng viết trong app khỏi độ dài bản thảo, vốn chịu ảnh hưởng của dán, nhập và xóa. Dabble có quy tắc riêng cho chuỗi ngày và ngày nghỉ trong mục tiêu. | Giữ số liệu nhập trực tiếp, dán, xóa và độ dài hiện tại riêng nhau. Nếu đếm chuỗi ngày, để mục tiêu và lịch cá nhân quyết định ngày đủ điều kiện. |
| **4thewords** [04] | Có biểu đồ lượng chữ và thời gian viết, lịch và khả năng chỉnh số liệu của một ngày. | Cho phép người viết ghi bù một phiên ngoài app khi cần và đánh dấu rõ nguồn tự nhập. |
| **World Anvil, Aeon Timeline** [05–06] | World Anvil hiển thị số bài và thống kê lịch sử của thế giới. Aeon tổ chức sự kiện theo quan hệ với thực thể và cho xem theo nhiều nhóm. | Đếm theo loại hồ sơ, sự kiện và liên kết. Tách số lượng tài liệu khỏi việc tác giả có tra hoặc dùng lại chúng. |
| **Obsidian** [07–09] | Có liên kết ngược, đề cập chưa liên kết, snapshot cục bộ và lịch sử phiên bản của Sync. | Đo đường dẫn từ bản thảo sang ngữ cảnh đã lưu, liên kết bị hỏng và kết quả khôi phục. Theo dõi lưu máy, sao lưu và đồng bộ bằng các trạng thái riêng. |
| **Notion, Elastic App Search** [10–11] | Notion tách tổng lượt xem và lượt xem duy nhất. Elastic cho truy vấn thống kê tìm kiếm có hoặc không có kết quả hay lượt nhấp. | Tách số lần thực hiện khỏi số người dùng hoặc số ngày sử dụng. Đo tìm kiếm rỗng, mở kết quả và hành động tiếp theo. |
| **ActivityWatch, RescueTime, Toggl Track** [12–14] | ActivityWatch mô tả giới hạn của ước lượng hoạt động và thời gian vắng mặt. RescueTime đưa phiên tập trung và mục thời gian thủ công lên dòng hoạt động. Toggl cho người dùng quyết định giữ hay bỏ thời gian rảnh đã phát hiện. | Phân biệt cửa sổ mở, nội dung hiển thị và tương tác quan sát được trong Lilikan. Cho phép hiệu chỉnh phiên khi đưa số liệu vào nhật ký cá nhân. |
| **Jira** [15] | Biểu đồ luồng cho thấy số hạng mục theo trạng thái và thời gian đi qua các trạng thái đang thực hiện. | Khi đã có trạng thái bản thảo, đếm tài liệu đang làm và thời gian qua từng giai đoạn để tác giả nhìn lại tiến độ. |
| **Amplitude, Google HEART** [16–18] | Amplitude phân tích lần dùng đầu, tần suất và lần dùng lại. Cách tính quay lại phụ thuộc sự kiện bắt đầu, sự kiện trở lại và cửa sổ thời gian. Nghiên cứu HEART nối mục tiêu trải nghiệm với tín hiệu và chỉ số. | Đo xem tác giả đã làm được việc gì ở cả lần đầu lẫn lần trở lại. Dùng thử nghiệm có nhiệm vụ rõ để kiểm tra những suy luận từ hành vi. |
| **Firebase Performance, Android Vitals, Google SRE** [19–21] | Có tiền lệ cho đo khởi động, tách thời gian ở trước và chạy nền, đo sự cố người dùng gặp, và xem độ trễ cùng lỗi và tải. | Đo tới lúc có thể thao tác hoặc thấy kết quả đầu tiên. Đọc độ trễ cùng lỗi, quy mô và tải máy. Áp dụng cách đo trong bộ thử của Lilikan. |
| **VS Code** [22] | Công khai các mức dữ liệu sử dụng, lỗi, sự cố và có cách kiểm tra dữ liệu được báo cáo. | Thiết kế phần thống kê cá nhân và phần chia sẻ chẩn đoán với quyền điều khiển riêng, kèm bản xem trước dữ liệu trước khi gửi. |

## 2. Từ điển chỉ số đề xuất

**P0** là bộ đo tối thiểu. **P0 theo tính năng** là phần cần có khi luồng tương ứng ra mắt, như đo đường tra Wiki từ bản thảo. **P0 kiểm thử** và **P0 trước phát hành** là phép kiểm chứng hoặc điều kiện phát hành. **P1** là mở rộng sau khi có nền đo. **P2** cần chức năng, mô hình dữ liệu hoặc nghiên cứu bổ sung.

**Cục bộ** phục vụ tác giả hoặc chẩn đoán trên máy. **Kiểm thử** lấy từ thư viện mẫu, người dùng thử hoặc đợt thử nghiệm có đồng ý. Các tỷ lệ theo nhóm người dùng chỉ có nếu Lilikan có mẫu nghiên cứu phù hợp hoặc sau này triển khai chia sẻ tự nguyện.

### Bộ đo tối thiểu · 10 chỉ số

Để kiểm chứng lời hứa **Mở Lilikan là có thể viết ngay**, đọc HP-01 và SD-02 cùng nhau. Khi thử với tác giả, ghi thêm lúc họ thực sự bắt đầu viết trong hai đường vào — mở lại bản thảo và tạo nháp mới. Dùng DL-03, DL-04 và DL-09 để đối chiếu độ an toàn khi rút ngắn thời gian vào viết.

| Câu hỏi | Chỉ số chủ đạo | Chỉ số đi kèm |
|---|---|---|
| Tác giả có trở lại được việc đang dở? | **SD-02** · Tỷ lệ khôi phục thành công tài liệu và vị trí đã lưu, trong số lượt đủ điều kiện. | **HP-01** · Thời gian đến khi app hoặc tài liệu sẵn sàng thao tác. |
| Tác giả có tìm lại được điều đã ghi? | **TT-02** · Tỷ lệ lượt tìm mở hoặc dùng kết quả. Đây là tín hiệu hành vi, kiểm thử **TT-12** xác nhận có tìm đúng. | **TT-01** · Tỷ lệ không có kết quả và thời gian trả kết quả. Bổ sung **TT-03** khi có luồng tra Wiki hoặc Timeline từ bản thảo. |
| Dữ liệu có được xử lý và giữ an toàn? | **DL-03** · Tỷ lệ lưu cục bộ được xác nhận và thời gian đến lúc ghi bền. | **DL-02** · Kết quả nhập/xuất, khi luồng đã có. **DL-04** · Kết quả khôi phục sau sự cố. |
| Điều kiện đối trọng | **DL-09** · Mất dữ liệu đã xác nhận. **HP-10** · Tỷ lệ phiên không sự cố. | **ĐO-01** · Chi phí và độ tin cậy của hệ đo. |

Bộ này dùng phép đo nhỏ nhất có thể cho từng câu hỏi. TT-03 cần khởi động cùng luồng tra ngữ cảnh, còn các thống kê chi tiết theo khung và loại công việc làm sau. Kiểm thử theo tính năng và kiểm tra trước phát hành thực hiện khi có đối tượng để kiểm tra.

### 2.1. Thời gian, phiên, thói quen sáng tác và công việc khác

| Mã | Chỉ số | Cách tính, cách đọc | Ưu tiên |
|---|---|---|---|
| TG-01 | Thời gian app mở và thời gian ở trước | Đo riêng vòng đời app, thời gian cửa sổ hiện hữu và thời gian có ít nhất một cửa sổ Lilikan ở trước. Có thể báo riêng thời gian app chạy nền. Các mốc khởi động và kết thúc tối thiểu phục vụ HP-01 và HP-10. | P1 |
| TG-02 | Phiên sử dụng và phiên viết | Phiên sử dụng bắt đầu bằng hành động có ích trong bất kỳ khu vực nào. Phiên viết là khoảng làm việc với bản thảo trong phiên sử dụng. Có thể chuyển giữa nhiều đoạn soạn thảo trong cùng phiên. Báo số phiên, thời lượng điển hình và ngày có hoạt động. | P1 |
| TG-03 | Thời gian theo chức năng | Ghi riêng số lần mở, thời gian hiển thị và thời gian tương tác. Tổng tương tác trong app tính theo hợp các khoảng thời gian, tránh cộng trùng các khung hoặc cửa sổ. | P1 |
| TG-04 | Phân bổ công việc | Gom các loại hoạt động từ thao tác đã biết, gồm soạn thảo, tra cứu, cập nhật Wiki, chỉnh Timeline, ghi ý tưởng và tổ chức thư viện. Chỉ phân biệt viết mới và biên tập khi có chế độ, thao tác rõ ràng hoặc tác giả tự chọn. | P1 |
| TG-05 | Khoảng ngừng và khoảng cách giữa các phiên | Tách ngừng tương tác trong phiên, thời gian từ cuối phiên Lilikan trước đến đầu phiên mới, và khoảng giữa hai phiên viết. Cập nhật Wiki giữa hai đoạn viết vẫn là hoạt động Lilikan. | P1 |
| TG-06 | Văn bản vào, ra và thay đổi ròng | Đếm riêng ký tự nhập trực tiếp, dán, nhập file, thay thế, xóa, undo/redo và di chuyển nội bộ. Đổi ròng tính theo giao dịch đã áp dụng, đối soát với kích thước tài liệu. Định nghĩa đơn vị hiển thị theo TG-10. [23] | P1 |
| TG-07 | Tốc độ gõ điển hình | Ký tự nhập trực tiếp đã hoàn tất bộ gõ trên phút của các cụm gõ đủ dài. Báo trung vị theo phiên khi đủ mẫu. Tách khỏi tốc độ tiến độ tính theo cả phiên. | P1 |
| TG-08 | Nhịp làm việc theo giờ, ngày và tác phẩm | Thống kê ngày và khung giờ thường dùng, độ dài phiên, công việc chính và số ngày hoạt động theo tác phẩm. Hiển thị theo múi giờ tác giả chọn và cho biết phạm vi dữ liệu. | P1 |
| TG-09 | Mục tiêu, mốc và nhật ký bổ sung | Tiến độ theo mục tiêu tự đặt như số phút, số buổi, chương đã sửa hoặc hồ sơ cần cập nhật. Có thể ghi một phiên viết ngoài Lilikan, ngày nghỉ, hoặc một mốc do tác giả xác nhận. Phân biệt số liệu tự nhập với số tự đo. | P2 |
| TG-10 | Đếm chữ tiếng Việt | Khi ra mắt bộ đếm, báo **ký tự** và **tiếng**, có phiên bản quy tắc đếm. Bổ sung **từ ước tính** sau khi bộ tách từ được kiểm chứng. Telex, VNI và IME là các cấu hình kiểm thử, cùng văn bản đầu ra phải cho cùng số đếm. [23, 25–26] | P0 theo tính năng, từ ước tính P1 |

### 2.2. Khởi đầu, quay lại và mức độ sử dụng tính năng

| Mã | Chỉ số | Cách tính, cách đọc | Ưu tiên |
|---|---|---|---|
| SD-01 | Lần đầu hoàn thành việc có ích | Thời gian từ lúc app sẵn sàng ở lần đầu đến khi lưu thay đổi đầu tiên, nhập xong tài liệu thật, lưu ý tưởng hoặc hoàn thành luồng tương đương. Tách người tạo mới, người nhập thư viện và người thử dữ liệu mẫu. | P1 |
| SD-02 | Nối lại việc đang dở | Trong số lượt yêu cầu hoặc tự động khôi phục có ngữ cảnh hợp lệ, đo tỷ lệ mở đúng tài liệu và tỷ lệ về đúng vị trí đã lưu khi có mốc vị trí. Ghi riêng thiếu ngữ cảnh, lỗi mở và lần phải rơi về vị trí mặc định. Đo thời gian từ mở app đến khi tài liệu sẵn sàng và tới hành động có ích đầu tiên khi quan sát được. Xem SD-09 để đọc tín hiệu người dùng đổi hướng. | P0 |
| SD-03 | Mở là dùng hay mở rồi rời | Tỷ lệ lượt mở có hành động có ích, theo luồng mở mới, trở lại từ nền hoặc mở trực tiếp một tài liệu. Gắn trạng thái phiên ngắn chỉ đọc/quan sát khi có tín hiệu yếu. | P1 |
| SD-04 | Khả dụng, bật, mở, dùng, dùng lại | Tách năm trạng thái. Tỷ lệ bật dùng mẫu số có quyền bật. Tỷ lệ hoàn tất lần đầu dùng mẫu số đã tiếp cận hoặc đủ điều kiện theo câu hỏi. Đếm lần dùng thành công từ hành động định nghĩa riêng cho từng chức năng. Số lần mở, dùng thành công theo ngày và lối mở ghi ở `usage.sqlite3` theo máy; người dùng xem ở Thư viện chức năng ([đặc tả 02/12 §10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke)). | P1 |
| SD-05 | Độ phổ biến, tần suất và chiều sâu | Theo chức năng, xem số lượt, số ngày dùng, số người hoặc thiết bị trong mẫu nếu có, tỷ lệ dùng lại và số thao tác hoàn tất. Ví dụ số người mở Wiki, số người tra thành công và số người cập nhật hồ sơ trả lời ba câu hỏi khác nhau. | P1 |
| SD-06 | Quay lại D7–13 và D28–34 | D0 là lần đầu có hành động đủ điều kiện. Trong nghiên cứu, đề xuất dùng cửa sổ 24 giờ tính từ D0, đo ít nhất một hành động đủ điều kiện trong từng khoảng D7–13 và D28–34. Tính trên nhóm đủ thời hạn quan sát. Theo dõi riêng quay lại để viết, tra cứu hoặc ghi ý tưởng. [17] | P1 |
| SD-07 | Đường vào và điểm dừng của luồng | Theo luồng đã xác định, đếm các bước từ điểm vào đến hoàn tất, lỗi, hủy hoặc mất quan sát. Ví dụ Thư viện → chọn thư mục → xem trước → nhập → mở tài liệu. So sánh đường dẫn được người dùng chọn như phím tắt, thanh công cụ hoặc liên kết trong tài liệu. | P1 |
| SD-08 | Dùng lại theo nhu cầu | Lần dùng thứ hai của tính năng hoặc lần dùng ở dịp tiếp theo có thể quan sát được. Chẳng hạn so tỷ lệ xuất gói ngữ cảnh giữa các lần xuất chương đủ điều kiện. Với thao tác hiếm như phục hồi, đo thành công khi có nhu cầu và khả năng tìm thấy lệnh trong kiểm thử. | P2 |
| SD-09 | Rời tài liệu vừa khôi phục sớm | Trong các lượt khôi phục thành công có cửa sổ quan sát đủ, đo tỷ lệ tác giả chủ động mở tài liệu khác trước thao tác có ích trên tài liệu cũ, trong N giây app ở trước. Thử N = 30 giây. Loại mở khung đối chiếu, điều hướng tự động và mở theo yêu cầu tài liệu đích. Ghi riêng lượt chưa đủ quan sát. Đây là dấu hiệu đổi ý định, cần kiểm thử hoặc phản hồi để xác nhận trải nghiệm khôi phục sai. | P0 kiểm thử, P1 thống kê |

### 2.3. Tìm kiếm, Wiki, Timeline và vòng đời tài liệu

| Mã | Chỉ số | Cách tính, cách đọc | Ưu tiên |
|---|---|---|---|
| TT-01 | Kết quả tìm kiếm | Đếm kết quả rỗng trên các lượt trả lời khi chỉ mục sẵn sàng, cùng thời gian đến kết quả đầu. Báo riêng lỗi, hủy, chỉ mục đang xây hoặc lỗi thời khi biết. | P0 |
| TT-02 | Dùng kết quả tìm kiếm | Tỷ lệ lượt đã mở hoặc dùng kết quả trên các lượt có ít nhất một kết quả dùng được và có kết cục quan sát. Đếm tối đa một lần mỗi lượt. Báo mẫu số, độ phủ và nhóm thiếu quan sát theo [mẫu số TT-02](#tt-02-mau-so). TT-01 theo dõi lượt rỗng, TT-12 kiểm độ đúng. P1 bổ sung phân tích các đường đổi truy vấn và rời luồng. | P0, phần mở rộng P1 |
| TT-03 | Tra ngữ cảnh trong lúc viết | Bản tối thiểu đếm số lần mở hồ sơ Wiki, mốc Timeline hoặc tham chiếu từ ngữ cảnh đang viết, kèm loại đích. P1 thêm thời gian đến lúc mở đích, đường vào và mốc trở về bản thảo. | P0 theo tính năng, phần mở rộng P1 |
| TT-04 | Hoạt động Wiki theo loại hồ sơ | Hồ sơ đã tạo, cập nhật, mở lại hoặc liên kết, tách tra cứu khỏi chỉnh sửa. Nhập lô và tác vụ tự động có bộ đếm riêng để đọc đúng lượng thao tác tác giả thực hiện. | P1 |
| TT-05 | Hoạt động Timeline theo lớp | Sự kiện và liên kết được tạo, chỉnh hoặc mở lại. Khi có mô hình tương ứng, tách thay đổi thứ tự kể, thời gian trong truyện và mốc tiết lộ để hiểu loại việc tác giả đang làm. | P1 |
| TT-06 | Mức phản hồi với gợi ý và cảnh báo | Đếm đã hiện, đã xem, đã rà ảnh hưởng, áp dụng, sửa, bỏ qua hoặc hoãn. Đo việc tác giả xử lý ra sao, kể cả trường hợp chỉ sửa diễn đạt hoặc có chủ ý giấu sự thật. Tỷ lệ cảnh báo sai cần được tác giả hoặc người kiểm thử xác nhận. | P1 |
| TT-07 | Chất lượng và độ phủ liên kết | Đếm liên kết hỏng, tham chiếu mơ hồ và phạm vi đã lập chỉ mục. Độ phủ có mẫu số rõ, chẳng hạn số chương đủ điều kiện trong nhóm đã chọn. Các liên kết chưa tạo có thể nằm ngoài mục đích của tác giả. | P1 |
| TT-08 | Ý tưởng được dùng lại | Số ý tưởng ghi, mở lại, gắn dự án, liên kết với tài liệu hoặc chuyển thành bản thảo. Đo thời gian tới lần dùng đầu và tỷ lệ dùng lại trong các nhóm đã đủ thời gian quan sát. | P1 |
| TT-09 | Tiến độ và tuổi của bản thảo | Số tài liệu vào từng trạng thái, số đang dở, thời gian đi qua các bước và thời gian kể từ lần đổi trạng thái cuối. Tách tạm nghỉ, lưu trữ, mở lại và hoàn thành theo lựa chọn của tác giả. [15] | P2 |
| TT-10 | Chuẩn bị bản thảo cho người khác | Đếm gói xuất có kèm thuật ngữ, hồ sơ, ngữ cảnh hoặc tài liệu đối chiếu; số mục do tác giả loại khỏi gói; và thời gian hoàn thành. Áp dụng tương tự khi có luồng dịch và bộ nhớ dịch. | P2 |
| TT-11 | Ghi nhanh ý tưởng | Đo từ lúc gọi phím tắt hoặc lệnh đến khi ô nhập sẵn sàng, tỷ lệ lưu bền hoặc khôi phục được nháp khi đóng giữa chừng và thời gian từ lúc rời tới khi trở về bản thảo. Tách hủy chủ động, mất theo dõi và kết quả khôi phục. | P1 |
| TT-12 | Tìm kiếm tiếng Việt có đáp án | Kiểm thử truy vấn có dấu, không dấu, sai dấu, NFC/NFD và biến thể tên có cấu hình. Ghi tỷ lệ có mục đúng trong top 1 và top 5, số lần khớp sai trong ca có tên gần nhau, và kết quả rỗng. NFC/NFD tương đương chuẩn tắc cần cùng kết quả trong bộ ca kiểm thử. Hành vi với sai dấu và tên gần nhau phụ thuộc chế độ tìm, vì vậy có nhóm ca giữ chính xác dấu và nhóm ca cho phép đối sánh gần. [26] | P0 kiểm thử |
| TT-13 | Độ trễ lập chỉ mục | Đo từ xác nhận lưu bền của một phiên bản đến thời điểm phiên bản đó có thể được truy xuất từ chỉ mục đang phục vụ tìm kiếm. Ghi riêng tạo, sửa, xóa hoặc tombstone, lỗi và hết giờ. Kiểm thử với truy vấn có đáp án, gồm ca tác vụ nền kéo dài. | P1 |

### 2.4. Nhập, xuất và độ an toàn của dữ liệu

| Mã | Chỉ số | Cách tính, cách đọc | Ưu tiên |
|---|---|---|---|
| DL-01 | Số tác vụ và số lần thử | Đếm nhập, xuất, sao lưu, phục hồi theo tác vụ gốc. Theo dõi riêng số lần chạy lại, dung lượng theo khoảng và phạm vi. DL-02 dùng mã tác vụ và số mục tối thiểu để tính kết quả trong đợt đầu. | P1 |
| DL-02 | Kết quả nhập/xuất | Thành công đầy đủ, một phần, hủy, hết thời gian, lỗi hoặc chưa đủ thông tin. Ghi định dạng, số mục yêu cầu và số mục thành công hoặc bỏ qua. Đối chiếu cấu trúc và định dạng chuyên sâu ở DL-12. | P0 |
| DL-03 | Thành công và độ trễ lưu cục bộ | Đo từ lúc thay đổi được tạo tới xác nhận ghi bền tại kho lưu, và từ lúc khởi tạo lượt lưu tới khi kết thúc. Theo dõi lỗi, thử lại, thay đổi chưa ghi và khoảng bảo vệ được khi ngắt đột ngột. | P0 |
| DL-04 | Khôi phục sau sự cố | Số lần có dữ liệu khôi phục được, số lần thử, thành công và thời gian đưa bản thảo trở về trạng thái chỉnh sửa được. Xác minh phạm vi khôi phục bằng dữ liệu kiểm thử hoặc xác nhận của tác giả. | P0 |
| DL-05 | Sao lưu và thử phục hồi | Tuổi của bản sao lưu gần nhất đã hoàn tất, kết quả kiểm tra tính đọc được, lần thử phục hồi gần nhất và thời gian phục hồi. Trạng thái tạo xong và trạng thái đã kiểm tra phục hồi cần hiển thị riêng. | P1 |
| DL-06 | Đồng bộ và xung đột | Khi đồng bộ ra mắt, đo các lượt thành công, độ trễ từ thay đổi local đến đồng bộ, thời gian ở hàng đợi, xung đột, cách xử lý và tình trạng sau khi kết nối lại. Tách lưu local và lỗi đồng bộ để có thể đọc chính xác. | P0 theo tính năng |
| DL-07 | Độ nhất quán của kho và chỉ mục | Nếu kiến trúc dùng tệp và SQLite hoặc chỉ mục riêng, phát hiện lệch phiên bản, tài liệu bị đổi bên ngoài và đo thời gian xây lại. Độ trễ sau lưu đo tại TT-13. | P1 |
| DL-08 | Sức khỏe dung lượng | Dung lượng tài liệu, ảnh, cache, snapshot, chỉ mục và dữ liệu đo, số lần không đủ chỗ và phần dung lượng giải phóng được. Khi nâng cấp, chuyển các chỉ số về kết quả và thời lượng sang DL-13. | P1 |
| DL-09 | Mất dữ liệu đã xác nhận và toàn vẹn sau ghi | Đếm sự cố và số mục bị ảnh hưởng khi một bản đã được báo lưu bền bị mất thay đổi, hỏng hoặc bị ghi đè ngoài dự định và có bằng chứng đối chiếu. Tách thay đổi chưa từng được xác nhận, trường hợp nghi ngờ, và số mục đã khôi phục. Dùng đọc lại, đối chiếu phiên bản hoặc checksum trong ca kiểm thử phù hợp, kết hợp mở lại kho sau lỗi. [28] | P0 |
| DL-10 | Snapshot và khôi phục phiên bản | Đếm snapshot tạo thành công, tài liệu hoặc thời điểm được bao phủ, lần thử khôi phục bản cũ và kết quả đối chiếu nội dung. Thời gian và dung lượng kiểm soát cùng DL-05 và DL-08. [08–09] | P1 |
| DL-11 | Xung đột với công cụ ngoài | Đếm ca ghi hoặc đổi tệp từ bên ngoài, tranh chấp, khóa tệp và kết quả xử lý. Kiểm thử có chủ đích với thư mục đồng bộ bên thứ ba, thay đổi do Git, sửa ngoài app và tệp bị khóa. Phân loại nguyên nhân khi có bằng chứng, giữ trạng thái chưa biết cho các ca còn lại. | P1 |
| DL-12 | Độ trung thực nhập/xuất | Với định dạng app hỗ trợ, dùng bộ mẫu có đáp án để đếm thuộc tính được giữ, đổi có chủ ý hoặc mất. Kiểm theo đường đi nhập hoặc xuất, và kiểm vòng lặp nơi có cả hai chiều. Ưu tiên cấu trúc, thứ tự, Unicode, chú thích, liên kết, ảnh và định dạng đã cam kết hỗ trợ. | P1 |
| DL-13 | Cập nhật app và nâng cấp dữ liệu | Theo từng phiên bản nguồn, đo tỷ lệ nâng cấp và mở được thư viện cũ, thời lượng chuyển đổi, bảo toàn dữ liệu và khả năng phục hồi sau ngắt. Nếu định dạng đã đổi, kiểm thử quay lui bằng bản sao có thể phục hồi hoặc bằng đường quay lui đã công bố. | P0 trước phát hành có cập nhật hoặc đổi định dạng |

### 2.5. Hiệu năng, độ ổn định và khả năng hoàn thành tác vụ

| Mã | Chỉ số | Cách tính, cách đọc | Ưu tiên |
|---|---|---|---|
| HP-01 | Khởi động đến lúc dùng được | Tách khởi động lạnh/ấm, ra cửa sổ đầu, thư viện có thể thao tác và tài liệu tiếp tục đã chỉnh sửa được. Ghi riêng mở mới và trở lại từ nền sau khi ngủ. [19, 24] | P0 |
| HP-02 | Độ trễ thao tác và độ mượt | Đo từ thao tác tới thay đổi hiển thị, mở chương/khung Wiki, cuộn tài liệu dài, tìm kiếm và gõ khi có tác vụ nền. Đo độ trễ nhập tiếng Việt tại trình soạn thảo bằng dữ liệu thử. | P1 |
| HP-03 | Thời gian tác vụ theo giai đoạn | Ghi lúc người dùng yêu cầu, vào hàng đợi, chạy, xuất hiện kết quả đầu tiên có thể dùng và hoàn tất. Báo p50/p95 theo quy tắc mẫu ở mục 3, cùng số lượt lỗi và hủy. | P1 |
| HP-04 | Sự cố và treo thấy được | Dùng tín hiệu kết thúc bất thường và không phản hồi tối thiểu cho HP-10. Khi có dữ liệu chi tiết, bổ sung thời lượng, phân loại sự cố và sự khác biệt giữa các luồng. [20] | P1 cho phần chi tiết |
| HP-05 | Tải tài nguyên | RAM điển hình và đỉnh, CPU khi rảnh và khi xử lý, dung lượng tăng, thời gian chờ hàng đợi và hiệu năng khi thư viện lớn. Với mobile/tablet, chỉ bổ sung pin và hiệu năng nền khi phù hợp nền tảng. | P1 |
| HP-06 | Hoàn thành nhiệm vụ trong kiểm thử | Tỷ lệ làm xong có/không cần trợ giúp, thời gian, số lần đi đường vòng, lỗi thấy được và độ dễ do người thử tự chấm nếu có. Dùng cho tìm lại hồ sơ, nhập thư viện, xuất gói, phục hồi và nối lại chương. [18] | P0 kiểm thử |
| HP-07 | Khả năng tiếp cận theo luồng | Kiểm thử hoàn thành các tác vụ nòng cốt bằng bàn phím, đọc màn hình hoặc chữ phóng to. Ghi bước bị chặn, mất focus, tên nút khó hiểu và chênh lệch thời gian có ý nghĩa. | P1, kiểm thử |
| HP-08 | Lý do do người dùng xác nhận | Ý kiến ngắn, tự nguyện sau tác vụ hoặc từ buổi dùng thử, như khó tìm lệnh, chờ lâu, kết quả thiếu hoặc muốn làm theo cách khác. Nối với luồng nếu người dùng đồng ý. | P1, kiểm thử |
| HP-09 | Trôi tài nguyên theo thời lượng mở | Trong kịch bản lặp cố định, đo RAM theo nhóm tiến trình, số handle trên Windows hoặc chỉ số tương đương, sau khởi động, 1 giờ, 8 giờ và qua đêm. Đo sau thời gian rảnh chuẩn để đối chiếu bộ nhớ giải phóng, ổn định nhờ cache hay tiếp tục tăng. | P1, kiểm thử |
| HP-10 | Phiên không sự cố theo phiên bản | Tỷ lệ phiên chạy app có kết quả quan sát được và đã kết thúc mà không có crash hoặc treo phải đóng. Ghi đơn vị là phiên chạy của app, số phiên quan sát được, số không rõ kết quả và loại sự cố. Đối chiếu phiên bản trên cùng kịch bản và thiết bị mục tiêu để dùng làm điều kiện phát hành. | P0 |

### 2.6. Chất lượng ghi nhận và báo lỗi

| Mã | Chỉ số | Cách tính, cách đọc | Ưu tiên |
|---|---|---|---|
| ĐO-01 | Chi phí và độ chính xác của hệ đo | So CPU, I/O, dung lượng và độ trễ tác vụ khi cùng kịch bản có và không có ghi nhận. Đối chiếu số sự kiện mong đợi với thực nhận trong kiểm thử, đo trùng/mất sau ngắt, và độ lệch giữa bộ đếm soạn thảo với chênh lệch thật theo cùng phiên bản quy tắc đếm. Gắn cờ thiếu số liệu nếu không có nguồn đối chứng. | P0 |
| ĐO-02 | Chất lượng báo lỗi thủ công | Trong các báo cáo đã được phân loại, đếm tỷ lệ đủ dữ kiện để thử tái hiện và tỷ lệ tái hiện được, tách hai kết quả. Đo thời gian từ khi nhận đến khi khoanh vùng nguyên nhân. Báo cáo tự nguyện dùng dữ liệu đã làm sạch và phiên bản app. | P1 |

## 3. Quy tắc tính để số liệu có thể đối chiếu

### Đồng hồ và ranh giới phiên

- **Thời gian hiển thị** bắt đầu khi chức năng thực sự xuất hiện trong khung đang thấy. **Thời gian tương tác quan sát được** nằm trong các khoảng suy ra từ thao tác bên trong Lilikan. Đọc yên lặng có thể hiện diện trong thời gian hiển thị và không có tín hiệu tương tác. Hiển thị mô tả đúng tên số liệu để tác giả hiểu phần ước lượng.
- **Điểm khởi đầu để thử**, coi phiên kết thúc khi đóng app, máy ngủ hoặc đã qua 15 phút không có hoạt động đủ điều kiện. Khi hết ngưỡng, chốt cuối phiên ở hoạt động có ích cuối cùng quan sát được, hoặc theo thời điểm kết thúc mà tác giả đặt nếu dùng phiên thủ công. Khoảng ngắn hơn ngưỡng có thể nằm trong thời lượng phiên nhưng phần tương tác chỉ cộng các khoảng có căn cứ. Hiệu chỉnh ngưỡng sau khi thử các phiên đọc, viết và tra cứu.
- **Nhiều khung làm việc**, mỗi khung có thể cộng thời gian hiển thị song song. Mỗi khoảng thời gian tương tác được quy về khu vực tương tác gần nhất trong cửa sổ đang hoạt động. Tác vụ nền có đồng hồ riêng và có thể trùng với cả hai.
- **Qua nửa đêm, đổi múi giờ, khóa máy hoặc bị tắt đột ngột**, dùng đồng hồ đo thời lượng phù hợp, tách đoạn khi chuyển trạng thái hệ thống, dùng mốc lịch để gom ngày, và gắn cờ kết thúc ước lượng khi thiếu mốc đóng. Khi gom theo ngày, chia phiên qua nửa đêm thành hai phần thời lượng nhưng vẫn giữ một phiên.

**Ví dụ.** Lilikan mở 90 phút và ở trước 50 phút. Tác giả tương tác 32 phút, gồm 18 phút ở bản thảo, 8 phút ở Wiki và 6 phút ở Timeline. Khung Wiki hiển thị 35 phút, trong đó có 8 phút tương tác. Tác vụ xuất chạy 40 giây trong lúc tác giả viết. Tổng thời gian tương tác vẫn là 32 phút.

### Nguyên nhân, mẫu số và dữ liệu còn thiếu

- **Tác vụ và lần thử** có mã khác nhau. Một lệnh nhập 100 chương dừng ở chương 70 rồi tự chạy lại vẫn là một tác vụ, có hai lần thực thi. Báo tình trạng cuối của tác vụ và số lượt thử. Công việc chưa có kết quả cuối cần hiện trạng thái đang chạy hoặc thiếu dữ liệu.
- **Tốc độ và chữ** lấy từ giao dịch soạn thảo đã áp dụng, sau khi IME/bộ gõ hoàn tất. Phân loại khi trình soạn thảo biết nguồn thay đổi. Với **120 ký tự nhập, 50 ký tự dán, 30 ký tự xóa**, tăng ròng là **140**, còn tốc độ gõ chỉ lấy **120**. Giao dịch nhập file, undo/redo và chuyển nội dung có loại thao tác riêng để đối soát thay đổi ròng. [23]
- **Tìm kiếm** đếm theo lần gửi truy vấn hoặc lần tìm khi gõ đã chốt. Gắn hành động với mã tạm trong phiên và giữ truy vấn nguyên văn ngoài dữ liệu đo. Tách lỗi, hủy, đang dựng chỉ mục và lượt rỗng. Trạng thái kết cục và độ phủ của TT-02 theo quy tắc dưới đây.
- **Quay lại** luôn nêu đơn vị đếm, mốc D0, cửa sổ thời gian và nhóm đủ thời hạn. Với quy ước theo thời gian trôi qua, D7–13 là từ 7 đến trước 14 ngày sau D0, D28–34 là từ 28 đến trước 35 ngày. Với nghiên cứu tự nguyện, ghi rõ số người hoặc số thiết bị, cách xử lý thiếu quan sát, rút đồng ý và cài lại. Nếu một máy là đơn vị đếm, ghi **thiết bị** trong báo cáo. [16–17]
- **Ngưỡng báo p95** đề xuất dùng từ **100 lượt đo hợp lệ trong từng nhóm so sánh**. Dưới ngưỡng, hiển thị số mẫu, trung vị, lớn nhất và phân bố nếu đủ để đọc. Có thể ghi số lượt vượt một mốc chờ đã định. Từ 100 lượt trở lên, công bố p95 cùng số mẫu, phương pháp tính và tỷ lệ lỗi/hủy. Đây là ngưỡng trình bày ban đầu của Lilikan. Các lượt lặp trên cùng thiết bị phục vụ benchmark, còn kết luận so sánh giữa thiết bị cần mẫu máy phù hợp. [27]

<a id="tt-02-mau-so"></a>

#### Mẫu số của TT-02

Xét lượt đã hiển thị ít nhất một kết quả dùng được. Xác nhận **Đã dùng** khi người dùng mở hoặc dùng ít nhất một kết quả của lượt đó. Chỉ tính một lần. Ghi **Chưa dùng** nếu quan sát được việc đổi truy vấn, rời luồng hoặc hết cửa sổ quan sát mà chưa có hành động dùng kết quả. Cửa sổ thử là 60 giây ứng dụng ở trước, tính từ kết quả đầu dùng được. Nếu mất tín hiệu trước khi biết kết cục, ghi **Thiếu quan sát**.

**TT-02 = Đã dùng / (Đã dùng + Chưa dùng)**. Độ phủ là số có kết cục chia số lượt đã hiển thị kết quả dùng được. Báo riêng số thiếu quan sát và số lượt thuộc mỗi nhóm. Khi mẫu số bằng 0, ghi **Chưa đủ dữ liệu**. Ví dụ kiểm thử gồm một lượt mở hai mục, một lượt rời luồng chưa dùng và một lượt mất tín hiệu. Kết quả kỳ vọng là TT-02 1/2, độ phủ 2/3 và một lượt thiếu quan sát.

### Cách đếm tiếng Việt

| Đơn vị hiển thị | Quy tắc đề xuất | Khi dùng |
|---|---|---|
| **Ký tự** | Đếm cụm ký tự người dùng nhìn thấy theo UAX #29. Giữ nhất quán quy ước với khoảng trắng và dấu xuống dòng; phiên bản đầu chỉ tính ký tự hiển thị và dấu cách trong dòng, bỏ dấu xuống dòng. Các dạng tương đương NFC/NFD cho cùng số đếm. [23, 26] | Tốc độ gõ và đổi ròng. |
| **Tiếng** | Đếm các đơn vị chữ cách nhau trong tiếng Việt sau khi xử lý dấu câu. Đây là quy tắc thực dụng để đếm gần đúng số âm tiết. Số, emoji, từ ngoại ngữ, dấu nối và chữ viết tắt cần ca kiểm thử cố định. Đề xuất loại đơn vị chỉ gồm số/ký hiệu khỏi số tiếng và coi cụm chữ nối bằng gạch ngang là các đơn vị riêng. [25] | Số lượng bản thảo ở bản đầu. |
| **Từ ước tính** | Dùng bộ tách từ tiếng Việt có phiên bản và kiểm tra bằng văn bản có đáp án, gồm tên riêng, thuật ngữ và văn bản trộn ngôn ngữ. Ví dụ **“học sinh”** là hai tiếng và có thể được bộ tách ghép thành một từ. Lưu phiên bản cùng bộ đếm khi tính, so sánh và hiển thị lịch sử. [25] | Tùy chọn sau khi bộ tách được kiểm chứng. |

Khoảng trắng trong văn bản tiếng Việt thường phân cách tiếng và có thể nằm bên trong một từ nhiều tiếng. UAX #29 cung cấp quy tắc ranh giới mặc định. Lilikan dùng quy tắc đó cho ký tự và dùng quy tắc riêng hoặc bộ tách chuyên biệt cho hai đơn vị còn lại. Khi đổi thuật toán đếm, đánh dấu phiên bản trong biểu đồ. Nếu tính lại dữ liệu cũ, chỉ tính lại phần có văn bản hoặc mốc đối chiếu còn sẵn. [23, 25–26]

Telex và VNI là hai cách gõ có thể chạy qua bộ gõ/IME. Kiểm thử theo tổ hợp cách gõ, môi trường bộ gõ và hệ điều hành với cùng văn bản đầu ra. App dùng kết quả văn bản để đếm. Trường cấu hình bộ gõ thuộc dữ liệu kiểm thử hoặc thông tin người dùng tự khai khi báo lỗi, tránh suy ra từ chuỗi phím.

## 4. Dữ liệu nào cần tồn tại và nằm ở đâu

| Mục đích | Dữ liệu tối thiểu | Cách dùng đề xuất |
|---|---|---|
| **Nhật ký của tác giả** | Mốc phiên hoặc ngày, khu vực, loại công việc, bộ đếm, thời lượng và mã nội bộ của tài liệu nếu cần thống kê theo tác phẩm | Tổng hợp tự động trên máy. Cho phép tạm dừng, xóa và xuất lịch sử. Có thể dùng chỉ số theo tài liệu khi tác giả muốn xem. |
| **Chẩn đoán kỹ thuật** | Phiên bản, nền tảng, tên tác vụ cố định, nhóm quy mô, các mốc thời lượng, trạng thái kết thúc và mã lỗi đã làm sạch | Phục vụ kiểm thử và xem chẩn đoán cục bộ. Gói chia sẻ một lần có bản xem trước và mặc định loại nhật ký cá nhân, gồm TG-08 theo tác phẩm. |
| **Nghiên cứu tính năng** | Số đếm đã tổng hợp và kết quả nhiệm vụ. Nếu cần đo quay lại giữa nhiều ngày, chỉ dùng dữ liệu của mẫu thử theo thiết kế đã thống nhất với người tham gia. | Đề xuất giữ thuần cục bộ cho tới khi có trang quản lý và người dùng đồng ý (02/12). Mọi kênh gửi từ app cần quyết định sản phẩm riêng, mặc định tắt và có danh mục dữ liệu cho phép để người dùng kiểm tra. |

Danh mục số liệu chỉ cần hành vi trong Lilikan. Dữ liệu đo không cần nội dung chương, nội dung dán, chuỗi phím, truy vấn nguyên văn, tên tệp, đường dẫn kho, địa chỉ repo, tên nhân vật hoặc hoạt động trong ứng dụng khác. Các bộ đếm lấy từ trình soạn thảo, lệnh của Lilikan và kết quả tác vụ. Thông báo lỗi đưa vào gói chia sẻ nên dùng mã đã làm sạch vì lỗi thô có thể chứa đường dẫn hoặc đoạn nội dung.

**Đề xuất lưu trữ.** Giữ nhật ký cá nhân và bộ đếm ngoài kho tác phẩm theo dõi bằng Git. Tích lũy trong bộ nhớ và ghi theo cụm hoặc theo phiên. Tổng hợp theo ngày để xem dài hạn, giữ chẩn đoán chi tiết theo thời hạn được đặt sau khi đo chi phí. Đồng bộ nhật ký cá nhân giữa máy và gửi số liệu sản phẩm là hai quyết định riêng.

**Hợp đồng ghi nhận tối thiểu.** Mỗi loại sự kiện có định nghĩa, chủ thể là hành động hay tác vụ, điểm bắt đầu/kết thúc, mẫu số nếu có tỷ lệ, thuộc tính được phép và phiên bản cách tính. Mỗi tác vụ nhập/xuất/lưu dùng trường kết quả nhất quán. Cần nhận diện lần thử lại, khôi phục sau crash và thay đổi phiên bản bộ đếm để tránh tạo số liệu trùng.

### Chiều phân tích trong hợp đồng ghi nhận

| Chiều | Cách ghi đề xuất | Dùng cho |
|---|---|---|
| Phiên bản Lilikan và hệ điều hành | Phiên bản app, họ hệ điều hành và phiên bản chính khi cần. Gói báo lỗi cho phép xác nhận bản chi tiết nếu phục vụ tái hiện. | So khởi động, sự cố, nâng cấp. |
| Loại lưu trữ | HDD, SSD, loại khác hoặc chưa rõ, lấy từ môi trường kiểm thử hoặc dữ liệu có thể xác minh. Giữ nhóm riêng cho ổ mạng hoặc rời khi cần so kịch bản. | So ghi bền, nhập/xuất, xây chỉ mục. |
| Quy mô thư viện | Nhóm theo số tài liệu, dung lượng hoặc số từ tùy tác vụ, giới hạn chi tiết trong dữ liệu chia sẻ. | So các tác vụ có khối lượng tương đương. |
| Cách gõ và bộ gõ/IME | Ghi riêng cách gõ như Telex/VNI và môi trường bộ gõ trong ma trận thử. Nếu báo lỗi thủ công, dùng thông tin tác giả cung cấp. | Kiểm thử bộ đếm, sửa dấu và độ trễ soạn thảo. |
| Thư mục có đồng bộ ngoài | Có, không hoặc chưa rõ, dựa trên cấu hình kiểm thử hoặc người dùng xác nhận. | Phân tích va chạm tệp và lỗi lưu. |

**Quy tắc chia sẻ.** Với gói chẩn đoán cá nhân, chỉ xin các trường cần cho lỗi và cho người gửi kiểm tra trước. Với bảng tổng hợp từ mẫu tự nguyện, đề xuất chỉ hiển thị nhóm có ít nhất **20 người hoặc thiết bị độc lập** theo đơn vị đã chọn. Gộp hoặc ẩn nhóm nhỏ, xét tổ hợp phiên bản × nền tảng × quy mô và các ô có thể suy ra từ tổng. Ngưỡng 20 là điểm khởi đầu để xem xét khi có nghiên cứu thực tế. Quy tắc này bổ sung cho việc giảm trường thu thập và kiểm tra tổ hợp hiếm. [29]

## 5. Thứ tự triển khai và kiểm chứng

| Đợt | Phần làm trước | Kết quả cần kiểm chứng |
|---|---|---|
| **A · Desktop, Thư viện và Soạn thảo** | Phần bộ đo tối thiểu ứng với app sẵn sàng, mở lại tài liệu, lưu bền, phục hồi, độ ổn định, chất lượng ghi nhận và kết quả nhập/xuất khi có. Kiểm TT-12 nếu tìm kiếm xuất hiện từ đợt này. | Lỗi khi lưu, thử lại, khóa/ngủ máy, mở hai cửa sổ, tắt đột ngột và mở lại. Khi có bộ đếm tiếng Việt, thử Telex, VNI, IME, dán, thay thế và undo/redo bằng cùng dữ liệu đầu ra. |
| **B · Tìm kiếm, Wiki, Timeline, Ý tưởng** | Hoàn tất TT-01/TT-02 khi tìm kiếm ra mắt, chạy TT-12, thêm TT-03 tối thiểu khi có tra ngữ cảnh. Mở rộng sau với TT-11, TT-13, dùng lại ý tưởng và cảnh báo tác động. | Hồ sơ có và không có, tìm có dấu/không dấu/sai dấu, tên gần nhau, tra Wiki khi viết, quay về chương, cập nhật Timeline và độ trễ từ lưu đến tìm được. |
| **C · Dữ liệu lớn, cập nhật và đồng bộ** | Thời gian từng giai đoạn, hàng đợi, trôi tài nguyên, sao lưu, độ trung thực nhập/xuất, xung đột bên ngoài và DL-13 khi phát hành bản nâng cấp. | So thư viện mới, mẫu khoảng 20 và 2.000 chương, và mẫu tải lớn hướng tới 10.000–20.000 tài liệu hoặc khoảng 20 triệu từ. Dùng máy 8 GB và 16 GB RAM, ghi rõ HDD/SSD nếu khác nhau, lượt lạnh/ấm và phiên 8 giờ hoặc qua đêm. |
| **D · Thử nghiệm với tác giả** | Dùng lại theo chức năng, quay lại, hoàn thành nhiệm vụ, khả năng tiếp cận, phản hồi về mức độ dễ dùng. | Ghi cách tuyển người, đơn vị đo, số mẫu, thời hạn quan sát và mục tiêu tác vụ. Nếu có đề xuất chia sẻ thống kê, duyệt danh mục dữ liệu và thiết kế đồng ý ở đợt này. |

### Điều kiện đối trọng khi tối ưu và phát hành

| Mục tiêu cải thiện | Điều kiện cần kiểm tra trước khi chấp nhận |
|---|---|
| **Khởi động và nối lại nhanh hơn** | Đối chiếu HP-01 với SD-02 và HP-10 trên cùng thư viện và thiết bị. Tạm dừng phát hành để xử lý nếu bản mới gây ra sự cố tái hiện được hoặc hồi quy rõ của tỷ lệ phiên không sự cố trong luồng nòng cốt. |
| **Lưu hoặc phục hồi nhanh hơn** | Đo DL-03/DL-04 cùng DL-09. **Chặn phát hành khi còn lỗi mất dữ liệu đã xác nhận hoặc hỏng dữ liệu tái hiện được trong luồng được hỗ trợ.** Thử ngắt ngay trước và sau xác nhận lưu, mở lại thư viện, và đối chiếu bản đã xác nhận. Đọc lại hoặc checksum hỗ trợ phát hiện sai khác. Kiểm chứng độ bền cần thêm kịch bản ngắt và mở lại theo hợp đồng lưu. [28] |
| **Nhập/xuất hoặc tìm kiếm nhanh hơn** | Đối chiếu với tỷ lệ thành công, số mục nhận được và DL-12 theo định dạng đã hỗ trợ. Với tìm kiếm, kiểm bộ truy vấn TT-12 để phát hiện giảm độ đúng hoặc tăng khớp nhầm. |
| **Cập nhật hoặc đổi định dạng kho** | Chặn phát hành nếu một đường nâng cấp được hỗ trợ làm mất khả năng mở hoặc phục hồi dữ liệu cũ. Kiểm cả ngắt giữa chừng và đường quay lui có thể dùng trong thực tế. |
| **Thêm ghi nhận** | So sánh có và không có ghi nhận qua ĐO-01. Điều tra sự kiện bị mất/trùng hoặc chênh lệch bộ đếm trước khi dùng báo cáo cho quyết định phát hành. |

Khi có nền đo đại diện, chốt ngưỡng hồi quy của HP-10 và ngân sách CPU/I/O/độ trễ cho ĐO-01 theo từng thiết bị và tác vụ. Lượt thử ít cần ghi số ca chạy, số ca lỗi và mức lặp lại quan sát được. **Không ghi nhận sự cố trong mẫu đã thử** là kết quả của mẫu đó. [20–21, 27]

**Màn hình cá nhân.** Đề xuất một nơi xem chủ động với số ngày hoạt động, thời gian theo loại việc, lượng văn bản thay đổi và mốc tác phẩm khi các chỉ số tương ứng có sẵn. Chuỗi ngày và mục tiêu mặc định ẩn, tác giả có thể bật theo nhu cầu. Số lần thử lại, RAM và p95 thuộc chẩn đoán hoặc kết quả kiểm thử.

**Phần cần kiểm chứng tiếp** gồm ngưỡng tách phiên, cửa sổ rời tài liệu vừa khôi phục, ngưỡng theo dõi khi tìm kiếm, bộ tách từ, thời hạn giữ chẩn đoán và các ngưỡng báo cáo mẫu. Chốt mục tiêu tốc độ, tỷ lệ quay lại và ngân sách hệ đo sau khi có bản đo Lilikan với dữ liệu và thiết bị mục tiêu.

## 6. Nguồn công khai

- **[01] Literature & Latte**, hướng dẫn Scrivener 3 cho Windows, mục 20.1 về mục tiêu và lịch sử viết. [Scrivener 3 User Manual](https://www.literatureandlatte.com/docs/Scrivener_Manual-Win.pdf)
- **[02] Novlr**, định nghĩa lượng viết và độ dài dự án. [How are Novlr analytics calculated?](https://help.novlr.org/en/article/how-are-novlr-analytics-calculated-1r60qo2/)
- **[03] Dabble**, số liệu, chuỗi ngày và lịch nghỉ. [Track your stats and streaks](https://www.dabblewriter.com/docs/goals-progress/stats-and-streaks)
- **[04] 4thewords**, lịch, biểu đồ và chỉnh tay. [Writing Stats](https://4thewords.com/writing-stats)
- **[05] World Anvil**, thống kê thế giới và lưu ý cách ghi lịch sử. [How to Check Your World's Statistics](https://www.worldanvil.com/learn/world/world-stats)
- **[06] Aeon Timeline**, sự kiện, thực thể và quan hệ. [Key Concepts: Parts of a Timeline](https://help.aeontimeline.com/article/20-key-concepts)
- **[07] Obsidian**, liên kết ngược và đề cập chưa liên kết. [Backlinks](https://obsidian.md/help/plugins/backlinks)
- **[08] Obsidian**, snapshot và phục hồi cục bộ. [File recovery](https://obsidian.md/help/plugins/file-recovery)
- **[09] Obsidian**, lịch sử đồng bộ và phiên bản. [Version history](https://obsidian.md/help/Obsidian%2BSync/Version%2Bhistory)
- **[10] Notion**, tổng lượt xem và lượt xem duy nhất. [Page analytics](https://www.notion.com/en-gb/help/page-analytics)
- **[11] Elastic**, bộ lọc truy vấn theo kết quả và lượt nhấp. [Analytics queries API](https://www.elastic.co/guide/en/app-search/current/queries.html)
- **[12] ActivityWatch**, cách ước lượng thời gian hoạt động và trường hợp sai lệch. [FAQ](https://docs.activitywatch.net/en/latest/faq.html)
- **[13] RescueTime**, dòng thời gian hoạt động và các mục phiên. [Timesheets Overview](https://help.rescuetime.com/article/400-rescuetime-timesheets)
- **[14] Toggl Track**, theo dõi thời gian và xử lý khoảng rảnh. [Time Tracking Anywhere](https://toggl.com/product/time-tracking-anywhere)
- **[15] Atlassian Jira**, trạng thái công việc và thời gian chu kỳ. [Cumulative flow diagram](https://support.atlassian.com/jira-software-cloud/docs/what-is-the-cumulative-flow-diagram/)
- **[16] Amplitude**, lần dùng đầu, tần suất và dùng lại tính năng. [Analyze the adoption of a feature](https://www.amplitude.com/docs/get-started/analyze-feature-adoption)
- **[17] Amplitude**, cách xác định cửa sổ và mẫu số quay lại. [How the Retention Analysis chart calculates retention](https://www.amplitude.com/docs/analytics/charts/retention-analysis/retention-analysis-calculation)
- **[18] Rodden, Hutchinson và Fu**, nghiên cứu đo trải nghiệm người dùng ở quy mô lớn, CHI 2010. [Measuring the User Experience on a Large Scale](https://research.google/pubs/measuring-the-user-experience-on-a-large-scale-user-centered-metrics-for-web-applications/)
- **[19] Firebase**, các mốc khởi động, ở trước và chạy nền. [App start, app-in-foreground, and app-in-background traces](https://firebase.google.com/docs/perf-mon/app-start-foreground-background-traces)
- **[20] Android Developers**, tỷ lệ sự cố và không phản hồi mà người dùng gặp. [Crashes](https://developer.android.com/topic/performance/issues/crash) · [ANRs](https://developer.android.com/games/optimize/vitals/anr)
- **[21] Google SRE**, độ trễ, tải, lỗi và bão hòa. [Monitoring Distributed Systems](https://sre.google/sre-book/monitoring-distributed-systems/)
- **[22] Microsoft VS Code**, mức thu thập và cách xem dữ liệu chẩn đoán. [Telemetry](https://code.visualstudio.com/docs/configure/telemetry)
- **[23] Unicode Consortium**, ranh giới cụm ký tự và từ. [Unicode Standard Annex #29](https://www.unicode.org/reports/tr29/)
- **[24] Electron**, các mốc hệ thống như suspend và resume. [powerMonitor](https://www.electronjs.org/docs/latest/api/power-monitor/)
- **[25] Đinh và cộng sự**, đối chiếu phương pháp tách từ tiếng Việt, và Universal Dependencies giải thích quy ước khoảng trắng. [Word Segmentation of Vietnamese Texts](https://aclanthology.org/L08-1355/) · [Word Segmentation](https://universaldependencies.org/workgroups/newdoc/word_segmentation.html)
- **[26] Unicode Consortium**, tương đương chuẩn tắc và NFC/NFD. [Unicode Standard Annex #15](https://www.unicode.org/reports/tr15/)
- **[27] NIST/SEMATECH**, cách ước lượng phân vị dựa trên mẫu và thứ hạng quan sát. [Percentiles](https://itl.nist.gov/div898/handbook/prc/section2/prc262.htm)
- **[28] SQLite**, giả định lưu bền và kiểm thử hành vi commit khi xảy ra sự cố. [Atomic Commit In SQLite](https://www.sqlite.org/atomiccommit.html)
- **[29] NIST**, giảm rủi ro nhận diện, gồm xem xét tổ hợp thuộc tính và ẩn ô có số lượng nhỏ. [De-Identifying Government Datasets](https://csrc.nist.gov/pubs/sp/800/188/final)
