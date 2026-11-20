# Lilikan · Rà soát 17 vấn đề RS

**18/11/2026**  
Đối chiếu mục 5 của bản rà soát tám mô-đun với các quyết định đã thảo luận sau đó. Trạng thái dưới đây phản ánh thiết kế sản phẩm, việc nghiệm thu triển khai vẫn cần thực hiện.

## 1. Sắp xếp lại 17 vấn đề

**Đã chốt quy tắc chính** nghĩa là có thể đồng bộ hành vi vào đặc tả. **Chốt một phần** nghĩa là còn quyết định có thể làm thay đổi hành vi, dữ liệu hoặc số liệu. Tên mã RS được giữ để truy vết.

### A. Không gian soạn thảo và điểm quay lại

| Mã | Trạng thái | Quy tắc hiện tại | Còn mở |
|---|---|---|---|
| **RS-01 · Khóa ghi** | **Đã chốt quy tắc chính** | Một không gian soạn thảo có tối đa một khung được sửa, kể cả khi mở hai bản khác phiên bản. Tất cả có thể cùng khóa. Chuyển quyền sau khi xử lý và lưu phần đang sửa. | Phạm vi nhiều cửa sổ cùng mở không gian và chi tiết phím tắt, thao tác nhấp. |
| **RS-02 · Khung phụ** | **Đã chốt hành vi** | Hai khung phụ cùng chức năng. Chỉ một khung được gán vai trò linh hoạt tại một thời điểm. Vai trò có thể chuyển và chỉ đổi nơi nhận lần mở nhanh tiếp theo. Lịch sử mở, Quay lại và vị trí đọc thuộc từng khung. | Bố cục mặc định khi vào Đối chiếu và thứ tự triển khai hai rồi ba khung hiện là đề xuất. |
| **RS-03 · Viết tiếp** | **Chốt một phần** | Mặc định mở phiên bản mới nhất. Khi tác giả chọn bản cũ làm bản chính, Viết tiếp mở đúng bản đã chọn. Sửa và lưu từ bản cũ đã được chọn làm chính tạo phiên bản mới, giữ các bản trước. | Cách đánh số bản mới và quy tắc Viết tiếp ở cấp không gian khi bản vừa sửa nằm trong khung phụ. |

### B. Cấu trúc truyện, tham chiếu và trách nhiệm ghi

| Mã | Trạng thái | Quy tắc hiện tại | Còn mở |
|---|---|---|---|
| **RS-04 · Cảnh và sự kiện** | **Đã chốt quy tắc chính** | Sự kiện là điều xảy ra trong thế giới truyện. Cảnh là phần bản thảo thể hiện diễn biến. Tham gia sự kiện, xuất hiện trong cảnh và được nhắc đến là các quan hệ riêng. Một sự kiện có thể được kể qua nhiều cảnh. | Kiểm tra ca một người dự vũ hội nhưng chỉ được nhắc trong cảnh đại sảnh. |
| **RS-05 · Định danh và neo cảnh** | **Chốt một phần** | Neo bằng đoạn đầu và đoạn cuối, tính cả hai đầu. Các vùng có thể chồng nhau. Một cảnh có thể có nhiều phần ở nhiều chương. Tách chương có thể mang theo văn bản và cảnh dàn ý. Khi sửa trong vùng gắn cảnh, giữ cảnh và tạm gỡ tham chiếu. Khi đóng bản thảo, thử tự gắn dựa vào hai câu biên còn nguyên và xác định được vị trí, rồi mới nhắc gán lại. Giữ việc bỏ lỡ trong Backlog cho cảnh từng được gắn. | Đề xuất ID chương ổn định, Doc theo ngôn ngữ và định danh cảnh theo nhánh cần chốt thành hợp đồng. Việc dùng Doc làm đơn vị chung cho Wiki và Ý tưởng còn là đề xuất. Chốt neo khi câu biên trùng hoặc hai vùng giao nhau. Khi tác giả đã chia, gộp hoặc gán lại cảnh, bỏ nhắc việc của neo cũ. |
| **RS-06 · Trách nhiệm ghi** | **Đã chốt vai trò** | Wiki lưu kết quả và trạng thái. Timeline ghi quá trình, lý do và mốc. Soạn thảo mở tham chiếu Wiki khi từ khóa khớp. Tìm kiếm chỉ đọc dữ liệu từ ba nguồn. | Chốt nơi ghi liên kết đã xác nhận, gộp liên kết trùng và xử lý từ khóa khớp nhiều hồ sơ. |
| **RS-07 · Trạng thái sử dụng** | **Đã chốt trạng thái hiển thị** | Ý tưởng có bốn trạng thái đã mô tả gồm chưa sử dụng, đưa vào Wiki chưa dùng, đưa vào Wiki và Wiki đã dùng hoặc tham chiếu, đã dùng trực tiếp. Wiki có đã dùng hoặc chưa dùng và danh sách chương ở mức nâng cao. Lượt mở nhanh dùng để tra cứu. | Chốt cách hiện đồng thời hai đường sử dụng, đưa một phần ý tưởng vào Wiki, gỡ liên kết và phân biệt đã dùng theo lịch sử với đang được tham chiếu. |
| **RS-14 · Dữ liệu dùng chung** | **Đã chốt đường sao chép và rẽ nhánh** | Một mục Wiki, Ý tưởng hoặc Timeline dùng chung có thể làm bản gốc để sao chép vào truyện. Khi rẽ nhánh, các mục đã dùng tách phiên bản theo trạng thái tại điểm rẽ. Bản sao giữ nguồn gốc. | Xác định cách xử lý những nơi còn tham chiếu trực tiếp bản chung, dữ liệu chưa dùng nhưng cần cho nhánh, và liên kết phụ thuộc đi qua điểm rẽ. |

### C. Trạng thái thế giới, Timeline và tiết lộ

| Mã | Trạng thái | Quy tắc hiện tại | Còn mở |
|---|---|---|---|
| **RS-08 · Hiệu lực** | **Chốt một phần** | Tìm thấy một cảnh thì mặc định hiện trạng thái Wiki ở cuối cảnh trong đúng nhánh. Cảnh trải qua nhiều chương dùng cuối phần cuối. Có thể xem cả sự kiện hoặc cảnh trước và sau để đọc mạch kể. | Đầu và cuối khoảng hiệu lực, mốc tương đối, mốc chưa biết và truy vấn đúng thời điểm chuyển. Quy ước gồm đầu, loại cuối là đề xuất. |
| **RS-09 · Giá trị cùng khớp** | **Đã chốt hướng xử lý** | Tác giả tự quản giá trị chồng nhau. Vật phẩm có vai trò và số lượng ghi riêng, gồm độc nhất hoặc số lượng xác định. Quyền sở hữu khác với cầm giữ. Kiểm tra theo từng món đã định danh. | Mục Sở hữu chuyên biệt là phương án đã đề xuất. Cần chốt cách ghi đồng sở hữu, khai báo thuộc tính cho phép nhiều giá trị và thời điểm hiện Cần đối chiếu. |
| **RS-10 · Dời sự kiện** | **Chốt một phần** | Tách dời thứ tự kể khỏi dời sự kiện trong thế giới. Giữ mốc đang thử và mốc đã chốt. Chỉ khi tác giả chốt mới áp dụng thay đổi liên quan một lần. Nếu dời sự kiện làm đổi diễn biến lớn, gợi ý tách nhánh và để tác giả chọn. | Quy tắc chính xác cho neo đi theo, neo độc lập, hoàn tác, đánh giá lại vùng ảnh hưởng và xử lý khi mốc nguồn đổi trong lúc đang thử. |
| **RS-13 · Giới hạn tiết lộ** | **Đã chốt mô hình chính** | Wiki gốc ghi sự thật, mức tiết lộ, phần đã lộ, từng người hiểu sai và nơi đề cập hoặc tiết lộ. Trạng thái tiết lộ và nhận thức được ghi ở cuối cảnh. Giới hạn áp dụng khi tìm, mở mạch kể, mở cả sự kiện và xuất theo mốc. | Chốt cách cắt ngữ cảnh ở giữa cảnh trải nhiều chương, xử lý khi chưa có mốc và lọc theo người xem trước khi tạo tiêu đề, đoạn trích hay số kết quả. |

### D. Số liệu, phiên làm việc và phát hành

| Mã | Trạng thái | Quy tắc hiện tại | Còn mở |
|---|---|---|---|
| **RS-11 · Mặt hiển thị số liệu** | **Đã chốt** | Soạn thảo đo bản đang mở, Thư viện tổng hợp các bản chính theo nhánh, Hành trình viết phản ánh hoạt động theo phiên, ngày hoặc kỳ. Cùng chỉ số, phiên bản và phạm vi thì dùng cùng kết quả phân tích. | Định nghĩa và đơn vị của từng chỉ số sẽ theo hợp đồng thống kê. |
| **RS-12 · Đếm phiên và chữ** | **Chốt một phần** | Phiên thuộc ngày bắt đầu. Một phiên có thể đi qua nhiều bản thảo hoặc nhánh. Đóng app, đồng bộ hoặc lưu mốc sửa lớn là các điểm kết thúc đã nêu. Ngày tổng hợp chữ từ các phiên bắt đầu ngày đó. Phân biệt viết mới, dán nội bộ, dán ngoài hoặc chưa rõ nguồn, và nhập nội dung đã viết. Ghi số lượt, lượng chữ từng lượt và phần dán được giữ, sửa hoặc bỏ. Khi chuyển bản thảo, truyện hoặc quyển tiếp quản dữ liệu và chỉ số, hoạt động toàn Thư viện vẫn chỉ tính một lần. | Ngưỡng phiên tối đa, cách ghi kết thúc do lưu lớn hoặc đồng bộ, quy tắc đếm chữ khi sửa vùng dán, hoàn tác hoặc phân loại lại. |
| **RS-15 · Mốc nội dung đã dùng** | **Đã chốt quy tắc chính** | Ghim đúng mốc nội dung của bản dịch, điểm rẽ, gói xuất, góp ý và lần đăng hoặc xuất bản. Mỗi nơi đăng có lịch sử riêng. Bản cũ giữ bối cảnh góp ý và có thể hiển thị góp ý đã xử lý ở bản mới. | Chốt cách mở lại các mốc và gói từ lịch sử. Xác định cách xử lý khi tác giả chỉ biết nơi đăng mà chưa xác định được đúng bản. |
| **RS-16 · Tiến độ và kho chương** | **Đã chốt** | Đếm theo nhánh, ngôn ngữ và nơi đăng. Một chương chỉ được tính một lần tại nơi đó. Kho chương gồm bản sẵn sàng chưa đăng chính thức. Cập nhật bản cũ có mục riêng. Đọc thử và xuất tệp có lịch sử riêng. | Nghiệm thu ca cùng chương đăng bản Việt, bản Anh còn chờ, có bản cập nhật và có lần gửi góp ý. |

### E. Khả dụng và bảo toàn dữ liệu

| Mã | Trạng thái | Quy tắc hiện tại | Còn mở |
|---|---|---|---|
| **RS-17 · Ẩn, tắt, quyền ghi và mất đích** | **Đã chốt quy tắc chung** | Hiện lại khung khôi phục tài liệu, phiên bản và vị trí đọc. Ẩn khung đang sửa chuyển quyền về khung sửa trước đó khi có thể, còn khung khóa giữ trạng thái khóa. Tài liệu chỉ đọc và khung bị khóa có quyền khác nhau. Hồ sơ Wiki đã dùng chỉ được ẩn, có xem nơi đã dùng và cảnh báo ảnh hưởng. Ẩn thay đổi khả năng hiển thị, tìm thấy; tắt dừng chức năng. Dữ liệu, lịch sử và liên kết đã tạo được giữ. | Chuẩn hóa màn hình quản lý mục ẩn và cách khôi phục các loại đích thực sự bị thiếu. |

## 2. Xung đột mới hoặc điểm giao cần quyết định

| Mức | Các mục giao nhau | Ca gây va chạm | Phương án đề xuất |
|---|---|---|---|
| **Cao** | **RS-01, RS-02, RS-17** | Khung đang sửa là khung linh hoạt. Tác giả bấm mở nhanh Wiki, hoặc ẩn khung khi khung giữ quyền sửa trước đó cũng đang ẩn. | Vai trò linh hoạt, khả năng hiển thị và quyền sửa là ba trạng thái riêng. Mở nhanh vào khung đang sửa chỉ thay nội dung sau khi lưu thành công. Khi ẩn, chỉ chuyển quyền về khung trước nếu khung đó đang hiển thị và tài liệu cho phép ghi. Nếu thiếu khung phù hợp, để tất cả khóa. |
| **Cao** | **RS-02, RS-03, RS-15** | Tác giả sửa bản khác ở khung phụ rồi thoát. Mở lại bằng Quay lại, Viết tiếp hay Bản đã đăng có thể dẫn tới ba đích khác nhau. | Quay lại dùng lịch sử của khung. Viết tiếp của bản thảo dùng bản chính hoặc bản được tác giả chọn làm chính. Bản đã đăng mở đúng mốc đã ghim. Nếu có lệnh Viết tiếp toàn không gian, cần quyết định riêng đích mặc định của lệnh đó. |
| **Cao** | **RS-03, RS-11, RS-15, RS-16** | Quay từ `v4` về `v3`, rồi tạo bản mới. Độ dài truyện, bản hiện đang sửa và bản đang đăng đổi theo ba thời điểm khác nhau. | Duy trì ba tham chiếu riêng: bản đang mở cho Soạn thảo, bản chính theo nhánh cho tổng Thư viện, mốc đã đăng theo từng nơi cho tiến độ. Mốc đã đăng vẫn mở được sau khi đổi tên hoặc đổi bản chính. |
| **Cao** | **RS-05, RS-08, RS-13, RS-14** | Một cảnh bắt đầu ở Chương 20 và kết thúc ở Chương 21. Tác giả rẽ nhánh cuối Chương 20, đồng thời dữ kiện chỉ được tiết lộ ở cuối cảnh. | Nhánh kế thừa phần văn bản của cảnh đến điểm rẽ và đánh dấu cảnh chưa kết thúc tại đó. Chọn trạng thái Wiki đã xác nhận tới mốc này. Nếu chưa đủ căn cứ, hiện mục cần chọn trong xem trước. Ngữ cảnh tìm kiếm giới hạn tới Chương 20 chỉ mở phần được phép xem. |
| **Cao** | **RS-05, RS-10, RS-13** | Phần văn bản bị mất neo, hoặc tác giả đang thử dời sự kiện trong Timeline. Một truy vấn lấy trạng thái cuối cảnh có thể kéo nhầm mốc đang thử hay mốc tiết lộ. | Xác định riêng neo văn bản, mốc sự kiện đã chốt và cuối cảnh theo thứ tự kể. Các kết quả thường dùng dữ liệu đã chốt. Mốc đang thử chỉ xuất hiện trong xem trước. Khi dời phần kể, tính lại phạm vi tiết lộ từ cảnh liên quan. |
| **Cao** | **RS-06, RS-08, RS-09, RS-10** | Dời mốc trao kiếm có thể làm chồng hai giá trị cầm giữ, trong khi mục sở hữu chưa có quyết định mới. | Xem trước tác động theo từng quan hệ. Đổi vị trí các mốc đã được xác nhận đi theo sự kiện. Đưa giá trị chồng nhau và mốc độc lập vào danh sách rà. Quyền sở hữu tiếp tục theo quyết định tác giả đã ghi. |
| **Cao** | **RS-07, RS-14, RS-17** | Ẩn hồ sơ làm mất nó khỏi quét và chế độ xem quan hệ. Bộ đếm có thể hiểu nhầm hồ sơ thành chưa từng dùng, làm sai trạng thái ý tưởng hoặc điều kiện rẽ nhánh. | Giữ bằng chứng sử dụng và liên kết lịch sử. Bộ lọc hiển thị đọc trạng thái ẩn, bộ đếm lịch sử đọc các lần dùng đã ghi. Nếu cần phân biệt, hiện **Đã từng dùng** và **Đang được tham chiếu** trong chi tiết quản lý. |
| **Cao** | **RS-13, RS-15, RS-17** | Một hồ sơ Wiki bị ẩn hoặc đổi mốc tiết lộ sau khi đã lưu gói xuất. Mở lại lịch sử có thể vô tình dựng gói từ dữ liệu hiện tại. | Gói đã ghim mở lại đúng nội dung đã tạo. Kết quả tìm kiếm và gói mới áp dụng phạm vi công bố hiện tại. Màn hình lịch sử cho biết đây là gói cũ và ngày tạo. |
| **Vừa** | **RS-04, RS-05, RS-06, RS-07** | Hai cảnh dùng chung đoạn 34. Dò thấy Hope ở đoạn đó có thể tạo hai lần xuất hiện và làm Wiki thành đã sử dụng dù tác giả chưa xác nhận. | Giữ kết quả khớp ở cấp đoạn. Liên kết với từng cảnh hoặc trạng thái sử dụng chỉ đổi khi có ghi nhận đã xác nhận. Thao tác tách chương cập nhật neo xác định được và giữ lịch sử của cảnh. |
| **Vừa** | **RS-11, RS-12, RS-14, RS-16** | Chuyển bản thảo vào quyển hoặc sao sang nhánh khiến số từ cũ, số lần dán hay số chương đã đăng bị cộng lại. | Tổng hợp hoạt động bằng định danh lần ghi. Chuyển bản thảo bàn giao lịch sử của cùng bản. Sao chép hoặc rẽ nhánh ghi nguồn kế thừa. Một lần đăng chỉ được tính trong phạm vi nhánh, ngôn ngữ và nơi đăng của bản ghi. |

## 3. Việc còn phải xử lý theo thứ tự phụ thuộc

1. **Chốt định danh và phạm vi** — RS-03, RS-05, RS-14, RS-15. Xác định chương, Doc, phiên bản lớn, mốc nội dung, cảnh và nhánh. Chốt nguồn tham chiếu khi chuyển, sao chép hoặc rẽ nhánh. Quyết định riêng việc Wiki và Ý tưởng có dùng cùng hợp đồng Doc hay không.
2. **Chốt ngữ cảnh thời gian và giới hạn tiết lộ** — RS-08, RS-09, RS-10, RS-13. Thử đúng mốc chuyển giao, cảnh qua hai chương, điểm rẽ giữa cảnh và việc dời nhiều lần trước khi chốt. Chốt quy ước khoảng và kiểu neo đi theo sự kiện.
3. **Chốt liên kết và phạm vi khả dụng** — RS-04, RS-06, RS-07, RS-17. Xác định nơi xác nhận quan hệ, kho dữ kiện đã dùng, tác động của ẩn lên từng lối xem và cách quay lại dữ liệu lịch sử.
4. **Khép hợp đồng giao diện và đo lường** — RS-01, RS-02, RS-11, RS-12, RS-16. Kiểm thử đổi quyền sửa khi lưu lỗi, ngưỡng phiên, đồng bộ hoặc mốc sửa lớn, chữ dán và cách tổng hợp tiến độ theo nơi đăng. Bố cục mặc định Đối chiếu có thể được quyết định độc lập với luật khóa.

### Chỗ đặc tả cũ cần đồng bộ trước

- **RS-01 và RS-02** — Sửa quy tắc khóa theo Doc–phiên bản trong bản rà soát và đặc tả Đối chiếu. Cập nhật cách gọi khung phụ trong bản đặc tả bổ sung RS-01 thành hai khung cùng chức năng, một vai trò linh hoạt có thể chuyển.
- **RS-08 và RS-13** — Bổ sung kết quả mặc định tại cuối cảnh, điểm cập nhật trạng thái ở cuối cảnh và trường hợp cảnh qua nhiều chương.
- **RS-10** — Bổ sung mốc đang thử và thao tác Chốt vị trí trước khi cập nhật các đích liên quan.
- **RS-12 và RS-16** — Bổ sung quy tắc ngày bắt đầu phiên, bàn giao lịch sử bản thảo và phạm vi nhánh, ngôn ngữ, nơi đăng.
- **RS-17** — Đồng bộ hành vi ẩn, tắt, thiếu quyền ghi và thiếu đích ở các lối mở chung. Giữ lịch sử khi thay đổi khả dụng.

## Tài liệu đối chiếu

- [Lilikan · Tổng hợp và rà soát 8 mô-đun](https://chatgpt.com/library?file_id=libfile_0fda61d38da4819189235db3d14da1c9&account_id=personal)
- [Lilikan · Bộ đặc tả 8 mô-đun](https://chatgpt.com/library?file_id=libfile_c8fc18b0c00c8191a4f29a9a82ded41c&account_id=personal)
- [Lilikan · Phiên làm việc, phiên bản, nhánh truyện và khóa ghi](https://chatgpt.com/library?file_id=libfile_86e8c5bf1070819181f7c5dfd1410cc0&account_id=personal)
