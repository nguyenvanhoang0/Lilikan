# Rà chữ · Báo lỗi và sự cố · 02/01/2027 09:36

- **Main** a2e3d5c52de137613eecac88d1b4fc0ae4d1bab9
- **Tóm tắt** 56 câu; 28 câu có gợi ý; lặp lại nhiều nhất: từ kỹ thuật và câu chưa nói tác giả nên làm gì («trường», «ổ đích», «bản dữ liệu», «ở trạng thái hiện tại»). Hai câu chung nói «đã ghi lại» dù máy thường không ghi, xem câu hỏi 2

### `loi.conflict.edit_rights`
- Nay: «Tài liệu đang được sửa ở khung khác. Chuyển quyền sửa sang khung này để tiếp tục.»
- Nhãn: Lệch từ · lỗi khi lưu, dời hay đổi phiên bản của bài đang giữ quyền sửa ở khung khác · tác giả không biết chuyển quyền ở đâu; nút thật ghi «Sửa ở đây» (studio_tabs.frame.take_edit), versions.panel.elsewhere đã chỉ đúng nút này
- Gợi ý: «Tài liệu này đang được sửa ở khung khác. Muốn sửa tiếp, bấm «Sửa ở đây» ở khung của bài.»
- Chốt:

### `loi.conflict.stale`
- Nay: «Tài liệu đã đổi kể từ lúc bạn mở. Chọn giữ bản nào trước khi lưu tiếp.»
- Nhãn: Khó hiểu · lỗi khi lưu hoặc đổi một mục mà nơi khác vừa đổi trước, gồm cả mục không phải bài viết · bảo «chọn giữ bản nào» nhưng app không có chỗ chọn; xem câu hỏi 1
- Gợi ý: «Nội dung này đã đổi kể từ lúc bạn mở. Sao chép phần vừa sửa rồi mới mở lại.»
- Chốt:

### `loi.conflict.state`
- Nay: «Chưa làm được việc này ở trạng thái hiện tại.»
- Nhãn: Khó hiểu · lỗi chung khi tình trạng của mục không cho làm; ở phục hồi và nhập gói có nút xem trước lại bên cạnh · «ở trạng thái hiện tại» không cho biết phải làm gì
- Gợi ý: «Hiện chưa làm được việc này. Xem lại thông tin trên màn rồi thử lại.»
- Chốt:

### `loi.conflict.state.folder_in_use`
- Nay: «Thư mục này đang là của một kho khác trên máy. Chọn thư mục khác cho kho mới.»
- Nhãn: Lệch từ · lỗi khi chọn thư mục cho kho mới · loi.vault.id_mismatch và settings.recovery.mismatch đều nói «thuộc một kho khác». Lỗi này hiện cả khi thư mục nằm trong hoặc bao ngoài thư mục của kho kia
- Gợi ý: «Thư mục này đang thuộc một kho khác trên máy. Chọn thư mục khác cho kho mới.»
- Chốt:

### `loi.conflict.state.folder_not_empty`
- Nay: «Thư mục này đã có tệp nên Lilikan không dựng kho vào đây. Chọn một thư mục trống.»
- Nhãn: Lệch từ · lỗi khi chọn thư mục để đặt kho mới hoặc dựng lại thư mục kho · «dựng kho» là cách nói trong nhà; câu đã chốt shell.vault.first_unusable nói «đặt kho»
- Gợi ý: «Thư mục này đã có tệp nên Lilikan không đặt kho ở đây. Chọn một thư mục trống.»
- Chốt:

### `loi.contract.provider_off`
- Nay: «Phần này cần một công cụ đang tắt nên chưa hiện được.»
- Nhãn: Khó hiểu · lỗi khi màn đang đọc dữ liệu của một công cụ đã tắt · chưa nói bật lại ở đâu, trong khi ideas.off.description và relations.off đều chỉ Bộ công cụ
- Gợi ý: «Phần này cần một công cụ đang tắt nên chưa hiện được. Bật lại ở Bộ công cụ.»
- Chốt:

### `loi.contract.version`
- Nay: «Một công cụ cần bản dữ liệu mới hơn nên tạm chưa dùng được.»
- Nhãn: Khó hiểu · chưa rõ chỗ hiện: không thấy chỗ nào trong app trả lỗi này cho tác giả · «bản dữ liệu» là từ kỹ thuật
- Gợi ý: «Một công cụ chưa dùng được ở bản Lilikan này.»
- Chốt:

### `loi.db.busy`
- Nay: «Kho đang bận. Thử lại sau giây lát.»
- Nhãn: Ổn · lỗi tạm khi kho chưa trả lời, thường có nút Thử lại · rõ
- Gợi ý: giữ
- Chốt:

### `loi.db.disk_full`
- Nay: «Ổ đĩa đã đầy nên chưa lưu được. Phần bạn đang viết vẫn được giữ lại.»
- Nhãn: Lệch từ · lỗi khi ổ chứa kho hết chỗ, và lý do chưa lưu trên thanh trạng thái · câu đã chốt resume.status.save.error nói rõ «trên màn hình», tức là chưa nằm trên ổ. Ghép vào thanh trạng thái thì bị lặp, xem câu hỏi 3
- Gợi ý: «Ổ đĩa đã đầy nên chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.»
- Chốt:

### `loi.db.integrity`
- Nay: «Dữ liệu trong kho có chỗ không khớp. Lilikan đã ghi lại để kiểm tra.»
- Nhãn: Khó hiểu · lỗi khi dữ liệu trong kho sai với điều Lilikan đòi hỏi · máy chỉ ghi lại khi lỗi xảy ra lúc lưu, sao lưu, phục hồi, nên «đã ghi lại» thường không đúng; tác giả cũng không biết ai kiểm tra. Xem câu hỏi 2
- Gợi ý: «Dữ liệu trong kho có chỗ không khớp. Hãy báo lỗi ở Cài đặt › Trợ giúp.»
- Chốt:

### `loi.input.invalid`
- Nay: «Có thông tin chưa hợp lệ. Xem lại các trường được đánh dấu.»
- Nhãn: Khó hiểu · lỗi khi ô điền chưa đúng · «trường» là từ của dân làm phần mềm
- Gợi ý: «Có thông tin chưa hợp lệ. Xem lại các ô được đánh dấu.»
- Chốt:

### `loi.input.invalid.path_rejected`
- Nay: «Windows không nhận đường dẫn hoặc tên này. Chọn thư mục có đường dẫn ngắn hơn.»
- Nhãn: Ổn · lỗi khi chọn nơi lưu hay nơi xuất, có nút «Chọn thư mục khác…» bên cạnh · nói đủ việc cần làm
- Gợi ý: giữ
- Chốt:

### `loi.input.too_large`
- Nay: «Nội dung quá lớn để lưu một lần.»
- Nhãn: Khó hiểu · lỗi khi ảnh, gói quá lớn; cũng hiện khi xuất vào thư mục có đường dẫn quá dài, xem câu hỏi 4 · «để lưu một lần» làm tưởng có thể lưu làm nhiều lần
- Gợi ý: «Nội dung quá lớn nên Lilikan chưa nhận được.»
- Chốt:

### `loi.internal.bug`
- Nay: «Lilikan gặp lỗi ngoài dự kiến. Lỗi đã được ghi lại để kiểm tra.»
- Nhãn: Khó hiểu · lỗi chung khi không rõ nguyên nhân, hiện ở hầu hết các màn · máy chỉ ghi lại một số loại lỗi nên «đã được ghi lại» thường không đúng; chưa có việc nên làm. Xem câu hỏi 2
- Gợi ý: «Lilikan gặp lỗi ngoài dự kiến. Nếu gặp lại, hãy báo lỗi ở Cài đặt › Trợ giúp.»
- Chốt:

### `loi.io.permission`
- Nay: «Máy không cho phép đọc hoặc ghi tệp này.»
- Nhãn: Khó hiểu · lỗi khi Windows từ chối; phần lớn là thư mục vừa chọn, có nút «Chọn thư mục khác…» · chỉ nói «tệp» trong khi tác giả vừa chọn thư mục
- Gợi ý: «Máy không cho Lilikan đọc hoặc ghi tệp hay thư mục này.»
- Chốt:

### `loi.io.unreadable`
- Nay: «Không đọc được tệp này. Tệp có thể bị hỏng hoặc không phải của Lilikan.»
- Nhãn: Ổn · lỗi khi mở hoặc nhập tệp hỏng, sai loại · rõ
- Gợi ý: giữ
- Chốt:

### `loi.io.unreadable.no_backup`
- Nay: «Thư mục này chưa có bản sao lưu nào của kho nên Lilikan không nhận ra. Chưa có gì được ghi.»
- Nhãn: Khó hiểu · lỗi khi nối lại thư mục kho mà thư mục chọn không có bản sao lưu nào · «không nhận ra» thiếu ý: không nhận ra cái gì
- Gợi ý: «Thư mục này không có bản sao lưu nào của kho nên Lilikan không biết đây có phải thư mục kho không. Lilikan chưa ghi gì vào đây.»
- Chốt:

### `loi.io.unreadable.synced_destination`
- Nay: «Thư mục này đang được OneDrive hoặc Dropbox đồng bộ nên Lilikan không lưu gói vào đây. Chọn thư mục chỉ ở trên máy.»
- Nhãn: Dài · lỗi khi chọn nơi lưu, có nút «Chọn thư mục trên máy…» · bỏ «gói» được mà không mất ý; «chỉ ở trên máy» phải đọc lại
- Gợi ý: «Thư mục này đang được OneDrive hoặc Dropbox đồng bộ nên Lilikan không lưu vào đây. Chọn thư mục chỉ nằm trên máy.»
- Chốt:

### `loi.io.unreadable.target_lost`
- Nay: «Không còn tới được nơi lưu: ổ đã rút hoặc đường dẫn đã mất.»
- Nhãn: Khó hiểu · lỗi khi sao lưu hoặc xuất mà không còn thấy nơi lưu, có nút «Chọn lại nơi lưu…» · «tới được», «đường dẫn đã mất» khó hiểu; câu nay nói chắc nguyên nhân trong khi lỗi này gồm cả lỗi đọc ghi chưa rõ. settings.backup.state.failed.target_lost nói «không thấy nơi lưu»
- Gợi ý: «Không thấy nơi lưu. Có thể ổ đĩa đã rút, hoặc thư mục đã đổi tên hay dời đi.»
- Chốt:

### `loi.io.unreadable.missing_asset`
- Nay: «Gói thiếu {count} ảnh nên chưa ghi gì.»
- Nhãn: Khó hiểu · lỗi khi nhập gói thiếu ảnh; nay chỉ hiện ở màn mẫu của bản dev · «chưa ghi gì» không rõ là ghi vào đâu
- Gợi ý: «Gói thiếu {count} ảnh nên Lilikan chưa nhập gì vào kho.»
- Chốt:

### `loi.io.unreadable.missing_codec`
- Nay: «Chưa sao lưu được vì phần {module} chưa hỗ trợ sao lưu ở bản này.»
- Nhãn: Khó hiểu · lỗi khi sao lưu, {module} là tên một hay nhiều công cụ · «ở bản này» hiểu được là bản Lilikan hoặc bản sao lưu
- Gợi ý: «Chưa sao lưu được vì bản Lilikan này chưa hỗ trợ sao lưu phần {module}.»
- Chốt:

### `loi.io.disk_full`
- Nay: «Ổ đích đã đầy nên chưa sao lưu hoặc xuất được.»
- Nhãn: Khó hiểu · lỗi khi nơi sao lưu hay nơi xuất hết chỗ, có nút «Đổi nơi lưu…» · «ổ đích» là từ kỹ thuật
- Gợi ý: «Ổ đĩa của nơi lưu đã đầy nên chưa sao lưu hoặc xuất được.»
- Chốt:

### `loi.io.legacy_encoding`
- Nay: «Tệp dùng bảng mã cũ nên Lilikan chưa nhập được.»
- Nhãn: Khó hiểu · lỗi khi nhập tệp gõ bằng TCVN3, VNI, có nút «Chọn tệp khác…» · «bảng mã cũ» không cho biết phải làm gì
- Gợi ý: «Chữ trong tệp dùng bảng mã cũ (TCVN3 hoặc VNI) nên Lilikan chưa nhập được. Chuyển tệp sang Unicode rồi nhập lại.»
- Chốt:

### `loi.module.off`
- Nay: «Tính năng này đang tắt ở đây.»
- Nhãn: Khó hiểu · dòng báo ở Timeline, Wiki, Ý tưởng, Hành trình viết, Bản dịch khi công cụ hoặc một phần của nó đang tắt · chưa nói bật lại ở đâu, trong khi ideas.off.description và relations.off đều chỉ Bộ công cụ
- Gợi ý: «Tính năng này đang tắt ở đây. Bật lại ở Bộ công cụ.»
- Chốt:

### `loi.notfound.archived`
- Nay: «Mục này đang ở Lưu trữ. Khôi phục để mở lại.»
- Nhãn: Ổn · lỗi khi mở hoặc sửa mục đã lưu trữ · đúng tên Lưu trữ và nút Khôi phục
- Gợi ý: giữ
- Chốt:

### `loi.notfound.object`
- Nay: «Không tìm thấy mục này. Có thể nó đã bị xóa.»
- Nhãn: Ổn · lỗi khi mục không còn trong kho · rõ
- Gợi ý: giữ
- Chốt:

### `loi.op.cancelled`
- Nay: «Việc đang chạy đã dừng. Bạn có thể chạy lại.»
- Nhãn: Ổn · hiện sau khi dừng một việc đang chạy, có nút «Chạy lại» · rõ
- Gợi ý: giữ
- Chốt:

### `loi.op.timeout`
- Nay: «Việc đang chạy mất quá nhiều thời gian. Thử lại sau.»
- Nhãn: Khó hiểu · lỗi khi chờ quá hạn mà lõi chưa trả lời, có nút Thử lại; cũng là lý do chưa lưu trên thanh trạng thái · «việc đang chạy» làm tưởng là việc khác; «thử lại sau» trái với nút bấm được ngay
- Gợi ý: «Lilikan đã chờ quá lâu mà chưa có kết quả. Hãy thử lại.»
- Chốt:

### `loi.op.timeout.share_violation`
- Nay: «Một chương trình khác đang giữ tệp ở nơi lưu. Đóng chương trình đó rồi thử lại.»
- Nhãn: Ổn · lỗi khi sao lưu hoặc xuất mà chương trình khác đang mở tệp · cùng cách nói với shell.vault.locked_hint
- Gợi ý: giữ
- Chốt:

### `loi.vault.format_newer`
- Nay: «Gói hoặc kho này do bản Lilikan mới hơn tạo. Cập nhật Lilikan để dùng.»
- Nhãn: Ổn · lỗi khi mở kho hoặc nhập gói của bản Lilikan mới hơn · khớp studio.editor.newer_version đã chốt
- Gợi ý: giữ
- Chốt:

### `loi.vault.locked`
- Nay: «Kho đang bị một chương trình khác giữ.»
- Nhãn: Ổn · dòng báo có nút Mở lại, và lỗi khi mở kho · khớp shell.vault.locked_title đã chốt
- Gợi ý: giữ
- Chốt:

### `loi.vault.not_found`
- Nay: «Không tìm thấy thư mục kho. Có thể thư mục đã bị dời hoặc đổi tên.»
- Nhãn: Lệch từ · lỗi khi không thấy thư mục kho · câu đã chốt shell.vault.missing_description kể thêm trường hợp ổ đĩa chưa cắm, là trường hợp dễ xử lý nhất
- Gợi ý: «Không thấy thư mục kho. Có thể thư mục đã đổi tên, dời đi, hoặc ổ đĩa chưa cắm.»
- Chốt:

### `loi.vault.read_only`
- Nay: «Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.»
- Nhãn: Ổn · dải báo hoặc dòng nhắc khi kho chỉ đọc · khớp library.draft.locked đã chốt
- Gợi ý: giữ
- Chốt:

### `loi.vault.id_mismatch`
- Nay: «Thư mục này thuộc một kho khác nên Lilikan không nối lại.»
- Nhãn: Ổn · lỗi khi chọn nhầm thư mục của kho khác · khớp settings.recovery.mismatch
- Gợi ý: giữ
- Chốt:

### `incident.banner.acknowledge`
- Nay: «Đã hiểu»
- Nhãn: Ổn · nút đóng dải báo đầu màn sau sự cố · rõ
- Gợi ý: giữ
- Chốt:

### `incident.banner.details`
- Nay: «Xem chi tiết»
- Nhãn: Lệch từ · nút phụ trên dải báo khi giao diện vừa mở lại · bấm vào là mở thư mục trong Windows, không có chi tiết nào hiện ra; nút cùng việc ở cửa sổ sự cố ghi «Mở thư mục báo lỗi» (incident.ui_crash_repeated.logs)
- Gợi ý: «Mở thư mục báo lỗi»
- Chốt:

### `incident.forced_close.body`
- Nay: «Đã mở theo lần lưu gần nhất. Phần gõ sau đó không giữ được.»
- Nhãn: Lệch từ · câu sau incident.forced_close.title trên dải báo, hiện cả ở Thư viện · thiếu chủ ngữ; incident.reloaded.resume nói cùng ý mà có «Lilikan»
- Gợi ý: «Lilikan đã mở theo lần lưu gần nhất. Phần gõ sau đó không giữ được.»
- Chốt:

### `incident.forced_close.title`
- Nay: «Lần trước Lilikan đóng khi giao diện không phản hồi.»
- Nhãn: Ổn · chữ đậm đầu dải báo khi lần trước app phải đóng lúc bị treo · rõ; xem câu hỏi 5 về chữ «giao diện»
- Gợi ý: giữ
- Chốt:

### `incident.opening.status`
- Nay: «Đang mở lại chỗ bạn đang viết…»
- Nhãn: Ổn · dòng chờ giữa màn khi giao diện đang tự mở lại · rõ
- Gợi ý: giữ
- Chốt:

### `incident.reloaded.body`
- Nay: «vì phần hiển thị gặp lỗi.»
- Nhãn: Khó dịch · nối ngay sau incident.reloaded.title thành một câu: «Lilikan vừa mở lại giao diện vì phần hiển thị gặp lỗi.» · người dịch cần biết đây là nửa sau của câu, nên viết thường và có dấu chấm
- Gợi ý: giữ
- Chốt:

### `incident.reloaded.resume`
- Nay: «Lilikan đã mở theo lần lưu gần nhất. Phần gõ sau đó không giữ được.»
- Nhãn: Ổn · câu tiếp trên dải báo khi Soạn thảo mở lại bài đang viết · nói rõ phần nào mất
- Gợi ý: giữ
- Chốt:

### `incident.reloaded.unsaved`
- Nay: «Phần chưa lưu trước đó có thể không còn.»
- Nhãn: Ổn · câu tiếp trên dải báo khi đang ở màn khác Soạn thảo · app không biết chắc có mất gì không, nên «có thể» là đúng mức
- Gợi ý: giữ
- Chốt:

### `incident.reloaded.title`
- Nay: «Lilikan vừa mở lại giao diện»
- Nhãn: Khó dịch · chữ đậm đầu dải báo, nối liền với incident.reloaded.body · người dịch cần biết câu chưa hết ở đây, nên không có dấu chấm
- Gợi ý: giữ
- Chốt:

### `incident.ui_crash_repeated.title`
- Nay: «Giao diện Lilikan gặp lỗi lặp lại»
- Nhãn: Giọng · tiêu đề cửa sổ sự cố khi giao diện lỗi sau nhiều lần tự mở lại · «gặp lỗi lặp lại» nghe như dịch máy
- Gợi ý: «Giao diện Lilikan liên tục gặp lỗi»
- Chốt:

### `incident.ui_crash_repeated.body`
- Nay: «Lilikan đã mở lại giao diện {count} lần nhưng vẫn lỗi. Phần đã lưu vẫn an toàn trong kho.»
- Nhãn: Khó dịch · nội dung cửa sổ sự cố · {count} là số lần đã tự mở lại, tiếng Anh cần chia số ít, số nhiều; xem câu hỏi 6 về phần chưa lưu
- Gợi ý: giữ
- Chốt:

### `incident.ui_crash_repeated.detail`
- Nay: «Thường do WebView2 hỏng hoặc thiếu bộ nhớ. Thoát rồi mở lại. Nếu vẫn lỗi, hãy cài lại WebView2.»
- Nhãn: Khó hiểu · dòng nhỏ dưới nội dung trên · tác giả không biết WebView2 là gì; vẫn phải giữ tên vì cần khi cài lại
- Gợi ý: «Thường do máy thiếu bộ nhớ, hoặc do WebView2 bị hỏng. WebView2 là phần của Windows mà Lilikan dùng để hiển thị. Thoát rồi mở lại. Nếu vẫn lỗi, hãy cài lại WebView2.»
- Chốt:

### `incident.ui_crash_repeated.logs`
- Nay: «Mở thư mục báo lỗi»
- Nhãn: Ổn · nút mở thư mục ghi lỗi trong Windows · rõ
- Gợi ý: giữ
- Chốt:

### `incident.ui_crash_repeated.retry`
- Nay: «Mở lại một lần nữa»
- Nhãn: Ổn · nút phụ của cửa sổ sự cố · rõ
- Gợi ý: giữ
- Chốt:

### `incident.ui_crash_repeated.quit`
- Nay: «Thoát Lilikan»
- Nhãn: Ổn · nút chính của cửa sổ sự cố · rõ
- Gợi ý: giữ
- Chốt:

### `incident.ui_not_responding.title`
- Nay: «Lilikan đang mở nhưng không phản hồi»
- Nhãn: Ổn · tiêu đề cửa sổ sự cố khi mở Lilikan lần hai mà cửa sổ cũ bị treo · rõ
- Gợi ý: giữ
- Chốt:

### `incident.ui_not_responding.body`
- Nay: «Đợi thêm thường là đủ. Mở lại giao diện sẽ đưa bạn về lần lưu gần nhất; phần gõ sau đó không giữ được.»
- Nhãn: Ổn · nội dung hộp dự phòng của Windows, khi không mở được cửa sổ sự cố · nói rõ phần sẽ mất. Ô chữ này chỉ cao khoảng ba dòng, bản dịch phải ngắn
- Gợi ý: giữ
- Chốt:

### `incident.ui_not_responding.intro`
- Nay: «Cửa sổ Lilikan đang chạy không trả lời. Có thể nó đang bận việc nặng. Đợi thêm thường là đủ.»
- Nhãn: Dài · nội dung cửa sổ sự cố · câu đầu lặp lại tiêu đề, lại dùng «không trả lời» thay cho «không phản hồi»
- Gợi ý: «Lilikan có thể đang bận việc nặng. Đợi thêm thường là đủ.»
- Chốt:

### `incident.ui_not_responding.detail`
- Nay: «Mở lại giao diện sẽ đưa bạn về lần lưu gần nhất. Phần gõ sau đó không giữ được.»
- Nhãn: Ổn · dòng nhỏ dưới nội dung trên · nói rõ phần sẽ mất trước khi bấm Mở lại giao diện
- Gợi ý: giữ
- Chốt:

### `incident.ui_not_responding.reload`
- Nay: «Mở lại giao diện»
- Nhãn: Ổn · nút phụ, bấm vào là mất phần chưa lưu · khớp câu cảnh báo ngay trên
- Gợi ý: giữ
- Chốt:

### `incident.ui_not_responding.wait`
- Nay: «Đợi thêm»
- Nhãn: Ổn · nút chính · rõ
- Gợi ý: giữ
- Chốt:

### `incident.window.title`
- Nay: «Lilikan · Sự cố»
- Nhãn: Ổn · tên cửa sổ sự cố · rõ
- Gợi ý: giữ
- Chốt:

## Câu hỏi cho chủ dự án

1. `loi.conflict.stale`: câu nay bảo chọn giữ bản nào, nhưng không thấy màn nào cho chọn. Gợi ý ở đây chỉ nhắc sao chép phần vừa sửa trước khi mở lại, để khỏi mất chữ. Chốt câu này cho app hôm nay, hay làm thêm hộp chọn bản? Việc sau cần phiếu riêng.
2. `loi.internal.bug`, `loi.db.integrity`: máy chỉ ghi lại lỗi khi lưu, sao lưu, phục hồi, dựng chỉ mục, giao diện phải tự mở lại và khi bỏ qua một bản lưu hỏng. Lỗi ở Wiki, Timeline hay Thư viện không được ghi. Gợi ý ở đây bỏ lời hứa đó và chỉ sang Cài đặt › Trợ giúp. Chốt vậy, hay sửa mã để ghi mọi lỗi rồi giữ câu nay?
3. Khi ổ đầy, thanh trạng thái ghép thành «Chưa lưu được. Ổ đĩa đã đầy nên chưa lưu được. Phần bạn đang viết vẫn được giữ lại. Phần bạn đang viết vẫn được giữ lại trên màn hình.» Ở thanh này có dùng câu ngắn «Ổ đĩa đã đầy.» như hộp đóng cửa sổ (`studio.close.disk_full`) không? Việc đó sửa mã (`StudioStatus.svelte`).
4. `loi.input.too_large` cũng hiện khi xuất Markdown vào thư mục có đường dẫn quá dài, nên báo sai nguyên nhân. Có cho trường hợp đó dùng câu `loi.input.invalid.path_rejected` không? Việc đó sửa mã.
5. «Giao diện» ở các câu sự cố là phần màn hình của Lilikan, còn trong Cài đặt «Giao diện» là màu và kiểu chữ. Giữ, hay đổi «Mở lại giao diện» thành «Mở lại cửa sổ»? Ở đây giữ vì canvas A19 dùng từ này; nếu đổi thì canvas gốc cũng cần sửa.
6. `incident.ui_crash_repeated.body` chỉ nói phần đã lưu an toàn, không nói phần chưa lưu có thể mất. Có thêm «Phần chưa lưu có thể không còn.» không? Ở đây chưa thêm vì làm đổi mức cảnh báo.
