<!-- Sinh từ bang/A13-Phien-ban-va-luong-mo.dc.html bằng tools/design_to_text.py; không sửa tay -->

Lilikan · Phiên bản, nhánh và luồng mở
Soạn thảo · Thư viện · Đối chiếu bản dịch · Timeline
## Phiên bản và nhánh: viết tiếp chỗ đang viết, mở đúng bản đã gửi, đã đăng.
Một Chương có thể có bản chính để đọc và đăng, một bản đang viết lại với hàng chục mốc, bản đã gửi góp ý, bản dịch theo nguồn cũ, nhiều nơi đăng với bản khác nhau và một nhánh truyện giả định. Bảng dựng mô hình theo 09, 10, 16 và Thiết kế lưu trữ, rồi chạy thử từng trường hợp.
Chủ đề
Đặt lại ví dụ
### 1 · Sáu khái niệm
Theo 09 §07.2, §01.3, Nhánh và Dùng chung · 10 DLK-03, DLK-13. Ví dụ xuyên suốt: Chương 12 “Cầu Bến Gió” của Mùa gió chướng: bản Việt v1–v5 (v5 có 12 mốc), bản Anh v1–v3, nhánh giả định “Hạnh ở lại bến” rẽ tại mốc v3.2.
Bản thảo (Doc)
Một nội dung có ID ổn định, một ngôn ngữ, vai trò bản gốc hoặc bản dịch. Bản dịch là Doc riêng.
docs
Phiên bản lớn
v1, v2… do tác giả tạo, đặt tên; tạo từ bản đang viết hoặc một mốc cũ, ghi mốc nguồn. Cùng mạch truyện.
doc_versions
Mốc theo phiên
Cuối mỗi phiên có sửa: v5.1, v5.2 … v5.12. Số nguyên, không giới hạn 9. Nâng cao mới hiện.
doc_checkpoints
Bản chính
Tác giả chọn; chưa chọn thì tự động là bản ghi nội dung gần nhất trong nhánh. Mở thông thường, Thư viện, Tìm kiếm đọc bản này.
doc_heads
Điểm Viết tiếp
Nhánh, Doc, phiên bản và vị trí đang viết, lưu theo máy. Có thể khác bản chính.
điểm cục bộ
Nhánh truyện
Mạch truyện khác từ một điểm rẽ. Có ID riêng, Wiki, Timeline, Ý tưởng và phiên bản Chương theo nhánh.
branches
### 2 · Bản đồ phiên bản của một Chương
Mỗi hàng là một phiên bản, chấm là mốc theo phiên. Đường liền nối mốc nguồn sang phiên bản tạo từ nó; đường đứt tím là nguồn dịch; đường đứt cam là nhánh rẽ. v5 có 12 mốc nên bản đồ gộp 5.2–5.11 thành ô “+10”, bấm để chọn từng mốc. Đổi “Bản chính” sang Tự động để xem nhãn đi theo bản ghi nội dung gần nhất.
Hiển thị
Không có lựa chọn khớp
Bản chính
Không có lựa chọn khớp
Hiện
chínhtác giả chọnchính · tự độngbản ghi nội dung gần nhấtNguồn dịchĐã đăngĐã gửiSẵn sàng đăngĐã ràĐiểm rẽ nhánhTác giả ghimlần lưu kỹ thuật
Không có mốc khớp
Lần lưu kỹ thuật hôm nay · giữ tối đa 12 trong 24 giờ
Hủy
### 3 · Đã đăng ở đâu
Mỗi lần đăng là một bản ghi: Chương, nhánh, ngôn ngữ, đích, ngày, liên kết và đúng revision (DLK-15). Một Chương có thể đăng nhiều nơi với bản khác nhau; “Có bản cập nhật chờ đăng” tính riêng từng đích. Lần đăng chưa gắn bản vẫn được ghi và gắn sau.

| Đích | Ngôn ngữ | Bản đã đăng | Ngày | Liên kết | Tình trạng |  |
|---|---|---|---|---|---|---|

### 4 · Cập nhật bản dịch: hai cách
Bản dịch luôn ghi đúng mốc nguồn đã dùng (DLK-14). Khi bản gốc đổi, tác giả cập nhật EN theo một trong hai cách; bản đồ ở mục 2 vẽ lại EN v3 theo lựa chọn.
Cách 2 · nguồn là
Không có lựa chọn khớp
Bản đồ
Không có lựa chọn khớp
Cách 1 · đoạn nguồn đổi giữa VI v2.3 và v3.3 (Lilikan so theo neo cảnh, đoạn)
### 5 · Nhánh truyện
Theo 09 “Nhánh và dữ liệu Dùng chung”, “Tách nhánh khi dời sự kiện” và 10 DLK-13. Trục dọc là thứ tự Chương, mới ở trên. Chấm lớn là Chương đã đăng; chấm đỏ là điểm Viết tiếp của từng nhánh; vòng tròn là điểm rẽ nằm giữa Chương (tại một mốc); chấm đứt là Chương mới có kế hoạch. Bấm Chương ở trục chính để rẽ nhánh từ đó.
Không có lựa chọn khớp
Phạm vi
Không có lựa chọn khớp
Phần sau điểm rẽ
Không có lựa chọn khớp
Hủy
Tạo nhánh
#### Thử với game · hai dạng lựa chọn
Mỗi lựa chọn thuộc một trong hai dạng. Dạng 1 · Kể khác: chỉ đổi cách kể, kết quả không đổi, đường đi nhập lại ngay. Dạng 2 · Rẽ truyện: ảnh hưởng vĩnh viễn tới cốt truyện, đi bằng nhánh hiện có cộng nhãn lựa chọn và Kết thúc. Ví dụ dựng theo sơ đồ tác giả: 17 Chương, Ch.5 và Ch.8 có lựa chọn Dạng 2; nhánh C có hai lựa chọn Dạng 1 (đường vòng ở 6C, chọn thứ tự ở 9C); nhánh B thử gộp về Ch.15. Tài liệu chưa có phần game; đây là đề xuất.
Tuyến
Không có lựa chọn khớp
Cách kể ở 6C
Không có lựa chọn khớp
lựa chọn Dạng 2lựa chọn Dạng 1cảnh kể kháckết thúc thật, riêng tuyến, xấugộp dự địnhđang viết
Dạng 1Chọn thứ tự · Ch.9C
Hạnh chắc chắn hỏi bà ba câu; người chơi chỉ chọn câu nào trước. Bấm theo thứ tự muốn hỏi.
Chọn lại thứ tự
So hồ sơ cuối 11B với cuối Ch.14 của nhánh chính. Nhân vật đã chết hay rời truyện tính là khớp; lịch sử không cần khớp. Mỗi dòng khác nhau, dù là trạng thái hồ sơ hay mệnh đề, do tác giả quyết: sửa cho khớp, hoặc cho qua nếu không ảnh hưởng cốt truyện (ví dụ tài sản của Lão Tư: hắn bị giết ở đầu Ch.15, Hạnh bỏ chạy không lấy tiền).

| Hồ sơ | Nhánh B · cuối 11B | Nhánh chính · cuối Ch.14 |  |
|---|---|---|---|

Bỏ gộp
Nối 11B về Ch.15

|  | Dạng 1 Kể khác · kết quả không đổi | Dạng 2 Rẽ truyện · ảnh hưởng vĩnh viễn |
|---|---|---|
| Kết quả sau lựa chọn | Không đổi: nhập lại đúng điểm đã định, cùng sự kiện, cùng trạng thái | Đổi vĩnh viễn: đi tiếp trong nhánh riêng, có thể tới kết thúc riêng |
| Hai kiểu | Đường vòng: thêm đoạn rồi về đúng điểm. Chọn thứ tự: mọi đoạn bắt buộc đều được đọc, chỉ đổi thứ tự | Rẽ sang nhánh riêng; gộp lại khi hồ sơ khớp |
| Đơn vị | Đoạn, cảnh hoặc vài Chương phụ, nằm giữa hai điểm của cùng một nhánh | Chương của nhánh (mô hình nhánh hiện có) |
| Wiki, Timeline | Không thêm dữ kiện mà phần sau cần; dữ kiện trong đường kể khác ghi “chỉ trong cách kể này” | Tách theo nhánh sau điểm rẽ |
| Nhắc lại về sau | Được nhắc lại: đổi câu thoại, không đổi sự kiện | Phần sau thuộc hẳn nhánh cho tới khi gộp |
| Gộp lại | Luôn nhập lại, không cần kiểm | Khi hồ sơ ở điểm gộp khớp nhau; yếu tố đã biến mất (nhân vật chết, rời truyện) tính là khớp. Mọi dòng khác nhau, trạng thái hồ sơ hay mệnh đề, đều do tác giả quyết: sửa cho khớp, hoặc cho qua nếu không ảnh hưởng cốt truyện. Lịch sử không cần khớp, chỉ được nhắc lại như Dạng 1. Sửa nhánh làm lệch lại thì Lilikan báo |
| Kết thúc | Không có kết thúc riêng | Có kết thúc riêng; tác giả đặt loại và màu (thật, riêng tuyến, xấu) |
| Chữ, tiến độ | Một tuyến, hai độ dài: đi thẳng và qua đường kể khác | Mỗi tuyến một độ dài, từ Ch.1 tới kết thúc |
| Kiểm tra | Đường kể khác phải nhập lại; báo khi Chương sau dựa vào dữ kiện chỉ có trong đó | Nhánh phải có kết thúc hoặc gộp; so hồ sơ ở điểm gộp; báo khi sửa nhánh làm hồ sơ lệch lại |
| Trên cây | Nét xanh dương, nút nhỏ, vòng về cùng nhánh | Nét xanh lá, nhánh riêng, nút kết thúc có màu |
| Đổi dạng | Nâng thành Dạng 2 khi muốn hệ quả lâu dài: đường kể khác thành nhánh, ID mới, giữ dấu nguồn | Hạ thành Dạng 1 chỉ khi nhánh nhập lại và không còn dữ kiện riêng |

Ranh giới: lựa chọn chỉ đổi lời thoại, góc nhìn, thứ tự hay một đoạn phụ rồi về đúng chỗ là Dạng 1, kể cả khi được nhắc lại về sau. Nếu một sự kiện, quan hệ hay kết thúc về sau khác đi, đó là Dạng 2; Dạng 2 chỉ gộp lại được khi hồ sơ hai bên khớp, hoặc tác giả đã cho qua từng dòng khác nhau.
##### Dạng 2 ở cấp cảnh · khi lựa chọn sau phụ thuộc lựa chọn trước
Khi người chơi chọn ngay trong Chương và lựa chọn sau phụ thuộc lựa chọn trước, đơn vị là cảnh và cần cờ. Ví dụ: Cầu Bến Gió dựng thành một visual novel, ba chỗ chọn, hai đường hội tụ, bốn kết thúc, cố ý chứa ba lỗi để thử bảng Kiểm tra.
cảnhkết thúclựa chọn có điều kiệnđặt cờ khi chọnlượt đi thửkhông tới được
Đi thử như người chơi
Lùi một bước
Chơi lại
Kiểm tra cấu trúc
Trả về ví dụ có lỗi
Xem
### 6 · Luồng mở: bấm vào đâu, mở bản nào
Chọn lối mở ở cột trái, bật tắt điều kiện ở cột phải. Cột giữa đi lần lượt các bước kiểm theo 09 §01.3 và 16 §2: nhánh, điểm cục bộ, đích, vị trí. Bước kiểm thất bại thì rơi về lối dự phòng. Bản chính, điểm Viết tiếp lấy từ mục 2 và 5.
Lối mở
Điều kiện
Mở thành công mới ghi vào Gần đây. Mở bản ghim, đọc tham chiếu chỉ ghi lịch sử đọc, không đổi điểm Viết tiếp.
### 7 · Sáu thao tác và điều xảy ra sau đó
Mỗi thao tác có hộp xác nhận nói rõ nguồn, đích và ảnh hưởng. Không thao tác nào ghi đè phiên bản cũ, mốc đã gửi, đăng hay nhánh khác.
Không có lựa chọn khớp
Hủy
Sau khi bấm
### 8 · Phiên bản, nhánh hiện ở đâu
Mọi chỗ gọi cùng một cách: [nhánh ·] ngôn ngữ + số + tên. Nhánh chỉ hiện khi Truyện có hơn một nhánh.
Đầu trang viết
Nhánh (khi Truyện có nhiều nhánh), bản đang viết, bản chính.
Nhánh chính ▾VI v5 · Viết lại cảnh cầu ▾
Bản chính: v3 · hoặc “chính · tự động” khi chưa chọn
Thanh trạng thái
Ô Phiên bản mở cột công cụ › Phiên bản.
● Đã lưu trên máy · 10:121.342 tiếngVI v5.12+ · đang viếtchính v3
Cột công cụ › Phiên bản
Danh sách gọn; Nâng cao mở mốc, gộp khi nhiều. Số sắp theo giá trị: v5.9 < v5.10.
VI v5 · Viết lại cảnh cầu12 mốc · 5.12 hôm quaviết tiếp
VI v3 · Bản biên tập1.262 tiếng · Sẵn sàng đăngchính
EN v3 · Cập nhật theo VI v3.33/6 đoạn đổi đã dịch lạiđang cập nhật
Đầu khung phụ
Tên bản, ngôn ngữ, nhánh, phiên bản, trạng thái lưu, khóa sửa. Bản ghim luôn chỉ đọc.
VI v3.2 · Chỉ đọcđã gửi chị Lam 18/11
Nhánh C · VI v1.2so với nhánh chính
Thư viện, trang Truyện
Dòng Chương đọc bản chính của nhánh đang xem; ghi đích đã đăng và bản chờ đăng theo từng đích.
Ch.12 · Cầu Bến Gióv3 · đang viết v5 · Trang tác giả v2.3, Wattpad v2.3v3Chờ đăng · Trang tác giả
Ch.12 · nhánh CHạnh ở lại bến · v1 · chính · tự độnggiả định
Tìm kiếm
Mặc định tra bản chính của nhánh đang xem. Bật “Cả phiên bản cũ”, “Mọi nhánh” thì kết quả ghi nhánh, ngôn ngữ, phiên bản.
“lá thư gấp tư” · Ch.12VI v3 · đoạn 7chính
“lá thư gấp tư” · Ch.12 · nhánh CVI v1.2 · đoạn 4nhánh C
### 9 · Quy tắc

| Quy tắc | Nội dung | Căn cứ |
|---|---|---|
| Ba cấp | Doc › phiên bản lớn (v1, v2… tên tự đặt) › mốc theo phiên (v3.2) và lần lưu kỹ thuật. Số phiên bản chạy riêng trong mỗi Doc và mỗi nhánh. | 09 §07.2 · DLK-03 |
| Số mốc không giới hạn 9 | Mốc là cặp số nguyên (5, 12) hiện là v5.12; sắp theo số, nên v5.10 đứng sau v5.9. Nhãn đủ chữ số. Bản đồ gộp mốc liền nhau khi một phiên bản có trên 6 mốc; mốc được giữ luôn hiện. | Đề xuất |
| Bản chính | Tác giả chọn; chưa chọn thì tự động là bản có lần ghi nội dung gần nhất trong nhánh, bỏ qua bản trắng mới tạo (thường là bản đang viết). Nhãn ghi “chính · tự động”. Sửa bản khác thì bản chính tự động đi theo; chọn tay để cố định. | 09 §01.3 · 16 §2 |
| Điểm Viết tiếp | Lưu nhánh, Doc, phiên bản, vị trí; theo máy. Dùng điểm còn hợp lệ, nếu không thì dùng đích Mở thông thường của đúng nhánh. | 09 §01.3 · DLK-17 |
| Kiểm đích trước vị trí | Đích còn đúng mà vị trí hỏng: giữ bản, thử neo gần nhất rồi đầu Doc. Đích hỏng: dùng đích Mở thông thường, vị trí mặc định. | 09 §01.3 · Lưu trữ §5.1 |
| Phiên bản hay nhánh | Phiên bản: cùng mạch truyện, viết lại một Doc. Nhánh: mạch truyện khác từ một điểm rẽ, kéo theo Wiki, Timeline, Ý tưởng riêng và thứ tự Chương riêng. | 09 Nhánh và Dùng chung · DLK-13 |
| Điểm rẽ | Cuối một Chương hoặc tại một mốc trong Chương. Kế thừa dữ liệu đã xác nhận đến điểm rẽ; phần sau mang sang làm kế hoạch nếu tác giả chọn; cảnh chưa kết thúc được đánh dấu. | 09 Tách nhánh · DLK-13 |
| Không gộp tự động | Nhánh giả định không gộp (quyết định 02/12, Q-04): đưa kết quả về bằng đặt nhánh đó làm chính hoặc dời, sao chép từng mục có xem trước. Giữa các nhánh khác dùng Sao chép (ID mới, dấu nguồn) hoặc Trích dẫn (ghim revision). | 10 §1.5 |
| Quan hệ dịch | Bản dịch là Doc riêng; lưu Doc, phiên bản và mốc nguồn thực sự đã dùng. Cần rà khi nguồn có mốc mới sau mốc đã dùng; nguồn khác bản chính thì gợi ý xem lại. | DLK-14 · NN-08 |
| Đăng tải | Mỗi lần đăng ghi Chương, nhánh, ngôn ngữ, đích, ngày, liên kết, revision. Mỗi đích có trạng thái riêng; “Có bản cập nhật chờ đăng” tính theo từng đích. Thiếu mốc thì ghi “Chưa gắn bản” và cho gắn sau. | DLK-15 · RS-16 |
| Bản ghim mở đúng mốc | Bản đã gửi, đăng, xuất mở đúng revision đã ghim, chỉ đọc, kể cả khi bản chính hay nhánh đã đổi. | 16 §2 · KT-10 |

### 10 · Ca kiểm
Bấm Thử để đặt lại ví dụ và luồng mở ở mục 6 theo ca.
