# Lilikan · Báo cáo thảo luận Wiki và chuyển đổi ý tưởng ngoài phiếu

- **Tạo lúc** 2026-12-14 22:30 (UTC+07:00)
- **Ảnh hưởng đến** [09 · M1 Ý tưởng và WIKI-05](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md), [17 §6.9](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#69-neo-tự-động-cấp-tổng-hợp-và-quan-hệ-chưa-xác-định); khi viết phiếu khung M01 và M02
- **Bản sửa của** Không có. Bổ sung cho [báo cáo Wiki linh hoạt 14/12](Lilikan-Bao-cao-Wiki-linh-hoat-thao-luan-ngoai-phieu-2026-12-14.md).

Nguồn: báo cáo nghiên cứu do chủ dự án gửi ngày 14/12/2026, chép từ tệp đính kèm, giữ nội dung. Đây là thảo luận ngoài phiếu: các mục dưới đây là đề xuất, không phải quyết định. Phần «Nhận xét TL và kết quả» ở cuối ghi mục nào đã vào hợp đồng và mục nào hoãn.

## Báo cáo gốc · Chức năng thêm Wiki và chuyển đổi ý tưởng trong Lilikan

**Ngày:** 14/12/2026  
**Phạm vi:** Nghiên cứu thiết kế và trải nghiệm người dùng  
**Tính chất:** Thảo luận ngoài phiếu, chưa phải đặc tả triển khai

---

## 1. Mục tiêu nghiên cứu

Nghiên cứu cách người dùng đưa ý tưởng và kiến thức vào Lilikan, từ nội dung chưa có cấu trúc đến dữ liệu chính thức có thể được các mô-đun khai thác.

Các mục tiêu chính:

- Giảm thao tác khi ghi ý tưởng và tạo Wiki.
- Không làm gián đoạn quá trình sáng tác.
- Hỗ trợ phát triển nội dung từ đơn giản đến phức tạp.
- Tận dụng cấu trúc và chức năng đã có trong thiết kế.
- Giảm số lượng quyết định người dùng phải đưa ra.
- Đảm bảo khả năng quản lý khi số lượng ý tưởng và hồ sơ tăng cao.

## 2. Phân biệt Ý tưởng và Wiki

### 2.1. Ý tưởng ghi nhanh

Là những nội dung tác giả muốn lưu lại ngay khi nảy sinh, chẳng hạn:

- Một câu thoại.
- Một đoạn miêu tả.
- Một quan điểm hoặc triết lý.
- Một cuộc hội thoại ngắn.
- Một tình tiết hoặc đặc điểm nhân vật.

Người dùng chưa cần xác định tên, phân loại, phạm vi sử dụng hay đích phát triển.

Thiết kế hiện hành đã đáp ứng nguyên tắc này: một ý tưởng mới chỉ cần nội dung.

### 2.2. Ý tưởng có cấu trúc

Một ý tưởng có thể được phát triển thành tài liệu tương đối hoàn chỉnh, bao gồm tiêu đề, các mục, danh sách, bảng biểu, phương án và nội dung giải thích.

Ví dụ:

- Thiết kế sơ bộ một hệ thống tu luyện.
- Xây dựng quy tắc của một loại ma pháp.
- Phác thảo cơ cấu một tổ chức.
- Thiết kế lịch hư cấu.
- Phát triển nhiều phương án cho một tình tiết.

Ý tưởng có cấu trúc không nhất thiết là một loại đối tượng mới. Đây có thể chỉ là mức phát triển cao hơn của cùng một ý tưởng, sử dụng các khả năng soạn thảo hiện có.

### 2.3. Ranh giới giữa Ý tưởng và Wiki

| Đặc điểm | Ý tưởng | Wiki |
|---|---|---|
| Soạn thảo tự do | Có | Có |
| Tổ chức nội dung | Có | Có |
| Dữ kiện có cấu trúc nghiệp vụ | Không | Có |
| Quan hệ ngữ nghĩa | Không | Có |
| Tham chiếu giá trị giữa các hồ sơ | Không | Có |
| Dữ kiện theo mốc thời gian | Không | Có khi bật mô-đun liên quan |
| Khai thác bằng công cụ chuyên sâu | Hạn chế | Có |
| Vai trò | Lưu giữ và phát triển nội dung | Quản lý kiến thức chính thức |

Ý tưởng có thể có liên kết sử dụng và dấu nguồn theo thiết kế hiện hành. Tuy nhiên, những liên kết này không tương đương với quan hệ ngữ nghĩa hoặc tham chiếu dữ kiện của Wiki.

Không nên biến Ý tưởng thành một phiên bản Wiki thứ hai.

## 3. Đánh giá chức năng tạo Wiki hiện tại

Theo thiết kế A15, việc tạo Wiki đã được đơn giản hóa đáng kể:

- Mở một trang soạn thảo trống thay vì biểu mẫu nhiều trường.
- Chỉ cần tên để bắt đầu.
- Có thể bổ sung nhãn và mục Wiki sau.
- Hỗ trợ hai phương thức Bản thảo và Điền trường.
- Có thể tạo từ thư viện, cột Wiki hoặc vùng văn bản được chọn.

Như vậy, độ phức tạp của cấu trúc Wiki không nhất thiết khiến thao tác tạo hồ sơ trở nên phức tạp.

Vấn đề cần nghiên cứu thêm nằm ở quá trình người dùng chuyển từ hồ sơ đơn giản sang hồ sơ có dữ liệu chuyên sâu.

### 3.1. Tạo hồ sơ tối thiểu

Ví dụ, người dùng chỉ mới nghĩ ra tên Benny.

Họ có thể tạo hồ sơ Benny mà chưa cần xác định:

- Tuổi.
- Chủng tộc.
- Nghề nghiệp.
- Quan hệ.
- Năng lực.
- Các trạng thái theo thời gian.

Hồ sơ có thể được phát triển dần trong quá trình sáng tác.

### 3.2. Tạo và tiếp tục

Nghiên cứu bổ sung thao tác tạo hồ sơ nhanh mà không bắt buộc mở trang Wiki mới hoặc chuyển trọng tâm khỏi nội dung đang viết.

Ví dụ:

1. Người dùng bôi đen tên Benny.
2. Chọn tạo hồ sơ Wiki.
3. Tên được lấy từ vùng chọn.
4. Hồ sơ được lưu.
5. Người dùng tiếp tục viết.

Có thể mở hồ sơ để bổ sung thông tin khi cần.

Đây vẫn là một hồ sơ Wiki chính thức, không phải một loại hồ sơ nháp mới.

## 4. Áp dụng quét từ khóa Wiki cho Ý tưởng

Thiết kế Soạn thảo hiện có khả năng nhận diện tên và bí danh Wiki.

Đề xuất nghiên cứu tái sử dụng khả năng này trong nội dung Ý tưởng.

### 4.1. Hồ sơ đã tồn tại

Ví dụ, ý tưởng chứa nội dung:

*Benny gặp Oder tại một ngôi làng bỏ hoang.*

Nếu Benny và Oder đã có hồ sơ, hệ thống có thể nhận diện và cho phép người dùng mở nhanh hai hồ sơ để tra cứu.

Không cần yêu cầu người dùng tự gắn nhãn Benny hoặc Oder cho ý tưởng.

### 4.2. Hồ sơ chưa tồn tại

Nếu Benny chưa có hồ sơ, người dùng có thể:

- Bôi đen tên Benny.
- Sử dụng thanh công cụ vùng chọn.
- Tạo hồ sơ Wiki.
- Tiếp tục phát triển ý tưởng.

Sau khi hồ sơ được tạo, những lần xuất hiện tiếp theo có thể được nhận diện.

### 4.3. Giới hạn

Việc quét từ khóa chỉ phục vụ tra cứu và hỗ trợ nhập liệu.

Không tự động:

- Xác nhận nhân vật tham gia sự kiện.
- Tạo quan hệ giữa các nhân vật.
- Ghi dữ kiện theo mốc.
- Đánh dấu ý tưởng đã sử dụng.
- Xác nhận mọi từ trùng tên đều chỉ cùng một hồ sơ.

Cần phân biệt kết quả nhận diện văn bản với dữ kiện nghiệp vụ đã được tác giả xác nhận.

## 5. Tận dụng thanh công cụ vùng chọn

Thiết kế Soạn thảo đã có các thao tác trên vùng văn bản được chọn, bao gồm định dạng, ghi chú và tạo hồ sơ Wiki.

Có thể tái sử dụng các thao tác phù hợp trong Ý tưởng, thay vì xây dựng một hệ thống nhập liệu riêng.

Các thao tác có thể phân thành:

| Nhóm | Ví dụ |
|---|---|
| Định dạng | In đậm, in nghiêng |
| Chỉnh sửa văn bản | Bao vùng chọn bằng dấu ngoặc |
| Ghi chú | Bổ sung nhận xét |
| Tra cứu | Mở hồ sơ Wiki |
| Chuyển đổi | Tạo hoặc bổ sung hồ sơ Wiki |

Các thao tác nghiệp vụ chỉ xuất hiện khi phù hợp với loại tài liệu và mô-đun đang bật.

Không đưa những chức năng phụ thuộc cảnh, Timeline hoặc quan hệ ngữ nghĩa vào Ý tưởng nếu chưa có dữ liệu đích tương ứng.

## 6. Duyệt nhanh Ý tưởng lên Wiki

Thiết kế WIKI-05 hiện đã cho phép chuyển toàn bộ hoặc một phần ý tưởng thành hồ sơ chính thức, hoặc bổ sung hồ sơ hiện có.

Đề xuất tập trung cải thiện trải nghiệm thực hiện chức năng này.

### 6.1. Chuyển đổi đơn giản

Đối với một ý tưởng chỉ chứa tên hoặc thông tin ngắn:

- Chọn nội dung.
- Tạo hồ sơ hoặc chọn hồ sơ hiện có.
- Xác nhận lưu.
- Tiếp tục duyệt.

Không yêu cầu hoàn thiện toàn bộ hồ sơ.

### 6.2. Chuyển đổi từng phần

Một ý tưởng có thể chứa thông tin về nhiều nhân vật, địa điểm hoặc hệ thống.

Người dùng có thể chuyển từng phần đến các hồ sơ tương ứng mà không cần tách ý tưởng gốc thành nhiều tài liệu.

### 6.3. Bổ sung hồ sơ hiện có

Khi hồ sơ đã tồn tại, ưu tiên cho phép bổ sung nội dung thay vì tạo hồ sơ trùng.

Nếu dữ kiện mới mâu thuẫn với dữ kiện cũ, hiển thị sự khác biệt để tác giả quyết định.

### 6.4. Tận dụng hàng đợi duyệt

Có thể sử dụng cơ chế duyệt nhanh đã có trong M1:

- Chuyển mục trước hoặc sau.
- Giữ phạm vi và bộ lọc.
- Lưu vị trí khi kết thúc phiên.
- Hỗ trợ phím tắt.
- Hoàn tác thao tác phù hợp.

Không cần xây dựng một hệ thống hàng đợi độc lập chỉ dành cho Wiki.

### 6.5. Bảo toàn nguồn

Sau khi chuyển đổi:

- Ý tưởng gốc vẫn được giữ.
- Ghi nhận phần nội dung đã chuyển.
- Ghi nhận hồ sơ đích.
- Không tự động đồng bộ mọi chỉnh sửa tiếp theo.
- Không tự động kết thúc vòng đời ý tưởng.

Các nguyên tắc này phù hợp với thiết kế chuyển đổi hiện hành.

## 7. Chuyển Ý tưởng sang các mô-đun khác

Không phải mọi ý tưởng đều có đích phù hợp là Wiki.

Một số ý tưởng mô tả quy luật hoặc cấu trúc mà các mô-đun chuyên biệt có thể khai thác trực tiếp.

### 7.1. Trường hợp tạo lịch

Ví dụ, tác giả có ý tưởng:

*Một năm có 10 tháng, mỗi tháng 36 ngày, một tuần có 6 ngày và một ngày dài 30 giờ. Năm đầu tiên được tính từ khi Đế quốc thành lập.*

Nếu chỉ chuyển lên Wiki, nội dung trở thành kiến thức mô tả về lịch.

Nếu chuyển sang M5, nội dung có thể trở thành một lịch hư cấu có khả năng tính toán và gắn mốc cho các cảnh.

Thiết kế M5 hiện có sáu khối:

1. Đơn vị gốc.
2. Bậc.
3. Tên gọi.
4. Bộ đếm.
5. Quy đổi và neo.
6. Khu vực sử dụng.

Đề xuất cho phép mở trình tạo lịch bên cạnh ý tưởng nguồn để người dùng vừa đọc vừa khai báo dữ liệu, không cần chuyển qua lại giữa nhiều trang.

Không bắt buộc phải có khả năng tự động phân tích toàn bộ ý tưởng thành lịch ngay từ đầu.

### 7.2. Một ý tưởng có nhiều đích

| Nội dung | Đích phù hợp |
|---|---|
| Quy luật thời gian | Lịch |
| Nguồn gốc và ý nghĩa của lịch | Wiki |
| Sự kiện thành lập Đế quốc | Mốc thế giới |
| Lễ hội định kỳ | Sự kiện lặp |

Cùng một ý tưởng có thể cung cấp nội dung cho nhiều mô-đun.

### 7.3. Hướng mở rộng

Về lâu dài, có thể nghiên cứu các đích chuyển đổi khác:

- Ý tưởng nhân vật thành Wiki.
- Ý tưởng tình tiết thành cảnh dự kiến.
- Ý tưởng câu hỏi cốt truyện thành mệnh đề.
- Ý tưởng quy luật thời gian thành lịch.
- Ý tưởng văn bản thành nội dung bản thảo.

Đây là hướng mở rộng luồng nhập liệu, không phải yêu cầu thay đổi bản chất của Ý tưởng.

## 8. Vòng đời của Ý tưởng

Thiết kế hiện hành phân biệt vòng đời với trạng thái sử dụng.

### 8.1. Vòng đời hiện có

| Trạng thái | Ý nghĩa |
|---|---|
| Mới | Chưa được đánh giá |
| Giữ | Muốn giữ lại |
| Để sau | Chưa muốn xử lý |
| Lưu trữ | Đưa khỏi hàng đợi mặc định |

Trạng thái sử dụng được quản lý riêng theo từng đích.

Một ý tưởng có thể đã được sử dụng trong truyện A nhưng vẫn được dự định sử dụng trong truyện B.

### 8.2. Khi nào đóng ý tưởng?

Việc đã đưa lên Wiki không đồng nghĩa với việc ý tưởng đã hoàn tất.

Tương tự, một ý tưởng đã được sử dụng trong bản thảo vẫn có thể được tái sử dụng hoặc phát triển tiếp.

Có thể hiểu việc đóng ý tưởng là đưa nó khỏi nhóm công việc mà tác giả còn muốn xử lý ở thời điểm hiện tại.

### 8.3. Có cần trạng thái Hoàn tất?

Trong quá trình nghiên cứu đã xem xét khả năng bổ sung trạng thái Hoàn tất để phân biệt ý tưởng đã xử lý xong với ý tưởng không còn phù hợp.

Tuy nhiên, trạng thái mới có thể làm tăng số lượng quyết định của người dùng.

**Đề xuất hiện tại: chưa bổ sung trạng thái Hoàn tất bắt buộc.**

Ưu tiên kiểm chứng bốn trạng thái hiện có. Chỉ bổ sung nếu thử nghiệm cho thấy người dùng thực sự cần phân biệt thêm.

Không hỏi bắt buộc về lý do lưu trữ hoặc đóng ý tưởng sau mỗi lần chuyển đổi.

## 9. Quản lý hơn 1.000 ý tưởng không có nhãn

Việc cho phép ghi nhanh mà không bắt buộc phân loại có thể khiến kho ý tưởng tăng nhanh theo thời gian.

Ví dụ, với trung bình ba ý tưởng mỗi ngày:

| Thời gian | Số ý tưởng |
|---|---:|
| 1 năm | 1.095 |
| 3 năm | 3.285 |
| 5 năm | 5.475 |

Đây là tình huống giả định, không phải số liệu người dùng thực tế.

Không nên giải quyết vấn đề bằng cách bắt buộc tác giả gắn tag cho toàn bộ ý tưởng.

### 9.1. Khai thác thông tin có sẵn

Có thể tổ chức và tìm kiếm ý tưởng dựa trên:

- Nội dung văn bản.
- Ngày tạo và chỉnh sửa.
- Phạm vi sở hữu.
- Trạng thái vòng đời.
- Trạng thái sử dụng.
- Các đích đã chuyển đổi.
- Tên và bí danh Wiki xuất hiện trong nội dung.

Một phần thông tin đã có trong thiết kế hiện hành; phần tra cứu theo bí danh Wiki trong Ý tưởng là hướng nghiên cứu bổ sung.

### 9.2. Duyệt theo nhu cầu

Không bắt buộc người dùng xử lý toàn bộ kho ý tưởng.

Tác giả có thể duyệt theo:

- Ý tưởng mới.
- Ý tưởng của truyện hiện tại.
- Ý tưởng chưa sử dụng.
- Ý tưởng khớp từ khóa đang quan tâm.
- Ý tưởng đã chuyển đổi.

Hàng đợi duyệt nên phục vụ công việc hiện tại thay vì tạo nghĩa vụ phân loại toàn bộ thư viện.

### 9.3. Phân biệt kho lưu trữ và công việc tồn đọng

Một kho có hàng nghìn ý tưởng không nhất thiết là vấn đề.

Vấn đề thực sự là người dùng không thể tìm được ý tưởng cần thiết hoặc không biết những nội dung nào còn cần xử lý.

Không nên coi mọi ý tưởng chưa có tag hoặc chưa sử dụng là công việc tồn đọng.

## 10. Giảm số lượng quyết định của người dùng

Đây là vấn đề trọng tâm được phát hiện trong quá trình nghiên cứu.

Việc bổ sung chức năng quản lý có thể vô tình làm tăng gánh nặng nhận thức.

Ví dụ, khi tạo một ý tưởng, người dùng có thể bị yêu cầu trả lời:

- Ý tưởng tên gì?
- Thuộc truyện nào?
- Thuộc loại nào?
- Gắn tag gì?
- Có muốn giữ không?
- Có muốn đưa lên Wiki không?
- Có muốn đóng sau khi chuyển đổi không?

Những câu hỏi này phần lớn không cần xuất hiện trong quá trình ghi nhanh.

### 10.1. Tận dụng dữ liệu tự phát sinh

| Thông tin | Cách xử lý |
|---|---|
| Tiêu đề | Có thể dùng dòng đầu |
| Ngày tạo | Tự ghi nhận |
| Trạng thái ban đầu | Mới |
| Phạm vi | Đề xuất theo ngữ cảnh |
| Tag | Không bắt buộc |
| Từ khóa Wiki | Quét nội dung |
| Đích chuyển đổi | Ghi nhận từ thao tác |
| Lịch sử sử dụng | Tổng hợp từ các lượt đã xác nhận |

Không hỏi lại những điều hệ thống đã biết.

### 10.2. Không bắt buộc quyết định sau chuyển đổi

Sau khi đưa ý tưởng lên Wiki thành công, chỉ cần thông báo kết quả và cung cấp các thao tác phù hợp.

Người dùng có thể tiếp tục viết hoặc chủ động lưu trữ ý tưởng.

Không cần hộp thoại bắt buộc lựa chọn Giữ, Để sau, Hoàn tất hoặc Lưu trữ.

### 10.3. Những trường hợp cần xác nhận

Chỉ yêu cầu quyết định khi thông tin đó thực sự cần thiết, chẳng hạn:

- Có nhiều hồ sơ trùng tên.
- Chưa xác định được đích chuyển đổi.
- Dữ kiện mới mâu thuẫn với dữ kiện cũ.
- Thiếu thông số cần thiết để tạo dữ liệu hợp lệ.
- Thao tác có thể ảnh hưởng đáng kể đến dữ liệu đã tồn tại.

Các lựa chọn không cấp thiết có thể để người dùng thực hiện sau.

## 11. Nguyên tắc thiết kế tổng hợp

1. **Ghi nhanh không đồng nghĩa với khai báo.** Người dùng chỉ cần nhập nội dung muốn lưu.

2. **Ý tưởng không phải Wiki thứ hai.** Cho phép phát triển nội dung nhưng không sao chép toàn bộ cấu trúc nghiệp vụ của Wiki.

3. **Tạo hồ sơ trước, hoàn thiện sau.** Không bắt buộc nhập đầy đủ dữ kiện ngay khi tạo.

4. **Tái sử dụng chức năng hiện có.** Ưu tiên Soạn thảo, khung phụ, thanh vùng chọn, quét từ khóa và hàng đợi duyệt.

5. **Chuyển đổi theo nhu cầu.** Một ý tưởng có thể có nhiều đích, không nhất thiết chỉ là Wiki.

6. **Bảo toàn nguồn.** Chuyển đổi không làm mất nội dung và lịch sử ý tưởng.

7. **Không tự suy diễn dữ kiện chính thức.** Kết quả quét và gợi ý cần được phân biệt với dữ liệu đã xác nhận.

8. **Không bắt buộc phân loại.** Kho ý tưởng lớn vẫn phải có khả năng sử dụng hiệu quả khi không có tag.

9. **Giảm quyết định thay vì chỉ giảm số lần nhấp.** Không đưa câu hỏi không cần thiết vào luồng sáng tác.

10. **Độ phức tạp tăng theo nhu cầu.** Người dùng chỉ tiếp xúc với chức năng chuyên sâu khi cần sử dụng.

## 12. Đề xuất thứ tự nghiên cứu

| Ưu tiên | Nội dung | Hướng xử lý |
|---|---|---|
| P1 | Tạo Wiki nhanh | Giảm gián đoạn và thao tác |
| P1 | Quét từ khóa Wiki trong Ý tưởng | Tái sử dụng khả năng tra cứu |
| P1 | Duyệt Ý tưởng lên Wiki | Cải thiện luồng chuyển đổi hiện hành |
| P1 | Giảm câu hỏi bắt buộc | Áp dụng xuyên suốt |
| P2 | Ý tưởng có cấu trúc | Tận dụng khả năng Soạn thảo |
| P2 | Quản lý kho ý tưởng lớn | Tìm kiếm, bộ lọc, duyệt nhanh |
| P2 | Chuyển Ý tưởng thành lịch | Kiểm chứng trường hợp ngoài Wiki |
| P3 | Chuyển đổi sang nhiều mô-đun | Mở rộng sau khi luồng cơ bản ổn định |
| Chờ kiểm chứng | Trạng thái Hoàn tất | Chưa cần bổ sung ngay |
| Chờ kiểm chứng | Tự động phân loại nội dung | Chưa cần đưa vào phạm vi ban đầu |

Thứ tự trên là đề xuất nghiên cứu, không phải kế hoạch triển khai đã được phê duyệt.

## 13. Tiêu chí kiểm chứng

Cần thử nghiệm các luồng trên với những trường hợp:

- Ghi nhanh một câu thoại không có tiêu đề và tag.
- Tạo hồ sơ Wiki từ một tên trong ý tưởng.
- Tra cứu hồ sơ đã tồn tại khi đang phát triển ý tưởng.
- Chuyển một phần ý tưởng vào hồ sơ hiện có.
- Chuyển một ý tưởng chứa nhiều đối tượng.
- Tạo lịch từ ý tưởng nguồn.
- Tìm kiếm và duyệt kho có hơn 1.000 ý tưởng không tag.
- Tiếp tục sáng tác ngay sau khi chuyển đổi.

Các chỉ số cần quan sát:

- Thời gian hoàn thành thao tác.
- Số lần nhấp.
- Số quyết định bắt buộc.
- Số lần chuyển trang hoặc chuyển trọng tâm.
- Khả năng tìm lại nội dung.
- Tần suất bỏ qua và hoàn tác.
- Mức độ gián đoạn quá trình sáng tác.

## 14. Kết luận

Thiết kế hiện hành của Lilikan đã có nền tảng phù hợp cho việc ghi nhanh ý tưởng, tạo Wiki, duyệt nội dung và phát triển dữ liệu chuyên sâu.

Hướng nghiên cứu không nên tập trung vào việc bổ sung thật nhiều trạng thái, biểu mẫu hoặc hệ thống phân loại mới. Thay vào đó, cần khai thác các chức năng đã có và cải thiện sự chuyển tiếp giữa chúng.

Ý tưởng cần giữ được tính tự do. Wiki và các mô-đun chuyên biệt đảm nhiệm phần dữ liệu chính thức có cấu trúc.

Mục tiêu cuối cùng là giúp tác giả chuyển từ một suy nghĩ chưa hoàn chỉnh thành dữ liệu có giá trị sử dụng mà không phải chịu thêm gánh nặng quản lý không cần thiết.

**Hệ thống càng có khả năng xử lý dữ liệu phức tạp, người dùng càng cần được bảo vệ khỏi sự phức tạp đó trong quá trình sáng tác.**

---

## Tài liệu đối chiếu

- Lilikan-09-Dac-ta-8-mo-dun.md — M1, M2, M5; IDEA-01 đến IDEA-10; WIKI-05, WIKI-06, WIKI-10; TL-10 đến TL-12.
- Lilikan-16-Ban-do-trang-va-dieu-huong.md — Duyệt nhanh trong Soạn thảo.
- Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md — A15, A16.
- A7-Duyet-Wiki-sau-chuong.md.
- Các nội dung thảo luận nghiên cứu chức năng thêm Wiki và chuyển đổi ý tưởng ngày 14/12/2026.

---

## Nhận xét TL và kết quả (14/12)

**Đã có sẵn trong đặc tả.** Ghi nhanh chỉ cần nội dung (IDEA-01); tạo hồ sơ Wiki từ vùng chọn qua thanh nổi (A15); đưa ý tưởng vào Wiki theo từng phần, hiện cả hai giá trị khi mâu thuẫn, giữ ý gốc và liên kết nguồn (WIKI-05); không hộp thoại bắt buộc sau khi chuyển; vòng đời bốn trạng thái và trạng thái sử dụng theo đích; chỉ mục tìm kiếm có nguồn ý tưởng và bộ lọc Chưa gắn, Chưa sử dụng.

**Đã đưa vào hợp đồng (14/12, chủ dự án đồng ý).**
1. Gợi ý tên Wiki trong Ý tưởng là dẫn xuất, không neo đã xác nhận (§4 của báo cáo): ghi ở [17 §6.9](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#69-neo-tự-động-cấp-tổng-hợp-và-quan-hệ-chưa-xác-định).
2. Sau «Đưa vào Wiki» không có hộp thoại bắt buộc; v0 không hoàn tác chuyển Wiki từ hàng đợi duyệt (§6.4, §10.2): ghi ở WIKI-05 trong 09.
3. Chưa thêm trạng thái Hoàn tất ở v0 (§8.3): ghi ở mục Vòng đời trong 09.
4. Ca hiệu năng kho 5.475 ý tưởng không tag (§9): ghi ở bảng bước của M1 trong 09, đo khi viết phiếu M01, chưa đặt ngưỡng mới.

**Sửa nhỏ khi lưu.** Mục 10.2 của báo cáo liệt kê «Hoàn tất» trong hộp thoại minh họa, trái với mục 8.3; đọc là ví dụ về lượng câu hỏi cần tránh, không phải trạng thái đề xuất.

**Hoãn.** Chuyển ý tưởng thành lịch (§7): cần cạnh phụ thuộc mới M1 → M5 ngoài bảng mô-đun hiện có và hợp đồng đọc M5 chưa viết; chưa kiểm được trên canvas việc đặt trình tạo lịch cạnh ý tưởng nguồn. Chuyển sang nhiều mô-đun (P3), tự động phân loại và các chỉ số đo trải nghiệm ở mục 13: giữ ở báo cáo làm phụ lục kiểm chứng, chưa có phiếu.
