# Lilikan · 11 · Phân loại dữ liệu và trạng thái

**Phân loại ở cấp bản ghi, trường và trạng thái · 19/11/2026**

Phân loại ở cấp bản ghi, trường và trạng thái. Một hồ sơ Wiki có thể được tạo độc lập ngay từ mức cơ bản. Khi Soạn thảo mở hồ sơ đó, ID và tên hiển thị đi qua hợp đồng chia sẻ cơ bản. Nếu tác giả muốn tra người đang giữ một vật phẩm ở cuối cảnh, luồng nâng cao cần thêm mốc từ Timeline và dữ kiện hiệu lực từ Wiki. Cả ba thao tác có thể dùng cùng ID hồ sơ.

Hồ sơ này quy định bên ghi, bên đọc và mức tự quản. Cách lưu, kế thừa cấu hình và phạm vi gói theo [thiết kế lưu trữ 17](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Danh mục dữ liệu dùng mã DLK của [hồ sơ 10](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md).

## 1. Bốn nhóm dữ liệu

| Mức | Tự quản trong mô-đun | Chia sẻ giữa các mô-đun |
| --- | --- | --- |
| **Cơ bản** | Dữ liệu và trạng thái đủ để mô-đun làm việc với lõi lưu trữ và các bản ghi của mình. Ví dụ tạo ý tưởng rời, lập hồ sơ Wiki, viết nháp hoặc tạo cảnh dự kiến. | Hợp đồng tối thiểu để các luồng cơ bản nối với nhau. Ví dụ Thư viện và Soạn thảo cùng dùng điểm Viết tiếp, Tìm kiếm đọc bản văn đã lưu. Điều kiện có mô-đun nguồn được ghi cho từng luồng. |
| **Nâng cao** | Dữ liệu hoặc trạng thái mở rộng mà mô-đun có thể ghi và dùng trong phạm vi của mình. Ví dụ Timeline ghi lịch sử thế giới, Hành trình viết giữ mục tiêu và lịch sử từng kỳ. | Hợp đồng cho tra cứu hoặc thao tác cần nhiều nguồn, như Wiki theo mốc Timeline, rà bản dịch theo cảnh và xuất gói theo giới hạn tiết lộ. |

**Tự quản** xét khả năng tạo, sửa và mở lại khi phần tích hợp liên quan chưa có. **Chia sẻ** xét bản ghi, tham chiếu, sự kiện hoặc kết quả nào đi qua ranh giới mô-đun. Dữ liệu chia sẻ vẫn có một bên chịu trách nhiệm ghi. Một bản ghi tự quản có thể cung cấp ID, nhãn và một phần nội dung cho mô-đun khác khi kết nối. **Dùng chung** trong giao diện là phạm vi sở hữu cấp Thư viện, có thể được nhiều truyện tham chiếu. Phạm vi này được ghi riêng với quan hệ giữa các mô-đun.

Cơ bản và nâng cao mô tả dữ liệu của từng mô-đun. Phụ thuộc để kết nối nằm ở [09 · Đặc tả mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md). Bảng dưới đây đánh số theo 8 mô-đun cũ; ánh xạ sang phần nền và mười mô-đun ở [09 · Ánh xạ](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun). Phạm vi phát hành chưa chia (02/12), sẽ chia lại theo [13 · Kế hoạch phát triển](Lilikan-13-Ke-hoach-phat-trien.md) và [14 · Phân rã công việc và thứ tự triển khai](Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md). Một nhóm dữ liệu cơ bản có thể được thử độc lập trước khi mô-đun được giao cho tác giả.

## 2. Mức cơ bản

| Mô-đun | Dữ liệu và trạng thái tự quản | Dữ liệu và trạng thái chia sẻ |
| --- | --- | --- |
| **01. Thư viện** | Cấu trúc truyện, quyển, chương, thứ tự kể, bìa và mô tả. Vị trí đang duyệt, nhóm mở/thu gọn và phạm vi danh sách. Quản lý Doc độc lập hoặc đặt trực tiếp tại Truyện/Quyển, Chương ngoài và trong Quyển. | Lõi dự án cung cấp ID, phạm vi, vị trí và thứ tự. Kho tài liệu cung cấp tiêu đề, bản chính và mốc đã lưu. Đọc điểm **Viết tiếp**, lịch sử mở cho **Mở gần nhất** và nhãn nguồn Dùng chung từ các nguồn tương ứng. |
| **02. Soạn thảo** | Nội dung có cấu trúc, định dạng, bảng, ảnh, ngôn ngữ Doc. Vùng chọn, tìm–thay trong Doc, vị trí cuộn, chế độ tập trung và hoàn tác theo đích. Soạn một bản thảo độc lập. Gán nhãn đoạn thủ công, đếm lượng chữ và xem tỷ lệ thành phần, độ phủ trong Doc đang mở. | Cung cấp Doc, phiên bản, mốc đã lưu và đích đoạn qua kho tài liệu. Vỏ và Soạn thảo cung cấp điểm Viết tiếp, sự kiện mở/lưu, quyền sửa và đích thao tác khi có khung đối chiếu. Tra tên Wiki và gửi thao tác xác nhận liên kết khi Wiki khả dụng. |
| **03. Ý tưởng** | Nội dung, ID, tiêu đề tùy chọn, tag, phạm vi và dấu nguồn sao chép. Vòng đời **Mới / Giữ / Để sau / Lưu trữ**. Duyệt nhanh, lưu vị trí hàng đợi và hoàn tác lượt duyệt khi có chế độ thẻ. | Cung cấp tiêu đề, tag, phạm vi, nội dung được mở theo ID. Gắn với truyện hoặc Doc qua liên kết có trạng thái **Tham khảo / Dự định dùng / Đã dùng** riêng cho từng đích. Khi duyệt vào Wiki, trao phần ý được chọn và nhận lại tham chiếu hồ sơ đã tạo hoặc đã bổ sung. |
| **04. Wiki** | Hồ sơ, loại, tên, bí danh, mô tả, thuộc tính nền, tag, quan hệ giữa hồ sơ và phạm vi sở hữu. Trạng thái lưu trữ/khôi phục, khả năng hiển thị và bộ lọc. Lập hồ sơ trước cả khi có chương hay Timeline. Ở Nâng cao, Wiki sở hữu mệnh đề và lượt nhận thức có ID riêng. Hồ sơ đọc mệnh đề qua liên kết. | Cung cấp ID, tên và bí danh, loại, phạm vi và dữ kiện được phép đọc. Giữ nguồn từ ý tưởng, chương hoặc đoạn khi chúng tồn tại. Cung cấp tên và thuật ngữ đa ngôn ngữ đã duyệt cho đối chiếu. Nhận thông tin sử dụng từ liên kết đã xác nhận. |
| **05. Timeline** | Timeline độc lập hoặc trong truyện, Arc, cảnh dự kiến, tiêu đề, tóm tắt, thứ tự cảnh và bộ lọc. Tạo cảnh trước rồi gắn văn bản khi có. | Đọc thứ tự chương từ lõi dự án. Phần cảnh giữ neo Dàn ý và Bản văn theo từng vai trò. [17 · Neo và phần cảnh](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#neo-va-phan-canh) Timeline sở hữu liên kết **Có mặt / Được nhắc** ở chương hoặc cảnh với ID Wiki khi có và hàng đợi **Cần xử lý** khi neo cảnh bị chạm. Soạn thảo báo thay đổi ở neo. |
| **06. Tìm kiếm** | Phạm vi đang chọn, tùy chọn có dấu/không dấu và trạng thái truy vấn. Chỉ mục cục bộ, tình trạng **đang cập nhật** và ánh xạ để mở đúng vị trí có thể dựng lại. | Đọc phạm vi dự án, văn bản đã lưu và phiên bản từ lõi tài liệu. Đọc tên, bí danh, nội dung và khả năng hiển thị từ Wiki khi có. Trả kết quả gắn ID, phiên bản, neo và vị trí để mở đúng bản. |
| **07. Ngôn ngữ & đối chiếu** | Lựa chọn cặp bản cần đối chiếu, ngôn ngữ đích và điều hướng thủ công trong chế độ đối chiếu. Khi đối chiếu hai bản, từng khung có vị trí đọc riêng. | Kho tài liệu giữ ngôn ngữ Doc, phiên bản và bản chính. Ngôn ngữ & đối chiếu ghi quan hệ bản dịch tới Doc, phiên bản và mốc nguồn. Dùng bố cục hai khung và quyền sửa do Soạn thảo điều phối. Đọc tên và thuật ngữ Wiki khi có. |
| **08. Hành trình viết** | Ghi chú kết phiên, cột mốc do tác giả tạo, trạng thái ghim/ẩn và phạm vi đang xem. | Bộ đếm cung cấp phiên, mốc bắt đầu, múi giờ, Doc, phiên bản, quãng viết tích cực và lượng nhập. Lõi dự án cung cấp mốc **Xong nháp / Đã biên tập / Sẵn sàng đăng** và dữ kiện đăng đã có. Thư viện có thể đọc cột mốc đã ghim và số tổng hợp tiến độ. |

Ý tưởng, Wiki và Timeline quản lý bản ghi riêng của mô-đun và vị trí theo Quyển khi dùng. Lõi cung cấp ngữ cảnh, Truyện cha và quyền đọc. Mục gốc giữ ID và chủ sở hữu. Các khóa và điều kiện lấy từ [17 §2.4](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#vi-tri-cong-cu-theo-quyen).

Căn cứ mức cơ bản trong đặc tả · mô-đun 01 §1–3, 02 §1–3, 03 §1–6, 04 §1–2, 05 §1, 06 §1/4, 07 §1–3 và 08 §2–4.

## 3. Mức nâng cao

| Mô-đun | Dữ liệu và trạng thái tự quản | Dữ liệu và trạng thái chia sẻ |
| --- | --- | --- |
| **01. Thư viện** | Cài đặt bảng tổng quan, kỳ xem, bộ lọc và trạng thái thu gọn hoặc ẩn từng khối. | Đọc sản lượng, phiên, thời lượng và xu hướng từ bộ đếm/Hành trình viết. Đọc tỷ lệ thành phần và độ phủ gắn đúng phiên bản đã phân tích. Đọc tiến độ theo nhánh, ngôn ngữ, nơi đăng và kho chương khi có dữ liệu. |
| **02. Soạn thảo** | Khung thứ ba, tỷ lệ và vai trò khung, lịch sử đọc riêng từng khung. Thiết lập phân tích nâng cao và trạng thái gợi ý đang cập nhật. Góc nhìn lịch sử chi tiết theo mốc cuối phiên và các bước sửa còn lưu. | Mở Wiki, Timeline, Ý tưởng hoặc bản dịch theo ID, phiên bản và ngữ cảnh. Đọc tình trạng neo, lần rà và vùng cần rà. Cung cấp kết quả phân tích theo phiên bản để Thư viện tổng hợp. Tiện ích AI về sau trao ngữ cảnh đã cấp và đề xuất cần tác giả duyệt. |
| **03. Ý tưởng** | Mức ưu tiên, bộ lọc đã lưu, tùy chọn hàng đợi và thao tác theo lô. | Liên kết đến cảnh, đoạn, sự kiện hoặc hồ sơ, có căn cứ. Giữ mốc **gieo / thu hoạch**, lịch sử sử dụng theo nhánh và tình trạng đích **Cần gắn lại** khi vị trí mơ hồ. Trạng thái tổng hợp theo nhánh dùng cả lượt dùng trực tiếp và lượt tiếp nhận vào Wiki. |
| **04. Wiki** | Mở rộng hồ sơ về bản chất, vỏ bọc, điều nhân vật biết hoặc tin. Có thể ghi sự thật nền khi chưa chọn cảnh tiết lộ. Lưu góc nhìn, mốc đang xem và phạm vi tra cứu ở trạng thái xem cục bộ. | Gắn giá trị và quan hệ với khoảng hiệu lực, nhánh, dòng/lượt/tầng, nguồn và mốc Timeline đã chốt. Gắn phần đã tiết lộ với vị trí kể và người biết. Cung cấp **Chưa xác định / Cần đối chiếu / Cần gắn lại** cùng căn cứ. Cung cấp phạm vi tiết lộ cho Tìm kiếm và gói đối chiếu. |
| **05. Timeline** | Sự kiện, mốc tương đối, lịch sử trước truyện, mốc bắt đầu thế giới, dòng và làn POV. Mốc **Đang thử / Đã chốt**. Vòng lặp, du hành, tầng thực tại và thứ tự trải nghiệm khi được hỗ trợ. | Liên kết một sự kiện với nhiều lần kể/POV, người tham gia theo ID Wiki, điểm rẽ và phạm vi kế thừa. Tra các trạng thái Wiki có liên quan để xem ảnh hưởng khi dời mốc. Khi tác giả chốt, chuyển các neo đã xác nhận đi theo. Các mốc độc lập cần rà được ghi riêng. |
| **06. Tìm kiếm** | Bộ lọc nhiều truyện, loại nguồn, ngôn ngữ và phiên bản. Chế độ tra cảnh hoặc tra theo mốc/khoảng. Kết quả và cache dựng lại theo phạm vi và phiên bản nguồn. | Đọc liên kết đã xác nhận, cảnh/Arc/POV/sự kiện, trạng thái Wiki có hiệu lực và giới hạn tiết lộ. Trả kết quả đúng vị trí kể hoặc đúng mốc thế giới theo truy vấn. Áp dụng phạm vi trước khi tạo bí danh, đoạn trích, gợi ý và số kết quả. |
| **07. Ngôn ngữ & đối chiếu** | Thiết lập gói theo người nhận và ngôn ngữ, lựa chọn nội dung kèm theo và cách xem phần khác biệt. Có thể chuẩn bị nội dung do tác giả chọn thủ công khi chưa có mốc tiết lộ. | Ánh xạ tách/gộp cảnh hoặc đoạn, lần rà ghim cả hai mốc, xác nhận **Đã rà** và căn cứ tính **Cần rà / Thiếu bản nguồn**. Gói ngữ cảnh dùng các mục đã duyệt từ Wiki/Timeline, có giới hạn tiết lộ khi dữ liệu đủ và giữ đúng mốc đã xuất. |
| **08. Hành trình viết** | Mục tiêu, kỳ, thay đổi chỉ tiêu, lịch sử tạm dừng, ghi việc ngoài Soạn thảo, cấu hình xem xu hướng. | Đọc lịch sử hoạt động và xác nhận tiến độ theo đúng kỳ, chương, nhánh, ngôn ngữ và đích đăng. Dùng bản ghi đăng chính thức để tính kho chương và bản cập nhật chờ đăng. Cung cấp tóm tắt được ghim cho Thư viện. Góp ý hoặc bản đã gửi mở theo mốc đã nhận/đã xử lý. |

Căn cứ mức nâng cao trong đặc tả · mô-đun 01 §4, 02 §2–4, 03 §3–7, 04 §3–4, 05 §2–4, 06 §2–4, 07 §3–5 và 08 §2–4.

## 4. Bên ghi và bên đọc dữ liệu chia sẻ

> **Cập nhật 02/12/2026.** Chủ của từng bảng theo [Thiết kế SQLite §5](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md). Các dòng đổi chủ: mệnh đề thuộc Mệnh đề (M6); hiệu lực theo mốc và ai biết đến đâu thuộc Dữ kiện theo mốc (M7); nhãn tiến độ thuộc nền N2, nơi đăng và lần đăng thuộc Tiến độ và đăng kỳ (M9); gửi đọc thử, góp ý là ghi chú tại Chương của nền N1.

| Dữ liệu hoặc trạng thái | Bên chịu trách nhiệm ghi | Bên đọc và điều kiện |
| --- | --- | --- |
| **Cấu trúc, phạm vi, ID chương** | Lõi dự án qua Thư viện | Soạn thảo, Timeline, Tìm kiếm và các màn hình theo phạm vi. Lõi kiểm vị trí chính của Doc theo nhánh. Dời giữ ID, Tạo chương từ bản thảo là lệnh riêng. Tham chiếu giữ ID gốc. Bản sao cấp ID mới và giữ dấu nguồn. |
| **Doc, phiên bản, lần lưu, bản chính và mốc ghim** | Kho tài liệu. Soạn thảo và mô-đun sở hữu nội dung gửi lệnh qua kho. | Thư viện, Tìm kiếm, Timeline, Wiki, Ý tưởng và Đối chiếu đọc đúng mốc theo mục đích. Bản chính do tác giả chọn, bản làm việc và mốc đã gửi/đăng là các đích riêng. |
| **Điểm Viết tiếp, sự kiện mở/lưu, quyền sửa** | Vỏ/Soạn thảo ghi điểm và điều phối quyền sửa. Kho hoạt động ghi sự kiện mở thành công, lưu thay đổi và đổi vị trí. | Thư viện dùng lần mở thành công ở khung chính cho Mở gần nhất trong danh sách bản thảo và dùng điểm Viết tiếp riêng. Đối chiếu dùng cùng một quyền sửa theo không gian. Vị trí đọc và lịch sử từng khung có thể khác điểm Viết tiếp. Lõi cập nhật điểm Viết tiếp khi xác nhận đổi bản chính, đồng thời cập nhật điểm không gian nếu đang trỏ Doc đó. |
| **Liên kết và trạng thái sử dụng ý tưởng** | Ý tưởng ghi liên kết sử dụng theo đích. Wiki ghi phần đã tiếp nhận và nguồn ý tưởng. | Soạn thảo, Timeline và Thư viện đọc theo ID và phạm vi. Hàng đợi duyệt giữ trạng thái của ý tưởng. Mỗi lần sử dụng giữ trạng thái theo liên kết. |
| **Hồ sơ, thuật ngữ, quan hệ Wiki** | Wiki | Soạn thảo, Timeline, Tìm kiếm và Đối chiếu dùng hồ sơ theo ID. Khớp tên tạo ứng viên để tác giả xác nhận. |
| **Cảnh, neo cảnh, quan hệ hiện diện, sự kiện** | Timeline. Kho tài liệu cung cấp đoạn và phiên bản. | Soạn thảo mở đúng cảnh và báo khi sửa chạm neo. Wiki và Tìm kiếm đọc mốc hoặc các quan hệ đã xác nhận. **Có mặt**, **Được nhắc** và **Tham gia sự kiện** được ghi riêng theo cấp. |
| **Hiệu lực, sự thật và tiết lộ** | Wiki ghi giá trị và quan hệ. Mệnh đề do Mệnh đề (M6) ghi; hiệu lực theo mốc, lượt nhận thức và phần đã lộ do Dữ kiện theo mốc (M7) ghi (cập nhật 02/12). Hồ sơ, cảnh hoặc sự kiện tham chiếu mệnh đề bằng ID khi có. Ví dụ **Sở hữu** và **Đang giữ** là hai quan hệ riêng. Timeline cung cấp mốc thế giới và vị trí kể. | Wiki, Tìm kiếm, Soạn thảo và Đối chiếu đọc theo ngữ cảnh. Phân biệt **mốc xảy ra**, **vị trí được kể** và **ai biết đến đâu**. Dời cảnh có thể đổi mốc kể/tiết lộ. Đổi mốc thế giới đi qua lệnh chốt của Timeline. |
| **Quan hệ bản dịch, mốc rà và gói đã xuất** | Ngôn ngữ & đối chiếu. Kho tài liệu giữ mốc đã được tham chiếu. | Soạn thảo mở đúng hai bản. Thư viện mở mốc của gói đã xuất. Rà lại dùng đúng mốc nguồn và đích đã rà, kể cả khi tên phiên bản lớn giữ nguyên. |
| **Hoạt động viết và số phân tích** | Soạn thảo phát sinh tín hiệu. Bộ đếm và bộ phân tích tạo kết quả có phiên bản quy tắc. Hành trình viết ghi mục tiêu, ghi chú và cột mốc. | Thư viện và Hành trình viết dùng chung số liệu. Soạn thảo đọc kết quả theo bản đang mở, Thư viện tổng hợp theo bản chính, Hành trình viết tổng hợp theo hoạt động đã ghi. |
| **Tiến độ, lần đăng và đích đăng** | Lõi dự án (nền N2) ghi xác nhận tiến độ. Tiến độ và đăng kỳ (M9) ghi đích đăng và lần đăng theo đúng Chương, nhánh, ngôn ngữ, đích và mốc nội dung (cập nhật 02/12). | Thư viện và Hành trình viết đọc số tổng hợp theo Chương, nhánh, ngôn ngữ, mốc và đích. Khi tắt Hành trình viết, Truyện, Quyển và Soạn thảo vẫn gọi lệnh tiến độ của lõi. Gửi đọc thử (ghi chú tại Chương, nền N1), xuất tệp và đăng chính thức có bản ghi riêng. |
| **Chỉ mục, kết quả và trạng thái tìm** | Tìm kiếm cập nhật chỉ mục từ nguồn đã lưu. | Các mô-đun gọi tra cứu và mở theo ID/phiên bản/neo. Chỉnh sửa bản ghi đi qua mô-đun sở hữu. |

## 5. Trạng thái nào lưu ở dự án, trạng thái nào giữ trên máy

| Loại trạng thái | Ví dụ và nơi giữ |
| --- | --- |
| **Nghiệp vụ của dự án** | Bản chính, mốc ghim, vòng đời ý tưởng, lượt sử dụng đã xác nhận, neo/căn cứ, giá trị Wiki, mốc Timeline đã chốt, phiếu rà và lần đăng. Đi cùng dữ liệu dự án và cần khôi phục đúng mốc. Một số trạng thái như mốc Timeline đang thử có thể lưu nháp để tác giả quay lại. Tra cứu thông thường dùng mốc đã chốt. |
| **Cấu hình nghiệp vụ** | Lõi cấu hình ghi bộ mặc định Truyện đã nhận, lựa chọn Truyện/Quyển, policy và ngoại lệ có căn cứ. Ứng dụng và các mô-đun đọc giá trị hiệu lực tại nơi thực thi. Dữ liệu đi cùng phạm vi gói. |
| **Làm việc cục bộ** | Điểm Viết tiếp, bố cục, khung đang mở, vị trí đọc, trạng thái khóa, bộ lọc, hàng đợi duyệt và nhật ký cá nhân. Điểm Viết tiếp được Soạn thảo và Thư viện dùng chung trên máy. Vỏ/Soạn thảo lưu bố cục và các khung phụ theo Doc chính và ngữ cảnh, xác thực lại quyền sửa khi khôi phục. Khi nhập dự án vào máy mới, mở bản chính hoặc đích dự phòng theo 09. |
| **Dẫn xuất** | Chỉ mục tìm kiếm, số đếm tổng hợp, trạng thái sử dụng tổng hợp, danh sách hiện diện theo chương, kết quả tra ở một mốc và phân tích tự động. Dựng từ dữ liệu nguồn và đúng phiên bản quy tắc. Nhãn tác giả đã gán và căn cứ đã xác nhận được giữ trong bản ghi nghiệp vụ. |
| **Vận hành và sao lưu** | SQLite giữ bản làm việc. Bộ tệp giữ một mốc SQLite đã ghi bền để dựng lại dữ liệu dự án. Lõi lưu trữ tự sao lưu Truyện hoặc mục cấp Thư viện cuối phiên, hoặc tạo bù đầu phiên sau theo [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) §1.3. Mốc sao lưu và mốc ghi bền được theo dõi riêng. |

Ẩn điều chỉnh hiển thị và khả năng tìm theo phạm vi. Khóa điều chỉnh quyền sửa. Tắt dừng hoạt động mới của chức năng. Giữ bản ghi, lịch sử và liên kết đã tạo theo hợp đồng chung.

## 6. Ca kiểm tính độc lập

| Ca | Kết quả cần đạt |
| --- | --- |
| **Chỉ có bản thảo** | Tạo nháp rời, sửa, lưu, mở Viết tiếp và tìm trong bản đã lưu. Các nhóm tra cứu bổ sung xuất hiện theo nguồn đang có. |
| **Chưa có chương** | Tạo ý tưởng, Wiki và cảnh dự kiến. Gắn vào Doc sau này bằng ID. Mỗi ý tưởng có thể đã dùng ở một đích và còn dự định dùng ở đích khác. |
| **Thiếu Timeline hoặc mốc thế giới** | Mở hồ sơ Wiki tổng quan, đọc dữ kiện nền. Tra trạng thái tại mốc trả **Chưa xác định** khi thiếu căn cứ. |
| **Sửa hoặc dời cảnh qua chương khác** | Giữ ID cảnh. Mở đúng đoạn nếu gắn lại được. Nếu còn mơ hồ, giữ căn cứ và việc **Cần xử lý**. Mốc thế giới tiếp tục theo sự kiện đã chốt. |
| **Bản dịch chưa có ánh xạ cảnh** | Hai bản vẫn mở và cuộn độc lập theo đúng phiên bản. Khi thiếu dữ liệu tiết lộ, gói thủ công chỉ dùng bản văn và mục ngữ cảnh đã được tác giả duyệt cho người nhận. |
| **Hành trình viết chưa khả dụng** | Lưu SQLite, phục hồi, Viết tiếp và sao lưu theo phiên vẫn do lõi xử lý. Khi có bộ đếm, một phiên nhiều khung vẫn được ghi một lần. |

Đối chiếu hành vi và ca RS-01–17 ở [09 · Đặc tả mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md). Đối chiếu dữ liệu phục hồi, nhập–xuất và sao lưu ở [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md).
