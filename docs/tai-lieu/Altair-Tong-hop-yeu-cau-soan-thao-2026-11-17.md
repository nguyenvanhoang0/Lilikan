# Altair Writing Studio — Tổng hợp yêu cầu soạn thảo

Rà soát ngày 17/11/2026 · Đặc tả đề xuất và kế hoạch nghiệm thu

## 1. Quyết định nền và cách đọc danh mục

- **Đã chốt về định hướng sản phẩm.** Altair ưu tiên desktop, soạn thảo ngoại tuyến và giữ bản thảo cục bộ. Lưu trên máy và đồng bộ qua Git là hai trạng thái riêng. Writing Studio có khung tài liệu đối chiếu và thanh định dạng nổi khi bôi đen. Tác giả quyết định cách sửa nội dung và xử lý các ảnh hưởng đến Wiki.
- **Phạm vi tài liệu.** Các bảng dưới đây ghi lại các quyết định nền có liên quan để có thể đọc độc lập. Mã **ED-xx** là mã tham chiếu của tài liệu này, chờ đối chiếu với danh mục chức năng **EDT** trước khi đăng ký chính thức.
- **Trạng thái yêu cầu.** *Đã chốt* nghĩa là đã có quyết định. *Đề xuất* nghĩa là tài liệu đưa ra phương án áp dụng. *Mở* nghĩa là còn một quyết định hoặc bằng chứng cần bổ sung. *Gác lại* nghĩa là đề xuất để sau. Trạng thái triển khai trong repo được theo dõi riêng.
- **Mức ưu tiên đề xuất.** P0 dùng để nghiệm thu lõi soạn thảo. P1 dùng cho đợt hoàn thiện tiếp theo. **P0 khi bật** áp dụng trong bản phát hành có tính năng tương ứng. Mọi mốc đo, số vòng thử và ánh xạ chỉ số ở đây là đề xuất cho đến khi được xác nhận.

## 2. Danh mục yêu cầu

| Mã | Yêu cầu | Ưu tiên | Trạng thái | Nghiệm thu |
|---|---|---|---|---|
| ED-01 | Nhập, chèn, xóa, chọn, cắt và sao chép. Hỗ trợ xuống dòng cứng, tạo đoạn, Undo/Redo theo thao tác và các bộ gõ đã công bố. | P0 | Đề xuất | KT-01, KT-02 |
| ED-02 | Đậm, nghiêng, gạch chân, gạch ngang, xóa định dạng. Tiêu đề, đoạn, trích dẫn, danh sách và dấu phân cảnh. Thanh nổi giữ đúng vùng chọn. | P0 | Đề xuất | KT-01, KT-07 |
| ED-03 | Dán giữ định dạng cơ bản hoặc dán thuần. Dùng danh sách phần tử được phép và kiểm thử với nguồn thật. | P0 cho Word, web và văn bản thuần. P1 cho ma trận mở rộng. | Đề xuất | KT-03 |
| ED-04 | Lưu tự động ngoại tuyến, báo theo phiên bản đã ghi bền, xử lý lỗi và phục hồi. Phân biệt lưu cục bộ với đồng bộ. | P0 | Đề xuất | KT-08, KT-09 |
| ED-05 | Một phiên ghi cho mỗi tài liệu trong app. Phát hiện sửa bên ngoài và bảo toàn các bản khi xung đột. | P0 | Đề xuất | KT-09 |
| ED-06 | Tìm/thay trong chương, xem số kết quả và Undo một lượt thay. Tìm theo ranh giới từ có xét ngôn ngữ. | P0 | Đề xuất | KT-04 |
| ED-07 | Giữ nguyên chính tả và văn bản tác giả nhập. Dùng NFC cho so khớp tương đương Unicode. Có thể bật tìm biến thể đặt dấu tiếng Việt. | P0 cho NFC. P1 cho biến thể đặt dấu. | Đề xuất | KT-04 |
| ED-08 | Hiện đơn vị đếm, phạm vi nội dung và phiên bản quy tắc. Dùng cùng quy tắc cho màn hình và các số liệu liên quan. | P0 | Đề xuất | KT-05 |
| ED-09 | Giữ neo khi tạo liên kết Wiki, ghi chú nội bộ hoặc đánh dấu chỗ dở gắn vào văn bản. | P0 khi bật từng tính năng | Đề xuất | KT-06 |
| ED-10 | Xuất toàn chương bằng Markdown UTF-8 với quy tắc chuyển đổi rõ ràng. Chèn, ghim và giữ nguyên ký hiệu Unicode khi sao chép. | P0 | Đề xuất | KT-07 |
| ED-11 | Giữ chương, con trỏ và vùng cuộn khi mở lại, đổi chế độ tập trung hoặc mở khung đối chiếu. Chỉnh cỡ chữ, giãn dòng và chiều rộng vùng viết. Chế độ đọc giữ vị trí khi trở lại viết. | P0 cho tiếp tục viết. P1 cho chế độ chỉ đọc. | Đề xuất | KT-01, KT-11 |
| ED-12 | Nhập bản ngoài dưới dạng bản riêng và đối chiếu với bản hiện tại. | P1 cho Markdown và DOCX thông thường | Đề xuất | KT-10 |
| ED-13 | Snapshot chương do tác giả tạo, mở hai bản để so sánh và khôi phục qua một phiên bản mới. | P1 | Đề xuất | KT-10 |
| ED-14 | Tìm/thay văn bản trên toàn dự án có xem trước từng mục, chọn phạm vi, snapshot và phục hồi. | P1 | Đề xuất | KT-10 |
| ED-15 | Chính tả và tự thay thế theo dự án. Tác giả có thể bật/tắt, quản lý từ điển và hoàn tác từng lượt đổi. | P1 | Đề xuất | KT-02, KT-03 |
| ED-16 | Dùng bàn phím, focus nhìn thấy, hỗ trợ trình đọc màn hình và phóng chữ. Kiểm tra font dự phòng và dấu tiếng Việt. | P0 cho thao tác bàn phím và hiển thị tiếng Việt. P1 cho ma trận đọc màn hình, phóng chữ và chữ hỗn hợp. | Đề xuất | KT-11 |
| ED-17 | Chèn nhanh từ bảng lệnh. Mã gõ tắt nội dòng theo dự án cần vượt qua ma trận bộ gõ. | P1 | Mở cho mã nội dòng | KT-02 |
| ED-18 | Thư viện ký tự tự vẽ, định danh và cách sao chép giữa dự án. | Sau P1 | Gác lại | KT-07 khi bật |
| ED-19 | Định dạng tài liệu có phiên bản, bảo toàn phần tử chưa hỗ trợ, khôi phục dự án cùng tài nguyên. | P0 cho tính toàn vẹn dữ liệu. P1 cho luồng khôi phục toàn dự án nếu ra sau. | Đề xuất | KT-08, KT-10 |
| ED-20 | Đo độ trễ gõ, lưu, dán lớn và tra cứu theo các tải riêng. Dùng kết quả để đánh giá lõi editor. | P0 cho đo và chốt ngưỡng trước nghiệm thu | Mở về ngưỡng | KT-12 |
| ED-21 | Nhận bản có Track Changes, đối chiếu và giữ từng đề xuất sửa, hoặc nhập dự án Scrivener. | Sau P1 | Gác lại | Cần dữ liệu mẫu trước khi chốt |
| ED-22 | Hiển thị chữ phải sang trái trộn số, dấu câu và tên Latin. | P0 khi phát hành ngôn ngữ RTL | Đề xuất | KT-11 |

Đồng biên tập thời gian thực, CRDT/OT cho nhiều người sửa đồng thời, phân quyền từng đoạn, tích hợp công cụ doanh nghiệp, dàn trang A4 chính xác, widget bên thứ ba và AI viết lại thuộc các hướng mở rộng. Dấu phân cảnh là phần tử riêng trong editor. Khả năng tạo và tìm neo Wiki được nghiệm thu cùng tính năng Wiki tương ứng.

## 3. Nhập liệu, tìm kiếm và đếm

### Bộ gõ và mã gõ tắt · ED-01, ED-15, ED-17

- Ghi vết bằng văn bản thử trên đúng phiên bản Electron/Chromium phát hành. Thu loại sự kiện, thứ tự thao tác, phạm vi thay đổi và kết quả vùng chọn. Quan sát chuỗi có và có thể thiếu sự kiện ghép chữ. Báo cáo VS Code về UniKey là đầu mối cho ca xóa lùi rồi chèn lại. Mỗi bộ gõ và mỗi cấu hình cần được xác nhận riêng.
- Giữ một phiên bản nội dung theo thao tác hợp lệ mà editor đã nhận. Trì hoãn lưu định kỳ trong giai đoạn ghép chữ khi nhận biết được. Đối với chuỗi sửa liên tiếp không có sự kiện ghép chữ, cho phép gom các lần xóa/chèn gần nhau trên vùng liền kề và chờ một khoảng ổn định ngắn trước khi ghi. Khi chốt theo khoảng chờ, vẫn thử gõ chậm, mất focus và lưu chủ động. Bảo toàn ranh giới rõ ràng như dán, đổi vùng chọn và lệnh định dạng. Mục tiêu là tránh khôi phục một trạng thái trung gian do bộ gõ tạo ra và tránh tách dấu khỏi thao tác hoàn tác.
- Với chỉ số theo dõi thay đổi, ghi nhận từ thao tác nội dung ổn định sau khi gom nhóm. Đối chiếu TG-06/TG-07 trước khi quyết định cách phân loại hoặc ghi sự kiện.
- Lựa chọn mặc định cho P1 là bảng **Chèn ký hiệu** mở bằng lệnh riêng. Nếu triển khai mã nội dòng, kiểm tra lúc tạo mã về trùng lặp, ký tự cho phép, dấu phân cách và cấu hình bộ gõ đã thử. Mã có các mẫu như `:hoas:` hoặc `:sao2:` cần kiểm tra khi bộ gõ đang hoạt động. Cung cấp bảng chèn làm đường dùng chung nếu mã bị biến đổi. Trong lúc ghép chữ, dành `Enter`, `Tab` và phím mũi tên cho bộ gõ. Với luồng thiếu tín hiệu ghép chữ đáng tin, xác nhận qua lệnh chèn chủ động.
- Tự thay thế mặc định tắt theo đề xuất. Khi bật, cho hoàn tác từng lượt. Dấu `- ` đầu dòng được giữ trong đoạn thoại trừ khi tác giả chọn tạo danh sách hoặc bật quy tắc tương ứng. Cho bật/tắt chính tả, thêm tên riêng vào từ điển dự án và lựa chọn dùng tên từ Wiki.

### Unicode và tìm nguyên từ · ED-06, ED-07

- Giữ chuỗi tác giả đã nhập, dán hoặc nhập tệp trong nội dung nguồn. Dùng NFC trên bản sao dành cho so khớp và lập chỉ mục. Đưa kết quả về đúng vùng chọn trong văn bản nguồn trước khi thay. Với tệp bảng mã cũ, ưu tiên chọn bảng mã và xem trước khi nhập ở P1. Nếu giải mã lỗi, hỏi lại bảng mã hoặc cho hủy thao tác.
- `hòa` và `hòa` (dấu huyền tổ hợp trên `o`) khớp qua NFC. `hòa` và `hoà` có dấu trên hai nguyên âm khác nhau. Nếu bật chế độ tìm biến thể đặt dấu, cho tìm được cả hai và hiển thị đúng dạng gốc. Dùng cùng tùy chọn trong xem trước khi thay, giữ duyệt từng vị trí cho ca tìm biến thể trên toàn dự án.
- Tìm nguyên từ dựa trên phân đoạn theo ngôn ngữ hoặc quy tắc Unicode đã kiểm thử, tránh dùng riêng `\b` của JavaScript. Kiểm tra tên huyền ảo, chữ có dấu, cụm nhiều tiếng, chữ số, dấu nối và từ ở sát dấu câu.

### Đơn vị và phạm vi đếm · ED-08

| Mục | Quy tắc đề xuất |
|---|---|
| Ký tự | Đếm theo cụm ký tự người dùng nhìn thấy. Nhãn cơ bản là **Ký tự, gồm khoảng trắng**. Giữ khoảng trắng trong đoạn và bỏ ký hiệu cấu trúc ngắt đoạn khỏi số đếm. |
| Tiếng | Đơn vị dành cho tiếng Việt. Mẫu thử tính cả tên riêng Latin như Ren và Benny. Ghi riêng các trường hợp số, văn bản khác hệ chữ hoặc chuỗi chưa phân đoạn được. Chốt cách tính các trường hợp đó với TG-10 trước khi công bố. |
| Từ ước tính | Chỉ hiển thị khi có bộ tách từ phù hợp. Ghi ngôn ngữ và phiên bản quy tắc ở dữ liệu phục vụ so sánh các lần đo. |
| Phạm vi | Đếm thân chương gồm văn bản trong đoạn, tiêu đề phụ, trích dẫn và nội dung mục danh sách. Tách tiêu đề chương, ghi chú nội bộ, dấu phân cảnh và dấu đầu mục do app sinh. Ký hiệu Unicode nội dòng tính là ký tự theo cụm. Ấn ký tự vẽ tính một đơn vị hiển thị khi hỗ trợ, ngoài số tiếng hoặc từ ước tính. |

## 4. Hợp đồng nhập, dán và xuất Markdown

P0 đề xuất xuất theo **CommonMark 0.31.2**. Thử đọc lại bằng bộ phân tích CommonMark. P1 dùng luồng nhập và đối chiếu để kiểm tra thêm ý nghĩa khi đưa bản xuất quay về Altair. Bản khôi phục dự án giữ định danh, ghi chú, neo và tài nguyên. Bản xuất để đăng hoặc gửi biên tập mặc định chứa phần tác giả chọn chia sẻ.

| Phần tử trong chương | Cách xuất CommonMark | Cách đọc lại hoặc hạn chế |
|---|---|---|
| Tiêu đề đưa vào bản xuất | Tiêu đề ATX như `# Tiêu đề` hoặc `## Cảnh`, theo cấp đã chọn. | Đọc đúng cấp tiêu đề. Nhận diện tiêu đề chương theo tùy chọn nhập. |
| Đoạn thường và xuống dòng cứng | Dòng trống giữa đoạn. Dấu gạch chéo ngược cuối dòng cho ngắt dòng trong đoạn. | Giữ kiểu ngắt ở đúng vị trí. Văn bản xuống dòng do chiều rộng trang vẫn thuộc cùng một đoạn. |
| Lời thoại bắt đầu bằng `- ` | Ghi `\- Tôi về rồi.` ở đầu đoạn. | Đọc lại dấu gạch và văn bản thoại trong một đoạn. |
| Danh sách, trích dẫn | Dùng dấu của danh sách hoặc `>` cho khối trích dẫn theo loại phần tử. | Đọc thành đúng khối. Kiểm tra mức lồng nếu editor hỗ trợ. |
| Dấu phân cảnh | Xuất một dòng `***` riêng, có dòng trống trước và sau. | Khi nhập bản xuất của Altair, cho ánh xạ dấu phân cách thành cảnh. Khi nhập Markdown bên ngoài, xem trước để tác giả chọn cách diễn giải. |
| Đậm, nghiêng, gạch chân, gạch ngang | Dùng cú pháp chuẩn cho đậm/nghiêng. Với gạch chân và gạch ngang, giữ chữ và báo phần định dạng giảm đi trong bản CommonMark. Có thể thêm hồ sơ GFM dùng `~~` cho gạch ngang sau khi chốt kênh xuất. | Xác nhận phần chữ giữ nguyên. Kiểm thử định dạng giảm đi và báo rõ trước khi xuất. |
| Ký tự theo nghĩa đen | Thoát `*`, `_`, `#`, dấu gạch và các ký tự cú pháp ở vị trí có thể bị phân tích thành định dạng. | Đọc đúng ký tự gốc. Dùng ca thử đầu dòng, nội dòng, liền dấu câu và dấu gạch chéo ngược. |
| Liên kết, Wiki và ghi chú | Liên kết web được xuất theo cú pháp liên kết. Với Wiki nội bộ, giữ chữ hiển thị. Ghi chú và dấu chỗ dở chỉ xuất nếu tác giả chọn gói có ngữ cảnh. | Giữ chữ và liên kết web phù hợp. Tái tạo ID và neo bằng gói khôi phục dự án. |
| Ký hiệu và ấn ký | Giữ mã Unicode đã chèn. Khi hỗ trợ hình nội dòng, có thể dùng ảnh kèm tài nguyên trong gói có ảnh hoặc tên thay thế như `[Ấn ký của Watcher]` trong bản chữ. | Kiểm tra đúng mã, phân biệt `→` với `➡️`, và giữ selector ở ký tự có biến thể được Unicode đăng ký như `↔`. |

- **Dán.** P0 thử Word, web và văn bản thuần. Giữ cấu trúc đoạn, chữ nghiêng, danh sách và liên kết được phép. Loại dữ liệu nhúng ngoài mô hình tài liệu. P1 mở ma trận sang Google Docs, Notion, Scrivener và PDF. Giữ NBSP, gạch nối mềm và ký tự độ rộng bằng không có chủ ý. Dùng bản xem trước hoặc lệnh làm sạch có hoàn tác khi cần ghép dòng hoặc xóa các ký tự này. Chuyển đổi bảng mã cũ thuộc luồng nhập tệp.
- **Đối chiếu bản từ bên ngoài.** P1 nhập Markdown và DOCX thường thành bản riêng, hiển thị khác biệt để tác giả duyệt. Nếu DOCX có Track Changes, phát hiện và hướng dẫn đưa bản đã chấp nhận sửa đổi hoặc bản sạch vào luồng P1. Nhập giữ nguyên từng đề xuất sửa và nhập dự án Scrivener thuộc ED-21.
- **Ký tự tự vẽ.** Khi triển khai ED-18, dùng ID ổn định theo dự án kèm tài nguyên, tên/cách đọc và dạng chữ thay thế. Khi sao chép giữa dự án, chuyển tài nguyên và ánh xạ ID, xử lý trùng bằng cách giữ riêng hoặc ghép theo xác nhận. Nếu hỗ trợ font vùng Unicode dùng riêng, chỉ cấp mã ổn định trong bảng ánh xạ của dự án và mang theo font hoặc dạng thay thế. Tìm theo ID hoặc tên, đếm một đơn vị ký tự hiển thị và bỏ qua khi kiểm chính tả. Ca thử ký hiệu gồm mã gốc và cách hiển thị qua font hoặc ứng dụng đích.

## 5. Lưu bền, xung đột và neo

- **Xác nhận lưu.** Chỉ hiện **Đã lưu trên máy** khi phiên bản nội dung được xác nhận theo điểm ghi bền của kho dữ liệu có thẩm quyền. Nếu vừa gõ thêm trong lúc ghi, phiên bản mới vẫn ở trạng thái chờ. Chốt cách ghi bền và khôi phục xuyên qua ranh giới SQLite/tệp theo hợp đồng lưu trữ. Nếu SQLite chỉ là chỉ mục dựng lại được, tiêu chí phục hồi là dựng được chỉ mục từ dữ liệu đã ghi bền. Git là trạng thái đồng bộ riêng.
- **Lỗi ghi.** Giữ bản đang sửa trong bộ nhớ, hiện lỗi và cho thử lại. Có lối **Xuất bản sao khẩn cấp** đến đường dẫn khác hoặc sao chép bản chữ khi không thể ghi. Khi tác giả đóng cửa sổ qua luồng bình thường trong lúc còn lỗi ghi, hiện lựa chọn thử lại hoặc lấy bản sao trước khi đóng. Thử riêng đầy ổ, tệp bị khóa, đường dẫn quá dài đối với môi trường thử, lỗi quyền và lỗi khóa tạm mô phỏng tình huống phần mềm bên ngoài đang quét tệp.
- **Xung đột.** Trong app, cửa sổ thứ hai chuyển đến cửa sổ đang giữ quyền ghi hoặc mở chỉ đọc. So phiên bản gốc khi nhận thay đổi bên ngoài và trước khi ghi. Nếu bản trong app chưa đổi, cho tải lại bản ngoài. Nếu cả hai phía đã sửa, bảo toàn từng bản phát hiện được và cho tác giả xem khác biệt, lưu bản sao hoặc chọn cách xử lý. Kiểm thử cả thay đổi sát thời điểm ghi. Với kho dữ liệu không cung cấp ghi có điều kiện hoặc khóa chung với chương trình ngoài, ghi rõ giới hạn và kiểm tra đường phục hồi từ bản trước.
- **Neo theo bản thảo.** Cho bôi đen để tạo liên kết Wiki, ghi chú hoặc đánh dấu chỗ dở. Giữ vùng đích qua chèn, tách, gộp, di chuyển, dán đè và Undo. Khi vùng bị xóa hoặc có nhiều vị trí phù hợp, giữ trích dẫn và hiển thị trạng thái chờ tác giả gắn lại.
- **Lịch sử và thao tác nhiều chương.** Snapshot chương P1 có tên, thời điểm, bản so sánh và thao tác khôi phục thành phiên bản mới. Tìm/thay toàn dự án P1 cần xem trước, bỏ chọn từng kết quả, bỏ qua bản đã sửa kể từ khi xem trước, tạo snapshot cho các tài liệu bị ảnh hưởng và báo kết quả từng tệp khi một lượt áp dụng chỉ thành công một phần. Thay chữ trong bản thảo và đổi tên mục Wiki là hai thao tác tác giả chủ động chọn.
- **Tương thích và phục hồi dự án.** Duy trì định dạng nguồn có phiên bản. Với phần tử chưa hỗ trợ, giữ nguyên dữ liệu khi có thể hoặc mở chỉ đọc. Khôi phục vào thư viện trống và kiểm tra ID, liên kết, ấn ký và tệp đính kèm. Chỉ dọn tài nguyên sau khi xét tham chiếu từ các phiên bản còn được giữ.

## 6. Dữ liệu thử, ma trận máy và tiêu chí đạt

Các con số dưới đây là cấu hình thử đề xuất. Dùng dữ liệu thử tổng hợp và chọn thêm một chương truyện tiếng Việt thật để nghiệm thu. Ghi phiên bản hệ điều hành, phần cứng, ổ đĩa, Electron/Chromium, bộ gõ và cấu hình của nó cùng kết quả.

| Mẫu | Dữ liệu |
|---|---|
| A · Mẫu kiểm tra đúng sai | Chương ngắn có 2 cảnh, 1 mục danh sách trống, 2 liên kết Wiki, 1 ghi chú, 1 dấu chỗ dở. Có `Ren`, `Rena`, `Benny`, `Ấ Ể Ỗ`, hai cách đặt dấu trong `hòa` / `hoà` và dạng tổ hợp `hòa`. Thêm đoạn mở bằng `- `, dấu `***` theo nghĩa đen, `#`, `_`, `*`, `✦`, `→`, `➡️` và mẫu ấn ký có tên thay thế. Thêm bản đếm tối giản với tiêu đề “Chương thử”, thân “Ren đi.” và “Benny về.”. Thân có 16 ký tự gồm khoảng trắng khi bỏ ngắt đoạn cấu trúc, và 4 mục đếm theo quy tắc tiếng đề xuất, gồm cả tên riêng Latin trong mẫu. |
| B · Chương làm việc thật | Mục tiêu khoảng 20.000 ký tự, 60–100 đoạn, 5 cảnh và 50 vùng có đánh dấu. Có một tệp Word, một bản Markdown và dữ liệu sao chép từ web cùng nội dung chính, với kết quả mong đợi ghi theo từng nguồn. |
| C · Ca đo tải | Một lần dán hoặc nhập khoảng 100.000 ký tự, một chương với 500 vùng đánh dấu và một thư viện thử 10.000 tài liệu. Chạy riêng từng tải để quy nguyên nhân. |
| D · Chữ hỗn hợp | Chồng dấu tiếng Việt, Hán tự, pinyin có dấu và trang phóng chữ. Nếu phát hành RTL, thêm đoạn RTL trộn số, dấu ngoặc và tên Latin. |

| Môi trường | Bộ gõ và phạm vi thử |
|---|---|
| Windows · máy cơ sở 8 GB RAM, SSD theo cấu hình mục tiêu | UniKey, EVKey và OpenKey nếu có bản tương thích để thử. Lập cặp Telex/VNI theo khả năng thực tế của từng bộ gõ. Ghi rõ bộ gõ có sẵn của Windows nếu nằm trong phạm vi hỗ trợ. |
| Windows · 16 GB RAM, cùng bản app | Chạy lại ca chuẩn và ca tải để so sánh. Thử lỗi I/O, hai cửa sổ và thay đổi tệp bên ngoài. |
| macOS · khi nằm trong phạm vi hỗ trợ | Bàn phím tiếng Việt tích hợp, Telex/VNI nếu có trên bản hệ điều hành mục tiêu. Thử VoiceOver ở đợt tiếp cận. |
| Linux · khi nằm trong phạm vi hỗ trợ | IBus và Fcitx, từng engine tiếng Việt tương thích. Ghi X11/Wayland và kiểu gõ thực tế. |
| Bộ gõ có danh sách ứng viên | Khi phát hành ngôn ngữ tương ứng, thử tiếng Nhật/Trung và điều hướng danh sách ứng viên cùng hộp gợi ý của Altair. |

| Ca | Kết quả cần đạt |
|---|---|
| KT-01 · Gõ và quay lại | Đổi focus, mở Wiki rồi quay lại, và khởi động lại. Con trỏ, vùng cuộn và vùng chọn trở lại đúng ngữ cảnh theo từng tình huống. `Enter` ở mục có nội dung tạo mục mới, mục trống thoát danh sách. `Backspace` cạnh dấu phân cảnh giữ ranh giới cho đến khi tác giả chọn xóa cảnh hoặc dấu phân cảnh. |
| KT-02 · IME, Undo và gợi ý | Kết quả nhập khớp văn bản mong đợi khi thêm dấu, sửa giữa từ, gõ đè và đang mở gợi ý. Undo khôi phục thao tác logic đã gom. Không chiếm phím chọn ứng viên. Lưu và bộ đếm phản ánh nội dung đã ổn định. Lặp với cả kiểu sự kiện ghép chữ và kiểu xóa/chèn quan sát được. |
| KT-03 · Dán | Đoạn, chữ nghiêng, danh sách và ký tự có ý nghĩa khớp kết quả ghi trước cho từng nguồn. Dán thuần cho ra đúng chữ. Một lần Undo khôi phục cả lượt dán. |
| KT-04 · Tìm/thay | `Ren` nguyên từ bỏ qua `Rena`. NFC khớp hai dạng tương đương cùng vị trí đặt dấu. Tùy chọn biến thể mở rộng sang cách đặt dấu khác và hiển thị đúng đoạn gốc. Xem trước rồi thay, một Undo khôi phục cả lượt trong chương. |
| KT-05 · Đếm | Mẫu đếm nhỏ đạt 16 ký tự và 4 đơn vị theo quy tắc đã ghi. Ký tự tổ hợp đếm theo cụm. Tách tiêu đề chương, dấu cảnh, ghi chú và phần trống do cấu trúc tạo ra. Số trong editor và số tính lại từ cùng nội dung, ngôn ngữ và phiên bản quy tắc khớp nhau. |
| KT-06 · Neo | Sau tách, gộp, chuyển và Undo, liên kết tới đúng vùng. Nếu dán đè hoặc xóa làm mất vùng, giữ trích dẫn và trạng thái cần gắn lại. Bản sao có hai câu giống nhau chờ tác giả xác nhận nếu vị trí mơ hồ. |
| KT-07 · Xuất và đọc lại | Bộ phân tích đọc lời thoại như đoạn văn, dấu phân cảnh như dấu phân cách và các dấu cú pháp được thoát như chữ thường. Kiểm tra kiểu đậm/nghiêng, phạm vi xuất, ký hiệu, và báo các định dạng bị giảm. Ghim, chèn, sao chép và tìm ký hiệu bằng đúng chuỗi đã lưu. |
| KT-08 · Ngắt có kiểm soát | Gắn điểm ngắt trước ghi, sau ghi tạm, sau từng bước giữa các kho, ngay trước và ngay sau xác nhận ghi bền. Chạy tự động, đề xuất tối thiểu 20 lượt mỗi điểm và phương án, bắt đầu lại từ dữ liệu biết trước. Sau khởi động lại, thu được bản nhất quán theo hợp đồng. Bản đã báo lưu tồn tại trong phạm vi bảo đảm. Chạy riêng ca tắt tiến trình và ca mất nguồn/treo hệ thống bằng harness hoặc môi trường thử có mô phỏng tương đương, ghi nhận nếu còn thiếu ca mất nguồn thực. |
| KT-09 · Lỗi ghi và xung đột | Khi ghi lỗi, giữ nội dung trong phiên, cho thử lại và lấy bản sao khẩn cấp. Hai cửa sổ áp dụng một quyền ghi. Sửa tệp ngoài khi app có thay đổi giữ được các bản phát hiện, nêu rõ trạng thái và cho tác giả xử lý. |
| KT-10 · Bản sửa và lịch sử | Nhập bản ngoài giữ bản hiện tại. So sánh với snapshot và khôi phục thành phiên bản mới. Thay toàn dự án cho xem trước, giữ kết quả khi thất bại một phần và phục hồi phần đã áp dụng. Ca khôi phục toàn dự án kiểm tra ID, neo, tài nguyên và tài liệu có phần tử đời mới. |
| KT-11 · Tiếp cận và hiển thị | Viết, chọn, định dạng, chuyển khung và quay lại bằng bàn phím, với focus nhìn thấy. Trình đọc màn hình đọc được vùng soạn thảo và trạng thái thiết yếu. Thử mức phóng 200% trong đợt P1, rà Ấ/Ể/Ỗ, Hán tự và pinyin ở giãn dòng nhỏ nhất được hỗ trợ. Với RTL, kiểm tra dấu, vùng chọn, hướng con trỏ và xuất. |
| KT-12 · Hiệu năng | Đo độ trễ từ phím đến hiển thị, thời gian dán, tra cứu và xác nhận lưu. Ghi phân vị 95 và giá trị lớn nhất theo mẫu A–C, bật/tắt đánh dấu và việc nền. Chốt ngưỡng trước nghiệm thu trên máy cơ sở và ghi rõ kết quả nào còn mở nếu chưa có ngưỡng. |

## 7. Liên kết chỉ số chờ đối chiếu

Các mã dưới đây lấy từ góp ý rà soát. Bảng ghi vị trí cần đối chiếu khi có bản hiện hành của danh mục chỉ số. Phạm vi, định nghĩa sự kiện và cách tính cần xác nhận ở nguồn trước khi gắn mã chính thức.

| Mã chỉ số ứng viên | Yêu cầu Altair | Nội dung xác nhận |
|---|---|---|
| TG-06, TG-07 | ED-01, ED-07, ED-08 | Cách tính khi một thao tác của bộ gõ sinh nhiều lần sửa và khi tác giả hoàn tác. |
| TG-10 | ED-08 | Đơn vị đếm, phần nội dung được tính, ngôn ngữ và phiên bản quy tắc. |
| DL-03, DL-09 | ED-04, ED-05, ED-19 | Sự kiện nào tương ứng với lưu thành công, ghi bền và phục hồi. |
| DL-10 | ED-13, ED-14 | Snapshot, thời điểm tạo và hoạt động phục hồi trong hay ngoài phạm vi chỉ số. |
| TT-12 | ED-06, ED-09, ED-14 | Chọn đúng yêu cầu liên quan sau khi đọc định nghĩa chỉ số. |
| HP-07 | ED-16 | Phạm vi bàn phím, trình đọc màn hình hoặc phóng chữ mà chỉ số bao phủ. |

## Nguồn kỹ thuật

- Cú pháp lời thoại, dấu phân cảnh, ngắt dòng và quy tắc thoát ký tự. [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/)
- Phần mở rộng gạch ngang. [GitHub Flavored Markdown](https://github.github.com/gfm/#strikethrough-extension-)
- Chuẩn hóa Unicode và phân đoạn. [UAX #15](https://www.unicode.org/reports/tr15/) · [UAX #29](https://www.unicode.org/reports/tr29/) · [MDN về ranh giới từ JavaScript](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Regular_expressions/Word_boundary_assertion)
- Sự kiện nhập văn bản, đang ở trạng thái Working Draft. Ca thực địa UniKey cần thử lại trên môi trường Altair. [W3C Input Events Level 2](https://www.w3.org/TR/input-events-2/) · [Báo cáo VS Code #239559](https://github.com/microsoft/vscode/issues/239559)
- Phân biệt ghi bền qua lỗi tiến trình và mất nguồn theo các cấu hình SQLite. [SQLite PRAGMA synchronous](https://www.sqlite.org/pragma.html#pragma_synchronous)
- Tiếp cận trên phần mềm desktop. [W3C WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/)
- Neo đoạn trích và vị trí. [W3C Web Annotation Data Model](https://www.w3.org/TR/annotation-model/)
- Ký tự dùng riêng và biến thể hiển thị. [Unicode Private-Use FAQ](https://www.unicode.org/faq/private_use.html) · [Unicode Emoji Variation Sequences](https://www.unicode.org/Public/UCD/latest/ucd/emoji/emoji-variation-sequences.txt)
