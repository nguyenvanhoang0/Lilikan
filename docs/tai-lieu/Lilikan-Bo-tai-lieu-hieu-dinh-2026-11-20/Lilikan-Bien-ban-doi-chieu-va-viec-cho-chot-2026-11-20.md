# Lilikan · Biên bản chốt quyết định và mục chờ xác nhận — 20/11/2026

**Phạm vi:** Đối chiếu 4 tài liệu Hồ sơ sáng tác, Thiết kế hợp nhất lưu trữ, 09 Đặc tả tám mô-đun, 16 Bản đồ trang và điều hướng. Các file cùng thư mục là **bản hiệu đính**, không ghi đè file nguồn tải lên. Thay đổi chỉ áp dụng các nội dung đã được người dùng xác nhận; nội dung cần quyết định tiếp được ghi `CHỜ CHỐT`.

## A. Mâu thuẫn đã hiệu đính

| Mã | Kết quả | Chỗ chỉnh |
|---|---|---|
| M01 | Phân tách cấu hình nghiệp vụ dự án (đi theo sao lưu/nhập) và cấu hình hiển thị/cục bộ (theo máy); chưa chốt hierarchy cụ thể | Thiết kế lưu trữ §2.1, §4.1, §4.4, §7.1–7.4; 09 Hợp đồng chung; Hồ sơ §8 |
| M02 | Sửa neo theo mapping ProseMirror + ID đoạn trước; câu biên là phương án đối chiếu khi thiếu chắc chắn; không gỡ neo máy móc | 09 Timeline §Sửa văn bản đã gắn cảnh; phù hợp lưu trữ §6.1 |
| M03 | Tiết lộ ưu tiên neo đoạn/phần cảnh, cuối cảnh chỉ là fallback khi chỉ có nguồn cấp cảnh | 09 Wiki §Ba mốc tra cứu và giới hạn tiết lộ; phù hợp lưu trữ §6.1 |
| M04 | Chốt hai tầng: điều kiện an toàn/xác nhận sửa bản công bố luôn bắt buộc, policy OFF chỉ điều khiển quy tắc sáng tác tùy chọn | Hồ sơ §6.1, §8.3; 09 Hợp đồng chung; ca kiểm 16 |

## B. Đã xác nhận thêm

| Mã | Quyết định đã thống nhất | Giới hạn chưa chốt |
|---|---|---|
| C01 | Doc có thể thuộc Story/Volume mà chưa là Chapter; tách khỏi Doc ngoài truyện và Chapter ngoài quyển | Bảng quan hệ cụ thể và xử lý Doc cùng lúc ở nhiều nơi cần thiết kế kỹ |
| C02 | Tác giả chọn **Dời/Cắt** (giữ ID), **Sao chép** (ID mới + provenance) hoặc **Liên kết trích dẫn** (đích tham chiếu, không sao chép nội dung) | UX chọn mặc định, độ hạt trích dẫn và hành vi khi nguồn đổi chưa chốt |
| C06 | Timeline Cơ bản hỗ trợ **cảnh/dàn ý độc lập không Chapter/Doc**, có thể lập dàn ý dài rồi cắt phần đã viết vào các chương; giữ phần chưa phân bổ | Giao diện chi tiết, thao tác nhóm và lịch sử cấu trúc chờ lượt thiết kế riêng |
| C10 | Tắt Tìm kiếm xuyên kho không tắt tìm–thay trong Doc hoặc tìm/lọc danh sách dữ liệu mà một mô-đun tự quản | Tối ưu cache/index riêng của từng mô-đun do lượt triển khai quyết định |

## C. Chờ quyết định — không được tự suy ra đã chốt

| Mã | Trạng thái | Nội dung còn thiếu |
|---|---|---|
| C03 | CHỜ THÔNG TIN / CHỜ CHỐT | Cấp ghi đè Library/Story/Volume/Document/Session, ưu tiên và phạm vi tác động |
| C04 | ĐÃ XÁC NHẬN SẼ CÓ / CHỜ THIẾT KẾ | Bộ preset cụ thể và cách ánh xạ sang mức Tắt–Cơ bản–Nâng cao |
| C05 | ĐÃ XÁC NHẬN SẼ CÓ / CHỜ THIẾT K | RulePolicy, validation coverage, phạm vi và cách chạy quét |
| C07 | ĐỂ PHIÊN SAU | Batch reorder nhiều chương, cấu trúc operation log, rollback/undo |
| C08 | CHỜ THÔNG TIN / CHỜ CHỐT | Lịch sử thứ tự hiển thị trên nền tảng công bố theo phiên bản và mốc |
| C09 | CHỜ THÔNG TIN / CHỜ CHỐT | Ranh giới tiến độ/phát hành cốt lõi và nhật ký cá nhân khi Hành trình viết tắt |
| B01–B05 | ĐỂ PHIÊN SAU | Hợp đồng hồ sơ/policy; cấu hình trên điều hướng; tài liệu phi chương/ảnh; bật nâng cao trên dữ liệu cũ; gói sao lưu toàn Thư viện |
| K01 | **CẢNH BÁO KỸ THUẬT — CHƯA SỬA THEO YÊU CẦU** | Câu 09 P0 về cập nhật chỉ mục “trong cùng giao dịch SQLite” có thể mâu thuẫn với thiết kế 2 DB. Đánh dấu tại 09 §Hợp đồng hạ tầng; không dùng câu đó để triển khai khi chưa đối chiếu. |

## D. Thông tin phục vụ quyết định C03 — Cấu hình nhiều cấp

**Cần phân biệt 4 loại cấu hình:** (i) hiển thị cá nhân: toolbar/khung/nav, (ii) kích hoạt khả năng của mô-đun: Off/Basic/Advanced, (iii) chính sách kiểm tra nội dung: Off/Record/Warn/Confirm, (iv) điều kiện bảo vệ nghiệp vụ bắt buộc: toàn vẹn, quyền và xác nhận sửa bản công bố. Không nên trộn trong cùng `enabled`.

Ba phương án:

- **A — Library → Story**, mọi Volume dùng mức Story. Ít bảng và dễ kiểm thử, nhưng Quyển 1 đã đăng và Quyển 3 chỉ lập dàn ý không dễ chọn mức cảnh báo khác nhau.
- **B — Library → Story → Volume cho một danh sách chính sách có thể ghi đè**. Doc không giữ hàng trăm cờ; chỉ có ngoại lệ cá biệt theo quy tắc có lý do. Session chỉ ẩn thông báo/đổi focus tạm thời. Phù hợp series nhiều giai đoạn, đồng thời hạn chế bùng nổ tổ hợp. **Đây là phương án được đề nghị thảo luận tiếp, CHƯA CHỐT.**
- **C — Cho ghi đè mọi khả năng tại mọi cấp**. Linh hoạt nhất nhưng nhiều xung đột: hai Doc của cùng một cảnh có chính sách khác, một Scene qua hai chương có mức xử lý khác, các thuộc tính dùng chung dễ được diễn giải không nhất quán.

**Ví dụ:** Story có Wiki/TL cơ bản; Volume 1 đã đăng đặt cảnh báo thay bản công bố, Volume 2 đang viết giảm nhắc lỗi logic, Volume 3 mới lập dàn ý không yêu cầu Chapter. Mỗi Volume khác *cách phản hồi*; các đối tượng Wiki/Timeline chia sẻ và cơ chế lưu vẫn toàn vẹn.

**Những lựa chọn cần quyết định:** Có cho Volume chỉnh `module_level` không, hay chỉ `visibility/policy`? Chính sách nào cho phép override Doc/Chapter? Khi một Scene qua nhiều Volume thì dùng scope của thao tác hay của đối tượng nguồn? Khi copy/move Doc, giữ chính sách theo nơi cũ hay tính lại từ nơi mới? Có hiển thị “giá trị hiệu lực kế thừa từ đâu” hay không?

## E. Thông tin phục vụ quyết định C08 — Lịch sử thứ tự đã phát hành

Cần tách:

1. **Thứ tự nội bộ hiện hành** theo `chapter_placements`: tác giả có thể đảo để biên tập, không có nghĩa nền tảng đăng truyện đã đổi.
2. **Bản nội dung đã công bố**: `doc_revision_id`/đích đăng/ngôn ngữ/nhánh/thời điểm.
3. **Thứ tự công khai thực tế**: chương A đứng số mấy, mục lục tại kênh X vào lần phát hành Y; có thể khác giữa Royal Road và nền tảng khác.

**Ca thử:** A và B đã đăng ở vị trí 10,11. Trong Lilikan đảo thành B,A để thử nhịp kể. Bản trên nền tảng chưa đổi. Nếu Lilikan tự sửa thứ tự công bố theo `chapter_placements`, lịch sử đọc sẽ sai. Khi người dùng thực sự thay trên nền tảng, cần hành động cập nhật trạng thái công bố rõ ràng và giữ được lần cũ.

Ba mức lưu: **A — Lưu vị trí công khai của mỗi lần đăng** (nhẹ nhưng khó dựng lại mục lục ở một thời điểm sau nhiều lần chuyển); **B — Log các thao tác đổi thứ tự/mục lục công khai theo từng kênh/edition** (dễ theo dõi những lần sửa, cần xử lý nhập thiếu); **C — Snapshot toàn mục lục theo từng lần phát hành/đổi cấu trúc** (rõ ràng nhưng tốn hơn với truyện dài). Có thể kết hợp **log + snapshot ở các mốc cần giữ**; đây là đề xuất, không phải quyết định.

**Cần chốt:** có nhập thủ công thứ tự đã đăng không? một Chapter đã đăng ở nhiều nơi được ghi thứ tự riêng không? gỡ/đăng lại, xen chương ngoại truyện, đánh số khác nhau thế nào? Thứ tự lịch sử có phục vụ tra “độc giả biết gì vào thời điểm đăng X” hay chỉ để kiểm chứng bản công bố?

## F. Thông tin phục vụ quyết định C09 — Hành trình viết khi tắt

Trong thiết kế hiện tại, `work_progress`, `publication_targets`, `publication_records` do **lõi dự án** sở hữu (§3 thiết kế lưu trữ), còn phiên, thời lượng, số chữ theo ngày và mục tiêu cá nhân ở nhóm `local_*` của Hành trình viết. Nhưng 16 đặt giao diện xác nhận tiến độ/lần đăng tập trung tại P09. Do đó phải tách **khả năng lưu dữ liệu phát hành quan trọng** khỏi **việc tác giả muốn ghi nhật ký hoạt động**.

Các phương án:

- **A — Tắt Hành trình viết chỉ dừng theo dõi cá nhân và ẩn P09; lệnh xác nhận Xong nháp/Đã biên tập/Sẵn sàng đăng và ghi lần đăng vẫn mở từ Truyện/Chapter.** Dữ liệu đã đăng không biến mất và tính thống kê lại được khi bật P09 (riêng thời gian gõ không thể phục hồi nếu trước đó không đo). **Nên ưu tiên thảo luận phương án này, CHƯA CHỐT.**
- **B — Tắt toàn bộ giao diện Hành trình viết và thao tác tiến độ/đăng.** Gọn nhưng bất tiện với tác giả đăng kỳ và dễ tạo tình trạng có bản đăng thật nhưng Lilikan không ghi nhận.
- **C — Tách các nhóm chọn riêng**: Nhật ký cá nhân / Tiến độ chương / Quản lý phát hành. Linh hoạt, nhiều cài đặt hơn.

**Cần chốt:** Người dùng tắt Hành trình viết có còn thấy nhãn “Đã đăng” và bản đăng ở Chi tiết Truyện? Có muốn theo dõi lịch đăng mà không đếm thời gian viết? Khi bật lại, có tự dựng lịch sử tiến độ từ revision hay chỉ đọc xác nhận có thật? (Không nên tự bịa số phút/phiên đã không ghi.)

## G. Ca nghiệm thu bổ sung (đã quyết định nguyên tắc)

- Đưa 35 trong 60 Doc vào truyện nhưng chưa tạo Chapter; tìm đúng từng truyện sau đóng/mở app.
- Dời giữ cùng ID; Sao chép tạo ID và provenance mới; Liên kết trích dẫn chỉ giữ nguồn và tạo liên kết. Thử nhập/xuất/khôi phục.
- Timeline 20 cảnh không Chapter/Doc; khi viết chọn điểm cắt tạo/gắn 3 chương, giữ cảnh dàn ý còn lại; cảnh trải 2 chương giữ ID và phần neo.
- Đổi câu chữ trong cảnh đã neo nhưng mapping hợp lệ: không được sinh việc Cần gắn lại; chỉnh xóa làm mất biên: tạo việc với nguồn lịch sử.
- Một dữ kiện được lộ ở giữa cảnh trải hai chương: giới hạn tiết lộ dùng neo đoạn/phần cảnh, không mặc định cuối cảnh.
- Tắt policy nội dung và thao tác thay thứ tự công bố: vẫn cần xác nhận bắt buộc; đảo thứ tự nội bộ không tự sửa bản công bố.
- Tắt tìm xuyên kho: P04 tìm–thay được, Wiki và Ý tưởng lọc được.
- Sao lưu truyện sang máy mới giữ cấu hình nghiệp vụ và policy đã xác nhận; máy mới có thể dùng bố cục và ngôn ngữ UI khác.
