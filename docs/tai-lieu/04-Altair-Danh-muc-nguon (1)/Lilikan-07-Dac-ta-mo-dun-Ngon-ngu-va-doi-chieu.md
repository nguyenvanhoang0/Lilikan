# Lilikan — Đặc tả mô-đun Ngôn ngữ & đối chiếu

**Trạng thái** · Đề xuất thiết kế

Mô-đun quản lý ngôn ngữ và quan hệ giữa các bản văn của cùng một nội dung. Tác giả có thể mở hai hoặc ba bản để so sánh, theo dõi bản dịch dựa trên phiên bản gốc nào, và chuẩn bị một chương kèm thuật ngữ cùng ngữ cảnh để chuyển cho người dịch hoặc biên tập viên.

## 1. Phạm vi

| Mã | Yêu cầu | Mức |
|---|---|---|
| NDO-01 | Ghi ngôn ngữ ở cấp bản thảo, cho đổi ngôn ngữ của đoạn khi cần | Cơ bản cho bản thảo, mở rộng theo đoạn |
| NDO-02 | Quản lý v1, v2, v3… của từng bản thảo, đặt tên riêng và chọn bản chính đang dùng | Cơ bản |
| NDO-03 | Đánh dấu một bản thảo là bản dịch, ghi ngôn ngữ đích và liên kết về bản nguồn | Cơ bản |
| NDO-04 | Mở hai hoặc ba bản song song trong Soạn thảo, chọn đúng ngôn ngữ và phiên bản và trạng thái khóa của từng khung | Cơ bản của luồng đối chiếu, dùng khả năng khung phụ của Soạn thảo |
| NDO-05 | Đối chiếu theo cảnh hoặc đoạn, ghi lần rà, chỉ ra phần nguồn đã thay đổi | Nâng cao |
| NDO-06 | Tra tên và thuật ngữ Wiki đa ngôn ngữ, hiển thị biến thể đã duyệt và chỗ còn thiếu | Cơ bản cho tên và thuật ngữ, nâng cao theo ngữ cảnh |
| NDO-07 | Chuẩn bị chương kèm ngữ cảnh, chọn phạm vi tiết lộ và xem trước khi xuất | Nâng cao |

Ngôn ngữ bản thảo, ngôn ngữ giao diện và thiết lập vùng có giá trị riêng. Lưu mã ngôn ngữ theo BCP 47, ví dụ `vi`, `en`, `en-US` hoặc `en-GB`. Từng khung áp dụng ngôn ngữ bản đang mở cho bộ đếm và công cụ ngôn ngữ phù hợp. Có thể khai báo một lá thư tiếng Anh bên trong bản thảo tiếng Việt. Văn bản tác giả nhập giữ nguyên qua đổi ngôn ngữ giao diện, lưu và xuất.

## 2. Bản thảo, phiên bản và bản dịch

| Cấp dữ liệu | Vai trò |
|---|---|
| **Bản thảo / Document** | ID ổn định, ngôn ngữ chính, vai trò bản gốc, bản dịch hoặc bản văn độc lập. Liên kết với mục chương hoặc nội dung chung khi phù hợp |
| **Phiên bản do tác giả quản lý** | Thuộc một Doc, có ID riêng, số thứ tự mặc định v1, v2, v3… và tên tự đặt. Có thể tạo từ bản đang viết hoặc một bản cũ |
| **Lần lưu nội dung** | Mốc kỹ thuật bên trong một phiên bản, dùng để phục hồi và xác định chính xác văn bản đã rà hoặc đã xuất |

Đề xuất tổ chức một chương như sau:

| Bản thảo | Phiên bản hiển thị | Nguồn ghi nhận |
|---|---|---|
| **Bản gốc · vi** | **VI v1 · Bản đầu**, **VI v2 · Sửa đoạn kết** | Cùng một Doc tiếng Việt |
| **Bản dịch · en** | **EN v1 · Dịch thô**, **EN v2 · Rà giọng thoại** | Một Doc tiếng Anh liên kết với Doc nguồn. Mỗi phiên bản dịch ghi mốc nguồn đã dùng |

Số phiên bản chạy riêng trong mỗi Doc. **EN v2** có thể dịch từ **VI v1**. Quan hệ nguồn lưu theo ID Doc, ID phiên bản và mốc nội dung của bản đã dùng khi dịch hoặc rà. Điều này cho phép phát hiện cả trường hợp tác giả sửa **VI v1** mà chưa tạo **VI v2**. Tên phiên bản dùng để đọc và đổi được. Định danh và liên kết vẫn theo cùng bản.

Nút **Tạo phiên bản mới** sao chép nội dung từ phiên bản được chọn để tác giả sửa riêng. **Đặt làm bản chính** chọn phiên bản đại diện của Doc khi mở từ Thư viện hoặc khi tìm kiếm mặc định. Đổi bản chính của nguồn đưa các bản dịch liên quan vào diện kiểm tra theo mốc đã rà. Một bản lưu tự động ghi vào phiên bản đang sửa. Lượt lưu kỹ thuật đi theo cơ chế phục hồi của Soạn thảo. Khi một lượt rà tham chiếu đến nội dung đã lưu, cần giữ mốc đó hoặc một bản chụp tương đương để vẫn so sánh được sau khi dọn lịch sử tự lưu.

Nếu một chương hoặc bản thảo được chuyển quyển hay chuyển vị trí, bản dịch vẫn liên kết theo định danh. Khi phiên bản nguồn tạm thời không mở được, giữ bản dịch và báo **Thiếu bản nguồn**. Nếu bản chính mới có nội dung khác, giữ cả hai mốc để tác giả quyết định cập nhật bản dịch sang bản nào.

## 3. Quan hệ với Soạn thảo

Soạn thảo cung cấp giao diện **một khung chính và tối đa hai khung phụ**. Mỗi khung hiện tên bản, ngôn ngữ, số/tên phiên bản, trạng thái lưu và khóa sửa. Ví dụ:

- **VI v1 + VI v2** để rà hai lần viết.
- **VI v2 + EN v1** để dịch hoặc biên tập.
- **VI v2 + EN v1 + EN v2** để rà hai biến thể dịch cùng nguồn.

Khung phụ tuân theo khóa của Soạn thảo. Với hai khung trỏ cùng cặp Doc–phiên bản, chỉ một khung được ghi tại một thời điểm. Hai phiên bản khác nhau có thể mở để sửa riêng nếu được mở khóa. Mỗi thao tác lưu, tìm–thay, hoàn tác và đếm chữ dùng đúng cặp Doc–phiên bản. Điểm **Viết tiếp** giữ bản đang làm việc ở khung chính. Mở một phiên bản chỉ để tham chiếu ghi đúng vai trò khi có lịch sử mở.

Đợt đầu cho mở song song và điều hướng thủ công. Sau đó cho liên kết chương/cảnh, bấm sang đoạn tương ứng và tùy chọn cuộn đồng bộ theo phần đã liên kết. Một đoạn nguồn có thể ứng với nhiều đoạn dịch, hoặc nhiều đoạn nguồn được gộp thành một đoạn dịch. Khi chưa có ánh xạ, mỗi khung cuộn độc lập.

**Trạng thái rà bản dịch** có thể gồm **Chưa rà**, **Đã rà** và **Cần rà**. Lượt rà lưu phiên bản và mốc nội dung của cả hai phía. Khi nguồn đổi, Lilikan chỉ ra cảnh hoặc đoạn bị ảnh hưởng nếu có neo. Khi bản dịch đã rà bị sửa, ghi rõ phần dịch nào đã thay đổi sau lượt rà. So sánh phiên bản nguồn dựa trên chênh lệch của nguồn. Tác giả xác nhận việc chỉnh dịch hoặc giữ bản hiện tại sau khi xem.

## 4. Wiki đa ngôn ngữ và gói ngữ cảnh

**Wiki giữ một hồ sơ cho cùng một thực thể**, với tên gốc, tên hiển thị, bí danh và thuật ngữ theo ngôn ngữ. Một mục có thể ghi cách viết, cách đọc, nghĩa, ví dụ và trạng thái **Đề xuất** hoặc **Đã duyệt**. Nếu có nhiều tên cùng ngôn ngữ, có thể chỉ định tên ưu tiên theo truyện hoặc bản dịch và ghi ngữ cảnh dùng. Tra cứu có thể hiển thị tên gốc khi thiếu tên đã duyệt ở ngôn ngữ đích, với nhãn **Chưa có tên đích**. Các biến thể chưa duyệt có thể hiện riêng để tác giả chọn.

Ví dụ, một chức danh có bản dịch mặc định và một cách gọi khác dùng khi người nói cố ý giễu cợt. Hồ sơ Wiki giữ hai cách gọi cùng ghi chú. Khi một thuật ngữ được duyệt hoặc đổi trong Wiki, Soạn thảo có thể hiển thị gợi ý rà lại ở bản dịch liên quan. Tác giả quyết định chấp nhận hoặc sửa cách dùng tại từng chỗ.

### Chuẩn bị chương kèm ngữ cảnh

1. Từ Thư viện hoặc Soạn thảo, chọn **Chuẩn bị chương**, xác định đúng Doc, phiên bản đã lưu, người nhận và ngôn ngữ đích.
2. Chọn phạm vi toàn chương, một số cảnh hoặc vùng văn bản. Chọn phần đi kèm như bản gốc/bản dịch, bảng tên và thuật ngữ, tóm tắt cảnh trước, người nói/người nghe, xưng hô, hoặc trạng thái Wiki theo mốc có dữ liệu.
3. Dùng mặc định **Đã tiết lộ đến chương này** cho gói chia sẻ. Tác giả có thể chọn phạm vi khác. Ở từng mục, phần xem trước cho biết dữ kiện nào được đưa vào và nguồn của nó. Nếu mốc kể hoặc trạng thái còn mơ hồ, để tác giả duyệt nội dung cụ thể trước khi thêm.
4. Xuất một gói đọc được ngoại tuyến. Bản đầu có thể dùng **Markdown UTF-8** với nội dung chương và bảng ngữ cảnh. Ghi kèm ID hoặc tên bản và ngày xuất để tra lại bản nguồn đã dùng.

Bảng thuật ngữ đề xuất bắt đầu với các hồ sơ đã được gắn vào chương/cảnh. Tác giả có thể thêm hoặc bỏ mục ngay ở bước xem trước. Tên thật, bí danh, tóm tắt, ghi chú và siêu dữ liệu đính kèm đều theo cùng giới hạn tiết lộ. Khi Timeline hoặc Wiki nâng cao chưa có đủ mốc, gói vẫn có thể dùng phần ngữ cảnh tác giả chọn thủ công. Gói xuất là bản cố định của nội dung đã xem trước.

## 5. Dữ liệu chia sẻ

| Bên sở hữu | Dữ liệu dùng chung |
|---|---|
| **Kho tài liệu / Soạn thảo** | Doc, phiên bản, nội dung đã lưu và neo đoạn. Soạn thảo quản lý khung, khóa, sửa và phục hồi |
| **Ngôn ngữ & đối chiếu** | Quan hệ nguồn–dịch, mốc đã rà, ánh xạ đoạn/cảnh và cấu hình gói ngữ cảnh |
| **Wiki** | Tên, thuật ngữ đã duyệt, biến thể, căn cứ, giới hạn tiết lộ và trạng thái tại mốc |
| **Timeline** | Cảnh, sự kiện, thứ tự kể và mốc thế giới để xác định phạm vi ngữ cảnh |
| **Thư viện / Tìm kiếm** | Thư viện mở bản chính hoặc bản được ghi ở điểm viết tiếp. Tìm kiếm có thể lọc ngôn ngữ và phiên bản khi nâng cao |

Thiết lập bố cục và trạng thái khóa lưu theo workspace. Nội dung, phiếu rà và quan hệ bản dịch đi cùng dữ liệu dự án. Tìm kiếm mặc định dùng bản chính. Khi cho tìm cả phiên bản cũ, kết quả hiện rõ ngôn ngữ, số phiên bản và bản chứa đoạn khớp.

## 6. Thứ tự làm và nghiệm thu

| Đợt | Việc chính | Ca đạt |
|---|---|---|
| **1 · Doc và phiên bản** | Ngôn ngữ, tạo/đặt tên phiên bản, bản chính, liên kết nguồn–dịch | Tạo VI v1/v2 và EN v1/v2, gắn EN v2 với VI v1. Đổi tên và chuyển chương vẫn giữ quan hệ |
| **2 · Hai rồi ba khung** | Nối bộ chọn bản với Soạn thảo, lưu và khóa đúng đích | Mở VI v2 + EN v1 + EN v2. Sửa EN v2, hoàn tác và đóng/mở lại. Hai khung còn lại hiển thị đúng phiên bản của chúng |
| **3 · Wiki và gói chương** | Tên đa ngôn ngữ, thuật ngữ đã duyệt, xem trước và xuất | Xuất một chương Việt cho người dịch Anh. Gói có đúng phiên bản, xưng hô và thuật ngữ. Tên bí mật chưa lộ không xuất hiện trong phần nội dung, đoạn trích hoặc siêu dữ liệu |
| **4 · Rà theo cảnh** | Ánh xạ tách/gộp, so sánh nguồn, Cần rà | Sửa một cảnh trong VI v1 sau khi EN v2 đã được rà. Chỉ đúng phần liên quan cần rà và giữ bản dịch để tác giả quyết định |

Ưu tiên luồng Việt–Anh. Mở rộng quy tắc đặc thù theo từng ngôn ngữ dựa trên các ca kiểm thử của tài liệu đa ngôn ngữ. Có thể gác căn đoạn tự động, bộ nhớ dịch sâu và dịch máy tới khi luồng phiên bản, tra thuật ngữ và rà thủ công hoạt động ổn định.

## Tài liệu đối chiếu

- [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](https://chatgpt.com/library?file_id=libfile_2935b42d4910819181fb751d54882a92&account_id=personal)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](https://chatgpt.com/library?file_id=libfile_905ca5d545dc8191896efe2529fae5ca&account_id=personal)
