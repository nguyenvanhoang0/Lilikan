# Lilikan · 13 · Kế hoạch phát triển

**Kế hoạch sản phẩm và phát hành · 19/11/2026**  
**Lời hứa đã chốt** — Mở Lilikan là có thể viết ngay.  
**Định hướng sản phẩm** — Một không gian sáng tác biết ghi nhớ.

Kế hoạch đặt mục tiêu sản phẩm, phạm vi từng bản, cách thử với tác giả và các điều kiện phát hành. Áp dụng hợp đồng lưu trữ ở [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) và công nghệ Windows V1 ở [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md). Thứ tự giao việc và điều kiện chuyển giai đoạn ở [14 · Phân rã công việc và thứ tự triển khai](Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md). Lịch, ngân sách, quy mô nhóm, giá và thị trường là phương án để kiểm chứng. Khi khởi động, kiểm kê repo, nguồn lực và các phiên bản dữ liệu cần hỗ trợ. Rà quyền phân phối và giao dịch trên bản cài và kênh thực tế theo hồ sơ 07.

## 1. Mục tiêu và các quyết định đầu kỳ

Trong chu kỳ đầu, phát triển ứng dụng desktop mà tác giả truyện dài có thể dùng với bản thảo thật. Họ mở lại đúng đoạn đang viết hoặc ghi nháp mới ngay, tra một chi tiết rồi tiếp tục, tự lấy lại dự án từ bản sao lưu và mang văn bản sang công cụ khác. Quyết định bán dựa trên bằng chứng dùng lại, giao dịch thật, khả năng hỗ trợ và mức lãi trên mỗi đơn.

| Chủ đề | Căn cứ và trạng thái | Quyết định làm việc đề xuất |
| --- | --- | --- |
| Danh tính | Tên Lilikan và lời hứa đã chốt trong 00. Hồ sơ 07 ghi tra cứu sơ bộ và các việc còn mở. | Dùng tên trong dự án. Chốt hồ sơ tra cứu và chủ thể đứng tên trước công bố thương hiệu. |
| Khách đầu tiên | 01 và 06 nêu tác giả truyện dài, đăng kỳ, có nhiều chương và việc viết sắp tới. | Tuyển nhóm có truyện đang viết, cần tra dữ kiện trong một nhiệm vụ thật. Ưu tiên nhóm Việt cho kiểm chứng sản phẩm, tuyển một nhóm viết tiếng Anh để đối chiếu hành vi và giao diện. |
| Phạm vi desktop | Local-first. Windows 11 x64, Tauri 2, Svelte 5/TypeScript/Vite, Rust, Tiptap 3/ProseMirror và SQLite/FTS5 theo 12. | Kiểm chứng trên bản cài với bộ gõ, chương dài, nâng cấp, hiệu năng và máy sạch. Công bố cấu hình đã thử. |
| Mốc giá trị | 00 đặt hai đường vào vùng viết. 01 và 02 mô tả việc cần ngữ cảnh theo mốc truyện. | Bản dùng thử chứng minh viết ngay, lưu bền và tra nguồn cục bộ. Thử giá trị “ghi nhớ” bằng một ca theo chương, rồi quyết định đầu tư Wiki và Timeline. |
| Ngôn ngữ | 03 và 04 đề xuất Việt–Anh cùng ma trận 10 ngôn ngữ. | Giao diện Việt–Anh. Công bố riêng khả năng nhập, tìm và xuất đã thử trên từng hệ chữ. Dùng mười bộ mẫu từ đầu cho phạm vi soạn thảo được triển khai. |
| Kênh bán | 06 nêu hướng mua một lần, Royal Road là kênh từng thảo luận. 07 để mở người bán và kênh giao dịch. | Thử tuyển qua cộng đồng và giới thiệu trực tiếp. Đề xuất Việt Nam là thị trường bán đầu nếu đủ điều kiện. Tệp nghiên cứu tiếng Anh và lãnh thổ được phép mua sẽ được quyết định riêng. |
| Quy mô cam kết | 05 nêu máy 8/16 GB, các tập 20, 2.000 và 10.000–20.000 tài liệu hoặc khoảng 20 triệu từ. | Dùng thư viện khoảng 20 và 2.000 chương để đo sản phẩm. Công bố mức đã đạt trên máy hỗ trợ. Dùng tập lớn để tìm điểm nghẽn và lên kế hoạch năng lực. |

**Giá trị cần chứng minh trong một phiên thật**  
Tác giả mở truyện đang dở, sửa một đoạn, tra tên nhân vật trong chương cũ, quay lại đúng vị trí, đóng rồi mở lại và xuất chương. Nhánh thứ hai bắt đầu với một ý tưởng mới, lưu ngay thành Document độc lập, sau đó gắn vào tác phẩm với cùng ID và lịch sử.

## 2. Phạm vi sản phẩm theo đợt

| Luồng | Alpha nội bộ và beta kín | Điều kiện đưa vào V1 bán | Hướng tăng giá trị sau V1 |
| --- | --- | --- | --- |
| Mở app và viết | Tiếp tục bản gần nhất ở vị trí hợp lệ. Một lệnh tạo nháp. Gõ được trước khi nhập tên, tác phẩm hoặc quyển. Có vị trí dự phòng khi mốc cũ mất hiệu lực. | Giữ được chương, vị trí và focus trong ca có ngữ cảnh hợp lệ. Đo hai đường vào với tác giả. Có cách chuyển nhanh sang tài liệu khác. | Thử ghi chú quay lại sau thời gian nghỉ dài nếu quan sát thấy nhu cầu. |
| Thư viện và editor | Doc độc lập, Doc đặt tại Truyện/Quyển và Chương trong/ngoài Quyển. Dời từng mục, sao Doc và tạo Chương từ bản thảo qua lệnh riêng. Ngắt cảnh, phím tắt, tìm–thay trong chương, undo/redo, định dạng có hợp đồng, điều hướng cảnh, thay cỡ chữ và vùng viết. | Telex/VNI, chữ tổ hợp, clipboard, ký hiệu Unicode và khả năng tiếp cận đi qua tác vụ cốt lõi. Chế độ tập trung giữ con trỏ và vùng cuộn. | Chế độ chỉ đọc chuyên dụng, hai trang phức tạp, phân tích ngôn ngữ và định dạng bổ sung. |
| Lưu và mang dữ liệu đi | Ghi bền trong SQLite, bảo vệ bản đã xác nhận và phục hồi sau ngắt. Xuất chương Markdown UTF-8. Trước beta với bản thảo thật, có nhập–xuất dự án và bộ tệp tự sao lưu cuối phiên hoặc tạo bù đầu phiên sau. Kiểm dán theo định dạng đã hỗ trợ. Phạm vi nhập tệp Markdown/TXT rời theo [mục O03](Lilikan-Danh-sach-van-de-chua-xu-ly-2026-11-20.md#o03--khóa-phạm-vi-mvp-và-thời-điểm-ghép-các-đề-xuất-mới). | Khôi phục vào thư viện trống trên máy sạch, giữ ID, phiên bản, mốc, quan hệ và tài nguyên. Dựng lại chỉ mục. Chương xuất mở được ở đích. Thử đường đổi máy, đổi phiên bản, đọc và xuất sau khi hết quyền chỉnh sửa nếu có license. | DOCX, nhận bản biên tập, lịch sử chỉnh sửa sâu và EPUB/PDF theo ca dùng và tiêu chí riêng. |
| Tìm lại chi tiết | Tìm cục bộ theo tên và nội dung, có trích đoạn kết quả. Từ kết quả mở đúng nguồn và quay lại điểm viết. Khung tài liệu thứ hai thuộc đợt sau nền. Beta thử ghi chú và bí danh gắn nguồn bằng tay. | Tìm cơ bản đạt bộ truy vấn có đáp án. Mở ghi chú gắn neo cho khách khi KT-ED-04/KT-NN-02 đạt ở luồng đó. | Wiki theo chương, trạng thái theo mốc, Timeline và duyệt vùng ảnh hưởng của chỉnh sửa. |
| Ngôn ngữ và trao đổi | Giao diện Việt–Anh, có ngôn ngữ tài liệu. Đếm tiếng Việt, từ hoặc ký tự với nhãn và quy tắc rõ. Thử dán/xuất nội dung xen hệ chữ. | Xác minh phạm vi hỗ trợ trên bản cài. Ghi rõ các cách biểu diễn thay thế khi xuất. | Đối chiếu Việt–Anh theo chương/cảnh, cảnh báo nguồn đổi và gói ngữ cảnh giới hạn spoiler. Mở thêm ngôn ngữ theo nhu cầu, người thử bản địa và chi phí duy trì. |

Đợt đầu ưu tiên WF-01/02, WF-08–11, WF-17 và phần tối thiểu của WF-14. Liên kết theo thời điểm, kiểm nhất quán sâu, góp ý và bàn giao bản dịch đi theo WF-12/13/18. Định dạng trao đổi nâng cao, đồng bộ Git/remote, app mobile, AI, plugin, đăng bài tích hợp và đồng biên tập cần đề án và điều kiện phát hành riêng.

**Phạm vi Windows V1.** Lõi viết một khung, thư viện, tìm văn bản cục bộ, Viết tiếp, lưu bền, sao lưu và chuyển dự án. Các tính năng cơ bản của từng mô-đun trong [09 · Đặc tả tám mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md) có thể được làm thử theo phụ thuộc. Ghi chú hoặc bí danh gắn nguồn ở beta là phép thử hẹp. Thiết kế sớm định danh vị trí, cấu hình nghiệp vụ, neo, lịch sử dời, mốc đăng và loại gói Toàn Thư viện. Giao diện và lệnh chuyên sâu đi theo đợt mô-đun. Wiki và Timeline như mô-đun, đối chiếu bản dịch, Hành trình viết nâng cao và AI thuộc phạm vi phát hành sau khi có quyết định riêng.

**Điều kiện trước beta.** Phục hồi toàn dự án theo ED-12 dùng gói Truyện hoặc mục cấp Thư viện và phải qua thử nghiệm trên kho trống trước khi dùng thư viện thật. Khả năng gói Toàn Thư viện nhiều Truyện được giao sau nền. [17 · Thiết kế lưu trữ](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) Đối chiếu bản dịch ED-11/NN-08 thuộc đợt sau. Thử tra ngữ cảnh phạm vi hẹp trong beta để đo giá trị và công duy trì. Tập 12 nhóm thuộc tính và 16 họ quan hệ phục vụ thiết kế và tra cứu theo nhu cầu.

*Căn cứ phạm vi — hồ sơ 00, 01 §1 và §7, 02 §2 và §7–9, 03 §1–5, 04 §1 và §5, 05 §5.*

## 3. Kiến trúc, hợp đồng dữ liệu và thử kỹ thuật

| Quyết định | Thiết kế áp dụng | Bằng chứng cần thu |
| --- | --- | --- |
| Desktop và editor | Dùng Tauri 2 và editor Tiptap 3/ProseMirror theo 12. UI gọi các lệnh nghiệp vụ của lõi Rust. Nhập, chỉ mục và xuất nặng chạy nền. | Kiểm IME, undo, chọn xuyên đoạn, khả năng tiếp cận, độ trễ và quyền phân phối theo ED-13. Kiểm lại khi thay phiên bản hoặc thêm extension. |
| Nguồn dữ liệu và trao đổi | SQLite giữ bản làm việc. Từ một mốc đã ghi bền, tạo bộ tệp dự án có ID, nội dung, quan hệ, mốc và tài nguyên. Lõi tự sao lưu cuối phiên hoặc tạo bù đầu phiên sau. Xuất chương Markdown dùng luồng trao đổi văn bản. Nhập tệp văn bản rời áp dụng khi được chốt theo định dạng. | Áp dụng ca ghi, ngắt, tạo bù, nhập lặp và phục hồi của 10. Kiểm riêng bản đã báo lưu trong SQLite và dự án dựng lại từ mốc tệp. Nội dung và quan hệ đối chiếu trước khi dựng lại chỉ mục. |
| Hợp đồng Document | ID ổn định, tiêu đề có thể trống, quan hệ với tác phẩm/quyển bổ sung sau. Có revision, thứ tự, ngôn ngữ và nội dung. Cảnh/đoạn có ID khi cần neo. Lưu riêng các mốc bản đang viết, bản biên tập và bản đã đăng nếu cung cấp mốc. | Chuyển nháp vẫn giữ ID. Nếu có nhiều cửa sổ, kiểm tra revision trước khi ghi hoặc giới hạn một phiên ghi. Thử đổi tên, di chuyển, dữ liệu cũ và đọc schema mới bằng chế độ an toàn đã định. |
| Điểm xác nhận lưu | Hiện **Đã lưu trên máy** sau khi giao dịch SQLite ghi bền. Ghi mốc sao lưu và lỗi tạo bộ tệp riêng. Khi ghi lỗi, giữ bản hoàn chỉnh gần nhất và phần chưa lưu còn có thể khôi phục. | Tiêm lỗi trước và sau điểm xác nhận, lúc lập chỉ mục và khi sao lưu. Kiểm hết chỗ, mất quyền ghi, thử lại và đóng đột ngột. Mỗi bản đã xác nhận phải mở lại đúng. |
| Nhập, xuất và nâng cấp | Xem trước, nhập vào vùng tạm, phát hiện trùng/xung đột, rồi đưa vào kho theo tác vụ có ID. Giữ tệp nguồn. Chốt cách diễn đạt phân cảnh, gạch chân, liên kết và ký hiệu khi xuất Markdown. | Nhập lặp có kết quả có thể giải thích. Ca Markdown thật so nguồn, bản mở lại và trình đọc đích. Xuất được văn bản đọc được và gói sao lưu đầy đủ. Nếu có kho Altair trong phạm vi hỗ trợ, thử sao chép để chuyển tên/đường dẫn trước khi đụng kho gốc. |
| Unicode, tìm kiếm và neo | Bảo toàn chuỗi nhập. Dùng khóa so sánh NFC theo chức năng và ánh xạ về ký tự gốc. Phép tìm gần đúng có quy tắc riêng. Neo dùng ID đoạn, trích dẫn, văn cảnh và revision khi cần. | Thử Telex/VNI, dấu tổ hợp, emoji ghép, khoảng trắng đặc biệt và IME Đông Á. Khi neo mơ hồ, giữ chú thích và hiện **Cần gắn lại**. Có trạng thái khi chỉ mục đang xây hoặc lỗi thời. |
| Quyền và bề mặt tấn công | Điều tiết quyền hệ thống tệp qua tiến trình có trách nhiệm, kiểm đầu vào IPC, lọc clipboard và trình xem Markdown/HTML. Giới hạn truy cập khi giải nén, xét đường dẫn thoát thư mục, dung lượng bất thường, tệp đính kèm và liên kết mở ra ngoài. | Thử nhập gói lỗi, HTML có nội dung chủ động, bản cài không hợp lệ, quyền tệp và kết nối trên bản đóng gói. Ký và lưu dấu vết build phân phối. |

### Thử giá trị tra lại ngữ cảnh

Các ca dưới đây dùng để thử giả thuyết sản phẩm bằng mẫu hoặc nguyên mẫu hẹp. Phạm vi beta dùng theo bảng ở §2.

- Dùng một hồ sơ thực thể, một thuộc tính thay đổi theo mốc, hai cảnh và nguồn đã được tác giả xác nhận. Truy vấn “Ở cảnh này ai đang giữ vật phẩm?” trả giá trị, phạm vi hiệu lực và nguồn. Trả **Chưa xác định** khi thiếu thứ tự hoặc chứng cứ.
- Thử riêng ba trục của hồ sơ 02. Sự kiện chuyển giao xảy ra trước, một cảnh hồi tưởng kể lại sau, từng nhân vật hoặc độc giả có thể biết ở mốc khác. Mỗi lần thuật lại dẫn về cùng sự kiện và phạm vi bản kể của nó.
- Đổi vị trí kể một cảnh, đổi mốc xảy ra và sửa câu giữ nguyên nghĩa thành ba phép thử. Hiển thị cảnh và dữ kiện chịu tác động cùng căn cứ. Tác giả duyệt hoặc bỏ qua. Giữ bản nguồn và các nhận định đã xác nhận.
- Đo công ghi thêm nguồn và thời gian tra lại. Mở rộng Wiki/Timeline dựa trên mức dùng lại ngoài buổi hướng dẫn, độ đúng của nguồn và công bảo dưỡng trong nhịp viết.

*Căn cứ thiết kế — hồ sơ 01 §4–5, 02 §2 và §7–12, 03 ED-05/08/09/12/13, 04 NN-01–11, 05 DL-07/11/13 và 07 §1–3.*

## 4. Nghiệm thu và đo lường

| Nhóm nghiệm thu | Tập thử và kết quả phải ghi | Căn cứ |
| --- | --- | --- |
| Hai đường vào và viết | Chương Việt khoảng 2.000 tiếng, chương Anh và nháp mới. Mở đúng đoạn, gõ dòng đầu, đổi chế độ viết, tra nguồn khả dụng và quay lại. Kiểm bàn phím, phông dự phòng, tỷ lệ Windows, trình đọc màn hình, nhãn Việt–Anh và phím tắt lúc IME hoạt động. | KT-ED-01/02, KT-NN-01/04, SD-02, HP-01/06/07 |
| Duyệt và quay lại | Tìm, sắp xếp, lọc, đổi trang ở Thư viện. Mở mục và quay về đúng ngữ cảnh. Kiểm Duyệt nhanh với Chương và mở rộng sang Wiki/Ý tưởng theo đợt giao. | [16 · Ca kiểm điều hướng](Lilikan-16-Ban-do-trang-va-dieu-huong.md#ca-kiểm-điều-hướng) |
| Toàn vẹn ghi/đọc | Bản A đã lưu, bản B đang ghi. Tắt ở từng điểm của chuỗi ghi. Thử mở hai cửa sổ, máy ngủ, tệp bị khóa, mất quyền ghi và đầy ổ. Mọi B đã xác nhận mở lại đúng. | KT-ED-03, DL-03/04/09 |
| Sao lưu và nâng cấp | Thử sao lưu cuối phiên, ngắt khi ghi bộ tệp và tạo bù đầu phiên sau. Dựng lại dự án trong thư viện trống, kiểm ID, phiên bản, mốc, liên kết và tài nguyên. Thử cài lại, đổi máy, nâng cấp từ bản hỗ trợ và phục hồi khi migration bị ngắt. | KT-ED-06, ED-08/12, DL-05/13, 10 §6 |
| Nhập/xuất và đa ngôn ngữ | Chương có thơ, ngoặc, chữ nghiêng, phân cảnh, bảng hoặc thông báo hệ thống, dấu tổ hợp, chữ Đông Á. Dùng ma trận vi-VN, en-US/en-GB, es-419, pt-BR, id-ID, fr-FR, de-DE, ja-JP, ko-KR, zh-Hans. Kiểm trình đọc đích và phần chuyển đổi có chủ ý. | KT-ED-02/05, KT-NN-01/04/05, DL-02/12 |
| Tìm và tra nguồn | Tập truy vấn có đáp án chứa tên trùng từ phổ thông, tên gần nhau, NFC/NFD và biến thể đã biết. Đo top 1/top 5 và khớp sai. Nếu phát hành neo, thử chèn, nhân đôi, dời và xóa đoạn. Nếu phát hành dịch, thử nguồn đổi sau lần rà và giới hạn gói. | TT-01/02/03/12, KT-ED-04, KT-NN-02/03 |
| Hiệu năng và ổn định | Đo 8/16 GB theo cấu hình ghi rõ, khởi động nguội/ấm, thư viện 20 và 2.000 chương. Dùng máy chuẩn 8 GB và tập lớn theo 12 §4. Kiểm chương 20.000 từ, IME, cuộn, tìm, lưu và tác vụ nền. Thử phiên chạy dài 8 giờ. | KT-ED-07, KT-NN-06, HP-01/02/05/09/10, ĐO-01 |

| Câu hỏi | Dữ liệu quyết định | Mốc đề xuất |
| --- | --- | --- |
| Có viết được ngay? | SD-02 tính trên lượt có ngữ cảnh hợp lệ. HP-01 đo tới lúc vùng viết nhận đầu vào. Buổi quan sát ghi hành động có ích đầu tiên. | Mục tiêu nghiên cứu là ít nhất 10/12 người tự hoàn thành mỗi đường vào. Mục tiêu kỹ thuật Windows là mở nguội đến lúc sửa được chương gần nhất trong 2 giây trên máy chuẩn 8 GB theo 12 §4. Ghi độ trễ mở ấm để so với đường cơ sở. |
| Có tìm lại và dùng được điều đã ghi? | TT-01 tách rỗng, lỗi và đang dựng chỉ mục. [TT-02](Lilikan-05-Chi-so-su-dung-va-hieu-nang.md#tt-02-mau-so) dùng lượt có kết quả dùng được và biết kết cục, kèm độ phủ. TT-12 kiểm đúng nguồn. TT-03 thêm khi có tra ngữ cảnh. | Mục tiêu nghiên cứu là 9/12 người về đúng chỗ viết sau khi tìm nguồn. Mục tiêu kỹ thuật là p95 ≤ 200 ms tới nhóm kết quả đầu trên tập khoảng 20.000 tài liệu và 20 triệu từ đã lập chỉ mục theo 12 §4. Ghi phạm vi truy vấn, số ca và lượt tự dùng lại. |
| Lưu và phục hồi có đáng tin? | DL-03/04/09 theo lần ghi bền, lần khôi phục và sự cố mất dữ liệu. DL-02 theo tác vụ nhập/xuất, định dạng và kết quả một phần. | Tất cả ca toàn vẹn và nâng cấp trong phạm vi phải đạt. Dừng giao build nếu mất dữ liệu đã báo lưu, hỏng dữ liệu tái hiện được hoặc mất đường đọc/khôi phục ở bản nâng cấp hỗ trợ. |
| App ổn định và có ích qua nhiều tuần? | HP-10 theo phiên app có kết quả quan sát. ĐO-01 đo chi phí và độ tin cậy của hệ đo. SD-06 dùng D7–13 và D28–34, tách người quay lại để viết. | Chặn hồi quy tái hiện ở luồng nòng cốt. Với một nhóm có ít nhất 20 tác giả đủ thời hạn quan sát, mốc thử là ≥ 50% tự quay lại viết ở D7–13 và ≥ 30% ở D28–34. Báo mẫu số và dữ liệu thiếu của từng cửa sổ. |

Dùng [ma trận luồng sử dụng](../phat-trien/ma-tran/Lilikan-Ma-tran-luong-su-dung-2026-11-20.xlsx) để chọn dữ liệu và ca liên mô-đun. Luồng L01–L04 và L06–L07 kiểm đường vào, viết/lưu và tìm lại. Giữ thứ tự mở thường, Viết tiếp và lối dự phòng theo [09](Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01) và [17](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Đối chiếu KT01–KT06 với phạm vi Windows V1 đã chốt. Phần nhập tệp rời trong KT05 được chọn khi định dạng và luồng tương ứng đã được chốt. Chọn KT07–KT20 theo tính năng và phép đo thực sự có trong bản thử. Tần suất và độ khó trong ma trận là giả thuyết để chọn mẫu. Kết quả nghiệm thu ghi theo bản dựng, thiết bị và dữ liệu đã chạy.

Các mốc nghiên cứu dùng để quyết định đợt thử. Đọc mục tiêu kỹ thuật cùng kết quả đo trên bản đóng gói theo 12 §4. Báo p95 khi có ít nhất 100 lượt hợp lệ mỗi nhóm so sánh theo hồ sơ 05. Với mẫu nhỏ, báo số ca, trung vị, lớn nhất và lỗi.

**Dữ liệu đo** — V1 đề xuất giữ thống kê cá nhân và chẩn đoán trong máy. Gói hỗ trợ có bản xem trước, chỉ ghi phiên bản, mã tác vụ/lỗi, thời lượng và nhóm cấu hình cần thiết. Loại nội dung, truy vấn gốc, chuỗi phím, tên tệp, đường dẫn và địa chỉ kho. Nghiên cứu qua nhiều ngày cần sự đồng ý và thời hạn giữ đã thông báo. Ghi riêng dữ liệu thiếu và người rút. Theo hồ sơ 05, gộp hoặc ẩn nhóm dưới 20 người hay thiết bị độc lập khi chia sẻ bảng tổng hợp. Quyết định 02/12: về sau app gửi số lần dùng từng chức năng về trang quản lý **khi người dùng đồng ý**, hỏi một lần, chỉ mã chức năng và con số theo lô tuần có xem trước; V1 chỉ ghi trên máy ([đặc tả 02/12 §10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke)).

Thử nghiệm Node/ICU trong 04 cung cấp mẫu tái hiện Unicode. Cần chạy trên bản Lilikan đóng gói để xác nhận editor, bộ gõ, lưu, xuất và hiệu năng. *Căn cứ nghiệm thu — hồ sơ 03 §2–4, 04 §3 và §5, 05 §2–5.*

## 5. Thị trường, phân phối và chương trình thử với tác giả

### Định vị và tệp mở đầu

Lilikan dành cho tác giả đang viết truyện dài và cần vào lại bản thảo nhanh, tìm đúng chi tiết cũ rồi trở về mạch viết. Mời người có việc cụ thể trong 14 ngày tới, chẳng hạn viết chương mới, quay lại truyện sau gián đoạn hoặc sửa đoạn phụ thuộc chương đã đăng. Tuyển cả người tổ chức bằng tài liệu rời lẫn người đã có Wiki/bảng tính. Phân biệt người đang viết tích cực với người mua chỉ vì quan tâm đến công cụ viết.

| Thói quen hiện tại | Ma sát chuyển đổi | Cách kiểm chứng lý do chuyển sang Lilikan |
| --- | --- | --- |
| Word, Docs hoặc một thư mục chương | Có sẵn tệp đã biên tập và đường chia sẻ. | Nhập vài chương và tiếp tục một nhiệm vụ thật. Ghi số phút sửa tay và những định dạng khiến họ quay về công cụ cũ. |
| Editor tập trung | Mở nhanh và giao diện quen. | Đo từ mở app tới chỗ có thể gõ, rồi từ yêu cầu tra cứu tới lúc trở lại chỗ viết. |
| Scrivener hoặc bộ Wiki, Timeline riêng | Đã bỏ công sắp đặt và duy trì dữ liệu. | Dùng phần nhỏ của dự án để chứng minh tìm được chi tiết theo nguồn với ít công nhập. So một lần tra trong chương hiện tại và một lần tra ở chương cũ. |
| Cộng tác bằng email và bản Word | Đồng nghiệp dùng định dạng quen và lịch sử góp ý sẵn có. | Thử xuất chương theo định dạng đã có, quan sát người nhận mở và dùng. Chọn DOCX/đối chiếu bản sửa cho đợt sau nếu trở ngại lặp lại. |

### Các đợt thử với đầu ra có thể quyết định

| Đợt | Thiết kế | Bằng chứng và quyết định |
| --- | --- | --- |
| Khám phá | Đề xuất 12 ca quan sát với bản thảo thật. Để tác giả làm trên công cụ hiện dùng trước khi thử Lilikan. Đổi thứ tự và dùng hai nhiệm vụ tương đương khi có thể để giảm hiệu ứng học. | Ghi điểm gián đoạn, phút sửa tay, lý do cần tra, công duy trì ghi chú và phần dùng nhất. Dùng để khóa thứ tự ưu tiên và ngưỡng ở §4. |
| Beta kín | Mời 30–40 tác giả đủ điều kiện. Khuyến khích thử bằng bản sao một phần truyện trước khi đưa vào dự án thật. Onboarding theo nhóm nhỏ, báo lỗi tự nguyện và quan sát D7–13, D28–34. | D0 là hành động hữu ích đầu tiên trên dữ liệu thật, như lưu một sửa đổi đã xác nhận hoặc nhập và dùng một chương cho việc đang làm. Đếm riêng người được mời, người bắt đầu, người đủ thời hạn và người tự quay lại viết. Nếu chuyển đổi thấp ở bước nhập, sửa luồng nhập trước khi mở thêm kênh. |
| Kiểm giá và giao dịch | Công bố rõ một giá tại một thị trường đã đủ điều kiện. Đề xuất thử quyền dùng một lần với thời gian dùng thử 14 ngày, trong đó tác giả có thời gian làm ít nhất một việc thật. | Mốc học ban đầu là ≥ 6 giao dịch còn hiệu lực sau thời hạn quan sát hoàn tiền trong ≥ 30 người dùng đủ điều kiện đã thấy giá. Báo n/N, thời hạn, số hoàn tiền và lý do. Bổ sung người đúng tệp nếu beta có ít người đủ điều kiện. Một tín hiệu nhỏ đủ để xem xét đợt bán giới hạn. Dữ liệu theo tháng quyết định có mở rộng hay không. |
| Phát hành có kiểm soát | Một trang giới thiệu, video ngắn về hai đường vào, bản cài ký, hướng dẫn chuyển một phần truyện và một ví dụ được phép phân phối. Dùng hai kênh có tín hiệu tốt nhất trong beta. | Đo lượt tải, kích hoạt, dùng lại, trả tiền, hỗ trợ, hoàn tiền và giới thiệu theo nhóm tải. Đọc cùng chi phí trên đơn và sức tải hỗ trợ. Tăng phân phối sau khi kết quả lặp lại qua nhiều nhóm. |

Kênh thử đầu gồm tiếp cận trực tiếp tác giả, nhóm viết truyện có cho phép tuyển người thử và giới thiệu giữa tác giả. Royal Road là một ứng viên cho nhóm tiếng Anh theo hồ sơ 06. Kiểm quy tắc cộng đồng trước khi mời tham gia. Landing page giải thích rõ Windows được hỗ trợ, cách nhập, cách lưu, dữ liệu nào rời máy, giá và điều khoản chỉ khi có kênh bán đã xác định.

Theo dõi từng bước từ tiếp cận, tải, mở app và dùng bản thảo thật đến quay lại làm việc, giao dịch còn hiệu lực và giới thiệu. Thống nhất đơn vị đếm và dùng cùng cửa sổ quan sát cho từng nhóm tải. V1 giữ sự kiện trong máy. Đo chuyển đổi qua hồ sơ thử có đồng ý, số lượt tải, đơn hàng và khảo sát tự nguyện. Báo rõ phần dữ liệu thiếu khi chưa nối được các bước.

**Bằng chứng thị trường** — 06 và 08 hỗ trợ chọn vấn đề, đối thủ và tình huống thử. Dữ liệu ISBN đo bản ghi sách, còn mẫu RevenueCat/Sensor Tower nằm ở thị trường ứng dụng mobile hoặc thuê bao. Dùng mẫu phỏng vấn và các nghiên cứu N01, M01 để chọn tác vụ. Dùng số người tiếp cận được, tỷ lệ dự án hoạt động, tỷ lệ quay lại và giao dịch theo từng kênh của Lilikan để ước lượng cơ hội thương mại sau beta.

## 6. Mô hình kinh doanh, nguồn vốn và hiệu quả mỗi đơn

### Đề xuất gói bán

- Thử bán quyền dùng một lần cho một phiên bản chính. Trước khi bán, chốt thời hạn cập nhật, vá bảo mật, nâng cấp lớn, số máy, cơ chế đổi máy, điều kiện hoàn tiền và cách đọc/xuất nếu license hết hiệu lực hoặc dịch vụ ngừng.
- So kênh trực tiếp với cửa hàng hoặc dịch vụ đứng tên bán. Đo phí tổng, khả năng bán tại thị trường mục tiêu, chứng từ, kiểm soát giá, xử lý hoàn tiền, nhu cầu kích hoạt và trải nghiệm đổi máy. Viết rõ bên nhận tiền, bên cấp quyền dùng và bên chịu trách nhiệm với khách.
- Phương án giá 10–20 USD hoặc 500.000 đồng là điểm thử từ hồ sơ 06/07. Chọn một giá công khai cho nhóm thử đã định. Ưu tiên dữ liệu giao dịch và khả năng dùng lại của khách.

### Các phép tính để quyết định

| Kịch bản | Kết quả và cách dùng |
| --- | --- |
| 30–100 lượt tải mới/tháng ở kênh mới, tỷ lệ mua giả định 10% | 3–10 đơn từ nhóm tải mới, sau khi nhóm có đủ thời gian quan sát. |
| Muốn có 40 đơn/tháng từ nhóm tải mới | Cần 2.000, 800, 400 hoặc 200 lượt tải tương ứng tỷ lệ 2%, 5%, 10% hoặc 20%. Các nhóm tải cũ có thể mua sau. |
| 40 đơn/tháng × 500.000 đồng | 20 triệu đồng/tháng, tương đương 240 triệu đồng/năm nếu duy trì đều, trước chi phí. |
| Giá thuần minh họa 500.000 đồng/đơn trước hoàn tiền | Trừ hoàn tiền kỳ vọng 25.000 đồng (giả định 5%), phí giao dịch bình quân 30.000, hỗ trợ biến đổi 45.000 và chi phí thu hút 80.000. Còn 320.000 đồng đóng góp trước chi phí cố định. Các khoản phí và thuế phải thay bằng số liệu theo kênh. Nếu giá hiển thị gồm thuế gián thu, dùng giá sau khi loại phần thu hộ trong công thức. |
| Duy trì 30 triệu đồng chi phí cố định/tháng, đóng góp 320.000 đồng/đơn | Cần khoảng 94 đơn/tháng để bù chi phí duy trì. 40 đơn đóng góp 12,8 triệu đồng/tháng theo giả định. Mốc 94 đơn không bao gồm thu hồi chi phí phát triển. |

Đo chi phí thu hút trên đơn cùng kỳ quan sát và tách công hỗ trợ theo phiên bản. Với tiền bán một lần, theo dõi chi phí phục vụ khách còn sử dụng theo tuổi nhóm mua. Mô hình trên dùng chi phí hỗ trợ biến đổi kỳ vọng cho mỗi giao dịch. Thay bằng số đo sau đợt trả phí và dự phòng khoản hỗ trợ đã hứa. Dòng tiền thực phải phản ánh kỳ trả tiền của kênh, thời gian giữ tiền, phí hoàn, thuế và dự phòng. Nếu sản lượng và biên đóng góp chưa đạt, giữ nhóm bán giới hạn, điều chỉnh phạm vi hoặc dừng chi phí tăng trưởng.

### Trần vốn minh họa cho đợt phát triển

| Phương án nguồn lực | Chi phí giả định và thời gian | Tổng minh họa |
| --- | --- | --- |
| Nhóm nhỏ đủ vai trò | 24 tuần, chia sáu kỳ bốn tuần. 3,5 nhân sự quy đổi toàn thời gian, khoảng 84 người-tuần. 135 triệu đồng/kỳ cho nhân sự, 8 triệu/kỳ cho công cụ, máy thử hoặc vận hành thử, 42 triệu một lần cho các hạng mục như tư vấn, ký phát hành và chuẩn bị nghiên cứu. Dự phòng 15%. | 1.035 triệu đồng, trong đó 135 triệu là dự phòng. |
| Nhóm tinh gọn | 32 tuần minh họa, tám kỳ bốn tuần. Khoảng 1,75 nhân sự quy đổi, 56 người-tuần. 61 triệu/kỳ gồm nhân sự và vận hành, 24 triệu một lần, dự phòng 15%. Dùng phạm vi V1 hẹp hơn và đặt lịch hỗ trợ ít đợt hơn. | 588,8 triệu đồng, trong đó 76,8 triệu là dự phòng. |

Cả hai là mô hình hoạch định, cần thay bằng lương, báo giá và tiền thực có. Ghi riêng công chủ dự án, tiền mặt phải chi và phần thuê ngoài. Chỉ cấp ngân sách đến mốc kế tiếp khi chủ dự án duyệt bằng chứng, nhân lực và lượng tiền còn đủ cho bảo trì hoặc đóng đợt thử an toàn. Tính runway theo mức chi thực và dòng tiền bảo thủ. 40 đơn/tháng ở giá thăm dò là một mốc kiểm chứng thương mại, chưa đủ để dùng làm nguồn tài trợ cho kế hoạch phát triển 24 tuần.

*Căn cứ thương mại — hồ sơ 06 §2–6, 07 §1.4 và Phụ lục B, 08 nhóm thị trường và nghiên cứu người viết.*

## 7. Pháp lý, sở hữu trí tuệ, quyền riêng tư và phát hành

Danh sách dưới đây dùng để giao việc và thu bằng chứng cho từng bản phát hành. Bắt đầu các việc về chủ thể, nhãn hiệu và quyền mã nguồn trong hai tuần đầu vì kết quả có thể đổi phạm vi build hoặc thị trường.

| Trước mốc | Công việc | Người chịu trách nhiệm và bằng chứng đầu ra |
| --- | --- | --- |
| Công bố thương hiệu | Tra Lilikan, dấu hiệu gần âm/chữ và logo tại lãnh thổ định bán. Rà nhóm hàng hóa/dịch vụ tương ứng. Xác định chủ thể nắm quyền và người nhận thông báo. Kiểm tên miền và tên cửa hàng riêng. | Chủ dự án và tư vấn sở hữu trí tuệ. Hồ sơ gồm ngày, lãnh thổ, trạng thái, chủ sở hữu, kết quả tương tự và quyết định dùng/đăng ký/điều chỉnh. |
| Gửi bản cài ra ngoài | Xác minh quyền dùng mã cũ, thiết kế, prototype, đóng góp thuê ngoài, tệp mẫu, bìa, font và từ điển. Đối chiếu lockfile với binary thật, nội dung tải sau cài và thành phần có thể đi vào bản xuất. Lập SBOM, NOTICE và lưu bản license theo version. | Kỹ thuật phát hành và tư vấn. Sổ nguồn gốc ghi nguồn, phiên bản, chủ thể, quyền phân phối/nhúng, nghĩa vụ source, file thuộc artifact nào và chứng cứ. Thành phần chưa rõ quyền cần được làm rõ hoặc thay trước gói phân phối. |
| Nhận tác giả và dữ liệu hỗ trợ | Lập sơ đồ cho kho local, update, website, email hỗ trợ, chẩn đoán, checkout và kích hoạt nếu có. Với mỗi luồng, nêu dữ liệu, đích, bên xử lý, quyền đọc, hạn giữ, cách xóa và xử lý sự cố. Thử offline và quan sát mạng trên gói thật. | Kỹ thuật bảo mật, hỗ trợ và tư vấn. Có bản đồ luồng, kiểm thử mạng, chính sách riêng tư khớp hành vi, mẫu đồng ý nghiên cứu và hướng dẫn tác giả xem phần sẽ gửi. |
| Bán tại Việt Nam nếu được chọn | Chốt chủ thể phát hành, đăng ký kinh doanh/thuế và vai trò người bán. Đối chiếu nghĩa vụ thương mại điện tử của kênh, ngôn ngữ hợp đồng, thông tin trước mua, chứng từ, hỗ trợ và hoàn tiền theo bộ nguồn 07. | Chủ dự án, tư vấn pháp lý và kế toán. Hồ sơ theo kênh, quyết định chủ thể, văn bản/tài liệu đã đối chiếu, bản điều khoản có phiên bản, giao dịch đã thử tới chứng từ và hoàn tiền. |
| Bán tại thị trường bổ sung | Với Mỹ, rà quyền với tên, người bán, điều khoản, nghĩa vụ tiêu dùng/thuế theo địa bàn, bảo mật và kênh. Với EU, rà VAT, nội dung số, rút khỏi giao dịch, khả năng tiếp cận và CRA đối với cấu hình cụ thể. Kiểm khả năng bán theo lãnh thổ của checkout. | Chủ dự án và tư vấn tại thị trường. Mỗi thị trường có một hồ sơ quyết định, căn cứ đối chiếu có ngày và người duyệt, kiểm thử checkout cùng địa bàn. |
| Bản cập nhật đầu tiên | Bản dựng có nguồn truy vết, kênh nhận lỗi, cách chuyển dữ liệu, phát hành theo đợt, dừng phân phối, phục hồi và rollback tương thích dữ liệu. Phân quyền và lưu giữ khóa ký. | Kỹ thuật và QA. Có bản sao an toàn trước migration, bằng chứng đọc/xuất và phục hồi khi nâng cấp gặp lỗi. |
| Mở luồng mới | Git/remote cần xem trước tệp và lịch sử sẽ đẩy. AI cần quyền đối với đầu vào, giới hạn xử lý, thời hạn giữ và mục đích huấn luyện. Plugin cần quyền truy cập và quy trình thu hồi. Hosting/chia sẻ cần điều khoản nội dung, cơ chế khiếu nại và quy trình quản lý dữ liệu. | Chủ công việc, kỹ thuật và tư vấn. Hồ sơ riêng cho từng luồng, áp dụng trước khi đưa ra ngoài hoặc nhận dữ liệu thực tế. |

**Hồ sơ sẵn sàng phát hành** — Lưu phiên bản giao cho khách, hash/gói ký, SBOM/NOTICE, kết quả kiểm bảo mật và toàn vẹn, điều khoản đang hiển thị, bản đồ mạng, bằng chứng thử checkout, quyết định thị trường, hướng dẫn khôi phục và đầu mối nhận sự cố. Các vụ việc trong 07 giúp xác định ca thử. Ví dụ, kiểm quyền với thành phần đóng gói như Artifex/Hancom, kiểm thiết kế thanh toán và hoàn tiền như các hồ sơ Adobe/Epic, kiểm các trường chẩn đoán và quyền truy cập như Avast/Ring, thử phục hồi sau cập nhật như tình huống CrowdStrike. Giữ tư cách và giai đoạn của từng vụ theo tài liệu gốc.

**Phạm vi xác minh.** Hồ sơ 07 ghi tra cứu sơ bộ và các việc pháp lý cần kiểm. Rà theo bộ cài Windows V1 ở 12, chủ thể phát hành, thị trường, kênh và luồng dữ liệu thực tế. Chi tiết và dẫn chiếu gốc nằm ở hồ sơ 07 §1–4 và các phụ lục.

## 8. Lộ trình triển khai và điều kiện chuyển đợt

Mốc tính từ ngày dự án cấp người và ngân sách. 24 tuần là kịch bản theo nhóm 3,5 nhân sự quy đổi toàn thời gian. Các bước kỹ thuật, tuyển tác giả và chuẩn bị thương mại có thể chạy song song. Mốc phát hành di chuyển theo thời gian đủ để quan sát tác giả, điều kiện của kênh bán và chất lượng build.

Cột mốc dưới đây dẫn sang giai đoạn tương ứng ở [14 · Phân rã công việc và thứ tự triển khai](Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md) §2. Việc chuẩn bị giai đoạn sau có thể chạy đồng thời. Giao beta hoặc thu tiền theo điều kiện chuyển giai đoạn.

| Mốc | Sản phẩm và kỹ thuật | Kinh doanh và pháp lý | Bằng chứng để sang đợt tiếp |
| --- | --- | --- | --- |
| **Tuần 1–2 · Khởi động** · Giai đoạn 0–1 | Kiểm kê repo, dữ liệu mẫu có quyền, khả năng build và phiên bản dữ liệu đã dùng. Dựng bản thử Tiptap trên stack Windows V1. Đặt máy chuẩn và thử cách tiêm lỗi ghi. | Bắt đầu tuyển đúng tệp, ghi chi phí thực, chốt vai trò và người duyệt. Mở rà tên, chủ thể bán, quyền dùng mã và tài nguyên. | Có phạm vi, ngân sách tới mốc kế, hợp đồng triển khai cho luồng đầu, kết quả thử editor, sổ rủi ro và đầu việc có trách nhiệm. |
| **Tuần 3–8 · Alpha nội bộ** · Giai đoạn 2 | Dựng một luồng từ nháp vô danh đến lưu, đóng, mở lại và xuất. Thêm luồng viết tiếp đúng chỗ, sửa cơ bản, thử lỗi ghi và thang đo local. Dùng bộ mẫu trước. | Quan sát tác giả dùng công cụ đang có. So bản mẫu giao diện và đo hai đường vào. Kiểm nguồn dependency trước khi đóng gói ngoài đội. | Hai đường vào chạy trên bản cài nội bộ. KT-ED-01–03 đạt ở phần được xây. Có đường cơ sở hiệu năng, kết quả gõ và thử ngắt. Xử lý lỗi editor và giao dịch lưu gây chặn trước khi mở beta. |
| **Tuần 9–12 · Chuẩn bị beta** · Giai đoạn 3 | Hoàn thiện nhập/xuất dự án, sao lưu theo phiên, khôi phục vào thư viện trống, tìm cục bộ, giao diện Việt–Anh và quyền truy cập. Chạy KT-ED-05/06/07, ca NN liên quan và kiểm quyền gói cài có ký. | Chốt mẫu tuyển, quyền dùng dữ liệu thử, tài liệu hướng dẫn, kênh hỗ trợ và bản mô tả quyền riêng tư. Chuẩn bị danh sách người thử. | Có bản phục hồi đã thử trên thư viện trống, quy trình cài lại, gói cài đã kiểm thành phần, bản ghi mạng và luồng thử trọn vẹn. Hoàn thành các điều kiện trước khi dùng thư viện thật. |
| **Tuần 13–20 · Beta kín** · Giai đoạn 4 | Cho tác giả vào nhóm từ tuần 13–15. Sửa onboarding và lỗi dữ liệu theo từng build. Thử tra theo chương với nhóm chọn lọc và lấy đủ thời gian quan sát tới D28–34. | Hoàn thành 12 bài thử quan sát, đo lại qua chương thật. So kênh tuyển và điều kiện bán. Chốt giá sẽ đưa ra, thị trường, vai trò kênh và quy trình hỗ trợ trước giao dịch. | Có kết quả dùng lại theo §4, nguyên nhân bỏ cuộc và giới hạn sản phẩm được ghi. Nếu tác giả viết tiếp nhưng ít tra, nghiên cứu công việc cần bối cảnh thêm trong beta. Nếu họ khó nhập hoặc hiếm khi quay lại, sửa nút thắt và lặp nhóm. |
| **Tuần 19–22 · Chuẩn bị V1 và thử trả phí** · Chuẩn bị giai đoạn 5 | QA trên gói ứng viên phát hành. Diễn tập migration, hạ bản theo đường hỗ trợ, lỗi mất dữ liệu, lộ chẩn đoán và sự cố checkout. | Chuẩn bị từ tuần 19. Bắt đầu thu tiền khi đã đóng các việc pháp lý của kênh/thị trường và có quyết định chuyển từ beta. Chạy mua, cấp quyền, đổi máy, hoàn tiền, chứng từ và theo dõi hỗ trợ. | Có số giao dịch đã đủ thời hạn quan sát, biên đóng góp và hồ sơ pháp lý/kỹ thuật đã ký duyệt. Kéo dài đợt nếu nhóm hoặc thời gian theo dõi còn thiếu. |
| **Tuần 23–24 trở đi · V1 giới hạn** · Giai đoạn 5 | Phát hành từng nhóm có kênh hỗ trợ được bố trí. Kiểm lỗi nghiêm trọng hằng ngày trong tuần đầu và theo dõi phiên bản được phân phối. | Duy trì kênh đem lại tác giả đủ điều kiện, báo chuyển đổi theo nhóm tải và khả năng phục vụ. Rà kết quả 7, 30 và 90 ngày sau mở bán. | Mở rộng khi tính an toàn, chất lượng hỗ trợ, dùng lại và biên mỗi đơn duy trì qua nhiều nhóm. Chủ dự án quyết định tăng phân phối, giữ giới hạn hoặc tạm dừng. |

### Thứ tự xử lý việc tranh cùng nguồn lực

1. Độ bền lưu và mở lại, sao lưu, phục hồi và khả năng mang văn bản ra.
2. Chất lượng gõ, hai đường vào, nhập một phần truyện và dấu hiệu quay lại làm chương tiếp.
3. Tra văn bản trả đúng nguồn. Sau đó kiểm tra giả thuyết về Wiki/Timeline bằng các mốc truyện và nguồn đã duyệt.
4. Chi phí hỗ trợ, bản cài, quyền phân phối, giao dịch và khả năng duy trì mỗi đơn.

Hồ sơ nhãn hiệu, quyền mã, quy tắc kênh, thiết kế nghiên cứu và chi phí bắt đầu ở tuần 1. Các việc này có người phụ trách riêng hoặc người được phân phần thời gian, trong khi kỹ thuật làm luồng viết. Nếu thiếu người, giảm số đợt thử chạy song song và phạm vi tính năng ứng viên. Giữ tiêu chí toàn vẹn, khôi phục và quyền phân phối khi đưa build ra ngoài.

### Hướng 6–12 tháng sau V1

Giai đoạn 6 ở 14 gồm các khoản đầu tư bên dưới. Thứ tự mở nền tảng theo 12.

| Chỉ mở khi có tín hiệu | Đợt đầu tư đề xuất | Kết quả để quyết định mở rộng |
| --- | --- | --- |
| Tác giả nhiều lần tra theo chương và có thể bổ sung nguồn mà vẫn giữ mạch viết | Wiki theo thời điểm, Timeline đơn giản, truy vấn thuộc tính tại mốc và cảnh báo phạm vi thay đổi | So công bảo dưỡng với thời gian tiết kiệm. Đo khớp sai, thiếu nguồn và số lần tự dùng trong một tháng. |
| Có ca thật gửi biên tập hoặc dịch và nhận lại bản khác phiên bản | DOCX hoặc gói chương + ngữ cảnh, rồi đối chiếu Việt–Anh và theo dõi nguồn thay đổi | Người nhận hiểu bối cảnh, đọc đúng phiên bản và nhập lại được bản biên tập trong phạm vi hỗ trợ. Kiểm phiên bản, neo, quyền nhúng font và nguy cơ spoiler. |
| Tệp/ngôn ngữ mới có nguồn tuyển, mẫu bản thảo và chi phí duy trì phù hợp | Cân nhắc các đợt ngôn ngữ theo 04, bắt đầu với hệ chữ và tác vụ đã có người thử | Bảng công bố khả năng theo ngôn ngữ, bộ gõ, nhập/xuất và yêu cầu trợ giúp. |
| Có nhu cầu đủ thường xuyên về nhiều máy hoặc công cụ bổ trợ | Đề án riêng cho remote/Git, mobile, plugin hay AI theo nhu cầu quan sát được | Lập mô hình xung đột và khôi phục, quyền truy cập, chi phí vận hành, pháp lý và khả năng giữ bản thảo trong luồng mới. |

## 9. Nhân sự, quản trị và vận hành

| Vai trò đề xuất | Phân bổ trong bản 24 tuần | Chịu trách nhiệm |
| --- | --- | --- |
| Chủ sản phẩm, thiết kế và nghiên cứu | 0,75 | Phạm vi, tác giả thử, trải nghiệm, quyết định thị trường, mức chi và mở/giữ từng đợt. |
| Kỹ thuật trưởng desktop và dữ liệu | 1 | Kiến trúc, ghi bền, migration, bảo mật, phụ thuộc, build, ký và phục hồi. |
| Kỹ sư editor và giao diện | 1 | Writing Studio, IME, thư viện, tìm kiếm, nhập/xuất và trợ năng. |
| QA và phát hành | 0,5 | Bộ dữ liệu có đáp án, tiêm lỗi, benchmark, kiểm tra máy sạch và đề nghị mở/chặn build. |
| Phân phối và hỗ trợ | 0,25 | Onboarding, hướng dẫn, hỗ trợ beta, funnel nghiên cứu và thử kênh. Phân phần thời gian thêm ở giai đoạn mở bán nếu cần. |
| Pháp lý, kế toán và chuyên gia theo ngôn ngữ | Thuê theo đợt hoặc khoán việc | Nhãn hiệu, quyền phân phối, người bán, thuế, điều khoản, xử lý dữ liệu và kiểm ngôn ngữ bản địa. |

### Cách điều hành

- Một bảng công việc cho sản phẩm, kỹ thuật, QA, thương mại và pháp lý. Mỗi việc có người phụ trách, thời điểm, phụ thuộc, mã yêu cầu, tiêu chí đạt và liên kết báo cáo/bản build. Duy trì nhật ký quyết định có lý do, lựa chọn và ngày rà lại. Lưu phạm vi của từng bản đã giao.
- Dùng chu kỳ hai tuần. Cuối chu kỳ demo trên bản cài, xem chênh lệch tiến độ/chi phí và cập nhật rủi ro. Thay đổi phạm vi đi kèm tác động đến thời gian, ngân sách, dữ liệu và doanh thu. Chủ dự án chốt chuyển đợt theo bằng chứng của kỹ thuật, QA và phụ trách kinh doanh/pháp lý.
- Chuỗi build kiểm tự động luồng trọng yếu, schema và corpus được phép dùng. Giữ bản đóng gói, thông tin môi trường, hash, SBOM và kết quả kiểm bên cạnh số phiên bản. Kiểm thủ công luồng gõ, bàn phím, xuất và phục hồi trên máy sạch cho mỗi bản ứng viên.
- Duy trì hướng dẫn cài, chuyển dữ liệu, sao lưu, khôi phục, xuất và báo lỗi. Mốc hỗ trợ thử gồm xác nhận nhận khiếu nại trong một ngày làm việc và phân cấp theo mức ảnh hưởng. Cam kết bên ngoài được chốt theo nhân lực thực có.

### Xử lý sự cố sau khi có người dùng

| Tình huống | Xử lý và điều kiện phục hồi nhịp phát hành |
| --- | --- |
| Nghi mất bản thảo hoặc hỏng kho | Tạm dừng phân phối build có liên quan khi có dấu hiệu đáng tin. Hướng dẫn giữ nguyên kho và tạo bản sao trước khi thử lại. Khoanh phiên bản và thao tác, phục hồi trên bản sao, kiểm tài liệu đã xác nhận lưu rồi mới phát hành lại. |
| Cập nhật làm kho cũ không mở được | Dừng triển khai đợt mới. Thông báo bản bị ảnh hưởng và cách mở/xuất. Dùng bản sao trước migration hoặc bản sửa tiến để khôi phục. QA chạy lại các phiên bản nguồn đã công bố. |
| Nghi dữ liệu đã rời máy ngoài dự kiến | Cô lập luồng, giữ chứng cứ cần thiết với quyền truy cập giới hạn. Xác định dữ liệu, số người và nhà cung cấp liên quan. Tư vấn xác định thông báo và thời hạn theo thị trường rồi kiểm bản sửa trên gói thật. |
| License, thanh toán hoặc hoàn tiền gặp lỗi | Ghi đơn/tình trạng qua kênh bán, thử lại an toàn, cấp quyền hợp lệ hoặc xử lý hoàn tiền. Giữ đường đọc, sao lưu và xuất tác phẩm. Kiểm cơ chế đổi máy và chính sách giao dịch trước khi mở bán lại. |
| Dừng sản phẩm hoặc đổi nhà cung cấp | Ghi mốc ngừng bán, hết hỗ trợ và cách lấy dữ liệu. Chuẩn bị bộ cài/trình đọc hoặc định dạng xuất có thể dùng theo chính sách đã công bố, hướng dẫn chuyển kho và xử lý cam kết còn hiệu lực. |

## 10. Rủi ro cần theo dõi

| Rủi ro | Tín hiệu sớm | Biện pháp và chủ việc |
| --- | --- | --- |
| Mất hoặc ghi đè bản thảo | Việc lưu đã báo xong nhưng mở lại khác, lỗi khi mở nhiều cửa sổ hoặc khi đầy ổ. | Kỹ thuật và QA dùng revision, kiểm điểm ghi bền, thử ngắt, fixture kho cũ và restore từ bản sao. |
| Editor sai dấu hoặc phá định dạng | Telex/VNI lỗi giữa câu, clipboard mất cấu trúc, xuất không mở đúng ở đích. | Kỹ sư editor dùng ma trận KT-ED/KT-NN và mẫu thật, khóa phạm vi được cam kết theo định dạng. |
| Wiki trở thành công nhập liệu | Người thử hoàn thành ca có hướng dẫn nhưng ít tự ghi nguồn hoặc dùng lại. | Chủ sản phẩm đo thời gian chuẩn bị/tra cứu. Thu hẹp tới ghi chú gắn nguồn hoặc tìm văn bản nếu tác giả không cần tầng phức tạp. |
| Ít người chuyển bản thảo hoặc quay lại | Nhiều tải, ít nhập thực tế, người thử trở về công cụ cũ. | Sản phẩm và phân phối quan sát nguyên nhân, sửa onboarding/nhập, thử nhóm đủ điều kiện kế tiếp rồi đọc lại D7–13 và D28–34. |
| Đơn mua có đóng góp thấp | Chi phí hỗ trợ, hoàn tiền và thu hút khách ăn hết phần thuần. | Chủ dự án đối chiếu từng kênh, giới hạn quy mô pilot, đo lại gói bán/giá/chính sách cập nhật. |
| Nhãn hiệu, giấy phép hoặc bên bán chưa đủ căn cứ | Có tên tương tự, thành phần bộ cài không rõ quyền, kênh chưa xác định trách nhiệm giao dịch. | Chủ dự án và tư vấn mở việc từ tuần 1, điều chỉnh thành phần/kênh/phạm vi khi cần, lưu xét duyệt theo từng build. |
| Phạm vi và chi vượt khả năng | Hai kỳ không hoàn thành kết quả chính, huy động người kiểm thử hoặc QA chậm. | Chuyển về luồng hẹp, lập lại lịch và trần chi. Mở rộng theo bằng chứng và nhân lực sẵn có. |

## 11. Mười ngày làm việc đầu

| Khi nào | Việc thực hiện | Kết quả bàn giao |
| --- | --- | --- |
| Ngày 1–2 | Chủ dự án chốt tệp thử, V1 dự kiến và quyền quyết định. Kỹ thuật kiểm kê build, repo, dữ liệu cũ và dependency. | Charter một trang, người chịu trách nhiệm, kỹ thuật có thể tái tạo build hiện có hoặc ghi điểm xuất phát mới. |
| Ngày 2–4 | Chuẩn bị chương Việt và Anh được phép dùng, mẫu Unicode, dữ liệu kho thử, đường cơ sở 8/16 GB và kịch bản lỗi lưu. | Corpus v0, ma trận máy, phiếu ca KT-ED/KT-NN, nơi lưu bằng chứng. |
| Ngày 3–7 | Dựng bản thử Tiptap/ProseMirror trên WebView2. Thiết kế hợp đồng Document, kiểm điểm xác nhận lưu SQLite, cách phục hồi và mốc tạo bộ tệp. Thử mở đúng chỗ và nháp vô danh. | Bản thử chạy được, kết quả kiểm editor, ca lỗi ghi lập lại được và hợp đồng luồng đầu. |
| Ngày 3–8 | Bắt đầu tra quyền nhãn hiệu và mã nguồn. Kiểm người bán và hai phương án kênh. Mời nhóm tác giả đầu và quan sát một số ca trên công cụ đang dùng. | Danh sách việc pháp lý theo mốc, giả định phí bán, danh sách người thử đủ điều kiện và ghi chép điểm nghẽn. |
| Ngày 9–10 | Chốt ngân sách Alpha, lịch, tiêu chí nghiệm thu, trách nhiệm và cách báo sự cố. Giao việc theo mức độ phụ thuộc. | Backlog đầu tiên gắn ED/NN/DL/HP, lịch demo bản cài, quyết định tiếp tục hay thu hẹp theo bằng chứng kỹ thuật và nguồn lực. |

**Quyết định cần chủ dự án chốt khi khởi động.** Phân vai sản phẩm và ngân sách, máy chuẩn kiểm Windows V1, phạm vi tương thích dữ liệu đã có, nhóm thử và thị trường được phép bán.

## 12. Hồ sơ căn cứ

| Hồ sơ | Dùng trong kế hoạch |
| --- | --- |
| [00 · Mục lục và định hướng](https://chatgpt.com/library?file_id=libfile_fc049c0bd118819186e4b7b8040315ba&account_id=personal) | Lời hứa, Document độc lập, quyết định đã chốt và phạm vi mở. |
| [01 · Quy trình sáng tác và nhu cầu tác giả](https://chatgpt.com/library?file_id=libfile_0e7e7e49847c8191a4f44a46be293108&account_id=personal) | WF-01–18, hồ sơ tác giả, ca quan sát, nhập/xuất và quay lại. |
| [02 · Thuộc tính và quan hệ trong truyện](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) | Ba trục thời gian, trạng thái, quan hệ, nguồn và độ xác lập. |
| [03 · Yêu cầu soạn thảo và nghiệm thu](https://chatgpt.com/library?file_id=libfile_ce2e40e962748191a5c7e688a27ffe10&account_id=personal) | ED-01–14, KT-ED-01–07 và điều kiện nghiệm thu editor. |
| [04 · Đa ngôn ngữ và đối chiếu bản dịch](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal) | NN-01–11, KT-NN-01–06, mẫu 10 ngôn ngữ và phép thử Node/ICU. |
| [05 · Chỉ số sử dụng và hiệu năng](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal) | Bộ đo 10 chỉ số, ngưỡng mẫu, dữ liệu cục bộ và điều kiện phát hành. |
| [06 · Thị trường và thử nghiệm sản phẩm](https://chatgpt.com/library?file_id=libfile_2e658b76f5bc8191ac5a3c2d9813e8b4&account_id=personal) | Định vị, tệp mở đầu, hướng giá, chuyển đổi và ca thị trường. |
| [07 · Thương hiệu và pháp lý phát hành](https://chatgpt.com/library?file_id=libfile_bb0527ebdc0881918a6563a313683562&account_id=personal) | Nhãn hiệu, mã nguồn, thành phần phân phối, dữ liệu, giao dịch và thị trường. |
| [08 · Danh mục nguồn tham khảo](https://chatgpt.com/library?file_id=libfile_20bc217992d48191a3ba31a477607ba1&account_id=personal) | Phương pháp, phạm vi bằng chứng, 90 mục nghiên cứu và dẫn chiếu thị trường. |
| [09 · Đặc tả tám mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md) và [11 · Phân loại dữ liệu và trạng thái](Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) | Hành vi mô-đun, các ca RS và hợp đồng chia sẻ dữ liệu. |
| [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) | Lưu trữ, sao lưu, định danh và ca phục hồi. |
| [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) | Nền tảng, stack và mục tiêu hiệu năng Windows V1. |
| [14 · Phân rã công việc và thứ tự triển khai](Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md) | Tiến độ theo phụ thuộc, mã công việc và điều kiện chuyển giai đoạn. |

Định danh nguồn chữ–số dùng trong phạm vi hồ sơ gốc. Khi chuyển nội dung vào đặc tả hoặc hồ sơ quyết định, giữ cả số hồ sơ và mã cụ thể, chẳng hạn **04 · NN-08**. Các số liệu về timeline, nhân sự, giá và ngưỡng trong kế hoạch cần được thay bằng bằng chứng đúng giai đoạn trước khi trở thành cam kết.
