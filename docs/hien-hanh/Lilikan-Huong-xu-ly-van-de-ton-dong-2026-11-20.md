# Lilikan · Hướng xử lý các vấn đề còn tồn đọng

**Đề xuất thiết kế ngày 20/11/2026**

Lilikan nên đưa vào nền Windows V1 những quyết định khó đổi về sau, gồm định danh, cách tổ chức bản thảo, cấu hình theo phạm vi, hợp đồng mốc nội dung và cơ chế phục hồi. Giao diện và bộ máy kiểm tra đi cùng mô-đun thực sự cần chúng. Cách này cho phép một người viết mở ngay bản thảo dở, đồng thời cho phép một truyện có quyển đang đăng, quyển đang viết và ngoại truyện chỉ mới có dàn ý.

Bản đề xuất xử lý 20 mã trong danh sách tồn đọng. Các lựa chọn dưới đây có thể dùng để cập nhật đặc tả và chuẩn bị triển khai. Biên bản **Tổng hợp quyết định đã chốt** ngày 20/11 là căn cứ ưu tiên. Phạm vi Windows V1 dựa trên các mốc được nêu trong 09, 16 và thiết kế lưu trữ. Các mục kỹ thuật cần đo ghi điều kiện nghiệm thu ở §7. [Quyết định đã chốt](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Danh sách tồn đọng](https://chatgpt.com/library?file_id=libfile_d847f5750ee481918546dd916c944bc2&account_id=personal)

## 1. Đơn vị sáng tác và tổ chức tài liệu

### C01-D · Một Doc có một nơi tổ chức chính trong mỗi nhánh

Dùng phạm vi sở hữu **Thư viện hoặc Truyện** như thiết kế lưu trữ §2.2. Quyển tổ chức nội dung trong Truyện cha và có đầy đủ khả năng công cụ theo cấu hình của nó. Một Quyển có thể có nội dung riêng hoặc dùng chung Wiki, Timeline, Ý tưởng và tài nguyên của Truyện qua các quan hệ đã ghi. Lọc dữ liệu Quyển qua vị trí hoặc chủ thể được gắn. Dùng `context_id` của Truyện để phân biệt các nhánh.

| Nơi tổ chức chính | Quan hệ đề xuất |
|---|---|
| Bản thảo độc lập ở Thư viện | Vị trí trực tiếp của Doc trong ngữ cảnh Thư viện |
| Bản thảo ở Truyện hoặc Quyển | Vị trí trực tiếp của Doc trong ngữ cảnh Truyện. Có `volume_id` nếu thuộc một Quyển |
| Doc là nội dung của Chapter | `chapter_docs` chứa vai trò và thứ tự các Doc cấu thành. `chapter_placements` cho biết Chapter ở Truyện hay Quyển nào trong nhánh |
| Doc xuất hiện trong danh sách khác | Bộ lọc, tag hoặc liên kết. Một Doc có thể xuất hiện ở nhiều nơi và có nhiều tham chiếu, mỗi lần mở đọc cùng ID |

Lõi dự án ghi vị trí trực tiếp của Doc và Chapter. Lõi Doc ghi bản văn. Dùng một quan hệ vị trí trực tiếp, ví dụ `doc_placements` có khóa `(context_id, doc_id)`, phạm vi, Quyển tùy chọn và khóa sắp xếp. Kiểm cùng phạm vi giữa ngữ cảnh, Doc và Quyển bằng khóa ghép ở nơi phù hợp. Lệnh lõi kiểm tính duy nhất của vị trí chính xuyên hai đường tổ chức. Trong cùng nhánh, một Doc cấu thành tối đa một Chapter. Một Chapter có thể chứa nhiều Doc, gồm các bản ngôn ngữ khác nhau. Quan hệ tham khảo, đoạn trích và lịch sử dùng khóa riêng. Nội dung do Wiki hoặc Ý tưởng quản lý xuất hiện tại mô-đun sở hữu. Lệnh tạo một bản thảo từ nội dung đó đi qua thao tác tái sử dụng rõ đích.

- **Xếp vào Truyện hoặc Quyển** từ Thư viện, hoặc chuyển giữa các Quyển của cùng Truyện, cập nhật vị trí và giữ ID Doc, các mốc nội dung và điểm Viết tiếp hợp lệ. Dời qua biên sở hữu là lệnh rõ đích. Lõi cập nhật chủ sở hữu, kiểm lại liên kết theo quyền, ghi lịch sử ngữ cảnh cũ và đánh dấu cả phạm vi đi lẫn đến trong một giao dịch. Đích cụ thể cần xác nhận nếu có quan hệ bị hạn chế sau khi dời. Khi Doc còn vị trí chính phải giữ ở nhánh khác của Truyện nguồn, tác giả chọn sao chép hoặc tham chiếu để dùng ở Truyện đích.
- **Tạo chương từ bản thảo** là lệnh riêng. Lõi tạo Chapter, chuyển Doc vào quan hệ `chapter_docs` và dùng lại ID, phiên bản và lịch sử của Doc. Cho chọn giữ ngoài Quyển hoặc đưa vào Quyển. Lệnh thử lại cùng mã trả về Chapter đã tạo.
- Khi nhập kho cũ, dựng vị trí từ quan hệ hiện có. Vị trí chương đã xác lập được lấy từ `chapter_placements`. Doc rời lấy nơi sở hữu hiện có. Trường hợp có nhiều ứng viên vị trí chính hoặc thiếu đích giữ dữ liệu và hiện mục cần xử lý để tác giả chọn.

**Mốc triển khai.** Vị trí Bản thảo trực tiếp, tạo Chapter rõ đích và dời từng mục thuộc nền. Điều kiện tương thích là mở được cùng Doc trước và sau tổ chức, kể cả khi truyện chưa có chương. [Thiết kế lưu trữ §2–3, §7.4](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal) · [Quyết định C01, C03](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal)

### C02-D · Thao tác tường minh, trích dẫn mở được đúng nguồn

| Lệnh | Mặc định giao diện | Hợp đồng dữ liệu |
|---|---|---|
| **Dời/Cắt** | Tay nắm sắp thứ tự dành cho việc đổi vị trí trong cùng danh sách. Kéo sang phạm vi khác mở lựa chọn. Cắt một mục ở Thư viện áp dụng khi dán vào đích và giao dịch thành công | Giữ ID và lịch sử. Kiểm đích, nguồn đang sửa, quyền đọc liên kết và chênh lệch phạm vi trước khi ghi |
| **Sao chép** | Lệnh chọn đích, hiện nguồn và bản sẽ sao. Có thể đặt làm hành động chính trong hộp thoại **Chỉnh riêng trong truyện** đối với mục Dùng chung | Tạo ID mới và phiên bản đầu độc lập từ revision tác giả chọn. Dấu nguồn lưu ID và mốc. Quan hệ, trạng thái sử dụng và phát hành của bản mới được xác lập theo nghiệp vụ ở đích |
| **Liên kết trích dẫn** | Lệnh rõ tên trong menu hoặc hộp thoại khi thả. Mở tham chiếu ở chế độ đọc | Tham chiếu toàn Doc mặc định mở bản chính hiện hành trong ngữ cảnh đã chọn, có thể ghim một revision. Trích vùng văn bản mặc định ghim revision và neo. Tham chiếu cả cảnh mở bằng ID cảnh. Trích nguyên văn từ cảnh chọn phần có neo. Văn bản trích đọc từ mốc nguồn được bảo vệ |

Tại nơi tổ chức tài liệu, clipboard giữ loại lệnh, ID, ngữ cảnh và mốc khi lệnh cần một revision cụ thể. Các phím cắt/dán trong editor tiếp tục dùng hợp đồng sửa văn bản. Dời vùng văn bản có neo qua nhiều Doc dùng lệnh có xem trước và ghi cùng giao dịch theo C06-D. Khi nguồn sửa hoặc dời, tham chiếu mở theo ID và quyền hiện hành. Trích nguyên văn mở đúng mốc ghim và có đường tới bản hiện hành nếu được phép. Nếu nguồn lưu trữ, mở lịch sử theo quyền. Nếu đích thiếu, bị giới hạn hoặc neo không xác định, hiện trạng thái và lối chọn đích mới. Đầu mút còn được mốc ghim bảo vệ đi qua quy tắc vòng đời đã có. Chuyển một Doc riêng sang nơi khác yêu cầu đánh giá lại quyền đọc ở nơi trích, kể cả đoạn trích và tên hiển thị.

Hoàn tác Dời áp dụng phép dời ngược sau khi kiểm vị trí. Hoàn tác Sao chép xử lý bản mới theo vòng đời, xem trước nếu đã sửa hoặc có liên kết đến nó. Hoàn tác Trích dẫn gỡ liên kết vừa tạo và cập nhật lý do giữ mốc. Dùng cùng dịch vụ từ P01–P04. Nền hỗ trợ dời/sao Doc theo phạm vi đã có. Trích dẫn và trích vùng đi cùng đợt tích hợp liên kết và neo. [09 · Thư viện, Soạn thảo, Ý tưởng](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal) · [Thiết kế lưu trữ §2–3, §5](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### B03 · Danh sách Tư liệu dùng lại Doc và kho tài nguyên

| Nội dung | Lối vào | Bản ghi có thẩm quyền |
|---|---|---|
| Nháp phi chương | P01 **Bản thảo độc lập**, P02/P03 **Bản thảo** | Doc và vị trí trực tiếp |
| Dàn ý | P02/P03 **Bản thảo** có bộ lọc Dàn ý. P07 mở kế hoạch và phần cảnh chưa phân bổ | Doc cho văn bản tự do, Timeline cho cảnh và vị trí dự kiến |
| Bài bách khoa, tài liệu nghiên cứu, ghi chú tác phẩm | P01–P03 **Tư liệu**, dưới dạng danh sách hoặc trang phụ. Mở và sửa ở P04 | Doc có loại hoặc tag. Hồ sơ thực thể, dữ kiện đã duyệt và hiệu lực theo mốc tiếp tục thuộc Wiki |
| Ảnh độc lập và ảnh nhúng | **Tư liệu → Ảnh** để duyệt tài nguyên độc lập. P04 để sửa chỗ nhúng | Kho tài nguyên giữ ID và byte theo hash. Danh mục ảnh độc lập giữ quan hệ tổ chức. Doc giữ vị trí và thuộc tính trình bày của ảnh nhúng |

Dùng bộ lọc và quan hệ hiện có cho danh sách đầu tiên. Bộ sưu tập do tác giả xếp tay khi có được triển khai bằng quan hệ thành viên nhiều–nhiều. Một ảnh hiện ở nhiều danh sách có thể dùng cùng asset. Dời mục trong Tư liệu dùng quyền và quan hệ thực tế của nó. Các kiểm tra tự sự chỉ áp với liên kết tự sự đã khai báo. Gỡ ảnh khỏi một danh sách không gỡ các chỗ nhúng hay mốc lịch sử đang giữ nó. Nền cần mục Bản thảo ở cả Truyện và Quyển. Danh mục Tư liệu đầy đủ đi cùng đợt tổ chức nội dung. [16 · P01–P04 và trang phụ](https://chatgpt.com/library?file_id=libfile_2155573bb5f48191bc43294af1518ae1&account_id=personal) · [Thiết kế lưu trữ §5](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### O01 · Xây dựng thế giới bắt đầu được khi có 0 chương

Chọn **Truyện chưa có Chapter** làm mô hình mặc định cho một dự án thế giới có tên, tiến độ và bộ tư liệu của riêng nó. Lối **Xây dựng thế giới** ở P01 có thể đặt nhãn dự án là *Thế giới*, tạo cùng cấu trúc Story và mở Wiki hoặc Timeline khi mô-đun tương ứng đã có. Khi dữ liệu phục vụ nhiều truyện, dùng **Dùng chung** cấp Thư viện và cho các Truyện tham chiếu cùng hồ sơ/sự kiện theo quyền. Chọn **Quyển chưa có Chapter** khi nội dung thuộc một Truyện cha, ví dụ lịch sử riêng của một vùng hoặc dàn ý một ngoại truyện. Dùng mô hình phạm vi sẵn có cho cả ba trường hợp, với đúng chủ sở hữu và đúng loại gói phục hồi. [Hồ sơ sáng tác §4, §10, §14](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal) · [Quyết định C03, C06](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal)

## 2. Cấu hình theo phạm vi và hồ sơ sáng tác

### C03-T · Quyển được chọn mức công cụ của riêng mình

Đề xuất **Thư viện cấp mặc định cho Truyện mới. Truyện giữ một bộ mặc định đã nhận. Quyển kế thừa cấu hình hiện hành của Truyện theo từng khóa.** Tác giả có thể áp lại mặc định Thư viện cho một Truyện đang có qua bản xem trước. Cơ chế này cho phép đổi cách khởi tạo các dự án tương lai mà mỗi dự án đang viết vẫn mở với các quy tắc nó đã nhận.

| Thiết lập | Thư viện | Truyện | Quyển | Doc, Chapter và phiên |
|---|---|---|---|---|
| Mức mô-đun và công cụ nghiệp vụ | Mặc định tạo Truyện, đồng thời dùng cho công việc cấp Thư viện | Bộ mặc định lúc tạo và lựa chọn của Truyện | Có thể nâng, hạ hoặc tắt và bật lại. Có thể chọn từng tính năng hỗ trợ cấp Quyển | Dùng cấu hình nơi đối tượng được tổ chức, xét theo nhánh và thao tác |
| Chính sách kiểm tra nội dung | Mặc định | Đặt theo mã quy tắc | Ghi đè các quy tắc áp được tại Quyển | Chỉ ghi ngoại lệ theo quy tắc, đối tượng và căn cứ cụ thể, kèm lý do tác giả xác nhận |
| Hiển thị và chế độ tập trung | Tùy chọn trên máy | Theo không gian viết trên máy | Có thể nhớ lựa chọn hiển thị theo ngữ cảnh | Phiên có thể hoãn cảnh báo nội dung dạng nhắc. Xác nhận bắt buộc hoặc đã cấu hình tiếp tục hiện khi thao tác cần quyết định |
| Bố cục, Viết tiếp, ghi hoạt động cá nhân | Cục bộ trên máy | Có thể có lựa chọn cục bộ theo Truyện | Có thể có lựa chọn cục bộ theo Quyển | Lấy từ ngữ cảnh làm việc và cài đặt cá nhân |
| Quyền ghi, toàn vẹn, giới hạn dữ kiện và phát hành | Lõi áp dụng theo dữ liệu, đích và quyền | Lệnh đi qua các điều kiện bắt buộc | Cùng hợp đồng với Truyện | Kiểm tại từng lệnh, phép đọc hoặc gói xuất |

**Cách tính.** Với mỗi khóa nghiệp vụ, lấy mặc định đã nhận của Truyện, áp giá trị riêng của Truyện rồi áp giá trị riêng của Quyển nếu có. Cấp Thư viện đọc mặc định nghiệp vụ hiện hành của chính nó. Giá trị vắng mặt nghĩa là kế thừa. Giữ lựa chọn mà tác giả chủ động cố định, kể cả khi bằng giá trị cấp cha hiện tại. Giao diện hiện nguồn của giá trị hiệu lực và có lệnh **Dùng thiết lập cấp cha** cho từng lựa chọn. Thư viện và Soạn thảo tối thiểu ở mức Cơ bản.

Sau khi có giá trị đã chọn, lõi xét mức bản app hỗ trợ, mức tối thiểu của tính năng, quyền, mốc và nguồn mà lệnh cần. Lựa chọn tính năng có thể ngủ khi hạ mức rồi được dùng lại lúc nâng mức. Quyển có thể bật Timeline dù Truyện để Tắt ở cấp Truyện. Lệnh ở Quyển dùng cấu hình Quyển và dữ liệu hợp lệ qua các liên kết. Quyển tắt Wiki hoặc Timeline vẫn có thể mở căn cứ đã lưu qua một liên kết hợp lệ theo quyền, với nhãn nguồn và mốc. Lệnh chỉnh riêng, gợi ý và phép tra nâng cao ở Quyển đó đòi hỏi năng lực tương ứng tại phạm vi thực thi. Sửa bản gốc Dùng chung đi qua lệnh và quyền của nguồn. Một phép tra Wiki tại mốc thế giới kiểm khả dụng Timeline tại ngữ cảnh tiêu thụ và có mốc đã chốt trước khi trả lời.

**Cảnh liên quan nhiều Quyển.** Lõi lấy danh sách phần cảnh và Quyển thực sự bị chạm, bất kể tác giả mở lệnh từ trang nào. Đánh giá một lần cho mỗi tập bằng chứng khác nhau. Thao tác dùng mức can thiệp mạnh nhất do các quy tắc đủ điều kiện tại những phạm vi đó yêu cầu. Bản xem trước nêu Quyển, quy tắc và căn cứ tương ứng. Ngoại lệ của một phần cảnh chỉ áp tại đối tượng và phạm vi đã xác nhận. Dời Doc tính lại cấu hình nơi đến. Phiếu chấp nhận cũ mở được trong lịch sử và áp lại khi vẫn khớp đối tượng, ngữ cảnh, nghĩa của quy tắc và căn cứ hiện tại.

**Xuất và nhập.** Gói một Truyện mang bộ mặc định đã nhận, lựa chọn của Truyện và các Quyển trong gói, ngoại lệ và phiên bản hợp đồng. Gói chọn riêng một Quyển ghi các giá trị cấp cha đang được dùng cùng lựa chọn riêng. Khi nhập vào Truyện có cấu hình khác, xem trước chênh lệch. Tác giả có thể áp giá trị tương đương ở Quyển hoặc chọn theo Truyện đích. Cấu hình gói của một Quyển đi cùng quan hệ với Truyện, kể cả khi Truyện đích được chọn trong lúc nhập. Việc cài đặt lại trên máy mới dùng tùy chọn hiển thị của máy đó. [Quyết định M01, C03, C10](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Thiết kế lưu trữ §4, §7](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### B01 · Một danh mục khả năng và quy tắc dùng chung

Đặt nguồn định nghĩa mã trong ứng dụng. Mỗi tính năng khai báo mô-đun, cấp áp dụng, mức tối thiểu, nguồn bắt buộc và lệnh cung cấp. Mỗi quy tắc khai báo mã ổn định, phiên bản, nguồn, đối tượng áp dụng và cách xác định bằng chứng. Trang cài đặt, dịch vụ thực hiện lệnh, hàng đợi và bộ xuất đọc cùng hợp đồng. Duy trì tách biệt giữa dữ liệu nghiệp vụ được tác giả xác nhận, tùy chọn máy, bản ghi vận hành và kết quả có thể dựng lại.

Tận dụng các khái niệm `module_preferences` và `feature_overrides` cho lựa chọn nghiệp vụ theo ngữ cảnh. Tùy chọn hiển thị dùng phần lưu cục bộ. Policy ghi theo mã quy tắc, kết quả chỉ giữ khi cần đọc lại hoặc điều phối công việc. Phiếu xác nhận ngoại lệ giữ đủ căn cứ nghiệp vụ. Hồ sơ sáng tác cung cấp các giá trị ban đầu, ghi phiên bản mẫu đã áp. Chốt hợp đồng và cách đọc gói trước. Tạo bảng vật lý, chỉ mục và migration khi mô-đun đầu tiên cần dùng bản ghi tương ứng. [Hồ sơ sáng tác §8.2](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal) · [Thiết kế lưu trữ §3–4, §6.3](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### C04 · Ba mẫu khởi đầu, áp dụng theo lựa chọn của tác giả

| Mẫu thử đầu tiên | Lối vào khi tạo mới | Bật ở mức Cơ bản khi mô-đun đã giao | Kiểm tra nội dung |
|---|---|---|---|
| **Viết tự do** | Tạo nháp hoặc vào P04 | Ý tưởng, Tìm kiếm. Wiki và Timeline Tắt mặc định | `OFF` mặc định cho kiểm tra liên mô-đun. Tác giả có thể mở rà theo yêu cầu |
| **Lập kế hoạch** | P07, có lối đến Wiki và Dàn ý | Ý tưởng, Wiki, Timeline, Tìm kiếm | `RECORD` cho quy tắc trên các quan hệ đã khai báo |
| **Kết hợp** | P02/P03 có cả Bản thảo và Dàn ý. Ưu tiên Viết tiếp khi có đích | Ý tưởng, Wiki, Timeline, Tìm kiếm | `RECORD` mặc định. `WARN` với tác động có căn cứ trong lệnh dời/chia/gộp khi quy tắc đã có |

Thư viện và Soạn thảo luôn mở. Ngôn ngữ & đối chiếu và theo dõi Hành trình viết có lựa chọn riêng. Khi tạo Quyển, mặc định **Dùng thiết lập Truyện**. Áp mẫu khác ở Quyển chỉ đổi các lựa chọn được duyệt trong Quyển đó. Có thể kết hợp các nhu cầu như xây dựng thế giới, đa POV, đăng kỳ và dịch bằng cách bật công cụ hỗ trợ tương ứng. Cho bỏ qua chọn mẫu khi tạo. Nếu mô-đun chưa có trong bản app, lối bắt đầu đưa người dùng tới chức năng đang khả dụng.

Khi chuyển mẫu, bản xem trước cho thấy chênh lệch và giữ các khóa tác giả đã chỉnh tay theo mặc định. Tác giả có thể chọn đặt lại từng khóa. Lõi ghi cấu hình mới thành một thao tác có hoàn tác và giữ căn cứ mẫu đã dùng. Lần cập nhật mẫu về sau không tự áp lại lên dự án hiện hữu. Viết tiếp tiếp tục mở đích đang làm. Giai đoạn tác phẩm chỉ dùng để mô tả hoặc gợi ý lối vào. [Hồ sơ sáng tác §2–4, §7](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal)

## 3. Kiểm tra nội dung và điều hướng cấu hình

### C05 · Kiểm theo quan hệ có căn cứ và vùng bị ảnh hưởng

| Policy | Khi tác giả thao tác |
|---|---|
| `OFF` | Dừng thực thi mới của quy tắc tùy chọn. Bản ghi xác nhận và lịch sử đã có tiếp tục truy được theo quyền |
| `RECORD` | Đưa kết quả có căn cứ vào **Cần xử lý**. Tác giả tiếp tục thao tác |
| `WARN` | Hiển thị cảnh báo có thể mở tới nguồn. Cho tiếp tục, hủy hoặc để rà sau |
| `CONFIRM` | Yêu cầu xác nhận trước khi áp dụng thay đổi lớn thuộc quy tắc đã chọn và có bằng chứng đủ chắc. Khi bằng chứng còn mơ hồ, dùng cảnh báo hoặc đưa vào hàng đợi |

Dùng `RECORD` làm mức khởi đầu cho quy tắc tùy chọn được bật. Chọn `WARN` cho quan hệ đã xác nhận có thể ảnh hưởng khi dời, chia hoặc gộp. Chỉ dùng `CONFIRM` tùy chọn khi thao tác chạm tác động trọng yếu đã khai báo, ví dụ đảo một cặp mốc tiết lộ mà tác giả đã đánh dấu cần giữ. Số quan hệ quyết định khối lượng tính và cách tóm tắt, còn loại tác động và độ chắc của nguồn quyết định mức can thiệp. Khi có dữ liệu đủ, chỉ duyệt vùng đổi, liên kết đi vào và đi ra, cùng các điều kiện thực sự phụ thuộc. Kiểm tra ghi bền, quyền, toàn vẹn và thay đổi bản công bố thực tế đi qua lớp bảo vệ bắt buộc của lõi. [Quyết định M04](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Hồ sơ sáng tác §5–6, §9](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal)

**Độ phủ và kết quả.** Mỗi quy tắc có tập ứng viên, tiêu chí áp dụng và nguồn bắt buộc. Giao diện báo rõ ba lớp thông tin.

| Lớp | Các trạng thái có ý nghĩa |
|---|---|
| Khả dụng | Tắt, không áp dụng, thiếu nguồn, đủ nguồn |
| Độ phủ dữ liệu đủ nguồn | Chưa rà, đang rà, đã rà theo đúng mốc, cần rà lại. Tác vụ có trạng thái tạm dừng hoặc lỗi riêng |
| Kết luận trên phần đã rà | Phù hợp trong phạm vi, cần xem xét, mâu thuẫn có căn cứ, ngoại lệ tác giả đã chấp nhận |

Công bố mẫu số theo phạm vi và quy tắc. Ví dụ, 60 cảnh thuộc phạm vi của quy tắc, 45 đủ nguồn, 30 đã rà đúng phiên bản, 15 đủ nguồn đang chờ và 15 thiếu nguồn. Với phạm vi rỗng, hiển thị tình trạng rỗng. Mỗi kết quả làm việc ghi mã quy tắc, phiên bản, ngữ cảnh, mốc nguồn và dấu các phụ thuộc thực dùng. Bản ghi cảnh báo có đường đến đoạn, cảnh hoặc quan hệ làm căn cứ. Khi phần nguồn liên quan hoặc phiên bản quy tắc đổi, kết quả chuyển sang **Cần rà lại**. Phiếu chấp nhận ghi lý do và dấu căn cứ. Một thay đổi ở khu vực khác vẫn cho phép dùng kết quả có căn cứ còn khớp. Thay đổi riêng cách hiện cảnh báo áp lên kết quả đang có.

Cùng một hàng đợi vận hành có thể điều phối việc rà và bắt kịp theo mã bộ tiêu thụ, ngữ cảnh và dấu nguồn. Tác vụ có thể dừng ở biên lô, chạy lại và gộp các thay đổi liên tiếp của cùng đích. Khi ghi kết quả, kiểm dấu nguồn và cấu hình còn liên quan. Quy tắc có phạm vi liên Quyển dùng cách xét phạm vi ở C03-T. Nền chỉ cần định nghĩa các khóa, chủ sở hữu, đường kiểm bắt buộc và dấu nguồn. Từng bộ kiểm tra được giao cùng mô-đun có dữ liệu và bộ thử của nó. [Thiết kế lưu trữ §6.2–6.4](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### B02 · Điểm vào ở Truyện và Quyển, dùng cùng một lệnh

Đặt **Công cụ và kiểm tra** trong P02/P03. Mỗi dòng hiện mức đã chọn, nguồn giá trị, lý do khả dụng hoặc thiếu dữ liệu, và đường mở chức năng tương ứng. P10 đặt mặc định cho Thư viện, hiển thị và dữ liệu cục bộ trên máy. Lối vào từ P10 có thể chọn một Truyện/Quyển rồi mở cùng màn cấu hình theo đúng phạm vi.

Đặt **Cần xử lý** làm trang phụ theo Truyện hoặc Quyển. Từ P04/P06/P07, liên kết đi thẳng tới vấn đề và căn cứ, mang theo nhánh, Doc, revision và vị trí khi có. Quay lại khôi phục bộ lọc, vùng viết và vị trí đọc. Màn tổng hợp đọc kết quả từ mô-đun sở hữu, cho thấy mức phủ và lý do chờ. Lệnh sửa neo thuộc Timeline, lệnh xác nhận dữ kiện thuộc Wiki, lệnh đổi cấu trúc thuộc lõi dự án. Khi Tìm kiếm toàn kho tắt, P04 và danh sách Ý tưởng, Wiki, Timeline vẫn có tìm và lọc nội bộ theo phạm vi của chúng. [16 · P02–P10 và trang phụ](https://chatgpt.com/library?file_id=libfile_2155573bb5f48191bc43294af1518ae1&account_id=personal) · [Quyết định C10](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal)

### B04 · Khi bật Nâng cao, rà dần kho cũ theo mặc định

Trước khi áp dụng, hiển thị phạm vi, tính năng mới, loại thao tác sẽ cảnh báo, nguồn còn thiếu và ước lượng phần dữ liệu có thể rà. Sau khi tác giả chọn, ưu tiên ba đường sau.

| Lựa chọn | Cách cấp việc |
|---|---|
| **Rà dần trong nền** · mặc định | Bắt đầu sau khi Studio sẵn sàng, ưu tiên phạm vi đang làm và chạy lô nhỏ. Tạm nhường tài nguyên khi gõ hoặc lưu |
| **Rà phạm vi đã chọn ngay** | Cho chọn Truyện, Quyển hoặc một tập mục. Có thể quan sát tiến độ và tạm dừng trong khi tiếp tục viết |
| **Chỉ rà thay đổi mới** | Các mục cũ chưa chạm vẫn mang dấu chưa rà. Các mục mới hoặc đổi chạy theo policy đã chọn |

Khi hạ mức hoặc tắt giữa lượt, chuyển tác vụ qua biên an toàn, giữ bản ghi và dấu đang có. Lúc bật lại, đối chiếu từng phần dựa trên dấu nguồn còn đúng. Hàng đợi tổng hợp các mục trùng đích và cho biết mục do neo, tiết lộ, dữ kiện Wiki hay nguồn dịch gây ra. Lần bật mới trên kho cũ cần thử khi chưa có nguồn, khi bản nguồn đổi lúc rà và khi đang mở bản thảo nặng. [Hồ sơ sáng tác §6.3, §7.2](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal) · [Thiết kế lưu trữ §4.4, §6.2](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### O02 · Gợi ý tại nơi tác giả đang tổ chức nội dung

Thử một gợi ý gọn tại P02/P03 hoặc **Công cụ và kiểm tra** khi có tín hiệu rõ. Ví dụ, có nhiều Doc chưa phân loại và tác giả đang sắp xếp, có liên kết cảnh đã xác nhận và tác giả đang xem ảnh hưởng, hoặc có lần đăng thủ công và tác giả đang lọc bản sẵn sàng. Dùng số đếm và sự kiện sẵn có trên máy. Tác giả xác nhận mới áp cấu hình. Đề xuất thử tối đa một gợi ý đang hiện cho mỗi phạm vi trong một lượt mở, **Để sau** hoãn 30 ngày thử nghiệm và **Bỏ gợi ý này** giữ lựa chọn cho tới khi tác giả đặt lại. Tránh chen vào lúc gõ hoặc lúc khởi động Viết tiếp. Thử với người viết theo nháp, theo dàn ý và đăng kỳ. Đo khả năng hiểu lời mời, số lần mở công cụ hữu ích, số lần bỏ và mức gián đoạn trước khi chọn ngưỡng. [Hồ sơ sáng tác §7.2, §14](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal)

## 4. Cảnh, dàn ý và di chuyển có lịch sử

### C06-D · Một cảnh, nhiều phần và nhiều vị trí văn bản

- **Đầu cảnh** giữ ID, ngữ cảnh, tóm tắt và vị trí dự kiến khi có. P07 có nhóm **Chưa phân bổ** theo Truyện/Quyển, mở được khi có 0 Doc và 0 Chapter. Dàn ý ngắn có thể lưu tại cảnh. Dàn ý dài dùng Doc và neo nguồn khi chọn một phần.
- **Phần cảnh** dùng `scene_parts` với ID riêng, ID cảnh, thứ tự trong kế hoạch, neo nguồn dàn ý nếu có và neo văn bản đã viết nếu có. Mỗi neo có ngữ cảnh, Doc, phiên bản, revision, ID đoạn và offset Unicode scalar của hai đầu. Với vùng văn bản, dùng vị trí đầu bao gồm và vị trí cuối loại trừ. Khi đọc dữ liệu cũ chọn cả đoạn cuối, chuyển biên cuối tới sau ký tự cuối của đoạn đó. Một cảnh có thể có phần chưa viết, phần đã có văn bản trong nháp và phần đã vào Chapter. Chapter đang chứa phần cảnh được đọc qua liên kết hiện hành của Doc. Nhiều cảnh có thể chồng đoạn. Một Event có thể có các cảnh hoặc lần kể khác nhau và giữ mốc thế giới riêng.
- **Phân bổ và tách** đi qua xem trước đoạn, Chapter/Doc đích và phần dàn ý còn lại. Sau khi phân bổ một vùng, phần chưa phân bổ tiếp tục xuất hiện trên P07. Lệnh tách văn bản có thể chia một phần cảnh thành hai. Mặc định giữ cùng Scene ID và tạo/điều chỉnh phần thích hợp. Tách hẳn thành hai Scene là lệnh tác giả chọn. Gộp hoặc chuyển nội dung dùng ánh xạ nguồn–đích, kiểm đầu đang mở rồi ghi văn bản, cấu trúc và neo trong cùng giao dịch.
- **Neo, lịch sử và tiết lộ.** Lõi thử ánh xạ editor, ID đoạn, rồi hai biên và dấu vùng trong đúng Doc/ngữ cảnh. Neo khớp đáng tin cậy được cập nhật. Neo mơ hồ giữ căn cứ lịch sử và mở **Cần gắn lại**. Mốc tiết lộ ưu tiên đoạn/vùng chính xác, sau đó phần cảnh có vị trí chính xác đã xác nhận. Chỉ dùng cuối cảnh nếu nguồn ở cấp cảnh và xác định được biên. Mốc chưa đủ nguồn dùng trạng thái chưa xác định và luồng chọn ngữ cảnh thủ công cho người nhận. Mốc đó được xét theo thứ tự kể trong nhánh và bản ngôn ngữ phù hợp. Mốc thế giới tiếp tục do Timeline quản lý. Mốc từng dùng khi rà hoặc chia sẻ mở đúng revision ghim.

Với cảnh qua Chương 8–9 và bí mật lộ ở đoạn giữa Chương 8, chế độ đọc đến sau đoạn đó có thể hiển thị phần đã lộ. Rẽ nhánh sau đoạn ấy nhưng trước khi cảnh kết thúc vẫn kế thừa phần đã lộ có căn cứ. Trong kho đang viết, dời Chương 8 có thể thay vị trí độc giả thấy dữ kiện và phát sinh lượt rà. Bản đã gửi cho một người nhận mở theo mốc đã duyệt. [Quyết định M02, M03, C06](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Thiết kế lưu trữ §6.1](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### C07 · Dời nhóm trong một Truyện và một nhánh, hoàn tác một lần

Cho chọn mục liền nhau hoặc rời rạc. Khi chuyển nhóm chương, chọn một đích ngoài quyển hoặc trong một Quyển của cùng Truyện/nhánh. Tính thứ tự từ vị trí kể hiện hành của nhóm và giữ thứ tự tương đối khi chèn vào đích. Xem trước số chương sẽ dời, thứ tự kết quả và nơi các Arc, cảnh hoặc mốc tiết lộ bị ảnh hưởng. Chuyển cả Chapter sang Truyện khác có quan hệ phát hành, quyền và ngữ cảnh riêng, để đợt xử lý theo dự án. Các lệnh dời Doc độc lập giữa Truyện tiếp tục dùng hợp đồng C01-D/C02-D.

Dời nhóm cảnh dự kiến áp dụng cho danh sách kế hoạch trong cùng ngữ cảnh Truyện. Với phần cảnh đã neo, lệnh **Chuyển phần cảnh cùng văn bản** đi qua bản xem trước của C06-D. Một cảnh trải nhiều chương vẫn được nhận diện theo ID và các phần. Với ngoại truyện, hồi tưởng, giấc mơ, đa POV hay chương không gắn Timeline, đánh giá những quan hệ thực có. Tác giả chọn trục kể hay trục thế giới ở hai lệnh khác nhau. Arc và phần cảnh đi theo quan hệ theo ID. Bản ghi phát hành truy theo Chapter và revision. Tư liệu và ảnh đi qua lệnh tổ chức của chúng.

Lõi chuẩn bị thay đổi và vùng ảnh hưởng ngoài giao dịch ghi. Khi áp dụng, kiểm lại các đầu nguồn, đích, quan hệ và cấu hình đã dùng để xem trước. Ghi vị trí, mốc thay đổi, dấu công việc cần bắt kịp và biên nhận trong **một giao dịch SQLite nghiệp vụ**. Lịch sử cấu trúc giữ mã lệnh, nhánh, mục bị chạm, vị trí và ngữ cảnh trước–sau, theo khóa và các mục lân cận cần cho hoàn tác. Chỉ ghim revision văn bản thực sự cần để phục hồi. Hoàn tác và làm lại là các giao dịch trọn nhóm. Khi mục liên quan đã thay đổi từ lần xem trước hoặc lần ghi gốc, dựng lại chênh lệch trước khi tác giả áp dụng. Dùng cùng mã chống lặp khi thử lại một lệnh sau ngắt.

Đặt hợp đồng lịch sử tối thiểu từ lệnh dời một mục ở nền. Giao diện chọn nhóm và lệnh chuyển phần cảnh nhiều Doc đi sau, khi có bảng phụ thuộc và bài thử rollback phù hợp. [Hồ sơ sáng tác §5, §8.3–8.4](https://chatgpt.com/library?file_id=libfile_558d0762fcb0819189a8c9441466634d&account_id=personal) · [Thiết kế lưu trữ §3, §5, §6.1](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

## 5. Tiến độ, phát hành và Hành trình viết

### C08-MR · Ghi nhận đăng thủ công theo đúng bản nội dung

Khi giao tính năng tiến độ, cho **ghi lần đăng thủ công cho một đích mặc định của Truyện**. Tác giả có thể đặt tên đích, chẳng hạn Royal Road. Hợp đồng dữ liệu ngay từ đầu xác định Chapter, nhánh, ngôn ngữ, đích, phiên bản và revision. Khi một chương gồm nhiều Doc trong bản được chọn, giữ danh sách revision theo thứ tự nội dung đã đăng. Dùng `publication_targets` và `publication_records` của lõi dự án, với mốc tác giả xác nhận và URL tùy chọn. Nội dung tương ứng được ghim. Vòng đời triển khai đề xuất là đích thủ công cơ bản, nhiều đích thủ công, rồi edition và tích hợp nền tảng nếu có nhu cầu thực tế.

| Việc tác giả đã làm | Bản ghi và trạng thái |
|---|---|
| Đăng công khai, kể cả đăng để tìm độc giả đọc thử | **Lần đăng**. Khi gắn được mốc chính xác, bản đó có nhãn **Đã đăng** ở đích đã xác nhận |
| Gửi cho nhóm đọc thử hoặc biên tập viên | **Lần chia sẻ**, có loại người nhận theo nghiệp vụ đối chiếu. Giữ nội dung thực sự đã gửi và mốc ghim |
| Xuất tệp | **Lần xuất**. Giữ trạng thái và mốc của tác vụ xuất |
| Đã xác nhận từng đăng nhưng chưa tìm được bản văn | **Có lần đăng đã xác nhận · Chưa gắn bản**. Hiện ở lịch sử Chapter và cho chọn revision về sau. Báo riêng số trường hợp chưa gắn mốc |
| Gỡ, đăng lại hoặc đăng bản sửa khi tính năng quản lý lần đăng được giao | Ghi sự kiện mới trên đúng đích, liên hệ tới lần trước. Tách bản đã đăng trong lịch sử và bản đang công khai. Bản sửa dùng revision đã được chọn ở lần mới |

Mở chi tiết từ Chapter và cho chọn revision đã lưu trước khi xác nhận. Khi v2 đã đăng và v3 đang sửa, Chapter có bản đã đăng, v2 mở đúng mốc đã đăng, v3 có tiến độ riêng. Khi v3 được xác nhận sẵn sàng, hiển thị **Có bản cập nhật chờ đăng**. Đổi tên hoặc số kể dùng đường cấu trúc. Khi cần đối chiếu công khai, ghi tên/số đã dùng ở lần đăng hoặc lần xác nhận đổi bên ngoài. Dành snapshot mục lục cho nhu cầu đối chiếu nhiều mục ở một mốc trên một kênh. Lần công bố được xác định qua Chapter, phiên bản, revision và đích.

Tính **kho chương** từ các Chapter có bản sẵn sàng chưa đăng chính thức ở đích đang xem. Mỗi Chapter tính một lần tại một đích. Lịch sử gỡ có thể trở lại kho qua xác nhận sẵn sàng mới. Với ca 60/48/32, 16 trong kho là 16 Chapter đã được xác nhận sẵn sàng theo dữ kiện thử, kể cả khi số học giữa các mốc tình cờ bằng 16. Xác nhận ghi thủ công chỉ ghi sự việc tác giả báo đã thực hiện. Nếu có kết nối phát hành, lệnh sửa/thay bản công bố phải xác nhận đúng đích và revision theo M04 trước khi thực hiện. [Quyết định C08, M04](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [09 · Hành trình viết và Đối chiếu](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal)

### C09-UX · Tắt ghi hoạt động vẫn xem và sửa tiến độ tác phẩm

| Nơi | Hành vi đề xuất |
|---|---|
| **P02/P03 → Tiến độ** | Danh sách chương và bộ lọc nhánh, ngôn ngữ, đích khi có. Mở Revision, xác nhận hoặc thu hồi Xong nháp, Đã biên tập, Sẵn sàng đăng và ghi lần đăng khi đã có tính năng |
| **P04 → Phiên bản và tiến độ** | Hiện Doc, Chapter và revision đang xem. Mở phiên bản đã lưu rồi gọi cùng lệnh của lõi dự án. Sau khi xong, trở lại đúng bản và vị trí viết |
| **P09 → Hành trình viết** | Đọc tiến độ để tổng hợp. Nếu cần sửa, dẫn về Chapter tương ứng với bộ lọc và revision đang xem. Ẩn điểm vào thường dùng khi theo dõi bị tắt tại phạm vi đang mở. Ở trang tổng hợp, có thể đọc các phạm vi còn bật |
| **P10 → Dữ liệu hoạt động trên máy** | Khi tắt ghi, vẫn cho mở lịch sử ở chế độ đọc, xuất hoặc xóa theo lựa chọn riêng. Hiện rõ phạm vi còn ghi và các khoảng tạm dừng |

Chỉ ghi nhật ký tác giả sau khi có lựa chọn trên máy. Khi tắt ở phạm vi đang làm, khép quãng ở mốc cuối có căn cứ. Dừng ghi mới phiên, quãng gõ, số lượng nhập theo phiên, thói quen và cập nhật mục tiêu dựa trên hoạt động cá nhân ở phạm vi đó. Khi bật lại, ghi từ hành động đủ điều kiện đầu tiên, giữ khoảng trống là chưa đo. Các tác vụ ghi bền, điểm Viết tiếp, Gần đây, sao lưu và số đo kỹ thuật theo thiết lập riêng của chúng. Xem độ dài bản văn hiện nay dùng nội dung bản văn. Hiển thị tiến độ dùng xác nhận đã ghi vào tác phẩm.

Khi có lịch đăng, đặt lịch ở **Tiến độ của tác phẩm**, theo Chapter, đích và ngày dự kiến. Tác giả có thể dùng lịch trong lúc Hành trình viết tắt. Đến ngày dự kiến chỉ làm thay đổi tình trạng của lịch. Lần đăng theo xác nhận thực tế. Cùng một dịch vụ áp dụng kiểm quyền và mốc ở P02/P03/P04. [Quyết định C09](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [16 · P02–P04, P09–P10](https://chatgpt.com/library?file_id=libfile_2155573bb5f48191bc43294af1518ae1&account_id=personal) · [Thiết kế lưu trữ §6.6](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

## 6. Sao lưu toàn Thư viện và chỉ mục

### B05 · Một loại gói phục hồi toàn Thư viện trên bộ đọc/ghi hiện có

Thêm loại gói **Toàn Thư viện** vào hợp đồng manifest theo lô. Gói phục hồi mọi Truyện và Quyển, các nhánh, nháp độc lập, dữ liệu Dùng chung, liên kết chéo hợp lệ, cấu hình nghiệp vụ theo C03-T, mốc phải giữ và tài nguyên trong phạm vi. Dùng một ảnh chụp nhất quán của kho nghiệp vụ. Nhiều quan hệ cùng trỏ một mục Dùng chung giữ một đối tượng, một tập payload theo hash và đủ từng quan hệ. Manifest ghi phiên bản, mốc chụp, độ phủ, lịch sử đi kèm và tài nguyên bắt buộc. Đích thực sự ở ngoài kho được kê khai với lý do và đầu mút được phép mang đi.

| Phạm vi | Quy tắc |
|---|---|
| **Gói Truyện** | Một Truyện và các phụ thuộc được phép mang theo. Mục riêng của Truyện khác có thể xuất hiện dưới dạng đầu mút ngoài gói khi hợp lệ |
| **Gói Toàn Thư viện** | Mọi phần nghiệp vụ khả dụng của một kho tại cùng mốc, gồm hai đầu của quan hệ nội bộ. Thiếu revision hoặc ảnh bắt buộc làm lượt xác thực thất bại |
| **Dữ liệu riêng trên máy** | Viết tiếp, bố cục, nhật ký tác giả và chẩn đoán dùng đường lưu riêng. Tiến độ công việc nền, chỉ mục và cache được dựng lại theo dữ liệu gốc |

Tạo ảnh chụp metadata theo giao dịch đọc nhất quán. Đọc blob và ảnh được ghim theo luồng để giảm thời gian giữ giao dịch đọc. Kiểm hash, khóa, cấu hình và đồ thị. Công bố thế hệ hoàn chỉnh và ghi độ phủ theo ID gói. Khi có ngắt, đối chiếu manifest và biên nhận để xác định thế hệ hợp lệ. Dùng **Phục hồi Toàn Thư viện** từ P01, mặc định dựng kho mới ở vùng tạm, kiểm có thể mở rồi mới đưa vào danh sách chọn kho. Phục hồi giữ định danh. Hợp nhất với kho đang có dùng luồng xem trước xung đột riêng khi được giao.

Thiết kế phạm vi, loại gói và luồng phục hồi ngay trong nền. V1 giao sao lưu cuối phiên hoặc tạo bù với phạm vi Truyện/mục Thư viện theo thiết kế hiện có. Giao lệnh sao lưu toàn Thư viện theo yêu cầu ở P01 và tình trạng ở P10 sau khi đo lượt chụp nhiều Truyện, thử phục hồi chéo phạm vi và kiểm dung lượng đỉnh. [Danh sách B05](https://chatgpt.com/library?file_id=libfile_d847f5750ee481918546dd916c944bc2&account_id=personal) · [Thiết kế lưu trữ §7.1–7.4](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### K01 · Ghi yêu cầu bắt kịp cùng bản làm việc, cập nhật FTS ở kho chỉ mục

**Câu dùng cho 09, dòng P0 · Lưu, phục hồi và nâng cấp**

> Ghi bản làm việc, mốc thay đổi của nguồn và yêu cầu cập nhật dẫn xuất cần thiết trong cùng giao dịch của `workspace.sqlite3`. Báo **Đã lưu trên máy** sau khi giao dịch ghi bền và tài nguyên bắt buộc có thể mở. Tác vụ FTS cập nhật `index.sqlite3` riêng, kiểm thế hệ nguồn trước khi ghi chỉ mục và khi xác nhận hoàn thành.

- Bộ điều phối dùng dấu nguồn của từng đích/ngữ cảnh và việc đang chờ đã gộp. Khi dời hoặc xóa, cập nhật dấu phạm vi bị ảnh hưởng và thông tin đủ để loại kết quả cũ. Khi bật lại tìm kiếm, đối chiếu cả đầu hiện hành và mục chỉ còn ở chỉ mục.
- Tác vụ lập chỉ mục ghi nội dung chỉ mục và dấu thế hệ trong một giao dịch ở kho chỉ mục. Trong kho nghiệp vụ, chỉ xác nhận hoàn tất cho việc còn khớp thế hệ đã xử lý. Khi chết sau commit chỉ mục, chạy lại thấy kết quả của cùng thế hệ và xác nhận được. Một tác vụ cũ chỉ công bố nếu chưa có thế hệ mới hơn cho cùng đích.
- Trước khi hiện số kết quả, đoạn trích hoặc nút mở, kiểm lại quyền, phạm vi được lập chỉ mục và revision với nguồn hiện hành. Nếu chỉ mục chưa bắt kịp phạm vi yêu cầu, hiện tình trạng đang cập nhật. Tìm–thay trong Doc và lọc nội bộ dùng dữ liệu của mô-đun tương ứng.

Hợp đồng này thuộc nền trước khi nối FTS và được nghiệm thu theo ca KT-07, KT-27, KT-28. [09 · Hợp đồng hạ tầng P0](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal) · [Thiết kế lưu trữ §5.2, §6.2](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

## 7. Hợp đồng triển khai và nghiệm thu Windows

### T01 · Chốt bất biến và đường nâng cấp trước, khóa tham số sau thử tải

| Việc | Hướng triển khai |
|---|---|
| DDL nền | Chốt các khóa và ràng buộc của phạm vi/ngữ cảnh, Doc/vị trí, Chapter/vị trí, revision/tip/head, cấu hình nghiệp vụ, tài nguyên theo hash, dấu thay đổi, biên nhận và lịch sử lệnh cấu trúc. Mỗi bảng có bên ghi, cardinality, giá trị chưa biết, điều kiện giữ và cách vào gói |
| Phiên bản và nâng cấp | Theo dõi riêng schema SQLite, schema cây Doc, định dạng gói, codec bản ghi và phiên bản quy tắc. Đọc các phiên bản nguồn đã công bố hỗ trợ. Dựng điểm quay lui gồm SQLite và byte tài nguyên tương ứng trước bước thay đổi định dạng. Ghi phiên bản đích sau khi kiểm khóa, bất biến và khả năng mở mốc bắt buộc |
| Nhập lặp và dở dang | Dựng ở vùng tạm, so ID/hash, kiểm dữ liệu bắt buộc và áp dụng qua giao dịch. Biên nhận đi cùng lệnh đã commit. Gói cùng ID và cùng nội dung dùng lại đối tượng. Cùng revision ID với payload khác là xung đột nhận dạng cần xử lý |
| Giữ lịch sử | Tách tập mốc bị giữ bởi đầu, phiên bản và lý do nghiệp vụ khỏi lịch sử tự động có thể thu gọn. Thử tối đa 12 mốc kỹ thuật mỗi đích trong 24 giờ, một phiên mỗi ngày trong 30 ngày và một phiên mỗi tuần từ ngày 31 đến 180. Thử ngân sách 512 MiB cho các byte chỉ còn được giữ vì lịch sử tự động |
| Cứu phần đệm nếu có | Bản cứu cục bộ giữ ngữ cảnh, Doc, phiên bản, mốc gốc và điều kiện đọc. Giữ ứng viên mới nhất cho cùng đích và mốc gốc nếu nó thay thế đầy đủ phần đã cứu. Đầu đã đổi thì mở so sánh. Bắt đầu thử mốc nhắc dọn sau 7 ngày. Chỉ thu gọn bản đã áp dụng, bản được bỏ chủ động hoặc bản đã có căn cứ thay thế đầy đủ. Đo dung lượng, tỷ lệ phục hồi và mức tồn trước khi chốt thời hạn giữ |
| Gói và chẩn đoán | Thử lô 16 MiB chưa nén hoặc 512 bản ghi, mốc nén theo thiết kế §5.3. Thử chẩn đoán 14 ngày và 32 MiB tính cả WAL. Đo đỉnh trong lúc dọn, nhập, sao lưu và ghi trên Windows. Giữ căn cứ gói và thao tác phục hồi theo vòng đời nghiệp vụ |

Dùng các con số trên làm điểm xuất phát. Xác nhận bền và khả năng phục hồi được kiểm bằng mốc đã thực sự commit. Phần đầu vào chưa commit được đánh giá theo đường cứu đệm nếu đã triển khai. DDL từng mô-đun và bộ đọc gói cũ được triển khai cùng lệnh đầu tiên cần chúng. [Thiết kế lưu trữ §3, §5, §6.4, §7.2–7.4, §10](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### T02 · Chạy bộ nghiệm thu trên bản Windows và dữ liệu có đáp án

| Nhóm | Phép kiểm và dự kiến mốc |
|---|---|
| **Mở và Viết tiếp** | Kho rỗng, kho nhỏ và kho lớn. Đo mở nguội/ấm trên Windows 8/16 GB với cấu hình ổ ghi rõ. Mục tiêu nguồn **≤ 2 giây mở nguội trên máy chuẩn 8 GB** tính tới lúc sửa được đúng Doc. Kiểm vị trí, lần mở dự phòng, trạng thái lỗi và quyền sửa |
| **Tìm văn bản tiếng Việt** | Tập truy vấn có đáp án gồm dấu, không dấu, NFC/NFD, đ/Đ, tên gần nhau và đúng phạm vi. Mục tiêu nguồn **p95 ≤ 200 ms** tới nhóm kết quả đầu dùng được với chỉ mục sẵn sàng, ở tải khoảng 20.000 Doc và 20 triệu từ. Báo riêng lần chỉ mục đang xây, kết quả rỗng có nghĩa, lần hủy hoặc lỗi và độ trễ bắt kịp |
| **Viết dưới tải** | Thử kho 10.000 và 20.000 Doc, chương 20.000 từ, ảnh/bảng, IME tiếng Việt và neo chồng. Đo đang ghi, dựng FTS, rà và sao lưu. Chạy ca quyền sửa qua hai khung/cửa sổ khi cấu hình đó được giao. Chạy cả dữ liệu nâng cao đang tắt |
| **Ngắt và phục hồi** | Cắt trước/sau commit, sau báo đã lưu, khi công bố ảnh, gói, chỉ mục hoặc trong migration. Thử ổ đầy, hash sai, thao tác lặp và nguồn thay đổi giữa xem trước và áp dụng. Bộ thử độc lập giữ mốc đã báo thành công để đối chiếu ID, revision, cấu trúc và byte |
| **Độ phủ và chi phí ghi nhận** | Dùng bộ chỉ số nền **HP-01, SD-02, DL-03, DL-04, DL-09, HP-10, ĐO-01**. Khi có luồng, thêm **DL-02, TT-01, TT-02**, kiểm **TT-12**, **TT-13**, **DL-05** và **DL-13** theo điều kiện tương ứng. So nhật ký/đo kỹ thuật bật và tắt về CPU, I/O, byte, độ trễ và dữ liệu mất/trùng |

Báo phiên bản app, cấu hình máy, kích cỡ, trạng thái chỉ mục, số lần hợp lệ và tỷ lệ lỗi hoặc hủy. Theo hợp đồng hiện có, lấy ít nhất 100 mẫu hợp lệ mỗi nhóm để báo p95. Thử vòng nhập–xuất–phục hồi ở kho trống và ở kho có đích trùng. Các lỗi tái hiện làm mất dữ liệu đã xác nhận, hỏng gói hoặc mất đường nâng cấp đã cam kết là điều kiện chặn phát hành. Các số trên là mục tiêu và thông số thử. Việc đạt ngưỡng cần kết quả từ bản build Windows. [Thiết kế lưu trữ §8.2–8.3, §9–10](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

## 8. Phạm vi giao và các điểm cần đồng bộ

### O03 · Đưa phần khó thay đổi vào nền Windows V1

| Mốc | Việc cần làm | Điều kiện chuyển bước |
|---|---|---|
| **Trước khi khóa ERD và DDL nền** | C01-D và O01 khóa chủ sở hữu, vị trí trực tiếp và trường hợp 0 Chapter. C03-T, B01 và phần nền C05 khóa cấu hình và cách mang theo gói. C07 khóa hợp đồng lịch sử thao tác đơn. C06-D khóa định danh cảnh/phần/neo và quan hệ với Doc. C08-MR khóa định danh mốc đăng. B05 khóa phạm vi gói. K01 và T01 khóa giao dịch và đường nâng cấp | Hợp đồng đọc, ghi, diễn giải ID và khôi phục thống nhất. DDL vật lý được tạo theo phần đã có luồng dùng |
| **Windows V1** | Khởi động vào Viết tiếp, Studio một khung, nháp rời/Truyện/Quyển, vị trí chương, dời từng mục, sao chép Doc và tạo chương theo lệnh riêng. Lưu và phục hồi, tìm văn bản theo K01, xuất Markdown, nhập/xuất và sao lưu theo phạm vi. Ghi và khôi phục các cấu hình nghiệp vụ đã hỗ trợ | Qua vòng lưu → xuất → phục hồi và mở đúng mốc. Đo khởi động, FTS và phục hồi sau ngắt theo T02 |
| **Sau nền, khi giao mô-đun liên quan** | C04 mẫu, B02 điểm cấu hình, B03 Tư liệu, C02-D trích dẫn, C06-D cảnh phân bổ, C07 dời nhóm, C05/B04 rà và hàng đợi theo nguồn sẵn có. Tiến độ, ghi đăng thủ công và C09-UX giao cùng dữ liệu/đường vào tương ứng. B05 giao công cụ toàn Thư viện sau phép thử nhiều Truyện | Mỗi mô-đun chứng minh luồng cơ bản, trường hợp thiếu nguồn, tắt/bật, phục hồi và ghép đúng phạm vi. Chốt thiết kế nhịp tương tác qua ca thật |
| **Sau khi có nhu cầu và dữ liệu thử** | O02 gợi ý chủ động có kiểm chứng, phân tích sâu, nhiều đích/edition, lịch đăng đầy đủ, lịch sử mục lục công khai, kết nối nền tảng và các trường hợp nhánh/tầng phức tạp | Nhu cầu có thể quan sát, dữ liệu đủ để kiểm đúng và ngưỡng chi phí đo được |

Đây là ranh giới đề xuất từ sáu tài liệu đính kèm. Khi khóa phạm vi phát hành, đối chiếu lại với các tài liệu kế hoạch 13–15 được dẫn trong 09 và 16. [09 · Lộ trình liên mô-đun](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal) · [16 · Phạm vi vỏ và ca kiểm](https://chatgpt.com/library?file_id=libfile_2155573bb5f48191bc43294af1518ae1&account_id=personal) · [Thiết kế lưu trữ §10](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### Các điều chỉnh câu chữ cần đưa vào bản đặc tả kế tiếp

| Nơi trong tài liệu đính kèm | Điều chỉnh cụ thể |
|---|---|
| **09 · Hợp đồng hạ tầng P0, Lưu, phục hồi và nâng cấp** | Dùng câu thay thế ở K01. Biên nhận **Đã lưu trên máy** theo commit nghiệp vụ. Trạng thái FTS theo thế hệ đã phục vụ |
| **09 · Timeline §1, Sửa văn bản đã gắn cảnh** | Dùng câu **“Khi sửa vùng đã gắn, thử ánh xạ vị trí bằng thay đổi của editor và ID đoạn. Kiểm dấu vùng hoặc câu biên khi cần. Cập nhật neo khi đủ căn cứ. Nếu mất đích hoặc còn nhiều vị trí hợp lý, giữ mốc cũ và mở việc Cần gắn lại.”** Đồng bộ lối mở Cần gắn lại trong 16 P04/P07 |
| **09 · Wiki §3, Ba mốc tra cứu; Timeline §3, Tách nhánh; Hợp đồng P0 trước chia sẻ** | Dùng câu **“Mốc tiết lộ lấy theo đoạn hoặc phần cảnh có vị trí xác nhận. Nếu nguồn chỉ gắn ở cấp cảnh, dùng biên cuối cảnh khi xác định được. Khi mốc thiếu hoặc mơ hồ, báo chưa xác định và dùng duyệt dữ kiện đích danh cho gói giới hạn.”** Khi rẽ nhánh, kế thừa phần tiết lộ xác định đến điểm rẽ, kể cả giữa cảnh. Quy tắc tra *trạng thái cuối cảnh* dùng cho câu hỏi về trạng thái tại mốc đó |
| **09 · Thư viện/Soạn thảo; 16 · P02/P03/P04 và ca kiểm kho chỉ có nháp** | Ghi đúng ba lối tổ chức Doc rời, nháp thuộc Truyện/Quyển và Chapter. P03 có danh sách Bản thảo, lối Ý tưởng/Wiki/Timeline theo Quyển và lệnh **Tạo chương từ bản thảo**. Chuẩn hóa câu ca kiểm thành dời bản thảo trước, tạo Chapter sau theo thao tác riêng |
| **09 · HTV-04/HTV-08 và RS-16; 16 · P02/P03/P04/P09** | Đưa xác nhận tiến độ và lần đăng sang lệnh lõi dự án. P09 đọc và dẫn tới nguồn. Kiểm P09 tắt vẫn mở, cập nhật và phục hồi được đúng revision đã đăng |
| **Thiết kế lưu trữ §2.1, §3–4, §7.1** | Chốt câu **“Mặc định nghiệp vụ đã nhận, lựa chọn Truyện/Quyển và ngoại lệ có căn cứ đi cùng phạm vi gói. Bố cục, điểm Viết tiếp, theo dõi cá nhân và tùy chọn vận hành trên máy có vòng đời cục bộ.”** Đưa vào manifest C03-T/B05 và cập nhật dữ liệu của công cụ khi có migration |
| **Hồ sơ sáng tác §5–8, §11–14** | Đưa C03-T, C04, C05, C07 và O01–O03 vào đúng mục. Mẫu và ngưỡng đang thử có trạng thái riêng. Bảng giai đoạn dùng như căn cứ gợi ý, theo đúng lối mở thực tế của từng bản giao |

### Ca tích hợp dùng để đóng việc sau khi có bản triển khai

| Mã liên quan | Kịch bản | Điều kiện đạt |
|---|---|---|
| **C01-D, C02-D, B03, O01** | Truyện A có 40 nháp, Truyện B có 30 nháp, Thế giới C có Wiki và Timeline nhưng 0 Chapter. Dời nháp vào một Quyển, trích một đoạn, sửa nguồn, rồi tạo Chapter rõ đích | Đúng danh sách sở hữu và ID. Trích đoạn mở đúng mốc ghim. Chapter chỉ sinh qua lệnh tạo. Ảnh gỡ khỏi danh mục vẫn mở trong revision có ảnh |
| **C03-T, B01, C04, B02** | Quyển 1 dùng Wiki chung, Quyển 2 dùng cả Timeline, ngoại truyện tắt cả hai. Áp mẫu khác, dời Doc, xuất Quyển rồi nhập sang Truyện có mặc định khác | Hiện nguồn cấu hình, quyền và chênh lệch đúng đích. Giữ lựa chọn chỉnh tay theo màn xem trước và phục hồi được cấu hình trước. Căn cứ chung hiện theo quyền với một ID |
| **C05, B04, O02** | Bật nâng cao trên 200 cảnh cũ, một phần thiếu nguồn. Chọn chỉ rà thay đổi mới, tạm dừng khi viết, sửa một nguồn rồi bật lại. Bỏ một lời gợi ý | Độ phủ chính xác, tác vụ bắt kịp đúng phiên bản, ngoại lệ chỉ áp đúng căn cứ. Lời gợi ý không xuất hiện lại trái lựa chọn. Cảnh báo bắt buộc vẫn hoạt động khi policy tùy chọn OFF |
| **C06-D, C07, M02, M03** | Tạo 20 cảnh khi 0 Chapter, phân bổ một cảnh qua hai chương, sửa một đoạn còn ánh xạ được, tiết lộ giữa cảnh, rồi dời 2–100 chương chọn rời rạc. Ngắt giữa thao tác và thử hoàn tác sau thay đổi đồng thời | Neo và mốc tiết lộ đúng vị trí. Lịch sử mở đúng bản từng xác nhận. Chương đổi như một nhóm hoặc được phục hồi trọn nhóm. Mốc thế giới theo sự kiện đã chốt |
| **C08-MR, C09-UX** | Chương 8 v2 đăng Royal Road, v3 đang sửa, Chương 7 chưa đăng. Chuyển Chương 8 qua Quyển, tắt P09, xem lịch sử và bản ghi đọc thử riêng. Khi giao đa đích, đăng bản tiếng Anh ở đích khác | Trạng thái và bản đã ghim đúng Chapter, ngôn ngữ và đích. Sửa tiến độ qua P02/P03/P04. Kho chương và các khoảng ghi cá nhân phản ánh dữ kiện đã có |
| **B05, K01, T01, T02** | Hai Truyện tham chiếu cùng hồ sơ, có ảnh ghim và cấu hình nghiệp vụ. Chụp gói khi đang lưu, ngắt ở biên công bố. Dời/xóa Doc lúc chỉ mục trễ, nhập lại và thử migration từ phiên bản được hỗ trợ | Phục hồi đúng một mốc, đủ byte và quan hệ, có thế hệ trước để dùng. Kết quả tìm và đoạn trích đúng quyền, phạm vi và mốc. Đối chiếu được mốc đã báo lưu và các chỉ số theo bản build |
