# Lilikan · Hồ sơ sáng tác, giai đoạn tác phẩm và cấu hình chức năng thích ứng

> **Loại tài liệu:** Tổng hợp nghiên cứu hiện có và đề xuất đặc tả sản phẩm (chưa phải quyết định triển khai cuối cùng)
> **Đối chiếu 20/11/2026:** Đã thống nhất sửa bốn xung đột M01–M04; xác nhận nháp trong truyện chưa thành chương, thao tác dời/sao chép/trích dẫn theo lựa chọn, cảnh Timeline độc lập và tìm nội bộ khi tìm toàn kho tắt. Kế thừa cấu hình chi tiết, preset cụ thể, policy/coverage chi tiết, di chuyển hàng loạt, lịch sử thứ tự phát hành và Hành trình viết khi tắt vẫn đang chờ chốt. Xem biên bản đối chiếu đi kèm.  
> **Ngày tổng hợp:** 20/11/2026  
> **Phạm vi:** Phương pháp làm việc của tác giả; tiến độ sáng tác/xuất bản; bật/tắt công cụ; mức kiểm tra ràng buộc; sắp xếp lại chương, cảnh và tài liệu; yêu cầu dữ liệu, UX và kiểm thử.  
> **Nguồn trực tiếp:** [`Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md`](Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md) (bản ngày 17/11/2026) và các cuộc thảo luận ngày 19–20/11/2026 về sắp xếp chương và cấu hình theo phương pháp sáng tác.  
> **Lưu ý bằng chứng:** Các kiểu làm việc và khó khăn được ghi nhận trong tài liệu nguồn; những ma trận *“thường/hiếm”*, hồ sơ công cụ, ngưỡng cảnh báo và kiến trúc bên dưới là **giả thuyết/đề xuất thiết kế**, chưa phải thống kê định lượng hay đặc tả đã nghiệm thu.

## 0. Tóm tắt quyết định đề xuất

1. **Không khóa tác giả vào một phương pháp viết hay chuỗi giai đoạn bắt buộc.** Plotter, pantser, plantser, world-first, đa POV, viết và đăng định kỳ… có thể đồng thời đúng với cùng một người.
2. **Phân biệt bốn yếu tố:** (A) phương pháp sáng tác, (B) tình trạng tác phẩm, (C) công cụ muốn dùng, (D) chính sách kiểm tra/ràng buộc. Một yếu tố không được tự động đồng nghĩa với yếu tố khác.
3. **Giai đoạn tác phẩm là thông tin mô tả và căn cứ gợi ý, không phải cơ chế mở khóa.** Truyện mới chỉ có Timeline hoặc chỉ có hàng chục bản nháp vẫn là dự án hợp lệ.
4. **Cấu hình có thể thay đổi và đảo ngược.** Tắt công cụ không xóa dữ liệu, ID, quan hệ hay lịch sử; bật lại không được mặc nhiên coi dữ liệu cũ đã hợp lệ.
5. **Giữ các thao tác viết/sắp xếp thông thường nhẹ nhàng.** Phần mềm cảnh báo theo quan hệ và độ rủi ro thực tế, không cấm thao tác chỉ vì đã bật Timeline.
6. **Một truyện có thể có nhiều trạng thái song song:** quyển đã phát hành, quyển đang viết, quyển mới chỉ có Timeline; từng chương có tiến độ viết và phát hành riêng.
7. **Kiến trúc thống nhất:** hồ sơ cấu hình + nhóm công cụ + chức năng khai báo phụ thuộc + bộ chính sách kiểm tra; tránh tạo logic riêng cho từng tổ hợp “kiểu tác giả × giai đoạn”.
8. **Bảo vệ dữ liệu là bắt buộc và độc lập cấu hình:** lưu an toàn, toàn vẹn ID/quan hệ, hoàn tác, sao lưu và khả năng phục hồi không được tắt như một tuỳ chọn thông thường.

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

Từng mặt có thể áp dụng ở cấp Document/Chapter hoặc quyển và được tổng hợp lên Story. Trạng thái phát hành cần ghi cho **phiên bản cụ thể**, không chỉ có một cờ `published=true` cho cả tài liệu.

---

## 3. Hồ sơ làm việc và các nhóm tác giả

### 3.1. Ba preset khởi đầu nên có

| Preset | Trải nghiệm mặc định | Không bắt buộc |
|---|---|---|
| **Viết tự do** | Mở nhanh tài liệu, ý tưởng, soạn thảo, tìm kiếm và tiếp tục phiên dở | Chapter, Wiki có trường, Timeline, nhập quan hệ |
| **Lập kế hoạch** | Dàn ý, Arc, Timeline/Wiki cơ bản, tổ chức cảnh; soạn thảo có sẵn | Viết đủ chương, buộc hoàn tất thế giới trước khi viết |
| **Kết hợp** | Bản thảo và dàn ý cùng hiện, có liên kết dần; chính sách cảnh báo nhẹ | Nhập toàn bộ trạng thái và Timeline chi tiết |

Preset chỉ cài **mặc định ban đầu**. Tác giả được chuyển preset hoặc chỉnh tay; việc chuyển không thay đổi nội dung, ID hay tự động chuyển đổi Document thành Chapter.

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

---

## 4. Hồ sơ giai đoạn tác phẩm (không là tuyến bắt buộc)

| Tình huống dữ liệu | Trọng tâm phù hợp | Chưa cần bật | Lilikan tuyệt đối không tự ý làm |
|---|---|---|---|
| **Chỉ mới có ý tưởng** | Idea Vault, tìm kiếm, phân nhóm, ghi nhanh | Chapter, ràng buộc nhân quả | Ép tạo Story hoặc nhiều trường metadata |
| **Chỉ có Timeline** | Event, quan hệ sự kiện, timeline track, Wiki tùy chọn | Chương, thứ tự xuất bản | Tạo chương giả chỉ để gắn sự kiện |
| **Hàng chục nháp độc lập hoặc nháp đã gom theo truyện/quyển** | Soạn thảo, sắp xếp Document trong đúng tác phẩm, bộ sưu tập, nhập/xuất | Chương chính thức, trạng thái nhân vật theo chương | Ép 60 nháp thành 60 chương hoặc trộn nháp thuộc các truyện khác nhau |
| **Đang tổ chức nội dung** | Quyển, Chapter, Scene, Arc, gắn Document | Phân tích phụ thuộc sâu | Làm mất bản nháp ban đầu khi chuyển cấu trúc |
| **Đang viết truyện dài** | Viết + tra cứu + liên kết nguồn + ghi câu hỏi mở | Form dữ liệu chi tiết | Coi “chưa khai báo” là mâu thuẫn |
| **Biên tập cấu trúc** | Chia/gộp/chuyển chương, timeline so sánh, undo | Khóa thứ tự kể | Âm thầm sửa mọi sự kiện liên quan |
| **Bật nâng cao** | Kiểm tra trạng thái, nhân quả, tiết lộ, vùng ảnh hưởng | Không áp dụng nếu không có nguồn | Đánh dấu dữ liệu cũ là đã kiểm tra hợp lệ |
| **Có chương đã xuất bản** | Phiên bản đã đăng, lịch sử phát hành, bảo vệ spoiler | Đóng băng toàn truyện | Thay bản đã đăng bằng nội dung nháp mà không xác nhận |
| **Tái biên tập / khởi động lại** | Nhánh/phương án cấu trúc, snapshot, so sánh | Buộc sửa đè phiên bản cũ | Xóa chứng cứ của bản phát hành trước |

**Trường hợp kết hợp:** Một Story có Quyển 1 đã đăng, Quyển 2 đang biên tập, Quyển 3 chỉ có Timeline. Các quyển có thể dùng cấu hình khác nhau nhưng vẫn chia sẻ Wiki/thế giới. Tại cấp quyển, ngoại lệ chỉ ghi những khác biệt so với Story.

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

### 5.2. Bốn thứ tự cần lưu/phân biệt

1. **Thứ tự sáng tác:** Document/cảnh được viết lần đầu khi nào; là thông tin lịch sử.
2. **Thứ tự đọc/trần thuật:** độc giả nhìn thấy các chương theo thứ tự nào; có thể chỉnh trong mục lục.
3. **Thứ tự thời gian trong thế giới truyện:** sự kiện xảy ra khi nào, tuyến nào, có chắc chắn hay không; có thể phi tuyến, hồi tưởng, giả, giấc mơ.
4. **Thứ tự và thời điểm phát hành:** bản nào được công bố, ở đâu, lúc nào, theo vị trí nào; có lịch sử riêng.

**Di chuyển Chapter trong mục lục không tự động di chuyển Event trên Timeline**, cũng không tự động thay metadata của bản đã đăng. Nhưng thao tác đó *có thể* thay thời điểm độc giả biết một sự thật; bộ kiểm tra tiết lộ chỉ phản hồi nếu có đủ nguồn/quan hệ.

### 5.3. Những trường hợp đặc biệt

| Trường hợp | Hành vi mong muốn |
|---|---|
| Cảnh trải hai chương | Duy trì ID cảnh và các neo của từng phân đoạn; không nhân bản/đứt liên kết |
| Di chuyển 2–100 chương cùng lúc | Một giao dịch nguyên tử; giữ thứ tự nội bộ theo lựa chọn; một bước hoàn tác |
| Chương ngoại truyện | Mặc định tự do; không bị ràng buộc Timeline chỉ vì nhãn “ngoại truyện” |
| Chương không có Timeline | Không ép tạo sự kiện hoặc giả định vị trí thời gian |
| Chương hồi tưởng/giấc mơ/POV khác | Thời gian trong truyện và độ thật/canon giữ độc lập với vị trí đọc |
| Bách khoa/tài liệu/ảnh minh họa | Được di chuyển như tài liệu độc lập; quan hệ đính kèm thực sự vẫn được giữ |
| Bản đã đăng | Có xem trước và xác nhận nếu ảnh hưởng phát hành; lưu thứ tự/bản cũ |
| Chương có quan hệ phụ thuộc | Kiểm tra vùng ảnh hưởng, phân biệt chắc chắn/khả nghi/thiếu dữ liệu |

### 5.4. Ma trận hành vi theo tần suất × rủi ro

| | Rủi ro thấp | Rủi ro cao |
|---|---|---|
| **Thao tác thường gặp** | Kéo thả/chèn nhanh, hỗ trợ undo | Thao tác vẫn khả dụng; cảnh báo ngắn hoặc báo cáo tác động theo chính sách |
| **Thao tác hiếm** | Tự do di chuyển; không thêm ma sát vô lý | Xem trước, xác nhận, snapshot cấu trúc và phục hồi |

**Điểm phân biệt:** “hiếm” không đồng nghĩa với “cần hạn chế”; “thường” không đồng nghĩa “luôn an toàn”. Cấp rủi ro phải dựa trên dữ liệu/quan hệ thực có, phạm vi thay đổi và bản đã xuất bản.

---

## 6. Cơ chế bật/tắt công cụ: cần phân biệt các trạng thái

Một công tắc `enabled=true/false` duy nhất dễ gây nhầm lẫn. Đề nghị phân biệt:

| Khía cạnh | Ý nghĩa | Ví dụ |
|---|---|---|
| **Hiển thị (visibility)** | Có xuất hiện trong navigation/toolbar hay không? | Ẩn Timeline khỏi thanh điều hướng khi đang viết |
| **Khả dụng (availability)** | Dữ liệu và điều kiện để thao tác có đủ không? | Chưa có Chapter thì không có thao tác “đổi thứ tự chương” |
| **Kích hoạt hành vi (feature activation)** | Tác giả có muốn dùng nhóm công cụ/capability không? | Bật quản lý đa POV hoặc công cụ phát hành |
| **Mức áp dụng quy tắc (policy)** | Kiểm tra, cảnh báo hay yêu cầu xác nhận? | Bật kiểm tra thứ tự tiết lộ với mức “cảnh báo” |
| **Trạng thái tính toán (validation coverage)** | Dữ liệu đã được đối chiếu đến đâu? | Chưa quét / đang quét / đã kiểm tra / cần kiểm tra lại |

Tắt nhóm công cụ có thể làm ẩn UI và dừng các kiểm tra của nhóm đó, **nhưng không xóa nội dung, liên kết, bản đã xuất hoặc snapshot**. Những chức năng không thể tắt: bảo đảm ghi dữ liệu an toàn, phục hồi giao dịch, toàn vẹn tham chiếu và lưu/đọc có thể kiểm chứng.

### 6.1. Các mức chính sách kiểm tra (đề xuất)

| Mức | Ứng xử khi có thao tác | Ghi chú |
|---|---|---|
| **OFF** | Không chạy quy tắc nghiệp vụ được tắt; không hiển thị lỗi của quy tắc đó | Không được tắt validation cơ sở dữ liệu |
| **RECORD** | Ghi kết quả/đánh dấu cần rà soát, không chen vào luồng thao tác | Cần không làm chậm phiên viết |
| **WARN** | Hiển thị cảnh báo, vẫn cho tiếp tục với thao tác sáng tác | Mặc định đề xuất cho quan hệ nội dung |
| **CONFIRM** | Với loại tác động đã cấu hình, yêu cầu xác nhận rõ ràng | Hữu ích cho xuất bản và thay đổi lớn |

Không nên có mặc định “tự động sửa nội dung hàng loạt” khi đổi vị trí Chapter. Cần tác giả chủ động chọn thao tác sửa nếu có đề xuất.

**Quy tắc đã thống nhất (M04):** `OFF/RECORD/WARN/CONFIRM` chỉ kiểm soát **kiểm tra nội dung sáng tác tùy chọn**. Kiểm tra toàn vẹn dữ liệu, quyền sửa, khả năng phục hồi và bước xác nhận khi một lệnh thực sự sửa/thay thế bản phát hành hoặc thứ tự công khai là **bảo vệ bắt buộc**, không phụ thuộc policy. Việc đổi thứ tự bản thảo nội bộ không tự động sửa bản đã công bố; cách lưu lịch sử thứ tự công khai còn chờ quyết định C08.

### 6.2. Ba loại tác động phải tách

- **Về cấu trúc trình bày:** số thứ tự hiển thị, mục lục, quan hệ chứa, vị trí đọc.
- **Về logic nội dung:** nhân quả, trạng thái nhân vật, mốc sự kiện, bí mật/POV, thứ tự tiết lộ; có thể là dụng ý nghệ thuật.
- **Về an toàn/phát hành:** mất tài liệu, liên kết bị đứt, ghi hỏng, thay thế nhầm bản công bố; cần biện pháp kỹ thuật hoặc xác nhận mạnh hơn.

### 6.3. Khi bật chức năng nâng cao

Quy trình đề xuất:

1. Tác giả chọn nhóm công cụ/ràng buộc mới.
2. Lilikan trình bày chức năng mới và **những thao tác sẽ xuất hiện thêm cảnh báo hoặc bước xác nhận**.
3. Kiểm tra điều kiện dữ liệu và quan hệ phụ thuộc; thông báo phần không có dữ liệu.
4. Cho chọn: rà soát dữ liệu cũ ngay, kiểm tra nền theo từng phần khi có điều kiện, hoặc chỉ kiểm tra thay đổi mới. Nếu chưa rà, giữ trạng thái **CHƯA KIỂM TRA**.
5. Lưu cấu hình có phiên bản; chỉ chuyển trạng thái dữ liệu sau khi tác giả xác nhận.
6. Khi tắt lại, giữ dữ liệu và kết quả lịch sử; các dấu “đã kiểm tra” có thể trở nên lỗi thời sau chỉnh sửa tiếp theo.

Cảnh báo nên mô tả cụ thể **hành động nào bị ảnh hưởng**, **lý do**, **nguồn chứng cứ**, **mức chắc chắn**, **cách bỏ qua hoặc đổi chính sách**. Không dùng lời chung chung “bật nâng cao sẽ hạn chế một số chức năng” mà không nêu chức năng nào.

---

## 7. UX: thích ứng mà không gây áp lực cho người viết

### 7.1. Lần đầu tạo dự án

Chỉ cần một câu hỏi ngắn: **“Bạn muốn bắt đầu bằng việc gì?”** với các lối vào như “Ghi ý tưởng”, “Viết bản thảo”, “Lập kế hoạch/Timeline”, “Xây dựng thế giới”, “Nhập dữ liệu có sẵn”. Không cần khảo sát đủ 8 chiều hoặc buộc khai báo thể loại, quyển, số chương.

Lilikan có thể đề xuất một trong ba preset, đồng thời ghi nhận các nhóm chức năng bổ sung theo nhu cầu. Tác giả có thể “Bỏ qua thiết lập” và đi thẳng vào vùng viết.

### 7.2. Trong quá trình sử dụng

- **Gợi ý có ngữ cảnh, không tự động áp đặt:** nhiều Document tự do → gợi ý công cụ tổ chức; nhiều quan hệ Timeline → gợi ý kiểm tra vùng ảnh hưởng; có bản đã đăng → gợi ý quản lý phiên bản phát hành.
- **Không hỏi lặp:** người dùng đã từ chối/bỏ qua gợi ý thì không hiện lại liên tục; có thể truy cập từ phần cài đặt.
- **Không làm gián đoạn phiên viết:** có thể trì hoãn các cảnh báo nội dung để xem sau. Nhưng luôn thông báo lỗi ghi dữ liệu nghiêm trọng.
- **Giữ điểm quay lại:** khi thay hồ sơ/ẩn công cụ vẫn nhớ tài liệu dở, vị trí đọc và các ghi chú.
- **Công cụ chia sẻ luôn có sự đồng ý:** không gửi tài liệu hoặc dùng AI ngoài mặc định chỉ vì bật một preset.

### 7.3. Phạm vi cấu hình và thừa kế

| Phạm vi | Ví dụ lưu | Quy tắc |
|---|---|---|
| User | Ưu tiên về cửa sổ, giao diện, phương pháp mặc định | Mặc định cho dự án mới, không áp đặt vào dự án đã có |
| Story | Nhóm công cụ đang bật; chính sách nội dung mặc định | Nguồn cấu hình chính của truyện |
| Volume | Ngoại lệ (quyển đã phát hành so với quyển đang viết) | Chỉ lưu phần khác với Story |
| Document/Chapter | Trạng thái/phiên bản, dữ liệu thực có, ngoại lệ quy tắc có lý do | Không sao chép hàng trăm công tắc xuống từng tài liệu |
| Session | Chế độ tập trung, tạm ẩn thông báo | Không sửa chính sách lâu dài nếu không có lựa chọn lưu |

**Phân biệt:** giai đoạn chỉ mô tả một nhánh công việc; policy là phạm vi của hành động. Không cần mọi loại cấu hình đều có thể ghi đè ở mọi cấp.

---

## 8. Cấu trúc dữ liệu và ranh giới mô đun (đề xuất)

### 8.1. Nguyên tắc nền

- **Document độc lập** là đơn vị có nội dung và ID ổn định; Story/Volume/Chapter/Scene/Arc là các cách tổ chức, liên kết và mô tả nội dung. **Doc có thể thuộc trực tiếp Story hoặc Volume mà chưa là Chapter**, giúp các bản nháp không lẫn giữa các truyện. Không biến mọi Document thành Chapter bằng thao tác tự động.
- **Liên kết là dữ liệu:** quan hệ với Event, Character, Item, Place, POV, nguồn chứng cứ, mốc thời gian và version không phụ thuộc việc UI của một mô đun đang hiển thị.
- **Thứ tự trình bày là quan hệ/vị trí có phiên bản:** tránh dùng số chương như ID bất biến.
- **Bản công bố là phiên bản xác định:** lịch sử phát hành không bị đồng nhất với bản nháp đang sửa.
- **SQLite phục vụ thao tác nhanh**, tệp trao đổi/sao lưu cho khả năng người dùng lấy dữ liệu. Cả hai cần bảo toàn cấu hình thiết yếu, ID và metadata quan hệ; định dạng và nguồn sự thật cụ thể cần nhất quán với thiết kế lưu trữ hiện hành.
- **Ba lệnh do tác giả chọn:** **Dời/Cắt** chuyển đối tượng giữ ID và lịch sử (kiểm tra các liên kết liên quan); **Sao chép** tạo đối tượng mới/ID mới và dấu nguồn; **Liên kết trích dẫn** tạo tham chiếu tới nguồn/đoạn nguồn, không sao chép nội dung và không đổi quyền sở hữu. Không suy ra loại lệnh chỉ từ thao tác thả vào một khu vực.
- **Cảnh Timeline có thể chưa thuộc chương và chưa có văn bản.** Cảnh/dàn ý được sắp xếp trong phạm vi truyện hoặc dòng độc lập; khi viết, tác giả chủ động chọn điểm cắt để gắn phần đã viết vào chương hiện tại và đưa phần chưa dùng sang một hay nhiều chương sau. Không tạo sự kiện thời gian thế giới nếu chưa muốn.

### 8.2. Các khái niệm cấu hình cần có

| Khái niệm | Mục đích | Ví dụ trường gợi ý |
|---|---|---|
| `WorkProfile` | Hồ sơ làm việc/preset | `id`, `name`, `defaults`, `schema_version` |
| `FeatureDefinition` | Khai báo năng lực nhóm công cụ | `id`, `module`, `requires`, `default_visibility`, `supported_scopes` |
| `FeatureOverride` | Tuỳ chỉnh so với preset/parent | `scope_type`, `scope_id`, `feature_id`, `value`, `updated_at` |
| `RuleDefinition` | Khai báo quy tắc kiểm tra | `rule_id`, `inputs`, `severity`, `can_override`, `coverage_requirements` |
| `RulePolicy` | Mức can thiệp của quy tắc | `scope`, `rule_id`, `mode`, `override_reason` |
| `ValidationRun/Result` | Chứng cứ lần kiểm tra | `input_revision`, `status`, `evidence`, `checked_at` |
| `StructureRevision` | Snapshot/lịch sử sắp xếp | `revision_id`, `container_id`, `ordered_members`, `actor`, `time` |
| `PublicationRevision` | Bản đã công bố | `document_revision`, `platform`, `published_at`, `public_order` |

Tên bảng/trường **minh họa khái niệm, chưa chốt schema**. Trước khi đưa vào ERD cần đối chiếu mô hình dữ liệu và registry chức năng hiện hành để tránh tạo bảng trùng nghĩa.

### 8.3. Luồng thao tác chuyển chương

```mermaid
flowchart TD
  A[Đề nghị di chuyển một hoặc nhiều chương] --> B[Kiểm tra toàn vẹn, quyền và dữ liệu bắt buộc]
  B --> C{Lệnh thực sự sửa bản công bố hoặc thứ tự công khai?}
  C -- Có --> P[Xem trước tác động và yêu cầu xác nhận bắt buộc]
  P -- Huỷ --> I[Giữ nguyên cấu trúc]
  P -- Đồng ý --> D{Có quy tắc nội dung đang bật?}
  C -- Không --> D
  D -- Không --> F[Áp dụng thay đổi cấu trúc]
  D -- Có --> E[Kiểm tra vùng ảnh hưởng theo policy]
  E --> Q{Policy nội dung}
  Q -- OFF hoặc RECORD --> F
  Q -- WARN --> G[Hiện cảnh báo và cho chọn tiếp tục hoặc huỷ]
  Q -- CONFIRM --> H[Yêu cầu xác nhận theo ngưỡng nội dung]
  G -- Tiếp tục --> F
  G -- Huỷ --> I
  H -- Đồng ý --> F
  H -- Huỷ --> I
  F --> J[Ghi giao dịch và dấu lịch sử cấu trúc]
  J --> K[Đánh dấu kết quả kiểm tra cũ cần rà nếu cần]
```

Sơ đồ chỉ minh họa hành vi, chưa chốt cách lưu lịch sử thứ tự đã phát hành hay thiết kế thao tác di chuyển hàng loạt (C07–C08). Đổi thứ tự *nội bộ* không đồng nghĩa thay thứ tự *đã đăng*. Các bước xác nhận bắt buộc chỉ kích hoạt nếu lệnh thực sự động đến dữ liệu công bố. WARN phải cho tác giả lựa chọn tiếp tục hoặc hủy trước khi áp dụng.

### 8.4. Đặc tính vận hành cần bảo vệ

- Kéo thả một chương không được khiến toàn bộ kho dữ liệu bị quét đồng bộ nếu không cần; kiểm tra theo **vùng ảnh hưởng**.
- Di chuyển nhóm phải là một giao dịch; nếu lỗi giữa chừng, rollback trọn nhóm; undo có thể hoàn tác một thao tác logic.
- Cập nhật các chỉ mục dẫn xuất và trạng thái kiểm tra cũ theo phiên bản nguồn; không coi kết quả kiểm tra cũ là đúng sau khi nguồn đổi.
- Tệp sao lưu/trao đổi cần giữ `schema_version`, **cấu hình nghiệp vụ thuộc dự án** và các ngoại lệ chính sách đã xác nhận; cấu hình trình bày cục bộ theo máy không buộc mang theo. Khi nhập trên thiết bị khác, không được âm thầm mặc định lại policy của dự án. Chi tiết thừa kế User/Thư viện/Story/Volume/Document/Session còn chờ chốt C03.
- Không xuất bản hay gửi dữ liệu ra ngoài khi chưa có sự đồng ý rõ ràng; việc bật một nhóm mở rộng không cho phép tự động chia sẻ bản thảo.

---

## 9. Hệ thống cảnh báo và phân loại nguồn chắc chắn

| Trạng thái | Khi nào dùng | Ví dụ |
|---|---|---|
| **Chưa có dữ liệu** | Chưa khai báo bằng chứng cần thiết | Chương chưa gắn Event hoặc POV |
| **Chưa kiểm tra** | Đã có dữ liệu nhưng chưa chạy quy tắc/đã thay đổi nguồn | Vừa bật kiểm tra Timeline sau 200 sự kiện cũ |
| **Phù hợp theo phạm vi đã kiểm tra** | Quy tắc đã chạy, không thấy mâu thuẫn trong dữ liệu hiện có | Không có xung đột theo các quan hệ đã khai báo |
| **Cần xem xét** | Có tín hiệu có thể mâu thuẫn, chưa đủ chắc chắn | Giấc mơ bị nhầm với sự kiện thực |
| **Mâu thuẫn theo quy tắc** | Có chứng cứ về xung đột với quan hệ đã xác nhận | Một nhân vật ở hai nơi đồng thời, nếu quy tắc cấm điều đó |
| **Đã được tác giả chấp nhận** | Tác giả đánh dấu dụng ý hoặc ngoại lệ có lý do | Cố tình tiết lộ sớm để đánh lừa người đọc |

Bộ kiểm tra phải lưu **nguồn chứng cứ, quy tắc, phạm vi và phiên bản dữ liệu**, để kết quả có thể được giải thích. “Không có cảnh báo” không đồng nghĩa “truyện nhất quán tuyệt đối”.

---

## 10. Các ca sử dụng kết hợp cần hỗ trợ

**Ca A — 200 sự kiện, 0 chương:** tạo Timeline, liên kết các mốc; không ép sinh Chapter. Ngoài các Event ở mức thời gian thế giới, Timeline Cơ bản còn có thể chứa cảnh dàn ý độc lập chưa gắn Doc. Khi viết tới điểm kết phù hợp, tác giả tự phân cảnh/đoạn vào chương hiện tại và các chương sau; không bắt buộc dựng Chapter trước.

**Ca B — 60 bản nháp chưa thuộc chương:** sắp xếp tự do trong tập tài liệu. Dời 35 nháp vào riêng Truyện A (có thể thuộc một Quyển nhưng **chưa thành Chapter**), giữ 25 nháp ngoài truyện; ID và nội dung của bản bị dời không đổi. Khi tác giả chọn **Sao chép**, cấp ID mới và dấu nguồn; khi chọn **Liên kết trích dẫn**, giữ Doc nguồn, thêm tham chiếu đúng đích và đoạn nguồn. Không ngầm chuyển 35 Doc thành 35 chương.

**Ca C — 80 chương và chưa muốn quản lý Wiki:** vẫn soạn, chia/gộp, tìm kiếm được; thiếu Wiki không sinh cảnh báo giả. Nếu bật Wiki nâng cao về sau, hệ thống chỉ gợi ý trích dữ liệu, không tạo sự thật được xác nhận tự động.

**Ca D — Plotter, Timeline chi tiết và điều chỉnh chương:** sự kiện giữ chronology; có thể đổi thứ tự độc giả biết về chúng. Cảnh báo ảnh hưởng tới tiết lộ nếu quan hệ đã khai báo.

**Ca E — Pantser + chương đã đăng:** bản nháp có thể đảo lại linh hoạt; khi chạm phiên bản công khai, hiển thị bản nào đã đăng, kênh nào, thứ tự cũ ra sao và yêu cầu xác nhận phù hợp.

**Ca F — Series đa quyển:** Quyển 1 đã đăng, Quyển 2 đang viết, Quyển 3 chỉ có Timeline. Thừa kế cấu hình từ Story rồi ghi ngoại lệ ở từng Volume; các Entity chung không bị nhân bản.

**Ca G — Chuyển từ tự do sang ràng buộc nâng cao:** giải thích trước các cảnh báo mới, chạy kiểm tra theo lựa chọn; dữ liệu cũ chưa quét vẫn là *chưa kiểm tra*. Tắt/bật lại không làm mất lịch sử.

**Ca H — Một cảnh qua hai chương, nhiều POV cùng thời điểm:** đổi chỗ chương không phá ID cảnh, không tự tạo chronology mới; các quan hệ nguồn/đoạn vẫn giữ được.

**Ca I — Tạm ngừng lâu ngày:** quay lại được đúng Document, vị trí dở và câu hỏi mở, ngay cả khi đã đổi hồ sơ hoặc ẩn nhóm công cụ cũ.

**Ca J — Chuyển ảnh/tài liệu bách khoa:** tài liệu độc lập được sắp xếp tùy ý; asset được nhúng vào nội dung phải giữ neo và thông tin đính kèm liên quan.

---

## 11. Lộ trình chức năng đề xuất (không thay kế hoạch đã chốt)

Các mức ưu tiên sau là **đề xuất cần ghép với kế hoạch phát triển/registry hiện hành**, không tự ý coi là các mục đã được duyệt.

| Mức | Phạm vi | Tiêu chí tối thiểu |
|---|---|---|
| **P0 — Nền tảng** | Document độc lập, ID và nội dung ổn định; Story/Volume/Chapter organizer; sắp xếp một/nhiều tài liệu; lưu giao dịch; undo; phiên bản cấu trúc cơ bản; không mất dữ liệu khi đổi cấu hình | 60 nháp vẫn dùng được khi chưa có Chapter; reorder không đứt ID và quan hệ |
| **P0 — Cấu hình nhẹ** | Ba preset khởi đầu; công cụ có thể hiện/ẩn; Story-level preference; chế độ tập trung phiên viết | Bắt đầu viết mà không làm khảo sát và không phải nhập Wiki |
| **P1 — Phạm vi & ràng buộc** | Ngoại lệ theo Volume; feature dependencies; policy OFF/RECORD/WARN/CONFIRM; kiểm tra vùng ảnh hưởng; coverage; xem trước bật nâng cao | Bật/tắt nhiều lần không mất dữ liệu; không báo lỗi khi thiếu nguồn |
| **P1 — Biên tập cấu trúc** | Chia/gộp chương, chuyển cảnh, multi-POV, so sánh thay đổi thứ tự kể, xuất bản revision-aware | Chuyển 20 chương một lần giữ được lịch sử và undo |
| **P2 — Mở rộng** | Phân tích nhiều tầng; cấu hình chuyên sâu theo thể loại/nghề viết; gợi ý cá nhân hóa; phiên bản cấu trúc quyển; công cụ cộng tác nâng cao | Không tạo logic trùng theo từng preset; gợi ý có thể bỏ qua |

**Phụ thuộc quan trọng:** hệ thống dữ liệu và lịch sử cấu trúc phải được quyết định **trước** khi thêm cảnh báo nâng cao; nếu không, nhiều chức năng sẽ phải sửa đồng thời khi đổi một quan hệ.

---

## 12. Bộ bài thử chấp nhận

| ID | Dữ liệu và thao tác | Kết quả mong đợi |
|---|---|---|
| CFG-01 | Tạo truyện trống và vào soạn thảo | Không bị bắt tạo Timeline, Chapter, Wiki hoặc chọn đủ 8 chiều |
| CFG-02 | Tạo 200 Event, 0 Chapter | Timeline hoạt động; không sinh Chapter giả |
| CFG-03 | Tạo 60 Document, chưa có Story/Chapter | Sắp xếp, tìm, chỉnh sửa, sao lưu/khôi phục được |
| CFG-04 | Đưa 35/60 nháp vào tổ chức chương | Chuyển/gắn theo thao tác đã chọn; không mất 25 nháp còn lại |
| CFG-05 | Tắt rồi bật lại Timeline | Event/quan hệ giữ nguyên; không tái tạo ID |
| CFG-06 | Bật kiểm tra nâng cao trên dữ liệu cũ | Hiển thị mức phủ kiểm tra; không tự đánh dấu “hợp lệ” |
| CFG-07 | Di chuyển chương hồi tưởng | Chỉ thay thứ tự kể; Event chronology không tự đổi |
| CFG-08 | Di chuyển 20 chương cùng lúc | Transaction nguyên tử; bảo toàn thứ tự nội bộ; undo được |
| CFG-09 | Đổi một cảnh trải hai chương | Scene ID và neo vào văn bản vẫn truy nguyên được |
| CFG-10 | Đảo chương đã xuất bản | Thấy cảnh báo/tác động theo policy; giữ được publication revision |
| CFG-11 | Dữ liệu nhân vật chưa đủ | Trả “chưa có dữ liệu/chưa kiểm tra”, không tự kết luận lỗi |
| CFG-12 | Tác giả đánh dấu dụng ý/ngoại lệ | Không cảnh báo lặp lại vô ích ở cùng phiên bản nguồn; khi nguồn đổi thì đánh giá lại |
| CFG-13 | Quyển 1 đã đăng, Quyển 2 nháp, Quyển 3 Timeline | Cấu hình theo quyển không làm thay đổi dữ liệu chung ngoài ý muốn |
| CFG-14 | Đóng đột ngột giữa thao tác reorder + khôi phục | Không có trạng thái reorder nửa chừng; bản sao lưu phục hồi được |
| CFG-15 | Xuất dự án sang tệp, nhập lại để tạo SQLite | ID, nội dung, cấu hình, lịch sử liên quan và policy còn nguyên hoặc có báo cáo chuyển đổi rõ |
| CFG-16 | Bỏ qua gợi ý bật nâng cao | Không hỏi lặp trong một phiên; vẫn tìm thấy cài đặt thủ công |
| CFG-17 | Thực hiện sửa chỉ đổi cách diễn đạt | Không cảnh báo nhân quả nếu không có thay đổi ngữ nghĩa được xác nhận; tránh khẳng định chắc chắn khi không đủ nguồn |
| CFG-18 | Dự án lớn, chỉ sửa một vùng nhỏ | Phạm vi kiểm tra được giới hạn/đánh dấu cần rà tiếp; không quét toàn bộ theo mặc định |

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
| Một cấu hình toàn Story | Không phù hợp series nhiều giai đoạn | Ngoại lệ ở Volume/Document hợp lý |
| Lưu cấu hình ở mỗi Document | Nợ kỹ thuật và xung đột cấu hình | Inheritance + override nhỏ |
| Tạo logic riêng cho từng nhóm tác giả | Bùng nổ tổ hợp cần kiểm thử | Registry chức năng + policy engine dùng chung |
| Xuất bản không theo revision | Ghi đè bản độc giả đã xem | PublicationRevision độc lập |
| Cảnh báo dựa vào inference thiếu chắc chắn | Nhầm dụng ý thành lỗi | Evidence, confidence, xác nhận/bỏ qua |

---

## 14. Những điểm còn mở — không tự coi là đã chốt

**Kết quả rà 20/11/2026:** Đã chốt nguyên tắc có nháp trong Story/Volume chưa thành Chapter; chọn Dời/Cắt, Sao chép hoặc Liên kết trích dẫn; cảnh Timeline độc lập với chương; tìm nội bộ vẫn hoạt động khi tắt Tìm kiếm toàn kho. **Chưa chốt** thứ tự ưu tiên override đa cấp (C03), định nghĩa và các bản preset (C04), policy/coverage ở mức bảng và thuật toán (C05), di chuyển hàng loạt (C07), lịch sử thứ tự công bố (C08), hành vi Hành trình viết khi tắt (C09). Năm nhóm bổ sung B01–B05 và lưu ý chỉ mục K01 chuyển sang phiên tiếp theo.


1. **Phạm vi inheritance chi tiết:** chính sách nào được phép ghi đè tại Volume, Document và Session? Có cần dự án sử dụng nhiều “nhánh cấu trúc” song song không?
2. **Định nghĩa Document → Chapter/Scene:** tổ chức, liên kết và sao chép khác nhau thế nào; quyết định gì là thao tác mặc định?
3. **Dữ liệu cảnh bắc qua hai chương:** cách biểu diễn phân đoạn và neo chính xác; đặc biệt khi chia/gộp tài liệu.
4. **Ngưỡng WARN/CONFIRM:** theo số quan hệ, loại quan hệ, quy mô thao tác hay mức tin cậy? Cần dữ liệu bài thử.
5. **Coverage của bộ kiểm tra:** quét lần đầu trên kho rất lớn; trạng thái tạm dừng, retry, chỉ mục và không làm chậm mở app.
6. **Định nghĩa “đã đăng”:** nền tảng, edition, revision, thứ tự công khai, thay thế và gỡ chương.
7. **Quy tắc xung đột giữa override:** xác định thứ tự ưu tiên và khả năng xem *vì sao* chức năng đang bật/tắt.
8. **Thư viện/hồ sơ chỉ có worldbuilding:** là Story không có Chapter hay một collection cấp Workspace? Cần đối chiếu sơ đồ Library đã chốt.
9. **Giá trị của auto-suggestion:** tần suất gợi ý, ngưỡng chống phiền và cơ chế từ chối; chưa có bằng chứng người dùng sẵn sàng cung cấp đủ metadata.
10. **Mức tối giản của MVP:** phân tách những phần phải thiết kế nền ngay từ đầu với các chức năng chỉ triển khai khi dữ liệu và nhu cầu được kiểm chứng.

---

## 15. Phân biệt căn cứ, đề xuất và việc cần kiểm chứng

| Loại | Nội dung | Mức chắc chắn |
|---|---|---|
| **Căn cứ từ nguồn** | Tám chiều mô tả cách làm; 18 hoạt động trong vòng đời; tài liệu tự do và dữ liệu cấu trúc cùng tồn tại; tiến độ viết/biên tập/đăng có thể khác nhau; tách trạng thái viết và đăng | Được Lilikan-01 ghi nhận; xem giới hạn mẫu trong tài liệu gốc |
| **Đề xuất từ thảo luận** | Bốn trục độc lập; ba preset khởi đầu; cấu hình theo Story/Volume; các mức policy; registry; cơ chế cảnh báo; lịch sử cấu trúc; bảo vệ việc di chuyển Chapter | Cần kiểm tra với kiến trúc và các quyết định hiện hành |
| **Giả thuyết hành vi** | Nhóm phi tuyến cần reorder nhiều hơn; chương đã đăng ít bị đảo hơn; một số người muốn giảm cảnh báo lúc viết | Cần khảo sát/quan sát thao tác thực tế |
| **Yêu cầu thử nghiệm** | Ca 60 nháp, Timeline-only, nhiều quyển, scene qua chương, batch reorder, bật/tắt nâng cao, import/export, hiệu suất | Chưa có kết quả nghiệm thu trong tài liệu này |

### Liên kết nội bộ với bộ tài liệu Lilikan

- **Nguồn hành vi và bài thử:** [`Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md`](Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md) — trọng tâm §1, §2, §3, §4, §5, §7.
- **Thuộc tính, quan hệ trong truyện:** `Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md` — chỉ dẫn từ tài liệu nguồn; cần kiểm tra bản hiện hành trước khi tạo bảng/trường cụ thể.
- **Chỉ số và hiệu năng:** `Lilikan-05-Chi-so-su-dung-va-hieu-nang.md` — cần đối chiếu khi chốt ngưỡng, chưa được mở/kiểm tra trong lượt tổng hợp này.
- **Đặc tả mô đun, dữ liệu, trạng thái, điều hướng, kế hoạch phát triển, ERD và lưu trữ:** chỉ là những tài liệu liên quan được nhắc trong các cuộc thảo luận; **chưa đối chiếu nội dung gốc ở lần tạo file này**, không khẳng định schema hay quy tắc bên trên đã phù hợp hoàn toàn.

**Đề xuất vị trí của tài liệu:** chuyên đề liên kết từ Lilikan-01 (hành vi tác giả), đặc tả nhóm chức năng cấu hình/cảnh báo, và tài liệu thiết kế lưu trữ/ERD. Không thay thế tài liệu nguồn và không tự ghi đè các quyết định đã được chốt ở tài liệu khác.
