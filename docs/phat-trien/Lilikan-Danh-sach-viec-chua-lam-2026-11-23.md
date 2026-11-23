# Lilikan · Danh sách việc chưa làm

- **Tạo lúc** 2026-11-23 21:05 (UTC+07:00)
- **Ảnh hưởng đến** Không có thay đổi trực tiếp. Đây là danh sách gom việc, dẫn tới:
  - [Rà soát 22/11](https://github.com/nguyenvanhoang0/Lilikan/blob/ebb8346ea405d99d3ba797c8e0195e5e474bb2a6/docs/phat-trien/Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) §1–4
  - [Đặc tả dữ liệu và trạng thái còn thiếu](https://chatgpt.com/library?file_id=libfile_f6013979735c8191b3751669fbd469a1&account_id=personal) BS-01–25 và §10
  - [Đặc tả thành phần chung A1](Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md)
  - Lộ trình ghép và bảng thu gọn khối ở A1.2 trên canvas *Lilikan · Thiết kế UI/UX*
- **Bản sửa của** Không có.

Gom mọi việc còn mở tính đến 23/11, gồm thiết kế trên canvas, tài liệu hiện hành, quyết định của tác giả và việc trên repo.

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
| Q-01 | Đánh số Chương mặc định: liên tục cả Truyện (như A0) hay mỗi Quyển bắt đầu từ 1? Cả hai vẫn là tùy chọn | V-04, D-01 | Đặc tả dữ liệu §10.1 |
| Q-02 | Chương trống để lâu: giữ mãi hay gợi ý dọn khi đóng Truyện? | D-01 | §10.2 |
| Q-03 | “Tuyến” có là phạm vi riêng bên cạnh Chính thống / Giả định không? | V-08, D-07 | §10.3 |
| Q-04 | Gộp chỉ cho tuyến Dạng 2, hay cả nhánh giả định khi hồ sơ khớp? | V-08, D-07 | §10.4 |
| Q-05 | Duyệt và hợp nhất nhánh `docs/ra-soat-tai-lieu-2026-11-22` (mở PR hay hợp nhất thẳng)? | R-01 | Repo |

## 2. Thiết kế trên canvas

### 2.1. Ghép vào A0

| Mã | Việc | Còn thiếu | Bảng nguồn | Trạng thái | Đợt |
|---|---|---|---|---|---|
| V-01 | Phiên bản và luồng mở | Cột công cụ Phiên bản dạng bản đồ, nhãn đầu trang ghi bản chính (có “chính · tự động”), khung phụ mở mốc ghim chỉ đọc, Viết tiếp theo điểm cục bộ | A13 | Chưa | 1 |
| V-02 | Trang Truyện, trang Quyển | Tạo Chương từ bản thảo, chuyển Chương giữa Quyển, chọn ảnh bìa | A0 | Một phần | 1 |
| V-03 | Tạo tức thì cho mục khác | Wiki, Ý tưởng, Timeline (cảnh, sự kiện), Ảnh: tạo mục trống rồi mở ngay, giống Truyện và Chương | A0 | Chưa | 1 |
| V-04 | Đánh số Chương | Tùy chọn liên tục / theo Quyển, mục ngoài dãy (Mở đầu, Ngoại truyện), hậu tố nhánh | A0 · BS-04 | Chờ quyết Q-01 | 2 |
| V-05 | Bộ công cụ | Trang tinh chỉnh từng công cụ, hộp Công cụ và kiểm tra của Quyển, thay ba bộ khởi đầu ở Cài đặt bằng Cách viết + gói, ẩn/hiện mục ray theo bộ | A10 | Một phần | 2 |
| V-06 | Bộ định dạng vai trò | Cài đặt › Soạn thảo › Bộ định dạng vai trò; Kiểm tra › Thành phần văn bản; gói LitRPG bật sẵn bộ Web novel | A14 | Chưa | 2 |
| V-07 | Dời, Sao chép, Trích dẫn | Hộp xem trước cho dời một hoặc nhóm mục; sao chép giữ dấu nguồn; trích dẫn ghim revision giữa nhánh | A13 · 17 §5.5 | Chưa | 2 |
| V-08 | Truyện có lựa chọn | Đưa phần lựa chọn của A13 vào A0: Dạng 1/Dạng 2 ở Timeline cột, bảng gộp, Kiểm tra cấu trúc | A13 | Chờ quyết Q-03, Q-04 | 3 |
| V-09 | Soạn thảo | Bản thảo phụ, Timeline, Wiki trong cột công cụ đủ chức năng; Công cụ nâng cao (Ctrl+Shift+P) | M02, T3 | Một phần | 2 |
| V-10 | Wiki × Timeline | Lọc cột theo Quyển cho tab “Quyển 2”; nối mức Wiki, Timeline trong Cài đặt | A5 | Một phần | 3 |
| V-11 | Gợi ý Wiki tự động | Lớp Phiên bản và khung Gợi ý trong A5; ứng viên trong cột Wiki A0 | A6 | Chưa | 3 |
| V-12 | Duyệt Wiki sau Chương | Nút Duyệt Wiki ở cột công cụ; hồ sơ Wiki A0 dùng bố cục theo mốc | A7 | Chưa | 3 |
| V-13 | Mệnh đề | Danh sách ở trang Wiki (mục Mệnh đề) và thẻ Tài liệu; nút “+ Cách hiểu” trong hồ sơ; mốc ■ ở lớp Người biết | A8 | Chưa | 2 |
| V-14 | Hồ sơ Wiki chi tiết | Sửa tại chỗ, sắp xếp thẻ | A9 | Một phần | 2 |
| V-15 | Cửa sổ và bộ duyệt hồ sơ | Thay cửa sổ chọn chủ thể A0/A5 và “Gắn với” A8 bằng cửa sổ lớn; “Xem tất cả” ở cột Wiki mở cửa sổ lớn; Bảng lệnh | A11 | Chưa | 3 |
| V-16 | Mẫu bộ chọn, bộ lọc | Thay hàng nút Cấu hình, Chủ đề ở A5 bằng ma trận, ô màu; lớp xem dùng nút đoạn có icon; câu lọc cho danh sách mệnh đề; lớp có mắt cho Timeline | A12 | Chưa | 3 |
| V-17 | Icon gắn mục | Chữ T, Lưới, bảng chọn F24 ở trang Wiki | A4 | Một phần | 3 |

### 2.2. Trang và mô-đun chưa ghép

| Mã | Việc | Bảng nguồn | Trạng thái | Đợt |
|---|---|---|---|---|
| V-18 | Trang Wiki, trang Ý tưởng riêng; Cần xử lý | M03, M04 | Chưa (bước kế tiếp) | 2 |
| V-19 | Tìm kiếm (P08) | M06 | Chưa | 2 |
| V-20 | Ý tưởng, Wiki, Timeline dạng mô-đun đầy đủ | M03–M05c | Chưa | 3 |
| V-21 | Ngôn ngữ & đối chiếu, Hành trình viết | M07, M08 | Sau V1 | 4 |
| V-22 | Trạng thái khó: lỗi lưu, chỉ đọc, kho trống | Trạng thái | Ghép theo từng mục | theo mục |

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

| Mã | Việc | Nguồn |
|---|---|---|
| C-01 | Đánh dấu A3 F01/F02 (biểu mẫu tạo Truyện, Quyển) là đã thay bằng tạo tức thì | Đề xuất 23/11 |
| C-02 | A7 mục 2 “Hồ sơ tại Chương N” thay bằng bố cục A9 | Rà soát 22/11 §3 |
| C-03 | M04 Wiki: ghi tiêu đề “đã thay bằng A9” | §3 |
| C-04 | M03, M06, M07, M08: tiêu đề ghi trạng thái “chưa ghép A0” | §3 |
| C-05 | P10b: đổi cỡ chữ từ pt sang px (14–26, mặc định 18) | §3 |

## 3. Tài liệu hiện hành cần sửa

Chỉ sửa sau khi phương án được duyệt. Thứ tự theo rà soát 22/11 §4, rồi đến đặc tả dữ liệu 23/11.

| Mã | Tài liệu · vị trí | Việc | Nguồn | Đợt |
|---|---|---|---|---|
| D-01 | 10 · DLK-01 | Tên/mô tả trống, bìa mặc định và kế thừa, trường Quyển, đánh số, Quyển đầu gom Chương, Chương trống | BS-01–06 | 1 |
| D-02 | 09 · WIKI-09, 11 · dòng 04 | Gỡ mâu thuẫn mệnh đề: bản ghi riêng thuộc Wiki Nâng cao, theo 02 §8 | 22/11 §1 | 1 |
| D-03 | 10 · DLK-07 | Mệnh đề, lượt, nhóm, phiên bản, mục nhỏ tự tạo, ghim | BS-22, BS-24 | 1 |
| D-04 | 10 · DLK-03, 17 · §5.1, §5.3 | Bản chính tự động; đánh số mốc; tập lý do giữ | BS-09, BS-10 | 1 |
| D-05 | 10 · DLK-18, Hồ sơ sáng tác · §3.1, CFG-21, 17 · §4.1 | Cách viết + 13 gói thay ba preset; thể loại → gói; Quyển khác Truyện | BS-07, BS-08 | 1 |
| D-06 | 16 | Thư viện Kệ, Chi tiết Truyện, P03 cùng bố cục P02, luồng tạo tức thì, khung tài liệu, danh mục phím | 22/11 §1–2, BS-01–03 | 2 |
| D-07 | 10 · DLK-13, thêm DLK-25 | Kiểu điểm rẽ, cách mang sang, đổi phạm vi; lựa chọn, tuyến và gộp | BS-14–20 | 2 |
| D-08 | 10 · DLK-14, 09 · 07 | Thứ tự trạng thái bản dịch; hai cách cập nhật | BS-11, BS-12 | 2 |
| D-09 | 10 · DLK-15, 17 · §5.5 | Nhiều đích đăng, trạng thái theo đích, số Chương lúc đăng | BS-13 | 2 |
| D-10 | 09 · 02, 03 · ED-06 | Tab và khung, cột công cụ, 4 chế độ viết, thanh nổi | 22/11 §2 | 2 |
| D-11 | 09 · Kiểm tra › Thành phần văn bản | Bộ định dạng vai trò | BS-21 | 2 |
| D-12 | 09, 10, 11 | Ảnh | BS-23 | 3 |
| D-13 | 09 · 05 §2, 16 | Ánh xạ 4 cách xem nghiệp vụ sang 6 kiểu trình bày Timeline; kiểu chưa khả dụng hiện tắt kèm lý do | 22/11 §2 | 3 |
| D-14 | 09 · 04, 05, 16 | Icon gắn mục (106 icon, 9 nhóm, bảng chọn F24) | 22/11 §2 | 3 |
| D-15 | 09 · 04 | Duyệt Wiki sau Chương, lượt và 20 luật suy câu trả lời; 8 mục lớn của hồ sơ | 22/11 §2 | 3 |
| D-16 | 11 · §4–5 | Bên ghi/đọc của bộ công cụ, bộ định dạng vai trò, gộp tuyến; trạng thái cục bộ mới | BS-25 | 2 |
| D-17 | 19 · Tổng hợp quyết định | Ghi các quyết định thiết kế 21–23/11 (khoảng 45 từ A1, cùng các quyết định 23/11) | 22/11 §1 | 2 |
| D-18 | Tài liệu mới | Hai dạng lựa chọn cho truyện kiểu game: Dạng 1 đổi cách kể và được nhắc lại; Dạng 2 đổi cốt truyện vĩnh viễn, gộp khi hồ sơ khớp, mệnh đề do tác giả quyết | Trao đổi 23/11 | 2 |

## 4. Repo

| Mã | Việc | Trạng thái |
|---|---|---|
| R-01 | Nhánh `docs/ra-soat-tai-lieu-2026-11-22` (commit `ebb8346`) chưa vào `main`: mở PR hoặc hợp nhất | Chờ quyết Q-05 |
| R-02 | Đặc tả A1 và danh sách này đã vào `docs/phat-trien`. README đã có mục lục. Đặc tả dữ liệu nguồn xem ở liên kết đầu tài liệu | Hoàn tất đưa hai file lên repo |

## Cách đối chiếu

Gom từ:

- Lộ trình ghép (cột “còn:”) và bảng thu gọn khối ở A1.2.
- Rà soát 22/11 §1–4.
- Đặc tả dữ liệu 23/11 §8, §10.
- Các đề xuất đã nêu trong trao đổi 22–23/11 mà chưa được trả lời.
- `git status` và `git branch` của repo lúc 21:05.

Việc đã xong trong A0 (tạo tức thì Truyện, Quyển, Chương, bản thảo; thể loại Quyển; chip bộ công cụ) không ghi lại.
