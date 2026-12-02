# Lilikan · Rà soát thiết kế lệch và lỗi thời 02/12

- **Tạo lúc** 2026-12-02 15:24 (UTC+07:00)
- **Ảnh hưởng đến** Canvas thiết kế (artifact `8564df09…`, bản 1796199840-a8b3): A0, A1.1, A1.2, A3, A4, A6, A10, A11, A13, A15, A16, A17, A18, F1–F4, F6, F8, F9, He-thiet-ke, Ke-thua-Altair, Trang-thai. [09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) phần mở đầu (ghi chú tên tệp lỗi thời); [README hiện hành](../hien-hanh/README.md) dòng 09.
- **Bản sửa của** Không có. Đối chiếu canvas với [danh mục mô-đun 02/12](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#danh-muc-mo-dun) và [đặc tả 01–02/12](Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md).

Rà các bảng trên canvas sau hai thay đổi ngày 02/12: chia lại mô-đun thành 6 phần nền và 10 mô-đun, và gỡ phạm vi V1. Mục tiêu là tìm chỗ các bảng lệch nhau hoặc còn theo quyết định cũ, rồi sửa trước khi chia việc V1.

## 1. Cách rà

| Bước | Cách làm |
|---|---|
| Lấy bản thật | Tải mọi bảng từ canvas, so với bản sinh trên máy. Bảng nào bản sinh khác bản trên canvas thì sửa thẳng trên bản canvas, không sinh lại, để không đè thay đổi của phiên khác. |
| Tìm chữ | Tìm các dấu hiệu lỗi thời: “V1”, “Sau V1”, “đợt sau”, “Bước 8–10”, “8 mô-đun”, “Ngôn ngữ và đối chiếu”, “Thùng rác”, “cột Wiki”, Ctrl+K, Ctrl+P, Ctrl+Shift+P, “Công cụ nâng cao”, “mới nhất”, “Gộp nhánh”. Đọc từng chỗ trong ngữ cảnh. |
| Kiểm quy tắc | #70 nhóm chọn một từ 4 lựa chọn dùng dropdown; #71 vùng dạng canvas cuộn và kéo được hai chiều. |
| Kiểm sau sửa | Mỗi bảng chạy bộ kiểm khuôn mẫu (không thiếu biến), chụp màn hình bảng đổi bố cục, đăng dạng vá lên bản mới nhất của canvas. |

## 2. Lệch và lỗi thời đã sửa

| Nhóm | Lệch với | Đã sửa ở | Cách sửa |
|---|---|---|---|
| Bộ công cụ còn 8 mô-đun | 09 · danh mục mô-đun 02/12 | A10 | 4 phần nền luôn bật (Thư viện và cấu trúc, Soạn thảo, Phiên bản và nhánh, Tìm kiếm) và 10 mô-đun. Tính năng kết hợp xếp về mô-đun sở hữu: Tìm cảnh thuộc Timeline, Tìm trạng thái thuộc Dữ kiện theo mốc, Lịch đăng thuộc Tiến độ và đăng kỳ. Quan hệ, Mệnh đề cần Wiki; Lịch cần Timeline; Dữ kiện theo mốc cần cả hai. Bật mô-đun cần thì bật kèm mô-đun gốc ở Cơ bản; tắt mô-đun gốc thì mô-đun cần nó tắt theo. |
| Mức công cụ cho Truyện mới còn 6 mô-đun cũ | 09 · danh mục mô-đun 02/12 | A0 › Cài đặt › Dữ liệu | 10 hàng mô-đun; bỏ hàng Tìm toàn kho vì Tìm kiếm là phần nền. Mô-đun cần mô-đun đang tắt có nhãn “Cần …”. Ba bộ khởi đầu đặt giá trị cho đủ 10 mô-đun. |
| Nhãn mốc phát hành | Gỡ phạm vi V1 (02/12); 09 nguyên tắc 4 “tắt là ẩn” | A0, A1.1, A1.2, A3, A4, F2, F4, F6, F9, He-thiet-ke, Ke-thua-Altair, Trang-thai | Bỏ chế độ “Nền Windows V1” ở A0 cùng các nhãn “Sau nền V1”, “Có từ Bước …”, “đợt sau”. Mục cần một mô-đun đang tắt ghi “Cần …”. Mục chưa có thiết kế ghi “Chưa thiết kế”. Khung phụ ghi là mức Nâng cao của Soạn thảo. |
| Tên mô-đun cũ | 09 · M10 | A0, A10, A13, F2 | “Ngôn ngữ và đối chiếu” đổi thành “Đối chiếu bản dịch”. |
| Thùng rác | 17 §3, KHO-06: xóa là xóa mềm vào Lưu trữ | A3, F1, F2, F3 | Đổi thành Lưu trữ. Bỏ câu “giữ 30 ngày” ở A3 vì tài liệu không có thời hạn tự xóa; xóa vĩnh viễn chỉ từ trang Lưu trữ. |
| Mục Wiki ở cột công cụ | Quyết định 26/11: Mệnh đề thay mục Wiki | A0, A1.1, A1.2, A6, A10, A11, A15, F2, F3, F4, F8, F9 | Lối “Cột Wiki” đổi thành Tài liệu › Wiki hoặc Thư viện › Wiki. Xem trước cột công cụ ở A10 hiện Mệnh đề. |
| Phím Bảng lệnh | A1.2 #83: Ctrl+K là Liên kết, Ctrl+P là Mở nhanh, Ctrl+Shift+P là Bảng lệnh có “Công cụ nâng cao…” | A0, A10, A11, A1.2, F1, F2 | A11 đổi Bảng lệnh sang Ctrl+Shift+P, thêm lệnh Công cụ nâng cao. A0 bỏ phím riêng của Công cụ nâng cao, ghi lối qua Bảng lệnh. F1, F2 bỏ cảnh báo xung đột Ctrl+K. |
| Bản chính tự động, gộp nhánh | Q-06, Q-04 (02/12) | A13 | Bản chính tự động là bản có lần ghi nội dung gần nhất trong nhánh, bỏ qua bản trắng mới tạo. Nhánh giả định không gộp; đưa kết quả về bằng đặt làm nhánh chính hoặc dời, sao chép từng mục có xem trước. |
| Cuộn và kéo vùng dạng canvas | A1.2 #71 | A0 (bản đồ Chương, lưới Chương × đối tượng, Wiki × Timeline), A13, A16, A17, A18 | Giữ chuột trên nền trống rồi kéo để di chuyển; con lăn và bàn di chuột vẫn cuộn. Kéo trên nút, ô nhập vẫn là thao tác của mục đó. Khung sơ đồ quan hệ A18 đổi từ cắt sang cuộn. |

Quy tắc #70 (dropdown cho nhóm từ 4 lựa chọn) đã đạt ở mọi bảng, không cần sửa.

## 3. Cố ý giữ nguyên

| Phần | Lý do |
|---|---|
| Bảng ở trang “Đã ghép vào A0” (Main, L1–L3, P10, P10b, T1–T4, A5) | Bản lưu; quy tắc #70 cũng giữ nguyên các bảng này. |
| R1 · Đối chiếu lưu ý, A1.2 bản sao | Nhật ký rà soát và bản chụp; nội dung mô tả tình trạng tại thời điểm ghi. |
| Dòng quyết định cũ trong A1.2 | Không viết lại; dòng bị thay chỉ ghi thêm “Thay bởi 02/12” hoặc trỏ tới #83. |
| F5 · Nhóm việc | Bản sinh trên máy đã theo dữ liệu mới nhưng chưa đăng, như lần trước. |
| Tên tệp 09 | Theo yêu cầu giữ tên để liên kết không gãy; đầu tệp ghi rõ tên đã lỗi thời. |

## 4. Còn mở

| Việc | Ghi chú |
|---|---|
| A8 · Mệnh đề | Bảng mệnh đề chưa áp quy tắc #71. |
| A0 · mã cũ | Biến chế độ nền V1 giữ ở dạng hằng tắt cùng phần mã bảng Wiki theo thẻ không còn lối mở; không hiện trên giao diện. Gỡ hẳn khi ghép lại A0. |
| A0 · bộ sinh | Bộ sinh A0 trên máy cũ hơn bản trên canvas, nên A0 được sửa thẳng trên canvas. Phiên khác sinh lại A0 từ bộ sinh cũ cần mang các sửa ở mục 2 theo. |
| A0 · Bảng lệnh | A11 chưa ghép vào A0; Ctrl+Shift+P trong A0 mới là mô tả phím. |
