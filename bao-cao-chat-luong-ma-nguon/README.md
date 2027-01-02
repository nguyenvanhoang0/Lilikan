# Báo cáo kiểm định chất lượng mã nguồn định kỳ

Nhánh `bao-cao-chat-luong-ma-nguon` chỉ lưu kết quả các lượt kiểm định chất lượng mã nguồn Lilikan.

- **Không gộp nhánh này vào `main`.** PR «Báo cáo kiểm định chất lượng mã nguồn định kỳ» luôn để nháp và chỉ dùng để xem các báo cáo.
- Lịch: hai giờ một lần, vào phút 47 các giờ lẻ (1:47, 3:47, …, 23:47), giờ UTC+7.
- Mỗi lượt thêm một tệp `bao-cao-chat-luong-ma-nguon/YYYY-MM-DD/HHMM.md`, theo giờ UTC+7.
- Nhánh không chứa thay đổi mã hay tài liệu nào khác.

## Mức

- 🔴 Nghiêm trọng: Vi phạm kiến trúc có hậu quả lớn, nguy cơ hỏng dữ liệu hoặc kiểm định xanh sai.
- 🟠 Trung bình: Mã chắp vá, trùng lặp nghiệp vụ, phụ thuộc không hợp lý hoặc khó bảo trì.
- 🟡 Nhẹ: Cơ hội đơn giản hóa, phân tách hoặc chuẩn hóa mã.

Mục 🔴 còn mở cũng được đưa vào PR «Kết quả kiểm tra quan trọng» (#532).
