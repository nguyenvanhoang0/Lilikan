# Lilikan · 14 · Phân rã công việc và thứ tự triển khai

**Thứ tự giao việc và điều kiện chuyển giai đoạn · 19/11/2026**

Tài liệu chuyển [13 · Kế hoạch phát triển](Lilikan-13-Ke-hoach-phat-trien.md) thành công việc có đầu ra và phụ thuộc. Dùng hợp đồng lưu trữ ở [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md), công nghệ ở [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) và phụ thuộc mô-đun ở [09 · Đặc tả mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md). Ước tính thời gian theo người làm và phạm vi bản giao. Đối chiếu trạng thái đầu việc với repo và bằng chứng thực tế khi khởi động.

**Phạm vi phát hành chưa chia (02/12).** Các giai đoạn dưới đây giữ làm quy trình (xác định, thiết kế nền, luồng chạy thật, thử với tác giả, bán, mở rộng). Tính năng của từng giai đoạn chờ phần chia phạm vi trên [danh mục mô-đun ở 09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun).

## 1. Hai nhóm công việc và người chịu trách nhiệm

| Nhóm | Phần việc | Người phụ trách chính |
| --- | --- | --- |
| Phát triển sản phẩm | Yêu cầu, UX, cấu trúc lưu trữ, editor, UI, logic, bộ đo, nơi ghi số liệu, kiểm thử, đóng gói, cập nhật và hướng dẫn sử dụng | Chủ sản phẩm, thiết kế, kỹ thuật, QA |
| Phát triển website và giao dịch | Giao diện web, tải bản cài, đăng ký thử nếu có, luồng mua, giao quyền sử dụng, xử lý trạng thái đơn và hoàn tiền, triển khai website | Kỹ thuật web phối hợp kỹ thuật app và người phụ trách kinh doanh |
| Công việc ngoài phát triển phần mềm | Chủ thể phát hành, thương hiệu, quyền đối với mã và tài nguyên, giấy tờ bán hàng, kế toán, điều khoản, chính sách dữ liệu, định giá, tuyển người thử, nội dung giới thiệu và hỗ trợ | Chủ dự án, kinh doanh, pháp lý, kế toán, hỗ trợ |

UX thuộc công việc phát triển sản phẩm. Người phụ trách UX xác định người dùng làm việc gì, qua những bước nào, khi lỗi họ tiếp tục ra sao. UI cụ thể hóa thành bố cục, thành phần, màu, chữ, bàn phím và trạng thái hiển thị. Việc viết trang web và nối thanh toán thuộc phát triển phần mềm. Chọn giá, người bán, cam kết hỗ trợ và nội dung hợp đồng thuộc trách nhiệm kinh doanh và pháp lý.

Mỗi đầu việc cần người sở hữu, người phối hợp, đầu ra nghiệm thu và việc phụ thuộc. Một người có thể giữ nhiều vai trò. Những việc “đồng thời” có thể xen kẽ trong cùng giai đoạn nếu nhóm nhỏ.

## 2. Bản đồ thứ tự chung

| Giai đoạn | Phát triển sản phẩm và website | Việc ngoài phát triển chạy cùng đợt | Điều kiện chuyển tiếp |
| --- | --- | --- | --- |
| **0 · Xác định bản đầu** | Chia phạm vi bản đầu trên danh mục mô-đun, hai đường vào vùng viết, dữ liệu tối thiểu và kết quả cần đo theo 12–13. Kiểm kê repo và dữ liệu mẫu. | Xác định người quyết định, mức chi, tệp thử và người có thể tuyển. Bắt đầu rà tên, quyền mã và chủ thể phát hành. | Có phạm vi bản đầu, danh sách ca dùng, bản hỗ trợ và đầu ra cần kiểm. |
| **1 · Thiết kế nền** | Thiết kế Document, hợp đồng ghi SQLite và bộ tệp dự án theo 10. Làm song song UX, bản thử Tiptap/ProseMirror theo 12, từ điển sự kiện và quy tắc UI. Chuẩn bị build nội bộ. | Rà quyền thành phần theo stack và extension, phương án phát hành, kênh hỗ trợ và nội dung giới thiệu. | Thống nhất dữ liệu, lệnh và trạng thái lưu/sao lưu. Editor vượt qua mẫu gõ trọng yếu. |
| **2 · Có luồng viết chạy thật** | Tạo nháp → viết → ghi SQLite → đóng → Viết tiếp. Nối UI, bộ đo cục bộ, thử lỗi ghi và xuất chương. Làm ca chụp bộ tệp từ mốc đã ghi bền. | Quan sát tác giả trên công cụ hiện tại. Chuẩn bị trang giới thiệu và tuyển người thử. | Có bản cài nội bộ thực hiện trọn luồng, báo đúng trạng thái và kiểm được bản đã lưu. |
| **3 · Chuẩn bị beta** | Hoàn thiện phần đã chia cho beta, phục hồi vào thư viện trống, chẩn đoán và trang tải thử. Kiểm trên máy sạch. | Hoàn thiện hướng dẫn, quyền riêng tư, quyền với gói cài, kế hoạch nghiên cứu và hỗ trợ. | Dựng được SQLite từ bộ tệp trong thư viện trống, giữ nội dung, ID, quan hệ, mốc và tài nguyên. Thử ngắt lúc lưu lẫn lúc sao lưu. Có bản cài và nơi nhận lỗi. |
| **4 · Beta và chỉnh trải nghiệm** | Sửa điểm nghẽn qua nhiệm vụ thật. So số đo trước/sau. Chuẩn bị kỹ thuật giao dịch ở môi trường thử khi chính sách bán đã rõ. | Tuyển và theo dõi người dùng có đồng ý, đo quay lại, thử mức giá, chốt người bán/kênh, điều khoản, chứng từ và hỗ trợ. | Có bằng chứng tác giả dùng lại, chi phí phục vụ, phạm vi bản bán và kết quả rà các việc áp dụng cho kênh bán. |
| **5 · Dùng thử công khai và bán giới hạn** | Hoàn thiện trang bán, tải, giao quyền, kiểm quyền dùng trong app nếu có, đổi máy, hoàn tiền và cập nhật. Thử trọn vòng bằng cấu hình thật. | Công bố giá, phạm vi quyền, chính sách cập nhật, hỗ trợ và hoàn tiền theo kết quả đã duyệt. Theo dõi giao dịch, chi phí, phản hồi và kỳ hạn cam kết. | Mua, nhận quyền, mở app, xuất dữ liệu và hoàn tiền hoạt động đúng. Có người trực hỗ trợ và khả năng dừng một bản phát hành. |
| **6 · Mở rộng** | Thêm mô-đun hoặc tính năng chưa có trong bản đã phát hành, Git/remote, định dạng bổ sung hoặc AI theo bằng chứng. Mở nền tảng theo 12. | Mở kênh, thị trường hoặc gói mới cùng việc rà nghĩa vụ và chi phí duy trì. | Mỗi phần mở rộng có ca dùng, nguồn lực, mô hình dữ liệu và tiêu chí riêng. |

Trang giới thiệu có thể chuẩn bị ở giai đoạn 1–2. Trang tải mở khi có bản cài đủ điều kiện cho nhóm người dùng tương ứng. Trang mua được thiết kế cùng quyết định gói bán ở giai đoạn 3–4, rồi mở giao dịch ở giai đoạn 5.

**Liên hệ với mô-đun ở [09](Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun).** Phần nền N1–N6 đi vào giai đoạn 1–2. Mỗi mô-đun phát triển độc lập theo đồ thị phụ thuộc ở 09 và có thể làm nguyên mẫu nội bộ bất cứ lúc nào sau khi phần nền có hợp đồng. Mô-đun nào có trong bản nào sẽ chia sau.

Phần nền cần có trước khi dùng với thư viện thật gồm thử ghi bền, FTS văn bản, tạo gói theo phạm vi và phục hồi trên kho trống. [16 · Phạm vi vỏ](Lilikan-16-Ban-do-trang-va-dieu-huong.md)

## 3. Công việc phát triển và phụ thuộc cụ thể

| Mã việc | Việc và đầu ra | Cần trước khi bắt đầu phần chính | Có thể làm cùng |
| --- | --- | --- | --- |
| PT-01 | Đặc tả phạm vi bản đầu, luồng, dữ liệu, trạng thái lỗi và tiêu chí đạt | Hồ sơ 00–05, căn cứ 09–13 và kiểm kê mã nguồn hiện có | Kiểm kê quyền và quan sát người dùng |
| PT-02 | Thiết kế UX. Sơ đồ màn hình và nguyên mẫu cho tiếp tục viết, tạo nháp, nhập, tìm, xuất, phục hồi | Luồng ưu tiên từ PT-01 | Thiết kế dữ liệu, thử editor và bộ đo |
| PT-03 | Thiết kế schema v0, giao dịch lưu SQLite, cơ chế sao lưu và định dạng bộ tệp dự án, tài nguyên, chỉ mục, migration, nơi lưu số đo | Danh mục 10, hợp đồng lưu trữ 17 và dữ liệu cần cho phạm vi PT-01 | UX, kiểm editor và định nghĩa phép đo |
| PT-04 | Nghiệm thu Tiptap 3/ProseMirror trên Windows. Gõ IME, clipboard, undo/redo, nội dung lưu, xuất và độ trễ | Stack ở 12, mẫu bản thảo và phạm vi định dạng PT-01 | PT-02/03, nền build và rà giấy phép extension |
| PT-05 | Nền UI và app. Điều hướng, thành phần chung, trạng thái, bàn phím, ngôn ngữ, đóng gói nội bộ | UX v0 và quy ước trạng thái | Logic lưu, lõi đo và editor thử |
| PT-06 | Logic kho và vòng đời Document. Tạo, đọc, sửa, ghi bền, revision, phục hồi sau ngắt, di chuyển và xóa/khôi phục theo phạm vi | Giao dịch SQLite và hợp đồng phục hồi từ PT-03. Phối hợp biểu diễn editor với PT-04 | UI tương ứng và bộ ghi số đo |
| PT-07 | Ghi và đọc số đo local. Từ điển sự kiện, nơi ghi, tổng hợp, xem/xuất chẩn đoán và kiểm sự kiện thiếu/trùng | Kết quả cần đo từ PT-01, cấu trúc nơi ghi trong PT-03 | PT-05/06 và từng tính năng sau |
| PT-08 | Luồng viết tích hợp. Tạo nháp, gõ, lưu, đóng, mở lại đúng chỗ, xuất một chương | Phần cần dùng của PT-04–07 | Kiểm toàn vẹn, kiểm UX và hiệu năng |
| PT-09 | Thư viện, tìm văn bản, nhập–xuất dự án, sao lưu tự động và dựng lại SQLite từ bộ tệp. Kiểm riêng hai đường phục hồi theo 10 | Luồng PT-08 và hợp đồng liên quan đã ổn định | Website tải thử, tài liệu, tuyển beta và kiểm quyền gói cài |
| PT-10 | Đánh dấu và tra ngữ cảnh. Ghi chú gắn nguồn, bí danh, thử trạng thái theo mốc. Giữ được neo hoặc báo cần gắn lại | ID/revision/neo, tìm nguồn và editor có hỗ trợ thao tác liên quan | Thử với tác giả và nghiên cứu Wiki/Timeline |
| PT-11 | Báo cáo và màn hình thống kê. Thống kê tác giả, báo cáo chất lượng, báo cáo nhóm thử theo dữ liệu đã kiểm | PT-07 đã có dữ liệu đúng. Định nghĩa chỉ số được chốt cho phần hiển thị | Beta và cải tiến UI |
| PT-12 | Phát hành và cập nhật. Bản ký, nâng cấp dữ liệu, máy sạch, hỗ trợ, phục hồi và kiểm từng artifact | Đóng gói có từ PT-05. Từng mốc phát hành cần ca thử tương ứng của PT-08/09 và việc ngoài phát triển | Chuẩn bị trang tải, hoàn thiện giấy tờ và bán |
| WEB-01 | Trang giới thiệu (đợt 1 web, P-W01 đến P-W13, [docs/web](../web/README.md)). Nội dung sản phẩm, ảnh/video thật khi có, phạm vi hỗ trợ, liên hệ, đăng ký quan tâm nếu cần | Lời hứa, tệp và thông điệp. Form cần xác định bên nhận, mục đích và thời hạn giữ | Giai đoạn nền hoặc luồng viết |
| WEB-02 | Trang tải thử (P-W10). Phiên bản, hệ điều hành, bản cài, hướng dẫn, ghi chú thay đổi, báo lỗi | Bản cài đạt phạm vi thử, phương án phân phối và nội dung hướng dẫn | Beta, hỗ trợ và chuẩn bị thương mại |
| WEB-03 | Trang bán và cấp quyền. Giá, checkout, xác nhận giao dịch, giao license nếu có, thay máy và hoàn tiền | Gói bán, người bán, kênh, mô hình license và danh mục dữ liệu giao dịch | Kiểm bản app ứng viên và hồ sơ bán |
| WEB-04 | Vận hành web. Quản lý phiên bản tải, theo dõi lỗi tải/checkout, tổng hợp đơn, sao lưu cấu hình và phân quyền hỗ trợ | Bắt đầu tối thiểu cùng WEB-01/02, mở rộng theo WEB-03 | Đợt thử người dùng và bán giới hạn |

PT-12 và kiểm thử bắt đầu từ bản nội bộ. Mỗi tính năng được hoàn thành bằng cả dữ liệu, logic, UI, số đo và bằng chứng thử ở mức cần thiết.

### Cách triển khai từng chức năng

| Ví dụ | Quyết định cần chốt | Phần có thể làm song song | Lúc nghiệm thu |
| --- | --- | --- | --- |
| Tạo nháp độc lập | ID, tiêu đề trống, nơi lưu, trạng thái chưa lưu/lưu lỗi và thời điểm bắt đầu đo | UI vùng viết với dữ liệu mẫu, logic tạo Document, bộ đo và ca thử | Gõ được, lưu thật, mở lại và đo được kết quả |
| Tiếp tục bản thảo | Tài liệu gần nhất, mốc con trỏ/cuộn, khi mốc hết hiệu lực, mẫu số lượt hợp lệ | UI tiếp tục, logic lấy mốc, bộ đo SD-02/HP-01 | Mở đúng tài liệu/vị trí, focus đúng, thời gian ghi tới lúc có thể thao tác |
| Nhập chương | Định dạng, xem trước, trùng ID, phiên bản, kết quả một phần và thử lại | UI chọn/xem trước, bộ phân tích, giao dịch kho và đo DL-02 | Mở được chương nhập, giữ đúng chuỗi, có báo cáo những gì đã chuyển đổi |
| Sao lưu/phục hồi | Phạm vi bộ tệp, ID, tài nguyên, mốc và cách xử lý lượt bị gián đoạn theo 10 | UI chọn đích, logic chụp/nhập, kiểm toàn vẹn và thời gian | Phục hồi riêng bản ghi bền trên máy và dự án từ bộ tệp trong thư viện trống. Thử giữ bản sao lưu cũ khi lượt mới bị ngắt |
| Tìm trong thư viện | Chế độ khớp, phạm vi, chỉ mục đang xây/lỗi thời, vị trí kết quả | UI, chỉ mục, ánh xạ ký tự, bộ truy vấn và TT-01/02/12 | Kết quả đúng, nguồn mở đúng vùng, quay lại bản thảo được |

## 4. Cấu trúc lưu trữ cần thiết kế những gì

| Lớp dữ liệu | Việc thiết kế trước | Thời điểm triển khai | Khả năng phục hồi |
| --- | --- | --- | --- |
| Nội dung gốc | Document, ID ổn định, nội dung editor, ngôn ngữ, revision, quan hệ và thứ tự | Giai đoạn 1–2 | SQLite giữ bản làm việc. Bộ tệp dự án giữ mốc, ID, nội dung và quan hệ để dựng lại |
| Tài nguyên và phiên bản | Ảnh hoặc tệp được tham chiếu, revision cần giữ, quy tắc xóa và bản có thể phục hồi | Thiết kế ở 1, làm theo tính năng từ 2–3 | Sao lưu cả tài nguyên còn được bản phục hồi tham chiếu |
| Metadata câu chuyện | Ghi chú, bí danh, cảnh, nguồn, mốc áp dụng, trạng thái xác nhận | ID và cách tham chiếu xác định sớm. Trường nào dùng thì triển khai cùng luồng đó | Giữ nguồn, ID và liên kết trong gói dự án |
| Chỉ mục/cache | Lập chỉ mục, phiên bản đã xử lý, báo đang xây, vô hiệu hóa và dựng lại | Từ lúc làm tìm/tra cứu | Có đường dựng lại từ nguồn |
| Trạng thái giao diện | Tài liệu gần nhất, con trỏ, cuộn, bố cục, ngôn ngữ giao diện | Luồng viết đầu tiên | Giữ cục bộ. Có vị trí dự phòng khi thiếu mốc hoặc vừa nhập dự án trên máy mới |
| Lịch sử làm việc cá nhân | Phiên, loại việc, tổng hợp theo ngày, đơn vị đếm, quy tắc/phiên bản đếm | Hợp đồng từ 1, số liệu tối thiểu từ 2, màn hình cá nhân từ 4 hoặc sau | Cho xuất/xóa/tạm dừng. Quyết định sao lưu lịch sử riêng với tác giả |
| Chẩn đoán local | Tác vụ, lần thử, thời lượng, kết quả, mã lỗi, phiên bản, nhóm quy mô và mẫu số | Bộ ghi từ 2 và mở rộng theo chức năng | Có hạn lưu và gói gửi xem trước. Phục hồi dữ liệu tác phẩm có thể thực hiện độc lập |
| Nghiên cứu và bán hàng | Danh sách tham gia, đồng ý, kết quả nhiệm vụ, đơn hàng, hoàn tiền, chứng từ và quyền dùng | Khi bắt đầu tuyển hoặc mở luồng giao dịch tương ứng | Người phụ trách và kênh kiểm soát truy cập, xuất và giữ theo mục đích |

PT-03 dùng danh mục ở [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) và hợp đồng ghi, vị trí Doc, cấu hình, sao lưu ở [17 · Thiết kế hợp nhất lưu trữ](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Báo **Đã lưu trên máy** theo mốc giao dịch SQLite đã ghi bền. Bộ tệp dự án tự cập nhật cuối phiên hoặc tạo bù ở đầu phiên sau, với mốc và trạng thái riêng. Nhập vào kho đã có dùng xem trước và xử lý chênh lệch. Chỉ mục dựng lại từ dữ liệu đã kiểm khi nhập.

Thiết kế định dạng bộ tệp theo yêu cầu phục hồi và trao đổi; mỗi mô-đun có bộ ghi gói riêng. Git theo từng Document và đồng bộ nhiều thiết bị có ca tương thích riêng khi mở phạm vi đó.

Đầu ra của PT-03 gồm các phần sau.

1. ID, revision, cấu trúc và phiên bản schema của Document.
2. Chuỗi ghi, điểm xác nhận lưu, thử lại, lỗi giữa chừng và ngăn hai lần ghi đè nhau.
3. Kho làm việc, định dạng bộ tệp dự án, chỉ mục dựng lại được và cách xử lý chênh lệch khi nhập.
4. Sao lưu cuối phiên, tạo bù, phục hồi khi buộc đóng, dựng lại SQLite từ tệp và nâng cấp từ dữ liệu được hỗ trợ.
5. Tài nguyên, liên kết, neo, di chuyển và xử lý xóa.
6. Nơi ghi số đo, quyền xóa, hạn giữ, tổng hợp và chi phí ghi.

## 5. Đo chỉ số, nơi ghi và nơi xem

### Thứ tự xây hệ đo

| Bước | Làm gì | Khi nào |
| --- | --- | --- |
| 1 | Định nghĩa kết quả có ích, điểm bắt đầu/kết thúc, đơn vị đếm, mẫu số và thuộc tính được phép | Khi đặc tả luồng ở giai đoạn 0–1 |
| 2 | Thiết kế dữ liệu sự kiện, mã tác vụ/lần thử, nơi ghi local, tổng hợp, hạn giữ và cách xử lý thiếu dữ liệu | Cùng thiết kế kho PT-03 |
| 3 | Xây bộ ghi tối thiểu và cách kiểm/xuất bảng dữ liệu | Cùng luồng viết PT-06/08 |
| 4 | Gắn sự kiện vào điểm kết thúc thực tế của chức năng và kiểm độ đúng | Từng chức năng được đưa vào app |
| 5 | Có báo cáo phục vụ QA, đối chiếu sự kiện mất/trùng và chi phí ĐO-01 | Trước khi dùng số liệu để quyết định build hoặc đưa beta |
| 6 | Dựng màn hình thống kê cá nhân và báo cáo nghiên cứu/kinh doanh theo nhu cầu | Khi số liệu nền đã kiểm, thường từ beta |

Ví dụ, sự kiện lưu hoàn tất lấy từ kết quả ghi bền của kho. UI hiển thị cùng trạng thái đó. Sự kiện tải file web, cài app và lần đầu viết thành công là ba mốc khác nhau và cần mẫu số riêng.

### Nơi ghi và người xem

| Dữ liệu | Nơi ghi đề xuất | Ai xem và công cụ ban đầu | Quy tắc đi kèm |
| --- | --- | --- | --- |
| Số chữ/tiếng hiện tại của tài liệu | Tính từ revision đang dùng, cache cùng phiên bản thuật toán nếu cần | Tác giả thấy ngay ở editor | Sau IME hoàn tất. Phân biệt gõ, dán, nhập và undo/redo khi tính sản lượng |
| Nhật ký viết và thói quen | Cơ sở dữ liệu cá nhân ở vùng dữ liệu ứng dụng, bên ngoài kho tác phẩm theo dõi Git | Tác giả. Màn hình tối thiểu hoặc xuất bảng trước, biểu đồ sau | Có tùy chọn tạm dừng, xóa, xuất. Vào bản sao lưu kho thành tệp riêng, mặc định bật (02/12) |
| Tốc độ, lỗi, ghi/khôi phục và tìm | Kho chẩn đoán local tách quyền và thời hạn giữ khỏi nhật ký cá nhân | QA trên máy thử. Tác giả có bản xem trước khi chủ động gửi | Thu thập trường cho phép. Mã lỗi được làm sạch. Bộ đo có thể giảm ghi khi nghẽn và phải báo phần thiếu |
| Kết quả benchmark và nghiệm thu | Hồ sơ build của dự án với báo cáo dạng bảng, phiên bản, máy và tập dữ liệu | Nhóm phát triển và QA | Mẫu số, lỗi, hủy, dữ liệu thiếu và phương pháp tính đi cùng kết quả |
| Quay lại và dùng lại trong beta | Hồ sơ nghiên cứu giới hạn truy cập, lấy từ mẫu có đồng ý, nhật ký thử tự nguyện hoặc gói tổng hợp đã xem trước | Người phụ trách sản phẩm/nghiên cứu | Có D0, cửa sổ D7–13/D28–34, người đủ thời hạn, rút tham gia và thiếu quan sát |
| Truy cập web, click tải và form | Nơi lưu tối thiểu do website hoặc dịch vụ đã chọn cung cấp | Phụ trách web và phân phối | Xác định danh mục, hạn giữ và nội dung thông báo trước khi mở. Báo rõ giới hạn suy luận từ lượt click |
| Đơn hàng, phí, hoàn tiền, quyền dùng | Kênh bán và nơi quản lý giao dịch tương ứng. Lưu liên kết đơn/quyền khi cần | Kinh doanh, kế toán và hỗ trợ theo quyền | Đối chiếu giao dịch, tránh xử lý trùng, giữ chứng từ và lịch sử thay đổi trạng thái |

Lựa chọn vật lý ở PT-03 có thể là một kho chẩn đoán riêng và một kho lịch sử cá nhân riêng. Cách này cho phép xóa hoặc gửi chẩn đoán theo mục đích mà vẫn kiểm soát được lịch sử sáng tác. Tên tệp, vị trí cài và hạn giữ sẽ được chốt theo bản triển khai.

### Bộ đo làm trước

- Luồng mở và viết tiếp dùng HP-01, SD-02.
- Lưu và phục hồi dùng DL-03, DL-04, DL-09. Tạo sự kiện từ kết quả thật và giữ phân biệt thay đổi chưa được xác nhận.
- Đóng app và crash phục vụ HP-10, kèm phiên thiếu kết quả quan sát.
- Nhập/xuất có DL-02 ngay khi luồng được xây.
- Tìm có TT-01, TT-02 và bộ truy vấn TT-12 ngay khi ra mắt. Thêm TT-03 khi có tra ngữ cảnh.
- ĐO-01 kiểm chi phí và độ tin cậy của bộ ghi từ luồng đầu, sau đó mở rộng theo sự kiện mới.

Số đo dùng cục bộ theo đề xuất của hồ sơ 05. Quyết định thu thập từ nhiều máy qua mạng cần mục đích, quyền gửi, dữ liệu cho phép, nơi nhận và vận hành riêng. Mục đích đã chốt 02/12: biết chức năng nào dùng nhiều, dùng ít. Dữ liệu cho phép, cách hỏi đồng ý, lô gửi và hàng đợi theo [đặc tả 02/12 §10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke); nơi nhận, hạn giữ và trang quản lý còn mở. Nhật ký viết và thói quen vào bản sao lưu kho thành tệp riêng theo §9 của đặc tả đó. Với nhóm thử, có thể tổng hợp bảng từ người tự nguyện gửi sau khi xem trước. Thiết kế màn hình thống kê dựa trên các chỉ số đã có câu hỏi sử dụng rõ.

## 6. Website, bản thử và giao dịch

| Hạng mục | Chuẩn bị sớm | Việc kỹ thuật cần xây | Khi mở cho người dùng |
| --- | --- | --- | --- |
| Trang giới thiệu | Lời hứa, tệp, cấu hình hỗ trợ dự kiến, tên/nhận diện, nội dung liên hệ | Trang đáp ứng nhiều kích thước, ngôn ngữ, thông tin khả năng hiện có. Form và nơi nhận chỉ thêm khi đã có người quản lý dữ liệu | Có nội dung công bố đúng khả năng và hoàn thành việc rà thương hiệu tương ứng trong hồ sơ 07 |
| Trang đăng ký thử kín nếu cần | Ai được mời, thông tin tối thiểu, người nhận, cách liên hệ và thời hạn giữ | Form, lưu/xuất đăng ký và xác nhận đã nhận. Quyền truy cập theo vai trò | Nhóm nghiên cứu có phương án tuyển và xử lý đăng ký |
| Trang tải bản thử | Bản nào được giao cho nhóm nào, yêu cầu máy, hướng dẫn cài, quyền sử dụng và nơi báo lỗi | Liên kết tải đúng bản, phiên bản, ghi chú thay đổi, hỗ trợ và cách thay bản bị lỗi | Bản cài đạt mốc beta hoặc thử công khai tương ứng |
| Cơ chế dùng thử trong app | Chốt số ngày hoặc giới hạn tính năng, cách bắt đầu, offline, cài lại/đổi máy và hành vi hết hạn | Ghi nhận quyền dùng và thể hiện trạng thái đúng. Kiểm ngày bắt đầu/hết hạn và đường mua, sao lưu, đọc/xuất theo chính sách | Trước khi mời người dùng vào bản thử có áp dụng điều kiện đó |
| Trang mua | Gói, giá, đơn vị tiền, thuế/phí hiển thị, bên bán, số máy, cập nhật, hỗ trợ và hoàn tiền | Checkout theo kênh đã chọn, xác nhận kết quả, xử lý lỗi và cách nhận quyền | Hoàn tất hồ sơ kênh/thị trường và kiểm giao dịch trọn vòng |
| Nhận quyền, đổi máy và hoàn tiền | Quy tắc cấp quyền, cấp lại, chuyển máy, thời hạn xử lý, ai thực hiện | Đồng bộ trạng thái đơn và quyền dùng. Xử lý kết quả lặp, giao dịch chờ/thất bại, hoàn một phần nếu hỗ trợ, hoàn tiền và cấp lại | Cùng bản bán đầu |
| Tài khoản, máy chủ riêng hoặc đồng bộ cloud | Xác định công việc nào cần tài khoản, ai vận hành và chi phí dự kiến | Chỉ triển khai phần phục vụ phương án bán hoặc dịch vụ đã chọn. Tích hợp kênh có sẵn theo vai trò thực tế | Theo điều kiện của tính năng tương ứng |

Beta là chương trình quan sát và sửa sản phẩm. Bản dùng thử thương mại còn có điều kiện sử dụng và đường chuyển sang mua. Khi áp dụng thời hạn dùng thử, thống nhất chính sách trước khi code logic thời gian và quyền dùng.

Đề xuất giữ quyền đọc, sao lưu và xuất dữ liệu sau khi kết thúc dùng thử hoặc khi việc xác minh quyền gặp lỗi. Chính sách này cần xuất hiện nhất quán trong app, trang mua và điều khoản.

### Hai luồng cùng tiến tới mốc bán

Luồng kỹ thuật đi từ bản cài đạt chất lượng, trang tải và thử quyền dùng đến checkout, giao quyền, đổi máy và hoàn tiền. Luồng kinh doanh/pháp lý đi từ chủ thể và thị trường đến gói bán, kênh, hợp đồng, chứng từ và hỗ trợ. Hai luồng cùng kiểm bằng một giao dịch có thể đối chiếu.

Ở môi trường thử, kỹ thuật có thể dựng màn hình checkout, dùng dữ liệu mẫu và thử toàn bộ trạng thái ngay sau khi có hợp đồng giao dịch. Thu tiền thật bắt đầu tại mốc bản bán đã đáp ứng các điều kiện liên quan. Tách ngày thiết kế, ngày code, ngày thử nội bộ và ngày mở công khai trên bảng công việc.

## 7. Công việc ngoài phát triển phần mềm

Các việc pháp lý bên dưới là phân công thực hiện theo hồ sơ 07. Xác định phạm vi áp dụng theo người bán, thị trường, bộ cài và luồng dữ liệu thực tế.

| Mã việc | Việc và hồ sơ đầu ra | Bắt đầu | Mốc cần kết quả và nơi ảnh hưởng |
| --- | --- | --- | --- |
| NP-01 | Quyền quyết định, nhân lực, ngân sách và hạn mức chi | Giai đoạn 0 | Trước khi giao việc theo giai đoạn. Quyết định số việc có thể chạy cùng lúc |
| NP-02 | Tên, logo, chủ thể đứng tên và tra cứu tương tự theo lãnh thổ | Giai đoạn 0–1 | Trước công bố thương hiệu và chi phí nhận diện/phân phối lớn theo mốc hồ sơ 07 |
| NP-03 | Quyền mã nguồn, prototype, font, từ điển, ảnh, nội dung mẫu và dependency | Trước chọn và tích hợp thành phần. Cập nhật khi thêm thành phần | Trước gửi bản cài ra ngoài. Kết quả ảnh hưởng editor, bộ xuất và tài nguyên được phân phối |
| NP-04 | Chủ thể phát hành, người bán, thị trường, kênh nhận đơn, thuế/chứng từ và tài khoản giao dịch | Khảo sát từ 1, chốt theo phương án ở 3–4 | Trước khóa tích hợp thanh toán và trước nhận tiền |
| NP-05 | Mục đích và danh mục dữ liệu, bên nhận/xử lý, quyền truy cập, thời hạn giữ và nội dung quyền riêng tư | Khi thiết kế form, hệ đo, hỗ trợ, checkout hoặc kết nối mạng | Trước bắt đầu thu hoặc gửi loại dữ liệu đó. Kỹ thuật xây và pháp lý đối chiếu cùng một sơ đồ luồng |
| NP-06 | Giá, thời gian thử, quyền dùng, thiết bị, cập nhật, đổi máy, hết hạn, hỗ trợ và hoàn tiền | Phác thảo từ 1, chốt bản cần dùng ở 3–4 | Trước xây phần thực thi chính sách và trước công bố giá/điều kiện |
| NP-07 | Tuyển tác giả, tiêu chí đủ điều kiện, đồng ý nghiên cứu, lịch quan sát và quyền dùng bản thảo thử | Giai đoạn 0–1 | Trước từng đợt quan sát hoặc beta. Cần đủ thời gian theo dõi D7–13/D28–34 |
| NP-08 | Nội dung web, ảnh/video, email hướng dẫn và tài liệu giới thiệu | Bản nháp từ 1–2, cập nhật từ build có thật | Trước mở trang tương ứng. Tính năng quảng bá phải khớp bản giao |
| NP-09 | Kênh nhận lỗi, người trực, phân loại sự cố, hướng dẫn khôi phục và phản hồi khách | Từ giai đoạn 2 | Trước gửi beta. Cam kết hỗ trợ bán được chốt trước giao dịch |
| NP-10 | Báo cáo kết quả thử, chi phí phục vụ, đơn hàng/hoàn tiền và quyết định mở rộng | Từ lúc có quan sát/đơn thực tế | Cuối từng đợt, theo nhóm tải có đủ thời gian quan sát |

Chủ dự án có thể làm NP-01, NP-06–10 trong khi kỹ thuật làm nền app. Tư vấn pháp lý/kế toán tham gia NP-02–05 theo phạm vi được giao. Kết quả rà một thành phần chưa rõ quyền được chuyển sớm vào việc kỹ thuật để đánh giá thay thế trước khi phụ thuộc lan rộng.

## 8. Những việc làm đồng thời và những điểm phải hoàn thành trước

| Cặp công việc | Cách thực hiện |
| --- | --- |
| UX và mô hình dữ liệu | Bắt đầu cùng lúc từ ca dùng. UX chỉ ra thông tin và trạng thái cần có. Dữ liệu kiểm tính khả thi của lưu, liên kết và phục hồi. Khóa hợp đồng cho một luồng trước khi tích hợp sâu |
| UI và logic chức năng | UI dùng dữ liệu mẫu đúng hợp đồng, logic dùng ca thử theo cùng đầu vào/kết quả. Ghép ngay khi một luồng tối thiểu có thể chạy |
| Editor và cấu trúc nội dung lưu | Thử song song rồi thống nhất phần định dạng, đoạn/cảnh, ID và revision được giữ qua lưu/xuất |
| Logic và bộ đo | Chốt điểm phát sự kiện khi thiết kế lệnh. Xây và thử cùng tính năng. Có số đo chất lượng ngay từ build nội bộ |
| Ghi số đo và màn hình thống kê | Dữ liệu có định nghĩa và cách kiểm trước. Màn hình cá nhân/báo cáo thêm khi số đo đủ đúng để sử dụng |
| App và website | Trang giới thiệu chuẩn bị từ sớm. Trang tải cần bản cài thật. Trang mua cần chính sách bán, tích hợp và kết quả thử giao dịch |
| Kỹ thuật và quyền thành phần | Rà quyền editor, extension, thư viện, font và runtime khi tích hợp. Đối chiếu thành phần của bản cài thật trước từng mốc phân phối |
| Kiểm thử và viết code | Xác định mẫu/ca trước hoặc cùng đặc tả. Chạy từ luồng đầu, thêm ca khi phát hiện lỗi cụ thể và chạy lại đường bị ảnh hưởng |
| Beta và chuẩn bị bán | Quan sát dùng lại trong khi chốt giá/kênh/điều khoản và thử tích hợp. Ngày thu tiền gắn với kết quả cả hai phía |
| Nâng cấp app và migration | Thiết kế schema có phiên bản từ đầu. Mỗi bản đổi dữ liệu có ca nâng cấp, gián đoạn và phục hồi trước khi phân phối |

### Các điểm cần có kết quả trước khi bước sau bắt đầu

1. Có ca dùng, đầu vào, trạng thái và tiêu chí đạt trước khi coi một chức năng đã được đặc tả xong.
2. Đã thử giao dịch SQLite và điểm ghi bền trước khi dùng nhãn **Đã lưu trên máy** trên bản giao.
3. Có dữ liệu/sự kiện đúng và mẫu số trước khi dùng biểu đồ để quyết định sản phẩm.
4. Kiểm riêng hai đường phục hồi của 10, cài máy sạch và có nơi hỗ trợ trước beta dùng bản thảo thật.
5. Có giá, quyền dùng và người bán trước khi hoàn thiện cơ chế bán/cấp quyền.
6. Có kết quả thử mua, nhận quyền, đọc/xuất, đổi máy và hoàn tiền trước mở bán.

### Gợi ý phân bổ nếu một người phát triển

| Chặng | Công việc tập trung chính | Việc xen kẽ hoặc giao người khác |
| --- | --- | --- |
| Chuẩn bị | Luồng viết, UX, Document, editor, hợp đồng ghi và phép đo | Rà quyền/tên, chuẩn bị mẫu, tìm người thử |
| Luồng đầu | UI và logic tạo nháp, lưu, mở lại, đo local, xuất và thử lỗi | Nội dung web, tổ chức hỗ trợ, quan sát cách viết hiện tại |
| Beta | Phần đã chia cho beta, bản cài và sửa UX | Trang tải, tuyển người, giấy tờ theo luồng dữ liệu và chính sách bán |
| Bán | Khóa chất lượng, luồng dùng thử, thanh toán/cấp quyền, đổi máy và hoàn tiền | Giá/điều khoản, kế toán, hướng dẫn, nội dung giới thiệu và hỗ trợ |

## 9. Cách ghi nhận tiến độ và việc bắt đầu ngay

Mỗi công việc dùng các trạng thái **Chưa làm**, **Sẵn sàng**, **Đang làm**, **Chờ phụ thuộc**, **Chờ kiểm** và **Đạt**. Chuyển sang Đạt khi có đầu ra kiểm được. Ví dụ, PT-07 cần bảng dữ liệu mẫu và đối chiếu số sự kiện sau thử lại/crash. PT-09 phục hồi cần một thư viện mới đã được đối chiếu ID, nội dung và tài nguyên.

| Trường trong bảng việc | Nội dung |
| --- | --- |
| Mã và tên | PT/WEB/NP cùng việc cụ thể |
| Mốc | Giai đoạn 0–6 và bản dự kiến giao |
| Trách nhiệm | Một người chịu trách nhiệm, các vai trò cần phối hợp |
| Phụ thuộc | Việc hoặc quyết định phải có, cùng phần có thể dùng dữ liệu mẫu |
| Đầu ra | Bản đặc tả, schema, màn hình, chức năng, báo cáo thử hoặc hồ sơ |
| Tiêu chí đạt | Tác vụ cụ thể và bằng chứng |
| Tiến độ | Trạng thái, ngày dự kiến, ngày đạt, nguyên nhân chờ nếu có |
| Dẫn chiếu | ED/NN/TG/SD/TT/DL/HP hoặc mục hồ sơ và bản build liên quan |

Trong đợt làm đầu tiên, mở đồng thời PT-01–04, định nghĩa phép đo của PT-07, NP-01–03 và chuẩn bị NP-07. Khi hợp đồng và bản thử editor đủ rõ, triển khai luồng **tạo nháp → viết → ghi SQLite → đóng → Viết tiếp → xuất chương**, gắn số đo và kiểm lỗi trong cùng luồng. Hoàn thiện sao lưu cuối phiên/tạo bù, nhập phục hồi và tìm cục bộ trước beta.

Thứ tự triển khai này ưu tiên chứng minh yêu cầu “Mở Lilikan là có thể viết ngay” trong bản cài có thể phục hồi. Mô-đun có trong từng bản, ngày mở bán và thời lượng từng giai đoạn được quyết định theo kết quả cùng nguồn lực thực có.

## 10. Căn cứ và các lựa chọn đề xuất

Các mã PT, WEB và NP định danh đầu việc. Mã ED, NN và các chỉ số giữ nghĩa trong hồ sơ nguồn. Dẫn tên bản build và ca kiểm vào đầu việc tương ứng khi có kết quả.

| Nơi đối chiếu | Nội dung |
| --- | --- |
| [13 · Kế hoạch phát triển](Lilikan-13-Ke-hoach-phat-trien.md) | Phạm vi, kịch bản 24 tuần, nhân sự, chi phí, thị trường và điều kiện phát hành |
| [09 · Đặc tả mô-đun](Lilikan-09-Dac-ta-8-mo-dun.md) và [11 · Phân loại dữ liệu và trạng thái](Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) | Phụ thuộc mô-đun và bên ghi/đọc dữ liệu |
| [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) | Hợp đồng SQLite, bộ tệp dự án và ca phục hồi |
| [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) | Stack Windows, nền tảng và mục tiêu kiểm thử |
| [03 · Soạn thảo và nghiệm thu](https://chatgpt.com/library?file_id=libfile_ce2e40e962748191a5c7e688a27ffe10&account_id=personal) | ED-05/08 cho lưu và schema, ED-09 cho neo, ED-12 cho phục hồi, các ca KT-ED |
| [05 · Chỉ số sử dụng và hiệu năng](https://chatgpt.com/library?file_id=libfile_7cdfdd4471e88191b3389200ff4e1add&account_id=personal) | Bộ đo tối thiểu, mẫu số, nơi lưu cục bộ, quyền gửi và các điều kiện đối trọng |
| [07 · Thương hiệu và pháp lý](https://chatgpt.com/library?file_id=libfile_bb0527ebdc0881918a6563a313683562&account_id=personal) | Mốc quyền phân phối, dữ liệu, giao dịch, thị trường và hồ sơ theo bản phát hành |

Các lựa chọn cần quyết định khi thực hiện gồm vị trí vật lý của kho cục bộ, chi tiết định dạng tệp, hạn giữ chẩn đoán, dùng thử/license và lịch theo nguồn lực. Theo dõi bằng mã công việc, bản build và bằng chứng nghiệm thu.
