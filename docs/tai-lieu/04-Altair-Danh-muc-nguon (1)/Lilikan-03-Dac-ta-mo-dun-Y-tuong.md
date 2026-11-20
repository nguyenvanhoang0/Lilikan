# Lilikan — Đặc tả mô-đun Ý tưởng

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Ý tưởng cho phép tác giả ghi nhanh một mẩu hội thoại, nhân vật, cảnh hoặc chi tiết thế giới mà chưa cần biết sẽ dùng ở đâu. Về sau, tác giả có thể đưa ý vào một truyện, gắn cùng ý vào nhiều bản thảo, đặt dành cho một cảnh hoặc tạo một biến thể riêng.

## 1. Phạm vi và mức sử dụng

| Mã | Chức năng | Mức đề xuất |
|---|---|---|
| IDEA-01 | Ghi nhanh, mở và sửa ý tưởng. Nội dung có thể là một dòng hoặc nhiều đoạn. Tiêu đề tùy chọn, danh sách có thể dùng dòng đầu để hiển thị | Cơ bản |
| IDEA-02 | Danh sách toàn thư viện, ý tưởng độc lập, ý tưởng thuộc truyện và ý tưởng gắn với bản thảo hiện tại | Cơ bản |
| IDEA-03 | Tìm theo tiêu đề, nội dung hoặc tag. Lọc theo truyện, bản thảo, trạng thái và tag | Cơ bản |
| IDEA-04 | Tạo tag riêng, gắn nhiều tag vào một ý tưởng, đổi tên và gỡ tag | Cơ bản |
| IDEA-05 | Đưa vào truyện, tham chiếu ý tưởng chung và gắn hoặc gỡ ở một hay nhiều bản thảo | Cơ bản |
| IDEA-06 | Đánh dấu vòng đời của ý tưởng và trạng thái sử dụng ở từng đích | Cơ bản |
| IDEA-07 | Dùng lại bản gốc qua liên kết hoặc tạo bản sao độc lập để phát triển biến thể | Cơ bản |
| IDEA-08 | Duyệt nhanh từng thẻ. Đánh dấu Giữ, Để sau hoặc Lưu trữ, tạm bỏ qua và hoàn tác lượt vừa chấm | Cơ bản, làm sau luồng danh sách |
| IDEA-09 | Chấm mức ưu tiên, lưu bộ lọc hoặc hàng đợi duyệt, xử lý nhiều ý cùng lúc | Nâng cao |
| IDEA-10 | Gắn vào cảnh/đoạn, theo dõi đã gieo và đã thu hoạch trong truyện, xem lịch sử tái sử dụng | Nâng cao theo khả năng của các mô-đun liên quan |

Một ý tưởng mới chỉ cần nội dung. Khi tạo từ Soạn thảo, có thể đề xuất gắn vào bản thảo hiện tại và cho tác giả chọn lưu tự do. Trên desktop, ghi nhanh có thể mở từ thanh lệnh của vỏ. Quy trình tương tự phù hợp cho ứng dụng đồng hành trên điện thoại khi có.

**Chưa cần làm sớm** · Xếp hạng tự động, gom ý gần giống bằng mô hình ngữ nghĩa, sơ đồ phát triển ý phức tạp và đồng biên tập. Có thể kiểm chứng chế độ thẻ bằng các thao tác thủ công trước khi mở rộng.

## 2. Phạm vi sở hữu và các nơi sử dụng

Mỗi ý tưởng có một định danh và một phạm vi sở hữu, là **toàn thư viện** hoặc **một truyện**. Quan hệ với bản thảo được lưu riêng và có thể có nhiều đích. Bản thảo rời vẫn giữ định danh khi được xếp vào truyện hoặc quyển.

| Tình huống | Cách ghi và cách hiện |
|---|---|
| Chợt nghĩ ra một câu thoại | Lưu ở toàn thư viện. Xuất hiện trong **Độc lập** và **Chưa sử dụng** |
| Gắn câu thoại vào hai bản thảo rời để thử | Một ý tưởng, hai liên kết. Xuất hiện trong danh sách của cả hai bản thảo và vẫn thuộc phạm vi toàn thư viện |
| Đưa ý tưởng vào một truyện | Chuyển phạm vi sở hữu, giữ định danh và lịch sử. Nếu liên kết hiện có bị ảnh hưởng, liệt kê từng đích để tác giả xử lý trước khi chuyển |
| Dùng một ý tưởng chung trong hai truyện | Giữ ý tưởng ở toàn thư viện, tạo tham chiếu trong từng truyện. Nhãn **Dùng chung** xuất hiện ở nơi có thể sửa bản gốc |
| Bản thảo rời được chuyển vào truyện | Liên kết theo định danh vẫn trỏ tới cùng bản thảo. Danh sách Ý tưởng của truyện có thể hiện ý gắn qua bản thảo, với nguồn **Dùng chung** nếu phù hợp |
| Bản thảo bị lưu trữ, xóa hoặc khôi phục | Giữ ý tưởng gốc. Liên kết có thể hiện bản thảo đang lưu trữ hoặc không còn khả dụng. Nếu khôi phục đúng định danh, liên kết hoạt động lại |

**Độc lập** là một bộ lọc về nơi ý tưởng thuộc về. **Chưa sử dụng** là bộ lọc về tiến độ. Một ý tưởng thuộc truyện có thể chưa sử dụng. Một ý tưởng độc lập có thể đã dùng trong một bản thảo rời và được để dành cho bản thảo khác. Khi đề xuất gắn mục thuộc truyện A sang truyện B, ưu tiên cho tác giả chọn **Sao chép** hoặc chủ động chuyển mục về **Dùng chung** sau khi xem ảnh hưởng.

## 3. Vòng đời và trạng thái sử dụng

| Loại trạng thái | Giá trị đề xuất | Phạm vi thay đổi |
|---|---|---|
| **Vòng đời ý tưởng** | **Mới** → **Giữ** hoặc **Để sau**. Có thể **Lưu trữ** rồi khôi phục | Toàn ý tưởng |
| **Trạng thái sử dụng** | **Tham khảo** → **Dự định dùng** → **Đã dùng**. Có thể đổi lại khi sửa hoặc cắt cảnh | Từng liên kết với bản thảo, truyện hoặc cảnh |
| **Tình trạng đích** | Có thể mở, đang lưu trữ, thiếu đích hoặc cần gắn lại | Từng liên kết, xác định theo dữ liệu đích |

Gắn ý tưởng mặc định tạo liên kết **Tham khảo**. **Đã dùng** được đánh dấu theo xác nhận của tác giả hoặc qua một thao tác có xác nhận như **Chèn và đánh dấu đã dùng** nếu sau này bổ sung. Nếu một bản thảo đã dùng và bản kia còn dự định, giao diện có thể hiện **Đã dùng ở 1 nơi · Dự định dùng ở 1 nơi**. Trạng thái tổng được tính từ liên kết thay vì ghi thêm một công tắc chung. Bộ lọc **Chưa sử dụng** lấy những ý chưa có lượt đánh dấu **Đã dùng**. Bộ lọc **Chưa gắn** lấy những ý chưa có đích hiện hành.

**Lưu trữ** đưa ý ra khỏi hàng đợi duyệt mặc định. Ý tưởng, liên kết và trạng thái sử dụng vẫn tra được. Nếu đã dùng ở một cảnh rồi cảnh bị cắt, tác giả có thể đổi lượt đó về **Dự định dùng**, gỡ liên kết hoặc giữ lại thông tin sử dụng trong lịch sử. Khi một đích biến mất, giao diện vẫn cho thấy lần sử dụng đã ghi nhận cùng tình trạng của đích. Các lệnh đổi vòng đời, gỡ liên kết và cập nhật sử dụng nên có hoàn tác phù hợp.

## 4. Danh sách, tìm kiếm và duyệt nhanh

**Danh sách.** Các lối vào chính gồm **Tất cả**, **Độc lập**, **Trong truyện** và **Gắn với bản thảo này**. Bổ sung bộ lọc **Chưa gắn**, **Chưa sử dụng**, vòng đời, trạng thái sử dụng và tag. Tìm kiếm chạy trong phạm vi đang chọn. Cùng một ý tưởng xuất hiện một lần trong danh sách kết quả dù khớp qua nhiều liên kết. Hiện số nơi gắn và mở được từng đích.

**Tag tự tạo.** Một ý tưởng có thể mang nhiều tag như **Hội thoại**, **Nhân vật**, **Thế giới**, **Cảnh**. Tác giả tự đặt tên theo cách mình làm việc. Đề xuất dùng chung danh mục tag trong thư viện để lọc xuyên truyện. Đổi tên tag cập nhật theo định danh. Gỡ tag khỏi một ý khác với bỏ tag khỏi danh mục. Đề xuất phát hiện tên trùng khi chỉ khác hoa/thường hoặc có khoảng trắng thừa. Giữ cách viết có dấu do tác giả chọn.

**Duyệt nhanh.** Khởi động từ danh sách đã lọc, mặc định ưu tiên ý **Mới**. Mỗi thẻ hiện nội dung, tag, phạm vi và các nơi sử dụng. Có thể đọc hết nội dung trước khi chọn. Thao tác chính dùng nút hoặc phím tắt.

| Hành động | Thay đổi |
|---|---|
| **Giữ** | Đổi vòng đời sang Giữ và sang thẻ tiếp theo |
| **Để sau** | Đổi vòng đời sang Để sau, có thể duyệt lại qua bộ lọc |
| **Bỏ qua** | Sang thẻ khác trong lượt hiện tại, giữ nguyên trạng thái của thẻ |
| **Lưu trữ** | Đưa ý ra khỏi hàng đợi mặc định, có thể mở lại từ mục Lưu trữ |
| **Hoàn tác** | Khôi phục trạng thái vừa đổi và quay về đúng thẻ |

Hàng đợi giữ bộ lọc và thứ tự tại lúc bắt đầu. Trước khi hiện mỗi thẻ, đọc trạng thái mới nhất và bỏ qua thẻ đã mất hoặc đã ra khỏi phạm vi do chỉnh sửa ở nơi khác. Đóng phiên lưu vị trí để có thể tiếp tục. Khi hoàn tác một ý đã được chỉnh ở nơi khác sau lần duyệt, hiện thay đổi để tác giả quyết định trước khi ghi. Duyệt thẻ cập nhật vòng đời, còn lệnh **Đã dùng** nằm ở nơi có đích cụ thể. Chấm điểm hoặc mức ưu tiên là lựa chọn nâng cao nếu người dùng cần phân hạng bên trong nhóm **Giữ**.

## 5. Tái sử dụng và sao chép

| Lệnh | Kết quả |
|---|---|
| **Gắn / Dùng lại** | Tạo liên kết đến bản gốc, giữ một nội dung. Mỗi nơi tự có trạng thái sử dụng. Gắn lại cùng một đích ở cùng vị trí mở liên kết hiện có |
| **Sao chép thành ý tưởng mới** | Tạo ID mới, sao chép nội dung và các tag còn dùng được, lưu dấu nguồn để tra lại. Bản mới có vòng đời **Mới**, các liên kết sử dụng được tạo theo lựa chọn của tác giả |
| **Đưa vào truyện** | Thay phạm vi sở hữu của bản gốc. Xem ảnh hưởng lên liên kết trước khi áp dụng |
| **Đánh dấu đã dùng** | Xác nhận một lượt sử dụng tại đích cụ thể. Có thể bổ sung đoạn/cảnh làm bằng chứng khi chức năng neo đã có |

Ví dụ, một câu thoại được thử cho hai bản thảo. Ở bản A, tác giả giữ nguyên và đánh dấu đã dùng. Ở bản B, tác giả muốn đổi giọng nhân vật nên sao chép thành biến thể và gắn bản sao vào B. Bản A vẫn trỏ đến ý tưởng gốc và giữ lịch sử sử dụng của nó.

## 6. Dữ liệu và trạng thái chia sẻ giữa các mô-đun

| Bên ghi | Dữ liệu hoặc thao tác | Bên đọc và sử dụng |
|---|---|---|
| Ý tưởng | ID, tiêu đề, nội dung, phạm vi, vòng đời, tag và dấu nguồn khi sao chép | Thư viện hiển thị mục Dùng chung và chi tiết truyện. Soạn thảo đọc bản ghi để mở khung tham chiếu |
| Ý tưởng qua dịch vụ liên kết | Quan hệ ý tưởng ↔ truyện, bản thảo, đoạn hoặc cảnh, cùng trạng thái sử dụng | Soạn thảo hiển thị ý đã gắn. Timeline tra ý dự định, đã gieo hoặc đã thu hoạch khi có dữ liệu tương ứng |
| Thư viện qua dịch vụ dự án | Vị trí hiện tại và tình trạng của truyện, quyển và bản thảo | Ý tưởng dựng đúng danh sách theo phạm vi và đường dẫn đến đích |
| Soạn thảo và vỏ | ID của bản thảo/cảnh đang mở, khung đang thao tác, trạng thái khóa khung | Ý tưởng đề xuất đúng đích khi ghi nhanh. Mở khóa khung rồi sửa sẽ ghi về bản ghi Ý tưởng qua mô-đun sở hữu |
| Wiki và Timeline | Định danh hồ sơ hoặc sự kiện khi liên kết nâng cao | Ý tưởng liên kết đến nhân vật hoặc sự kiện. Tác giả xác nhận riêng nếu muốn đưa ý nháp thành dữ kiện trong Wiki hoặc Timeline |
| Tìm kiếm và chỉ mục | Kết quả tra cứu theo nội dung, tag và phạm vi | Danh sách và khung chọn. Kết quả có thể dựng lại từ kho dữ liệu gốc |

Tập bản ghi tối thiểu gồm **Ý tưởng**, **Tag** và **Liên kết sử dụng**. Liên kết dùng ID đích, có thể thêm neo hoặc ID cảnh, ghi thời điểm và trạng thái sử dụng. Lệnh gắn cần kiểm tra liên kết đã tồn tại để việc bấm lại hoặc thử lưu lại vẫn cho một liên kết. Tiến độ duyệt, bộ lọc và bố cục có thể lưu cục bộ. Nội dung, tag và các quan hệ đã xác nhận đi cùng dữ liệu sáng tác theo hợp đồng lưu chung.

Ở giai đoạn nâng cao, một ý tưởng đã dùng có thể có **cảnh gieo** và **cảnh thu hoạch** riêng. Thứ tự và vị trí cảnh được lấy theo mô-đun sở hữu. Khi cảnh bị dời, thông báo dựa trên các đích liên kết. Khi vị trí mơ hồ, lưu ý tưởng và hiện **Cần gắn lại** để tác giả chọn lại mốc.

## 7. Thứ tự làm và nghiệm thu

| Đợt | Công việc | Điều kiện đạt |
|---|---|---|
| 1 · Ghi và tìm lại | Ghi nhanh, lưu cục bộ, danh sách, tag và tìm kiếm | Ghi một ý từ một dòng, mở lại sau khi đóng app, tìm bằng nội dung và tag |
| 2 · Nối dự án và bản thảo | Phạm vi sở hữu, nhiều liên kết, vòng đời, trạng thái sử dụng, sao chép và khung phụ Soạn thảo | Gắn cùng ý vào hai bản thảo rời, đánh dấu đã dùng ở A, để dự định ở B. Bản sao sửa độc lập. Chuyển A vào truyện vẫn giữ ID và lịch sử sử dụng |
| 3 · Duyệt thẻ | Hàng đợi, phím tắt, lưu vị trí và hoàn tác | Duyệt qua Giữ, Để sau, Bỏ qua và Lưu trữ, hoàn tác một lượt rồi đóng và mở lại đúng vị trí. Lịch sử sử dụng vẫn khớp theo từng đích |
| 4 · Nối theo cảnh | Neo đoạn/cảnh, chứng cứ sử dụng, gieo–thu hoạch, bộ lọc hoặc xử lý hàng loạt | Dời hoặc xóa cảnh trả đúng vị trí mới hoặc trạng thái cần gắn lại. Trang Ý tưởng vẫn mở khi Wiki hoặc Timeline bị ẩn |

**Đo từ bản thử** · Thời gian từ mở lệnh ghi nhanh đến lưu thành công, thời gian tìm đến kết quả đầu tiên và tỷ lệ lượt gắn lưu thành công. Với chế độ thẻ, thử một hàng đợi thực tế rồi quan sát thời gian duyệt, tần suất Bỏ qua và Hoàn tác để chỉnh thao tác. Nhật ký kỹ thuật ghi kết quả và thời lượng, dùng dữ liệu riêng cho nội dung sáng tác.

## Tài liệu liên quan

- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
