# Rà chữ · Sao lưu, kho, phục hồi · 02/01/2027 06:37

- **Main** 2815c7f40a972b2bb37db0c51d18c5525f3b72c3
- **Tóm tắt** 180 câu; 61 câu có gợi ý; lặp lại nhiều nhất: một bản sao lưu gọi bằng bốn tên («gói», «gói hoàn chỉnh», «thế hệ», «bản sao lưu»), rồi tới từ kỹ thuật lọt ra màn («độ phủ», «chỉ mục», «mốc» kèm số, «ổ đích») và «bản làm việc» chưa đổi theo câu đã chốt. Gấp nhất là câu nói cách giữ bản cũ và câu mở đầu trang, không còn khớp cách app đang tự sao lưu

### `backup.state.pending`
- Nay: «Chờ sao lưu»
- Nhãn: Ổn · không thấy chỗ dùng trong app/src · trùng chữ với settings.backup.state.pending; xem câu hỏi 7
- Gợi ý: giữ
- Chốt:

### `backup.state.running`
- Nay: «Đang sao lưu»
- Nhãn: Ổn · không thấy chỗ dùng trong app/src · trùng chữ với settings.backup.state.running; xem câu hỏi 7
- Gợi ý: giữ
- Chốt:

### `backup.state.failed`
- Nay: «Sao lưu lỗi»
- Nhãn: Ổn · không thấy chỗ dùng trong app/src · trùng chữ với settings.backup.state.failed; xem câu hỏi 7
- Gợi ý: giữ
- Chốt:

### `settings.backup.actions`
- Nay: «Thao tác»
- Nhãn: Ổn · tên cột nút trong bảng sao lưu, chỉ trình đọc màn hình đọc · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.ask_destination`
- Nay: «Hỏi khi sao lưu»
- Nhãn: Khó hiểu · giá trị của hàng «Nơi lưu gói» khi chưa có nơi lưu nào dùng được · không nói là chưa chọn, cũng không rõ ai hỏi ai
- Gợi ý: «Chưa chọn · Lilikan sẽ hỏi khi bạn sao lưu»
- Chốt:

### `settings.backup.card.failed`
- Nay: «Sao lưu lỗi»
- Nhãn: Ổn · dòng đậm của thẻ trạng thái sao lưu · khớp library.backup.failed đã chốt. PR #1667 đang thêm {scope} vào câu này
- Gợi ý: giữ
- Chốt:

### `settings.backup.card.pending`
- Nay: «Chờ sao lưu»
- Nhãn: Ổn · dòng đậm của thẻ trạng thái sao lưu · rõ. PR #1667 đang thêm {scope} vào câu này
- Gợi ý: giữ
- Chốt:

### `settings.backup.card.running`
- Nay: «Đang sao lưu»
- Nhãn: Ổn · dòng đậm của thẻ trạng thái sao lưu · rõ. PR #1667 đang thêm {scope} vào câu này
- Gợi ý: giữ
- Chốt:

### `settings.backup.card.up_to_date`
- Nay: «Mọi phạm vi đã có gói hoàn chỉnh»
- Nhãn: Khó hiểu · dòng đậm của thẻ trạng thái, khi Thư viện và mọi Truyện đều đã sao lưu · «phạm vi» và «gói hoàn chỉnh» là cách nói của máy
- Gợi ý: «Thư viện và mọi Truyện đều đã sao lưu»
- Chốt:

### `settings.backup.change_destination`
- Nay: «Đổi nơi lưu…»
- Nhãn: Ổn · nút ở hàng nơi lưu, ở thẻ báo lỗi, và ở thẻ xuất Markdown · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.choose_again`
- Nay: «Chọn lại nơi lưu…»
- Nhãn: Ổn · nút trong thông báo lỗi khi không còn tới được nơi lưu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.choose_local`
- Nay: «Chọn thư mục trên máy…»
- Nhãn: Ổn · nút trong thông báo lỗi khi chọn thư mục đang đồng bộ · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.choose_other_drive`
- Nay: «Chọn nơi khác ổ…»
- Nhãn: Khó hiểu · nút cạnh câu báo nơi lưu cùng ổ với dữ liệu · «nơi khác ổ» phải đọc lại mới hiểu
- Gợi ý: «Chọn nơi ở ổ khác…»
- Chốt:

### `settings.backup.choose_other`
- Nay: «Chọn thư mục khác…»
- Nhãn: Ổn · nút trong thông báo lỗi, màn mở kho và màn phục hồi · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.coverage`
- Nay: «Độ phủ sao lưu theo phạm vi»
- Nhãn: Khó hiểu · tên bảng sao lưu, chỉ trình đọc màn hình đọc · «độ phủ», «phạm vi» là từ kỹ thuật
- Gợi ý: «Tình trạng sao lưu của Thư viện và từng Truyện»
- Chốt:

### `settings.backup.date`
- Nay: «{clock}, {day}»
- Nhãn: Khó dịch · ngày giờ ghép vào hầu hết câu của mục này, dạng «17:40, 29/12/2026» · giữ câu; tiếng Anh có thể đảo thứ tự, và các câu chứa {date} phải đọc được với dạng đó
- Gợi ý: giữ
- Chốt:

### `settings.backup.destination`
- Nay: «Nơi lưu gói»
- Nhãn: Lệch từ · nhãn hàng trong Cài đặt › Dữ liệu › Sao lưu · ở đây lưu bản sao lưu; «gói» ở màn Nhập, xuất là tệp .lilikan. Xem câu hỏi 1
- Gợi ý: «Nơi lưu bản sao lưu»
- Chốt:

### `settings.backup.destination_description`
- Nay: «Nên chọn ổ khác với ổ đang chứa dữ liệu của Lilikan để chống hỏng ổ. Thư mục OneDrive, Dropbox không nhận làm nơi lưu.»
- Nhãn: Khó hiểu · dòng giải thích dưới nhãn nơi lưu · «chống hỏng ổ» dễ hiểu là giúp ổ khỏi hỏng; «không nhận làm nơi lưu» như câu của máy
- Gợi ý: «Nên chọn ổ khác với ổ đang chứa dữ liệu của Lilikan, để ổ này hỏng thì vẫn còn bản sao lưu. Không dùng được thư mục do OneDrive hay Dropbox đồng bộ.»
- Chốt:

### `settings.backup.detail.empty`
- Nay: «Chưa có gói hoàn chỉnh cho phạm vi này.»
- Nhãn: Khó hiểu · dòng nhỏ của thẻ trạng thái khi chưa có bản nào · «phạm vi này» không nói là cái gì. PR #1667 đang thay câu này bằng câu có tên phạm vi
- Gợi ý: «Chưa có bản sao lưu nào.»
- Chốt:

### `settings.backup.detail.failed`
- Nay: «Gói hoàn chỉnh gần nhất vẫn còn: {date}.»
- Nhãn: Lệch từ · dòng nhỏ của thẻ khi lượt sao lưu lỗi · «gói hoàn chỉnh» là bản sao lưu; vẫn phải nói bản cũ còn đó
- Gợi ý: «Bản sao lưu gần nhất vẫn còn: {date}.»
- Chốt:

### `settings.backup.detail.pending`
- Nay: «Có thay đổi sau gói gần nhất: {date}.»
- Nhãn: Lệch từ · dòng nhỏ của thẻ khi có chữ chưa sao lưu · gọi theo «Sao lưu gần nhất» đã chốt ở shell.vault_status.last_backup
- Gợi ý: «Có thay đổi sau lần sao lưu gần nhất: {date}.»
- Chốt:

### `settings.backup.detail.running`
- Nay: «Đang tạo gói mới. Độ phủ hiện tại vẫn là gói {date}.»
- Nhãn: Khó hiểu · dòng nhỏ của thẻ trong lúc sao lưu · «độ phủ hiện tại vẫn là gói» không ai ngoài người viết mã hiểu
- Gợi ý: «Đang tạo bản sao lưu mới. Bản gần nhất đang có: {date}.»
- Chốt:

### `settings.backup.detail.up_to_date`
- Nay: «Gói gần nhất: {date}.»
- Nhãn: Lệch từ · dòng nhỏ của thẻ khi đã sao lưu đủ · gọi theo «Sao lưu gần nhất» đã chốt ở shell.vault_status.last_backup
- Gợi ý: «Sao lưu gần nhất: {date}.»
- Chốt:

### `settings.backup.error_title`
- Nay: «Chưa làm được việc này»
- Nhãn: Ổn · tiêu đề hộp báo lỗi ở trang Dữ liệu và ở hộp nối lại kho · dùng chung cho nhiều việc, lý do nằm ngay dưới
- Gợi ý: giữ
- Chốt:

### `settings.backup.former_destination`
- Nay: «Các bản trước vẫn ở {path}.»
- Nhãn: Ổn · dòng hiện sau khi đổi nơi lưu, khi nơi cũ đã có bản sao lưu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.journal`
- Nay: «Đưa nhật ký vào bản sao lưu kho»
- Nhãn: Khó hiểu · nhãn công tắc trong Cài đặt › Dữ liệu · «nhật ký» dễ hiểu là nhật ký riêng của tác giả; đây là dữ liệu của Hành trình viết. Tên này cũng nằm trong danh mục mã, xem câu hỏi 4
- Gợi ý: «Đưa nhật ký viết vào bản sao lưu Toàn Thư viện»
- Chốt:

### `settings.backup.journal_description`
- Nay: «Nhật ký cá nhân đi thành tệp riêng, không có trong gói của từng Truyện.»
- Nhãn: Khó hiểu · dòng giải thích dưới công tắc trên · chưa nói nhật ký gồm những gì; «đi thành tệp riêng» là cách nói trong nhà
- Gợi ý: «Nhật ký viết gồm giờ viết, số tiếng, mục tiêu và ghi chú ở Hành trình viết. Nhật ký nằm ở tệp riêng, không có trong gói của từng Truyện.»
- Chốt:

### `settings.backup.latest`
- Nay: «Gói hoàn chỉnh gần nhất»
- Nhãn: Lệch từ · tên cột trong bảng sao lưu · cùng ý với «Sao lưu gần nhất» đã chốt ở shell.vault_status.last_backup; ngắn hơn
- Gợi ý: «Sao lưu gần nhất»
- Chốt:

### `settings.backup.library`
- Nay: «Toàn Thư viện»
- Nhãn: Ổn · tên hàng đầu của bảng sao lưu, tên trong thẻ việc và dòng báo lỗi ở thanh trạng thái · khớp shell.vault.found.nothing_hint đã chốt
- Gợi ý: giữ
- Chốt:

### `settings.backup.never`
- Nay: «Chưa có»
- Nhãn: Ổn · ô của cột ngày khi chưa có bản nào, và chỗ đường dẫn khi kho chưa có thư mục · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.now`
- Nay: «Sao lưu ngay»
- Nhãn: Ổn · nút ở thẻ trạng thái và ở từng hàng của bảng · rõ; Trợ giúp nhắc đúng tên nút này
- Gợi ý: giữ
- Chốt:

### `settings.backup.retention`
- Nay: «Giữ thế hệ»
- Nhãn: Khó hiểu · nhãn hàng trong Cài đặt › Dữ liệu › Sao lưu · «thế hệ» là từ kỹ thuật
- Gợi ý: «Số bản sao lưu được giữ»
- Chốt:

### `settings.backup.retention_count`
- Nay: «{count} gói mỗi Truyện»
- Nhãn: Lệch từ · giá trị của hàng trên, như «5 gói mỗi Truyện» · đổi cùng nhãn. Tiếng Anh cần số nhiều
- Gợi ý: «{count} bản mỗi Truyện»
- Chốt:

### `settings.backup.retention_description`
- Nay: «Mỗi Truyện giữ các gói cuối phiên gần nhất; gói cũ chỉ bị xóa sau khi gói mới đủ.»
- Nhãn: Khó hiểu · dòng giải thích dưới nhãn trên · «gói cuối phiên» khó hiểu, và app nay giữ bản cuối của từng ngày trước (P-G15); «gói mới đủ» hiểu được hai cách
- Gợi ý: «Mỗi Truyện giữ các bản gần nhất, ưu tiên bản cuối của từng ngày. Bản cũ chỉ bị xóa sau khi bản mới đã ghi xong.»
- Chốt:

### `settings.backup.retention_library`
- Nay: «Toàn Thư viện: {automatic} gói tự động, {manual} gói tạo tay»
- Nhãn: Lệch từ · dòng thứ hai của giá trị, như «Toàn Thư viện: 2 gói tự động, 5 gói tạo tay» · đổi «gói» cùng hàng; «tạo tay» cụt. Tiếng Anh cần số nhiều
- Gợi ý: «Toàn Thư viện: {automatic} bản tự động, {manual} bản do bạn tạo»
- Chốt:

### `settings.backup.retry`
- Nay: «Thử lại»
- Nhãn: Ổn · nút ở thẻ báo lỗi, hộp báo lỗi và thẻ xuất Markdown · khớp shell.vault.retry
- Gợi ý: giữ
- Chốt:

### `settings.backup.same_drive`
- Nay: «Nơi lưu cùng ổ với dữ liệu của Lilikan, chưa chống được hỏng ổ.»
- Nhãn: Lệch từ · câu báo dưới hàng nơi lưu · Thư viện báo cùng chuyện này bằng câu đã chốt library.backup.same_drive, nói rõ hậu quả hơn
- Gợi ý: «Bản sao lưu đang cùng ổ với bản đang viết: hỏng ổ là mất cả hai.»
- Chốt:

### `settings.backup.scope`
- Nay: «Phạm vi»
- Nhãn: Ổn · tên cột trong bảng sao lưu và nhãn ở hộp Phục hồi · khớp nhãn «Phạm vi» ở màn xuất và nhiều màn khác
- Gợi ý: giữ
- Chốt:

### `settings.backup.state`
- Nay: «Trạng thái»
- Nhãn: Ổn · tên cột trong bảng sao lưu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.state.failed`
- Nay: «Sao lưu lỗi»
- Nhãn: Ổn · cột Trạng thái và thanh trạng thái · khớp resume.status.backup_error đã chốt
- Gợi ý: giữ
- Chốt:

### `settings.backup.state.failed.disk_full`
- Nay: «Sao lưu lỗi · ổ đích đầy»
- Nhãn: Khó hiểu · thanh trạng thái khi sao lưu lỗi vì hết chỗ · «ổ đích» là từ kỹ thuật; câu cùng nhóm gọi là «nơi lưu»
- Gợi ý: «Sao lưu lỗi · nơi lưu hết chỗ»
- Chốt:

### `settings.backup.state.failed.permission`
- Nay: «Sao lưu lỗi · không có quyền ghi»
- Nhãn: Khó hiểu · thanh trạng thái khi sao lưu lỗi vì không được ghi · không nói không ghi được vào đâu; câu cùng nhóm có «nơi lưu»
- Gợi ý: «Sao lưu lỗi · không có quyền ghi vào nơi lưu»
- Chốt:

### `settings.backup.state.failed.target_lost`
- Nay: «Sao lưu lỗi · không thấy nơi lưu»
- Nhãn: Ổn · thanh trạng thái khi không còn tới được nơi lưu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.state.pending`
- Nay: «Chờ sao lưu»
- Nhãn: Ổn · cột Trạng thái và thanh trạng thái · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.state.running`
- Nay: «Đang sao lưu»
- Nhãn: Ổn · cột Trạng thái và thanh trạng thái · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.state.up_to_date`
- Nay: «Đã sao lưu»
- Nhãn: Ổn · cột Trạng thái và thanh trạng thái · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.tab`
- Nay: «Kho và sao lưu»
- Nhãn: Ổn · tên tab của nhóm Dữ liệu, tên trong Bảng lệnh và Thư viện chức năng · khớp đường dẫn ở resume.status.tip.last_backup đã chốt
- Gợi ý: giữ
- Chốt:

### `settings.backup.title`
- Nay: «Sao lưu»
- Nhãn: Ổn · tiêu đề khối trong tab Kho và sao lưu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.use_vault_folder`
- Nay: «Dùng thư mục kho»
- Nhãn: Ổn · nút ở hàng nơi lưu, để quay về sao lưu vào thư mục kho · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.vault_folder.missing`
- Nay: «Không thấy thư mục kho ở {path}. Bản sao lưu vẫn ghi vào nơi bạn chọn.»
- Nhãn: Ổn · câu dưới hàng nơi lưu, khi thư mục kho mất mà đang lưu ở nơi khác · rõ, nói đủ là sao lưu vẫn chạy
- Gợi ý: giữ
- Chốt:

### `settings.backup.vault_folder.no_folder`
- Nay: «Kho chưa có thư mục nên không dùng làm nơi sao lưu được.»
- Nhãn: Ổn · câu dưới hàng nơi lưu, nói vì sao không có nút «Dùng thư mục kho» · rõ
- Gợi ý: giữ
- Chốt:

### `settings.backup.vault_folder.not_local`
- Nay: «Kho không nằm ở ổ trên máy này nên không dùng làm nơi sao lưu được.»
- Nhãn: Khó hiểu · câu dưới hàng nơi lưu, khi thư mục kho không ở ổ trong máy · «ở ổ trên máy này» đọc vấp
- Gợi ý: «Thư mục kho không nằm trên ổ đĩa của máy này nên không dùng làm nơi sao lưu được.»
- Chốt:

### `settings.backup.vault_folder.synced`
- Nay: «Kho đang ở trong thư mục đồng bộ nên không dùng làm nơi sao lưu được.»
- Nhãn: Lệch từ · câu dưới hàng nơi lưu, khi thư mục kho đang đồng bộ · «thư mục đồng bộ» không nói của ai; gọi theo library.backup.synced đã chốt
- Gợi ý: «Thư mục kho đang được OneDrive hoặc Dropbox đồng bộ nên không dùng làm nơi sao lưu được.»
- Chốt:

### `settings.common.back`
- Nay: «Quay lại»
- Nhãn: Ổn · nút ở hộp Phục hồi và màn nhập gói · rõ
- Gợi ý: giữ
- Chốt:

### `settings.common.cancel`
- Nay: «Hủy»
- Nhãn: Ổn · nút ở nhiều hộp và thẻ việc · khớp studio_tabs.no_room.cancel đã chốt
- Gợi ý: giữ
- Chốt:

### `settings.common.close`
- Nay: «Đóng»
- Nhãn: Ổn · nút ở nhiều hộp và thẻ việc · rõ
- Gợi ý: giữ
- Chốt:

### `settings.common.done`
- Nay: «Xong»
- Nhãn: Ổn · nút đóng hộp kết quả nối lại hoặc dựng lại kho · rõ
- Gợi ý: giữ
- Chốt:

### `settings.common.next`
- Nay: «Tiếp»
- Nhãn: Ổn · nút sang bước xem lại ở hộp Phục hồi · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.backup`
- Nay: «Sao lưu · {scope}»
- Nhãn: Ổn · tiêu đề thẻ việc, như «Sao lưu · Toàn Thư viện» · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.cancelled`
- Nay: «Đã dừng»
- Nhãn: Ổn · trạng thái trên thẻ việc sao lưu, nhập, xuất · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.check_again`
- Nay: «Kiểm tra lại»
- Nhãn: Ổn · nút trên thẻ việc khi app chưa hỏi được tiến độ · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.done`
- Nay: «Xong»
- Nhãn: Ổn · trạng thái trên thẻ việc · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.failed`
- Nay: «Lỗi»
- Nhãn: Ổn · trạng thái trên thẻ việc, lý do nằm ngay dưới · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.keep_writing`
- Nay: «Bạn vẫn viết được trong lúc chạy.»
- Nhãn: Ổn · dòng nhắc trên thẻ sao lưu, nhập, xuất khi đang chạy · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.keeps_vault`
- Nay: «Kho đang mở không thay đổi.»
- Nhãn: Ổn · dòng nhắc trên thẻ phục hồi khi đang chạy · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.label`
- Nay: «Việc nền»
- Nhãn: Ổn · tên thẻ việc, chỉ trình đọc màn hình đọc · người dịch cần biết đây là việc chạy trong lúc tác giả vẫn viết được
- Gợi ý: giữ
- Chốt:

### `settings.job.minimize`
- Nay: «Thu gọn thẻ việc nền»
- Nhãn: Dài · chú giải nút «−» trên thẻ việc · «việc nền» là từ kỹ thuật, và nút nằm ngay trên thẻ nên không cần gọi tên
- Gợi ý: «Thu gọn thẻ này»
- Chốt:

### `settings.job.queued`
- Nay: «Đang chờ tới lượt»
- Nhãn: Ổn · trạng thái trên thẻ việc khi chờ việc khác · rõ
- Gợi ý: giữ
- Chốt:

### `settings.job.restart`
- Nay: «Chạy lại»
- Nhãn: Ổn · nút chạy lại việc đã dừng, ở Cài đặt và màn nhập gói · khớp câu «Bạn có thể chạy lại» ở loi.op.cancelled
- Gợi ý: giữ
- Chốt:

### `settings.job.running`
- Nay: «Đang chạy · đã xử lý {count} mục»
- Nhãn: Khó dịch · trạng thái trên thẻ sao lưu, nhập, xuất · giữ câu; tiếng Anh cần số nhiều, «mục» là Chương, hồ sơ, ý tưởng… nói chung
- Gợi ý: giữ
- Chốt:

### `settings.job.verifying`
- Nay: «Đang kiểm gói»
- Nhãn: Khó hiểu · trạng thái thẻ phục hồi khi đang chạy, và lúc mở gói ở màn nhập · «kiểm gói» cụt, dễ hiểu là đếm gói
- Gợi ý: «Đang kiểm tra gói»
- Chốt:

### `settings.page.changed`
- Nay: «Cài đặt · {count} mục khác mặc định»
- Nhãn: Khó dịch · thanh trạng thái của trang Dữ liệu, khi đã đổi nơi lưu hoặc tắt nhật ký · giữ câu; tiếng Anh cần số nhiều, «mục» là thiết lập
- Gợi ý: giữ
- Chốt:

### `settings.page.data`
- Nay: «Dữ liệu»
- Nhãn: Ổn · tên nhóm và tiêu đề trang Dữ liệu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.page.group_description`
- Nay: «Kho và sao lưu»
- Nhãn: Ổn · dòng phụ dưới tên nhóm Dữ liệu ở cột trái · rõ. PR #1667 đang đổi thành «Kho, sao lưu, xuất»
- Gợi ý: giữ
- Chốt:

### `settings.page.groups`
- Nay: «Nhóm cài đặt»
- Nhãn: Ổn · tên cột trái của Cài đặt, chỉ trình đọc màn hình đọc · rõ
- Gợi ý: giữ
- Chốt:

### `settings.page.lead`
- Nay: «Lilikan lưu trên máy và tự sao lưu theo Truyện khi bạn rời trang viết. Thay đổi áp ngay, không có nút Lưu.»
- Nhãn: Khó hiểu · câu mở đầu trang Dữ liệu · thiếu việc app cũng tự sao lưu khi ngừng gõ 10 phút (P-E97) và cả Toàn Thư viện (P-A92); «áp ngay» cụt
- Gợi ý: «Lilikan lưu trên máy và tự sao lưu khi bạn rời trang viết hoặc ngừng gõ một lúc. Thay đổi ở trang này có hiệu lực ngay, không cần bấm Lưu.»
- Chốt:

### `settings.page.lead_no_backup`
- Nay: «Lilikan lưu trên máy. Chưa có nơi sao lưu nên chưa tự sao lưu.»
- Nhãn: Ổn · câu mở đầu trang Dữ liệu khi chưa có nơi lưu nào dùng được · nói thẳng là chưa tự sao lưu, không nên làm nhẹ
- Gợi ý: giữ
- Chốt:

### `settings.page.return_library`
- Nay: «Trở lại Thư viện»
- Nhãn: Ổn · nút rời Cài đặt · rõ
- Gợi ý: giữ
- Chốt:

### `settings.page.return_previous`
- Nay: «Trở lại trang trước»
- Nhãn: Ổn · nút rời Cài đặt khi vào từ trang Truyện, Quyển, Tìm kiếm hoặc một công cụ · rõ
- Gợi ý: giữ
- Chốt:

### `settings.page.return_writing`
- Nay: «Trở lại chỗ đang viết»
- Nhãn: Ổn · nút rời Cài đặt khi vào từ Soạn thảo · rõ
- Gợi ý: giữ
- Chốt:

### `settings.page.saved`
- Nay: «Mọi thay đổi đã lưu»
- Nhãn: Ổn · thanh trạng thái của trang Dữ liệu · khớp resume.status.save.saved
- Gợi ý: giữ
- Chốt:

### `settings.page.saving`
- Nay: «Đang lưu thay đổi…»
- Nhãn: Ổn · thanh trạng thái của trang Dữ liệu trong lúc lưu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.page.status`
- Nay: «Thanh trạng thái»
- Nhãn: Ổn · tên thanh trạng thái, chỉ trình đọc màn hình đọc · khớp resume.status.label
- Gợi ý: giữ
- Chốt:

### `settings.page.tabs`
- Nay: «Mục của nhóm Dữ liệu»
- Nhãn: Ổn · tên hàng tab của trang Dữ liệu, chỉ trình đọc màn hình đọc · rõ. PR #1667 đang bỏ câu này
- Gợi ý: giữ
- Chốt:

### `settings.recovery.choose`
- Nay: «Chọn…»
- Nhãn: Ổn · nút cạnh nhãn «Nơi tạo» ở hộp dựng lại · rõ
- Gợi ý: giữ
- Chốt:

### `settings.recovery.destination`
- Nay: «Nơi tạo»
- Nhãn: Ổn · nhãn ở hộp dựng lại, cạnh đường dẫn thư mục · rõ
- Gợi ý: giữ
- Chốt:

### `settings.recovery.mismatch`
- Nay: «Thư mục này thuộc một kho khác»
- Nhãn: Ổn · tiêu đề hộp báo khi chọn nhầm thư mục của kho khác · rõ
- Gợi ý: giữ
- Chốt:

### `settings.recovery.mismatch_description`
- Nay: «Thư mục này thuộc một kho khác nên Lilikan không nối lại. Chưa có gì được ghi.»
- Nhãn: Dài · nội dung hộp trên · nửa đầu chép lại nguyên tiêu đề
- Gợi ý: «Lilikan không nối lại và chưa ghi gì vào thư mục đó.»
- Chốt:

### `settings.recovery.no_destination`
- Nay: «Chưa chọn thư mục»
- Nhãn: Ổn · chỗ đường dẫn ở hộp dựng lại khi chưa chọn · rõ
- Gợi ý: giữ
- Chốt:

### `settings.recovery.rebuild`
- Nay: «Dựng lại bộ tệp từ bản làm việc…»
- Nhãn: Lệch từ · nút khi không thấy thư mục kho, ở Cài đặt, Soạn thảo và màn mở kho · «bản làm việc» đã chốt đổi thành «bản đang viết»; resume.status.tip.backup_paused gọi là «dựng lại thư mục kho»
- Gợi ý: «Dựng lại thư mục kho từ bản đang viết…»
- Chốt:

### `settings.recovery.rebuild_confirm`
- Nay: «Dựng lại»
- Nhãn: Ổn · nút chính ở hộp dựng lại · rõ
- Gợi ý: giữ
- Chốt:

### `settings.recovery.rebuild_description`
- Nay: «Lilikan tạo lại bộ tệp kho từ bản làm việc. Thư mục cũ, nếu còn ở đâu đó, không bị đụng tới.»
- Nhãn: Lệch từ · nội dung hộp dựng lại · «bản làm việc» đã chốt đổi thành «bản đang viết» ở shell.vault.missing_hint; «đụng tới» là văn nói
- Gợi ý: «Lilikan tạo lại bộ tệp của kho từ bản đang viết trên máy này. Thư mục cũ, nếu còn ở đâu đó, vẫn được giữ nguyên.»
- Chốt:

### `settings.recovery.rebuild_title`
- Nay: «Dựng lại bộ tệp»
- Nhãn: Lệch từ · tiêu đề hộp dựng lại · đổi cùng nút settings.recovery.rebuild
- Gợi ý: «Dựng lại thư mục kho»
- Chốt:

### `settings.recovery.rebuilt`
- Nay: «Đã dựng lại bộ tệp kho»
- Nhãn: Lệch từ · tiêu đề hộp kết quả sau khi dựng lại · đi cặp với «Đã nối lại thư mục kho»
- Gợi ý: «Đã dựng lại thư mục kho»
- Chốt:

### `settings.recovery.relink`
- Nay: «Chỉ chỗ mới…»
- Nhãn: Khó hiểu · nút mở hộp chọn thư mục khi kho đã bị dời hoặc đổi tên · «Chỉ» dễ đọc thành «chỉ có»; nơi khác gọi việc này là «nối lại» (settings.recovery.relinked, resume.status.tip.backup_paused)
- Gợi ý: «Nối lại thư mục kho…»
- Chốt:

### `settings.recovery.relinked`
- Nay: «Đã nối lại thư mục kho»
- Nhãn: Ổn · tiêu đề hộp kết quả sau khi nối lại · rõ
- Gợi ý: giữ
- Chốt:

### `settings.recovery.success`
- Nay: «Kho đang trỏ tới {path}. Chỉ mục đang được lập lại; bạn vẫn viết được.»
- Nhãn: Khó hiểu · nội dung hộp kết quả nối lại hoặc dựng lại · «trỏ tới», «chỉ mục», «lập lại» là từ kỹ thuật
- Gợi ý: «Thư mục kho giờ ở {path}. Lilikan đang cập nhật tìm kiếm; bạn vẫn viết được.»
- Chốt:

### `settings.restore.backup_library`
- Nay: «Sao lưu toàn Thư viện»
- Nhãn: Ổn · nút ở hộp Phục hồi khi chưa có bản sao lưu nào · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.choose_description`
- Nay: «Chọn một thế hệ gói.»
- Nhãn: Khó hiểu · câu đầu hộp Phục hồi, trên danh sách các bản · «thế hệ gói» là từ kỹ thuật, và chưa nói chọn để làm gì
- Gợi ý: «Chọn bản sao lưu muốn phục hồi.»
- Chốt:

### `settings.restore.choose_generation`
- Nay: «Chọn bản khác…»
- Nhãn: Ổn · nút trên thẻ phục hồi khi bản vừa chọn không đọc được · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.choose_other`
- Nay: «Chọn tệp khác…»
- Nhãn: Ổn · nút ở màn nhập gói khi tệp không dùng được · rõ ở đó; ở trang Dữ liệu thì nút này lại mở hộp chọn thư mục, xem câu hỏi 6
- Gợi ý: giữ
- Chốt:

### `settings.restore.complete`
- Nay: «Đã phục hồi»
- Nhãn: Ổn · tiêu đề hộp kết quả phục hồi · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.complete_description`
- Nay: «Kho mới nằm ở Cài đặt › Dữ liệu › Kho. Kho đang mở không thay đổi.»
- Nhãn: Khó hiểu · câu đầu hộp kết quả phục hồi · «nằm ở Cài đặt» dễ hiểu là tệp nằm ở đó; đường dẫn thật của kho ghi ngay dưới
- Gợi ý: «Kho mới có trong danh sách ở Cài đặt › Dữ liệu › Kho. Kho đang mở không thay đổi.»
- Chốt:

### `settings.restore.complete_no_vault`
- Nay: «Kho mới đã sẵn sàng để mở.»
- Nhãn: Ổn · câu đầu hộp kết quả phục hồi khi chưa mở kho nào · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.confirm`
- Nay: «Phục hồi»
- Nhãn: Ổn · nút chính ở bước xem lại, và nhãn hàng ở trang Dữ liệu · rõ. Người dịch cần câu dùng được cho cả nút lẫn nhãn
- Gợi ý: giữ
- Chốt:

### `settings.restore.description`
- Nay: «Dựng một kho mới từ gói Toàn Thư viện. Kho đang mở giữ nguyên.»
- Nhãn: Lệch từ · dòng giải thích dưới nhãn Phục hồi ở trang Dữ liệu · gọi «bản sao lưu» như shell.vault.restore
- Gợi ý: «Tạo một kho mới từ bản sao lưu Toàn Thư viện. Kho đang mở giữ nguyên.»
- Chốt:

### `settings.restore.destination.choose`
- Nay: «Chọn nơi khác…»
- Nhãn: Ổn · nút ở hộp kết quả, cạnh câu về nơi sao lưu trước đây · khớp shell.vault.copy.choose_backup
- Gợi ý: giữ
- Chốt:

### `settings.restore.destination.chosen`
- Nay: «Kho này sao lưu vào {path}.»
- Nhãn: Ổn · câu hiện sau khi chọn nơi sao lưu ở hộp kết quả · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.destination.keep`
- Nay: «Dùng tiếp»
- Nhãn: Lệch từ · nút ở hộp kết quả, cạnh câu về nơi sao lưu trước đây · không nói dùng tiếp cái gì; cùng nút ở dải kho bản sao đã chốt «Dùng tiếp nơi này» (shell.vault.copy.take_backup)
- Gợi ý: «Dùng tiếp nơi này»
- Chốt:

### `settings.restore.destination.previous`
- Nay: «Trước đây bạn sao lưu vào {path}»
- Nhãn: Khó hiểu · câu ở hộp kết quả, kèm hai nút chọn nơi sao lưu · có hai nút trả lời mà không hỏi gì; cùng cách với shell.vault.copy.old_backup đã chốt
- Gợi ý: «Trước đây bạn sao lưu vào {path}. Kho này sẽ sao lưu vào đâu?»
- Chốt:

### `settings.restore.empty`
- Nay: «Chưa có gói Toàn Thư viện»
- Nhãn: Lệch từ · tiêu đề hộp Phục hồi khi chưa có bản nào · gọi «bản sao lưu» như các câu của màn mở kho đã chốt
- Gợi ý: «Chưa có bản sao lưu Toàn Thư viện»
- Chốt:

### `settings.restore.empty_description`
- Nay: «Phục hồi cần một gói Toàn Thư viện. Gói cuối phiên của từng Truyện không đủ.»
- Nhãn: Khó hiểu · nội dung hộp trên · «gói cuối phiên» khó hiểu, «không đủ» chưa nói không đủ để làm gì; theo shell.vault.found.stories_only_hint đã chốt
- Gợi ý: «Muốn phục hồi cần có bản sao lưu Toàn Thư viện. Gói của từng Truyện không đủ để phục hồi cả kho.»
- Chốt:

### `settings.restore.entry`
- Nay: «Phục hồi toàn Thư viện…»
- Nhãn: Ổn · nút ở hàng Phục hồi của trang Dữ liệu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.folder_name`
- Nay: «Tên thư mục kho mới»
- Nhãn: Ổn · nhãn ô nhập ở bước xem lại · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.folder_name_default`
- Nay: «Kho phục hồi {stamp}»
- Nhãn: Khó dịch · tên gợi ý cho thư mục kho mới, như «Kho phục hồi 2026-12-29 17-40» · giữ câu; đây là tên thư mục thật trên máy nên bản dịch không được có ký tự Windows cấm
- Gợi ý: giữ
- Chốt:

### `settings.restore.folder_name_error`
- Nay: «Tên này không dùng được cho thư mục. Bỏ các ký tự \ / : * ? " < > | và dấu chấm ở cuối.»
- Nhãn: Khó hiểu · lỗi dưới ô tên thư mục · ô để trống cũng hiện câu này mà câu chỉ bảo bỏ ký tự
- Gợi ý: «Tên này không dùng được cho thư mục. Nhập tên không có các ký tự \ / : * ? " < > | và không có dấu chấm ở cuối.»
- Chốt:

### `settings.restore.generation`
- Nay: «Thế hệ»
- Nhãn: Khó hiểu · nhãn danh sách các bản và nhãn ở bước xem lại, cạnh ngày giờ · «thế hệ» là từ kỹ thuật
- Gợi ý: «Bản sao lưu»
- Chốt:

### `settings.restore.index`
- Nay: «Chỉ mục tìm kiếm»
- Nhãn: Khó hiểu · nhãn ở hộp kết quả phục hồi · «chỉ mục» là từ kỹ thuật, báo cáo Tìm kiếm cũng đã gợi ý bỏ
- Gợi ý: «Tìm kiếm»
- Chốt:

### `settings.restore.index_running`
- Nay: «Đang cập nhật…»
- Nhãn: Ổn · chữ cạnh nhãn trên · đọc được với cả nhãn cũ lẫn nhãn mới
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal`
- Nay: «Nhật ký cá nhân»
- Nhãn: Khó hiểu · nhãn ở bước xem lại và hộp kết quả · «nhật ký cá nhân» dễ hiểu là nhật ký riêng của tác giả; journey.failure gọi là «nhật ký viết»
- Gợi ý: «Nhật ký viết»
- Chốt:

### `settings.restore.journal_damaged`
- Nay: «Nhật ký hỏng»
- Nhãn: Ổn · dòng phụ của một bản trong danh sách và chữ cạnh nhãn nhật ký · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_missing`
- Nay: «Không có nhật ký»
- Nhãn: Ổn · như trên, khi bản sao lưu đã mất tệp nhật ký · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_not_included`
- Nay: «Không kèm nhật ký»
- Nhãn: Ổn · như trên, khi tác giả tắt việc đưa nhật ký vào · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_result_damaged`
- Nay: «Nhật ký chưa phục hồi được, còn trong bản sao lưu. Tệp nhật ký ở đó bị hỏng.»
- Nhãn: Khó hiểu · chữ cạnh nhãn nhật ký ở hộp kết quả · «còn trong bản sao lưu» đứng trước nên tưởng lấy lại được, câu sau mới nói tệp hỏng
- Gợi ý: «Nhật ký chưa phục hồi được vì tệp nhật ký trong bản sao lưu bị hỏng. Tệp đó vẫn còn trong bản sao lưu.»
- Chốt:

### `settings.restore.journal_result_format_newer`
- Nay: «Nhật ký chưa phục hồi được, còn trong bản sao lưu. Cần cập nhật Lilikan để đọc nhật ký này.»
- Nhãn: Ổn · như trên, khi nhật ký do bản Lilikan mới hơn tạo · nói đủ việc cần làm
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_result_missing`
- Nay: «Nhật ký chưa phục hồi được. Bản sao lưu không còn tệp nhật ký.»
- Nhãn: Khó hiểu · như trên, khi bản sao lưu đã mất tệp nhật ký · «chưa» làm tưởng còn lấy lại được từ bản này
- Gợi ý: «Không phục hồi được nhật ký vì bản sao lưu này không còn tệp nhật ký.»
- Chốt:

### `settings.restore.journal_result_not_included`
- Nay: «Bản sao lưu không kèm nhật ký»
- Nhãn: Ổn · như trên, khi bản sao lưu không kèm nhật ký · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_result_restored`
- Nay: «Đã phục hồi»
- Nhãn: Ổn · như trên, khi nhật ký đã về đủ · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_result_unreadable`
- Nay: «Nhật ký chưa phục hồi được, còn trong bản sao lưu. Chưa đọc được tệp nhật ký ở nơi lưu.»
- Nhãn: Ổn · như trên, khi ổ bị rút hoặc tệp đang bị giữ · cố ý không nói tệp hỏng (P-G65), nên giữ
- Gợi ý: giữ
- Chốt:

### `settings.restore.journal_through`
- Nay: «Nhật ký tới {day} {clock}»
- Nhãn: Khó dịch · dòng phụ của một bản trong danh sách, như «Nhật ký tới 29/12 17:40» · giữ câu; nghĩa là nhật ký ghi đến giờ đó, {day} có lúc kèm năm
- Gợi ý: giữ
- Chốt:

### `settings.restore.new_folder`
- Nay: «Thư mục kho mới»
- Nhãn: Ổn · nhãn cạnh đường dẫn ở hộp kết quả · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.open`
- Nay: «Mở kho mới»
- Nhãn: Ổn · nút chính ở hộp kết quả · Trợ giúp nhắc đúng tên nút này
- Gợi ý: giữ
- Chốt:

### `settings.restore.option`
- Nay: «{title} · {description}»
- Nhãn: Ổn · một dòng trong danh sách thả xuống khi có từ 4 bản · chỉ ghép ngày giờ và dòng phụ
- Gợi ý: giữ
- Chốt:

### `settings.restore.place`
- Nay: «Đặt kho mới trong»
- Nhãn: Ổn · nhãn ở bước xem lại, cạnh đường dẫn · đọc liền với đường dẫn thì rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.place_choose`
- Nay: «Chọn nơi đặt…»
- Nhãn: Ổn · nút cạnh nhãn trên · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.place_unset`
- Nay: «Chưa chọn»
- Nhãn: Ổn · chỗ đường dẫn khi chưa chọn · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.point`
- Nay: «Mốc {point}»
- Nhãn: Khó hiểu · chỉ thấy dùng ở trang mẫu của bản dev · «mốc» ở app là mốc của truyện; đây là số lần ghi của kho. Gợi ý giữ số vì phải đủ tham số, xem câu hỏi 2
- Gợi ý: «Lần ghi thứ {point}»
- Chốt:

### `settings.restore.point_unreadable`
- Nay: «{description} · không đọc được»
- Nhãn: Ổn · dòng phụ của bản đã thử mà không đọc được · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.point_with_journal`
- Nay: «Mốc {point} · {journal}»
- Nhãn: Khó hiểu · dòng phụ của từng bản, như «Mốc 412 · Nhật ký tới 29/12 17:40» · như settings.restore.point, xem câu hỏi 2
- Gợi ý: «Lần ghi thứ {point} · {journal}»
- Chốt:

### `settings.restore.replace.chapter`
- Nay: «Chương đang đọc lỗi: «{title}». Các Chương khác có thể vẫn đọc được ở bản cũ đã cất.»
- Nhãn: Khó hiểu · câu ở bước xem lại khi phục hồi kho hỏng, mở từ một Chương đọc lỗi · «Chương đang đọc lỗi» phải đọc lại mới hiểu
- Gợi ý: «Lilikan không đọc được Chương «{title}». Các Chương khác có thể vẫn đọc được ở bản cũ đã cất.»
- Chốt:

### `settings.restore.replace.complete`
- Nay: «Kho đã phục hồi ở đúng chỗ cũ. Chữ viết sau bản sao lưu nằm ở bản cũ.»
- Nhãn: Khó hiểu · câu đầu hộp kết quả khi phục hồi đè kho hỏng · «sau bản sao lưu» thiếu chữ chỉ thời gian
- Gợi ý: «Kho đã phục hồi ở đúng chỗ cũ. Chữ viết sau lần sao lưu đó nằm ở bản cũ.»
- Chốt:

### `settings.restore.replace.complete_no_copy`
- Nay: «Kho đã phục hồi ở đúng chỗ cũ.»
- Nhãn: Ổn · như trên, khi bản đang viết đã mất nên không có bản cũ để cất · rõ; phần mất chữ đã nói ở settings.restore.replace.loss_no_copy
- Gợi ý: giữ
- Chốt:

### `settings.restore.replace.loss_no_copy`
- Nay: «Bản sao lưu này chụp lúc {date}. Bản làm việc trên máy đã mất, nên chữ viết sau giờ đó không lấy lại được.»
- Nhãn: Lệch từ · câu cảnh báo ở bước xem lại khi bản trên máy đã mất · «bản làm việc» đã chốt đổi thành «bản đang viết»; «chụp lúc» đổi theo shell.vault.found.library_date. Giữ nguyên mức cảnh báo
- Gợi ý: «Bản này sao lưu lúc {date}. Bản đang viết trên máy đã mất, nên chữ viết sau giờ đó không lấy lại được.»
- Chốt:

### `settings.restore.replace.loss`
- Nay: «Bản sao lưu này chụp lúc {date}. Chữ viết sau giờ đó không có trong kho phục hồi; nó nằm ở bản cũ, được cất nguyên trên máy.»
- Nhãn: Khó hiểu · câu cảnh báo ở bước xem lại khi phục hồi đè kho hỏng · «chụp lúc» và «nó» phải đọc lại; giữ nguyên mức cảnh báo. Xem câu hỏi 5
- Gợi ý: «Bản này sao lưu lúc {date}. Chữ viết sau giờ đó không có trong kho phục hồi mà chỉ nằm ở bản cũ. Lilikan cất nguyên bản cũ trên máy.»
- Chốt:

### `settings.restore.replace.old_copy`
- Nay: «Bản cũ đã được cất nguyên trên máy.»
- Nhãn: Ổn · câu ở hộp kết quả, cạnh nút «Mở thư mục» · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.replace.result`
- Nay: «Kho mở lại ở đúng chỗ cũ, giữ thiết lập của máy.»
- Nhãn: Khó hiểu · chữ cạnh nhãn Kết quả ở bước xem lại · «thiết lập của máy» dễ hiểu là thiết lập của Windows
- Gợi ý: «Kho mở lại ở đúng chỗ cũ, giữ các thiết lập bạn đã chọn trên máy này.»
- Chốt:

### `settings.restore.replace.search`
- Nay: «Tìm ở nơi khác…»
- Nhãn: Ổn · nút dưới danh sách các bản khi phục hồi kho hỏng · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.replace.settings_lost`
- Nay: «Không đọc được thiết lập cũ trên máy này, nên kho đang dùng thiết lập mặc định.»
- Nhãn: Ổn · câu ở hộp kết quả khi không đọc được thiết lập cũ · nói đủ chuyện và hậu quả
- Gợi ý: giữ
- Chốt:

### `settings.restore.replace.show`
- Nay: «Mở thư mục»
- Nhãn: Ổn · nút cạnh câu về bản cũ đã cất · rõ khi đứng cạnh câu đó
- Gợi ý: giữ
- Chốt:

### `settings.restore.replace.vault`
- Nay: «Thư mục kho»
- Nhãn: Ổn · nhãn cạnh đường dẫn khi phục hồi kho hỏng · khớp settings.vault.folder
- Gợi ý: giữ
- Chốt:

### `settings.restore.result`
- Nay: «Kết quả»
- Nhãn: Ổn · nhãn ở bước xem lại · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.result_description`
- Nay: «Một kho mới. Kho mới nằm ở Cài đặt › Dữ liệu › Kho.»
- Nhãn: Dài · chữ cạnh nhãn Kết quả ở bước xem lại · lặp «kho mới»; đổi cùng settings.restore.complete_description
- Gợi ý: «Một kho mới, có trong danh sách ở Cài đặt › Dữ liệu › Kho.»
- Chốt:

### `settings.restore.review`
- Nay: «Xem lại trước khi phục hồi»
- Nhãn: Ổn · tiêu đề bước thứ hai của hộp Phục hồi · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.review_again`
- Nay: «Xem trước lại»
- Nhãn: Khó hiểu · nút khi tình trạng đã đổi từ lúc xem trước, ở phục hồi và nhập gói · «Xem trước lại» ngược thứ tự chữ
- Gợi ý: «Xem lại»
- Chốt:

### `settings.restore.revision`
- Nay: «Mốc»
- Nhãn: Khó hiểu · nhãn ở bước xem lại, cạnh một con số như 412 · như settings.restore.point, xem câu hỏi 2
- Gợi ý: «Lần ghi thứ»
- Chốt:

### `settings.restore.safety`
- Nay: «Kho đang mở không bị ghi đè. Lilikan kiểm đủ gói rồi mới thêm kho mới.»
- Nhãn: Khó hiểu · câu cuối bước xem lại · «kiểm đủ gói» dễ hiểu là đếm đủ số gói
- Gợi ý: «Kho đang mở không bị ghi đè. Lilikan kiểm tra bản sao lưu đủ và không hỏng rồi mới thêm kho mới.»
- Chốt:

### `settings.restore.safety_no_vault`
- Nay: «Bản sao lưu được giữ nguyên, và Lilikan kiểm đủ gói rồi mới thêm kho.»
- Nhãn: Khó hiểu · như trên, khi chưa mở kho nào · như settings.restore.safety
- Gợi ý: «Bản sao lưu được giữ nguyên. Lilikan kiểm tra bản đó đủ và không hỏng rồi mới thêm kho.»
- Chốt:

### `settings.restore.title`
- Nay: «Phục hồi toàn Thư viện»
- Nhãn: Ổn · tiêu đề hộp Phục hồi và thẻ việc phục hồi · rõ
- Gợi ý: giữ
- Chốt:

### `settings.restore.unreadable`
- Nay: «Không đọc được bản sao lưu này.»
- Nhãn: Ổn · lỗi trên thẻ phục hồi, kèm nút chọn bản khác hoặc thư mục khác · rõ
- Gợi ý: giữ
- Chốt:

### `settings.transfer.export`
- Nay: «Xuất Markdown»
- Nhãn: Ổn · nhãn hàng ở trang Dữ liệu · khớp transfer.export.title
- Gợi ý: giữ
- Chốt:

### `settings.transfer.export_description`
- Nay: «Mỗi Chương một tệp .md; chọn Chương, Quyển hoặc cả Truyện.»
- Nhãn: Ổn · dòng giải thích dưới nhãn trên · rõ
- Gợi ý: giữ
- Chốt:

### `settings.transfer.export_entry`
- Nay: «Xuất Markdown…»
- Nhãn: Ổn · nút mở màn xuất · rõ
- Gợi ý: giữ
- Chốt:

### `settings.transfer.import`
- Nay: «Nhập gói Lilikan»
- Nhãn: Ổn · nhãn hàng ở trang Dữ liệu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.transfer.import_description`
- Nay: «Gói .lilikan của một Truyện hoặc cả Thư viện. Xem trước phạm vi và mục trùng trước khi ghi.»
- Nhãn: Khó hiểu · dòng giải thích dưới nhãn trên · cùng câu với transfer.import.lead, báo cáo Nhập, xuất đã gợi ý; hai câu nên chốt như nhau
- Gợi ý: «Chọn gói .lilikan của một Truyện hoặc cả Thư viện. Bạn xem trước gói có gì, mục nào trùng, rồi mới nhập.»
- Chốt:

### `settings.transfer.import_entry`
- Nay: «Nhập gói…»
- Nhãn: Ổn · nút mở màn nhập gói · khớp library.page.import đã chốt
- Gợi ý: giữ
- Chốt:

### `settings.transfer.title`
- Nay: «Nhập và xuất»
- Nhãn: Ổn · tiêu đề khối ở trang Dữ liệu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.backup_elsewhere`
- Nay: «Bản sao lưu nằm ở nơi lưu bạn đã chọn.»
- Nhãn: Ổn · dòng trong khối Kho, khi sao lưu vào nơi khác thư mục kho · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.copy`
- Nay: «bản sao từ bản sao lưu»
- Nhãn: Khó hiểu · chữ nối sau ngày mở cuối của một kho trong danh sách · «bản sao từ bản sao lưu» phải đọc lại; theo shell.vault.copy.notice đã chốt
- Gợi ý: «kho bản sao, phục hồi từ bản sao lưu»
- Chốt:

### `settings.vault.current`
- Nay: «Đang mở»
- Nhãn: Ổn · dấu ở hàng của kho đang mở, thay cho nút «Mở» · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.description`
- Nay: «Nơi đặt bộ tệp của bạn, chép sang máy khác được. Bản đang viết nằm trong dữ liệu của Lilikan trên máy này.»
- Nhãn: Ổn · dòng giải thích dưới nhãn Thư mục kho · khớp shell.vault.empty_description đã chốt
- Gợi ý: giữ
- Chốt:

### `settings.vault.folder`
- Nay: «Thư mục kho»
- Nhãn: Ổn · nhãn hàng trong khối Kho, và chữ hiện ở hàng nơi lưu khi sao lưu vào chính thư mục đó · khớp shell.vault_status.folder
- Gợi ý: giữ
- Chốt:

### `settings.vault.folder_missing`
- Nay: «không thấy thư mục»
- Nhãn: Ổn · chữ nối sau ngày mở cuối của một kho trong danh sách · viết thường vì luôn đứng sau dấu ·
- Gợi ý: giữ
- Chốt:

### `settings.vault.last_opened`
- Nay: «Mở lần cuối {date}»
- Nhãn: Ổn · dòng phụ của một kho trong danh sách · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.list`
- Nay: «Các kho trên máy này»
- Nhãn: Ổn · tiêu đề danh sách kho ở trang Dữ liệu · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.never_opened`
- Nay: «Chưa mở lần nào»
- Nhãn: Ổn · dòng phụ của một kho chưa mở lần nào · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.no_backup`
- Nay: «Chưa có bản sao lưu nào ở đây.»
- Nhãn: Khó hiểu · dòng trong khối Kho, khi nơi lưu là thư mục kho mà chưa có bản nào · «ở đây» không rõ là trang này hay thư mục kho
- Gợi ý: «Chưa có bản sao lưu nào trong thư mục kho.»
- Chốt:

### `settings.vault.open`
- Nay: «Mở»
- Nhãn: Ổn · nút ở từng kho trong danh sách · rõ
- Gợi ý: giữ
- Chốt:

### `settings.vault.open_other`
- Nay: «Mở kho khác…»
- Nhãn: Ổn · nút cạnh tiêu đề danh sách kho · khớp shell.vault.choose_other; Trợ giúp nhắc đúng tên nút này
- Gợi ý: giữ
- Chốt:

### `settings.vault.replaced`
- Nay: «kho cũ»
- Nhãn: Ổn · chữ nối sau ngày mở cuối của kho đã bị thay · khớp shell.vault.copy.replaced; viết thường vì luôn đứng sau dấu ·
- Gợi ý: giữ
- Chốt:

### `settings.vault.title`
- Nay: «Kho»
- Nhãn: Ổn · tiêu đề khối đầu tab Kho và sao lưu · rõ
- Gợi ý: giữ
- Chốt:

## Câu hỏi cho chủ dự án

1. Bản sao lưu đang có bốn tên ở cùng một trang: «gói», «gói hoàn chỉnh», «thế hệ», «bản sao lưu». Gợi ý ở đây dùng «bản sao lưu» cho thứ Lilikan tự giữ, còn «gói» chỉ dùng cho tệp .lilikan để nhập, xuất và cho «gói của từng Truyện» như các câu đã chốt ở màn mở kho. Đồng ý không? Nếu có, canvas B4 cũng cần sửa theo.
2. Số sau chữ «Mốc» ở hộp Phục hồi (`settings.restore.point_with_journal`, `settings.restore.revision`) là số lần ghi của kho, tác giả không dùng được vào việc gì. Bỏ hẳn, chỉ để ngày giờ sao lưu và tình trạng nhật ký? Cùng chuyện với câu hỏi 3 của báo cáo Nhập, xuất. Việc đó sửa mã và canvas B4.
3. PR #1667 (P-F42) đang mở và đổi sáu câu của mục này: bốn câu `settings.backup.card.failed`, `settings.backup.card.pending`, `settings.backup.card.running`, `settings.backup.detail.empty` có thêm {scope}, `settings.page.group_description` đổi chữ, `settings.page.tabs` bị bỏ, và thêm gần ba mươi câu mới, nhiều câu vẫn dùng «gói». Chờ PR đó gộp rồi mới chốt các câu này, hay chốt ngay?
4. «Nhật ký cá nhân» hay «nhật ký viết»? Gợi ý ở đây chọn «nhật ký viết», như `journey.failure` và các câu PR #1734 đang thêm. Nếu đồng ý, tên thiết lập `journal.in_backup` trong `danh_muc_ma.toml` («Đưa nhật ký vào bản sao lưu kho») cũng nên đổi.
5. `settings.restore.replace.loss`, `settings.restore.replace.complete`: câu nói chữ viết sau lần sao lưu «nằm ở bản cũ», nhưng bản cũ chính là bản đã hỏng, nên có thể không đọc lại được. Có thêm câu này không: «Bản cũ đã hỏng nên có thể không đọc lại được hết.»? Ở đây chưa thêm vì làm đổi mức cảnh báo.
6. Ở trang Dữ liệu, khi sao lưu lỗi vì không đọc được tệp, nút ghi «Chọn tệp khác…» (`settings.restore.choose_other`) nhưng bấm vào lại mở hộp chọn thư mục để đổi nơi lưu. Có đổi nút ở đó thành «Đổi nơi lưu…» không? Việc đó sửa mã, không phải sửa chữ.
7. Ba câu `backup.state.pending`, `backup.state.running`, `backup.state.failed` không thấy chỗ nào trong app dùng. Xóa khỏi vi.json trước khi dịch?
