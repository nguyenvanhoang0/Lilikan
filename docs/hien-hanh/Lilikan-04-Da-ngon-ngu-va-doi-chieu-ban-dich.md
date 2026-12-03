# Lilikan — Hỗ trợ đa ngôn ngữ

[Mục lục và định hướng](Lilikan-00-Muc-luc-va-dinh-huong.md) · [Yêu cầu editor và ca nghiệm thu](Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md) · [Danh mục nguồn](https://github.com/nguyenvanhoang0/Lilikan-doc/blob/main/nghien-cuu/Lilikan-08-Danh-muc-nguon-tham-khao.md)

**Ngày tổng hợp** 17/11/2026  
**Trạng thái** Đề xuất để rà soát. Mã yêu cầu, mức ưu tiên và thứ tự phát hành trong tài liệu là đề xuất.  
**Phạm vi** Giao diện, Writing Studio, Wiki, tìm kiếm, thống kê, đối chiếu bản dịch và xuất bản.

Điều kiện giao bản Windows theo [kế hoạch 13](Lilikan-13-Ke-hoach-phat-trien.md). Hồ sơ này giữ ma trận ngôn ngữ và ca thử. Đối chiếu nhiều khung, rà bản dịch và gói ngữ cảnh được kiểm khi mô-đun tương ứng bật. [09 · Ngôn ngữ và đối chiếu](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-07) · [16 · Điểm vào và phạm vi giao diện](Lilikan-16-Ban-do-trang-va-dieu-huong.md)

## 1. Lộ trình giao diện

**bản Windows dùng giao diện Việt–Anh và một khung viết.** Nghiệm thu nhập/gõ, dán, lưu, mở lại, tìm văn bản và xuất Markdown UTF-8 với nội dung xen hệ chữ. Dùng mẫu của cả 10 ngôn ngữ để kiểm toàn vẹn văn bản theo mô-đun đang bật. Đối chiếu Việt–Anh theo chương/cảnh, rà theo mốc nguồn và gói ngữ cảnh thuộc mô-đun Đối chiếu bản dịch. [13 · Phạm vi phát hành](Lilikan-13-Ke-hoach-phat-trien.md) · [09 · Ngôn ngữ & đối chiếu](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-07)

| Đợt đề xuất | Ngôn ngữ | Căn cứ |
|---|---|---|
| 1 · bản Windows | **Việt, Anh** | Kiểm hai ngôn ngữ giao diện và viết/xuất mẫu Việt–Anh trong một khung. Tiếng Anh ưu tiên cho truyện đăng kỳ theo căn cứ Royal Road. [S01] |
| 2 · Truyện đăng kỳ | **Tây Ban Nha** ưu tiên Mỹ Latinh, **Bồ Đào Nha Brazil, Indonesia** | Có thể khảo sát qua Wattpad và tiếp cận tác giả Indonesia đăng chương qua KaryaKarsa. Dữ liệu Wattpad đã dùng được thu năm 2018 và có giới hạn nhận diện ngôn ngữ. [S02] [S03] [S04] |
| 3 · Cộng đồng viết và fanfic | **Pháp, Đức** | L’Atelier des Auteurs và FanFiktion.de là hai điểm tiếp cận tác giả thử nghiệm. [S05] [S06] |
| 4 · Kiểm thử từng hệ chữ | **Nhật, Hàn, Trung giản thể** | Kakuyomu, Munpia và Qidian là các điểm tham chiếu cho truyện mạng. Mỗi đợt cần thử bộ gõ, phông, thống kê, ngắt dòng và xuất chương. [S07] [S08] [S09] |

Thứ tự Indonesia trước Pháp và Đức là giả thuyết dựa trên hướng tiếp cận tác giả truyện đăng kỳ. Dữ liệu dùng thử, khả năng tuyển người kiểm thử bản địa và chi phí duy trì theo ngôn ngữ sẽ giúp quyết định các đợt mở rộng.

### Thiết lập độc lập

| Thiết lập | Ví dụ |
|---|---|
| Ngôn ngữ giao diện | Tiếng Việt cho menu, trợ giúp và trạng thái lưu. |
| Ngôn ngữ tài liệu | Bản gốc **vi-VN**, bản dịch **en-US**. Khi có nhiều khung, mỗi khung trình bày theo cấu hình của tài liệu đang mở. |
| Ngôn ngữ đoạn | Một bức thư tiếng Anh trong chương Việt có thể khai báo riêng khi cần kiểm tra, đọc hoặc xuất. |
| Quy ước biên tập và dàn trang | Kiểu ngoặc, lời thoại, dấu nhấn, khoảng trắng và khổ trang theo tác phẩm hoặc bản xuất. |
| Thiết lập vùng | Ngày sửa, định dạng số và đơn vị đo của giao diện. Văn bản truyện giữ nguyên cách tác giả ghi ngày, số và đơn vị. |

Lưu ngôn ngữ bằng mã BCP 47. **es-419** mô tả tiếng Tây Ban Nha Mỹ Latinh và có thể kết hợp lựa chọn vùng khi cần định dạng theo nước. **zh-Hans** và **zh-Hant** phân biệt hệ chữ. Khi nội dung xen nhiều hướng chữ, lưu hoặc xác định hướng riêng cho phần cần trình bày. [S10] [S11]

<a id="phong-chu"></a>

### Phông chữ giao diện và vùng viết

UI dùng phông dễ đọc cho nhãn, menu và trạng thái. Vùng viết có tùy chọn phông và dàn trang riêng, áp dụng cho hiển thị. Chọn chuỗi phông dự phòng theo hệ chữ và locale, kiểm chữ tiếng Việt có dấu tổ hợp, cùng hàng có Latin và Nhật/Hàn/Trung, và ký tự thiếu trong phông chính. Chuỗi dự phòng phải hoạt động ngoại tuyến với các phông được hệ thống hoặc ứng dụng cung cấp. Tên phông cụ thể trong hồ sơ UI là ứng viên để thử.

Khi thử trên Windows, dùng giao diện Việt–Anh, cửa sổ hẹp và tỷ lệ 100%, 125%, 150%, 200%. Kiểm nhãn dài, dấu không bị cắt, chữ không thành ô trống, và con trỏ/vùng chọn khớp với chữ khi gõ qua IME. Gõ, dán, lưu, mở lại và xuất Markdown để đối chiếu văn bản trước/sau đổi phông. Thử thêm các giao diện, chủ đề và chế độ nhiều khung khi chúng được giao. [Rà soát UI/UX](../phat-trien/Lilikan-Ra-soat-UI-UX-va-nguyen-tac-thiet-ke-2026-11-21.md)

## 2. Yêu cầu theo 10 ngôn ngữ

| Ngôn ngữ | Soạn thảo và trình bày | Phân tích, Wiki và xuất bản |
|---|---|---|
| **Việt · vi-VN** | Kiểm thử Telex, VNI hiện đại và dấu chồng như **ế**, **ấ**, **ễ**, **ợ** ở cỡ chữ nhỏ và qua dán. | Nếu đếm tiếng dựa trên khoảng trắng, ghi **Số tiếng**. Đánh giá tách từ, tìm không dấu và xử lý **d/đ**. Thử cụm nhiều tiếng như **Cây Thông Thiên** và một cảnh có thay đổi xưng hô khi dịch. [S12] [S13] |
| **Anh · en-US, en-GB** | Chọn biến thể từ điển hoặc chính tả như **color/colour**. Kiểu ngoặc và dấu câu theo quy ước biên tập đã chọn. | Chốt cách đếm **don’t**, **re-enter**, **well-known**. Thử chữ viết tắt **Dr.** và tên **Hope** trong vai trò tên người lẫn nghĩa thường. Hỗ trợ từ điển riêng của truyện. [S14] [S15] |
| **Tây Ban Nha · es-419** | Giữ **ñ**, dấu trọng âm, **ü**, **¿…?**, **¡…!** và dấu raya trong lời thoại như **—¿Quién llegó?** | Giữ phân biệt **n/ñ** trong tra cứu chính xác. Thử **tú/vos** và dạng chia động từ theo giọng nhân vật. Chọn từ điển theo vùng khi cần. [S16] [S39] [S40] |
| **Bồ Đào Nha Brazil · pt-BR** | Giữ **ã**, **õ**, **ç**, dấu trọng âm, gạch nối và travessão trong lời thoại. | Dùng từ điển Brazil. Thử **ação**, **pôr**, **micro-ondas** và lời thoại có **tu/você**. Kiểm tra dấu lời thoại khi xuất Markdown sang trình đọc đích. [S17] [S41] [S42] |
| **Indonesia · id-ID** | Giữ dạng lặp có gạch nối như **anak-anak**, **berjalan-jalan**. Phân biệt giới từ trong **di rumah** và tiền tố trong **ditulis**. | Kiểm tra khẩu ngữ, phụ tố, dạng lặp hợp lệ và đoạn xen Anh. Nghiên cứu đã ghi nhận pha ngôn ngữ trong một mẫu tiêu đề Wattpad. [S18] [S43] [S44] |
| **Pháp · fr-FR** | Giữ **é**, **ç**, **œ**, dấu nháy trong **l’homme**, ngoặc **« … »** và khoảng trắng không ngắt dòng. | Thử tìm dạng lược âm, dàn dòng ở khung hẹp, và giữ khoảng trắng khi xuất. Khi mở **fr-CA**, kiểm tra riêng quy ước vùng trước dấu câu. [S19] [S45] |
| **Đức · de-DE** | Giữ **ä**, **ö**, **ü**, **ß**, **ẞ**, ngoặc **„…“**, cách viết hoa danh từ và bố cục với từ ghép dài. | Tìm cả từ ghép nguyên vẹn và thành phần khi có bộ phân tích. Giữ nguyên **Straße/Strasse** trong tên và trích dẫn. **de-CH** có thể dùng quy ước **ss** của Thụy Sĩ. [S20] [S46] |
| **Nhật · ja-JP** | Thử IME, kana/kanji, phông Nhật, ký tự toàn/nửa chiều rộng và ngắt dòng kinsoku. | Dùng số ký tự làm thống kê chính. Thử ruby, cách đọc do tác giả đặt và dấu nhấn cạnh chữ. Nếu hỗ trợ Kakuyomu, thử cú pháp xuất ruby. Khi làm viết dọc, thử số ngắn nằm ngang, chữ Latin, ruby và thứ tự cột. [S07] [S21] [S47] [S73] |
| **Hàn · ko-KR** | Thử IME khi ghép Hangul, giữ khoảng cách gốc và kiểm tra con trỏ, xóa, chọn chữ, hoàn tác. | Hiển thị số ký tự có hoặc không tính khoảng trắng. Khi phân tích từ lặp, xét cụm **eojeol** và các tiểu từ. Thử cảnh đổi cấp độ kính ngữ. [S22] [S48] |
| **Trung giản thể · zh-Hans** | Thử IME Pinyin, phông đúng hệ chữ, dấu câu vùng và đoạn trích phồn thể. Thử ngắt dòng ở dấu mở/đóng. | Dùng số ký tự làm chính. Tìm cụm trong đoạn không có khoảng trắng, thử tên hư cấu trùng từ thường và tận dụng Wiki. Chuyển cả đoạn giản–phồn cần xem trước vì một chữ như **发** có thể ứng với **發** hoặc **髮** tùy nghĩa. [S23] [S49] [S50] |

## 3. Yêu cầu dùng chung và tiêu chí nghiệm thu

| Mã đề xuất | Yêu cầu | Tiêu chí đạt |
|---|---|---|
| **NN-01** | **Unicode, lưu và Git** | Giữ chuỗi ký tự tác giả nhập. Dùng NFC cho khóa so sánh khi phù hợp. Dùng cụm ký tự nhìn thấy cho con trỏ, chọn, xóa và đếm ký tự. Thử NFC/NFD, dấu tổ hợp, emoji ghép, chữ toàn chiều rộng và khoảng trắng không ngắt. Kiểm thử tên tệp qua Windows/macOS trong luồng Git đa nền tảng. [S24] [S51] [S52] [S53] |
| **NN-02** | **Tìm, thay và sắp xếp** | Tô sáng và sửa đúng phạm vi gốc sau khớp NFC hoặc khớp gần đúng. Xem trước và hoàn tác cả lượt khi thay hàng loạt dựa trên khớp gần đúng. Chọn riêng cách tìm không dấu, kana, cách đọc, giản–phồn. Sắp xếp A–Z theo một locale của danh sách. Thứ tự chương giữ theo cấu trúc tác phẩm. [S25] [S54] |
| **NN-03** | **Nhập liệu, phím tắt và tự lưu** | Enter, phím mũi tên, Escape và AltGr đến đúng tác vụ khi IME còn đang chọn chữ. Chữ đã chốt còn đúng qua tự lưu, hoàn tác và đổi khung. Bộ phím mặc định nhất quán khi đổi giao diện. Word tiếng Tây Ban Nha dùng **Ctrl+N** cho in đậm là ví dụ về thói quen theo công cụ. [S26] [S56] |
| **NN-04** | **Clipboard và nhập dữ liệu cũ** | Có dán thuần văn bản và dán giữ định dạng hỗ trợ. Lọc HTML theo loại nội dung Lilikan lưu được. Giữ dấu tổ hợp, NBSP, ZWJ và dấu định hướng có tác dụng. TCVN3 và VNI-Windows đi qua chọn bảng mã và xem trước. PDF nhiều cột hoặc bản scan cần xử lý thứ tự đọc hoặc OCR riêng. [S27] [S57] [S58] [S59] [S60] |
| **NN-05** | **Dấu câu, kiểu chữ và dàn dòng** | Giữ dấu câu, khoảng trắng và độ rộng đã nhập. Smart Quotes, chèn khoảng trắng và đổi độ rộng theo tài liệu hoặc phần chọn là tùy chọn. Giữ **U+00A0** và **U+202F** qua lưu và xuất. Gạch do dàn dòng thuộc lớp hiển thị. Thử phông thay thế và dạng chữ Hán theo ngôn ngữ. [S19] [S21] [S23] [S28] [S61] |
| **NN-06** | **Đoạn, tách câu và thống kê** | Phân biệt ngắt đoạn, xuống dòng chủ ý, ngắt cảnh và tự xuống dòng theo khung. Dùng đoạn do tác giả tạo làm mốc. Tách câu tự động hỗ trợ phân tích. Lưu rõ đơn vị tiếng, từ hoặc ký tự và quy tắc đếm dùng cho lịch sử. Hiển thị số riêng cho chương gốc và bản dịch. [S29] [S53] [S62] |
| **NN-07** | **Wiki, tên và vị trí trích dẫn** | Ghi mốc đoạn ổn định nếu có, cùng đoạn trích và văn cảnh lân cận. Sau khi chèn hoặc dời đoạn, gắn lại đúng lần xuất hiện hoặc hiện **Cần gắn lại** nếu mơ hồ. Giữ tên gốc, tên hiển thị, bí danh và cách đọc do tác giả duyệt. Tách phép tra cứu gần đúng khỏi xác định thực thể. [S15] [S23] [S30] [S49] [S63] |
| **NN-08** | **Đối chiếu bản dịch và gói hỗ trợ** | Mở hai tài liệu cạnh nhau, liên kết theo chương/cảnh và ghi phiên bản nguồn đã đối chiếu. Khi sửa nguồn, hiện phần đổi và **Cần rà**. Gói xuất có thể kèm thuật ngữ, đoạn lân cận, ai nói với ai, trạng thái ở chương đó và giới hạn tiết lộ. Cho phép đối chiếu linh hoạt khi đoạn dịch được tách hoặc gộp. [S13] [S31] [S64] |
| **NN-09** | **Ngôn ngữ đoạn, hướng chữ và giao diện** | Khai báo ngôn ngữ đoạn ở nơi cần. Giữ số chương, ngoặc và dấu câu đúng khi chèn trích dẫn có hướng chữ khác. Thử nhãn dịch thật, phông dự phòng và độ phóng đại ở cửa sổ hẹp. Thử khung hai cột ở đợt hỗ trợ. Kiểm tra trình đọc màn hình theo ngôn ngữ đoạn. Nếu có đọc thành tiếng, dùng giọng offline đã kiểm thử. [S10] [S32] [S65] [S66] [S67] |
| **NN-10** | **Xuất theo định dạng và nền tảng đích** | HTML/EPUB giữ ngôn ngữ đúng cấp. PDF thử tìm, chọn và chép ngoài soát hình thức. Ruby gắn với chữ gốc và cần lựa chọn biểu diễn khi xuất văn bản thuần. Kiểu đánh số như **1**, **一**, **I** giữ độc lập với thứ tự và ID dữ liệu. [S07] [S21] [S33] [S47] [S68] [S69] |
| **NN-11** | **Hiệu năng Writing Studio** | Đo độ trễ gõ, cuộn, dán và tìm kết quả đầu tiên trên chương thường, chương dài nhiều đánh dấu, chương Đông Á, khung đối chiếu và chế độ hai trang. Đo riêng quét Wiki và lập chỉ mục. Nếu cần dựng nội dung theo vùng nhìn thấy, kiểm tra tìm xuyên vùng, chọn qua trang, giữ con trỏ và khả năng tiếp cận. [S34] |

### Các điểm đã hiệu chỉnh khi rà soát

- **NFD trên macOS.** Tài liệu Apple mô tả cách APFS và HFS+ xử lý tên tệp. Xử lý chuỗi trong bản thảo và xử lý tên tệp qua Git cần hai ca thử riêng. NFKC có thể đổi ký tự toàn chiều rộng và khoảng trắng đặc biệt, nên chỉ dùng khi phép so khớp cần quy đổi các dạng này. [S24] [S51]
- **Dấu ngoặc và khoảng trắng.** Ngoặc phụ thuộc vùng và quy ước biên tập. Cách dùng **«…»**, khoảng trắng và dấu câu khác nhau giữa các chuẩn Pháp, Québec và Nga. Tiếng Trung đại lục và Đài Loan cũng có quy ước ngoặc khác nhau. [S14] [S19] [S23] [S74]
- **Nhận diện cách đọc và văn bản nguồn.** Kana gần nhau có thể tìm bằng chế độ quy đổi. Kanji tìm theo cách đọc cần từ điển hoặc cách đọc người viết cung cấp. Tìm chéo giản–phồn và chuyển toàn văn là hai thao tác có phạm vi tác động khác nhau. [S21] [S23] [S25] [S50] [S55]
- **Độ nở chuỗi và virtualization.** Kiểm thử nhãn thật, nhất là nhãn ngắn và thông báo quan trọng. Chọn kỹ thuật dựng trang sau khi đo điểm nghẽn trên tài liệu thực. [S32] [S34]

## 4. Bằng chứng nghiên cứu và giới hạn

| Bằng chứng | Hàm ý cho Lilikan |
|---|---|
| Trong nghiên cứu **16 người học viết tiếng Anh**, người tham gia dùng tiếng Trung nhiều hơn khi lên ý và tổ chức ý. Hiện tượng chuyển về tiếng Trung xuất hiện nhiều hơn ở bài kể chuyện so với bài nghị luận. [S35] | Cho ghi ý tưởng, lập Wiki và viết chương bằng nhiều ngôn ngữ trong cùng một truyện. Đây là mẫu người học, phù hợp để chọn ca thử. |
| Phân tích **ba truyện ngắn Nguyễn Huy Thiệp** nhận thấy bản dịch sang Anh thường chỉ chuyển tải một phần sắc thái xưng hô. Nghiên cứu lời thoại dịch sang Hàn phân tích việc dùng cấp độ kính ngữ để tạo sắc thái. [S13] [S48] | Lưu cách gọi theo người nói, người nghe và cảnh. Một thay đổi xưng hô có thể là thay đổi quan hệ trong truyện. |
| Thử nghiệm trên **năm tiểu thuyết Trung Quốc** cải thiện tách từ khi dùng thông tin từ từng tác phẩm. Tên giống danh từ thường vẫn gây lỗi. Một nghiên cứu trên **100 tác phẩm tiếng Anh** cũng ghi nhận lợi ích của dữ liệu văn học khi nhận diện thực thể. [S15] [S49] | Dùng chương thật và Wiki đã duyệt để thử. Đo riêng số bỏ sót và số gán nhầm với tên như **Hope** hay cụm như **Cây Thông Thiên**. |
| **84% trong 1.497 phản hồi CEATL** chưa từng dùng công cụ CAT cho dịch văn học. Trong khảo sát riêng với **72 dịch giả làm việc với tiếng Phần Lan**, 49 người ít nhất đôi khi tạo bảng thuật ngữ. Tài liệu văn bản, bảng tính và giấy là những lựa chọn phổ biến trong số người mô tả cách làm. [S36] [S70] | Ưu tiên bảng thuật ngữ, tài liệu đối chiếu và gói bối cảnh trước khi xây luồng dịch chuyên dụng sâu. Khảo sát với chính nhóm tác giả tự dịch để xác nhận. |
| **Par3 năm 2022** ghi nhận dịch giả ưu tiên bản dịch của con người trong 84% lượt so sánh với đoạn do máy dịch, với bản dịch sang Anh và hệ thống trong bài thử. Lỗi làm đứt mạch diễn ngôn xuất hiện bên cạnh lỗi nghĩa. [S31] | Khi bàn giao chương, thử khả năng nhận ra người nói, quan hệ, ngữ cảnh và mốc tiết lộ. |
| Nghiên cứu giao diện tiếng Māori ghi nhận một số người dùng chuyển về tiếng Anh để làm nhanh khi gặp thuật ngữ giao diện lạ. Khảo sát **351 người dùng Wattpad** cho thấy phản hồi cộng đồng quan trọng trong mẫu chủ yếu là người trẻ. [S37] [S71] | Thử tên nút qua mở chương dở, khôi phục nháp, tìm Wiki và xuất chương. Thử thêm luồng gửi chương đi góp ý và nhận bản sửa về. |
| Thí nghiệm nhập liệu Nhật–Trung ghi nhận chọn chữ đồng âm tốn thời gian. Nghiên cứu theo dõi mắt tiếng Hàn ghi nhận cả khoảng trắng và tiểu từ hỗ trợ nhận ra ranh giới. [S22] [S38] | Thử bộ gõ thật. Chọn đơn vị thống kê và phân tích phù hợp với từng ngôn ngữ. |

Với chính tả và từ lặp, cho dùng danh sách từ riêng của truyện, chế độ chỉ gợi ý và tùy chọn tắt trong khi viết nháp. Kiểm chính tả ngoại tuyến trên bản bản Windows với WebView2 và thành phần từ điển thực tế của bản giao. Ghi rõ ngôn ngữ, nguồn từ điển và khả năng tắt. Tài liệu Electron thuộc khảo sát công nghệ ban đầu. [S72] · [Công nghệ bản Windows](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md)

Các nguồn khảo sát và thí nghiệm có đối tượng, thể loại và thời điểm khác nhau. Chưa tìm thấy khảo sát trực tiếp so sánh nhu cầu tác giả truyện dài ở cả 10 ngôn ngữ. Bằng chứng hiện có hỗ trợ chọn yêu cầu và ca thử. Thứ tự phát hành cần xác nhận bằng dữ liệu của Lilikan.

## 5. Phạm vi ưu tiên và ca thử

Các mã NN mô tả yêu cầu theo ngôn ngữ. Các mã ED và KT-ED dùng cho đặc tả và luồng nghiệm thu của editor. Khi một tính năng có trong bản phát hành, đọc cả yêu cầu ED tương ứng và phần NN để chọn dữ liệu thử. Bảng dưới đây là đối chiếu biên tập theo trách nhiệm chính.

| Yêu cầu đa ngôn ngữ | Nơi đối chiếu trong đặc tả editor |
|---|---|
| NN-01–NN-04 · Unicode, tìm, nhập và dán | ED-01, ED-03, ED-04, ED-05, ED-08 · KT-ED-01, KT-ED-02, KT-ED-03 |
| NN-05 · Dàn chữ và dấu câu | ED-02, ED-06, ED-07, ED-10 · KT-ED-01, KT-ED-05 |
| NN-06 · Đơn vị đếm và phân tích | ED-10 · KT-ED-05 và bộ đếm trong hồ sơ chỉ số |
| NN-07 · Wiki, tên và neo đoạn | ED-09 · KT-ED-04 |
| NN-08 · Đối chiếu bản dịch | ED-11 · KT-ED-04 |
| NN-09 · Ngôn ngữ đoạn, hướng chữ và giao diện | ED-01, ED-06, ED-10 · KT-ED-01, KT-ED-05 |
| NN-10 · Xuất theo định dạng và đích | ED-07 · KT-ED-05 |
| NN-11 · Hiệu năng | ED-13 · KT-ED-07 |

| Mức đề xuất | Phạm vi |
|---|---|
| **P0 · Toàn vẹn luồng ra mắt** | NN-01, NN-02 cho tìm–thay cơ bản, NN-03, NN-04 cho dán chuẩn, NN-06, NN-09 cho giao diện Việt–Anh, NN-10 cho định dạng ra mắt, NN-11. Nếu Wiki hoặc chú thích theo đoạn nằm trong bản đầu, thêm tiêu chí trỏ đúng đoạn của NN-07. |
| **P1 · Luồng Việt–Anh và nhiều ngôn ngữ trong một truyện** | Tìm không dấu có kiểm soát, sắp xếp Wiki theo locale, khai ngôn ngữ đoạn, tên và cách đọc, NN-08 cho đối chiếu Việt–Anh và gói bối cảnh, quy ước dấu câu và xem trước khi nhập bảng mã cũ. |
| **Theo đợt ngôn ngữ** | Ruby và tra theo cách đọc, tìm chéo giản–phồn, phân tích khẩu ngữ/hình thái theo ngôn ngữ, viết dọc, kiểu đánh số bản địa và đọc thành tiếng. |

| Ca | Thao tác và dữ liệu thử | Kết quả mong đợi |
|---|---|---|
| **KT-NN-01 · Giữ đúng chuỗi** | Chương Việt–Anh có **ế** dạng tổ hợp, emoji gia đình, **Ａ１**, khoảng trắng không ngắt và đoạn từ Word. Dán, tìm, thay, hoàn tác, lưu, mở lại, xuất. | Tô sáng và thay đúng phạm vi. Hoàn tác đủ. Bản mở lại và bản xuất giữ các ký tự cần bảo toàn. |
| **KT-NN-02 · Theo đúng cảnh** | Hai lần xuất hiện **Mercy** ở các cảnh khác nhau. Gắn Wiki, chèn đoạn đầu chương, dời cảnh, sửa câu xung quanh. | Liên kết về đúng lần xuất hiện. Nếu vị trí còn mơ hồ, giao diện giữ chú thích và yêu cầu gắn lại. |
| **KT-NN-03 · Theo đúng phiên bản dịch** | Bản Việt và Anh có cảnh đổi xưng hô và thông tin giới hạn tiết lộ. Sửa nguồn sau lần đối chiếu rồi xuất gói hỗ trợ. | Mở được phần nguồn thay đổi. Bản dịch vẫn có phiên bản riêng. Người nhận gói xác định được người nói, người nghe và bối cảnh tại chương. |
| **KT-NN-04 · Bộ gõ thật** | Telex/VNI và IME Nhật–Hàn–Trung. Gõ, chọn chữ, lưu, hoàn tác và đổi chế độ viết. Thử chuyển khung khi khả dụng. | Phím tới đúng tác vụ. Tài liệu sau khi mở lại khớp với chữ đã chốt khi lưu, kể cả khi phông dự phòng đang được dùng. |
| **KT-NN-05 · Bản xuất dùng được** | Chương có thơ, thư xen ngôn ngữ, tiếng Việt có dấu và chữ Đông Á. Đổi khổ trang, xuất, mở bằng công cụ đích và nhập lại khi hỗ trợ. | Dòng ngắt chủ ý còn nguyên. HTML/EPUB giữ ngôn ngữ theo phạm vi hỗ trợ. PDF tìm và sao chép được chuỗi thử. |
| **KT-NN-06 · Hiệu năng** | Chương thường, chương dài nhiều đánh dấu và văn bản trộn hệ chữ. Thử khung hai trang và lúc đang lập chỉ mục. | Ghi độ trễ theo từng tác vụ cùng cấu hình máy, hệ điều hành, bản dựng Lilikan và phiên bản WebView2 trên bản Windows. Chốt mục tiêu sau khi đo đường cơ sở. |

### Thử nghiệm đã thực hiện

Các mẫu dưới đây chạy trong **Node 24.22.1 và ICU 78.3**. Các ca Writing Studio, bộ gõ, Git qua nhiều hệ điều hành và xuất bản cần chạy trực tiếp trên Lilikan.

- Bộ tách từ trả ba phần cho **nhân vật chính**, hai phần cho **micro-ondas**, và **传送** + **门** cho **传送门**.
- **ế** có một điểm mã khi dựng sẵn, ba điểm mã khi tổ hợp và một cụm ký tự trong cả hai dạng. Trong mẫu **ếX** dạng tổ hợp, vị trí **X** tính từ 0 là **3** trên chuỗi gốc và **1** sau NFC. Đây là ca thử thay thế đúng vị trí gốc.
- NFKC đổi **Ａ１** thành **A1** và đổi khoảng trắng hẹp không ngắt dòng thành khoảng trắng thường. Xóa dấu tổ hợp sau NFD giữ **Đ**. Cấu hình Collator được thử xếp **D** trước **Đ** nhưng coi chúng tương đương ở chế độ tìm gần đúng.
- Bộ tách câu trả **TS.** và **Dr.** thành các đoạn riêng trong hai mẫu. Luồng dùng đoạn do tác giả tạo làm mốc cần chịu được kết quả tách câu như vậy.

## 6. Nguồn tham chiếu

- **Nền tảng và thị trường** [S01] Royal Road. [S02] Pianzola, Rebora và Lauer, dữ liệu Wattpad. [S03] Zeta Studios và Wattpad. [S04] KaryaKarsa. [S05] L’Atelier des Auteurs. [S06] FanFiktion.de. [S07] Kakuyomu. [S08] Munpia. [S09] China Literature.
- **Đa ngôn ngữ** [S10] W3C, khai báo ngôn ngữ. [S11] CLDR. [S12] Đinh và cộng sự, tách từ tiếng Việt. [S13] Trương, xưng hô Việt–Anh. [S14] University of Chicago, Chicago và Oxford. [S15] Bamman và cộng sự, thực thể văn học. [S16] RAE, dấu raya. [S17] Senado Federal, gạch nối. [S18] EYD V, từ lặp. [S19] Quy tắc khoảng trắng tiếng Pháp tại Canada. [S20] Chính tả Đức. [S21] Dàn trang Nhật. [S22] Khoảng trắng tiếng Hàn. [S23] Dàn trang Trung.
- **Kỹ thuật** [S24] Chuẩn hóa Unicode. [S25] Tìm chuỗi theo ICU. [S26] Phím tắt Word. [S27] Clipboard. [S28] CSS Text. [S29] CommonMark. [S30] Mô hình chú thích W3C. [S31] Par3. [S32] Độ dài chuỗi sau dịch. [S33] EPUB. [S34] Đo và trì hoãn dựng hình.
- **Nghiên cứu và khảo sát** [S35] Wang và Wen, dùng ngôn ngữ thứ nhất khi viết ngôn ngữ thứ hai. [S36] CEATL, khảo sát dịch giả. [S37] Mato, thử giao diện tiếng Māori. [S38] Sun và cộng sự, cách hiển thị lựa chọn ký tự Nhật–Trung.

- [S39] RAE, chính tả và dấu câu tiếng Tây Ban Nha.
- [S40] RAE, voseo.
- [S41] Senado Federal, dấu travessão.
- [S42] Rumeu và Callou, tu/você.
- [S43] EYD V, giới từ.
- [S44] Haerani và cộng sự, tiêu đề Wattpad Indonesia.
- [S45] Stanford NLP, bộ tách từ tiếng Pháp.
- [S46] Braschler và Ripplinger, truy hồi văn bản Đức.
- [S47] W3C, ruby trong HTML.
- [S48] Won, Kim và Chun, kính ngữ trong lời thoại.
- [S49] Qiu và Zhang, tách từ trong năm tiểu thuyết Trung.
- [S50] Unicode IRG, quan hệ giản–phồn.
- [S51] Apple, tên tệp APFS và HFS+.
- [S52] Git, quy ước mã hóa và xuống dòng.
- [S53] Unicode, phân đoạn văn bản.
- [S54] MDN, Intl.Collator.
- [S55] Kuromoji, chỉ mục cách đọc.
- [S56] MDN, phím bổ trợ và AltGr.
- [S57] Unicode, thuật toán hai chiều.
- [S58] Unicode, ZWJ trong emoji.
- [S59] UniKey, bảng mã và bộ gõ.
- [S60] Adobe, thứ tự đọc và OCR trong PDF.
- [S61] Unicode, dạng chữ Hán theo ngôn ngữ.
- [S62] Frohmann và cộng sự, phân đoạn câu đa ngôn ngữ.
- [S63] W3C, tên người và quy ước sắp xếp.
- [S64] Transifex, thay đổi nguồn và rà lại bản dịch.
- [S65] W3C, WCAG về ngôn ngữ từng phần.
- [S66] MDN, cô lập hướng chữ trong HTML.
- [S67] MDN, giọng đọc có sẵn tại máy.
- [S68] Adobe, ánh xạ Unicode cho PDF CJK.
- [S69] W3C, kiểu đánh số CSS.
- [S70] Ruokonen và Salmi, khảo sát dịch giả làm việc với tiếng Phần Lan.
- [S71] García-Roca, khảo sát người dùng Wattpad.
- [S72] Electron, cơ chế kiểm tra chính tả.
- [S73] W3C, dấu nhấn cạnh chữ Đông Á.
- [S74] Gramota, quy ước dấu ngoặc Nga.

[S01]: https://www.royalroad.com/support/knowledgebase/114
[S02]: https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0226708
[S03]: https://zetastudios.com/noticias/zeta-studios-firma-un-acuerdo-de-first-look-con-wattpad-webtoon-studios
[S04]: https://karyakarsa.com/about
[S05]: https://www.atelierdesauteurs.com/
[S06]: https://www.fanfiktion.de/
[S07]: https://kakuyomu.jp/help/entry/notation
[S08]: https://www.munpiacorp.com/
[S09]: https://ir.yuewen.com/en/company-profile.html
[S10]: https://www.w3.org/International/docs/bp-html-lang/
[S11]: https://unicode.org/reports/tr35/
[S12]: https://aclanthology.org/L08-1355/
[S13]: https://jilc.vn/index.php/jilc/article/view/227
[S14]: https://news.uchicago.edu/explainer/chicago-manual-style-explained
[S15]: https://aclanthology.org/N19-1220/
[S16]: https://www.rae.es/dpd/raya
[S17]: https://www12.senado.leg.br/manualdecomunicacao/estilos/hifen
[S18]: https://ejaan.kemendikdasmen.go.id/eyd/penulisan-kata/kata-turunan/
[S19]: https://our-languages.canada.ca/en/writing-tips-plus/punctuation-standard-spacing-in-english-and-french
[S20]: https://grammis.ids-mannheim.de/rechtschreibung
[S21]: https://www.w3.org/TR/jlreq/
[S22]: https://pubmed.ncbi.nlm.nih.gov/35593672/
[S23]: https://www.w3.org/TR/clreq/
[S24]: https://www.unicode.org/faq/normalization.html
[S25]: https://unicode-org.github.io/icu/userguide/collation/string-search.html
[S26]: https://support.microsoft.com/es-es/accessibility/word/keyboard-shortcuts-in-word
[S27]: https://www.w3.org/TR/clipboard-apis/
[S28]: https://www.w3.org/TR/css-text-3/
[S29]: https://spec.commonmark.org/0.31.2/
[S30]: https://www.w3.org/TR/annotation-model/
[S31]: https://aclanthology.org/2022.emnlp-main.672/
[S32]: https://www.w3.org/International/articles/article-text-size.en
[S33]: https://www.w3.org/TR/epub-33/
[S34]: https://developer.chrome.com/docs/modern-web-guidance/guides/performance/defer-rendering-heavy-content
[S35]: https://www.sciencedirect.com/science/article/pii/S106037430200084X
[S36]: https://www.ceatl.eu/wp-content/uploads/2024/04/CEATL_AI_survey_for_members.pdf
[S37]: https://hdl.handle.net/10289/9655
[S38]: https://www.sciencedirect.com/science/article/abs/pii/S1071581912001504
[S39]: https://www.rae.es/diccionario-estudiante/docs/ortografia.pdf
[S40]: https://www.rae.es/dpd/voseo
[S41]: https://www12.senado.leg.br/manualdecomunicacao/estilos/travessao
[S42]: https://doi.org/10.5007/1984-8420.2021.e75570
[S43]: https://ejaan.kemendikdasmen.go.id/eyd/penulisan-kata/kata-depan/
[S44]: https://doi.org/10.22236/imajeri.v6i2.13468
[S45]: https://nlp.stanford.edu/nlp/javadoc/javanlp/edu/stanford/nlp/international/french/process/FrenchTokenizer.html
[S46]: https://doi.org/10.1023/b%3Ainrt.0000011208.60754.a1
[S47]: https://www.w3.org/International/articles/ruby/markup
[S48]: https://journal.kci.go.kr/kats/archive/articleView?artiId=ART002700665
[S49]: https://cdn.aaai.org/ojs/9523/9523-13-13051-1-2-20201228.pdf
[S50]: https://www.unicode.org/irg/docs/n0146-VerticalUnification.pdf
[S51]: https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html
[S52]: https://git-scm.com/docs/gitattributes
[S53]: https://www.unicode.org/reports/tr29/
[S54]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/Collator/Collator
[S55]: https://www.elastic.co/docs/reference/elasticsearch/plugins/analysis-kuromoji-readingform
[S56]: https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/getModifierState
[S57]: https://www.unicode.org/reports/tr9/
[S58]: https://www.unicode.org/reports/tr51/
[S59]: https://www.unikey.org/en/
[S60]: https://helpx.adobe.com/acrobat/using/create-verify-pdf-accessibility.html
[S61]: https://www.unicode.org/faq/han_cjk.html
[S62]: https://aclanthology.org/2024.emnlp-main.665/
[S63]: https://www.w3.org/International/questions/qa-personal-names
[S64]: https://help.transifex.com/en/articles/6236849-updating-your-source-content
[S65]: https://www.w3.org/WAI/WCAG22/Understanding/language-of-parts.html
[S66]: https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/bdi
[S67]: https://developer.mozilla.org/en-US/docs/Web/API/SpeechSynthesisVoice/localService
[S68]: https://github.com/adobe-type-tools/mapping-resources-pdf
[S69]: https://www.w3.org/TR/predefined-counter-styles/
[S70]: https://journal.fi/mikael/article/download/136432/92030/335086
[S71]: https://doi.org/10.51698/aloma.2021.39.2.35-42
[S72]: https://www.electronjs.org/docs/latest/tutorial/spellchecker/
[S73]: https://www.w3.org/TR/css-text-decor-4/
[S74]: https://gramota.ru/spravka/vopros/308537
