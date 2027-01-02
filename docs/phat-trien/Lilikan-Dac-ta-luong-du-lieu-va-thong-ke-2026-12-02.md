# Lilikan · Đặc tả thay đổi 01–02/12: luồng điều hướng, dữ liệu và thống kê sử dụng

- **Tạo lúc** 2026-12-02 10:27 (UTC+07:00)
- **Ảnh hưởng đến** [Biên bản quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-12-02) mục XII (thêm quyết định 01–02/12); [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) N2 §2 (xóa, lưu trữ Quyển, đánh số), M2 §1 (WIKI-15 gộp hồ sơ), M8 Hành trình viết (chuỗi ngày, sao lưu, thời hạn); danh mục mô-đun 02/12; [10](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) §1.4 (phần cục bộ), DLK-04, DLK-19, DLK-23; [16](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) P02/P03, P06, P09/P10, phím tắt; [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.4, §6.6, §7.1; [13](../hien-hanh/Lilikan-13-Ke-hoach-phat-trien.md) §4 và [14](../hien-hanh/Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md) §5 (gửi thống kê về sau); [ERD](../tam-hoan/Lilikan-ERD-Quan-he-bang-va-truong.md) §11 (bảng nhật ký, thống kê); [Danh sách việc 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md) (Q-01–Q-10, D-12, V-28, V-29); [Đối chiếu 23/11](Lilikan-Doi-chieu-dac-ta-du-lieu-voi-repo-2026-11-23.md) (BS-05, BS-09, BS-23).
- **Bản sửa của** Không có. Bổ sung cho [đặc tả 30/11](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md).

Nguồn là trang **Luồng điều hướng** của canvas thiết kế (bảng F1–F9) và các hàng 70–86 của A1.2 *Quyết định và lộ trình ghép*. Mục 1–2 là kết quả rà soát; mục 3–10 là quyết định của tác giả ngày 01–02/12 và các đề xuất đã ghi rõ là đề xuất; mục 11 là thay đổi dữ liệu; mục 12 là việc còn mở.

## Mục lục

1. [Quy tắc giao diện 01/12](#quy-tac-giao-dien)
2. [Rà soát luồng và dữ liệu (F1–F6)](#ra-soat)
3. [Xóa, lưu trữ Quyển và đánh số Chương (F7, F8)](#quyen-va-danh-so)
4. [Gộp hồ sơ trùng (F7)](#gop-ho-so)
5. [Kho: chuyển chỗ, mất thư mục, mở kho khác (F7)](#kho)
6. [Xóa Chương, gỡ quan hệ, bỏ lịch và các đề xuất (F8)](#ca-du-lieu)
7. [Câu hỏi mở đã giải, phím tắt, lối vào Quan hệ](#cau-hoi-mo)
8. [Ảnh và tài nguyên bản đồ (D-12)](#anh)
9. [Nhật ký cá nhân (F9)](#nhat-ky)
10. [Thống kê dùng chức năng, Thư viện chức năng, gửi về trang quản lý (F9)](#thong-ke)
11. [Thay đổi dữ liệu](#du-lieu)
12. [Việc còn mở](#con-mo)

<a id="quy-tac-giao-dien"></a>

## 1. Quy tắc giao diện 01/12

| Mã A1.2 | Quy tắc |
|---|---|
| 70 | Chọn một từ **4 lựa chọn trở lên** dùng menu đổ xuống (A11, A12 P6), kể cả hàng nút, hàng tab và thẻ có mô tả. Nút đoạn, nút biểu tượng, thẻ chỉ dùng cho 2–3 lựa chọn. Số lựa chọn đổi theo dữ liệu thì kiểu tự đổi theo; trên 7 lựa chọn có ô lọc. |
| 71 | Mọi vùng dạng canvas (biểu đồ, sơ đồ, bảng, lưới) **cuộn được cả ngang lẫn dọc và kéo được**: giữ chuột trên nền trống rồi kéo; con lăn cuộn dọc, Shift + con lăn cuộn ngang. Nội dung giữ cỡ thật, không bóp cho vừa khung; tiêu đề hàng, cột đứng yên khi cuộn. Kéo trên một mục vẫn là thao tác của mục đó. |

Áp cho mọi bảng chưa ghép và A0. Bảng ở trang Đã ghép vào A0 giữ nguyên làm bản lưu.

<a id="ra-soat"></a>

## 2. Rà soát luồng và dữ liệu (F1–F6)

Đối chiếu trên A0 ngày 01/12, cập nhật theo quyết định 02/12.

| Bảng | Nội dung | Kết quả chính |
|---|---|---|
| F1 · Sơ đồ điều hướng | Từ thanh điều hướng tới từng màn; số thao tác, điểm nghẽn | Đường vào Wiki × Timeline của Quyển cần 4 bước từ trang Quyển; nhiều nút cấu hình dẫn tới hộp “Công cụ và kiểm tra” còn là lối cụt. |
| F2 · Luồng thao tác | 79 chức năng, đường vào từng bước | 30 có chỗ đứng, 11 có chỗ còn thiếu, 5 cần 4 thao tác trở lên, 12 lối vào cụt, 16 đã thiết kế ở bảng riêng nhưng A0 chưa có đường tới, 5 chưa thiết kế. |
| F3 · Ma trận CRUD | 24 loại dữ liệu × Tạo, Xem, Sửa, Xóa, Khôi phục | Khôi phục là cột thiếu nhiều nhất; chỗ trỏ tới “Thư viện › Lưu trữ” chưa có trang. Xóa, khôi phục Quyển, Chương, gỡ quan hệ đã có thiết kế ở F7, F8. |
| F4 · Mật độ màn | 43 trạng thái màn A0 và 15 khung mẫu, đo ở 1440 × 900 | 8 màn Ngợp (trên 70 điều khiển hoặc 2.000 ký tự), 16 màn Dày. Nguyên nhân chung: vùng viết luôn có khoảng 46 điều khiển nền trước khi mở thêm gì. |
| F5 · Nhóm việc | Việc còn lại gom thành 15 nhóm, xếp 5 lô | Lô 0 chốt trước, Lô 1 sửa trên cái đã có, Lô 2 hộp và trang cấu hình, Lô 3 ghép Wiki, Mệnh đề, Bảng lệnh, Lô 4 thời gian và trang lớn. Nhóm quyết định còn treo chỉ còn “Mức mặc định của bản mẫu A0”. |
| F6 · Phần chạm dữ liệu | 40 thao tác xóa, gộp, dời, neo, nhập xuất, lưu | 16 thao tác chưa có thiết kế ở A0. Đối chiếu tài liệu: 16 đã có quy tắc trong 09, 10, 16, 17; phần còn lại được chốt ở mục 3–10 dưới đây. Không còn khoảng trống dữ liệu chưa có hướng. |

Tài liệu đã mô tả rõ nên không lập lại: thùng rác là Lưu trữ với xóa mềm (17 §3); xuất Markdown trước, DOCX, PDF, EPUB khi phát hành (17 §7.1); một máy cho một kho (17 §5.2); byte ảnh theo hash và dọn khi hết tham chiếu (17 §5.4).

<a id="quyen-va-danh-so"></a>

## 3. Xóa, lưu trữ Quyển và đánh số Chương (F7, F8)

### 3.1. Xóa Quyển

- **Quyển trống** (không Chương, bản thảo, hồ sơ, cảnh, ý tưởng): xóa ngay, thông báo có Hoàn tác.
- **Quyển có nội dung**: hộp cảnh báo nêu mức ảnh hưởng. Mọi thứ trong Quyển về cấp Truyện, giữ ID, dữ liệu và liên kết. Vị trí Chương vốn ở cấp Truyện (17 §2.3) nên thứ tự kể không đổi; các Chương hiện đúng chỗ cũ thành đoạn **Chương ngoài Quyển**. Hoàn tác theo lệnh cấu trúc (17 §5.5), chỉ trả về các mục chưa bị dời sau đó.
- **Dữ liệu thời gian**: mốc xảy ra, phần cảnh, bản ghi theo mốc, mốc tiết lộ và giờ theo lịch gắn vào Chương, cảnh, đoạn nên không đổi. Mốc gọi theo biên Quyển (“từ đầu Quyển 2”) đổi thành biên Chương tương ứng. Timeline, lịch đặt ở Quyển về Truyện; phạm vi xem “của Quyển” về phạm vi Truyện.
- **Mức riêng của Quyển**: Quyển bật Nâng cao mà Truyện ở Cơ bản thì dữ kiện chỉ có ở Nâng cao bị ẩn, không mất; hộp có lựa chọn nâng Truyện lên Nâng cao.
- **Mất theo Quyển** (lấy lại khi Hoàn tác): tên, mô tả, ảnh bìa, thẻ thể loại riêng. **Không đổi**: lần đăng, phiên bản, neo, liên kết, mệnh đề, quan hệ. Quyển có ở nhiều nhánh thì xóa ở các nhánh đó; Hoàn tác trả lại tất cả.

### 3.2. Lưu trữ cả Quyển

Dùng khi muốn bỏ hẳn một Quyển, kể cả Quyển ở giữa.

- Quyển và nội dung rời mạch truyện: không hiện ở danh sách, không tính số chữ, tiến độ, thứ tự kể. Mỗi Chương giữ khóa thứ tự để khôi phục đúng chỗ.
- Hồ sơ, ý tưởng, cảnh dự kiến đặt ở Quyển mặc định về Truyện (chọn được đi theo Quyển).
- Ba trục: phần cảnh rời thứ tự **được kể**; sự kiện vẫn ở trục **xảy ra** với nhãn “không còn lần kể”; mốc tiết lộ trong Quyển mất hiệu lực ở trục **được biết**. Bản ghi theo mốc rời mạch, trạng thái trước kéo dài tới bản ghi kế tiếp.
- Dữ kiện phía sau dựa vào Quyển (mất tích, đáp án mệnh đề, quan hệ bắt đầu, mốc tiết lộ, khúc lịch) vào **Cần đối chiếu**. Lilikan không tự sửa; khôi phục Quyển thì các việc này tự đóng.
- Thử trước: tạo nhánh rồi lưu trữ Quyển trong nhánh; vị trí Chương lưu theo nhánh nên nhánh chính không đổi.
- Khôi phục ở Thư viện › Lưu trữ về đúng chỗ; nếu hai Quyển bên cạnh đã đổi thì hỏi chỗ đặt. Xóa vĩnh viễn chỉ từ trang Lưu trữ, dùng mẫu “Xóa vĩnh viễn” (A3) kèm danh sách dữ liệu mất; Chương đã đăng có cảnh báo và giữ bản ghi lần đăng.

### 3.3. Đánh số Chương

- Số Chương đánh theo **cấp Truyện**, theo thứ tự kể. Dãy chính **bắt đầu từ số của Truyện, mặc định 1** (P-G69); dãy riêng của ngoại truyện vẫn từ 1. Quyển chỉ nhóm Chương. Chương ngoài Quyển vẫn có thể nằm giữa các Chương của một Quyển (Quyển 1 là Ch.1–80, ngoại truyện ở vị trí 20) và hiện xen đúng chỗ với nhãn **Ngoài Quyển**. Xóa Quyển không đổi số; lưu trữ Quyển thì số phía sau tính lại; Chương đã đăng giữ số đã đăng trong bản ghi lần đăng.
- **Tùy chọn theo loại Chương** ở Cài đặt của Truyện › Cấu trúc › Đánh số: mỗi loại (Ngoại truyện, Bách khoa, Ảnh minh họa…) chọn **tính hay không tính** vào thứ tự kể (số Timeline dùng) và **số Chương** theo dãy chính, dãy riêng (Ngoại truyện 1, 2…) hoặc không số. Chương chính luôn tính và luôn theo dãy chính. Đổi tùy chọn chỉ đổi số hiển thị, không đổi vị trí hay ID.

<a id="gop-ho-so"></a>

## 4. Gộp hồ sơ trùng (F7)

Mở từ đề xuất “Có thể trùng” (Duyệt Wiki sau Chương, Kiểm tra, Cần xử lý, lúc tạo hồ sơ) hoặc menu ⋯ của hồ sơ › Gộp với hồ sơ khác…

| Phần | Quy tắc |
|---|---|
| Độ khớp (100) | Tên và bí danh 30 · loại, nhãn 10 · trường giống 25 · quan hệ chung 15 · không cùng có mặt 20. Cùng có mặt ở một cảnh hoặc có quan hệ với nhau kéo điểm xuống mạnh vì đó là dấu hiệu hai người khác nhau. |
| Ngưỡng | Từ 70: đề xuất gộp. 40–69: chỉ hiện khi tác giả mở Gộp. Dưới 40: vẫn gộp được, cảnh báo nêu lý do và cần xác nhận lần hai. |
| Đích | Mặc định hồ sơ có nhiều trường và liên kết hơn; đổi đích được. Đích giữ ID; ID hồ sơ bị gộp thành **chuyển hướng** về đích để lịch sử, gói, bản xuất cũ mở đúng; tên của nó thành bí danh. |
| Trường | Giống nhau giữ một; một bên có thì bổ sung; mâu thuẫn để tác giả chọn A, B hoặc giữ cả hai. Giá trị theo mốc ở mốc khác nhau nối thành chuỗi; cùng mốc khác giá trị là mâu thuẫn. |
| Liên kết đang dùng | Liệt kê theo loại trước khi gộp: liên kết trong bản văn (chữ giữ nguyên), cảnh có mặt, bản ghi theo mốc, mệnh đề, quan hệ, ý tưởng, phạm vi. Tất cả trỏ sang đích; trùng thì gộp căn cứ; quan hệ giữa hai hồ sơ với nhau vào Lưu trữ, hoàn tác thì trở lại (sửa 23/12, P-M57); cảnh có cả hai vào Cần đối chiếu. Một bên Dùng chung thì đích phải là Dùng chung. |
| Hoàn tác | Trả lại cả hai hồ sơ và từng liên kết. |

<a id="kho"></a>

## 5. Kho: chuyển chỗ, mất thư mục, mở kho khác (F7)

Bản làm việc (SQLite) đi kèm ứng dụng, người dùng không thao tác trực tiếp. Thư mục kho là bộ tệp người dùng chọn chỗ, đọc được, mang đi được (10 §1.1, 17 §7).

| Ca | Xử lý |
|---|---|
| Chuyển kho trong ứng dụng | Cài đặt › Dữ liệu › Kho và sao lưu › Chuyển kho…: xem trước dung lượng và chỗ trống, chép, kiểm từng tệp theo hash rồi mới đổi đích; lỗi giữa chừng giữ chỗ cũ. Thư mục cũ giữ lại hoặc vào Thùng rác của Windows. |
| Thư mục kho bị dời ngoài ứng dụng | Khi mở không thấy đích: (1) **chỉ chỗ mới**: kiểm mã kho trong tệp kê khai, nối lại, lập lại chỉ mục; bộ tệp cũ hơn bản làm việc thì cập nhật bộ tệp, bộ tệp có sửa từ bên ngoài thì mở luồng nhập có xem trước; thư mục của kho khác thì báo và không nối. (2) **dựng lại thư mục** từ bản làm việc, như lần sao lưu đầu tiên. Hoặc để sau: vẫn viết được, thanh trạng thái báo “Sao lưu tạm dừng · không thấy thư mục kho”. |
| Mở kho khác (chia sẻ, kho mẫu) | Thư viện › ⋯ › Mở kho khác…: xem trước tên, nguồn, số Truyện, dung lượng, phiên bản định dạng. Mở **chỉ đọc** (mặc định, có “Tạo bản sao để sửa”) hoặc **thêm thành Thư viện mới** trên máy với bản làm việc và thư mục riêng. Các Thư viện tách biệt, không trộn ID. Đưa một Truyện sang kho mình bằng Xuất gói rồi Nhập (bản sao nhận ID mới, giữ dấu nguồn, 17 §7.4). |

<a id="ca-du-lieu"></a>

## 6. Xóa Chương, gỡ quan hệ, bỏ lịch và các đề xuất (F8)

| Ca | Quyết định hoặc đề xuất |
|---|---|
| Xóa Chương hoặc cảnh | Chương vào Lưu trữ cùng cảnh, bản thảo, phiên bản, ghi chú gắn đoạn; có Hoàn tác. Lượt mệnh đề ở cảnh bị xóa được **làm nổi ở trang Mệnh đề**; tác giả ẩn lượt hoặc gắn cảnh khác. Hộp xóa có tùy chọn **ẩn luôn**. Bản ghi theo mốc gắn đoạn trong Chương vào Cần gắn lại kèm mốc cũ (17 §6.1). Số Chương phía sau tính lại theo cấp Truyện; Chương đã đăng giữ số đã đăng. |
| Gỡ một quan hệ | Hộp gỡ **hiện cả hai chiều** (tên ngược) trước khi cho gỡ, kèm các thái độ giữa cặp đó (mỗi thái độ là một quan hệ nửa cạnh riêng, đặc tả 30/11 §4.1) để tác giả chọn gỡ theo (sửa 21/12). Nêu phần suy ra mất theo, mệnh đề dùng quan hệ làm căn cứ (vào Cần đối chiếu); căn cứ trong bản văn giữ trong lịch sử. |
| Xóa loại quan hệ | Liệt kê các cặp đang dùng; chuyển sang loại khác (giữ khoảng hiệu lực; xóa một loại thái độ thì chuyển sang một loại thái độ khác; loại đích không đối xứng thì hỏi chiều từng cặp) hoặc gỡ cả; khôi phục được. |
| Bỏ một lịch đang dùng | Kiểm ảnh hưởng (cảnh gắn giờ, khu vực, sự kiện lặp, lịch mượn, quy đổi). Nhắc xử lý trước: lịch mượn tách thành lịch độc lập; cảnh không quy đổi được vào Cần xử lý. Rồi **ẩn liên kết** giữ giá trị gốc, hoặc quy đổi sang lịch khác rồi ẩn. Lịch vào Lưu trữ; khôi phục là liên kết hiện lại như cũ. |
| Đổi tên thẻ Wiki, nhãn Chương · đề xuất | Đổi tên giữ ID, mọi hồ sơ đổi theo. Tên mới trùng thẻ có sẵn thì đề nghị gộp thẻ, nêu số hồ sơ mang cả hai. |
| Nhập tệp .docx, .md, .txt | Thư viện › Tạo › Nhập bản thảo…, chọn một hay nhiều tệp rồi xem trước, chỉnh và chọn đích ở cùng một màn ([P-G34](../phieu/P-G34-doc-tep-word-va-tach-chuong.md), [P-G35](../phieu/P-G35-ghi-ban-thao-nhap-vao-truyen.md), [P-F66](../phieu/P-F66-hop-nhap-ban-thao-tu-tep.md)). Tách Chương theo đề mục, chữ “Chương N”, chữ đầu dòng do tác giả gõ, ngắt trang hoặc mỗi tệp một Chương; nhận loại Chương theo chữ “Ngoại truyện”, “Phụ lục”, “Mở đầu”. Giữ đoạn, đề mục, đậm, nghiêng, gạch chân, gạch ngang, liên kết; mục danh sách thành đoạn, chú thích gom ở cuối Chương. Bỏ và liệt kê ảnh, bình luận, theo dõi thay đổi, phông, cỡ, màu. Tệp rời luôn là nội dung mới (10 §1.2): Chương trùng tên vẫn thêm mới, bản xem trước đánh dấu. Ghi trọn lượt hoặc không ghi gì; bỏ lượt nhập thì các mục của lượt vào Lưu trữ. Chữ nhập vào không tính vào Sản lượng. |
| Bản đồ suy từ giáp ranh · đề xuất dữ liệu | Bảng giáp ranh trên hồ sơ nơi chốn: vùng, giáp, hướng, địa hình ngăn cách, vùng trung tâm; Lilikan suy phần còn lại và đánh dấu “suy ra · cần xác nhận” (WIKI-14). Trình vẽ để sau; bản đồ dựng từ chính bảng này, tài nguyên ảnh lấy từ Thư viện › Ảnh. |

<a id="cau-hoi-mo"></a>

## 7. Câu hỏi mở đã giải, phím tắt, lối vào Quan hệ

Các câu hỏi trong [danh sách việc 23/11](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md#1-quyết-định-cần-tác-giả-chọn):

| Mã | Kết quả |
|---|---|
| Q-01 | Đánh số theo cấp Truyện, tùy chọn theo loại Chương (mục 3.3). |
| Q-02 | Chương trống giữ, không tự dọn, không nhắc; danh sách có lọc “Trống”. |
| Q-03 | Tuyến là một loại nhánh (đường đọc có nhãn lựa chọn, kết thúc). Chính thống hay giả định là thuộc tính diễn giải gắn lên nhánh, độc lập với tuyến. |
| Q-04 | Nhánh giả định không gộp như tuyến Dạng 2. Đưa kết quả về bằng đặt nhánh đó làm chính, hoặc dời, sao chép từng mục có xem trước. |
| Q-06 | Bản chính tự động là phiên bản có **lần ghi nội dung gần nhất** trong cùng nhánh, bỏ qua bản trắng mới tạo. Tác giả tự đặt bản chính thì tắt tự động cho Doc đó (nhãn “chính · tự động” thành “chính”). |
| Q-08 | Lời nhắc thêm gói dùng chung chính sách Để sau, Bỏ gợi ý. |
| Q-09 | Thái độ hai nửa quan hệ ở Cơ bản, vì không cần lớp “ai biết” hay suy luận. |
| Q-10 | Khi xem, mục hồ sơ trống thu thành một dòng tiêu đề có “+ thêm”; khi soạn hiện đủ. |

Q-05 (hợp nhất nhánh lịch sử 22/11) vẫn theo dõi ở repo.

**Phím tắt.** **Ctrl+K** giữ cho Liên kết. **Ctrl+P** là Mở nhanh. **Bảng lệnh** dùng **Ctrl+Shift+P** và gộp “Công cụ nâng cao…” vào đó (đặc tả màn 23/11 ghi Ctrl+Shift+P cho Công cụ nâng cao; nay là một lối).

**Lối vào Quan hệ.** Góc nhìn theo nhân vật ở tab **Quan hệ** trong hồ sơ. Góc nhìn tổng thể mở bằng **＋ tab › Quan hệ** như Timeline, Wiki × Timeline. Trang Wiki có mục **Sơ đồ quan hệ**.

<a id="anh"></a>

## 8. Ảnh và tài nguyên bản đồ (D-12)

| Phần | Quyết định |
|---|---|
| Nơi để | Thư viện › Ảnh có thư mục riêng **Tài nguyên bản đồ**, tách khỏi ảnh thường. Người dùng tự thêm tài nguyên tự tạo hoặc tải gói có sẵn. |
| Sao lưu | Gói có sẵn và gói tải về **không** vào bản sao lưu (tải lại được). Ảnh người dùng tải lên, kể cả tài nguyên tự tạo, **có** vào. |
| Chia sẻ kho, Truyện | Tùy chọn mang theo ảnh từ gói; mặc định **chỉ mang ảnh đang dùng** trong tài liệu. Chỗ dùng ghi gói, mã tài nguyên, phiên bản, hash để máy nhận đã có gói thì không chép lại. |
| Nhập ảnh | Mặc định **xóa GPS và EXIF**. Nhận PNG, JPG, WebP, GIF; SVG chuyển thành ảnh thường khi nhập (SVG có thể chứa mã). Có giới hạn dung lượng mỗi ảnh. Ảnh thu nhỏ là dữ liệu dựng lại, không sao lưu. |
| Theo mẫu đã có | Mục Ảnh có mã cố định và phiên bản; thay tệp tạo phiên bản mới trỏ tới byte bất biến. Mô tả thay thế theo ảnh, chú thích theo từng chỗ dùng. Liên kết có loại: bìa, chân dung, minh họa cảnh, moodboard, bản đồ nơi chốn, tham khảo. Có dấu Đã sử dụng và số chỗ dùng. Xóa, trùng, thiếu byte theo mẫu F7, F8 và 17 §5.4. |

<a id="nhat-ky"></a>

## 9. Nhật ký cá nhân (F9)

| Phần | Quyết định |
|---|---|
| Sao lưu | Nhật ký cá nhân (phiên, quãng, bộ đếm, mục tiêu, cột mốc, ghi chú phiên) vào **bản sao lưu kho dưới dạng tệp riêng**, mặc định bật, tắt được. Gói chia sẻ Truyện hay kho không bao giờ mang theo (10). |
| Thời hạn giữ | Phiên và tổng theo ngày giữ mãi. Quãng viết chi tiết mặc định **12 tháng** rồi gộp theo ngày; chọn được 3 tháng, 12 tháng hoặc giữ hết. Cạnh tùy chọn hiện dung lượng nhật ký và mốc chi tiết cũ nhất (ví dụ “Nhật ký đang chiếm 48 MB · chi tiết từ 12/2025”); không có cảnh báo riêng. |
| Phân bố theo giờ | Tổng theo ngày giữ thêm **24 ô** phút viết theo từng giờ cho mỗi phạm vi, để biểu đồ thói quen theo khung giờ của các năm cũ còn sau khi gộp. |
| Chuỗi ngày viết | Tùy chọn hiển thị, **mặc định tắt**; mặc định vẫn là tiến độ theo kỳ (09 HTV). Khi bật: chọn tính một ngày theo “có phiên viết” hay “đạt mục tiêu ngày”, và số ngày nghỉ mỗi tuần không ngắt chuỗi (0, 1, 2). Mất chuỗi không có thông báo, chỉ đổi con số. |

**Phép tính dung lượng 02/12.** Dựng các bảng nhật ký trong SQLite, nạp dữ liệu giả và đo tệp sau VACUUM. Thay đổi được gộp trong bộ nhớ thành quãng viết (nghỉ quá 60 giây hoặc đổi Doc thì sang quãng mới), không ghi từng thay đổi.

| Mỗi phiên | Dung lượng |
|---|---|
| Chỉ dòng phiên | 92 B |
| 100 thay đổi → khoảng 10 quãng, 6 dòng đếm | 1,1 KB |
| 300 thay đổi → khoảng 25 quãng, 10 dòng đếm | 2,3 KB |
| 500 thay đổi → khoảng 60 quãng, 20 dòng đếm | 5,1 KB |
| Ghi từng thay đổi (100 / 500) | 7,5 / 28,8 KB |

| Thư viện 10 Truyện (nhánh +20% phiên) | Ít nhất · 200 chương, 5 phiên, 100 thay đổi | Trung bình · 1.100, 6,5, 300 | Nhiều nhất · 2.000, 8, 500 |
|---|---|---|---|
| Số phiên | 12.000 | 85.800 | 192.000 |
| Giữ hết chi tiết | 13 MB | 197 MB | 987 MB |
| Chỉ dòng phiên | 1,1 MB | 7,9 MB | 17,7 MB |
| Ghi từng thay đổi | 90 MB | khoảng 1,5 GB | 5,5 GB |
| Bản văn một bản (2.000 từ mỗi chương) | khoảng 25 MB | khoảng 140 MB | khoảng 250 MB |

Theo năm: 1 chương/ngày, 5 phiên, 100 thay đổi là 2,4 MB; 2 chương/ngày, 6,5 phiên, 300 thay đổi là 13 MB; 3 chương/ngày, 8 phiên, 500 thay đổi là 54 MB. Tổng ngày 10 năm × 3 phạm vi khoảng 0,5 MB. Kết luận: không ghi từng thay đổi; giữ chi tiết 12 tháng giới hạn nhật ký khoảng 55 MB với người viết dày nhất; “Giữ hết” vẫn cho chọn.

<a id="thong-ke"></a>

## 10. Thống kê dùng chức năng, Thư viện chức năng, gửi về trang quản lý (F9)

| Phần | Quyết định |
|---|---|
| Ghi trên máy | Ghi số lần **mở** và **dùng thành công** theo ngày, mã chức năng, lối mở. Không ghi nội dung. Lưu ở `usage.sqlite3` trong vùng dữ liệu ứng dụng (theo máy), **không vào bản sao lưu**; cài lại máy thì đếm lại từ 0. Tắt được ở Cài đặt › Dữ liệu › Thống kê sử dụng. |
| Không gợi ý | App **không dùng số đếm để gợi ý**: không huy hiệu, chấm đỏ, thông báo “bạn chưa thử…”, không xếp chức năng theo ý máy. |
| Thư viện chức năng | Mở từ Cài đặt › Trợ giúp › Thư viện chức năng, Bảng lệnh, hoặc liên kết “Xem tất cả chức năng” ở hộp Công cụ nâng cao. Hiện số chức năng đã dùng trên tổng, số chưa khám phá, thanh theo nhóm; mỗi chức năng một thẻ có số lần, lần cuối; chi tiết có cột theo 6 tháng và lối mở. Lọc (Tất cả, Đã dùng, Chưa khám phá), nhóm, sắp xếp, kỳ đếm (toàn bộ, 30 ngày) do người dùng chọn. “Đã khám phá” là đã dùng thành công ít nhất một lần; mỗi chức năng tự định nghĩa lượt dùng thành công (SD-04). Chức năng Nâng cao đang tắt có nút “Bật…” mở đúng chỗ bật, không tự bật. |
| Gửi về trang quản lý · về sau | Chỉ khi người dùng đồng ý. Hỏi **một lần**, ở Thư viện sau phiên viết thứ 3, không hỏi lúc cài, không chen lúc đang viết; “Không gửi” và “Đồng ý gửi” ngang nhau; đóng hộp là chưa quyết, hỏi lại sau 30 ngày đúng một lần. Gửi: mã cài đặt ngẫu nhiên (đổi được, không nối mã cũ), phiên bản app, hệ điều hành, ngôn ngữ giao diện, mức bộ công cụ, cỡ kho theo khoảng; theo ngày: mã chức năng, mã lối mở, số lần mở, số lần dùng thành công. **Không bao giờ gửi**: nội dung, tên Truyện, Chương, hồ sơ, tên tệp, đường dẫn, chữ tìm kiếm, phím gõ, đoạn dán, nhật ký viết cá nhân. Gửi theo lô tuần khi có mạng; lỗi giữ lô tối đa 4 tuần; người dùng xem trước đúng lô sẽ gửi; tắt gửi xóa mọi lô chưa gửi; đổi danh mục trường thì hỏi lại. |
| Trước khi có trang quản lý | Chỉ ghi trên máy (13 §4, 14 §5). Bật gửi khi có trang quản lý, chính sách quyền riêng tư công bố, nơi nhận và hạn giữ. Trang quản lý chỉ xem số tổng; nhóm dưới 20 cài đặt gộp hoặc ẩn (05). Số liệu chỉ phản ánh người đồng ý gửi, thường là người dùng tích cực hơn. |

<a id="du-lieu"></a>

## 11. Thay đổi dữ liệu

Bổ sung cho ERD §11 và 17 §6.4–6.6. Tên bảng là đề xuất để viết DDL.

| Bảng hoặc trường | Nơi lưu | Khóa, trường | Vòng đời |
|---|---|---|---|
| Danh mục chức năng | Trong app | `feature_key`, nhóm, mức, phiên bản thêm vào, định nghĩa lượt dùng thành công | Đổi theo bản cập nhật; không lưu |
| `usage_feature_daily` | `usage.sqlite3` | PK `(day, feature_key, entry_key)` · `opened`, `used_ok` | Theo ngày 12 tháng rồi gộp theo tháng; xóa ở Cài đặt |
| `usage_feature_totals` | `usage.sqlite3` | PK `feature_key` · `first_used_utc`, `last_used_utc`, `used_ok_total` | Giữ đến khi người dùng xóa |
| `telemetry_state` | `usage.sqlite3` | `install_id`, `consent` (chưa hỏi, có, không), `consent_version`, `asked_utc`, `decided_utc` | Đổi mã tạo `install_id` mới |
| `telemetry_outbox` | `usage.sqlite3` | PK `batch_id` · kỳ, payload đã dựng, `attempts`, `sent_utc` | Gửi xong xóa payload; lỗi giữ 4 tuần; tắt gửi là xóa |
| `local_goals`, `local_goal_periods` | Nhật ký cá nhân | Mục tiêu (cách đo, phạm vi, chỉ tiêu); từng kỳ với tạm dừng, đổi chỉ tiêu | Theo sao lưu nhật ký |
| `local_milestones`, `local_pins` | Nhật ký cá nhân | Cột mốc cá nhân hoặc của Truyện; ghim lên Thư viện | Theo sao lưu nhật ký |
| `local_session_notes`, `local_manual_entries` | Nhật ký cá nhân | Ghi chú kết phiên; việc ghi tay ngoài Soạn thảo | Theo sao lưu nhật ký |
| `local_daily_totals` | Nhật ký cá nhân | PK `(day, scope_kind, scope_id?)` · phút tích cực, chữ thêm, bỏ, số phiên, `hour_hist` (24 ô), `count_rule_version` | Nhận phần gộp từ `local_activity_spans` khi quá hạn chi tiết |
| `local_journal_prefs` | Nhật ký cá nhân | Giữ chi tiết, chuỗi ngày (bật, cách tính, ngày nghỉ), sao lưu nhật ký | Theo sao lưu nhật ký |
| Đánh số theo loại Chương | Cấu hình Truyện | Theo loại Chương: `counts_in_order` (có, không), `numbering` (dãy chính, dãy riêng, không số) | Đi theo gói Truyện |
| Lưu trữ Quyển | Cấu trúc | Quyển và Chương giữ khóa thứ tự, cờ rời mạch; việc Cần đối chiếu gắn lượt lưu trữ | Khôi phục đóng việc liên quan |
| Gộp hồ sơ | Wiki | ID bị gộp thành bản ghi chuyển hướng; bí danh; nhật ký gộp (trường đã chọn, liên kết đã chuyển, quan hệ đã bỏ) | Hoàn tác đọc nhật ký gộp |
| Bản chính tự động | Phiên bản | Cờ tự động theo Doc; mốc lần ghi nội dung gần nhất theo nhánh | Tác giả đặt bản chính thì tắt cờ |
| Ảnh | Kho tài nguyên | Mục Ảnh (mã cố định) → phiên bản → byte theo hash; alt theo ảnh; chỗ dùng có loại và chú thích; nguồn gói, mã tài nguyên, phiên bản gói | Byte theo 17 §5.4; gói không sao lưu |

`usage.sqlite3` tách khỏi kho chẩn đoán (14 ngày, 32 MiB, 17 §6.4) vì vòng đời khác; ghi theo lô trong bộ nhớ, ngoài giao dịch nghiệp vụ.

<a id="con-mo"></a>

## 12. Việc còn mở

| Việc | Ghi chú |
|---|---|
| Mức mặc định của bản mẫu A0 | Câu hỏi còn treo duy nhất ở F5 Lô 0. |
| Q-05 | Theo dõi nhánh cũ ở repo. |
| D-19, D-20, D-03 | Hợp đồng lưu trữ chi tiết cho lịch, quan hệ và cấp bậc, lượt và đáp án mệnh đề: việc viết, không cần quyết định. |
| DDL bản nháp | Phần nền và từng mô-đun theo ERD và các bảng ở mục 11, mỗi mô-đun một nhóm bảng. |
| Ghép vào A0 | F7, F8, F9 và lối vào ở F1, F2 (Bảng lệnh, Quan hệ, Nhập từ tệp, Lưu trữ) chưa có trên A0. |
| Trang quản lý thống kê | Chưa thiết kế: chức năng dùng nhiều, dùng ít, theo phiên bản; nơi nhận và chính sách dữ liệu. |
