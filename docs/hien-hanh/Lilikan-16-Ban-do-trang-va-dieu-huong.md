# Lilikan · 16 · Bản đồ trang và điều hướng

**Kiến trúc thông tin · Bản hợp nhất ngày 20/11/2026**

Tài liệu xác định các trang, trang phụ, lệnh và đường quay lại theo vai trò nghiệp vụ. Thiết kế giao diện dùng các đích P01–P10 và trạng thái bên dưới. Các lựa chọn bố cục, kích thước và thành phần thị giác thuộc bước thiết kế UI. [Biên bản quyết định 20/11](Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) · [Phương án xử lý 20 mục](Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md)

## 1. Danh mục trang lớn

Bản đồ có **9 đích làm việc và 1 đích thiết lập**. Một đích cấp trang là nơi tác giả có thể mở lại để tiếp tục một việc, với phạm vi và trạng thái đủ rõ. Chi tiết Truyện và Chi tiết Quyển là hai đích cấp trang dưới Thư viện. Các điểm vào hiện theo phần nền và mô-đun đang bật. Phạm vi phát hành chưa chia (02/12).

| Mã | Trang | Cấp truy cập | Việc chính của tác giả | Phần nền hoặc mô-đun (09) |
|---|---|---|---|---|
| P01 | **Thư viện** | Toàn ứng dụng | Viết tiếp, tạo nháp, duyệt Truyện, bản thảo độc lập, tài liệu theo phạm vi và phục hồi | N2 Thư viện; N1 cho phục hồi |
| P02 | **Chi tiết Truyện** | Từ Thư viện hoặc đích đã định danh | Bản thảo, Quyển, Chương ngoài Quyển, công cụ, tiến độ và rà theo Truyện | N2; công cụ theo mô-đun đang bật |
| P03 | **Chi tiết Quyển** | Trong một Truyện | Bản thảo và Chương của Quyển, công cụ và tiến độ theo Quyển | N2; công cụ theo mô-đun đang bật |
| P04 | **Soạn thảo · Writing Studio** | Từ Viết tiếp, Tạo nháp, chương hoặc đích đã định danh | Viết, lưu, đọc rà, đối chiếu và tham chiếu trong cùng không gian | N3 Soạn thảo; khung phụ là Nâng cao; Đối chiếu khi bật M10 |
| P05 | **Ý tưởng** | Từ Dùng chung, Truyện, Quyển hoặc Studio | Ghi, tìm, duyệt và quản lý nơi dùng ý tưởng | M1 Ý tưởng |
| P06 | **Wiki** | Dùng chung, Truyện, Quyển hoặc hồ sơ được tham chiếu | Hồ sơ, quan hệ, căn cứ, hiệu lực và mốc tiết lộ | M2 Wiki; M3 Quan hệ, M6 Mệnh đề, M7 Dữ kiện theo mốc khi bật |
| P07 | **Timeline** | Từ Dùng chung, Truyện, Quyển, bản thảo hoặc cảnh | Lập cảnh và Arc, xem thứ tự kể, tra diễn biến và mốc thế giới | M4 Timeline; M5 Lịch và thời gian thế giới khi bật |
| P08 | **Tìm kiếm** | Lệnh toàn ứng dụng hoặc lối tra trong ngữ cảnh hiện tại | Tra văn bản đã lưu, đọc đoạn trích và mở đúng nguồn | N5 Tìm kiếm; nguồn thêm theo mô-đun đang bật |
| P09 | **Hành trình viết** | Thư viện hoặc tóm tắt Truyện/Quyển khi theo dõi bật | Xem hoạt động, cột mốc, mục tiêu và đọc tiến độ để tổng hợp | M8 Hành trình viết; ghi cá nhân theo lựa chọn trên máy |
| P10 | **Cài đặt** | Menu ứng dụng | Mặc định cho Truyện mới, hiển thị, dữ liệu hoạt động và vận hành trên máy | N6 Khung và cấu hình |

**Ngôn ngữ & đối chiếu** có hai điểm vào đề xuất. Từ một Doc, tác giả mở **Phiên bản & bản dịch** để chọn, quản lý các bản và vào **Đối chiếu** trong Studio. Từ truyện, có thể vào một trang phụ cùng tên khi cần rà nhiều chương, lọc bản dịch Cần rà hoặc tra các gói đã xuất. Luồng mở hai bản dùng quyền sửa và lịch sử khung của Studio. Lệnh **Chuẩn bị chương** dùng một luồng riêng có xem trước. Các lựa chọn này là đề xuất đặt chức năng dựa vào 09 mô-đun 02 và 07, cùng các bước 8 và 10 của 15.

**Bản thảo độc lập**, **Bản thảo** và **Chương ngoài Quyển** là các danh sách có đích mở lại. P01–P03 có chỗ cho Tư liệu, Dàn ý và Ảnh. Một Quyển là không gian sáng tác có đủ năng lực công cụ trong Truyện cha, với vị trí tổ chức và mức công cụ của nó.

| Đường vào | Đích Soạn thảo |
|---|---|
| Thư viện → Bản thảo độc lập | Doc thuộc Thư viện |
| Truyện → Bản thảo | Doc đặt trực tiếp tại Truyện, chưa cấu thành Chapter |
| Truyện → Quyển → Bản thảo | Doc đặt trực tiếp tại Quyển, chưa cấu thành Chapter |
| Truyện → Chương ngoài Quyển | Doc cấu thành Chapter trực thuộc Truyện |
| Truyện → Quyển → Chương | Doc cấu thành Chapter đặt trong Quyển |

## 2. Bản đồ điều hướng

### Luồng nền từ khởi động vào vùng viết

```mermaid
flowchart TD
    A["Mở Lilikan"] -->|"Có điểm Viết tiếp hợp lệ"| W["Soạn thảo"]
    A -->|"Mở để duyệt hoặc cần chọn tài liệu"| L["Thư viện"]
    L -->|"Tạo nháp, Viết tiếp, mở bản thảo độc lập"| W
    L --> S["Chi tiết Truyện"]
    S -->|"Bản thảo, Chương hoặc Viết tiếp"| W
    S --> V["Chi tiết Quyển"]
    V -->|"Mở Bản thảo hoặc Chương"| W
    W -->|"Mở đích theo ngữ cảnh"| F["Trang công cụ hoặc Tìm kiếm"]
    F -->|"Mở nguồn hoặc quay lại phiên viết"| W
```

**Khi khởi động**, dùng đích Viết tiếp hợp lệ theo [09](Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu). Nếu thiếu Doc hợp lệ, mở Thư viện với **Tạo nháp** và **Nhập**. Nếu Doc đã chọn tạm mở lỗi, giữ lịch sử mở và cho thử lại hoặc chọn Doc khác. Nếu chỉ mất neo con trỏ, mở cùng bản với vị trí dự phòng. Sao lưu tạo bù và lập chỉ mục chạy nền sau khi có thể vào làm việc. Căn cứ 10 §1.3, 12 §1–2 và 15 Bước 4–6.

### Điểm vào theo phạm vi

```mermaid
flowchart TD
    S["Chi tiết Truyện"] --> V["Chi tiết Quyển"]
    S --> T["Công cụ theo phạm vi"]
    V --> T
    S --> P["Tiến độ tác phẩm"]
    V --> P
    S --> C["Công cụ và kiểm tra"]
    V --> C
```

| Nơi bắt đầu | Đích và hành động | Ngữ cảnh mang theo |
|---|---|---|
| **Thư viện** | Truyện, Bản thảo độc lập, Viết tiếp, danh sách theo phạm vi, Hành trình viết khi bật, Nhập/Phục hồi. **Xây dựng thế giới** tạo Truyện có 0 Chapter và vào công cụ đã có | Phạm vi Thư viện. Lịch sử và điểm Viết tiếp dùng trạng thái máy |
| **Thư viện → Độc lập hoặc lọc Nguồn** | Ý tưởng độc lập, Wiki lọc Riêng / Dùng chung và Timeline dùng chung ở Độc lập. Nhóm thế giới dùng chung đọc theo quan hệ của các Truyện | ID và quyền của nguồn chung, cùng phạm vi đang sử dụng nếu mở từ Truyện/Quyển |
| **Chi tiết Truyện** | Quyển, Chương ngoài Quyển, Bản thảo, Tư liệu, Viết tiếp, Tiến độ, Công cụ và kiểm tra, Cần xử lý. Mở công cụ khi khả dụng | Truyện, nhánh, mốc và nguồn Dùng chung được phép |
| **Chi tiết Quyển** | Bản thảo, Chương, Dàn ý, Ý tưởng, Wiki, Timeline, tìm trong Quyển, Tiến độ, Công cụ và kiểm tra, Cần xử lý | Quyển, Truyện cha và nhánh. Kết quả chung có nhãn nguồn |
| **Soạn thảo** | Mở đúng nguồn, ghi ý nhanh, tìm–thay, mở cảnh/Wiki, **Phiên bản và tiến độ**, Đối chiếu hoặc Chuẩn bị chương | Doc, Chương nếu có, nhánh, Version/Revision, đoạn/cảnh và quyền sửa |
| **Tìm kiếm** | Mở P08 khi phạm vi có FTS. Xem nhanh hoặc mở đủ kết quả. Khi tắt, dùng tìm–thay trong Doc và lọc nội bộ ở P05/P06/P07 | Đích và phạm vi truy vấn, bộ lọc, quyền và mốc nếu có |
| **Ý tưởng ↔ Wiki** | Duyệt toàn bộ hoặc một phần vào hồ sơ mới/hồ sơ có sẵn. Mở đích và trở về ý tưởng nguồn | Truyện/Quyển hoặc Dùng chung, nhánh và dấu nguồn |
| **Wiki ↔ Timeline ↔ Soạn thảo** | Tra dữ kiện, sự kiện, cảnh hoặc đoạn chính xác. Liên kết hợp lệ mở được dữ kiện đã lưu theo quyền kể cả khi công cụ tại Quyển tắt | Mốc thế giới, vị trí kể, giới hạn người nhận và nguồn được phép |
| **Hành trình viết → nguồn** | Mở Doc từ phiên. Mở Tiến độ hoặc Chapter để cập nhật. Xem đúng mốc đã ghim của lần đăng, bản gửi hay góp ý | Phạm vi, nhánh, ngôn ngữ, đích và revision phù hợp |
| **Cài đặt → vận hành** | Mặc định Thư viện, Tùy chọn viết, Dữ liệu hoạt động, Chẩn đoán và trạng thái sao lưu. Chọn Truyện/Quyển để vào cùng màn Công cụ và kiểm tra ở đúng phạm vi | Giá trị cấp áp dụng, nguồn thiết lập và tình trạng máy |

Truyện/Quyển mở cùng công cụ ở đúng phạm vi. Cách tính mức hiệu lực theo [17 §4.1](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi). Danh sách Ý tưởng, Wiki và Timeline dùng vị trí Quyển kể cả khi có 0 Chapter. Nguồn Truyện cha và Dùng chung hiện theo quyền, với nhãn nguồn. Khi quay lại từ công cụ, khôi phục vùng viết và bộ lọc ở nơi gọi. [17 · Quan hệ theo Quyển](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#vi-tri-cong-cu-theo-quyen)

### Quy tắc mở và quay lại

| Lệnh | Đích cần mở |
|---|---|
| **Mở thông thường** | Bản chính. Nếu tác giả chưa chọn bản chính, mở bản mới nhất trong nhánh. Tìm mặc định tra theo bản này theo 09 mô-đun 07 |
| **Viết tiếp** | Mở đúng Doc và nhánh theo điểm cục bộ hợp lệ. Trong một Doc, điểm thiếu/hết hiệu lực dùng Mở thông thường. Cấp không gian ưu tiên lần lưu gần nhất, rồi Doc ở khung chính, rồi Thư viện nếu chưa có Doc hợp lệ. Vị trí dự phòng tính trên bản đã chọn. [09 · Thứ tự mở](Lilikan-09-Dac-ta-8-mo-dun.md#dich-mo-tai-lieu) |
| **Mở kết quả hoặc nguồn neo** | Dùng ID, phiên bản và vị trí thuộc kết quả. Khi dữ liệu đổi, đối chiếu lại neo và báo nếu chỉ mở được Doc hoặc cần gắn lại |
| **Mở bản đã rà, gửi, xuất hoặc đăng** | Mở đúng revision đã ghim. Lần đăng thủ công chưa gắn mốc hiện ở lịch sử Chapter và có lệnh chọn mốc. |
| **Quay lại cấp trang** | Trở về nguồn mở. Với danh sách, khôi phục phạm vi, Truyện đã chọn, truy vấn, sắp xếp, bộ lọc, kiểu xem, trang, mục đang chọn và vị trí cuộn và điểm tập trung bàn phím. Với vùng viết, trở về đúng Doc, revision và vị trí tương ứng. Đọc và tra tham chiếu chỉ cập nhật lịch sử đọc |
| **Quay lại trong khung** | Khôi phục Doc/hồ sơ, phiên bản và vị trí đọc của chính khung đó. Khi khôi phục không gian, xác thực lại quyền sửa |

Đường dẫn hiển thị dựa trên vị trí hiện tại của đối tượng. Ví dụ xếp nháp vào truyện hoặc chuyển chương qua quyển khác sẽ cập nhật đường dẫn, còn ID, lịch sử và neo hợp lệ tiếp tục truy được. Mở gần nhất chỉ đọc lần mở thành công ở khung chính. Mở tham chiếu hoặc ở khung phụ giữ lịch sử đọc riêng. Điểm Viết tiếp vẫn theo hợp đồng của Soạn thảo. Khi có nhiều khung, mở lại Doc chính khôi phục bố cục và các khung phụ hợp lệ đã đi cùng Doc trong ngữ cảnh đó trên máy. Kiểm lại quyền và giữ chế độ đọc khi khung chưa nhận quyền sửa. Căn cứ 09 mô-đun 01–02, 10 DLK-03 và DLK-17, 11 §4–5.

## 3. Danh sách chức năng theo trang

<a id="thu-vien"></a>

### P01 · Thư viện

| Nhóm | Chức năng |
|---|---|
| **Vào viết** | Tạo nháp độc lập. Hiện Viết tiếp kèm tên và vị trí làm việc gần nhất. Dùng Mở gần nhất hoặc xem lịch sử mở/sửa ở chi tiết tài liệu. Có thể hiện ghi chú dở dang đã ghim khi Hành trình viết khả dụng |
| **Duyệt nội dung** | Chọn nhóm và phạm vi. Xem bìa, tạo Truyện hoặc Thế giới, mở Truyện/Quyển, bản thảo độc lập và Tư liệu theo quyền và tính năng khả dụng. |
| **Tổ chức** | Dời hoặc sao chép Doc, chọn Truyện/Quyển, mở nguồn trích dẫn theo quyền. Giao diện thả sang phạm vi khác mở hộp chọn thao tác. Tạo Chapter là lệnh riêng sau khi Doc vào Truyện/Quyển. |
| **Dữ liệu dự án** | Nhập mới, xem trước cập nhật, phục hồi nháp hoặc gói theo phạm vi. Khi có **Toàn Thư viện**, mở Sao lưu/Phục hồi Toàn Thư viện và chọn kho đích. |
| **Nhìn lại** | Tóm tắt mục tiêu/cột mốc ghim, sản lượng, phiên, thời lượng hoặc thói quen theo phạm vi đã chọn. Mở Hành trình viết để xem chi tiết. Bảng nâng cao có thể thu gọn |

Bố cục **Kệ** mặc định đặt Truyện ở đầu. Bên dưới có Bản thảo độc lập, Wiki, Timeline, Ý tưởng, Ảnh (Tư liệu) và Tất cả theo mô-đun đang bật. **Theo truyện** bắt đầu bằng chọn Truyện để mở chi tiết và giữ ngữ cảnh khi đổi nhóm. **Độc lập** duyệt các mục ngoài Truyện. Wiki dùng bộ lọc **Nguồn: Riêng / Dùng chung**. Timeline dùng chung nằm ở **Độc lập** và giữ nguồn, quyền và ID tham chiếu. **Tất cả** tổng hợp loại, tên và nguồn của mục được phép xem. Các tùy chọn Gọn/Tủ sách và Nhóm theo tab nằm trong [A1.2](../phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md#22--thư-viện-hai-cách-trình-bày-giữ-song-song).

Mỗi danh sách có tìm kiếm, sắp xếp, kiểu xem và phân trang 12/24/48 mục, mặc định 24 theo `lib.page_size` (quyết định 06/12 sau duyệt P-B03: một nguồn với danh mục, chia đều cho lưới 2, 3, 4 cột; thay 10/20/50). Danh sách bản thảo có cách xếp Mở gần nhất. Phạm vi cách xếp này ở danh sách Chương còn cần xác nhận. **Bộ lọc nâng cao** thu gọn mặc định và báo khi có bộ lọc đang áp dụng. Khi quay lại từ đích, khôi phục cả trang và mục đang duyệt. Nền bản Windows ưu tiên luồng Truyện và bản thảo độc lập. Nhóm và kết quả của các mô-đun bổ sung xuất hiện khi tính năng được giao và được phép dùng.

Căn cứ [09 · Thư viện](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01) LIB-01–10 và HTV-07, 10 DLK-01/17/21, 14 PT-08/09.

### P02 · Chi tiết Truyện và P03 · Chi tiết Quyển

| Nơi đặt | Chức năng |
|---|---|
| **Chi tiết Truyện** | Bìa, tên, mô tả, thể loại, trạng thái Truyện, danh sách Quyển, Bản thảo và Chương ngoài Quyển. Viết tiếp, lịch sử mở và nguồn Dùng chung theo quyền. Xuất/phục hồi Truyện |
| **Chi tiết Quyển** | Bản thảo, Chương, dàn ý, Tư liệu, Viết tiếp và trạng thái riêng của Quyển. Mở Ý tưởng, Wiki và Timeline theo Quyển, tham chiếu dữ liệu Truyện cha theo quyền |
| **Bản thảo và Tư liệu** | Dời, sao chép, trích dẫn theo khả năng. Lệnh Tạo chương từ bản thảo chọn ngoài Quyển hoặc một Quyển. Với tư liệu, lọc Dàn ý, bách khoa, nghiên cứu, ghi chú và ảnh độc lập |
| **Cấu trúc** | Thêm Quyển tạo Quyển trống. Chương ngoài Quyển giữ vị trí. **Gom Chương vào Quyển…** chọn từng Chương và một Quyển đích hoặc Quyển mới. Ngoại truyện mặc định bỏ chọn. Danh sách chọn chỉ gồm Chương. Sắp thứ tự và dời Chương trong cùng Truyện/nhánh theo mức đang bật. Xem ảnh hưởng, đánh số lại theo chính sách và hoàn tác cả thao tác. Menu ⋯ của Quyển có **Xóa Quyển** (nội dung về cấp Truyện, Chương giữ chỗ thành Chương ngoài Quyển) và **Lưu trữ cả Quyển…** (rời mạch truyện, khôi phục đúng chỗ ở Thư viện › Lưu trữ). Số Chương theo cấp Truyện; Cài đặt của Truyện › Cấu trúc › Đánh số chọn cách tính cho từng loại Chương ([đặc tả 02/12 §3](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so)) |
| **Công cụ và kiểm tra** | Hiện mức đã chọn, giá trị hiệu lực, nguồn, quyền và điều kiện còn thiếu. Đổi preset/cấu hình qua xem trước, mở mức phủ rà và chọn cách rà khi bật Nâng cao |
| **Cần xử lý** | Mở các việc theo Truyện/Quyển. Lọc theo nguồn, đối tượng và tình trạng, mở đúng căn cứ và lệnh của mô-đun sở hữu |
| **Tiến độ** | Duyệt theo Chương, nhánh, ngôn ngữ, đích. Chọn bản đã lưu và xác nhận/thu hồi Xong nháp, Đã biên tập, Sẵn sàng đăng, ghi lần đăng thủ công khi đã giao. Danh sách Chương đọc sáu nhãn theo tập nhãn Truyện bật, giữ nguồn tiến độ/lần đăng. Khi có lịch, quản lý ngày dự kiến ở đây |
| **Phiên bản và chia sẻ** | Mở bản gốc, bản dịch, revision đã ghim, lần xuất/đọc thử/góp ý hoặc chuẩn bị chương theo quyền |

Thiết kế P02/P03 bổ sung số Quyển, Chương, tiếng và Wiki ở nơi phù hợp, phần giới thiệu có **Xem thêm**, nhóm Quyển có **Hiện thêm** khi quá 10 Chương và các công cụ theo mô-đun đang bật. Luồng tạo tức thì có trên mẫu A0. Hợp đồng tạo, đánh số và bìa theo BS-01–06. [Đặc tả P02/P03](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#22-p02--trang-truyện) · [Đối chiếu BS-01–06](../phat-trien/Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md#thư-viện-và-cấu-hình)

Tiến độ luôn mở theo quyền khi tính năng đã giao, kể cả khi P09 tắt. Lịch sử công bố mở đúng bản đã đăng, còn bản đang viết đi qua Viết tiếp. Số chương và kết quả tra cập nhật từ cấu trúc hiện hành. Tùy chọn theo dõi cá nhân truy ở P10. [09 · Thư viện và Tiến độ](Lilikan-09-Dac-ta-8-mo-dun.md) · [Hồ sơ sáng tác §5–9](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)

### P04 · Soạn thảo · Writing Studio

| Nhóm | Chức năng |
|---|---|
| **Viết và đọc** | Mở trực tiếp nháp/chương, nội dung Wiki hoặc Ý tưởng từ mục danh sách khi tính năng tương ứng khả dụng. Gõ và sửa, chọn, sao chép, cắt/dán, undo/redo, định dạng văn bản, danh sách, trích dẫn, liên kết, dấu phân cảnh, ký hiệu, bảng và ảnh cơ bản theo phạm vi editor. Điều hướng theo tiêu đề/cảnh. Điều chỉnh cỡ chữ, giãn dòng, chiều rộng và ngôn ngữ tài liệu. Giữ Doc, revision, vùng chọn và vị trí cuộn khi chuyển giữa Thường và Tập trung. |
| **Trong đúng Doc** | Tìm–thay một hoặc tất cả, kể cả khi Tìm kiếm toàn kho tắt. Đếm hiện tại theo Doc. Hiện đoạn dài, từ lặp, phân loại và độ phủ khi có. Gợi ý Wiki mở ứng viên để xác nhận trước khi ghi liên kết. |
| **Lưu, lịch sử, xuất** | Tự lưu ngoại tuyến, thử lại khi lỗi, phục hồi mốc đã ghi bền, tiếp tục đúng vị trí. Xem các phiên bản/mốc được hỗ trợ, so hoặc chọn mốc khôi phục theo nghiệp vụ. Sao chép toàn chương và xuất Markdown UTF-8. Mở **Chuẩn bị chương** khi có mô-đun đối chiếu |
| **Mở nội dung cạnh bản văn** | Mặc định một khung có tab. Khi bật khung phụ (Nâng cao), kích hoạt từ khóa Wiki đã liên kết hoặc chọn mục trong danh sách tham chiếu sẽ mở nội dung ở khung nhận. Khi chỉ có một khung, liên kết được hỗ trợ mở đích đọc trong khung chính và giữ đường quay lại. Khung tham chiếu mở ở trạng thái khóa. Mỗi khung có đích, vị trí đọc và lịch sử riêng. Tối đa một khung phụ có vai trò nhận mở nhanh. |
| **Sửa trong nhiều khung/cửa sổ** | Phối hợp một quyền sửa trên mỗi không gian sáng tác. Chốt đầu vào IME và lưu thành công trước khi chuyển quyền, thay nội dung đang sửa hoặc đóng/ẩn khung cần lưu. Khi lỗi, giữ phần đang sửa để xử lý. Các lệnh lưu, hoàn tác và tìm–thay áp dụng đúng nhánh/Doc/phiên bản |
| **Nối với các mô-đun** | Ghi ý nhanh, mở cảnh và Wiki, dẫn tới Cần gắn lại khi neo thiếu hoặc mơ hồ, phân bổ hoặc tách chương có xem trước. Đối chiếu hai/ba bản khi bật M10. Chừa điểm tích hợp AI. |
| **Phiên bản và tiến độ** | Chọn đúng Chapter, Doc, nhánh và revision đã lưu. Gọi lệnh tiến độ/lần đăng của lõi rồi quay lại đúng vùng viết. Mở đúng mốc đã gửi hoặc đã đăng ở chế độ phù hợp. |

Căn cứ 09 ED, ST-01–04, TL-03 và NDO-04/05, 10 DLK-02/03/06/17/20, 15 Bước 3–4, 7F và 10. Số khung là số vùng làm việc. Bố cục hai trang giấy của cùng Doc và cách xếp nhiều tài liệu thuộc phần đang đề xuất cho các đợt sau.

<a id="duyet-nhanh-trong-soan-thao"></a>

#### Duyệt nhanh trong Soạn thảo và P06

Duyệt mục trước hoặc sau cùng loại Chương, Wiki hoặc Ý tưởng theo phạm vi, tìm kiếm, bộ lọc và thứ tự của danh sách nguồn, kể cả khi qua trang. Chương và Ý tưởng duyệt trong Soạn thảo. Hồ sơ mở từ danh sách ngoài Soạn thảo duyệt tại P06. Ví dụ, khi mở một ý từ danh sách **Chưa sử dụng**, lối trước/sau duyệt trong danh sách đó. Lệnh chỉ hiện khi có danh sách nguồn và có đích phù hợp. Khi tới biên, lệnh theo chiều đó không khả dụng. **Quay lại** về danh sách với trạng thái đã giữ.

Mở đúng ID và kiểm tra quyền tại đích. Tác vụ sửa Wiki hoặc Ý tưởng gọi mô-đun sở hữu. Đọc tham chiếu dùng chế độ chỉ đọc và giữ điểm **Viết tiếp**. Duyệt mục trước/sau giữ nguyên trạng thái nghiệp vụ của mục. **Duyệt nhanh** ở P05 chấm Giữ, Để sau, Lưu trữ ngay trên danh sách ý (09 IDEA-08). Nếu có thay đổi chưa lưu khi chuyển mục, chốt IME và đợi lưu thành công. Khi lưu lỗi, giữ nội dung và vị trí đang sửa.

### P05 · Ý tưởng và P06 · Wiki

| Trang | Nhóm | Chức năng |
|---|---|---|
| **Ý tưởng** | Ghi, tìm, tổ chức | Tạo/sửa ý với tiêu đề tùy chọn, tìm theo tên/nội dung/tag, tạo/đổi tên/gỡ tag, lọc theo Tất cả, Độc lập, Trong truyện hoặc gắn với bản thảo hiện tại. Lọc Chưa gắn, Chưa sử dụng, vòng đời và trạng thái sử dụng theo đích |
| **Ý tưởng** | Dùng và duyệt | Gắn/gỡ ở nhiều đích, xem từng nơi dùng, đổi trạng thái của từng liên kết, tham chiếu hoặc tạo bản sao có dấu nguồn. Giữ, Để sau, Lưu trữ ngay trên danh sách ý, khôi phục, hoàn tác và về đúng ý đang xem. Duyệt một phần hoặc toàn bộ ý sang Wiki qua bước xác nhận |
| **Ý tưởng** | Mở rộng | Ưu tiên, bộ lọc đã lưu, xử lý theo lô, neo đoạn/cảnh, gieo–thu hoạch, lịch sử sử dụng theo nhánh và gắn lại đích. Có thể mở từng ý trong khung phụ Studio |
| **Wiki** | Hồ sơ nền | Tạo, sửa, tra theo tên/bí danh/loại/tag, quản lý hồ sơ Dùng chung và riêng theo truyện. Hỗ trợ nhiều loại trên cùng hồ sơ. Hiện nơi dùng và phạm vi ảnh hưởng. Ẩn, lưu trữ, khôi phục theo vòng đời và lịch sử. Sao chép để chỉnh riêng hoặc tham chiếu mục chung |
| **Wiki** | Quan hệ và căn cứ | Ghi quan hệ hai đầu, nguồn/chương/đoạn và nơi sử dụng. Chọn hồ sơ đúng khi bí danh trùng. Nhận phần ý tưởng được duyệt vào hồ sơ mới hoặc có sẵn. Ghi tên, bí danh và thuật ngữ đa ngôn ngữ, trạng thái duyệt và tên đích còn thiếu |
| **Wiki** | Mở rộng | Tra thuộc tính và quan hệ trước/sau/tại mốc hoặc khoảng hiệu lực, lịch sử thay đổi và căn cứ. Quản lý bản chất, vỏ bọc, người biết và phần đã lộ theo vị trí kể. Ưu tiên mốc tiết lộ theo đoạn, sau đó theo phần cảnh đã xác nhận. Mở từ cảnh, sự kiện hoặc Studio với đúng ngữ cảnh và hiện trạng thái thiếu căn cứ khi cần |
| **Wiki** | Tạo, soạn và quan hệ (30/11) | Tạo hồ sơ mở trang trống ở tab Wiki trong P04 (từ tab Wiki của P01, cột Wiki, hoặc thanh nổi trên vùng chọn). **Mục Wiki** gắn nhãn, đi tới mục, thêm hoặc bỏ mục. Quan hệ xem bằng năm sơ đồ: mạng, phả hệ, cấp bậc, cây kỹ năng, nơi chốn; nút chuyển Cơ bản / Nâng cao ở đầu sơ đồ. Bấm một hồ sơ trên sơ đồ để xem quan hệ, cả phần suy ra kèm lý do |
| **Wiki** | Gộp và lối vào Quan hệ (02/12) | Menu ⋯ của hồ sơ › **Gộp với hồ sơ khác…**, hoặc từ đề xuất “Có thể trùng” ở Duyệt Wiki sau Chương, Cần xử lý (24/12: không còn ở Kiểm tra, A1.2 #118): xem độ khớp, chọn đích, chọn trường mâu thuẫn, xem nơi đang dùng. Quan hệ: tab **Quan hệ** trong hồ sơ (theo nhân vật), **＋ tab › Quan hệ** (toàn Truyện), mục **Sơ đồ quan hệ** ở trang Wiki. Gỡ quan hệ hiện cả hai chiều trước khi gỡ ([đặc tả 02/12 §4, §6–7](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#gop-ho-so)) |

Căn cứ 09 IDEA-01–10 và WIKI-01–15 ([đặc tả 30/11](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a15)), 10 DLK-05/07/08/11/12/14, 11 §2–3. Ý tưởng và Wiki có đích tại Truyện hoặc Quyển và dùng được khi chưa có Chương. Wiki nền dùng khi Timeline chưa khả dụng. Tìm hoặc lọc nội bộ dùng cùng phạm vi đó, kể cả khi tắt FTS toàn kho. Mở Ý tưởng vào Studio khi loại nội dung đã được hỗ trợ. Mở hồ sơ Wiki từ Kệ, Truyện/Quyển hoặc danh sách vào P06. Trong Studio, mở Wiki ở khung phụ khi đã giao, hoặc mở đọc và giữ đường về. P05/P06 quản lý danh sách, quan hệ và tác vụ của mô-đun.

### P07 · Timeline và P08 · Tìm kiếm

| Trang | Nhóm | Chức năng |
|---|---|---|
| **Timeline** | Thứ tự kể | Duyệt Truyện/Quyển, Chương, Arc và phần cảnh. **Chưa phân bổ** tạo cảnh hoặc dàn ý với 0 Doc/Chapter. Phân bổ từng phần, giữ phần còn lại và mở đúng văn bản khi có neo. |
| **Timeline** | Căn cứ và dời mục | Gắn Có mặt, Được nhắc, Tham gia sự kiện theo đúng cấp. Mở Cần xử lý và neo cũ, gắn lại khi cần. Dời nhóm cảnh dự kiến hoặc chuyển phần đã neo cùng văn bản theo lệnh có xem trước. Cảnh qua nhiều chương dùng chung ID. |
| **Timeline** | Mở rộng | Làn POV, lịch sử trước truyện, sự kiện và nhiều lần kể, mốc tương đối và dòng thế giới. Lọc theo đối tượng hoặc tuyến. Thử dời mốc, xem ảnh hưởng, chốt và hoàn tác. Dành chỗ cho nhánh, lượt lặp, tầng và hành trình xuyên thời gian |
| **Timeline** | Lịch và thời gian thế giới (30/11) | Bộ lịch của Truyện (làn theo lịch, con trỏ cùng thời điểm theo mọi lịch), tạo và sửa lịch Cơ bản / Nâng cao, gắn đầu và cuối cho cảnh, Timeline theo thời gian thế giới, sự kiện lặp, trình kiểm tra. Cảnh thiếu thời gian vào Việc cần làm, mở được từ Truyện › Cần xử lý và cột công cụ |
| **Tìm kiếm** | Từ khóa và mở nguồn | Tìm ngoại tuyến tiêu đề/nội dung đã lưu, mặc định có dấu, tùy chọn không dấu. Chọn phạm vi, nhóm kết quả theo nguồn có sẵn, xem đoạn trích hoặc tên/bí danh và mở đúng nguồn. Hiện trạng thái chỉ mục đang cập nhật và xử lý khi kết quả đã đổi |
| **Tìm kiếm** | Mở rộng | Lọc nhiều truyện, quyển, loại nguồn, tag, ngôn ngữ và phiên bản. Tìm quan hệ đã xác nhận, cảnh theo Arc/POV/nhân vật/sự kiện hoặc trạng thái Wiki theo mốc/khoảng. Khi có giới hạn tiết lộ, lọc trước khi tạo gợi ý, đoạn trích, bí danh và số kết quả. Thao tác ghi mở ở mô-đun sở hữu |

Căn cứ 09 TL-01–12 ([đặc tả 30/11](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a16)) và TK-01–08, 10 DLK-08–13/22, 12 §1–2. Mốc xảy ra trong thế giới, vị trí kể và phần đã tiết lộ là ba ngữ cảnh cần truyền riêng. Để tra trạng thái, dùng mốc đã chốt. Tìm–thay thuộc P04. Khi tắt Tìm kiếm toàn kho ở phạm vi, ẩn lối P08 tương ứng và vẫn tìm/lọc trong Doc, Wiki, Ý tưởng và Timeline theo khả năng của chúng.

### P09 · Hành trình viết và P10 · Cài đặt

| Trang | Nhóm | Chức năng |
|---|---|---|
| **Hành trình viết** | Phiên và cột mốc | Xem phiên, thời gian viết tích cực, Doc đã làm, mở lại đúng bản. Ghi chú kết phiên, ghi việc thủ công khi hỗ trợ, tạo/đặt tên/ghim/ẩn cột mốc. Lọc toàn thư viện, theo truyện hoặc nháp độc lập |
| **Hành trình viết** | Tiến độ | Đọc số tổng hợp. Mở Chương hoặc Tiến độ ở P02/P03/P04 để sửa. Từ lịch sử mở đúng revision theo đích và ngôn ngữ. |
| **Hành trình viết** | Mở rộng | Đặt hoặc tạm dừng mục tiêu theo kỳ, xem lịch sử và xu hướng, ghim tóm tắt lên Thư viện. Dành đường truy cập các tùy chọn tạm dừng ghi, xuất và xóa dữ liệu cá nhân khi tính năng được giao |
| **Cài đặt** | Ứng dụng và viết | Ngôn ngữ Việt–Anh, vùng/múi giờ nếu áp dụng, tùy chọn editor và phím tắt. Mặc định nghiệp vụ cho Truyện mới. Bố cục và hiển thị cục bộ. Dẫn tới cấu hình Truyện/Quyển theo ngữ cảnh. |
| **Cài đặt** | Vận hành và trợ giúp | Trạng thái kho, gói và độ phủ. Chẩn đoán cục bộ, xem trước khi xuất hoặc gửi. Dẫn đến trợ giúp, phiên bản và cập nhật. **Chuyển kho…** chép, kiểm theo hash rồi đổi đích; khi không thấy thư mục kho, hộp cho chỉ chỗ mới hoặc dựng lại từ bản làm việc ([đặc tả 02/12 §5](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho)). |
| **Cài đặt** | Thư viện chức năng (02/12) | Trợ giúp › **Thư viện chức năng** (cũng mở từ Bảng lệnh): mọi chức năng, số lần mình đã dùng, lần cuối, chức năng chưa khám phá; lọc, nhóm, sắp xếp, kỳ đếm do người dùng chọn. Không gợi ý, không huy hiệu ([đặc tả 02/12 §10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke)). |
| **Cài đặt** | Dữ liệu hoạt động trên máy | Bật hoặc tắt ghi theo phạm vi, đọc lịch sử, xuất hoặc xóa theo lựa chọn riêng. Hiện khoảng chưa đo. Nhật ký cá nhân trong bản sao lưu (mặc định bật); giữ chi tiết quãng viết 3 tháng, 12 tháng hoặc giữ hết, kèm dung lượng đang chiếm; chuỗi ngày viết là tùy chọn của Hành trình viết ([đặc tả 02/12 §9](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky)). |
| **Cài đặt** | Thống kê sử dụng (02/12) | Ghi số lần dùng chức năng trên máy (bật, tắt); gửi thống kê ẩn danh (mặc định không gửi, chỉ khi đồng ý); xem đúng lô sẽ gửi; đổi mã cài đặt; xóa thống kê trên máy. Chỉ gửi khi đã có trang quản lý và chính sách dữ liệu ([đặc tả 02/12 §10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke)). |

Căn cứ 09 HTV-01–08 và NDO-01, 10 DLK-15/18–19/21/23, 14 PT-07/11/12 và §5–6. Studio đọc số theo bản đang mở, Thư viện tổng hợp theo bản chính và Hành trình viết đọc hoạt động đã ghi. Sao lưu theo phiên thuộc lõi lưu trữ kể cả khi Hành trình viết chưa được mở.

Khung điều hướng dùng bốn mục **Thư viện, Tìm kiếm, Trở lại vùng viết, Cài đặt** theo phần nền. **Ctrl+,** mở Cài đặt. **Ctrl+K** là Liên kết, **Ctrl+P** Mở nhanh, **Ctrl+Shift+P** Bảng lệnh (gồm cả Công cụ nâng cao) theo [quyết định 02/12](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo). Trợ giúp nằm trong Cài đặt. Ô **Sao lưu** trên thanh trạng thái mở **Kho và sao lưu** và luôn hiện khi lỗi. Quy tắc cỡ thanh, chủ đề và danh mục phím tại [A1.1–A1.2](../phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md) và [P10](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#26-p10--cài-đặt).

Khi tắt theo dõi tại phạm vi đang dùng, ẩn điểm vào P09 của phạm vi đó và khép quãng ghi cá nhân. P10 vẫn mở lịch sử ở chế độ đọc. Tiến độ và lịch đăng dự kiến mở tại Truyện/Quyển, thời điểm phát hành lấy từ lần đăng đã xác nhận. Viết tiếp và sao lưu dùng trạng thái lõi.

### Chức năng của Ngôn ngữ & đối chiếu theo nơi mở

| Nơi đặt | Chức năng |
|---|---|
| **Doc → Phiên bản & bản dịch** | Ghi ngôn ngữ của Doc và đoạn khi được hỗ trợ. Tạo và đặt tên phiên bản, tạo từ mốc cũ, xem trước phục hồi, chọn bản chính. Tạo hoặc liên kết bản dịch với Doc nguồn và đúng phiên bản/mốc đã dùng |
| **Studio → Đối chiếu** | Chọn hai bản để mở cạnh nhau, thêm bản thứ ba khi có. Xem ngôn ngữ, tên bản, trạng thái lưu và khóa. Điều hướng thủ công trước, bổ sung ánh xạ tách/gộp và cuộn đồng bộ sau. Xem thay đổi ở nguồn hoặc bản dịch kể từ lượt rà, xác nhận đã rà trên đúng hai mốc |
| **Truyện/Quyển → Phiên bản & bản dịch** | Duyệt theo chương và ngôn ngữ, mở đến bản nguồn, bản dịch hoặc lượt rà. Chừa bộ lọc Chưa rà, Đã rà, Cần rà và Thiếu bản nguồn khi có dữ liệu. Tra lịch sử gói và mở lại mốc ghim |
| **Wiki → Tên và thuật ngữ** | Quản lý cách viết, bí danh, thuật ngữ đã duyệt và biến thể. Trong Đối chiếu, tra đúng ngôn ngữ đích và hiện mục còn thiếu tên đích |
| **Studio hoặc Truyện/Quyển → Chuẩn bị chương** | Chọn bản và mốc đã lưu, phần văn bản, người nhận, ngôn ngữ đích và dữ kiện đi kèm. Khi thiếu mốc tiết lộ, dùng mục tác giả duyệt đích danh. Xem trước và xuất đúng nội dung đã duyệt, mở lại từ lịch sử |

Căn cứ 09 NDO-01–07, 10 DLK-03/14/16, 11 §2–4, 15 Bước 7F và 10. Trang phụ cấp truyện có thể mở khi tác giả cần rà nhiều chương. Các thao tác của một Doc vào trực tiếp từ Doc hoặc chương.

## 4. Chỗ dành cho các cấp giao diện khác

Các mục sau xác định **vai trò của điểm vào và đích mở**. Cùng chức năng có thể được gọi từ nhiều trang qua cùng lệnh nghiệp vụ.

| Cấp | Giữ chỗ cho | Quy tắc phân bổ |
|---|---|---|
| **Thanh điều hướng và menu ứng dụng** | Thư viện, Tìm kiếm, lối trở về vùng viết đang có, nhóm công cụ đã khả dụng, Cài đặt/trợ giúp | Một điểm vào dùng chung cho Thư viện và Tìm kiếm. Chuyển nhanh tới Studio nếu đang có phiên. Ý tưởng/Wiki/Timeline nhận phạm vi từ điểm vào. Hành trình viết có điểm vào từ Thư viện. Tập nút thường trực, thứ tự và vị trí được chốt ở bước UI |
| **Điều hướng theo ngữ cảnh** | Truyện, quyển, nhánh, Doc và phiên bản. Đường về cấp cha. Các điểm vào Bản thảo, Ý tưởng, Wiki, Timeline, Tiến độ và Đối chiếu trong phạm vi tương ứng | Hiện đúng nguồn và phạm vi tác vụ. Truyền phạm vi đã chọn khi vào tìm kiếm hoặc công cụ. Giữ đích đang viết khi rời Studio để tra cứu |
| **Trang phụ danh sách** | Bản thảo độc lập, Bản thảo Truyện/Quyển, Dàn ý, Tư liệu và Ảnh, Chương ngoài Quyển, hồ sơ lưu trữ và Cần xử lý | Giữ bộ lọc, vị trí và đường mở đúng ID. Cần xử lý dùng nguồn từng mô-đun. P08 có trang kết quả riêng. |
| **Trang phụ chi tiết** | Phiếu ý tưởng và nơi sử dụng, hồ sơ Wiki và căn cứ, Arc/cảnh/sự kiện, lịch sử Doc, Tiến độ tác phẩm, Phiên bản & bản dịch, lịch sử gói/góp ý và lần đăng | Dành khả năng mở đúng mục theo định danh. Đích sửa thuộc mô-đun sở hữu |
| **Lệnh và công cụ ngắn** | Tạo nháp, ghi ý nhanh, ô tìm nhanh, mở gần đây, định dạng, tìm–thay, xem thống kê Doc, chuyển chương, mở tham chiếu và kết thúc phiên | Dùng ngữ cảnh hiện tại. Ghi nhanh gợi ý gắn với bản thảo đang mở và cho lưu tự do. Các lệnh của editor trỏ khung đang thao tác |
| **Khung phụ trong Studio** | Bản thảo/bản dịch, Wiki, Timeline, Ý tưởng, Ghi chú. Có lối mở trang đầy đủ. Chừa điểm tích hợp chat AI về sau | Chung định danh và nghiệp vụ với trang nguồn. Mỗi khung có lịch sử, vị trí và khóa. Khi mở nơi khác để đọc, giữ điểm Viết tiếp. Khi chỉnh phân tích hoặc ghi chú, lưu đúng chủ sở hữu |
| **Hộp thoại và luồng nhiều bước** | Chọn nhánh/Quyển/revision, đổi bản chính, chọn Dời/Sao chép/Trích dẫn, tạo Chương, chia/gộp, dời nhóm, đổi mức công cụ và gói phục hồi | Giữ nguồn/đích, phần xem trước, lỗi/thử lại và đường về trang gọi. Khi ảnh hưởng tới công bố thực tế, xác nhận đúng đích và revision. |
| **Cửa sổ hệ điều hành và cửa sổ phụ** | Chọn tệp/thư mục, chọn nơi xuất. Giữ khả năng mở cửa sổ đọc hoặc đối chiếu riêng khi cần | Cửa sổ bổ sung nhận ngữ cảnh và chia sẻ một quyền sửa của cùng không gian. Máy tính bảng có thể dùng hai khung khi đủ chỗ. Điện thoại có thể mở từng đích theo luồng ghi ý, đọc, tra Wiki và sửa nhanh theo 12 |
| **Trạng thái vận hành** | Đang tải, rỗng, lỗi, chỉ đọc, khóa, ẩn, tắt, cần xử lý. Riêng trạng thái ghi SQLite, bản sao lưu, chỉ mục và đồng bộ về sau | Chừa điểm hiện trạng thái theo phạm vi bị ảnh hưởng và đường Thử lại/Xem chi tiết. Khi lỗi ghi, giữ phần đang sửa. Khi lỗi sao lưu, vẫn xác định được bản sao hoàn chỉnh gần nhất và mốc lưu trên máy |

**Vị trí đề xuất cho phần mở rộng.** Ghi chú, tư liệu, dàn ý và vấn đề mở có thể xuất hiện theo Doc, hồ sơ hoặc cảnh; ghi chú phiên thuộc Hành trình viết. Tác giả mở chi tiết từ quan hệ nguồn. Gợi ý công cụ chỉ hiện ở ngữ cảnh Truyện/Quyển, ghi lựa chọn Để sau hoặc Bỏ gợi ý này theo máy. Quản lý nhiều nhánh bắt đầu từ ngữ cảnh Truyện và thao tác rẽ ở Timeline. Git/đồng bộ có điểm vào trong quản lý dữ liệu dự án khi khả dụng. AI về sau mở từ Studio, có chỗ chọn/xem trước ngữ cảnh gửi và duyệt từng thay đổi theo đích. Website giới thiệu, tải, mua và hỗ trợ đi theo luồng phát hành riêng của 14 §6 và 15 §11.

## 5. Vị trí của các luồng vận hành dễ nhầm

| Luồng | Điểm vào | Kết quả cần thấy |
|---|---|---|
| **Phục hồi nháp trên máy** | Mở lại ứng dụng hoặc Viết tiếp | Đúng mốc SQLite đã ghi bền, vị trí hợp lệ và trạng thái liên quan. Đường thử lại nếu kho hoặc Doc tạm không mở được |
| **Phục hồi từ bộ tệp dự án** | Thư viện → Nhập/Phục hồi dự án | Chọn tệp, kiểm kê khai, xem trước, kiểm ID/mốc/quan hệ/tài nguyên, nhập xong vào Thư viện và dựng lại chỉ mục. Với dự án đã có, xem phần chênh lệch và chọn giữ SQLite, nhận bản tệp hoặc tạo bản sao |
| **Sao lưu tự động** | Lõi khi kết phiên hoặc tạo bù khi mở. P01/P02/P10 dẫn đến đích và trạng thái | Tách mốc ghi bền, độ phủ gói và lỗi. Gói tự động chụp theo Truyện hoặc mục Thư viện. Lỗi giữ được bộ tệp hoàn chỉnh trước. |
| **Sao lưu/Phục hồi Toàn Thư viện** | P10 Cài đặt › Dữ liệu (độ phủ, thế hệ, phục hồi; P-T05, B4) | Một gói nhiều Truyện tại cùng mốc, gồm cả Dùng chung, nháp và cấu hình. Phục hồi dựng và kiểm kho mới, thêm vào danh sách chọn kho; kho đang mở giữ nguyên, không tự mở kho mới (P-T05 màn 2, sửa 16/12). Luồng hợp nhất với kho đang có dùng xem trước riêng. |
| **Xuất văn bản / xuất bộ tệp / Chuẩn bị chương** | Studio hoặc lệnh ngữ cảnh Doc / Thư viện hoặc Chi tiết Truyện / Studio hoặc Chi tiết Truyện | Lần lượt tạo Markdown của Doc, bộ tệp có thể dựng lại dự án hoặc gói kèm ngữ cảnh đã xem trước. Mỗi luồng ghi đúng phạm vi và mốc. Xuất tệp và gửi đọc thử có lịch sử riêng với lần đăng chính thức |

Căn cứ 09 ED-05/07, NDO-07, HTV-08, 10 §1 và DLK-16/20/21.

## 6. Phạm vi vỏ và ca kiểm điều hướng

| Mốc | Đích và trạng thái cần có |
|---|---|
| **Đặc tả vỏ · PT-02, Bước 2 của 15** | Dùng mã P01–P10 cho bản đồ và dữ liệu mẫu. Lập mẫu truyện, quyển, chương trong/ngoài quyển, nháp độc lập và thư viện trống. Biểu diễn ngữ cảnh, đường quay lại, điểm nhận khung và trạng thái lỗi/khóa/rỗng theo luồng |
| **Phần nền · Bước 0–6 của 15** | Viết tiếp hoặc tạo nháp, một khung có tab, Doc rời/Truyện/Quyển, Chapter theo lệnh riêng, dời từng mục và sao Doc, Lưu trữ, Cần xử lý. Tìm văn bản, lưu/phục hồi, nhập, Markdown và gói theo phạm vi. Bộ công cụ và điểm lắp mô-đun |
| **Mô-đun · Bước 7–10 của 15** | Mỗi mô-đun mở lối vào riêng khi bật: P05 (M1), P06 (M2, M3, M6, M7), P07 (M4, M5), P09 (M8), tiến độ ở P02/P03 (M9), Đối chiếu ở P04 (M10). Phân bổ, dời nhóm, khung phụ, Toàn Thư viện, nhiều đích/edition, nhánh/tầng theo mức Nâng cao và ca kiểm tương ứng |

Các bước của kế hoạch 15 là thứ tự phát triển theo phụ thuộc, không phải đợt phát hành. Phạm vi từng bản sẽ chia sau.

### Ca kiểm điều hướng

1. **Kho trống hoặc chỉ có nháp.** Tạo nháp, viết và lưu. Mở lại bằng Viết tiếp. Tìm cụm từ và trở về đúng vị trí. Dời Doc vào Truyện hoặc Quyển qua Bản thảo và mở cùng ID. Dùng lệnh riêng tạo Chapter ngoài Quyển rồi chuyển vào Quyển.
2. **Nhiều đích mở của Doc.** Mở thường vào bản chính v3, Viết tiếp có điểm hợp lệ vào v5, bản đã gửi mở v3.2. Thử mất neo và đích đã hết hiệu lực. Trên máy mới, mở Doc đã chọn theo lối dự phòng và tìm v5 qua lịch sử phiên bản. Nếu chưa có Doc để chọn, vào Thư viện. Với khung phụ, quay lại đúng vùng mỗi khung và thử lỗi lưu khi đổi quyền. RS-01–03 và RS-17.
3. **Thế giới chưa có Chapter.** Tạo hai Quyển có 0 Chapter. Mỗi nơi có ý tưởng, hồ sơ Wiki và cảnh dự kiến riêng. Mở nguồn Truyện cha được cấp quyền từ cả hai. Tra cùng dữ kiện Dùng chung từ hai Truyện. Kiểm danh sách của từng Quyển, nhãn nguồn và liên kết tới cùng ID. RS-07 và RS-14.
4. **Cảnh qua hai Chương.** Phân bổ một cảnh vào hai Chương, sửa chữ trong vùng còn ánh xạ được rồi thử đoạn mất neo. Cần xử lý chỉ tạo khi cần gắn lại. Đối chiếu tiết lộ trước/sau đoạn xác nhận và tại điểm rẽ giữa cảnh. RS-04–06, RS-08–10 và RS-13.
5. **Cấu hình và rà.** Mở Công cụ và kiểm tra tại Quyển, xem nguồn kế thừa, đổi preset rồi hoàn tác. Bật Nâng cao, chọn chỉ rà thay đổi mới và kiểm độ phủ cũ. Tắt P08 vẫn tìm–thay ở P04 và lọc P05/P06/P07.
6. **Đã đăng và hoạt động.** Chương 8/v2 đã đăng, v3 đang sửa. Đổi Quyển, tắt Hành trình viết rồi mở lịch sử và chỉnh Tiến độ ở P03/P04. P10 xem lịch sử đã đo. Kiểm 60/48/32 và 16 trong kho theo đích và nguồn xác nhận. RS-11/12/16.
7. **Gói bối cảnh.** Chọn bản dịch và bản nguồn đã ghim, giới hạn theo người nhận, xem trước rồi xuất. Mở lại đúng mốc sau đổi bản chính. Khi thiếu mốc tiết lộ, kiểm đường duyệt đích danh. RS-13 và RS-15.
8. **Phục hồi.** Dựng Truyện hoặc Toàn Thư viện trong kho trống theo tính năng đã giao. Kiểm bản thảo, cấu hình nghiệp vụ, ID, neo, bản đã đăng, ảnh và mục Dùng chung. Nhập chọn Quyển sang Truyện khác có chênh lệch cấu hình cần xem trước. Kiểm thử lại khi có ngắt.
9. **Duyệt Thư viện theo phạm vi.** Chọn Truyện ở phạm vi Theo truyện. Tìm hoặc sắp, đổi kiểu xem và số mục, áp dụng bộ lọc nâng cao rồi kiểm chỉ dấu khi bộ lọc thu gọn. Mở một mục bằng chuột hoặc bàn phím, quay lại đúng trang, mục, vị trí cuộn và điểm tập trung bàn phím. Thử kho rỗng, phạm vi Độc lập và nhóm chưa khả dụng.
10. **Duyệt nhanh theo danh sách nguồn.** Duyệt Chương trước/sau qua ranh giới trang trong Studio. Khi Wiki và Ý tưởng được giao, lặp lại với Wiki ở P06 và danh sách Ý tưởng Chưa sử dụng ở Studio. Thử đến đầu/cuối danh sách, mở tham chiếu và gây lỗi lưu khi đang đổi mục. Kiểm nội dung chưa lưu, điều hướng bàn phím, lịch sử đọc và điểm Viết tiếp.

Đối chiếu [ma trận luồng sử dụng](../phat-trien/ma-tran/Lilikan-Ma-tran-luong-su-dung-2026-11-20.xlsx) để chọn ca theo mô-đun. [Hồ sơ giao diện và ma trận điều hướng](../phat-trien/ma-tran/Lilikan-Ho-so-giao-dien-va-ma-tran-dieu-huong-2026-11-20.md) lưu các phương án còn cần thử ở vỏ.

## Tài liệu đối chiếu

- Hành vi, mã chức năng và RS-01–17. [09 · Đặc tả mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md)
- Kho, bộ tệp, lưu bền và trạng thái phục hồi. [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md)
- Bên sở hữu dữ liệu, mức tự quản và điều kiện chia sẻ. [11 · Phân loại dữ liệu và trạng thái](Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md)
- bản Windows và khả năng chuyển sang các nền tảng khác. [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md)
- Luồng UX, công việc, thử nghiệm với tác giả, chẩn đoán và website. [14 · Phân rã công việc và thứ tự triển khai](Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md)
- Vỏ, điểm vào mô-đun, đích mở, quyền sửa và phụ thuộc theo bước. [15 · Kế hoạch phát triển theo mô-đun](Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md)

- Quyết định hợp nhất và hành vi theo phạm vi. [Biên bản quyết định 20/11](Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) · [Phương án xử lý 20 mục](Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md) · [Thiết kế lưu trữ và sao lưu](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) · [Hồ sơ sáng tác](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md)
