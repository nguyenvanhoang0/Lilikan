# Lilikan · Rà soát thiết kế theo mô-đun 02/12

- **Tạo lúc** 2026-12-02 20:58 (UTC+07:00)
- **Ảnh hưởng đến** Canvas thiết kế (artifact `8564df09…`, bản 1796219894-4535): A0, A1.2, A7, A8, A9, A12, A15, A16, A17, A18, F9.
- **Bản sửa của** Không có. Rà tiếp sau [Rà soát thiết kế lệch và lỗi thời 02/12](Lilikan-Ra-soat-thiet-ke-lech-va-loi-thoi-2026-12-02.md), đối chiếu với [danh mục mô-đun 02/12](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun).

Lần rà trước đã đổi bộ công cụ sang 10 mô-đun và bỏ nhãn mốc phát hành. Lần này rà phần nội dung: mỗi bảng có ghi đúng chức năng thuộc mô-đun nào, cần mô-đun nào, lối vào ở đâu, và hiện gì khi mô-đun đó tắt hay không. Trọng tâm là Mệnh đề (M6), Lịch và thời gian thế giới (M5), Dữ kiện theo mốc (M7) và Quan hệ và thế giới (M3), bốn phần trước đây nằm trong mức Nâng cao của Wiki hoặc Timeline.

## 1. Lệch chính

Trước 02/12, nhiều bảng coi trạng thái theo mốc, mệnh đề và quan hệ là **Wiki Nâng cao**, còn trục thời gian thế giới là **Timeline Nâng cao**. Sau khi chia lại:

| Phần | Trước | Nay (09) |
|---|---|---|
| Mệnh đề, lượt, đáp án | Wiki Nâng cao | M6 Mệnh đề, cần Wiki; lượt theo cảnh khi Timeline bật, theo Chương khi tắt |
| Trạng thái theo mốc, hồ sơ tại Chương N, Wiki × Timeline | Wiki Nâng cao + Timeline | M7 Dữ kiện theo mốc, cần Wiki và Timeline |
| Ai biết, ai tin sai, mức tiết lộ, góc nhìn nhân vật | Wiki Nâng cao | M7 ở mức Nâng cao |
| Trục thời gian thế giới, lịch hư cấu | Timeline Nâng cao | M5 Lịch và thời gian thế giới, cần Timeline |
| Quan hệ, cấp bậc, nơi chốn | Wiki (Cơ bản và Nâng cao) | M3 Quan hệ và thế giới, cần Wiki; trục năm cần M5 |
| Danh sách mệnh đề | Mục Mệnh đề của trang Wiki | Trang Mệnh đề, ＋ tab › Mệnh đề, ô Mệnh đề ở cột công cụ |

## 2. Đã sửa

| Bảng | Sửa |
|---|---|
| **A8 · Mệnh đề** | Đoạn mở đầu ghi mô-đun M6, cần Wiki. Danh sách mệnh đề là trang Mệnh đề và ô ở cột công cụ, không còn là mục của trang Wiki. Mốc ■ ở lớp Người biết chỉ hiện khi bật M7 Nâng cao. Thêm khung mô-đun. Áp quy tắc #71 (việc còn mở của lần rà trước): bảng mệnh đề, bảng người × cảnh ở chế độ chi tiết và cột lượt cuộn và kéo được; kéo xong không mở nhầm hàng. |
| **A16 · Lịch hư cấu** | Thêm khung mô-đun M5: cần Timeline; sự kiện lặp cần Wiki; khu vực là nơi chốn khi M3 bật, không thì là nhãn của Truyện; lối vào Timeline › Lịch. Mục 5 ghi “khi Wiki bật”. |
| **A17 · Thời gian đặc biệt** | Thêm khung mô-đun: M5 mức Nâng cao (TL-12); tốc độ ×100 đặt ở nơi chốn khi M3 bật. |
| **A18 · Quan hệ Wiki** | Thêm khung mô-đun M3. Hàng “Trục năm” ghi cần M5, không có thì khoảng hiệu lực theo Chương, cảnh. “Góc nhìn nhân vật” và lớp ai biết ghi thuộc M7; quan hệ là mệnh đề khi bật M6. |
| **A9 · Hồ sơ Wiki** | Cột mức của bảng 8 mục lớn: Tình trạng tại mốc thuộc M7 (tắt thì một giá trị), Quan hệ thuộc M3, Ai biết gì thuộc M7 Nâng cao và M6. Thay câu “Không có Timeline thì mốc là thứ tự Chương” bằng quy tắc theo M7 và M5. Thêm khung mô-đun M2. |
| **A15 · Soạn Wiki** | Hàng Mức đổi thành Mức và mô-đun: Wiki giữ giá trị Nền; Từ Chương, theo mốc, Tại mốc, Wiki × Timeline thuộc M7; Ai biết gì ở M7 Nâng cao; mệnh đề thuộc M6. |
| **A7 · Duyệt Wiki sau Chương** | Thêm khung mô-đun: luồng duyệt thuộc M2; mục 2 Hồ sơ tại Chương N thuộc M7; khi Timeline tắt thì duyệt theo Chương. |
| **A0 · Wiki × Timeline** (trong Thư viện) | Cấu hình trang đọc M7 và M5 thay cho mức Wiki, Timeline: M7 + M5 đủ hai trục; M7 bật, M5 tắt thì chỉ trục Được kể, mốc là vị trí kể; M7 tắt thì chỉ Có mặt / Được nhắc của Timeline. Lớp Quan hệ mờ khi M3 tắt; lớp Người biết, góc nhìn Độc giả, POV và nhân vật mờ khi M7 chưa ở Nâng cao; phần mệnh đề trong lớp Người biết ẩn khi M6 tắt. Băng thông báo, thanh trạng thái, chú thích đầu trang và nút bật đổi tên mô-đun theo. |
| **A0 · Timeline** | Trục Thời gian thế giới ghi “cần Lịch” khi M5 tắt, trỏ A16 khi bật, thay cho “Timeline Nâng cao, sau TL-06”. |
| **A12 · Mẫu bộ chọn** | Ví dụ ma trận P8 đổi trục sang Dữ kiện theo mốc × Lịch. Ví dụ thanh nấc P7: Wiki Nâng cao nay thêm nguồn tư liệu và canon nguồn, không còn trạng thái theo mốc, quan hệ, mệnh đề. |
| **A1.2 · Quyết định và lộ trình** | Bốn dòng quyết định cũ về mệnh đề và cấu hình Wiki × Timeline ghi thêm “Thay bởi 02/12” cùng cách làm mới; nội dung cũ giữ nguyên. |
| **F9 · Thư viện chức năng** | “Đang tắt” gồm cả chức năng của mô-đun đang tắt, không chỉ mức Nâng cao chưa bật. |

**Khung mô-đun** là một dải năm ô ở đầu bảng: Mô-đun, Cần, Dùng thêm khi có, Lối vào, Khi tắt. Nội dung lấy từ bảng mô-đun, mục Tính năng kết hợp và phần Chạy độc lập của từng mô-đun trong 09.

## 3. Đã đúng, không sửa

| Bảng | Ghi chú |
|---|---|
| A10 · Bộ công cụ | 10 mô-đun, mức riêng; Mệnh đề chỉ một mức; Dữ kiện theo mốc Cơ bản là hồ sơ tại Chương N, Nâng cao là ai biết, ai tin sai. Khớp 09. |
| A0 · Cài đặt › Dữ liệu | 10 hàng mô-đun, ba bộ khởi đầu đặt đủ 10 mô-đun. |
| A3 · Form | Trục Thời gian trong truyện đã ghi “cần Lịch”; Góc nhìn của cảnh cần Timeline Nâng cao (làn góc nhìn) đúng với A10. |
| He-thiet-ke | Quy tắc “mô-đun tắt thì ẩn lối vào; mục cần mô-đun đang tắt ghi Cần …”. |
| F2, F6, F8 | Đã theo M1–M10 và quyết định xóa 02/12. Các mã M01–M08 còn trong A0, A1.2, F1 là tên bảng cũ trên canvas, không phải mã mô-đun. |

## 4. Cố ý giữ nguyên

| Phần | Lý do |
|---|---|
| Bảng ở trang “Đã ghép vào A0” (A5, Main, L1–L3, P10, P10b, T1–T4) | Bản lưu. A5 còn cấu hình theo mức Wiki, Timeline; bản dùng là A0. |
| R1, A1.2 bản sao | Nhật ký và bản chụp tại thời điểm ghi. |
| F4 · Mật độ màn hình | Số đo trước 02/12 (“6 mô-đun × 3 mức”, 43 điều khiển). Cần đo lại cả bảng, không sửa riêng một dòng. |
| F1 · Sơ đồ điều hướng | Lối bật Timeline Nâng cao 5 thao tác qua Cài đặt vẫn đúng với A0 hiện tại; A10 chưa ghép vào A0 (F5 nhóm N3). |
| F9 · gói thống kê | Trường “mức bộ công cụ” (Cơ bản, Nâng cao) trong đầu lô chưa hợp với 10 mô-đun mỗi mô-đun một mức; cần quyết định gửi gì trước khi sửa. |

## 5. Còn mở

| Việc | Ghi chú |
|---|---|
| A0 đọc bộ công cụ của Truyện | A0 lấy mức từ Cài đặt › Dữ liệu (mặc định cho Truyện mới) để dựng trang Wiki × Timeline. Bản thật đọc bộ công cụ của Truyện đang mở. Khi ghép A10 vào A0, các lối vào (＋ tab Timeline, Wiki × Timeline, Mệnh đề; mục Thư viện; ô cột công cụ) ẩn theo mô-đun của Truyện. Hiện các lối này luôn hiện. |
| Tab Wiki × Timeline, tab Mệnh đề trong Soạn thảo (A0) | Dựng sẵn ở cấu hình đầy đủ, chưa đổi theo M3, M5, M6, M7. |
| F5 · Nhóm việc | Lô 4 “cần bộ công cụ đã ghép để bật Nâng cao” và nhóm N5, N6 nên chia lại theo M5, M6, M7 khi đăng bản sinh mới. |
| A3 · Chi tiết Cảnh | “+ Mốc trong truyện” chưa ghi “cần Lịch” như trường thời gian ở form khác. |
| Bản HTML ở repo Lilikan-shell | `thiet-ke/` xuất từ bản 1796199840-a8b3; 11 bảng ở mục 2 đã đổi, cần xuất lại. |
