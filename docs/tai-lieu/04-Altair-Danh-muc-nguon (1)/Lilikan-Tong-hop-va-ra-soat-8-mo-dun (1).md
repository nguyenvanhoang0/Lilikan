# Lilikan — Tổng hợp kiến trúc và rà soát tám mô-đun

**Phạm vi** · Thư viện, Soạn thảo, Ý tưởng, Wiki, Timeline, Tìm kiếm, Ngôn ngữ & đối chiếu, Hành trình viết  
**Trạng thái** · Đề xuất hợp nhất để rà soát trước khi triển khai

Tám mô-đun mô tả tám nhóm công việc của tác giả. **Kho dữ liệu, điều hướng, neo văn bản, chỉ mục và ghi nhận phiên viết là nền dùng chung.** Một tính năng có thể xuất hiện ở nhiều màn hình, nhưng mỗi loại dữ liệu và mỗi lệnh thay đổi cần có một nơi chịu trách nhiệm.

Bản này gom các quyết định liên mô-đun. Mã yêu cầu trong tám đặc tả được giữ để đối chiếu. Các cách xử lý trong bảng rà soát là đề xuất. Những mục ghi **Cần chốt** có ảnh hưởng trực tiếp đến hợp đồng lưu trữ, tính đúng của kết quả hoặc phạm vi phát hành.

[Phạm vi độc lập](#pham-vi) · [Sơ đồ phối hợp](#so-do) · [Luồng và nơi ghi](#phoi-hop) · [Phần dùng chung](#dung-chung) · [Rà soát mâu thuẫn](#ra-soat) · [Điểm cần chốt](#can-chot) · [Mở rộng](#mo-rong) · [Triển khai và nghiệm thu](#nghiem-thu) · [Đặc tả nguồn](#nguon)

<a id="pham-vi"></a>

## 1. Phạm vi độc lập của tám mô-đun

| Mô-đun | Phần cơ bản dùng được khi các mô-đun khác chưa mở | Phần cần phối hợp | Yêu cầu nguồn |
|---|---|---|---|
| **Thư viện** | Xem và tổ chức truyện, quyển, chương ngoài quyển và bản thảo độc lập. Duyệt mục Dùng chung khi có dữ liệu tương ứng | Viết tiếp và Gần đây lấy dữ liệu từ Soạn thảo. Tóm tắt phiên và cột mốc từ Hành trình viết. Tỷ lệ thành phần từ bộ phân tích | LIB-01–10 |
| **Soạn thảo** | Viết một Doc, định dạng, bảng/ảnh/liên kết, tìm–thay, hoàn tác, lưu, phục hồi, đếm chữ/câu/đoạn, xuất Markdown | Tra Wiki, ghi nhanh Ý tưởng, mở cảnh, mở bản đối chiếu hoặc hồ sơ ở khung phụ. Phân tích thành phần dùng kết quả chung | ED-01–14, NN-01–11, ST-01–04 |
| **Ý tưởng** | Ghi nhanh, phân phạm vi, tag, tìm/lọc, duyệt thẻ, giữ/để sau/lưu trữ và tạo bản sao | Gắn một ý vào nhiều bản thảo, theo dõi từng đích, duyệt sang Wiki, theo dõi gieo/thu hoạch theo cảnh | IDEA-01–10 |
| **Wiki** | Hồ sơ nhân vật, vật phẩm, thuật ngữ, địa điểm, tổ chức và quy tắc. Tên/bí danh, quan hệ cơ bản, nguồn và hồ sơ dùng chung | Nhận ý tưởng đã duyệt, tra từ khóa trong Soạn thảo, trạng thái theo mốc Timeline và tên/thuật ngữ trong gói ngữ cảnh | WIKI-01–09 |
| **Timeline** | Xem chương và cảnh theo thứ tự kể khi có cấu trúc dự án. Có thể lập cảnh, Arc và Timeline dùng chung trước khi viết | Mở đúng đoạn qua Soạn thảo. Với Wiki, hiện ai hoặc vật gì có mặt/được nhắc. Mức nâng cao thêm POV song song, lịch sử thế giới, trạng thái tại mốc, nhánh/vòng lặp | TL-01–09 |
| **Tìm kiếm** | Tra văn bản đã lưu trong phạm vi truyện hoặc bản thảo độc lập bằng chỉ mục cục bộ | Wiki bổ sung hồ sơ và bí danh. Ý tưởng bổ sung nguồn và tag. Timeline bổ sung cảnh/mốc. Tra trạng thái theo khoảng cần Wiki theo thời gian và mốc đủ rõ | TK-01–08 |
| **Ngôn ngữ & đối chiếu** | Ghi ngôn ngữ và quản lý phiên bản có tên trong từng Doc. Ghi quan hệ nguồn–dịch ngay khi chưa có Wiki hoặc Timeline | Soạn thảo cung cấp hai đến ba khung và khóa sửa. Wiki cung cấp thuật ngữ. Timeline cung cấp cảnh/mốc cho rà và gói ngữ cảnh | NDO-01–07 |
| **Hành trình viết** | Ghi và xem cột mốc, ghi chú và mục tiêu thủ công khi bật chức năng tương ứng | Soạn thảo cung cấp tín hiệu phiên. Thư viện đọc tóm tắt và cung cấp vị trí chương. Tiến độ và kho chương dựa trên mốc công việc và đích đăng | HTV-01–08 |

**Điều kiện nền.** Các mô-đun dùng cùng kho cục bộ và định danh. Việc ẩn một màn hình giữ dữ liệu và liên kết đã ghi. Nếu một khả năng thật sự chưa có hoặc dữ liệu đích không khả dụng, giao diện báo rõ và cung cấp lối quay lại luồng cơ bản. Ghi nhận phiên tự động, mở hai đến ba khung, tra Wiki theo mốc và mở kết quả đúng đoạn có các điều kiện riêng trong bảng phối hợp.

<a id="so-do"></a>

## 2. Sơ đồ phối hợp

Mũi tên chỉ nơi cung cấp dữ liệu hoặc lệnh cho nơi dùng. Sơ đồ tập trung vào luồng có phụ thuộc thực tế. Bảng ở mục 3 ghi cụ thể nơi chịu trách nhiệm ghi.

### Viết tiếp, phiên viết và tóm tắt

```mermaid
flowchart TD
  S["Soạn thảo"] -->|"điểm viết tiếp"| L["Thư viện"]
  S -->|"thao tác viết"| B["Bộ đếm phiên"]
  B -->|"phiên và thời lượng"| H["Hành trình viết"]
  H -->|"tóm tắt đã chọn"| L
```

### Ý tưởng, nguồn, cảnh và trạng thái

```mermaid
flowchart TD
  I["Ý tưởng"] -->|"nội dung đã duyệt"| W["Wiki"]
  S["Soạn thảo"] -->|"neo đoạn"| T["Timeline"]
  W -->|"hồ sơ và định danh"| T
  T -->|"sự kiện và mốc"| W
  T -->|"cảnh và mốc"| K["Tìm kiếm"]
  W -->|"hồ sơ và hiệu lực"| K
```

Wiki và Timeline trao đổi hai loại dữ liệu qua hợp đồng chung. Hồ sơ Wiki có thể tồn tại trước Timeline. Sự kiện Timeline có thể tồn tại trước hồ sơ Wiki. Việc trao đổi khi có dữ liệu không tạo điều kiện khởi động vòng tròn.

### Phiên bản, thuật ngữ và gói chương

```mermaid
flowchart TD
  D["Kho tài liệu"] -->|"Doc, phiên bản và lần lưu"| N["Ngôn ngữ & đối chiếu"]
  N -->|"chọn bản và phạm vi rà"| S["Khung Soạn thảo"]
  W["Wiki"] -->|"thuật ngữ và giới hạn tiết lộ"| N
  T["Timeline"] -->|"cảnh và thứ tự kể"| N
  N -->|"bản đã xem trước"| G["Gói ngữ cảnh"]
```

Các luồng tương ứng là **Viết tiếp** và **Phiên** ở hàng PH-01–02, **Duyệt Ý tưởng**, **Hiện diện** và **Tra trạng thái** ở PH-03–06, rồi **Đối chiếu** và **Gói chương** ở PH-07–08.

<a id="phoi-hop"></a>

## 3. Luồng cần phối hợp và nơi ghi dữ liệu

| Mã | Luồng | Nơi ghi và dữ liệu chia sẻ | Khi thiếu dữ liệu hoặc mô-đun |
|---|---|---|---|
| PH-01 | **Viết tiếp và Gần đây** | Vỏ/Soạn thảo ghi điểm viết tiếp theo Doc, phiên bản và neo. Lịch sử nhận sự kiện mở thành công, vai trò khung và lần lưu nội dung thật | Giữ vị trí hợp lệ gần nhất. Tài liệu chỉ mở tham chiếu hiện trong lịch sử nếu đã ghi, nhưng đích Viết tiếp vẫn theo khung chính |
| PH-02 | **Phiên viết và tiến độ** | Bộ đếm ghi phiên và tín hiệu viết. Hành trình ghi mục tiêu/cột mốc. Lõi dự án giữ trạng thái chương đã xác nhận. Thư viện đọc tóm tắt | Có thể ghi cột mốc hoặc việc thủ công. Hiện rõ chưa có số đo và dữ liệu thiếu |
| PH-03 | **Ý tưởng thành Wiki** | Ý tưởng cung cấp nội dung được chọn. Wiki ghi hồ sơ/thuộc tính đã duyệt cùng nguồn. Kho liên kết ghi quan hệ có ID và khóa chống lặp | Vẫn giữ ý tưởng và các trạng thái dùng riêng theo đích. Tạo Wiki thủ công vẫn khả dụng |
| PH-04 | **Ai hoặc vật gì có mặt/được nhắc** | Kho liên kết ghi loại quan hệ, ID Wiki, phạm vi chương/cảnh và căn cứ. Timeline hiển thị, Soạn thảo đề xuất và xác nhận qua cùng lệnh | Căn cứ cấp chương hiển thị ở cấp chương. Timeline cơ bản vẫn duyệt cấu trúc khi thiếu Wiki |
| PH-05 | **Trạng thái tại mốc** | Timeline ghi sự kiện, trục và mốc. Wiki ghi thuộc tính/quan hệ cùng hiệu lực. Bộ đánh giá hiệu lực dùng cả hai | Hiện hồ sơ tổng quan hoặc cần đối chiếu khi chưa biết mốc, nhánh hoặc hiệu lực |
| PH-06 | **Tìm và mở đúng chỗ** | Nguồn sở hữu ghi nội dung và neo. Chỉ mục đọc dữ liệu đã lưu theo phạm vi/phiên bản, trả ID và đích mở | Giữ tìm nội dung đang có. Kết quả cũ được đối chiếu lại khi mở. Neo mơ hồ cho chọn lại |
| PH-07 | **Mở và rà bản dịch** | Kho tài liệu ghi Doc–phiên bản–lần lưu. Ngôn ngữ & đối chiếu ghi nguồn, ánh xạ và lượt rà. Soạn thảo điều phối khung và lệnh chỉnh sửa | Mở song song và cuộn độc lập khi thiếu ánh xạ. Hiện nguồn thiếu hoặc cần rà |
| PH-08 | **Chương kèm ngữ cảnh** | Mô-đun Đối chiếu kết hợp bản đã lưu, thuật ngữ Wiki và ngữ cảnh Timeline. Dịch vụ xuất tạo đúng nội dung tác giả đã duyệt | Cho chọn ngữ cảnh thủ công. Phần chưa xác định giữ ngoài bản xuất giới hạn tới khi tác giả duyệt |
| PH-09 | **Gieo và thu hoạch** | Ý tưởng ghi các lượt dùng. Timeline ghi cảnh/sự kiện. Quan hệ phân biệt gieo, gợi lại và thu hoạch theo đích | Có thể ghi ý dự định trước. Mốc mất đích hiện cần gắn lại |

<a id="dung-chung"></a>

## 4. Mục có thể hòa vào mô-đun khác hoặc lõi chung

| Mục giao nhau | Nơi thực hiện chung | Màn hình dùng lại |
|---|---|---|
| Quản lý Doc, phiên bản, tệp đính kèm, lưu, phục hồi | **Kho tài liệu** | Soạn thảo là nơi viết và đổi bản. Thư viện mở bản chính hoặc bản đang viết. Đối chiếu chọn các bản cần so |
| Duyệt bên cạnh tài liệu, bố cục và khóa sửa | **Soạn thảo / vỏ** | Khung Wiki, ý tưởng, ghi chú, Timeline, bản dịch dùng cùng quy tắc, gọi lệnh của mô-đun sở hữu |
| Tìm trong danh sách Ý tưởng, tìm Wiki, tìm toàn truyện | **Chỉ mục và API truy vấn chung**, khi nguồn đã tích hợp | Mỗi mô-đun giữ ô tìm theo ngữ cảnh. Soạn thảo giữ tìm–thay trong bản đang sửa |
| Ghi “có mặt/được nhắc”, gắn nguồn, tìm quan hệ | **Kho liên kết theo loại** với quy tắc từ mô-đun sở hữu | Timeline, Wiki, Soạn thảo và Tìm kiếm đọc cùng quan hệ đã xác nhận |
| Tên/thuật ngữ đa ngôn ngữ | **Wiki** | Đối chiếu, Soạn thảo, Tìm kiếm và gói chương đọc tên đã duyệt theo ngôn ngữ |
| Đếm phiên và phân tích nội dung | **Bộ đếm phiên** và **bộ phân tích văn bản** dùng chung, mỗi bộ có hợp đồng riêng | Thư viện đọc tóm tắt, Hành trình xem phiên/xu hướng, Soạn thảo xem phép đo của bản đang mở |
| Thẻ cột mốc, mục tiêu và tiến độ | **Hành trình viết** cho dữ liệu cá nhân. **Lõi dự án** cho mốc trạng thái chương | Thư viện hiển thị tóm tắt, Hành trình viết cung cấp chi tiết |
| Sao chép/xuất chương và xuất chương kèm ngữ cảnh | **Dịch vụ xuất** với đầu vào đã chốt theo lần lưu | Soạn thảo phát lệnh xuất nhanh. Đối chiếu chuẩn bị ngữ cảnh và bước xem trước |
| Lọc bí mật theo chương hoặc người nhận | **Quy tắc tiết lộ chung**, lấy dữ kiện từ Wiki và vị trí kể từ Timeline/lõi dự án | Tìm kiếm, gói chương, Wiki theo chương |
| Ghi chú ngắn, quyết định và nhắc việc | **Ghi chú theo ngữ cảnh** có thể dùng chung kiểu bản ghi và lệnh mở | Soạn thảo, Ý tưởng, Hành trình. Chốt ranh giới dữ liệu trước khi thêm mô-đun Ghi chú riêng |

<a id="ra-soat"></a>

## 5. Mâu thuẫn, chỗ lệch và cách xử lý đề xuất

| Mã | Loại | Điểm đối chiếu | Đề xuất áp dụng và ca kiểm tra |
|---|---|---|---|
| RS-01 | Lệch khóa ghi | ST-03 nói cùng định danh chỉ một khung được sửa. NDO-04 cho sửa hai phiên bản khác nhau của cùng Doc | Khóa ghi theo **Doc–phiên bản**. Hai cửa sổ cùng bản phải chia sẻ khóa, hai phiên bản khác nhau được sửa riêng. Thử lưu, hoàn tác và phục hồi trong cả hai trường hợp |
| RS-02 | Lệch mức sử dụng | NDO-04 gọi hai đến ba khung là cơ bản, còn ST-01 đặt khung phụ ở nâng cao | Tách mức của tính năng và điều kiện trình bày. Quản lý và chọn bản thuộc mức cơ bản của Đối chiếu. Khung phụ là điều kiện triển khai để mở song song. Làm hai khung trước, ba khung sau |
| RS-03 | Thiếu trường | LIB-05/08 nêu Doc và vị trí, còn NDO-02/04 đòi đúng phiên bản | Điểm Viết tiếp mang Doc, phiên bản và neo. Mở thông thường dùng bản chính. Tài liệu tham chiếu và khung phụ giữ điểm đọc riêng. Thử viết trên v1 khi v2 là bản chính |
| RS-04 | Lệch cấp quan hệ | TL-04 phân biệt chương/cảnh, trong khi phần hợp đồng đề cập cả sự kiện. TK-06 cho đọc liên kết từ sự kiện | Ghi riêng **hiện diện trong cảnh** và **tham gia sự kiện**. Cảnh kể lại trận chiến có thể nhắc người tham gia mà họ không có mặt trong cảnh kể. Hiện kết quả gián tiếp có nguồn và tùy chọn mở rộng |
| RS-05 | Lệch cấp làm việc | Thư viện tổ chức chương/tài liệu, đối chiếu cho nhiều Doc ngôn ngữ, Hành trình đếm chương, Timeline neo cảnh vào Doc | Đề xuất **mục chương ổn định → các Doc ngôn ngữ → các phiên bản**. Cảnh có ID nghiệp vụ riêng, neo theo từng Doc–phiên bản. Thử đổi bản chính, gắn bản dịch và chuyển chương sang quyển khác |
| RS-06 | Trùng trách nhiệm ghi | Wiki mở liên kết nguồn, Timeline hiện quan hệ chương/cảnh, Soạn thảo xác nhận từ khóa, Tìm kiếm đọc cả ba | Thống nhất lệnh ghi liên kết theo loại và quy tắc hợp nhất trùng. Mỗi liên kết có mức chương/cảnh/đoạn, ID và căn cứ. Phân biệt gợi ý nhận diện với liên kết tác giả đã xác nhận |
| RS-07 | Dễ đồng nhất trạng thái | IDEA-06 dùng **Đã dùng** ở đích. WIKI-05 tạo hồ sơ chính thức | Tách **Đã đưa vào Wiki** khỏi **Đã dùng trong bản thảo** và khỏi trạng thái chính thống theo mạch. Lưu một phần ý vào Wiki và kiểm tra phần chưa đưa cùng trạng thái bản thảo |
| RS-08 | Thiếu quy ước hiệu lực | WIKI-07, TL-07 và TK-07 có mốc/khoảng nhưng chưa chốt cùng cách xử lý đầu/cuối khoảng | Đề xuất khoảng hiệu lực gồm đầu và loại cuối khi biết đủ mốc. Giao diện phân biệt trước/sau sự kiện và quy đổi bộ chọn ngày rõ ràng. Giữ riêng hết hiệu lực, chưa biết và có xung đột. Thử đúng mốc trả kiếm |
| RS-09 | Thiếu thứ tự ưu tiên | Trạng thái có thể cùng tồn tại, thay thế hoặc chồng mốc. Tìm kiếm cần xác định có lúc/suốt khoảng | Wiki khai báo kiểu thuộc tính đơn trị hoặc đa trị. Với giá trị đơn trị xung đột, trả kết quả cần đối chiếu. Dùng cùng hàm đánh giá cho Wiki, Tìm kiếm và gói ngữ cảnh |
| RS-10 | Lệch nghĩa khi dời | Timeline phân biệt dời cảnh kể và dời mốc. Wiki có mốc neo theo sự kiện và mốc độc lập | Lệnh dời ghi rõ trục và kiểu neo. Dời cảnh có thể đổi thứ tự tiết lộ. Dời sự kiện tác động bản ghi neo theo sự kiện. Xem vùng ảnh hưởng, kiểm tra phiên bản trước lúc lưu và hoàn tác theo thao tác |
| RS-11 | Trùng mặt hiển thị | LIB-09/10, Soạn thảo và HTV-01/06 cùng nói về đo và hiển thị | Soạn thảo hiện chỉ số bản hiện tại. Hành trình sở hữu xu hướng/tiến độ cá nhân. Thư viện đọc số tổng hợp. Tỷ lệ thành phần có phiên bản, đơn vị và độ phủ, lấy từ bộ phân tích chung |
| RS-12 | Dễ đếm trùng hoặc sai kỳ | Thư viện và Hành trình tính theo phạm vi lúc viết, nhưng bản thảo có thể chuyển truyện hoặc mở nhiều khung | Tính phiên theo ID phiên và thời gian hoạt động hợp lệ. Ghi phạm vi tại lúc viết. Độ dài hiện tại theo bản chính và vị trí hiện tại. Phân biệt nhập thật, dán, khôi phục và ghi thủ công. Thử chuyển bản thảo sau một phiên |
| RS-13 | Thiếu chính sách đọc | Tìm kiếm và gói xuất cùng giới hạn tiết lộ. Wiki có tên gốc, tên thật và bí mật | Lọc trước khi tạo đoạn trích, gợi ý, số kết quả, siêu dữ liệu hoặc tên tệp. Dữ kiện chưa rõ phạm vi cần người dùng duyệt riêng khi xuất. Thử bí danh bí mật và vừa đổi thứ tự cảnh |
| RS-14 | Thiếu phân tách dữ liệu | Mục Dùng chung được mở ở Thư viện, mô-đun sở hữu viết dữ liệu. Chuyển phạm vi có thể làm mất tham chiếu | Lõi xác thực phạm vi sở hữu và tham chiếu. Mô-đun sở hữu phê chuẩn thay đổi nội dung. Khi dời bản ghi đã được nhiều truyện dùng, báo đích chịu ảnh hưởng và chọn giữ chung, chuyển hoặc sao chép |
| RS-15 | Thiếu điểm chốt bản | Lượt rà, lượt đăng và gói xuất đều cần xác định chính xác lần lưu. Các bản mang tên có thể tiếp tục sửa | Giữ tham chiếu tới lần lưu hoặc bản chụp được ghim. Đổi tên/đặt bản chính không đổi bản đã đăng hay đã xuất. Chuyển trạng thái **Cần rà** theo nguồn thực sự đã chọn |
| RS-16 | Thiếu phân loại tiến độ | HTV-04/08 có viết, biên tập, đăng và kho dự trữ, trong khi xuất chương đặt ở Soạn thảo/Đối chiếu | Theo dõi các mốc riêng. Đăng cần xác nhận và lưu đích, ngày, bản đã đăng. Kho chương dự trữ tính từ chương sẵn sàng chưa đăng tại đích. Xuất chương ghi thành hoạt động xuất |
| RS-17 | Thiếu trạng thái khả dụng thống nhất | Một số đặc tả dùng ẩn, tắt, chưa khả dụng và mất đích với ý khác nhau | Giao diện phân biệt **ẩn giao diện**, **chưa bật khả năng**, **thiếu quyền ghi** và **thiếu bản ghi đích**. Chức năng đang giữ dữ liệu cần bảo toàn phiên đang sửa khi đổi cấu hình |

<a id="can-chot"></a>

## 6. Hợp đồng còn thiếu cần chốt

| Mức | Điểm cần chốt | Kết quả cần có trước khi làm tiếp |
|---|---|---|
| **P0** | **Định danh và phạm vi** | Bảng ID cho truyện, quyển, mục chương, Doc, phiên bản, lần lưu, cảnh, ý tưởng, Wiki, sự kiện. Quy tắc dùng chung, di chuyển và sao chép |
| **P0** | **Lưu, phục hồi, nâng cấp** | Chọn bản ghi gốc trong mô hình tệp + SQLite. Đề xuất tệp dự án giữ dữ liệu sáng tác, SQLite giữ chỉ mục dựng lại được. Chốt ghi nguyên tử, thứ tự xác nhận lưu, cách thử ngắt giữa chừng, chuyển đổi định dạng và đọc an toàn bản cũ |
| **P0** | **Vòng đời liên kết và tài nguyên** | Quy tắc lưu trữ, xóa mềm, khôi phục, gỡ liên kết, giữ đích đã mất và dọn tài nguyên được tham chiếu bởi bản cũ hoặc lần rà. Hợp đồng neo văn bản khi dời, xóa, trùng trích dẫn hoặc đổi phiên bản |
| **P0** | **Hợp đồng mở/sửa/lưu** | Xác định ai ghi từng dữ kiện, lệnh nào có xác nhận, cách chống ghi lặp và xử lý hai cửa sổ cùng sửa. Cùng một sự kiện lưu đi vào Gần đây và chỉ mục đúng một lần |
| **P0 trước chia sẻ** | **Ngữ cảnh và tiết lộ** | Thứ tự ưu tiên của phạm vi tác giả chọn, bản văn đã kể, quyền ghi và người nhận. Xem trước và xuất dùng cùng bản dữ liệu đã duyệt |
| **P1 trước tra thời gian** | **Mốc kể, mốc thế giới, mốc biết** | Quy ước đầu/cuối, trước/sau, thời gian tương đối, giá trị chưa xác định. Chốt mối nối giữa cảnh thuật lại, sự kiện và dữ kiện được tiết lộ |
| **P1 trước thống kê nâng cao** | **Số liệu và phạm vi cá nhân** | Chốt phiên, ngưỡng không hoạt động, quy tắc đếm theo ngôn ngữ và khôi phục phiên khi app đóng lỗi. Chốt quyền xem, tắt ghi và dọn lịch sử phiên cục bộ |
| **P1** | **Chỉ mục và nhập dữ liệu** | Dựng lại và đối chiếu bản đã lưu, xem trạng thái đang lập chỉ mục. Quy định nhập thử, kiểm tra ID/phạm vi và xem lỗi trước khi ghi hàng loạt |
| **P1** | **Sao lưu và đồng bộ** | Kiểm thử phục hồi toàn dự án gồm Doc, mốc được ghim và tài nguyên. Giữ tách lưu ngoại tuyến với trạng thái đồng bộ. Chốt xử lý xung đột bản ghi trước khi bật đồng bộ |

<a id="mo-rong"></a>

## 7. Mở rộng từ những gì đã có

| Mở rộng | Dùng lại tiền đề | Khi đáng làm |
|---|---|---|
| **Rà vùng ảnh hưởng** | Liên kết có nguồn, neo đoạn, thay đổi phiên bản, Timeline và Wiki | Sau khi xác định được đường nối từ thay đổi tới đúng cảnh/hồ sơ. Bắt đầu với dời mốc, đổi tên và di chuyển chương |
| **Danh sách chi tiết còn bỏ ngỏ** | Liên kết gieo/thu hoạch, trạng thái ý tưởng và lựa chọn tác giả | Có dữ liệu xác nhận theo cảnh. Cho người viết giữ một mục cố ý bỏ ngỏ |
| **Tìm dấu vết nhân vật hoặc vật phẩm** | Quan hệ có mặt/được nhắc, thứ tự chương, hiệu lực Wiki | Sau khi khai báo phạm vi dữ liệu đã gắn. Kết quả có thể hiện “chưa ghi nhận xuất hiện trong 20 chương” cùng độ phủ |
| **Bảng chuẩn bị viết tiếp** | Điểm viết tiếp, ghi chú ghim, quyết định gần nhất và hồ sơ liên quan | Sau khi Thư viện mở đúng doc/phiên bản. Cho tác giả chọn phần hiển thị |
| **Nhập có cấu trúc cho truyện dài** | Lược đồ Wiki/Timeline, ID và kiểm tra quan hệ | Sau khi hợp đồng lưu ổn định. Tập thử gồm trùng ID, mục thiếu, tên trùng, tham chiếu vòng hoặc mốc chưa rõ |
| **Hồ sơ dùng chung có phần riêng theo truyện** | Phạm vi sở hữu, tham chiếu, biến thể và chính thống | Khi nhiều truyện dùng chung thế giới nhưng cần dữ kiện riêng. Bắt đầu từ hồ sơ riêng có nguồn chung |
| **Chế độ xem theo mục đích** | Làn POV, bộ lọc Timeline, trạng thái và dấu vết | Sau một dòng thế giới đã dùng tốt. Mở thêm góc nhìn nhân quả, cảm xúc hoặc người đọc theo dữ liệu đã ghi |

<a id="nghiem-thu"></a>

## 8. Thứ tự triển khai và ca nghiệm thu liên mô-đun

| Đợt | Việc làm | Ca nghiệm thu |
|---|---|---|
| **1 · Nền và viết tiếp** | ID, phạm vi, ghi/lưu/khôi phục, vỏ Thư viện và Soạn thảo. Dựng dữ liệu mẫu và phép đo song song | Mở bản thảo độc lập, sửa và lưu, ngắt trong lúc ghi, phục hồi, viết tiếp rồi đưa vào truyện. ID, phiên bản, vị trí và lịch sử còn nhất quán |
| **2 · Ba luồng có thể đi song song** | Ý tưởng và Wiki độc lập. Tuyến kể và neo cảnh. Tìm trong truyện và ghi phiên | Một ý gắn vào hai bản thảo. Một cảnh có thể lập trước khi viết. Một phiên không bị đếm lại khi mở cùng tài liệu ở khung phụ |
| **3 · Liên kết và đối chiếu** | Duyệt ý thành Wiki, gắn hiện diện, đọc ở nhiều nơi. Doc–phiên bản, bản dịch, hai khung rồi ba khung. Tóm tắt tiến độ | Gắn một ý vào Wiki và giữ nguyên trạng thái dùng của bản thảo. Tìm đúng nhân vật ở cấp cảnh. Mở VI v1, VI v2 và EN v1, lưu và hoàn tác đúng đích |
| **4 · Thời gian và ngữ cảnh** | Một dòng thế giới, POV, Wiki theo hiệu lực, tìm theo cảnh/khoảng, gói chương và giới hạn tiết lộ | Một trận chiến qua hai POV. Dời cảnh kể đổi vị trí tiết lộ. Dời sự kiện hiện đúng trạng thái bị ảnh hưởng. Tìm có lúc/suốt khoảng cho hai kết quả đúng. Xuất bản đã duyệt không lộ dữ kiện ẩn |
| **5 · Mở rộng có điều kiện** | Nhánh, vòng lặp, du hành, nhập hàng loạt, phân tích sâu và các chế độ xem chuyên biệt | Cùng một mốc lịch có nhiều lượt lặp. Truy vấn đúng lượt. Nhập lại một lượt sau lỗi giữ dữ liệu nhất quán và không nhân đôi bản ghi |

**Bộ đo dùng chung.** Đo thời gian sẵn sàng viết lại, tỷ lệ phục hồi bản đã xác nhận, thời gian tìm kết quả đầu tiên, tỷ lệ mở đúng neo, độ trễ khi bật thêm hai khung và thời gian lập vùng ảnh hưởng. Dùng cùng bộ truyện mẫu và cấu hình máy để so giữa các đợt. Đo cả luồng nhỏ và luồng nhiều chương. Mỗi phép đo ghi phiên bản app, cấu hình máy, phạm vi dữ liệu thử, kết quả và thời lượng. Chốt ngưỡng sau khi đo trên máy mục tiêu. Lịch sử sáng tác cá nhân vẫn là dữ liệu của người viết.

<a id="nguon"></a>

## 9. Đặc tả nguồn

- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](https://chatgpt.com/library?file_id=libfile_d2911c61e01c81918362c3712c2fe8ac&account_id=personal)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](https://chatgpt.com/library?file_id=libfile_2935b42d4910819181fb751d54882a92&account_id=personal)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](https://chatgpt.com/library?file_id=libfile_905ca5d545dc8191896efe2529fae5ca&account_id=personal)
- [Lilikan-06-Dac-ta-mo-dun-Tim-kiem.md](https://chatgpt.com/library?file_id=libfile_3a7eae74f4cc8191a5bc2fb86e8a57ca&account_id=personal)
- [Lilikan-07-Dac-ta-mo-dun-Ngon-ngu-va-doi-chieu.md](https://chatgpt.com/library?file_id=libfile_711313786244819192c23380a851e138&account_id=personal)
- [Lilikan-08-Dac-ta-mo-dun-Hanh-trinh-viet.md](https://chatgpt.com/library?file_id=libfile_e2a05a8838cc8191998ca8ae4f814579&account_id=personal)
