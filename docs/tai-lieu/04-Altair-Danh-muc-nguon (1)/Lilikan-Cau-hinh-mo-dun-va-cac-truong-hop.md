# Lilikan · Cấu hình mô-đun và các trường hợp sử dụng

**Tổng hợp đề xuất · 19/11/2026**

Tài liệu này tập hợp các mức **Tắt, Cơ bản và Nâng cao**, cách phối hợp giữa tám mô-đun và những ca cần kiểm khi đổi cấu hình. Dùng cùng hồ sơ 09, 10, 11, 12 và 17. Phạm vi của tài liệu là hành vi và nghiệm thu cấu hình. Cấu trúc SQLite, bảng, định dạng bộ tệp sao lưu và chính sách giữ revision tiếp tục theo tài liệu lưu trữ hiện hành.

## 1. Hai mức tính năng và các cấu hình sử dụng

| Khái niệm | Quy tắc |
| --- | --- |
| **Mức tối thiểu luôn có** | Thư viện và Soạn thảo giữ ít nhất mức Cơ bản. Lõi mở, ghi, phục hồi, nhập–xuất dự án và sao lưu luôn hoạt động. |
| **Tắt** | Dừng thao tác và tác vụ mới của mô-đun trong phạm vi đã chọn. Giữ dữ liệu, ID, liên kết, mốc, căn cứ và lịch sử đã có. Đích cũ có thể mở để đọc khi còn dữ liệu và có quyền. |
| **Cơ bản** | Bật luồng thường dùng của mô-đun. Mỗi mô-đun làm việc với dữ liệu của mình và dùng nguồn chia sẻ theo khả năng đã có. |
| **Nâng cao** | Bao gồm luồng Cơ bản và các khả năng chuyên sâu đã chọn. Một khả năng liên mô-đun chỉ sẵn sàng khi có nguồn và đủ dữ kiện. |

| Cách sử dụng | Thành phần | Nhóm trạng thái theo kiểm kê |
| --- | --- | ---: |
| **Tối giản** | Thư viện và Soạn thảo Cơ bản, sáu mô-đun tùy chọn Tắt | **27** |
| **Tối giản có tra cứu** | Tối giản + Tìm kiếm Cơ bản | **30** |
| **Cơ bản toàn app** | Tám mô-đun Cơ bản | **49** |
| **Cơ bản + nâng cao tùy chọn** | Chọn các khả năng nâng cao theo nhu cầu, có thể tắt các mô-đun tùy chọn ít dùng | Tính theo cấu hình thực tế. Nếu giữ đủ tám mô-đun Cơ bản, lấy **49** cộng các nhóm nâng cao được chọn và phụ thuộc, tính một lần phần dùng chung. |
| **Nâng cao đầy đủ** | Toàn bộ mô-đun ở Nâng cao và các khả năng nâng cao trong phạm vi đã kiểm kê | **72** |

**Windows V1 có 23 nhóm nền theo kiểm kê**, gồm luồng viết một khung, Viết tiếp, lưu và phục hồi, tìm văn bản đã lưu, nhập–xuất và sao lưu theo phiên. Đây là mốc triển khai ban đầu. Cấu hình 27–72 mô tả app sau khi tám mô-đun đã có mặt. Đồng bộ nhiều thiết bị, AI và những khả năng mở rộng chưa đặc tả đủ thuộc các đợt riêng.

Số đếm tính **nhóm trạng thái và ngữ cảnh làm việc**, chẳng hạn vòng đời Ý tưởng là một nhóm có bốn giá trị. Các số này dùng để khoanh phạm vi triển khai và kiểm thử. Số nhóm tác giả thực sự dùng có thể thấp hơn khi truyện thiếu dữ kiện.

## 2. Ma trận Tắt, Cơ bản và Nâng cao

Số in đậm là số nhóm trạng thái của mô-đun ở mức tương ứng. Cột Nâng cao tính tổng, gồm cả phần Cơ bản. Mức Tắt ghi **0** cho phần hoạt động riêng của mô-đun. Lõi vẫn giữ khả năng điều phối cấu hình, mở dữ liệu cũ và xử lý tham chiếu.

| Mô-đun | Tắt | Cơ bản | Nâng cao |
| --- | --- | --- | --- |
| **01 · Thư viện** | Duy trì mức Cơ bản. Có thể thu gọn hoặc ẩn bảng tổng quan. | **5** · Mở và tổ chức truyện, quyển, chương, bản thảo rời. Duyệt, xem Gần đây và tình trạng tác phẩm. | **6** · Thêm bảng tổng quan, kỳ xem, bộ lọc và số liệu theo nguồn khả dụng. |
| **02 · Soạn thảo** | Duy trì mức Cơ bản. Có thể đóng khung phụ hoặc tắt phân tích tùy chọn. | **11** · Viết, lưu, Viết tiếp, hoàn tác và tìm–thay trong Doc. Khi Đối chiếu Cơ bản cần hai bản, Soạn thảo hỗ trợ hai khung với một quyền sửa. | **14** · Thêm khung thứ ba, bố cục và vai trò linh hoạt, rà biên tập, phân tích theo mốc và xem lịch sử chi tiết. |
| **03 · Ý tưởng** | **0** · Dừng ghi nhanh, duyệt và ghi lượt dùng mới qua mô-đun. Giữ ý tưởng đã lưu, đích và lịch sử dùng. | **5** · Ghi nhanh, tag, vòng đời, duyệt thẻ, liên kết và mức sử dụng theo từng đích. | **6** · Thêm mốc gieo–thu hoạch, neo cảnh/đoạn và khả năng rà theo phạm vi, nhánh hoặc lô. |
| **04 · Wiki** | **0** · Dừng chỉnh hồ sơ qua mô-đun và quét gợi ý Wiki. Mở tham chiếu cũ theo quyền đọc. | **3** · Hồ sơ nền, tên, bí danh, quan hệ, nguồn và thuật ngữ đã duyệt. Có thể tạo trước khi có chương hay Timeline. | **9** · Thêm hiệu lực theo mốc, bản chất, vỏ bọc, điều từng người biết hoặc tin và mức tiết lộ. |
| **05 · Timeline** | **0** · Dừng lập lịch, chỉnh cảnh và các tác vụ Timeline mới. Giữ ID cảnh, Arc, neo và mốc đã chốt. | **4** · Thứ tự kể, Arc, cảnh dự kiến và neo văn bản. Gắn hiện diện khi có nguồn Wiki. | **9** · Thêm sự kiện, thời gian thế giới, POV song song, mốc thử/chốt, rà tác động và kế thừa cảnh tại điểm rẽ. |
| **06 · Tìm kiếm** | **0** · Dừng tìm toàn kho và cập nhật FTS. Tìm–thay trong Doc tiếp tục ở Soạn thảo. | **3** · Tìm bản văn đã lưu có dấu hoặc không dấu, về đúng bản và đoạn. Tra tên Wiki khi nguồn được phép dùng. | **3** · Mở rộng truy vấn theo cảnh, Arc, quan hệ và khoảng hiệu lực. Dùng cùng các nhóm trạng thái tìm kiếm, với nhiều nguồn cần kiểm hơn. |
| **07 · Ngôn ngữ và đối chiếu** | **0** · Dừng đối chiếu, rà dịch và tạo gói ngữ cảnh mới. Bản dịch vẫn mở như Doc và giữ đúng ngôn ngữ, lịch sử, mốc nguồn. | **1** · Chọn hai bản, cuộn độc lập, mở đúng ngôn ngữ và phiên bản. Đọc thuật ngữ Wiki khi được phép. | **5** · Thêm ánh xạ tách/gộp, lượt rà theo mốc, gói ngữ cảnh theo người nhận và xử lý góp ý. |
| **08 · Hành trình viết** | **0** · Dừng ghi phiên và số liệu cá nhân mới. Giữ lịch sử đã có. Lõi vẫn giữ dữ kiện tiến độ, lần đăng và sao lưu theo phiên làm việc. | **6** · Phiên, ghi chú, cột mốc, ghim/ẩn và đọc tiến độ tác phẩm. | **9** · Thêm mục tiêu theo kỳ, xu hướng, bảng tổng hợp và theo dõi đăng theo ngôn ngữ, nhánh, đích đăng. |
| **Lõi dùng chung** | Luôn hoạt động | **11** · Tính một lần cho app | **11** · Dùng lại cùng lõi |

Hành vi hiển thị, quyền sửa và vòng đời dữ liệu giữ các nghĩa riêng. **Ẩn** đổi khả năng nhìn thấy hoặc tra thông thường. **Khóa** ngăn ghi vào khung đang đọc. **Tắt** dừng hoạt động mới của tính năng. **Lưu trữ** đổi vòng đời bản ghi và giữ lịch sử theo quy tắc hiện hành.

### Đối chiếu nhóm trạng thái theo cách quản lý

| Nhóm | Windows V1 | Cơ bản toàn app | Nâng cao bổ sung | Nâng cao đầy đủ |
| --- | ---: | ---: | ---: | ---: |
| Nghiệp vụ đi cùng dự án | 4 | 12 | 13 | 25 |
| Làm việc và nhật ký trên máy | 5 | 15 | 5 | 20 |
| Vận hành và phục hồi tác vụ | 5 | 5 | 0 | 5 |
| Điều phối lúc app chạy | 6 | 7 | 0 | 7 |
| Tính lại từ dữ liệu nguồn | 3 | 10 | 5 | 15 |
| **Tổng** | **23** | **49** | **23** | **72** |

Bật thêm một mô-đun có thể mở rộng trạng thái của công việc hiện tại mà vẫn dùng cùng một hợp đồng. Ví dụ, Đối chiếu thêm nguồn và đích rà. Quyền sửa khung vẫn do Soạn thảo cấp một lần theo không gian.

## 3. Các phần nâng cao tùy chọn

Bảng này tách phần nâng cao thành các lựa chọn có thể bật theo nhu cầu. Mô-đun ở Nâng cao có thể bật một phần hoặc toàn bộ các khả năng của nó. Cấu hình theo nhu cầu giữ những quyền và phụ thuộc của mô-đun sở hữu dữ liệu.

| Lựa chọn | Mô-đun chính | Nhóm tăng thêm | Nguồn hoặc điều kiện |
| --- | --- | ---: | --- |
| Khung viết mở rộng | Soạn thảo | +1 | Dùng quyền sửa của Soạn thảo. |
| Rà bản thảo | Soạn thảo | +2 | Cần mốc bản văn. Phân tích và việc rà theo đúng bản đang xem. |
| Gieo và thu hoạch | Ý tưởng | +1 | Đích cảnh hoặc đoạn cần tồn tại để gắn. Ý tưởng vẫn ghi được khi chưa có đích. |
| Thời gian thế giới | Timeline | +4 | Dùng Timeline cơ bản và các mốc có đủ căn cứ. |
| Wiki theo hiệu lực | Wiki | +3 | Tra theo mốc thế giới cần Thời gian thế giới và mốc đã chốt. Nếu chưa có Thời gian thế giới, chọn cả hai sẽ tăng **7 nhóm**. |
| Bản chất và tiết lộ | Wiki | +4 | Có thể ghi bản chất và tri thức sớm. Lọc phần độc giả được biết cần vị trí kể. Dùng chung một nhóm ngữ cảnh xem với Wiki theo hiệu lực. |
| Nhánh và kế thừa cảnh | Lõi dự án, Timeline | +1 | Cần mốc nội dung và điểm rẽ. Rẽ theo thứ tự kể có thể thực hiện bằng vị trí chương hoặc cảnh. |
| Rà bản dịch | Ngôn ngữ và đối chiếu | +2 | Cần cặp bản và mốc xác định. Khi thiếu ánh xạ, hai bản vẫn cuộn độc lập. |
| Gói chia sẻ và góp ý | Ngôn ngữ và đối chiếu | +2 | Gói thủ công dùng phần được duyệt. Tự lọc tiết lộ cần nguồn Wiki và vị trí kể phù hợp. |
| Mục tiêu và tổng quan viết | Hành trình viết, Thư viện | +3 | Cần dữ liệu phiên và bộ đếm để có số liệu tương ứng. |
| Đăng kỳ | Hành trình viết, lõi dự án | +1 | Cần chương, nhánh, ngôn ngữ, nơi đăng và bản ghi đăng khi có. |

Toàn bộ lựa chọn cho **23 nhóm bổ sung** sau khi gộp một nhóm dùng chung của hai phần Wiki. Tìm kiếm Nâng cao thêm cách tra trên dữ liệu đang có, dùng cùng ba nhóm trạng thái tìm kiếm. Ví dụ, tra Arc có thể dùng Timeline Cơ bản. Tra người giữ vật phẩm tại một mốc cần Wiki theo hiệu lực.

### Cấu hình mẫu trên nền tám mô-đun Cơ bản

| Nhu cầu | Phần nâng cao được chọn | Tổng nhóm |
| --- | --- | ---: |
| Soạn và tự rà | Khung viết mở rộng + Rà bản thảo | **52** |
| Dịch và gửi biên tập | Rà bản dịch + Gói chia sẻ và góp ý | **53** |
| Viết truyện đăng kỳ | Gieo và thu hoạch + Mục tiêu và tổng quan viết + Đăng kỳ | **54** |
| Chia sẻ chương có giới hạn tiết lộ | Bản chất và tiết lộ + Gói chia sẻ và góp ý | **55** |
| Quản lý thế giới có nhiều nhánh | Thời gian thế giới + Wiki theo hiệu lực + Bản chất và tiết lộ + Nhánh | **60** |

Các tổ hợp tính trên nền 49 nhóm. Nếu tắt một mô-đun tùy chọn, tính lại theo mức đã chọn và xét từng khả năng phụ thuộc. Các mốc và dữ kiện cũ tiếp tục được bảo toàn dù số nhóm đang hoạt động giảm.

## 4. Phạm vi cấu hình và cách giải quyết phụ thuộc

Đề xuất đặt lựa chọn mặc định ở cấp Thư viện và cho chỉnh theo truyện đối với các phần mang ngữ cảnh truyện, như Wiki, Timeline, Ý tưởng và Đối chiếu. Bố cục, khung, tổng quan cá nhân và chế độ điểm nhìn dùng phạm vi không gian viết hoặc máy khi phù hợp. Một quyết định ở truyện A áp dụng trong A. Truyện B và bản gốc Dùng chung giữ phạm vi riêng.

Khi mở một chức năng, Lilikan xét lần lượt lựa chọn của tác giả, khả năng của mô-đun nguồn và dữ kiện tại mốc đang xem. Trạng thái của từng phép tra có thể khác mức chung của mô-đun.

| Tình huống | Hành vi |
| --- | --- |
| Tính năng hoặc mô-đun nguồn đang Tắt | Báo nguồn cần bật ở phép tra liên quan. Các thao tác độc lập trong mô-đun đang dùng vẫn chạy. |
| Nguồn đang bật và dữ kiện còn thiếu | Hiện **Chưa xác định** hoặc chỉ rõ dữ kiện còn thiếu. Cho về hồ sơ hoặc cách xem cơ bản. |
| Nguồn hiện có và kết quả đang dựng lại | Hiện **Đang cập nhật** ở kết quả tương ứng. Kiểm đúng phạm vi trước khi dùng kết quả cho chia sẻ hoặc tiết lộ. |
| Có lịch sử đã xác nhận hoặc mốc đã ghim | Mở bản lịch sử đúng mốc theo quyền. Lịch sử của bản đã rà hay đã xuất giữ nguyên khi cấu hình hiện hành đổi. |

**Khi hạ mức hoặc tắt**, dừng yêu cầu mới của phần bị tắt. Nếu đang có bản sửa hoặc nhập liệu tổ hợp, hoàn tất bước lưu cần thiết trước khi đổi đích hoặc đóng khung. Giữ lựa chọn theo phạm vi và giữ dữ liệu nghiệp vụ đã ghi.

**Khi bật lại**, đọc dữ liệu hiện hành trước khi chạy tác vụ. Dùng mốc lưu, phạm vi và đích hiện tại để bắt kịp chỉ mục, kiểm neo hoặc tính lại Cần rà. Các kết quả cũ được đối chiếu với nguồn trước khi hiển thị.

**Khi sao lưu hoặc nhập lại**, giữ dữ liệu nghiệp vụ của cả phần đang tắt trong phạm vi gói đầy đủ. Chỉ mục và cache được dựng lại khi cần. Việc mang lựa chọn bật/tắt, bố cục hoặc cấu hình cá nhân qua máy khác là một quyết định riêng. Hành vi này có thể được kiểm bằng cấu trúc lưu trữ hiện hành.

## 5. Ma trận trường hợp nghiệm thu

| Ca | Điều kiện và thao tác | Kết quả cần đạt |
| --- | --- | --- |
| **CH-01 · Tối giản** | Tắt cả sáu mô-đun tùy chọn, tạo và sửa nháp rời, đóng rồi mở app | Lưu được, Viết tiếp mở đúng bản, nhập–xuất và sao lưu dự án chạy. Tìm–thay trong Doc vẫn dùng được. |
| **CH-02 · Hai bản ở mức cơ bản** | Soạn thảo Cơ bản + Đối chiếu Cơ bản. Mở nguồn và bản dịch, chuyển quyền sửa | Hai khung giữ vị trí đọc riêng. Mỗi không gian có tối đa một quyền sửa. |
| **CH-03 · Hạ Soạn thảo khi đang nhập** | Khung thứ ba đang sửa và bộ gõ còn tổ hợp. Hạ từ Nâng cao xuống Cơ bản | Hoàn tất nhập liệu theo luồng editor và lưu trước khi đóng hoặc chuyển quyền. Nếu lưu lỗi, giữ khung và nội dung để thử lại. |
| **CH-04 · Wiki Nâng cao, Timeline Tắt** | Mở hồ sơ có bản chất và vỏ bọc, tra người đang giữ vật phẩm tại mốc thế giới | Hồ sơ và bản chất vẫn mở được. Phép tra theo thế giới báo cần nguồn mốc. |
| **CH-05 · Timeline Nâng cao, Wiki Tắt** | Tạo cảnh và một sự kiện, mở lại cảnh từng liên kết Wiki | Tạo và tra được cảnh, sự kiện, mốc. Tham chiếu cũ giữ nguyên. Quét và gợi ý Wiki dừng. |
| **CH-06 · Timeline bắt kịp neo** | Tắt Timeline, sửa vùng của cảnh kéo qua hai chương, bật lại | Cảnh giữ ID. Neo đối chiếu với bản hiện hành. Vị trí mơ hồ vào **Cần gắn lại** và giữ căn cứ cũ. |
| **CH-07 · Bắt kịp chỉ mục** | Tắt Tìm kiếm, sửa hoặc chuyển Doc sang truyện khác, bật lại | Lượt cập nhật dùng mốc và phạm vi mới. Kết quả mở đúng đích. App thể hiện phần chỉ mục đang cập nhật nếu chưa hoàn tất. |
| **CH-08 · Rà dịch sau khi bật lại** | Tắt rà dịch, sửa bản nguồn trong cùng phiên bản có tên, bật lại | Lượt rà trước vẫn mở đúng cặp mốc đã ghim. Bản dịch hiện hành hiện **Cần rà** khi phần nguồn đã đổi. |
| **CH-09 · Chia sẻ khi thiếu mốc tiết lộ** | Đối chiếu Nâng cao, cảnh qua hai chương, gói dừng sau chương đầu nhưng nguồn tiết lộ chưa đủ | Gói dùng bản văn đã chọn và ngữ cảnh tác giả duyệt đích danh. Kiểm cả tên, bí danh, đoạn trích, số kết quả và siêu dữ liệu trong phạm vi giới hạn. |
| **CH-10 · Gói cũ sau khi đổi cấu hình** | Xuất gói, đổi bản chính, tắt Wiki hoặc Đối chiếu | Gói cũ và góp ý mở đúng mốc đã gửi. Xuất mới áp dụng cấu hình và giới hạn hiện hành. |
| **CH-11 · Phạm vi Dùng chung** | Truyện A và B dùng cùng hồ sơ. Tắt Wiki ở A | A dừng tác vụ Wiki mới. B tiếp tục dùng hồ sơ gốc. Các liên kết và lịch sử của A vẫn truy được theo quyền. |
| **CH-12 · Tắt Hành trình viết** | Tắt ghi nhận cá nhân trong truyện có bản đã đăng. Tiếp tục viết, đóng phiên, mở lại | Lịch sử cá nhân cũ còn. Phần đo cá nhân dừng trong phạm vi đã tắt. Dữ kiện lần đăng, tiến độ, Viết tiếp và sao lưu còn khả dụng theo luồng lõi. |
| **CH-13 · Nhập dự án có dữ liệu nâng cao** | Sao lưu truyện đang tắt vài mô-đun, nhập gói đầy đủ vào kho trống, bật lại phần tương ứng | Còn đúng ID, liên kết, mốc ghim, lịch sử nghiệp vụ và tài nguyên. Chỉ mục và kết quả dẫn xuất được dựng theo dữ liệu đã nhập. |

**Phần cần xác nhận ở đợt thiết kế cấu hình** gồm danh sách công tắc hiển thị, mặc định theo máy hoặc theo truyện, ưu tiên khi có lựa chọn riêng, và cách mang cấu hình cá nhân sang máy khác. Mốc 27, 30, 49, 72 cùng các tổ hợp là kết quả kiểm kê theo đề xuất hiện tại. Các ca ở trên là tiêu chí nghiệm thu cho bản app.

## Tài liệu đối chiếu

- Hợp đồng chức năng, hành vi từng mô-đun và RS-01–17. [09 · Đặc tả tám mô-đun](https://chatgpt.com/library?file_id=libfile_7c0f0320950481919c71ce5b200a3033&account_id=personal)
- Hai lớp lưu, Viết tiếp, mốc và quy tắc bảo toàn dữ liệu. [10 · Dữ liệu và trạng thái cần lưu](https://chatgpt.com/library?file_id=libfile_82888a48960c81918325020069402e73&account_id=personal)
- Cơ bản, nâng cao, tự quản, chia sẻ và các ca độc lập. [11 · Phân loại dữ liệu và trạng thái](https://chatgpt.com/library?file_id=libfile_f014612270e4819185f3bfeaa5f0ee6c&account_id=personal)
- Phạm vi nền Windows V1. [12 · Công nghệ và lộ trình nền tảng](https://chatgpt.com/library?file_id=libfile_f40dc7c33d9c81919b3b027520193083&account_id=personal)
- Cấu trúc lưu trữ hiện hành. [17 · Thiết kế lưu trữ SQLite và sao lưu](https://chatgpt.com/library?file_id=libfile_aee3c7eaf9a08191b7df891aea09ebcc&account_id=personal)
