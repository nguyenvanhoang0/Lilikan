-- P-G37. Ai đóng việc Cần xử lý: `author` khi tác giả đánh dấu xong hay bỏ qua, `app` khi app thấy nguyên nhân đã hết.
-- Trống khi việc đang mở. Hàng đã đóng từ trước cũng trống, đọc như tác giả đóng.
ALTER TABLE review_queue ADD COLUMN closed_by TEXT;
