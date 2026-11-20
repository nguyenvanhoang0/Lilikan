# Lilikan — Đặc tả mô-đun Timeline

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Timeline cơ bản cho tác giả xem truyện **theo thứ tự chương và cảnh**. Khi nối Wiki cơ bản, tác giả biết chương nào có nhân vật hoặc vật phẩm nào. Mức nâng cao bổ sung hai cách xem: **các tuyến góc nhìn song song** và **thời gian trong thế giới truyện**, từ lịch sử trước truyện đến các nhánh, vòng lặp hoặc hành trình xuyên thời gian.

## 1. Mức cơ bản · Tuyến tính theo chương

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

### Cách tổ chức màn hình

| Cấp xem | Nội dung chính |
|---|---|
| **Truyện** | Các quyển và chương theo thứ tự kể, gồm cả chương ngoài quyển. Có thể thu gọn từng quyển |
| **Quyển** | Danh sách chương và các Arc có phần diễn ra trong quyển |
| **Arc** | Tên chặng, mốc mở/khép nếu có, danh sách chương hoặc cảnh thuộc chặng |
| **Chương** | Thứ tự cảnh, tóm tắt ngắn và các mục Wiki đã gắn |
| **Cảnh** | Tiêu đề/tóm tắt, phạm vi trong bản thảo nếu đã có, lối mở Soạn thảo và mục Wiki liên quan |

Cấu trúc chính là **Truyện → Quyển nếu có → Chương → Cảnh**. Mình đề xuất hiển thị **Arc như một lớp phủ** lên cấu trúc này. Tác giả vẫn có thể bấm vào Arc để xem các chương/cảnh của chặng. Một chương có thể đứng ngoài mọi Arc, và một cảnh có thể góp vào hai Arc. Arc được phép trải qua nhiều quyển. Đổi bộ lọc Arc giữ thứ tự kể của các mục còn hiển thị.

Tác giả có thể lập cảnh dự kiến bằng tên hoặc tóm tắt trước khi có đoạn văn, rồi gắn vào tài liệu khi đã viết. Cảnh dùng định danh ổn định. Đổi chương, quyển hoặc tiêu đề giữ các liên kết còn hợp lệ. Một bản thảo độc lập có thể mở danh sách cảnh của riêng nó. Timeline dùng chung trong Thư viện có thể tồn tại ở phạm vi độc lập và được mở hoặc tham chiếu khi tác giả tổ chức dự án.

### Wiki cơ bản · Chương nào có ai và có gì

- Tác giả gắn nhân vật hoặc vật phẩm trực tiếp ở cấp chương, hoặc gắn ở một cảnh cụ thể. Chương tổng hợp các mục từ cảnh bên trong cùng những mục đã gắn ở cấp chương.
- Hai nhãn đề xuất là **Có mặt** và **Được nhắc**. Cùng một nhân vật có thể có mặt ở cảnh A và chỉ được nhắc ở cảnh B. Tổng hợp chương hiển thị một hồ sơ kèm các cảnh liên quan. Liên kết cấp chương chỉ xác định thông tin ở cấp chương.
- Soạn thảo có thể gợi ý tên và bí danh khớp từ Wiki. Tác giả xác nhận đúng hồ sơ và loại liên kết. Ví dụ, một tên xuất hiện trong lời kể có thể chỉ là lời nhắc đến. Nếu Wiki đang ẩn, Timeline cơ bản vẫn sắp xếp chương và cảnh.

Phần này chỉ hiển thị **sự xuất hiện hoặc được nhắc**. Khi bật kết hợp nâng cao với Wiki, tác giả có thể tra thêm sức khỏe, kỹ năng, quyền sở hữu hoặc các trạng thái khác tại một mốc xác định.

## 2. Mức nâng cao · Các cách xem song song

| Cách xem | Trục sắp xếp | Điều tác giả có thể làm |
|---|---|---|
| **Theo thứ tự kể** | Quyển, chương và cảnh | Kiểm tra người đọc gặp chi tiết lúc nào, tìm hồi tưởng hoặc lần thuật lại |
| **Các làn góc nhìn (POV)** | Chương/cảnh hoặc cùng một trục thời gian thế giới | Đặt các cảnh của nhiều người kể cạnh nhau, theo dõi đổi góc nhìn và các cảnh đồng thời |
| **Theo thời gian thế giới** | Mốc, khoảng và thứ tự tương đối | Ghi lịch sử trước truyện, điểm bắt đầu câu chuyện trong thế giới, sự kiện trong truyện và hệ quả về sau |
| **Theo đối tượng hoặc tuyến** | Dùng chung trục đang xem | Lọc theo nhân vật, vật phẩm, địa điểm, Arc hoặc tuyến truyện, ví dụ theo dõi một vật phẩm qua nhiều người giữ |

Một sự kiện có thể được kể qua nhiều cảnh. Ví dụ, một trận chiến xảy ra một lần trong thế giới, hiện qua góc nhìn A ở chương 3 và góc nhìn B ở chương 15. Hai cảnh có hai vị trí kể và cùng tham chiếu một sự kiện. Khi mở trên trục thế giới, hai cảnh có thể căn theo cùng mốc. Nếu chưa có mốc, giữ cảnh trong nhóm **Chưa định thời gian**. Trong một cảnh có nhiều góc nhìn, có thể hiện cảnh ở nhiều làn và truy về cùng định danh cảnh.

**Mốc bắt đầu câu chuyện trong thế giới** do tác giả đặt và có thể dùng làm mốc 0. Chương đầu vẫn có thể kể một biến cố xảy ra trước hoặc sau mốc đó. Lịch sử có thể ghi bằng ngày, khoảng, niên đại hư cấu hoặc quan hệ **trước**, **sau**, **đồng thời**. Tác giả có thể ghi hai sự kiện cùng xảy ra ở hai nơi, sự kiện kéo dài hoặc bước nhảy thời gian. Khi chỉ biết A xảy ra trước B, giao diện giữ thứ tự tương đối và thể hiện phần khoảng cách chưa biết. Mốc dự kiến và mốc đã xác lập được đánh dấu riêng khi cần.

### Du hành thời gian, nhánh và vòng lặp

| Tình huống | Dữ liệu cần giữ |
|---|---|
| **Nhân vật đi từ năm 220 về năm 160** | Mốc đi, mốc đến và quan hệ du hành. Theo lịch thế giới, năm 160 được xếp trước năm 220. Trong trải nghiệm của nhân vật, mốc đi được theo sau bởi mốc đến |
| **Một ngày lặp lại** | Dòng, lượt lặp, mốc đặt lại và sự kiện thuộc từng lượt. Liên kết các lần lặp tương ứng để so sánh |
| **Một lựa chọn tạo nhánh khác** | Điểm rẽ, nhánh gốc và nhánh mới. Ghi rõ phạm vi chính thống hoặc giả định. Hai nhánh có thể tham chiếu lịch sử chung trước điểm rẽ |
| **Giấc mơ, mô phỏng hoặc thế giới lồng** | Tầng thực tại của sự kiện, quan hệ với cảnh đang kể và các hệ quả đã xác nhận đi qua tầng |

Các khả năng này dùng sau khi dòng thế giới đơn và liên kết cảnh–sự kiện đã ổn. Mô hình giữ chỗ cho định danh dòng, lượt và tầng từ đầu. Tác giả có thể mở từng phần theo nhu cầu của truyện.

## 3. Chỉnh sửa, phụ thuộc và quyền quyết định

- **Đổi thứ tự kể** dùng lệnh của nơi sở hữu cấu trúc chương hoặc cảnh. **Dời mốc thế giới** dùng lệnh riêng của Timeline. Giao diện ghi rõ trục đang chỉnh. Dời một cảnh hồi tưởng sang chương khác có thể đổi mốc tiết lộ cho độc giả. Mốc của sự kiện mà cảnh thuật lại vẫn theo dữ liệu thế giới đã xác lập.
- Với mục ít ràng buộc, cho kéo thả và hoàn tác. Khi có phụ thuộc, hiện vùng ảnh hưởng trước khi lưu, chẳng hạn cảnh liên quan, dữ kiện Wiki neo theo sự kiện, quan hệ trước/sau hoặc mốc tiết lộ. Phân biệt tác động đã biết, khả năng mâu thuẫn và dữ liệu còn thiếu. Cho chọn áp dụng, sửa điều kiện hoặc hủy. Những chỉnh sửa khác như sửa nội dung chương và xác nhận lại dữ kiện Wiki cần thao tác rõ ràng.
- Tác giả có thể ẩn cảnh báo trong lúc viết và mở lại khi rà soát. Khi neo cảnh hoặc sự kiện mất đích, giữ dữ liệu và hiện **Cần gắn lại**. Cảnh báo dựa theo phạm vi thay đổi, có đường mở về mục liên quan.

## 4. Hợp đồng giữa các mô-đun

| Bên sở hữu | Dữ liệu chia sẻ | Cách dùng |
|---|---|---|
| **Thư viện / lõi dự án** | Truyện, quyển, tài liệu và thứ tự chương | Timeline dựng trục kể. Lệnh đổi thứ tự đi qua cùng dịch vụ dự án |
| **Soạn thảo / lõi tài liệu** | ID tài liệu, nội dung, phiên bản và vị trí đoạn được neo | Timeline mở cảnh đúng chỗ. Trạng thái khung phụ và khóa sửa do Soạn thảo điều phối |
| **Timeline** | Cảnh đã đăng ký, Arc và quan hệ thành viên, sự kiện, mốc, POV và quan hệ giữa lần kể với sự kiện | Soạn thảo mở cảnh. Wiki dùng mốc để tra hiệu lực. Thư viện có thể mở Timeline trong truyện hoặc phạm vi dùng chung |
| **Wiki** | Hồ sơ, định danh, bí danh, thuộc tính và quan hệ theo mốc | Timeline gắn ID của mục có mặt/được nhắc vào cảnh, chương hoặc sự kiện. Khi tác giả yêu cầu, mở Wiki tại mốc tương ứng |
| **Ý tưởng** | ID ý tưởng và quan hệ sử dụng đã xác nhận | Timeline tham chiếu ý tưởng dự kiến hoặc hiển thị nơi gieo/thu hoạch. Khi phát triển thành cảnh, giữ liên kết về ý tưởng nguồn |

Quan hệ **có mặt/được nhắc** ghi theo đích chương hoặc cảnh và ID hồ sơ. Kết quả tổng hợp có thể dựng lại. Trạng thái hiệu lực thuộc Wiki, còn diễn biến thuộc Timeline. Dữ liệu về điều được tiết lộ theo từng chương có thể liên kết cảnh với dữ kiện Wiki. Trạng thái xem như mốc đang chọn, làn đang mở và bộ lọc có thể lưu ở máy.

## 5. Thứ tự triển khai và nghiệm thu

| Đợt | Việc làm | Ca đạt |
|---|---|---|
| **1 · Tuyến kể** | Truyện, quyển, chương ngoài quyển, cảnh dự kiến và Arc | Hai Arc chồng lấn và một chương ngoài quyển đều hiển thị đúng thứ tự. Có thể mở cảnh từ Timeline khi đã gắn bản thảo |
| **2 · Wiki cơ bản** | Gắn và tổng hợp nhân vật/vật phẩm theo chương và cảnh | Một nhân vật có mặt ở một cảnh và được nhắc ở cảnh khác. Chương hiện một hồ sơ, truy được cả hai cảnh. Một vật phẩm chỉ gắn ở cấp chương giữ đúng phạm vi |
| **3 · Một dòng thế giới và POV** | Lịch sử trước truyện, mốc bắt đầu, sự kiện tương đối, các làn POV và nối Wiki tại mốc | Một trận chiến được kể hai lần, vẫn là một sự kiện. Dời cảnh kể sau sang chương khác giữ đúng mốc thế giới. Dời mốc thế giới hiện cảnh báo cho các dữ kiện neo theo sự kiện |
| **4 · Thời gian phức tạp** | Nhánh, du hành, lượt lặp và tầng thực tại | Lịch thế giới và thứ tự trải nghiệm cho kết quả riêng trong ca 220 → 160. Hai lượt lặp và hai nhánh giữ đúng phạm vi sự kiện và trạng thái |

Có thể gác lại lịch hư cấu có quy tắc quy đổi phức tạp, tự dựng Timeline từ toàn bộ bản thảo và suy diễn nghịch lý tự động. Đo từ bản thử thời gian mở truyện nhiều chương, đổi bộ lọc/làn, chọn sự kiện và lập danh sách tác động. Bắt đầu với một truyện mẫu nhỏ có chương ngoài quyển, Arc chồng lấn và một sự kiện được kể hai lần. Sau đó đo thêm trên tập có hàng trăm chương.

## Tài liệu đối chiếu

- [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · trọng tâm các nhóm 2–4, 7–9 và ba trục của một chi tiết
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](https://chatgpt.com/library?file_id=libfile_2935b42d4910819181fb751d54882a92&account_id=personal)
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](https://chatgpt.com/library?file_id=libfile_d2911c61e01c81918362c3712c2fe8ac&account_id=personal)
