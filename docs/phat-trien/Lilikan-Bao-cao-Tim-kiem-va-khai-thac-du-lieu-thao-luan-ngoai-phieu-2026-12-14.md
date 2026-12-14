# Lilikan · Báo cáo thảo luận Tìm kiếm và khai thác dữ liệu ngoài phiếu

- **Tạo lúc** 2026-12-14 22:40 (UTC+07:00)
- **Ảnh hưởng đến** [17 §6.9](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#69-neo-tự-động-cấp-tổng-hợp-và-quan-hệ-chưa-xác-định), [P-T07](../phieu/P-T07-thiet-ke-canvas-tim-chuyen-sau.md) (đầu vào cho thiết kế mức Chuyên sâu); khi viết phiếu M3, M5, M7 và phiếu chỉ số số
- **Bản sửa của** Không có. Bổ sung cho [phân tích tìm kiếm 14/12](Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md) và [báo cáo Wiki linh hoạt 14/12](Lilikan-Bao-cao-Wiki-linh-hoat-thao-luan-ngoai-phieu-2026-12-14.md).

Nguồn: báo cáo nghiên cứu do chủ dự án gửi ngày 14/12/2026, chép từ tệp đính kèm, giữ nội dung. Đây là thảo luận ngoài phiếu: các mục dưới đây là đề xuất, không phải quyết định. Phần «Nhận xét TL và kết quả» ở cuối ghi mục nào đã vào hợp đồng và mục nào hoãn.

## Báo cáo gốc · Tìm kiếm và khai thác dữ liệu trong Lilikan

**Ngày:** 14/12/2026  
**Phạm vi:** Nghiên cứu và đề xuất thiết kế ngoài phiếu.  
**Trạng thái:** Chưa phê duyệt triển khai.

---

## 1. Mục tiêu nghiên cứu

Nghiên cứu khả năng phát triển Tìm kiếm từ một chức năng tra cứu thông tin thành một phương tiện khai thác dữ liệu sáng tác, đồng thời giảm độ phức tạp mà người dùng phải trực tiếp xử lý.

Các mục tiêu chính:

- Khai thác dữ liệu có cấu trúc của Wiki, Quan hệ, Timeline, Lịch, Mệnh đề và Dữ kiện theo mốc.
- Tái sử dụng cơ chế truy vấn giữa các chức năng.
- Giảm số thao tác và số quyết định người dùng phải thực hiện.
- Hỗ trợ các loại hồ sơ, trường thông tin và cấu trúc tự tạo.
- Cho phép tổng hợp, thống kê và trực quan hóa dữ liệu.
- Đưa thông tin cần thiết đến môi trường làm việc của tác giả.

## 2. Đánh giá thiết kế hiện hành

Theo báo cáo phân tích tìm kiếm ngày 14/12, thiết kế B5 đáp ứng khoảng 21% nhu cầu được xác định từ các tài liệu.

| Nhóm | Mức đáp ứng ước lượng |
|---|---:|
| Đặc tả N5 | 39% |
| Wiki linh hoạt | 13% |
| Timeline | 29% |
| Lịch | 10% |
| Mệnh đề và dữ kiện theo mốc | 0% |
| Các nguồn khác | 25% |
| Tổng thể | 21% |

Đây là mức bao phủ thiết kế do báo cáo tự đánh giá, không phải tỷ lệ hoàn thành sản phẩm hay mã nguồn.

Thiết kế hiện tại có thế mạnh ở tìm kiếm văn bản, đoạn trích, số lần xuất hiện, dải mật độ và mở đúng vị trí. Tuy nhiên, phần lớn dữ liệu có cấu trúc chưa được khai thác.

Chủ dự án đã thống nhất ba mức tìm kiếm:

- Cơ bản.
- Nâng cao.
- Chuyên sâu.

Hai mức đầu thuộc P-T06. Mức chuyên sâu thuộc P-T07, thực hiện sau khi các hợp đồng đọc cần thiết được xác lập.

## 3. Vai trò của chức năng Tìm kiếm

Tìm kiếm trong Lilikan cần khai thác hai nguồn thông tin khác nhau:

**Tìm kiếm văn bản:** Tra cứu từ khóa, tên, bí danh, câu thoại, nội dung bản thảo và nội dung các hồ sơ thông qua chỉ mục văn bản.

**Truy vấn có cấu trúc:** Tra cứu thuộc tính, quan hệ, giá trị tham chiếu, cảnh, sự kiện, trạng thái theo mốc và các dữ kiện đã được xác nhận.

Hai cơ chế có thể kết hợp trong cùng một truy vấn.

Ví dụ, tìm những cảnh có mặt Benny, thuộc Arc Chiến tranh và chứa cụm từ “thanh kiếm”.

Tìm kiếm không chỉ dẫn người dùng đến nơi lưu thông tin, mà còn có thể trực tiếp cung cấp thông tin cần thiết cho hoạt động sáng tác.

## 4. Mối quan hệ giữa Tìm kiếm và chỉ mục Wiki

Các chỉ mục trong hồ sơ Wiki có thể sử dụng chung cơ chế truy vấn với chức năng Tìm kiếm.

Ví dụ, hồ sơ Thanh Vân Tông có danh sách thành viên. Danh sách này có thể được tổng hợp từ quan hệ thành viên của các hồ sơ nhân vật, thay vì khai báo lại thủ công trong hồ sơ tổ chức.

| Tìm kiếm | Chỉ mục Wiki |
|---|---|
| Người dùng chủ động đặt câu hỏi | Hệ thống trình bày thông tin theo ngữ cảnh |
| Phạm vi linh hoạt | Có hồ sơ trung tâm |
| Điều kiện có thể thay đổi | Điều kiện được thiết lập trước |
| Phục vụ khám phá | Phục vụ tra cứu thường xuyên |

Đề xuất hỗ trợ chuyển đổi hai chiều:

- Lưu một truy vấn tìm kiếm thành chỉ mục trong Wiki.
- Mở một chỉ mục Wiki trong Tìm kiếm để bổ sung điều kiện.
- Tái sử dụng định nghĩa truy vấn mà không sao chép dữ liệu.

Cơ chế truy vấn nên được dùng chung ở tầng đọc dữ liệu. Chỉ mục Wiki không nên phụ thuộc vào việc trang Tìm kiếm toàn kho có được bật hay không.

## 5. Gói lọc

### 5.1. Khái niệm

Gói lọc là tập hợp các truy vấn được chuẩn bị trước nhằm phục vụ một nhóm nhu cầu sáng tác.

Gói lọc không nhất thiết chứa dữ liệu tác phẩm. Nó chứa cách thức khai thác dữ liệu.

Phân biệt ba loại gói:

| Loại gói | Vai trò |
|---|---|
| Gói Wiki | Cung cấp kiến thức và định nghĩa |
| Gói công cụ | Cung cấp khả năng xử lý |
| Gói lọc | Cung cấp cách truy xuất và tổng hợp |

### 5.2. Ví dụ

**Gói quản lý nhân vật:**

- Nhân vật lâu chưa xuất hiện.
- Nhân vật đang bị thương.
- Nhân vật đã chết.
- Nhân vật đã kết thúc vai trò, nếu dữ kiện này đã được ghi nhận.

**Gói quản lý tổ chức:**

- Danh sách thành viên.
- Thành viên theo chức vụ.
- Cựu thành viên.
- Thành viên thuộc đơn vị trực thuộc.

**Gói quản lý cốt truyện:**

- Mệnh đề chưa đóng.
- Tình tiết đã gieo nhưng chưa thu hoạch.
- Bí mật chưa tiết lộ.
- Cảnh dự kiến chưa viết.
- Ý tưởng chưa sử dụng.

**Gói theo thể loại:**

- Tu tiên: cảnh giới, công pháp, đột phá.
- Trinh thám: manh mối, tri thức, niềm tin sai.
- Chiến tranh: lực lượng, lãnh thổ, cơ cấu chỉ huy.
- Khoa học viễn tưởng: hạm đội, thiết bị, linh kiện.

### 5.3. Truy vấn có tham số

Truy vấn không nên bị giới hạn ở một đối tượng cụ thể.

Thay vì lưu “Thành viên Thanh Vân Tông”, có thể lưu “Thành viên của tổ chức X tại mốc Y”.

Khi mở truy vấn từ hồ sơ Wiki, hệ thống tự lấy hồ sơ đang mở làm tham số nếu phù hợp.

Điều này giảm số lần người dùng phải nhập lại thông tin.

### 5.4. Tạo và so sánh gói

Người dùng có thể:

- Tạo gói từ những truy vấn thường xuyên sử dụng.
- Sao chép và chỉnh sửa gói.
- Sử dụng lại gói giữa các truyện.
- So sánh các gói để tìm những truy vấn còn thiếu hoặc khác cấu hình.
- Bổ sung từng truy vấn mà không cần thay thế toàn bộ gói đích.

Việc so sánh cần dựa trên định nghĩa, điều kiện và công dụng của truy vấn, không chỉ dựa trên tên gọi.

Khi chuyển giữa các truyện, cần đối chiếu trường thông tin, loại quan hệ, mô-đun phụ thuộc và tham số. Không sao chép nguyên các ID hồ sơ không phù hợp với truyện đích.

## 6. Phân cấp chức năng của màn Tìm kiếm

Không đặt mọi chức năng ngang hàng. Các tùy chọn phải xuất hiện theo cấp và ngữ cảnh đang hiệu lực.

**Cấp màn hình: Tìm kiếm**

- Thanh tìm kiếm.
- Phạm vi.
- Gói lọc.
- Hiển thị.
- Kết quả.

**Cấp gói lọc:**

- Chọn gói.
  - Chọn truy vấn trong gói.
    - Bộ lọc.
    - Điều kiện và toán tử.
    - Giá trị và tham số.
    - Cấp khớp điều kiện.
    - Quy tắc truy xuất cấp con.
- Tạo gói.
- Quản lý gói.
- So sánh gói.

**Cấp hiển thị:**

- Thông tin hiển thị.
- Cấp kết quả.
- Sắp xếp.
- Gom nhóm.
- Phép tổng hợp dữ liệu.
- Dạng xem.

**Cấp kết quả:**

- Danh sách hoặc dạng xem tương ứng.
- Xem nhanh.
- Mở nguồn dữ kiện.
- Lưu truy vấn.
- Thêm vào chỉ mục Wiki.
- Ghim.

Khi người dùng chọn một gói lọc, bộ lọc trở thành tùy chọn cấp con của truy vấn đang chọn.

Trạng thái tìm kiếm tùy chỉnh cho phép xây dựng truy vấn tự do khi không sử dụng gói.

Việc bật nhiều gói chỉ mở rộng tập truy vấn khả dụng, không đồng nghĩa với áp dụng đồng thời tất cả điều kiện của các gói.

## 7. Hiển thị kết quả theo truy vấn đang hiệu lực

Không nên quy định cứng lượng thông tin xuất hiện trong từng mục kết quả.

Thông tin cần hiển thị có thể được xác định từ chính truy vấn đang hiệu lực.

| Điều kiện | Thông tin tương ứng |
|---|---|
| Tìm theo tên | Tên và thông tin nhận diện |
| Tuổi trên 20 | Tuổi thực tế |
| Cảnh giới từ Kim Đan | Cảnh giới thực tế |
| Công kích trên 500 | Giá trị công kích |
| Đang bị thương | Thương tích cụ thể |
| Có mặt trong cảnh | Vai trò và cấp xác nhận |
| Thay đổi trong khoảng | Giá trị trước, sau và mốc thay đổi |

Nếu một điều kiện có giá trị giống nhau trong toàn bộ kết quả, có thể đưa thông tin đó lên tiêu đề chung, thay vì lặp lại ở từng mục.

Ví dụ, truy vấn tìm thành viên Thanh Vân Tông có cảnh giới từ Kim Đan trở lên chỉ cần trình bày tên nhân vật và cảnh giới tương ứng, nếu phạm vi tổ chức đã được xác định rõ ở đầu danh sách.

Đề xuất ba chế độ hiển thị:

1. Tự động theo truy vấn.
2. Kế thừa cấu hình của gói lọc.
3. Tùy chỉnh khi cần.

Thông tin nhận diện, phạm vi, mốc và căn cứ cần thiết vẫn phải được giữ để tránh hiểu sai kết quả.

Khung xem nhanh dùng để cung cấp các thông tin bổ sung mà không làm tăng mật độ toàn bộ danh sách.

## 8. Thống kê và biểu đồ

Cần phân biệt ba hoạt động:

- Truy vấn: Xác định tập dữ liệu.
- Tổng hợp: Tính toán trên tập dữ liệu.
- Hiển thị: Trình bày dữ liệu hoặc kết quả tổng hợp.

Biểu đồ có thể là một dạng xem của tìm kiếm, không nhất thiết là một hệ thống truy xuất độc lập.

Ví dụ, một truy vấn trả về 120 hồ sơ liên quan đến Thanh Vân Tông trong tổng số 1.200 hồ sơ Wiki của truyện.

Kết quả có thể hiển thị dưới nhiều dạng:

- Danh sách 120 hồ sơ.
- Bảng phân loại.
- Biểu đồ tỷ trọng 10%.
- Thống kê theo loại hồ sơ.
- Biểu đồ biến động theo thời gian, nếu có dữ liệu lịch sử phù hợp.

Các phép tổng hợp có thể bao gồm:

| Phép tổng hợp | Ví dụ |
|---|---|
| Đếm | Số thành viên |
| Đếm duy nhất | Số nhân vật khác nhau |
| Tổng | Tổng số tiền |
| Trung bình | Năng lực trung bình |
| Lớn nhất, nhỏ nhất | Chỉ số cao nhất hoặc thấp nhất |
| Tỷ lệ | Tỷ trọng hồ sơ |
| Phân nhóm | Thành viên theo cấp bậc |

Dạng xem có thể gồm danh sách, bảng, biểu đồ, chỉ số thống kê, ma trận và Timeline.

Khi tính tỷ lệ phải xác định rõ mẫu số. Không được cộng các nhóm chồng lấn thành một tổng thể giả tạo.

## 9. Nguyên tắc con ghi, cha nhận

### 9.1. Cấu trúc nội dung

Thông tin được ghi nhận tại cấp cụ thể nhất. Các cấp cha nhận khả năng truy xuất và tổng hợp thông tin đó.

Ví dụ:

Cảnh → Chương → Quyển → Truyện.

Benny được xác nhận có mặt tại một cảnh. Hệ thống có thể tìm thấy cảnh đó hoặc chương, quyển và truyện chứa cảnh.

Không cần tạo thêm các khai báo có mặt độc lập ở cấp cha.

### 9.2. Phân biệt các cấp trong truy vấn

- Phạm vi tìm: Vùng dữ liệu được tìm kiếm.
- Cấp dữ kiện: Nơi thông tin được ghi nhận.
- Cấp khớp: Nơi các điều kiện phải đồng thời thỏa mãn.
- Cấp kết quả: Đơn vị được trả về hoặc tổng hợp.

Ví dụ, Benny xuất hiện ở cảnh 1 và Oder xuất hiện ở cảnh 2 của cùng một chương.

Tìm chương có cả Benny và Oder có thể khớp. Tìm cảnh có cả hai nhân vật không khớp theo dữ liệu này.

Không thể suy ra hai nhân vật đã gặp nhau chỉ từ việc cùng xuất hiện ở một chương.

### 9.3. Truy xuất hai chiều

Người dùng có thể:

- Tổng hợp kết quả lên cấp cha.
- Mở rộng từ cấp cha xuống cấp con.
- Truy về dữ kiện gốc.
- Thay đổi cấp thống kê mà không xây dựng lại toàn bộ điều kiện.

Cấp cha nhận thông tin tổng hợp, không mặc định nhận toàn bộ thuộc tính hoặc quan hệ nghiệp vụ của cấp con.

## 10. Áp dụng cho Wiki linh hoạt

Nguyên tắc truy xuất phân cấp không nên bị giới hạn ở cấu trúc bản thảo.

Có thể áp dụng cho:

| Đối tượng | Cấu trúc |
|---|---|
| Địa điểm | Đế quốc → Kinh thành → Hoàng cung |
| Tổ chức | Tông môn → Nội môn → Đơn vị |
| Vật phẩm | Nhẫn trữ vật → Hộp → Vật chứa |
| Kỹ năng | Hệ kỹ năng → Nhánh → Kỹ năng |
| Quân đội | Quân đoàn → Sư đoàn → Tiểu đoàn |
| Loại tự tạo | Hạm đội → Phi thuyền → Khoang → Thiết bị |

Tìm nhân vật trong Đế quốc có thể khai thác dữ kiện vị trí ở Hoàng cung nếu quan hệ địa lý và thời điểm cho phép.

Tìm thành viên toàn hệ Thanh Vân Tông có thể truy xuất qua các đơn vị trực thuộc.

Tuy nhiên, việc truy xuất được một đối tượng không đồng nghĩa với việc xác lập thêm quan hệ sở hữu, thành viên hoặc quyền hạn.

Hệ thống cần phân biệt:

- Quan hệ trực tiếp.
- Dữ kiện được truy xuất qua cấp con.
- Quan hệ được suy ra theo quy tắc.
- Căn cứ và đường dẫn của kết quả.

Loại hồ sơ tự tạo có thể sử dụng chung cơ chế này khi được nối bằng các quan hệ phân cấp phù hợp.

Theo A18 hiện hành, cây địa điểm và một số quan hệ bắc cầu đã được đặc tả. Họ quan hệ 17 — Khác chỉ hỗ trợ hiển thị và tra cứu, không suy luận. Không được mặc định mọi quan hệ tự tạo đều có tính chất bắc cầu.

## 11. Tổng hợp giá trị và quan hệ có số lượng

### 11.1. Trường hợp giữ hộ

Giả sử trong túi Benny có 100 đồng, gồm 90 đồng thuộc Benny và 10 đồng thuộc Hope.

| Truy vấn | Kết quả |
|---|---:|
| Tiền trong túi | 100 |
| Tiền Benny đang giữ | 100 |
| Tiền thuộc Benny trong túi | 90 |
| Tiền thuộc Hope trong túi | 10 |
| Tỷ trọng tiền thuộc Hope | 10% |

Cùng một nguồn dữ liệu nhưng kết quả thay đổi theo quan hệ được truy vấn.

Để hỗ trợ trường hợp này, cần có cách biểu diễn số lượng tương ứng với từng phần tài sản và chủ sở hữu. Chỉ lưu tổng số 100 cùng hai quan hệ sở hữu là chưa đủ.

### 11.2. Trường hợp khoản nợ

Giả sử Benny sở hữu 100 đồng và nợ Hope 10 đồng.

| Thông tin | Giá trị |
|---|---:|
| Tiền đang sở hữu | 100 |
| Nghĩa vụ phải trả | 10 |
| Giá trị ròng trong ví dụ | 90 |

Hai trường hợp giữ hộ và khoản nợ có thể cho cùng giá trị ròng trong ví dụ nhưng khác nhau về bản chất dữ liệu.

Khoản nợ có thể được biểu diễn dưới dạng một dữ kiện quan hệ với các thông tin như:

- Người nợ.
- Chủ nợ.
- Số lượng và đơn vị.
- Mốc phát sinh.
- Hạn trả.
- Trạng thái.

Một dữ kiện gốc có thể được truy xuất từ hai hướng: khoản phải trả của Benny và khoản phải thu của Hope.

### 11.3. Tiềm năng mở rộng

Quan hệ có giá trị riêng có thể hỗ trợ nhiều nhu cầu như sở hữu chung, góp vốn, cung cấp tài nguyên, mức độ thành thạo hoặc cam kết.

Các truy vấn có thể lọc theo giá trị gốc hoặc giá trị tổng hợp.

Ví dụ, tìm người có tổng nghĩa vụ vượt quá 100 đồng.

Đây là hướng nghiên cứu mô hình dữ liệu và phép tổng hợp, chưa xác nhận được hỗ trợ đầy đủ trong thiết kế quan hệ hiện tại. Không đồng nghĩa với đề xuất triển khai một mô-đun tài chính hoặc tồn kho hoàn chỉnh.

## 12. Chức năng Ghim

### 12.1. Mục đích

Ghim giúp đưa thông tin thường xuyên cần thiết đến nơi tác giả đang làm việc, giảm việc lặp lại thao tác tìm kiếm.

Các đối tượng có thể nghiên cứu hỗ trợ ghim:

- Hồ sơ.
- Trường thông tin.
- Quan hệ.
- Truy vấn.
- Chỉ mục động.
- Giá trị tổng hợp.
- Biểu đồ.

Ví dụ, trong khi viết cảnh Benny mua hàng, tác giả có thể ghim tiền hiện có của Benny và khoản nợ đối với Hope vào khung phụ.

### 12.2. Ghim động và ghim tại mốc

Cần phân biệt:

| Loại ghim | Hành vi |
|---|---|
| Ghim đối tượng | Truy cập nhanh dữ liệu hiện hành |
| Ghim truy vấn | Tái thực hiện truy vấn khi cần |
| Ghim kết quả động | Hiện kết quả được cập nhật theo nguồn |
| Ghim tại mốc | Tra cứu trong ngữ cảnh lịch sử xác định |

Ghim tại mốc lịch sử không nhất thiết là ảnh chụp bất biến. Nếu cần giữ nguyên dữ liệu từng được nhìn thấy, phải xác định thêm revision hoặc cơ chế lưu ảnh chụp phù hợp.

### 12.3. Phạm vi ghim

- Thư viện: Thông tin tổng quan các truyện.
- Truyện: Mệnh đề, tình tiết, mục tiêu.
- Quyển: Các chỉ số thuộc quyển.
- Chương: Dữ kiện cần khi viết chương.
- Cảnh: Nhân vật, vật phẩm, trạng thái liên quan.
- Wiki: Quan hệ và chỉ mục của hồ sơ.

Không nên tự động đưa mọi mục ghim ở cấp con lên tất cả cấp cha. Việc hiển thị ghim cần kiểm soát theo ngữ cảnh để tránh quá tải.

### 12.4. Phân biệt ghim và lưu

Lưu truy vấn giúp tái sử dụng. Ghim giúp truy cập hoặc theo dõi tại vị trí thuận tiện. Thêm vào chỉ mục Wiki giúp gắn thông tin với hồ sơ.

Các hành vi này nên tham chiếu chung định nghĩa truy vấn, thay vì tạo nhiều bản sao độc lập.

## 13. Nguyên tắc UI/UX

Thiết kế cần tuân theo các nguyên tắc sau:

1. Người dùng có thể tìm từ khóa mà không cần biết gói lọc.
2. Chỉ hiển thị bộ lọc thuộc truy vấn đang sử dụng.
3. Gói lọc cung cấp mặc định phù hợp.
4. Không yêu cầu cấu hình lại dạng hiển thị trong mỗi lần tìm kiếm.
5. Lượng thông tin kết quả thích ứng với truy vấn đang hiệu lực.
6. Thông tin chung không lặp lại ở mọi kết quả.
7. Cho phép mở rộng từ tổng quan xuống chi tiết.
8. Ghim và chỉ mục giúp giảm việc tìm lại thông tin.
9. Các tùy chọn chuyên sâu chỉ xuất hiện khi cần.
10. Không đánh đổi tính chính xác của dữ liệu lấy sự đơn giản của giao diện.

Người dùng thông thường có thể sử dụng chỉ mục và truy vấn mẫu. Người dùng chuyên sâu có thể xây dựng truy vấn, tùy chỉnh cách tổng hợp và tạo gói.

Cả hai nhóm khai thác cùng một nền tảng dữ liệu.

## 14. Kiến trúc chức năng đề xuất

Dữ liệu nguồn:

Wiki, Quan hệ, Timeline, Lịch, Mệnh đề, Ý tưởng và Dữ kiện theo mốc.

Lớp khai thác:

- Tìm văn bản.
- Truy vấn có cấu trúc.
- Truy xuất theo cấp.
- Tổng hợp dữ liệu.

Lớp tái sử dụng:

- Truy vấn đã lưu.
- Truy vấn có tham số.
- Gói lọc.

Lớp trình bày:

- Danh sách.
- Bảng.
- Chỉ số thống kê.
- Biểu đồ.
- Ma trận.
- Timeline.

Lớp ứng dụng:

- Tìm kiếm toàn kho.
- Chỉ mục Wiki.
- Khung xem nhanh.
- Ghim trong Soạn thảo.
- Bảng thông tin tổng quan.

Mục tiêu là tái sử dụng cơ chế truy vấn và tổng hợp ở nhiều vị trí, không xây dựng một hệ thống độc lập cho mỗi giao diện.

Mô-đun nguồn vẫn sở hữu dữ liệu và chịu trách nhiệm ghi, sửa, kiểm tra tính hợp lệ.

## 15. Rủi ro và yêu cầu kiểm soát

| Rủi ro | Yêu cầu |
|---|---|
| Trộn cấp dữ kiện | Phân biệt cấp khớp và cấp kết quả |
| Suy luận sai quan hệ | Chỉ sử dụng tính chất và quy tắc hợp lệ |
| Đếm trùng | Khử trùng theo ID và đơn vị thống kê |
| Sai mẫu số | Ghi rõ phạm vi và tập đối chiếu |
| Cộng sai đơn vị | Chỉ tổng hợp các giá trị tương thích |
| Thiếu dữ kiện | Không mặc định là 0 hoặc không tồn tại |
| Trộn nhánh | Giữ đúng ngữ cảnh phiên bản |
| Trộn hai trục thời gian | Phân biệt thứ tự kể và thời gian thế giới |
| Lộ bí mật | Lọc trước khi hiển thị, đếm hoặc tổng hợp |
| Quá tải giao diện | Phân cấp chức năng và hiển thị thích ứng |
| Quá tải truy vấn | Giới hạn chi phí và chỉ cập nhật khi cần |
| Gói không tương thích | Kiểm tra trường, quan hệ và mô-đun phụ thuộc |

Các truy vấn ghim hoặc chỉ mục động không nhất thiết phải tính lại liên tục. Có thể nghiên cứu cập nhật theo thay đổi dữ liệu, khi mở khung hoặc khi người dùng yêu cầu.

Mục tiêu hiệu năng cần được kiểm chứng trên tác phẩm quy mô lớn, thay vì suy ra từ số lượng truy vấn.

## 16. Thứ tự nghiên cứu và phát triển đề xuất

### Giai đoạn 1 — Nền tảng

- Hoàn thiện tìm kiếm Cơ bản và Nâng cao theo T06.
- Hoàn thiện hợp đồng đọc và tìm kiếm Chuyên sâu theo T07.
- Bảo đảm tính chính xác của phạm vi, dữ kiện và đích mở.

### Giai đoạn 2 — Tái sử dụng

- Lưu truy vấn.
- Truy vấn có tham số.
- Hiển thị theo bộ truy vấn đang hiệu lực.
- Chọn và quản lý gói lọc.

### Giai đoạn 3 — Khai thác dữ liệu

- Truy xuất phân cấp.
- Chỉ mục Wiki dùng chung cơ chế truy vấn.
- Tổng hợp và thống kê.
- Biểu đồ và các dạng xem phù hợp.

### Giai đoạn 4 — Mở rộng trải nghiệm

- So sánh gói giữa các truyện.
- Ghim truy vấn và kết quả động.
- Tích hợp gói lọc với A10.
- Khai thác giá trị tổng hợp từ quan hệ và trường tự tạo.

Thứ tự trên là đề xuất nghiên cứu, không thay thế kế hoạch dự án đã được phê duyệt.

## 17. Các tình huống kiểm thử đề xuất

| Tình huống | Kết quả cần đạt |
|---|---|
| Benny có mặt ở nhiều cảnh | Tổng hợp đúng số cảnh, chương, quyển |
| Hai người ở hai cảnh cùng chương | Không xác nhận nhầm cùng cảnh |
| Thành viên thuộc đơn vị con | Phân biệt trực tiếp và truy xuất gián tiếp |
| Hai tổ chức cùng một thành viên | Không đếm trùng trong tổng hồ sơ duy nhất |
| Tạo trường ATK | Có thể tìm và hiện giá trị tương ứng |
| Đổi tên trường tùy chỉnh | Truy vấn đã lưu không bị mất liên kết |
| Hai gói có truy vấn cùng công dụng | Có thể nhận diện tương đồng về cấu hình |
| Một sự kiện được kể ba lần | Phân biệt sự kiện và lần kể |
| Túi chứa 100 đồng, 10 của Hope | Phân biệt giữ và sở hữu |
| Benny nợ Hope 10 đồng | Phân biệt tài sản và nghĩa vụ |
| Truy vấn ghim có dữ liệu thay đổi | Kết quả cập nhật theo chế độ ghim |
| Bí mật chưa được tiết lộ | Không lộ qua kết quả, số đếm hay biểu đồ |

Đánh giá UX nên đo số thao tác, số quyết định, thời gian tìm được thông tin, khả năng hiểu kết quả và thời gian quay lại vùng viết.

## 18. Kết luận

Tiềm năng của Tìm kiếm trong Lilikan không chỉ nằm ở số lượng bộ lọc, mà nằm ở khả năng biến dữ liệu đã ghi nhận thành thông tin có thể khai thác tại nhiều nơi.

- Tìm kiếm xác định dữ liệu cần lấy.
- Gói lọc tái sử dụng cách truy xuất.
- Chỉ mục Wiki đưa dữ liệu vào ngữ cảnh hồ sơ.
- Thống kê tạo ra thông tin tổng hợp.
- Biểu đồ trực quan hóa thông tin.
- Ghim đưa thông tin đến nơi tác giả đang làm việc.

Nguyên tắc con ghi, cha nhận giúp mở rộng khả năng khai thác dữ liệu theo cấp mà không yêu cầu khai báo trùng lặp.

Nếu các chức năng này được xây dựng trên một cơ chế truy vấn dùng chung, Lilikan có thể tăng đáng kể khả năng khai thác Wiki linh hoạt, đồng thời hạn chế việc tăng độ phức tạp đối với người dùng.

**Mục tiêu cuối cùng không phải yêu cầu tác giả học cách quản lý một cơ sở dữ liệu phức tạp, mà là giúp họ khai thác được dữ liệu sáng tác thông qua những câu hỏi và cách trình bày phù hợp với công việc của mình.**

---

## Tài liệu đối chiếu

1. Báo cáo Phân tích tìm kiếm với Wiki linh hoạt, Timeline, Lịch và Mệnh đề — 14/12/2026.
2. Đặc tả 09 — N5, M2–M7, N4 và M8.
3. Đặc tả Wiki, thời gian và bộ công cụ — 30/11/2026, A18.
4. Báo cáo Wiki linh hoạt và gói — 10/12/2026.
5. Thiết kế A10 — Bộ công cụ.
6. Bản đồ trang và điều hướng — tài liệu 16.
7. P-T06 — Thiết kế trên canvas: Tìm toàn kho.
8. P-T07 — Thiết kế trên canvas: Tìm kiếm mức Chuyên sâu.

**Lưu ý:** Gói lọc, chỉ mục tùy chỉnh, hiển thị thích ứng, tổng hợp phân cấp, quan hệ mang giá trị, biểu đồ truy vấn và ghim kết quả động là các nội dung nghiên cứu mở rộng. Chưa có xác nhận triển khai đầy đủ hoặc kiểm thử người dùng thực tế.

---

## Nhận xét TL và kết quả (14/12)

**Khớp với đã chốt.** Ba mức Cơ bản, Nâng cao, Chuyên sâu (T06, T07); «con ghi, cha nhận» là chiếu dẫn xuất ở 17 §6.9; phân biệt quan hệ trực tiếp, truy xuất qua cấp con và suy ra theo quy tắc khớp họ quan hệ A18 (họ 17 Khác không suy luận, không bắc cầu); gói lọc, so sánh và chuyển gói giữa truyện đã hoãn cùng đợt A10. Điểm 21% là tự chấm, mẫu số gồm cả phần chưa có mô-đun nguồn; trên phạm vi N5 là 39%.

**Đã đưa vào hợp đồng (14/12, chủ dự án đồng ý)** ở [17 §6.9](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#69-neo-tự-động-cấp-tổng-hợp-và-quan-hệ-chưa-xác-định):
1. Bốn cấp của truy vấn: phạm vi tìm, cấp dữ kiện, cấp khớp, cấp kết quả (§9.2).
2. Quy tắc số đếm và tổng hợp: đếm duy nhất theo ID, ghi rõ mẫu số, thiếu dữ kiện không bằng 0, bí mật lọc trước khi đếm, chỉ cộng đơn vị tương thích (§8, §15).
3. Chỉ mục Wiki động không phụ thuộc công tắc Tìm kiếm toàn kho (§4).
4. Tên gọi: hiển thị kết quả truy vấn ở nơi đang viết là «Mục theo dõi», không dùng chữ «Ghim» đã mang hai nghĩa khác (ghim revision, cột mốc ghim ở M8) (§12). Chưa làm ở v0.

Đầu vào cho thiết kế mức Chuyên sâu (hiển thị thích ứng theo truy vấn đang hiệu lực, chỉ hiện bộ lọc thuộc truy vấn, thông tin chung lên tiêu đề) đã ghi ở [P-T07](../phieu/P-T07-thiet-ke-canvas-tim-chuyen-sau.md).

**Hoãn, giữ ở báo cáo.**
- Quan hệ mang số lượng (§11): `rel_relations` không có cột số lượng; không đổi DDL ở v0. Khoản nợ và phần tài sản giữ hộ thử bằng hồ sơ loại tự tạo (người nợ, chủ nợ, số lượng, đơn vị, hạn) qua P-M02, không cần bảng mới. Phép cộng kiểu «tổng nghĩa vụ vượt 100 đồng» chờ động cơ truy vấn của T07.
- Lưu truy vấn thành chỉ mục Wiki, truy vấn có tham số, gói lọc (§4, §5), thống kê, biểu đồ, ma trận (§8), Mục theo dõi động trong khung phụ (§12): cần một đối tượng «định nghĩa truy vấn» có chủ ghi, và khung phụ hiện chỉ gắn Wiki, Timeline, Ý tưởng, Ghi chú. Làm sau v0, dựa trên hợp đồng đọc của M3, M5, M7.
