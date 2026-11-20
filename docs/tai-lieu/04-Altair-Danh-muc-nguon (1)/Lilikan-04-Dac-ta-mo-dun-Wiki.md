# Lilikan — Đặc tả mô-đun Wiki

**Trạng thái** · Đề xuất thiết kế · 18/11/2026

Wiki lưu những gì tác giả đã ghi nhận về nhân vật, vật phẩm, thuật ngữ, địa điểm và các quy tắc của thế giới. Mức cơ bản hoạt động ngay cả khi chưa có Timeline hoặc chương nào. Khi nối Timeline, Wiki trả lời thêm câu hỏi “Chi tiết này đúng ở mốc nào, và điều gì đã làm nó thay đổi?”.

## 1. Mức cơ bản · Hồ sơ, tra cứu và nguồn

| Mã | Chức năng | Mức |
|---|---|---|
| WIKI-01 | Tạo, sửa, lưu trữ và khôi phục hồ sơ | Cơ bản |
| WIKI-02 | Tìm và lọc theo tên, bí danh, loại hồ sơ, tag và phạm vi | Cơ bản |
| WIKI-03 | Quản lý Wiki thuộc truyện và Wiki dùng chung ngoài truyện | Cơ bản |
| WIKI-04 | Gắn liên kết giữa hồ sơ và đính kèm nguồn từ ý tưởng, chương hoặc đoạn | Cơ bản |
| WIKI-05 | Duyệt toàn bộ hoặc một phần ý tưởng để tạo hồ sơ chính thức hoặc bổ sung hồ sơ đã có | Cơ bản khi mô-đun Ý tưởng khả dụng |
| WIKI-06 | Tra hồ sơ và gắn từ khóa Wiki trong Soạn thảo, mở hồ sơ ở khung phụ | Tra và xác nhận liên kết ở mức cơ bản. Khung phụ theo mức nâng cao của Soạn thảo |
| WIKI-07 | Ghi và tra trạng thái, thuộc tính hoặc quan hệ tại mốc/khoảng thời gian | Nâng cao cùng Timeline |
| WIKI-08 | Xem lịch sử thay đổi, căn cứ và cảnh báo tác động khi dời mốc | Nâng cao cùng Timeline |
| WIKI-09 | Ghi bản chất, vỏ bọc và thời điểm tiết lộ cho nhân vật hoặc độc giả | Nâng cao theo nhu cầu kể chuyện |

### Loại hồ sơ ban đầu

| Loại | Trường gợi ý |
|---|---|
| **Nhân vật / sinh vật** | Danh tính, ngoại hình, xuất thân, năng lực, giới hạn, giọng nói và quan hệ |
| **Vật phẩm** | Hình dạng, công dụng, điều kiện kích hoạt, người tạo, người sở hữu, người giữ và người dùng |
| **Thuật ngữ** | Định nghĩa, cách viết, biến thể, cách đọc, bản dịch đã duyệt và ví dụ |
| **Địa điểm** | Mô tả, vị trí tương đối, nơi chứa hoặc thuộc về, khả năng tiếp cận |
| **Tổ chức / cộng đồng / giống loài** | Mô tả, vai trò, thành viên, phạm vi, đặc điểm hoặc mục đích |
| **Luật / quy tắc / hệ thống** | Điều kiện, phạm vi áp dụng, hệ quả, ngoại lệ và hệ thống liên quan |

Khi tạo hồ sơ, tác giả nhập tên làm việc và chọn loại hoặc để **Khác**. Các trường còn lại là tùy chọn. Một thanh kiếm có ý thức có thể mang cả loại **Vật phẩm** và **Nhân vật** dưới cùng một định danh. Bắt đầu với một tập quan hệ ngắn như **thuộc về**, **nằm trong**, **sở hữu**, **giữ hộ**, **là thành viên** và **liên quan đến**. Cho thấy hai đầu của quan hệ và vai trò của mỗi đầu khi mở hồ sơ. Các quan hệ khác trong tài liệu thuộc tính là danh mục tham khảo để mở rộng theo nhu cầu.

Hồ sơ có thể thuộc một truyện hoặc thuộc mục **Dùng chung** trong Thư viện. Một truyện có thể tham chiếu hồ sơ chung. Tên và bí danh là dữ liệu tra cứu, còn liên kết dùng ID ổn định. Đổi tên hồ sơ giữ các liên kết đang có. Tên trùng trả về các ứng viên để tác giả chọn. Khi sửa hồ sơ dùng chung, hiển thị phạm vi và các truyện đang tham chiếu trước những thay đổi có ảnh hưởng. Hồ sơ riêng có thể dùng khi một truyện cần phát triển dị bản riêng.

## 2. Duyệt ý tưởng thành hồ sơ Wiki chính thức

1. Từ ý tưởng hoặc thẻ duyệt, chọn **Đưa vào Wiki**. Tác giả có thể lấy toàn bộ ý hoặc chỉ phần được chọn.
2. Chọn phạm vi **Dùng chung** hoặc một truyện, rồi chọn **Tạo hồ sơ mới** hay **Bổ sung hồ sơ có sẵn**. Gợi ý hồ sơ trùng tên hoặc bí danh để đối chiếu. Tác giả chọn đích.
3. Xem trước tên, loại hồ sơ và thông tin sẽ bổ sung. Khi trường đã có giá trị khác, hiện cả hai để tác giả chọn giữ, thay hoặc bổ sung tùy loại trường. Nếu còn chi tiết bỏ ngỏ, có thể ghi là **Chưa xác định**.
4. Khi xác nhận và lưu thành công, Wiki lưu dữ kiện đã duyệt và một liên kết về ý tưởng nguồn. Ý tưởng giữ nội dung và vòng đời. Giao diện Ý tưởng hiển thị phần nào đã đưa vào Wiki và mở được hồ sơ đích.

**Chính thức** nghĩa là tác giả duyệt nội dung vào hồ sơ ở phạm vi đã chọn. Việc đó có thể xác lập thông tin nền từ trước khi viết chương. Ý tưởng đã đưa vào Wiki có thể vẫn **Chưa sử dụng** trong bản thảo. Trạng thái sử dụng theo bản thảo hoặc cảnh chỉ đổi khi có thao tác xác nhận ở đích tương ứng. Dữ kiện đã đưa vào Wiki có thể được biên tập độc lập. Sửa ý tưởng nguồn về sau giữ đường dẫn nguồn và cho tác giả chủ động mở một lượt duyệt mới.

Ghi hồ sơ và liên kết nguồn thành một thao tác có thể khôi phục. Nếu lưu bị ngắt, khôi phục về trạng thái nhất quán. Thử lại cùng lượt duyệt dùng cùng mã thao tác để tránh nhân đôi hồ sơ hoặc dữ kiện.

## 3. Mức nâng cao · Wiki theo mốc Timeline

**Timeline ghi quá trình. Wiki ghi trạng thái và quan hệ có hiệu lực tại mốc đang xét.** Ví dụ, Timeline ghi sự kiện chuyển giao một thanh kiếm. Wiki ghi ai sở hữu, ai giữ và tình trạng của kiếm trước và sau sự kiện. Nếu nhân vật cho mượn, quan hệ cầm giữ có thể đổi trong khi chủ sở hữu vẫn giữ nguyên.

| Thành phần | Cách ghi đề xuất |
|---|---|
| **Hồ sơ nền** | ID, tên, loại, mô tả và những thông tin nền do tác giả ghi. Có thể đánh dấu giá trị nền áp dụng từ mốc nào nếu đã biết |
| **Bản ghi trạng thái** | Hồ sơ, thuộc tính, giá trị, mốc bắt đầu, mốc kết thúc nếu có, phạm vi dòng thời gian và nguồn hoặc căn cứ nếu có |
| **Biến chuyển** | Liên kết từ trạng thái đến sự kiện có liên quan. Chọn rõ hiệu lực **trước**, **sau** hoặc **trong khoảng** nếu cùng một sự kiện cần xem nhiều giá trị |
| **Quan hệ có hiệu lực** | Hai đầu mối, loại quan hệ, chiều, khoảng hiệu lực, điều kiện và căn cứ nếu có |
| **Mốc chưa rõ** | Cho ghi quan hệ như **sau trận chiến** hoặc **trước khi nhân vật rời thành**. Hiện **Chưa xác định** khi dữ liệu chưa đủ để biết giá trị tại mốc đang xem |

Từ Wiki chọn **Tại mốc…** hoặc mở đúng ngữ cảnh từ Timeline. Bản cơ bản hiển thị hồ sơ tổng quan. Nếu tác giả đã ghi trạng thái theo thời gian, Wiki ghi rõ mốc và dòng đang xem. Chọn mốc trong Soạn thảo có thể lấy từ cảnh đang mở khi cảnh đã gắn sự kiện. Nếu cảnh có nhiều mốc hoặc chưa có mốc, cho tác giả chọn hoặc mở tổng quan.

- **Áp dụng theo hiệu lực.** Giá trị bắt đầu có hiệu lực tại mốc đã chọn và kết thúc ở mốc được ghi. Thuộc tính thay thế nhau có thể kết thúc tại lần thay đổi tiếp theo đã xác lập. Thuộc tính có thể cùng tồn tại, như nhiều kỹ năng, được tra theo từng mục. Khi hai giá trị loại trừ nhau chồng mốc hoặc thứ tự còn mơ hồ, hiện các bản ghi liên quan để tác giả xác nhận.
- **Dời sự kiện.** Các giá trị được neo theo sự kiện có thể kéo theo vị trí mới. Hiện trước các trạng thái, quan hệ và cảnh bị ảnh hưởng khi thay đổi có nhiều phụ thuộc. Mốc được ghi độc lập giữ hiệu lực đã khai báo. Nếu xóa sự kiện, giữ bản ghi Wiki và báo **Cần gắn lại**.
- **Tách dòng khi cần.** Tra trong dòng, nhánh hoặc lượt đang xét. Làm một dòng và mốc tương đối trước. Khi hỗ trợ vòng lặp hoặc tầng mộng, trạng thái thuộc lượt hay tầng đó cần quy chiếu rõ. Sự kiện một nhân vật chết trong mơ có thể ảnh hưởng đến ký ức của người mơ mà tình trạng sống của nhân vật trong dòng chính vẫn theo hồ sơ dòng chính.
- **Giữ nguồn.** Trạng thái có thể do tác giả xác lập trực tiếp, có căn cứ từ sự kiện, hoặc được ghi theo một đoạn. Di chuyển đoạn trong thứ tự kể cập nhật vị trí dẫn nguồn. Hiệu lực trong thế giới theo mốc mà tác giả đã chọn.

### Ba mốc cần tra riêng

| Câu hỏi | Ví dụ về một tổ chức bị coi là phản diện |
|---|---|
| **Chuyện gì thật sự xảy ra, và khi nào?** | Tổ chức âm thầm bảo vệ vùng đất từ trước khi truyện bắt đầu |
| **Chuyện đó được kể hoặc hé lộ ở đâu?** | Độc giả thấy một manh mối ở chương 12 và được biết sự thật ở chương 40 |
| **Ai biết hoặc tin điều gì tại mốc đó?** | Một nhân vật biết từ sớm, nhân vật khác vẫn tin vào vỏ bọc tới sau chương 40 |

Mức mở rộng đầu tiên có thể lưu **Bản chất thật**, **Vỏ bọc** và liên kết đến cảnh tiết lộ. Theo dõi mức biết hoặc tin của từng nhân vật là đợt sau. Khi tra Wiki hoặc xuất gói bối cảnh theo chương, tác giả chọn chế độ xem đầy đủ hoặc giới hạn theo những gì đã tiết lộ tới chương đó. Mốc tiết lộ chưa có cần hiện **Chưa xác định** trong chế độ tác giả. Thông tin chưa được duyệt để lộ được giữ ngoài bản xuất giới hạn.

## 4. Dữ liệu và trạng thái dùng chung

| Bên ghi | Dữ liệu hoặc thao tác | Bên đọc và sử dụng |
|---|---|---|
| **Wiki** | Hồ sơ, loại, tên/bí danh, thuộc tính, quan hệ, bản ghi trạng thái và nguồn | Thư viện liệt kê đúng phạm vi. Soạn thảo tra tên, mở hồ sơ và gắn ID. Timeline hiển thị các biến chuyển đã nối |
| **Thư viện / lõi dự án** | Phạm vi truyện, mục dùng chung và quan hệ tham chiếu | Wiki giới hạn danh sách, tìm đúng truyện và cho biết bản ghi đang được dùng ở đâu |
| **Timeline** | Sự kiện, mốc, thứ tự thế giới, dòng thời gian và tình trạng mốc | Wiki tính giá trị tại mốc đang xem. Nếu Timeline bị ẩn, hồ sơ cơ bản vẫn mở và các liên kết đã ghi vẫn còn |
| **Soạn thảo / lõi tài liệu** | ID bản thảo, đoạn/cảnh, phiên bản và ngữ cảnh đang mở | Wiki đối chiếu nguồn và mở đúng đoạn. Soạn thảo gửi yêu cầu sửa hồ sơ qua Wiki và áp dụng khóa của khung |
| **Ý tưởng** | ID và nội dung được tác giả chọn để duyệt | Wiki lưu bản đã duyệt và liên kết nguồn. Ý tưởng hiển thị kết quả duyệt sau khi lưu thành công |
| **Ngôn ngữ & đối chiếu / Tìm kiếm** | Quy tắc tra tên, cấu hình ngôn ngữ và chỉ mục | Wiki giữ tên và thuật ngữ đã duyệt. Tìm kiếm nhận dữ liệu cho chỉ mục theo phạm vi và giới hạn tiết lộ khi có |

**Trạng thái xem** gồm hồ sơ đang mở, mốc đang chọn, góc nhìn và phạm vi hiển thị. Có thể lưu cục bộ. **Trạng thái trong truyện** gồm nội dung hồ sơ, mốc hiệu lực đã ghi, nguồn và liên kết. Dữ liệu này đi cùng dự án. Chỉ mục và kết quả tra theo mốc có thể dựng lại. Khi Wiki mở bên cạnh chương, đổi mốc chỉ thay ngữ cảnh hiển thị. Thay đổi dữ kiện cần một thao tác sửa rõ ràng.

## 5. Triển khai và nghiệm thu

| Đợt | Làm gì | Kiểm tra đạt |
|---|---|---|
| **1 · Wiki độc lập** | Kho hồ sơ, danh sách loại, phạm vi, quan hệ cơ bản và tìm kiếm | Tạo hồ sơ ngay khi chưa có chương và Timeline. Mở lại, tìm qua bí danh, đổi tên và kiểm tra liên kết giữ đúng ID |
| **2 · Nối Ý tưởng và Soạn thảo** | Duyệt một phần ý tưởng, bổ sung hồ sơ, tra và xác nhận từ khóa Wiki | Chọn một đoạn của ý tưởng, duyệt vào hồ sơ có sẵn, thử lưu lỗi và thử lại. Kiểm tra ý tưởng gốc còn nguyên, hồ sơ ghi đúng một lượt và trạng thái dùng trong bản thảo giữ theo đích |
| **3 · Trạng thái theo mốc** | Nối Wiki với một dòng Timeline, ghi trạng thái trước/sau và cảnh báo tác động | Thử thanh kiếm được cho mượn rồi trả. Tra trước, trong và sau khoảng mượn. Dời mốc trả và xem đúng quan hệ cầm giữ thay đổi. Thử mốc không rõ và mốc bị xóa |
| **4 · Tiết lộ và mở rộng** | Bản chất/vỏ bọc, cảnh tiết lộ, truy vấn theo chương. Mở rộng nhánh, tầng và người biết khi có nhu cầu | Dời cảnh tiết lộ sang chương khác, kiểm tra chế độ tra theo chương đổi tương ứng. Tra trạng thái trong thế giới vẫn theo mốc hiệu lực. Thử gói bối cảnh giới hạn tiết lộ |

Có thể gác lại sơ đồ quan hệ tương tác, hệ luật tự suy diễn, cảnh báo nhất quán toàn truyện, phân tích tự động toàn bộ bản thảo và mô hình nhận thức chi tiết cho mọi nhân vật. Trước mắt đo thời gian mở hồ sơ, tìm kết quả đầu tiên, tra trạng thái tại mốc và lưu lượt duyệt. Dùng bộ truyện mẫu có bí danh trùng, nhiều loại hồ sơ và mốc thiếu dữ kiện.

## Tài liệu đối chiếu

- [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · trọng tâm các nhóm 2, 5–9, 12 và ba trục của một chi tiết
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](https://chatgpt.com/library?file_id=libfile_d2911c61e01c81918362c3712c2fe8ac&account_id=personal)
