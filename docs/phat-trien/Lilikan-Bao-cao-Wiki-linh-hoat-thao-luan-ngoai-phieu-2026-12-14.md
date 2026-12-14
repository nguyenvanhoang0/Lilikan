# Lilikan · Báo cáo thảo luận Wiki linh hoạt ngoài phiếu

- **Tạo lúc** 2026-12-14 17:05 (UTC+07:00)
- **Ảnh hưởng đến** Thảo luận, chưa chốt. Khi được duyệt: [09 · N5 và M3, M5, M7](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) (neo văn bản, quan hệ «Không xác định», chỉ số và công thức), [P-T06](../phieu/P-T06-thiet-ke-canvas-tim-toan-kho.md), [P-T07](../phieu/P-T07-thiet-ke-canvas-tim-chuyen-sau.md) và các phiếu khung M3, M5, M7 chưa viết. Chưa đổi tài liệu hiện hành nào.
- **Bản sửa của** Không có. Bổ sung cho [phân tích Wiki linh hoạt 10/12](Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md) và [phân tích tìm kiếm 14/12](Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md).

Nguồn: báo cáo của Nam Nguyễn và Benny gửi chủ dự án ngày 14/12/2026, chép từ tệp đính kèm (bản Word) sang Markdown, giữ nội dung. Đây là thảo luận ngoài phiếu: các mục dưới đây là đề xuất, không phải quyết định triển khai. Phần «Nhận xét của TL» ở cuối do TL thêm.

## Tóm tắt điều hành

Mục tiêu là làm rõ luồng thực thi phía người dùng, giảm công việc quản lý tác phẩm và giữ quyền quyết định của tác giả. Wiki không chỉ lưu hồ sơ mà có thể cung cấp dữ liệu có cấu trúc cho tìm kiếm, tổng hợp, kiểm tra và tái sử dụng giữa các truyện.

Trọng tâm đề xuất: ghi nhận một lần, truy xuất nhiều nơi; tự động hóa thao tác cơ học nhưng không tự quyết định ý nghĩa cốt truyện; mở dần chức năng theo nhu cầu. Không biến việc hoàn thiện Wiki thành nghĩa vụ của người viết.

## Phân loại nội dung

Đã có nền tảng: ba cách nối M2/M3/M7, từ điển trường P-M02, họ quan hệ Khác P-M03, A7 duyệt sau chương, A10 bộ công cụ, đánh dấu ngoại lệ và gói xuất nội dung. Các mở rộng dưới đây là đề xuất thảo luận, không phải quyết định triển khai.

## Các hướng cần chủ dự án xem xét

1\. Neo và tổng hợp theo cấp; xử lý trùng tên và đổi tên.  
2. Duyệt ngữ nghĩa, quan hệ và dữ liệu động.  
3. Gói tìm kiếm, so sánh và chuyển cấu hình.  
4. Quy tắc, ngoại lệ, chỉ số và công thức Wiki.  
5. Giảm gánh nặng nhập liệu, kiểm chứng UX và phân kỳ.

## 1. Neo văn bản và cấp dữ liệu

### Hướng chủ dự án nêu

Nhân vật xuất hiện ở cảnh AB thì có thể được nhìn thấy ở chương, quyển và truyện chứa cảnh đó mà không cần gắn lại thủ công. Tìm kiếm theo loại dữ liệu và phạm vi thay vì quét toàn bộ bản thảo mỗi lần. Nhận diện tự động trong lúc viết, với bản thảo khoảng 2.000–20.000 từ.

### Luồng đề xuất

Văn bản thay đổi → đánh dấu đoạn cần quét → nhận diện tên/bí danh → tạo ứng viên neo → xác nhận khi cần → cập nhật chỉ mục → tổng hợp lên cấp cha. Cấp quét là đoạn, cấp ngữ nghĩa có thể là cảnh; cấp hiển thị và phạm vi tìm kiếm là hai lựa chọn độc lập.

Đồng nghiệp đề xuất quét theo đoạn, sau 5 phút không đổi, khi dán hoặc chuyển thẻ. Có thể ưu tiên đoạn vừa rời, thao tác dán, undo/redo, mở bản thảo hoặc đổi bí danh; không quét toàn văn mỗi phím. Khi tìm kiếm, xử lý phần đang chờ hoặc hiển thị trạng thái đang cập nhật.

### Biên và minh bạch

Không suy ngược từ chương xuống mọi cảnh. Di chuyển cảnh cập nhật cấp cha; xóa neo cuối không xóa hồ sơ. Phân biệt có mặt, được nhắc, góc nhìn và kết quả khớp chữ. Hai người cùng chương không nhất thiết cùng cảnh. Kết quả phải truy ngược tới neo, mốc, nhánh và nguồn; phân biệt dữ liệu đã xác nhận với ứng viên.

### Trùng tên và thay thế

Alex \#1 và Alex \#2 có thể dùng số thứ tự tạo ổn định để phân biệt trên giao diện; ID nội bộ vẫn là định danh thật. Không tự chọn theo thứ tự tạo; dùng ngữ cảnh để xếp ứng viên, tác giả xác nhận. Neo mơ hồ không tính là xuất hiện đã xác nhận. Đổi tên Wiki có tùy chọn thay cả văn bản theo neo đã xác nhận, xem trước phạm vi, giữ bí danh cũ nếu muốn, kiểm tra neo lỗi thời và hoàn tác. Không thay nhầm Alex khác; đổi tên trong cốt truyện khác với sửa tên hồi tố.

## 2. Duyệt ngữ nghĩa và quan hệ

### Tận dụng A7

A7 đã có luồng nhận diện theo cảnh, tạo hồ sơ, cập nhật thuộc tính, mệnh đề và bí mật; chỉ ghi khi tác giả xác nhận. Neo tự động không đủ để kết luận vai trò hoặc ý nghĩa. Đề xuất thêm bước rà soát quan hệ sau nhận diện và tạo hồ sơ, chỉ đưa phần mới hoặc thay đổi.

Ví dụ 12 nhân vật trong sáu cảnh: ABCD, EFG, ABH, IJ, CDEK, AHL. Có 66 cặp toàn chương nhưng chỉ 19 cặp đồng hiện khác nhau (giảm khoảng 71%). Đồng hiện là ứng viên, không phải bằng chứng quan hệ. Thư từ, lời nhắc hoặc liên hệ gián tiếp vẫn có thể tạo quan hệ ngoài cảnh.

### Quan hệ không xác định

Đề xuất của đồng nghiệp: mặc định người lạ khi chưa có quan hệ. Nam đề xuất đổi thành Không xác định: bản ghi tồn tại nhưng ẩn mặc định, chỉ hiện khi chọn cặp nhân vật hoặc chỉnh sửa. Không xác định là trạng thái tri thức, không phải loại quan hệ xã hội. Không suy ra P2 biết P3 chỉ vì cả hai biết P1.

Đề xuất lưu thưa cho cặp thực sự cần rà soát hoặc được chọn; không sinh mọi cặp toàn truyện. Phân biệt chưa duyệt và đã duyệt nhưng chưa xác định; chỉ nhắc lại khi có bằng chứng mới. Giữ lịch sử, mốc hiệu lực và nhiều loại quan hệ đồng thời.

### Cấp cha con và danh sách động

Phân biệt mục con trong cùng hồ sơ (P-M02 một cấp), hồ sơ con theo mẫu (để sau), quan hệ cấu trúc thế giới và cấp xuất hiện trong truyện. Không dùng chung một cây cha con cho mọi ngữ nghĩa.

Ví dụ Thanh Vân Tông: danh sách thành viên lấy ngược từ quan hệ thành viên của M3; có thể lọc hiện tại, từng thuộc, chức vụ và mốc. Không lưu danh sách thứ hai. Cùng nguyên tắc áp dụng cho sư đồ, chủ sở hữu, kỹ năng và trạng thái. Mục Wiki động có thể là truy vấn lưu sẵn lấy hồ sơ đang mở làm tham số.

## 3. Tìm kiếm và rà soát cốt truyện

### Tìm theo dữ kiện thay vì từ khóa

Tìm quan hệ yêu đương, nhân vật đã chết, đã hết vai trò, thành viên tổ chức, người có chỉ số vượt ngưỡng. Phân biệt trạng thái hiện tại, từng có, trong khoảng hoặc thay đổi tại mốc; phân biệt đã chết với hết vai trò. Thiếu dữ liệu không đồng nghĩa phủ định.

Rà soát mệnh đề đang mở, hạt chưa thu hoạch, bí mật chưa tiết lộ, tuyến chưa đóng, sự kiện chưa kết thúc, mục tiêu/cam kết chưa hoàn thành và nhân vật mất tích. Mất tích trong thế giới cần tác giả xác nhận; lâu không xuất hiện có thể tính từ Timeline; không tự kết luận bị bỏ quên.

### Gói tìm kiếm — đề xuất của Nam

N5 vẫn là một hệ thống truy vấn chung. Gói là tập truy vấn mẫu, nguồn dữ liệu, điều kiện, phạm vi, cách trình bày và phụ thuộc. Các nhóm có thể gồm văn bản, Wiki, quan hệ/tổ chức, thời gian/sự kiện, gieo hạt, bí mật/mệnh đề và rà soát cốt truyện. Cơ bản/Nâng cao/Chuyên sâu là trục khác với chủ đề gói.

Một truy vấn có thể dùng ở trang tìm kiếm, mục Wiki động, bảng thống kê hoặc kiểm tra. Kết quả phải giữ quyền đọc, nhánh, mốc và giới hạn tiết lộ trước khi đếm hoặc tạo đoạn trích. Không nhân bản dữ liệu sở hữu bởi mô đun khác.

### Phối hợp A10

A10 đã có cấu hình theo cách viết, gói thể loại, bật tắt, phụ thuộc, ghi đè và kế thừa. Đề xuất tích hợp ba loại gói: bộ công cụ (làm gì), Wiki (dữ liệu gì), tìm kiếm (hỏi gì). Không tạo ba hệ cấu hình độc lập. Gói xuất nội dung đã có; không đề xuất lại chức năng cung cấp ngữ cảnh AI, chỉ có thể cải thiện chọn dữ liệu nếu cần.

## 4. So sánh và tái sử dụng

### So sánh gói giữa hai truyện — đề xuất của Nam

Tác giả có thể biết một chức năng hữu ích ở truyện A nhưng không biết tên để bật ở truyện B. So sánh cấu hình hiệu lực, không chỉ tên gói; hiển thị mô tả theo mục đích, nguồn gói, phụ thuộc và phần khác biệt. Từ chức năng đang dùng có thể mở gói chứa nó, lưu vào Bộ của tôi hoặc thêm sang truyện khác.

Xem trước thay đổi, cho chọn từng phần và hoàn tác. Chuyển cấu hình, định nghĩa trường, loại quan hệ, mẫu truy vấn hoặc cách hiển thị; không mặc định sao chép nhân vật, lịch sử và dữ kiện truyện. Truy vấn Thanh Vân Tông phải chuyển thành mẫu có tham số tổ chức, rồi chọn hồ sơ đích.

### Các tiềm năng khai thác thêm

So sánh hồ sơ cùng loại, cùng hồ sơ ở hai mốc hoặc hai nhánh; thống kê phân bố xuất hiện, thời gian gieo–thu hoạch; phân tích phạm vi ảnh hưởng khi nhân vật qua đời hoặc đổi chức vụ. Kết quả là dữ kiện liên quan cần xem xét, không phải hệ quả chắc chắn. Các gói chuyên ngành có thể phối hợp mẫu hồ sơ, kiến thức, truy vấn và quy tắc.

### Quy tắc và ngoại lệ

Đặc tả 30/11 đã có đánh dấu ngoại lệ. Đề xuất mở rộng: mỗi tông môn tối đa một chưởng môn, nhưng Song Nguyệt Tông có hai chị em song sinh cùng giữ chức. Ngoại lệ có phạm vi (cặp, tổ chức, địa điểm, nhánh), thời hạn, lý do tùy chọn và giới hạn cụ thể. Người thứ ba vẫn phải được phát hiện nếu ngoại lệ chỉ cho phép hai.

Luồng: phát hiện khác quy tắc → sửa dữ liệu / xác nhận ngoại lệ / đổi quy tắc / xem sau. Ngoại lệ có thể tìm kiếm và nâng thành quy tắc riêng khi lặp lại. Không dùng ngoại lệ sáng tác để bỏ qua toàn vẹn dữ liệu, ID hay quyền ghi. Quy tắc hư cấu và cảnh báo không được tước quyền quyết định của tác giả.

## 5. Chỉ số và công thức Wiki

### Chỉ số tự tạo

ATK, DEF, HP, MP, STR hoặc linh lực là trường số do tác giả định nghĩa. P-M02 có mã bất biến, kiểu number, đơn vị, cờ time_varying; function_key chưa dùng ở v0. M7 cần thiết cho lịch sử theo mốc. Phân biệt chỉ số nền, hiện tại, giới hạn, bổ sung, tính toán và chỉ số người khác tin là đúng.

Có thể tìm ATK ≥ 300 tại chương 85, so sánh nhân vật hoặc biểu đồ theo chương. Trang bị và kỹ năng có thể đóng góp chỉ số nếu tác giả bật tính toán; không mặc định áp dụng công thức của một thế giới cho thế giới khác.

### Công thức là mục Wiki — đề xuất của Nam

Công thức chế tạo: Thép × 2 + Đá ma pháp × 1 → Kiếm phép × 1; có thể kèm kỹ năng rèn, công cụ, thời gian, điều kiện và ngoại lệ. Nguyên liệu và sản phẩm tham chiếu hồ sơ riêng; truy xuất ngược từ nguyên liệu tới công thức. Gắn công thức không có nghĩa vật phẩm đã được tạo.

Công thức ATK có tùy chọn cấp: cấp 1 STR × 2 + ATK vũ khí; cấp 2 STR × 4 + ATK vũ khí. Với STR 50 và vũ khí 80, cấp 2 cho 280. Mỗi nhân vật chọn cấp và tham số riêng, dùng chung định nghĩa. Tùy chọn giữ ID ổn định.

### Ba mức thực thi

Chuyển đổi mô tả đầu vào/đầu ra; bảng tra trả kết quả theo lựa chọn; công thức tính toán trả giá trị từ tham số. Wiki giữ định nghĩa, bộ máy thực thi là khả năng tùy chọn. Phân biệt định nghĩa và lần sử dụng, sửa sai và thay đổi quy luật theo cốt truyện. Cần kiểm tra kiểu/đơn vị, thiếu tham số, vòng lặp, thứ tự hiệu ứng, phiên bản theo mốc và nguồn kết quả.

Không tự tiêu hao nguyên liệu, tự kết thúc trạng thái hay quyết định trận chiến. Báo cáo 10/12 đã nêu bảng tra tối đa hai chiều, chưa làm công thức; bảng tra và dự kiến để sau. Công thức có cấu trúc, tham chiếu công thức và thực thi theo mốc là mở rộng mới.

## 6. Trải nghiệm, ưu tiên và kiểm chứng

### So với Doc và Excel

Doc/Excel linh hoạt và quen thuộc; tác giả có thể tự xây bảng, công thức và liên kết. Lilikan có lợi thế tiềm năng khi dữ kiện được dùng nhiều nơi, có lịch sử và ngữ nghĩa sáng tác. Ví dụ Benny qua đời: ghi nhận một lần, truy xuất chức vụ, bí mật, mục tiêu và quan hệ liên quan để tác giả xác nhận; không tự kết thúc mọi quan hệ.

Rủi ro chính là khám phá chức năng, cấu hình, nhập liệu, nhận thức, bảo trì và cảnh báo. Không bắt hoàn thiện hồ sơ; chỉ duyệt thay đổi, cho phép ghi chú tự do, hiển thị dần, giữ nguồn truy ngược. Người viết tự do không phải học công thức hoặc thiết kế quy tắc.

### Phân kỳ đề xuất, không phải kế hoạch đã duyệt

A — Nền tảng: neo, cấp dữ liệu, trùng tên, truy vấn có nguồn, duyệt thay đổi; hoàn thiện hợp đồng đọc và chiếu tìm kiếm.  
B — Khai thác: gói tìm kiếm, mục Wiki động, so sánh/chuyển gói, chỉ số theo mốc, rà soát cốt truyện.  
C — Chuyên sâu: ngoại lệ có phạm vi, quy tắc tự tạo, bảng tra, công thức và gói kiến thức. Chỉ mở rộng sau khi kiểm chứng nhu cầu và UX.

### Kiểm chứng và câu hỏi cần chốt

Thử cùng chương và dữ kiện bằng Doc/Excel và Lilikan; đo thời gian, số thao tác, chuyển công cụ, bỏ sót, cảnh báo sai, thời gian duyệt và chi phí học. Không dùng điểm số hay ước lượng trong thảo luận làm kết quả thực nghiệm. Cần chốt mức tự động xác nhận neo, phạm vi ngoại lệ, cơ chế chuyển định nghĩa và giới hạn thực thi công thức.

### Tài liệu đối chiếu trong repo

docs/phat-trien/ — Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md; Lilikan-Phan-tich-tim-kiem-voi-wiki-timeline-lich-2026-12-14.md; Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md.  
docs/thiet-ke/van-ban/ — A7-Duyet-Wiki-sau-chuong.md; A10-Bo-cong-cu.md.  
docs/phieu/ — P-M02, P-M03, P-T04, P-T06, P-T07.  
docs/hien-hanh/ — Lilikan-09-Dac-ta-8-mo-dun.md.

## Nhận xét của TL (14/12)

TL đối chiếu báo cáo với repo. Số liệu ví dụ kiểm đúng: 12 nhân vật cho 66 cặp, 19 cặp đồng hiện (giảm 71%), công thức ATK cấp 2 với STR 50 và vũ khí 80 cho 280. Các phần nền có thật: bảng tra tối đa hai chiều chưa làm công thức (phân tích 10/12), đánh dấu ngoại lệ (đặc tả 30/11), A7 chỉ ghi khi tác giả xác nhận.

**Đã có hoặc đã chốt, không phải mới**

- Gói tìm kiếm ba mức Cơ bản, Nâng cao, Chuyên sâu theo N5: quyết định 14/12. Chuyên sâu ở P-T07, chờ hợp đồng đọc M3, M5, M7.
- Trạng thái theo mốc, «thiếu dữ liệu không đồng nghĩa phủ định», giới hạn tiết lộ: đã ở P-T07.
- Tách Có mặt và Được nhắc theo cấp Chương và cảnh: một trong bốn chỗ sai B5 mà P-T06 sửa.
- Bảng tra tối đa hai chiều và dự kiến: đã quyết để sau (P-T04).

**Mới và đáng xem xét**

- Neo văn bản và tổng hợp lên cấp cha. Tách «cấp quét», «cấp ngữ nghĩa», «cấp hiển thị và phạm vi tìm» là đúng hướng. Chủ ghi (sửa 14/12 sau khi đối chiếu DDL v0): neo đã xác nhận do M4 giữ ở `tl_mentions` (Có mặt, Được nhắc, Góc nhìn) và do M2 giữ ở `wiki_text_links` (liên kết tên trong văn bản); phần tổng hợp lên Chương, Quyển, Truyện là chiếu dẫn xuất ở N5, không lưu thêm một bản.
- Quan hệ «Không xác định» theo đề xuất của Nam, tốt hơn «mặc định người lạ»: lưu thưa, không sinh mọi cặp. Cần phân biệt «chưa duyệt» với «đã duyệt chưa xác định» ở mô hình dữ liệu M3.
- Cặp đồng hiện chỉ là ứng viên, không phải bằng chứng quan hệ.
- Mục Wiki động lấy ngược từ quan hệ: giữ nguyên tắc một chủ ghi, không lưu danh sách thứ hai.

**Cần thận trọng**

- Công thức và chỉ số tính toán dễ phình thành một bộ máy tính toán nhỏ; báo cáo tự xếp ở giai đoạn C. Nếu làm, công thức chỉ tính ra giá trị gợi ý, không ghi vào dữ liệu hồ sơ.
- So sánh và chuyển gói giữa hai truyện chạm A10 và N6; chỉ chuyển định nghĩa và cấu hình, không chuyển nhân vật hay dữ kiện.
- M3, M5, M7 chưa có hợp đồng đọc hay phiếu khung, nên phần lớn đề xuất khai thác chưa thể giao phiếu. Chỉ giai đoạn A (neo, cấp dữ liệu, trùng tên, hợp đồng đọc) đến gần được.

**Bốn câu cần chốt: đề nghị của TL, chờ chủ dự án quyết định**

1. Mức tự động xác nhận neo: không tự ghi; ứng viên luôn tách khỏi neo đã xác nhận; xác nhận hàng loạt để sau.
2. Phạm vi ngoại lệ: giữ đánh dấu ngoại lệ của 30/11; chưa mở rộng đến khi có mô-đun quy tắc.
3. Chuyển định nghĩa giữa truyện: chỉ cấu hình, định nghĩa trường, loại quan hệ và mẫu truy vấn; làm sau, cùng đợt với gói A10.
4. Giới hạn công thức: v0 dừng ở chỉ số số và bảng tra hai chiều như đã quyết; công thức tính toán chỉ làm sau khi kiểm chứng nhu cầu bằng thử Doc/Excel so với Lilikan trên mẫu.

**Đã đưa vào hợp đồng (14/12, theo yêu cầu chủ dự án).** Các mục «Mới và đáng xem xét» và phần biên của mục 1 đã vào [đặc tả 17 §6.9](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#69-neo-tự-động-cấp-tổng-hợp-và-quan-hệ-chưa-xác-định): ba cấp quét, ngữ nghĩa, hiển thị; tổng hợp lên cấp cha là chiếu dẫn xuất; ứng viên tách khỏi neo đã xác nhận (câu 1 theo đề nghị của TL: không tự xác nhận, không xác nhận hàng loạt ở v0); neo mơ hồ không tính; lịch quét theo đoạn; đổi tên Wiki có tùy chọn thay văn bản; quan hệ «Không xác định»; đồng hiện chỉ là ứng viên rà soát; mục Wiki động một chủ ghi. Câu 2, 3, 4 vẫn để sau và nằm ở mục Ngoài hợp đồng v0 của §6.9. Không đổi DDL, hợp đồng đọc hay mã; chỗ cần cột hoặc mã mới (giá trị đánh dấu của `rel_inference_marks.decision`, tham số khoảng chờ quét) là việc của phiếu M3, M4 khi viết. Chưa tạo phiếu nào.

