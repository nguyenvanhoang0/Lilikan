# Lilikan · 16 · Bản đồ trang và điều hướng

**Đề xuất kiến trúc thông tin · 19/11/2026**
**Cập nhật đã xác nhận 20/11/2026:** Thêm lối duyệt Doc thuộc Story/Volume nhưng chưa là Chapter, thao tác Dời/Cắt–Sao chép–Liên kết trích dẫn; cảnh Timeline không có chương; giữ tìm nội bộ nếu tắt Tìm kiếm toàn kho. Không đổi số đích trang P01–P10. Cấu hình nhiều cấp, lịch sử mục lục công bố và Hành trình viết OFF vẫn chờ quyết định.

Tài liệu xác định các đích cấp trang, danh sách chức năng, đường vào và đường quay lại. Các vùng dành cho trang phụ, khung, hộp thoại và cửa sổ được mô tả theo vai trò nghiệp vụ. Bố cục, vị trí thanh điều hướng, kích thước và thành phần thị giác được quyết định ở bước thiết kế UI.

## 1. Danh mục trang lớn

Đề xuất **9 đích làm việc và 1 đích thiết lập**. Một đích cấp trang là nơi tác giả có thể mở lại để tiếp tục một việc, với phạm vi và trạng thái đủ rõ. Chi tiết Truyện và Chi tiết Quyển là hai đích cấp trang lồng dưới Thư viện. Các điểm vào được mở theo bản phát hành và khả năng đang bật.

| Mã | Trang | Cấp truy cập | Việc chính của tác giả | Mốc có khả năng dùng |
|---|---|---|---|---|
| P01 | **Thư viện** | Toàn ứng dụng | Viết tiếp, tạo nháp, duyệt truyện, bản thảo độc lập và Dùng chung | Windows V1 |
| P02 | **Chi tiết Truyện** | Từ Thư viện, đường dẫn ngữ cảnh hoặc kết quả phù hợp | Quản lý cấu trúc một truyện và mở các công cụ trong phạm vi truyện | Windows V1 cho cấu trúc, mở rộng theo mô-đun |
| P03 | **Chi tiết Quyển** | Trong một truyện | Quản lý chương của quyển và vào đúng phạm vi của các công cụ | Windows V1 cho cấu trúc |
| P04 | **Soạn thảo · Writing Studio** | Từ Viết tiếp, Tạo nháp, chương hoặc đích đã định danh | Viết, lưu, đọc rà, đối chiếu và tham chiếu trong cùng không gian | Một khung ở V1, khung phụ và Đối chiếu theo đợt sau |
| P05 | **Ý tưởng** | Từ Dùng chung, Truyện, Quyển hoặc Studio | Ghi, tìm, duyệt và quản lý nơi dùng ý tưởng | Sau nền V1, bước 7A–8 của 15 |
| P06 | **Wiki** | Từ Dùng chung, Truyện hoặc một hồ sơ được tham chiếu | Quản lý hồ sơ, quan hệ, căn cứ và trạng thái | Sau nền V1, bước 7B–8, mở rộng ở 10–11 |
| P07 | **Timeline** | Từ Dùng chung, Truyện, Quyển, bản thảo hoặc cảnh | Lập cảnh và Arc, xem thứ tự kể, tra diễn biến và mốc thế giới | Sau nền V1, bước 7C–8, mở rộng ở 11–12 |
| P08 | **Tìm kiếm** | Lệnh toàn ứng dụng hoặc lối tra trong ngữ cảnh hiện tại | Tra văn bản đã lưu, đọc đoạn trích và mở đúng nguồn | Tìm văn bản ở V1, thêm nguồn và điều kiện theo mô-đun |
| P09 | **Hành trình viết** | Từ Thư viện và tóm tắt ở Chi tiết Truyện | Xem phiên, ghi chú, cột mốc, mục tiêu và tiến độ | Bộ ghi có từ nền V1. Trang chi tiết theo bước 9 |
| P10 | **Cài đặt** | Menu ứng dụng | Chỉnh tùy chọn cục bộ, truy cập chẩn đoán và các thiết lập vận hành khi có | Đề xuất gom thiết lập cơ bản và chẩn đoán phục vụ V1/beta |

**Ngôn ngữ & đối chiếu** có hai điểm vào đề xuất. Từ một Doc, tác giả mở **Phiên bản & bản dịch** để chọn, quản lý các bản và vào **Đối chiếu** trong Studio. Từ truyện, có thể vào một trang phụ cùng tên khi cần rà nhiều chương, lọc bản dịch Cần rà hoặc tra các gói đã xuất. Luồng mở hai bản dùng quyền sửa và lịch sử khung của Studio. Lệnh **Chuẩn bị chương** dùng một luồng riêng có xem trước. Các lựa chọn này là đề xuất đặt chức năng dựa vào 09 mô-đun 02 và 07, cùng các bước 8 và 10 của 15.

**Bản thảo độc lập**, **Bản thảo trong truyện/quyển chưa thành chương**, **Gần đây**, **Dùng chung** và **Chương ngoài quyển** có điểm vào để duyệt lại. Chúng là các danh sách hoặc trang phụ thuộc Thư viện hay Chi tiết Truyện. Phạm vi bản văn được xác định theo nơi tác giả mở.

| Đường vào | Loại bản văn |
|---|---|
| Thư viện → Bản thảo độc lập → Soạn thảo | Doc ngoài mọi truyện |
| Thư viện → Truyện → Bản thảo → Soạn thảo | Doc thuộc truyện nhưng chưa là Chapter |
| Thư viện → Truyện → Quyển → Bản thảo → Soạn thảo | Doc trong quyển nhưng chưa là Chapter |
| Thư viện → Truyện → Chương ngoài quyển → Soạn thảo | Chương đã thuộc truyện, chưa xếp quyển |
| Thư viện → Truyện → Quyển → Chương → Soạn thảo | Chương thuộc một quyển trong truyện |

## 2. Bản đồ điều hướng

### Luồng nền từ khởi động vào vùng viết

```mermaid
flowchart TD
    A["Mở Lilikan"] -->|"Có điểm Viết tiếp hợp lệ"| W["Soạn thảo"]
    A -->|"Mở để duyệt hoặc cần chọn tài liệu"| L["Thư viện"]
    L -->|"Tạo nháp, Viết tiếp, mở bản thảo độc lập"| W
    L --> S["Chi tiết Truyện"]
    S -->|"Chương ngoài quyển hoặc Viết tiếp"| W
    S --> V["Chi tiết Quyển"]
    V -->|"Mở chương"| W
    W -->|"Mở đích theo ngữ cảnh"| F["Trang công cụ hoặc Tìm kiếm"]
    F -->|"Mở nguồn hoặc quay lại phiên viết"| W
```

**Khi khởi động**, tải ngay đích Viết tiếp hợp lệ. Nếu chưa có nội dung, mở Thư viện với **Tạo nháp** và **Nhập** làm đường vào. Nếu tài liệu gần nhất tạm mở lỗi, giữ mục Gần đây, cho thử lại hoặc chọn tài liệu khác. Khi thiếu vị trí cục bộ, dùng vị trí hợp lệ gần nhất hoặc đích mở dự phòng theo 09. Sao lưu tạo bù và lập chỉ mục chạy nền sau khi có thể vào làm việc. Căn cứ 09 mô-đun 01, 10 §1.3, 12 §1–2 và 15 Bước 4–6.

### Điểm vào theo phạm vi

```mermaid
flowchart TD
    L["Thư viện"] --> G["Dùng chung"]
    L --> S["Chi tiết Truyện"]
    L --> H["Hành trình viết"]
    S -->|"Theo truyện"| H
    G --> I["Ý tưởng"]
    G --> W["Wiki"]
    G --> T["Timeline"]
    S -->|"Theo truyện hoặc nhánh"| I
    S -->|"Theo truyện hoặc nhánh"| W
    S -->|"Theo truyện hoặc nhánh"| T
```

| Nơi bắt đầu | Đích và hành động | Ngữ cảnh được mang theo |
|---|---|---|
| **Thư viện** | Truyện, Bản thảo độc lập, Gần đây, Viết tiếp, Hành trình viết. Lệnh **Nhập** và **Phục hồi dự án** đều có thể bắt đầu khi thư viện trống | Toàn thư viện làm phạm vi duyệt. Lịch sử và Viết tiếp dùng trạng thái cục bộ |
| **Thư viện → Dùng chung** | Ý tưởng, Wiki và Timeline Dùng chung | Phạm vi sở hữu toàn thư viện. Khi mở từ một truyện qua tham chiếu, giữ ID gốc và hiện phạm vi Dùng chung |
| **Chi tiết Truyện** | Quyển, **Bản thảo trong truyện chưa thành chương**, Chương ngoài quyển, Viết tiếp, Ý tưởng, Wiki, Timeline, Tiến độ, Phiên bản & bản dịch khi có | Truyện và nhánh đang xem nếu có. Tiến độ có thể thêm ngôn ngữ và đích đăng |
| **Chi tiết Quyển** | Các chương, **bản thảo Doc trong quyển chưa là chương**, Ý tưởng gắn với quyển/Doc, Timeline theo quyển, tìm trong quyển | Quyển là phạm vi tổ chức và lọc. Ý tưởng có thể hiện theo các chương thuộc quyển, với phạm vi sở hữu gốc vẫn hiện rõ |
| **Soạn thảo** | Tài liệu trước/sau nếu có, đường dẫn về nguồn, ghi ý nhanh, mở Wiki/Timeline/Ý tưởng hoặc bản khác, Đối chiếu và Chuẩn bị chương khi khả dụng | Doc, nhánh, phiên bản/mốc, vị trí đoạn/cảnh, trạng thái khung và vai trò đọc/sửa |
| **Tìm kiếm từ bất kỳ trang nào** | Khi Tìm kiếm toàn kho bật: mở nhanh hoặc xem toàn bộ kết quả, rồi mở bản thảo, ý tưởng, hồ sơ Wiki, cảnh hoặc sự kiện tại nguồn. Khi tắt: các trang vẫn tìm/lọc nội bộ của mình | Mặc định theo truyện đang mở, hoặc Doc hiện tại nếu là nháp rời. Trước khi tìm ngoài truyện, chọn phạm vi phù hợp. Giữ truy vấn và bộ lọc khi quay lại |
| **Ý tưởng ↔ Wiki** | Đưa toàn bộ hoặc một phần ý vào Wiki, mở hồ sơ đích rồi truy về phần ý tưởng nguồn hoặc nơi đã dùng | Giữ phạm vi, nhánh và dấu nguồn. Lượt duyệt hiển thị phần sẽ ghi và nơi ghi |
| **Wiki ↔ Timeline ↔ Soạn thảo** | Mở sự kiện hay cảnh làm căn cứ, tra Wiki tại mốc, mở đúng đoạn đã neo | Giữ mốc kể và mốc thế giới theo đích đang xem. Mốc thiếu thì mở tổng quan hoặc nêu dữ kiện còn thiếu |
| **Hành trình viết → nguồn** | Từ phiên hoặc tiến độ, mở đúng Doc và mốc. Từ gói, lần đăng hay bản góp ý, mở đúng bản đã ghim khi có | Phạm vi phiên hoặc tiến độ. Tóm tắt trong Thư viện và Truyện mở chi tiết có sẵn bộ lọc |
| **Cài đặt → vận hành** | Ngôn ngữ UI, tùy chọn viết, quản lý tính năng, dữ liệu cục bộ, chẩn đoán. Trợ giúp và thông tin bản cài có thể mở từ menu ứng dụng | Thiết lập cấp ứng dụng hoặc phạm vi áp dụng được ghi rõ. Sao lưu của từng dự án bắt đầu từ ngữ cảnh dự án |

### Quy tắc mở và quay lại

| Lệnh | Đích cần mở |
|---|---|
| **Mở thông thường** | Bản chính. Nếu tác giả chưa chọn bản chính, mở bản mới nhất trong nhánh. Tìm mặc định tra theo bản này theo 09 mô-đun 07 |
| **Viết tiếp** | Đúng Doc, nhánh, phiên bản và vị trí lần sửa đã lưu. Ở cấp không gian viết, lấy lần sửa đã lưu gần nhất kể cả khi diễn ra ở khung phụ. Khi chưa có lượt sửa đã lưu, ưu tiên khung chính hoặc dùng đích mở thông thường nếu thiếu điểm của Doc |
| **Mở kết quả hoặc nguồn neo** | Dùng ID, phiên bản và vị trí thuộc kết quả. Khi dữ liệu đổi, đối chiếu lại neo và báo nếu chỉ mở được Doc hoặc cần gắn lại |
| **Mở bản đã rà, gửi, xuất hoặc đăng** | Đúng bản đã ghim theo nghiệp vụ. Nếu lần đăng thủ công chưa xác định được mốc, hiện tình trạng và lệnh gắn lại |
| **Quay lại cấp trang** | Trở về nơi đi, khôi phục danh sách, bộ lọc/vị trí duyệt hoặc vùng viết phù hợp. Đọc và tra tham chiếu chỉ cập nhật lịch sử đọc |
| **Quay lại trong khung** | Khôi phục Doc/hồ sơ, phiên bản và vị trí đọc của chính khung đó. Khi khôi phục không gian, xác thực lại quyền sửa |

Đường dẫn hiển thị dựa trên vị trí hiện tại của đối tượng. Ví dụ xếp nháp vào truyện hoặc chuyển chương qua quyển khác sẽ cập nhật đường dẫn, còn ID, lịch sử và neo hợp lệ tiếp tục truy được. Mở thành công mới ghi Gần đây. Các lối đọc tham chiếu và khung phụ giữ riêng lịch sử đọc và điểm Viết tiếp. Căn cứ 09 mô-đun 01–02, 10 DLK-03 và DLK-17, 11 §4–5.

## 3. Danh sách chức năng theo trang

### P01 · Thư viện

| Nhóm | Chức năng |
|---|---|
| **Vào viết** | Tạo nháp độc lập. Hiện Viết tiếp kèm tên và vị trí làm việc gần nhất. Mở Gần đây hoặc lịch sử mở/sửa phù hợp. Có thể hiện ghi chú dở dang đã ghim khi Hành trình viết khả dụng |
| **Duyệt nội dung** | Xem và mở truyện có bìa hoặc bìa mặc định, sắp thứ tự truyện, duyệt/mở bản thảo độc lập, vào Ý tưởng/Wiki/Timeline Dùng chung. Điểm vào tạo truyện và tổ chức nội dung theo phạm vi của bản giao |
| **Tổ chức** | Tách nháp theo Truyện/Quyển mà không ép tạo Chapter. Khi đưa dữ liệu đến nơi khác, tác giả chọn **Dời/Cắt** (giữ ID), **Sao chép** (ID mới và dấu nguồn) hoặc **Liên kết trích dẫn** (giữ nguồn). Quản lý vòng đời và lưu trữ/khôi phục theo phạm vi |
| **Dữ liệu dự án** | Nhập dự án mới, cập nhật dự án đã có qua xem trước, phục hồi từ bộ tệp, mở thư mục sao lưu. Tác vụ theo một truyện có lối vào từ Chi tiết Truyện |
| **Nhìn lại** | Tóm tắt mục tiêu/cột mốc ghim, sản lượng, phiên, thời lượng hoặc thói quen theo phạm vi đã chọn. Mở Hành trình viết để xem chi tiết. Bảng nâng cao có thể thu gọn |

Căn cứ 09 LIB-01–10 và HTV-07, 10 DLK-01/17/21, 14 PT-08/09.

### P02 · Chi tiết Truyện và P03 · Chi tiết Quyển

| Trang | Chức năng |
|---|---|
| **Chi tiết Truyện** | Xem bìa, tên, mô tả, thể loại, trạng thái tác phẩm. Quản lý quyển, **bản thảo chưa thành chương**, chương ngoài quyển và thứ tự kể. Tạo/mở chương, nhận nháp từ Thư viện, chuyển chương vào quyển hoặc đưa ra ngoài quyển. Viết tiếp theo truyện và xem Gần đây. Mở công cụ theo phạm vi truyện và truy mục Dùng chung đang tham chiếu |
| **Chi tiết Truyện · theo mô-đun** | Xem tóm tắt tiến độ, chương đang làm, kho chương theo nơi đăng, thành phần văn bản và độ phủ phân tích. Dẫn tới Chi tiết tiến độ, Phiên bản & bản dịch, lịch sử gói đã xuất và hàng đợi Cần xử lý. Chừa ngữ cảnh chọn nhánh khi có chức năng rẽ nhánh |
| **Chi tiết Quyển** | Liệt kê riêng **Doc bản thảo chưa là Chapter** và chương của quyển theo thứ tự kể; tạo/mở/xếp nháp độc lập với tạo/sắp chương. Cho phép chọn đưa Doc thành chương khi tác giả muốn. Dời chương sang quyển khác hoặc ra ngoài quyển giữ Chapter ID. Mở Ý tưởng gắn với các chương, Timeline theo quyển/Arc và Tìm kiếm theo quyển khi khả dụng |
| **Lệnh từ Truyện/Quyển** | Chọn đích chuyển, lưu trữ/khôi phục theo khả năng đã hỗ trợ, nhập nội dung vào đích phù hợp, mở phiên bản hoặc chuẩn bị chương. Truyện có thêm đích mở/đổi thư mục sao lưu và xuất bộ tệp dự án |

Căn cứ 09 LIB-02/03/07–10 và TL-01/02, 10 DLK-01/04/13/15/21, 11 §2. Phần **Bản thảo & Ý tưởng** ở quyển là đề xuất điều hướng theo liên kết của chương, dùng phạm vi sở hữu Ý tưởng theo 09 mô-đun 03.

### P04 · Soạn thảo · Writing Studio

| Nhóm | Chức năng |
|---|---|
| **Viết và đọc** | Mở nháp/chương. Gõ và sửa, chọn, sao chép, cắt/dán, undo/redo, định dạng văn bản, danh sách, trích dẫn, liên kết, dấu phân cảnh, ký hiệu, bảng và ảnh cơ bản theo phạm vi editor. Điều hướng theo tiêu đề/cảnh. Điều chỉnh cỡ chữ, giãn dòng, chiều rộng, ngôn ngữ tài liệu và chế độ tập trung |
| **Trong đúng Doc** | Tìm–thay một hoặc tất cả, chuyển giữa kết quả, hiện đích thao tác. Đếm chữ/câu/đoạn; xem đoạn dài, từ lặp, phân loại đoạn, tỷ lệ và độ phủ khi có. Gợi ý Wiki mở ứng viên và cần xác nhận trước khi ghi liên kết |
| **Lưu, lịch sử, xuất** | Tự lưu ngoại tuyến, thử lại khi lỗi, phục hồi mốc đã ghi bền, tiếp tục đúng vị trí. Xem các phiên bản/mốc được hỗ trợ, so hoặc chọn mốc khôi phục theo nghiệp vụ. Sao chép toàn chương và xuất Markdown UTF-8. Mở **Chuẩn bị chương** khi có mô-đun đối chiếu |
| **Mở nội dung cạnh bản văn** | Dành một khung chính, sau đó mở một khung phụ và mở rộng tối đa hai khung phụ. Nội dung hỗ trợ gồm Doc khác, bản dịch, Wiki, Timeline, Ý tưởng và Ghi chú. Mỗi khung có khóa, đích, vị trí đọc và lịch sử riêng. Tối đa một khung phụ có vai trò nhận mở nhanh. Khung tham chiếu mở ở trạng thái khóa |
| **Sửa trong nhiều khung/cửa sổ** | Phối hợp một quyền sửa trên mỗi không gian sáng tác. Chốt đầu vào IME và lưu thành công trước khi chuyển quyền, thay nội dung đang sửa hoặc đóng/ẩn khung cần lưu. Khi lỗi, giữ phần đang sửa để xử lý. Các lệnh lưu, hoàn tác và tìm–thay áp dụng đúng nhánh/Doc/phiên bản |
| **Nối với các mô-đun** | Ghi ý nhanh, mở cảnh và nguồn Wiki, báo neo bị chạm, gắn lại hoặc mở Cần xử lý, tách chương có xem trước khi khả dụng. Đối chiếu hai bản, thêm bản thứ ba theo nhu cầu, cuộn độc lập hoặc đồng bộ theo ánh xạ. Chừa điểm tích hợp AI về sau |

Căn cứ 09 ED, ST-01–04, TL-03 và NDO-04/05, 10 DLK-02/03/06/17/20, 15 Bước 3–4 và 8–10. Số khung là số vùng làm việc. Chế độ hai trang giấy có thể là cách hiển thị bên trong một khung.

### P05 · Ý tưởng và P06 · Wiki

| Trang | Nhóm | Chức năng |
|---|---|---|
| **Ý tưởng** | Ghi, tìm, tổ chức | Tạo/sửa ý với tiêu đề tùy chọn, tìm theo tên/nội dung/tag, tạo/đổi tên/gỡ tag, lọc theo Tất cả, Độc lập, Trong truyện hoặc gắn với bản thảo hiện tại. Lọc Chưa gắn, Chưa sử dụng, vòng đời và trạng thái sử dụng theo đích |
| **Ý tưởng** | Dùng và duyệt | Gắn/gỡ ở nhiều đích, xem từng nơi dùng, đổi trạng thái của từng liên kết, tham chiếu hoặc tạo bản sao có dấu nguồn. Giữ, Để sau, Bỏ qua, Lưu trữ, khôi phục, hoàn tác và tiếp tục hàng đợi. Duyệt một phần hoặc toàn bộ ý sang Wiki qua bước xác nhận |
| **Ý tưởng** | Mở rộng | Ưu tiên, bộ lọc đã lưu, xử lý theo lô, neo đoạn/cảnh, gieo–thu hoạch, lịch sử sử dụng theo nhánh và gắn lại đích. Có thể mở từng ý trong khung phụ Studio |
| **Wiki** | Hồ sơ nền | Tạo, sửa, tra theo tên/bí danh/loại/tag, quản lý hồ sơ Dùng chung và riêng theo truyện. Hỗ trợ nhiều loại trên cùng hồ sơ. Hiện nơi dùng và phạm vi ảnh hưởng. Ẩn, lưu trữ, khôi phục theo vòng đời và lịch sử. Sao chép để chỉnh riêng hoặc tham chiếu mục chung |
| **Wiki** | Quan hệ và căn cứ | Ghi quan hệ hai đầu, nguồn/chương/đoạn và nơi sử dụng. Chọn hồ sơ đúng khi bí danh trùng. Nhận phần ý tưởng được duyệt vào hồ sơ mới hoặc có sẵn. Ghi tên, bí danh và thuật ngữ đa ngôn ngữ, trạng thái duyệt và tên đích còn thiếu |
| **Wiki** | Mở rộng | Tra thuộc tính và quan hệ trước/sau/tại mốc hoặc khoảng hiệu lực, lịch sử thay đổi và căn cứ. Quản lý bản chất, vỏ bọc, người biết và phần đã lộ theo vị trí kể. Hiện Chưa xác định, Cần đối chiếu, Cần gắn lại khi thích hợp. Mở từ cảnh, sự kiện hoặc Studio với đúng ngữ cảnh |

Căn cứ 09 IDEA-01–10 và WIKI-01–09, 10 DLK-05/07/08/11/12/14, 11 §2–3. Hai trang dùng được khi chưa có chương. Wiki nền dùng được khi Timeline chưa khả dụng.

### P07 · Timeline và P08 · Tìm kiếm

| Trang | Nhóm | Chức năng |
|---|---|---|
| **Timeline** | Thứ tự kể và dàn ý độc lập | Duyệt cảnh/Arc trong truyện **chưa có chương**, hoặc theo truyện–quyển–chương khi đã có. Tạo/sắp cảnh dàn ý không cần Doc; khi viết tới điểm kết phù hợp, tự chọn cắt/gắn một phần vào chương hiện tại và giữ phần còn lại để phân bổ vào các chương sau. Cảnh có thể trải nhiều Doc/chương, không tự đổi chronology |
| **Timeline** | Căn cứ và dời mục | Gắn và xem Có mặt, Được nhắc, Tham gia sự kiện đúng cấp khi nguồn tương ứng có sẵn. Mở hàng đợi Cần xử lý, xem neo/câu biên cũ, gắn lại, tách/gộp cảnh và xem lịch sử xử lý. Đổi thứ tự kể qua nơi sở hữu. Xem ảnh hưởng trước thay đổi có nhiều phụ thuộc |
| **Timeline** | Mở rộng | Làn POV, lịch sử trước truyện, sự kiện và nhiều lần kể, mốc tương đối và dòng thế giới. Lọc theo đối tượng hoặc tuyến. Thử dời mốc, xem ảnh hưởng, chốt và hoàn tác. Dành chỗ cho nhánh, lượt lặp, tầng và hành trình xuyên thời gian |
| **Tìm kiếm** | Từ khóa và mở nguồn | **Khi P08 được bật**, tìm xuyên kho ngoại tuyến tiêu đề/nội dung đã lưu, mặc định có dấu, tùy chọn không dấu. Chọn phạm vi, nhóm kết quả theo nguồn có sẵn, xem đoạn trích hoặc tên/bí danh và mở đúng nguồn. Hiện trạng thái chỉ mục đang cập nhật và xử lý khi kết quả đã đổi |
| **Tìm kiếm** | Mở rộng | Lọc nhiều truyện, quyển, loại nguồn, tag, ngôn ngữ và phiên bản. Tìm quan hệ đã xác nhận, cảnh theo Arc/POV/nhân vật/sự kiện hoặc trạng thái Wiki theo mốc/khoảng. Khi có giới hạn tiết lộ, lọc trước khi tạo gợi ý, đoạn trích, bí danh và số kết quả. Thao tác ghi mở ở mô-đun sở hữu |

Căn cứ 09 TL-01–09 và TK-01–08, 10 DLK-08–13/22, 12 §1–2. **Khi P08 tắt**, P04 vẫn tìm–thay trong Doc, P05–P07 vẫn có tìm/lọc trong phạm vi do chính mô-đun quản lý mà không buộc chạy FTS toàn kho. Mốc xảy ra trong thế giới, vị trí kể và phần đã tiết lộ là ba ngữ cảnh cần truyền riêng. Để tra trạng thái, dùng mốc đã chốt. Tìm–thay trong tài liệu thuộc P04.

### P09 · Hành trình viết và P10 · Cài đặt

| Trang | Nhóm | Chức năng |
|---|---|---|
| **Hành trình viết** | Phiên và cột mốc | Xem phiên, thời gian viết tích cực, Doc đã làm, mở lại đúng bản. Ghi chú kết phiên, ghi việc thủ công khi hỗ trợ, tạo/đặt tên/ghim/ẩn cột mốc. Lọc toàn thư viện, theo truyện hoặc nháp độc lập |
| **Hành trình viết** | Tiến độ | Xem và xác nhận/thu hồi các mốc Xong nháp, Đã biên tập, Sẵn sàng đăng trên đúng bản. Ghi lần đăng thủ công, theo dõi bản đã đăng, kho chương và bản cập nhật chờ đăng theo nhánh, ngôn ngữ và nơi đăng. Lịch sử đọc thử, góp ý và xuất giữ mốc riêng |
| **Hành trình viết** | Mở rộng | Đặt hoặc tạm dừng mục tiêu theo kỳ, xem lịch sử và xu hướng, ghim tóm tắt lên Thư viện. Dành đường truy cập các tùy chọn tạm dừng ghi, xuất và xóa dữ liệu cá nhân khi tính năng được giao |
| **Cài đặt** | Ứng dụng và viết | Ngôn ngữ giao diện Việt–Anh, vùng/múi giờ nếu áp dụng, tùy chọn editor và phím tắt được hỗ trợ. Quản lý khả năng hiển thị hoặc bật/tắt tính năng theo phạm vi. Ngôn ngữ bản văn đặt ở chính Doc |
| **Cài đặt** | Vận hành và trợ giúp | Thông tin kho/lưu trữ và đường đến quản lý sao lưu theo dự án, chẩn đoán cục bộ, xem trước dữ liệu chẩn đoán khi chủ động xuất/gửi. Dành đường đến phiên bản/cập nhật, hỗ trợ hoặc trạng thái quyền dùng khi các luồng đó được xác định |

Căn cứ 09 HTV-01–08 và NDO-01, 10 DLK-15/18–19/21/23, 14 PT-07/11/12 và §5–6. Studio đọc số theo bản đang mở, Thư viện tổng hợp theo bản chính và Hành trình viết đọc hoạt động đã ghi. Sao lưu theo phiên thuộc lõi lưu trữ kể cả khi Hành trình viết chưa được mở.

### Chức năng của Ngôn ngữ & đối chiếu theo nơi mở

| Nơi đặt | Chức năng |
|---|---|
| **Doc → Phiên bản & bản dịch** | Ghi ngôn ngữ của Doc và đoạn khi được hỗ trợ. Tạo và đặt tên phiên bản, tạo từ mốc cũ, xem trước phục hồi, chọn bản chính. Tạo hoặc liên kết bản dịch với Doc nguồn và đúng phiên bản/mốc đã dùng |
| **Studio → Đối chiếu** | Chọn hai bản để mở cạnh nhau, thêm bản thứ ba khi có. Xem ngôn ngữ, tên bản, trạng thái lưu và khóa. Điều hướng thủ công trước, bổ sung ánh xạ tách/gộp và cuộn đồng bộ sau. Xem thay đổi ở nguồn hoặc bản dịch kể từ lượt rà, xác nhận đã rà trên đúng hai mốc |
| **Truyện → Phiên bản & bản dịch** | Duyệt theo chương và ngôn ngữ, mở đến bản nguồn, bản dịch hoặc lượt rà. Chừa bộ lọc Chưa rà, Đã rà, Cần rà và Thiếu bản nguồn khi có dữ liệu. Tra lịch sử gói và mở lại mốc ghim |
| **Wiki → Tên và thuật ngữ** | Quản lý cách viết, bí danh, thuật ngữ đã duyệt và biến thể. Trong Đối chiếu, tra đúng ngôn ngữ đích và hiện mục còn thiếu tên đích |
| **Studio hoặc Chi tiết Truyện → Chuẩn bị chương** | Chọn bản và mốc đã lưu, phần văn bản, người nhận, ngôn ngữ đích và dữ kiện đi kèm. Khi thiếu mốc tiết lộ, dùng mục tác giả duyệt đích danh. Xem trước và xuất đúng nội dung đã duyệt, mở lại từ lịch sử |

Căn cứ 09 NDO-01–07, 10 DLK-03/14/16, 11 §2–4, 15 Bước 8 và 10–11. Trang phụ cấp truyện có thể mở khi tác giả cần rà nhiều chương. Các thao tác của một Doc vào trực tiếp từ Doc hoặc chương.

## 4. Chỗ dành cho các cấp giao diện khác

Các mục sau xác định **vai trò của điểm vào và đích mở**. Cùng chức năng có thể được gọi từ nhiều trang qua cùng lệnh nghiệp vụ.

| Cấp | Giữ chỗ cho | Quy tắc phân bổ |
|---|---|---|
| **Thanh điều hướng và menu ứng dụng** | Thư viện, Tìm kiếm, lối trở về vùng viết đang có, nhóm công cụ đã khả dụng, Cài đặt/trợ giúp | Một điểm vào dùng chung cho Thư viện và Tìm kiếm. Chuyển nhanh tới Studio nếu đang có phiên. Ý tưởng/Wiki/Timeline nhận phạm vi từ điểm vào. Hành trình viết có điểm vào từ Thư viện. Tập nút thường trực, thứ tự và vị trí được chốt ở bước UI |
| **Điều hướng theo ngữ cảnh** | Truyện, quyển, nhánh, Doc và phiên bản. Đường về cấp cha. Các điểm vào Bản thảo, Ý tưởng, Wiki, Timeline, Tiến độ và Đối chiếu trong phạm vi tương ứng | Hiện đúng nguồn và phạm vi tác vụ. Truyền phạm vi đã chọn khi vào tìm kiếm hoặc công cụ. Giữ đích đang viết khi rời Studio để tra cứu |
| **Trang phụ danh sách** | Bản thảo độc lập, **nháp thuộc Truyện/Quyển chưa là Chapter**, Gần đây, Dùng chung, Chương ngoài quyển, hồ sơ đã ẩn/lưu trữ, kết quả tìm, hàng đợi Cần xử lý và lịch sử xử lý | Giữ bộ lọc, vị trí và đường mở đối tượng. Kết quả tìm là đích chính P08 với lối mở nhanh riêng. Hàng đợi neo cảnh về Timeline |
| **Trang phụ chi tiết** | Phiếu ý tưởng và nơi sử dụng, hồ sơ Wiki và căn cứ, Arc/cảnh/sự kiện, lịch sử Doc, Tiến độ tác phẩm, Phiên bản & bản dịch, lịch sử gói/góp ý và lần đăng | Dành khả năng mở đúng mục theo định danh. Đích sửa thuộc mô-đun sở hữu |
| **Lệnh và công cụ ngắn** | Tạo nháp, ghi ý nhanh, ô tìm nhanh, mở gần đây, định dạng, tìm–thay, xem thống kê Doc, chuyển chương, mở tham chiếu và kết thúc phiên | Dùng ngữ cảnh hiện tại. Ghi nhanh gợi ý gắn với bản thảo đang mở và cho lưu tự do. Các lệnh của editor trỏ khung đang thao tác |
| **Khung phụ trong Studio** | Bản thảo/bản dịch, Wiki, Timeline, Ý tưởng, Ghi chú. Có lối mở trang đầy đủ. Chừa điểm tích hợp chat AI về sau | Chung định danh và nghiệp vụ với trang nguồn. Mỗi khung có lịch sử, vị trí và khóa. Khi mở nơi khác để đọc, giữ điểm Viết tiếp. Khi chỉnh phân tích hoặc ghi chú, lưu đúng chủ sở hữu |
| **Hộp thoại và luồng nhiều bước** | Chọn quyển/nhánh/phiên bản, đổi bản chính, chuyển/sao chép/tham chiếu, duyệt ý vào Wiki, tách chương, dời mốc và xem tác động, nhập/xuất/phục hồi, xem trước gói bối cảnh | Bước ngắn dùng chọn hoặc xác nhận. Luồng dài dành chỗ cho chọn nguồn/đích, xem khác biệt, xem trước và xử lý lỗi. Trở về đúng trang gọi sau khi tác vụ hoàn tất |
| **Cửa sổ hệ điều hành và cửa sổ phụ** | Chọn tệp/thư mục, chọn nơi xuất. Giữ khả năng mở cửa sổ đọc hoặc đối chiếu riêng khi cần | Cửa sổ bổ sung nhận ngữ cảnh và chia sẻ một quyền sửa của cùng không gian. Máy tính bảng có thể dùng hai khung khi đủ chỗ. Điện thoại có thể mở từng đích theo luồng ghi ý, đọc, tra Wiki và sửa nhanh theo 12 |
| **Trạng thái vận hành** | Đang tải, rỗng, lỗi, chỉ đọc, khóa, ẩn, tắt, cần xử lý. Riêng trạng thái ghi SQLite, bản sao lưu, chỉ mục và đồng bộ về sau | Chừa điểm hiện trạng thái theo phạm vi bị ảnh hưởng và đường Thử lại/Xem chi tiết. Khi lỗi ghi, giữ phần đang sửa. Khi lỗi sao lưu, vẫn xác định được bản sao hoàn chỉnh gần nhất và mốc lưu trên máy |

**Vị trí đề xuất cho phần mở rộng.** Ghi chú, tư liệu, dàn ý và vấn đề mở có thể xuất hiện theo Doc, hồ sơ hoặc cảnh; ghi chú phiên thuộc Hành trình viết. Tác giả có thể mở chi tiết từ quan hệ nguồn. Quản lý nhiều nhánh bắt đầu từ ngữ cảnh Truyện và thao tác rẽ ở Timeline. Git/đồng bộ có điểm vào trong quản lý dữ liệu dự án khi khả dụng. AI về sau mở từ Studio, có chỗ chọn/xem trước ngữ cảnh gửi và duyệt từng thay đổi theo đích. Website giới thiệu, tải, mua và hỗ trợ đi theo luồng phát hành riêng của 14 §6 và 15 §11.

## 5. Vị trí của các luồng vận hành dễ nhầm

| Luồng | Điểm vào | Kết quả cần thấy |
|---|---|---|
| **Phục hồi nháp trên máy** | Mở lại ứng dụng hoặc Viết tiếp | Đúng mốc SQLite đã ghi bền, vị trí hợp lệ và trạng thái liên quan. Đường thử lại nếu kho hoặc Doc tạm không mở được |
| **Phục hồi từ bộ tệp dự án** | Thư viện → Nhập/Phục hồi dự án | Chọn tệp, kiểm kê khai, xem trước, kiểm ID/mốc/quan hệ/tài nguyên, nhập xong vào Thư viện và dựng lại chỉ mục. Với dự án đã có, xem phần chênh lệch và chọn giữ SQLite, nhận bản tệp hoặc tạo bản sao |
| **Sao lưu tự động** | Từ lõi khi đóng dự án/thoát/kết thúc phiên. Thư viện hoặc Chi tiết Truyện dẫn đến thư mục và trạng thái | Mốc đã sao lưu riêng với mốc đã lưu trên máy. Cuối phiên cập nhật theo mốc bền, mở lại tạo bù trong nền nếu thiếu. Lỗi giữ bộ tệp hoàn chỉnh trước đó |
| **Xuất văn bản / xuất bộ tệp / Chuẩn bị chương** | Studio hoặc lệnh ngữ cảnh Doc / Thư viện hoặc Chi tiết Truyện / Studio hoặc Chi tiết Truyện | Lần lượt tạo Markdown của Doc, bộ tệp có thể dựng lại dự án hoặc gói kèm ngữ cảnh đã xem trước. Mỗi luồng ghi đúng phạm vi và mốc. Xuất tệp và gửi đọc thử có lịch sử riêng với lần đăng chính thức |

Căn cứ 09 ED-05/07, NDO-07, HTV-08, 10 §1 và DLK-16/20/21.

## 6. Phạm vi vỏ và ca kiểm điều hướng

**Ca bổ sung từ quyết định 20/11:** (a) một Truyện có 40 Doc nháp và 0 Chapter, không lẫn 30 Doc nháp của Truyện khác; (b) Dời/Cắt Doc giữ ID, Sao chép cấp ID mới, Liên kết trích dẫn không di chuyển nguồn; (c) Timeline chỉ có cảnh dàn ý, sau khi viết chọn điểm cắt để gắn nhiều chương; (d) Tìm kiếm OFF nhưng P04 vẫn tìm–thay và các danh sách Ý tưởng/Wiki/Timeline vẫn lọc; (e) lệnh sửa bản đã phát hành không được bỏ qua xác nhận dù policy nội dung OFF.


| Mốc | Đích và trạng thái cần có |
|---|---|
| **Đặc tả vỏ · PT-02, Bước 2 của 15** | Dùng mã P01–P10 cho bản đồ và dữ liệu mẫu. Lập mẫu truyện, quyển, chương trong/ngoài quyển, nháp độc lập và thư viện trống. Biểu diễn ngữ cảnh, đường quay lại, điểm nhận khung và trạng thái lỗi/khóa/rỗng theo luồng |
| **Windows V1 · Bước 0–6 của 15** | Khởi động → Viết tiếp hoặc tạo nháp → một khung viết. Có Thư viện, Chi tiết Truyện/Quyển, tìm văn bản ngoại tuyến, lưu/phục hồi, xuất Markdown và nhập/xuất/sao lưu bộ tệp. Thiết lập Việt–Anh và chẩn đoán vào theo tiến độ 14. Mô-đun xuất hiện khi khả năng có trong bản giao |
| **Sau nền · Bước 7–10 của 15** | Mở Ý tưởng, Wiki, Timeline tuyến kể và các lối theo phạm vi. Tích hợp khung phụ theo bước 8. Mở Hành trình viết, tiến độ và Đối chiếu theo dữ liệu tương ứng. Có thể thử ngữ cảnh hẹp ở beta theo 14 |
| **Sau khi có mốc và nguồn · Bước 11–12 của 15** | Mở thêm thời gian thế giới, hiệu lực Wiki, giới hạn tiết lộ, tìm chuyên sâu, nhánh/lượt/tầng, nền tảng mới, Git và AI theo đợt tương ứng |

### Ca kiểm điều hướng

1. **Kho trống hoặc kho chỉ có nháp.** Tạo nháp từ Thư viện, viết, lưu, khởi động lại và Viết tiếp. Tìm một cụm từ rồi quay đúng vị trí viết. Thử mở lỗi và giữ Gần đây. Xếp nháp thành chương ngoài quyển, chuyển vào quyển và mở lại cùng Doc.
2. **Có nhiều đích mở của một Doc.** Mở thường vào bản chính, Viết tiếp vào bản làm việc, mở bản đã gửi tại mốc ghim. Với nhiều khung, mở tham chiếu rồi Quay lại đúng vị trí khung. Thử chuyển quyền khi lỗi lưu qua hai cửa sổ cùng không gian. RS-01–03 và RS-17.
3. **Chưa có chương hoặc Timeline.** Tạo ý và hồ sơ ở Dùng chung, mở từ hai truyện, sao chép để chỉnh riêng, tra nguồn gốc. Tạo cảnh dự kiến rồi gắn văn bản khi có. Wiki mở được tổng quan nếu thiếu mốc. RS-07 và RS-14, 11 §6.
4. **Cảnh bị chạm neo.** Studio dẫn đến Cần xử lý tại Timeline. Mở neo/câu biên cũ, gắn lại hoặc tách cảnh, rồi mở lại đúng chương. Khi dời cảnh kể, tra tiết lộ theo vị trí kể mới. Dời mốc thế giới đi qua xem tác động và chốt. RS-04–06 và RS-08–10/13.
5. **Bản dịch chưa ghép cảnh.** Mở hai bản tại đúng mốc và cuộn độc lập. Tác giả chọn dữ kiện công bố cho người nhận, xem trước rồi xuất. Mở lại gói đã ghim sau khi bản chính thay đổi. RS-13 và RS-15.
6. **Tiến độ và phiên.** Mở tóm tắt từ Truyện tới Hành trình viết với bộ lọc đã đặt. Kiểm ca 60 Xong nháp, 48 Đã biên tập, 32 Đã đăng và 16 trong kho ở đúng nhánh/ngôn ngữ/nơi đăng. Kiểm thiếu dữ liệu và số 0, phiên qua nửa đêm và Doc đã dời. RS-11/12/16.
7. **Phục hồi và nhập.** Thử mở nháp đã ghi bền sau khi dừng đột ngột và dựng dự án ở thư viện trống từ bộ tệp hoàn chỉnh. Khi nhập bộ tệp cũ vào dự án đang có, xem trước chênh lệch và thử lại mà không nhân đôi. 10 §1.2–1.3 và §6.

## Tài liệu đối chiếu

- Hành vi, mã chức năng và RS-01–17. [09 · Đặc tả tám mô-đun](https://chatgpt.com/library?file_id=libfile_7c0f0320950481919c71ce5b200a3033&account_id=personal)
- Kho, bộ tệp, lưu bền và trạng thái phục hồi. [10 · Dữ liệu và trạng thái cần lưu](https://chatgpt.com/library?file_id=libfile_82888a48960c81918325020069402e73&account_id=personal)
- Bên sở hữu dữ liệu, mức tự quản và điều kiện chia sẻ. [11 · Phân loại dữ liệu và trạng thái](https://chatgpt.com/library?file_id=libfile_f014612270e4819185f3bfeaa5f0ee6c&account_id=personal)
- Windows V1 và khả năng chuyển sang các nền tảng khác. [12 · Công nghệ và lộ trình nền tảng](https://chatgpt.com/library?file_id=libfile_f40dc7c33d9c81919b3b027520193083&account_id=personal)
- Luồng UX, công việc, beta, chẩn đoán và phạm vi website. [14 · Phân rã công việc và thứ tự triển khai](https://chatgpt.com/library?file_id=libfile_7a34819974a0819192bb3c72bfc1343c&account_id=personal)
- Vỏ, điểm vào mô-đun, đích mở, quyền sửa và phụ thuộc theo bước. [15 · Kế hoạch phát triển theo mô-đun](https://chatgpt.com/library?file_id=libfile_ad21f6a946688191b8c7e9b94c08b50b&account_id=personal)
