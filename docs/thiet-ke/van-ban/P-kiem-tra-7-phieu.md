<!-- Sinh từ bang/P-kiem-tra-7-phieu.dc.html bằng tools/design_to_text.py; không sửa tay -->

Lilikan · Đối chiếu 7 phiếu T
## Đối chiếu 7 phiếu T với trang Luồng điều hướng
Ngày 17/12/2026. Kết quả: 6 phiếu có đủ dòng việc của F5, riêng T20 thiếu một phần.
### Độ phủ theo phiếu

| Phiếu | Nhóm F5 | Dòng việc | Còn lại |
|---|---|---|---|
| T09 · Xóa, lưu trữ, khôi phục | N1 | Đủ 8/8 | Bảng nơi khôi phục còn ô “Cần chốt”. Lệnh và quyền xóa vĩnh viễn chưa chốt. |
| T10 · Hộp chọn đích | N2 | Đủ 19/19 | Xuất Word, EPUB, PDF mới có đặc tả vị trí, chờ đợt phát hành. |
| T11 · Bộ công cụ | N3 | Đủ 16/16 | Chưa chốt khóa điều khiển “Gắn cảnh” và hợp đồng cho “Bộ của tôi”. |
| T12 · Cài đặt | N9 | Đủ 11/11 | Khối Thống kê sử dụng (F9 §2) chỉ ghi chỗ lắp, chưa vẽ. |
| T15 · Mệnh đề | N5 | Đủ 6/6 | Hợp đồng ghi và xóa chưa chốt. Mức ≤ 2.000 ký tự của bảng đầy đủ chờ đo sau khi ghép. |
| T16 · Bảng lệnh và cửa sổ | N8 | Đủ 7/7 | Mức ≤ 70 điều khiển của menu Thêm và ⋯ tài liệu là số dự kiến. |
| T20 · Phiên bản và nhánh | N11 | Thiếu | Đổi tên và Lưu trữ phiên bản chưa có lối mở vì chưa có lệnh nền. |

### Điểm cần xử lý
F5 trên canvas đã cũ về trạng thái. T09, T10 còn ghi “chưa có mẫu”; T11, T12, T15, T16, T20 còn nhắc mẫu cũ. Bản F5 trong repo dùng neo theo số mục của mẫu cũ (ví dụ “P-T11 §8”), lệch với mẫu mới.
Tiền tố # chưa thống nhất. T16 ghi quyết định 17/12: # là tìm thẻ. A11 và A3 F19 còn dùng # cho Chương, cần sửa khi ghép.
Phím mới chưa gom về một danh mục. T09 thêm Delete, T20 thêm ← → cho dải so sánh. Chưa thấy hai phím này trong danh mục phím của T12.
F1, F2, F4, F5 chưa cập nhật. Mỗi mẫu đã ghi sẵn các hàng cần sửa, chờ P-T21 ghép.
Điều khiển mặc định của trình duyệt. Mã cả 7 mẫu có thẻ select; T10, T12, T16 có thêm checkbox hoặc radio. Chưa xem hình nên chưa biết đã tạo kiểu theo bộ thiết kế chưa.
### Đã kiểm gì, chưa kiểm gì
Đã kiểm: đối chiếu phần chữ đặc tả của từng mẫu với các dòng việc trong F5. “Đủ” nghĩa là có luồng, lát cắt hoặc đặc tả cho dòng đó, chưa xác nhận giao diện đúng.
Chưa kiểm: từng ô của F3; từng bước của F6, F7, F8; số đo của F4; chưa bấm thử và chưa xem hình các mẫu.
