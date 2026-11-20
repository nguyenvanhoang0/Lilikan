# Lilikan · 10 · Dữ liệu và trạng thái cần lưu

**Hợp đồng lưu trữ và danh mục dữ liệu · 19/11/2026**

Lilikan cần giữ được **bản tác giả đã viết, bản tác giả đang làm, dữ kiện đã xác nhận và căn cứ để mở lại đúng ngữ cảnh**. Một cảnh có thể thuộc hai chương, một sự kiện có thể được kể hai lần, và một bản dịch có thể vẫn dựa trên bản gốc cũ. Danh mục dưới đây xác định dữ liệu nào cần tồn tại qua lần đóng app, dữ liệu nào đi cùng dự án và dữ liệu nào có thể tính lại.

Mức **Nền** phục vụ luồng Windows đầu tiên theo tài liệu công nghệ. Mức **Theo mô-đun** áp dụng khi luồng tương ứng được phát hành. Mức **Mở rộng** là khả năng đã nêu trong các tài liệu nguồn hoặc đề xuất cần chốt. Một nhóm có thể bắt đầu với ít trường và mở rộng theo đợt. Các mã DLK là mã tra cứu của danh mục này.

## 1. Nơi dữ liệu cần tồn tại

| Nơi lưu theo mục đích | Dữ liệu | Yêu cầu khi mở lại hoặc chuyển máy |
| --- | --- | --- |
| **Kho sáng tác** | Văn bản và các mốc cần giữ, cấu trúc tác phẩm, ý tưởng, Wiki, Timeline, liên kết và căn cứ, bản dịch, tài nguyên, tiến độ tác phẩm và bản ghi chia sẻ | SQLite giữ bản làm việc. Bộ tệp sao lưu giữ bản độc lập có ID, quan hệ, mốc cần mở lại và tài nguyên tương ứng. Khi chuyển một truyện riêng, xử lý mục Dùng chung theo phạm vi đã chọn. |
| **Trạng thái làm việc cục bộ** | Điểm Viết tiếp, trạng thái từng khung, lịch sử mở, cấu hình máy, vị trí duyệt và các việc cục bộ đang dở | Mở lại đủ ngữ cảnh để tiếp tục. Dấu mốc đã ghim vào nội dung hoặc đã xác nhận trong nghiệp vụ đi cùng bản ghi mà chúng phục vụ. |
| **Nhật ký cá nhân cục bộ** | Phiên, ghi chú phiên, bộ đếm hoạt động, mục tiêu, cột mốc cá nhân | Giữ độc lập với gói chuyển truyện mặc định. Theo dõi theo ID tài liệu để còn tra được khi tài liệu chuyển vị trí. |
| **Dữ liệu vận hành cục bộ** | Dấu vết phục hồi, trạng thái thao tác, việc chạy nền cần tiếp tục, phiên bản định dạng và thông tin sao lưu | Khởi động lại xác định được việc đã ghi bền, việc cần chạy lại và việc cần người dùng xử lý. |
| **Chỉ mục và kết quả tính lại được** | FTS5, văn bản chuẩn hóa để tìm, ánh xạ vị trí, cache tra mốc, phân tích tự động, bộ đếm và báo cáo tổng hợp | Dựng lại từ đúng bản ghi nguồn và phiên bản quy tắc. Nhãn do tác giả gán hoặc kết quả họ đã xác nhận thuộc dữ liệu sáng tác. |
| **Chẩn đoán và dữ liệu thử nghiệm** | Mã tác vụ, kết quả, độ trễ, lỗi đã làm sạch, thông tin bản build và kích thước tập dữ liệu | Đo cục bộ trong V1 theo đề xuất của hồ sơ chỉ số. Gói chẩn đoán nếu có dùng danh mục trường cho phép và bước xem trước. |

### 1.1. Hai kiểu lưu trữ đã chốt

| Kiểu lưu | Vai trò | Dữ liệu và vòng đời |
| --- | --- | --- |
| **SQLite · Bản làm việc** | Nguồn của các thao tác đọc, viết, lọc và tìm kiếm trong app | Giữ nội dung và quan hệ của dự án đang làm, lịch sử cần phục hồi và mốc lưu cục bộ. Chạy FTS5 và truy vấn theo ID trên dữ liệu này. Tạo khi bắt đầu dự án mới hoặc dựng từ tệp. Mở lại từ SQLite ở lần làm việc sau. |
| **Tệp dự án · Bản sao lưu tự động có thể mang đi** | Bản độc lập tại nơi người dùng chọn, có thể đọc bằng công cụ thông thường, sao chép hoặc đưa vào hệ thống lưu trữ khác | Giữ nội dung, ID, quan hệ, mốc nội dung, siêu dữ liệu và tài nguyên cần để dựng lại dự án. Cập nhật cuối phiên khi có dữ liệu cần sao lưu, hoặc tạo bù đầu phiên sau. Có thể nhập vào thư viện trống để tạo SQLite mới. |

Hai bên dùng cùng mô hình dữ liệu nghiệp vụ và cùng ID. SQLite giữ bản đang làm việc. Bộ tệp giữ một mốc SQLite đã ghi bền. Khi nhập, Lilikan đọc bộ tệp được chọn và dùng quy tắc §1.2 để tạo hoặc cập nhật kho. Nội dung và quan hệ đi cùng dự án. Chỉ mục và kết quả dẫn xuất dựng lại từ dữ liệu đã nhập.

### 1.2. Hai chiều đọc và tạo dữ liệu

| Chiều | Luồng | Kết quả và xử lý lỗi |
| --- | --- | --- |
| **Tệp → SQLite** | Chọn bộ tệp dự án. Đọc kê khai và phiên bản định dạng, kiểm tra ID, liên kết, mốc và tài nguyên. Hiển thị phạm vi và các mục cần xử lý. Tạo SQLite mới ở vùng tạm, nạp dữ liệu, kiểm tra rồi đưa dự án vào Thư viện. Lập chỉ mục theo tiến độ trên SQLite mới. | Một dự án dùng được sau khi phần nội dung bắt buộc đã được xác nhận. Nếu việc nhập bị ngắt, bộ tệp nguồn còn nguyên và lần nhập có thể thử lại từ vùng tạm hoặc bắt đầu lại. Nhập vào dự án đã có chỉ chạy qua lệnh cập nhật có xem trước. |
| **SQLite → Tệp** | Chụp một mốc nhất quán của dữ liệu đã lưu. Tạo bộ tệp trong thư mục tạm cùng bên đích và kiểm tra ID, tham chiếu, tài nguyên. Chỉ công bố bộ tệp mới sau khi hoàn tất kiểm tra. | Tự động cập nhật bộ tệp sao lưu theo §1.3. Lệnh xuất thủ công có thể tạo một bộ tệp riêng để chuyển hoặc chia sẻ dự án. Khi công việc bị ngắt, bộ tệp đã hoàn tất trước đó vẫn mở và nhập được. |

- **Chỉnh tệp bên ngoài.** Đưa thay đổi vào Lilikan qua luồng nhập/cập nhật có xem trước.
- **Tệp rời.** Khi hỗ trợ nhập Markdown hoặc văn bản UTF-8, Lilikan tạo Doc tương ứng. Tệp rời thiếu thông tin về dự án được xem là nội dung mới và được cấp ID. Vòng chuyển đầy đủ ID, quan hệ và phiên bản dùng bộ tệp dự án.
- **Cập nhật dự án đã có.** Cùng ID và cùng dữ liệu thì dùng bản ghi hiện có. Cùng ID nhưng khác dữ liệu thì hiện mốc và phần khác biệt để tác giả chọn giữ SQLite, nhận bản từ tệp, hoặc nhập dưới dạng bản sao. V1 ưu tiên giải quyết rõ các xung đột rồi mới ghi. Thử lại cùng lượt nhập dùng cùng mã thao tác và ánh xạ ID, kể cả khi người dùng đã chọn tạo bản sao.

### 1.3. Sao lưu tự động theo phiên

Mỗi dự án có một vị trí sao lưu mặc định. Tác giả có thể mở thư mục này từ Thư viện và đổi vị trí khi cần.

Sao lưu do lõi lưu trữ phụ trách. Đóng dự án, thoát app hoặc dùng lệnh kết thúc phiên sau khi lưu là các mốc kết phiên phục vụ sao lưu. Chia khoảng thống kê theo thời gian nghỉ hoặc giới hạn phiên Hành trình viết áp dụng cho phép đo. Tạo bù chạy sau bước mở lại dự án để tác giả có thể viết tiếp ngay.

- **Cuối phiên.** Khi người dùng đóng dự án, thoát Lilikan bình thường hoặc chủ động kết thúc phiên làm việc, hoàn tất việc lưu SQLite rồi lấy mốc đã ghi bền để cập nhật bộ tệp. Tạo bản đầu tiên nếu chưa có bộ tệp hợp lệ. Bỏ qua lượt sao lưu khi bộ tệp đã bao phủ mốc hiện tại.
- **Đầu phiên mới.** Khi mở lại dự án, đối chiếu mốc SQLite đã phục hồi với mốc sao lưu thành công gần nhất. Nếu chưa có bộ tệp hợp lệ hoặc còn dữ liệu chưa được sao lưu, tự tạo bù trong nền sau khi mở dự án để tác giả có thể viết tiếp ngay. Nếu cuối phiên trước đã sao lưu đủ, dùng lại bộ tệp hiện có.
- **Khi lỗi hoặc bị ngắt.** Giữ bộ tệp hoàn chỉnh gần nhất ở vị trí sao lưu. Lưu trạng thái chờ hoặc lỗi để thử lại ở lần mở tiếp theo. Nếu tác giả tiếp tục sửa trong lúc tạo bù, mốc sao lưu thành công là mốc đã chụp khi bắt đầu lượt đó. Thay đổi sau mốc này được ghi nhận cho lượt kế tiếp. Mỗi dự án chạy một lượt sao lưu tại một thời điểm. Nếu đã có lượt đang chạy ở cuối phiên, kiểm tra lại mốc khi lượt đó xong để xử lý phần mới hơn nếu cần.
- **Trạng thái hiển thị.** **Đã lưu trên máy** theo mốc SQLite. **Đã sao lưu đến mốc…** theo bộ tệp đã ghi và kiểm tra thành công. Hiện **Chờ sao lưu**, **Đang sao lưu** hoặc **Sao lưu lỗi** khi phù hợp.

### 1.4. Hợp đồng bộ tệp dự án

Đề xuất dùng **thư mục tệp UTF-8 có định dạng công khai và có phiên bản**, có thể đóng gói ZIP khi người dùng cần một tệp để gửi. Việc xuất–nhập giữ đúng mô hình tài liệu tương ứng với các tính năng Lilikan đã hỗ trợ.

| Thành phần | Nội dung tối thiểu |
| --- | --- |
| **Tệp kê khai** | Phiên bản định dạng, ID dự án, mốc SQLite đã chụp, thời điểm tạo bộ tệp, danh sách tệp và phạm vi được đóng gói. Ghi thông tin kiểm tra toàn vẹn. Tệp chỉnh bên ngoài được kiểm tra lại lúc nhập. |
| **Văn bản và siêu dữ liệu** | Một bản ghi theo Doc và các mốc nội dung còn được hỗ trợ khôi phục. Định dạng cấu trúc JSON UTF-8 giữ văn bản gốc, dấu câu, xuống dòng chủ ý, định dạng và các phần tử có cấu trúc. Có thể kèm Markdown để đọc hoặc trích nội dung nhanh. Bản Markdown đọc nhanh là kết quả sinh từ bản có cấu trúc; Markdown được chọn nhập riêng theo luồng tệp rời. |
| **Cấu trúc, quan hệ và lịch sử nghiệp vụ** | ID, thứ tự, phạm vi, loại và đích quan hệ, neo và căn cứ, mốc chính/đã ghim, bản dịch, lượt rà, tiến độ và bản ghi xuất/đăng trong phạm vi dự án. Dùng tên và đường dẫn tương đối ổn định, dẫn chiếu bằng ID. |
| **Tài nguyên và mục Dùng chung** | Bìa, ảnh và tài nguyên còn được bản hiện hành hoặc mốc có thể mở lại tham chiếu. Bộ tệp sao lưu dự án mang theo các mục Dùng chung mà dự án phụ thuộc theo phạm vi được phép. Xuất cả dự án dùng cùng quy tắc. Với xuất phạm vi hẹp, xem trước các đích ngoài gói và chọn mang theo hoặc ghi tham chiếu thiếu để gắn lại sau. |
| **Phần cục bộ** | Điểm Viết tiếp, Gần đây, lịch sử đọc, bố cục, thiết lập thiết bị, hàng đợi nội bộ, nhật ký Hành trình viết cá nhân và chẩn đoán giữ ở máy đang dùng. FTS5 và cache dựng lại. Có thể thiết kế sao lưu riêng cho dữ liệu cục bộ theo lựa chọn của tác giả. |

### 1.5. Định danh duy nhất và sao chép

Mỗi đối tượng có định danh độc nhất và ổn định. Đề xuất dùng **UUID chuẩn sinh cục bộ** cho dự án, quyển, chương, Doc, phiên bản, mốc, cảnh, sự kiện, hồ sơ, liên kết và tài nguyên có đời sống riêng. Lõi kiểm tra ràng buộc duy nhất và tham chiếu. Tiêu đề, thứ tự chương và đường dẫn phục vụ trình bày và tổ chức.

| Thao tác | Quy tắc ID |
| --- | --- |
| **Tạo mới** | Cấp ID mới cho mỗi đối tượng mới. |
| **Đổi tên, dời, lưu, xuất, nhập, khôi phục** | Giữ ID của cùng đối tượng. Lần lưu mới hoặc phiên bản mới có ID riêng, cùng liên kết về Doc. Xóa rồi tạo đối tượng mới luôn cấp ID mới. |
| **Sao chép để chỉnh độc lập** | Tạo ID mới cho từng đối tượng được nhân bản và giữ dấu nguồn. Khi sao chép nhiều đối tượng, lập ánh xạ ID cũ → mới rồi ghi lại các liên kết nội bộ của bản sao. Liên kết tới mục bên ngoài giữ đúng ID đích khi người dùng chọn tiếp tục tham chiếu. |
| **Tham chiếu mục Dùng chung** | Giữ ID của đích gốc. Liên kết mới có ID riêng nếu được ghi như một đối tượng. |
| **Rẽ nhánh** | Nhánh mới có ID mới và điểm rẽ. Đối tượng được kế thừa có thể giữ định danh logic, với phiên bản và trạng thái theo nhánh riêng. Mục được nhân bản thành đối tượng độc lập nhận ID mới. |

Lệnh **Xếp bản thảo vào truyện hoặc quyển** thay đổi vị trí của cùng Doc. Lệnh **Tham chiếu mục Dùng chung** thêm liên kết tới mục gốc. Lệnh **Tạo bản sao cho truyện** tạo đối tượng chỉnh sửa độc lập. Ba lệnh dùng quy tắc ID tương ứng trong bảng.

## 2. Dữ liệu sáng tác và lịch sử tác phẩm

| Mã và nhóm | Bản ghi, trường và trạng thái cần giữ | Nơi ghi chính · Mức · Căn cứ |
| --- | --- | --- |
| **DLK-01 · Thư viện, truyện, quyển, chương** | ID độc nhất và ổn định theo §1.5, tên, mô tả, thể loại, bìa hoặc tham chiếu bìa, phạm vi sở hữu, vị trí và thứ tự kể theo nhánh. Phân biệt **bản thảo độc lập**, **chương ngoài quyển** và **chương trong quyển**. Giữ trạng thái tác phẩm do tác giả đặt và khả dụng của mục khi duyệt thư viện. Quan hệ phần tiếp, tiền truyện, ngoại truyện và thứ tự đọc là mở rộng. | Lõi dự án · **Nền**, mở rộng theo tác phẩm · M01 §1–3, T02 §2 |
| **DLK-02 · Document và cấu trúc bản văn** | ID Doc, tiêu đề, loại hoặc vai trò, ngôn ngữ chính, liên kết chương nếu có, cấu trúc đoạn và các phần tử đã hỗ trợ. Giữ nguyên Unicode tác giả nhập, ranh giới đoạn, xuống dòng chủ ý, tiêu đề, danh sách, trích dẫn, dấu phân cảnh, định dạng nội tuyến, bảng, liên kết, ảnh và ký hiệu. Wiki, Ý tưởng và ghi chú có thể dùng cơ chế Doc chung cho nội dung và phiên bản. Giữ phần tử chưa hiểu ở chế độ chỉ đọc nếu bản app cũ chưa thể ghi an toàn. | Kho tài liệu · **Nền** · M02 §1, ED-02/03/08/14, NN-01/05/06 |
| **DLK-03 · Phiên bản, lần lưu và mốc ghim** | Tách **phiên bản do tác giả đặt tên**, **mốc lưu kỹ thuật** và **mốc cuối phiên** của từng Doc. Giữ ID, thời điểm, nguồn tạo phiên bản, bản chính do tác giả chọn và mốc làm việc đã lưu. Giữ mốc đã rà, dịch, ghim, tách nhánh, gửi góp ý, xuất hoặc đăng cùng tài nguyên của chúng khi rút gọn lịch sử. Khôi phục một mốc tạo thay đổi mới. Lịch sử sửa và hoàn tác các thao tác có nghĩa giữ theo phạm vi đã hỗ trợ. | Kho tài liệu · **Nền** cho mốc lưu và phục hồi, quản lý nhiều bản theo mô-đun · M01 §3, M02 §3, M07 §2, RS-03/15 |
| **DLK-04 · Bìa, ảnh và tệp đính kèm** | ID tài nguyên, dữ liệu tệp hoặc đích quản lý trong dự án, loại tệp, tham chiếu tương đối, mô tả thay thế và kích thước trình bày nếu áp dụng. Vị trí sử dụng theo Doc/mốc hoặc hồ sơ. Ấn ký tự vẽ có thể thêm hình, tên/cách đọc và biểu diễn thay thế. Dọn tài nguyên dựa trên cả bản hiện hành và các bản còn phục hồi được. | Kho tài liệu/dự án · **Nền** theo loại tệp hỗ trợ · M01 §1, M02 §1, ED-02/12/14, CN §2 |
| **DLK-05 · Ý tưởng và các lần sử dụng** | Nội dung, tiêu đề tùy chọn, phạm vi, tag, dấu nguồn khi sao chép và vòng đời **Mới / Giữ / Để sau / Lưu trữ**. Mỗi đích truyện, Doc, đoạn hoặc cảnh có liên kết riêng với thời điểm, nhánh và trạng thái **Tham khảo / Dự định dùng / Đã dùng**. Giữ nguồn và phần được đưa vào Wiki, dấu vết từng dùng, nơi gieo/thu hoạch khi có. Tính nhãn tổng hợp từ các liên kết theo nhánh. | Ý tưởng; Wiki ghi lượt tiếp nhận · **Theo mô-đun** · M03 §2–7, M04 §2, RS-07/14 |
| **DLK-06 · Kế hoạch, tư liệu và vấn đề mở** | Ghi chú tự do, dàn ý, chỗ giữ chỗ, tư liệu và nguồn dẫn, góp ý nội bộ, việc cần nghiên cứu, nghi vấn nhất quán, quyết định và lý do. Có thể gắn vào Doc, phiên bản, cảnh hoặc hồ sơ. Tiền đề, chủ đề, sắc thái, độc giả dự kiến và phương án sáng tác có thể bắt đầu dưới dạng ghi chú có cấu trúc nhẹ. Với luồng rà chuyên sâu, lưu việc **cần xem / đã sửa / chấp nhận giữ / để sau** và căn cứ quyết định. | Kho Doc và mô-đun sở hữu đích · **Theo mô-đun**, trường chuyên biệt là mở rộng · M02 §2, T01 WF-04–12, T02 §1, §11 |
| **DLK-07 · Hồ sơ Wiki và từ vựng đã duyệt** | ID, tên, bí danh, một hoặc nhiều loại, mô tả, tag, phạm vi sở hữu, nguồn và thuộc tính tùy loại. Hồ sơ có thể là nhân vật, sinh vật, vật phẩm, thuật ngữ, địa điểm, tổ chức, giống loài, luật hoặc hệ thống. Giữ tình trạng **ẩn / lưu trữ / khôi phục**, lịch sử và dấu nguồn khi sao chép. Với vật phẩm, có thể ghi vai trò, số lượng, nhóm và từng món cần theo dõi. | Wiki · **Theo mô-đun** · M04 §1–3, T02 §5–6 |
| **DLK-08 · Quan hệ, căn cứ và neo** | Liên kết có hai đầu theo ID, loại, hướng, phạm vi và nhánh. Khi cần, ghi vai trò hai đầu, điều kiện, hiệu lực, mức xác nhận và nhiều căn cứ. Neo dẫn văn bản lưu Doc, phiên bản/mốc, đoạn hoặc vùng, trích dẫn và văn cảnh cần cho gắn lại. Phân biệt **có mặt ở cảnh/chương**, **được nhắc** và **tham gia sự kiện**. Một liên kết đã xác nhận có thể giữ nhiều căn cứ. Giữ đích và lịch sử nếu mất neo hoặc đích tạm thời không khả dụng. | Wiki ghi quan hệ hồ sơ; Timeline ghi sự hiện diện và tham gia; mỗi mô-đun ghi căn cứ của mình · **Theo mô-đun** · M04 §3–4, M05 §1/4, T02 §9, ED-09, RS-04/06 |
| **DLK-09 · Cảnh, Arc, tuyến và thứ tự kể** | Cảnh có ID, tên, tóm tắt, trạng thái dàn ý hoặc đã gắn văn bản. Mỗi phần cảnh giữ nhánh, Doc, phiên bản và hai đầu neo. Cho một cảnh trải nhiều Doc và cho các cảnh chồng đoạn. Arc có ID, mốc mở/khép tùy chọn và liên kết nhiều–nhiều tới chương/cảnh. Lưu POV theo cảnh/đoạn khi có. Beat, người kể, chức năng cảnh, nhịp và tuyến phụ là thuộc tính mở rộng. Khi neo mất, giữ việc **Cần xử lý**, neo/câu biên cũ và kết quả gắn lại, chia hoặc gộp. | Timeline; lõi dự án ghi thứ tự chương · **Theo mô-đun** · M05 §1–2, T02 §3–4, §10, RS-05 |
| **DLK-10 · Sự kiện và thời gian trong thế giới** | ID sự kiện, mô tả, bên tham gia, vai trò, địa điểm, điều kiện, nguyên nhân và hệ quả đã ghi. Dấu mốc có thể là ngày, khoảng hoặc quan hệ **trước / sau / đồng thời**. Giữ mốc khởi đầu thế giới truyện, lịch sử trước truyện, lần thuật lại và POV. Lưu riêng **mốc đang thử** và **mốc đã chốt**, các neo tác giả xác nhận đi theo, mục cần rà và kết quả chốt/hoàn tác. | Timeline · **Theo mô-đun** cho dòng thế giới, các trường phức tạp theo mở rộng · M05 §2–4, T02 §7, RS-10 |
| **DLK-11 · Trạng thái và quan hệ có hiệu lực** | Chủ thể, thuộc tính, giá trị, mốc đầu/cuối, dòng/nhánh, điều kiện và căn cứ. Có thể nối sự kiện làm đổi giá trị, chỉ rõ trước/sau/trong khoảng. Hỗ trợ nhiều giá trị cùng đúng, đánh dấu khoảng chưa đủ dữ kiện hoặc giá trị loại trừ bị chồng mốc. Ví dụ **sở hữu**, **cầm giữ** và **sử dụng** là ba quan hệ. Ghi được mốc độc lập và mốc gắn theo sự kiện. | Wiki; đọc mốc từ Timeline · **Theo mô-đun** · M04 §3, M06 §3, T02 §5–7, RS-08/09 |
| **DLK-12 · Sự thật, vỏ bọc, nhận thức và tiết lộ** | Mệnh đề, chủ thể, phạm vi chính thống, độ xác thực và căn cứ. Giữ bản chất, vỏ bọc, điều từng nhân vật biết/tin/hiểu sai, nguồn tin và mốc. Mỗi lần tiết lộ giữ phần thông tin cụ thể, ai nhận, cảnh/đoạn và vị trí theo thứ tự kể. Phân biệt **chưa lộ / lộ một phần / đã lộ**, kể cả khi giới hạn dừng giữa cảnh kéo dài qua hai chương. Dữ liệu tiết lộ dùng để lọc cả bí danh, đoạn trích và siêu dữ liệu chia sẻ. | Wiki; lấy vị trí kể từ Timeline và tài liệu · **Mở rộng** · M04 §3, M06 §2–3, T02 §8, RS-13 |
| **DLK-13 · Nguồn gốc, nhánh và các dòng thực tại** | Bản sao dùng chung giữ ID mới và dấu nguồn. Tham chiếu trực tiếp giữ ID đích gốc. Khi có rẽ nhánh, lưu nhánh gốc, điểm rẽ theo đúng mốc, phạm vi canon/giả định, mục được kế thừa, phần cảnh chưa kết thúc và phần được mang sang làm kế hoạch. Khi có du hành, vòng lặp hoặc tầng mộng, giữ dòng, số lượt, tầng, điểm đặt lại, điểm đi/đến, thứ tự trải nghiệm và hệ quả qua tầng. | Lõi dự án và Timeline · Dấu nguồn **theo mô-đun**; rẽ nhánh và thời gian phức tạp **mở rộng** · M01 §2, M03 §3, M05 §2–3, T02 §2/7, RS-14 |
| **DLK-14 · Ngôn ngữ sáng tác, thuật ngữ và đối chiếu** | Mã BCP 47 của Doc và đoạn khi cần, hướng chữ của phần trộn hướng, quy ước biên tập của tác phẩm. Mỗi bản dịch là Doc riêng. Quan hệ dịch lưu Doc, phiên bản và mốc nội dung nguồn thực sự đã dùng. Lượt rà ghim cả hai phía và ánh xạ cảnh/đoạn hỗ trợ tách/gộp. Giữ xác nhận **Đã rà** và căn cứ để tính **Cần rà** hoặc báo **Thiếu bản nguồn**. Tên/thuật ngữ trên cùng hồ sơ Wiki có mã ngôn ngữ, cách viết, cách đọc, nghĩa, ngữ cảnh, tên ưu tiên và trạng thái duyệt. | Ngôn ngữ & đối chiếu; kho Doc và Wiki sở hữu nội dung · Ngôn ngữ Doc **nền**, các quan hệ **theo mô-đun** · M07 §1–5, NN-07–10, ED-10/11 |
| **DLK-15 · Tiến độ tác phẩm và đăng tải** | Tác giả xác nhận **Xong nháp / Đã biên tập / Sẵn sàng đăng** theo chương, nhánh, ngôn ngữ và mốc nội dung. Sẵn sàng đăng có đích đăng. Giữ thời điểm xác nhận/thu hồi. Bản ghi đăng chính thức có chương, nhánh, ngôn ngữ, nơi, ngày, mục đích, liên kết và mốc đã đăng nếu biết. Có thể ghi **Chưa xác định bản đã đăng** và gắn sau. Tính **Đã đăng**, **có bản cập nhật chờ đăng** và **kho chương** từ các bản ghi. Lịch đăng thủ công thuộc phần mở rộng. | Lõi dự án; Hành trình viết đọc và tổng hợp · **Theo mô-đun** · M08 §2–4, T01 WF-11–16, RS-16 |
| **DLK-16 · Gói chia sẻ và góp ý** | Bản ghi xuất hoặc gửi đọc thử ghi mục đích, người nhận hoặc nhóm nhận, ngôn ngữ đích, Doc/phiên bản/mốc, phạm vi đoạn/cảnh, giới hạn tiết lộ, nội dung đã duyệt, ngày, định dạng và đích nếu có. Gói đã xuất mở lại đúng nội dung đã ghim. Góp ý giữ nguồn, bản nhận góp ý, neo, trạng thái xử lý và mốc của bản đã sửa. Xuất tệp, gửi đọc thử và đăng chính thức có loại nghiệp vụ riêng. | Ngôn ngữ & đối chiếu / lõi dự án · Xuất cơ bản **nền**, gói ngữ cảnh và góp ý **theo mô-đun** · M07 §4, M08 §4, T01 WF-13–16, ED-07/11, RS-15 |

## 3. Trạng thái làm việc, thiết lập và nhật ký cá nhân

| Mã và nhóm | Bản ghi, trường và trạng thái cần giữ | Nơi ghi chính · Mức · Căn cứ |
| --- | --- | --- |
| **DLK-17 · Viết tiếp, Gần đây và từng khung** | Điểm Viết tiếp theo Doc và theo không gian, gồm truyện/nhánh, Doc, phiên bản, neo con trỏ và vị trí cuộn; lưu riêng vị trí đọc. Mỗi khung có đích, vai trò, trạng thái hiện/ẩn, khóa sửa, lịch sử mở và vị trí Quay lại. Lưu các sự kiện mở thành công, sửa nội dung đã ghi bền và đổi vị trí tổ chức với ID, thời điểm và khóa chống trùng. Đích Viết tiếp cấp không gian theo lần sửa đã lưu gần nhất, kể cả ở khung phụ. Quyền sửa đang cấp được điều phối giữa các cửa sổ và xác thực lại khi phục hồi. | Vỏ, Soạn thảo và kho hoạt động · **Nền** cho một khung; mở rộng sau · M01 §3, M02 §2–3, RS-01/02/03/17 |
| **DLK-18 · Thiết lập và tiến độ thao tác cục bộ** | Ngôn ngữ giao diện, thiết lập vùng, múi giờ báo cáo, phím tắt, cỡ chữ, giãn dòng, chiều rộng, chế độ tập trung, bố cục/tỷ lệ khung, ký hiệu ghim; cấu hình ẩn và bật/tắt tính năng. Lưu bộ lọc, mốc xem, làn, chế độ tìm, hàng đợi duyệt Ý tưởng và vị trí tiếp tục khi chức năng hỗ trợ. Từ riêng, quy ước dấu câu và quyết định bỏ qua gợi ý được lưu theo phạm vi áp dụng; mục được tác giả xác nhận là quy ước của tác phẩm đi cùng dự án. | Vỏ và từng mô-đun · **Nền** cho cài đặt cơ bản · M02 §1–2, M03 §4/6, M04 §4, M06 §4, NN-02/05/09, ED-10/14 |
| **DLK-19 · Phiên và Hành trình viết** | ID phiên, thời điểm bắt đầu/kết thúc, ngày và múi giờ gốc, lý do kết thúc hoặc cờ ước lượng. Ghi Doc/phiên bản và phạm vi tại lúc làm, loại công việc, khoảng viết tích cực và bộ đếm theo quy tắc có phiên bản. Phân biệt gõ sau khi chốt IME, dán nội bộ/ngoài/không rõ, nhập cũ, thay/xóa, di chuyển và undo/redo. Ghi lượng dán và tình trạng giữ/sửa/bỏ ở mức cần cho chỉ số. Giữ ghi chú phiên, việc thủ công, cột mốc, ghim, mục tiêu và lịch sử kỳ/đổi chỉ tiêu/tạm dừng. | Bộ đếm và Hành trình viết · **Theo mô-đun** · M01 §4, M08 §3–4, TG-02/06–10, RS-11/12 |

## 4. Vận hành, tìm kiếm và dữ liệu đo

| Mã và nhóm | Bản ghi, trường và trạng thái cần giữ | Nơi ghi chính · Mức · Căn cứ |
| --- | --- | --- |
| **DLK-20 · Lưu bền, phục hồi và việc chạy nền** | Mốc hoàn chỉnh gần nhất, phiên bản định dạng, đích ghi chính xác, dấu vết thay đổi đang được bảo vệ để phục hồi, ID thao tác/lần thử và kết quả **đang lưu / đã lưu / lỗi / cần thử lại**. Giữ trạng thái xung đột khi nguồn đổi và còn sửa chưa lưu. Lưu bản làm việc và việc cần lập chỉ mục trong cùng giao dịch SQLite. Việc nền có trạng thái chờ/chạy/lỗi/hoàn tất đủ để tiếp tục sau khi mở lại. Các thao tác liên mô-đun như duyệt Ý tưởng, tách chương và chốt mốc cần dấu vết nhất quán sau lỗi hoặc thử lại. | Lõi lưu trữ và mô-đun sở hữu thao tác · **Nền** · CN §2/4, M02 §2, M04 §2, ED-05/08, DL-03/04/09 |
| **DLK-21 · Nhập, xuất dự án, sao lưu, nâng cấp và đồng bộ** | Hai chiều chuyển theo §1.2. Bộ tệp dự án có phiên bản định dạng, ID, quan hệ, nội dung, mốc và tệp đính kèm đủ dựng lại SQLite. Theo §1.3, giữ riêng nơi sao lưu, mốc sao lưu đã kiểm tra, mốc xuất thủ công gần nhất nếu có và tình trạng dữ liệu còn chờ sao lưu. Thao tác nhập/xuất/sao lưu/phục hồi có ID tác vụ, lần thử, phạm vi, kết quả, số mục yêu cầu/đã làm/bỏ qua và trường hợp lỗi một phần. Ghi riêng kết quả thử phục hồi. Nâng cấp ghi phiên bản nguồn/đích và kết quả chuyển. Khi có đồng bộ, lưu mốc local/đích đã đồng bộ, hàng đợi và trạng thái giải quyết xung đột; Git, cập nhật từ tệp ngoài và đồng bộ nhiều thiết bị áp dụng theo khả năng đã phát hành. | Lõi dự án/lưu trữ · Gói chuyển và sao lưu theo phiên **nền**; các khả năng còn lại theo nghiệm thu · CN §2/4, ED-12, DL-01/02/05–07/10–13 |
| **DLK-22 · Chỉ mục và kết quả dẫn xuất** | Chỉ mục dùng ID, loại, phạm vi, phiên bản nguồn, khóa Unicode/tìm không dấu, neo và ánh xạ về vị trí văn bản nguyên gốc. Lưu trạng thái sẵn sàng, đang cập nhật, lỗi thời hoặc cần dựng lại. Có thể cache tổng hợp chương–Wiki, kết quả tra thời gian, đếm chữ, từ lặp và phân loại tự động theo mốc nội dung, phiên bản bộ đếm/phân tích, đơn vị, mẫu số và độ phủ. Giữ nhãn tác giả đã gán trong dữ liệu sáng tác để có thể tính lại. | Tìm kiếm, bộ đếm và bộ phân tích · Chỉ mục **nền**; phân tích **theo mô-đun** · CN §1–2, M01 §4, M02 §1, M06 §4, NN-02/06, TT-13 |
| **DLK-23 · Chẩn đoán kỹ thuật và đo sản phẩm** | Mã tác vụ/lượt thử, mốc thời lượng, loại đích, kết quả, mã lỗi đã làm sạch, phiên bản app/hệ điều hành, nhóm quy mô dữ liệu và phiên bản phép đo. Khởi động với SD-02, HP-01, DL-03/04/09, HP-10 và ĐO-01; thêm DL-02, TT-01/02/03 khi có luồng tương ứng. Chỉ dùng số đếm/kiểu thao tác và mã tạm cho lượt tìm. Bản thảo, chuỗi phím, nội dung clipboard, truy vấn nguyên văn, tên riêng và đường dẫn không thuộc hợp đồng đo. Nghiên cứu tự nguyện cần thiết kế và lưu dữ liệu riêng. | Nhật ký kỹ thuật cục bộ · **Nền** theo tính năng · T05 §2–5, M08 §4 |
| **DLK-24 · Tiện ích AI** | Khi xây tiện ích, trạng thái nghiệp vụ cần có gồm nhà cung cấp/mô hình đã chọn, quyền theo công cụ và phạm vi truyện/nhánh/tiết lộ, ngữ cảnh được chọn gửi, đề xuất, phiên bản đích, kết quả xem trước, xác nhận và mốc đã áp dụng. Thay đổi đã duyệt đi qua lịch sử lưu và hoàn tác chuẩn. Việc giữ hội thoại, nội dung gửi và thông tin kết nối qua lần mở app là quyết định riêng của đợt tích hợp. | Tiện ích AI và mô-đun sở hữu đích · **Mở rộng** · M02 §4 |

## 5. Những trạng thái cần diễn đạt riêng khi triển khai

| Tình huống | Cách ghi để mở lại và kiểm thử được |
| --- | --- |
| **Mở tài liệu, viết tiếp, mở bản đã gửi** | Với bản chính v3, bản đang viết v5 và bản đã gửi v3.2, giữ ba đích độc lập. Mở tham chiếu để đọc cập nhật lịch sử khung, còn Viết tiếp dùng lần sửa gần nhất đã lưu. |
| **Lưu nội dung, sao lưu và chỉ mục** | Ghi bền bản nội dung và việc cần lập chỉ mục trong SQLite trước khi báo **Đã lưu trên máy**. Chỉ mục có thể vẫn **Đang cập nhật**. Mốc của bộ tệp sao lưu và mốc của lần xuất thủ công được ghi riêng. **Đã đồng bộ** chỉ có ý nghĩa với đích đồng bộ tương ứng. |
| **Phạm vi, sử dụng và khả dụng** | Một ý tưởng Dùng chung có thể Đã dùng ở A, Dự định dùng ở B, và B đang lưu trữ. Lưu trạng thái sử dụng theo liên kết. Tính khả dụng từ tình trạng đích và giữ được căn cứ cũ. |
| **Ẩn, khóa, tắt, lưu trữ** | Ẩn đổi khả năng hiển thị hoặc tìm thấy theo nghiệp vụ. Khóa ngăn sửa ở khung. Tắt dừng hoạt động mới của tính năng. Lưu trữ đổi vòng đời mục. Các mốc và đích đã ghim vẫn theo lịch sử. |
| **Xảy ra, được kể, được biết** | Một trận chiến có một sự kiện, có thể có hai cảnh kể và nhiều mốc tiết lộ. Dời cảnh thay đổi thứ tự kể và có thể thay đổi điều độc giả được biết. Mốc thế giới chỉ đổi khi tác giả chốt ở Timeline. |
| **Chưa rõ, chờ duyệt và giá trị tính được** | Phân biệt **Chưa xác định**, **Cần đối chiếu**, **Cần gắn lại** và **chưa có dữ liệu**. Số 0 là kết quả đã đo. Gợi ý tự động chỉ trở thành dữ kiện xác nhận khi có thao tác duyệt phù hợp. |
| **Độ dài hiện tại và lượng đã viết** | Độ dài dựa trên mốc nội dung đang xem hoặc bản chính theo màn hình. Lượng đã viết lấy từ hoạt động theo quy tắc đếm, có thể gồm chữ về sau đã xóa. Phiên giữ nơi viết tại thời điểm đó, lịch sử theo ID khi đổi vị trí Doc, tổng Thư viện tính mỗi hoạt động một lần. |

## 6. Thứ tự khóa hợp đồng dữ liệu

1. **Nền Windows.** Áp dụng quy tắc ID và phạm vi cho Truyện, Quyển, Chương, Doc, phiên bản, mốc lưu, neo và tài nguyên. Chạy ca tạo nháp độc lập → lưu → ngắt trong lúc ghi → mở Viết tiếp → xếp nháp vào truyện giữ ID → kết thúc phiên để tự sao lưu → nhập bộ tệp sao lưu vào thư viện trống. Đối chiếu ID, nội dung, mốc, quan hệ và tài nguyên rồi kiểm tra việc dựng chỉ mục.
2. **Các mô-đun đầu tiên.** Khi đưa Ý tưởng, Wiki, Timeline kể và Hành trình viết vào sử dụng, bổ sung bản ghi và hành vi của chúng. Kiểm một ý có hai đích; một cảnh kéo qua hai chương; một hồ sơ đổi tên vẫn mở đúng; một phiên làm nhiều khung vẫn tính một phiên. Ghi nhận đúng phiên bản quy tắc đếm từ khi mở bộ đếm.
3. **Đối chiếu và trao đổi.** Khóa đích mở, mốc ghim, quan hệ nguồn–dịch và phân biệt lần rà, lần xuất, lần đăng. Kiểm một bản dịch dựa trên nguồn cũ, một chương nhiều đích đăng và gói xuất chỉ chứa phần đã duyệt. Với ca **60 Xong nháp / 48 Đã biên tập / 32 Đã đăng / 16 trong kho**, tổng hợp theo đúng nhánh, ngôn ngữ và nơi đăng.
4. **Dữ kiện theo thời gian và mở rộng.** Sau khi có cảnh–sự kiện, thêm khoảng hiệu lực, trạng thái Wiki theo mốc, nhận thức/tiết lộ, rồi tới nhánh, lượt lặp, tầng và các công cụ AI tương ứng. Kiểm cùng một vật phẩm đổi người giữ, một sự kiện kể hai lần và phiên bản đã gửi vẫn mở đúng sau khi thay đổi bản chính.

### Đề xuất triển khai các mục còn lại

| Mục | Quy tắc đề xuất |
| --- | --- |
| **Ghi bền và phục hồi** | Báo lưu sau khi giao dịch SQLite hoàn tất theo hợp đồng độ bền đã thử trên Windows. Khi ngắt, mở bản hoàn chỉnh gần nhất. Khi đóng thông thường hoặc chuyển quyền sửa, hoàn tất lưu trước. Nếu lưu lỗi, giữ phần đang sửa trong phiên và cho thử lại. Phục hồi toàn dự án dùng bộ tệp sao lưu đã hoàn tất hoặc bộ tệp đã xuất phù hợp. |
| **Xóa, khôi phục và giữ lịch sử** | Dùng xóa mềm cho đối tượng cần khả năng khôi phục hoặc còn được tham chiếu. Giữ ID và tình trạng đích để mốc cũ còn truy được. Tác giả có thể dọn theo lệnh có xem trước. Bộ dọn tính cả tham chiếu từ phiên bản, gói, nguồn và mốc còn phải mở lại trước khi xóa tài nguyên. |
| **Phiên và ngày báo cáo** | Giữ riêng phiên chạy app, phiên sử dụng và các quãng viết. Các ngưỡng 4 giờ, 60 giây và 5 giây trong đặc tả phục vụ thử phiên và cách đếm viết; ngưỡng 15 phút thử cho phiên sử dụng. Đếm số phiên theo ngày bắt đầu. Khi báo thời lượng theo ngày, có thể chia quãng qua nửa đêm. Giữ ngày, múi giờ và phiên bản quy tắc để đọc lại lịch sử. |
| **Dữ liệu cục bộ** | Giữ lịch sử tác phẩm cần mở lại trong bộ tệp. Giữ trạng thái làm việc, nhật ký cá nhân và chẩn đoán riêng theo mặc định. Có thể bổ sung sao lưu cá nhân với phạm vi do tác giả chọn. |
| **Nâng cấp và mở rộng** | Có phiên bản riêng cho schema SQLite và định dạng bộ tệp. Nạp bản cũ qua bước chuyển đổi và nghiệm thu vòng xuất–nhập. Với định dạng mới chưa hỗ trợ, báo phiên bản cần dùng, cho đọc riêng phần có thể đọc an toàn. Git, đồng bộ nhiều thiết bị và chính sách lưu/gửi dữ liệu AI theo đợt tương ứng. |

### Ca nghiệm thu lưu trữ và định danh

Các ca dưới đây kiểm riêng hai đích phục hồi. Mở lại SQLite trên máy lấy mốc ghi bền và điểm Viết tiếp cục bộ còn hợp lệ. Nhập bộ tệp vào thư viện trống dựng lại đúng mốc được sao lưu và lịch sử nghiệp vụ. Lệnh mở thông thường chọn bản chính hoặc đích dự phòng theo 09 nếu máy mới chưa có trạng thái Viết tiếp.

| Ca | Kết quả cần đạt |
| --- | --- |
| **Kết thúc phiên có thay đổi** | Sửa và lưu dự án rồi đóng. Lilikan tự tạo hoặc cập nhật bộ tệp đến mốc đã ghi bền. Mở lại và đóng khi mốc đã được sao lưu chỉ dùng lại bộ tệp hiện có. |
| **Phiên trước bị ngắt khi sao lưu** | Sau khi khởi động lại, mở được mốc đã ghi bền trong SQLite. Bộ tệp hoàn chỉnh trước đó vẫn nhập được. Lilikan tạo bù trong nền đầu phiên mới và chỉ cập nhật mốc sao lưu khi lượt đó hoàn tất. |
| **Viết tiếp trong lúc đang tạo bù** | Lượt sao lưu giữ đúng mốc đã chụp. Phần mới viết và đã lưu sau mốc đó vẫn được nhận diện là chờ sao lưu cho lượt kế tiếp. |
| **SQLite → bộ tệp sao lưu → SQLite trống** | Dựng lại đúng nội dung, định dạng hỗ trợ, ID, quan hệ, phiên bản, mốc ghim và tài nguyên. FTS5 được tạo lại. Tìm kiếm mở đúng đoạn sau khi chỉ mục sẵn sàng. |
| **Bản tệp cũ và bản đang viết mới hơn** | Xuất v1, viết tiếp v2 rồi nhập lại bộ tệp v1 vào dự án đang có. Lilikan hiện khác biệt và giữ v2 cho tới khi tác giả quyết định. |
| **Nhập lặp và sao chép** | Nhập lại bộ tệp đã nhập giữ một bản cho mỗi ID. Chọn sao chép dự án tạo ID mới cho các đối tượng được nhân bản, đổi đúng các đích nội bộ và giữ đúng tham chiếu Dùng chung đã chọn. Thử ngắt và chạy lại thao tác để kiểm tra chống nhân đôi. |
| **Thiếu tài nguyên hoặc đích liên kết** | Hiện tài nguyên bắt buộc bị thiếu trước khi nhận bộ tệp như dự án hoàn chỉnh. Tham chiếu ngoài phạm vi được ghi rõ và giữ đích để gắn lại khi có dữ liệu. |

## Tài liệu đối chiếu

| Ký hiệu | Tài liệu và phạm vi dùng |
| --- | --- |
| **M01–M08, RS** | [09 · Đặc tả tám mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md) · Tám mô-đun, hợp đồng dùng chung và RS-01–17 |
| **CN** | [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) · Công nghệ Windows V1, kiến trúc và tiêu chí kiểm thử |
| **Phân loại** | [11 · Phân loại dữ liệu và trạng thái](Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) · Bên ghi, bên đọc và nơi lưu trạng thái |
| **T01, WF** | [Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md](https://chatgpt.com/library?file_id=libfile_0e7e7e49847c8191a4f44a46be293108&account_id=personal) · Nhu cầu sáng tác, góp ý và phát hành |
| **T02** | [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · Thuộc tính, quan hệ và ba trục của chi tiết; các trường mở rộng dùng theo nhu cầu của từng truyện |
| **ED** | [Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md](https://chatgpt.com/library?file_id=libfile_ce2e40e962748191a5c7e688a27ffe10&account_id=personal) · Văn bản, Unicode, phiên bản, neo và phục hồi |
| **NN** | [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal) · Ngôn ngữ và vùng, toàn vẹn bản văn, đối chiếu và xuất |
| **T05, TG/SD/TT/DL/HP/ĐO** | [Lilikan-05-Chi-so-su-dung-va-hieu-nang.md](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal) · Bộ đo, nhật ký, nơi lưu, chiều phân tích và giới hạn thu thập |
