# Lilikan · Danh sách việc chưa làm

- **Tạo lúc** 2026-11-23 21:05 (UTC+07:00)
- **Ảnh hưởng đến** Không có thay đổi trực tiếp. Đây là danh sách gom việc, dẫn tới:
  - [Rà soát 22/11](Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) §1–4
  - [Đặc tả dữ liệu và trạng thái còn thiếu](https://chatgpt.com/library?file_id=libfile_f6013979735c8191b3751669fbd469a1&account_id=personal) BS-01–25 và §10
  - [Đặc tả thành phần chung A1](Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md)
  - Lộ trình ghép và bảng thu gọn khối ở A1.2 trên canvas *Lilikan · Thiết kế UI/UX*
- **Bản sửa của** Không có.

**Cập nhật đối chiếu** 2026-12-02 10:27 (UTC+07:00). [Quyết định 01–02/12](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-12-02) · [Đặc tả 02/12](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md): Q-01–Q-04, Q-06, Q-08–Q-10 và D-12 đã chốt; V-28, V-29 có thiết kế dữ liệu. Mốc trước: 2026-11-30 22:40 (UTC+07:00). [Quyết định 26–30/11](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-30) · [Đặc tả 30/11](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md). Mốc trước: 2026-11-24 09:26. [Quyết định 24/11](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24) · [Tổng hợp 21–24/11](Lilikan-Tong-hop-thao-luan-va-quyet-dinh-2026-11-21-24.md).

Gom các việc còn mở tính đến 30/11, gồm thiết kế trên canvas, tài liệu hiện hành, quyết định của tác giả và việc trên repo.

- **Nguồn:** cột “còn:” trong lộ trình A1.2, bảng thu gọn khối A1.2, rà soát 22/11, đặc tả dữ liệu 23/11 và các đề xuất đã nêu trong trao đổi mà chưa được trả lời.
- **Trạng thái:**
  - **Chưa**: chưa bắt đầu.
  - **Một phần**: đã có một phần ở A0 hoặc bảng riêng.
  - **Chờ quyết**: cần tác giả chọn trước khi làm.
- **Đợt** là thứ tự đề xuất. Đợt 1 là việc nên làm trước vì việc khác phụ thuộc vào nó.

## 1. Quyết định cần tác giả chọn

Các mục này chặn việc ở phần sau, nên đặt lên đầu.

| Mã | Câu hỏi | Chặn | Nguồn |
|---|---|---|---|
| Q-01 | Đánh số Chương mặc định: liên tục cả Truyện (như A0) hay mỗi Quyển bắt đầu từ 1? Cả hai vẫn là tùy chọn **Đã chốt 02/12** ([mục 3.3](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so)) | V-04, D-01 | Đặc tả dữ liệu §10.1 |
| Q-02 | Chương trống để lâu: giữ mãi hay gợi ý dọn khi đóng Truyện? **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | D-01 | §10.2 |
| Q-03 | “Tuyến” có là phạm vi riêng bên cạnh Chính thống / Giả định không? **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | V-08, D-07 | §10.3 |
| Q-04 | Gộp chỉ cho tuyến Dạng 2, hay cả nhánh giả định khi hồ sơ khớp? **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | V-08, D-07 | §10.4 |
| Q-05 | Có cần hợp nhất nhánh lịch sử 22/11 để ghi quan hệ commit? Báo cáo đã có trong mục phát triển. | Theo dõi nhánh cũ | Repo |
| Q-06 | Bản chính tự động xác định “mới nhất” theo lúc tạo, lúc sửa hay mốc đủ điều kiện nào? Thử cả sửa bản cũ, tạo bản trắng và đổi nhánh. **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | D-04 | BS-09/10 |
| Q-08 | Lời nhắc thêm gói theo thể loại dùng chung chính sách Để sau/Bỏ gợi ý hay có vòng đời riêng? **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | D-05, V-05 | BS-07/08 |
| Q-09 | Thái độ hai nửa cạnh của quan hệ Wiki ở Cơ bản (như hiện nay) hay chuyển sang Nâng cao? Nếu chuyển, sửa A10 theo **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | V-27, D-21 | [Đặc tả 30/11 §7](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a18) |
| Q-10 | Hồ sơ Wiki: mục đã thêm nhưng còn trống có thu gọn thành một dòng tiêu đề không? **Đã chốt 02/12** ([mục 7](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | V-25 | [Đặc tả 30/11 §1](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a15) |

**Q-07 · Đã chốt ngày 24/11.** Thêm Quyển tạo Quyển trống. Gom Chương vào Quyển là lệnh riêng với Quyển đã có hoặc Quyển mới. Giữ việc ghép, xem trước và hoàn tác theo V-02/D-01. [BS-05 và quyết định 61](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24).

## 2. Thiết kế trên canvas

### 2.1. Ghép vào A0

| Mã | Việc | Còn thiếu | Bảng nguồn | Trạng thái | Đợt |
|---|---|---|---|---|---|
| V-01 | Phiên bản và luồng mở | Cột công cụ Phiên bản dạng bản đồ, nhãn đầu trang ghi bản chính (có “chính · tự động”), khung phụ mở mốc ghim chỉ đọc, Viết tiếp theo điểm cục bộ | A13 | Chưa | 1 |
| V-02 | Trang Truyện, trang Quyển | Tạo Chương từ bản thảo, chuyển Chương giữa Quyển, chọn ảnh bìa. Ghép **Thêm Quyển trống** và **Gom Chương vào Quyển…** theo Q-07 đã chốt | A0 | Một phần | 1 |
| V-03 | Tạo tức thì cho mục khác | Wiki, Ý tưởng, Timeline (cảnh, sự kiện), Ảnh: tạo mục trống rồi mở ngay, giống Truyện và Chương | A0 | Chưa | 1 |
| V-04 | Đánh số Chương | Tùy chọn liên tục / theo Quyển, mục ngoài dãy (Mở đầu, Ngoại truyện), hậu tố nhánh | A0 · BS-04 | Chờ quyết Q-01 | 2 |
| V-05 | Bộ công cụ | Trang tinh chỉnh từng công cụ, hộp Công cụ và kiểm tra của Quyển, thay ba bộ khởi đầu ở Cài đặt bằng Cách viết + gói, ẩn/hiện mục ray theo bộ | A10 | Một phần | 2 |
| V-06 | Bộ định dạng vai trò | Cài đặt › Soạn thảo › Bộ định dạng vai trò; Kiểm tra › Thành phần văn bản; gói LitRPG bật sẵn bộ Web novel | A14 | Chưa | 2 |
| V-07 | Dời, Sao chép, Trích dẫn | Hộp xem trước cho dời một hoặc nhóm mục; sao chép giữ dấu nguồn; trích dẫn ghim revision giữa nhánh | A13 · 17 §5.5 | Chưa | 2 |
| V-08 | Truyện có lựa chọn | Đưa phần lựa chọn của A13 vào A0: Dạng 1/Dạng 2 ở Timeline cột, bảng gộp toàn bộ hồ sơ ở hai đầu nối theo BS-19, Kiểm tra cấu trúc | A13 | Quy tắc Dạng 2 đã chốt. Phạm vi còn Q-03/Q-04 | 3 |
| V-09 | Soạn thảo | Kiểm độ đầy đủ của Bản thảo phụ, Timeline cột, Wiki theo thẻ, Thêm công cụ và lối Công cụ nâng cao (Ctrl+Shift+P) trên A0. A1.2 dòng 5 và 8 đã ghi các thành phần có mẫu. | M02, T3, A1.2 | Có mẫu · chờ xác minh | 2 |
| V-10 | Wiki × Timeline | Lọc cột theo Quyển cho tab “Quyển 2”; nối mức Wiki, Timeline trong Cài đặt | A5 | Một phần | 3 |
| V-11 | Gợi ý Wiki tự động | Lớp Phiên bản và khung Gợi ý trong A5; ứng viên trong cột Wiki A0 | A6 | Chưa | 3 |
| V-12 | Duyệt Wiki sau Chương | Nút và luồng sáu bước ở cột công cụ. Hồ sơ theo mốc đã có mẫu A9, kiểm lối mở từ lượt duyệt. | A7, A9 | Chưa ghép luồng duyệt | 3 |
| V-13 | Mệnh đề | Danh sách ở trang Wiki (mục Mệnh đề) và thẻ Tài liệu; nút “+ Cách hiểu” trong hồ sơ; mốc ■ ở lớp Người biết | A8 | Chưa | 2 |
| V-14 | Hồ sơ Wiki chi tiết | Sửa tại chỗ, sắp xếp thẻ | A9 | Một phần | 2 |
| V-15 | Cửa sổ và bộ duyệt hồ sơ | Thay cửa sổ chọn chủ thể A0/A5 và “Gắn với” A8 bằng cửa sổ lớn; “Xem tất cả” ở cột Wiki mở cửa sổ lớn; Bảng lệnh | A11 | Chưa | 3 |
| V-16 | Mẫu bộ chọn, bộ lọc | Thay hàng nút Cấu hình, Chủ đề ở A5 bằng ma trận, ô màu; lớp xem dùng nút đoạn có icon; câu lọc cho danh sách mệnh đề; lớp có mắt cho Timeline | A12 | Chưa | 3 |
| V-17 | Icon gắn mục | Chữ T, Lưới, bảng chọn F24 ở trang Wiki | A4 | Một phần | 3 |

### 2.2. Trang và mô-đun chưa ghép

| Mã | Việc | Bảng nguồn | Trạng thái | Đợt |
|---|---|---|---|---|
| V-18 | Trang danh sách Wiki, trang Ý tưởng riêng và Cần xử lý. Trang Chi tiết Wiki dùng A9 đã có trong A0. | M03, A9 | Chờ ghép | 2 |
| V-19 | Tìm kiếm (P08) | M06 | Đã đặc tả P08. Chờ ghép A0 (phần nền N5) | 2 |
| V-20 | Ý tưởng, Wiki, Timeline dạng mô-đun đầy đủ | M03–M05c | Chưa | 3 |
| V-21 | Ngôn ngữ & đối chiếu, Hành trình viết | M07, M08 | Chưa chia phạm vi (M10, M8 ở 09) | 4 |
| V-22 | Trạng thái khó: lỗi lưu, chỉ đọc, kho trống | Trạng thái | Ghép theo từng mục | theo mục |
| V-23 | Duyệt nhanh Wiki và Ý tưởng | P06, P05/P04, đặc tả màn P01 | Đã đặc tả. Chờ ghép, kiểm biên danh sách và lỗi lưu | 2 |
| V-24 | Nhãn trạng thái Chương | A1.2 #62, P01/P02, DLK-15/18 | Đã chốt sáu nhãn và cơ chế hiển thị. Còn ba nhãn mặc định cụ thể, thiếu nhãn bật phía trước và nghiệm thu với lịch sử đăng | 2 |
| V-25 | Soạn hồ sơ Wiki: tạo trang trống, tab Wiki, Mục Wiki theo nhãn, Bản thảo / Điền trường | A15 | Đã thiết kế. Chờ ghép A0 | 2 |
| V-26 | Lịch hư cấu, gắn thời gian vào cảnh, Timeline theo thời gian thế giới, sự kiện lặp, thời gian đặc biệt | A16, A17 | Đã thiết kế. Chờ ghép Timeline và cột công cụ A0 | 3 |
| V-27 | Quan hệ Wiki × Wiki: năm sơ đồ, hai mức, suy ra và kiểm tra; tab Quan hệ trong hồ sơ | A18 | Đã thiết kế. Chờ ghép A0 và A9, chờ Q-09 | 3 |
| V-28 | Bản đồ sinh từ dữ liệu nơi chốn (giáp theo hướng, vùng trung tâm, địa hình ngăn cách) | A18 nơi chốn | Dữ liệu giáp ranh có đề xuất (F8 mục 7, [§6](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#ca-du-lieu)); trình vẽ chưa thiết kế | 4 |
| V-29 | Kho ảnh tài sản bản đồ trong mục Ảnh, lưu trên máy | Ảnh | Quy tắc đã chốt cùng D-12 ([§8](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#anh)); màn chưa vẽ | 4 |

### 2.3. Thu gọn khối

Theo quy tắc thu gọn ở A1.1/A1.2.

| Mã | Nơi | Cần làm | Trạng thái |
|---|---|---|---|
| F-01 | A0 · Thư viện Kệ | Nhớ trạng thái theo máy, Thu gọn tất cả | Một phần |
| F-02 | A0 · Trang Truyện | Đầu trang gập thành thanh tên + Viết tiếp khi cuộn | Chưa |
| F-03 | A0 · Trang Truyện | Mặc định chỉ mở Quyển đang viết | Một phần |
| F-04 | A0 · Soạn thảo | Gập cột công cụ còn ray icon | Một phần |
| F-05 | A0 · Tài liệu | Nhóm Quyển, nhóm loại Wiki gập được; khối Mở thành tab gập thành nút ⇱ | Chưa |
| F-06 | A0 · cột Wiki | Hàng thẻ ẩn được (để lại nút Thẻ · n); Gợi ý gập sẵn | Chưa |
| F-07 | A0 · Timeline | Hàng Arc, chú giải ẩn được; ghi chú gập sẵn; khung chi tiết gập thành dải | Chưa |
| F-08 | A0 · Wiki × Timeline | Thanh công cụ còn một dòng; khung Tại Ch.N gập thành dải | Một phần |
| F-09 | A0 · Chi tiết Wiki | Đầu trang gập khi cuộn; mỗi mục hồ sơ gập được | Chưa |
| F-10 | A5 | Băng thông báo một dòng; chủ thể gập được; khung Tại mốc thành dải | Một phần |
| F-11 | A7 | Mục hồ sơ gập được; bước đã xong gập còn tóm tắt | Chưa |
| F-12 | A8 | Làn gập còn mệnh đề đang chọn; Lượt tắt gom một dòng; Thêm lượt, Kiểm lỗi gập được | Một phần |
| F-13 | A10 | Nhóm gói, mô-đun gập được | Một phần |
| F-14 | A11 | Cột lọc thành dải icon; xem trước ẩn được | Chưa |
| F-15 | A6 | Mỗi Chương gập còn số gợi ý; gợi ý đã xử lý gom một dòng | Chưa |

### 2.4. Dọn bảng cũ

| Mã | Việc kiểm trên canvas | Theo tài liệu 23/11 |
|---|---|---|
| C-01 | Kiểm nhãn thay thế trên A3 F01/F02 | A0 đã dùng tạo tức thì. |
| C-02 | Kiểm lối dẫn ở A7 mục 2 | A7 giữ bản rút gọn. A9 giữ bố cục đầy đủ. |
| C-03 | Kiểm nhãn M04 Wiki | A1.2 quyết định 41 ghi M04 đã thay bằng A9. |
| C-04 | Kiểm nhãn M03/M06/M07/M08 | A1.2 quyết định 41 ghi chưa ghép A0. |
| C-05 | Kiểm đơn vị ở P10b | Đơn vị chuẩn là px (14–26, mặc định 18). A1.2 ghi cả chỗ còn cần sửa và chỗ đã đổi. |

## 3. Tài liệu hiện hành cần sửa

Những hàng đã đồng bộ ghi kết quả và phần còn mở. Các thay đổi hành vi hoặc mô hình dữ liệu cần quyết định theo mục Q và báo cáo BS/TT.

| Mã | Tài liệu · vị trí | Việc | Nguồn | Đợt |
|---|---|---|---|---|
| D-01 | 10 · DLK-01 | Tên/mô tả trống, bìa mặc định và kế thừa, trường Quyển, đánh số, Quyển đầu tạo trống và lệnh gom riêng đã đồng bộ. Còn ca xem trước và hoàn tác, Chương trống | BS-01–06 | 1 |
| D-02 | 09 · WIKI-09, 11 · dòng 04 | Đã đồng bộ: bản ghi riêng ở Wiki Nâng cao theo 02 §8 và DLK-12 | 22/11 §1 | 1 |
| D-03 | 10 · DLK-12/07 | DLK-12 đã ghi ID mệnh đề. Còn lượt, nhóm và phiên bản đáp án, mẫu mục nhỏ và ghim **02/12:** đã có bảng `prop_*` (M6) trong [DDL SQLite](sqlite/workspace/m06_prop/0001_khoi_tao.sql). | BS-22, BS-24 | 1 |
| D-04 | 10 · DLK-03, 17 · §5.1, §5.3 | Bản chính tự động; đánh số mốc; tập lý do giữ | BS-09, BS-10 | 1 |
| D-05 | 10 · DLK-18, Hồ sơ sáng tác · §3.1, CFG-21, 17 · §4.1 | Cách viết + 13 gói thay ba preset; thể loại → gói; Quyển khác Truyện | BS-07, BS-08 | 1 |
| D-06 | 16 | Đã cập nhật Thư viện Kệ, đường mở Wiki, P02/P03 và lối Cài đặt. Hợp đồng tạo tức thì theo D-01, khung tài liệu theo D-10 và V-09 | 22/11 §1–2, BS-01–03 | 2 |
| D-07 | 10 · DLK-13, thêm DLK-25 | Kiểu điểm rẽ, cách mang sang, đổi phạm vi; lựa chọn và tuyến. Đã ghi quy tắc so toàn bộ hồ sơ khi gộp Dạng 2. Còn hợp đồng chi tiết, ca thử và Q-03/Q-04 | BS-14–20 | 2 |
| D-08 | 10 · DLK-14, 09 · 07 | Thứ tự trạng thái bản dịch; hai cách cập nhật | BS-11, BS-12 | 2 |
| D-09 | 10 · DLK-15, 17 · §5.5 | Nhiều đích đăng, trạng thái theo đích, số Chương lúc đăng | BS-13 | 2 |
| D-10 | 09 · 02, 03 · ED-06 | Đã cập nhật 4 chế độ viết và thanh nổi ở ED-02/06. Còn chi tiết tab, khung và ray theo khả năng đã giao | 22/11 §2 | 2 |
| D-11 | 09 · Kiểm tra › Thành phần văn bản | Đã ghi tỷ lệ và độ phủ ở Cơ bản, gợi ý tự động ở Nâng cao. Còn bộ định dạng vai trò A14 và ghép ray | BS-21 | 2 |
| D-12 | 09, 10, 11, 16, 17 | Danh mục Ảnh, siêu dữ liệu và lối quản lý. Nền ảnh nhúng và lưu byte ảnh đã có. **Đã chốt 02/12** và ghi vào 09, 10 DLK-04 ([§8](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#anh)) | BS-23 | 3 |
| D-13 | 09 · 05 §2, 16 | Đã dẫn 6 kiểu trình bày và lý do khả dụng ở 09/P07. Ca thử và ghép Timeline cột theo V-09 | 22/11 §2 | 3 |
| D-14 | 09 · 04, 05, 16 | Icon gắn mục (106 icon, 9 nhóm, bảng chọn F24) | 22/11 §2 | 3 |
| D-15 | 09 · 04 | Duyệt Wiki sau Chương, lượt, R01–R25 gồm điểm kết thúc và 8 mục lớn của hồ sơ | 22/11 §2 | 3 |
| D-16 | 11 · §4–5 | Bên ghi/đọc của bộ công cụ, bộ định dạng vai trò, gộp tuyến; trạng thái cục bộ mới. DLK-17 đã ghi bố cục theo Doc chính và lần mở khung chính. Còn xác nhận cách xếp Mở gần nhất ở danh sách Chương | BS-25 | 2 |
| D-17 | 19 · Tổng hợp quyết định | Đã bổ sung quyết định 24/11 ở 19 mục X và A1.2 #61–64 | 22/11 §1 | 2 |
| D-18 | Tài liệu mới | Đã ghi hai dạng ở đặc tả màn A13 và nguyên tắc gộp Dạng 2. Còn đặc tả chi tiết đường đọc, quy tắc tuyến và ca kiểm theo BS-15–20 | Trao đổi 23/11 | 2 |
| D-19 | 10 · DLK-10 | Đã ghi tóm tắt lịch, mốc và sự kiện lặp. Còn hợp đồng lưu trữ chi tiết và ca nâng cấp khi đổi lịch **02/12:** đã có bảng `cal_*` (M5) trong [DDL SQLite](sqlite/workspace/m05_cal/0001_khoi_tao.sql) và hợp đồng JSON lịch `sqlite/json/lich.schema.json`. | [Đặc tả 30/11 §2.6](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a16) | 3 |
| D-20 | 10 · DLK-08, DLK-11 | Đã ghi tóm tắt loại quan hệ, hệ cấp bậc, luật nối hệ. Còn hợp đồng lưu trữ và quy tắc nhập từ dữ liệu cũ (tập quan hệ ngắn) **02/12:** đã có bảng `rel_*` (M3) trong [DDL SQLite](sqlite/workspace/m03_rel/0001_khoi_tao.sql). | [Đặc tả 30/11 §4.8](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a18) | 2 |
| D-21 | Hồ sơ sáng tác · §3, 10 · DLK-18 | Đã ghi danh mục 29 tính năng và thay đổi gói. Gộp vào D-05 khi thay ba preset | [Đặc tả 30/11 §5](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a10) | 1 |

## 4. Repo

| Mã | Việc | Trạng thái |
|---|---|---|
| R-01 | [Báo cáo 22/11](Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) có trong mục phát triển cùng kết quả đối chiếu 23/11. Nhánh gốc giữ commit `ebb8346`. | Đã đưa báo cáo vào bộ tài liệu |
| R-02 | Đặc tả A1 và danh sách này đã vào `docs/phat-trien`. README đã có mục lục. Đặc tả dữ liệu nguồn xem ở liên kết đầu tài liệu | Hoàn tất đưa hai file lên repo |
| R-03 | Đặc tả 30/11 và các sửa đổi bộ hiện hành từ nhánh `docs/dac-ta-2026-11-30` hợp nhất với [tài liệu hợp nhất 30/11](Lilikan-Tai-lieu-phat-trien-hop-nhat-2026-11-30.md) ở nhánh `docs/hop-nhat-2026-11-30`. Bản nháp cục bộ 24/11 (phần lớn đã có trong `main`) giữ ở nhánh `docs/ban-nhap-2026-11-24` để đối chiếu | Đã hợp nhất vào `main` ngày 30/11/2026 |

## Cách đối chiếu

Gom từ:

- Lộ trình ghép (cột “còn:”) và bảng thu gọn khối ở A1.2.
- Rà soát 22/11 §1–4.
- Đặc tả dữ liệu 23/11 §8, §10.
- Các đề xuất đã nêu trong trao đổi 22–23/11 mà chưa được trả lời.
- `git status` và `git branch` của repo lúc 21:05.

Việc đã xong trong A0 (tạo tức thì Truyện, Quyển, Chương, bản thảo; thể loại Quyển; chip bộ công cụ) không ghi lại.
