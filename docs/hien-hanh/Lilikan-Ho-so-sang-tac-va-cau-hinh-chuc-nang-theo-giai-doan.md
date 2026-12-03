# Lilikan · Hồ sơ sáng tác, giai đoạn tác phẩm và cấu hình chức năng thích ứng

**Bản hợp nhất ngày 20/11/2026**

Tài liệu mô tả cách tác giả bắt đầu, thay đổi môi trường viết và chỉnh cấu trúc tác phẩm theo từng giai đoạn. Nghiên cứu quy trình và các tình huống sử dụng làm căn cứ cho thiết kế. Các quyết định nghiệp vụ và phạm vi triển khai lấy từ hai tài liệu ngày 20/11. Tần suất hành vi, tham số thử và hiệu năng cần kiểm chứng qua bản chạy và người dùng. [Biên bản quyết định 20/11](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Phương án xử lý 20 mục](https://chatgpt.com/library?file_id=libfile_92c3fa33f1248191840a0177906870ab&account_id=personal)

## 0. Nguyên tắc thiết kế

1. Tác giả có thể bắt đầu bằng ý tưởng, nháp, dàn ý hoặc thế giới. Phương pháp viết, tình trạng tác phẩm, công cụ và chính sách kiểm tra là các lựa chọn riêng.
2. Một Quyển có đầy đủ năng lực sáng tác trong Truyện cha. Truyện có thể gồm Quyển đã đăng, Quyển đang viết và ngoại truyện chỉ mới có Timeline. Nháp thuộc Truyện hoặc Quyển có thể tồn tại lâu dài trước khi thành Chương.
3. Thư viện cấp bộ mặc định lúc tạo Truyện. Quyển kế thừa theo từng lựa chọn của Truyện và có thể chọn mức công cụ riêng. Quy tắc nghiệp vụ đi cùng tác phẩm. Bố cục, Viết tiếp và nhật ký cá nhân theo máy.
4. Sắp xếp bằng ID ổn định và đánh giá quan hệ thực sự bị chạm. Thứ tự kể, mốc thế giới và phần độc giả đã biết có nguồn riêng. Lưu an toàn, quyền và toàn vẹn thuộc lõi.
5. Tiến độ và lần đăng thuộc Chương và bản nội dung được xác định. Hành trình viết đọc tiến độ để tổng hợp và quản lý phần theo dõi cá nhân.
6. Phần nền (N1–N6 ở [09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun)) gồm Viết tiếp, tổ chức nháp/Chương, một khung viết có tab, tìm văn bản, nhập/xuất, phục hồi và bộ công cụ. Hợp đồng cấu hình, vị trí, lịch sử, neo và phát hành thiết kế sớm vì mọi mô-đun dùng chung. Phạm vi phát hành chưa chia (02/12).

---

## 1. Căn cứ từ tài liệu nghiên cứu đã có

### 1.1. Vòng đời thực tế không tuyến tính

Tài liệu nguồn mô tả 18 hoạt động `WF-01` đến `WF-18`, từ nảy sinh/thu thập ý tưởng, hình thành tác phẩm, lập kế hoạch, nghiên cứu, xây thế giới, soạn nháp, ghi chú, đọc lại, biên tập, kiểm tra nhất quán, nhận phản hồi, chuẩn bị/phát hành, tiếp nhận độc giả, quay lại/mở rộng tới tái sử dụng/chuyển thể. Một phiên làm việc có thể xen kẽ nhiều hoạt động; hai tác giả cùng viết truyện dài có thể chọn mức quản lý hoàn toàn khác nhau. **Không suy ra rằng mọi truyện đều phải đi tuần tự qua 18 bước.** [Nguồn: Lilikan-01, §1]

### 1.2. Tám chiều mô tả cách làm việc, không phải tám loại người cố định

| Chiều trong nguồn | Những biến thể được ghi nhận | Hệ quả cho Lilikan (đề xuất) |
|---|---|---|
| 1. Điểm khởi đầu | Nhân vật; thế giới; cốt truyện/kết thúc; cảm xúc/hình ảnh; câu hỏi; thể loại; tác phẩm nguồn; thử thách | Khởi tạo được từ bất kỳ tài liệu/ý tưởng/sự kiện nào, không ép có Chapter |
| 2. Mức lập kế hoạch | Plotter; pantser/discovery; plantser; rolling outline; reverse planning; kế hoạch phân tầng | Preset khác nhau về mức xuất hiện của dàn ý/nháp/Timeline |
| 3. Thế giới ↔ truyện | World-first; story-first; song song; worldbuilding độc lập | Wiki/Timeline độc lập với chương, có thể liên kết sau |
| 4. Thứ tự viết | Tuyến tính; phi tuyến; cao trào trước; theo POV/tuyến; theo phần việc; quay lại bổ sung | Document độc lập, di chuyển nhóm, trật tự kể tách khỏi chronology |
| 5. Soạn nháp và sửa | Viết nhanh rồi sửa; sửa khi viết; viết lại nháp thô; sửa cấu trúc trước câu chữ | Có chế độ tập trung và biên tập mà không đổi dữ liệu lõi |
| 6. Tổ chức tư liệu | Trí nhớ; một/nhiều doc; thẻ/bảng; Wiki; spreadsheet; script; sổ | Hỗ trợ tài liệu tự do và cấu trúc tùy chọn, tránh nhập lặp |
| 7. Nhịp làm việc | Theo lịch; chỉ tiêu chữ; theo cảm hứng; thời gian rảnh; vừa viết vừa đăng | Cấu hình hành trình viết/kho chương/nhắc việc là tùy chọn |
| 8. Phản hồi/cộng tác | Viết riêng; beta reader; nhóm; biên tập viên; đồng tác giả; thế giới chung | Chia sẻ, phân quyền, bản đọc thử, phản hồi bật khi cần |

[Nguồn: Lilikan-01, §2]

### 1.3. Các giới hạn nhận định

- Tài liệu nguồn là tổng hợp nghiên cứu, ca quan sát và bài thử đề xuất; các nguồn khác nhau về quần thể khảo sát. Không được suy ra tỷ lệ phổ quát của mọi tác giả. [Lilikan-01, §3 và §7]
- Một tác giả có thể thay đổi phương pháp giữa các truyện, giữa các quyển, hoặc ngay trong một phiên viết.
- **Kinh nghiệm của tác giả, độ phức tạp dữ liệu và mức phức tạp giao diện là ba chiều riêng.** Không suy diễn “người mới = dự án đơn giản”, hoặc “tác giả lâu năm = thích mọi công cụ nâng cao”.
- Trạng thái *đang viết*, *đã biên tập*, *đã đăng* phải tách nhau; tài liệu nguồn dùng ví dụ giả định 60 chương viết, 48 chương biên tập, 32 chương công bố, không coi là một tỷ lệ khảo sát. [Lilikan-01, §4]

---

## 2. Mô hình bốn trục độc lập

| Trục | Câu hỏi giải quyết | Ví dụ | Không nên dùng để suy ra |
|---|---|---|---|
| **A. Phương pháp sáng tác** | Tác giả muốn làm việc như thế nào? | Pantser + phi tuyến + world-first | Truyện chưa có chương hoặc đã xuất bản |
| **B. Tình trạng tác phẩm** | Dữ liệu nào thực sự tồn tại và ở mức hoàn thiện nào? | 150 sự kiện, 0 chương; 60 bản nháp; 12 chương đã đăng | Tác giả bắt buộc phải dùng công cụ nào |
| **C. Công cụ/khu vực làm việc** | Tác giả muốn thấy và sử dụng gì? | Writing Studio, Wiki, Timeline, kiểm tra nhất quán | Mọi quan hệ đều chắc chắn hoặc đã được duyệt |
| **D. Chính sách kiểm tra** | Khi chỉnh sửa, Lilikan quan sát/cảnh báo/can thiệp đến đâu? | Không kiểm tra; ghi nhận; cảnh báo; yêu cầu xác nhận | Quyền xóa lịch sử hoặc vô hiệu hóa bảo vệ dữ liệu |

**Nguyên tắc tích hợp:** phương pháp đề xuất cấu hình; dữ liệu hiện có quyết định thao tác nào khả dụng; tác giả quyết định bật công cụ; chính sách ràng buộc quyết định cách phản hồi với thao tác. Không chiều nào tự động khóa các chiều còn lại.

### 2.1. Một giai đoạn không chỉ là một nhãn

Thay vì dùng một `story_stage` duy nhất, xem xét các mặt trạng thái riêng:

- **Tiến độ lập kế hoạch:** chưa có → đang phác thảo → đã xác nhận một phần (có thể tiếp tục sửa).
- **Tiến độ bản thảo:** ý tưởng/nháp rời → được tổ chức thành chương → đang viết → hoàn thành nháp.
- **Tiến độ biên tập:** chưa rà soát → đang rà soát → có bản duyệt/đánh dấu hoàn tất.
- **Tiến độ phát hành:** chưa công bố → có bản phát hành → có bản sửa sau phát hành / ngừng phát hành / chuyển nền tảng.
- **Mức cấu trúc dữ liệu:** văn bản tự do → có liên kết cơ bản → có ràng buộc chi tiết; không phải thang tiến hóa một chiều.

Từng mặt có thể áp dụng ở cấp Document/Chapter hoặc quyển và được tổng hợp lên Story. Xác nhận tiến độ gắn đúng Chapter, nhánh và bản văn. Lần đăng đi theo Chapter, Version/Revision, ngôn ngữ và đích. Một Chapter có thể đồng thời có v2 đã đăng và v3 đang sửa.

---

## 3. Hồ sơ làm việc và các nhóm tác giả

### 3.1. Ba preset khởi đầu

| Preset | Lối bắt đầu | Mức Cơ bản khi công cụ đã giao | Chính sách rà mặc định |
|---|---|---|---|
| **Viết tự do** | Tạo nháp hoặc vào P04 | Ý tưởng, Tìm kiếm. Wiki và Timeline Tắt | `OFF` với kiểm tra liên mô-đun tùy chọn |
| **Lập kế hoạch** | P07, với lối đến Wiki và dàn ý | Ý tưởng, Wiki, Timeline, Tìm kiếm | `RECORD` với quan hệ đã khai báo |
| **Kết hợp** | P02/P03 hiện Bản thảo và Dàn ý, ưu tiên Viết tiếp khi có đích | Ý tưởng, Wiki, Timeline, Tìm kiếm | `RECORD`. Dùng `WARN` cho tác động có căn cứ khi dời, chia hoặc gộp nếu quy tắc đã giao |

Thư viện và Soạn thảo luôn mở. Ngôn ngữ & đối chiếu và ghi Hành trình viết được chọn riêng. Tạo Quyển mặc định dùng thiết lập Truyện. Tác giả có thể bỏ qua preset, trộn các công cụ hoặc áp một mẫu ở Quyển. Khi đổi mẫu, xem trước phần thay đổi, giữ lựa chọn chỉnh tay theo mặc định và cho đặt lại từng mục. Lưu phiên bản mẫu đã áp và cho hoàn tác một lượt. Cập nhật định nghĩa mẫu chỉ có hiệu lực khi tác giả chọn áp lại. Lối bắt đầu mở công cụ đang có trong bản app.

### 3.2. Những nhóm phương pháp có thể bổ sung đồng thời

| Nhóm / cách làm | Công cụ thường hữu ích (đề xuất) | Di chuyển/sửa cấu trúc | Kiểm tra gợi ý |
|---|---|---|---|
| **Plotter** | Outline, Arc, Timeline, các mốc quan trọng | Dễ tổ chức từ sớm nhưng vẫn phải đổi được | Rà quan hệ đã khai báo khi đổi điểm nút |
| **Pantser / discovery** | Nháp độc lập, ghi nhanh, tìm kiếm, câu hỏi mở | Ưu tiên sắp xếp, chia/gộp và thử trật tự | Giảm cảnh báo khi soạn; tổng hợp lỗi khi yêu cầu |
| **Plantser** | Outline nhẹ + bản thảo + Wiki phát triển dần | Linh hoạt; cấu trúc mở rộng theo dữ liệu | Cảnh báo trên quan hệ đã xác nhận |
| **Rolling outline** | Kế hoạch gần, mốc tiếp theo, kho chương | Thêm/chuyển các chương tương lai thường xuyên | Ưu tiên mối liên đới với phần đã hoàn thiện |
| **Reverse planning** | Mốc đích, điều kiện tiên quyết, chuỗi nhân quả | Chỉnh các chương/cảnh trung gian | Cảnh báo khi thay đổi có thể làm mất điều kiện tiến đến đích |
| **World-first** | Wiki, Timeline lịch sử, địa điểm, tổ chức, luật thế giới | Có thể chưa có một chương nào | Không bắt buộc liên kết với chương |
| **Story-first** | Dàn ý/cảnh/chương, notes nhân vật khi cần | Tổ chức theo nhịp kể | Không ép hoàn thiện encyclopedia thế giới |
| **Phi tuyến / đa POV** | Tuyến trần thuật, Scene, đa track, thứ tự đọc và thời gian sự kiện | Cần chuyển một/nhiều chương, cảnh, POV | Tách thứ tự tiết lộ và thời gian sự kiện |
| **Viết rồi sửa** | Chế độ tập trung; danh sách việc cần sửa; kiểm tra theo đợt | Tự do trong nháp | Không làm phiền khi viết; rà khi biên tập |
| **Sửa trong lúc viết** | Trình soạn thảo + Wiki/ghi chú bên cạnh | Chỉnh từng phần liên tục | Cảnh báo mức nhẹ, có thể trì hoãn |
| **Viết và đăng kỳ** | Kho chương, lịch phát hành, snapshot đã đăng | Nháp linh hoạt; chương đã đăng có hậu quả đối với độc giả | Xem trước ảnh hưởng phát hành, không tự động khóa |
| **Hợp tác/nhận phản hồi** | Bản đọc thử, comment theo phiên bản, chia sẻ có chủ đích | Cấu trúc có thể đổi sau góp ý | Giữ neo phản hồi và quyền hiển thị/spoiler |

**Phân loại không loại trừ nhau:** một người có thể là Plotter + World-first + đa POV, hoặc Pantser + đăng kỳ. Không tạo một preset riêng cho mỗi tổ hợp.

### 3.3. Đặc thù nội dung không đồng nghĩa phương pháp

Theo Lilikan-01 §3: Fantasy/SF có thể cần luật/hồ sơ thế giới; mystery chú trọng manh mối và trình tự tiết lộ; romance chú trọng biến động quan hệ/cảm xúc; LitRPG có thể có chỉ số/công thức; lịch sử chú trọng nguồn; fanfiction chú trọng canon nguồn; truyện đăng kỳ chú trọng bản xuất bản; series chú trọng tra cứu xuyên quyển; dịch chú trọng thuật ngữ/bản nguồn-bản đích. **Đây là gợi ý mở nhóm công cụ, không phải nhãn ép buộc hoặc đặc trưng của mọi tác phẩm cùng thể loại.**

**Danh mục gói và tính năng (cập nhật 30/11).** Trang bộ công cụ A10 dùng cách viết + 13 gói xếp lớp trên 8 mô-đun và 29 tính năng tùy chọn. Đợt 30/11 thêm Quan hệ nâng cao, Nơi chốn, Lịch hư cấu, Nhiều lịch và sự kiện lặp, Thời gian đặc biệt; chuyển Quan hệ trực tiếp xuống Cơ bản. Gói Huyền huyễn thêm nơi chốn và lịch riêng; Tiên hiệp thêm quan hệ nâng cao (sư môn, nhiều hệ cấp bậc) và thời gian đặc biệt (bí cảnh, trùng sinh); Trinh thám thêm quan hệ theo góc nhìn; Ngôn tình thêm Wiki theo mốc cho thái độ hai phía; Lịch sử thêm gia phả, niên hiệu và lịch quy đổi. Mỗi tính năng ứng với đúng một mức trên trang thiết kế của nó. Việc thay ba preset ở §3.1 bằng cách viết + gói vẫn theo D-05. [Đặc tả 30/11 §5](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a10) Từ 02/12, tính năng nhóm theo phần nền và mười mô-đun ở [09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun): Quan hệ trực tiếp, Quan hệ nâng cao, Nơi chốn, Hệ cấp bậc thuộc Quan hệ và thế giới; Mệnh đề là mô-đun riêng; Wiki theo mốc thuộc Dữ kiện theo mốc; Lịch hư cấu, Nhiều lịch, Thời gian đặc biệt, Thời gian thế giới thuộc Lịch và thời gian thế giới; Tiến độ và lần đăng, Lịch đăng thuộc Tiến độ và đăng kỳ. Mô-đun có phụ thuộc chỉ bật khi mô-đun gốc bật.

---

## 4. Nhu cầu theo tình trạng tác phẩm

| Tình huống | Công việc chính | Nơi bắt đầu |
|---|---|---|
| Chỉ mới có ý tưởng | Ghi nhanh, gắn tag, tìm lại | Ý tưởng cấp Thư viện hoặc trong Truyện |
| Chỉ có dàn ý hoặc Timeline | Lập cảnh dự kiến, Arc và mốc theo khả năng đang có | P07 và danh sách Dàn ý. Thế giới có thể có 0 Chapter |
| Hàng chục nháp | Viết, lọc, sắp xếp và phục hồi từng Doc | P01 Bản thảo độc lập hoặc P02/P03 Bản thảo |
| Đang tổ chức nội dung | Dời Doc, tạo Chương theo lệnh riêng, gắn ảnh, cảnh và tư liệu | Truyện hoặc Quyển đang tổ chức |
| Viết truyện dài | Viết tiếp, tra cứu, ghi đầu mối và câu hỏi mở | P04 và các lối tới công cụ theo phạm vi |
| Biên tập cấu trúc | Chia/gộp, dời chương/cảnh, xem ảnh hưởng, hoàn tác | P02/P03, P04 hoặc P07 theo đối tượng |
| Mở công cụ nâng cao | Rà theo quan hệ đã có và xem mức phủ | Công cụ và kiểm tra, sau đó Cần xử lý |
| Đang đăng kỳ | Tra bản từng đăng, kho chương và bản cập nhật chờ đăng | Tiến độ tác phẩm theo đích |
| Tái biên tập | Đọc mốc cũ, tạo phiên bản, so cấu trúc hoặc rẽ nhánh khi đã hỗ trợ | Phiên bản và tiến độ, Timeline khi cần |

Dùng **Truyện chưa có Chapter** cho dự án xây dựng thế giới có tên và bộ tư liệu riêng. Một Quyển có thể chỉ ghi lịch sử hoặc dàn ý khi thuộc một Truyện cha. Hồ sơ hoặc sự kiện có nhiều Truyện cùng sử dụng đặt trong **Dùng chung** và tham chiếu theo quyền. Nhánh của Truyện và vị trí trong Quyển được truyền riêng khi mở công cụ. Trạng thái hoàn thành của Quyển có phạm vi riêng.

---

## 5. Sắp xếp lại chương sau khi đã viết: nhu cầu và rủi ro

### 5.1. Tách tần suất khỏi tác động

**Phân loại định tính để thiết kế, chưa có tỷ lệ thống kê được kiểm chứng:**

| Thao tác | Tình huống hay gặp trong quy trình | Tần suất dự kiến theo ngữ cảnh | Rủi ro cần kiểm tra |
|---|---|---|---|
| Chèn một chương | Bổ sung cầu nối, giải thích, tình tiết | Thường trong giai đoạn tổ chức/biên tập | Thứ tự kể, số hiển thị, mốc liên quan |
| Chuyển một chương nháp | Đổi nhịp hoặc vị trí tiết lộ | Thường ở người viết phi tuyến/biên tập cấu trúc | Các quan hệ đã gắn, không phải chronology mặc định |
| Di chuyển nhóm chương | Đổi Arc hoặc trật tự các tuyến POV | Ít hơn một thao tác đơn, nhưng thiết yếu | Phạm vi tác động lớn, thứ tự nội bộ |
| Chia/gộp chương | Độ dài, nhịp, điểm cắt | Có thể lặp lại khi biên tập | Nguồn chú thích, neo cảnh, phiên bản, metadata |
| Chuyển cảnh giữa chương | Đổi góc nhìn và nhịp | Thường trong biên tập cấu trúc | Cảnh trải nhiều chương, tham chiếu vị trí |
| Thay vị trí ngoại truyện/hồi ức | Điều chỉnh điểm đọc | Theo trường hợp | Không tự thay đổi thời gian sự kiện |
| Đảo chương đã xuất bản | Sửa cấu trúc sau khi người đọc đã tiếp nhận | Có xu hướng hiếm hơn bản nháp | Bình luận/spoiler, bản công bố, liên kết và lịch đăng |
| Tái cấu trúc cả quyển/series | Viết lại quy mô lớn | Hiếm về số lần, cao về hậu quả | Lịch sử cấu trúc, bản phát hành, nhiều phụ thuộc |

Không lấy **tần suất sửa câu chữ** làm đại diện cho **tần suất đổi vị trí chương**. Tần suất còn phụ thuộc loại truyện, cách viết, trạng thái phát hành và mỗi người; cần kiểm thử với tác giả thật.

### 5.2. Thứ tự sáng tác, thứ tự kể và phát hành

- **Lịch sử sáng tác** ghi thời điểm làm việc, mốc đã lưu và tác vụ tổ chức.
- **Thứ tự kể** đi theo vị trí Chapter hoặc phần cảnh trong nhánh.
- **Thời gian thế giới** đi theo sự kiện, dòng và mốc đã chốt. Lần kể hồi tưởng, giấc mơ hoặc POV có thể đọc một Event từ vị trí khác.
- **Phần đã tiết lộ** ưu tiên đoạn chính xác, sau đó là phần cảnh đã xác nhận. Dữ kiện ở cấp cảnh dùng biên cuối cảnh nếu xác định được. Phân biệt tri thức độc giả với điều một nhân vật biết hoặc tin.
- **Lịch sử phát hành** tìm theo Chapter, Version/Revision, đích và thời điểm xác nhận. Vị trí mục lục bên ngoài chỉ cần ghi khi có công việc đối chiếu thực tế.

### 5.3. Tổ chức và dời mục

| Tình huống | Hành vi |
|---|---|
| Xếp Doc vào Truyện/Quyển | Dời giữ ID, Sao chép tạo ID mới và dấu nguồn, Trích dẫn dùng tham chiếu. Kéo sang phạm vi khác mở lựa chọn. Tạo Chapter là lệnh riêng |
| Cảnh qua nhiều Chương | Dùng một Scene ID và các phần có neo riêng. Khi tách văn bản, kiểm ánh xạ từng phần và cho chọn tách thành hai cảnh nếu cần |
| Nhóm Chương liền hoặc rời | Chọn đích cùng Truyện và nhánh. Giữ thứ tự tương đối. Áp dụng, hoàn tác hoặc làm lại cả nhóm trong một lần |
| Nhóm cảnh dự kiến | Dời trong kế hoạch cùng ngữ cảnh. Lệnh chuyển phần đã neo cùng văn bản có xem trước |
| Ngoại truyện, hồi tưởng, giấc mơ, POV và Chương ngoài Timeline | Đánh giá những quan hệ đã ghi. Thao tác ở trục kể dùng vị trí đọc. Chỉnh mốc thế giới mở lệnh khác |
| Bách khoa, tài liệu, ảnh | Sắp xếp trong Tư liệu theo quan hệ thực của mục. Ảnh nhúng giữ vị trí trong Doc và byte truy được tại revision |
| Chương từng đăng | Mục lục nội bộ cập nhật vị trí kể. Lịch sử tiếp tục mở đúng bản công bố. Khi lệnh thực sự đổi công bố, xác nhận đúng đích và revision |
| Dời qua Truyện khác | Dời Doc độc lập dùng lệnh kiểm quyền, liên kết và phạm vi đi–đến. Luồng dời cả Chapter qua Truyện giao theo đợt xử lý dự án |

### 5.4. Can thiệp theo nguồn và vùng ảnh hưởng

Dùng kéo thả nhanh khi ít phụ thuộc. Khi có quan hệ đáng kể, bản xem trước nêu mục bị chạm, nguồn và việc tác giả cần quyết định. Tần suất và độ lớn thao tác giúp chọn cách trình bày. Loại tác động và độ chắc của căn cứ quyết định mức cảnh báo. Cùng một phạm vi xem trước phải được kiểm lại khi áp dụng. Thay đổi liên quan giữa hai lần mở bản xem trước cần tính lại. Cảnh báo nội dung vận hành theo §6, lưu và quyền đi qua lõi.

---

## 6. Khả dụng, kích hoạt và chính sách kiểm tra

| Khía cạnh | Quyết định áp dụng |
|---|---|
| Hiển thị | Tùy chọn điều hướng và bố cục cục bộ. Chế độ tập trung có thể trì hoãn nhắc nội dung |
| Kích hoạt | Tắt, Cơ bản hoặc Nâng cao của mô-đun và lựa chọn tính năng trong phạm vi có thẩm quyền |
| Khả dụng | Tính theo bản app, mức yêu cầu, dữ liệu, quyền, mốc và nguồn phụ thuộc |
| Chính sách | Quyết định bộ kiểm tra phản hồi ở mức nào đối với thao tác có nguồn phù hợp |
| Độ phủ | Xác định phần đã rà theo đúng mốc. Tác vụ có trạng thái chạy, dừng hoặc lỗi riêng |

Thư viện và Soạn thảo tối thiểu Cơ bản. Tắt một mô-đun dừng lệnh và việc nền mới của nó tại phạm vi áp dụng, sau khi chốt đầu vào và lưu phần đang sửa nếu cần. Căn cứ và lịch sử đã có mở theo quyền. Tắt Tìm kiếm toàn kho vẫn tìm–thay trong Doc và lọc nội bộ trong Ý tưởng, Wiki, Timeline. Khi chỉ số chỉ có thể lấy từ dữ liệu đã theo dõi, báo phần quan sát được.

### 6.1. Mức kiểm tra nội dung

| Mức | Hành vi |
|---|---|
| `OFF` | Dừng quy tắc tùy chọn ở phạm vi áp dụng |
| `RECORD` | Ghi kết quả có căn cứ vào Cần xử lý và cho tiếp tục |
| `WARN` | Hiện lý do, căn cứ và lựa chọn tiếp tục, hủy hoặc rà sau |
| `CONFIRM` | Yêu cầu xác nhận khi thao tác chạm tác động trọng yếu đã cấu hình và có nguồn đủ chắc. Trường hợp mơ hồ dùng cảnh báo hoặc hàng đợi |

Chọn `RECORD` làm mức khởi đầu cho quy tắc đã bật. Chọn `WARN` khi biên tập cấu trúc có quan hệ đã xác nhận. Chọn `CONFIRM` cho tác động cụ thể tác giả đã đánh dấu cần giữ. M04 áp độc lập cho lưu bền, quyền, liên kết và thao tác thực sự đổi bản công bố. Thiếu nguồn hoặc có một cách kể khác với dự kiến là căn cứ để hỏi lại khi cần.

### 6.2. Bật Nâng cao trên kho đã có dữ liệu

Xem trước công cụ, loại thao tác có cảnh báo mới, phần dữ liệu đủ nguồn và phạm vi chờ. **Rà dần trong nền** là lựa chọn mặc định sau khi Studio sẵn sàng. Tác giả có thể chọn **Rà phạm vi đã chọn ngay** hoặc **Chỉ rà thay đổi mới**. Lô chạy ưu tiên nhường tài nguyên lúc gõ và lưu. Tạm dừng ở biên lô. Khi tiếp tục, đối chiếu dấu nguồn để dùng lại phần còn đúng hoặc xếp việc mới. Phần dữ liệu cũ chưa rà giữ dấu **Chưa rà**. Xem mức phủ và kết quả từng mô-đun tại Cần xử lý của Truyện/Quyển.

---

## 7. Thiết lập theo phạm vi và nhịp viết

### 7.1. Khi bắt đầu

Câu hỏi **Bạn muốn bắt đầu bằng việc gì?** dẫn đến ghi ý tưởng, tạo bản thảo, lập Timeline, xây dựng thế giới hoặc nhập dữ liệu. Preset là lối chọn đơn giản có thể bỏ qua. Quyển mới dùng thiết lập của Truyện. **Viết tiếp** ưu tiên bản đang sửa và vị trí đã lưu hợp lệ. Nháp rời có thể bắt đầu ngay ở Thư viện.

### 7.2. Trong quá trình sử dụng

Gợi ý công cụ hiện ở Truyện, Quyển hoặc Công cụ và kiểm tra khi tác giả đã ở ngữ cảnh liên quan. Tín hiệu ví dụ là nhiều nháp khi đang sắp xếp, đã xác nhận quan hệ khi đang xem ảnh hưởng, hoặc đã ghi lần đăng khi đang lọc chương sẵn sàng. Dùng dữ liệu sẵn có trên máy. Thử tối đa một gợi ý tại mỗi phạm vi trong lượt mở, nút **Để sau** hoãn 30 ngày thử nghiệm và **Bỏ gợi ý này** được nhớ đến khi tác giả đặt lại. Áp cấu hình khi tác giả xác nhận. Việc chia sẻ hoặc gửi ngữ cảnh giữ luồng chọn đích và xem trước của nó.

### 7.3. Thứ tự thừa kế

Từ **Công cụ và kiểm tra** ở P02/P03, tác giả thấy mức đã chọn, mức hiệu lực, nguồn kế thừa và lý do khả dụng. P10 quản lý mặc định tạo Truyện và lựa chọn trên máy. Khi bắt đầu một Quyển, tác giả có thể lấy thiết lập Truyện rồi đổi các công cụ cho giai đoạn đang làm. Ví dụ, Quyển đang viết có thể tập trung vào Soạn thảo, còn Quyển dự kiến dùng Timeline dù cấp Truyện đang tắt công cụ đó.

Khi dời Doc hoặc nhập Quyển, bản xem trước nêu thiết lập đích, phần khác cấp cha và ngoại lệ cần xét lại. Khi cảnh liên quan nhiều Quyển, cho xem phạm vi và căn cứ đã chạm. [17 · Thừa kế, ngoại lệ và đóng gói](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi) · [16 · Điểm vào](Lilikan-16-Ban-do-trang-va-dieu-huong.md)

---

## 8. Hợp đồng với cấu trúc và lưu trữ

### 8.1. Đối tượng và bên ghi

| Khái niệm | Hợp đồng |
|---|---|
| Doc và vị trí | Doc có ID, phiên bản và revision. Một vị trí chính theo ngữ cảnh nằm ở Thư viện, Truyện, Quyển hoặc quan hệ Chương. Tag và tham chiếu cho phép đọc cùng một Doc ở nhiều danh sách |
| Chương | Lõi dự án quản lý vị trí kể theo nhánh; Chương ngoài Quyển vẫn có Chapter ID. Tạo Chương từ Doc là thao tác riêng |
| Cảnh và mốc | Timeline giữ Scene, phần cảnh, neo, Arc và Event. Wiki giữ dữ kiện có hiệu lực và mốc tiết lộ có căn cứ |
| Cấu hình | Một danh mục mã tính năng và quy tắc dùng chung. Preset khởi tạo giá trị. Lõi giải quyết thừa kế và ghi cài đặt theo phạm vi |
| Lịch sử cấu trúc | Lưu mã lệnh, đối tượng bị chạm, vị trí trước–sau và ngữ cảnh. Các revision văn bản chỉ ghim khi cần phục hồi thao tác |
| Tiến độ và phát hành | Lõi dự án lưu xác nhận và lần đăng theo Chapter/Version/Revision. Lần xuất và lần chia sẻ có bản ghi theo công việc tương ứng |
| Phục hồi | Kho nghiệp vụ giữ nguồn có thẩm quyền. Gói giữ cùng mốc dữ liệu, ID, quyền đọc cần thiết, cấu hình và tài nguyên trong phạm vi |

Hợp đồng vật lý, chủ sở hữu bảng, import và cách ghim mốc nằm trong thiết kế lưu trữ. Danh mục tính năng khai mã ổn định, mô-đun, cấp áp dụng và nguồn cần thiết. Danh mục quy tắc có phiên bản và điều kiện bằng chứng. [Thiết kế lưu trữ §2–7](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)

### 8.2. Lệnh dời và kiểm tra vùng ảnh hưởng

1. Lấy mục, nhánh, đích, đầu nguồn, vùng bị chạm và những liên kết thực sự cần kiểm. Kiểm bảo vệ bắt buộc trước.
2. Trả bản xem trước theo policy khi có căn cứ. Tác giả thấy Quyển, mốc và quan hệ liên quan. Nếu có thay đổi vào phút cuối, tính lại vùng ảnh hưởng.
3. Lõi ghi cả thao tác, lịch sử và dấu cần bắt kịp trong một giao dịch. Khi thử lại cùng mã, tra biên nhận. Khi hoàn tác và làm lại, kiểm xung đột với thay đổi trong vùng rồi áp cả nhóm.
4. Tính lại các kết quả cần rà, chỉ mục và nhãn đọc theo dấu nguồn. Cảnh và neo định danh theo hợp đồng Timeline. Tính trạng thái ở mốc kể mới từ căn cứ còn hợp lệ.

---

## 9. Độ phủ và căn cứ kiểm tra

| Lớp thông tin | Giá trị |
|---|---|
| Khả dụng | Tắt, không áp dụng, thiếu nguồn, đủ nguồn |
| Độ phủ phần đủ nguồn | Chưa rà, đang rà, đã rà theo mốc, cần rà lại |
| Kết luận | Phù hợp trong phạm vi, cần xem xét, mâu thuẫn có căn cứ, ngoại lệ đã chấp nhận |

Công bố số mục thuộc phạm vi quy tắc, số đủ nguồn và số đã rà ở đúng mốc. Một kết quả giữ quy tắc và phiên bản, phạm vi, dấu phụ thuộc và đường mở căn cứ. Khi nguồn hoặc quy tắc thực sự đổi, đưa phần bị ảnh hưởng về Cần rà lại. Ngoại lệ lưu lý do và tập căn cứ đã được tác giả xác nhận. Hai Quyển dùng một nguồn có thể có chính sách khác nhau cho cùng một thao tác. Cần xử lý tổng hợp các kết quả theo đúng phạm vi và mở lệnh sửa ở mô-đun sở hữu.

---

## 10. Các ca sử dụng kết hợp cần hỗ trợ

**Ca A — 200 sự kiện, 0 chương:** tạo Timeline, liên kết các mốc; không ép sinh Chapter. Sau này tạo Chapter và gắn Event mà không nhập lại sự kiện.

**Ca B — 60 bản nháp chưa thuộc chương:** sắp xếp tự do trong tập tài liệu. Đưa 35 nháp vào cấu trúc truyện, giữ 25 nháp còn lại; ID và nội dung vẫn nguyên. Dời, Sao chép và Liên kết trích dẫn có lệnh riêng. Tác giả chọn tạo Chapter khi muốn chuyển một nháp vào nội dung chương.

**Ca C — 80 chương và chưa muốn quản lý Wiki:** vẫn soạn, chia/gộp, tìm kiếm được; thiếu Wiki không sinh cảnh báo giả. Nếu bật Wiki nâng cao về sau, hệ thống chỉ gợi ý trích dữ liệu, không tạo sự thật được xác nhận tự động.

**Ca D — Plotter, Timeline chi tiết và điều chỉnh chương:** sự kiện giữ chronology; có thể đổi thứ tự độc giả biết về chúng. Cảnh báo ảnh hưởng tới tiết lộ nếu quan hệ đã khai báo.

**Ca E — Pantser + chương đã đăng:** bản nháp có thể đảo lại linh hoạt; khi chạm phiên bản công khai, hiển thị bản nào đã đăng, kênh nào, thứ tự cũ ra sao và yêu cầu xác nhận phù hợp.

**Ca F — Series đa quyển:** Quyển 1 đã đăng, Quyển 2 đang viết, Quyển 3 chỉ có Timeline. Quyển dùng thiết lập Truyện và có thể chọn mức riêng. Các hồ sơ chung dùng cùng ID, với đúng quyền và nguồn.

**Ca G — Chuyển từ tự do sang ràng buộc nâng cao:** giải thích trước các cảnh báo mới, chạy kiểm tra theo lựa chọn; dữ liệu cũ chưa quét vẫn là *chưa kiểm tra*. Tắt/bật lại không làm mất lịch sử.

**Ca H — Một cảnh qua hai chương, nhiều POV cùng thời điểm:** đổi chỗ chương không phá ID cảnh, không tự tạo chronology mới; các quan hệ nguồn/đoạn vẫn giữ được.

**Ca I — Tạm ngừng lâu ngày:** quay lại được đúng Document, vị trí dở và câu hỏi mở, ngay cả khi đã đổi hồ sơ hoặc ẩn nhóm công cụ cũ.

**Ca J — Chuyển ảnh/tài liệu bách khoa:** tài liệu độc lập được sắp xếp tùy ý; asset được nhúng vào nội dung phải giữ neo và thông tin đính kèm liên quan.

---

## 11. Phần nền, mô-đun và bộ công cụ

Bộ công cụ bật, tắt **mô-đun** và **tính năng** theo danh mục ở [09 · Danh mục mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun): sáu phần nền luôn bật; mười mô-đun bật theo Truyện hoặc Quyển; mô-đun có phụ thuộc chỉ bật được khi mô-đun gốc bật, và tắt theo khi mô-đun gốc tắt (dữ liệu giữ). Tính năng kết hợp tự hiện khi đủ mô-đun gốc và tắt riêng được ở phần Tinh chỉnh.

| Lớp | Nội dung |
|---|---|
| Thiết kế nền | ID, Doc trực tiếp, Chương/Quyển, ngữ cảnh, cấu hình theo phạm vi, dấu nguồn, lịch sử lệnh dời, neo và mốc phát hành, loại gói Toàn Thư viện, điểm lắp mô-đun |
| Phần nền N1–N6 | Kho và dữ liệu, Thư viện và cấu trúc, Soạn thảo, Phiên bản và nhánh, Tìm kiếm, Khung và cấu hình |
| Mô-đun không phụ thuộc | Ý tưởng, Wiki, Timeline, Hành trình viết, Tiến độ và đăng kỳ, Đối chiếu bản dịch |
| Mô-đun có phụ thuộc | Quan hệ và thế giới (Wiki), Lịch và thời gian thế giới (Timeline), Mệnh đề (Wiki), Dữ kiện theo mốc (Wiki, Timeline) |

Phạm vi phát hành chưa chia; mỗi bản sẽ chọn một tập phần nền và mô-đun trên danh mục này. Luồng ghi và phục hồi được nghiệm thu trước khi gắn thao tác nhiều đối tượng. Mỗi mô-đun nghiệm thu bằng bộ thử chạy một mình, phụ thuộc tắt và kết hợp (09).

---

## 12. Bộ bài thử chấp nhận

| ID | Dữ liệu và thao tác | Kết quả mong đợi |
|---|---|---|
| CFG-01 | Tạo truyện trống và vào soạn thảo | Không bị bắt tạo Timeline, Chapter, Wiki hoặc chọn đủ 8 chiều |
| CFG-02 | Tạo 200 Event, 0 Chapter | Timeline hoạt động; không sinh Chapter giả |
| CFG-03 | Tạo 60 Document, chưa có Story/Chapter | Sắp xếp, tìm, chỉnh sửa, sao lưu/khôi phục được |
| CFG-04 | Dời 35/60 nháp vào Truyện/Quyển rồi dùng lệnh tạo Chương với một nháp | 35 nháp giữ ID tại đích, 25 nháp còn trong danh sách cũ. Một Chapter được tạo từ lệnh rõ đích |
| CFG-05 | Tắt rồi bật lại Timeline | Event/quan hệ giữ nguyên; không tái tạo ID |
| CFG-06 | Bật kiểm tra nâng cao trên dữ liệu cũ | Hiển thị mức phủ kiểm tra; không tự đánh dấu “hợp lệ” |
| CFG-07 | Di chuyển chương hồi tưởng | Chỉ thay thứ tự kể; Event chronology không tự đổi |
| CFG-08 | Di chuyển 20 chương cùng lúc | Transaction nguyên tử; bảo toàn thứ tự nội bộ; undo được |
| CFG-09 | Đổi một cảnh trải hai chương | Scene ID và neo vào văn bản vẫn truy nguyên được |
| CFG-10 | Chương 8/v2 đã đăng, v3 đang sửa. Đảo Chương 8 với Chương 7 | Bản v2 mở đúng mốc đăng. Điều chỉnh thứ tự kể đi qua rà quan hệ thực có. Lệnh thay đổi bản công bố thực tế yêu cầu xác nhận đúng revision |
| CFG-11 | Dữ liệu nhân vật chưa đủ | Trả “chưa có dữ liệu/chưa kiểm tra”, không tự kết luận lỗi |
| CFG-12 | Tác giả đánh dấu dụng ý/ngoại lệ | Không cảnh báo lặp lại vô ích ở cùng phiên bản nguồn; khi nguồn đổi thì đánh giá lại |
| CFG-13 | Quyển 1 đã đăng, Quyển 2 nháp, Quyển 3 Timeline | Cấu hình theo quyển không làm thay đổi dữ liệu chung ngoài ý muốn |
| CFG-14 | Đóng đột ngột giữa thao tác reorder + khôi phục | Không có trạng thái reorder nửa chừng; bản sao lưu phục hồi được |
| CFG-15 | Xuất dự án sang tệp, nhập lại để tạo SQLite | ID, nội dung, cấu hình, lịch sử liên quan và policy còn nguyên hoặc có báo cáo chuyển đổi rõ |
| CFG-16 | Chọn Để sau hoặc Bỏ gợi ý này | Gợi ý tôn trọng thời hạn hoặc lựa chọn đã ghi. Chức năng mở được từ Công cụ và kiểm tra |
| CFG-17 | Thực hiện sửa chỉ đổi cách diễn đạt | Không cảnh báo nhân quả nếu không có thay đổi ngữ nghĩa được xác nhận; tránh khẳng định chắc chắn khi không đủ nguồn |
| CFG-18 | Dự án lớn, chỉ sửa một vùng nhỏ | Tính và rà phần liên quan theo dấu nguồn |
| CFG-19 | Cảnh tiết lộ giữa Chương 8, kéo đến Chương 9 | Lọc dữ kiện đúng trước/sau neo và rẽ nhánh giữa cảnh đúng phần đã biết |
| CFG-20 | Tắt Hành trình viết rồi xác nhận bản sẵn sàng ở P04 | Lõi dự án ghi đúng bản. Khoảng tắt trong lịch sử cá nhân mang dấu chưa đo |
| CFG-21 | Đổi preset sau khi đã chỉnh ba lựa chọn ở Truyện/Quyển | Xem trước rõ nguồn, giữ tùy chỉnh mặc định, hoàn tác được một lượt |
| CFG-22 | Phục hồi hai Truyện tham chiếu một hồ sơ Dùng chung | Cả hai liên kết mở đúng cùng ID. Cấu hình và byte tài nguyên khớp mốc chụp |

Dùng [ma trận luồng sử dụng](../phat-trien/ma-tran/Lilikan-Ma-tran-luong-su-dung-2026-11-20.xlsx) để chọn tổ hợp TH01–TH21 phủ các hồ sơ sáng tác, trạng thái kho và mức kiểm tra khác nhau. Giữ các điều kiện CFG của bảng này. Chọn ca theo mô-đun tương ứng trong [13 · Nghiệm thu](Lilikan-13-Ke-hoach-phat-trien.md#4-nghiệm-thu-và-đo-lường). Tần suất và độ khó trong ma trận cần được kiểm chứng với tác giả.

Khi kiểm chứng với tác giả thật, đo **số thao tác trước khi viết, thời gian lấy lại mạch, số lần nhập lặp, cảnh báo bị bỏ qua, tác động sai, thao tác phục hồi**. Các ngưỡng hiệu suất và độ chính xác cần kiểm định chứ không tự đặt theo cảm tính. [Lilikan-01, §7]

---

## 13. Rủi ro thiết kế và cách tránh

| Nguy cơ | Hậu quả | Biện pháp đề xuất |
|---|---|---|
| Đồng nhất preset với kiểu người cố định | Tác giả khó chuyển cách làm | Preset chỉ là mặc định, cho sửa và trộn nhóm |
| Đồng nhất giai đoạn với khóa chức năng | Dự án chỉ Timeline/nháp không dùng được | Trạng thái mô tả và gợi ý; không khóa cứng |
| Gắn số chương vào ID | Reorder gây đứt quan hệ | ID ổn định, thứ tự là dữ liệu riêng |
| Tắt tính năng đồng nghĩa tắt lưu dữ liệu | Nguy cơ mất quan hệ/lịch sử | Phân biệt UI, activation, policy, data integrity |
| Bật nâng cao tạo quá nhiều cảnh báo | Mất mạch, tác giả tắt hết | Mức can thiệp, batch review, nguồn bằng chứng |
| Đồng nhất thiếu dữ liệu với lỗi | Cảnh báo sai, tác giả mất tin tưởng | Trạng thái chưa có dữ liệu / chưa kiểm tra riêng |
| Di chuyển Chapter đổi Event | Sai dòng thời gian | Tách chronology với presentation order |
| Một cấu hình toàn Story | Không phù hợp series nhiều giai đoạn | Cấu hình theo Quyển và ngoại lệ có căn cứ ở từng đối tượng |
| Lưu cấu hình ở mỗi Document | Nợ kỹ thuật và xung đột cấu hình | Inheritance + override nhỏ |
| Tạo logic riêng cho từng nhóm tác giả | Bùng nổ tổ hợp cần kiểm thử | Registry chức năng + policy engine dùng chung |
| Xuất bản không theo revision | Ghi đè bản độc giả đã xem | PublicationRevision độc lập |
| Cảnh báo dựa vào inference thiếu chắc chắn | Nhầm dụng ý thành lỗi | Evidence, confidence, xác nhận/bỏ qua |

---

## 14. Việc cần nghiệm thu trên bản chạy

- Đo chi phí và độ đúng của rà vùng ảnh hưởng, chia lô trên kho cũ, đổi cấu hình khi đang viết và phục hồi khi có ngắt.
- Thử ba preset, cách xem nguồn thừa kế và mức gián đoạn của gợi ý với người viết nháp, lập kế hoạch và đăng kỳ.
- Kiểm ca xuất/nhập Truyện hoặc Quyển, nhánh thay đổi giữa xem trước và áp dụng, một cảnh qua nhiều chương, và gói chụp cùng mốc cho nhiều Truyện.
- Đo thời gian Viết tiếp và tìm tiếng Việt trên Windows đúng thiết bị và dữ liệu chuẩn. Nghiệm thu ngưỡng lưu, thời hạn giữ, dung lượng đỉnh và các luồng nâng cấp khi có bản chạy.

---

## 15. Căn cứ và tài liệu đối chiếu

| Căn cứ | Phạm vi sử dụng |
|---|---|
| Nghiên cứu quy trình sáng tác | 18 hoạt động, tám chiều mô tả cách làm việc, nhu cầu khi đổi giai đoạn. Xem phạm vi và giới hạn mẫu của tài liệu nghiên cứu |
| Quyết định ngày 20/11 | Quyền của Quyển, Doc chưa là Chapter, mốc tiết lộ, tiến độ/phát hành, hành vi bật/tắt và những lựa chọn xử lý tồn đọng |
| Kiểm chứng | Mẫu áp dụng, hành vi thực tế, chất lượng cảnh báo và chỉ số Windows được đánh giá qua §12 và §14 |

- Bối cảnh hành vi. [01 · Quy trình sáng tác và nhu cầu tác giả](https://github.com/nguyenvanhoang0/Lilikan-doc/blob/main/nghien-cuu/Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md)
- Quy tắc sản phẩm hợp nhất. [Biên bản quyết định 20/11](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Phương án xử lý 20 mục](https://chatgpt.com/library?file_id=libfile_92c3fa33f1248191840a0177906870ab&account_id=personal)
- Điểm vào, quyền và vòng đời dữ liệu. [09 · Đặc tả mô-đun](https://chatgpt.com/library?file_id=libfile_38997bd6c64081918382f346ce097e3d&account_id=personal) · [16 · Bản đồ trang](https://chatgpt.com/library?file_id=libfile_2155573bb5f48191bc43294af1518ae1&account_id=personal) · [Thiết kế lưu trữ và sao lưu](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)
