# Lilikan · Hồ sơ giao diện và ma trận điều hướng

- **Tạo lúc** 2026-11-20 16:30 (UTC+07:00)
- **Ảnh hưởng đến** [16 · Bản đồ trang và điều hướng][s16] ở bố cục P01–P10, [15 · Kế hoạch phát triển theo mô-đun][s15] ở bộ mẫu dựng vỏ, [03 · Yêu cầu soạn thảo][s03] ở vùng viết và chế độ tập trung, [05 · Chỉ số sử dụng][s05] ở các ca kiểm luồng.
- **Bản sửa của** Không có. Hồ sơ mới triển khai chi tiết từ bản đồ 16 và ma trận luồng L01–L44.

**Trạng thái · Đề xuất giao diện để dựng vỏ.** Căn cứ nghiệp vụ là repo Lilikan tại `1d84313`. Các lựa chọn về vị trí nút, preset giao diện, phím tắt và kích thước là phương án thử. Mức khả dụng và thứ tự giao lấy từ 09, 13–16 và 19. Tần suất L01–L44 là giả thuyết, dùng để đặt lệnh và chọn ca thử.

Đường mở và thành phần chung cập nhật theo [đặc tả màn 23/11](../Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md) và [A1](../Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md). Phần còn mở về kiểu giấy, bố cục và phím theo bản giao và danh sách việc.

**Tra nhanh** · [Trang và chức năng](#2-danh-sách-trang-và-trang-chi-tiết) · [Trường hiển thị](#3-trường-hiển-thị-tạo-và-sửa) · [Ma trận điều hướng](#4-ma-trận-điều-hướng) · [Thanh công cụ và cửa sổ nhanh](#5-thanh-điều-hướng-thanh-công-cụ-và-cửa-sổ-nhanh) · [Studio và tập trung](#6-bố-cục-cửa-sổ-và-vùng-soạn-thảo) · [Theme và ngôn ngữ](#8-theme-chữ-và-ngôn-ngữ-ứng-dụng) · [Nghiệm thu](#10-thứ-tự-dựng-màn-hình-và-nghiệm-thu)

## 1. Phạm vi bản vỏ

| Mốc | Đường dùng và thành phần cần có |
|---|---|
| **Windows V1 · Bước 2–6** | P01 Thư viện, P02 Truyện, P03 Quyển, P04 Studio **một khung**, P08 tìm văn bản ngoại tuyến, P10 cài đặt nền. Hai lối vào viết: Viết tiếp và Tạo nháp. Duyệt và xếp Doc/Chapter, tìm–thay trong Doc, tự lưu, xuất Markdown UTF-8, nhập/phục hồi bộ tệp theo phạm vi đã giao. Giao diện Việt–Anh. |
| **Bước 7A–7C** | P05 Ý tưởng, P06 Wiki, P07 Timeline theo thứ tự kể, tạo được khi có 0 chương. Các màn hình có lối về đúng nguồn và giữ bộ lọc. |
| **Bước 8–10** | Một khung phụ trước, khung thứ ba theo nhu cầu. Liên kết liên mô-đun, P09 Hành trình viết, Tiến độ và lần đăng theo Chương, Phiên bản & bản dịch, đối chiếu hai bản và gói thủ công theo phạm vi giao. |
| **Bước 11 trở đi** | Dòng thế giới, hiệu lực, tiết lộ và tra sâu. Gói Toàn Thư viện, nhánh/lượt lặp, nền tảng bổ sung và tiện ích AI vào đúng các đợt có điều kiện nghiệm thu. |
| **Cần khóa mốc** | Nhập Markdown rời, preset giấy kẻ/hai trang và các kiểu xem thử. V1 dùng đường phục hồi bộ tệp đã giao và lệnh xuất Markdown. |

**Mở app → sửa được ngay** là đường mặc định khi có điểm Viết tiếp hợp lệ. Kho trống vào P01 với Tạo nháp. Nháp có thể vào thẳng Studio rồi đặt tên, xếp Truyện/Quyển hoặc tạo Chương sau. Công cụ phục vụ viết thường xuyên ở gần vùng viết. Cấu hình, phục hồi, đổi công bố và tác vụ nhiều đối tượng có điểm vào theo phạm vi và bước xem trước thích hợp. [Bản đồ 16][s16] · [Lộ trình 15][s15] · [Ma trận luồng][mx]

| Mẫu thiết kế | Áp dụng trong Lilikan |
|---|---|
| **Hiện chức năng theo nhu cầu** | Đặt Viết tiếp, Tạo nháp, Tìm kiếm và Quay lại ở lối ngắn. Biến chức năng sâu thành mục con hoặc phần Mở rộng có thể tìm thấy ở đúng ngữ cảnh. Duy trì tên lệnh xuyên thanh công cụ, menu và phím tắt. [NN/G][ux1] |
| **Danh sách và chi tiết** | Dùng chung mẫu ở P05–P08. Cửa sổ rộng đọc mục ngay cạnh danh sách. Cửa sổ hẹp mở chi tiết rồi quay về đúng mục đã chọn. [Microsoft][ux2] |
| **Giao diện tự thích ứng và thao tác được bằng bàn phím** | Thu gọn theo chiều rộng vùng làm việc, tên trường đủ đọc, trạng thái có chữ hoặc biểu tượng kèm màu. Dialog giữ focus và trả về nút gọi. Kiểm cả chủ đề tương phản Windows. [W3C · WCAG][ux3] · [W3C · Dialog][ux4] · [Microsoft · Contrast themes][ux5] |
| **Kế thừa Altair v2.4.1** | Dùng lại ý tưởng giấy ấm, vùng chữ là trọng tâm, thanh công cụ bên phải, tỷ lệ khởi điểm 60:40, bốn mức thu gọn và lối thoát tập trung. Dùng hai trang giấy như lựa chọn trình bày một Doc. Chuyển các lệnh mô phỏng trong mẫu cũ sang luồng nghiệp vụ thật của Lilikan khi đến mốc giao. [Mẫu Altair đã đọc][alt] |

## 2. Danh sách trang và trang chi tiết

**Quy ước điểm vào.** Cấp ứng dụng có Thư viện, Tìm kiếm khi khả dụng, Trở lại vùng viết và Cài đặt. Trợ giúp nằm trong Cài đặt. P02/P03 là điểm tập hợp công cụ theo phạm vi. P05–P07 dùng cùng trang theo Thư viện theo phạm vi hoặc bộ lọc nguồn, Truyện hoặc Quyển. P09 mở từ Thư viện hoặc tóm tắt theo dõi. Nhóm Ngôn ngữ & đối chiếu dùng các trang con và khung Studio.

| Trang | Vùng nhìn thấy trước | Chức năng chính | Trang con hoặc phần mở rộng |
|---|---|---|---|
| **P01 · Thư viện** | Viết tiếp với tên đích, Tạo nháp, danh sách Truyện. Nhập/Phục hồi trong cụm quản lý dữ liệu | Xếp theo Mở gần nhất, tạo Truyện, mở nháp độc lập, sắp/lọc, mở Truyện, sao/dời Doc, tạo hoặc nhận bộ tệp | P01.1–P01.5. Tổng quan Hành trình khi bật. Xây dựng thế giới khi có công cụ phù hợp |
| **P02 · Chi tiết Truyện** | Đường dẫn Thư viện, tên Truyện, Viết tiếp/Tạo nháp, nhóm Quyển, Bản thảo và Chương ngoài Quyển | Mở/tạo Quyển, sắp từng mục, chuyển Doc/Chapter, Tạo chương từ bản thảo, chọn Truyện để phục hồi hoặc xuất gói theo quyền | P02.1–P02.4 và các trang dùng chung theo phạm vi. Tư liệu, Cần xử lý, Tiến độ và Phiên bản & bản dịch mở theo đợt |
| **P03 · Chi tiết Quyển** | Tên Truyện cha và Quyển, Viết tiếp/Tạo nháp, nhóm Chương và Bản thảo | Tổ chức sáng tác ngay cả khi 0 Chapter. Tạo/mở/chuyển Chương, dời hoặc sao Doc. Áp mức công cụ riêng theo từng thiết lập được hỗ trợ | P03.1–P03.3 và trang dùng chung. Nguồn ở Quyển, Truyện cha và Dùng chung có nhãn và quyền tương ứng |
| **P04 · Soạn thảo** | Tên Doc, ngữ cảnh rút gọn, vùng văn bản, tác vụ định dạng và trạng thái lưu | Viết, sửa, undo/redo, dán, định dạng, chèn ký hiệu/dấu phân cảnh, tìm–thay, mở mục lục, xuất Markdown, chỉnh vùng viết | P04.1–P04.4. Chứa khung tham chiếu, đối chiếu, rà theo đợt. Chi tiết bố cục xem §6 |
| **P05 · Ý tưởng** | Phạm vi, Ghi ý, danh sách và lọc tại chỗ | Ghi trước khi xếp nơi dùng, sửa, tag, Giữ/Để sau/Lưu trữ, mở nơi dùng, gắn theo đích và tạo bản sao có dấu nguồn | P05.1–P05.3. Duyệt một phần sang Wiki. Neo và gieo–thu hoạch theo khả năng đã giao |
| **P06 · Wiki** | Phạm vi, tìm tên/bí danh, danh sách, hồ sơ đang chọn | Tạo hồ sơ, lọc, thêm loại/thuộc tính/quan hệ, gắn căn cứ, đọc mục dùng chung và sửa ở nguồn theo quyền | P06.1–P06.4. Hiệu lực, người biết, tiết lộ và thuật ngữ theo đợt |
| **P07 · Timeline** | Phạm vi, chế độ nhìn, Chưa phân bổ, danh sách Arc/Chương/cảnh | Tạo cảnh dự kiến, gắn phần cảnh với Dàn ý hoặc Bản văn, mở đúng vùng, xử lý neo, đổi vị trí kể qua lệnh phù hợp | P07.1–P07.4. Thời gian thế giới, làn POV, nhánh, mốc thử/chốt theo đợt |
| **P08 · Tìm kiếm** | Ô tìm, phạm vi đang chọn, nhóm kết quả và trạng thái chỉ mục | Tìm tiêu đề/nội dung đã lưu, có dấu mặc định, tùy chọn không dấu, xem đoạn trích, mở đúng nguồn và quay về | P08.1–P08.2. Nguồn ngoài Doc, điều kiện sâu và lọc theo mốc chỉ hiện khi khả dụng |
| **P09 · Hành trình viết** | Phạm vi, kỳ xem, dữ liệu đã ghi và cột mốc | Duyệt phiên, ghi chú/cột mốc cá nhân theo chức năng có, mở lại Doc, đọc tiến độ tổng hợp | P09.1–P09.2. Mục tiêu, xu hướng và thống kê nâng cao theo đợt. Lệnh cập nhật tiến độ mở ở P02/P03/P04 |
| **P10 · Cài đặt** | Nhóm Giao diện, Soạn thảo, Phím tắt, Dữ liệu và Trợ giúp | Đổi ngôn ngữ, thiết lập vùng, hiển thị, tùy chọn ghi hoạt động, quản lý sao lưu/chẩn đoán, mặc định cho Truyện mới | P10.1–P10.5. Lối sang Công cụ và kiểm tra mang Truyện/Quyển đã chọn |

### Trang con có thể mở lại

Các mục đánh dấu **chung** dùng cùng màn hình và lệnh ở P02/P03, đổi theo phạm vi. Trang chi tiết có thể hiện cạnh danh sách khi cửa sổ đủ rộng. Giữ đường mở thẳng đúng đối tượng và đường quay lại.

| Đích | Tác vụ và thông tin cần nhìn thấy | Mốc/điều kiện |
|---|---|---|
| **P01.1 · Mở gần nhất** | Đọc theo lịch sử mở thành công, tách đọc/sửa gần nhất. Mở bản chính hoặc dùng Viết tiếp đúng ngữ cảnh | V1 |
| **P01.2 · Bản thảo độc lập** | Tìm/lọc, mở và quản lý Doc chưa đặt trong Truyện. Dời/Sao chép chọn đích rõ | V1 |
| **P01.3 · Phạm vi và nguồn** | Wiki có bộ lọc Riêng / Dùng chung. Timeline dùng chung ở Độc lập. Hiện nguồn gốc và quyền theo từng mục | Theo mô-đun |
| **P01.4 · Nhập/Phục hồi** | Chọn bộ tệp → kiểm phạm vi và chênh lệch → chọn đích → xem báo cáo → mở kết quả. Trạng thái sao lưu dẫn về P10.4 | Gói theo phạm vi ở V1. Toàn Thư viện theo đợt |
| **P01.5 · Tạo Truyện/Thế giới** | Tạo Truyện có 0 Chương. Khi tính năng đã giao, đưa vào Wiki hoặc cảnh dự kiến, hoặc tiếp tục tạo nháp | Tạo Truyện ở nền. Lối Thế giới theo mô-đun |
| **P02.1–P02.3 · Quyển / Bản thảo / Chương ngoài Quyển** | Ba danh sách mở lại được. Hiện loại mục, trạng thái thực có, vị trí. Nháp và Chapter có lệnh khác nhau | V1 cho cấu trúc |
| **P02.4 · Thông tin Truyện** | Sửa tên, mô tả, thể loại, bìa, trạng thái. Lệnh quản lý gói theo Truyện | Theo trường đã giao |
| **P03.1–P03.2 · Chương / Bản thảo** | Mở, tổ chức, chọn đích khi chuyển. Nháp ở Quyển vẫn là Doc độc lập cho đến khi dùng lệnh tạo Chương | V1 cho cấu trúc |
| **P03.3 · Thông tin Quyển** | Tên, Truyện cha, mô tả, mục đích nếu có, nội dung và trạng thái của Quyển | Theo trường đã giao |
| **Chung · Dàn ý / Tư liệu / Ảnh** | Duyệt theo vai trò. Tư liệu văn bản mở P04. Ảnh rời và ảnh nhúng dẫn về nguồn phù hợp. Lọc và trích dẫn khi có | Theo đợt |
| **Chung · Công cụ và kiểm tra** | Mức được đặt, mức hiệu lực, nguồn kế thừa, quyền và điều kiện. Xem trước đổi preset hoặc phạm vi rà | Sau nền |
| **Chung · Cần xử lý** | Hàng đợi có nguồn, đối tượng, mức chắc chắn, phạm vi rà và thao tác. Mở vị trí cần xử lý tại mô-đun sở hữu | Theo đợt |
| **Chung · Tiến độ / Lịch sử đăng** | Lọc theo Chương, nhánh, ngôn ngữ, đích. Duyệt Xong nháp, Đã biên tập, Sẵn sàng đăng, Đã đăng. Mở revision công bố hoặc gắn mốc khi còn thiếu | Bước 9 theo phạm vi giao |
| **Chung · Phiên bản & bản dịch / Gói và góp ý** | Duyệt theo Doc/Chương, nguồn dịch, trạng thái rà, mốc đã gửi/đã xuất và người nhận. Mở đối chiếu hoặc gói chính xác | Bước 10 trở đi |
| **P04.1 · Chi tiết Doc** | Tên, loại, ngôn ngữ, nơi tổ chức, việc dở nếu có. Dẫn sang Chương hoặc nguồn sở hữu | V1 cho thông tin nền |
| **P04.2 · Lịch sử / Phục hồi Doc** | Mốc lưu và các phiên bản có tên theo bản giao. Xem mốc đã ghi, xem trước khôi phục/đổi bản chính | Phục hồi nền ở V1. Quản lý nhiều bản theo đợt |
| **P04.3 · Đối chiếu** | Chọn mốc nguồn và mốc đích. Hai khung có lịch sử riêng, một quyền sửa. Mở và ghi lượt rà đúng mốc | Bước 8–10 tùy chức năng |
| **P04.4 · Phiên bản và tiến độ** | Lối theo Chương/Doc: mở đúng bản, xác nhận trạng thái, mở lịch sử lần đăng hoặc gói | Bước 9–10 |
| **P05.1 · Phiếu ý tưởng / P05.2 · Nơi dùng / P05.3 · Duyệt nhanh** | Soạn ý, đọc nguồn, xem mỗi đích và trạng thái riêng. Duyệt từng mục hoặc duyệt phần đã chọn sang Wiki | Bước 7A, liên kết mở rộng bước 8 |
| **P06.1 · Hồ sơ / P06.2 · Quan hệ và căn cứ** | Tóm tắt, loại, thuộc tính, liên kết, nguồn đã dùng. Mở đúng hồ sơ khi trùng bí danh | Bước 7B trở đi |
| **P06.3 · Tên và thuật ngữ / P06.4 · Hiệu lực và tiết lộ** | Ngôn ngữ, biến thể đã duyệt, mốc/khoảng, người biết và thông tin đã lộ theo mốc phù hợp | Bước 10–11 trở đi |
| **P07.1 · Chưa phân bổ / P07.2 · Arc, cảnh và phần cảnh** | Giữ cảnh dự kiến hoặc mở neo theo vai trò Dàn ý/Bản văn. Nêu Chương và Quyển thực sự chứa đoạn kể | Bước 7C trở đi |
| **P07.3 · Sự kiện và dòng thế giới / P07.4 · Việc cần gắn lại** | Mở mốc thử/chốt, điều kiện và lần kể. Khi neo mơ hồ, xem căn cứ cũ và xác nhận vị trí mới | Gắn lại theo đợt neo. Dòng thế giới bước 11 |
| **P08.1 · Kết quả / P08.2 · Xem nhanh** | Nhóm nguồn, đoạn trích, thông tin bản và phạm vi. Mở trang đầy đủ nếu cần so nhiều mục | V1 tìm bản văn. Nguồn khác theo đợt |
| **P09.1 · Phiên / P09.2 · Mục tiêu và cột mốc** | Thời gian, việc đã ghi, đích Doc, ghi chú. Thấy khoảng chưa đo và nguồn của số tổng hợp | Bước 9 trở đi |
| **P10.1–P10.3 · Giao diện / Soạn thảo / Phím tắt** | Theme, chữ, bố cục, ngôn ngữ giao diện, vùng, hành vi editor, danh mục phím và xung đột | Mức nền trong V1 |
| **P10.4–P10.5 · Dữ liệu / Trợ giúp** | Sao lưu và kho, mặc định tạo Truyện, lịch sử cá nhân, chẩn đoán, phiên bản app và trợ giúp theo tác vụ | Theo phần đã giao |

Nguồn phạm vi và sở hữu dữ liệu. [Đặc tả 09][s09] · [Bản đồ 16][s16] · [Lộ trình 15][s15] · [Lưu trữ 17][s17]

## 3. Trường hiển thị, tạo và sửa

Tên người dùng ưu tiên hơn ID kỹ thuật. ID, đường nguồn, phiên bản và căn cứ dùng để mở chính xác, hiện đủ khi có trùng tên hoặc trong màn đối chiếu, chẩn đoán. Ở cấp tạo nhanh, chỉ lấy trường đủ để hoàn thành thao tác. Các dấu `?` sau nhãn trong bảng nghĩa là trường tùy chọn của phương án giao diện.

| Đối tượng | Hàng danh sách hoặc đầu trang | Tạo/sửa bước đầu | Chi tiết mở theo nhu cầu | Nguồn và nơi ghi |
|---|---|---|---|---|
| **Truyện** | Tên, bìa nếu có, cập nhật gần nhất, nơi Viết tiếp | Tên. Mô tả?, bìa?, thể loại? | Nhánh, nguồn chung, trạng thái, cấu hình và tiến độ theo cấp | DLK-01/13/18 · Lõi dự án |
| **Quyển** | Tên Quyển, Truyện cha, số Chương thực có, trạng thái | Tên và Truyện cha | Mô tả?, cấu hình theo từng khóa, dữ liệu ở Quyển và nguồn đọc từ cha | DLK-01/18 · Lõi dự án |
| **Doc / Chương** | Tiêu đề, loại, vị trí đang tổ chức. Số thứ tự chỉ khi là Chapter. Nhãn bản khi cần phân biệt | Nháp mở ngay với tên mặc định có thể sửa. Tạo Chương chọn Truyện hoặc Quyển và đích cụ thể | Thể hiện Doc gắn Chương, vai trò, ngôn ngữ, phiên bản, mốc, neo và lịch sử, tách nhãn bản chính khỏi bản làm việc | DLK-01–03/17 · Lõi Doc và lõi dự án |
| **Dàn ý, ghi chú, tư liệu và ảnh** | Tên, vai trò, nguồn, vị trí hoặc nơi đang dùng | Nội dung/ngữ cảnh. Tệp cục bộ và mô tả thay thế khi chèn ảnh | Căn cứ, neo đoạn, nơi ảnh nhúng, tham chiếu nhiều chỗ, quyền và ngữ cảnh | DLK-04/06/08 · Doc/kho tài nguyên |
| **Ý tưởng** | Tên hoặc dòng đầu, tag, vòng đời, nhãn nguồn | Nội dung. Tên?, tag?, gắn nơi dùng? | Nơi dùng theo đích, dự định/đã dùng, nguồn sao, người đọc cần mở lại, dấu gieo–thu hoạch khi có | DLK-05/08 · Ý tưởng |
| **Hồ sơ Wiki** | Tên, loại, bí danh, nhãn nguồn, trạng thái | Tên và loại được hỗ trợ. Mô tả?, tag? | Thuộc tính theo loại, quan hệ, bằng chứng, nơi dùng, người giữ, chủ sở hữu, tên/thuật ngữ đích và thời gian hiệu lực | DLK-07/08/11/12/14 · Wiki |
| **Cảnh / Arc / phần cảnh** | Tên, vị trí lập kế hoạch, Arc hoặc Chương nếu có, đã gắn/chưa phân bổ | Tên hoặc tóm tắt. Chương?, Doc? | Thứ tự phần, neo Dàn ý, neo Bản văn, văn bản cũ, POV hoặc tuyến, Chương kể thực tế | DLK-08/09 · Timeline |
| **Sự kiện và mốc** | Tên, dòng thế giới, mốc/khoảng và trạng thái thử/chốt | Tên, dòng đang làm, mốc nếu đã có dữ kiện | Người tham gia, địa điểm, nguyên nhân/hệ quả, lần kể, bằng chứng, quan hệ trước/sau/đồng thời | DLK-10/13 · Timeline |
| **Kết quả tìm** | Nhóm nguồn, tên, đoạn trích đủ quyền, phạm vi, mốc nếu khác bản chính | Ô tìm, phạm vi, chính xác/không dấu theo khả năng | Loại nguồn, ngôn ngữ và mốc. Điều kiện nâng cao chỉ hiện khi đủ nguồn. Đích đọc giữ neo đã trả | DLK-22 · Tìm kiếm dẫn đến nguồn |
| **Tiến độ và lần đăng** | Trạng thái, ngôn ngữ, đích, phiên bản, ngày nếu có | Chương/nhánh, mốc đã lưu, trạng thái tác giả xác nhận. Lần đăng thêm đích, ngôn ngữ, ngày | Revision đã công bố, lần thu hồi/sửa, gói đọc thử, kế hoạch và kho Chương theo đúng bộ lọc | DLK-15/16 · Lõi dự án |
| **Bản dịch / gói đã gửi** | Ngôn ngữ nguồn–đích, bản và trạng thái rà hoặc gửi | Chọn Doc/mốc nguồn, ngôn ngữ đích. Gói thêm phần chọn, người nhận và nội dung được phép | Mốc nguồn của lần dịch, cặp đã rà, đoạn tách/gộp, giới hạn tiết lộ và gói ghim | DLK-03/14/16 · Kho Doc/Đối chiếu |
| **Thiết lập và hệ thống** | Giá trị hiệu lực, nguồn, trạng thái lưu/backup/chỉ mục tại nơi liên quan | Cài đặt chọn rõ phạm vi. Phục hồi chọn gói và đích | Chỉ mục, log, ID máy và mã lỗi chỉ khi xem chi tiết có quyền. Tách trạng thái chưa đo khỏi số 0 | DLK-17–24 · Thiết lập, lõi và bộ đo |

Ở danh sách P02/P03, bìa và mô tả dùng để nhận tác phẩm. Với nháp, cảnh, Wiki và tư liệu, ưu tiên tên, vai trò, vị trí và truy nguồn. Cột nâng cao chỉ vào chế độ quản lý hoặc chi tiết. [Trường dữ liệu 10][s10] · [Phân loại 11][s11] · [Lưu trữ 17][s17]

## 4. Ma trận điều hướng

Ô có nội dung là đường vào trực tiếp theo ngữ cảnh. Dấu — là không đặt liên kết riêng ở trang đó. Hàng **Cấp app** có thể gọi từ trang bất kỳ trong chế độ cho phép. Một đường vào chỉ xuất hiện khi chức năng được giao, mức hiệu lực đủ và người dùng có quyền. Đường đọc từ liên kết cũ được kiểm theo quyền của chính đối tượng.

| Nơi đi ↓ / Đích → | P01 Thư viện | P02 Truyện | P03 Quyển | P04 Studio | P05 Ý | P06 Wiki | P07 Timeline | P08 Tìm | P09 Hành trình | P10 Cài đặt |
|---|---|---|---|---|---|---|---|---|---|---|
| **Cấp app** | Thư viện | — | — | Trở lại vùng viết | — | — | — | Tìm kiếm | — | Menu ứng dụng |
| **P01** | Mở gần nhất / Nháp rời | Mở Truyện | — | Viết tiếp / Tạo nháp / Mở nháp | Ý tưởng theo phạm vi | P06 theo nguồn | Timeline theo phạm vi | Tìm toàn kho | Tóm tắt / trang chi tiết | Sao lưu |
| **P02** | Cấp cha | Trang con | Danh sách Quyển | Nháp / Chương / Viết tiếp | Ý tưởng Truyện | Wiki Truyện | Timeline Truyện | Tìm trong Truyện | Tóm tắt theo dõi | — |
| **P03** | Đường dẫn | Truyện cha | Trang con | Nháp / Chương / Viết tiếp | Ý tưởng Quyển | Wiki Quyển | Timeline Quyển | Tìm trong Quyển | Tóm tắt theo dõi | — |
| **P04** | — | Đường dẫn | Đường dẫn nếu có | Mở Doc / Chương / khung | Ghi ý / mở đầy đủ | Mở hồ sơ / nguồn | Mở cảnh / mốc | Tìm ngoài Doc | — | Tùy chọn viết |
| **P05** | Đường dẫn nếu độc lập | Phạm vi Truyện | Phạm vi Quyển | Nơi dùng / đoạn nguồn | Phiếu ý / Nơi dùng | Ý đã duyệt / mở hồ sơ | Cảnh đã gắn | — | — | — |
| **P06** | Đường dẫn nếu Dùng chung | Phạm vi Truyện | Phạm vi Quyển | Đoạn nguồn | Ý nguồn | Hồ sơ liên kết | Sự kiện / mốc | — | — | — |
| **P07** | Đường dẫn nếu Dùng chung | Phạm vi Truyện | Phạm vi Quyển | Neo Dàn ý/Bản văn | Ý liên kết | Hồ sơ liên quan | Arc/cảnh/sự kiện | — | — | — |
| **P08** | — | Kết quả cấp Truyện nếu có | Kết quả cấp Quyển nếu có | Kết quả Doc / đoạn | Kết quả ý khi có nguồn | Kết quả Wiki khi có nguồn | Kết quả cảnh/mốc khi có nguồn | Kết quả / xem nhanh | — | — |
| **P09** | Đường về | Tiến độ Truyện | Tiến độ Quyển | Doc theo phiên / mốc | — | — | — | — | Phiên / mục tiêu | Dữ liệu hoạt động |
| **P10** | — | Công cụ và kiểm tra | Công cụ và kiểm tra | Quay lại nơi gọi | — | — | — | — | Mở P09 khi khả dụng | Các nhóm thiết lập |

P08 ở V1 mở kết quả bản văn đã lưu. P05/P06/P07 có lọc nội bộ riêng. Đích P09 ẩn theo nơi không ghi cá nhân, trong khi các lối **Tiến độ** đã giao vẫn đi từ Truyện/Quyển/Doc. [Bản đồ 16][s16] · [Quyết định C09–C10][s19]

### Ma trận luồng theo thao tác

| Luồng nguồn | Điểm vào → đích | Ngữ cảnh đi cùng | Quay lại / dự phòng |
|---|---|---|---|
| **L01–04 · Mở và viết** | Khởi động → P04 nếu có điểm hợp lệ. P01 → Tạo nháp hoặc danh sách xếp theo Mở gần nhất hoặc P02/P03 → P04 | Truyện/Quyển nếu có, nhánh, Doc, bản và vị trí cục bộ. Kho trống có thể tạo Doc ngoài Truyện | Hỏng neo: cùng bản, đến vị trí hợp lệ. Hỏng đích: dùng thứ tự dự phòng bên dưới. Mở tạm lỗi: Thử lại/Chọn mục khác |
| **L05 · Ghi chỗ cần sửa** | P04 → ghi trong vùng đang viết. Ghi chú có neo mở theo đợt | Doc và vùng chọn nếu gọi từ đoạn. Cho ghi tự do khi chưa có đích | Nhập xong trở về nơi đang viết. Neo phải dẫn về bản/vùng đã ghi |
| **L06 · Tìm–thay trong Doc** | P04 → thanh tìm–thay trong khung | Đúng Doc, bản, vùng và quyền sửa của khung đang thao tác | Đóng thanh trả focus về editor. Một lượt thay hàng loạt hoàn tác cùng lượt |
| **L07 · Tìm ngoài Doc** | P04/P01/P02/P03 hoặc lệnh app → P08 → mở đoạn P04 | Truy vấn, phạm vi, chế độ dấu, ID/bản/neo của kết quả. Tìm mặc định theo bản chính | Khôi phục kết quả và bộ lọc hoặc về đoạn đang viết. Đích chỉ đọc cập nhật lịch sử đọc |
| **L08 · Nhập tệp văn bản rời** | P01 Nhập văn bản → chọn tệp và vị trí → xem trước → mở Doc khi đã giao | Định dạng, Unicode, tên và phạm vi mới. Mốc giao cần chốt | Trả trạng thái từng mục, lỗi có đường thử lại. Phục hồi gói là lệnh riêng |
| **L09–11, L25, L27 · Tổ chức** | P01/P02/P03 → Dời/Sao/Trích dẫn/Tạo chương hoặc sắp mục | Nguồn và đích, loại lệnh, quyền, quan hệ/neo bị chạm, nhánh và dấu mốc nếu có | Giữ vị trí danh sách và chọn mục sau áp dụng. Hiện đường tới đích, tác động và hoàn tác khi có |
| **L12–14, L40 · Xuất và phục hồi** | P04 Xuất văn bản hoặc P01/P02 Quản lý gói → chọn nguồn và đích | Loại đầu ra, phạm vi, revision/mốc gói, tệp, điều kiện ghi đè | Giữ màn xem trước khi lỗi. Báo theo mục, đường Thử lại và mở đúng dữ liệu đã ghi |
| **L15–16, L23 · Ghi và dùng ý** | P04 Ghi ý hoặc P05 → ghi/gắn. P05 → duyệt phần đã chọn → P06 | Nội dung, nơi lưu, nơi dùng và trạng thái ở từng đích. Nguồn đã duyệt | Ghi trả focus về chỗ cũ. Duyệt về đúng thẻ ý, mở được hồ sơ và nguồn |
| **L17–20, L26 · Thế giới và cảnh** | P01/P02/P03 → P06/P07 hoặc P04 → mở nguồn/neo | Phạm vi tạo, vị trí Quyển tùy chọn, Arc, Scene và phần cảnh. Cảnh chưa phân bổ có thể 0 Chapter | Về đúng danh sách/phần cảnh. Nếu mất neo, mở dữ kiện cũ và lệnh Gắn lại |
| **L21 · Tư liệu và ảnh** | P01/P02/P03 Tư liệu → lọc theo vai trò → mở Doc hoặc hồ sơ nguồn | Phạm vi, nguồn dẫn, tài nguyên và nơi nhúng nếu có | Về đúng danh sách. Nguồn ảnh nhúng mở đúng revision khi có |
| **L22 · Xem phiên và mục tiêu** | P01 hoặc tóm tắt theo phạm vi → P09 → mở Doc / ghi chú / mục tiêu theo đợt | Phiên, kỳ xem, trạng thái ghi theo máy và phạm vi | Về đúng bộ lọc. Khi dừng theo dõi, mở lịch sử đã ghi qua P10 |
| **L24, L32–33 · Đổi công cụ** | P02/P03 Công cụ và kiểm tra → chọn mức/nguồn → xem trước → áp dụng | Mức được đặt, mức hiệu lực, cấp nguồn, điều kiện thiếu và vùng công việc đang mở | Nếu còn nhập hoặc lưu lỗi, giữ bản đang sửa. Sau áp dụng, chỉ rõ thay đổi có hiệu lực và công việc còn chờ |
| **L28–30, L38, L41 · Bản dịch và tiến độ** | P04 Phiên bản / P02–P03 Tiến độ → bản hoặc lượt đã ghim | Doc, nhánh, phiên bản/revision, ngôn ngữ, người nhận/đích và quyền sửa | Về đúng khung/chỗ viết. Lần đăng chưa xác định bản có lối gắn mốc riêng |
| **L31, L34–36 · Rà và tra theo mốc** | P02/P03 Cần xử lý, P04 mở căn cứ hoặc P06/P07/P08 tra nâng cao | Lý do, căn cứ, mức đủ nguồn và độ phủ. Chọn rõ vị trí kể, thời gian thế giới hay giới hạn tiết lộ | Về đúng bộ lọc. Nguồn mơ hồ trả trạng thái tương ứng, dẫn tới nơi duyệt hoặc sửa |
| **L37, L39 · Gửi chương và nhận góp ý** | P04/P02/P03 → Chuẩn bị chương → xem trước → xuất → lịch sử | Mốc gửi, phạm vi văn bản, người nhận, ngôn ngữ, nguồn, giới hạn tiết lộ và danh sách mục đã duyệt | Mở lại đúng gói ghim kể cả khi bản chính đổi. Nếu thiếu mốc, cho duyệt đích danh trước khi xuất |
| **L42 · Rẽ nhánh hoặc dòng thời gian phức tạp** | P02/P07 → chọn điểm rẽ hoặc dòng → xem kế thừa → mở đích mới khi đã giao | Nhánh/dòng, điểm rẽ và dữ kiện đủ căn cứ tới mốc | Có lối mở nhánh nguồn. Mốc mơ hồ cần xem lại trước khi áp |
| **L43 · Nhập dữ liệu cấu trúc theo lô** | Quản lý dữ liệu → chọn tệp → ánh xạ → xem trước và nhập khi đã giao | Loại dữ liệu, phạm vi đích, ánh xạ mã và liên kết còn thiếu | Báo kết quả từng mục, mở đích đã nhập. Thử lại theo hợp đồng tránh nhân đôi |
| **L44 · Ghi ý hoặc đọc nhanh trên mobile** | Companion → Ghi ý, mở Doc đọc hoặc tra Wiki theo phạm vi giao | Đích lưu, Truyện/Quyển, chỗ đọc và trạng thái chuyển dữ liệu nếu có | Bố cục một đích. Khi quay desktop, mở đúng mục đã trở nên khả dụng |

**Thứ tự mở cần dùng thống nhất trong menu và phím tắt**

1. **Mở** dùng bản chính của nhánh. Nếu chưa chọn bản chính, dùng bản mới nhất trong nhánh.
2. **Viết tiếp trong một Doc** dùng bản làm việc từ điểm cục bộ hợp lệ. Thiếu hoặc hỏng đích dùng lối Mở. Nếu chỉ thiếu neo vị trí, giữ bản đã chọn và đặt con trỏ ở vị trí hợp lệ theo hợp đồng.
3. **Viết tiếp cấp không gian** ưu tiên Doc/lượt lưu hợp lệ gần nhất, rồi Doc ở khung chính, rồi về P01 nếu chưa có Doc hợp lệ. Nếu chỉ có lịch sử đọc, dùng đường dự phòng.
4. **Mở bản được dẫn/đã gửi/đã đăng** dùng ID và revision/mốc gắn với kết quả hoặc lần công bố. Chỗ đọc của mốc đó đi vào lịch sử đọc. Đổi bản chính đã xác nhận chỉ cập nhật điểm của Doc theo đặc tả.
5. **Quay lại** phân ba cấp: về trang gọi kèm bộ lọc và cuộn, quay lại trong khung kèm nội dung và neo đọc, trở lại vùng viết kèm bản đang làm và vị trí. Hiển thị breadcrumb theo vị trí tổ chức hiện tại sau khi dời mục. [Đặc tả 09 · Đích mở][s09open] · [Bản đồ 16][s16] · [Ma trận L01/L07/L28][mx]

## 5. Thanh điều hướng, thanh công cụ và cửa sổ nhanh

### Đặt lệnh theo chiều sâu thao tác

| Vùng | Hiện trước | Mở khi cần | Quy tắc |
|---|---|---|---|
| **Thanh cấp app** | Thư viện, Tìm kiếm, Trở lại vùng viết, Cài đặt | Trợ giúp và thông tin bản trong Cài đặt. Ô Sao lưu mở Kho và sao lưu | Biểu tượng có tên. Ở dạng thu gọn có lối mở bằng bàn phím. Dấu hiệu đang ở trang nào tách khỏi dấu hiệu có Doc đang viết |
| **Đầu P01–P03** | Tên phạm vi, Viết tiếp hoặc Tạo nháp theo trạng thái, lối vào danh sách | Tạo Truyện/Quyển/Chương, sắp xếp, chuyển dạng xem, xuất/phục hồi và cấu hình phạm vi | Tạo nháp là một lệnh rõ. Không gộp với tạo Chương hoặc tạo Truyện |
| **Đầu P04** | Tên Doc, phạm vi, bản nếu cần phân biệt, Tìm trong tài liệu, Chế độ viết và menu | Chi tiết, mở gần đây/chuyển chương, lịch sử, tùy chọn font/dòng/lề hiển thị, xuất | Bản đang đọc/đang sửa có nhãn riêng. Nút Cài đặt giao diện không đổi thiết lập nghiệp vụ |
| **Thanh định dạng P04** | Hoàn tác/làm lại, kiểu đoạn, đậm/nghiêng và dấu phân cảnh hoặc mục Chèn | Gạch chân/gạch ngang, xóa định dạng, danh sách, trích dẫn, liên kết, ký hiệu, bảng/ảnh theo phạm vi | Định dạng thuộc vùng chọn ở khung có quyền sửa. Hiện trạng thái đang áp dụng cho vùng chọn |
| **Thanh định dạng nổi** | Nhóm nhỏ cho vùng chọn | Lệnh ghi chú, tạo liên kết hoặc gắn cảnh khi mô-đun mở khóa | Menu và phím tắt gọi cùng lệnh. Giữ vùng chọn khi gọi. Tránh che đoạn đang có focus |
| **Cột công cụ P04** | Mục lục theo tiêu đề, có thể đổi sang cảnh khi có. Nút công cụ ở cạnh vùng viết | Ghi chú, Ý tưởng, Wiki, Dàn ý/Timeline, Thống kê và Cần xử lý theo chức năng đã giao | Có thể thu gọn toàn cột. Khung phụ nhận Đọc nhanh chỉ một nơi. Dành đường mở trang đầy đủ |
| **Chân Studio** | Trạng thái lưu trên máy, số đếm có đơn vị khi đã giao | Chi tiết lần lưu, trạng thái sao lưu/chỉ mục và đếm theo phạm vi | Giữ lỗi lưu và quyền sửa nhìn thấy ở mọi chế độ. Thông tin nền hiện ở đúng nơi cần sử dụng |
| **Đầu P05–P09** | Phạm vi, tìm/lọc tại trang, kiểu xem nếu có. Tác vụ chính của trang | Bộ lọc sâu, rà theo cụm, thao tác lô hoặc lệnh đổi cấu hình | Tách lệnh áp cho một mục và lệnh áp cho các mục đã chọn. Nêu số mục trước thao tác lô |
| **Menu ngữ cảnh dòng** | Mở/Viết tiếp theo loại, Đổi tên, Dời hoặc Sao chép | Tạo Chương từ nháp, Xem nguồn, Lịch sử, Lưu trữ/Khôi phục, trích dẫn | Tên lệnh nêu kết quả. Kéo thả và bàn phím gọi cùng thao tác nghiệp vụ khi chức năng có |

**Phím tắt Windows đề xuất để thử.** `Ctrl+N` Tạo nháp, `Ctrl+S` lưu đúng đích, `Ctrl+F` tìm ở nơi nhận focus, `Ctrl+H` tìm–thay ở Studio, `Ctrl+Shift+F` tìm toàn kho khi có, `Ctrl+Z`/`Ctrl+Y` hoàn tác/làm lại, `F6` đi qua các vùng, `Esc` đóng lớp trên cùng hoặc thoát tập trung khi ở vùng viết. Định dạng quen thuộc thử `Ctrl+B`/`Ctrl+I`. Nút gọi và phím tắt dùng cùng điều kiện hiển thị/quyền. Ưu tiên phím mà IME đang xử lý, nhất là Enter, Escape, phím mũi tên và AltGr. Ghi ý nhanh có thể gán tại P10 sau khi nghiệm thu cùng Telex/VNI. [Yêu cầu 03][s03] · [Ngôn ngữ 04][s04]

### Cửa sổ nhanh và dạng mở phù hợp

| Tác vụ | Dạng giao diện | Trường cần nhìn thấy và hành vi |
|---|---|---|
| **Tạo nháp** | Lệnh mở P04 ngay | Doc mới có tên mặc định có thể sửa. Quyền, lưu và ngữ cảnh theo nơi gọi |
| **Ghi ý nhanh** | Khung nổi nhỏ có ô nhập | Nội dung trước, nơi lưu/gắn là tùy chọn. Ghi xong trả focus về vùng gọi |
| **Mở gần đây / Chuyển Chương** | Danh sách nổi có tìm/lọc nhanh | Ghi loại Chương/Doc, phạm vi, bản hoặc trạng thái quyền nếu cần. Phân biệt **Mở** với **Viết tiếp** |
| **Tìm nhanh toàn kho** | Khung nổi của P08, mở toàn trang | Ghi phạm vi, nhóm kết quả và đang cập nhật. Giữ truy vấn khi mở toàn trang |
| **Tìm–thay** | Thanh trong khung P04 | Truy vấn, chuỗi thay, đích, số khớp, trước/sau. Thay tất cả xác định số mục và có hoàn tác |
| **Thuật ngữ / Ký hiệu / Định dạng** | Menu hoặc cửa sổ neo theo nút/vùng chọn | Tên, biểu diễn, bản/ngôn ngữ nếu liên quan. Chuyển hồ sơ trùng tên sang chọn đúng nguồn |
| **Mở nguồn/cảnh/ý** | Xem nhanh chỉ đọc hoặc khung phụ | Tên, nguồn, bản, đoạn và lối mở chi tiết. Dùng lịch sử đọc của đúng khung |
| **Chi tiết Doc** | Khung kiểm tra hoặc trang con | Vai trò, vị trí, ngôn ngữ, phiên bản và các lệnh có quyền |
| **Sao / Dời / Liên kết trích dẫn** | Dialog theo lệnh | Chọn nguồn và đích, hiện phần sẽ giữ ID hay tạo bản sao, liên kết bị chạm và lựa chọn áp dụng |
| **Tạo Chương / Phân bổ cảnh** | Dialog theo đối tượng | Đích ngoài Quyển hoặc Quyển, vùng văn bản nếu phân bổ, phần còn lại và việc cần gắn lại |
| **Dời nhóm / Chia / Gộp** | Xem trước nhiều bước khi có tác động | Nêu thứ tự trước/sau, các neo/đối tượng thực sự bị tác động và đường Hoàn tác |
| **Chọn mốc / đổi bản chính / phục hồi revision** | Danh sách mốc, thêm xác nhận khi áp dụng | Hiện nhánh, Doc, phiên bản, mốc nguồn và quan hệ giữa lịch sử với điểm Viết tiếp |
| **Công cụ và kiểm tra** | Trang theo Truyện/Quyển, có xem trước | Mức được đặt, mức hiệu lực, nguồn, phần thiếu, tác vụ bị đổi và lựa chọn phạm vi rà |
| **Lỗi lưu / xung đột quyền sửa** | Trạng thái gần editor và dialog khi cần quyết định | Giữ phần đang sửa. Có Thử lại, xem chi tiết, quyết định an toàn với đúng bản đích |
| **Lần đăng và gói chia sẻ** | Dialog cho lần ghi nhỏ, luồng nhiều bước cho gói | Chương, mốc, đích, ngày, ngôn ngữ và quyền. Gói hiển thị nội dung cuối trước xuất |
| **Nhập, xuất, phục hồi** | Hộp chọn tệp/thư mục native và màn xem trước của Lilikan | Phân biệt tệp văn bản, gói dự án, gói ngữ cảnh và phạm vi. Cho quay về hoặc xem kết quả từng mục |
| **Cửa sổ đọc/đối chiếu riêng** | Cửa sổ native sau V1 | Tên Doc, mốc và trạng thái đọc/sửa luôn thấy. Dùng cùng quy tắc một quyền sửa trên mỗi không gian sáng tác |
| **Xem và khôi phục bố cục** | Cài đặt hoặc menu ngắn trong P04 | Xem trước theme, cỡ chữ, kiểu giấy, chiều rộng. Hoàn nguyên về mặc định. Tùy chọn lưu trên máy |

Cửa sổ nổi có thể đóng mà vẫn giữ ngữ cảnh ở nơi gọi. Dialog xác nhận quản lý focus, có tên và nút hủy rõ. Sau khi đóng, trả focus về điểm gọi còn hợp lệ hoặc hành động hợp lý kế tiếp. Tác vụ nền chạy lâu có trạng thái tách khỏi hội thoại, với lối xem chi tiết và Thử lại nếu phù hợp. [Điều hướng 16][s16] · [APG Dialog][ux4]

## 6. Bố cục cửa sổ và vùng soạn thảo

### Bố cục theo công việc

| Mẫu cửa sổ | Cột ngoài | Vùng chính | Khung chi tiết / chân |
|---|---|---|---|
| **Thư viện P01** | Điều hướng cấp app và danh sách con khi mở | Viết tiếp và Tạo nháp nhìn thấy trước danh sách Truyện. Lưới hoặc danh sách làm vùng duyệt chính | Trạng thái phục hồi hoặc sao lưu chỉ hiện khi liên quan. Tóm tắt Hành trình theo lựa chọn |
| **Truyện / Quyển P02–P03** | Điều hướng cha/con, lối tới danh sách riêng | Tiêu đề và tác vụ chính. Quyển/Bản thảo/Chương theo danh sách có đích. Nút công cụ theo phạm vi | Chi tiết hoặc xem ảnh hưởng ở cạnh danh sách khi cần. Duy trì vị trí danh sách khi đóng khung |
| **Studio P04** | Điều hướng cấp app hoặc phần thu gọn. Mục lục mở theo yêu cầu | Một khung viết ở giữa, có tên và ngữ cảnh gọn. Có chỗ cho thanh định dạng và trạng thái | Cột công cụ bên phải. Khung phụ từ đợt sau. Thanh dưới nêu lưu và bộ đếm khi có |
| **Danh sách và chi tiết P05–P08** | Phạm vi và bộ lọc theo chức năng | Danh sách có điều hướng bằng phím và kết quả rõ ràng | Chi tiết bên cạnh trên màn rộng, chi tiết thay danh sách trên màn hẹp. Quay lại chọn đúng dòng |
| **Hành trình / Cài đặt P09–P10** | Kỳ xem/phạm vi hoặc nhóm thiết lập | Trình bày từ tổng quan đến mục cụ thể. Hàng thiết lập có giá trị hiện tại | Thông tin nguồn/độ phủ mở theo yêu cầu. Hộp xác nhận khi đổi dữ liệu |

**Giá trị thử trên Windows, đo theo vùng nội dung đã quy đổi DPI.** Trên vùng làm việc rộng khoảng **1.180 px trở lên**, thử giữ khung văn bản chính rộng tối thiểu 560 px và khung tham chiếu 320 px khi mở cạnh nhau. Tỷ lệ ban đầu **60:40** tính trên phần còn lại sau khi trừ thanh điều hướng, công cụ và khe chia. Cho chỉnh tỷ lệ khi cả hai vẫn đủ chỗ. Ở **840–1.179 px**, thu gọn rail, mở chi tiết theo lớp hoặc chuyển khung thành tab nếu chữ bị bó. Dưới **840 px**, ưu tiên một đích nhìn thấy, bỏ cột cố định và trả về đúng vị trí khi đóng. Ngưỡng chuyển do chất lượng đọc và thao tác quyết định sau thử DPI 100/125/150/200%, phông lớn và nhãn Việt–Anh. Timeline dạng lưới có thể cuộn ngang trong chính vùng Timeline.

| Vùng P04 | Hành vi cần có |
|---|---|
| **Đầu văn bản** | Tên Doc, Truyện/Quyển nếu có, hiển thị bản khi có nhiều đích mở, lối quay về. Trường Chương chỉ hiện khi có quan hệ Chương |
| **Mục lục** | Mở tiêu đề hoặc dấu phân cảnh có thật. Cảnh neo chỉ xuất hiện khi chức năng và nguồn khả dụng. Nhảy tới đoạn mà vẫn có lối về |
| **Vùng viết** | Mặc định văn bản cuộn dọc, canh giữa. Cỡ chữ thử 17–18 px, giãn dòng 1,65–1,8, chiều rộng cơ sở khoảng 620–740 px tùy phông và nội dung. Tùy chọn hẹp/vừa/rộng và thử khoảng 65–75 ký tự một dòng với văn xuôi Latin. Người dùng có thể tăng chữ riêng với mức phóng đại UI |
| **Định dạng và chèn** | Kiểu đoạn, chữ đậm/nghiêng/gạch, danh sách, trích dẫn, liên kết, dấu phân cảnh và ký hiệu Unicode. Bảng/ảnh trong phạm vi 03/09. Giữ cách xuống dòng chủ ý của thơ, thư, thoại, ký hiệu và bảng |
| **Chọn và sửa** | Undo/redo, dán văn bản thuần hoặc giữ định dạng hỗ trợ, tìm–thay đúng đích. Các thao tác giữ nguyên Unicode gốc và neo còn ánh xạ. Lệnh thay hàng loạt xác định phạm vi và trả được một lượt hoàn tác |
| **Phản hồi trong lúc viết** | Đang lưu, Đã lưu trên máy, Chưa lưu được. Số tiếng/ký tự/từ ước tính theo quy tắc được giao. Công cụ phân tích sâu ở bảng chi tiết, nêu nguồn và độ phủ, bật theo nhu cầu |
| **Giấy và khoảng trắng** | Cuộn dọc là mẫu V1. Giấy kẻ và hai trang/hai cột của cùng Doc là preset thị giác thử sau khi kiểm editor. Giữ bản văn, con trỏ, vùng chọn và dòng chủ ý khi đổi. Hiển thị số trang chỉ khi có cách phân trang tương ứng |
| **Chỉ đọc / tham chiếu** | Còn tìm, điều hướng, sao chép theo quyền. Khóa sửa có nhãn. Khi nguồn đủ quyền, có lệnh Mở ở trang đầy đủ hoặc Chuyển quyền sửa |
| **Khung phụ và đối chiếu** | Trước tiên thêm một khung phụ. Hai khung có tiêu đề, ngôn ngữ, phiên bản/mốc, khóa và lịch sử riêng. Hỗ trợ đổi vị trí mà không đổi bản đang có quyền sửa. Tối đa một khung nhận mở nhanh. Thêm khung thứ ba sau khi qua ca thử đủ rộng |
| **Quyền sửa và lỗi** | Một quyền sửa trên mỗi không gian sáng tác, kể cả qua cửa sổ. Chốt đầu vào IME và ghi bền khi cần trước đổi quyền, thay đích hoặc đóng/ẩn khung. Khi lỗi, giữ phần đang sửa để xử lý. Kết quả thay đổi không nhảy sang bản tham chiếu |

### Chế độ tập trung

Bốn chế độ kế thừa ý tưởng của Altair. Nhãn bên dưới là phương án tiếng Việt cho Lilikan. Chế độ lưu theo máy/phiên và có thể phục hồi khi trở lại Studio.

| Chế độ | Điều hướng cấp app | Thanh viết, công cụ và vùng chữ | Đường trở lại |
|---|---|---|---|
| **Bình thường** | Hiện theo chiều rộng | Vùng chữ, công cụ khả dụng, trạng thái lưu. Khung phụ tùy mốc và lựa chọn | Nút Chế độ viết |
| **Đơn giản** | Giữ lối Thư viện, tìm và menu gọn | Thu cột công cụ. Giữ thanh định dạng gọn và lối Mở công cụ | Nút Chế độ viết hoặc phím đã gán |
| **Tập trung 1 · Có công cụ** | Thu điều hướng chung và phần thông tin ngoài việc viết | Ưu tiên vùng chữ, giữ thanh công cụ viết theo lựa chọn. Khung phụ đã mở có thể thu gọn | Nút Thoát tập trung và Esc khi không có lớp trên |
| **Tập trung 2 · Chỉ vùng viết** | Thu gọn tối đa | Vùng chữ, trạng thái lưu/lỗi gọn, lối mở tạm công cụ khi cần | Nút Thoát tập trung và Esc khi không có lớp trên |

Đổi chế độ giữ Doc, revision, vị trí cuộn, con trỏ, vùng chọn và chỗ đọc của khung đang dùng. **Chỉ đọc**, **kiểu giấy**, **số khung** và **chế độ tập trung** là bốn lựa chọn độc lập. Việc ẩn công cụ không đổi mức mô-đun, lịch sử hay policy. Có thể trì hoãn chỉ dẫn không gấp. Lỗi ghi, mất quyền và bước xác nhận bắt buộc xuất hiện ngay khi tác vụ bị ảnh hưởng. [Yêu cầu ED-01–08][s03] · [Hợp đồng 09][s09] · [Mẫu Altair][alt]

## 7. Kiểu xem theo trang

Các chuyển đổi kiểu xem giữ ID chọn và bộ lọc phù hợp. Cột trạng thái hoặc bộ lọc chuyên sâu chỉ xuất hiện khi có nguồn. Giá trị trình bày mặc định thuộc thiết lập máy.

| Khu vực | Kiểu xem mở trước | Kiểu xem theo nhu cầu | Khi nào hữu ích |
|---|---|---|---|
| **Thư viện · Truyện** | Lưới bìa gọn hoặc danh sách nếu đã chọn | Danh sách có cột tên, nháp và lần sửa | Lưới để nhận diện tác phẩm, danh sách để quản lý nhiều Truyện |
| **Bản thảo / Chương / Tư liệu** | Danh sách thứ tự viết/kể hoặc vai trò | Bảng cột, nhóm theo Quyển/loại, chọn nhiều mục khi giao | Tổ chức và xem trước dời. Sắp A–Z trong bản thảo và tư liệu không tự đổi thứ tự kể |
| **Ý tưởng** | Danh sách có tag và nơi lưu | Thẻ ngắn, duyệt từng ý, nhóm theo vòng đời hoặc nơi dùng | Ghi rời, chọn ý để dùng hoặc quản lý ý đã xếp nhiều nơi |
| **Wiki** | Danh sách và hồ sơ | Bảng thuộc tính, nhóm theo loại, tra tại mốc, người biết và tiết lộ | Cần truy nhanh tên/bí danh hoặc kiểm dữ kiện theo nguồn. Đồ thị quan hệ để thử sau nếu có mục đích tra rõ |
| **Timeline** | Danh sách thứ tự kể và Chưa phân bổ | Làn theo POV/tuyến, dòng thế giới, xem liên quan theo chủ thể, mốc thử/chốt | Phân biệt việc đã xảy ra, cách kể và phần đã biết. Nhãn trục hiện cả khi đổi chế độ xem |
| **Tìm kiếm** | Nhóm kết quả theo nguồn, đoạn trích | Xem nhanh bên cạnh, bộ lọc nâng cao, mở đủ nguồn đi kèm mốc | Tra ngắn để viết tiếp hoặc điều tra sâu theo phạm vi |
| **Studio** | Một Doc cuộn dọc | Đọc lại, giấy kẻ/hai trang thử, Doc cạnh tham chiếu, đối chiếu hai bản | Tập trung khi viết và tra không rời ngữ cảnh. Hai trang có cùng đích sửa |
| **Tiến độ / Phiên bản** | Bảng theo Chương, tab lịch sử | Theo đích/ngôn ngữ, bản đã gửi, cần rà, lịch khi có | Đăng kỳ, sửa khác bản công bố, dịch, gửi đọc thử |
| **Hành trình** | Danh sách phiên và cột mốc | Tổng quan tuần/tháng, xu hướng và mục tiêu khi bật | Đọc nhịp làm việc. Ghi rõ ngày, giờ và khoảng chưa đo |

Đổi thứ tự ở **thứ tự kể** chỉ tác động vị trí kể theo lệnh. Đổi mốc ở **dòng thế giới** có trạng thái thử rồi chốt. Tra **phần đã biết/đã lộ** dùng vị trí chính xác và người nhận. Nếu cảnh qua hai chương, neo đoạn hoặc phần cảnh đã xác nhận có thể đặt điểm lộ giữa chương. Khi thiếu mốc đáng tin cậy, gói thủ công chỉ dùng mục được tác giả duyệt đích danh. [Quyết định M02–M04/C08][s19] · [Trường DLK-08–12][s10]

## 8. Theme, chữ và ngôn ngữ ứng dụng

### Theme đề xuất

| Lựa chọn | Nền app / mặt viết / chữ chính / màu nhấn | Hành vi |
|---|---|---|
| **Theo hệ thống** | Chọn bộ Sáng hoặc Tối theo hệ điều hành | Mặc định thử. Đổi theme giữ vị trí và vùng chọn |
| **Sáng** | `#F3F5F2` / `#FFFFFF` / `#20302A` / `#325F4B` | Nền trung tính cho danh sách và thiết lập. Giữ viền và tên trạng thái dễ thấy |
| **Giấy ấm** | `#F4EFE3` / `#FFFAEE` / `#2C332A` / `#3C624F` | Preset lấy cảm hứng từ Altair cho vùng viết. Hạn chế họa tiết sau chữ, đường kẻ chỉ khi người dùng chọn |
| **Tối** | `#19231F` / `#232F28` / `#E7EFE8` / `#ABD2B8` | Giữ phân cấp nền, chữ, vùng chọn và focus. Tránh dùng màu trạng thái một mình |
| **Tương phản Windows** | Màu hệ thống cho nền, chữ, liên kết, chọn và focus | Kiểm chế độ tương phản của Windows và hỗ trợ bằng phím. Dùng màu hệ thống cho toàn bộ điều khiển quan trọng |

Các mã màu là điểm bắt đầu cho mẫu thử. Chạy kiểm tương phản cho chữ thường **4,5:1** và biên điều khiển quan trọng **3:1** với màu kề, kiểm hiển thị focus trong popup/khung nổi. Lỗi, khóa, bản chính và mốc đã đăng dùng chữ hoặc biểu tượng có tên kèm màu. Bộ token dùng chung cho nền, mặt giấy, chữ, đường viền, focus, vùng chọn và trạng thái. UI ưu tiên phông hệ thống như Segoe UI. Vùng viết thử Serif/Sans/Hệ thống, phông dự phòng đủ glyph tiếng Việt và hệ chữ xen kẽ. Dùng font từ máy hoặc font đóng gói đủ quyền khi phát hành. [W3C · WCAG][ux3] · [Microsoft · Contrast themes][ux5] · [Altair][alt]

### Ngôn ngữ và thiết lập độc lập

| Tùy chọn | Nơi chỉnh | Phạm vi và hành vi |
|---|---|---|
| **Ngôn ngữ giao diện** | P10 · Giao diện | V1 có **Tiếng Việt / English** cho menu, form, lỗi, thông báo, trợ giúp và nhãn bàn phím. Mặc định thử theo hệ thống nếu là Việt–Anh, đường dự phòng tiếng Anh |
| **Vùng và múi giờ hiển thị** | P10 · Giao diện | Định dạng ngày, số, đơn vị và giờ. Vùng hiển thị không sửa chữ hoặc ngày do tác giả nhập |
| **Ngôn ngữ Doc và đoạn** | P04.1 hoặc Phiên bản & bản dịch | Dùng BCP 47. Khung theo Doc đang mở. Ngôn ngữ đoạn hiển thị khi tính năng đã giao. Kho và đầu ra giữ dấu, hướng chữ và xuống dòng có chủ ý |
| **Quy ước biên tập và từ điển** | P10 · Soạn thảo cho mặc định, P04 hoặc phạm vi tác phẩm khi chức năng mở | Kiểu ngoặc/dấu câu, chính tả và từ riêng có ngữ cảnh. Smart Quotes hoặc tự chèn đổi được, thử hoàn tác. Giữ cách viết tên đã duyệt trong Wiki |
| **Bản gốc, bản dịch và ngôn ngữ đích** | P04.3 hoặc P02/P03 · Phiên bản & bản dịch | Bản dịch là Doc riêng với mốc nguồn. Đổi tiếng giao diện không đổi ngôn ngữ tài liệu, bản nguồn hoặc lần đăng |

Theo 04, bộ mẫu kiểm toàn vẹn V1 gồm Việt, Anh, Tây Ban Nha Mỹ Latinh, Bồ Đào Nha Brazil, Indonesia, Pháp, Đức, Nhật, Hàn và Trung giản thể trong phạm vi editor giao. Giao diện các ngôn ngữ ngoài Việt–Anh theo đợt có nghiệm thu. Kiểm nhãn dài, phông theo hệ chữ, tương tác với bộ gõ, chuỗi Unicode tổ hợp, chữ trộn hướng, tìm có dấu/không dấu và xuất Markdown. Nếu đếm tiếng Việt theo khoảng trắng, nhãn ghi **Số tiếng**. Dùng **Số từ** khi có cách phân tách phù hợp đã kiểm. [Ngôn ngữ 04][s04] · [Yêu cầu ED-10][s03] · [Nền tảng 12][s12]

## 9. Ma trận khả dụng và trạng thái giao diện

Quyết định hiển thị dựa trên **bản app → mức hiệu lực tại phạm vi thực thi → nguồn và quyền → trạng thái thao tác → tùy chọn hiển thị**. Mặc định Thư viện dùng cho Truyện mới. Truyện hiện có dùng bộ đã nhận và giá trị tự đặt. Quyển kế thừa từng khóa và được ghi đè khi chức năng có. Phần tùy chọn máy như theme, rail, bố cục và theo dõi cá nhân có nơi chỉnh riêng.

| Ca | Điểm vào và trạng thái cần thấy | Hành vi cần giữ |
|---|---|---|
| **Tối giản / kho trống** | P01 Tạo nháp → P04. Nhóm công cụ chưa giao hoặc đã tắt thu khỏi đường viết chính | Viết, lưu, tìm–thay trong Doc và phục hồi theo phần nền hoạt động |
| **Truyện tắt Timeline, Quyển bật** | P02 Công cụ và kiểm tra hiện Tắt ở Truyện. P03 hiện mức hiệu lực và “Đặt riêng tại Quyển” | Tạo và duyệt cảnh dự kiến theo phạm vi Quyển. Truyện cha vẫn mở được nguồn theo quyền |
| **Quyển tắt Wiki, Doc có liên kết hợp lệ** | Điểm tạo/sửa Wiki thu gọn. Liên kết trong Doc hiện đọc nguồn đã ghi nếu có quyền | Có thể mở căn cứ cũ và quay lại. Lệnh sửa ở nguồn kiểm quyền và mức tại nơi ghi |
| **Tắt tìm toàn kho** | Lối P08 theo phạm vi đã tắt rút khỏi điều hướng. Nêu lý do nếu người dùng đến từ lệnh cũ | Tìm–thay trong Doc và lọc Ý tưởng/Wiki/Timeline còn theo khả năng |
| **Ẩn cột hoặc bật tập trung** | Có nút mở lại, phản hồi lưu/lỗi ở vùng nhìn thấy | Mức hiệu lực mô-đun và khóa sửa giữ theo quy tắc. Ẩn khung đang sửa áp đúng biên ghi |
| **Wiki Cơ bản, Timeline tắt** | Hồ sơ, bí danh, quan hệ còn dùng theo phạm vi. Phép tra ở mốc thế giới hiện Thiếu nguồn khi cần | Tạo Wiki với 0 Chương. Không bắt dựng Timeline trước |
| **Nâng cao được chọn, nguồn chưa đủ** | Công cụ và kiểm tra hiện mức đã chọn, mức hiệu lực của lệnh và nguồn thiếu | Phần cơ bản vẫn khả dụng khi đủ điều kiện. Cần xử lý phân biệt Thiếu nguồn, Chưa rà, Đang rà và Có vấn đề |
| **Bật Nâng cao cho kho đã có dữ liệu** | Xem trước phạm vi, quy tắc và độ phủ. Chọn rà dần, rà phạm vi chọn hoặc chỉ thay đổi mới theo bản giao | Studio sẵn sàng trước việc rà nền. Kết quả có mốc và căn cứ. Thay đổi nguồn đưa phần liên quan về trạng thái rà thích hợp |
| **Tắt ghi hoạt động cá nhân** | Ẩn đường P09 khi phạm vi không theo dõi. P10 còn lối xem dữ liệu cũ | Lưu, Viết tiếp, sao lưu, tiến độ và lần đăng giữ vòng đời riêng. Khoảng tắt là chưa đo |
| **Mất quyền, chỉ đọc hoặc nguồn đã ẩn** | Nêu quyền sửa của khung. Liên kết và tìm kiếm hiển thị theo quyền thực tế | Hiện lệnh đọc hợp lệ. Khi không được thấy nguồn, bảo toàn giới hạn cả trong gợi ý, đoạn trích và thống kê |
| **Đã đăng nhưng có bản đang sửa** | Nhãn hai đích chỉ rõ phiên bản/ngôn ngữ/kênh. Có lối mở bản đã đăng | Dời vị trí kể giữ mốc công bố. Lệnh thật sự thay bản công bố dùng xác nhận theo lõi |
| **Sau khôi phục hoặc chuyển máy** | Cấu hình nghiệp vụ trong gói xác định mức. Máy đích dùng theme, bố cục, Viết tiếp và lịch sử cục bộ hợp lệ của máy | Dùng đường dự phòng khi chưa có điểm cục bộ. Tải chẩn đoán, sao lưu và chỉ mục theo trạng thái thật của máy đích |

Ở Công cụ và kiểm tra, tách ba nhóm **Bật/tắt công cụ**, **Quy tắc rà tùy chọn** và **Độ phủ**. Quy tắc tùy chọn diễn giải `OFF` (Tắt), `RECORD` (Ghi nhận), `WARN` (Cảnh báo), `CONFIRM` (Yêu cầu xác nhận) trong đúng phạm vi. Quy tắc bảo vệ dữ liệu, quyền sửa và thay bản công bố có hiệu lực theo lệnh nghiệp vụ. Bộ preset **Viết tự do / Lập kế hoạch / Kết hợp** cho xem trước các thay đổi rồi áp theo quyền ở Truyện/Quyển. Nhãn gợi ý có lối đóng hoặc để sau theo đặc tả. [Cấu hình 17][s17] · [Hồ sơ sáng tác 18][s18] · [Quyết định 19][s19] · [Tổ hợp TH01–TH21][mx]

| Trạng thái | Vị trí và hành động |
|---|---|
| **Rỗng hợp lệ** | Tại danh sách. Cho Tạo nháp, tạo hồ sơ/cảnh hoặc đổi bộ lọc. Truyện/Quyển không bắt có Chương |
| **Đang tải / không có kết quả** | Trong vùng kết quả. Phân biệt đang tải, đã tìm xong không có mục và chỉ mục mới đang cập nhật. Có lối đổi phạm vi/xóa lọc |
| **Đang ghi / Đã lưu trên máy / Chưa lưu được** | Gần vùng đang sửa. Giữ phần nhập. Nút Thử lại và chi tiết chỉ hiện khi liên quan |
| **Sao lưu** | P10.4 và thông báo theo phạm vi. Nêu gói hoàn chỉnh gần nhất, phạm vi và mốc được bảo vệ, việc đang chờ hoặc lỗi |
| **Chỉ đọc / đang sửa ở khung khác** | Ở tiêu đề khung, có lý do và đường Chuyển quyền sửa nếu được phép |
| **Thiếu căn cứ / Cần gắn lại** | Ở liên kết, Timeline hoặc Cần xử lý. Có lối xem nguồn từng có và xử lý đúng đối tượng |
| **Chưa đo / đã ghi 0** | Ở P09 hoặc phần tổng hợp. Chưa đo đi kèm kỳ và phạm vi. Số 0 chỉ xuất hiện khi có dữ liệu đủ để kết luận |
| **Cảnh báo ảnh hưởng** | Trên bước xem trước. Sắp theo tác động thực tế và căn cứ. Ca ít phụ thuộc có thao tác nhanh. Ca nhiều quan hệ đưa vị trí, mốc, hậu quả và lựa chọn áp dụng/hoàn tác |

## 10. Thứ tự dựng màn hình và nghiệm thu

1. **Dựng vỏ nền** với kho trống, nháp rời, Truyện có Chương ngoài Quyển, Quyển có Chương và một Doc có mốc Viết tiếp. Dựng P01–P04, P08 và P10, các trạng thái rỗng/ghi/lỗi/khóa, Windows Việt–Anh và giao diện tương phản.
2. **Nối đường viết, tìm và về**. Chạy chuỗi khởi động, viết, lưu, khởi động lại, tìm chữ và quay lại trước khi mở nhiều công cụ. Nghiệm thu với bản thảo có dấu và nội dung xen hệ chữ, ở màn hẹp/phóng to.
3. **Nối công cụ theo phạm vi**. Thêm P05–P07 với Truyện/Quyển 0 Chương, một nguồn Dùng chung và ca Truyện tắt/Quyển bật. Thử cấu hình chỉ dùng các mô-đun đã giao.
4. **Mở khung phụ, tiến độ và đối chiếu** khi đầy đủ đích/mốc và quyền. Dùng cùng lối đọc/sửa và bộ mẫu đã giữ vị trí, điểm Viết tiếp và lịch sử.
5. **Kiểm ca hiếm có hậu quả cao** khi tính năng tương ứng sẵn sàng. Gồm dời nhóm có neo, rà nền kho lớn, phục hồi nhiều Truyện và gói có giới hạn tiết lộ. Dùng tần suất quan sát thực tế để chỉnh vị trí lệnh sau thử nghiệm.

| Ca kiểm | Dữ liệu/tình huống | Tiêu chí đạt và cách đo |
|---|---|---|
| **Vào viết không có dự án** · L02, KT02 | Kho trống. Tác giả có một câu cần ghi | Từ thao tác Tạo nháp vào vùng gõ. Lưu được khi chưa có Truyện, Quyển, tag hay Chương. Đo SD-01/07 |
| **Bản chính và bản đang viết** · L01/L28, RS-03 | v3 bản chính, v5 đang viết, v3.2 từng gửi | Mở thường v3, Viết tiếp v5 với neo hợp lệ, gói mở v3.2. Neo hỏng giữ v5. Đích hỏng đi theo dự phòng. Đo SD-02/09 |
| **Tìm rồi về đúng đoạn** · L06–07, KT04 | Truyện dài, tên gần nhau, dấu tổ hợp. Studio đang sửa | P08 mở đúng bản/đoạn theo phạm vi. Quay lại giữ truy vấn, vùng viết và focus. Tắt P08 vẫn Ctrl+F trong Doc. Đo TT-01/02/03/12, SD-07 |
| **Lưu khi lỗi hoặc đang dùng IME** · L04/L13, KT03 | Telex/VNI và IME đang tổ hợp. Mô phỏng lỗi ghi khi đổi khung hoặc thoát | Giữ phần đang sửa. “Đã lưu” chỉ sau mốc bền. Lệnh đóng/chuyển quyền xử lý đúng. Đo DL-03/04/09, HP-02 |
| **Điều hướng chỉ bằng bàn phím** | Việt/Anh, 150–200% DPI, bảng rộng và chọn mục | Tạo nháp, chuyển vùng, mở menu, popup và dialog bằng phím. Nhìn được focus, Esc xử lý đúng lớp, thoát trở lại nút gọi |
| **Đổi tập trung và kiểu xem** | Có vùng chọn, đang tra nguồn hoặc khung tham chiếu | Đổi Bình thường, Đơn giản, Tập trung 1 và Tập trung 2 theo bản giao rồi về đúng vị trí. Hai trang giấy giữ cùng Doc và phạm vi sửa. Báo lỗi lưu rõ |
| **Hai khung, hai cửa sổ** · L28–29, RS-01/02/17 | Hai Doc hoặc hai revision, mở tham chiếu nhanh | Mỗi khung quay về đúng chỗ đọc. Mỗi không gian chỉ một quyền sửa. Đổi vị trí khung giữ đúng đích lưu/undo/tìm–thay |
| **Quyển 0 Chương** · TH04/TH13, KT07/08 | Quyển dự kiến chỉ có ý, Wiki và vài cảnh. Wiki Truyện cha có mục liên kết | Thấy phạm vi và nguồn từng mục. Tạo cảnh/Wiki mà không cần Chương. Cài đặt ở Quyển chỉ áp đúng nơi |
| **Dời tài liệu và cảnh qua hai chương** · L09–11/L26–27, KT06/09 | Doc rời, Chương hồi tưởng, cảnh có neo Dàn ý và Bản văn | Dời/Sao/Tạo Chương/Đổi mốc có hệ quả rõ. Cảnh cùng ID, còn neo đúng hoặc hiện Cần gắn lại. Hoàn tác về đích trước |
| **Đổi mô-đun và theo dõi** · TH09/12/14–16, KT10/11/16 | Tắt tìm, tắt Wiki tại Quyển, bật nâng cao, tắt P09 | Viết và tra cục bộ không bị cắt. Đọc liên kết cũ theo quyền. Tiến độ và lịch sử công bố còn đúng. Độ phủ và thiếu dữ liệu hiện riêng |
| **Tiết lộ giữa cảnh** · L37, KT12, RS-13 | Cảnh qua hai Chương, tiết lộ trong đoạn đầu, bản gửi giới hạn tới trước đoạn | Kiểm đúng người nhận, revision và giới hạn. Đo cả tên, đoạn trích, gợi ý, số kết quả và gói. Thiếu mốc dùng duyệt đích danh |
| **Phục hồi và các loại xuất** · KT05/14 | Một Doc, một gói Truyện và gói nhiều Truyện theo đợt | Người dùng chọn đúng việc. Khôi phục đúng mốc/ID/tài nguyên. Nhập lỗi có báo từng mục, đường thử lại và mốc trước |
| **Thiết bị và ngôn ngữ** · ED-10/NN-01–06 | Windows chuẩn, nhãn dài, Việt–Anh và mẫu 10 ngôn ngữ | Chữ và phông đúng, layout không che thao tác, vị trí thay đúng chuỗi gốc, Markdown bảo toàn nội dung trong phạm vi hỗ trợ |

Ưu tiên phép đo **SD-02 / HP-01** cho đường Viết tiếp, **TT-01/02/12** cho tìm, **DL-03/04/09** cho lưu và phục hồi, **SD-07 / HP-06** cho số bước và điểm bỏ. So lượt mở với lượt hoàn thành và dùng lại. Với công cụ tùy chọn, tính theo phiên hoặc người đủ điều kiện, ghi tác vụ tự động riêng. Các kích thước, lựa chọn theme và phím tắt ở hồ sơ này cần so trên màn 1366×768, màn rộng, cửa sổ hẹp, phóng to và các bộ gõ mục tiêu. [Chỉ số 05][s05] · [Nền tảng 12][s12] · [Đặc tả 09 · RS][s09] · [Ma trận luồng và ca kiểm][mx]

## Nguồn đối chiếu

- [01 · Quy trình sáng tác][s01], [18 · Hồ sơ sáng tác][s18] và [Ma trận L01–L44, TH01–TH21, KT01–KT20][mx].
- [16 · Bản đồ trang][s16], [09 · Đặc tả tám mô-đun][s09], [10 · Trường dữ liệu][s10], [11 · Phân loại][s11], [17 · Lưu trữ và cấu hình][s17] và [19 · Quyết định đã chốt][s19].
- [03 · Soạn thảo][s03], [04 · Đa ngôn ngữ][s04], [05 · Chỉ số][s05], [12 · Nền tảng][s12], [13 · Kế hoạch phát triển][s13] và [15 · Thứ tự triển khai theo mô-đun][s15].
- [Altair Writing Studio v2.4.1 · my-story-test][alt]. Tham chiếu tỷ lệ chia, kiểu giấy, cột công cụ và bốn chế độ.
- [NN/G · Progressive Disclosure][ux1], [Microsoft · List/details][ux2], [W3C · Understanding WCAG 2.2][ux3], [W3C · APG Dialog][ux4] và [Microsoft · Contrast themes][ux5].

[s01]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md
[s03]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md
[s04]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md
[s05]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md
[s09]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md
[s09open]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu
[s10]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md
[s11]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md
[s12]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md
[s13]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md
[s15]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md
[s16]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md
[s17]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md
[s18]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md
[s19]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md
[mx]: https://github.com/nguyenvanhoang0/Lilikan/blob/1d843130325a6e8114200cc74097e9ef252be3ae/docs/phat-trien/ma-tran/Lilikan-Ma-tran-luong-su-dung-2026-11-20.xlsx
[alt]: https://chatgpt.com/library?file_id=libfile_305531185f548191aa701c4ea6a87f8f&account_id=personal
[ux1]: https://www.nngroup.com/articles/progressive-disclosure/
[ux2]: https://learn.microsoft.com/windows/uwp/design/controls-and-patterns/master-details
[ux3]: https://www.w3.org/WAI/WCAG22/understanding/
[ux4]: https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/
[ux5]: https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes
