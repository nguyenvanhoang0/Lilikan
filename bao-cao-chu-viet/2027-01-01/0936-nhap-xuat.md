# Rà chữ · Nhập, xuất · 01/01/2027 09:36

- **Main** 6b3e87f7928f3bb2ccc64c098b4c6a72bfb17e81
- **Tóm tắt** 125 câu; 35 câu có gợi ý; lặp lại nhiều nhất: từ kỹ thuật lọt ra màn («ID phiên bản», «xung đột định danh», «đích»), rồi tới cùng một thứ gọi hai kiểu («máy này» và «kho», «chép» và «tạo bản sao», nút từng dòng và nút «Áp cho tất cả»). Gấp nhất là câu ghi chú nói bản đang có vẫn còn trong lịch sử, không đúng với hồ sơ và ý tưởng

### `transfer.choice.copy`
- Nay: «Tạo bản sao»
- Nhãn: Ổn · nút chọn ở từng dòng của bảng mục khác nhau · khớp nút cùng việc ở hàng «Áp cho tất cả»
- Gợi ý: giữ
- Chốt:

### `transfer.choice.keep_local`
- Nay: «Giữ trong kho»
- Nhãn: Ổn · nút chọn ở từng dòng của bảng mục khác nhau · đi cặp với «Nhận từ gói», rõ; câu dài hơn ở transfer.import.apply_all.keep_local nên theo câu này
- Gợi ý: giữ
- Chốt:

### `transfer.choice.skip`
- Nay: «Bỏ mục này»
- Nhãn: Khó hiểu · nút chọn ở từng dòng của bảng mục khác nhau, chỉ khi mục xung đột định danh · «Bỏ» dễ hiểu là xóa mục khỏi kho; thật ra chỉ là không nhập, kho không đổi
- Gợi ý: «Không nhập»
- Chốt:

### `transfer.choice.take_incoming`
- Nay: «Nhận từ gói»
- Nhãn: Ổn · nút chọn ở từng dòng của bảng mục khác nhau · ngắn, rõ; câu ghi chú và hàng «Áp cho tất cả» nên gọi đúng tên nút này
- Gợi ý: giữ
- Chốt:

### `transfer.date.clock`
- Nay: «{day} {clock}»
- Nhãn: Ổn · ngày kèm giờ gói được tạo · chỉ ghép ngày và giờ; tiếng Anh có thể cần đổi thứ tự
- Gợi ý: giữ
- Chốt:

### `transfer.date.today`
- Nay: «hôm nay {clock}»
- Nhãn: Khó dịch · mốc sửa trong ngày, ghép vào giữa câu transfer.difference.edited · giữ câu, viết thường vì luôn đứng sau «sửa»; người dịch cần biết câu ghép đó
- Gợi ý: giữ
- Chốt:

### `transfer.difference.collides`
- Nay: «Cùng ID phiên bản nhưng khác nội dung, không dùng lại được»
- Nhãn: Khó hiểu · cột Khác nhau của bảng, khi mục xung đột định danh · «ID phiên bản» là từ kỹ thuật; «không dùng lại được» không nói cái gì không dùng được và hậu quả là gì
- Gợi ý: «Bản trong gói trùng mã phiên bản với bản trong kho nhưng khác nội dung, nên không nhận thẳng vào được»
- Chốt:

### `transfer.difference.content`
- Nay: «Nội dung khác nhau»
- Nhãn: Ổn · cột Khác nhau của bảng, khi không có mốc sửa · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.difference.edited`
- Nay: «Trong kho sửa {local} · trong gói sửa {incoming}»
- Nhãn: Khó dịch · cột Khác nhau của bảng · giữ câu; hai tham số là «hôm nay 11:42» hoặc một ngày như «05/12», tiếng Anh cần câu đứng được với cả hai dạng
- Gợi ý: giữ
- Chốt:

### `transfer.difference.stories`
- Nay: «Thay đổi ở đây ảnh hưởng {count} Truyện»
- Nhãn: Khó dịch · dòng nhỏ dưới cột Khác nhau, khi hồ sơ Dùng chung có từ 3 Truyện dùng · giữ câu; {count} luôn từ 3 nên tiếng Anh chỉ cần số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.difference.two_stories`
- Nay: «Thay đổi ở đây ảnh hưởng cả hai Truyện»
- Nhãn: Ổn · như trên, khi đúng hai Truyện dùng · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.archived`
- Nay: «Lưu trữ»
- Nhãn: Ổn · nhãn đầu hàng của ô đánh dấu «Gồm cả Chương đang ở Lưu trữ» · là tên nơi Lưu trữ, không phải lệnh cất đi; người dịch cần biết điều đó
- Gợi ý: giữ
- Chốt:

### `transfer.export.chapter`
- Nay: «Chương»
- Nhãn: Ổn · nút chọn phạm vi xuất, và nhãn ô chọn Chương · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.choose`
- Nay: «Chọn…»
- Nhãn: Ổn · nút cạnh Thư mục đích · ngắn, mở hộp chọn thư mục
- Gợi ý: giữ
- Chốt:

### `transfer.export.destination`
- Nay: «Thư mục đích»
- Nhãn: Ổn · nhãn của hàng chọn nơi xuất · cùng từ với studio.export.replace_description
- Gợi ý: giữ
- Chốt:

### `transfer.export.done`
- Nay: «Đã xuất {count} tệp»
- Nhãn: Khó dịch · tiêu đề khung kết quả xuất · giữ câu; tiếng Anh cần số ít và số nhiều cho {count}
- Gợi ý: giữ
- Chốt:

### `transfer.export.done_archived`
- Nay: «Trong đó có {count} tệp từ Lưu trữ.»
- Nhãn: Ổn · dòng trong khung kết quả, khi có Chương lấy từ Lưu trữ · rõ; {count} cần số ít, số nhiều khi dịch
- Gợi ý: giữ
- Chốt:

### `transfer.export.empty.archived`
- Nay: «Mọi Chương ở đây đang ở Lưu trữ. Đánh dấu “Gồm cả Chương đang ở Lưu trữ” để xuất.»
- Nhãn: Lệch từ · dòng báo dưới biểu mẫu, khi mọi Chương của phạm vi đang ở Lưu trữ · ngoặc “…” trong khi nhãn nút ở nơi khác dùng «…»; «để xuất» hơi cụt
- Gợi ý: «Mọi Chương ở đây đang ở Lưu trữ. Đánh dấu «Gồm cả Chương đang ở Lưu trữ» để xuất các Chương đó.»
- Chốt:

### `transfer.export.empty.chapter`
- Nay: «Truyện này chưa có Chương.»
- Nhãn: Ổn · thay cho ô chọn Chương, và dòng báo khi cả Truyện trống · rõ; ở phạm vi Chương câu này cũng hiện khi mọi Chương đang ở Lưu trữ, xem câu hỏi 6
- Gợi ý: giữ
- Chốt:

### `transfer.export.empty.story`
- Nay: «Kho này chưa có Truyện nào.»
- Nhãn: Ổn · thay cho ô chọn Truyện khi kho trống · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.empty.volume`
- Nay: «Truyện này chưa có Quyển.»
- Nhãn: Ổn · thay cho ô chọn Quyển · rõ, cùng dạng với transfer.export.empty.chapter
- Gợi ý: giữ
- Chốt:

### `transfer.export.entry`
- Nay: «{name} · {title}»
- Nhãn: Ổn · tên Chương trong ô chọn và trong bảng nhập, như «Chương 7 · Cầu Bến Gió» · chỉ ghép số và tên
- Gợi ý: giữ
- Chốt:

### `transfer.export.entry_count`
- Nay: «{name} · {count} Chương»
- Nhãn: Khó dịch · tên Quyển chưa đặt tên trong ô chọn, như «Quyển 2 · 25 Chương» · giữ câu; {count} cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.export.include_archived`
- Nay: «Gồm cả Chương đang ở Lưu trữ»
- Nhãn: Ổn · nhãn ô đánh dấu · rõ; transfer.export.empty.archived nhắc nguyên câu này nên đổi thì đổi cả hai
- Gợi ý: giữ
- Chốt:

### `transfer.export.lead`
- Nay: «Mỗi Chương một tệp .md, đánh số theo thứ tự trong Truyện.»
- Nhãn: Ổn · câu mở đầu biểu mẫu xuất · khớp settings.transfer.export_description
- Gợi ý: giữ
- Chốt:

### `transfer.export.leftovers`
- Nay: «Tệp của lần xuất trước nay không còn dùng. Lilikan không xóa tệp nào:»
- Nhãn: Khó hiểu · khung kết quả xuất, đứng ngay trên danh sách tên tệp thừa · dấu hai chấm nằm sau «không xóa tệp nào» nên danh sách bên dưới trông như các tệp không bị xóa; đổi thứ tự hai câu
- Gợi ý: «Lilikan không xóa tệp nào. Các tệp của lần xuất trước nay không còn dùng:»
- Chốt:

### `transfer.export.more_files`
- Nay: «và {count} tệp nữa»
- Nhãn: Khó dịch · dòng cuối danh sách tệp, khi dài quá 8 tên · giữ câu; là phần nối của danh sách, {count} cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.export.needs_destination`
- Nay: «Chọn thư mục đích trước»
- Nhãn: Ổn · gợi ý khi rê chuột vào nút Xuất đang mờ · nói đúng việc cần làm
- Gợi ý: giữ
- Chốt:

### `transfer.export.no_destination`
- Nay: «Chưa chọn»
- Nhãn: Ổn · thay cho đường dẫn khi chưa chọn thư mục · ngắn, rõ vì đứng cạnh Thư mục đích
- Gợi ý: giữ
- Chốt:

### `transfer.export.scope`
- Nay: «Phạm vi»
- Nhãn: Ổn · nhãn hàng chọn Chương, Quyển hay Truyện · rõ nhờ ba nút bên cạnh
- Gợi ý: giữ
- Chốt:

### `transfer.export.scope_label`
- Nay: «Phạm vi xuất»
- Nhãn: Ổn · tên của nhóm nút đó cho trình đọc màn hình · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.story`
- Nay: «Truyện»
- Nhãn: Ổn · nhãn ô chọn Truyện, và nút phạm vi cả Truyện · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.submit`
- Nay: «Xuất»
- Nhãn: Ổn · nút chính của biểu mẫu xuất · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.title`
- Nay: «Xuất Markdown»
- Nhãn: Ổn · tiêu đề màn xuất, và tên tính năng ở Thư viện chức năng · khớp settings.transfer.export
- Gợi ý: giữ
- Chốt:

### `transfer.export.version`
- Nay: «Bản»
- Nhãn: Khó dịch · nhãn hàng nói xuất bản nào · giữ câu, rõ nhờ chữ bên cạnh; «bản» ở đây là phiên bản của Chương, không phải bản sao
- Gợi ý: giữ
- Chốt:

### `transfer.export.version_text`
- Nay: «Bản chính hiện tại của mỗi Chương»
- Nhãn: Ổn · chữ cạnh nhãn Bản · cùng cách gọi với studio.export.version_note
- Gợi ý: giữ
- Chốt:

### `transfer.export.volume`
- Nay: «Quyển»
- Nhãn: Ổn · nút chọn phạm vi xuất, và nhãn ô chọn Quyển · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.export.volume_entry`
- Nay: «{name} · {title} · {count} Chương»
- Nhãn: Khó dịch · tên Quyển trong ô chọn, như «Quyển 2 · Gió chướng · 25 Chương» · giữ câu; {count} cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.field_kind.date`
- Nay: «Ngày»
- Nhãn: Ổn · tên kiểu của trường, trong câu báo trường khác kiểu · khớp wiki_edit.live.kind.date
- Gợi ý: giữ
- Chốt:

### `transfer.field_kind.number`
- Nay: «Số»
- Nhãn: Ổn · tên kiểu của trường, trong câu báo trường khác kiểu · khớp wiki_edit.live.kind.number
- Gợi ý: giữ
- Chốt:

### `transfer.field_kind.option`
- Nay: «Lựa chọn»
- Nhãn: Ổn · tên kiểu của trường, trong câu báo trường khác kiểu · khớp wiki_edit.live.kind.option
- Gợi ý: giữ
- Chốt:

### `transfer.field_kind.ref`
- Nay: «Hồ sơ khác»
- Nhãn: Ổn · tên kiểu của trường, trong câu báo trường khác kiểu · khớp wiki_edit.live.kind.ref
- Gợi ý: giữ
- Chốt:

### `transfer.field_kind.text`
- Nay: «Chữ»
- Nhãn: Ổn · tên kiểu của trường, trong câu báo trường khác kiểu · khớp wiki_edit.live.kind.text
- Gợi ý: giữ
- Chốt:

### `transfer.import.apply_all`
- Nay: «Áp cho tất cả»
- Nhãn: Ổn · chữ đầu hàng nút ở góc bảng · rõ; «Áp» hay «Áp dụng» đã hỏi ở báo cáo Truyện, Quyển, Chương, câu 4
- Gợi ý: giữ
- Chốt:

### `transfer.import.apply_all.copy`
- Nay: «Tạo bản sao»
- Nhãn: Ổn · nút chọn cạnh «Áp cho tất cả» · khớp transfer.choice.copy
- Gợi ý: giữ
- Chốt:

### `transfer.import.apply_all.keep_local`
- Nay: «Giữ bản trong kho»
- Nhãn: Lệch từ · nút chọn cạnh «Áp cho tất cả» · cùng việc mà nút ở từng dòng ghi «Giữ trong kho» (transfer.choice.keep_local); hai hàng nút ở cùng một màn
- Gợi ý: «Giữ trong kho»
- Chốt:

### `transfer.import.apply_all.take_incoming`
- Nay: «Nhận bản trong gói»
- Nhãn: Lệch từ · nút chọn cạnh «Áp cho tất cả» · cùng việc mà nút ở từng dòng ghi «Nhận từ gói» (transfer.choice.take_incoming)
- Gợi ý: «Nhận từ gói»
- Chốt:

### `transfer.import.choice_label`
- Nay: «Cách xử lý {title}»
- Nhãn: Ổn · tên của nhóm nút ở mỗi dòng, cho trình đọc màn hình · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.column.choice`
- Nay: «Cách xử lý»
- Nhãn: Ổn · đầu cột · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.column.difference`
- Nay: «Khác nhau»
- Nhãn: Ổn · đầu cột · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.column.item`
- Nay: «Mục»
- Nhãn: Ổn · đầu cột · rõ; «mục» ở màn này là Chương, hồ sơ, ý tưởng… nói chung, khi dịch nên dùng một từ cho cả màn
- Gợi ý: giữ
- Chốt:

### `transfer.import.conflict.advice`
- Nay: «Chưa nhập được gói này. Xóa giá trị của trường này ở các hồ sơ trên máy kia, kể cả hồ sơ đang Lưu trữ, rồi xuất gói lại. Giá trị đã xóa không đi theo gói, nên chép ra chỗ khác trước nếu cần.»
- Nhãn: Khó hiểu · câu cuối của dải báo trường khác kiểu, lúc này chưa nhập được · màn chưa nói «máy kia» là máy nào, và hai kho có thể ở cùng một máy; dải có thể nêu nhiều trường mà câu nói «trường này»; app chưa có lệnh tên «Xuất gói»
- Gợi ý: «Chưa nhập được gói này. Mở kho đã tạo ra gói, xóa giá trị của các trường trên ở mọi hồ sơ, kể cả hồ sơ đang ở Lưu trữ, rồi tạo gói lại. Giá trị đã xóa không đi theo gói, nên chép ra chỗ khác trước nếu cần.»
- Chốt:

### `transfer.import.conflict.field`
- Nay: «{field}: ở máy này là {local}, ở gói là {incoming}»
- Nhãn: Lệch từ · từng dòng của dải báo trường khác kiểu · chỗ khác của màn gọi là «trong kho», «trong gói»; ở đây là «ở máy này», «ở gói»
- Gợi ý: «{field}: trong kho là {local}, trong gói là {incoming}»
- Chốt:

### `transfer.import.conflict.title`
- Nay: «Trường khác kiểu giữa máy này và gói»
- Nhãn: Lệch từ · tiêu đề dải báo trường khác kiểu · «máy này» thay cho «kho» như câu trên; thiếu động từ nên đọc như tên một cột
- Gợi ý: «Có trường khác kiểu giữa kho và gói»
- Chốt:

### `transfer.import.copied`
- Nay: «Đã tạo bản sao «{title}»»
- Nhãn: Ổn · tiêu đề khung kết quả và trạng thái thẻ việc nền, khi chép cả Truyện · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.copy_blocked.archived`
- Nay: «Mục này vào Lưu trữ cùng {parent} nên chỉ chép được cùng nhau.»
- Nhãn: Lệch từ · dòng nhỏ dưới nút «Tạo bản sao» bị mờ · nút ghi «Tạo bản sao» mà câu nói «chép»; «cùng nhau» không rõ là cùng với gì
- Gợi ý: «Mục này vào Lưu trữ cùng {parent} nên không tạo bản sao riêng được.»
- Chốt:

### `transfer.import.copy_blocked.other`
- Nay: «Mục này chưa chép riêng được.»
- Nhãn: Lệch từ · dòng nhỏ dưới nút «Tạo bản sao» bị mờ, khi không rõ lý do · «chép riêng» thay cho tên nút
- Gợi ý: «Mục này chưa tạo bản sao riêng được.»
- Chốt:

### `transfer.import.copy_blocked.pub_readiness`
- Nay: «Có đích xuất bản đã Sẵn sàng nên chưa chép được.»
- Nhãn: Lệch từ · dòng nhỏ dưới nút «Tạo bản sao» hoặc «Tạo bản sao cả Truyện» bị mờ · Tiến độ gọi là «nơi đăng» (progress.add_target) và «Sẵn sàng đăng» (progress.stage.ready); không nói nơi đăng đó nằm trong gói
- Gợi ý: «Trong gói có nơi đăng đã xác nhận sẵn sàng đăng nên chưa tạo bản sao được.»
- Chốt:

### `transfer.import.copy_blocked.volume`
- Nay: «Chương này vào Lưu trữ cùng {volume}. Muốn có bản sao thì chép cả Quyển.»
- Nhãn: Lệch từ · dòng nhỏ dưới nút «Tạo bản sao» bị mờ, khi mục là Chương · «chép cả Quyển» thay cho tên nút; {volume} là tên Quyển, không có chữ «Quyển» đứng trước, nên khi dịch đừng ghép thêm
- Gợi ý: «Chương này vào Lưu trữ cùng {volume}. Muốn có bản sao thì tạo bản sao cả Quyển.»
- Chốt:

### `transfer.import.copy_story`
- Nay: «Tạo bản sao cả Truyện»
- Nhãn: Ổn · nút ở bước xem trước, và nút chính của bước chép cả Truyện · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.copy_story_note`
- Nay: «Mọi mục của riêng Truyện đi theo bản sao. Hồ sơ Dùng chung vẫn cần bạn chọn.»
- Nhãn: Ổn · câu đầu của bước chép cả Truyện · rõ; «Dùng chung» là tên nhóm hồ sơ, giữ viết hoa
- Gợi ý: giữ
- Chốt:

### `transfer.import.copy_story_title`
- Nay: «Tạo bản sao cả Truyện · {count} mục cần bạn chọn»
- Nhãn: Khó dịch · tiêu đề của bước đó · giữ câu; {count} cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.import.count.collides`
- Nay: «xung đột định danh»
- Nhãn: Khó hiểu · chữ sau con số ở bước xem trước, như «1 xung đột định danh» · từ kỹ thuật, tác giả không đoán được; không nói cần làm gì
- Gợi ý: «trùng mã phiên bản, cần chọn»
- Chốt:

### `transfer.import.count.differs`
- Nay: «khác nhau, cần chọn»
- Nhãn: Ổn · chữ sau con số ở bước xem trước · rõ, nói luôn việc cần làm
- Gợi ý: giữ
- Chốt:

### `transfer.import.count.new`
- Nay: «mục mới»
- Nhãn: Ổn · chữ sau con số ở bước xem trước · rõ; tiếng Anh cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.import.count.same`
- Nay: «trùng hệt, dùng lại»
- Nhãn: Lệch từ · chữ sau con số ở bước xem trước · transfer.import.nothing_new_text gọi là «giống hệt»; «dùng lại» là cách nói của lõi, với tác giả thì mục trong kho đứng yên
- Gợi ý: «giống hệt, giữ nguyên»
- Chốt:

### `transfer.import.disk_full`
- Nay: «Ổ đĩa không còn đủ chỗ để nhập gói. Dọn bớt rồi thử lại.»
- Nhãn: Ổn · bước chọn gói và thẻ việc nền, khi ổ đầy · rõ việc cần làm; nút trên thẻ ghi «Chạy lại» nhưng ở bước chọn gói không có nút đó, nên để «thử lại»
- Gợi ý: giữ
- Chốt:

### `transfer.import.done`
- Nay: «Xong · {count} mục»
- Nhãn: Khó dịch · trạng thái thẻ việc nền khi nhập xong · giữ câu, khớp studio.export.job_done; {count} cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.import.job_title`
- Nay: «Nhập gói · {file}»
- Nhãn: Ổn · tên việc trên thẻ việc nền · khớp các thẻ khác
- Gợi ý: giữ
- Chốt:

### `transfer.import.kind_total`
- Nay: «{count} {kind}»
- Nhãn: Khó dịch · khung kết quả, ghép thành «14 Chương · 3 Ý tưởng» · giữ câu; {kind} lấy từ transfer.kind.*, tiếng Anh cần dạng số nhiều cho từng loại và thứ tự số, tên có thể khác. P-F98 sắp đổi sang chữ thường («12 hồ sơ»)
- Gợi ý: giữ
- Chốt:

### `transfer.import.kinds`
- Nay: «Theo loại»
- Nhãn: Ổn · nhãn của danh sách đếm theo loại mục · rõ nhờ danh sách bên cạnh
- Gợi ý: giữ
- Chốt:

### `transfer.import.kinds_text`
- Nay: «{total} trong gói, {new} mới»
- Nhãn: Ổn · sau tên loại, như «Chương: 25 trong gói, 2 mới» · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.lead`
- Nay: «Gói .lilikan của một Truyện hoặc cả Thư viện. Xem trước phạm vi và mục trùng trước khi ghi.»
- Nhãn: Khó hiểu · câu mở đầu bước chọn gói · «phạm vi», «trước khi ghi» là cách nói của máy; thiếu chủ ngữ. settings.transfer.import_description dùng nguyên câu này, nên đổi cùng lúc
- Gợi ý: «Chọn gói .lilikan của một Truyện hoặc cả Thư viện. Bạn xem trước gói có gì, mục nào trùng, rồi mới nhập.»
- Chốt:

### `transfer.import.missing`
- Nay: «Đích còn thiếu»
- Nhãn: Khó hiểu · nhãn ở bước xem trước · «đích» ở màn bên cạnh là thư mục đích, ở Tiến độ là nơi đăng; ở đây là mục được liên kết tới
- Gợi ý: «Mục còn thiếu»
- Chốt:

### `transfer.import.missing_links`
- Nay: «{count} liên kết tới hồ sơ Wiki không có trong gói và trong kho»
- Nhãn: Khó hiểu · chữ cạnh nhãn trên · lõi đếm cả loại mục khác, như cảnh, chứ không riêng hồ sơ Wiki, và đếm mục thiếu chứ không đếm liên kết; «không có trong gói và trong kho» hiểu được hai cách
- Gợi ý: «{count} mục được nhắc tới nhưng trong gói và trong kho đều không có»
- Chốt:

### `transfer.import.next`
- Nay: «Tiếp: chọn cách xử lý»
- Nhãn: Ổn · nút chính của bước xem trước · nói rõ bước sau
- Gợi ý: giữ
- Chốt:

### `transfer.import.not_written`
- Nay: «· chưa ghi gì vào kho.»
- Nhãn: Khó dịch · nối sau tên tệp: «Mua-gio-chuong.lilikan · chưa ghi gì vào kho.» · giữ câu; không đứng một mình, dấu · ở đầu là chỗ nối
- Gợi ý: giữ
- Chốt:

### `transfer.import.note`
- Nay: «“Nhận bản trong gói” tạo phiên bản mới, bản đang có vẫn còn trong lịch sử.»
- Nhãn: Khó hiểu · dưới bảng mục khác nhau · chỉ đúng với Chương và bản thảo: hồ sơ, ý tưởng nhận từ gói thay hẳn bản trong kho, không có trong lịch sử để lấy lại. P-F98 đang sửa; câu nay làm tác giả tưởng lấy lại được. Cũng nên gọi đúng tên nút «Nhận từ gói»
- Gợi ý: «Chương và bản thảo nhận từ gói thành phiên bản mới, bản đang có vẫn còn trong lịch sử. Hồ sơ và ý tưởng nhận từ gói sẽ thay hẳn bản trong kho. Muốn giữ cả hai thì chọn «Tạo bản sao».»
- Chốt:

### `transfer.import.note_same`
- Nay: «“Nhận bản trong gói” tạo phiên bản mới, bản đang có vẫn còn trong lịch sử. {count} mục trùng hệt được dùng lại, không hỏi.»
- Nhãn: Khó hiểu · như trên, khi có mục giống hệt · cùng lỗi với transfer.import.note; «trùng hệt được dùng lại» đổi theo transfer.import.count.same
- Gợi ý: «Chương và bản thảo nhận từ gói thành phiên bản mới, bản đang có vẫn còn trong lịch sử. Hồ sơ và ý tưởng nhận từ gói sẽ thay hẳn bản trong kho. Muốn giữ cả hai thì chọn «Tạo bản sao». {count} mục giống hệt được giữ nguyên, không hỏi.»
- Chốt:

### `transfer.import.nothing_new`
- Nay: «Không có gì mới»
- Nhãn: Ổn · tiêu đề khi gói không có gì khác kho · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.nothing_new_text`
- Nay: «Mọi mục trong gói đã có trong kho và giống hệt. Lilikan không ghi gì.»
- Nhãn: Ổn · câu dưới tiêu đề trên · rõ, nói luôn là kho không đổi
- Gợi ý: giữ
- Chốt:

### `transfer.import.nothing_written`
- Nay: «Không có mục nào được ghi vào kho.»
- Nhãn: Ổn · khung kết quả, khi tác giả giữ hết bản trong kho · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.other_library`
- Nay: «Gói này là bản của cả Thư viện ở một kho khác. Gói cả Thư viện chỉ nhập lại được vào đúng kho đã tạo ra nó, nên chọn gói khác.»
- Nhãn: Khó hiểu · dải báo ở bước xem trước, chỉ còn nút «Chọn tệp khác…» · «bản của cả Thư viện ở một kho khác» đọc phải lại; câu cuối nối bằng «nên» thành dài
- Gợi ý: «Gói này chứa cả Thư viện của một kho khác. Gói cả Thư viện chỉ nhập lại được vào đúng kho đã tạo ra nó. Hãy chọn gói khác.»
- Chốt:

### `transfer.import.partial`
- Nay: «Lilikan chưa hiểu phần {parts} nên giữ nguyên phần đó trong gói. Các phần còn lại được nhập.»
- Nhãn: Khó hiểu · dòng ở bước xem trước, khi gói có phần mà bản Lilikan này chưa hiểu · «giữ nguyên phần đó trong gói» không nói thẳng là phần đó không được nhập vào kho
- Gợi ý: «Bản Lilikan này chưa đọc được phần {parts} nên không nhập phần đó; nó vẫn còn nguyên trong gói. Các phần còn lại được nhập.»
- Chốt:

### `transfer.import.pick_file`
- Nay: «Chọn tệp gói…»
- Nhãn: Ổn · nút chính của bước chọn gói · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.pick_folder`
- Nay: «Chọn thư mục gói…»
- Nhãn: Ổn · nút cạnh «Chọn tệp gói…» · rõ; gói có thể là một thư mục
- Gợi ý: giữ
- Chốt:

### `transfer.import.point`
- Nay: «Mốc của gói»
- Nhãn: Khó hiểu · nhãn ở bước xem trước · «mốc» ở app là mốc của truyện hay mốc phiên bản; ở đây là lúc gói được tạo
- Gợi ý: «Gói được tạo»
- Chốt:

### `transfer.import.point_text`
- Nay: «{point} · tạo {date}»
- Nhãn: Khó hiểu · chữ cạnh nhãn trên, như «355 · tạo 05/12 18:02» · 355 là số lần ghi của kho, đứng một mình không ai đoán được. Gợi ý giữ số vì phải đủ tham số; xem câu hỏi 3
- Gợi ý: «{date} · lần ghi thứ {point} của kho»
- Chốt:

### `transfer.import.preview_title`
- Nay: «Nhập gói · xem trước»
- Nhãn: Ổn · tiêu đề bước xem trước · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.resolve_title`
- Nay: «Nhập gói · {count} mục cần bạn chọn»
- Nhãn: Khó dịch · tiêu đề bước chọn cách xử lý · giữ câu; {count} cần số ít, số nhiều
- Gợi ý: giữ
- Chốt:

### `transfer.import.result_title`
- Nay: «Đã nhập {count} mục»
- Nhãn: Khó dịch · tiêu đề khung kết quả · giữ câu; {count} cần số ít, số nhiều, và có thể là 0
- Gợi ý: giữ
- Chốt:

### `transfer.import.scope`
- Nay: «Phạm vi»
- Nhãn: Ổn · nhãn ở bước xem trước · rõ nhờ chữ bên cạnh («Cả Thư viện»); cùng từ với màn xuất
- Gợi ý: giữ
- Chốt:

### `transfer.import.scope_draft`
- Nay: «Một bản thảo độc lập»
- Nhãn: Ổn · chữ cạnh nhãn Phạm vi · khớp studio.paper.independent
- Gợi ý: giữ
- Chốt:

### `transfer.import.scope_library`
- Nay: «Cả Thư viện»
- Nhãn: Ổn · chữ cạnh nhãn Phạm vi · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.scope_story`
- Nay: «Truyện “{title}”»
- Nhãn: Lệch từ · chữ cạnh nhãn Phạm vi, và tên Truyện trong câu mục chưa xử lý · ngoặc “…”; transfer.import.copied ở cùng màn và các màn khác dùng «…»
- Gợi ý: «Truyện «{title}»»
- Chốt:

### `transfer.import.stopped`
- Nay: «{message} Mục đã nhập xong vẫn giữ.»
- Nhãn: Khó hiểu · thẻ việc nền khi việc nhập bị dừng, sau câu «Việc đang chạy đã dừng. Bạn có thể chạy lại.» · «vẫn giữ» không nói giữ ở đâu; tác giả cần biết kho đã có một phần của gói. Người dịch cần biết {message} là một hoặc hai câu trọn
- Gợi ý: «{message} Mục đã nhập xong vẫn còn trong kho.»
- Chốt:

### `transfer.import.submit`
- Nay: «Nhập»
- Nhãn: Ổn · nút chính, bắt đầu nhập · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.import.table`
- Nay: «Mục trùng ID nhưng khác nội dung»
- Nhãn: Khó hiểu · tên của bảng cho trình đọc màn hình · «trùng ID» là từ kỹ thuật
- Gợi ý: «Mục khác nhau giữa kho và gói»
- Chốt:

### `transfer.import.take_blocked.body_unlinked`
- Nay: «Gói bỏ một mục của hồ sơ này mà ở máy đã có bài viết, nên chưa nhận được.»
- Nhãn: Khó hiểu · dòng nhỏ dưới nút «Nhận từ gói» bị mờ · «Gói bỏ một mục» dễ hiểu là gói tự xóa; «chưa nhận được» đọc như chưa tới nơi; «ở máy» thay cho «trong kho»
- Gợi ý: «Bản trong gói thiếu một mục đã có bài viết ở bản trong kho, nên chưa thay bằng bản trong gói được.»
- Chốt:

### `transfer.import.take_blocked.in_use`
- Nay: «Phần gói bỏ đi đang được chỗ khác dùng, nên chưa nhận được.»
- Nhãn: Khó hiểu · dòng nhỏ dưới nút «Nhận từ gói» bị mờ; lõi trên main hiện không trả lý do này · «Phần gói bỏ đi» phải đọc lại mới hiểu
- Gợi ý: «Bản trong gói thiếu một phần đang được chỗ khác dùng, nên chưa thay bằng bản trong gói được.»
- Chốt:

### `transfer.import.take_blocked.merge_state`
- Nay: «Hồ sơ đã gộp khác nhau ở máy này và ở gói, nên chưa nhận được.»
- Nhãn: Khó hiểu · dòng nhỏ dưới nút «Nhận từ gói» bị mờ · «đã gộp khác nhau» thiếu chủ thể; «ở máy này» thay cho «trong kho»
- Gợi ý: «Trong kho và trong gói, hồ sơ này đã gộp theo cách khác nhau, nên chưa thay bằng bản trong gói được.»
- Chốt:

### `transfer.import.take_blocked.other`
- Nay: «Bản Lilikan này chưa nhận được thay đổi của mục này từ gói.»
- Nhãn: Khó hiểu · dòng nhỏ dưới nút «Nhận từ gói» bị mờ, khi không rõ lý do · «chưa nhận được thay đổi» đọc như thay đổi chưa tới
- Gợi ý: «Bản Lilikan này chưa thay được mục này bằng bản trong gói.»
- Chốt:

### `transfer.import.title`
- Nay: «Nhập gói»
- Nhãn: Ổn · tiêu đề bước chọn gói, và tên tính năng ở Thư viện chức năng · khớp settings.transfer.import_entry
- Gợi ý: giữ
- Chốt:

### `transfer.import.unresolved`
- Nay: «{count} mục đã đổi sau khi xem trước nên chưa xử lý: {names}. Xem trước lại để chọn cách xử lý.»
- Nhãn: Dài · khung kết quả, khi kho đổi trong lúc xem trước · lặp «xử lý» hai lần, và nút bên dưới ghi «Xem trước lại»
- Gợi ý: «{count} mục đã đổi sau khi xem trước nên chưa nhập: {names}. Bấm «Xem trước lại» để chọn lại cho các mục đó.»
- Chốt:

### `transfer.import.untitled`
- Nay: «{kind} chưa đặt tên»
- Nhãn: Khó dịch · tên thay cho mục chưa đặt tên, như «Ý tưởng chưa đặt tên» · giữ câu; {kind} lấy từ transfer.kind.*, tiếng Anh đổi thứ tự
- Gợi ý: giữ
- Chốt:

### `transfer.kind.asset`
- Nay: «Ảnh»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.asset
- Gợi ý: giữ
- Chốt:

### `transfer.kind.cal_calendar`
- Nay: «Lịch»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · lịch của thế giới truyện, không phải lịch đăng; người dịch cần biết
- Gợi ý: giữ
- Chốt:

### `transfer.kind.cal_event`
- Nay: «Sự kiện»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · sự kiện trên lịch của thế giới truyện
- Gợi ý: giữ
- Chốt:

### `transfer.kind.chapter`
- Nay: «Chương»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.chapter
- Gợi ý: giữ
- Chốt:

### `transfer.kind.collides`
- Nay: «Xung đột định danh»
- Nhãn: Khó hiểu · dòng nhỏ dưới tên mục trong bảng, thay cho tên loại · từ kỹ thuật, và tác giả mất luôn tên loại của mục; đổi theo transfer.import.count.collides
- Gợi ý: «Trùng mã phiên bản»
- Chốt:

### `transfer.kind.doc`
- Nay: «Bản thảo»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.doc; «nháp» hay «bản thảo» chờ chốt ở báo cáo Thư viện
- Gợi ý: giữ
- Chốt:

### `transfer.kind.idea`
- Nay: «Ý tưởng»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.idea
- Gợi ý: giữ
- Chốt:

### `transfer.kind.prop_proposition`
- Nay: «Mệnh đề»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp tên công cụ module.m06_prop; tên này đã hỏi ở báo cáo Khung app
- Gợi ý: giữ
- Chốt:

### `transfer.kind.pub_target`
- Nay: «Đích xuất bản»
- Nhãn: Lệch từ · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · Tiến độ gọi là «nơi đăng» (progress.add_target, progress.target_name, progress.no_target)
- Gợi ý: «Nơi đăng»
- Chốt:

### `transfer.kind.rel_rank_system`
- Nay: «Hệ cấp bậc»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp toolset.feature.wiki.stat
- Gợi ý: giữ
- Chốt:

### `transfer.kind.rel_relation`
- Nay: «Quan hệ»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · rõ
- Gợi ý: giữ
- Chốt:

### `transfer.kind.rel_skill_tree`
- Nay: «Cây kỹ năng»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp toolset.feature.wiki.stat
- Gợi ý: giữ
- Chốt:

### `transfer.kind.rel_type`
- Nay: «Loại quan hệ»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp relations.add.type
- Gợi ý: giữ
- Chốt:

### `transfer.kind.shared`
- Nay: «{kind} Dùng chung · đang dùng ở: {stories}»
- Nhãn: Khó dịch · dòng nhỏ dưới tên mục trong bảng, khi mục được nhiều Truyện dùng chung · giữ câu; {kind} đứng trước «Dùng chung», tiếng Anh đổi thứ tự; {stories} là danh sách tên cách nhau bằng dấu phẩy
- Gợi ý: giữ
- Chốt:

### `transfer.kind.story`
- Nay: «Truyện»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.story
- Gợi ý: giữ
- Chốt:

### `transfer.kind.tl_arc`
- Nay: «Arc»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp timeline.arc.title
- Gợi ý: giữ
- Chốt:

### `transfer.kind.tl_scene`
- Nay: «Cảnh»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.tl_scene
- Gợi ý: giữ
- Chốt:

### `transfer.kind.unknown`
- Nay: «Mục khác»
- Nhãn: Ổn · tên chung cho loại mà màn chưa có tên, và cho mục chưa xử lý không đọc được tên · đủ dùng cho cả hai chỗ
- Gợi ý: giữ
- Chốt:

### `transfer.kind.volume`
- Nay: «Quyển»
- Nhãn: Ổn · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · khớp archive.kind.volume
- Gợi ý: giữ
- Chốt:

### `transfer.kind.wiki_profile`
- Nay: «Wiki»
- Nhãn: Lệch từ · tên loại mục ở màn nhập gói (dòng đếm, bảng, kết quả) · là hồ sơ chứ không phải cả Wiki: nay hiện «12 Wiki», «Wiki chưa đặt tên», «Wiki Dùng chung». Gợi ý theo P-F98, ca 8; archive.kind.wiki_profile dùng «Hồ sơ Wiki»
- Gợi ý: «Hồ sơ»
- Chốt:

## Câu hỏi cho chủ dự án

1. `transfer.import.note`, `transfer.import.note_same`: phiếu P-F98 (sẵn sàng) cũng sửa đúng chỗ này, và hiện câu nào tùy bảng có loại mục nào. Gợi ý ở đây gộp cả hai ý vào một câu, đúng với hồ sơ và ý tưởng; cảnh, quan hệ, mệnh đề, lịch thì P-F98 còn phải đọc lõi để xếp. Chốt chữ ở đây rồi để P-F98 tách, hay để P-F98 lo cả chữ?
2. «Kho», «máy này» và «máy» đang chỉ cùng một thứ ở màn nhập gói. Gợi ý ở đây đổi hết sang «trong kho», vì gói có thể đến từ kho khác trên cùng máy. Đồng ý không? Nếu có, bốn câu «giữ như máy này» mà PR #1652 (P-G28) đang thêm cũng nên đổi theo.
3. `transfer.import.point_text`: số {point} là số lần ghi của kho, tác giả không dùng được vào việc gì. Bỏ hẳn số này, chỉ để ngày giờ tạo gói? Việc đó sửa mã và canvas B4, không chỉ sửa chữ.
4. «Xung đột định danh» ở `transfer.import.count.collides`, `transfer.kind.collides`: gợi ý «trùng mã phiên bản» vẫn còn chữ «mã». Chấp nhận, hay chọn cách nói khác trước khi dịch?
5. Nhiều câu lấy theo canvas B4: hàng nút «Áp cho tất cả», «Bỏ mục này», «Xung đột định danh», «Mốc của gói», «Đích còn thiếu», câu ghi chú về lịch sử. Chốt gợi ý thì canvas gốc cũng cần sửa theo.
6. Màn xuất, phạm vi Chương: khi mọi Chương của Truyện đang ở Lưu trữ, màn vẫn báo «Truyện này chưa có Chương.» Phạm vi Quyển và Truyện thì báo đúng bằng `transfer.export.empty.archived`. Có sửa cho giống không? Việc đó sửa mã.
