# Lilikan Writing Studio — Tổng hợp yêu cầu soạn thảo

[Mục lục và định hướng](Lilikan-00-Muc-luc-va-dinh-huong.md) · [Đa ngôn ngữ](Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) · [Chỉ số và hiệu năng](Lilikan-05-Chi-so-su-dung-va-hieu-nang.md)

**Ngày hợp nhất** 17/11/2026  
**Phạm vi** Soạn thảo desktop, lưu ngoại tuyến, Wiki đối chiếu, kiểm thử đa ngôn ngữ và trao đổi chương.  
**Trạng thái** Đặc tả đề xuất. Mã ED và KT-ED dùng để theo dõi trong tài liệu này. Trạng thái triển khai cần đối chiếu với repo.

## 1. Phạm vi và ưu tiên

Writing Studio cụ thể hóa lời hứa **Mở Lilikan là có thể viết ngay**. Hai đường vào là mở lại bản thảo đúng chỗ hoặc bắt đầu một bản thảo mới. Sau khi vào vùng viết, tác giả có thể lưu cục bộ, xuất chương và tra nguồn theo phạm vi phiên bản. Mặc định dùng một khung viết có tab; khung phụ là Nâng cao. Khi tính năng tương ứng khả dụng, mở Chương, Wiki và Ý tưởng ngay từ danh sách nguồn, với [Duyệt nhanh và Quay lại](Lilikan-16-Ban-do-trang-va-dieu-huong.md#duyet-nhanh-trong-soan-thao). Bản đầu đề xuất giao diện Việt–Anh, kiểm thử kỹ luồng viết tiếng Việt và hỗ trợ bản thảo Anh. Bộ mẫu 10 ngôn ngữ dùng để kiểm tra khả năng bảo toàn và xử lý văn bản trong phạm vi tính năng được phát hành. Mức hỗ trợ công bố theo khả năng đã nghiệm thu của từng ngôn ngữ.

| Mức | Cách áp dụng |
|---|---|
| **P0 · Luồng soạn thảo cơ bản** | Gõ và sửa, định dạng, tìm–thay trong chương, lưu và phục hồi bản thảo, không gian viết, xuất Markdown UTF-8 và đo hiệu năng trên máy mục tiêu. |
| **P0 · Trước beta với thư viện thật** | Nghiệm thu phục hồi gói dự án theo ED-12 và [kế hoạch 13](Lilikan-13-Ke-hoach-phat-trien.md). |
| **P1 · Mở rộng theo luồng sử dụng** | Gắn và phục hồi neo Wiki theo đoạn, kiểm tra ngôn ngữ nâng cao, đối chiếu bản dịch và định dạng trao đổi bổ sung. |
| **Theo đợt ngôn ngữ** | Ruby, cách đọc, dàn chữ dọc, tra cứu giản–phồn, phân tích hình thái, kiểu đánh số bản địa và đọc thành tiếng sau khi có ca sử dụng và môi trường kiểm thử phù hợp. |

Trong bảng yêu cầu, **Đề xuất** là hành vi có thể đưa vào đặc tả. **Mở** là hạng mục còn quyết định dữ liệu hoặc phạm vi. Với tính năng P1 được đưa vào luồng phát hành sớm, tiêu chí toàn vẹn liên quan cũng áp dụng từ lần phát hành đó.

## 2. Danh mục yêu cầu Writing Studio

| Mã | Yêu cầu | Ưu tiên | Trạng thái | Hành vi và tiêu chí đạt |
|---|---|---|---|---|
| **ED-01** | Nhập, sửa và bàn phím | P0 | Đề xuất | Chèn, xóa, gõ đè, chọn bằng chuột và bàn phím. **Enter** ở cuối mục danh sách tạo mục tiếp theo, tại mục trống thoát danh sách. Chốt hành vi **Backspace** cạnh dấu phân cảnh và chuyển focus giữa vùng viết, thanh công cụ và khung đối chiếu. Thử Telex/VNI và IME Nhật–Hàn–Trung. Enter, mũi tên và Escape phục vụ đúng bộ gõ trong lúc chọn chữ. Thử phím AltGr và phím tắt theo nền tảng. [S01] |
| **ED-02** | Định dạng và cấu trúc văn bản | P0 | Đề xuất | Đậm, nghiêng, gạch chân, gạch ngang, xóa định dạng, tiêu đề, danh sách, trích dẫn và dấu phân cảnh. Thanh nổi tác động đúng vùng chọn. Mẫu có **Đậm · Nghiêng · Ngoặc** và các lệnh **Ghi chú · Wiki · Cảnh** theo khả năng đang bật. [Đặc tả P04](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#thanh-định-dạng-thanh-nổi-tìmthay) Phân biệt đoạn mới, xuống dòng chủ ý trong đoạn và dòng tự xuống do khung. Đổi cỡ chữ, chiều rộng hoặc chế độ hai trang vẫn giữ cấu trúc thơ, thư và lời thoại. [S02] |
| **ED-03** | Clipboard, ký tự Unicode và hoàn tác | P0 | Đề xuất | Cắt, sao chép, dán thuần và dán giữ định dạng cơ bản như chữ nghiêng, danh sách, liên kết và ranh giới đoạn. Lọc mã nhúng và định dạng ngoài phạm vi. Giữ dấu tổ hợp, khoảng trắng không ngắt, ZWJ và dấu định hướng có tác dụng. Hoàn tác và làm lại theo nhóm thao tác, kể cả tác vụ dán hoặc thay hàng loạt. Với PDF, thử xuống dòng giữa câu, gạch nối cuối dòng, thơ và lời thoại. Nếu triển khai ghép dòng, cho xem trước và hoàn tác. [S03] [S12] [S13] |
| **ED-04** | Tìm, thay và sắp xếp | P0 cơ bản · P1 gần đúng | Đề xuất | Tìm, chuyển kết quả, thay một hoặc tất cả trong chương. Dùng khóa so sánh phù hợp và ánh xạ kết quả về đúng vùng ký tự gốc. Tìm không dấu, xử lý **d/đ**, kana, cách đọc và giản–phồn dùng quy tắc riêng. Với thay tất cả qua khớp gần đúng, cho xem trước và hoàn tác cả lượt. Sắp xếp Wiki theo locale đã chọn, còn thứ tự chương lấy từ cấu trúc tác phẩm. [S04] |
| **ED-05** | Lưu, tiếp tục và phục hồi nháp | P0 | Mở | Tự lưu cục bộ, thể hiện đang ghi, đã lưu và lỗi ghi. Hiển thị riêng trạng thái lưu máy và đồng bộ. Khi viết tiếp, mở đúng Doc/bản làm việc và phục hồi vị trí hợp lệ. Nếu tác giả xác nhận đổi bản chính, điểm Viết tiếp của Doc chuyển sang bản vừa chọn. Khi lỗi giữa các bước ghi, mở được bản hoàn chỉnh gần nhất theo hợp đồng lưu. Chốt thứ tự ghi, điểm xác nhận lưu và cách phục hồi với mô hình SQLite kết hợp tệp tài liệu. |
| **ED-06** | Không gian viết và đọc lại | P0 viết · P1 chỉ đọc | Đề xuất | Chỉnh phông, cỡ chữ, giãn dòng và chiều rộng vùng viết qua thiết lập hiển thị, giữ nguyên văn bản. Đổi Bình thường / Đơn giản / Tập trung 1 / Tập trung 2 giữ Doc, revision, con trỏ hoặc vùng chọn và vị trí cuộn. Kiểm từng chế độ. Lưu, trạng thái lỗi và lối thoát Tập trung vẫn truy cập được. Điều hướng theo tiêu đề/cảnh. Chỉ đọc giữ tìm, điều hướng và chỗ đọc khi trở về chế độ viết. Thử mở Wiki hoặc tài liệu bên cạnh khi bật khung phụ. Có thể dùng lại luồng đọc cho mobile companion khi triển khai. |
| **ED-07** | Xuất và trao đổi chương | P0 Markdown · P1 định dạng thêm | Đề xuất | Sao chép toàn chương và xuất Markdown UTF-8. Xác định cách biểu diễn dấu phân cảnh, liên kết Wiki, gạch chân/gạch ngang và ký hiệu trong trình đọc đích. DOCX đi cùng luồng Word của biên tập viên. Khi có HTML/EPUB, giữ ngôn ngữ cấp chương và đoạn theo định dạng. Khi có PDF, thử tìm, bôi chọn và sao chép ngoài kiểm tra trực quan. [S02] [S05] [S14] |
| **ED-08** | Mô hình tài liệu và nâng cấp | P0 cho định dạng lưu | Mở | Xác định dữ liệu nguồn, biểu diễn editor và bản xuất. Giữ chuỗi Unicode tác giả nhập. Dùng cụm ký tự để đếm ký tự và kiểm tra con trỏ/xóa, dùng NFC khi cần so sánh. Giới hạn phép chuẩn hóa tương thích vào khóa so sánh cần quy đổi. Thử phần tử mới với phiên bản app cũ. Nếu app cũ chưa thể ghi an toàn, mở chỉ đọc và giữ được nội dung. [S06] [S15] |
| **ED-09** | Wiki và neo vào bản thảo | P1 hoặc cùng tính năng đánh dấu | Đề xuất | Thử chèn trước đoạn, đổi vị trí, nhân đôi hoặc xóa nội dung có ghi chú. Dựa vào mốc đoạn nếu có, trích dẫn và văn cảnh liền kề. Khi mơ hồ, giữ chú thích và hiện **Cần gắn lại**. Hỗ trợ tên gốc, bí danh, cách đọc và tên hiển thị đã duyệt. Tra cứu gần đúng có thể đưa ra ứng viên để tác giả xác nhận. [S07] |
| **ED-10** | Ngôn ngữ, bộ đếm và biên tập | P0 cơ bản · P1 phân tích | Đề xuất | Tách ngôn ngữ giao diện, tài liệu và vùng hiển thị ngày/số. Cho khai báo đoạn xen ngôn ngữ khi cần. Mỗi khung theo ngôn ngữ tài liệu. Đơn vị **tiếng**, **từ**, **ký tự** phải nhìn thấy và lưu cùng quy tắc tính cho lịch sử. Giữ đoạn tác giả tạo làm mốc phân tích. Chính tả, từ lặp, Smart Quotes và khoảng trắng tự chèn theo từng tài liệu với danh sách từ riêng và tùy chọn tắt. Thử phông theo hệ chữ, nhãn dài, trình đọc và câu có hướng chữ khác theo [04 · Phông chữ](Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md#phong-chu). [S06] [S08] |
| **ED-11** | Đối chiếu bản dịch và gói bối cảnh | P1 | Đề xuất | Gắn bản gốc và bản dịch theo chương/cảnh, theo dõi phiên bản gốc tại lần rà. Khi nguồn đổi, hiện đúng phần thay đổi và **Cần rà**. Cho người dịch tách/gộp đoạn linh hoạt. Gói hỗ trợ có thể kèm tên, thuật ngữ, đoạn lân cận, ai nói với ai và phạm vi tiết lộ tại chương, do tác giả chọn. [S09] [S19] |
| **ED-12** | Phục hồi toàn dự án | P0 trước beta với thư viện thật | Chờ nghiệm thu | Thử phục hồi vào thư viện trống. Giữ ID tài liệu, liên kết và tài nguyên đính kèm. Khi dọn tài nguyên, tính cả bản có thể phục hồi đang tham chiếu. Tách ca này khỏi phục hồi một nháp sau sự cố của ED-05. |
| **ED-13** | Hiệu năng và đánh giá lõi editor | P0 đo và so sánh | Mở | Dùng cùng bản thảo để so sánh các phương án editor. Đo độ trễ gõ, cuộn, dán/nhập, tìm kết quả đầu tiên và tìm toàn thư viện. Chạy với nhiều đánh dấu, hai trang, hai tài liệu và lúc tự lưu/lập chỉ mục hoạt động. Đo riêng quét toàn thư viện. Nếu áp dụng virtualization, nghiệm thu tìm qua vùng ngoài màn hình, bôi chọn xuyên trang, con trỏ và khả năng tiếp cận. [S10] |
| **ED-14** | Chèn ký hiệu và ký tự tự tạo | P0 ký hiệu Unicode · P1 mở rộng | Đề xuất | Chèn và ghim ký hiệu thường dùng như **✦**, **…**, **→**. Tìm, sao chép, xuất được cùng chương. Mã gõ tắt như **:sao:** có thể chèn ký hiệu, **:canh:** chèn phần tử dấu phân cảnh có thể điều hướng. Tác giả xác nhận và hoàn tác được. Với ấn ký tự vẽ, lưu hình, tên/cách đọc và dạng thay thế như **[Ấn ký của Watcher]**. Thao tác với ấn ký như một đơn vị. Font riêng là hướng mở rộng khi cần cả bảng chữ. [S11] |

### Quy tắc phân định khi triển khai

- **Toàn vẹn Unicode.** Nội dung lưu và khóa dùng để tìm cần được đối chiếu bằng ca riêng. Với **ếX** dạng tổ hợp, sau NFC chỉ số của **X** dịch từ 3 về 1, tính từ 0. Lệnh thay phải dùng vùng gốc. NFKC có thể đổi **Ａ１** thành **A1** và đổi khoảng trắng hẹp không ngắt dòng thành khoảng trắng thông thường. Quy tắc hệ thống tệp macOS cần kiểm thử ở đường dẫn Git. [S04] [S06] [S15] [S16]
- **Bộ gõ và bảng mã cũ.** Telex/VNI là luồng nhập hiện đại. TCVN3 và VNI-Windows là trường hợp nhập dữ liệu cũ, cần chọn bảng mã, xem trước và thử lại mẫu trước khi đưa vào bản thảo. [S13]
- **Thống kê và thực thể.** Bộ đếm tiếng Việt có thể hiện **Số tiếng** khi quy tắc đếm theo tiếng. Bộ phân tích cụm cần kiểm tra cách tách từ hư cấu riêng. Báo số bỏ sót và số liên kết nhầm khi dùng Wiki, kể cả với tên **Hope** trùng từ thường.
- **Dàn trang và môi trường chạy.** Khoảng trắng, dấu câu và cách nhấn theo quy ước biên tập. Chọn theo tài liệu hoặc phần bôi chọn khi thêm tự động hóa. Kiểm tra cụ thể **U+00A0**, **U+202F**, hình dạng chữ Hán theo phông và khả năng kiểm tra chính tả ngoại tuyến của từng hệ điều hành. [S08] [S17] [S18]
- **Phiên bản và trạng thái dịch.** Chỉ rõ lần đọc hoặc rà dựa trên bản nào. Nếu sửa nguồn, bản dịch vẫn có bản ghi riêng. Người biên tập xem vùng thay đổi rồi xác nhận bản dịch còn phù hợp hoặc chỉnh tiếp.

Phạm vi bản Windows dùng một khung. Các ca thử hai trang, nhiều khung và đối chiếu được chạy khi mô-đun tương ứng bật. Phục hồi dự án trước khi dùng với bản thảo thật dùng gói theo Truyện hoặc mục Thư viện. Kiểm hợp đồng ghi bền, tài nguyên và FTS theo [thiết kế lưu trữ 17](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Phạm vi phát hành chưa chia; xem [kế hoạch 13](Lilikan-13-Ke-hoach-phat-trien.md).

## 3. Ma trận dữ liệu thử cho editor

Mỗi hàng là tập dữ liệu thử. Kiểm tra khả năng gõ, hiển thị, chọn, lưu, mở, tìm và xuất theo phạm vi hiện có. Các tính năng đặc thù chỉ nghiệm thu ở đợt có hỗ trợ tương ứng. Dùng mã BCP 47. **es-419** là lựa chọn Mỹ Latinh cho giao diện, còn định dạng vùng hoặc từ điển có thể theo nước. [S08]

| Ngôn ngữ | Mẫu trọng tâm |
|---|---|
| **Việt · vi-VN** | Telex/VNI giữa câu, dấu chồng dựng sẵn và tổ hợp, **d/đ**, tên nhiều tiếng như **Cây Thông Thiên**, **TS.** trong câu, đơn vị tiếng/từ và đổi xưng hô theo cảnh. |
| **Anh · en-US, en-GB** | **color/colour**, kiểu ngoặc theo quy ước, **Dr.**, **don’t**, **re-enter**, và **Hope** trong lời gọi nhân vật lẫn nghĩa thông thường. |
| **Tây Ban Nha · es-419** | **ñ**, **¿…?**, **¡…!**, dòng thoại **—¿Quién llegó?**, **tú/vos** và dạng chia động từ thể hiện giọng vùng. |
| **Bồ Đào Nha Brazil · pt-BR** | **ação**, **pôr**, **micro-ondas**, dấu travessão trong lời thoại và **tu/você** theo nhân vật. |
| **Indonesia · id-ID** | **anak-anak**, **berjalan-jalan**, **di rumah/ditulis** và đoạn xen tiếng Anh. Đo cảnh báo sai với từ lặp hợp lệ. |
| **Pháp · fr-FR** | **l’homme**, **œ**, **« … »** và khoảng trắng không ngắt ở khung hẹp. Khi thêm fr-CA, thử quy ước vùng riêng. |
| **Đức · de-DE** | **Straße/Strasse**, **ß/ẞ**, từ ghép dài và tìm thành phần của từ ghép. Giữ nguyên tên và trích dẫn khi sử dụng chức năng tìm tương đương. |
| **Nhật · ja-JP** | IME chọn đồng âm, toàn/nửa chiều rộng, kinsoku, ruby và cách đọc do tác giả đặt. Với bản dọc, thêm số ngắn, chữ Latin, thứ tự cột và bản xuất phù hợp đích. |
| **Hàn · ko-KR** | Hangul đang ghép, chữ đã chốt, khoảng trắng **eojeol**, tiểu từ, kính ngữ và đếm ký tự theo hai cách tính khoảng trắng. |
| **Trung giản thể · zh-Hans** | IME Pinyin, dấu câu vùng, cụm viết liền, tên hư cấu trùng từ thường và chữ giản/phồn trong cùng chương. Nếu chuyển đổi, thử **发** theo nghĩa của **發/髮**. |

## 4. Ca nghiệm thu và cách đọc kết quả

**Kiểm chứng lời hứa mở app.** Thử hai tình huống bổ sung trước các ca KT-ED. Với bản thảo dở, mở lại và gõ được ngay tại vị trí đã lưu hợp lệ. Với ý tưởng mới, vào vùng viết và nhập được dòng đầu, rồi lưu một nháp độc lập mà có thể tổ chức sau. Ghi số thao tác và thời điểm gõ đầu tiên. Đây là tiêu chí bổ sung đề xuất từ cuộc trao đổi về định hướng Lilikan.

Bắt đầu bằng **một chương Việt thật**. Mở đúng chỗ đang viết → gõ Telex/VNI → mở Wiki bên cạnh → dán đoạn có chữ nghiêng → dời đoạn đã gắn ghi chú → thay tên riêng rồi hoàn tác → buộc đóng lúc ghi → mở lại → xuất và mở chương bằng công cụ đích. Một ca đạt cần có kết quả quan sát ở từng bước. Các kích thước dưới đây là mẫu đề xuất để lặp lại phép thử.

| Ca và liên kết | Dữ liệu và thao tác | Tiêu chí đạt |
|---|---|---|
| **KT-ED-01 · Gõ và cấu trúc** · ED-01, ED-02, ED-06 | Chương Việt khoảng 2.000 tiếng có danh sách, trích dẫn, dấu phân cảnh và chỗ văn bản chưa lưu. Sửa giữa câu, gõ đè vùng chọn, thoát danh sách, đổi Thường/Tập trung. Thử mở khung bên khi khả dụng. Chạy thêm IME Nhật/Hàn/Trung trên các hệ điều hành hỗ trợ. | Phím tới đúng tác vụ của app hoặc bộ gõ. Cấu trúc và ký tự sau khi chốt khớp nội dung mong đợi. Đổi chế độ giữ revision, vị trí cuộn, con trỏ hoặc vùng chọn. |
| **KT-ED-02 · Dán, tìm–thay và hoàn tác** · ED-03, ED-04, ED-08 | Dán đoạn Word có chữ nghiêng, liên kết, danh sách, emoji ghép và **ế** tổ hợp. Thêm mẫu PDF có gạch cuối dòng và thơ. Tìm/thay một lần, thay hàng loạt, hoàn tác và mở lại. | Ranh giới đoạn và định dạng trong phạm vi được giữ. Đúng vùng gốc được tô sáng và thay. Hoàn tác khôi phục được lượt sửa. Giá trị ký tự để so sánh trước/sau được ghi trong dữ liệu thử. |
| **KT-ED-03 · Phục hồi khi lỗi ghi** · ED-05, ED-08 | Tạo bản A đã được xác nhận lưu và bản B đang sửa. Tiêm lỗi trước/sau commit nghiệp vụ và trước/sau commit FTS riêng. Tạo tình huống mất quyền ghi, đầy ổ và tài nguyên bắt buộc chưa sẵn sàng. | Các mốc chưa xác nhận mở bản hoàn chỉnh theo hợp đồng đã chốt, có thể là A hoặc B. Mốc đã xác nhận phải đọc được B. Tệp, metadata và chỉ mục phục hồi nhất quán hoặc chỉ mục có thể dựng lại theo hợp đồng. |
| **KT-ED-04 · Neo Wiki và bản dịch** · ED-09, ED-11 | Hai lần xuất hiện **Mercy**, một tên **Hope** dùng theo nghĩa thường, hai cảnh bản Việt và bản Anh có thay đổi xưng hô. Chèn trước, dời, nhân đôi, xóa một đoạn rồi chỉnh nguồn sau lần rà. | Đến đúng neo hoặc hiện **Cần gắn lại**. Bản dịch mở đúng vùng nguồn đã đổi. Gói xuất cho người nhận biết người nói, người nghe và bối cảnh trong giới hạn tác giả chọn. |
| **KT-ED-05 · Đọc lại và xuất** · ED-02, ED-06, ED-07, ED-10, ED-14 | Chương có thơ, thư xen ngôn ngữ, dấu phân cảnh, ký hiệu và tên có dấu. Chỉnh phông và độ rộng vùng đọc, xuất Markdown rồi mở lại. Thử bố cục hai trang, Word, PDF hoặc EPUB khi luồng tương ứng được triển khai. | Phân cảnh và xuống dòng chủ ý còn đọc được. Phương án biểu diễn thay thế hiển thị như đã định. Mục hỗ trợ PDF tìm và sao chép được mẫu chữ thử. HTML/EPUB có ngôn ngữ theo phạm vi hỗ trợ. |
| **KT-ED-06 · Phục hồi toàn dự án** · ED-08, ED-12 | Khôi phục vào thư viện trống một dự án có tài liệu, ID, liên kết Wiki và tài nguyên mà một bản cũ đang tham chiếu. | Mở đúng tài liệu và liên kết. Bản đang dùng và bản cũ còn khả năng khôi phục giữ đủ tài nguyên tương ứng. |
| **KT-ED-07 · Hiệu năng theo quy mô** · ED-13 | So sánh chương thường và chương dài khoảng 10.000 đơn vị đếm, có nhiều cảnh/đánh dấu và đoạn Đông Á. Ghi số đánh dấu và đơn vị đếm. Thử khi tự lưu, khi bật/tắt lập chỉ mục và khi tìm trong thư viện lớn. Thử khung hai tài liệu khi bật khung phụ. | Có số đo độ trễ theo từng tác vụ, tập dữ liệu, hệ điều hành, cấu hình máy, phiên bản bản dựng Lilikan và WebView2 trên bản Windows. Chốt ngưỡng sau khi đo đường cơ sở trên máy mục tiêu. |

**Tình trạng kiểm chứng.** [Hồ sơ đa ngôn ngữ](Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md) giữ kết quả thử chuỗi với Node và ICU. Các ca bộ gõ, ghi và phục hồi, neo Wiki, xuất bản thảo và hiệu năng trong bảng này còn cần chạy trên Writing Studio.

**Thứ tự triển khai kế tiếp đề xuất.** Chốt bàn phím theo ranh giới đoạn và cảnh. Chốt hợp đồng dán, lưu và xuất cho chữ nghiêng, phân cảnh, liên kết và ký hiệu. Sau đó chạy luồng chương Việt thật ở đầu mục này, ghi rõ ca nào đạt và ca nào còn mở.

## 5. Phạm vi gác lại

- **Ngoài phạm vi editor hiện tại.** Đồng biên tập thời gian thực và nhiều con trỏ, CRDT/OT cho sửa đồng thời, phân quyền từng đoạn, DLP, tích hợp Jira/Slack/Drive, chữ ký số, trích dẫn học thuật, khối mã tô cú pháp và widget bên thứ ba.
- **Xem xét khi có nhu cầu cụ thể.** Lệnh **/**, kéo thả từng đoạn như editor dạng khối, bảng gộp ô, dàn trang A4 chính xác, nhận dạng chữ viết tay và AI viết lại. Luồng góp ý có thể bắt đầu qua xuất chương và đối chiếu bản sửa.
- **Mở rộng ngôn ngữ hoặc định dạng theo đợt.** Ruby, viết dọc, cách đọc, chuyển giản–phồn, gợi ý hình thái, đọc thành tiếng và kiểu đánh số bản địa đi theo nhu cầu của đợt. Chọn công cụ đọc/biên tập đích và mẫu bản thảo trước khi nghiệm thu.

## 6. Đối chiếu yêu cầu và nguồn

| Mã trong chuyên đề đa ngôn ngữ | Điểm tích hợp trong đặc tả này |
|---|---|
| NN-01 · Unicode, lưu, Git | ED-05, ED-08 |
| NN-02 · Tìm, thay, sắp xếp | ED-04 |
| NN-03 · Nhập, phím tắt, tự lưu | ED-01, ED-05 |
| NN-04 · Clipboard, dữ liệu cũ | ED-03 |
| NN-05 · Dấu câu và kiểu chữ | ED-02, ED-10 |
| NN-06 · Đoạn và thống kê | ED-02, ED-10 |
| NN-07 · Neo và tên Wiki | ED-09 |
| NN-08 · Bản dịch và gói hỗ trợ | ED-11 |
| NN-09 · Ngôn ngữ, hướng chữ và giao diện | ED-06, ED-10 |
| NN-10 · Định dạng xuất | ED-07, ED-14 |
| NN-11 · Hiệu năng | ED-13 |

Tài liệu soạn thảo đính kèm là nền cho phạm vi editor, cấu trúc tài liệu và luồng nghiệm thu. Bản đó ghi nguồn tham khảo là *Văn bản đã dán (1)(20261117-031253).txt* cùng các trao đổi về Writing Studio. Nghiên cứu đầy đủ, kết quả Node chi tiết, thứ tự các đợt mở rộng thị trường và danh mục nguồn đa ngôn ngữ có trong [Lilikan-Ho-tro-da-ngon-ngu-2026-11-17.md](https://chatgpt.com/library?file_id=libfile_28fd717a6b2081918b4d7b45cf21ec72&account_id=personal).

- [S01] W3C Input Events Level 2.
- [S02] CommonMark, ngắt dòng và biểu diễn Markdown.
- [S03] W3C Clipboard API.
- [S04] ICU, tìm chuỗi theo collation.
- [S05] W3C EPUB 3.3.
- [S06] Unicode, phân đoạn văn bản.
- [S07] W3C Web Annotation Data Model.
- [S08] W3C, khai báo ngôn ngữ.
- [S09] Par3, nghiên cứu dịch văn học theo đoạn.
- [S10] Chrome, các cách trì hoãn dựng nội dung.
- [S11] Unicode, ký tự dùng riêng.
- [S12] Microsoft Word, lựa chọn định dạng khi dán.
- [S13] UniKey, bộ gõ và bảng mã.
- [S14] Adobe, ánh xạ Unicode trong PDF.
- [S15] Unicode, chuẩn hóa.
- [S16] Apple, hành vi tên tệp APFS và HFS+.
- [S17] Unicode, dạng chữ Hán theo ngôn ngữ.
- [S18] Electron, tham chiếu từ nghiên cứu nền tảng ban đầu.
- [S19] Nghiên cứu xưng hô Việt–Anh trong truyện ngắn.

[S01]: https://www.w3.org/TR/input-events-2/
[S02]: https://spec.commonmark.org/0.31.2/
[S03]: https://www.w3.org/TR/clipboard-apis/
[S04]: https://unicode-org.github.io/icu/userguide/collation/string-search.html
[S05]: https://www.w3.org/TR/epub-33/
[S06]: https://www.unicode.org/reports/tr29/
[S07]: https://www.w3.org/TR/annotation-model/
[S08]: https://www.w3.org/International/docs/bp-html-lang/
[S09]: https://aclanthology.org/2022.emnlp-main.672/
[S10]: https://developer.chrome.com/docs/modern-web-guidance/guides/performance/defer-rendering-heavy-content
[S11]: https://www.unicode.org/faq/private_use.html
[S12]: https://support.microsoft.com/en-us/word/control-the-formatting-when-you-paste-text
[S13]: https://www.unikey.org/en/
[S14]: https://github.com/adobe-type-tools/mapping-resources-pdf
[S15]: https://www.unicode.org/faq/normalization.html
[S16]: https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html
[S17]: https://www.unicode.org/faq/han_cjk.html
[S18]: https://www.electronjs.org/docs/latest/tutorial/spellchecker/
[S19]: https://jilc.vn/index.php/jilc/article/view/227
