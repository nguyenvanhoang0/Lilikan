# Rà chữ · Viết tiếp · 31/12/2026 19:35

- **Main** 1cd29f8dfeadd3455f21b4e2680e44dc1d84d56c
- **Tóm tắt** 100 câu; 32 câu có gợi ý; lặp lại nhiều nhất: câu báo thiếu chủ ngữ («nên mở …») và số trên thanh trạng thái không nói là số của cái gì. 31 câu nay chỉ hiện ở màn mẫu của bản dev

### `resume.card.detail`
- Nay: «Điểm trên máy này: {version} · sửa {time}»
- Nhãn: Lệch từ · dòng phụ trên thẻ Viết tiếp, chỉ ở màn mẫu của bản dev · thẻ thật ghi «{version} · sửa {time}» (library.resume.detail); «Điểm» đứng đầu câu dễ hiểu là điểm số
- Gợi ý: «{version} · sửa {time}»
- Chốt:

### `resume.card.detail_untimed`
- Nay: «Điểm trên máy này: {version}»
- Nhãn: Lệch từ · như resume.card.detail, khi không rõ giờ sửa, chỉ ở màn mẫu của bản dev · thẻ thật chỉ ghi tên phiên bản; «Điểm» dễ hiểu là điểm số
- Gợi ý: «{version}»
- Chốt:

### `resume.card.kicker`
- Nay: «Viết tiếp»
- Nhãn: Ổn · dòng chữ nhỏ trên đầu thẻ, chỉ ở màn mẫu của bản dev · cùng tên với nút và lệnh Viết tiếp
- Gợi ý: giữ
- Chốt:

### `resume.card.lost_point`
- Nay: «Bản viết gần nhất · chỗ viết trước không còn mở được»
- Nhãn: Lệch từ · ghi chú trên thẻ ở Thư viện, khi chỗ viết đã lưu không mở lại được · «chỗ viết trước» đọc thành chỗ viết ở phía trước; các dải resume.notice.* đều nói «lần trước»
- Gợi ý: «Bản viết gần nhất · chỗ viết lần trước không còn mở được»
- Chốt:

### `resume.card.no_point`
- Nay: «Bản viết gần nhất · máy này chưa có điểm đã lưu»
- Nhãn: Lệch từ · ghi chú trên thẻ ở Thư viện, khi máy chưa có điểm Viết tiếp · «điểm đã lưu» dễ hiểu là chưa lưu gì; resume.notice.new_device gọi đủ là «điểm Viết tiếp»
- Gợi ý: «Bản viết gần nhất · máy này chưa có điểm Viết tiếp»
- Chốt:

### `resume.card.none`
- Nay: «Chưa có trên máy này»
- Nhãn: Khó hiểu · dòng chính của thẻ khi chưa có chỗ nào để viết tiếp, chỉ ở màn mẫu của bản dev · không nói cái gì chưa có
- Gợi ý: «Máy này chưa có điểm Viết tiếp»
- Chốt:

### `resume.card.open_main`
- Nay: «{story} · mở bản chính»
- Nhãn: Khó dịch · nút chính của thẻ khi chưa có điểm Viết tiếp, chỉ ở màn mẫu của bản dev · tên Truyện đứng trước việc nên không ra một lệnh; mọi nút khác bắt đầu bằng động từ. {story} là tên Truyện
- Gợi ý: «Mở bản chính của {story}»
- Chốt:

### `resume.card.place`
- Nay: «{story} › Chương {no} · {chapter} · {version}»
- Nhãn: Ổn · dòng chính của thẻ, chỉ ở màn mẫu của bản dev · {story} tên Truyện, {no} số Chương, {chapter} tên Chương, {version} là chữ của resume.version.*
- Gợi ý: giữ
- Chốt:

### `resume.card.place_alone`
- Nay: «Bản thảo «{title}»»
- Nhãn: Ổn · dòng chính của thẻ khi bản thảo không thuộc Truyện, chỉ ở màn mẫu của bản dev · khớp library.resume.draft
- Gợi ý: giữ
- Chốt:

### `resume.card.place_draft`
- Nay: «{story} › Bản thảo «{title}»»
- Nhãn: Ổn · dòng chính của thẻ khi bản thảo thuộc một Truyện, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.card.place_unnumbered`
- Nay: «{story} › {chapter} · {version}»
- Nhãn: Ổn · dòng chính của thẻ khi Chương không đánh số, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.card.resume`
- Nay: «Viết tiếp»
- Nhãn: Ổn · nút chính trên thẻ ở Thư viện · cùng tên với lệnh ở bảng lệnh (command_palette.group.resume). Người dịch: là lệnh viết tiếp từ chỗ dở
- Gợi ý: giữ
- Chốt:

### `resume.chapter`
- Nay: «Chương {no} · {title}»
- Nhãn: Ổn · tiêu đề bài đang mở, chỉ ở màn mẫu của bản dev · khớp library.resume.chapter
- Gợi ý: giữ
- Chốt:

### `resume.chapter_short`
- Nay: «Chương {no}»
- Nhãn: Ổn · tên tài liệu đưa vào thanh trạng thái, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.doc.back`
- Nay: «Về Thư viện»
- Nhãn: Ổn · nút rời bài, chỉ ở màn mẫu của bản dev · khớp studio.page.back
- Gợi ý: giữ
- Chốt:

### `resume.doc.crumb`
- Nay: «{story} › {volume}»
- Nhãn: Ổn · đường dẫn trên tiêu đề bài, chỉ ở màn mẫu của bản dev · chỉ có tham số và dấu ›, không cần dịch
- Gợi ý: giữ
- Chốt:

### `resume.doc.editor`
- Nay: «Vùng viết {chapter}»
- Nhãn: Ổn · tên vùng viết cho trình đọc màn hình, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.doc.from_toc`
- Nay: «Mở từ Mục lục luôn mở bản chính. Chỉ khi bạn gõ ở đây, điểm Viết tiếp trên máy này mới dời sang bản này.»
- Nhãn: Dài · dòng ghi chú trên vùng viết khi mở từ Mục lục, chỉ ở màn mẫu của bản dev · «Mở … luôn mở» lặp
- Gợi ý: «Mục lục luôn mở bản chính. Chỉ khi bạn gõ ở đây, điểm Viết tiếp trên máy này mới dời sang bản này.»
- Chốt:

### `resume.doc.trunk`
- Nay: «Trục chính»
- Nhãn: Ổn · nhãn cạnh tên phiên bản, chỉ ở màn mẫu của bản dev · câu duy nhất có «Trục chính». Người dịch: đây là nhánh gốc của Truyện, không phải trục thời gian ở world_time.axis.label
- Gợi ý: giữ
- Chốt:

### `resume.doc.version`
- Nay: «{version} · {kind}»
- Nhãn: Ổn · nhãn phiên bản dưới tiêu đề bài, chỉ ở màn mẫu của bản dev · {version} như v2, {kind} là chữ của resume.version.*
- Gợi ý: giữ
- Chốt:

### `resume.library`
- Nay: «Thư viện»
- Nhãn: Ổn · tiêu đề trang, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.notice.archived`
- Nay: «Bản đang viết lần trước đang ở Lưu trữ nên mở bản chính {main} từ đầu Chương.»
- Nhãn: Khó dịch · dải báo trên vùng viết khi mở lại app, phiên bản viết lần trước đang ở Lưu trữ · «đang … đang» vấp; vế sau thiếu chủ ngữ, không rõ ai mở; tài liệu có thể là bản thảo nên «đầu Chương» sai chỗ, studio_tabs.set_main.effect gọi chung là «bài»
- Gợi ý: «Bản bạn viết lần trước đã vào Lưu trữ nên Lilikan mở bản chính {main}, từ đầu bài.»
- Chốt:

### `resume.notice.document_start`
- Nay: «Không tìm lại được đoạn đang viết lần trước nên mở {version} từ đầu Chương.»
- Nhãn: Khó dịch · dải báo trên vùng viết khi mở lại app, còn đúng phiên bản nhưng không tìm ra đoạn · vế sau thiếu chủ ngữ; tài liệu có thể là bản thảo, không phải Chương
- Gợi ý: «Không tìm lại được đoạn bạn viết lần trước nên Lilikan mở {version} từ đầu bài.»
- Chốt:

### `resume.notice.lost_doc`
- Nay: «Chương đang viết lần trước đang ở Lưu trữ nên mở «{doc}», tài liệu ở khung chính.»
- Nhãn: Khó hiểu · dải báo trên vùng viết khi mở lại app, bài viết lần trước đang ở Lưu trữ · «tài liệu ở khung chính» treo cuối câu, không rõ là gì của «{doc}»; các câu khác viết hoa «khung Chính»; bài mất có thể là bản thảo
- Gợi ý: «Bài bạn viết lần trước đã vào Lưu trữ nên Lilikan mở «{doc}», bài đang ở khung Chính.»
- Chốt:

### `resume.notice.lost_doc_gone`
- Nay: «Chương đang viết lần trước không còn nên mở «{doc}», tài liệu ở khung chính.»
- Nhãn: Khó hiểu · dải báo trên vùng viết khi mở lại app, bài viết lần trước không còn trong kho · cùng lý do với resume.notice.lost_doc. Giữ nguyên ý bài đó không còn
- Gợi ý: «Bài bạn viết lần trước không còn nên Lilikan mở «{doc}», bài đang ở khung Chính.»
- Chốt:

### `resume.notice.lost_position`
- Nay: «Đoạn đang viết lần trước không còn. Mở ở đoạn {paragraph}, chỗ gần nhất còn đúng.»
- Nhãn: Khó hiểu · dải báo trên vùng viết khi mở lại app, đoạn viết lần trước đã bị xóa · «chỗ gần nhất còn đúng» phải đọc lại; ý là đoạn gần đó nhất vẫn còn trong bài
- Gợi ý: «Đoạn bạn viết lần trước không còn. Lilikan mở ở đoạn {paragraph}, đoạn gần nhất còn lại.»
- Chốt:

### `resume.notice.lost_version`
- Nay: «Bản đang viết lần trước không còn nên mở bản chính {main} từ đầu Chương.»
- Nhãn: Khó dịch · dải báo trên vùng viết khi mở lại app, phiên bản viết lần trước không còn · cùng lý do với resume.notice.archived. Giữ nguyên ý bản đó không còn
- Gợi ý: «Bản bạn viết lần trước không còn nên Lilikan mở bản chính {main}, từ đầu bài.»
- Chốt:

### `resume.notice.new_device`
- Nay: «Máy này chưa có điểm Viết tiếp nên mở bản chính {main}. Điểm Viết tiếp lưu theo máy, không theo gói.»
- Nhãn: Khó hiểu · dải báo trên vùng viết khi mở app lần đầu ở một máy · «lưu theo máy, không theo gói» là cách nói trong nhà; ý là gói xuất và bản sao lưu không mang điểm này theo
- Gợi ý: «Máy này chưa có điểm Viết tiếp nên Lilikan mở bản chính {main}. Mỗi máy giữ điểm Viết tiếp riêng; gói và bản sao lưu không mang theo điểm này.»
- Chốt:

### `resume.notice.view_archive`
- Nay: «Xem trong Lưu trữ»
- Nhãn: Ổn · nút trên dải báo; nay chỉ ở màn mẫu của bản dev, phiếu P-F20 đưa vào Soạn thảo · khớp wiki_usage.view_archive
- Gợi ý: giữ
- Chốt:

### `resume.sample.archive_doc`
- Nay: «Mở Thư viện › Lưu trữ, hàng của Chương vừa nêu được tô.»
- Nhãn: Khó dịch · thông báo khi bấm «Xem trong Lưu trữ», chỉ ở màn mẫu của bản dev · không rõ là lời bảo tác giả làm hay việc app sẽ làm
- Gợi ý: «Lilikan sẽ mở Thư viện › Lưu trữ và tô hàng của Chương vừa nêu.»
- Chốt:

### `resume.sample.archive_version`
- Nay: «Mở Thư viện › Lưu trữ, hàng «Chương {no} · {version}» được tô.»
- Nhãn: Khó dịch · thông báo khi bấm «Xem trong Lưu trữ», chỉ ở màn mẫu của bản dev · cùng lý do với resume.sample.archive_doc
- Gợi ý: «Lilikan sẽ mở Thư viện › Lưu trữ và tô hàng «Chương {no} · {version}».»
- Chốt:

### `resume.status.backup_error`
- Nay: «Sao lưu lỗi»
- Nhãn: Ổn · mục màu đỏ cuối thanh trạng thái ở Soạn thảo, bấm để mở Cài đặt · khớp settings.backup.state.failed
- Gợi ý: giữ
- Chốt:

### `resume.status.backup_paused`
- Nay: «Sao lưu tạm dừng · không thấy thư mục kho»
- Nhãn: Ổn · mục cảnh báo cuối thanh trạng thái ở Soạn thảo · nêu đủ việc đang dừng và lý do; khớp shell.vault.missing_hint
- Gợi ý: giữ
- Chốt:

### `resume.status.choose`
- Nay: «Mục trên thanh trạng thái»
- Nhãn: Ổn · tên nút mở danh sách bật tắt mục ở cuối thanh trạng thái ở Soạn thảo · khớp settings_general.look.status_items
- Gợi ý: giữ
- Chốt:

### `resume.status.goal.minutes`
- Nay: «{a} / {b} phút»
- Nhãn: Khó hiểu · mục Mục tiêu hôm nay trên thanh trạng thái ở Soạn thảo, khi mục tiêu tính bằng phút · không nói là mục tiêu gì; journey.goal.today ghi «Hôm nay {a} trên {b} tiếng»
- Gợi ý: «Hôm nay {a} / {b} phút»
- Chốt:

### `resume.status.goal.words`
- Nay: «{a} / {b} tiếng»
- Nhãn: Khó hiểu · mục Mục tiêu hôm nay trên thanh trạng thái ở Soạn thảo, khi mục tiêu tính bằng tiếng · đứng cùng thanh với «{count} tiếng» của cả bài nên khó biết là số của hôm nay; journey.goal.today có nói. Người dịch: «tiếng» là số từ, không phải giờ
- Gợi ý: «Hôm nay {a} / {b} tiếng»
- Chốt:

### `resume.status.item.chapter_goal`
- Nay: «Độ dài {percent} %»
- Nhãn: Khó hiểu · mục trên thanh trạng thái ở Soạn thảo · «Độ dài 75 %» không nói 75 % của cái gì; ý là số tiếng đã viết so với độ dài dự kiến, có thể quá 100
- Gợi ý: «{percent} % độ dài dự kiến»
- Chốt:

### `resume.status.item.chars`
- Nay: «{count} ký tự»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.item.edit_right`
- Nay: «✎ Quyền sửa: {doc} · {tab}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo khi mở từ hai khung · {doc} tên tài liệu, {tab} tên tab
- Gợi ý: giữ
- Chốt:

### `resume.status.item.ideas`
- Nay: «Ý tưởng {count}»
- Nhãn: Ổn · mục trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.item.language`
- Nay: «{language}»
- Nhãn: Ổn · mục trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · chỉ có tham số, không cần dịch
- Gợi ý: giữ
- Chốt:

### `resume.status.item.last_backup`
- Nay: «Sao lưu hôm nay {time}»
- Nhãn: Ổn · mục cuối thanh trạng thái ở Soạn thảo, khi lần sao lưu gần nhất là hôm nay · {time} là giờ
- Gợi ý: giữ
- Chốt:

### `resume.status.item.last_backup_earlier`
- Nay: «Sao lưu {time}»
- Nhãn: Khó hiểu · mục cuối thanh trạng thái ở Soạn thảo, khi lần sao lưu gần nhất không phải hôm nay · {time} ở đây là ngày, thành «Sao lưu 30/12/2026», đọc được như một lệnh hay một lịch hẹn; shell.vault_status.last_backup ghi «Sao lưu gần nhất»
- Gợi ý: «Sao lưu gần nhất {time}»
- Chốt:

### `resume.status.item.main_version`
- Nay: «Khung Chính ở: {tab}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo khi có từ hai tab · chữ đã chọn ở phiếu P-F69; {tab} tên tab
- Gợi ý: giữ
- Chốt:

### `resume.status.item.paragraph`
- Nay: «Đoạn {paragraph} / {total}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo · {paragraph} đoạn đang đứng, {total} tổng số đoạn
- Gợi ý: giữ
- Chốt:

### `resume.status.item.review_queue`
- Nay: «Cần xử lý {count}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo, bấm để mở trang Cần xử lý · cùng tên với trang (review_queue.title)
- Gợi ý: giữ
- Chốt:

### `resume.status.item.session_time`
- Nay: «Phiên này {minutes} phút»
- Nhãn: Ổn · mục trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.item.today_goal`
- Nay: «{text}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo · chỉ có tham số, không cần dịch; chữ lấy từ resume.status.goal.* hoặc journey.goal.*
- Gợi ý: giữ
- Chốt:

### `resume.status.item.version`
- Nay: «{version}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo khi chưa biết bản chính · chỉ có tham số, không cần dịch
- Gợi ý: giữ
- Chốt:

### `resume.status.item.version_main`
- Nay: «{version} · bản chính»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo khi đang viết bản chính · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.item.version_other`
- Nay: «{version} · bản chính là {main}»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo khi đang viết bản khác bản chính · nói rõ bản nào là bản chính
- Gợi ý: giữ
- Chốt:

### `resume.status.item.words`
- Nay: «{count} tiếng»
- Nhãn: Ổn · mục trên thanh trạng thái ở Soạn thảo, bấm để mở cột Kiểm tra · khớp structure.words.count. Người dịch: «tiếng» là số từ, không phải giờ
- Gợi ý: giữ
- Chốt:

### `resume.status.label`
- Nay: «Thanh trạng thái»
- Nhãn: Ổn · tên thanh trạng thái cho trình đọc màn hình · khớp settings_general.look.block.status
- Gợi ý: giữ
- Chốt:

### `resume.status.more`
- Nay: «Mục chưa đủ chỗ»
- Nhãn: Khó hiểu · tên nút ⋯ trên thanh trạng thái ở Soạn thảo, mở các mục không đủ chỗ hiện · «Mục chưa đủ chỗ» phải đọc lại, nghe như một lỗi
- Gợi ý: «Các mục khác»
- Chốt:

### `resume.status.name.chapter_goal`
- Nay: «Độ dài chương dự kiến»
- Nhãn: Sai chữ · tên mục ở danh sách bật tắt trên thanh trạng thái · «chương» viết thường, đa số câu khác viết hoa; settings_general.look.status_items.chapter_goal cùng câu, nên sửa cùng
- Gợi ý: «Độ dài Chương dự kiến»
- Chốt:

### `resume.status.name.chars`
- Nay: «Số ký tự»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.chars
- Gợi ý: giữ
- Chốt:

### `resume.status.name.edit_right`
- Nay: «Quyền sửa»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.edit_right
- Gợi ý: giữ
- Chốt:

### `resume.status.name.ideas`
- Nay: «Số Ý tưởng»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · khớp settings_general.look.status_items.ideas
- Gợi ý: giữ
- Chốt:

### `resume.status.name.language`
- Nay: «Ngôn ngữ tài liệu»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · khớp settings_general.look.status_items.language
- Gợi ý: giữ
- Chốt:

### `resume.status.name.last_backup`
- Nay: «Lần sao lưu»
- Nhãn: Lệch từ · tên mục ở danh sách bật tắt trên thanh trạng thái · «Lần sao lưu» cụt nghĩa, có thể là số lần; shell.vault_status.last_backup gọi là «Sao lưu gần nhất». settings_general.look.status_items.last_backup nên sửa cùng
- Gợi ý: «Sao lưu gần nhất»
- Chốt:

### `resume.status.name.main_version`
- Nay: «Khung Chính»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.main_version
- Gợi ý: giữ
- Chốt:

### `resume.status.name.paragraph`
- Nay: «Vị trí đoạn»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.paragraph
- Gợi ý: giữ
- Chốt:

### `resume.status.name.review_queue`
- Nay: «Cần xử lý»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.review_queue
- Gợi ý: giữ
- Chốt:

### `resume.status.name.session_time`
- Nay: «Thời gian phiên»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · khớp settings_general.look.status_items.session_time
- Gợi ý: giữ
- Chốt:

### `resume.status.name.today_goal`
- Nay: «Mục tiêu hôm nay»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.today_goal
- Gợi ý: giữ
- Chốt:

### `resume.status.name.version`
- Nay: «Phiên bản»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái; cũng là chú giải của mục đó khi không bấm được · khớp settings_general.look.status_items.version
- Gợi ý: giữ
- Chốt:

### `resume.status.name.words`
- Nay: «Số tiếng»
- Nhãn: Ổn · tên mục ở danh sách bật tắt trên thanh trạng thái · khớp settings_general.look.status_items.words
- Gợi ý: giữ
- Chốt:

### `resume.status.save.editing`
- Nay: «Đang sửa»
- Nhãn: Ổn · trạng thái lưu ở đầu thanh trạng thái, khi có chữ mới chưa lưu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.save.error`
- Nay: «Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.»
- Nhãn: Ổn · trạng thái lưu ở đầu thanh trạng thái, khi lưu lỗi mà chưa rõ nguyên nhân, kèm nút «Thử lại» · nói đủ là chưa lưu và chữ mới chỉ còn trên màn hình; không rút ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.save.error_cause`
- Nay: «Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình. {cause}»
- Nhãn: Khó hiểu · trạng thái lưu ở đầu thanh trạng thái, khi lưu lỗi và Lilikan đã thôi tự thử, kèm nút «Thử lại» · câu dài bị cắt bằng «…» khi thanh hẹp nên nguyên nhân ở cuối mất trước. {cause} là một câu trọn từ loi.*.
- Gợi ý: «Chưa lưu được. {cause} Phần bạn đang viết vẫn được giữ lại trên màn hình.»
- Chốt:

### `resume.status.save.retry`
- Nay: «Thử lại»
- Nhãn: Ổn · nút cạnh câu báo chưa lưu được · khớp shell.vault.retry
- Gợi ý: giữ
- Chốt:

### `resume.status.save.retrying`
- Nay: «Chưa lưu được từ {time}. Lilikan đang thử lại.»
- Nhãn: Khó hiểu · trạng thái lưu ở đầu thanh trạng thái, khi lưu lỗi và Lilikan còn tự thử lại, kèm nút «Thử lại» · không nói cái gì chưa lưu; studio.close.lost_since gọi là «phần gõ từ {time} đến giờ». Giữ nguyên ý chưa lưu
- Gợi ý: «Phần gõ từ {time} đến giờ chưa lưu được. Lilikan đang thử lại.»
- Chốt:

### `resume.status.save.saved`
- Nay: «Mọi thay đổi đã lưu»
- Nhãn: Ổn · trạng thái lưu ở đầu thanh trạng thái, khi không có giờ của lần lưu gần nhất · khớp settings.page.saved
- Gợi ý: giữ
- Chốt:

### `resume.status.save.saved_at`
- Nay: «Đã lưu trên máy · {time}»
- Nhãn: Ổn · trạng thái lưu ở đầu thanh trạng thái, sau khi lưu xong · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.save.saving`
- Nay: «Đang lưu…»
- Nhãn: Ổn · trạng thái lưu ở đầu thanh trạng thái, trong lúc lưu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.backup_paused`
- Nay: «Nối lại hoặc dựng lại thư mục kho»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái (mục báo sao lưu tạm dừng), bấm thì mở hộp có hai lối này · khớp settings.recovery.relinked và settings.recovery.rebuild_title
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.chapter_goal`
- Nay: «Độ dài chương dự kiến»
- Nhãn: Khó hiểu · chú giải khi trỏ vào mục trên thanh trạng thái · lặp tên mục, không giải thích con số phần trăm
- Gợi ý: «Số tiếng đã viết so với độ dài Chương dự kiến»
- Chốt:

### `resume.status.tip.chars`
- Nay: «Số ký tự của tài liệu đang viết»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.edit_right`
- Nay: «Khung đang giữ quyền sửa»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.ideas`
- Nay: «Mở bảng Ý tưởng»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.language`
- Nay: «Ngôn ngữ của tài liệu đổi ở Phiên bản»
- Nhãn: Khó hiểu · chú giải khi trỏ vào mục trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · đọc liền thành «ngôn ngữ của tài liệu đã đổi»; cột đó gọi là «cột Phiên bản» ở resume.status.tip.version
- Gợi ý: «Ngôn ngữ của tài liệu. Đổi ở cột Phiên bản.»
- Chốt:

### `resume.status.tip.last_backup`
- Nay: «Mở Cài đặt › Dữ liệu › Kho và sao lưu»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái (mục giờ sao lưu và mục «Sao lưu lỗi») · đúng tên các mục trong Cài đặt (settings.page.data, settings.backup.tab)
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.main_version`
- Nay: «Tab có khung Chính»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái · chữ đã chọn ở phiếu P-F69
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.paragraph`
- Nay: «Đoạn có con trỏ»
- Nhãn: Khó hiểu · chú giải khi trỏ vào mục trên thanh trạng thái · cụt; «con trỏ» dễ lẫn với con trỏ chuột
- Gợi ý: «Đoạn đang đặt con trỏ gõ, trên tổng số đoạn»
- Chốt:

### `resume.status.tip.review_queue`
- Nay: «Mở trang Cần xử lý»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.save`
- Nay: «Lilikan lưu sau mỗi lần ngừng gõ»
- Nhãn: Ổn · chú giải khi trỏ vào trạng thái lưu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.session_time`
- Nay: «Thời gian của phiên viết này»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái, chưa hiện ở app thật vì chưa có số liệu · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.today_goal`
- Nay: «Mục tiêu ngày đã ghim của Truyện đang viết, không có thì của cả Thư viện»
- Nhãn: Khó hiểu · chú giải khi trỏ vào mục trên thanh trạng thái · dài, và «đã ghim» không khớp việc tác giả làm: ở Hành trình viết họ đặt mục tiêu (journey.goal.set_done), chỉ cột mốc mới có lệnh ghim
- Gợi ý: «Mục tiêu hôm nay của Truyện đang viết; Truyện chưa đặt thì lấy mục tiêu của cả Thư viện»
- Chốt:

### `resume.status.tip.version`
- Nay: «Mở cột Phiên bản»
- Nhãn: Ổn · chú giải khi trỏ vào mục trên thanh trạng thái, bấm thì mở cột Phiên bản · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.status.tip.words`
- Nay: «Số tiếng của tài liệu đang viết»
- Nhãn: Lệch từ · chú giải khi trỏ vào mục trên thanh trạng thái, bấm thì mở cột Kiểm tra · mọi mục bấm được khác đều nói bấm thì mở gì (resume.status.tip.version, resume.status.tip.review_queue), riêng mục này không
- Gợi ý: «Số tiếng của tài liệu đang viết. Bấm để mở cột Kiểm tra.»
- Chốt:

### `resume.title`
- Nay: «Viết tiếp»
- Nhãn: Ổn · tên trang, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.toast.moved`
- Nay: «Điểm Viết tiếp trên máy này dời sang {version} · đoạn {paragraph}.»
- Nhãn: Khó dịch · thông báo kèm nút Hoàn tác sau khi lưu ở một bản khác, chỉ ở màn mẫu của bản dev · thiếu «đã» nên không rõ việc đã xong hay sắp làm
- Gợi ý: «Điểm Viết tiếp trên máy này đã dời sang {version} · đoạn {paragraph}.»
- Chốt:

### `resume.toast.restored`
- Nay: «Điểm Viết tiếp trở lại như trước.»
- Nhãn: Khó dịch · thông báo sau khi bấm Hoàn tác, chỉ ở màn mẫu của bản dev · cùng lý do với resume.toast.moved
- Gợi ý: «Điểm Viết tiếp đã trở lại chỗ cũ.»
- Chốt:

### `resume.toc.main`
- Nay: «{version} · bản chính»
- Nhãn: Ổn · dòng phụ của Chương trong Mục lục, chỉ ở màn mẫu của bản dev · khớp resume.status.item.version_main
- Gợi ý: giữ
- Chốt:

### `resume.toc.main_and_draft`
- Nay: «{version} · bản chính · đang viết {draft}»
- Nhãn: Ổn · dòng phụ của Chương trong Mục lục khi đang viết một bản khác, chỉ ở màn mẫu của bản dev · {version} bản chính, {draft} bản đang viết
- Gợi ý: giữ
- Chốt:

### `resume.toc.open`
- Nay: «Mở»
- Nhãn: Ổn · nút ở từng Chương trong Mục lục, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.toc.open_chapter`
- Nay: «Mở {chapter}»
- Nhãn: Ổn · tên nút Mở cho trình đọc màn hình, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.toc.title`
- Nay: «Mục lục · {volume}»
- Nhãn: Ổn · tiêu đề danh sách Chương, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

### `resume.version.draft`
- Nay: «bản đang viết»
- Nhãn: Ổn · loại phiên bản, đứng cuối dòng chỗ viết hoặc sau tên phiên bản, chỉ ở màn mẫu của bản dev · khớp shell.vault.empty_description
- Gợi ý: giữ
- Chốt:

### `resume.version.main`
- Nay: «bản chính»
- Nhãn: Ổn · loại phiên bản, đứng cuối dòng chỗ viết hoặc sau tên phiên bản, chỉ ở màn mẫu của bản dev · rõ, đủ ngắn
- Gợi ý: giữ
- Chốt:

## Câu hỏi cho chủ dự án

1. 31 câu nay chỉ hiện ở màn mẫu của bản dev, tác giả không thấy (mỗi khối có ghi). Có bỏ qua chúng khi dịch sang tiếng Anh không? Riêng `resume.notice.view_archive` cần dịch, vì P-F20 sẽ đưa vào Soạn thảo.
2. Các dải `resume.notice.*` hiện cho cả Chương lẫn bản thảo nên gợi ý dùng chữ «bài», theo `studio_tabs.set_main.effect`. Thanh trạng thái lại gọi là «tài liệu». Chọn một từ chung cho cả hai trước khi dịch?
