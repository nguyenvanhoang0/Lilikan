# Hướng dẫn cập nhật tài liệu Lilikan

- **Tạo lúc** 2026-11-20 14:42 (UTC+07:00)
- **Ảnh hưởng đến** [Tài liệu phát triển](phat-trien/README.md) và các tài liệu mới trong `docs/`.
- **Bản sửa của** Không có.

Áp dụng cho tài liệu mới trong `docs/` và các thư mục con. Lưu đề xuất phát triển, danh sách vấn đề còn mở, báo cáo rà soát và phương án sửa thiết kế trong `docs/phat-trien/`. Dùng [mẫu đầu tài liệu](phat-trien/README.md#mẫu-thông-tin-đầu-tài-liệu).

Mỗi tài liệu mới cần ghi ba dòng ngay sau tiêu đề.

- **Tạo lúc** ghi ngày, giờ và phút tạo thực tế theo `YYYY-MM-DD HH:mm (UTC+07:00)`. Giữ thời điểm này khi cập nhật hoặc chuyển thư mục.
- **Ảnh hưởng đến** ghi liên kết tới từng tài liệu liên quan, mục bị ảnh hưởng và nội dung cần thay đổi. Ghi **Không có** nếu đã xác định không có ảnh hưởng trực tiếp, hoặc **Chưa xác định** nếu còn cần đối chiếu.
- **Bản sửa của** ghi liên kết tới tài liệu gốc mà tệp mới sửa hoặc thay thế. Khi sửa một bản cụ thể cùng đường dẫn, dùng liên kết cố định theo commit. Ghi **Không có** nếu là tài liệu mới độc lập.

Trước khi commit, kiểm tra ba dòng trên và mở các liên kết nội bộ được thêm hoặc sửa. Nếu tệp mới chỉ đề xuất thay đổi, ghi rõ phạm vi đề xuất và cập nhật tài liệu hiện hành khi phương án đã được duyệt.
